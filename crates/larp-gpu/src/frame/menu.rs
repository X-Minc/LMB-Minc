//! Native pause menu: replace only a manual base-frame limit while FG is paused.
//! The saved clock interval and FG settings remain untouched.
use super::*;
use crate::pacing::Refresh;

static MENU_NS: AtomicU64 = AtomicU64::new(0);
const GRACE: u8 = 3;
static MAP_UNTIL: AtomicU64 = AtomicU64::new(0);

/// The title's live map widget refreshes this lease. Explicit unbind clears it
/// immediately; a missed destructor cannot leave the clock in menu mode.
pub fn map_visible(visible: bool) {
    let until = if visible { crate::host::now_us().saturating_add(250_000) } else { 0 };
    MAP_UNTIL.store(until, Ordering::Release);
}

pub fn world_map() -> bool {
    let until = MAP_UNTIL.load(Ordering::Acquire);
    until != 0 && crate::host::now_us() < until
}

pub(crate) fn active() -> bool {
    MENU_NS.load(Ordering::Acquire) != 0 && window_focused()
}

pub(super) fn interval(title: Duration) -> Duration {
    let ns = MENU_NS.load(Ordering::Acquire);
    if ns == 0 || title.as_micros() != u128::from(STARTUP_OVERRIDE_US.load(Ordering::Acquire)) {
        title
    } else {
        title.min(Duration::from_nanos(ns))
    }
}

fn target_ns(base_us: u64, multiplier: u32, refresh: Option<Refresh>) -> u64 {
    let Some(Refresh { num, den }) = refresh else {
        return 0;
    };
    if num <= den
        || den == 0
        || !(1001..=1_000_000).contains(&base_us)
        || !(2..=6).contains(&multiplier)
    {
        return 0;
    }
    let period = (1_000_000_000 * u64::from(den)).div_ceil(u64::from(num));
    // Recover the integer FPS first; a rounded 33333 us clock should target 60, not 60.0006.
    let fps = (1_000_000 + base_us / 2) / base_us;
    if u64::from(num) <= fps * u64::from(den) {
        return 0;
    }
    let ns = 1_000_000_000u64
        .div_ceil(fps * u64::from(multiplier))
        .max(period);
    if ns < base_us * 1000 { ns } else { 0 }
}

fn publish(ns: u64) {
    if MENU_NS.load(Ordering::Acquire) != ns && commit(|| MENU_NS.swap(ns, Ordering::AcqRel) != ns)
    {
        tracing::info!(
            native_interval_ns = ns,
            base_us = STARTUP_OVERRIDE_US.load(Ordering::Acquire),
            "menu pacing: temporary interval (zero restores base)"
        );
    }
}

#[derive(Default)]
pub(crate) struct Tracker {
    last_multiplier: u32,
    paused: u8,
    missing: u8,
    remembered: u32,
    expires: u64,
    map: bool,
    uncertain: u8,
}

impl Tracker {
    pub(crate) fn clear(&mut self) {
        if MENU_NS.load(Ordering::Relaxed) != 0 {
            tracing::info!("menu pacing: cleared on presenter reset or pacing policy change");
        }
        *self = Self::default();
        publish(0);
    }

    // The pause sheet can disappear well before the world map binds. Keep the
    // measured multiplier across that gap, never the faster clock or FG inputs.
    fn observe(&mut self, now: u64, map: bool, pause: bool, requested: u32, sample: u32) -> u32 {
        if requested < 2 {
            *self = Self::default();
            return 0;
        }
        self.map = map;
        if sample > 1 {
            self.remembered = sample.min(requested);
            self.expires = now.saturating_add(2_000_000);
        } else if now > self.expires {
            self.remembered = 0;
            self.last_multiplier = 0;
        }
        if (map || pause) && self.remembered > 1 {
            self.expires = now.saturating_add(2_000_000);
            self.last_multiplier = self.remembered.min(requested);
            self.missing = 0;
        }
        if map && sample == 0 && self.paused >= GRACE && self.uncertain < 2 {
            self.uncertain += 1;
            return self.last_multiplier.min(requested);
        }
        self.uncertain = 0;
        self.step(map || pause, requested, sample)
    }

    // sample: 0 = unknown, 1 = confirmed pause, 2..6 = last effective FG multiplier.
    fn step(&mut self, menu: bool, requested: u32, sample: u32) -> u32 {
        if requested < 2 {
            *self = Self::default();
            return 0;
        }
        if sample > 1 {
            self.last_multiplier = sample.min(requested);
            self.missing = 0;
            self.paused = 0;
        } else if menu && sample == 1 {
            self.paused = self.paused.saturating_add(1);
            if self.paused >= GRACE {
                return self.last_multiplier.min(requested);
            }
        } else {
            self.paused = 0;
            self.missing = self.missing.saturating_add(1);
            if self.missing > GRACE {
                self.last_multiplier = 0;
            }
        }
        0
    }

