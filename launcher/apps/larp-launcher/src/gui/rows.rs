use larp_settings::lmb_config::LmbConfig;
use larp_settings_core::{
    pipeline::FgBackend,
    registry::{self, BlockKind, RAW_BLOCK_REGISTRY, REGISTRY, SearchHit, SettingId, Tab, When},
    toml::{LmbDoc, LmbValue, parse_tolerant_bool},
};
use std::sync::LazyLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Section {
    Core,
    Display,
    Controls,
    Overlay,
    Advanced,
    PreLaunch,
    Raw,
}

impl Section {
    pub(crate) const ALL: [Self; 7] = [
        Self::Core,
        Self::Display,
        Self::Controls,
        Self::Overlay,
        Self::Advanced,
        Self::PreLaunch,
        Self::Raw,
    ];

    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::Core => "Graphics",
            Self::Display => "Display & HDR",
            Self::Controls => "Controls",
            Self::Overlay => "Overlay & HUD",
            Self::Advanced => "Experimental",
            Self::PreLaunch => "Pre-Launch",
            Self::Raw => "Raw Engine Tweaks",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Kind {
    Choice,
    Toggle,
    Slider {
        min: i64,
        max: i64,
        step: i64,
        unit: &'static str,
    },
    Monitor,
    Preset,
    Text,
}

#[derive(Clone, Copy)]
pub(crate) struct Row {
    pub source: SearchHit,
    pub key: &'static str,
    pub title: &'static str,
    pub about: &'static str,
    pub help: &'static str,
    pub section: Section,
    pub kind: Kind,
}

pub(crate) static ROWS: LazyLock<Vec<Row>> = LazyLock::new(|| {
    let mut rows: Vec<Row> = REGISTRY
        .iter()
        .map(SearchHit::Setting)
        .chain(RAW_BLOCK_REGISTRY.iter().map(SearchHit::RawBlock))
        .map(Row::new)
        .collect();
    place_after(&mut rows, "rr_raw", "ray_reconstruction");
    place_after(&mut rows, "fg_camera", "fg_multiplier");
    place_after(&mut rows, "minc_rr_model", "rr_mode");
    place_after(&mut rows, "minc_mip_curve", "sharpen_mode");
    place_after(&mut rows, "minc_menu_native_fps", "prewarm_tier");
    rows
});

fn place_after(rows: &mut Vec<Row>, key: &str, neighbour: &str) {
    let Some(from) = rows.iter().position(|row| row.key == key) else {
        return;
    };
    let row = rows.remove(from);
    let at = rows
        .iter()
        .position(|row| row.key == neighbour)
        .map_or(from, |i| i + 1);
    rows.insert(at, row);
}

fn about(key: &str) -> &'static str {
    match key {
        "minc_rr_model" => "Auto keeps the engine preset. D, E and F request an RR model without changing resolution. Unsupported presets can fall back.",
        "minc_mip_curve" => "Auto adjusts texture detail with render scale. Nyquist softens fine detail to reduce shimmering on distant lines.",
        "minc_guide_layers" => "Use both layers for normal play. Glass only, water only and neither isolate optional guides for comparison. They do not disable reflections.",
        "minc_compact_glass" => "Skip unused depth writes in Beer RR when no motion pass reads them. Disable if window reflections change.",
        "minc_drive_trace" => "Record frame times, submission phases, RT allocations and generated frames. Export diagnostics after exiting. Logging adds overhead.",
        "minc_pad_backend" => "Auto uses SDL first. With BetterJoy select Prefer XInput to use the virtual Xbox controller and fall back to SDL when it disconnects. Only SDL waits for SDL devices. If SDL fails to start, system input remains available.",
        "minc_menu_native_fps" => "When frame generation pauses, raise the manual menu cap up to the previous output target or display refresh. Gameplay keeps its original cap.",
        "minc_submit_reuse" => "Reuse bounded CPU storage for command submission. GPU resource lifetimes are unchanged.",
        "minc_rt_slab_reuse" => "Skip undersized blocks and limit routine cleanup of recently reused blocks when memory allows. Urgent cleanup is unchanged.",
        "minc_rt_local_memo" => "Reuse recent acceleration structure size queries on the same thread. All geometry updates still run.",
        "minc_trim_backoff" => "Reduce repeated scans when no empty heaps are found. Budget loss and urgent pressure restore normal cleanup.",
        "minc_scratch_pool" => "Reuse small buffers after GPU completion and CPU readback. Keeps a small amount of memory in reserve.",
        "minc_idle_mips" => "Release idle detail levels after 45, 90 or 180 seconds during low pressure. Longer delays reduce reloading on return.",
        "minc_defer_trim" => "Avoid waiting for unfinished GPU work when changing render size. Memory usage may briefly rise.",
        "prewarm_tier" => "Full warms all pipelines. Smart prioritizes critical and unique shaders. Essential prepares core pipelines. Fast uses play history. Off compiles on demand.",
        "rr_mode" => "With RR active this selects the whole scene's input size. Default follows upscaling quality.",
        "upscaler_mode" => "Sets the internal resolution. An explicit RR quality takes priority while RR is active.",
        "sharpen_mode" => "CAS adjusts local contrast. NIS uses NVIDIA sharpening. Both require sharpening strength above zero on DLSS.",
        "sharpening" => "Start at zero. Increase gradually for soft edges. Strong sharpening can accentuate flicker and noise.",
        "language" => "Display language for the menu, performance overlay and advisor. Takes effect immediately.",
        "fg_backend" => {
            "Auto picks for you: Streamline (Skodar) on RTX 40/50 with DLSS (RTX 20/30 too once the MFG Unlocker is installed), XeSS when XeSS is the upscaler, and FSR on AMD, Intel and everything else. Streamline (Skodar) is NVIDIA DLSS frame generation with multi-frame. DLSS NGX is the older NVIDIA path, 2x only. MVFG is the engine's own generator, 2x to 6x on any GPU. FSR runs on any GPU at 2x. XeSS reaches 4x on Intel Arc."
        }
        "fg_multiplier" => {
            "How many frames are shown for each rendered frame. 2x works on every backend. 3x and up need Streamline (Skodar) on RTX 50 (or the MFG Unlocker on RTX 40), MVFG, or XeSS on Intel Arc. On RTX 20/30, Streamline (Skodar) needs the MFG Unlocker in bin/mfg even at 2x; without it Auto uses FSR."
        }
        "ray_reconstruction" => {
            "DLSS Ray Reconstruction cleans up ray-traced lighting and reflections with NVIDIA's AI denoiser. Needs an RTX GPU and DLSS as the upscaler."
        }
        "adaptive_memory" => "Auto follows the GPU memory budget. Conservative frees idle resources sooner. Performance keeps more cached resources. Balanced uses a fixed threshold. Off disables additional trimming. Restart the game to apply.",
        "rr_raw" => {
            "Sharper, cleaner ray-traced reflections: raw reflection rays go straight to DLSS Ray Reconstruction. Needs an NVIDIA RTX GPU; on AMD, Intel and GTX cards it stays inactive, also inside the PS5 Pro and High-End PC presets that ship with it. One click wires the whole combo: DLSS + Ray Reconstruction + RT Quality (Crisp) + Raw Reflections, with the legacy RR blend switched off. Turning it off leaves the rest alone."
        }
        "fg_camera" => {
            "Camera data sent to DLSS Frame Generation. Projection avoids pan ghosting; Synced (GPU) uses render-frame matrices to reduce character warble; Real uses legacy CPU camera."
        }
        "ds_ps5_feel" => {
            "Uses PS5 engine and shake tuning on PlayStation DualSense controllers only. Auto leaves Xbox controllers on stock Xbox rumble."
        }
        "rt_gi_ultra" => {
            "Higher-quality ray-traced indirect light, the bounce lighting in shade and interiors. Costs GPU time and video memory, so it suits high-end cards."
        }
        _ => "",
    }
}

