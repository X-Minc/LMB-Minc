//! The launcher owns SDL on the window thread only while the game is idle.
use super::{Path, XINPUT_STATE, XInputGetState, buttons};
use std::{
    ffi::{CStr, c_char, c_void},
    os::windows::ffi::OsStrExt,
    ptr::null_mut,
};
use windows_sys::Win32::{
    Foundation::FreeLibrary,
    System::LibraryLoader::{
        GetProcAddress, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, LOAD_LIBRARY_SEARCH_SYSTEM32,
        LoadLibraryExW,
    },
};

type Pad = *mut c_void;
struct Library(*mut c_void);
impl Drop for Library {
    fn drop(&mut self) {
        unsafe {
            FreeLibrary(self.0);
        }
    }
}

struct Sdl {
    _lib: Library,
    pad: Pad,
    name: String,
    quit: unsafe extern "C" fn(),
    update: unsafe extern "C" fn(),
    list: unsafe extern "C" fn(*mut i32) -> *mut u32,
    free: unsafe extern "C" fn(*mut c_void),
    open: unsafe extern "C" fn(u32) -> Pad,
    close: unsafe extern "C" fn(Pad),
    connected: unsafe extern "C" fn(Pad) -> bool,
    get_name: unsafe extern "C" fn(Pad) -> *const c_char,
    button: unsafe extern "C" fn(Pad, i32) -> bool,
    axis: unsafe extern "C" fn(Pad, i32) -> i16,
}

impl Drop for Sdl {
    fn drop(&mut self) {
        unsafe {
            if !self.pad.is_null() {
                (self.close)(self.pad);
            }
            (self.quit)();
        }
    }
}

impl Sdl {
    fn load(root: &Path) -> Option<Self> {
        let path = crate::gui::controllers::verified(root)?;
        let wide: Vec<u16> = path
            .canonicalize()
            .ok()?
            .as_os_str()
            .encode_wide()
            .chain([0])
            .collect();
        // Only the pinned package runtime, with no dependency search in the working directory.
        unsafe {
            let module = LoadLibraryExW(
                wide.as_ptr(),
                null_mut(),
                LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32,
            );
            if module.is_null() {
                return None;
            }
            let lib = Library(module);
            macro_rules! sym {
                ($name:literal) => {
                    std::mem::transmute::<unsafe extern "system" fn() -> isize, _>(GetProcAddress(
                        module,
                        $name.as_ptr().cast(),
                    )?)
                };
            }
            let ready: unsafe extern "C" fn() = sym!(c"SDL_SetMainReady");
            let init: unsafe extern "C" fn(u32) -> bool = sym!(c"SDL_Init");
            let joystick_events: unsafe extern "C" fn(bool) = sym!(c"SDL_SetJoystickEventsEnabled");
            let pad_events: unsafe extern "C" fn(bool) = sym!(c"SDL_SetGamepadEventsEnabled");
            let s = Self {
                _lib: lib,
                pad: null_mut(),
                name: String::new(),
                quit: sym!(c"SDL_Quit"),
                update: sym!(c"SDL_UpdateGamepads"),
                list: sym!(c"SDL_GetGamepads"),
                free: sym!(c"SDL_free"),
                open: sym!(c"SDL_OpenGamepad"),
                close: sym!(c"SDL_CloseGamepad"),
                connected: sym!(c"SDL_GamepadConnected"),
                get_name: sym!(c"SDL_GetGamepadName"),
                button: sym!(c"SDL_GetGamepadButton"),
                axis: sym!(c"SDL_GetGamepadAxis"),
            };
            let hint: unsafe extern "C" fn(*const c_char, *const c_char) -> bool =
                sym!(c"SDL_SetHint");
            ready();
            // This is a Win32 window. Foreground gating is handled by interact().
            hint(
                c"SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS".as_ptr(),
                c"1".as_ptr(),
            );
            if !init(0x2000) {
                return None;
            }
            joystick_events(false);
            pad_events(false);
            Some(s)
        }
    }

    fn poll(&mut self) -> Option<u16> {
        unsafe {
            (self.update)();
            if !self.pad.is_null() && !(self.connected)(self.pad) {
                (self.close)(self.pad);
                self.pad = null_mut();
            }
            if self.pad.is_null() {
                let mut n = 0;
                let ids = (self.list)(&mut n);
                if ids.is_null() {
                    return None;
                }
                for i in 0..n {
                    self.pad = (self.open)(*ids.add(i as usize));
                    if !self.pad.is_null() {
                        break;
                    }
                }
                (self.free)(ids.cast());
                if self.pad.is_null() {
                    return None;
                }
                let name = (self.get_name)(self.pad);
                self.name = if name.is_null() {
                    "Gamepad".into()
                } else {
                    CStr::from_ptr(name)
                        .to_string_lossy()
                        .chars()
                        .filter(|c| !c.is_control())
                        .take(48)
                        .collect()
                };
            }
            let mut input = XINPUT_STATE::default();
            input.Gamepad.sThumbLX = (self.axis)(self.pad, 0);
            input.Gamepad.sThumbLY = (self.axis)(self.pad, 1).saturating_neg();
            for (index, bit) in [
                (0, 4096),
                (1, 8192),
                (2, 16384),
                (3, 32768),
                (9, 256),
                (10, 512),
                (11, 1),
                (12, 2),
                (13, 4),
                (14, 8),
            ] {
                if (self.button)(self.pad, index) {
                    input.Gamepad.wButtons |= bit;
                }
            }
            Some(buttons(&input))
        }
    }
}

#[derive(Default)]
pub(super) struct Controllers {
    sdl: Option<Sdl>,
    failed: bool,
}

impl Controllers {
    pub(super) fn poll(&mut self, root: &Path, mode: &str) -> (Option<u16>, String) {
        let mut input = XINPUT_STATE::default();
        let mut xbox = || {
            (0..4)
                .find(|&i| unsafe { XInputGetState(i, &mut input) == 0 })
                .map(|i| {
                    (
                        Some(buttons(&input)),
                        format!("Launcher · XInput {}", i + 1),
                    )
                })
        };
        if mode == "xinput" || mode == "prefer" {
            let pad = xbox();
            if pad.is_some() || mode == "xinput" {
                self.sdl = None;
                return pad.unwrap_or_else(|| (None, "Launcher · XInput idle".into()));
            }
        }
        if self.sdl.is_none() && !self.failed {
            self.sdl = Sdl::load(root);
            self.failed = self.sdl.is_none();
        }
        if let Some(sdl) = self.sdl.as_mut() {
            if let Some(b) = sdl.poll() {
                return (Some(b), format!("Launcher · SDL · {}", sdl.name));
            }
            if mode == "sdl" {
                return (None, "Launcher · SDL idle".into());
            }
        }
        xbox().unwrap_or_else(|| {
            (
                None,
                if self.failed {
                    "Launcher · SDL unavailable, XInput idle"
                } else {
                    "Launcher · No controller"
                }
                .into(),
            )
        })
    }
}

#[test]
#[ignore = "requires the verified Windows package"]
fn minc_bundled_sdl_can_open_and_restart() {
    let root = std::path::PathBuf::from(std::env::var_os("LMB_TEST_PACKAGE").unwrap());
    for _ in 0..2 {
        let mut s = Sdl::load(&root).expect("load SDL");
        let _ = s.poll();
    }
}
