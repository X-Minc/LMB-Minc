//! Authorize by resolved precision and architecture. The caller also checks the pinned digest.
use std::path::Path;

pub(super) fn community_allowed(
    nvidia: bool,
    arch: &str,
    effective: &str,
    mode: Option<&str>,
    consent: Option<&str>,
) -> bool {
    nvidia
        && matches!(arch, "turing" | "ampere" | "ada")
        && effective == "fp16"
        && matches!(
            mode.unwrap_or("").trim().to_ascii_lowercase().as_str(),
            "" | "auto" | "opennr"
        )
        && consent.is_none_or(|value| value.trim() == "1")
}

pub(super) fn child_options(model: &Path) -> [(&'static str, String); 5] {
    [
        ("LARP_DLSS_NR", "1".into()),
        ("LARP_DLSS_NR_BUILD", "fp16".into()),
        ("LARP_DLSS_NR_RUNTIME", "opennr".into()),
        ("LARP_DLSS_NR_ALLOW_COMMUNITY", "1".into()),
        ("LARP_DLSS_NR_PATH", model.to_string_lossy().into_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_supported_effective_fp16_can_use_community() {
        for arch in ["turing", "ampere", "ada"] {
            assert!(community_allowed(true, arch, "fp16", None, None));
            assert!(!community_allowed(true, arch, "fp8", None, None));
            assert!(!community_allowed(true, arch, "fp16", Some("official"), None));
            assert!(!community_allowed(true, arch, "fp16", None, Some("0")));
        }
        for arch in ["blackwell", "unknown", "rdna3"] {
            assert!(!community_allowed(true, arch, "fp16", None, Some("1")));
        }
        assert!(!community_allowed(false, "ada", "fp16", None, None));
        assert!(!community_allowed(true, "ada", "off", None, None));
    }

    #[test]
    fn child_uses_verified_file_without_polluting_parent() {
        let path = Path::new(r"C:\Games Folder\bin\dlss-nr-compat\nvngx_dlssnr.dll");
        let vars = child_options(path);
        assert_eq!(vars[4].1, path.to_string_lossy());
        assert_eq!(vars[2].1, "opennr");
        assert_eq!(vars[3].1, "1");
    }
}
