//! Universal Smart Auto-Router for drag-and-drop and "+ Add Mod..." imports.
//!
//! Routes VISE bundles, `.luau`/`.lua` scripts, `.asi` plugins, RAGE9 stream overrides,
//! `.addon64` ReShade add-ons, ReShade presets, `dxgi.dll` (with `d3d12.dll` alias when
//! occupied), standalone x64 `.dll`s, and multi-mod `.zip`/folder trees safely while
//! rejecting protected engine files, 32-bit DLLs, Zip-Slip, symlinks, installers, and
//! any path inside `game_dir`.

use super::{
    ImportSummary, InstalledItem, ModKind, bin_dir, bin_mods, bin_plugins, bin_reshade_presets,
    bin_scripts, bin_stream, pe, root_mods, safe_name, safe_rel_path, vise,
};
use crate::{atomic, clean, inside, no_link};
use anyhow::{Context, Result, bail, ensure};
use larp_settings::lmb_config::LmbConfig;
use std::{
    collections::BTreeSet,
    fs,
    io::Read,
    path::{Component, Path, PathBuf},
};

pub const MAX_MOD_ZIP_ENTRIES: usize = 4_000;
pub const MAX_MOD_ZIP_EXTRACTED_BYTES: u64 = 2 << 30; // 2 GiB (large .ztd texture packs)

const STREAM_EXTS: &[&str] = &[
    "zdr", "ztd", "zft", "zcd", "zdd", "zbn", "zmap", "ztyp", "zmt", "mrf", "meta", "ymt", "pso",
];
const COMPANION_EXTS: &[&str] = &["ini", "json", "toml", "cfg", "txt"];
const INSTALLER_EXTS: &[&str] = &["exe", "bat", "cmd", "msi", "ps1", "vbs"];
const VFS_MOUNTS: &[&str] = &["common", "platform", "g", "update"];

pub fn is_stream_ext(ext: &str) -> bool {
    STREAM_EXTS.iter().any(|e| e.eq_ignore_ascii_case(ext))
}

fn is_installer_ext(ext: &str) -> bool {
    INSTALLER_EXTS.iter().any(|e| e.eq_ignore_ascii_case(ext))
}

fn is_companion_ext(ext: &str) -> bool {
    COMPANION_EXTS.iter().any(|e| e.eq_ignore_ascii_case(ext))
}

/// Hard-reject protected engine, runtime, GPU SDK, and proxy filenames.
pub fn protected_engine_reason(file_name: &str) -> Option<&'static str> {
    let lower = file_name.to_ascii_lowercase();
    if (lower.starts_with("larp") && lower.ends_with(".exe"))
        || lower == "play gta vi.exe"
        || lower == "larp-launcher.exe"
    {
        return Some("Cannot replace protected engine or launcher executables");
    }
    if matches!(
        lower.as_str(),
        "sdl3.dll" | "d3d12core.dll" | "d3d12sdklayers.dll"
    ) || lower.starts_with("nvngx_")
        || lower.starts_with("sl.")
        || lower.starts_with("amd_ags")
    {
        return Some("Cannot overwrite protected engine or GPU SDK runtime DLLs");
    }
    if lower == "vise_core.dll" {
        return Some("Drop the full VISE Runner Bundle .zip instead of a loose vise_core.dll");
    }
    if lower == "xinput1_4.dll" {
        return Some(
            "Use the VISE installer on the Mods tab instead of dropping a loose xinput1_4.dll",
        );
    }
    if lower == "winmm.dll" {
        return Some(
            "Blocked loose winmm.dll proxy (conflicts with built-in frame generation and Skodar)",
        );
    }
    None
}

fn reject_if_inside_game_dir(path: &Path, cfg: &LmbConfig) -> Result<()> {
    let raw = cfg.meta.game_dir.trim();
    if raw.is_empty() {
        return Ok(());
    }
    let game_dir = Path::new(raw);
    let canon_game = game_dir.canonicalize().ok();
    let canon_in = path.canonicalize().ok();
    if let (Some(g), Some(p)) = (&canon_game, &canon_in) {
        ensure!(
            !p.starts_with(g),
            "Refusing to touch files inside your game folder ({}). Keep mods inside the launcher folder.",
            game_dir.display()
        );
    } else if path.starts_with(game_dir) {
        bail!(
            "Refusing to touch files inside your game folder ({}). Keep mods inside the launcher folder.",
            game_dir.display()
        );
    }
    Ok(())
}

fn vise_is_active(root: &Path) -> bool {
    let xinput = bin_dir(root).join("xinput1_4.dll");
    xinput.is_file()
        && (pe::is_vise_xinput_proxy(&xinput)
            || (bin_dir(root).join("vise_core.dll").is_file()
                && bin_dir(root).join("vise-bundle.json").is_file()))
}

fn is_reshade_preset_bytes(bytes: &[u8]) -> bool {
    let text = String::from_utf8_lossy(&bytes[..bytes.len().min(65536)]);
    text.contains("Techniques=") || text.contains("PreprocessorDefinitions=")
}

/// Ensure `[ADDON]` `LoadFromDllMain=...` in `<root>/bin/ReShade.ini` lists `addon_name`
/// whenever `bin/ReShade.ini` already exists.
pub fn ensure_reshade_addon_entry(root: &Path, addon_name: &str) -> Result<bool> {
    let ini = inside(root, Path::new("bin/ReShade.ini"))?;
    if !ini.is_file() {
        return Ok(false);
    }
    let raw = fs::read_to_string(&ini)?;
    let Some(out) = updated_addon_entry(&raw, addon_name) else {
        return Ok(false);
    };
    atomic(&ini, out.as_bytes())?;
    Ok(true)
}

fn updated_addon_entry(raw: &str, addon_name: &str) -> Option<String> {
    let mut lines: Vec<String> = raw.lines().map(ToOwned::to_owned).collect();
    let mut in_addon = false;
    let mut addon_header_idx: Option<usize> = None;
    let mut load_line_idx: Option<usize> = None;

    for (idx, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_addon = trimmed.eq_ignore_ascii_case("[ADDON]");
            if in_addon {
                addon_header_idx = Some(idx);
            }
            continue;
        }
        if in_addon
            && let Some((k, _)) = trimmed.split_once('=')
            && k.trim().eq_ignore_ascii_case("LoadFromDllMain")
        {
            load_line_idx = Some(idx);
            break;
        }
    }

    if let Some(idx) = load_line_idx {
        let (_, val) = lines[idx].split_once('=').unwrap_or(("", ""));
        let mut items: Vec<String> = val
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if items.iter().any(|s| s.eq_ignore_ascii_case(addon_name)) {
            return None;
        }
        items.push(addon_name.to_string());
        lines[idx] = format!("LoadFromDllMain={}", items.join(","));
    } else if let Some(h_idx) = addon_header_idx {
        lines.insert(h_idx + 1, format!("LoadFromDllMain={addon_name}"));
    } else {
        if !lines.is_empty() && !lines.last().unwrap().is_empty() {
            lines.push(String::new());
        }
        lines.push("[ADDON]".into());
        lines.push(format!("LoadFromDllMain={addon_name}"));
    }

    let mut out = lines.join("\n");
    out.push('\n');
    Some(out)
}

fn sanitize_slug(raw: &str) -> String {
    let mut slug = String::new();
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
            slug.push(ch);
        } else if ch.is_whitespace() || ch == '.' {
            if !slug.ends_with('-') {
                slug.push('-');
            }
        }
    }
    let trimmed = slug.trim_matches(['-', '_', '.']).to_string();
    if trimmed.is_empty() || safe_name(&trimmed).is_err() {
        "stream-pack".to_string()
    } else {
        trimmed.chars().take(64).collect()
    }
}

