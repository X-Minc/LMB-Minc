//! Per-window diagnostics only. No history control or GPU waits here.
use std::sync::Mutex;

pub(crate) const STAGES: [&str; 5] = [
    "layer: RR decode", "layer: RR distance", "layer: RR water",
    "layer: RR glass", "layer: RR NGX",
];

#[derive(Default)]
struct Sample {
    evaluated: u64,
    resets: u64,
    causes: [u64; 5],
    verdicts: u64,
    raw: u64,
    mismatch: u64,
    streak: u64,
    longest: u64,
    menu_resets: u64,
    refused: u64,
    failed: u64,
    mismatch_frame: u64,
    arrived: u64,
    reset_at: u64,
    created: [u64; 3],
    reused: [u64; 3],
}

static SAMPLE: Mutex<Option<Sample>> = Mutex::new(None);

fn update(f: impl FnOnce(&mut Sample)) {
    if crate::host::perf_trace::enabled() {
        f(SAMPLE.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_default());
    }
}

impl Sample {
    fn evaluation(&mut self, reset: bool, causes: [bool; 4], frame: u64) {
        self.evaluated += 1;
        if reset {
            self.resets += 1;
            self.reset_at = frame;
            for (bucket, cause) in self.causes.iter_mut().zip(causes) {
                *bucket += u64::from(cause);
            }
            self.causes[4] += u64::from(!causes.contains(&true));
        }
    }
}

pub(crate) fn evaluation(reset: bool, causes: [bool; 4]) {
    update(|s| {
        s.evaluation(reset, causes, crate::queue::presented() + 1);
        if reset && (crate::frame::world_map() || crate::qa_remote::native_pause_menu()) { s.menu_resets += 1; }
    });
}

pub(crate) fn verdict(raw: bool, matched: bool, frame: u64) {
    update(|s| {
        s.verdicts += 1;
        s.raw += u64::from(raw);
        s.streak = if matched { 0 } else { s.streak + 1 };
        s.longest = s.longest.max(s.streak);
        if !matched {
            s.mismatch += 1;
            s.mismatch_frame = frame;
            s.arrived = crate::queue::presented() + 1;
        }
    });
}

pub(crate) fn refusal() { update(|s| s.refused += 1); }
pub(crate) fn failed() { update(|s| s.failed += 1); }

pub(crate) fn allocation(kind: usize, reused: bool) {
    update(|s| if reused { s.reused[kind] += 1 } else { s.created[kind] += 1 });
}

pub(crate) fn report(seq: u64) {
    let sample = SAMPLE.lock().unwrap_or_else(|e| e.into_inner()).take();
    let Some(s) = sample else { return };
    let [game, forced, beer, pause, history] = s.causes;
    let [predicate, readback, water] = s.created;
    let [predicate_hits, readback_hits, water_hits] = s.reused;
    let rate = s.raw * 10000 / s.verdicts.max(1);
    tracing::info!(target: "larp_gpu::perf",
        "V9 rr seq={seq} evaluated={} resets={} game={game} forced={forced} beer={beer} pause={pause} history={history} reset_at={} verdicts={} raw={} raw_bp={rate} mismatches={} mismatch_frame={} arrived={} refused={} failed={} predicate={predicate} readback={readback} water={water} predicate_hits={predicate_hits} readback_hits={readback_hits} water_hits={water_hits} mismatch_streak={} menu_resets={}",
        s.evaluated, s.resets, s.reset_at, s.verdicts, s.raw, s.mismatch, s.mismatch_frame, s.arrived, s.refused, s.failed, s.longest, s.menu_resets);
}

#[test]
fn rrperf_counts_actual_resets_once_even_with_multiple_requests() {
    let mut s = Sample::default();
    s.evaluation(false, [true; 4], 1);
    s.evaluation(true, [true, false, true, false], 2);
    s.evaluation(true, [false; 4], 3);
    assert_eq!((s.evaluated, s.resets, s.reset_at), (3, 2, 3));
    assert_eq!(s.causes, [1, 0, 1, 0, 1]);
}
