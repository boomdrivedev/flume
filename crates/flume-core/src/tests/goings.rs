//! What a launch that is refused and a close may touch: their own place alone.

use crate::telemetry::tests::{held, World};
use flume_seams::{AgentState, Exit, HeldState, Phase, PlaceId, TraceHeld};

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

/// A close of an agent of a place that this computer does not hold asks no
/// terminal, since nothing could say that it began.
#[test]
fn an_agent_of_no_place_is_not_closed() {
    let world = World::new();
    let place = world.launch("one");
    let held = world.store.held(&place).expect("the place");
    let start = held.stages[0].start.clone().expect("its start");
    let nowhere = PlaceId::new("/home/someone/nowhere");
    let closed = world.engine().close_agent(&nowhere, &start);
    let why = closed.expect_err("the close of no place");
    assert!(why.contains("no place"), "{why}");
    assert_eq!(world.terminal.log.count("close"), 0, "the closes asked");
}

/// A terminal that flume only prints a command for neither closes it nor reads
/// it, so the agent of a stage that still runs has ended once its watch heard
/// its exit. In a terminal that holds its agents, one that stands under the
/// identity after that exit is a copy, which has not ended.
#[test]
fn an_agent_whose_exit_was_heard_has_ended_where_its_terminal_holds_none() {
    for holds in [false, true] {
        let world = World::new();
        let place = world.launch("one");
        let held = world.store.held(&place).expect("the place");
        let start = held.stages[0].start.clone().expect("its start");
        let terminal = &world.terminal;
        terminal.refuse_close(&start.identity);
        if !holds {
            terminal.holds_nothing();
        }
        let engine = world.engine();
        let closed = engine.close_agent(&place, &start);
        closed.expect_err("the close while it runs");
        terminal.send_exit(&start.identity, Exit::Code { code: 2 });
        assert!(engine.observe(&place, &start, crate::Look::Life).exited());
        terminal.set_state(&start.identity, AgentState::Waiting);
        let closed = engine.close_agent(&place, &start);
        assert_eq!(closed.is_ok(), !holds, "holds agents {holds}: {closed:?}");
    }
}