    pub(crate) fn presented(&mut self, hwnd: usize, streamline: bool, xess: bool) {
        static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let base = STARTUP_OVERRIDE_US.load(Ordering::Acquire);
        if base <= 1000
            || crate::pacing::active()
            || pacing_mode() != PacingMode::Cap
            || !*ENABLED.get_or_init(|| std::env::var("LARP_MENU_NATIVE_FPS").as_deref() != Ok("0"))
        {
            return self.clear();
        }
        let (asked, sample) = if xess {
            (
                crate::xefg::requested_generated(),
                crate::xefg::menu_sample(),
            )
        } else if streamline {
            let shown = if crate::slfg::is_on() {
                let n = crate::slfg::shown_per_frame();
                if n > 1 { n } else { 0 }
            } else {
                u32::from(crate::slfg::menu_fg_pause_active())
            };
            (crate::dlssfg::asked_count(), shown)
        } else if crate::dlssfg::native_armed() {
            (
                crate::dlssfg::asked_count(),
                crate::dlssfg::generated_each() + 1,
            )
        } else {
            (0, 0)
        };
        let map = world_map();
        let pause = crate::qa_remote::native_pause_menu();
        let changed = map != self.map;
        let mult = self.observe(crate::host::now_us(), map, pause, asked + 1, sample);
        let ns = if mult >= 2 {
            target_ns(base, mult, crate::outputrate::exact_refresh(hwnd))
        } else {
            0
        };
        if changed || MENU_NS.load(Ordering::Acquire) != ns {
            let reason = if ns != 0 { if map { "map" } else { "pause" } }
                else if asked == 0 { "fg_off" }
                else if sample > 1 { "generation_resumed" }
                else if !map && !pause { "screen_exit" }
                else if mult >= 2 { "refresh_limit" } else { "awaiting_sample" };
            tracing::info!(map, pause, reason, sample, mult, asked, "menu pacing: transition");
        }
        publish(ns);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_survives_pause_gap_and_isolated_unknown_samples() {
        let mut t = Tracker::default();
        t.observe(0, false, false, 4, 2);
        for n in 1..=40 { t.observe(n*16667, false, true, 4, 1); }
        for n in 21..=48 { assert_eq!(t.observe(n*33333, false, false, 4, 1), 0); }
        for n in 49..=51 { t.observe(n*33333, true, false, 4, 1); }
        for n in 52..=1500 {
            assert_eq!(t.observe(n*33333, true, false, 4, u32::from(n % 27 != 0)), 2);
        }
        assert_eq!(t.observe(50_100_000, false, false, 4, 1), 0);
        for n in 1..=4 { assert_eq!(t.observe(53_000_000+n, true, false, 4, 1), 0); }
    }

    #[test]
    fn native_menu_uses_actual_multiplier_and_fractional_refresh() {
        for rate in [24, 30, 40, 45, 50, 60, 72, 90, 120, 144, 165, 240] {
            for mult in 2..=6 {
                for hz in [50, 60, 75, 120, 144, 240, 300, 360] {
                    let ns = target_ns(fps_to_interval_us(rate), mult, Some(Refresh::hz(hz)));
                    let expected = if hz <= rate {
                        0
                    } else {
                        1_000_000_000u64.div_ceil(u64::from(hz.min(rate * mult)))
                    };
                    assert_eq!(ns, expected, "{rate} x {mult} @ {hz}");
                }
            }
        }
        assert_eq!(
            target_ns(
                33333,
                2,
                Some(Refresh {
                    num: 60000,
                    den: 1001
                })
            ),
            16_683_334
        );
        assert_eq!(target_ns(33333, 2, None), 0);
        assert_eq!(target_ns(33333, 2, Some(Refresh { num: 60, den: 0 })), 0);
        for base in [0, 1000] {
            assert_eq!(target_ns(base, 2, Some(Refresh::hz(240))), 0);
        }
    }

    #[test]
    fn native_menu_requires_recent_generation_and_consecutive_pauses() {
        let mut t = Tracker::default();
        for _ in 0..6 {
            assert_eq!(t.step(true, 4, 1), 0);
        }
        for _ in 0..5 {
            assert_eq!(t.step(false, 4, 2), 0);
            for _ in 0..2 {
                assert_eq!(t.step(true, 4, 1), 0);
            }
            assert_eq!(t.step(true, 4, 0), 0);
            for _ in 0..2 {
                assert_eq!(t.step(true, 4, 1), 0);
            }
            for _ in 0..100 {
                assert_eq!(t.step(true, 4, 1), 2);
            }
            assert_eq!(t.step(false, 4, 1), 0);
            assert_eq!(t.step(false, 4, 2), 0);
        }
        for _ in 0..10 {
            assert_eq!(t.step(false, 4, 1), 0);
        }
        for _ in 0..10 {
            assert_eq!(t.step(true, 4, 1), 0);
        }
    }

    #[test]
    fn native_menu_restores_immediately_on_generation_or_live_off() {
        let mut t = Tracker::default();
        for stop in [(true, 4, 2), (true, 1, 1), (false, 3, 0)] {
            t.step(false, 4, 4);
            t.step(true, 3, 1);
            t.step(true, 3, 1);
            assert_eq!(t.step(true, 3, 1), 3);
            assert_eq!(t.step(stop.0, stop.1, stop.2), 0);
        }
    }

    #[test]
    fn native_menu_clock_rebases_without_overwriting_title_or_background_cap() {
        let _guard = super::super::tests::TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        super::super::tests::calm_schedule();
        apply_startup_fps(Some(30));
        let original = title_interval();
        let old = next_tick(2);
        publish(16_666_667);
        assert!(!super::super::publish(2, &old));
        assert_eq!(title_schedule(), Duration::from_nanos(16_666_667));
        assert_eq!(title_interval(), original);
        let tick = next_tick(2);
        publish(16_666_667);
        assert_eq!(next_tick(2).generation, tick.generation);
        apply_unfocused_fps(Some(20));
        set_window_focused(false);
        assert_eq!(title_schedule(), Duration::from_millis(50));
        set_window_focused(true);
        set_pacing_override(Some(Duration::from_millis(25)));
        assert_eq!(paced_interval(), Duration::from_millis(25));
        publish(0);
        assert_eq!(title_schedule(), original);
        super::super::tests::calm_schedule();
    }
}
