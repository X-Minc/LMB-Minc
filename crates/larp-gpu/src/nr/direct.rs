//! Direct D3D12 ABI for openNR 310.9.16.0. Based on VODKA's nr/runtime/direct.rs
//! and larpcity/larp#3157 (Git-Uzair, morphberry, clshortfuse). No import hooks.
//! Creation, evaluation and final drop are serialized by the existing NGX lock.
use super::{DLL_NAME, runtime};
use crate::dlss::{
    CreateFeature, DestroyParams, EvaluateFeature, Map, Ngx, Params, ReleaseFeature, export,
    succeeded,
};
use std::ffi::{OsString, c_void};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, Weak};
use windows::Win32::Graphics::Direct3D12::ID3D12Device;
use windows::core::Interface;
use windows_sys::Win32::Foundation::FreeLibrary;
use windows_sys::Win32::System::LibraryLoader::{
    GetModuleFileNameW, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};

type Init = unsafe extern "C" fn(u64, *const u16, *mut c_void, u32, *mut Params) -> u32;
type Shutdown = unsafe extern "C" fn(*mut c_void) -> u32;

struct Module(usize);
impl Drop for Module {
    fn drop(&mut self) {
        // SAFETY: one owned LoadLibraryExW reference.
        unsafe { FreeLibrary(self.0 as _) };
    }
}

struct Caps(usize, DestroyParams);
impl Drop for Caps {
    fn drop(&mut self) {
        // SAFETY: private NGX capability map, destroyed after shutdown.
        unsafe { (self.1)(self.0 as *mut Params) };
    }
}

pub(super) struct Session {
    pub create: CreateFeature,
    pub evaluate: EvaluateFeature,
    pub release: ReleaseFeature,
    shutdown: Shutdown,
    device: ID3D12Device,
    _caps: Caps,
    _module: Module,
}
impl Drop for Session {
    fn drop(&mut self) {
        // SAFETY: the last feature was released under the same NGX lock.
        let code = unsafe { (self.shutdown)(self.device.as_raw()) };
        if !succeeded(code) {
            tracing::warn!(code, "openNR Shutdown1 failed");
        }
    }
}

pub(super) fn conflicting_fg() -> bool {
    use crate::dlssfg::{self, Generator};
    let requested = if matches!(dlssfg::chosen(), Generator::Dlss) {
        dlssfg::asked()
    } else {
        0
    };
    let active = if matches!(dlssfg::running(), Some(Generator::Dlss)) {
        dlssfg::generated_each()
    } else {
        0
    };
    runtime::conflict(
        crate::mfg::arch(),
        crate::mfg::external_loaded(),
        requested.max(active),
    )
}
pub(super) fn session(ngx: &Ngx, dir: &Path) -> Result<Arc<Session>, String> {
    static LIVE: Mutex<Weak<Session>> = Mutex::new(Weak::new());
    if conflicting_fg() {
        return Err("openNR conflicts with external multi-frame generation".into());
    }
    let mut live = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    let host = crate::host::host_if_initialized().ok_or("openNR needs a live D3D12 device")?;
    if host.is_nvidia_blackwell() {
        return Err("Blackwell requires signed NR".into());
    }
    if !runtime::driver_ok(host.nvidia_driver_version()) {
        return Err("openNR requires a verified NVIDIA driver >= 610.88".into());
    }
    if let Some(old) = live.upgrade() {
        if old.device != host.device {
            return Err("openNR device changed while features are still live".into());
        }
        return Ok(old);
    }
    let mut raw = std::ptr::null_mut();
    // SAFETY: writable pointer for the private map retained for this session.
    let code = unsafe { (ngx.capability)(&mut raw) };
    if !succeeded(code) || raw.is_null() {
        return Err(format!("openNR capability query failed ({code:#x})"));
    }
    let caps = Caps(raw as usize, ngx.destroy);
    let map = Map {
        params: raw,
        layout: ngx.layout,
    };
    if runtime::needs_update(
        map.get_i32(c"DLSSNR.NeedsUpdatedDriver"),
        map.get_i32(c"DLSSNR.FeatureInitResult"),
    ) {
        return Err("openNR requires a driver update".into());
    }
    let path = dir.join(DLL_NAME);
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    // SAFETY: pinned, absolute model path. Only System32 may supply dependencies.
    let handle = unsafe {
        LoadLibraryExW(
            wide.as_ptr(),
            std::ptr::null_mut(),
            LOAD_LIBRARY_SEARCH_SYSTEM32,
        )
    };
    if handle.is_null() {
        return Err(format!(
            "openNR load failed: {}",
            std::io::Error::last_os_error()
        ));
    }
    let module = Module(handle as usize);
    let mut loaded = vec![0u16; 32768];
    // SAFETY: live module with a writable UTF-16 output buffer.
    let n =
        unsafe { GetModuleFileNameW(handle, loaded.as_mut_ptr(), loaded.len() as u32) } as usize;
    if n == 0
        || n >= loaded.len()
        || PathBuf::from(OsString::from_wide(&loaded[..n]))
            .canonicalize()
            .ok()
            .as_ref()
            != Some(&path)
    {
        return Err("Unexpected openNR module path".into());
    }
    // SAFETY: signatures are specific to the single pinned x64 release.
    let (init, create, evaluate, release, shutdown) = unsafe {
        (
            std::mem::transmute::<usize, Init>(export(module.0, c"NVSDK_NGX_D3D12_Init_Ext")?),
            std::mem::transmute::<usize, CreateFeature>(export(
                module.0,
                c"NVSDK_NGX_D3D12_CreateFeature",
            )?),
            std::mem::transmute::<usize, EvaluateFeature>(export(
                module.0,
                c"NVSDK_NGX_D3D12_EvaluateFeature",
            )?),
            std::mem::transmute::<usize, ReleaseFeature>(export(
                module.0,
                c"NVSDK_NGX_D3D12_ReleaseFeature",
            )?),
            std::mem::transmute::<usize, Shutdown>(export(module.0, c"NVSDK_NGX_D3D12_Shutdown1")?),
        )
    };
    let data: Vec<u16> = std::env::temp_dir()
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect();
    // SAFETY: terminated data directory, live host device and private map.
    let code = unsafe {
        init(
            0x2448_0451,
            data.as_ptr(),
            host.device.as_raw(),
            crate::dlss::NGX_VERSION_API,
            raw,
        )
    };
    if !succeeded(code) {
        return Err(format!("openNR Init_Ext failed ({code:#x})"));
    }
    let session = Arc::new(Session {
        create,
        evaluate,
        release,
        shutdown,
        device: host.device.clone(),
        _caps: caps,
        _module: module,
    });
    *live = Arc::downgrade(&session);
    tracing::info!("openNR direct D3D12 session initialized");
    Ok(session)
}