fn check_duplicate_asi_elsewhere(root: &Path, asi_name: &str) -> Result<()> {
    for dir in [root_mods(root), bin_mods(root)] {
        if !dir.is_dir() {
            continue;
        }
        if let Ok(entries) = fs::read_dir(&dir) {
            for e in entries.flatten() {
                if e.file_name()
                    .to_string_lossy()
                    .eq_ignore_ascii_case(asi_name)
                {
                    bail!(
                        "'{asi_name}' is already installed in '{}'. Remove or disable the existing copy first so it is not loaded twice.",
                        dir.file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_default()
                    );
                }
            }
        }
    }
    Ok(())
}

use super::transaction::{Transaction, digest};
use sha2::{Digest, Sha256};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    New,
    Replace,
    Identical,
}

#[derive(Debug)]
pub struct Target {
    pub rel: PathBuf,
    pub change: Change,
    prior: Option<String>,
    via_bundle: bool,
    staged: Option<(PathBuf, String)>,
}

/// The selected files are frozen before confirmation. Nothing in a live mod
/// directory is changed until the validated plan is committed.
#[derive(Debug)]
pub struct ImportPlan {
    pub summary: ImportSummary,
    pub files: Vec<Target>,
    pub includes_reshade: bool,
    root: PathBuf,
    stage: tempfile::TempDir,
    keys: BTreeSet<String>,
    addons: Vec<String>,
    bundle: Option<vise::Bundle>,
    toggle_state: Vec<(PathBuf, bool)>,
    vise_state: Vec<(PathBuf, Option<String>)>,
}

impl ImportPlan {
    fn new(root: &Path) -> Result<Self> {
        Ok(Self {
            root: root.to_owned(),
            includes_reshade: false,
            stage: tempfile::Builder::new()
                .prefix(".mod-stage-")
                .tempdir_in(root)?,
            keys: BTreeSet::new(),
            files: vec![],
            addons: vec![],
            bundle: None,
            toggle_state: vec![],
            vise_state: vec![],
            summary: ImportSummary::default(),
        })
    }

    fn add(&mut self, rel: &Path, staged: Option<(PathBuf, String)>) -> Result<()> {
        let rel = safe_rel_path(rel)?;
        let key = rel.to_string_lossy().replace('\\', "/").to_lowercase();
        ensure!(
            self.keys.insert(key),
            "Duplicate destination: {}",
            rel.display()
        );
        let prior = digest(&inside(&self.root, &rel)?)?;
        let change = match (&prior, &staged) {
            (None, _) => Change::New,
            (Some(a), Some((_, b))) if a == b => Change::Identical,
            _ => Change::Replace,
        };
        self.files.push(Target {
            rel,
            prior,
            change,
            staged,
            via_bundle: false,
        });
        Ok(())
    }

    // Resolve after companion routing. A toggle moves the entry point, not its settings.
    fn preserve_disabled(&mut self, summary: &mut ImportSummary) -> Result<()> {
        for f in self.files.iter_mut().filter(|f| !f.via_bundle) {
            let orig = f.rel.to_string_lossy().replace('\\', "/");
            let key = orig.to_lowercase();
            let ext = key.rsplit('.').next().unwrap_or_default();
            let parts: Vec<_> = orig.split('/').collect();
            ensure!(
                !key.starts_with("bin/scripts/disabled/")
                    && !key.starts_with("bin/plugins/.disabled/")
                    && !key.starts_with("bin/mods/stream/.disabled/")
                    && !key.starts_with("bin/reshade-presets/.disabled/")
                    && !(key.starts_with("mods/") && key.ends_with(".disabled")),
                "Reserved disabled destination: {orig}"
            );
            let (live, off, dest) = if key.starts_with("bin/mods/stream/") {
                let live = Path::new("bin/mods/stream").join(parts[3]);
                let base = Path::new("bin/mods/stream/.disabled");
                (live, base.join(parts[3]), base.join(parts[3..].join("/")))
            } else {
                let off = if key.starts_with("bin/scripts/") && matches!(ext, "lua" | "luau") {
                    Path::new("bin/scripts/disabled").join(parts[2..].join("/"))
                } else if key.starts_with("bin/plugins/") && ext == "asi" {
                    Path::new("bin/plugins/.disabled").join(parts[2..].join("/"))
                } else if key.starts_with("bin/reshade-presets/") && ext == "ini" {
                    Path::new("bin/reshade-presets/.disabled").join(parts[2..].join("/"))
                } else if (key.starts_with("mods/") && matches!(ext, "dll" | "asi"))
                    || (parts.len() == 2
                        && key.starts_with("bin/")
                        && matches!(ext, "addon" | "addon64"))
                    || matches!(key.as_str(), "bin/dxgi.dll" | "bin/d3d12.dll")
                {
                    PathBuf::from(format!("{orig}.disabled"))
                } else {
                    continue;
                };
                (f.rel.clone(), off.clone(), off)
            };
            let disabled = inside(&self.root, &off)?.try_exists()?;
            ensure!(
                !disabled || !inside(&self.root, &live)?.try_exists()?,
                "Both enabled and disabled copies exist: {orig}"
            );
            self.toggle_state.push((off, disabled));
            if !disabled {
                continue;
            }
            self.toggle_state.push((live, false));
            let placed = dest.to_string_lossy().replace('\\', "/");
            ensure!(
                self.keys.insert(placed.to_lowercase()),
                "Duplicate destination: {placed}"
            );
            f.prior = digest(&inside(&self.root, &dest)?)?;
            f.change = match (&f.prior, &f.staged) {
                (None, _) => Change::New,
                (Some(a), Some((_, b))) if a == b => Change::Identical,
                _ => Change::Replace,
            };
            f.rel = dest;
            if matches!(ext, "addon" | "addon64") {
                self.addons
                    .retain(|v| !v.eq_ignore_ascii_case(parts.last().unwrap()));
            }
            for item in summary.installed.iter_mut().filter(|v| v.dest_rel == orig) {
                item.dest_rel = placed.clone();
                item.enabled = false;
                summary.warnings.push(format!("Keeping disabled: {orig}"));
            }
        }
        Ok(())
    }

    // Include generated ReShade.ini changes in the preview and conflict check.
    fn stage_addon_config(&mut self) -> Result<()> {
        if self.addons.is_empty() {
            return Ok(());
        }
        let rel = Path::new("bin/ReShade.ini");
        let ini = inside(&self.root, rel)?;
        let index = self
            .files
            .iter()
            .position(|f| f.rel.as_os_str().eq_ignore_ascii_case(rel.as_os_str()));
        let source = if let Some(i) = index {
            &self.files[i]
                .staged
                .as_ref()
                .context("Duplicate ReShade configuration")?
                .0
        } else if ini.is_file() {
            &ini
        } else {
            return Ok(());
        };
        no_link(source)?;
        let mut contents = fs::read_to_string(source)?;
        let original = format!("{:x}", Sha256::digest(contents.as_bytes()));
        for addon in &self.addons {
            if let Some(updated) = updated_addon_entry(&contents, addon) {
                contents = updated;
            }
        }
        let hash = format!("{:x}", Sha256::digest(contents.as_bytes()));
        if hash == original {
            return Ok(());
        }
        let staged = self.stage.path().join("addon-config");
        fs::write(&staged, contents)?;
        if let Some(i) = index {
            let f = &mut self.files[i];
            f.change = match &f.prior {
                Some(h) if *h == hash => Change::Identical,
                Some(_) => Change::Replace,
                None => Change::New,
            };
            f.staged = Some((staged, hash));
        } else {
            self.add(rel, Some((staged, hash)))?;
            ensure!(
                self.files.last().unwrap().prior.as_ref() == Some(&original),
                "Destination changed: ReShade.ini"
            );
        }
        Ok(())
    }

