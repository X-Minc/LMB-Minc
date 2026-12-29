//! Adapted from LarpMoreBetter 0.9.1, opt-in on Minc.
use super::{Candidate, Kind, Live, Raised, Sources, Tick, rules};
use std::time::{Duration, Instant};

const DEFAULT_TTL_S: u64 = 45;
const EVERY: Duration = Duration::from_secs(1);
const CAP: u64 = 8 << 20;

pub(super) struct KeptMips {
    idle_ms: Option<u64>,
    last: Instant,
}

impl Default for KeptMips {
    fn default() -> Self {
        let asked = std::env::var("LARP_KEPT_MIP_TTL_S").ok();
        // Hotfix preserves its existing residency behaviour until explicitly enabled.
        Self { idle_ms: asked.as_deref().and_then(|value| ttl_ms(Some(value))), last: Instant::now() }
    }
}

fn ttl_ms(asked: Option<&str>) -> Option<u64> {
    let seconds = asked.and_then(|s| s.trim().parse::<u64>().ok()).unwrap_or(DEFAULT_TTL_S);
    (seconds > 0).then(|| seconds.saturating_mul(1000))
}

fn select(offered: &mut Vec<Candidate>, now: u64, idle_ms: u64) {
    offered.retain(|c| {
        !c.held
            && c.bytes != 0
            && rules::idle(now, c.used, idle_ms, 0)
            && (!c.back || rules::idle(now, c.used, rules::PROTECT_MS, rules::PROTECT_FRAMES))
    });
    offered.sort_unstable_by_key(|c| (c.used, std::cmp::Reverse(c.bytes)));
    let mut left = CAP;
    offered.retain(|c| {
        let fits = c.bytes <= left;
        if fits {
            left -= c.bytes;
        }
        fits
    });
}

impl KeptMips {
    fn due(&self, now: Instant) -> Option<u64> {
        self.idle_ms.filter(|_| now.saturating_duration_since(self.last) >= EVERY)
    }

    pub(super) fn sweep(&mut self, tick: &mut Tick, live: &mut Live, now: Instant) {
        let Some(idle_ms) = self.due(now) else { return };
        tick.passed = true;
        let mut offered = Vec::new();
        {
            let _raised = Raised::enter();
            crate::mips::trim_offer(idle_ms, 0, &mut offered);
        }
        select(&mut offered, live.now(), idle_ms);
        if !offered.is_empty() {
            let gone = live.let_go(Kind::Mips, &offered);
            tick.gone[Kind::Mips as usize] = [gone.objects, gone.bytes];
            if gone.bytes > 0 {
                tracing::info!(target: "vram_telemetry", bytes = gone.bytes, objects = gone.objects, "idle mip trim");
            }
            if !gone.retired.is_empty() {
                crate::host::retire_release_many(gone.retired);
            }
        }
        self.last = Instant::now();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kept_mips_age_out_after_45_seconds_unless_told_otherwise() {
        for unset in [None, Some(""), Some("x"), Some("-1")] {
            assert_eq!(ttl_ms(unset), Some(45_000), "{unset:?}");
        }
        assert_eq!(ttl_ms(Some("0")), None);
        assert_eq!(ttl_ms(Some(" 7 ")), Some(7_000));
        assert_eq!(ttl_ms(Some("18446744073709551615")), Some(u64::MAX));
    }

    #[test]
    fn early_wakes_do_not_advance_the_schedule() {
        let last = Instant::now();
        let on = KeptMips { idle_ms: Some(7_000), last };
        assert_eq!(on.due(last + EVERY - Duration::from_millis(1)), None);
        assert_eq!(on.due(last + EVERY), Some(7_000));
        assert_eq!(KeptMips { idle_ms: None, last }.due(last + EVERY * 100), None);
    }

    #[test]
    fn strict_ages_and_the_byte_cap_skip_held_and_oversized_textures() {
        let cold = Candidate { kind: Kind::Mips, key: [1, 0], used: 0, bytes: 1 << 20, held: false, back: false };
        let mut offered = vec![
            Candidate { bytes: CAP + 1, ..cold },
            Candidate { held: true, bytes: CAP, ..cold },
            Candidate { used: 1, bytes: CAP, ..cold },
            Candidate { back: true, bytes: CAP, ..cold },
            Candidate { bytes: CAP - cold.bytes, ..cold },
            cold,
            cold,
        ];
        select(&mut offered, 70, 7_000);
        assert_eq!(offered.iter().map(|c| c.bytes).collect::<Vec<_>>(), [CAP - cold.bytes, cold.bytes]);
    }
}
