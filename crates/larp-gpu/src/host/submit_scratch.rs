//! Reusable storage for one submission. Never retain command references,
//! object identities or pending notifications across submissions.
use super::{FastSet, ID3D12CommandList, Planned, Reuse};
use std::cell::Cell;

type Wait = (usize, usize, usize);

#[derive(Default)]
pub(super) struct SubmitScratch {
    pub(super) lists: Vec<Option<ID3D12CommandList>>,
    pub(super) gfx_batch: Vec<Option<ID3D12CommandList>>,
    pub(super) pending_mips_sent: Vec<u64>,
    pub(super) firsts: Vec<usize>,
    pub(super) ends: Vec<usize>,
    pub(super) groups_of: Vec<usize>,
    pub(super) sent_objects: FastSet<*const crate::bufobj::Object>,
    pub(super) waits: Vec<Wait>,
}

thread_local! {
    static POOL: Cell<SubmitScratch> = Cell::new(SubmitScratch::default());
}

impl SubmitScratch {
    pub(super) fn take(runs: usize) -> Self {
        let mut s = POOL.with(Cell::take);
        s.lists.reserve(2 * runs + 1);
        s.firsts.reserve(runs);
        s.groups_of.reserve(runs);
        s
    }

    pub(super) fn recycle(mut self) {
        // Reuse keeps each buffer bounded by the host's existing byte limit.
        self.lists.reuse();
        self.gfx_batch.reuse();
        self.pending_mips_sent.reuse();
        self.firsts.reuse();
        self.ends.reuse();
        self.groups_of.reuse();
        self.sent_objects.reuse();
        self.waits.reuse();
        POOL.with(|slot| slot.set(self));
    }
}

// PLANNED is final after recheck. The relay still tests the live written
// ranges just before each list. Only the immutable requests are grouped.
pub(super) fn index_waits<'a>(planned: impl Iterator<Item = &'a Planned>, out: &mut Vec<Wait>) {
    out.clear();
    out.extend(planned.filter_map(|p| match *p {
        Planned::Wait(list, from, to) => Some((list, from, to)),
        _ => None,
    }));
    out.sort_unstable_by_key(|w| w.0);
}

#[inline]
pub(super) fn waits_for<'a>(waiting: &mut &'a [Wait], list: usize) -> &'a [Wait] {
    if waiting.first().is_none_or(|w| w.0 != list) {
        return &[];
    }
    let n = waiting.partition_point(|w| w.0 == list);
    let (now, rest) = waiting.split_at(n);
    *waiting = rest;
    now
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scratch_reuses_storage_but_drops_all_ids_and_large_spikes() {
        let mut s = SubmitScratch::take(32);
        s.lists.push(None);
        let ptr = s.lists.as_ptr();
        s.gfx_batch.push(None);
        s.pending_mips_sent.push(7);
        s.sent_objects.insert(std::ptr::null());
        s.waits.push((0, 1, 2));
        s.firsts.push(1);
        s.groups_of.push(2);
        s.ends.reserve(super::super::KEEP_BYTES);
        s.recycle();
        let s = SubmitScratch::take(1);
        assert_eq!(s.lists.as_ptr(), ptr);
        assert!(s.lists.is_empty() && s.gfx_batch.is_empty());
        assert!(s.pending_mips_sent.is_empty() && s.sent_objects.is_empty());
        assert!(s.waits.is_empty() && s.firsts.is_empty() && s.groups_of.is_empty());
        assert_eq!(s.ends.capacity(), 0);
    }

    #[test]
    fn planned_waits_match_individual_scans_for_sparse_and_dense_lists() {
        let mut index = vec![(0, 0, 0)];
        for count in [0, 1, 100, 8192] {
            let plans: Vec<_> = (0..count)
                .map(|i| Planned::Wait(((i * 31) % 113) * 2, i % 256, i % 256 + 12))
                .collect();
            index_waits(plans.iter(), &mut index);
            let mut left = index.as_slice();
            for list in 0..230 {
                let mut expected: Vec<_> = plans
                    .iter()
                    .filter_map(|p| match *p {
                        Planned::Wait(l, a, b) if l == list => Some((l, a, b)),
                        _ => None,
                    })
                    .collect();
                let mut actual = waits_for(&mut left, list).to_vec();
                expected.sort_unstable();
                actual.sort_unstable();
                assert_eq!(expected, actual);
            }
            assert!(left.is_empty());
        }
    }
}
