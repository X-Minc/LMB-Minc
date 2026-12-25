#[cfg(windows)]
pub(super) fn system_languages() -> Vec<String> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserPreferredUILanguages(flags: u32, count: *mut u32, names: *mut u16, size: *mut u32) -> i32;
    }

    const MUI_LANGUAGE_NAME: u32 = 8;
    let (mut count, mut size) = (0, 0);
    // SAFETY: a null buffer queries the required count of UTF-16 units.
    if unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, std::ptr::null_mut(), &mut size) } == 0 {
        return Vec::new();
    }
    let mut names = vec![0; size as usize];
    // SAFETY: the UTF-16 output buffer contains size units.
    if unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, names.as_mut_ptr(), &mut size) } == 0 {
        return Vec::new();
    }
    names
        .split(|&unit| unit == 0)
        .take_while(|tag| !tag.is_empty())
        .map(String::from_utf16_lossy)
        .collect()
}

#[cfg(not(windows))]
pub(super) fn system_languages() -> Vec<String> {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .find_map(|key| std::env::var(key).ok().filter(|tag| !tag.is_empty()))
        .into_iter()
        .collect()
}

pub fn prefers_simplified_chinese() -> bool {
    system_languages().first().is_some_and(|tag| simplified_chinese(tag))
}

fn simplified_chinese(tag: &str) -> bool {
    let tag = tag.split(['.', '@']).next().unwrap_or_default().replace('_', "-").to_ascii_lowercase();
    matches!(tag.as_str(), "zh" | "zh-cn" | "zh-sg" | "zh-hans") || tag.starts_with("zh-hans-")
}

#[test]
fn system_language_uses_simplified_chinese_only() {
    for tag in ["zh-CN", "zh_Hans_CN.UTF-8", "zh-SG"] {
        assert!(simplified_chinese(tag));
    }
    for tag in ["en-US", "zh-Hant", "zh-TW", "de-DE", ""] {
        assert!(!simplified_chinese(tag));
    }
}
