use anyhow::{Context, Result, ensure};
use larp_settings::lmb_config::LmbConfig;
use larp_settings_core::presets::{self, BUILTIN_PRESETS, ImportedPreset, Preset};
use larp_settings_core::{
    registry::{RAW_BLOCK_REGISTRY, REGISTRY, SettingId},
    toml::{LmbDoc, LmbValue, migrate_in_place},
};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub fn display_name(name: &str) -> &str {
    match name {
        "ps5_pro" => "PS5 Pro",
        "series_x" => "Series X",
        "series_s" => "Series S",
        "low_spec_8gb" => "Low-Spec 8GB",
        "high_end_pc" => "High-End PC",
        name => name,
    }
}

fn read_preset(path: &Path) -> Result<ImportedPreset> {
    ensure!(is_toml(path), "Choose a .toml preset");
    let bytes = crate::read(path, 2 << 20).context("Cannot read preset file")?;
    let text = std::str::from_utf8(&bytes).context("Preset file must be UTF-8 text")?;
    let mut imported = presets::import_preset(text)?;
    let name = imported.preset.name.trim();
    let path_like = name.contains(['/', '\\', ':']);
    if path_like {
        imported.stripped_keys.push("meta.name".into());
    }
    let name = if name == "Imported" || path_like {
        path.file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("Imported preset")
    } else {
        name
    };
    let name: String = name
        .chars()
        .filter(|ch| !ch.is_control() && !matches!(ch, '/' | '\\' | ':'))
        .take(80)
        .collect();
    imported.preset.name = if name.is_empty() {
        "Imported preset".into()
    } else {
        name
    };
    Ok(imported)
}

pub fn is_toml(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("toml"))
}

pub fn discover(root: &Path) -> Vec<Preset> {
    let mut presets = BUILTIN_PRESETS.to_vec();
    presets.extend(custom(root).into_iter().map(|(preset, _)| preset));
    presets
}

fn custom(root: &Path) -> Vec<(Preset, PathBuf)> {
    let mut names = BUILTIN_PRESETS.to_vec();
    let mut presets = Vec::new();
    let Ok(dir) = crate::inside(root, Path::new("presets")) else {
        return presets;
    };
    let Ok(entries) = fs::read_dir(dir) else {
        return presets;
    };
    let mut paths: Vec<_> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .collect();
    paths.sort();
    for path in paths {
        if is_toml(&path)
            && let Ok(mut imported) = read_preset(&path)
        {
            make_unique(&names, &mut imported.preset);
            names.push(imported.preset.clone());
            presets.push((imported.preset, path));
        }
    }
    presets
}

fn checked_path(root: &Path, expected: &Preset) -> Result<PathBuf> {
    custom(root)
        .into_iter()
        .find(|(preset, _)| preset == expected)
        .map(|(_, path)| path)
        .context("预设已被外部修改，请重新打开预设管理")
}

/// Names are metadata only. New files always have a launcher-generated name.
pub fn store_picture(root: &Path, previous: Option<&Preset>, picture: &Preset) -> Result<PathBuf> {
    let name = picture.name.trim();
    ensure!(
        !name.is_empty()
            && name == picture.name
            && name.chars().count() <= 80
            && !name
                .chars()
                .any(|c| c.is_control() || matches!(c, '/' | '\\' | ':')),
        "请输入有效的预设名称"
    );
    ensure!(
        !["Custom", "Imported", "自定义", "高端电脑", "低配（8 GB）"]
            .iter()
            .any(|s| s.eq_ignore_ascii_case(name)),
        "请换一个预设名称"
    );
    let all = discover(root);
    ensure!(
        !all.iter().any(|p| Some(p) != previous
            && (p.name.eq_ignore_ascii_case(name)
                || display_name(&p.name).eq_ignore_ascii_case(name))),
        "已有同名预设"
    );
    let dir = crate::inside(root, Path::new("presets"))?;
    fs::create_dir_all(&dir)?;
    let path = if let Some(old) = previous {
        checked_path(root, old)?
    } else {
        let path = dir.join(format!("preset-{}.toml", crate::nonce()));
        ensure!(!path.try_exists()?, "预设文件名冲突，请重试");
        path
    };
    let text = presets::export_preset(&picture.settings, name);
    let checked = presets::import_preset(&text)?;
    ensure!(
        checked.preset.settings == picture.settings,
        "无法完整保存预设"
    );
    crate::atomic(&path, text.as_bytes())?;
    Ok(path)
}

