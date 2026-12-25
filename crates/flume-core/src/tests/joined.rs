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
