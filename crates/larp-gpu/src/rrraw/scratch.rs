//! A lease can be held both by GPU command lists and deferred CPU readers.
//! Returning it on the last Arc drop protects delayed readbacks and cross-list guides.
use super::{guides::surfaces, hit};
use crate::host::HostList;
use std::sync::{Arc, Mutex, OnceLock};
use windows::Win32::Graphics::Direct3D12::*;

#[derive(Clone, Copy)]
pub(super) enum Kind { Predicate, Readback, Water }

const LIMIT: usize = 8;
struct Pool {
    generation: u64,
    free: [Vec<ID3D12Resource>; 3],
}
static POOL: Mutex<Pool> = Mutex::new(Pool { generation: 0, free: [const { Vec::new() }; 3] });

pub(crate) struct Lease {
    pub(super) buffer: ID3D12Resource,
    kind: Kind,
    generation: Option<u64>,
}

impl Drop for Lease {
    fn drop(&mut self) {
        let Some(generation) = self.generation else { return };
        let mut pool = POOL.lock().unwrap_or_else(|e| e.into_inner());
        if pool.generation == generation {
            let free = &mut pool.free[self.kind as usize];
            if free.len() < LIMIT {
                free.push(self.buffer.clone());
            }
        }
    }
}

pub(super) fn clear() {
    let mut pool = POOL.lock().unwrap_or_else(|e| e.into_inner());
    pool.generation = pool.generation.wrapping_add(1);
    let free = std::mem::take(&mut pool.free);
    drop(pool);
    drop(free);
}

pub(super) fn take(list: &HostList, device: &ID3D12Device, kind: Kind) -> Result<Arc<Lease>, &'static str> {
    static ON: OnceLock<bool> = OnceLock::new();
    let enabled = crate::perf_flags::env_bool_default_off(&ON, "LARP_RR_SCRATCH_POOL", "RR buffer reuse");
    let (generation, cached) = if enabled {
        let mut pool = POOL.lock().unwrap_or_else(|e| e.into_inner());
        (Some(pool.generation), pool.free[kind as usize].pop())
    } else { (None, None) };
    let reused = cached.is_some();
    let buffer = if let Some(buffer) = cached {
        buffer
    } else {
        let (bytes, heap, initial) = match kind {
            Kind::Predicate => (8, D3D12_HEAP_TYPE_DEFAULT, D3D12_RESOURCE_STATE_COPY_DEST),
            Kind::Readback => (4, D3D12_HEAP_TYPE_READBACK, D3D12_RESOURCE_STATE_COPY_DEST),
            Kind::Water => (surfaces::BIAS_BYTES as u64, D3D12_HEAP_TYPE_DEFAULT, D3D12_RESOURCE_STATE_COMMON),
        };
        hit::make_buffer(device, bytes, heap, D3D12_RESOURCE_FLAG_NONE, initial)?
    };
    crate::rrperf::allocation(kind as usize, reused);
    let lease = Arc::new(Lease { buffer, kind, generation });
    // A list only releases its holds after completion or abandonment. Default
    // heap buffers decay to COMMON between submissions. Every byte is rewritten.
    list.hold(Box::new(lease.clone()));
    Ok(lease)
}