pub fn delete_picture(root: &Path, preset: &Preset) -> Result<()> {
    let path = checked_path(root, preset)?;
    crate::clean(&path)?;
    fs::remove_file(path).context("删除预设失败")
}

fn make_unique(presets: &[Preset], preset: &mut Preset) {
    let original = preset.name.clone();
    let mut suffix = 1;
    while preset.name.eq_ignore_ascii_case("Custom")
        || presets.iter().any(|other| {
            other.name.eq_ignore_ascii_case(&preset.name)
                || display_name(&other.name).eq_ignore_ascii_case(display_name(&preset.name))
        })
    {
        suffix += 1;
        preset.name = format!("{original} ({suffix})");
    }
}

pub fn stage_import(
    root: &Path,
    path: &Path,
    library: &[Preset],
) -> Result<(ImportedPreset, PathBuf)> {
    let mut imported = read_preset(path)?;
    make_unique(library, &mut imported.preset);
    let dir = crate::inside(root, Path::new("presets"))?;
    fs::create_dir_all(&dir)?;
    let target = dir.join(format!("preset-{}.toml", crate::nonce()));
    let cleaned = presets::export_preset(&imported.preset.settings, &imported.preset.name);
    crate::atomic(&target, cleaned.as_bytes())?;
    Ok((imported, target))
}

pub fn settings_fingerprint(doc: &LmbDoc) -> String {
    let values = REGISTRY
        .iter()
        .filter(|def| def.id != SettingId::GraphicsPreset)
        .map(|def| {
            let value = doc.get(def.section, def.key);
            match value {
                Some(LmbValue::Array(items)) => items
                    .iter()
                    .filter_map(LmbValue::as_str)
                    .collect::<Vec<_>>()
                    .join(", "),
                _ => value.and_then(LmbValue::scalar_text).unwrap_or_else(|| {
                    match def.default {
                        "on" if def.kind == larp_settings_core::registry::Kind::Bool => "true",
                        "off" if def.kind == larp_settings_core::registry::Kind::Bool => "false",
                        value => value,
                    }
                    .to_owned()
                }),
            }
        })
        .chain(RAW_BLOCK_REGISTRY.iter().map(|def| {
            doc.get("raw_block", def.key)
                .and_then(LmbValue::scalar_text)
                .unwrap_or_else(|| "default".into())
        }))
        .collect::<Vec<_>>();
    let mut values = values;
    for key in presets::LIGHT_KEYS {
        if let Some(v) = doc
            .get("overrides", key)
            .and_then(LmbValue::scalar_text)
            .filter(|v| v != "0")
        {
            values.push(format!("{key}={v}"));
        }
    }
    let data = serde_json::to_vec(&values).expect("setting values are strings");
    format!("{:x}", Sha256::digest(data))
}

pub fn apply(cfg: &mut LmbConfig, preset: &Preset) {
    cfg.edit_document(|doc| {
        presets::apply_preset(doc, preset);
        let detected = presets::detect_active_preset(doc, &BUILTIN_PRESETS[..]);
        if detected == "Custom" {
            doc.remove("meta", "profile");
        } else {
            doc.set("meta", "profile", detected);
        }
        migrate_in_place(doc);
        // This launcher metadata only tracks the displayed name. Starting the
        // game always reads the copied settings above from the document.
        doc.set("meta", "launcher_preset", preset.name.as_str());
        let fingerprint = settings_fingerprint(doc);
        doc.set("meta", "launcher_preset_settings", fingerprint.as_str());
    });
}

/// Match the exact template name, display name, or an older CLI spelling.
pub fn find<'a>(presets: &'a [Preset], name: &str) -> Option<&'a Preset> {
    let name = name.trim();
    let normalized = name.replace([' ', '-', '_'], "");
    let equivalent = |label: &str| {
        label
            .replace([' ', '-', '_'], "")
            .eq_ignore_ascii_case(&normalized)
    };
    presets
        .iter()
        .find(|preset| {
            preset.name.eq_ignore_ascii_case(name)
                || display_name(&preset.name).eq_ignore_ascii_case(name)
        })
        .or_else(|| {
            presets
                .iter()
                .find(|preset| equivalent(&preset.name) || equivalent(display_name(&preset.name)))
        })
        .or_else(|| {
            let id = match LmbConfig::canonical_profile_name(name)? {
                "low-end" | "low-spec" => "low_spec_8gb",
                "high-end" => "high_end_pc",
                _ => return None,
            };
            presets.iter().find(|preset| preset.name == id)
        })
}
