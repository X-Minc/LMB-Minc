//! Optional driving trace. Only plain counters travel to the log thread.
//! The writer never retains a command list, a resource, or a queue lock.
use larp_core::flight::FlightFrame;
use std::sync::{OnceLock, atomic::{AtomicU64, Ordering::Relaxed}, mpsc::{SyncSender, sync_channel}};

pub(crate) fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_DRIVE_TRACE").as_deref() == Ok("1"))
}

static DROPS: AtomicU64 = AtomicU64::new(0);
static PREP: AtomicU64 = AtomicU64::new(0);
static SIGNAL: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

pub(crate) fn prepared(us: u64) {
    if enabled() { PREP.fetch_add(us, Relaxed); }
}

pub(crate) fn signal(queue: usize, fence: u64) {
    if enabled() && let Some(slot) = SIGNAL.get(queue) { slot.store(fence, Relaxed); }
}

#[derive(Default)]
struct Trigger { consecutive: u32, budget: u64 }

impl Trigger {
    fn step(&mut self, gap: u64, budget: u64) -> bool {
        if self.budget != budget {
            self.budget = budget;
            self.consecutive = 0;
        }
        self.consecutive = if gap * 100 > budget * 105 { self.consecutive.saturating_add(1) } else { 0 };
        gap * 100 > budget * 135 || self.consecutive == 5
    }
}

static XEFG: std::sync::Mutex<Option<(u32, u8, u32, i32, u64)>> = std::sync::Mutex::new(None);

pub(crate) fn xefg(id: u32, reason: u8, shown: u32, result: i32) {
    *XEFG.lock().unwrap_or_else(|e| e.into_inner()) =
        Some((id, reason, shown, result, crate::dlssfg::input_evictions()));
}

struct Sample {
    xefg: Option<(u32, u8, u32, i32, u64)>,
    f: FlightFrame, wait: u64, prep: u64, budget: u64, sent: u64, done: u64,
    signalled: [u64; 2], completed: [u64; 2], rt: [u64; 9], drops: u64,
}

fn writer(rx: std::sync::mpsc::Receiver<Sample>) {
    let mut trigger = Trigger::default();
    let mut prior: Option<[u64; 9]> = None;
    let mut previous = 0;
    let freq = larp_core::flight::qpc_freq();
    for s in rx {
        let f = s.f;
        let id = f.present_id;
        let valid = previous + 1 == id && prior.is_some();
        if !valid { trigger.consecutive = 0; }
        let gap = f.frame_gap_us(freq);
        let event = trigger.step(gap, s.budget);
        let delta = |i: usize| if valid { s.rt[i].saturating_sub(prior.unwrap()[i]) } else { 0 };
        let (builds, updates, slabs) = (delta(0), delta(1), delta(4));
        prior = Some(s.rt);
        previous = id;
        if let Some((xe_id, reason, shown, result, evictions)) = s.xefg {
            tracing::info!(target: "larp_gpu::perf", "V9 xefg frame={id} xe_id={xe_id} reason={reason} shown={shown} evictions={evictions} result={result}");
        }
        let [gfx, compute] = s.signalled;
        let [gfx_done, compute_done] = s.completed;
        tracing::info!(target: "larp_gpu::perf",
            "V9 drive frame={id} gap_us={gap} budget_us={} trigger={event} pre_us={} submits={} max_submit_us={} prep_us={} wait_us={} pso_us={} draws={} submit_id={} retired={} gfx={gfx} gfx_done={gfx_done} compute={compute} compute_done={compute_done} delta_valid={valid} builds={builds} updates={updates} slabs={slabs} fg={} dropped={}",
            s.budget, f.pre_submit_gap_us(freq), f.submits, f.max_submit_us, s.prep, s.wait,
            f.pso_wait_us, f.draws, s.sent, s.done, f.fg_state, s.drops);
    }
}

pub(crate) fn present(f: FlightFrame, wait: u64) {
    if !enabled() { return; }
    static TX: OnceLock<Option<SyncSender<Sample>>> = OnceLock::new();
    let Some(tx) = TX.get_or_init(|| {
        let (tx, rx) = sync_channel(128);
        std::thread::Builder::new().name("larp-driving".into()).spawn(move || writer(rx))
            .map_err(|e| tracing::warn!("driving trace unavailable: {e}")).ok().map(|_| tx)
    }) else { return };
    let (sent, done) = crate::host::submissions();
    let budget = crate::frame::title_schedule().as_micros() as u64;
    let sample = Sample {
        xefg: XEFG.lock().unwrap_or_else(|e| e.into_inner()).take(),
        f, wait, sent, done, prep: PREP.swap(0, Relaxed),
        budget: if budget == 0 { 16667 } else { budget.min(1_000_000) },
        signalled: SIGNAL.each_ref().map(|s| s.load(Relaxed)),
        completed: std::array::from_fn(crate::host::capture_completed),
        rt: crate::rt::driving_counts(), drops: DROPS.load(Relaxed),
    };
    if tx.try_send(sample).is_err() { DROPS.fetch_add(1, Relaxed); }
}

#[test]
fn driving_trigger_tracks_budget_and_recovers() {
    let mut t = Trigger::default();
    for _ in 0..4 { assert!(!t.step(36000, 33333)); }
    assert!(t.step(36000, 33333));
    assert!(!t.step(33000, 33333));
    assert!(t.step(46000, 33333));
    assert!(!t.step(17000, 16667));
    assert!(t.step(24000, 16667));
}
