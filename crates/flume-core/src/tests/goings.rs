//! What a launch that is refused may touch: its own place alone.

use crate::telemetry::tests::{held, World};
use flume_seams::{HeldState, Phase, PlaceId, TraceHeld};

/// The place `fix--one` as the launch whose trace is `trace` makes it.
fn making(trace: &str) -> HeldState {
    let mut held = held();
    held.phase = Phase::Making {
        by: "a launch".into(),
    };
    held.current = None;
    held.trace = Some(TraceHeld {
        trace: trace.repeat(32),
        span: "c".repeat(16),
        from: 0,
        ended: None,
    });
    held
}

/// A launch that is refused after its place went and another launch took its
/// path ends nothing of that one and removes no folder of it.
#[test]
fn a_refused_launch_leaves_the_next_place_at_its_path() {
    let world = World::new();
    let engine = world.engine();
    let (first, second) = (making("a"), making("b"));
    let place = &second.place.id;
    engine.put(&second).expect("the second launch");
    engine.make_folder(place).expect("its folder");

    let said = engine.refuse_launch(&first, "the forge is closed".into());
    assert!(said.contains("the forge is closed"), "{said}");
    let id = engine.store.registered_at(place).expect("the registry");
    assert_eq!(id.map(|(id, _)| id), Some("b".repeat(32)), "who stands");
    let stands = engine.store.read(place).expect("the second place").state;
    assert!(matches!(stands.phase, Phase::Making { .. }), "{stands:?}");

    let said = engine.refuse_launch(&second, "the forge is closed".into());
    assert_eq!(said, "the forge is closed");
    let id = engine.store.registered_at(place).expect("the registry");
    assert_eq!(id, None, "who stands once it is refused itself");
}
