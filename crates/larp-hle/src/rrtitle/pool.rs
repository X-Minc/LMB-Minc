//! Shared heaps for Beer RR. Adapted from the 0.9.1 native reflection
//! placement observer (apps/larp/src/native/reflection_cut.rs).
use super::TitleMode;
use std::sync::atomic::{AtomicUsize, Ordering};

const PLACE_CALL: usize = 0x0247_40d0;
const PLACE_TARGET: usize = 0x0131_a270;
static IMAGE: AtomicUsize = AtomicUsize::new(0);

pub(super) fn prepare(
    mode: TitleMode,
    shared: bool,
    may_share_later: bool,
    install: impl FnOnce() -> Result<(), &'static str>,
) -> Result<(), &'static str> {
    if !shared && !may_share_later {
        return Ok(());
    }
    if mode != TitleMode::Beer {
        return if shared {
            Err("alias_pool_shared")
        } else {
            Ok(())
        };
    }
    // Registration can precede the first budget-driven layout. A private
    // pool can still run without observation. require_own checks every
    // binding even if sharing starts mid-session.
    match install() {
        Ok(()) => {
            tracing::info!("LARP_RR_RAW_POOL shared={} selective=1", u8::from(shared));
            Ok(())
        }
        Err(why) if shared => Err(why),
        Err(_) => Ok(()),
    }
}

fn views() -> impl Iterator<Item = usize> {
    // Opaque, glass, water. Include both history buffers regardless of parity.
    (0..3)
        .flat_map(|layer| {
            let slot = layer * 8;
            [
                0x876e210 + slot,
                0x876e2d0 + slot,
                0x876e3a0 + slot,
                0x876e330 + slot,
                0x876e8a0 + slot,
                0x876e8f0 + 2 * slot,
                0x876e8f8 + 2 * slot,
            ]
        })
        .chain([0x876e290])
}

fn is_reflection(texture: usize, mut backing: impl FnMut(usize) -> Option<usize>) -> bool {
    texture != 0 && views().any(|rva| backing(rva) == Some(texture))
}

// The title may already have released a view during a reset. Only inspect
// readable pointers. A missing identity never authorizes a shared binding.
fn word(at: usize) -> Option<usize> {
    use windows_sys::Win32::System::{
        Diagnostics::Debug::ReadProcessMemory, Threading::GetCurrentProcess,
    };
    let mut result = 0usize;
    let mut bytes = 0;
    // SAFETY: the OS checks the source and the output is exactly one word.
    let ok = unsafe {
        ReadProcessMemory(
            GetCurrentProcess(),
            at as _,
            (&raw mut result).cast(),
            size_of::<usize>(),
            &mut bytes,
        )
    };
    (ok != 0 && bytes == size_of::<usize>()).then_some(result)
}

unsafe extern "system" fn place(texture: usize, placement: usize) {
    let base = IMAGE.load(Ordering::Acquire);
    // SAFETY: install verifies the direct call to this exact retail function,
    // whose signature is the same as this wrapper. Always forward exactly once.
    let original: unsafe extern "system" fn(usize, usize) =
        unsafe { std::mem::transmute(base + PLACE_TARGET) };
    let forward = || unsafe { original(texture, placement) };
    if larp_gpu::rrraw::armed()
        && is_reflection(texture, |rva| {
            let view = word(base + rva)?;
            if view == 0 {
                return None;
            }
            word(view.checked_add(8)?)
        })
    {
        larp_gpu::rrraw::reflection_allocation(forward);
    } else {
        forward();
    }
}

pub(super) fn install(base: usize) -> Result<(), &'static str> {
    let mut expected = [0xe8; 5];
    expected[1..].copy_from_slice(&((PLACE_TARGET as i32) - (PLACE_CALL as i32) - 5).to_le_bytes());
    // SAFETY: called only by the retail startup path before any title thread
    // runs. call_site compares all five bytes and leaves mismatches untouched.
    unsafe { larp_loader::call_site(base + PLACE_CALL, &expected, place as *const () as usize) }
        .map_err(|err| {
            tracing::warn!(?err, "Beer RR: cannot verify the reflection placement call");
            "reflection_factory_unavailable"
        })?;
    IMAGE.store(base, Ordering::Release);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sharing_needs_a_verified_factory_only_for_beer() {
        assert_eq!(prepare(TitleMode::Beer, false, false, || panic!()), Ok(()));
        assert_eq!(prepare(TitleMode::Beer, true, false, || Ok(())), Ok(()));
        for mode in [TitleMode::Full, TitleMode::Hooks] {
            assert_eq!(
                prepare(mode, true, false, || panic!()),
                Err("alias_pool_shared")
            );
        }
    }

    #[test]
    fn future_sharing_marks_early_textures_without_blocking_private_pools() {
        let mut attempted = false;
        let result = prepare(TitleMode::Beer, false, true, || {
            attempted = true;
            Err("reflection_factory_unavailable")
        });
        assert!(attempted);
        assert_eq!(result, Ok(()));
        assert_eq!(prepare(TitleMode::Hooks, false, true, || panic!()), Ok(()));
    }

    #[test]
    fn every_reflection_layer_matches_by_identity_not_just_by_format() {
        assert_eq!(views().collect::<std::collections::HashSet<_>>().len(), 22);
        for slot in [0x876e210, 0x876e2d8, 0x876e3b0, 0x876e918, 0x876e290] {
            assert!(is_reflection(123, |rva| (rva == slot).then_some(123)));
        }
        assert!(!is_reflection(0, |_| panic!()));
        assert!(!is_reflection(456, |_| Some(123)));
        assert!(!is_reflection(456, |_| None));
    }
}
