#![cfg_attr(not(windows), allow(dead_code))]
use anyhow::{Context, Result, bail, ensure};
use larp_launcher::{
    self as core, achievements, discover, frontier, large_pages, launch, mfg_unlocker, migrate,
    mods, nv_heap, pagefile, preflight, preset_library, report, saves, steam_shortcut as steam,
    store, updater,
};
use larp_settings::{
    legacy,
    lmb_config::{ADDON_ULTIMATE_EDITION, ADDON_VICE_CITY_PACK, LmbConfig},
};
use larp_settings_core::{
    pipeline::EffectivePipeline,
    presets::{self, BUILTIN_PRESETS, Preset},
    registry::{PresetScope, REGISTRY, SearchHit, SurfaceFilter, search_settings},
    toml::LmbDoc,
};
use larp_ui::{
    hits::{HitMap, Part},
    motion::Spring,
    primitives::{FramePacket, OutputSpec, Rect, SLOT_MIDDLE, Shape},
    raster::Image,
    text::TextSystem,
    theme::*,
    views::Painter,
};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, Instant, SystemTime},
};
mod achievements_view;
mod beer_rr;
#[cfg(windows)]
mod desktop;
pub(crate) mod controllers;
mod launching;
mod legacy_cache;
mod mods_view;
mod mod_review;
mod paint;
mod pictures;
use pictures::*;
mod rows;
pub mod smoke;
#[cfg(test)]
mod tests;
use achievements_view::AchievementFilter;
pub(crate) use launching::GameProcess;
use launching::{Fix, Launch, Outcome};
use mods_view::ModFilter;
use rows::{Kind, ROWS, Section};

const TABS: [&str; 9] = [
    "Home",
    "Graphics",
    "Display & HDR",
    "Controls",
    "Overlay & HUD",
    "Experimental",
    "Pre-Launch",
    "Mods",
    "Tools",
];
const PAGES: [Page; TABS.len()] = [
    Page::Home,
    Page::Graphics,
    Page::Display,
    Page::Controls,
    Page::Overlay,
    Page::Experimental,
    Page::PreLaunch,
    Page::Mods,
    Page::Tools,
];
const PLAY: u32 = 1;
const NEXT: u32 = 2;
const BROWSE: u32 = 3;
const BACK: u32 = 4;
const DONE: u32 = 5;
const STEAM: u32 = 7;
const REPORT: u32 = 8;
const HEAP: u32 = 9;
const PRESET: u32 = 10;
const NAV: u32 = 20;
const UNDO: u32 = 35;
const GAME: u32 = 39;
const PREV: u32 = 41;
const MORE: u32 = 42;
const ACCOUNT: u32 = 43;
const CONSENT: u32 = 46;
const CLEAN: u32 = 47;
const CONFIRM_CLEAN: u32 = 48;
const DEVELOPER: u32 = 49;
const DESKTOP: u32 = 53;
const INCLUDE_SAVE: u32 = 54;
const CACHE_PICK: u32 = 55;
const CACHE_RESET: u32 = 56;
const RAW_TOGGLE: u32 = 57;
const EXT_RELOAD: u32 = 60;
const EXT_KEEP: u32 = 61;
const MIG_DISMISS: u32 = 62;
const TREE_FIX: u32 = 63;
const QUAR_RESTORE: u32 = 64;
const UPDATE_APPLY: u32 = 65;
const UPDATE_OPEN: u32 = 66;
const CANCEL: u32 = 67;
const CACHE_OPEN: u32 = 68;
const CACHE_CLEAR: u32 = 69;
const LOGS: u32 = 70;
const LMB_FILE: u32 = 71;
const OVERRIDES: u32 = 72;
const SAVES: u32 = 73;
const HISTORY: u32 = 74;
const OVERLAY_PAGE: u32 = 75;
const SAVE_BACKUP: u32 = 76;
const SAVE_PICK: u32 = 77;
const SHADERS: u32 = 78;
const LAUNCH_DISMISS: u32 = 79;
const REPORT_REVEAL: u32 = 80;
const UPDATE_DISMISS: u32 = 81;
const OLD_CACHE: u32 = 82;
const HOME_MODS_PILL: u32 = 84;
const MOD_VISE_INSTALL: u32 = 85;
const MOD_VISE_ROLLBACK: u32 = 86;
const MOD_VISE_MASTER: u32 = 87;
const MOD_VISE_MENU: u32 = 88;
const MOD_VISE_ZIP: u32 = 89;
const MOD_ADD: u32 = 90;
const MOD_OPEN_ROOT: u32 = 91;
const MOD_CLEAN_LAUNCH: u32 = 92;
const MOD_FILTER_BASE: u32 = 93;
const ROW: u32 = 100;
const TITLE: u32 = 400;
const _: () = assert!(ROW + (REGISTRY.len() + larp_settings_core::registry::RAW_BLOCK_REGISTRY.len()) as u32 <= TITLE);
const RESTORE: u32 = 500;
const PAGE_SIZE: usize = 7;
const GUARD: u32 = 600;
const CRASH: u32 = 700;
const SAVE_SOURCE: u32 = 800;
const BACKUP: u32 = 850;
const MOD_FOLDER: u32 = 2090;
const MOD_ENABLE: u32 = 2091;
const MOD_DISABLE: u32 = 2092;
const MOD_CONFIRM: u32 = 2093;
const MOD_CANCEL: u32 = 2094;
const MOD_PREV: u32 = 2095;
const MOD_NEXT: u32 = 2096;
const MOD_BACKUP: u32 = 2097;
const MOD_ITEM_BASE: u32 = 10000;
const MOD_CONFLICT_FIX: u32 = 1_000_000;
const MOD_DIR_SCRIPTS: u32 = 1900;
const MOD_DIR_PLUGINS: u32 = 1901;
const MOD_DIR_STREAM: u32 = 1902;
const MOD_DIR_ROOT: u32 = 1903;
const HOME_ACHIEVEMENTS_PILL: u32 = 2000;
const TOOLS_ACHIEVEMENTS: u32 = 2001;
const ACH_FILTER_BASE: u32 = 2010;
const ACH_SET_ENABLED: u32 = 2020;
const ACH_SET_TOASTS: u32 = 2021;
const ACH_SET_SOUND: u32 = 2022;
const ACH_SET_VOLUME: u32 = 2023;
const ACH_SET_POSITION: u32 = 2024;
const ACH_SET_HIDE_SECRETS: u32 = 2025;
const ACH_SET_PROGRESS_TOASTS: u32 = 2026;
const ACH_IMPORT: u32 = 2030;
const ACH_RESET: u32 = 2031;
const UPDATE_CHECK: u32 = 2040;
const UPDATE_SKIP: u32 = 2042;
const UPDATE_ROLLBACK: u32 = 2043;
const SETTINGS_SEARCH: u32 = 2044;
const SETTINGS_SEARCH_CLEAR: u32 = 2045;
const SETTINGS_COMMON: u32 = 2088;
const SETTINGS_ALL: u32 = 2089;
const PRESET_IMPORT: u32 = 2046;
const PRESET_EXPORT: u32 = 2047;
const ALLOW_CUSTOM_EXE: u32 = 2048;
const CACHE_PORTABLE: u32 = 2049;
const HOME_DLC_ULTIMATE: u32 = 2050;
const HOME_DLC_VICE_CITY: u32 = 2051;
const LARGE_PAGES: u32 = 2052;
const POWER_SETTINGS: u32 = 2054;
const BEER_RR: u32 = 2055;
const PAGEFILE: u32 = 2056;
const PAGEFILE_SETTINGS: u32 = 2057;
const MFG_INSTALL: u32 = 2058;
const MFG_REMOVE: u32 = 2059;
const HEALTH_ROW: u32 = 2060;
const LIGHT_PAGE: u32 = 2070;
const LIGHT_FIRST: u32 = 2071;
const LIGHT_LAST: u32 = 2078;
const LIGHT_RESET: u32 = 2079;
const NR_FIRST: u32 = 2085;
const NR_LAST: u32 = 2087;
const BEER_RESTORE: u32 = 2083;
const LIGHT_HELP: u32 = 2084;
const LIGHT_KEYS: [&str; 4] = presets::LIGHT_KEYS;
const NR_LOOKS: [(&str, [u32; 4]); 3] = [
    ("Original", [100, 50, 50, 50]),
    ("Natural", [70, 40, 30, 40]),
    ("Enhanced", [100, 65, 60, 55]),
];

fn light_value(cfg: &LmbConfig, i: usize) -> i32 {
    let value = cfg.overrides.get(LIGHT_KEYS[i]).and_then(|v| v.parse::<i32>().ok()).unwrap_or(0);
    if i < 2 { value.clamp(0, 100) } else { value.clamp(-8, 8) }
}

fn adjust_light(cfg: &mut LmbConfig, id: u32) {
    let i = ((id - LIGHT_FIRST) / 2) as usize;
    let (step, min, max) = if i < 2 { (10, 0, 100) } else { (1, -8, 8) };
    let delta = if (id - LIGHT_FIRST) % 2 == 0 { -step } else { step };
    let v = (light_value(cfg, i) + delta).clamp(min, max);
    if v == 0 {
        cfg.overrides.remove(LIGHT_KEYS[i]);
    } else {
        cfg.overrides.insert(LIGHT_KEYS[i].into(), v.to_string());
    }
}

const DIAG_PAGE: u32 = 2061;
const DIAG_FIRST: u32 = 2360;
const DIAG_LAST: u32 = DIAG_FIRST + 5;
const DIAG_ALL: u32 = 2067;
const DIAG_NONE: u32 = 2068;
const DIAG_EXPORT: u32 = 2069;

fn diagnostic_flags(cfg: &LmbConfig) -> [bool; 6] {
    let [perf, nr, reset, queues] = frontier::DIAGNOSTIC_KEYS.map(|key| cfg.overrides.get(key).is_some_and(|v| v == "1"));
    [perf, nr, reset, queues, cfg.graphics.minc_drive_trace == "on", cfg.graphics.minc_pad_trace == "on"]
}

// Read only the end of the log, even after long sessions. Ignore incomplete writes.
fn latest_performance(root: &Path) -> Option<String> {
    use std::io::{Read, Seek, SeekFrom};
    let mut file = fs::File::open(core::inside(root, Path::new("logs/play.log.err")).ok()?).ok()?;
    let offset = file.metadata().ok()?.len().saturating_sub(65536);
    file.seek(SeekFrom::Start(offset)).ok()?;
    let mut buf = Vec::new();
    file.take(65536).read_to_end(&mut buf).ok()?;
    let log = String::from_utf8_lossy(&buf);
    let (complete, _) = log.rsplit_once('\n')?;
    let (_, fields) = complete.rsplit_once("V9 perf ")?;
    let line = fields.lines().next()?;
    let metric = |name: &str| {
        line.split_whitespace().find_map(|s| s.strip_prefix(name))
            .filter(|s| s.parse::<f64>().is_ok_and(|n| n.is_finite() && n >= 0.0))
            .unwrap_or("--")
    };
    let mut sample = format!("Last sample    FPS {}    1% low {}    VRAM {} / {} MiB    Shared {} MiB",
        metric("fps="), metric("low1_fps="), metric("used_mib="), metric("budget_mib="), metric("shared_mib="));
    if let Some((_, rr)) = complete.rsplit_once("V9 rr ") {
        let fields = rr.lines().next().unwrap_or_default();
        let val = |key: &str| fields.split_whitespace().find_map(|s| s.strip_prefix(key)?.parse::<u64>().ok());
        if let (Some(seq), Some(calls), Some(resets), Some(total), Some(raw), Some(misses)) = (
            val("seq="), val("evaluated="), val("resets="), val("verdicts="), val("raw="), val("mismatches="),
        ) && metric("seq=").parse::<u64>() == Ok(seq) {
            let rate = if total == 0 { "--".into() } else { format!("{:.1}%", 100.0 * raw as f64 / total as f64) };
            sample.push_str(&format!("\nRR calls {}    History resets {}    Beer RR {}    Stamp mismatches {}", calls, resets, rate, misses));
        }
    }
    Some(sample)
}

fn export_diagnostics(root: &Path) -> Result<PathBuf> {
    use std::io::{BufRead, BufReader, Write};
    let source = core::inside(root, Path::new("logs/play.log.err"))?;
    let input = fs::File::open(&source).context("No session log yet. Enable diagnostics and play first.")?;
    let dir = core::inside(root, Path::new("logs"))?;
    let mut tmp = tempfile::NamedTempFile::new_in(&dir)?;
    let mut archive = zip::ZipWriter::new(tmp.as_file_mut());
    archive.start_file("play.log.err", zip::write::SimpleFileOptions::default())?;
    let mut found = false;
    let mut line = Vec::new();
    let mut reader = BufReader::new(input);
    while reader.read_until(b'\n', &mut line)? > 0 {
        let text = String::from_utf8_lossy(&line);
        if ["pad buttons ", "controller route ", "controller input policy ", "controller backend changed ", "V9 drive ", "V9 slab ", "V9 xefg ", "V9 memory ", "host submit cumulative timings", "host: slow submission ",
            "vram_minute_summary ", "card memory, the system's count:", "vram trim: tier ", "V9 perf ", "V9 dlss5 ", "V9 queues ", "V9 rr ", "V9 rrgpu ", "LARP_RR_RAW_ARM ", "LARP_RR_RAW_POOL ", "adaptive memory ", "idle mip trim", "V9 reset sample", "V9 reset trace armed"]
            .iter().any(|tag| text.contains(tag)) {
            found = true;
            archive.write_all(&line)?;
        } else if ["driving telemetry {", "the card's time by what ran (LARP_CARD_TIMES)",
                    "XeSS frame generation:", "DLSS scale change", "times between presents over"]
            .iter().any(|tag| text.contains(tag)) {
            if text.contains("the card's time by what ran (LARP_CARD_TIMES)") {
                found = true;
            }
            archive.write_all(&line)?;
        }
        line.clear();
    }
    ensure!(found, "No diagnostic samples in the last session. Enable recording and play first.");
    archive.finish()?;
    let path = dir.join(format!("LMB-V9-Diagnostics-{}.zip", core::nonce()));
    tmp.persist_noclobber(&path)?;
    Ok(path)
}

