//! The places that the core reads and writes, over the fakes: each fact of a
//! place reads back from the events that its write made, in the process that
//! wrote it and in one that starts after it.

use super::*;
use crate::kept::Kept as Stores;
use crate::telemetry::tests::held;
use flume_fakes::{FakeDriveStores, FakeHost, FakeStore};

fn stores() -> (Stores, Arc<FakeDriveStores>) {
    let drives = Arc::new(FakeDriveStores::default());
    let host = Arc::new(FakeHost::default());
    (
        Stores::new(FakeStore::default(), drives.clone(), host),
        drives,
    )
}

/// The place before its stage's first start, with that start begun, and with
/// its work dropped.
fn states() -> Vec<HeldState> {
    let mut begun = held();
    begun.stages[0].state = StageState::Begun;
    begun.stages[0].starts = 1;
    begun.stages[0].start = Some(crate::telemetry::tests::start(1, 1_000_000));
    let mut dropped = begun.clone();
    dropped.ends = vec![EndHeld {
        of: EndOf::Over {
            over: Over::Dropped,
            words: None,
            head: None,
        },
        read_at: 1_000_000,
        delivery_recorded: false,
        answer: None,
        claim: None,
    }];
    dropped.phase = Phase::Over {
        over: Over::Dropped,
        kept: None,
    };
    vec![held(), begun, dropped]
}

/// The differences between two states, each fact by its path.
fn differences(one: &HeldState, other: &HeldState) -> Vec<String> {
    changes::differences(one, other)
}

#[test]
fn a_place_reads_back_from_its_events() {
    for state in states() {
        let (stores, _) = stores();
        stores.put(&state.place.id.clone(), state.clone());
        let written = stores.held(&state.place.id).expect("the place");
        assert_eq!(written.phase, state.phase);
        assert_eq!(written.stages[0].state, state.stages[0].state);
        assert_eq!(written.place.brief, state.place.brief);
    }
}

#[test]
fn a_place_reads_the_same_after_flume_host_starts_again() {
    // What a fresh process reads of a place is what its events say: it
    // differs from the state that was written in the facts alone that no
    // event says.
    for state in states() {
        let (stores, _) = stores();
        stores.put(&state.place.id.clone(), state.clone());
        let state = stores.held(&state.place.id).expect("the place");
        stores.restart();
        let mut read = stores.held(&state.place.id).expect("the place");
        changes::unsaid(&state, &mut read);
        assert_eq!(differences(&read, &state), Vec::<String>::new());
    }
}

#[test]
fn a_store_that_cannot_be_read_gives_no_place_and_names_its_drive() {
    let (stores, drives) = stores();
    let state = held();
    stores.put(&state.place.id.clone(), state.clone());
    assert_eq!(stores.places(), vec![state.place.id.clone()]);
    drives.local().unreadable(Some("shut"));
    let joined = Joined::new(
        stores.files.clone(),
        drives,
        Arc::new(|_, _| None),
        Arc::new(|| (0, "test".into(), None)),
    );
    let every = joined.every_place();
    assert!(every.held.is_empty());
    assert_eq!(every.drives.len(), 1);
}

#[test]
fn a_change_to_a_state_read_leaves_the_kept_one_as_it_was() {
    let (stores, _) = stores();
    let state = held();
    stores.put(&state.place.id.clone(), state.clone());
    let mut read = stores.held(&state.place.id).expect("the place");
    let was = read.clone();
    read.priority = 7;
    assert_eq!(stores.held(&state.place.id), Some(was));
}

#[test]
fn an_agent_left_in_its_pane_reads_back_after_flume_host_starts_again() {
    // A conversation's end holds, of the agent that was let go, that flume
    // left what the terminal brought back in its pane.
    let (stores, _) = stores();
    let [_, mut held, _] = <[HeldState; 3]>::try_from(states()).expect("three states");
    let id = held.place.id.clone();
    stores.put(&id, held.clone());
    held.stages[0].state = StageState::EndedShort;
    held.stages[0].end = Some(StageEnd {
        words: Some("which form?".into()),
        needs: Some(StopKind::NeedsAnswer),
        open_until: Some(1_003_600),
        ..StageEnd::default()
    });
    crate::held::record_ends(&mut held, 1_000_000);
    stores.put(&id, held);
    stores.change(&id, |held| {
        let end = held.stages[0].end.as_mut().expect("its end");
        end.closed = Some(SessionClosed {
            at: 1_000_000,
            by: ClosedBy::AgentEnded,
            ended_at: None,
            left_in_pane: true,
        });
    });
    stores.restart();
    let held = stores.held(&id).expect("the place");
    let end = held.stages[0].end.as_ref().expect("its end");
    assert!(end.closed.is_some_and(|closed| closed.left_in_pane));
    assert!(!end.left_in_pane, "the stage's own end left none");
}

#[test]
fn a_change_with_no_reason_is_refused() {
    // A wait for room is said with what it waits for. A decision that has a
    // stage wait and gives no such words is written by no event, so it is
    // refused and the place stays as it was.
    let (stores, _) = stores();
    let state = held();
    let id = state.place.id.clone();
    stores.put(&id, state);
    let was = stores.held(&id).expect("the place");
    let mut next = was.clone();
    next.stages[0].state = StageState::WaitingForRoom;
    next.stages[0].room = None;
    let refused = stores.refusal(&next).expect("a refusal");
    assert!(refused.contains("no event says"), "{refused}");
    assert_eq!(stores.held(&id), Some(was));
}