impl Row {
    fn new(source: SearchHit) -> Self {
        let (section, kind, when) = match source {
            SearchHit::Setting(def) => {
                let section = match def.tab {
                    Tab::Graphics if def.id == SettingId::StreamBudget => Section::PreLaunch,
                    Tab::Graphics => Section::Core,
                    Tab::Experimental if def.id == SettingId::RrRaw => Section::Core,
                    Tab::DisplayHdr => Section::Display,
                    Tab::Controls => Section::Controls,
                    Tab::OverlayHud => Section::Overlay,
                    Tab::Experimental => Section::Advanced,
                    Tab::PreLaunch => Section::PreLaunch,
                };
                let kind = match (def.id, def.kind) {
                    (SettingId::Monitor, _) => Kind::Monitor,
                    (SettingId::GraphicsPreset, _) => Kind::Preset,
                    (_, registry::Kind::Bool) => Kind::Toggle,
                    (_, registry::Kind::IntRange { max, .. }) if max > 10_000 => Kind::Text,
                    (
                        _,
                        registry::Kind::IntRange {
                            min,
                            max,
                            step,
                            unit,
                        },
                    ) => {
                        let min = if def.id == SettingId::FirstPersonFov {
                            min - 1
                        } else {
                            min
                        };
                        Kind::Slider {
                            min,
                            max,
                            step,
                            unit,
                        }
                    }
                    (_, registry::Kind::Text) => Kind::Text,
                    _ => Kind::Choice,
                };
                (section, kind, def.when)
            }
            SearchHit::RawBlock(raw) => (Section::Raw, Kind::Choice, raw.when),
        };
        let help = match when {
            When::Live => "Can be changed in F10 during play.",
            When::FrameReset => "Takes effect when the game resets the renderer.",
            When::Restart => "Takes effect on game restart.",
        };
        Self {
            source,
            key: source.key(),
            title: source.label(),
            about: about(source.key()),
            help,
            section,
            kind,
        }
    }

