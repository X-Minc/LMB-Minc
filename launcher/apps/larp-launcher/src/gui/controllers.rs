use super::*;
use sha2::{Digest, Sha256};
use std::io::Read;

const SHA: &str = "66844f10251cc1c10619ed5d8e4e3224f564900ee6d69ba87d63de782addae40";

fn check(root: &Path) -> Option<(PathBuf, bool)> {
    let path = core::inside(root, Path::new("bin/SDL3.dll")).ok()?;
    let bytes = core::read(&path, 32 << 20).ok()?;
    Some((
        path,
        format!("{:x}", Sha256::digest(bytes.as_slice())) == SHA,
    ))
}

pub(crate) fn verified(root: &Path) -> Option<PathBuf> {
    check(root).and_then(|(path, valid)| valid.then_some(path))
}

pub(super) fn status(root: &Path) -> Vec<String> {
    let status = match check(root) {
        Some((_, true)) => "Bundled SDL 3.4.20 verified",
        Some(_) => "SDL file differs from the bundled version",
        None => "Bundled SDL missing or unreadable",
    };
    let mut out = vec![status.to_owned()];
    if let Some(file) = core::inside(root, Path::new("logs/play.log.err"))
        .ok()
        .and_then(|path| fs::File::open(path).ok())
    {
        let mut buf = Vec::new();
        let _ = file.take(4 << 20).read_to_end(&mut buf);
        let log = String::from_utf8_lossy(&buf);
        if log.contains("host pads: XInput only") {
            out.push("Last run used XInput only".into());
        } else if log.contains("SDL3.dll not loaded")
            || log.contains("host pads: from XInput and native")
        {
            if log.contains("SDL3.dll not loaded") && log.contains("os error 126") {
                out.push("Last run · SDL error 126, check DLL and dependencies".into());
            } else {
                out.push("Last run fell back to native input".into());
            }
        } else if log.contains("host pads: from SDL") {
            out.push("Last run loaded SDL".into());
        }
        for line in log
            .lines()
            .filter_map(|v| v.split_once("host pads: connected: ").map(|(_, s)| s))
            .take(4)
        {
            let name: String = line
                .chars()
                .take(48)
                .take_while(|c| !c.is_control())
                .collect();
            out.push(format!("Detected last run · {name}"));
        }
    }
    out
}

#[test]
fn minc_pad_missing_library_and_fallback() -> Result<()> {
    let d = tempfile::tempdir()?;
    fs::create_dir_all(d.path().join("logs"))?;
    fs::write(
        d.path().join("logs/play.log.err"),
        "host pads: from XInput and native PlayStation HID: SDL3.dll not loaded",
    )?;
    let items = status(d.path());
    fs::write(
        d.path().join("logs/play.log.err"),
        "host pads: from XInput and native PlayStation HID: SDL3.dll not loaded (os error 126)\nhost pads: connected: Example Controller",
    )?;
    let details = status(d.path());
    assert!(details.iter().any(|s| s.contains("126")));
    assert!(details.iter().any(|s| s.contains("Example Controller")));
    for line in details {
        assert_ne!(crate::zh::translate(&line), line);
    }
    assert_eq!(items.len(), 2);
    for item in items {
        assert_ne!(crate::zh::translate(&item), item);
    }
    Ok(())
}