const MFG_DOWNLOAD: u32 = 2080;
const ACH_ITEM_BASE: u32 = 2100;
const CHOICE: u32 = 2700;
const TEMPLATE: u32 = 3000;
const RELEASES: &str = "https://github.com/larp-more-better/larp-more-better/releases";

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Page {
    Setup(u8),
    Home,
    Graphics,
    Display,
    Controls,
    Mods,
    Tools,
    Achievements,
    Shader,
    Saves,
    Snapshots,
    Pictures,
    Lighting,
    Diagnostics,
    Overlay,
    Experimental,
    PreLaunch,
    Launching,
    Crash,
}
impl Page {
    fn tab(self) -> Option<usize> {
        match self {
            Self::Achievements => Self::Home.tab(),
            Self::Pictures => Self::Graphics.tab(),
            Self::Shader | Self::Saves | Self::Snapshots | Self::Lighting | Self::Diagnostics => Self::Tools.tab(),
            page => PAGES.iter().position(|candidate| *candidate == page),
        }
    }
    fn section(self) -> Option<Section> {
        Some(match self {
            Self::Graphics => Section::Core,
            Self::Display => Section::Display,
            Self::Controls => Section::Controls,
            Self::Overlay => Section::Overlay,
            Self::Experimental => Section::Advanced,
            Self::PreLaunch => Section::PreLaunch,
            _ => return None,
        })
    }
    fn list(self) -> bool {
        self.section().is_some()
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Item {
    Head(Section),
    Row(usize),
    Preset(usize),
    Choice(usize, usize),
    Guard(usize),
    MfgUnlocker,
}
#[derive(Debug, PartialEq)]
pub enum Action {
    None,
    Play,
    Pick,
    PickCache,
    PickSave,
    PickModFiles,
    PickModFolder,
    PickViseZip,
    PickPresetImport,
    PickMfgUnlocker,
    Reveal(PathBuf),
    Open(PathBuf),
    Draft(String),
    DeveloperMode,
    PagefileSettings,
    PowerSettings,
    Hide,
    Restore,
    Restart(PathBuf),
    Quit,
}
#[derive(Clone, Debug)]
pub enum Input {
    Move(f32, f32),
    Down(f32, f32),
    Up(f32, f32),
    Wheel(f32),
    Key(u32),
    Char(char),
    Search,
    Pad(u16),
    DropFiles(Vec<PathBuf>),
}
#[derive(Clone, Debug, PartialEq, Eq)]
enum LargePageNotice {
    EnabledNeedsSignOut,
    GrantedRebootAndRunAsAdmin,
    Canceled,
    Error(String),
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum InputMode {
    Pointer,
    Keyboard,
    Gamepad,
}
#[derive(Debug)]
enum Job {
    Cleaned(u64),
    Steam,
    Report(PathBuf),
    PerformanceZip(PathBuf),
    Heap(nv_heap::Record, Option<String>),
    LargePages(Result<large_pages::EnableOutcome, String>),
    Pagefile(Result<pagefile::FixOutcome, String>),
    Updated(updater::UpdateApplyReport),
    Cache(u64),
    CacheMoved { dst: PathBuf, bytes: u64 },
    OldCache(u64),
    Imported(saves::ImportResult),
    Backup(Option<PathBuf>),
    ViseInstalled(mods::ViseInstallResult),
    ViseChecked(mods::ViseReleaseInfo),
    ViseRolledBack(String),
    ModsPrepared(Box<mods::router::ImportPlan>),
    ModsImported(Box<mod_review::Review>),
    MfgDownloaded(mfg_unlocker::DownloadedUnlocker),
    AchievementsImported(achievements::ImportResult),
}
struct Task {
    worker: std::thread::JoinHandle<Result<Job>>,
    label: &'static str,
    progress: Arc<AtomicUsize>,
    update_progress: Option<Arc<std::sync::Mutex<updater::UpdateProgress>>>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum UpdateCheckState {
    #[default]
    Idle,
    Checking,
    UpToDate(String),
    Available(String),
    Skipped(String),
    Failed(String),
}
struct HeapReading {
    dir: PathBuf,
    gpu: String,
    driver: String,
    leaf: String,
    target: u32,
    value: Option<u32>,
}
impl HeapReading {
    fn record(self) -> Result<nv_heap::Record> {
        nv_heap::Record::observe(
            &self.dir,
            &self.gpu,
            &self.driver,
            &self.leaf,
            Some(self.target),
            self.value,
        )
    }
}
pub(crate) type Http = Arc<dyn updater::HttpClient + Send + Sync>;
type Stamp = Option<(SystemTime, u64)>;
pub(crate) struct Banner {
    text: String,
    buttons: Vec<(u32, &'static str)>,
    alert: bool,
}
pub struct AppState {
    root: PathBuf,
    art: PathBuf,
    smoke: bool,
    pub game: Option<PathBuf>,
    titles: Vec<PathBuf>,
    release: Option<discover::Release>,
    version: String,
    pub(crate) hw: discover::Hardware,
    banner: Option<String>,
    cfg: LmbConfig,
    settings: LmbDoc,
    settings_fingerprint: String,
    pipeline: EffectivePipeline,
    pad_status: Vec<String>,
    pub(crate) launcher_pad: String,
    vram_sample: Option<launch::vram::Sample>,
    vram: Option<launch::vram::Forecast>,
    presets: Vec<Preset>,
    preset_open: bool,
    open_choice: Option<usize>,
    preset_notice: Option<String>,
    pictures: PictureManager,
    game_running: bool,
    next_game_probe: Instant,
    saved: LmbConfig,
    stamp: Stamp,
    pending: Option<Instant>,
    note: String,
    save_error: Option<String>,
    external: bool,
    guardrails: Vec<frontier::Guardrail>,
    migration: Option<migrate::MigrationReport>,
    quarantine: Option<migrate::ShaderQuarantineNotice>,
    local_app_data: Option<PathBuf>,
    update_notice: Option<String>,
    health: Option<preflight::HealthReport>,
    health_job: Option<std::thread::JoinHandle<Result<preflight::HealthReport>>>,
    carry_job: Option<frontier::CarryJob>,
    update: Option<updater::ReleaseInfo>,
    update_job: Option<std::thread::JoinHandle<Result<updater::UpdateStatus>>>,
    update_check_state: UpdateCheckState,
    update_check_manual: bool,
    rollback: Option<updater::RollbackInfo>,
    http: Http,
    page: Page,
    last_sample: Option<(Instant, Option<String>)>,
    focus: u32,
    down: Option<(u32, Part)>,
    hover: Option<u32>,
    pointer: Option<(f32, f32)>,
    mode: InputMode,
    scroll: f32,
    scroll_max: f32,
    detail_scroll: f32,
    detail_limit: f32,
    detail_view: Option<Rect>,
    detail_row: u32,
    raw_tweaks: bool,
    all_settings: bool,
    reveal: bool,
    typing: Option<(usize, String)>,
    settings_search: String,
    search_focused: bool,
    cache_bytes: u64,
    offset: usize,
    libraries: Vec<PathBuf>,
    steam: Vec<(PathBuf, u32)>,
    account: usize,
    installed: bool,
    first_steam: bool,
    close_steam: bool,
    include_save: bool,
    heap: Option<nv_heap::Record>,
    heap_status: String,
    large_pages: large_pages::LargePageStatus,
    large_pages_note: Option<LargePageNotice>,
    probe: Option<std::thread::JoinHandle<Result<HeapReading>>>,
    snapshots: Vec<store::SnapshotInfo>,
    save_sources: Vec<saves::SaveSource>,
    backups: Vec<PathBuf>,
    last_report: Option<PathBuf>,
    mod_inv: mods::ModInventory,
    mod_review: Option<Box<mod_review::Review>>,
    mod_filter: ModFilter,
    mod_selected: usize,
    mod_delete_arm: Option<(String, Instant)>,
    vise_latest: Option<mods::ViseReleaseInfo>,
    achievements: achievements::AchievementsSnapshot,
    ach_filter: AchievementFilter,
    ach_selected: usize,
    ach_reset_arm: Option<Instant>,
    developer_mode: Option<bool>,
    undo: Option<String>,
    message: String,
    until: f64,
    task: Option<Task>,
    cleanup: legacy_cache::Cleanup,
    after: Option<u32>,
    launch: Option<Launch>,
    launch_error: Option<String>,
    crash: Option<preflight::CrashDiagnosis>,
    pub hits: HitMap,
    displayed: larp_ui::primitives::Stamp,
    mask: u32,
    clock: Instant,
    pub packet: FramePacket,
    pub text: Option<TextSystem>,
    seq: u64,
    pub backdrop: Image,
    alternate: Option<Image>,
    pub home_bg: bool,
    pub bg_revision: u64,
    sources: Option<(Option<image::DynamicImage>, Option<image::DynamicImage>)>,
    custom_art: bool,
    logo_art: bool,
    pub live_resize: bool,
    resampled: bool,
    springs: std::collections::HashMap<u32, Spring>,
    pub animate: bool,
    pub os_reduce: bool,
}

#[cfg(not(windows))]
fn developer_mode() -> Option<bool> {
    None
}

#[cfg(windows)]
fn developer_mode() -> Option<bool> {
    use windows::{
        Win32::{
            Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS},
            System::Registry::*,
        },
        core::{PCWSTR, w},
    };
    let mut key = HKEY::default();
    let mut value = 0u32;
    let mut bytes = size_of::<u32>() as u32;
    unsafe {
        match RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            w!("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\AppModelUnlock"),
            None,
            KEY_QUERY_VALUE,
            &mut key,
        ) {
            ERROR_SUCCESS => {}
            ERROR_FILE_NOT_FOUND => return Some(false),
            _ => return None,
        }
        let status = RegGetValueW(
            key,
            PCWSTR::null(),
            w!("AllowDevelopmentWithoutDevLicense"),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut value).cast()),
            Some(&mut bytes),
        );
        let _ = RegCloseKey(key);
        match status {
            ERROR_FILE_NOT_FOUND => Some(false),
            ERROR_SUCCESS if bytes == 4 && value <= 1 => Some(value == 1),
            _ => None,
        }
    }
}

fn file_stamp(root: &Path) -> Stamp {
    let meta = fs::metadata(root.join("lmb.toml")).ok()?;
    Some((meta.modified().ok()?, meta.len()))
}

fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

impl AppState {
    pub fn refresh_developer_mode(&mut self) {
        self.developer_mode = developer_mode();
    }

    pub(crate) fn launcher_backend(&self) -> Option<&str> {
        (!self.game_running && self.launch.is_none()).then_some(&self.cfg.graphics.minc_pad_backend)
    }

    pub fn open(root: &Path, art: PathBuf, smoke: bool) -> Result<Self> {
        Self::open_with(root, art, smoke, Arc::new(updater::WinHttpClient))
    }

    pub(crate) fn open_with(root: &Path, art: PathBuf, smoke: bool, http: Http) -> Result<Self> {
        let real_root = legacy_cache::real_directory(root);
        let root = core::resolved_root(root)?;
        #[cfg(windows)]
        let (verified, probe) = match nv_heap::open(&root) {
            Ok((release, probe)) => (Ok(release), probe),
            Err(e) => (Err(e), None),
        };
        #[cfg(not(windows))]
        let verified = discover::verify(&root);
        let (release, banner) = match verified {
            Ok(r) => (Some(r), None),
            Err(e) => (None, Some(format!("Read only · {e:#}"))),
        };
        let version = release
            .as_ref()
            .map(|r| r.version.clone())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| updater::installed_version(&root));
        let (libraries, xbox) = if smoke {
            (vec![root.join("fake-steam")], Vec::new())
        } else {
            (discover::steam_roots(), discover::xbox_roots())
        };
        let titles = discover::auto_discover_titles(&root, &libraries, &xbox);
        let game = discover::game(&root, &libraries, &xbox);
        let steam = libraries
            .iter()
            .flat_map(|p| {
                steam::accounts(p)
                    .unwrap_or_default()
                    .into_iter()
                    .map(move |a| (p.clone(), a))
            })
            .collect();
        let hw = discover::hardware();
        let rollback = updater::available_rollback(&root);
        let presets = preset_library::discover(&root);
        let cfg = LmbConfig::default();
        let pipeline = frontier::effective_pipeline(&root, &cfg, &hw);
        let mut s = Self {
            pad_status: controllers::status(&root),
            launcher_pad: String::new(),
            vram_sample: launch::vram::previous(&root),
            vram: None,
            local_app_data: if smoke {
                Some(root.join("fixture-local"))
            } else {
                std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
            },
            root,
            art,
            smoke,
            game,
            titles,
            release,
            version,
            heap_status: if hw.vendor == Some(0x10de) {
                "NVIDIA driver profile unavailable for this build"
            } else {
                "Requires a supported NVIDIA graphics card"
            }
            .into(),
            hw,
            banner,
            cfg,
            settings: LmbDoc::new(),
            settings_fingerprint: String::new(),
            pipeline,
            presets,
            preset_open: false,
            open_choice: None,
            preset_notice: None,
            pictures: PictureManager::default(),
            game_running: false,
            next_game_probe: Instant::now(),
            saved: LmbConfig::default(),
            stamp: None,
            pending: None,
            note: String::new(),
            save_error: None,
            external: false,
            guardrails: vec![],
            migration: None,
            quarantine: None,
            update_notice: None,
            health: None,
            health_job: None,
            carry_job: None,
            update: None,
            update_job: None,
            update_check_state: UpdateCheckState::Idle,
            update_check_manual: false,
            rollback,
            http,
            page: Page::Home,
            last_sample: None,
            focus: PLAY,
            down: None,
            hover: None,
            pointer: None,
            mode: InputMode::Pointer,
            scroll: 0.,
            scroll_max: 0.,
            detail_scroll: 0.,
            detail_limit: 0.,
            detail_view: None,
            detail_row: 0,
            raw_tweaks: false,
            all_settings: false,
            reveal: false,
            typing: None,
            settings_search: String::new(),
            search_focused: false,
            cache_bytes: 0,
            offset: 0,
            libraries,
            steam,
            account: 0,
            installed: false,
            first_steam: false,
            close_steam: false,
            include_save: false,
            heap: None,
            large_pages: large_pages::detect_status(),
            large_pages_note: None,
            probe: None,
            snapshots: vec![],
            save_sources: vec![],
            backups: vec![],
            last_report: None,
            mod_inv: mods::ModInventory::default(),
            mod_review: None,
            mod_filter: ModFilter::All,
            mod_selected: 0,
            mod_delete_arm: None,
            vise_latest: None,
            achievements: achievements::AchievementsSnapshot::default(),
            ach_filter: AchievementFilter::All,
            ach_selected: 0,
            ach_reset_arm: None,
            developer_mode: developer_mode(),
            undo: None,
            message: String::new(),
            until: 0.,
            task: None,
            cleanup: Default::default(),
            after: None,
            launch: None,
            launch_error: None,
            crash: None,
            hits: HitMap::default(),
            displayed: Default::default(),
            mask: 0,
            clock: Instant::now(),
            packet: FramePacket::with_capacity(),
            text: Some(TextSystem::new()),
            seq: 0,
            backdrop: Image::new(0, 0),
            alternate: None,
            home_bg: false,
            bg_revision: 0,
            sources: None,
            custom_art: false,
            logo_art: false,
            live_resize: false,
            resampled: true,
            springs: Default::default(),
            animate: false,
            os_reduce: false,
        };
        s.check_game_owner();
        s.load_config();
        if s.writable() {
            if let Ok(restored) = mods::inventory::restore_stashed_proxies(&s.root)
                && !restored.is_empty()
            {
                s.log(&format!(
                    "Restored clean-session proxies on startup: {}",
                    restored.join(", ")
                ));
            }
            let _ = mods::ensure_mods_dirs(&s.root);
        }
        s.refresh_mods();
        s.refresh_achievements();
        if real_root
            && s.writable()
            && !smoke
            && let Some(r) = &s.release
        {
            s.cleanup.scan(s.root.clone(), r);
        }
        s.check_steam();
        s.passive_update_check(std::env::var_os(updater::EXTERNAL_UPDATER_VAR).as_deref());
        #[cfg(windows)]
        if !smoke
            && let Some(r) = &s.release
            && s.banner.is_none()
            && let Some(target) = nv_heap::target(s.hw.vendor, s.hw.dedicated_mib)
            && let Some(leaf) = r.exe.file_name().and_then(|n| n.to_str())
        {
            let leaf = leaf.to_owned();
            let gpu = s.hw.gpu.clone().unwrap_or("NVIDIA".into());
            let driver =
                s.hw.driver_version
                    .clone()
                    .unwrap_or_else(|| "unknown".into());
            match std::thread::Builder::new().spawn(move || {
                let dir = nv_heap::profile_dir().context("Cannot access NVIDIA profile folder")?;
                let v = probe.context("NVIDIA profile unavailable")?.query()?;
                Ok(HeapReading {
                    dir,
                    gpu,
                    driver,
                    leaf,
                    target,
                    value: v,
                })
            }) {
                Ok(p) => s.probe = Some(p),
                Err(e) => s.heap_status = format!("Cannot start NVIDIA profile check · {e}"),
            }
        }
        if !smoke && s.probe.is_none() {
            s.start_health();
        }
        Ok(s)
    }

    pub(crate) fn load_config(&mut self) {
        self.migration = None;
        self.quarantine = None;
        self.update_notice = None;
        let loaded = if self.writable() && self.release.as_ref().is_some_and(|r| r.is_v07) {
            migrate::migrate_if_needed_with_hardware(&self.root, Some(&self.hw)).map(
                |(cfg, report)| {
                    if report.migrated || report.tree_tess_carryover {
                        self.migration = Some(report);
                    }
                    cfg
                },
            )
        } else {
            store::load_lmb(&self.root)
        };
        match loaded {
            Ok(cfg) => {
                self.saved = cfg.clone();
                self.cfg = cfg;
            }
            Err(e) => {
                self.log(&format!("lmb.toml unavailable: {e:#}"));
                if self.banner.is_none() {
                    self.banner = Some(format!("Settings unavailable · {e:#}"));
                }
            }
        }
        self.stamp = file_stamp(&self.root);
        if self.writable()
            && let Some(r) = self.release.as_ref().filter(|r| r.is_v07)
        {
            match migrate::check_and_quarantine_shader_replace(&self.root, &r.version) {
                Ok(notice) => self.quarantine = notice,
                Err(e) => self.log(&format!("Shader check failed: {e:#}")),
            }
        }
        self.reconcile_shader_cache();
        let dir = PathBuf::from(self.cfg.meta.game_dir.trim());
        if dir.is_absolute()
            && let Some(exe) = discover::resolve_executable(&dir)
        {
            self.game = Some(exe);
        }
        self.recheck();
        let setup = self.writable() && self.game.is_some() && !self.cfg.meta.setup_done;
        self.goto(if setup { Page::Setup(1) } else { Page::Home });
    }

    fn reconcile_shader_cache(&mut self) {
        if !self.writable() || self.cfg != self.saved {
            return;
        }
        let Some(release) = self.release.as_ref().filter(|r| r.is_v07) else {
            return;
        };
        let outcome = frontier::reconcile_cache_epoch(
            &self.root,
            &mut self.cfg,
            frontier::ReleaseShaders::of(release),
            self.local_app_data.as_deref(),
        );
        self.update_notice = outcome.notice;
        if let Some(carry) = outcome.carry {
            self.start_catalog_carry(carry);
        }
        if outcome.changed {
            self.save_quietly("Shader cache version recorded");
        }
    }

    fn start_catalog_carry(&mut self, carry: frontier::CatalogCarry) {
        if self.carry_job.is_some() {
            return;
        }
        match carry.start() {
            Ok(job) => self.carry_job = Some(job),
            Err(e) => self.log(&format!("Pipeline catalog not carried: {e:#}")),
        }
    }

    fn stop_catalog_carry(&mut self) {
        if let Some(job) = self.carry_job.take() {
            let outcome = job.stop();
            self.settle_catalog_carry(outcome);
        }
    }

    fn poll_catalog_carry(&mut self) {
        if let Some(job) = self.carry_job.take() {
            let outcome = job.poll();
            self.settle_catalog_carry(outcome);
        }
    }

    fn settle_catalog_carry(
        &mut self,
        outcome: std::result::Result<Result<frontier::LaunchClaim>, frontier::CarryJob>,
    ) {
        match outcome {
            Err(running) => self.carry_job = Some(running),
            Ok(claim) => {
                if let Err(e) = claim.and_then(|claim| claim.carried) {
                    self.log(&format!("Pipeline catalog not carried: {e:#}"));
                }
            }
        }
    }

    fn carry_settled(&self) -> Result<()> {
        ensure!(
            self.carry_job.is_none(),
            "Wait for the shader cache carry-over to finish"
        );
        Ok(())
    }

    pub(crate) fn carry_status(&self) -> Option<String> {
        let job = self.carry_job.as_ref()?;
        Some(match job.percent() {
            Some(percent) => {
                format!("Carrying compiled pipelines into the new shader cache… {percent}%")
            }
            None => "Carrying compiled pipelines into the new shader cache…".into(),
        })
    }

    fn save_quietly(&mut self, summary: &str) {
        match store::save_lmb(&self.root, &self.cfg, summary) {
            Ok(_) => {
                self.saved = self.cfg.clone();
                self.stamp = file_stamp(&self.root);
            }
            Err(e) => {
                self.log(&format!("Could not save lmb.toml: {e:#}"));
                self.cfg = self.saved.clone();
            }
        }
    }

    fn acknowledge_update(&mut self) -> Result<()> {
        ensure!(self.writable(), "Read only");
        if let Some(release) = self.release.as_ref() {
            frontier::ReleaseShaders::of(release).acknowledge(&mut self.cfg);
            self.save_quietly("Update acknowledged");
        }
        self.update_notice = None;
        Ok(())
    }

    pub(crate) fn old_cache(&self) -> Option<PathBuf> {
        frontier::old_cache_dir(&self.root, &self.cfg, self.local_app_data.as_deref())
            .filter(|dir| dir.is_dir())
    }

    fn start_health(&mut self) {
        if self.smoke || self.health_job.is_some() {
            return;
        }
        let root = self.root.clone();
        let cfg = self.cfg.clone();
        let hw = self.hw.clone();
        let heap = self.heap.as_ref().and_then(|r| {
            r.last_read.or_else(|| {
                matches!(
                    r.state,
                    nv_heap::State::Offer
                        | nv_heap::State::Failed
                        | nv_heap::State::Declined
                        | nv_heap::State::Unknown
                )
                .then_some(512)
            })
        });
        let game_dir = self
            .game
            .as_ref()
            .and_then(|g| g.parent())
            .map(Path::to_path_buf);
        if let Ok(job) = std::thread::Builder::new().spawn(move || {
            preflight::run_health_checks(&root, &cfg, &hw, heap, game_dir.as_deref())
        }) {
            self.health_job = Some(job);
        }
    }

