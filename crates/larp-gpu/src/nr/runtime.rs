//! Keep community models out of the NGX search path.
use super::{DLL_NAME, find_dll_dir};
use crate::mfg::Arch;
use sha2::{Digest, Sha256};
use std::fs::File;
use std::path::{Path, PathBuf};

// VODKA openNR 310.9.16.0. Never accept an environment-supplied replacement ABI.
const PIN: &str = "CDFA6C1EC784867182164C7836F324F087B5C9F374D0C9FE46F54999FEABF3ED";
pub(super) fn needs_update(flag: Option<i32>, result: Option<i32>) -> bool {
    flag.is_some_and(|n| n != 0) || result.map(|n| n as u32) == Some(0xBAD0000C)
}
pub(super) fn conflict(arch: Arch, external: bool, frames: u32) -> bool {
    external && frames > u32::from(arch == Arch::Ada)
}

pub(super) fn direct_requested(community: bool, fallback: bool, available: Option<i32>) -> bool {
    community || (fallback && available != Some(1))
}
pub(super) struct Selection {
    _parents: Vec<File>,
    pub fallback: bool,
    pub dir: PathBuf,
    pub community: bool,
    // Keep the checked file open without write/delete sharing until exit.
    _file: File,
}

pub(super) fn driver_ok(version: Option<u32>) -> bool {
    version.is_some_and(|v| v >= 61088)
}

fn allowed(arch: Arch, wine: bool, opted_in: bool) -> bool {
    opted_in && !wine && matches!(arch, Arch::Ada | Arch::AmpereTuring)
}

fn check_hash(mut file: impl std::io::Read, pin: &str) -> Result<(), String> {
    if pin.len() != 64 || !pin.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Set LARP_DLSS_NR_SHA256 to a trusted 64-digit community model digest".into());
    }
    let mut hash = Sha256::new();
    std::io::copy(&mut file, &mut hash).map_err(|e| e.to_string())?;
    if !format!("{:x}", hash.finalize()).eq_ignore_ascii_case(pin) {
        return Err("Community NR SHA-256 mismatch".into());
    }
    Ok(())
}

fn open(dir: &Path) -> Result<File, String> {
    use std::os::windows::fs::OpenOptionsExt;
    let path = dir.join(DLL_NAME);
    File::options()
        .read(true)
        .share_mode(1)
        .open(&path)
        .map_err(|e| format!("{}: {e}", path.display()))
}