    pub fn install(mut self, cfg: &LmbConfig) -> Result<ImportSummary> {
        let root = &self.root;
        let (_, backup) = Transaction::run(root, |tx| {
            for (rel, exists) in &self.toggle_state {
                ensure!(
                    inside(root, rel)?.try_exists()? == *exists,
                    "Destination changed: {}",
                    rel.display()
                );
            }
            for (rel, prior) in &self.vise_state {
                ensure!(
                    digest(&inside(root, rel)?)? == *prior,
                    "Destination changed: {}",
                    rel.display()
                );
            }
            if let Some(bundle) = &self.bundle {
                ensure!(
                    self.files
                        .iter()
                        .filter(|f| f.via_bundle)
                        .map(|f| &f.rel)
                        .eq(bundle.targets(root)?.iter()),
                    "Destination changed: VISE"
                );
            }
            for f in &self.files {
                let dst = inside(root, &f.rel)?;
                reject_if_inside_game_dir(&dst, cfg)?;
                ensure!(
                    digest(&dst)? == f.prior,
                    "Destination changed: {}",
                    f.rel.display()
                );
                if let Some((p, hash)) = &f.staged {
                    ensure!(
                        super::sha256_file_hex(p)? == *hash,
                        "Staging file changed: {}",
                        f.rel.display()
                    );
                }
            }
            for f in &self.files {
                if !f.via_bundle
                    && let Some((path, _)) = &f.staged
                    && f.change != Change::Identical
                {
                    tx.write(&f.rel, &fs::read(path)?)?;
                }
            }
            if let Some(bundle) = self.bundle.take() {
                bundle.install(root, cfg, tx)?;
            }
            Ok(())
        })?;
        self.summary.backup = backup;
        Ok(self.summary)
    }
}

fn write_routed_file(
    _root: &Path,
    rel_dest: &Path,
    bytes: &[u8],
    guard: &mut ImportPlan,
) -> Result<String> {
    let path = guard.stage.path().join(guard.files.len().to_string());
    fs::write(&path, bytes)?;
    guard.add(
        rel_dest,
        Some((path, format!("{:x}", Sha256::digest(bytes)))),
    )?;
    Ok(rel_dest.to_string_lossy().replace('\\', "/"))
}

fn route_dxgi_bytes(
    root: &Path,
    bytes: &[u8],
    guard: &mut ImportPlan,
    summary: &mut ImportSummary,
) -> Result<()> {
    let info = pe::validate_x64_dll_bytes(bytes)?;
    let dxgi_dst = inside(root, Path::new("bin/dxgi.dll"))?;
    let d3d12_dst = inside(root, Path::new("bin/d3d12.dll"))?;

    if info.identity == pe::ProxyIdentity::ReShade {
        guard.includes_reshade = true;
        let dxgi_off = inside(root, Path::new("bin/dxgi.dll.disabled"))?;
        let d3d12_off = inside(root, Path::new("bin/d3d12.dll.disabled"))?;
        let alias = pe::is_reshade_dll(&d3d12_dst) || pe::is_reshade_dll(&d3d12_off);
        if !alias
            && (!dxgi_dst.try_exists()? || pe::is_reshade_dll(&dxgi_dst))
            && (!dxgi_off.try_exists()? || pe::is_reshade_dll(&dxgi_off))
        {
            let rel = write_routed_file(root, Path::new("bin/dxgi.dll"), bytes, guard)?;
            summary.installed.push(InstalledItem {
                name: "dxgi.dll".into(),
                kind: ModKind::ProxyDll,
                dest_rel: rel,
                enabled: true,
            });
            return Ok(());
        }
        // bin/dxgi.dll is occupied by a non-ReShade proxy (e.g., OptiScaler):
        // install ReShade cleanly as safe alias `bin/d3d12.dll`!
        ensure!(
            (!d3d12_dst.try_exists()? || pe::is_reshade_dll(&d3d12_dst))
                && (!d3d12_off.try_exists()? || pe::is_reshade_dll(&d3d12_off)),
            "Both bin\\dxgi.dll and bin\\d3d12.dll are already occupied by other proxies"
        );
        let rel = write_routed_file(root, Path::new("bin/d3d12.dll"), bytes, guard)?;
        summary.warnings.push(
            "bin\\dxgi.dll is already in use — installed ReShade as safe alias bin\\d3d12.dll"
                .into(),
        );
        summary.installed.push(InstalledItem {
            name: "d3d12.dll".into(),
            kind: ModKind::ProxyDll,
            dest_rel: rel,
            enabled: true,
        });
        return Ok(());
    }

    // Non-ReShade dxgi.dll (e.g., OptiScaler): refuse to silently overwrite an existing proxy
    ensure!(
        !dxgi_dst.try_exists()?
            && !pe::is_reshade_dll(&inside(root, Path::new("bin/dxgi.dll.disabled"))?),
        "bin\\dxgi.dll already exists. Disable or move ReShade to d3d12.dll before installing another dxgi.dll proxy."
    );
    let rel = write_routed_file(root, Path::new("bin/dxgi.dll"), bytes, guard)?;
    summary.installed.push(InstalledItem {
        name: "dxgi.dll".into(),
        kind: ModKind::ProxyDll,
        dest_rel: rel,
        enabled: true,
    });
    Ok(())
}