    fn passive_update_check(&mut self, external_updater: Option<&std::ffi::OsStr>) {
        if !self.smoke
            && self.cfg.updates.check_on_startup
            && self.cfg.ui.check_updates
            && self.release.is_some()
            && updater::startup_check_allowed(external_updater)
        {
            self.start_update_check(false);
        }
    }

    fn start_update_check(&mut self, manual: bool) {
        if self.update_job.is_some() {
            if manual {
                self.update_check_manual = true;
            }
            return;
        }
        let http = self.http.clone();
        let version = if self.version.trim().is_empty() {
            updater::installed_version(&self.root)
        } else {
            self.version.clone()
        };
        let channel = updater::UpdateChannel::parse(&self.cfg.updates.channel);
        let skipped = self.cfg.updates.skipped_version.clone();
        self.update_check_manual = manual;
        self.update_check_state = UpdateCheckState::Checking;
        if let Ok(job) = std::thread::Builder::new().spawn(move || {
            let opts = updater::UpdateCheckOptions {
                channel,
                skipped_version: (!skipped.trim().is_empty()).then_some(skipped.as_str()),
                ignore_skipped: manual,
            };
            updater::check_for_updates_with_options(
                &version,
                updater::DEFAULT_RELEASE_API,
                Some(updater::DEFAULT_FALLBACK_RELEASE_API),
                &opts,
                &*http,
            )
        }) {
            self.update_job = Some(job);
        } else {
            self.update_check_state =
                UpdateCheckState::Failed("Could not start update check".into());
        }
    }