    pub(crate) fn listed(self) -> bool {
        self.key != "rr_rt_blend"
    }

    // Presentation only. Keep the registry, settings document and preset logic intact.
    pub(crate) fn common(self) -> bool {
        let keys: &[&str] = match self.section {
            Section::Core => &[
                "profile", "upscaler", "upscaler_mode", "ray_reconstruction", "rr_raw",
                "rr_mode", "fg_backend", "fg_multiplier", "rt_ultra", "texture_detail",
                "sharpening", "motion_blur",
            ],
            Section::Display => &[
                "resolution", "window_mode", "frame_pacing", "frame_rate", "vsync",
                "background_fps", "hdr", "hdr_brightness",
            ],
            Section::Controls => &[
                "kbm_enabled", "keyboard_driving", "mixed_input", "prompts", "preset",
                "first_person", "ds_haptics", "ds_triggers", "minc_pad_backend",
            ],
            Section::Overlay => &[
                "language", "perf_overlay", "perf_overlay_style", "panel_corner", "enabled",
            ],
            Section::Advanced => &[
                "dlss_nr", "dlss_nr_intensity", "rt_gi_ultra", "mfg_unlocker", "first_person_fov",
            ],
            Section::PreLaunch => &[
                "console", "monitor", "movies", "low_memory", "prewarm_tier", "check_on_startup",
            ],
            Section::Raw => &[],
        };
        keys.contains(&self.key)
    }

    pub(crate) fn grants_addon(self) -> bool {
        matches!(
            self.source,
            SearchHit::Setting(def)
                if matches!(def.id, SettingId::UltimateEdition | SettingId::ViceCityPack)
        )
    }

    pub(crate) fn location(self) -> (&'static str, &'static str) {
        match self.source {
            SearchHit::Setting(def) => (def.section, def.key),
            SearchHit::RawBlock(raw) => ("raw_block", raw.key),
        }
    }

