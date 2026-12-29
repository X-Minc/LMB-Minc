use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    Auto,
    Sdl,
    Prefer,
    Xinput,
}

pub(super) fn mode() -> Mode {
    static MODE: LazyLock<Mode> =
        LazyLock::new(|| match std::env::var("LARP_PAD_BACKEND").as_deref() {
            Ok("xinput") => Mode::Xinput,
            Ok("prefer") => Mode::Prefer,
            Ok("sdl") => Mode::Sdl,
            _ => Mode::Auto,
        });
    *MODE
}

pub(super) fn use_xinput(mode: Mode, sdl_present: bool, xinput_present: bool) -> bool {
    match mode {
        Mode::Xinput => true,
        Mode::Prefer => xinput_present,
        Mode::Sdl => false,
        Mode::Auto => !sdl_present,
    }
}

#[test]
fn backend_preference_is_independent_of_menu_and_buttons() {
    for sdl in [false, true] {
        for xbox in [false, true] {
            assert_eq!(use_xinput(Mode::Prefer, sdl, xbox), xbox);
            assert_eq!(use_xinput(Mode::Auto, sdl, xbox), !sdl);
            assert!(!use_xinput(Mode::Sdl, sdl, xbox));
            assert!(use_xinput(Mode::Xinput, sdl, xbox));
        }
    }
}

use super::{PADS, PadConnection, PadState};

#[derive(Default)]
pub(super) struct Route {
    primary: Option<usize>,
    bound: Option<u64>,
    dedup: bool,
    trace: bool,
    last: [Option<PadConnection>; PADS],
    buttons: [u32; PADS],
}

impl Route {
    pub(super) fn new() -> Self {
        let flag = |name| std::env::var(name).as_deref() == Ok("1");
        let primary = std::env::var("LARP_PAD_PRIMARY")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .filter(|n| (1..=PADS).contains(n))
            .map(|n| n - 1);
        Self {
            primary,
            dedup: std::env::var("LARP_PAD_DEDUP").as_deref() != Ok("0"),
            trace: flag("LARP_PAD_TRACE"),
            ..Self::default()
        }
    }

    pub(super) fn apply(
        &mut self,
        pads: &mut [Option<PadState>; PADS],
        connections: &mut [Option<PadConnection>; PADS],
        ids: [Option<u64>; PADS],
    ) {
        let selected = self.primary.map(|slot| {
            // XInput has slots but no SDL serials. Discard the old binding on handoff.
            if connections.contains(&Some(PadConnection::XInput))
                && !connections
                    .iter()
                    .flatten()
                    .any(|c| matches!(c, PadConnection::Sdl(_)))
            {
                self.bound = None;
                return slot;
            }
            if self.bound.is_none() {
                self.bound = ids[slot];
            }
            self.bound.map_or(slot, |id| {
                ids.iter().position(|v| *v == Some(id)).unwrap_or(PADS)
            })
        });
        for i in 0..PADS {
            if selected.is_some_and(|slot| i != slot)
                || (selected.is_none()
                    && self.dedup
                    && ids[i].is_some()
                    && ids[..i].contains(&ids[i]))
            {
                pads[i] = None;
                connections[i] = None;
            }
            let Some(pad) = &mut pads[i] else {
                self.buttons[i] = 0;
                continue;
            };
            if self.trace && self.buttons[i] != pad.buttons {
                tracing::info!(
                    slot = i,
                    buttons = pad.buttons,
                    map = larp_gpu::frame::world_map(),
                    "pad buttons"
                );
                self.buttons[i] = pad.buttons;
            }
        }
        if self.last != *connections {
            self.last = *connections;
            tracing::info!(?connections, ?selected, "controller route");
        }
    }
}

#[test]
fn controller_route_handles_reconnect_and_duplicates() {
    use super::{A, Y};
    let mut route = Route {
        dedup: true,
        ..Route::default()
    };
    let poll = |r: &mut Route, ids| {
        let mut pads = [Some(PadState {
            buttons: A | Y,
            ..Default::default()
        }); PADS];
        r.apply(&mut pads, &mut [Some(PadConnection::Synthetic); PADS], ids);
        pads.map(|p| p.map(|v| v.buttons))
    };
    let b = Some(A | Y);
    assert_eq!(
        poll(&mut route, [Some(1), Some(1), None, None]),
        [b, None, b, b]
    );
    route.primary = Some(1);
    assert_eq!(
        poll(&mut route, [None, Some(1), None, None]),
        [None, b, None, None]
    );
    assert_eq!(poll(&mut route, [None; PADS]), [None; PADS]);
    assert_eq!(
        poll(&mut route, [Some(1), None, None, None]),
        [b, None, None, None]
    );
}

#[test]
fn controller_backend_handoff_preserves_all_face_buttons() {
    use super::{A, B, X, Y};
    let mut route = Route {
        primary: Some(0),
        dedup: true,
        ..Route::default()
    };
    for (kind, id) in [
        (PadConnection::Sdl(1), Some(11)),
        (PadConnection::XInput, None),
        (PadConnection::Sdl(2), Some(22)),
    ] {
        for bits in 0u32..16 {
            let buttons = [A, B, X, Y]
                .into_iter()
                .enumerate()
                .filter(|(i, _)| bits & (1 << i) != 0)
                .fold(0, |b, (_, v)| b | v);
            let mut pads = [
                Some(PadState {
                    buttons,
                    ..Default::default()
                }),
                None,
                None,
                None,
            ];
            let mut connections = [Some(kind), None, None, None];
            route.apply(&mut pads, &mut connections, [id, None, None, None]);
            assert_eq!(pads[0].unwrap().buttons, buttons);
            assert_eq!(connections[0], Some(kind));
        }
    }
}