    pub(crate) fn update_status_line(&self) -> String {
        match &self.update_check_state {
            UpdateCheckState::Idle => format!(
                "Installed {} · {}",
                updater::format_display_version(&self.version),
                updater::UpdateChannel::parse(&self.cfg.updates.channel).label()
            ),
            UpdateCheckState::Checking => "Checking for updates…".into(),
            UpdateCheckState::UpToDate(v) => format!("Up to date ({v})"),
            UpdateCheckState::Available(tag) => format!("Update available ({tag})"),
            UpdateCheckState::Skipped(msg) => msg.clone(),
            UpdateCheckState::Failed(_) => "Offline · update check unavailable".into(),
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }
    pub fn log(&self, message: &str) {
        launch::launcher_log(&self.root, message);
    }
    pub fn refresh_display(&mut self, hw: discover::Hardware) -> Result<()> {
        self.hw = hw;
        self.recheck();
        Ok(())
    }
    fn check_steam(&mut self) {
        self.installed = self.steam.get(self.account).is_some_and(|(p, a)| {
            steam::installed(p, *a, &core::current_launcher_exe(&self.root)).unwrap_or(false)
        })
    }
    fn recheck(&mut self) {
        self.settings = self.cfg.document();
        self.settings_fingerprint = preset_library::settings_fingerprint(&self.settings);
        self.pipeline = frontier::effective_pipeline(&self.root, &self.cfg, &self.hw);
        self.vram = launch::vram::Forecast::new(
            &self.cfg, &self.settings, &self.hw, &self.pipeline, self.vram_sample.as_ref(),
        );
        self.guardrails =
            frontier::guardrails_for_pipeline(&self.root, &self.cfg, &self.hw, &self.pipeline);
    }
    pub fn live(&self) -> bool {
        self.release.is_some()
    }
    fn writable(&self) -> bool {
        self.live() && self.banner.is_none() && !self.game_running && self.launch.is_none()
    }
    fn title_id(&self) -> String {
        discover::title_id(&self.root, self.game.as_ref().and_then(|g| g.parent()))
    }
    /// If `lmb.toml` changed on disk (e.g., user edited `[overrides]` in Notepad or F10 flushed
    /// an update) while the launcher has no unsaved in-memory edits, reload disk state first so
    /// subsequent launcher changes never fail on stale stamps or wipe `[overrides]`.
    fn sync_external_if_clean(&mut self) {
        if self.writable()
            && self.launch.is_none()
            && self.pending.is_none()
            && self.cfg == self.saved
            && self.typing.is_none()
            && file_stamp(&self.root) != self.stamp
        {
            self.reload_cfg();
        }
    }
    fn require_settings_writer(&self) -> Result<()> {
        ensure!(
            !self.game_running && self.launch.is_none(),
            "Close the game first"
        );
        ensure!(self.writable(), "Read only");
        launch::ensure_idle(&self.root)
    }
    fn edit(&mut self, note: &str, change: impl FnOnce(&mut LmbConfig)) -> Result<()> {
        self.require_settings_writer()?;
        self.sync_external_if_clean();
        change(&mut self.cfg);
        self.pending = Some(Instant::now() + Duration::from_millis(250));
        self.note = note.into();
        self.recheck();
        Ok(())
    }
    fn save_now(
        &mut self,
        note: &str,
        change: impl FnOnce(&mut LmbConfig) -> Result<()>,
    ) -> Result<()> {
        self.require_settings_writer()?;
        self.sync_external_if_clean();
        change(&mut self.cfg)?;
        self.pending = None;
        self.note = note.into();
        self.recheck();
        self.commit()
    }
    pub fn flush(&mut self) -> Result<()> {
        if self.pending.take().is_some() {
            self.commit()?;
        }
        Ok(())
    }
    fn commit(&mut self) -> Result<()> {
        self.commit_with(|| Ok(()))
    }
    fn commit_with(&mut self, before_save: impl FnOnce() -> Result<()>) -> Result<()> {
        let result = (|| -> Result<Option<String>> {
            self.require_settings_writer()?;
            let summary = self.cfg.diff_summary(&self.saved);
            let summary = if self.cfg == self.saved {
                summary.as_str()
            } else {
                self.note.as_str()
            };
            store::save_lmb_checked(&self.root, &self.cfg, summary, || {
                ensure!(
                    file_stamp(&self.root) == self.stamp,
                    "lmb.toml changed outside the launcher"
                );
                before_save()
            })
        })();
        match result {
            Ok(id) => {
                self.saved = self.cfg.clone();
                self.stamp = file_stamp(&self.root);
                if self.cfg == self.saved && self.pending.is_none() {
                    self.save_error = None;
                }
                if id.is_some() {
                    let note = std::mem::take(&mut self.note);
                    self.toast(note, id);
                }
                Ok(())
            }
            Err(e) => {
                let reason = format!("{e:#}");
                self.log(&format!("Could not save changes: {reason}"));
                if reason.contains("outside the launcher") {
                    self.external = true;
                }
                self.save_error = Some(if reason.contains("game already running") {
                    "Could not save · close the game first".into()
                } else if self.external {
                    "Could not save · lmb.toml changed outside the launcher".into()
                } else {
                    format!("Could not save lmb.toml · {reason}")
                });
                Err(e.context("Could not save changes"))
            }
        }
    }
    fn reload_cfg(&mut self) {
        let loaded = store::load_lmb(&self.root);
        self.accept_reloaded_config(loaded);
    }
    fn reload_after_game(&mut self) {
        self.pad_status = controllers::status(&self.root);
        self.vram_sample = launch::vram::previous(&self.root);
        let loaded = store::reload_after_game(&self.root).or_else(|_| store::load_lmb(&self.root));
        self.accept_reloaded_config(loaded);
    }
    fn accept_reloaded_config(&mut self, loaded: Result<LmbConfig>) {
        match loaded {
            Ok(cfg) => {
                let changed_game = self.cfg.meta.game_dir != cfg.meta.game_dir;
                self.saved = cfg.clone();
                self.cfg = cfg;
                self.save_error = None;
                if changed_game {
                    let (steam, xbox) = if self.smoke {
                        (vec![self.root.join("fake-steam")], Vec::new())
                    } else {
                        (discover::steam_roots(), discover::xbox_roots())
                    };
                    self.set_game_target(discover::game(&self.root, &steam, &xbox));
                }
            }
            Err(e) => self.save_error = Some(format!("Could not read lmb.toml · {e:#}")),
        }
        self.pending = None;
        self.external = false;
        self.typing = None;
        self.stamp = file_stamp(&self.root);
        self.recheck();
    }
    pub(crate) fn activated(&mut self) {
        self.refresh_developer_mode();
        self.check_external();
        if matches!(self.page, Page::Mods | Page::Home | Page::Achievements) {
            self.refresh_mods();
            self.recheck();
        }
        if matches!(self.page, Page::Home | Page::Tools | Page::Achievements) {
            self.refresh_achievements();
        }
    }
    pub fn check_game_owner(&mut self) -> bool {
        if Instant::now() < self.next_game_probe || !self.live() || self.launch.is_some() {
            return false;
        }
        self.next_game_probe = Instant::now() + Duration::from_millis(750);
        let running = launch::ensure_idle(&self.root).is_err();
        if running == self.game_running {
            return false;
        }
        self.preset_open = false;
        self.open_choice = None;
        if running {
            let had_unsaved =
                self.pending.is_some() || self.cfg != self.saved || self.typing.is_some();
            if had_unsaved {
                let _ = self.commit_edits(false);
                if self.commit().is_err() {
                    self.cfg = self.saved.clone();
                    self.save_error = Some(
                        "Game started before unsaved edits could be written · edit in F10".into(),
                    );
                    self.toast(
                        "Game started · unsaved launcher edits couldn't be written (use F10)"
                            .into(),
                        None,
                    );
                }
            }
            self.game_running = true;
            self.pending = None;
            self.typing = None;
            self.external = false;
            self.recheck();
        } else {
            self.game_running = false;
            self.reload_after_game();
            self.toast("Game closed · Settings reloaded".into(), None);
        }
        true
    }
    pub fn check_external(&mut self) {
        self.check_game_owner();
        if !self.writable() || self.launch.is_some() || file_stamp(&self.root) == self.stamp {
            return;
        }
        if self.pending.is_none() && self.cfg == self.saved && self.typing.is_none() {
            self.reload_cfg();
            self.toast("Reloaded lmb.toml changes".into(), None);
        } else if self.typing.is_none()
            && let Ok(disk) = store::load_lmb(&self.root)
            && !self.cfg.has_rebase_conflict(&self.saved, &disk)
        {
            self.cfg.rebase_document(&self.saved, &disk);
            self.saved = disk;
            self.stamp = file_stamp(&self.root);
            self.external = false;
            self.recheck();
            self.toast("Merged external lmb.toml changes".into(), None);
        } else {
            self.external = true;
        }
    }
    fn active_preset(&self) -> &str {
        let preferred = self
            .settings
            .get("meta", "launcher_preset")
            .and_then(|v| v.as_str());
        if self
            .settings
            .get("meta", "launcher_preset_settings")
            .and_then(|value| value.as_str())
            .is_some_and(|fingerprint| fingerprint != self.settings_fingerprint)
        {
            return "Custom";
        }
        if let Some(preset) =
            preferred.and_then(|name| self.presets.iter().find(|p| p.name == name))
        {
            return presets::detect_active_preset(&self.settings, std::slice::from_ref(preset));
        }
        presets::detect_active_preset(&self.settings, &self.presets)
    }
    fn selected(&self) -> Option<usize> {
        let name = self.active_preset();
        self.presets.iter().position(|preset| preset.name == name)
    }
    fn recommended(&self) -> usize {
        let key = preflight::recommended_profile_for_vram(self.hw.dedicated_mib);
        match key {
            "ps5-pro" => 0,
            "series-s" => 2,
            "low-spec" | "low-end" => 3,
            "high-end" => 4,
            _ => 1,
        }
    }
    fn apply_template(&mut self, preset: &Preset) -> Result<()> {
        let name = preset_library::display_name(&preset.name);
        self.save_now(&format!("{name} applied"), |cfg| {
            preset_library::apply(cfg, preset);
            Ok(())
        })
    }
    fn preset(&mut self, i: usize) -> Result<()> {
        let preset = self.presets.get(i).context("Preset unavailable")?.clone();
        self.apply_template(&preset)
    }
    fn dropdown(&self, i: usize) -> bool {
        matches!(ROWS[i].key, "fg_backend" | "fg_multiplier" | "latency_mode")
    }
    fn guard_for_row(key: &str) -> &[&str] {
        match key {
            "fg_backend" => &["fg"],
            "latency_mode" => &["latency_mode", "frame_warp"],
            "movies" => &["movies.off"],
            "shader_replace" => &["shader_replace.missing"],
            "tree_tessellation" => &["graphics.tree_tessellation"],
            "rt_gi_ultra" => &["rt_gi_ultra"],
            "upscaler" => &["upscaler"],
            "ray_reconstruction" => &["ray_reconstruction"],
            "mfg_unlocker" => &["mfg_unlocker"],
            "dlss_nr" => &["dlss_nr"],
            "hdr" => &["hdr"],
            _ => &[],
        }
    }
    fn visible(&self, i: usize) -> bool {
        let row = ROWS[i];
        if !row.listed() || (row.section == Section::Raw && !self.raw_tweaks) {
            return false;
        }
        self.all_settings || !self.settings_search.trim().is_empty() || row.common()
            || self.guardrails.iter().any(|guard| {
                Self::guard_for_row(row.key).contains(&guard.id.as_str())
            })
    }
    fn reset_list(&mut self) {
        self.preset_open = false;
        self.open_choice = None;
        self.search_focused = false;
        self.settings_search.clear();
        self.scroll = 0.;
        self.springs.remove(&902);
        self.detail_scroll = 0.;
        self.hover = None;
        self.focus = self.first_row();
        self.reveal = true;
    }
    fn overridden(&self, i: usize) -> bool {
        match ROWS[i].source {
            SearchHit::Setting(def) => frontier::override_for(def, &self.cfg.overrides).is_some(),
            SearchHit::RawBlock(_) => false,
        }
    }
    fn enabled(&self, i: usize) -> bool {
        self.writable() && !self.overridden(i)
    }
    fn row_badge(&self, i: usize) -> Option<&'static str> {
        if self.overridden(i) {
            Some("Overridden by [overrides]")
        } else if ROWS[i].key == "rr_raw" && self.beer_rr_inactive() {
            Some(beer_rr::INACTIVE)
        } else {
            None
        }
    }
    fn pagefile_done(&mut self, outcome: Result<pagefile::FixOutcome, String>) -> Result<()> {
        match outcome.map_err(|reason| anyhow::anyhow!(reason))? {
            pagefile::FixOutcome::Applied(done) => {
                if let (Some(report), Some(commit_mib)) = (&mut self.health, self.hw.pagefile_mib) {
                    let pending =
                        preflight::pagefile_check(commit_mib, self.hw.ram_mib, Some(done));
                    for check in &mut report.checks {
                        if check.id == pending.id {
                            *check = pending.clone();
                        }
                    }
                }
                self.toast(done.summary(), None);
                self.start_health();
            }
            pagefile::FixOutcome::LowDisk(low_disk) => bail!("{}", low_disk.summary()),
            pagefile::FixOutcome::Canceled => {
                self.toast("Canceled — no system changes made.".into(), None)
            }
        }
        Ok(())
    }
    pub(crate) fn home_dlc_owned(&self, chip: u32) -> bool {
        let addon = if chip == HOME_DLC_ULTIMATE {
            ADDON_ULTIMATE_EDITION
        } else {
            ADDON_VICE_CITY_PACK
        };
        frontier::addon_owned(&self.cfg, addon)
    }
    fn toggle_home_dlc(&mut self, chip: u32) -> Result<()> {
        let next = !self.home_dlc_owned(chip);
        let name = if chip == HOME_DLC_ULTIMATE {
            "Ultimate Edition"
        } else {
            "Vice City Pack"
        };
        let state = if next { "enabled" } else { "disabled" };
        let overridden = frontier::owned_override(&self.cfg).is_some();
        let note = if overridden {
            format!(
                "{name} DLC {state} · removed the {} override that was blocking your DLC choices",
                frontier::OWNED_OVERRIDE
            )
        } else {
            format!("{name} DLC {state}")
        };
        self.save_now(&note, |c| {
            frontier::reconcile_addons(c);
            if chip == HOME_DLC_ULTIMATE {
                c.addons.ultimate_edition = next;
            } else {
                c.addons.vice_city_pack = next;
            }
            Ok(())
        })
    }
    fn beer_rr_inactive(&self) -> bool {
        frontier::beer_rr_requested(&self.settings)
            && !frontier::beer_rr_active(&self.settings, &self.pipeline)
    }
    fn beer_rr_offered(&self) -> bool {
        frontier::rtx_capable(&self.hw)
    }
    fn enable_beer_rr(&mut self) -> Result<()> {
        ensure!(self.enabled(rows::index("rr_raw")), "Setting unavailable");
        ensure!(
            self.hw.vendor.is_none() || self.beer_rr_offered(),
            beer_rr::NEEDS_RTX
        );
        let mut note = String::new();
        self.edit(beer_rr::PILL, |cfg| note = beer_rr::enable(cfg))?;
        self.note = note;
        Ok(())
    }
    fn toggle_beer_rr(&mut self) -> Result<()> {
        if beer_rr::is_on(&self.settings) {
            self.set_row(rows::index("rr_raw"), "off")
        } else {
            self.enable_beer_rr()
        }
    }
    pub(crate) fn items(&self) -> Vec<Item> {
        let Some(current) = self.page.section() else {
            return vec![];
        };
        let query = self.settings_search.trim();
        let matches = if query.is_empty() {
            Vec::new()
        } else {
            search_settings(query, self.raw_tweaks, SurfaceFilter::Launcher)
        };
        let mut out = Vec::new();
        for section in Section::ALL {
            if query.is_empty()
                && section != current
                && !(self.all_settings && current == Section::Advanced && section == Section::Raw)
            {
                continue;
            }
            let matched = ROWS
                .iter()
                .enumerate()
                .filter(|(i, row)| {
                    row.section == section
                        && self.visible(*i)
                        && (query.is_empty()
                            || crate::zh::translate(row.title).contains(query)
                            || crate::zh::translate(row.about).contains(query)
                            || matches.iter().any(|hit| match (*hit, row.source) {
                                (SearchHit::Setting(a), SearchHit::Setting(b)) => a.id == b.id,
                                (SearchHit::RawBlock(a), SearchHit::RawBlock(b)) => a.key == b.key,
                                _ => false,
                            }))
                })
                .map(|(i, _)| i)
                .collect::<Vec<_>>();
            if (!query.is_empty() && !matched.is_empty())
                || (section == Section::Raw && query.is_empty()) {
                out.push(Item::Head(section));
            }
            for i in matched {
                if self.page == Page::Graphics
                    && ROWS[i].key == "fg_backend"
                    && self.mfg_controls_visible()
                {
                    out.push(Item::MfgUnlocker);
                }
                out.push(Item::Row(i));
                if self.preset_open && matches!(ROWS[i].kind, Kind::Preset) {
                    out.extend((0..self.presets.len()).map(Item::Preset));
                }
                if self.open_choice == Some(i) {
                    out.extend((0..self.choices(i).len()).map(|j| Item::Choice(i, j)));
                }
                out.extend(
                    self.guardrails
                        .iter()
                        .enumerate()
                        .filter(|(_, guard)| {
                            Self::guard_for_row(ROWS[i].key).contains(&guard.id.as_str())
                        })
                        .map(|(index, _)| Item::Guard(index)),
                );
            }
        }
        out
    }
    pub(crate) fn choices(&self, i: usize) -> Vec<(String, String)> {
        if matches!(ROWS[i].kind, Kind::Monitor) {
            return std::iter::once(("primary".into(), "Primary display".into()))
                .chain(
                    self.hw
                        .monitors
                        .iter()
                        .map(|m| (m.index.to_string(), m.display_label())),
                )
                .collect();
        }
        if ROWS[i].key == "dlss_nr_build"
            && let Some(model) = frontier::nr_model(&self.hw)
        {
            let label = model.to_ascii_uppercase();
            return vec![("auto".into(), format!("Auto ({label})")), (model.into(), label)];
        }
        ROWS[i].choices()
    }
    pub(super) fn selected_token(&self, i: usize) -> String {
        let raw = ROWS[i].value(&self.settings);
        if ROWS[i].key == "dlss_nr_build" && raw != "auto"
            && let Some(model) = frontier::nr_model(&self.hw)
        {
            return model.into();
        }
        raw
    }
    pub(crate) fn value_label(&self, i: usize) -> String {
        let row = ROWS[i];
        if matches!(row.kind, Kind::Preset) {
            return preset_library::display_name(self.active_preset()).into();
        }
        let raw = self.selected_token(i);
        if matches!(row.kind, Kind::Monitor) || row.key == "dlss_nr_build" {
            return self
                .choices(i)
                .into_iter()
                .find(|(v, _)| v.eq_ignore_ascii_case(&raw))
                .map_or(raw, |(_, label)| label);
        }
        row.label(&raw)
    }
    fn set_row(&mut self, i: usize, v: &str) -> Result<()> {
        let row = ROWS[i];
        ensure!(self.enabled(i) && row.accepts(v), "Setting unavailable");
        if row.key == "dlss_nr_build" {
            ensure!(self.choices(i).iter().any(|(token, _)| token == v), "Model unavailable for this GPU");
        }
        if row.key == "rr_raw" && v == "on" {
            return self.enable_beer_rr();
        }
        let note = format!("{} · {}", row.title, row.label(v));
        self.edit(&note, |cfg| {
            if row.grants_addon() {
                frontier::canonicalize_addons(cfg);
            }
            row.set(cfg, v)
        })
    }
    fn row_activate(&mut self, i: usize, dir: i32, fraction: Option<f32>) -> Result<()> {
        ensure!(
            self.items().contains(&Item::Row(i)) && self.enabled(i),
            "Setting unavailable"
        );
        let row = ROWS[i];
        let current = self.selected_token(i);
        match row.kind {
            Kind::Toggle => self.set_row(i, if current == "on" { "off" } else { "on" }),
            Kind::Slider { min, max, step, .. } => {
                let current = current.parse::<i64>().unwrap_or(min).clamp(min, max);
                let value = match fraction {
                    Some(f) => {
                        min + ((max - min) as f64 * f64::from(f) / step as f64).round() as i64
                            * step
                    }
                    None => current + i64::from(dir) * step,
                }
                .clamp(min, max);
                let value = if row.key == "first_person_fov" && value == min {
                    0
                } else {
                    value
                };
                self.set_row(i, &value.to_string())
            }
            Kind::Text => {
                self.typing = Some((i, current));
                self.focus = ROW + i as u32;
                Ok(())
            }
            Kind::Preset => {
                self.preset_open = !self.preset_open;
                if self.preset_open {
                    self.presets = preset_library::discover(&self.root);
                }
                Ok(())
            }
            _ if self.dropdown(i) => {
                self.open_choice = (self.open_choice != Some(i)).then_some(i);
                Ok(())
            }
            _ => {
                let choices = self.choices(i);
                ensure!(!choices.is_empty(), "Setting unavailable");
                let count = choices.len() as i32;
                let next = match choices
                    .iter()
                    .position(|(v, _)| v.eq_ignore_ascii_case(&current))
                {
                    Some(at) => (at as i32 + dir).rem_euclid(count),
                    None if dir > 0 => 0,
                    None => count - 1,
                } as usize;
                self.set_row(i, &choices[next].0)
            }
        }
    }
    fn commit_edits(&mut self, strict: bool) -> Result<()> {
        let Some((i, typed)) = self.typing.take() else {
            return Ok(());
        };
        if !ROWS[i].accepts(&typed) {
            if strict {
                self.typing = Some((i, typed));
                bail!("Enter a valid value for {}", ROWS[i].title);
            }
            return Ok(());
        }
        if typed != ROWS[i].value(&self.settings) {
            self.set_row(i, &typed)?;
        }
        Ok(())
    }
    fn reset_focus(&mut self) {
        for i in 920..924 {
            self.springs.remove(&i);
        }
    }
    fn highlighted(&self, id: u32) -> bool {
        id != 0
            && if self.mode == InputMode::Pointer {
                self.hover == Some(id)
            } else {
                self.focus == id
            }
    }
    fn first_row(&self) -> u32 {
        self.items()
            .iter()
            .find_map(|item| match item {
                Item::Row(i) => Some(ROW + *i as u32),
                _ => None,
            })
            .unwrap_or(BACK)
    }
    fn goto(&mut self, page: Page) {
        if page != Page::Mods { self.mod_review = None; }
        self.detail_view = None;
        self.detail_limit = 0.;
        self.detail_scroll = 0.;
        if let Err(e) = self.commit_edits(false) {
            self.log(&format!("Could not keep typed value: {e:#}"));
        }
        self.reset_focus();
        self.cleanup.disarm();
        self.page = page;
        self.pictures = PictureManager::default();
        self.typing = None;
        self.settings_search.clear();
        self.preset_open = false;
        self.open_choice = None;
        self.search_focused = false;
        self.save_error = None;
        self.close_steam = false;
        self.hover = None;
        self.offset = 0;
        self.scroll = 0.;
        self.springs.remove(&902);
        self.down = None;
        self.mask = 0;
        self.focus = match page {
            Page::Home | Page::Setup(3) => PLAY,
            Page::Setup(1) => NEXT,
            Page::Setup(_) => {
                PRESET
                    + self
                        .selected()
                        .filter(|&i| i < BUILTIN_PRESETS.len())
                        .unwrap_or_else(|| self.recommended()) as u32
            }
            Page::Graphics
            | Page::Display
            | Page::Controls
            | Page::Overlay
            | Page::Experimental
            | Page::PreLaunch => self.first_row(),
            Page::Mods => {
                self.mod_delete_arm = None;
                self.refresh_mods();
                MOD_VISE_INSTALL
            }
            Page::Tools => {
                self.refresh_cache_size();
                SHADERS
            }
            Page::Achievements => {
                self.ach_reset_arm = None;
                self.refresh_mods();
                self.refresh_achievements();
                ACH_FILTER_BASE
            }
            Page::Shader => {
                self.refresh_cache_size();
                CACHE_PICK
            }
            Page::Saves => SAVE_BACKUP,
            Page::Launching => CANCEL,
            Page::Crash => CRASH,
            Page::Pictures => PIC_NEW,
            Page::Lighting => LIGHT_FIRST,
            Page::Diagnostics => DIAG_FIRST,
            Page::Snapshots => BACK,
        };
        self.springs.remove(&900);
        self.until = 0.;
    }
    fn now(&self) -> f64 {
        self.clock.elapsed().as_secs_f64()
    }
    pub fn toast(&mut self, m: String, id: Option<String>) {
        self.message = m;
        self.undo = id;
        self.until = self.now() + 5.;
        self.springs.remove(&901);
    }
    pub fn tick(&self) -> bool {
        self.animate || self.polling() || self.until > 0. || !self.resampled
    }
    fn start(
        &mut self,
        label: &'static str,
        work: impl FnOnce(Arc<AtomicUsize>) -> Result<Job> + Send + 'static,
    ) -> Result<()> {
        ensure!(self.task.is_none(), "Wait for the current operation");
        let progress = Arc::new(AtomicUsize::new(0));
        let p = progress.clone();
        self.task = Some(Task {
            label,
            progress,
            update_progress: None,
            worker: std::thread::Builder::new().spawn(move || work(p))?,
        });
        Ok(())
    }
    fn start_update(
        &mut self,
        label: &'static str,
        work: impl FnOnce(Arc<std::sync::Mutex<updater::UpdateProgress>>) -> Result<Job>
        + Send
        + 'static,
    ) -> Result<()> {
        ensure!(self.task.is_none(), "Wait for the current operation");
        let progress = Arc::new(AtomicUsize::new(0));
        let upd_prog = Arc::new(std::sync::Mutex::new(updater::UpdateProgress {
            stage: updater::UpdateStage::Checking,
            bytes_done: 0,
            bytes_total: None,
            detail: "Preparing update…".into(),
        }));
        let p = upd_prog.clone();
        self.task = Some(Task {
            label,
            progress,
            update_progress: Some(upd_prog),
            worker: std::thread::Builder::new().spawn(move || work(p))?,
        });
        Ok(())
    }
    fn background_jobs(&mut self) {
        if self.probe.as_ref().is_some_and(|p| p.is_finished()) {
            match self
                .probe
                .take()
                .unwrap()
                .join()
                .unwrap_or_else(|_| Err(anyhow::anyhow!("NVIDIA profile check stopped")))
                .and_then(HeapReading::record)
            {
                Ok(r) => self.heap = Some(r),
                Err(e) => {
                    self.log(&format!("NVIDIA profile check failed: {e:#}"));
                    self.heap_status = format!("Profile check failed · {e:#}")
                }
            }
            self.start_health();
        }
        self.poll_catalog_carry();
        if self.health_job.as_ref().is_some_and(|j| j.is_finished()) {
            match self.health_job.take().unwrap().join() {
                Ok(Ok(report)) => self.health = Some(report),
                Ok(Err(e)) => self.log(&format!("Health checks failed: {e:#}")),
                Err(_) => self.log("Health checks stopped"),
            }
        }
        if self.update_job.as_ref().is_some_and(|j| j.is_finished()) {
            let manual = std::mem::take(&mut self.update_check_manual);
            match self.update_job.take().unwrap().join() {
                Ok(Ok(updater::UpdateStatus::UpdateAvailable(info))) => {
                    let tag = info.tag.clone();
                    self.update = Some(info);
                    self.update_check_state = UpdateCheckState::Available(tag.clone());
                    if manual {
                        self.toast(format!("Update available: {tag}"), None);
                    }
                }
                Ok(Ok(updater::UpdateStatus::UpToDate(ver))) => {
                    self.update = None;
                    let disp = updater::format_display_version(&ver);
                    self.update_check_state = UpdateCheckState::UpToDate(disp.clone());
                    if manual {
                        self.toast(format!("Up to date ({disp})"), None);
                    }
                }
                Ok(Ok(updater::UpdateStatus::Skipped(msg))) => {
                    self.update = None;
                    self.update_check_state = UpdateCheckState::Skipped(msg.clone());
                    if manual {
                        self.toast(msg, None);
                    }
                }
                Ok(Err(e)) => {
                    let err_text = format!("{e:#}");
                    self.log(&format!("Update check failed: {err_text}"));
                    self.update_check_state = UpdateCheckState::Failed(err_text.clone());
                    if manual {
                        self.toast(format!("Update check failed · {err_text}"), None);
                    }
                }
                Err(_) => {
                    self.log("Update check stopped");
                    self.update_check_state = UpdateCheckState::Failed("Check stopped".into());
                    if manual {
                        self.toast("Update check stopped".into(), None);
                    }
                }
            }
        }
    }
    pub fn poll(&mut self) -> Result<Action> {
        self.check_game_owner();
        self.cleanup.poll();
        if self
            .mod_delete_arm
            .as_ref()
            .is_some_and(|(_, until)| Instant::now() >= *until)
        {
            self.mod_delete_arm = None;
        }
        self.background_jobs();
        if !self.external && self.pending.is_some_and(|due| Instant::now() >= due) {
            self.flush()?;
        }
        if let Some(action) = self.poll_launch()? {
            return Ok(action);
        }
        if self.task.as_ref().is_none_or(|t| !t.worker.is_finished()) {
            return Ok(Action::None);
        }
        let worker = self.task.take().unwrap().worker;
        let after = self.after.take();
        let job = worker
            .join()
            .map_err(|_| anyhow::anyhow!("Tool stopped"))
            .and_then(|r| r);
        let job = match job {
            Err(e) if after.is_some() => {
                self.optional_failed(e);
                return Ok(Action::None);
            }
            other => other?,
        };
        match job {
            Job::Cleaned(bytes) => self.toast(
                format!(
                    "Freed {} from old v0.5 shader cache",
                    legacy_cache::readable(bytes)
                ),
                None,
            ),
            Job::Steam => {
                self.check_steam();
                self.first_steam = false;
                self.toast("Added to Steam · Start Steam again".into(), None)
            }
            Job::PerformanceZip(p) => {
                self.toast("Diagnostics ZIP saved in logs".into(), None);
                return Ok(Action::Reveal(p));
            }
            Job::Report(p) => {
                self.toast(format!("Report saved · {}", p.display()), None);
                self.last_report = Some(p.clone());
                return Ok(Action::Reveal(p));
            }
            Job::Heap(r, err) => {
                let msg = match r.state {
                    nv_heap::State::Verified | nv_heap::State::Adequate => format!(
                        "NVIDIA shader heap set to {} MB",
                        r.last_read.unwrap_or(r.target)
                    ),
                    state => format!("NVIDIA shader heap · {state:?}"),
                };
                self.heap = Some(r);
                if let Some(reason) = err {
                    if after.is_some() {
                        self.optional_failed(anyhow::anyhow!(reason));
                        return Ok(Action::None);
                    }
                    return Err(anyhow::anyhow!(reason));
                }
                self.toast(msg, None);
                self.start_health();
            }
            Job::LargePages(outcome) => match outcome {
                Ok(large_pages::EnableOutcome::AlreadyAvailable) => {
                    self.large_pages = large_pages::LargePageStatus::Available;
                    self.large_pages_note = None;
                    self.toast("2 MB Large Pages: Active".into(), None);
                }
                Ok(large_pages::EnableOutcome::EnabledNeedsSignOut) => {
                    self.large_pages_note = Some(LargePageNotice::EnabledNeedsSignOut);
                    self.toast(
                        "Enabled — sign out or reboot Windows once to activate.".into(),
                        None,
                    );
                }
                Ok(large_pages::EnableOutcome::GrantedRebootAndRunAsAdmin) => {
                    self.large_pages_note = Some(LargePageNotice::GrantedRebootAndRunAsAdmin);
                    self.toast(
                        "Granted — reboot once, then launch as Administrator (or use a standard user account)."
                            .into(),
                        None,
                    );
                }
                Ok(large_pages::EnableOutcome::Canceled) => {
                    self.large_pages_note = Some(LargePageNotice::Canceled);
                    self.toast("Canceled — no system changes made.".into(), None);
                }
                Err(reason) => {
                    self.large_pages_note = Some(LargePageNotice::Error(reason.clone()));
                    return Err(anyhow::anyhow!(reason));
                }
            },
            Job::Pagefile(outcome) => self.pagefile_done(outcome)?,
            Job::Updated(r) => {
                self.update = None;
                self.rollback = updater::available_rollback(&self.root);
                self.version = updater::installed_version(&self.root);
                self.update_check_state =
                    UpdateCheckState::UpToDate(updater::format_display_version(&self.version));
                if r.rolled_back {
                    self.reload_cfg();
                }
                if let Some(exe) = r.relaunch_exe {
                    return Ok(Action::Restart(exe));
                }
                if r.awaiting_exit {
                    return Ok(Action::Quit);
                }
                if let discover::Inventory::Verified(rel) = discover::discover(&self.root) {
                    self.version = rel.version.clone();
                    self.release = Some(*rel);
                }
                if r.rolled_back {
                    self.toast(
                        format!(
                            "Rolled back {} files · previous version & lmb.toml restored",
                            r.files_updated
                        ),
                        None,
                    );
                } else {
                    self.toast(
                        format!(
                            "Updated {} files · saves and lmb.toml kept · Restart the launcher",
                            r.files_updated
                        ),
                        None,
                    );
                }
            }
            Job::Cache(bytes) => {
                if self.old_cache().is_none() && !self.cfg.meta.old_cache_dir.is_empty() {
                    let _ = self.save_now("Shader cache cleared", |c| {
                        c.meta.old_cache_dir.clear();
                        Ok(())
                    });
                }
                self.refresh_cache_size();
                self.toast(
                    format!("Shader cache cleared · {}", legacy_cache::readable(bytes)),
                    None,
                );
            }
            Job::CacheMoved { dst, bytes } => {
                let raw = dst.to_string_lossy().into_owned();
                let _ = self.save_now("Portable shader cache enabled", |c| {
                    c.meta.cache_dir = raw;
                    Ok(())
                });
                self.refresh_cache_size();
                self.toast(
                    format!(
                        "Moved shader cache ({}) beside launcher",
                        legacy_cache::readable(bytes)
                    ),
                    None,
                );
            }
            Job::OldCache(bytes) => {
                self.cfg.meta.old_cache_dir.clear();
                self.save_quietly("Old shader cache deleted");
                self.toast(
                    format!(
                        "Old shader cache deleted · {}",
                        legacy_cache::readable(bytes)
                    ),
                    None,
                )
            }
            Job::Imported(r) => {
                self.refresh_saves();
                self.toast(
                    format!(
                        "Copied {} save files · {} kept",
                        r.copied_files, r.skipped_existing
                    ),
                    None,
                )
            }
            Job::Backup(dir) => {
                self.refresh_saves();
                self.toast(
                    match dir {
                        Some(d) => format!("Saves backed up · {}", d.display()),
                        None => "No saves to back up yet".into(),
                    },
                    None,
                )
            }
            Job::ViseInstalled(res) => {
                self.refresh_mods();
                self.recheck();
                let mut msg = format!(
                    "VISE v{} installed ({} files)",
                    res.version, res.files_installed
                );
                if res.disabled_mnk {
                    msg.push_str(" · vise-mnk.asi paused for LMB KB&M");
                }
                if res.backed_up_foreign_xinput.is_some() {
                    msg.push_str(" · old xinput backed up");
                }
                self.toast(msg, None);
            }
            Job::ViseChecked(info) => {
                let current = self.mod_inv.vise.version().map(str::to_owned);
                let newer = current.as_deref() != Some(info.version.as_str());
                self.cfg.mods.last_vise_check_epoch = unix_now().max(0) as u64;
                self.save_quietly("Checked VISE release");
                let msg = if newer {
                    format!("VISE v{} available — click Update to install", info.version)
                } else {
                    format!("VISE is up to date (v{})", info.version)
                };
                self.vise_latest = Some(info);
                self.toast(msg, None);
            }
            Job::ViseRolledBack(ver) => {
                self.refresh_mods();
                self.recheck();
                self.toast(format!("Rolled back VISE to v{ver}"), None);
            }
            Job::MfgDownloaded(dll) => self.finish_mfg_install(|root| dll.install(root))?,
            Job::ModsPrepared(plan) => {
                self.goto(Page::Mods);
                self.mod_review = Some(Box::new(mod_review::Review::new(plan, &self.mod_inv)));
                self.focus = MOD_CANCEL;
            }
            Job::ModsImported(report) => {
                self.goto(Page::Mods);
                self.recheck();
                self.mod_review = Some(report);
                self.focus = MOD_CANCEL;
            }
            Job::AchievementsImported(res) => {
                self.refresh_achievements();
                self.toast(res.summary_line(), None);
            }
        }
        if let Some(id) = after {
            return self.activate(id, 1, None);
        }
        Ok(Action::None)
    }
    fn poll_launch(&mut self) -> Result<Option<Action>> {
        let root = self.root.clone();
        let Some(l) = &mut self.launch else {
            return Ok(None);
        };
        let now = Instant::now();
        if now >= l.next_read {
            l.next_read = now + Duration::from_millis(125);
            if let Some(p) = launch::read_prewarm_progress(&root) {
                let ready = p.phase == "window_ready";
                l.progress = Some(p);
                if ready && !l.hidden {
                    l.hidden = true;
                    return Ok(Some(Action::Hide));
                }
            }
        }
        let Some(code) = l.process.try_wait()? else {
            return Ok(None);
        };
        let l = self.launch.take().unwrap();
        self.finish_launch(code, l.started, l.canceled);
        Ok(Some(Action::Restore))
    }
    pub(crate) fn begin_launch(&mut self, process: Box<dyn GameProcess>) {
        self.launch_error = None;
        self.crash = None;
        self.goto(Page::Launching);
        self.launch = Some(Launch::new(process, unix_now()));
    }
    fn finish_launch(&mut self, code: i32, started: i64, canceled: bool) {
        self.game_running = false;
        self.next_game_probe = Instant::now();
        self.reload_after_game();
        self.refresh_achievements();
        match launching::outcome(&self.root, code, started, canceled) {
            Outcome::Success => {
                self.goto(Page::Home);
                self.toast("Game closed · Settings reloaded".into(), None);
            }
            Outcome::Canceled => {
                self.goto(Page::Home);
                self.toast("Launch canceled".into(), None);
            }
            Outcome::Failed(reason) => {
                self.goto(Page::Home);
                self.launch_error = Some(reason);
            }
            Outcome::Crash(diag) => {
                self.crash = Some(diag);
                self.goto(Page::Crash);
            }
        }
    }
    fn optional_failed(&mut self, e: anyhow::Error) {
        self.first_steam = false;
        self.close_steam = false;
        self.toast(format!("Play now · Retry in Tools · {e:#}"), None);
    }
    pub fn closing(&mut self) {
        self.stop_catalog_carry();
        self.cleanup.cancel();
        self.after = None;
    }
    fn game_hint(exe: &Path) -> &Path {
        exe.parent()
            .filter(|dir| discover::resolve_executable(dir).as_deref() == Some(exe))
            .unwrap_or(exe)
    }
    fn set_game_target(&mut self, game: Option<PathBuf>) {
        self.game = game;
        self.refresh_achievements();
        // A pending report describes the previous directory.
        self.health_job = None;
        self.health = None;
        self.start_health();
    }
    pub fn choose(&mut self, target: PathBuf) -> Result<()> {
        let resolved = if target.is_file() {
            let parent = core::resolved_root(target.parent().context("Select the game folder")?)?;
            let name = target.file_name().context("Select the game folder")?;
            core::inside(&parent, Path::new(name))?
        } else {
            core::resolved_root(&target)?
        };
        let exe = discover::resolve_executable(&resolved)
            .context("No game found in that folder. Select the folder that holds the game.")?;
        let hint = Self::game_hint(&exe)
            .to_str()
            .context("Path encoding")?
            .to_owned();
        let direct = matches!(self.page, Page::Home | Page::PreLaunch);
        self.save_now("Game folder saved", |c| {
            c.meta.game_dir = hint;
            if direct {
                c.meta.setup_done = true;
            }
            Ok(())
        })?;
        self.set_game_target(Some(exe));
        Ok(())
    }
    pub fn choose_cache_dir(&mut self, dir: PathBuf) -> Result<()> {
        let raw = dir.to_str().context("Path encoding")?.trim().to_owned();
        ensure!(
            !raw.contains(['"', '\'', '\r', '\n', '\0']),
            "Select a folder without quotes"
        );
        let path = Path::new(&raw);
        ensure!(
            path.is_absolute() && path.is_dir(),
            "Select an existing folder"
        );
        self.save_now("Shader cache folder saved", |c| {
            c.meta.cache_dir = raw;
            Ok(())
        })?;
        self.refresh_cache_size();
        Ok(())
    }
    pub(crate) fn refresh_cache_size(&mut self) {
        self.cache_bytes = frontier::cache_size_bytes(&self.cache_dir());
    }
    pub(crate) fn is_portable_cache(&self) -> bool {
        let port = frontier::portable_cache_dir(&self.root, &self.cfg);
        !self.cfg.meta.cache_dir.trim().is_empty() && self.cache_dir() == port
    }
    pub fn use_portable_cache(&mut self) -> Result<()> {
        ensure!(self.writable(), "Read only");
        self.carry_settled()?;
        let src = self.cache_dir();
        let dst = frontier::portable_cache_dir(&self.root, &self.cfg);
        if src == dst {
            let raw = dst.to_string_lossy().into_owned();
            if self.cfg.meta.cache_dir.trim() != raw {
                self.save_now("Portable shader cache enabled", |c| {
                    c.meta.cache_dir = raw;
                    Ok(())
                })?;
            }
            self.refresh_cache_size();
            return Ok(());
        }
        let src_bytes = frontier::cache_size_bytes(&src);
        let dst_bytes = frontier::cache_size_bytes(&dst);
        if src_bytes > 0 && dst_bytes == 0 {
            let root = self.root.clone();
            self.start("Moving shader cache", move |_| {
                launch::ensure_idle(&root)?;
                let bytes = frontier::move_cache(&src, &dst)?;
                Ok(Job::CacheMoved { dst, bytes })
            })
        } else {
            fs::create_dir_all(&dst)?;
            let raw = dst.to_string_lossy().into_owned();
            self.save_now("Portable shader cache enabled", |c| {
                c.meta.cache_dir = raw;
                Ok(())
            })?;
            self.refresh_cache_size();
            Ok(())
        }
    }
    fn mfg_controls_visible(&self) -> bool {
        self.live()
            && self.hw.vendor == Some(0x10de)
            && match self.hw.arch_name() {
                "turing" | "ampere" => true,
                "ada" => {
                    self.page == Page::Tools
                        || mfg_unlocker::installed_mfg_unlockers(&self.root)
                            .next()
                            .is_some()
                }
                _ => false,
            }
    }