pub(super) fn select(
    explicit: Option<&Path>,
    dlss: Option<&Path>,
    exe: Option<&Path>,
    builds: &[&str],
) -> Result<Selection, String> {
    let mode = std::env::var("LARP_DLSS_NR_RUNTIME")
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    let eligible = allowed(
        crate::mfg::arch(),
        crate::host::on_wine(),
        std::env::var("LARP_DLSS_NR_ALLOW_COMMUNITY").as_deref() == Ok("1"),
    );
    let auto = matches!(mode.as_str(), "" | "auto");
    if !auto && !matches!(mode.as_str(), "official" | "opennr") {
        return Err(format!("Unknown NR runtime: {mode}"));
    }
    if mode != "opennr" {
        // Prefer signed standard models before considering a community-only installation.
        let order = if auto && eligible && builds.first() == Some(&"fp16") {
            &["standard", "fp8"][..]
        } else {
            builds
        };
        if let Some(dir) = find_dll_dir(explicit, dlss, exe, order) {
            let file = open(&dir)?;
            crate::slfg::verify_signature(&dir.join(DLL_NAME))
                .map_err(|_| format!("NR signature verification failed in {}", dir.display()))?;
            return Ok(Selection {
                dir,
                community: false,
                fallback: auto && eligible && explicit.is_none(),
                _parents: Vec::new(),
                _file: file,
            });
        }
        if !auto || !eligible {
            return Err("No signed NR model found".into());
        }
    }
    if !eligible {
        return Err(
            "Community NR requires explicit opt-in and native Windows on Turing, Ampere or Ada"
                .into(),
        );
    }
    community(explicit, exe)
}
pub(super) fn fallback() -> Result<Selection, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    community(None, exe.parent())
}
fn community(explicit: Option<&Path>, exe: Option<&Path>) -> Result<Selection, String> {
    use std::os::windows::fs::OpenOptionsExt;
    use std::path::{Component, Prefix};
    let mut dirs = Vec::new();
    if let Some(path) = explicit {
        let dir = if path
            .file_name()
            .is_some_and(|v| v.eq_ignore_ascii_case(DLL_NAME))
        {
            path.parent().unwrap_or(path)
        } else {
            path
        };
        dirs.push(dir.to_owned());
    } else if let Some(bin) = exe {
        dirs.extend([bin.join("dlssnr/fp16"), bin.join("dlss-nr-compat")]);
    }
    let dir = dirs
        .into_iter()
        .find(|d| d.join(DLL_NAME).is_file())
        .ok_or("Community NR model missing")?;
    let dir = dir.canonicalize().map_err(|e| e.to_string())?;
    if !matches!(dir.components().next(), Some(Component::Prefix(p)) if matches!(p.kind(),Prefix::VerbatimDisk(_)))
    {
        return Err("openNR requires a local absolute path".into());
    }
    use std::os::windows::fs::MetadataExt;
    let mut parents = Vec::new();
    for parent in dir.ancestors().filter(|d| d.parent().is_some()) {
        parents.push(
            File::options()
                .read(true)
                .access_mode(0x80)
                .share_mode(3)
                .custom_flags(0x02200000)
                .open(parent)
                .map_err(|e| e.to_string())?,
        );
        if parents
            .last()
            .unwrap()
            .metadata()
            .map_err(|e| e.to_string())?
            .file_attributes()
            & 0x400
            != 0
        {
            return Err("Redirected openNR folder".into());
        }
    }
    let path = dir.join(DLL_NAME);
    if path.canonicalize().map_err(|e| e.to_string())? != path {
        return Err("Redirected openNR file".into());
    }
    let file = File::options()
        .read(true)
        .share_mode(1)
        .custom_flags(0x00200000)
        .open(&path)
        .map_err(|e| e.to_string())?;
    if file
        .metadata()
        .map_err(|e| e.to_string())?
        .file_attributes()
        & 0x400
        != 0
    {
        return Err("Redirected openNR file".into());
    }
    if let Ok(pin) = std::env::var("LARP_DLSS_NR_SHA256") {
        if !pin.eq_ignore_ascii_case(PIN) {
            return Err("Unsupported openNR release".into());
        }
    }
    check_hash(&file, PIN)?;
    Ok(Selection {
        dir,
        community: true,
        fallback: false,
        _parents: parents,
        _file: file,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn community_requires_native_supported_gpu_and_consent() {
        assert!(allowed(Arch::Ada, false, true));
        assert!(allowed(Arch::AmpereTuring, false, true));
        assert!(!allowed(Arch::Blackwell, false, true));
        assert!(!allowed(Arch::Other, false, true));
        assert!(!allowed(Arch::Ada, true, true));
        assert!(!allowed(Arch::Ada, false, false));
        assert!(!driver_ok(None));
        assert!(!driver_ok(Some(61087)));
        assert!(driver_ok(Some(61088)));
    }
    #[test]
    fn signed_preference_and_direct_gates() {
        assert!(!direct_requested(false, true, Some(1)));
        assert!(direct_requested(false, true, Some(0)));
        assert!(!direct_requested(false, false, None));
        assert!(direct_requested(true, false, Some(1)));
        assert!(needs_update(None, Some(0xBAD0000Cu32 as i32)));
        assert!(needs_update(Some(1), None));
        assert!(!needs_update(None, Some(0xBAD00004u32 as i32)));
        assert!(!conflict(Arch::Ada, true, 1));
        assert!(conflict(Arch::Ada, true, 2));
        assert!(conflict(Arch::AmpereTuring, true, 1));
        assert!(!conflict(Arch::AmpereTuring, false, 1));
    }
    #[test]
    fn verify_local_model_when_provided() {
        if let Some(path) = std::env::var_os("LARP_TEST_OPENNR_DIR") {
            let checked = community(Some(Path::new(&path)), None).unwrap();
            assert!(checked.community && checked.dir.is_absolute());
            assert!(
                File::options()
                    .write(true)
                    .open(checked.dir.join(DLL_NAME))
                    .is_err()
            );
        }
    }
    #[test]
    fn pinned_bytes_only() {
        let pin = "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD";
        assert!(check_hash(&b"abc"[..], pin).is_ok());
        assert!(check_hash(&b"abd"[..], pin).is_err());
        assert!(check_hash(&b"abc"[..], "").is_err());
    }
}
