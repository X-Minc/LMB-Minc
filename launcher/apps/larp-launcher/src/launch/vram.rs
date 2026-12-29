//! Launch-time working-set estimate. All sizes are MiB of local memory.
//! The coefficients below are heuristics, not per-device measurements.
//! A completed Minc run calibrates the fixed part, never the capacity.
use super::*;
use larp_settings_core::{pipeline::EffectivePipeline, toml::LmbDoc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Forecast {
    gpu: Option<String>,
    pub total: usize,
    pub used: usize,
    pub calibrated: bool,
    #[serde(default)]
    pub input: Option<(u32, u32)>,
    #[serde(default)]
    pub rr_scale: bool,
    native: bool,
    #[serde(default)]
    profile: String,
    #[serde(default)]
    pub last_budget: Option<usize>,
    #[serde(default)]
    pub headroom: Option<usize>,
    #[serde(default)]
    pub samples: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Sample {
    launch: Forecast,
    peak: usize,
    #[serde(default)]
    displayed: Option<usize>,
    #[serde(default)]
    history: Vec<Observation>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Observation {
    profile: String,
    delta: i64,
    budget: Option<usize>,
    remaining: Option<usize>,
}

fn scale(upscaler: &str, quality: &str, rr: Option<&str>) -> f64 {
    if upscaler == "off" && rr.is_none() {
        return 1.0;
    }
    match rr.filter(|mode| *mode != "default").unwrap_or(quality) {
        "ultra-quality" => 0.77,
        "quality" => 2. / 3.,
        "balanced" => 0.58,
        "perf" => 0.5,
        "ultra-perf" => 1. / 3.,
        _ => 1.,
    }
}

fn aligned(w: u32, h: u32, factor: f64) -> (u32, u32) {
    // Match dlss::lit_scale before rounding to the title's 16-pixel grid.
    let factor = factor.min(4096. / f64::from(w.max(h).max(1)));
    let side = |n: u32| {
        if factor == 1.0 || n < 16 { return n; }
        ((f64::from(n) * factor / 16.).round() as u32).clamp(1, n / 16) * 16
    };
    (side(w), side(h))
}

impl Forecast {
    pub fn new(
        cfg: &LmbConfig,
        doc: &LmbDoc,
        hw: &discover::Hardware,
        pipeline: &EffectivePipeline,
        previous: Option<&Sample>,
    ) -> Option<Self> {
        let total = hw.dedicated_mib.filter(|n| *n > 0)?;
        let g = &cfg.graphics;
        let upscaler = pipeline.upscaler.effective.as_str();
        let rr = upscaler == "dlss" && pipeline.ray_reconstruction.effective == "on";
        let beer = frontier::beer_rr_active(doc, pipeline);
        let factor = scale(upscaler, &g.upscaler_mode, rr.then_some(g.rr_mode.as_str()));
        let (w, h) = frontier::effective_resolution(cfg, hw)
            .or_else(|| hw.selected_resolution(&cfg.display.monitor))
            .and_then(|r| frontier::parse_resolution(&r))
            .filter(|&(w, h)| w > 0 && h > 0)?;
        let output = f64::from(w) * f64::from(h) / 1048576.;
        let (rw, rh) = aligned(w, h, factor);
        let internal = f64::from(rw) * f64::from(rh) / 1048576.;
        // Streaming pool, geometry and scene objects. Low-memory mode and
        // view distance affect the fixed estimate, independently of scaling.
        let low =
            g.low_memory == "on" || (g.low_memory == "auto" && (1..=16384).contains(&hw.ram_mib));
        let lod = g
            .view_distance
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())
            .unwrap_or(1.)
            .clamp(0.75, 1.5);
        // Only part of the streaming pool depends on the top texture mips.
        // A manual budget caps this term, never the physical meter maximum.
        let detail = match doc
            .get("graphics", "texture_detail")
            .and_then(|v| v.as_str())
        {
            Some("1 level down") => 0.25,
            Some("2 levels down") => 0.0625,
            _ => 1.,
        };
        let texture_pool: f64 = if low { 1280. } else { 2048. };
        let mut textures = texture_pool * (0.5 + 0.5 * detail);
        if g.stream_budget > 0 {
            textures = textures.min(f64::from(g.stream_budget));
        }
        let mut mib = textures + if low { 1792. } else { 2048. };
        mib += (lod - 1.) * 1024.;
        if g.tree_tessellation_enabled {
            mib += 128.;
        }
        if g.hair_tile_shadows {
            mib += 64.;
        }
        // Estimated aggregate bytes per pixel for swap chain, temporal
        // histories, G-buffer and transient render targets, after reuse.
        mib += output
            * (if pipeline.hdr.effective == "on" {
                96.
            } else {
                72.
            });
        mib += internal * (if g.depth_of_field { 360. } else { 336. });
        if upscaler != "off" {
            mib += 128. + 40. * output;
        }
        if rr {
            mib += 256. + 80. * internal + 48. * output;
        }
        if beer {
            mib += 128. + 96. * internal;
            // Guides are diagnostic switches. The reflection targets remain allocated.
            mib += 32. * internal;
        }
        mib += internal
            * match g.rt_ultra.as_str() {
                "max" => 192.,
                "raw" | "rr" => 128.,
                "auto" | "crisp" => 80.,
                _ => 0.,
            };
        if g.rt_gi_ultra {
            mib += 320. + 80. * internal;
        }
        if pipeline.fg_multiplier.factor() > 1 {
            let multiplier = f64::from(pipeline.fg_multiplier.factor());
            mib += 128. + output * (56. + 12. * multiplier);
        }
        if pipeline.dlss5_nr.effective == "on" {
            mib += if g.dlss_nr_build == "fp16" {
                2048.
            } else {
                1024.
            };
        }
        let mut forecast = Self {
            gpu: hw.gpu.clone(),
            total,
            used: mib.round() as usize,
            input: (upscaler == "dlss").then_some((rw, rh)),
            rr_scale: rr && g.rr_mode != "default",
            calibrated: false,
            native: false,
            profile: format!("v3|{:?}|{total}|{w}x{h}|{rw}x{rh}|{upscaler}|{rr}|{beer}|{}|{detail}|{}|{}|{}|{}|{}",
                hw.gpu, g.rt_ultra, g.rt_gi_ultra, pipeline.fg_multiplier.factor(), g.frame_generator,
                pipeline.dlss5_nr.effective, g.dlss_nr_build),
            last_budget: None, headroom: None, samples: 0,
        };
        if let Some(sample) = previous {
            forecast.calibrate(sample);
        }
        Some(forecast)
    }

    fn calibrate(&mut self, sample: &Sample) {
        if !self.profile.is_empty() {
            let recent: Vec<_> = sample.history.iter().rev().filter(|r| r.profile == self.profile).take(5).collect();
            let Some(last) = recent.first() else { return; };
            self.last_budget = last.budget;
            self.headroom = last.remaining;
            self.samples = recent.len();
            let mut deltas: Vec<_> = recent.iter().map(|r| r.delta.clamp(-2048, 2048)).collect();
            deltas.sort_unstable();
            let mid = deltas.len() / 2;
            let delta = (deltas[mid] + deltas[(deltas.len()-1)/2]) / 2;
            // A single low observation often comes from a quiet scene.
            let delta = if recent.len() < 3 { delta.max(0) } else { delta };
            self.used = self.used.saturating_add_signed(delta as isize);
            self.calibrated = true;
            return;
        }
        let old = &sample.launch;
        if self.native
            || old.native
            || self.gpu.is_none()
            || self.gpu != old.gpu
            || self.total != old.total
            || old.calibrated
            || old.used == 0
            || sample.peak < 1024
            || sample.peak > self.total.saturating_mul(2)
        {
            return;
        }
        // Bound the residual for loading screens, streamed areas and modified games.
        let delta = (sample.peak as f64 - old.used as f64).clamp(-2048., 2048.);
        self.used = (self.used as f64 + delta).round() as usize;
        self.calibrated = true;
    }

    pub fn ratio(&self) -> f32 {
        self.used as f32 / self.total.max(1) as f32
    }
}

fn peak(log: &str) -> Option<usize> {
    let (complete, _) = log.rsplit_once('\n')?;
    complete
        .lines()
        .filter_map(|line| {
            if let Some((_, rest)) = line.split_once("the card's own in use ") {
                return rest.split_once(" MB of a budget of ")?.0.parse::<usize>().ok().filter(|n| *n > 0);
            }
            let (fields, key) = if let Some((_, fields)) = line.split_once("V9 memory ") {
                (fields, "peak_mib=")
            } else if let Some((_, fields)) = line.split_once("vram_minute_summary ") {
                (fields, "local_usage_mib=")
            } else {
                (line.split_once("V9 perf ")?.1, "used_mib=")
            };
            let n = fields
                .split_whitespace()
                .find_map(|s| s.strip_prefix(key))?
                .parse::<f64>()
                .ok()?;
            (n.is_finite() && n > 0.).then(|| n.round() as usize)
        })
        .max()
}

pub(super) fn graphics_snapshot(root: &Path) -> Option<String> {
    let data = read(&inside(root, Path::new("lmb.toml")).ok()?, 1<<20).ok()?;
    let text = std::str::from_utf8(&data).ok()?;
    Some(text.split_once("[graphics]")?.1.split("\n[").next()?.trim().to_owned())
}

pub(super) fn completed(root: &Path, launch: Forecast) -> Option<Sample> {
    use std::io::{Read, Seek, SeekFrom};
    let mut file = fs::File::open(inside(root, Path::new("logs/play.log.err")).ok()?).ok()?;
    let start = file.metadata().ok()?.len().saturating_sub(1 << 20);
    file.seek(SeekFrom::Start(start)).ok()?;
    let mut bytes = Vec::new();
    file.take(1 << 20).read_to_end(&mut bytes).ok()?;
    let log = String::from_utf8_lossy(&bytes);
    let session_peak = peak(&log)?;
    let summary = log.rsplit_once('\n')?.0.lines().rev().find_map(|l| l.split_once("V9 memory ").map(|(_, v)| v));
    let field = |key: &str| summary?.split_whitespace().find_map(|v| v.strip_prefix(key))?.parse::<usize>().ok();
    let peak = field("world_peak_mib=")?;
    if field("world_ms=")? < 60_000 || peak < 1024 || peak > session_peak || peak > launch.total
        || field("budget_mib=")? == 0 || launch.calibrated { return None; }
    if let Some((w,h)) = launch.input {
        if (field("rw=")?,field("rh=")?) != (w as usize,h as usize) { return None; }
    }
    let prev = previous(root);
    let mut shown = launch.clone();
    if let Some(sample) = &prev { shown.calibrate(sample); }
    let mut history = prev.map(|s| s.history).unwrap_or_default();
    if launch.gpu.is_some() && !launch.profile.is_empty() && peak >= 1024 && peak <= launch.total.saturating_mul(2) {
        history.push(Observation {
            profile: launch.profile.clone(), delta: peak as i64 - launch.used as i64,
            budget: field("budget_mib="), remaining: field("headroom_mib="),
        });
        if history.len() > 32 { history.drain(..history.len() - 32); }
    }
    let sample = Sample { launch, peak, displayed: Some(shown.used), history };
    if let Ok(path) = inside(root, Path::new("logs/minc-vram-history.json"))
        && let Ok(data) = serde_json::to_vec(&sample) {
        if let Err(e) = atomic(&path, &data) { eprintln!("VRAM history: {e}"); }
    }
    Some(sample)
}

pub fn previous(root: &Path) -> Option<Sample> {
    if let Ok(path) = inside(root, Path::new("logs/minc-vram-history.json"))
        && let Ok(data) = read(&path, 1 << 20)
        && let Ok(history) = serde_json::from_slice::<Sample>(&data) {
        return Some(history);
    }
    let path = inside(root, Path::new("logs/session.json")).ok()?;
    let mut session: serde_json::Value =
        serde_json::from_slice(&read(&path, 1 << 20).ok()?).ok()?;
    if session["pending"] != false || session["exit_code"] != 0 {
        return None;
    }
    serde_json::from_value(session["minc_vram_v1"].take()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vram_rr_quality_only_overrides_during_reconstruction() {
        assert_eq!(aligned(1920, 1080, 0.58), (1120, 624));
        assert_eq!(aligned(2560, 1440, 1.), (2560, 1440));
        assert_eq!(aligned(5120, 2880, 1.), (4096, 2304));
        assert_eq!(scale("dlss", "native", None), 1.);
        assert_eq!(scale("dlss", "native", Some("balanced")), 0.58);
        assert_eq!(scale("dlss", "perf", Some("default")), 0.5);
        assert_eq!(scale("off", "perf", None), 1.);
    }

    #[test]
    fn vram_peak_excludes_shared_budget_and_partial_writes() {
        assert_eq!(
            peak(
                "V9 perf shared_mib=8000 used_mib=3123 budget_mib=9000\nvram_minute_summary nonlocal_usage_mib=9999 local_usage_mib=4500.2\nV9 perf used_mib=NaN\nV9 perf used_mib=9999"
            ),
            Some(4500)
        );
        assert_eq!(peak("V9 perf budget_mib=4096\n"), None);
        assert_eq!(peak("vram_minute_summary local_usage_mib=6736.172\nthe card's own in use 6905 MB of a budget of 7124 MB, shared 8888 MB\n"), Some(6905));
        assert_eq!(peak("V9 memory peak_mib=6905 budget_mib=7124 headroom_mib=219\n"), Some(6905));
    }

    #[test]
    fn vram_history_tracks_matching_profiles_and_median_without_feedback() -> Result<()> {
        let d = tempfile::tempdir()?;
        let root = d.path();
        fs::create_dir_all(root.join("logs"))?;
        let mut forecast = Forecast {
            gpu: Some("adapter".into()), used: 4100, total: 8192, native: false,
            input: None, rr_scale: false, profile: "config-a".into(), calibrated: false,
            last_budget: None, headroom: None, samples: 0,
        };
        for ms in [0, 18_000, 59_999] {
            fs::write(root.join("logs/play.log.err"),
                format!("V9 memory peak_mib=4800 budget_mib=7900 world_peak_mib=4800 world_ms={ms}\n"))?;
            assert!(completed(root, forecast.clone()).is_none());
        }
        for (i, peak) in [4800, 5900, 5100].into_iter().enumerate() {
            fs::write(root.join("logs/play.log.err"),
                format!("V9 memory peak_mib={peak} budget_mib=7900 headroom_mib=1200 world_ms=60000 world_peak_mib={peak}\n"))?;
            let sample = completed(root, forecast.clone()).unwrap();
            assert_eq!(sample.launch.used, 4100);
            assert_eq!(sample.history.len(), i + 1);
            if i == 1 { assert_eq!(sample.displayed, Some(4800)); }
        }
        let sample = previous(root).unwrap();
        let mut other = forecast.clone();
        other.profile = "config-b".into();
        other.calibrate(&sample);
        assert!(!other.calibrated);
        forecast.calibrate(&sample);
        assert_eq!((forecast.used, forecast.samples, forecast.headroom), (5100, 3, Some(1200)));
        assert_eq!(forecast.last_budget, Some(7900));
        Ok(())
    }

    #[test]
    fn vram_calibration_keeps_the_limit_and_overflow_visible() {
        let mut f = Forecast {
            gpu: Some("adapter".into()),
            used: 4900,
            input: None, rr_scale: false, total: 5000, calibrated: false, native: false,
            profile: String::new(), last_budget: None, headroom: None, samples: 0,
        };
        let sample = Sample {
            launch: f.clone(),
            peak: 4700, displayed: None, history: vec![],
        };
        f.used += 800;
        f.calibrate(&sample);
        assert_eq!(f.used, 5500);
        assert_eq!(f.total, 5000);
        assert_eq!(f.ratio(), 1.1);
        f.gpu = Some("other".into());
        f.calibrate(&sample);
        assert_eq!(f.used, 5500);
    }
}
