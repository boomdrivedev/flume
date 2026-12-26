//! What a queue remembers of the acts that this process does.

use super::*;
use crate::telemetry::tests::World;

/// An act counts as this process's own from the turn that begins it until
/// its end stands. So a read between the turn that ends it and the stores'
/// commit does not take it for an act of an earlier run, which nobody does
/// any more.
#[test]
fn an_act_is_this_processs_own_until_its_end_stands() {
    let world = World::new();
    let place = world.launch("one");
    let engine = world.engine();
    let states = Arc::new(HeldStates::default());
    let queue = Places {
        states: states.clone(),
    };
    let held = world.store.held(&place).expect("the place");
    let start = held.stages[0].start.clone().expect("its start");
    let identity = start.identity;
    let standing = || {
        let stands = engine.stands_now(&place).expect("the stores read");
        stands.expect("the place stands")
    };
    let id = engine.store.id_of(&place).expect("its id");
    let turn = |closing: &Closing| {
        let standing = standing();
        let [wrote, change] = [(); 2].map(|()| {
            let change = standing.closing("cause", closing);
            change.expect("a change")
        });
        queue.writes(&id, "cause", &standing, wrote, vec![]);
        (standing, change)
    };
    let stands = |(standing, change): (Standing, Changed)| {
        let wrote = engine.store.write(&standing.at, change, vec![]);
        wrote.expect("the stores take it");
    };

    let begins = Closing::Begins {
        identity: identity.clone(),
    };
    stands(turn(&begins));
    let acts = standing().at.state().acts.clone();
    let act = acts.iter().find(|act| act.kind == "close_agent");
    let act = act.expect("the close is open").id.clone();
    assert!(states.began(&act), "the close once it began");

    let came = Closing::Came {
        act: act.clone(),
        refused: None,
    };
    let ended = turn(&came);
    assert!(states.began(&act), "the close before its end stands");
    stands(ended);
    turn(&begins);
    assert!(!states.began(&act), "the close at the next turn");
}
