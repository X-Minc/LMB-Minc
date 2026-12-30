use super::{AppState, frontier};

// Keep the per-side ratio and its description together. This is a preview only.
// Use the same f32 values as the scale packed by larp-gpu before rounding.
fn quality(mode: &str) -> Option<(f32, &'static str)> {
    match mode {
        "native" => Some((
            1.0,
            "Native · 100% per side. Preserves fine detail with the highest rendering cost.",
        )),
        "ultra-quality" => Some((
            0.77,
            "Ultra quality · 77% per side. Favors fine detail over speed.",
        )),
        "quality" => Some((
            2.0 / 3.0,
            "Quality · 67% per side. Improves fine lines and distant detail over Balanced.",
        )),
        "balanced" => Some((
            0.58,
            "Balanced · 58% per side. Reduces GPU work. Fine details may shimmer in motion.",
        )),
        "perf" => Some((
            0.5,
            "Performance · 50% per side. Useful when GPU limited. Distant detail is softer.",
        )),
        "ultra-perf" => Some((
            1.0 / 3.0,
            "Ultra performance · 33% per side. Lowest input resolution with a visible loss of fine detail.",
        )),
        _ => None,
    }
}

fn estimated_input((w, h): (u32, u32), scale: f32) -> Option<(u32, u32)> {
    // Mirror dlss::lit_scale and scaled_size. Native preserves 1080, for
    // example, while non-native sizes are snapped to the 16-pixel grid.
    if w == 0 || h == 0 {
        return None;
    }
    let factor = f64::from(scale).min(4096.0 / f64::from(w.max(h)));
    let grid = if factor == 1.0 { 1 } else { 16 };
    let side = |n: u32| {
        let units = (f64::from(n) * factor / f64::from(grid)).round() as u32;
        units.min(n / grid).max(1) * grid
    };
    Some((side(w), side(h)))
}

impl AppState {
    /// Only preview an RR override when the effective pipeline can apply it.
    pub(super) fn scale_help(&self, key: &str) -> (&'static str, Option<String>) {
        if !matches!(key, "upscaler_mode" | "rr_mode") {
            return ("", None);
        }
        let upscaler = self.pipeline.upscaler.effective.as_str();
        let rr = upscaler == "dlss" && self.pipeline.ray_reconstruction.effective == "on";
        if key == "rr_mode" && !rr {
            return (
                "Ray Reconstruction is inactive. Its quality setting does not affect the current input size.",
                None,
            );
        }
        if upscaler == "off" {
            return (
                "Upscaling is off. The selected quality has no effect.",
                None,
            );
        }
        let g = &self.cfg.graphics;
        let override_rr = rr && g.rr_mode != "default";
        let mode = if override_rr {
            &g.rr_mode
        } else {
            &g.upscaler_mode
        };
        let Some((factor, note)) = quality(mode) else {
            return ("", None);
        };
        let size = if upscaler == "dlss" {
            frontier::effective_resolution(&self.cfg, &self.hw)
                .or_else(|| self.hw.selected_resolution(&self.cfg.display.monitor))
                .and_then(|s| frontier::parse_resolution(&s))
                .and_then(|size| estimated_input(size, factor))
                .map(|(w, h)| {
                    if override_rr {
                        format!("RR scale active   {w} × {h}")
                    } else {
                        format!("Estimated input   {w} × {h}")
                    }
                })
        } else {
            None
        };
        (note, size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_size_matches_the_hotfix_render_grid() {
        for (mode, expected) in [
            ("native", (1920, 1080)),
            ("ultra-quality", (1472, 832)),
            ("quality", (1280, 720)),
            ("balanced", (1120, 624)),
            ("perf", (960, 544)),
            ("ultra-perf", (640, 368)),
        ] {
            let (factor, note) = quality(mode).unwrap();
            assert_eq!(
                estimated_input((1920, 1080), factor),
                Some(expected),
                "{mode}"
            );
            assert_ne!(crate::zh::translate(note), note);
        }
        assert_eq!(estimated_input((5120, 1440), 1.0), Some((4096, 1152)));
        assert_eq!(estimated_input((2560, 1440), 0.58), Some((1488, 832)));
        assert_eq!(estimated_input((0, 1080), 1.0), None);
        assert!(quality("unknown").is_none());
    }
}