    fn update_mfg_unlocker<T>(
        &mut self,
        note: &str,
        configure: impl FnOnce(&mut LmbConfig),
        update: impl FnOnce(&Path) -> Result<T>,
    ) -> Result<T> {
        self.require_settings_writer()?;
        self.sync_external_if_clean();
        let prior_cfg = self.cfg.clone();
        let prior_note = std::mem::replace(&mut self.note, note.into());
        let prior_pending = self.pending.take();
        configure(&mut self.cfg);
        let root = self.root.clone();
        let mut updated = None;
        let previous_error = self.save_error.clone();
        let mut update_error = None;
        let saved = self.commit_with(|| match update(&root) {
            Ok(result) => {
                updated = Some(result);
                Ok(())
            }
            Err(e) => {
                update_error = Some(e);
                bail!("Could not update the MFG Unlocker")
            }
        });
        if updated.is_none() {
            self.cfg = prior_cfg;
            self.note = prior_note;
            self.pending = prior_pending;
        }
        self.recheck();
        if let Some(e) = update_error {
            self.save_error = previous_error;
            return Err(e);
        }
        saved?;
        updated.context("Could not update the MFG Unlocker")
    }

    pub fn install_mfg_unlocker_file(&mut self, path: PathBuf) -> Result<()> {
        ensure!(
            self.mfg_controls_visible(),
            "MFG Unlocker setup is unavailable"
        );
        ensure!(!self.busy(), "Wait for the current operation");
        self.finish_mfg_install(|root| mfg_unlocker::install_mfg_unlocker(root, &path))
    }

    fn download_mfg_unlocker(
        &mut self,
        download: impl FnOnce() -> Result<mfg_unlocker::DownloadedUnlocker> + Send + 'static,
    ) -> Result<()> {
        ensure!(
            self.mfg_controls_visible(),
            "MFG Unlocker setup is unavailable"
        );
        self.require_settings_writer()?;
        self.start("Downloading MFG-Unlocker 1.7.3", move |_| {
            Ok(Job::MfgDownloaded(download()?))
        })
    }

    fn finish_mfg_install(
        &mut self,
        install: impl FnOnce(&Path) -> Result<&'static str>,
    ) -> Result<()> {
        let name = self.update_mfg_unlocker(
            "Configured Streamline frame generation",
            |cfg| {
                cfg.edit_document(|doc| {
                    use larp_settings_core::toml::LmbValue;
                    doc.set("graphics", "fg_backend", "dlss_streamline");
                    if doc
                        .get("graphics", "fg_multiplier")
                        .is_none_or(|value| value.as_str() == Some("off"))
                    {
                        doc.set("graphics", "fg_multiplier", "2x");
                    }
                    if doc
                        .get("graphics", "mfg_unlocker")
                        .and_then(LmbValue::as_str)
                        == Some("off")
                    {
                        doc.set("graphics", "mfg_unlocker", "auto");
                    }
                });
            },
            install,
        )?;
        self.toast(format!("Installed MFG Unlocker · bin\\mfg\\{name}"), None);
        Ok(())
    }

    fn remove_mfg_unlocker_file(&mut self) -> Result<()> {
        ensure!(
            self.mfg_controls_visible(),
            "MFG Unlocker setup is unavailable"
        );
        let removed = self.update_mfg_unlocker(
            "Reset MFG Unlocker to Auto",
            |cfg| {
                if cfg.graphics.mfg_unlocker == "on" {
                    cfg.edit_document(|doc| doc.set("graphics", "mfg_unlocker", "auto"));
                }
            },
            mfg_unlocker::remove_mfg_unlocker,
        )?;
        let message = if removed.is_empty() {
            "No MFG Unlocker DLL found in bin\\mfg".into()
        } else {
            format!("Removed {}", removed.join(" and "))
        };
        self.toast(message, None);
        Ok(())
    }