fn route_single_file_bytes(
    root: &Path,
    file_name: &str,
    bytes: &[u8],
    vise_active: bool,
    from_multi_archive: bool,
    guard: &mut ImportPlan,
    summary: &mut ImportSummary,
) -> Result<Option<PathBuf>> {
    safe_name(file_name)?;
    let lower = file_name.to_ascii_lowercase();
    let ext = Path::new(file_name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    if is_installer_ext(&ext) {
        if from_multi_archive {
            summary.warnings.push(format!(
                "Skipped installer '{file_name}' (never auto-executed for safety)"
            ));
            return Ok(None);
        }
        bail!(
            "Refusing to install executable/script '{file_name}'. Extract or inspect third-party installers manually."
        );
    }

    // Special case: duplicate ViceHook.dll or xinput1_4.dll inside a multi-mod archive when VISE is active
    if from_multi_archive && vise_active && (lower == "vicehook.dll" || lower == "xinput1_4.dll") {
        summary.warnings.push(format!(
            "Skipped bundled '{file_name}' because VISE already provides built-in ViceHook compatibility"
        ));
        return Ok(None);
    }

    if lower == "dxgi.dll" {
        route_dxgi_bytes(root, bytes, guard, summary)?;
        return Ok(Some(PathBuf::from("bin")));
    }

    if lower == "d3d12.dll" {
        let info = pe::validate_x64_dll_bytes(bytes)?;
        ensure!(
            info.identity == pe::ProxyIdentity::ReShade,
            "Only PE-verified ReShade d3d12.dll proxies may be installed to bin\\d3d12.dll"
        );
        guard.includes_reshade = true;
        let rel = write_routed_file(root, Path::new("bin/d3d12.dll"), bytes, guard)?;
        summary.installed.push(InstalledItem {
            name: "d3d12.dll".into(),
            kind: ModKind::ProxyDll,
            dest_rel: rel,
            enabled: true,
        });
        return Ok(Some(PathBuf::from("bin")));
    }

    if lower == "vicehook.dll" {
        pe::validate_x64_dll_bytes(bytes)?;
        if vise_active {
            bail!(
                "VISE already includes built-in ViceHook compatibility; drop your .asi plugins directly."
            );
        }
        let rel = write_routed_file(root, Path::new("mods/ViceHook.dll"), bytes, guard)?;
        summary.warnings.push(
            "Installed standalone ViceHook.dll to mods\\ (installing VISE is recommended for full compatibility)"
                .into(),
        );
        summary.installed.push(InstalledItem {
            name: "ViceHook.dll".into(),
            kind: ModKind::NativeDll,
            dest_rel: rel,
            enabled: true,
        });
        return Ok(Some(PathBuf::from("mods")));
    }

    if let Some(reason) = protected_engine_reason(file_name) {
        bail!("{reason} ('{file_name}')");
    }

    match ext.as_str() {
        "luau" | "lua" => {
            let dest_rel = PathBuf::from("bin/scripts").join(file_name);
            let rel = write_routed_file(root, &dest_rel, bytes, guard)?;
            if !vise_active {
                summary.needs_vise_hint = true;
            }
            summary.installed.push(InstalledItem {
                name: file_name.to_string(),
                kind: ModKind::LuauScript,
                dest_rel: rel,
                enabled: true,
            });
            Ok(Some(PathBuf::from("bin/scripts")))
        }
        "asi" => {
            pe::validate_x64_dll_bytes(bytes)?;
            check_duplicate_asi_elsewhere(root, file_name)?;
            let dest_rel = PathBuf::from("bin/plugins").join(file_name);
            let rel = write_routed_file(root, &dest_rel, bytes, guard)?;
            if !vise_active {
                summary.needs_vise_hint = true;
            }
            summary.installed.push(InstalledItem {
                name: file_name.to_string(),
                kind: ModKind::AsiPlugin,
                dest_rel: rel,
                enabled: true,
            });
            Ok(Some(PathBuf::from("bin/plugins")))
        }
        "addon64" | "addon" => {
            pe::validate_x64_dll_bytes(bytes)?;
            let dest_rel = PathBuf::from("bin").join(file_name);
            let rel = write_routed_file(root, &dest_rel, bytes, guard)?;
            guard.addons.push(file_name.to_owned());
            summary.installed.push(InstalledItem {
                name: file_name.to_string(),
                kind: ModKind::VisualAddon,
                dest_rel: rel,
                enabled: true,
            });
            Ok(Some(PathBuf::from("bin")))
        }
        "dll" => {
            pe::validate_x64_dll_bytes(bytes)?;
            let dest_rel = PathBuf::from("mods").join(file_name);
            let rel = write_routed_file(root, &dest_rel, bytes, guard)?;
            summary.installed.push(InstalledItem {
                name: file_name.to_string(),
                kind: ModKind::NativeDll,
                dest_rel: rel,
                enabled: true,
            });
            Ok(Some(PathBuf::from("mods")))
        }
        "ini" if is_reshade_preset_bytes(bytes) => {
            let dest_rel = PathBuf::from("bin/reshade-presets").join(file_name);
            let rel = write_routed_file(root, &dest_rel, bytes, guard)?;
            summary.installed.push(InstalledItem {
                name: file_name.to_string(),
                kind: ModKind::VisualAddon,
                dest_rel: rel,
                enabled: true,
            });
            Ok(Some(PathBuf::from("bin/reshade-presets")))
        }
        other if is_stream_ext(other) => {
            let dest_rel = PathBuf::from("bin/mods/stream").join(file_name);
            let rel = write_routed_file(root, &dest_rel, bytes, guard)?;
            if !vise_active {
                summary.needs_vise_hint = true;
            }
            summary.installed.push(InstalledItem {
                name: file_name.to_string(),
                kind: ModKind::StreamAsset,
                dest_rel: rel,
                enabled: true,
            });
            Ok(Some(PathBuf::from("bin/mods/stream")))
        }
        _ => {
            if from_multi_archive {
                Ok(None)
            } else {
                bail!(
                    "Unsupported file type '{file_name}'. Drop .zip, .luau, .lua, .asi, .dll, .addon64, ReShade preset .ini, or RAGE9 stream assets."
                );
            }
        }
    }
}

// Prefer an exact stem. Only infer a different name when the destination is unique.
fn companion_dir(files: &[Target], name: &str) -> Result<Option<PathBuf>> {
    let source = Path::new(name);
    let stem = source.file_stem().context("Invalid companion filename")?;
    let mut exact = BTreeSet::new();
    let mut dirs = BTreeSet::new();
    for file in files {
        let p = &file.rel;
        if file.via_bundle {
            continue;
        }
        let ext = p.extension().unwrap_or_default().to_ascii_lowercase();
        if !matches!(
            ext.to_str(),
            Some("lua" | "luau" | "asi" | "dll" | "addon" | "addon64")
        ) {
            continue;
        }
        let Some(dir) = p.parent() else { continue };
        if p.file_stem().is_some_and(|s| s.eq_ignore_ascii_case(stem)) {
            exact.insert(dir);
        }
        dirs.insert(dir);
    }
    if !exact.is_empty() {
        dirs = exact;
    } else if source
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("txt"))
    {
        return Ok(None);
    }
    ensure!(
        dirs.len() <= 1,
        "Ambiguous configuration {name}. Place it in the matching mod folder."
    );
    Ok(dirs.first().map(|p| p.to_path_buf()))
}