    pub(crate) fn default(self) -> &'static str {
        match self.source {
            SearchHit::Setting(def) => def.default,
            SearchHit::RawBlock(_) => "default",
        }
    }

    pub(crate) fn value(self, doc: &LmbDoc) -> String {
        let (section, key) = self.location();
        let Some(value) = doc.get(section, key) else {
            return self.default().into();
        };
        if matches!(self.kind, Kind::Toggle) {
            return if value.as_bool().unwrap_or(self.default() == "on") {
                "on"
            } else {
                "off"
            }
            .into();
        }
        if let LmbValue::Array(items) = value {
            return items
                .iter()
                .filter_map(LmbValue::as_str)
                .collect::<Vec<_>>()
                .join(", ");
        }
        value.scalar_text().unwrap_or_else(|| self.default().into())
    }

    #[cfg(test)]
    pub(crate) fn get(self, cfg: &LmbConfig) -> String {
        self.value(&cfg.document())
    }

    pub(crate) fn accepts(self, raw: &str) -> bool {
        match self.source {
            SearchHit::Setting(def) if def.id == SettingId::ExtraIds => valid_extra_ids(raw),
            SearchHit::Setting(def) => def.accepts(raw),
            SearchHit::RawBlock(raw_def) => raw == "default" || raw_def.accepts(raw),
        }
    }

    pub(crate) fn set(self, cfg: &mut LmbConfig, raw: &str) {
        if !self.accepts(raw) {
            return;
        }
        if matches!(self.source, SearchHit::Setting(def) if def.id == SettingId::ControlPreset)
            && raw != "custom"
        {
            cfg.apply_controls_preset(raw);
        }
        let (section, key) = self.location();
        cfg.edit_document(|doc| {
            let value = match self.source {
                SearchHit::Setting(def) if def.id == SettingId::ExtraIds => LmbValue::Array(
                    raw.split(',')
                        .map(str::trim)
                        .filter(|id| !id.is_empty())
                        .map(LmbValue::from)
                        .collect(),
                ),
                SearchHit::RawBlock(_) if raw == "default" => {
                    doc.remove(section, key);
                    return;
                }
                SearchHit::RawBlock(def) if def.kind == BlockKind::Bool => {
                    LmbValue::Bool(parse_tolerant_bool(raw).unwrap_or_default())
                }
                _ => raw.into(), // The shared migration normalizes the on-disk type.
            };
            doc.set(section, key, value);
        });
    }

    pub(crate) fn choices(self) -> Vec<(String, String)> {
        let tokens: Vec<String> = match self.source {
            SearchHit::Setting(def) => match def.kind {
                registry::Kind::Enum(values) => {
                    values.iter().map(|choice| choice.text.into()).collect()
                }
                registry::Kind::FloatStep { values } => values.iter().map(f64::to_string).collect(),
                registry::Kind::Bool => ["off".into(), "on".into()].into(),
                _ => vec![],
            },
            SearchHit::RawBlock(raw) => std::iter::once("default".into())
                .chain(raw.choices.iter().map(|choice| choice.text.into()))
                .collect(),
        };
        tokens
            .into_iter()
            .map(|token| {
                let label = self.label(&token);
                (token, label)
            })
            .collect()
    }

    pub(crate) fn scale_note(self, doc: &LmbDoc) -> &'static str {
        if !matches!(self.key, "rr_mode" | "upscaler_mode") { return ""; }
        match self.value(doc).as_str() {
            "native" => "Native · 100% per side. Preserves fine detail with the highest rendering cost.",
            "ultra-quality" => "Ultra quality · 77% per side. Favors fine detail over speed.",
            "quality" => "Quality · 67% per side. Improves fine lines and distant detail over Balanced.",
            "balanced" => "Balanced · 58% per side. Reduces GPU work. Fine details may shimmer in motion.",
            "perf" => "Performance · 50% per side. Useful when GPU limited. Distant detail is softer.",
            "ultra-perf" => "Ultra performance · 33% per side. Lowest input resolution with a visible loss of fine detail.",
            _ => "",
        }
    }

    pub(crate) fn label(self, raw: &str) -> String {
        match (self.key, raw) {
            ("minc_pad_backend", "sdl") => return "SDL only".into(),
            ("minc_pad_backend", "prefer") => return "Prefer XInput".into(),
            ("minc_pad_backend", "xinput") => return "XInput only".into(),
            ("minc_guide_layers", "all") => return "Both layers".into(),
            ("minc_guide_layers", "glass") => return "Glass only".into(),
            ("minc_guide_layers", "water") => return "Water only".into(),
            ("minc_guide_layers", "none") => return "Neither layer".into(),
            ("minc_mip_curve", "nyquist") => return "Nyquist (soft)".into(),
            ("minc_rr_model", "d" | "e" | "f") => return format!("Model {}", raw.to_ascii_uppercase()),
            ("minc_idle_mips", "45" | "90" | "180") => return format!("{raw} seconds"),
            _ => {}
        }
        if let Kind::Slider { unit, .. } = self.kind {
            return match (self.key, raw, unit) {
                ("first_person_fov", "0", _) => "Default".into(),
                ("frame_rate", "0", _) => "Uncapped".into(),
                ("hdr_peak_nits", "0", _) => "Auto (EDID)".into(),
                (_, _, "") => raw.into(),
                _ => format!("{raw} {unit}"),
            };
        }
        if self.key == "hdr_brightness"
            && let Ok(value) = raw.parse::<f64>()
        {
            return format!("{value:.2}×");
        }
        if self.key == "fg_backend"
            && let Some(backend) = FgBackend::from_token(raw)
        {
            return backend.label().into();
        }
        if self.key == "language" {
            return match raw {
                "en" => "English",
                "zh-CN" => "简体中文",
                _ => "Follow system",
            }.into();
        }
        match raw {
            "vanilla" | "game" if self.key == "hdr_tonemap" => "Vanilla (Game)".into(),
            "projection" if self.key == "fg_camera" => "Projection (Default)".into(),
            "synced" if self.key == "fg_camera" => "Synced (GPU)".into(),
            "real" if self.key == "fg_camera" => "Real (CPU)".into(),
            "renodrt" => "RenoDRT".into(),
            "renodx" => "RenoDX".into(),
            "psychov" => "PsychoV".into(),
            "frame_warp" => "Frame Warp (Exp.)".into(),
            "dlss" => "DLSS".into(),
            "fsr" => "FSR".into(),
            "xess" => "XeSS".into(),
            "dittosr" => "DittoSR".into(),
            "match_monitor" => "Match monitor".into(),
            "auto_vrr" => "Auto VRR".into(),
            "nis" => "NIS".into(),
            "cas" => "CAS".into(),
            "fp8" | "fp16" => raw.to_ascii_uppercase(),
            raw if self.key == "fg_multiplier" && raw.ends_with('x') => raw.replace('x', "×"),
            raw if self.key == "resolution" => raw.replace('x', "×"),
            raw => raw
                .replace(['_', '-'], " ")
                .split_whitespace()
                .map(|word| {
                    let mut chars = word.chars();
                    chars.next().map_or_else(String::new, |c| {
                        c.to_uppercase().chain(chars).collect::<String>()
                    })
                })
                .collect::<Vec<_>>()
                .join(" "),
        }
    }
}

pub(crate) fn valid_extra_ids(text: &str) -> bool {
    text.trim().is_empty()
        || text.split(',').all(|id| {
            let id = id.trim();
            (4..=20).contains(&id.len()) && id.bytes().all(|ch| ch.is_ascii_alphanumeric())
        })
}

pub(crate) fn index(key: &str) -> usize {
    ROWS.iter()
        .position(|row| row.key == key)
        .unwrap_or_else(|| panic!("missing row {key}"))
}