    pub fn import_preset_file(&mut self, path: PathBuf) -> Result<()> {
        self.require_settings_writer()?;
        let (imported, target) = preset_library::stage_import(&self.root, &path, &self.presets)?;
        if let Err(err) = self.apply_template(&imported.preset) {
            let _ = fs::remove_file(target);
            self.reload_cfg();
            return Err(err);
        }
        let message = if imported.stripped_keys.is_empty() {
            format!("Imported {}", imported.preset.name)
        } else {
            format!("Removed {} from preset", imported.stripped_keys.join(", "))
        };
        self.preset_notice = (!imported.stripped_keys.is_empty()).then(|| message.clone());
        if self.preset_notice.is_some() {
            self.log(&message);
        }
        self.presets = preset_library::discover(&self.root);
        if let Some(index) = self.selected() {
            self.pictures.page = index.saturating_sub(BUILTIN_PRESETS.len()) / PIC_ROWS;
        }
        self.toast(message, self.undo.clone());
        Ok(())
    }
    pub fn export_preset_file(&mut self, path: PathBuf) -> Result<()> {
        let name = preset_library::display_name(self.active_preset());
        let picture = presets::capture_picture(&self.settings, name);
        let toml_text = presets::export_preset(&picture.settings, name);
        core::atomic(&path, toml_text.as_bytes()).context("Cannot write preset file")?;
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        self.toast(format!("Exported preset · {name}"), None);
        Ok(())
    }
    pub fn toggle_allow_custom_binary(&mut self) -> Result<()> {
        ensure!(self.launch.is_none(), "Close the game first");
        let next = !self.cfg.launcher.allow_custom_binary;
        self.cfg.launcher.allow_custom_binary = next;
        if self.writable() {
            self.save_now(
                if next {
                    "Custom larp.exe hash bypass enabled"
                } else {
                    "Custom larp.exe hash bypass disabled"
                },
                |c| {
                    c.launcher.allow_custom_binary = next;
                    Ok(())
                },
            )?;
        } else {
            let edit = store::preview_lmb(&self.root, &self.cfg)?;
            if let Some(edit) = edit {
                store::save(&self.root, &[edit])?;
            }
            self.saved = self.cfg.clone();
            self.stamp = file_stamp(&self.root);
        }
        match discover::discover(&self.root) {
            discover::Inventory::Verified(rel) => {
                self.version = rel.version.clone();
                self.release = Some(*rel);
                self.banner = None;
            }
            discover::Inventory::ReadOnly(reason) => {
                self.release = None;
                self.banner = Some(reason);
            }
        }
        self.recheck();
        self.toast(
            if next {
                "Custom larp.exe bypass ON (SHA-256 verification skipped)"
            } else {
                "Custom larp.exe bypass OFF (strict verification active)"
            }
            .into(),
            None,
        );
        Ok(())
    }
    pub fn import_saves_from(&mut self, dir: PathBuf) -> Result<()> {
        ensure!(self.writable(), "Read only");
        let root = self.root.clone();
        let tid = saves::import_title_id(&self.title_id(), &dir)?;
        self.start("Importing saves", move |_| {
            Ok(Job::Imported(saves::import_saves(
                &root, &tid, &dir, false,
            )?))
        })
    }
    fn refresh_saves(&mut self) {
        let tid = self.title_id();
        self.save_sources = saves::discover_save_sources(&self.root, &tid, &[]).unwrap_or_default();
        self.backups = saves::list_backups(&self.root, &tid).unwrap_or_default();
    }
    pub(crate) fn refresh_mods(&mut self) {
        self.mod_inv = mods::inventory::scan(&self.root, &self.cfg, self.local_app_data.as_deref());
        if self.mod_selected >= self.mod_inv.mods.len() {
            self.mod_selected = self.mod_inv.mods.len().saturating_sub(1);
        }
    }
    pub(crate) fn refresh_achievements(&mut self) {
        let tid = self.title_id();
        self.achievements = achievements::load_snapshot(&self.root, &tid);
        if self.ach_selected >= self.achievements.items.len() {
            self.ach_selected = self.achievements.items.len().saturating_sub(1);
        }
    }
    pub fn import_mods(&mut self, paths: Vec<PathBuf>) -> Result<()> {
        ensure!(self.writable(), "Read only");
        ensure!(!paths.is_empty(), "No files selected");
        let root = self.root.clone();
        let cfg = self.cfg.clone();
        ensure!(self.mod_review.is_none(), "Close the current import first");
        self.start("Checking mod files", move |_| {
            let plan = mods::router::prepare_import(&root, &paths, &cfg)?;
            Ok(Job::ModsPrepared(Box::new(plan)))
        })
    }
    pub fn install_vise_zip(&mut self, path: PathBuf) -> Result<()> {
        ensure!(mods::vise::is_vise_bundle_zip(&path), "Select a VISE bundle ZIP");
        self.import_mods(vec![path])
    }
    pub(crate) fn cache_dir(&self) -> PathBuf {
        frontier::resolved_cache_dir(&self.root, &self.cfg, self.local_app_data.as_deref())
    }
    fn finish_setup(&mut self) -> Result<()> {
        if !self.cfg.meta.setup_done {
            self.save_now("Setup complete", |c| {
                c.meta.setup_done = true;
                Ok(())
            })?;
        }
        if !self.smoke {
            let exes = preflight::runtime_exe_paths(&self.root);
            if let Err(e) = preflight::ensure_gpu_preference(&exes) {
                self.log(&format!("GPU preference: {e:#}"));
            }
            if let Err(e) = preflight::ensure_game_bar_registration(&exes) {
                self.log(&format!("Game Bar registration: {e:#}"));
            }
        }
        Ok(())
    }
    pub(crate) fn crash_fixes(&self) -> Vec<Fix> {
        self.crash
            .as_ref()
            .map(|d| launching::fixes(d, !matches!(self.hw.vendor_name(), "amd" | "intel")))
            .unwrap_or_default()
    }
    fn crash_fix(&mut self, fix: Fix) -> Result<Action> {
        let root = self.root.clone();
        match fix {
            Fix::CleanLaunch => {
                self.save_now("Clean Session enabled", |c| {
                    c.mods.clean_launch = true;
                    Ok(())
                })?;
                self.crash = None;
                self.goto(Page::Home);
                return Ok(Action::Play);
            }
            Fix::Heap => return self.activate(HEAP, 1, None),
            Fix::Skip(hashes) => {
                let merged = preflight::apply_skip_pipelines(&root, &hashes)?;
                self.reload_cfg();
                self.toast(
                    format!("{} shader pipeline(s) skipped next launch", merged.len()),
                    None,
                );
            }
            Fix::V3 => {
                preflight::apply_force_v3(&root)?;
                self.reload_cfg();
                self.toast("Next launch uses the x86-64-v3 build".into(), None);
            }
            Fix::ClearCache => return self.activate(CACHE_CLEAR, 1, None),
            Fix::Restore => {
                let last = store::list_snapshots(&root)?
                    .into_iter()
                    .next()
                    .context("No saved settings to restore yet")?;
                let id = store::restore(&root, &last.id, false)?;
                self.reload_cfg();
                self.toast(format!("Restored settings from {}", last.display_time), id);
            }
            Fix::Report => return self.activate(REPORT, 1, None),
            Fix::Dismiss => {
                self.crash = None;
                self.goto(Page::Home);
            }
        }
        Ok(Action::None)
    }
    pub(crate) fn banners(&self) -> Vec<Banner> {
        let mut out = vec![];
        if self.game_running || self.launch.is_some() {
            out.push(Banner {
                text: "Game is running — edit settings in F10 (changes reload automatically when you exit)".into(),
                buttons: vec![],
                alert: false,
            });
        }
        if self.external {
            out.push(Banner {
                text: "lmb.toml changed outside the launcher".into(),
                buttons: vec![(EXT_RELOAD, "Reload"), (EXT_KEEP, "Keep mine")],
                alert: true,
            });
        }
        if let Some(reason) = &self.launch_error {
            out.push(Banner {
                text: format!("Could not start the game · {reason}"),
                buttons: vec![(LOGS, "Open logs"), (LAUNCH_DISMISS, "Dismiss")],
                alert: true,
            });
        }
        if let Some(reason) = &self.banner {
            out.push(Banner {
                text: reason.clone(),
                buttons: vec![],
                alert: true,
            });
        }
        if self.cfg.launcher.allow_custom_binary
            || self
                .release
                .as_ref()
                .is_some_and(|r| r.custom_binary_bypass)
        {
            out.push(Banner {
                text: "Custom larp.exe bypass active — binary SHA-256 verification is skipped"
                    .into(),
                buttons: vec![(ALLOW_CUSTOM_EXE, "Disable bypass")],
                alert: true,
            });
        }
        if let Some(q) = &self.quarantine {
            out.push(Banner {
                text: format!(
                    "{} old shader file(s) moved to {}",
                    q.dxil_count,
                    q.quarantined_to.display()
                ),
                buttons: vec![(QUAR_RESTORE, "Restore shaders")],
                alert: false,
            });
        }
        if let Some(text) = &self.update_notice {
            out.push(Banner {
                text: text.clone(),
                buttons: vec![(UPDATE_DISMISS, "Dismiss")],
                alert: false,
            });
        }
        if let Some(text) = self.carry_status() {
            out.push(Banner {
                text,
                buttons: vec![],
                alert: false,
            });
        }
        if let Some(m) = &self.migration {
            if m.tree_tess_carryover && self.cfg.graphics.tree_tessellation_enabled {
                out.push(Banner {
                    text: "Tree tessellation is on".into(),
                    buttons: vec![(TREE_FIX, "Reset tree_tessellation_enabled to Off")],
                    alert: false,
                });
            }
            if m.migrated {
                out.push(Banner {
                    text: format!(
                        "Settings moved to lmb.toml · {} kept",
                        m.migrated_keys.len()
                    ),
                    buttons: vec![(MIG_DISMISS, "Dismiss")],
                    alert: false,
                });
            }
        }
        out
    }
    fn activate(&mut self, id: u32, dir: i32, fraction: Option<f32>) -> Result<Action> {
        use Page::*;
        let root = self.root.clone();
        if id != CONFIRM_CLEAN {
            self.cleanup.disarm();
        }
        if id != ACH_RESET {
            self.ach_reset_arm = None;
        }
        if !(ROW..TITLE).contains(&id) && !self.external {
            self.flush()?;
        }
        if self.launch.is_some() && id != CANCEL {
            return Ok(Action::None);
        }
        match id {
            NAV..=28 => self.goto(PAGES[(id - NAV) as usize]),
            PIC_OPEN => {
                self.presets = preset_library::discover(&root);
                self.goto(Pictures);
            }
            PIC_NEW..=PIC_END if self.page == Pictures => self.picture_action(id)?,
            HOME_ACHIEVEMENTS_PILL | TOOLS_ACHIEVEMENTS => self.goto(Achievements),
            ACH_FILTER_BASE..=2012 => {
                let idx = (id - ACH_FILTER_BASE) as usize;
                if let Some(&filter) = AchievementFilter::ALL.get(idx) {
                    self.ach_filter = filter;
                    self.scroll = 0.;
                    self.springs.remove(&902);
                }
            }
            ACH_SET_ENABLED => {
                let next = !self.cfg.achievements.enabled;
                self.save_now(
                    if next {
                        "Achievements enabled"
                    } else {
                        "Achievements disabled"
                    },
                    |c| {
                        c.achievements.enabled = next;
                        Ok(())
                    },
                )?;
            }
            ACH_SET_TOASTS => {
                const MODES: [&str; 3] = ["auto", "on", "off"];
                let cur = MODES
                    .iter()
                    .position(|&m| m == self.cfg.achievements.toasts)
                    .unwrap_or(0);
                let step = if dir < 0 { -1isize } else { 1isize };
                let next = MODES[(cur as isize + step).rem_euclid(MODES.len() as isize) as usize];
                let note = format!(
                    "Achievement toasts · {}",
                    achievements_view::toasts_label(next)
                );
                self.save_now(&note, |c| {
                    c.achievements.toasts = next.into();
                    Ok(())
                })?;
            }
            ACH_SET_SOUND => {
                let next = !self.cfg.achievements.sound;
                self.save_now(
                    if next {
                        "Achievement sound on"
                    } else {
                        "Achievement sound muted"
                    },
                    |c| {
                        c.achievements.sound = next;
                        Ok(())
                    },
                )?;
            }
            ACH_SET_VOLUME => {
                let step = if dir < 0 { -10i32 } else { 10i32 };
                let next = (i32::from(self.cfg.achievements.volume) + step).clamp(0, 100) as u8;
                let note = format!("Achievement volume · {next}%");
                self.save_now(&note, |c| {
                    c.achievements.volume = next;
                    Ok(())
                })?;
            }
            ACH_SET_POSITION => {
                const POS: [&str; 4] = ["top_center", "bottom_center", "top_right", "bottom_right"];
                let cur = POS
                    .iter()
                    .position(|&m| m == self.cfg.achievements.position)
                    .unwrap_or(0);
                let step = if dir < 0 { -1isize } else { 1isize };
                let next = POS[(cur as isize + step).rem_euclid(POS.len() as isize) as usize];
                let note = format!(
                    "Achievement position · {}",
                    achievements_view::position_label(next)
                );
                self.save_now(&note, |c| {
                    c.achievements.position = next.into();
                    Ok(())
                })?;
            }
            ACH_SET_HIDE_SECRETS => {
                let next = !self.cfg.achievements.hide_secrets;
                self.save_now(
                    if next {
                        "Secret achievements hidden"
                    } else {
                        "Secret achievements revealed"
                    },
                    |c| {
                        c.achievements.hide_secrets = next;
                        Ok(())
                    },
                )?;
            }
            ACH_SET_PROGRESS_TOASTS => {
                let next = !self.cfg.achievements.progress_toasts;
                self.save_now(
                    if next {
                        "Progress toasts on"
                    } else {
                        "Progress toasts off"
                    },
                    |c| {
                        c.achievements.progress_toasts = next;
                        Ok(())
                    },
                )?;
            }
            ACH_IMPORT => {
                ensure!(self.writable(), "Read only");
                launch::ensure_idle(&root)?;
                let tid = self.title_id();
                let local = self.local_app_data.clone();
                self.start("Importing achievements", move |_| {
                    launch::ensure_idle(&root)?;
                    Ok(Job::AchievementsImported(
                        achievements::import_external_progress(&root, &tid, local.as_deref())?,
                    ))
                })?;
            }
            ACH_RESET => {
                ensure!(self.writable(), "Read only");
                launch::ensure_idle(&root)?;
                if self.ach_reset_armed() {
                    self.ach_reset_arm = None;
                    let tid = self.title_id();
                    let res = achievements::reset_progress_with_backup(&root, &tid)?;
                    self.refresh_achievements();
                    let msg = match res
                        .backup_path
                        .as_ref()
                        .and_then(|p| p.file_name())
                        .map(|n| n.to_string_lossy().into_owned())
                    {
                        Some(name) => format!("Progress reset · backup saved ({name})"),
                        None => "Achievement progress cleared".into(),
                    };
                    self.toast(msg, None);
                } else {
                    self.ach_reset_arm = Some(Instant::now() + Duration::from_secs(5));
                    self.toast(
                        "Click Reset again within 5s to confirm (backup saved)".into(),
                        None,
                    );
                }
            }
            ACH_ITEM_BASE..=2355 => {
                let idx = (id - ACH_ITEM_BASE) as usize;
                if idx < self.achievements.items.len() {
                    self.ach_selected = idx;
                }
            }
            BEER_RR => self.toggle_beer_rr()?,
            HOME_MODS_PILL => {
                if self.cfg.mods.clean_launch || self.mod_inv.mods_active(false) {
                    let next = !self.cfg.mods.clean_launch;
                    self.save_now(
                        if next {
                            "Clean Session ON · Mods bypassed"
                        } else {
                            "Clean Session OFF · Mods enabled"
                        },
                        |c| {
                            c.mods.clean_launch = next;
                            Ok(())
                        },
                    )?;
                } else {
                    self.goto(Mods);
                }
            }
            MOD_CLEAN_LAUNCH => {
                let next = !self.cfg.mods.clean_launch;
                self.save_now(
                    if next {
                        "Clean Session ON · Mods bypassed"
                    } else {
                        "Clean Session OFF · Mods enabled"
                    },
                    |c| {
                        c.mods.clean_launch = next;
                        Ok(())
                    },
                )?;
            }
            MOD_VISE_INSTALL => {
                ensure!(self.writable(), "Read only");
                let http = self.http.clone();
                let cfg = self.cfg.clone();
                let cur_ver = self.mod_inv.vise.version().map(str::to_owned);
                let has_newer = self
                    .vise_latest
                    .as_ref()
                    .is_some_and(|rel| cur_ver.as_deref() != Some(rel.version.as_str()));
                if !self.mod_inv.vise_installed() || has_newer {
                    launch::ensure_idle(&root)?;
                    self.start("Installing VISE", move |p| {
                        launch::ensure_idle(&root)?;
                        Ok(Job::ViseInstalled(mods::vise::install_vise_online(
                            &root,
                            &cfg,
                            &*http,
                            Some(&p),
                        )?))
                    })?;
                } else {
                    self.start("Checking VISE release", move |_| {
                        Ok(Job::ViseChecked(mods::vise::check_latest_vise(
                            &cfg.mods.vise_release_url,
                            &*http,
                        )?))
                    })?;
                }
            }
            MOD_VISE_ROLLBACK => {
                ensure!(self.writable(), "Read only");
                launch::ensure_idle(&root)?;
                let cfg = self.cfg.clone();
                self.start("Rolling back VISE", move |_| {
                    launch::ensure_idle(&root)?;
                    Ok(Job::ViseRolledBack(mods::vise::rollback_vise(&root, &cfg)?))
                })?;
            }
            MOD_VISE_MASTER => {
                ensure!(self.writable(), "Read only");
                let enable = !self.mod_inv.vise_active();
                let on = mods::vise::toggle_vise_master(&root, enable)?;
                self.refresh_mods();
                self.recheck();
                self.toast(
                    if on {
                        "VISE Mod Loader enabled".into()
                    } else {
                        "VISE Mod Loader paused".into()
                    },
                    None,
                );
            }
            MOD_VISE_MENU => {
                ensure!(self.writable(), "Read only");
                let enable = self.mod_inv.vise_menu_enabled != Some(true);
                let on = mods::vise::toggle_vise_menu(&root, enable)?;
                self.refresh_mods();
                self.recheck();
                self.toast(
                    if on {
                        "VISE Trainer Menu (F4) enabled".into()
                    } else {
                        "VISE Trainer Menu (F4) disabled".into()
                    },
                    None,
                );
            }
            MOD_VISE_ZIP => {
                ensure!(self.writable(), "Read only");
                return Ok(Action::PickViseZip);
            }
            MOD_CONFIRM..=MOD_BACKUP => return self.review_action(id),
            MOD_ENABLE | MOD_DISABLE => {
                ensure!(self.writable(), "Read only");
                let entries: Vec<_> = self.filtered_mod_indices().into_iter().map(|i| &self.mod_inv.mods[i]).collect();
                let result = mods::inventory::toggle_filtered(&root, &entries, id == MOD_ENABLE);
                self.refresh_mods();
                self.recheck();
                self.mod_delete_arm = None;
                let count = result?;
                self.toast(format!("Changed {count} mods in this filter"), None);
            }
            MOD_FOLDER => {
                ensure!(self.writable(), "Read only");
                return Ok(Action::PickModFolder);
            }
            MOD_ADD => {
                ensure!(self.writable(), "Read only");
                return Ok(Action::PickModFiles);
            }
            MOD_OPEN_ROOT => {
                let dir = mods::ensure_mods_dirs(&root)?;
                return Ok(Action::Open(dir));
            }
            MOD_FILTER_BASE..=98 => {
                let idx = (id - MOD_FILTER_BASE) as usize;
                if let Some(&f) = ModFilter::ALL.get(idx) {
                    self.mod_filter = f;
                    self.scroll = 0.;
                }
            }
            MOD_ITEM_BASE..MOD_CONFLICT_FIX => {
                let mod_idx = ((id - MOD_ITEM_BASE) / 4) as usize;
                let slot = (id - MOD_ITEM_BASE) % 4;
                let entry = self
                    .mod_inv
                    .mods
                    .get(mod_idx)
                    .context("Mod no longer present")?
                    .clone();
                self.mod_selected = mod_idx;
                match slot {
                    0 => {
                        // Pointer click selects row; Keyboard/Gamepad Enter/A toggles it directly
                        if self.mode != InputMode::Pointer {
                            ensure!(self.writable(), "Read only");
                            let on = mods::inventory::toggle_mod(&root, &entry)?;
                            self.refresh_mods();
                            self.recheck();
                            self.toast(
                                format!(
                                    "{} {}",
                                    entry.name,
                                    if on { "enabled" } else { "disabled" }
                                ),
                                None,
                            );
                        }
                    }
                    1 => {
                        ensure!(self.writable(), "Read only");
                        let on = mods::inventory::toggle_mod(&root, &entry)?;
                        self.refresh_mods();
                        self.recheck();
                        self.toast(
                            format!("{} {}", entry.name, if on { "enabled" } else { "disabled" }),
                            None,
                        );
                    }
                    2 => return Ok(Action::Reveal(entry.path)),
                    3 => {
                        ensure!(self.writable(), "Read only");
                        if self.mod_delete_armed_for(&entry.id) {
                            self.mod_delete_arm = None;
                            mods::inventory::remove_mod(&root, &entry)?;
                            self.refresh_mods();
                            self.recheck();
                            self.toast(format!("Removed {}", entry.name), None);
                        } else {
                            self.mod_delete_arm =
                                Some((entry.id.clone(), Instant::now() + Duration::from_secs(5)));
                            self.toast(
                                format!("Press Sure? within 5s to remove {}", entry.name),
                                None,
                            );
                        }
                    }
                    _ => {}
                }
            }
            MOD_CONFLICT_FIX..=1_000_099 => {
                ensure!(self.writable(), "Read only");
                let c_idx = (id - MOD_CONFLICT_FIX) as usize;
                let conflict = self
                    .mod_inv
                    .conflicts
                    .get(c_idx)
                    .context("Conflict no longer present")?
                    .clone();
                let mut cfg_copy = self.cfg.clone();
                let note = mods::inventory::resolve_conflict(&root, &conflict, &mut cfg_copy)?;
                if cfg_copy != self.cfg {
                    self.save_now(&note, |c| {
                        *c = cfg_copy;
                        Ok(())
                    })?;
                } else {
                    self.toast(note, None);
                }
                self.refresh_mods();
                self.recheck();
            }
            MOD_DIR_SCRIPTS..=MOD_DIR_ROOT => {
                let rel = match id {
                    MOD_DIR_SCRIPTS => "bin/scripts",
                    MOD_DIR_PLUGINS => "bin/plugins",
                    MOD_DIR_STREAM => "bin/mods/stream",
                    _ => "mods",
                };
                let dir = core::inside(&root, Path::new(rel))?;
                fs::create_dir_all(&dir)?;
                return Ok(Action::Open(dir));
            }
            GAME if !self.writable() => bail!("Read only"),
            GAME => self.goto(Setup(1)),
            DEVELOPER => return Ok(Action::DeveloperMode),
            PAGEFILE_SETTINGS => return Ok(Action::PagefileSettings),
            POWER_SETTINGS => return Ok(Action::PowerSettings),
            CLEAN | CONFIRM_CLEAN => self.clean_old(id == CONFIRM_CLEAN)?,
            BROWSE => {
                self.require_settings_writer()?;
                return Ok(Action::Pick);
            }
            TITLE..RESTORE => {
                let dir = self
                    .titles
                    .get((id - TITLE) as usize)
                    .context("Game not found")?
                    .clone();
                self.choose(dir)?;
            }
            NEXT => match self.page {
                Setup(1) if self.game.is_none() => self.goto(Graphics),
                Setup(1) => {
                    self.goto(Setup(2));
                }
                Setup(2) => {
                    let profile = self.cfg.meta.profile.trim().to_ascii_lowercase();
                    let unset = matches!(profile.as_str(), "" | "auto" | "default");
                    if !self.cfg.meta.setup_done
                        && unset
                        && self.settings.get("meta", "launcher_preset").is_none()
                        && self.selected().is_none()
                        // A player may have tuned graphics before choosing a game.
                        && !REGISTRY.iter().any(|def| {
                            def.preset_scope == PresetScope::Quality
                                && self.settings.get(def.section, def.key).is_some()
                        })
                        && self.settings.section("raw_block").next().is_none()
                    {
                        self.preset(self.recommended())?
                    }
                    self.goto(Setup(3))
                }
                _ => {}
            },
            BACK => self.goto(match self.page {
                Setup(n) if n > 1 => Setup(n - 1),
                Pictures => Graphics,
                Shader | Saves | Snapshots | Overlay | Lighting | Diagnostics => Tools,
                _ => Home,
            }),
            PLAY | DONE => {
                ensure!(!self.busy(), "Wait for the current operation");
                if self.page == Setup(3) {
                    self.finish_setup()?;
                }
                if self.page == Setup(3) && self.first_steam {
                    if let Err(e) = self.tool() {
                        self.optional_failed(e)
                    } else {
                        self.after = Some(id);
                    }
                } else if id == DONE {
                    self.goto(Home)
                } else if self.game.is_none() && self.writable() {
                    self.goto(Setup(1))
                } else if let Some(reason) = &self.banner {
                    bail!("{reason}");
                } else {
                    self.commit_edits(false)?;
                    self.flush()?;
                    return Ok(Action::Play);
                }
            }
            CANCEL => {
                if let Some(l) = &mut self.launch {
                    l.canceled = true;
                    if let Err(e) = l.process.kill() {
                        self.log(&format!("Cancel: {e:#}"));
                    }
                    self.toast("Stopping the game…".into(), None);
                }
            }
            PRESET..=14 => self.preset((id - PRESET) as usize)?,
            SETTINGS_COMMON | SETTINGS_ALL if self.page.list() => {
                self.all_settings = id == SETTINGS_ALL;
                self.reset_list();
            }
            RAW_TOGGLE => {
                self.raw_tweaks = !self.raw_tweaks;
                self.focus = RAW_TOGGLE;
            }
            CHOICE..TEMPLATE => {
                let row = self.open_choice.context("Setting unavailable")?;
                let value = self
                    .choices(row)
                    .get((id - CHOICE) as usize)
                    .context("Setting unavailable")?
                    .0
                    .clone();
                self.set_row(row, &value)?;
                self.open_choice = None;
                self.focus = ROW + row as u32;
                self.reveal = true;
            }
            TEMPLATE.. => {
                let i = (id - TEMPLATE) as usize;
                ensure!(
                    self.preset_open && self.items().contains(&Item::Preset(i)),
                    "Preset unavailable"
                );
                self.preset(i)?;
                self.preset_open = false;
                self.focus = self.first_row();
                self.reveal = true;
            }
            EXT_RELOAD => {
                self.reload_cfg();
                self.toast("Reloaded lmb.toml".into(), None);
            }
            EXT_KEEP => {
                let disk = store::load_lmb(&root)?;
                self.cfg.rebase_document(&self.saved, &disk);
                self.saved = disk;
                self.recheck();
                self.external = false;
                self.pending = None;
                self.stamp = file_stamp(&root);
                self.note = "Kept launcher settings".into();
                self.commit()?;
            }
            MIG_DISMISS => {
                if let Some(m) = &mut self.migration {
                    m.migrated = false;
                }
            }
            TREE_FIX => self.save_now("Tree tessellation off", |c| {
                c.graphics.tree_tessellation_enabled = false;
                Ok(())
            })?,
            QUAR_RESTORE => {
                let notice = self.quarantine.clone().context("Nothing to restore")?;
                migrate::restore_quarantined_shader_replace(&root, &notice.quarantined_to)?;
                self.quarantine = None;
                self.toast("Shader files restored".into(), None);
            }
            LAUNCH_DISMISS => self.launch_error = None,
            UPDATE_DISMISS => self.acknowledge_update()?,
            OLD_CACHE => {
                ensure!(self.writable(), "Read only");
                self.carry_settled()?;
                let old = self.old_cache().context("No old shader cache found")?;
                self.start("Deleting old shader cache", move |_| {
                    launch::ensure_idle(&root)?;
                    Ok(Job::OldCache(frontier::remove_old_cache(&old)?))
                })?;
            }
            UPDATE_CHECK => {
                self.start_update_check(true);
            }
            UPDATE_SKIP => {
                let tag = self
                    .update
                    .as_ref()
                    .map(|u| u.tag.clone())
                    .context("No update to skip")?;
                let tag_copy = tag.clone();
                self.save_now("Skipped release version", move |c| {
                    c.updates.skipped_version = tag_copy;
                    Ok(())
                })?;
                self.update = None;
                self.update_check_state = UpdateCheckState::Skipped(format!("Skipped {tag}"));
                self.toast(
                    format!("Skipped {tag} · Newer releases will still notify"),
                    None,
                );
            }
            UPDATE_OPEN => {
                let url = self
                    .update
                    .as_ref()
                    .map(updater::ReleaseInfo::release_page_url)
                    .unwrap_or_else(|| RELEASES.into());
                return Ok(Action::Draft(url));
            }
            UPDATE_APPLY => {
                ensure!(self.writable(), "Read only");
                updater::ensure_idle_for_update(&root)?;
                let info = self.update.clone().context("No update available")?;
                ensure!(info.has_download(), "No update package");
                let http = self.http.clone();
                self.start_update("Updating launcher", move |prog| {
                    Ok(Job::Updated(updater::download_and_apply_update(
                        &root,
                        &info,
                        &*http,
                        Some(&prog),
                    )?))
                })?;
            }
            UPDATE_ROLLBACK => {
                ensure!(self.writable(), "Read only");
                updater::ensure_idle_for_update(&root)?;
                ensure!(
                    updater::available_rollback(&root).is_some(),
                    "No previous update backup available"
                );
                self.start_update("Rolling back previous update", move |_prog| {
                    Ok(Job::Updated(updater::rollback_previous_update(
                        &root, true,
                    )?))
                })?;
            }
            GUARD..CRASH => {
                let (g, f) = (((id - GUARD) / 4) as usize, ((id - GUARD) % 4) as usize);
                let fix = self
                    .guardrails
                    .get(g)
                    .and_then(|r| r.fixes.get(f))
                    .context("Fix unavailable")?
                    .clone();
                let mut note_override = None;
                self.save_now(&fix.label, |c| {
                    note_override = frontier::apply_guardrail_fix_with_root(&root, c, &fix.action)?;
                    Ok(())
                })?;
                self.refresh_mods();
                self.recheck();
                if let Some(msg) = note_override {
                    self.toast(msg, None);
                }
            }
            CRASH..SAVE_SOURCE => {
                let fix = self
                    .crash_fixes()
                    .get((id - CRASH) as usize)
                    .context("Action unavailable")?
                    .clone();
                return self.crash_fix(fix);
            }
            SHADERS => self.goto(Shader),
            SAVES => {
                self.refresh_saves();
                self.goto(Saves)
            }
            HISTORY => {
                self.snapshots = store::list_snapshots(&root)?;
                self.goto(Snapshots)
            }
            OVERLAY_PAGE => self.goto(Overlay),
            HOME_DLC_ULTIMATE | HOME_DLC_VICE_CITY if self.writable() => {
                self.toggle_home_dlc(id)?
            }
            MFG_DOWNLOAD => self.download_mfg_unlocker(|| {
                mfg_unlocker::RELEASE.download(&updater::WinHttpClient)
            })?,
            MFG_INSTALL => {
                ensure!(!self.busy(), "Wait for the current operation");
                ensure!(
                    self.mfg_controls_visible(),
                    "MFG Unlocker setup is unavailable"
                );
                self.require_settings_writer()?;
                return Ok(Action::PickMfgUnlocker);
            }
            MFG_REMOVE => {
                ensure!(!self.busy(), "Wait for the current operation");
                self.remove_mfg_unlocker_file()?;
            }
            PRESET_IMPORT if self.writable() => return Ok(Action::PickPresetImport),
            PRESET_EXPORT => {
                let file = format!("lmb-preset-{}.toml", core::nonce());
                self.export_preset_file(root.join(file))?;
            }
            ALLOW_CUSTOM_EXE => self.toggle_allow_custom_binary()?,
            CACHE_PICK if self.writable() => return Ok(Action::PickCache),
            CACHE_PORTABLE if self.writable() => self.use_portable_cache()?,
            CACHE_RESET if self.writable() => {
                self.save_now("Shader cache reset to default", |c| {
                    c.meta.cache_dir.clear();
                    Ok(())
                })?;
                self.refresh_cache_size();
            }
            CACHE_OPEN => {
                let dir = self.cache_dir();
                fs::create_dir_all(&dir)
                    .with_context(|| format!("Cannot open {}", dir.display()))?;
                return Ok(Action::Open(dir));
            }
            CACHE_CLEAR => {
                ensure!(self.writable(), "Read only");
                self.carry_settled()?;
                let dir = self.cache_dir();
                self.start("Clearing shader cache", move |_| {
                    launch::ensure_idle(&root)?;
                    Ok(Job::Cache(frontier::clear_cache(&dir)?))
                })?;
            }
            SAVE_BACKUP => {
                ensure!(self.writable(), "Read only");
                let tid = self.title_id();
                self.start("Backing up saves", move |_| {
                    Ok(Job::Backup(saves::backup_saves(&root, &tid)?))
                })?;
            }
            SAVE_PICK if self.writable() => return Ok(Action::PickSave),
            SAVE_SOURCE..BACKUP => {
                let source = self
                    .save_sources
                    .get((id - SAVE_SOURCE) as usize)
                    .context("Save folder not found")?
                    .path
                    .clone();
                self.import_saves_from(source)?;
            }
            BACKUP..900 => {
                ensure!(self.writable(), "Read only");
                let dir = self
                    .backups
                    .get((id - BACKUP) as usize)
                    .context("Backup not found")?
                    .clone();
                let tid = self.title_id();
                self.start("Restoring saves", move |_| {
                    Ok(Job::Imported(saves::restore_backup(&root, &tid, &dir)?))
                })?;
            }
            DIAG_PAGE => self.goto(Diagnostics),
            LIGHT_PAGE => self.goto(Lighting),
            LIGHT_FIRST..=LIGHT_LAST | LIGHT_RESET | NR_FIRST..=NR_LAST | BEER_RESTORE => {
                self.save_now("Lighting and rendering", |cfg| {
                    match id {
                        LIGHT_RESET => for key in LIGHT_KEYS { cfg.overrides.remove(key); },
                        BEER_RESTORE => beer_rr::restore(cfg),
                        NR_FIRST..=NR_LAST => {
                            let g = &mut cfg.graphics;
                            [g.dlss_nr_intensity, g.dlss_nr_structure, g.dlss_nr_tone, g.dlss_nr_skin] =
                                NR_LOOKS[(id - NR_FIRST) as usize].1;
                        }
                        _ => adjust_light(cfg, id),
                    }
                    Ok(())
                })?;
            }
            LIGHT_HELP => {
                use windows::{Win32::UI::WindowsAndMessaging::*, core::w};
                // SAFETY: the title and text are static UTF-16 strings.
                unsafe {
                    let _ = MessageBoxW(None, w!("高光压缩可减弱灯光亮度。细光线抑制可减淡放射状亮线，也可能削弱细小亮纹。建议从 20% 开始。\n曝光按 SDR 和 HDR 分开调整，每档 0.25 EV。重置只清除这四项。\nDLSS 5 预设依次为原始、自然、增强，仅调整参数。恢复按钮可撤销最近一次开启 Beer RR 时的五项设置。\n修改后重新启动游戏。"), w!("光照与渲染"), MB_OK);
                }
            }
            DIAG_FIRST..=DIAG_LAST | DIAG_ALL | DIAG_NONE => {
                self.save_now("Performance diagnostics", |cfg| {
                    let mut flags = diagnostic_flags(cfg);
                    match id {
                        DIAG_ALL => flags.fill(true),
                        DIAG_NONE => flags.fill(false),
                        _ => flags[(id - DIAG_FIRST) as usize] ^= true,
                    }
                    cfg.graphics.minc_pad_trace = if flags[5] { "on" } else { "off" }.into();
                    cfg.graphics.minc_drive_trace = if flags[4] { "on" } else { "off" }.into();
                    for (key, on) in frontier::DIAGNOSTIC_KEYS.into_iter().zip(flags) {
                        if on {
                            cfg.overrides.insert(key.into(), "1".into());
                        } else {
                            cfg.overrides.remove(key);
                        }
                    }
                    Ok(())
                })?;
            }
            DIAG_EXPORT => {
                self.start("Exporting diagnostics", move |_| Ok(Job::PerformanceZip(export_diagnostics(&root)?)))?;
            }
            LOGS => {
                let dir = core::inside(&root, Path::new("logs"))?;
                fs::create_dir_all(&dir)?;
                return Ok(Action::Open(dir));
            }
            LMB_FILE | OVERRIDES => {
                let path = core::inside(&root, Path::new("lmb.toml"))?;
                if !path.try_exists()? {
                    self.save_now("Created lmb.toml", |_| Ok(()))?;
                    if !path.try_exists()? {
                        store::save_lmb(&root, &self.cfg, "Created lmb.toml")?;
                        self.stamp = file_stamp(&root);
                    }
                }
                ensure!(
                    fs::symlink_metadata(&path)?.file_type().is_file(),
                    "Cannot open lmb.toml"
                );
                return Ok(Action::Open(path));
            }
            REPORT_REVEAL => {
                return Ok(Action::Reveal(
                    self.last_report.clone().context("Create a report first")?,
                ));
            }
            MORE => self.offset += PAGE_SIZE,
            PREV => self.offset = self.offset.saturating_sub(PAGE_SIZE),
            UNDO | RESTORE..GUARD => {
                ensure!(self.writable(), "Read only");
                let name = if id == UNDO {
                    self.undo.clone()
                } else {
                    self.snapshots
                        .get(self.offset + (id - RESTORE) as usize)
                        .map(|s| s.id.clone())
                }
                .context("Snapshot not found")?;
                let restored = store::restore(&root, &name, id == UNDO)?;
                self.reload_cfg();
                if id != UNDO {
                    self.snapshots = store::list_snapshots(&root)?;
                }
                self.toast("Settings restored".into(), restored)
            }
            ROW..TITLE => self.row_activate((id - ROW) as usize, dir, fraction)?,
            STEAM if self.page == Setup(3) => self.first_steam = !self.first_steam,
            CONSENT => self.close_steam = !self.close_steam,
            STEAM => self.tool()?,
            ACCOUNT => {
                if !self.steam.is_empty() {
                    self.account = (self.account + 1) % self.steam.len();
                    self.check_steam();
                }
            }
            INCLUDE_SAVE => self.include_save = !self.include_save,
            #[cfg(windows)]
            DESKTOP => {
                ensure!(self.writable(), "Read only");
                ensure!(
                    !self.smoke,
                    "Desktop shortcuts unavailable during smoke tests"
                );
                desktop::create(&root, &desktop::folder()?)?;
                self.toast("Desktop shortcut created".into(), None);
            }
            REPORT => {
                let include_save = std::mem::take(&mut self.include_save);
                let version = self.version.clone();
                let libraries = self.libraries.clone();
                let hw = self.hw.clone();
                self.start("Creating report", move |_| {
                    let canaries = report::runtime_canaries(&root, &libraries);
                    Ok(Job::Report(report::build(report::ReportPlan {
                        root: &root,
                        include_save,
                        version: &version,
                        canaries: &canaries.iter().map(String::as_str).collect::<Vec<_>>(),
                        hardware: Some(&hw),
                    })?))
                })?;
            }
            #[cfg(windows)]
            HEAP => {
                ensure!(self.writable(), "Read only");
                let target = nv_heap::target(self.hw.vendor, self.hw.dedicated_mib)
                    .or_else(|| (self.hw.vendor == Some(0x10de)).then_some(2048));
                let gpu = self.hw.gpu.clone().unwrap_or_else(|| "NVIDIA".into());
                let driver = self
                    .hw
                    .driver_version
                    .clone()
                    .unwrap_or_else(|| "unknown".into());
                let leaf = self
                    .release
                    .as_ref()
                    .and_then(|rel| rel.exe.file_name().and_then(|n| n.to_str()))
                    .unwrap_or("larp.exe")
                    .to_owned();
                let existing = self.heap.clone();
                self.start("Updating NVIDIA profile", move |_| {
                    let dir = nv_heap::profile_dir()?;
                    let mut r = match existing {
                        Some(mut rec) => {
                            rec.reload_from_disk(&dir)?;
                            if let Some(t) = target {
                                rec.repair_target(&dir, t)?;
                            }
                            rec
                        }
                        None => {
                            let t = target.context("NVIDIA GPU required for shader heap fix")?;
                            nv_heap::Record::observe(&dir, &gpu, &driver, &leaf, Some(t), None)?
                        }
                    };
                    let err = r
                        .fix_once(&root, &dir, true)
                        .err()
                        .map(|e| format!("{e:#}"));
                    Ok(Job::Heap(r, err))
                })?
            }
            #[cfg(not(windows))]
            HEAP => bail!("NVIDIA profile tools need Windows"),
            #[cfg(windows)]
            LARGE_PAGES => {
                if self.large_pages == large_pages::LargePageStatus::Available
                    || matches!(
                        self.large_pages_note,
                        Some(
                            LargePageNotice::EnabledNeedsSignOut
                                | LargePageNotice::GrantedRebootAndRunAsAdmin
                        )
                    )
                {
                    return Ok(Action::None);
                }
                self.start("Enabling 2 MB Large Pages", move |_| {
                    Ok(Job::LargePages(
                        large_pages::enable_for_current_user().map_err(|e| format!("{e:#}")),
                    ))
                })?
            }
            #[cfg(not(windows))]
            LARGE_PAGES => bail!("2 MB Large Pages setup requires Windows"),
            #[cfg(windows)]
            PAGEFILE => self.start("Setting the Windows pagefile", move |_| {
                Ok(Job::Pagefile(
                    pagefile::fix_for_this_pc().map_err(|e| format!("{e:#}")),
                ))
            })?,
            #[cfg(not(windows))]
            PAGEFILE => bail!("The pagefile fix requires Windows"),
            _ => {}
        }
        Ok(Action::None)
    }
    fn tool(&mut self) -> Result<()> {
        ensure!(self.writable(), "Read only");
        let (steam, account) = self
            .steam
            .get(self.account)
            .context("No Steam account found. Sign into Steam once and restart the launcher.")?
            .clone();
        let exe = core::current_launcher_exe(&self.root);
        let art = core::art::search_dirs(
            &self.root,
            self.game.as_ref().and_then(|g| g.parent()),
            Some(&self.art),
        );
        let smoke = self.smoke;
        let consent = std::mem::take(&mut self.close_steam);
        self.start("Adding Steam shortcut", move |_| {
            ensure!(exe.is_file(), "Cannot locate launcher executable");
            let plan = steam::Install {
                steam: &steam,
                account,
                exe: &exe,
                art: &art,
                proton: false,
            };
            if smoke {
                steam::smoke_install(plan)?;
            } else {
                steam::apply_with_consent(plan, consent)?;
            }
            Ok(Job::Steam)
        })
    }
    pub fn publish(&mut self, h: &HitMap, mask: u32) {
        self.displayed = self.packet.stamp();
        self.hits.copy_display(h);
        self.mask = mask;
    }
    pub fn soft_publish(&mut self) {
        self.displayed = self.packet.stamp();
        self.hits.copy_display(self.packet.hits());
        self.mask = self.packet.slot_mask();
    }
    pub fn busy(&self) -> bool {
        self.task.is_some()
    }
    pub fn finishing(&self) -> bool {
        self.busy() || self.carry_job.is_some()
    }
    pub fn polling(&self) -> bool {
        self.busy()
            || self.carry_job.is_some()
            || self.probe.is_some()
            || self.pending.is_some()
            || self.health_job.is_some()
            || self.update_job.is_some()
            || self.launch.is_some()
            || self.cleanup.pending()
            || self.cleanup.armed()
            || self.mod_delete_arm.is_some()
    }
    pub fn clear_pointer(&mut self, leave: bool) {
        if leave {
            self.pointer = None;
            if self.hover == Some(self.focus) {
                self.focus = 0;
            }
            self.hover = None
        } else {
            self.down = None
        }
    }
    pub fn prepare_close(&mut self) {
        if let Err(e) = self.commit_edits(false).and_then(|_| self.flush()) {
            self.log(&format!("Close: unsaved changes dropped: {e:#}"));
        }
        self.closing();
    }
    pub fn preflight(&mut self) -> Result<()> {
        self.commit_edits(false)?;
        self.flush()?;
        ensure!(self.launch.is_none(), "The game is already starting");
        if let Some(reason) = &self.banner {
            bail!("{reason}")
        }
        if let Err(e) = launch::preflight(&self.root, &self.hw) {
            let reason = format!("{e:#}");
            if reason.contains("Select target executable") {
                self.game = None;
                self.goto(Page::Setup(1));
            } else if reason.contains("conflict") {
                self.goto(Page::Graphics);
            } else if reason.contains("Refresh") || reason.contains("display rate") {
                self.goto(Page::Display)
            }
            return Err(e);
        }
        let progress = self.root.join("logs/prewarm-progress.json");
        if progress.is_file() {
            fs::remove_file(&progress).context("Cannot reset launch progress")?;
        }
        Ok(())
    }
    pub(crate) fn wheel(&mut self, notches: f32) {
        if self.page.list() && self.detail_limit > 0.
            && self.pointer.zip(self.detail_view).is_some_and(|((x, y), rect)| rect.contains(x, y))
        {
            self.detail_scroll = (self.detail_scroll - notches * 60.).clamp(0., self.detail_limit);
            return;
        }
        if self.page.list() || matches!(self.page, Page::Mods | Page::Achievements) {
            self.scroll = (self.scroll - notches * 132.).clamp(0., self.scroll_max);
        } else if self.page == Page::Snapshots {
            if notches < 0. && self.offset + PAGE_SIZE < self.snapshots.len() {
                self.offset += PAGE_SIZE;
            } else if notches > 0. {
                self.offset = self.offset.saturating_sub(PAGE_SIZE);
            }
        }
    }
    fn list_step(&mut self, key: u32) -> bool {
        if self.page == Page::Achievements
            && (ACH_ITEM_BASE..ACH_ITEM_BASE + 256).contains(&self.focus)
        {
            let visible = self.filtered_achievement_indices();
            let cur_idx = (self.focus - ACH_ITEM_BASE) as usize;
            let Some(pos) = visible.iter().position(|&idx| idx == cur_idx) else {
                return false;
            };
            let next_pos = if key == 38 {
                pos.checked_sub(1)
            } else {
                Some(pos + 1).filter(|&n| n < visible.len())
            };
            if let Some(np) = next_pos {
                let next_idx = visible[np];
                self.ach_selected = next_idx;
                self.focus = ACH_ITEM_BASE + next_idx as u32;
                self.reveal = true;
                return true;
            }
            return false;
        }
        if self.page == Page::Mods && (MOD_ITEM_BASE..MOD_CONFLICT_FIX).contains(&self.focus) {
            let visible = self.filtered_mod_indices();
            let cur_idx = ((self.focus - MOD_ITEM_BASE) / 4) as usize;
            let slot = (self.focus - MOD_ITEM_BASE) % 4;
            let Some(pos) = visible.iter().position(|&idx| idx == cur_idx) else {
                return false;
            };
            let next_pos = if key == 38 {
                pos.checked_sub(1)
            } else {
                Some(pos + 1).filter(|&n| n < visible.len())
            };
            if let Some(np) = next_pos {
                let next_idx = visible[np];
                self.mod_selected = next_idx;
                self.focus = MOD_ITEM_BASE + next_idx as u32 * 4 + slot;
                self.reveal = true;
                return true;
            }
            return false;
        }
        if !self.page.list() {
            return false;
        }
        let ids: Vec<u32> = self
            .items()
            .iter()
            .filter_map(|item| match item {
                Item::Row(i) => Some(ROW + *i as u32),
                Item::Head(Section::Raw) => Some(RAW_TOGGLE),
                Item::Preset(i) => Some(TEMPLATE + *i as u32),
                Item::Choice(_, j) => Some(CHOICE + *j as u32),
                Item::Guard(i) if self.writable() && !self.guardrails[*i].fixes.is_empty() => {
                    Some(GUARD + *i as u32 * 4)
                }
                Item::MfgUnlocker if self.writable() && !self.busy() => Some(
                    if mfg_unlocker::installed_mfg_unlockers(&self.root)
                        .next()
                        .is_some()
                    {
                        MFG_INSTALL
                    } else {
                        MFG_DOWNLOAD
                    },
                ),
                Item::Guard(_) | Item::Head(_) | Item::MfgUnlocker => None,
            })
            .collect();
        let Some(at) = ids.iter().position(|id| *id == self.focus) else {
            return false;
        };
        let next = if key == 38 {
            at.checked_sub(1)
        } else {
            Some(at + 1).filter(|n| *n < ids.len())
        };
        match next {
            Some(n) => {
                self.focus = ids[n];
                self.reveal = true;
                true
            }
            None => false,
        }
    }
    pub fn input(&mut self, input: Input) -> Result<Action> {
        if let Input::DropFiles(paths) = input {
            // A TOML beside a script or plugin belongs to that import batch.
            if paths.iter().all(|path| preset_library::is_toml(path) && path.is_file()) {
                for path in paths {
                    self.import_preset_file(path)?;
                }
                return Ok(Action::None);
            }
            if self.launch.is_none() && !paths.is_empty() {
                if self.page != Page::Mods {
                    self.goto(Page::Mods);
                }
                self.import_mods(paths)?;
            }
            return Ok(Action::None);
        }
        if let Input::Wheel(notches) = input {
            self.wheel(notches);
            return Ok(Action::None);
        }
        if let Input::Move(x, y) | Input::Down(x, y) | Input::Up(x, y) = input {
            let prev = self.pointer.replace((x, y));
            if matches!(input, Input::Move(..))
                && (prev == Some((x, y)) || (prev.is_none() && self.mode != InputMode::Pointer))
            {
                return Ok(Action::None);
            }
        }
        let mode = match input {
            Input::Move(..) | Input::Down(..) | Input::Up(..) => InputMode::Pointer,
            Input::Pad(_) => InputMode::Gamepad,
            _ => InputMode::Keyboard,
        };
        if mode != self.mode {
            self.reset_focus();
            self.hover = None;
            self.mode = mode;
        }
        let hit = |x, y| self.hits.test(x, y, self.displayed, self.mask);
        if let Input::Down(x, y) | Input::Up(x, y) = input {
            self.hover = hit(x, y).map(|h| h.node);
        }
        let typing_id = self.typing.as_ref().map(|(i, _)| ROW + *i as u32);
        let key = match input {
            Input::Wheel(_) | Input::DropFiles(_) => return Ok(Action::None),
            Input::Move(x, y) => {
                self.hover = hit(x, y).map(|h| h.node);
                if let Some(h) = hit(x, y) {
                    self.focus = h.node;
                }
                return Ok(Action::None);
            }
            Input::Down(x, y) => {
                self.down = hit(x, y).map(|h| (h.node, h.part));
                return Ok(Action::None);
            }
            Input::Up(x, y) => {
                let h = hit(x, y);
                let pressed = h.filter(|h| Some((h.node, h.part)) == self.down.take());
                if typing_id.is_some() && pressed.is_none_or(|h| Some(h.node) != typing_id) {
                    self.commit_edits(false)?;
                }
                if self.search_focused && pressed.is_none_or(|h| h.node != SETTINGS_SEARCH) {
                    self.search_focused = false;
                }
                let Some(h) = pressed else {
                    return Ok(Action::None);
                };
                self.focus = h.node;
                if h.part == Part::Label {
                    return Ok(Action::None);
                }
                if h.node == SETTINGS_SEARCH {
                    self.search_focused = true;
                    return Ok(Action::None);
                }
                if h.node == SETTINGS_SEARCH_CLEAR {
                    self.reset_list();
                    return Ok(Action::None);
                }
                if Some(h.node) == typing_id {
                    if h.part == Part::Value {
                        return Ok(Action::None);
                    }
                    return self.input(Input::Key(if h.part == Part::StepLeft { 37 } else { 39 }));
                }
                return self.activate(
                    h.node,
                    if h.part == Part::StepLeft { -1 } else { 1 },
                    (h.part == Part::SliderTrack)
                        .then(|| ((x - h.rect.x) / h.rect.w).clamp(0., 1.)),
                );
            }
            Input::Search => {
                if self.launch.is_none()
                    && !matches!(self.page, Page::Setup(_) | Page::Launching | Page::Crash)
                {
                    if !self.page.list() {
                        self.goto(Page::Graphics);
                    }
                    self.commit_edits(false)?;
                    self.search_focused = true;
                    self.focus = SETTINGS_SEARCH;
                }
                return Ok(Action::None);
            }
            Input::Char(c) => {
                if self.page == Page::Pictures && self.pictures.entering_name() {
                    if !c.is_control() && self.pictures.name.chars().count() < 80 {
                        self.pictures.name.push(c);
                    }
                    return Ok(Action::None);
                }
                if c == '/' && self.typing.is_none() && !self.search_focused {
                    return self.input(Input::Search);
                }
                if let Some((i, s)) = &mut self.typing {
                    let digits = ROWS[*i].key != "extra_ids";
                    if digits {
                        if c.is_ascii_digit() && s.len() < 10 {
                            s.push(c)
                        }
                    } else if (c.is_ascii_alphanumeric() || matches!(c, ',' | ' ')) && s.len() < 256
                    {
                        s.push(c);
                    }
                } else if self.page.list() && self.launch.is_none() {
                    if self.search_focused {
                        if !c.is_control() && self.settings_search.chars().count() < 64 {
                            self.settings_search.push(c);
                            self.scroll = 0.;
                        }
                    } else if c == '/' {
                        self.search_focused = true;
                        self.focus = SETTINGS_SEARCH;
                    } else if c.is_alphanumeric() {
                        self.search_focused = true;
                        self.focus = SETTINGS_SEARCH;
                        self.settings_search.push(c);
                        self.scroll = 0.;
                    }
                }
                return Ok(Action::None);
            }
            Input::Pad(b) => match b {
                1 => 38,
                2 => 40,
                4 => 37,
                8 => 39,
                4096 => 13,
                8192 if self.page == Page::Home => {
                    self.toast("Press Esc to quit".into(), None);
                    return Ok(Action::None);
                }
                8192 => 27,
                256 | 512 => {
                    if self.launch.is_none()
                        && let Some(i) = self.page.tab()
                    {
                        if !self.external {
                            self.flush()?;
                        }
                        self.goto(
                            PAGES[(i + if b == 256 { PAGES.len() - 1 } else { 1 }) % PAGES.len()],
                        );
                    }
                    return Ok(Action::None);
                }
                32768 | 16384 if self.page == Page::Mods && self.mod_review.is_some() => return Ok(Action::None),
                32768 if self.page == Page::Mods && self.launch.is_none() => {
                    return self.activate(MOD_ADD, 1, None);
                }
                32768 if self.page == Page::Achievements && self.launch.is_none() => {
                    return self.activate(ACH_IMPORT, 1, None);
                }
                16384 if self.page == Page::Mods && self.launch.is_none() => {
                    if (MOD_ITEM_BASE..MOD_CONFLICT_FIX).contains(&self.focus) {
                        let mod_idx = ((self.focus - MOD_ITEM_BASE) / 4) as usize;
                        return self.activate(MOD_ITEM_BASE + mod_idx as u32 * 4 + 3, 1, None);
                    }
                    return self.activate(MOD_OPEN_ROOT, 1, None);
                }
                _ => 0,
            },
            Input::Key(k @ (33 | 34)) if self.page.list() && self.detail_limit > 0. => {
                let step = if k == 33 { -80. } else { 80. };
                self.detail_scroll = (self.detail_scroll + step).clamp(0., self.detail_limit);
                return Ok(Action::None);
            }
            Input::Key(k) => k,
        };
        if self.page == Page::Pictures && self.pictures.pending.is_some() {
            match key {
                8 => { self.pictures.name.pop(); }
                27 => self.picture_action(PIC_CANCEL)?,
                13 => self.picture_action(PIC_CONFIRM)?,
                _ => {}
            }
            return Ok(Action::None);
        }
        if let Some((_, s)) = &mut self.typing {
            match key {
                8 => {
                    s.pop();
                }
                27 => self.typing = None,
                13 => self.commit_edits(true)?,
                _ => {}
            }
            return Ok(Action::None);
        }
        if self.search_focused {
            match key {
                8 => {
                    self.settings_search.pop();
                    self.scroll = 0.;
                }
                27 => {
                    self.reset_list();
                }
                13 | 40 => {
                    self.search_focused = false;
                    self.focus = self.first_row();
                    self.reveal = true;
                }
                _ => {}
            }
            return Ok(Action::None);
        }
        self.hover = None;
        if key == 27 {
            if let Some(row) = self.open_choice.take() {
                self.focus = ROW + row as u32;
                self.reveal = true;
                return Ok(Action::None);
            }
            if std::mem::take(&mut self.preset_open) {
                self.focus = ROW + rows::index("profile") as u32;
                self.reveal = true;
                return Ok(Action::None);
            }
            if self.page.list() && !self.settings_search.is_empty() {
                self.reset_list();
                return Ok(Action::None);
            }
            if self.page == Page::Mods && self.mod_review.is_some() {
                return self.review_action(MOD_CANCEL);
            }
            if self.page == Page::Mods && self.mod_delete_arm.take().is_some() {
                self.toast("Delete canceled".into(), None);
                return Ok(Action::None);
            }
            if self.page == Page::Achievements && self.ach_reset_arm.take().is_some() {
                self.toast("Reset canceled".into(), None);
                return Ok(Action::None);
            }
            return match self.page {
                Page::Home => Ok(Action::Quit),
                Page::Launching => Ok(Action::None),
                Page::Crash => self.crash_fix(Fix::Dismiss),
                _ => self.activate(BACK, 1, None),
            };
        }
        let mut ids: Vec<_> = self
            .hits
            .iter()
            .filter(|h| h.slot & self.mask != 0)
            .map(|h| h.node)
            .collect();
        ids.dedup();
        if ids.is_empty() {
            return Ok(Action::None);
        }
        let i = ids.iter().position(|v| *v == self.focus);
        if i.is_some()
            && (key == 13
                || key == 32
                || matches!(key, 37 | 39)
                    && ((ROW..TITLE).contains(&self.focus)
                        || matches!(
                            self.focus,
                            ACH_SET_TOASTS | ACH_SET_VOLUME | ACH_SET_POSITION
                        )))
        {
            return self.activate(self.focus, if key == 37 { -1 } else { 1 }, None);
        }
        if matches!(key, 38 | 40) && self.list_step(key) {
            return Ok(Action::None);
        }
        if matches!(key, 9 | 37..=40) {
            let step = if matches!(key, 37 | 38) {
                ids.len() - 1
            } else {
                1
            };
            self.focus = ids[i.map_or(0, |i| (i + step) % ids.len())];
            self.reveal = true;
        }
        Ok(Action::None)
    }
}