fn route_structured_entries(
    root: &Path,
    pack_label: &str,
    entries: &[(PathBuf, Vec<u8>)],
    vise_active: bool,
    guard: &mut ImportPlan,
    summary: &mut ImportSummary,
) -> Result<()> {
    // 1. Optional single wrapper directory unwrap (skip if top dir is a known mod subtree)
    let mut top_dirs = BTreeSet::new();
    let mut all_have_top = !entries.is_empty();
    for (rel, _) in entries {
        let mut comps = rel.components();
        match (comps.next(), comps.next()) {
            (Some(Component::Normal(first)), Some(_)) => {
                top_dirs.insert(first.to_string_lossy().into_owned());
            }
            _ => all_have_top = false,
        }
    }
    let strip_top = if all_have_top && top_dirs.len() == 1 {
        let cand = top_dirs.into_iter().next().unwrap();
        let lower = cand.to_ascii_lowercase();
        let keep = matches!(
            lower.as_str(),
            "scripts"
                | "plugins"
                | "mods"
                | "lib"
                | "reshade-presets"
                | "common"
                | "platform"
                | "g"
                | "update"
        );
        (!keep).then_some(cand)
    } else {
        None
    };

    let mut normalized: Vec<(PathBuf, &[u8])> = Vec::with_capacity(entries.len());
    for (rel, data) in entries {
        let mut cur = rel.as_path();
        if let Some(top) = &strip_top
            && let Ok(stripped) = cur.strip_prefix(top)
        {
            cur = stripped;
        }
        if let Ok(stripped) = cur.strip_prefix("bin") {
            cur = stripped;
        }
        if cur.as_os_str().is_empty() {
            continue;
        }
        normalized.push((safe_rel_path(cur)?, data));
    }

    // Count loose stream assets to decide whether to group them in `bin/mods/stream/<pack-slug>/`
    let loose_stream_count = normalized
        .iter()
        .filter(|(p, _)| {
            p.components().count() == 1
                && p.extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(is_stream_ext)
        })
        .count();
    let pack_slug = sanitize_slug(pack_label);

    let start = guard.files.len();
    let mut deferred_companions: Vec<(PathBuf, &[u8])> = Vec::new();
    let mut stream_pack_added = false;

    for (rel, data) in &normalized {
        let parts: Vec<String> = rel
            .components()
            .filter_map(|c| match c {
                Component::Normal(os) => Some(os.to_string_lossy().into_owned()),
                _ => None,
            })
            .collect();
        if parts.is_empty() {
            continue;
        }
        let first_lower = parts[0].to_ascii_lowercase();
        let file_name = parts.last().unwrap();
        let ext = Path::new(file_name)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();

        if is_installer_ext(&ext) {
            summary.warnings.push(format!(
                "Skipped installer '{file_name}' inside '{pack_label}' (never auto-executed for safety)"
            ));
            continue;
        }

        // Skip duplicate ViceHook.dll / xinput1_4.dll inside multi-file zips when VISE is active
        if vise_active
            && (file_name.eq_ignore_ascii_case("vicehook.dll")
                || file_name.eq_ignore_ascii_case("xinput1_4.dll"))
        {
            summary.warnings.push(format!(
                "Skipped bundled '{file_name}' from '{pack_label}' (VISE provides built-in ViceHook support)"
            ));
            continue;
        }

        // Check protected engine files anywhere inside archive
        if !file_name.eq_ignore_ascii_case("dxgi.dll")
            && !file_name.eq_ignore_ascii_case("d3d12.dll")
            && let Some(reason) = protected_engine_reason(file_name)
        {
            bail!("{reason} ('{file_name}' inside '{pack_label}')");
        }

        // Recognized subtrees
        if first_lower == "scripts" && parts.len() >= 2 {
            let dest_rel = PathBuf::from("bin").join(rel);
            let placed = write_routed_file(root, &dest_rel, data, guard)?;
            if matches!(ext.as_str(), "luau" | "lua") {
                if !vise_active {
                    summary.needs_vise_hint = true;
                }
                summary.installed.push(InstalledItem {
                    name: file_name.clone(),
                    kind: ModKind::LuauScript,
                    dest_rel: placed,
                    enabled: true,
                });
            }
            continue;
        }
        if first_lower == "lib" && parts.len() >= 2 && matches!(ext.as_str(), "luau" | "lua") {
            let dest_rel = PathBuf::from("bin/scripts").join(rel);
            let placed = write_routed_file(root, &dest_rel, data, guard)?;
            if !vise_active {
                summary.needs_vise_hint = true;
            }
            summary.installed.push(InstalledItem {
                name: format!("lib/{file_name}"),
                kind: ModKind::LuauScript,
                dest_rel: placed,
                enabled: true,
            });
            continue;
        }
        if first_lower == "plugins" && parts.len() >= 2 {
            if ext == "asi" {
                pe::validate_x64_dll_bytes(data)?;
                check_duplicate_asi_elsewhere(root, file_name)?;
            }
            let dest_rel = PathBuf::from("bin").join(rel);
            let placed = write_routed_file(root, &dest_rel, data, guard)?;
            if ext == "asi" {
                if !vise_active {
                    summary.needs_vise_hint = true;
                }
                summary.installed.push(InstalledItem {
                    name: file_name.clone(),
                    kind: ModKind::AsiPlugin,
                    dest_rel: placed,
                    enabled: true,
                });
            }
            continue;
        }
        if first_lower == "reshade-presets" && parts.len() >= 2 {
            let dest_rel = PathBuf::from("bin").join(rel);
            let placed = write_routed_file(root, &dest_rel, data, guard)?;
            summary.installed.push(InstalledItem {
                name: file_name.clone(),
                kind: ModKind::VisualAddon,
                dest_rel: placed,
                enabled: true,
            });
            continue;
        }
        if VFS_MOUNTS.contains(&first_lower.as_str()) && parts.len() >= 2 {
            let dest_rel = PathBuf::from("bin/mods").join(rel);
            let placed = write_routed_file(root, &dest_rel, data, guard)?;
            if !vise_active {
                summary.needs_vise_hint = true;
            }
            if !stream_pack_added {
                summary.installed.push(InstalledItem {
                    name: parts[0].clone(),
                    kind: ModKind::StreamAsset,
                    dest_rel: placed,
                    enabled: true,
                });
                stream_pack_added = true;
            }
            continue;
        }
        if first_lower == "mods" && parts.len() >= 2 {
            let second_lower = parts[1].to_ascii_lowercase();
            if second_lower == "stream" || VFS_MOUNTS.contains(&second_lower.as_str()) {
                let dest_rel = PathBuf::from("bin").join(rel);
                let placed = write_routed_file(root, &dest_rel, data, guard)?;
                if !vise_active {
                    summary.needs_vise_hint = true;
                }
                if !stream_pack_added {
                    summary.installed.push(InstalledItem {
                        name: pack_slug.clone(),
                        kind: ModKind::StreamAsset,
                        dest_rel: placed,
                        enabled: true,
                    });
                    stream_pack_added = true;
                }
            } else {
                // `<root>/mods/<rest>` native DLL / mod subtree
                if matches!(ext.as_str(), "dll" | "asi") {
                    pe::validate_x64_dll_bytes(data)?;
                }
                let placed = write_routed_file(root, rel, data, guard)?;
                if matches!(ext.as_str(), "dll" | "asi") {
                    summary.installed.push(InstalledItem {
                        name: file_name.clone(),
                        kind: if ext == "asi" {
                            ModKind::AsiPlugin
                        } else {
                            ModKind::NativeDll
                        },
                        dest_rel: placed,
                        enabled: true,
                    });
                }
            }
            continue;
        }

        // Flat / root-level files inside the archive or folder
        if parts.len() == 1 {
            if is_stream_ext(&ext) && loose_stream_count > 1 {
                let dest_rel = PathBuf::from("bin/mods/stream")
                    .join(&pack_slug)
                    .join(file_name);
                let placed = write_routed_file(root, &dest_rel, data, guard)?;
                if !vise_active {
                    summary.needs_vise_hint = true;
                }
                if !stream_pack_added {
                    summary.installed.push(InstalledItem {
                        name: pack_slug.clone(),
                        kind: ModKind::StreamAsset,
                        dest_rel: placed,
                        enabled: true,
                    });
                    stream_pack_added = true;
                }
                continue;
            }
            if is_companion_ext(&ext) && !(ext == "ini" && is_reshade_preset_bytes(data)) {
                deferred_companions.push((rel.clone(), data));
                continue;
            }
            route_single_file_bytes(root, file_name, data, vise_active, true, guard, summary)?;
            continue;
        }

        // Nested files in an unrecognized folder: if stream assets, route under `bin/mods/stream/<pack-slug>/...`
        if is_stream_ext(&ext) {
            let dest_rel = PathBuf::from("bin/mods/stream").join(&pack_slug).join(rel);
            let placed = write_routed_file(root, &dest_rel, data, guard)?;
            if !vise_active {
                summary.needs_vise_hint = true;
            }
            if !stream_pack_added {
                summary.installed.push(InstalledItem {
                    name: pack_slug.clone(),
                    kind: ModKind::StreamAsset,
                    dest_rel: placed,
                    enabled: true,
                });
                stream_pack_added = true;
            }
        } else if is_companion_ext(&ext) {
            deferred_companions.push((rel.clone(), data));
        } else {
            summary
                .warnings
                .push(format!("Skipped unsupported file: {}", rel.display()));
        }
    }

    let end = guard.files.len();
    for (rel, data) in deferred_companions {
        let Some(name) = rel.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if let Some(dir) = companion_dir(&guard.files[start..end], name)? {
            write_routed_file(root, &dir.join(&rel), data, guard)?;
        } else {
            summary
                .warnings
                .push(format!("Skipped unmatched companion {name}"));
        }
    }
    Ok(())
}

fn read_zip_entries(zip_path: &Path) -> Result<Vec<(PathBuf, Vec<u8>)>> {
    let f = fs::File::open(zip_path)?;
    let mut archive = zip::ZipArchive::new(f).context("Invalid or corrupt .zip archive")?;
    ensure!(
        archive.len() <= MAX_MOD_ZIP_ENTRIES,
        "Archive contains too many files ({} > {MAX_MOD_ZIP_ENTRIES})",
        archive.len()
    );
    let mut total = 0u64;
    let mut entries = Vec::new();
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        ensure!(
            !entry
                .unix_mode()
                .is_some_and(|m| (m & 0o170000) == 0o120000),
            "Refusing symlink inside .zip archive"
        );
        if !entry.is_file() {
            continue;
        }
        let rel = entry
            .enclosed_name()
            .context("Refusing unsafe path (Zip-Slip) inside .zip archive")?;
        let clean_rel = safe_rel_path(&rel)?;
        let size = entry.size();
        total = total.saturating_add(size);
        ensure!(
            total <= MAX_MOD_ZIP_EXTRACTED_BYTES,
            "Archive extracted size exceeds safety limit (2 GiB)"
        );
        let mut buf = Vec::with_capacity(size.min(4 << 20) as usize);
        let copied = (&mut entry).take(size + 1).read_to_end(&mut buf)?;
        ensure!(
            copied as u64 == size,
            "Corrupt or mismatched entry size in .zip archive"
        );
        entries.push((clean_rel, buf));
    }
    Ok(entries)
}

