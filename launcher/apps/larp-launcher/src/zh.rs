//! Simplified Chinese presentation only. Keep settings, paths and protocol values unchanged.
use regex::{Regex, RegexSet};
use std::{borrow::Cow, collections::HashMap, sync::LazyLock};

#[path = "../../../../crates/larp-core/src/system_language.rs"]
mod system_language;

pub fn enabled(language: &str) -> bool {
    static SYSTEM_CHINESE: LazyLock<bool> = LazyLock::new(system_language::prefers_simplified_chinese);
    language.eq_ignore_ascii_case("zh-CN") || (language.eq_ignore_ascii_case("auto") && *SYSTEM_CHINESE)
}

struct Catalog {
    labels: HashMap<String, String>,
    patterns: RegexSet,
    rules: Vec<(Regex, String)>,
}

static ZH: LazyLock<Catalog> = LazyLock::new(|| {
    let labels: HashMap<String, String> =
        serde_json::from_str(include_str!("zh-CN.json")).expect("Chinese UI catalog");
    let slot = Regex::new(r"\{[^{}]*\}").unwrap();
    let mut rules = Vec::new();
    for (source, translation) in &labels {
        if !slot.is_match(source) {
            continue;
        }
        let parts: Vec<_> = slot.split(source).map(regex::escape).collect();
        let pattern = format!("^{}$", parts.join("(.+?)"));
        rules.push((Regex::new(&pattern).unwrap(), translation.clone()));
    }
    // Prefer specific messages to general status templates.
    rules.sort_by(|a, b| {
        b.0.as_str()
            .len()
            .cmp(&a.0.as_str().len())
            .then_with(|| a.0.as_str().cmp(b.0.as_str()))
    });
    let patterns = RegexSet::new(rules.iter().map(|(r, _)| r.as_str())).unwrap();
    Catalog {
        labels,
        patterns,
        rules,
    }
});

fn label(s: &str) -> Option<&'static str> {
    ZH.labels.get(s).map(String::as_str)
}

pub fn translate(s: &str) -> Cow<'_, str> {
    if std::path::Path::new(s).is_absolute() || !s.bytes().any(|b| b.is_ascii_alphabetic()) {
        return Cow::Borrowed(s);
    }
    if let Some(text) = label(s) {
        return Cow::Borrowed(text);
    }
    if let Some((summary, note)) = s.split_once(" Mods or VISE were active") {
        let advice = format!("Mods or VISE were active{note}");
        return Cow::Owned(format!(
            "{}{}",
            translate(summary),
            label(&advice).unwrap_or(&advice)
        ));
    }
    if let Some(index) = ZH.patterns.matches(s).into_iter().next() {
        let (re, template) = &ZH.rules[index];
        if let Some(values) = re.captures(s) {
            static SLOT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{(\d+)\}").unwrap());
            let result = SLOT.replace_all(template, |m: &regex::Captures| {
                let pos = m[1].parse::<usize>().unwrap() + 1;
                let v = values.get(pos).map_or("", |v| v.as_str());
                label(v).unwrap_or(v).to_owned()
            });
            return Cow::Owned(result.into_owned());
        }
    }
    if let Some(prefix) = s.strip_suffix('…').and_then(label) {
        return Cow::Owned(format!("{prefix}…"));
    }
    if s.contains(" · ") {
        return Cow::Owned(
            s.split(" · ")
                .map(|part| label(part).unwrap_or(part))
                .collect::<Vec<_>>()
                .join(" · "),
        );
    }
    Cow::Borrowed(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_has_valid_placeholders() {
        let slot = Regex::new(r"\{[^{}]*\}").unwrap();
        for (src, dest) in &ZH.labels {
            let count = slot.find_iter(src).count();
            assert_eq!(count, slot.find_iter(dest).count(), "{src}");
            for i in 0..count {
                assert!(dest.contains(&format!("{{{i}}}")), "{src}");
            }
        }
    }

    #[test]
    fn translated_messages_preserve_fields() {
        assert_eq!(translate("Home"), "首页");
        assert_eq!(translate("Performance diagnostics  2/4"), "性能诊断  2/4");
        assert_eq!(translate("Performance diagnostics  2/5"), "性能诊断  2/5");
        assert_eq!(translate("Suggested preset: Series S"), "推荐预设为 Series S");
        assert_eq!(
            translate("Installed 1.2 · Channel: Stable"),
            "已安装 1.2 · 渠道：稳定版"
        );
        assert_eq!(translate(r"D:\Games\Home"), r"D:\Games\Home");
        assert_eq!(
            translate("DLSS 5 look: Natural   (requires DLSS 5)"),
            "DLSS 5 风格：自然（需启用 DLSS 5）"
        );
    }
}