#[derive(Debug, Default)]
pub struct CloseGate {
    closing: bool,
    relaunch: Option<PathBuf>,
}

impl CloseGate {
    pub fn closing(&self) -> bool {
        self.closing
    }

    pub fn request(
        &mut self,
        a: &mut AppState,
        act: Action,
        relaunch: impl FnOnce(&Path) -> Result<()>,
    ) -> bool {
        a.prepare_close();
        if let Action::Restart(exe) = act {
            self.relaunch = Some(exe);
        }
        self.closing = true;
        if a.finishing() {
            a.toast("Finishing operation…".into(), None);
        }
        self.settle(a, relaunch)
    }

    pub fn settle(&mut self, a: &mut AppState, relaunch: impl FnOnce(&Path) -> Result<()>) -> bool {
        if !self.closing || a.finishing() {
            return false;
        }
        match self.relaunch.take().map_or(Ok(()), |exe| relaunch(&exe)) {
            Ok(()) => true,
            Err(e) => {
                self.closing = false;
                a.log(&format!("Action failed: {e:#}"));
                a.toast(format!("{e:#}"), None);
                false
            }
        }
    }
}

impl AppState {
    pub fn software(&self) -> Image {
        larp_ui::raster::render(
            &self.packet,
            &self.backdrop,
            self.text.as_ref().unwrap().atlas().pixels(),
            larp_ui::text::ATLAS_SIZE,
            Default::default(),
        )
    }
}