fn read_folder_entries(
    dir: &Path,
    base: &Path,
    out: &mut Vec<(PathBuf, Vec<u8>)>,
    total: &mut u64,
) -> Result<()> {
    no_link(dir)?;
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let p = entry.path();
        no_link(&p)?;
        let ft = entry.file_type()?;
        if ft.is_dir() {
            read_folder_entries(&p, base, out, total)?;
        } else if ft.is_file() {
            ensure!(
                out.len() < MAX_MOD_ZIP_ENTRIES,
                "Folder contains too many files"
            );
            let rel = safe_rel_path(p.strip_prefix(base)?)?;
            let len = entry.metadata()?.len();
            *total = total.saturating_add(len);
            ensure!(
                *total <= MAX_MOD_ZIP_EXTRACTED_BYTES,
                "Folder exceeds safety size limit"
            );
            out.push((rel, fs::read(&p)?));
        }
    }
    Ok(())
}

/// Smart Auto-Router entry point for dropped or selected mod files, folders, and `.zip` archives.
pub fn import_paths(root: &Path, paths: &[PathBuf], cfg: &LmbConfig) -> Result<ImportSummary> {
    prepare_import(root, paths, cfg)?.install(cfg)
}

pub fn prepare_import(root: &Path, paths: &[PathBuf], cfg: &LmbConfig) -> Result<ImportPlan> {
    ensure!(!paths.is_empty(), "No files selected to import");

    let mut summary = ImportSummary::default();
    let mut guard = ImportPlan::new(root)?;
    let mut vise_active = vise_is_active(root);

    // Split standalone companion configs so they co-locate with sibling mods in the same drop batch
    let mut primaries = Vec::new();
    let mut batch_companions = Vec::new();
    for p in paths {
        reject_if_inside_game_dir(p, cfg)?;
        clean(p)?;
        no_link(p)?;
        let md =
            fs::symlink_metadata(p).with_context(|| format!("Cannot read '{}'", p.display()))?;
        if md.is_file()
            && let Some(ext) = p.extension().and_then(|e| e.to_str())
            && is_companion_ext(ext)
        {
            // Keep ReShade preset .ini in primaries so standalone preset drop works directly
            if ext.eq_ignore_ascii_case("ini")
                && let Ok(b) = fs::read(p)
                && is_reshade_preset_bytes(&b)
            {
                primaries.push(p.clone());
                continue;
            }
            batch_companions.push(p.clone());
            continue;
        }
        primaries.push(p.clone());
    }

    // Resolve bundled VISE first, irrespective of the order in the file picker.
    primaries.sort_by_cached_key(|p| {
        !(p.extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("zip"))
            && vise::is_vise_bundle_zip(p))
    });
    for p in &primaries {
        let md = fs::symlink_metadata(p)?;
        if md.is_dir() {
            ensure!(
                !root.canonicalize()?.starts_with(p.canonicalize()?),
                "Cannot import the launcher directory or a parent folder"
            );
            let label = p.file_name().and_then(|n| n.to_str()).unwrap_or("mod-pack");
            safe_name(label)?;
            let mut entries = Vec::new();
            let mut total = 0u64;
            read_folder_entries(p, p, &mut entries, &mut total)?;
            route_structured_entries(root, label, &entries, vise_active, &mut guard, &mut summary)?;
            continue;
        }

        let name = p
            .file_name()
            .and_then(|n| n.to_str())
            .context("Invalid mod filename")?;
        safe_name(name)?;
        let ext = p
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();

        if ext == "zip" {
            if vise::is_vise_bundle_zip(p) {
                ensure!(guard.bundle.is_none(), "Only one VISE bundle per import");
                let res = vise::prepare_bundle(
                    root,
                    &crate::read(p, vise::MAX_VISE_ZIP_BYTES as u64)?,
                    None,
                )?;
                for rel in res.targets(root)? {
                    let path = res.staged_path(&rel)?;
                    let hash = super::sha256_file_hex(&path)?;
                    guard.add(&rel, Some((path, hash)))?;
                    guard.files.last_mut().unwrap().via_bundle = true;
                }
                summary.warnings.push(
                    "VISE manages loader settings and input compatibility during installation."
                        .into(),
                );
                summary.vise_installed_version = Some(res.version.clone());
                summary.installed.push(InstalledItem {
                    name: format!("VISE v{}", res.version),
                    kind: ModKind::Trainer,
                    dest_rel: "bin/xinput1_4.dll".into(),
                    enabled: true,
                });
                for rel in [
                    "bin/vise.ini",
                    "bin/vise-install-state.json",
                    "bin/xinput1_4.dll.off",
                    "bin/plugins/vise-mnk.asi",
                    "bin/plugins/.disabled/vise-mnk.asi",
                ] {
                    guard
                        .vise_state
                        .push((rel.into(), digest(&inside(root, Path::new(rel))?)?));
                }
                guard.bundle = Some(res);
                vise_active = true;
                continue;
            }
            let pack_label = p.file_stem().and_then(|s| s.to_str()).unwrap_or("mod-pack");
            let entries = read_zip_entries(p)?;
            route_structured_entries(
                root,
                pack_label,
                &entries,
                vise_active,
                &mut guard,
                &mut summary,
            )?;
            continue;
        }

        let bytes = fs::read(p)?;
        route_single_file_bytes(
            root,
            name,
            &bytes,
            vise_active,
            false,
            &mut guard,
            &mut summary,
        )?;
    }

    let end = guard.files.len();
    for cp in &batch_companions {
        let name = cp
            .file_name()
            .and_then(|n| n.to_str())
            .context("Invalid companion filename")?;
        safe_name(name)?;
        if let Some(dir) = companion_dir(&guard.files[..end], name)? {
            write_routed_file(root, &dir.join(name), &fs::read(cp)?, &mut guard)?;
        } else if primaries.is_empty() {
            bail!(
                "Standalone config file '{name}' must be dropped together with its mod (or be a ReShade preset .ini)"
            );
        } else {
            summary
                .warnings
                .push(format!("Skipped unmatched companion {name}"));
        }
    }

    // Touch dirs list helper usage so no unused warnings on platforms
    let _ = (bin_scripts, bin_plugins, bin_stream, bin_reshade_presets);

    ensure!(
        !summary.installed.is_empty() || !summary.warnings.is_empty(),
        "No supported mod files found in the selected items"
    );

    guard.preserve_disabled(&mut summary)?;
    guard.stage_addon_config()?;
    if guard.bundle.is_some() {
        summary.needs_vise_hint = false;
    }
    guard.summary = summary;
    Ok(guard)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Write};

    #[test]
    fn minc_transaction_restores_replaced_files_and_removes_created_files() -> Result<()> {
        let d = tempfile::tempdir()?;
        let root = d.path();
        fs::create_dir_all(root.join("bin/scripts"))?;
        fs::write(root.join("bin/scripts/one.lua"), b"old")?;
        let outcome: Result<_> = Transaction::run(root, |tx| -> Result<()> {
            tx.write(Path::new("bin/scripts/one.lua"), b"new")?;
            tx.write(Path::new("bin/scripts/extra/new.lua"), b"new")?;
            bail!("late error")
        });
        assert!(outcome.is_err());
        assert_eq!(fs::read(root.join("bin/scripts/one.lua"))?, b"old");
        assert!(!root.join("bin/scripts/extra").exists());
        let src = root.join("one.lua");
        fs::write(&src, b"new")?;
        let cfg = LmbConfig::default();
        let prepare = || prepare_import(root, std::slice::from_ref(&src), &cfg);
        let pending = prepare()?;
        assert_eq!(pending.files[0].change, Change::Replace);
        fs::write(root.join("bin/scripts/one.lua"), b"user")?;
        assert!(pending.install(&cfg).is_err());
        let applied = prepare()?.install(&cfg)?;
        assert_eq!(
            fs::read(applied.backup.unwrap().join("bin/scripts/one.lua"))?,
            b"user"
        );
        assert_eq!(prepare()?.files[0].change, Change::Identical);
        assert!(prepare_import(root, &[src.clone(), src], &cfg).is_err());
        Ok(())
    }
    #[test]
    fn minc_late_vise_failure_restores_foreign_proxy_and_script() -> Result<()> {
        let d = tempfile::tempdir()?;
        let root = d.path();
        let zip = root.join("vise.zip");
        let cfg = LmbConfig::default();
        fs::write(&zip, vise::build_synthetic_vise_zip("1.0", false))?;
        fs::create_dir_all(root.join("bin/scripts"))?;
        fs::write(root.join("bin/xinput1_4.dll"), b"foreign")?;
        // Existing non-UTF8 INI fails the post-install settings update after proxy promotion.
        fs::write(root.join("bin/vise.ini"), [0xff])?;
        fs::write(root.join("bin/scripts/demo.lua"), b"old")?;
        let script = root.join("demo.lua");
        fs::write(&script, b"changed")?;
        let plan = prepare_import(root, &[zip, script], &cfg)?;
        assert!(plan.install(&cfg).is_err());
        assert_eq!(fs::read(root.join("bin/xinput1_4.dll"))?, b"foreign");
        assert_eq!(fs::read(root.join("bin/scripts/demo.lua"))?, b"old");
        assert!(!root.join("bin/xinput1_4.dll.pre-vise.bak").exists());
        assert!(!root.join("bin/vise_core.dll").exists());
        Ok(())
    }

    #[test]
    fn minc_vise_preview_integrity_and_batch_failure() -> Result<()> {
        let d = tempfile::tempdir()?;
        let root = d.path();
        let zip = root.join("VISE.zip");
        let cfg = LmbConfig::default();
        fs::write(&zip, vise::build_synthetic_vise_zip("1.0", false))?;
        let script = root.join("demo.lua");
        fs::write(&script, b"changed")?;
        fs::create_dir_all(root.join("bin/scripts"))?;
        fs::write(root.join("bin/scripts/demo.lua"), b"old")?;
        let bad = root.join("bad.rar");
        fs::write(&bad, b"")?;
        assert!(import_paths(root, &[script.clone(), bad], &cfg).is_err());
        let plan = prepare_import(root, &[zip.clone(), script.clone()], &cfg)?;
        let first = plan.files.iter().find(|f| f.via_bundle).unwrap();
        fs::write(&first.staged.as_ref().unwrap().0, b"changed")?;
        assert!(plan.install(&cfg).is_err());
        assert_eq!(fs::read(root.join("bin/scripts/demo.lua"))?, b"old");
        assert!(!root.join("bin/xinput1_4.dll").exists());
        let installed = import_paths(root, &[zip, script], &cfg)?;
        assert!(installed.vise_installed_version.is_some());
        assert!(root.join("bin/xinput1_4.dll").is_file());
        Ok(())
    }

    #[test]
    fn minc_nested_script_and_companions() -> Result<()> {
        let d = tempfile::tempdir()?;
        let root = d.path().join("install");
        let pack = d.path().join("pack");
        fs::create_dir_all(&root)?;
        fs::create_dir_all(pack.join("scripts/inner"))?;
        fs::write(pack.join("scripts/inner/demo.lua"), b"print(1)")?;
        fs::write(pack.join("settings.cfg"), b"yes")?;
        fs::create_dir_all(pack.join("config/inner"))?;
        fs::write(pack.join("config/inner/a.toml"), b"a=2")?;
        let cfg = LmbConfig::default();
        let toml = d.path().join("options.toml");
        fs::write(&toml, b"a=1")?;
        let plan = prepare_import(&root, &[pack.clone(), toml], &cfg)?;
        assert!(!root.join("bin").exists());
        plan.install(&cfg)?;
        assert_eq!(
            fs::read(root.join("bin/scripts/inner/settings.cfg"))?,
            b"yes"
        );
        assert_eq!(
            fs::read(root.join("bin/scripts/inner/options.toml"))?,
            b"a=1"
        );
        assert_eq!(
            fs::read(root.join("bin/scripts/inner/config/inner/a.toml"))?,
            b"a=2"
        );
        for enabled in [true, false] {
            if !enabled {
                fs::write(pack.join("scripts/inner/demo.lua"), b"print(2)")?;
                let plan = prepare_import(&root, std::slice::from_ref(&pack), &cfg)?;
                assert!(!plan.summary.installed[0].enabled);
                assert!(plan.files.iter().any(|f| f.change == Change::Replace));
                assert!(plan.install(&cfg)?.backup.is_some());
                assert!(!root.join("bin/scripts/inner/demo.lua").exists());
                assert_eq!(
                    fs::read(root.join("bin/scripts/disabled/inner/demo.lua"))?,
                    b"print(2)"
                );
            }
            let inv = crate::mods::inventory::scan(&root, &cfg, None);
            assert_eq!(inv.mods.len(), 1);
            assert_eq!(inv.mods[0].enabled, enabled);
            crate::mods::inventory::toggle_mod(&root, &inv.mods[0])?;
        }
        assert!(root.join("bin/scripts/inner/demo.lua").is_file());
        fs::write(pack.join("scripts/other.lua"), b"")?;
        assert!(prepare_import(&root, &[pack], &cfg).is_err());
        Ok(())
    }

    #[test]
    fn minc_disabled_updates_and_preview_races() -> Result<()> {
        let d = tempfile::tempdir()?;
        let root = d.path().join("install");
        let cfg = LmbConfig::default();
        fs::create_dir_all(root.join("bin"))?;
        fs::write(root.join("bin/ReShade.ini"), b"[GENERAL]")?;
        for (file, live, off) in [
            ("x.asi", "bin/plugins/x.asi", "bin/plugins/.disabled/x.asi"),
            ("x.dll", "mods/x.dll", "mods/x.dll.disabled"),
            ("x.addon64", "bin/x.addon64", "bin/x.addon64.disabled"),
        ] {
            let src = d.path().join(file);
            let bytes = pe::synthetic_pe(0x8664, true, b"v2");
            fs::write(&src, &bytes)?;
            let disabled = root.join(off);
            fs::create_dir_all(disabled.parent().unwrap())?;
            fs::write(&disabled, b"v1")?;
            let stale = prepare_import(&root, std::slice::from_ref(&src), &cfg)?;
            fs::rename(&disabled, root.join(live))?;
            assert!(stale.install(&cfg).is_err());
            fs::rename(root.join(live), &disabled)?;
            let plan = prepare_import(&root, &[src], &cfg)?;
            assert_eq!(plan.files.len(), 1);
            assert!(!plan.summary.installed[0].enabled);
            plan.install(&cfg)?;
            assert!(!root.join(live).exists());
            assert_eq!(fs::read(&disabled)?, bytes);
            fs::write(root.join(live), b"twin")?;
            assert!(prepare_import(&root, &[d.path().join(file)], &cfg).is_err());
        }
        let pack = d.path().join("pack");
        fs::create_dir_all(pack.join("mods/stream/demo"))?;
        fs::write(pack.join("mods/stream/demo/new.ytd"), b"new")?;
        fs::create_dir_all(root.join("bin/mods/stream/.disabled/demo"))?;
        import_paths(&root, &[pack], &cfg)?;
        assert!(!root.join("bin/mods/stream/demo").exists());
        assert!(
            root.join("bin/mods/stream/.disabled/demo/new.ytd")
                .is_file()
        );
        Ok(())
    }

    #[test]
    fn router_handles_all_mod_types_and_companions() -> Result<()> {
        let d = tempfile::tempdir()?;
        let root = d.path().join("install");
        let drop_dir = d.path().join("drop");
        fs::create_dir_all(root.join("bin"))?;
        fs::create_dir_all(&drop_dir)?;
        fs::write(
            root.join("bin/ReShade.ini"),
            "[GENERAL]\nPerformanceMode=0\n",
        )?;

        let cfg = LmbConfig::default();

        // 1. Luau script + companion .ini
        let luau = drop_dir.join("sprint.luau");
        let luau_ini = drop_dir.join("sprint.ini");
        fs::write(&luau, b"print('sprint')")?;
        fs::write(&luau_ini, b"speed=2\n")?;
        let s1 = import_paths(&root, &[luau, luau_ini], &cfg)?;
        assert!(root.join("bin/scripts/sprint.luau").is_file());
        assert!(root.join("bin/scripts/sprint.ini").is_file());
        assert!(s1.needs_vise_hint);

        // 2. x64 ASI plugin
        let asi = drop_dir.join("overkill.asi");
        fs::write(&asi, pe::synthetic_pe(0x8664, true, b"overkill"))?;
        import_paths(&root, &[asi], &cfg)?;
        assert!(root.join("bin/plugins/overkill.asi").is_file());

        // 3. Standalone x64 DLL -> <root>/mods/
        let dll = drop_dir.join("villain_fps.dll");
        fs::write(&dll, pe::synthetic_pe(0x8664, true, b"fps"))?;
        import_paths(&root, &[dll], &cfg)?;
        assert!(root.join("mods/villain_fps.dll").is_file());

        // 4. ReShade .addon64 -> bin/ + patches ReShade.ini [ADDON]
        let addon = drop_dir.join("hdr-larp.addon64");
        fs::write(&addon, pe::synthetic_pe(0x8664, true, b"renodx"))?;
        let preview = prepare_import(&root, std::slice::from_ref(&addon), &cfg)?;
        assert!(
            preview
                .files
                .iter()
                .any(|f| f.rel == Path::new("bin/ReShade.ini") && f.change == Change::Replace)
        );
        preview.install(&cfg)?;
        let again = prepare_import(&root, &[addon], &cfg)?;
        assert_eq!(again.files.len(), 1);
        assert_eq!(again.files[0].change, Change::Identical);
        assert!(again.install(&cfg)?.backup.is_none());
        assert!(root.join("bin/hdr-larp.addon64").is_file());
        let rs_ini = fs::read_to_string(root.join("bin/ReShade.ini"))?;
        assert!(rs_ini.contains("[ADDON]"));
        assert!(rs_ini.contains("LoadFromDllMain=hdr-larp.addon64"));

        // 5. ReShade preset .ini -> bin/reshade-presets/
        let preset = drop_dir.join("lightroom.ini");
        fs::write(&preset, b"Techniques=Lightroom@Lightroom.fx\n")?;
        import_paths(&root, &[preset], &cfg)?;
        assert!(root.join("bin/reshade-presets/lightroom.ini").is_file());

        // 6. Stream asset -> bin/mods/stream/
        let ztd = drop_dir.join("custom_car.ztd");
        fs::write(&ztd, b"RAGE9STREAM")?;
        import_paths(&root, &[ztd], &cfg)?;
        assert!(root.join("bin/mods/stream/custom_car.ztd").is_file());

        // 7. ReShade dxgi.dll when dxgi.dll is occupied by OptiScaler -> installs as d3d12.dll alias!
        fs::write(
            root.join("bin/dxgi.dll"),
            pe::synthetic_pe(0x8664, true, b"OptiScaler"),
        )?;
        let rs_dxgi = drop_dir.join("dxgi.dll");
        fs::write(&rs_dxgi, pe::synthetic_reshade_dll())?;
        let s_rs = import_paths(&root, &[rs_dxgi], &cfg)?;
        assert!(root.join("bin/d3d12.dll").is_file());
        assert!(s_rs.warnings.iter().any(|w| w.contains("d3d12.dll")));

        // 8. VISE Runner Bundle ZIP auto-delegates to vise installer
        let vise_zip = drop_dir.join("VISE-Runner-Bundle-0.8.0-windows-x64.zip");
        fs::write(&vise_zip, vise::build_synthetic_vise_zip("0.8.0", false))?;
        let s_vise = import_paths(&root, &[vise_zip], &cfg)?;
        assert_eq!(s_vise.vise_installed_version.as_deref(), Some("0.8.0"));
        assert!(root.join("bin/xinput1_4.dll").is_file());
        Ok(())
    }

    #[test]
    fn router_rejects_protected_x86_zipslip_game_dir_and_installers() -> Result<()> {
        let d = tempfile::tempdir()?;
        let root = d.path().join("install");
        let game_dir = d.path().join("game");
        let drop_dir = d.path().join("drop");
        fs::create_dir_all(root.join("bin"))?;
        fs::create_dir_all(&game_dir)?;
        fs::create_dir_all(&drop_dir)?;

        let mut cfg = LmbConfig::default();
        cfg.meta.game_dir = game_dir.to_string_lossy().into_owned();

        // Reject path inside game_dir
        let in_game = game_dir.join("cool.luau");
        fs::write(&in_game, b"hi")?;
        assert!(import_paths(&root, &[in_game], &cfg).is_err());

        // Reject 32-bit x86 DLL
        let x86 = drop_dir.join("old32.dll");
        fs::write(&x86, pe::synthetic_pe(0x014C, true, b"x86"))?;
        assert!(format!("{:#}", import_paths(&root, &[x86], &cfg).unwrap_err()).contains("32-bit"));

        // Reject protected engine files
        for name in ["SDL3.dll", "D3D12Core.dll", "nvngx_dlss.dll", "larp.exe"] {
            let p = drop_dir.join(name);
            fs::write(&p, pe::synthetic_pe(0x8664, true, b"bad"))?;
            assert!(
                import_paths(&root, &[p], &cfg).is_err(),
                "{name} should fail"
            );
        }

        // Reject Zip-Slip archive
        let slip = drop_dir.join("evil.zip");
        {
            let mut buf = Cursor::new(Vec::new());
            let mut zw = zip::ZipWriter::new(&mut buf);
            let opts = zip::write::SimpleFileOptions::default();
            zw.start_file("../escape.luau", opts)?;
            zw.write_all(b"evil")?;
            zw.finish()?;
            fs::write(&slip, buf.into_inner())?;
        }
        assert!(import_paths(&root, &[slip], &cfg).is_err());

        // Multi-mod ZIP with .bat installer warns & skips .bat while installing valid .luau
        let multi = drop_dir.join("pack.zip");
        {
            let mut buf = Cursor::new(Vec::new());
            let mut zw = zip::ZipWriter::new(&mut buf);
            let opts = zip::write::SimpleFileOptions::default();
            zw.start_file("wrapper/Install.bat", opts)?;
            zw.write_all(b"@echo off\n")?;
            zw.start_file("wrapper/scripts/lib/helper.luau", opts)?;
            zw.write_all(b"return {}\n")?;
            zw.finish()?;
            fs::write(&multi, buf.into_inner())?;
        }
        let s = import_paths(&root, &[multi], &cfg)?;
        assert!(root.join("bin/scripts/lib/helper.luau").is_file());
        assert!(!root.join("Install.bat").exists());
        assert!(s.warnings.iter().any(|w| w.contains("Install.bat")));

        Ok(())
    }
}