#[test]
fn a_place_launched_while_every_place_is_read_still_names_its_maker() {
    // The reader listed the places before the launch, so its list lacks the
    // place. No event names the process that makes a place: were it
    // forgotten, a settle would undo the launch under its running setup.
    let (stores, _) = stores();
    let stores = Arc::new(stores);
    let mut making = held();
    making.phase = Phase::Making { by: "7@1".into() };
    let (id, phase) = (making.place.id.clone(), making.phase.clone());
    let launches = stores.clone();
    stores.during_next_read_every(move || launches.put(&making.place.id.clone(), making));
    assert_eq!(stores.places(), vec![], "the list is older than the place");
    assert_eq!(stores.held(&id).expect("the place").phase, phase);
}

#[test]
fn a_read_replaces_no_state_kept_meanwhile() {
    // A read builds the state from the events alone, which name no maker,
    // while the launch that wrote them keeps its own state. The read's gives
    // way to it at the same version and at a later one, and replaces one
    // that it saw before it read, and an older one.
    let (stores, _) = stores();
    let mut making = held();
    making.phase = Phase::Making { by: "7@1".into() };
    let id = making.place.id.clone();
    stores.put(&id, making);
    let states = stores.states();
    let (key, kept) = {
        let all = states.lock();
        let (key, kept) = all.iter().next().expect("the place is kept");
        (key.clone(), kept.clone())
    };
    let version = kept.version;
    let mut read = PlaceState::clone(&kept.state);
    read.held.phase = Phase::Making { by: String::new() };
    for (older, before) in [(version, None), (version - 1, None), (version, Some(1))] {
        let stands = states.keep_read(&key, older, read.clone(), before);
        assert_eq!(stands.held.phase, kept.held.phase, "at {older}");
    }
    let seen = states.keep_read(&key, version, read.clone(), Some(version));
    assert_eq!(seen.held.phase, read.held.phase);
}

#[test]
fn a_hibernated_session_that_its_caller_stopped_reads_back_stopped() {
    let (stores, _) = stores();
    let [_, mut held, _] = <[HeldState; 3]>::try_from(states()).expect("three states");
    let id = held.place.id.clone();
    stores.put(&id, held.clone());
    held.stages[0].state = StageState::EndedShort;
    held.stages[0].end = Some(StageEnd {
        words: Some("which form?".into()),
        needs: Some(StopKind::NeedsAnswer),
        open_until: Some(1_003_600),
        ..StageEnd::default()
    });
    crate::held::record_ends(&mut held, 1_000_000);
    stores.put(&id, held);
    let closed = |by| SessionClosed {
        at: 1_000_000,
        by,
        ended_at: Some(1_000_000),
        left_in_pane: false,
    };
    stores.change(&id, |held| {
        let stage = &mut held.stages[0];
        stage.end.as_mut().expect("its end").closed = Some(closed(ClosedBy::Hibernated));
        let start = stage.start.as_mut().expect("its start");
        start.hibernated = Some(HibernationHeld {
            since: 1_000_000,
            why: HibernatedBy::Caller,
            account: start.account.as_ref().map(|account| account.name.clone()),
        });
    });
    stores.change(&id, |held| {
        let stage = &mut held.stages[0];
        stage.end.as_mut().expect("its end").closed = Some(closed(ClosedBy::Stopped));
        stage.start.as_mut().expect("its start").hibernated = None;
    });
    stores.restart();
    let held = stores.held(&id).expect("the place");
    let stage = &held.stages[0];
    let end = stage.end.as_ref().expect("its end");
    assert_eq!(end.closed, Some(closed(ClosedBy::Stopped)));
    assert_eq!(stage.start.as_ref().expect("its start").hibernated, None);
}

#[test]
fn a_place_that_did_not_move_is_read_by_its_count() {
    // Another engine writes, so this one learns of it from the stores alone.
    let (stores, drives) = stores();
    let first = held();
    let mut second = held();
    second.place.id = PlaceId::new("/places/fix--two");
    for state in [&first, &second] {
        stores.put(&state.place.id.clone(), state.clone());
    }
    let reader = Joined::new(
        stores.files.clone(),
        drives.clone(),
        Arc::new(|_, _| None),
        Arc::new(|| (0, "test".into(), None)),
    );
    let read = || {
        let logs = [&drives.local().log, &drives.host().log];
        logs.iter().for_each(|log| log.clear());
        assert_eq!(reader.read_every().len(), 2);
        logs.map(|log| [log.of("events_of"), log.of("records_of")].concat())
    };
    let [own, host] = read();
    assert_eq!(own.len(), 2, "each place is built once: {own:?}");
    assert!(!host.is_empty(), "the computer's own store was not read");
    assert_eq!(read().concat(), Vec::<String>::new(), "nothing moved");
    stores.change(&second.place.id, |held| held.priority = 7);
    let id = reader.id_of(&second.place.id).expect("the place");
    let [own, _] = read();
    assert_eq!(own, [format!("events_of {id}")], "the one that moved");
    drives.host().log.clear();
    let registered = reader.registration_of(&id).expect("its registration");
    assert_eq!(registered.expect("registered").1, second.place.id);
    let taken = drives.host().log.of("records_of");
    assert_eq!(taken, Vec::<String>::new(), "its records did not move");
    let priority = |place| reader.read(place).expect("the place").state.priority;
    assert_eq!(priority(&second.place.id), 7);
    assert_eq!(priority(&first.place.id), first.priority);
}
