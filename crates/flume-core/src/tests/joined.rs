//! The store the core reads through, as units over the fakes: a place's
//! document joined with flume's store by its trace, its stages' runs and
//! their ends among it, and a document the store does not hold read as no
//! place.

use super::*;
use crate::drive::{ended_of, launched_of};
use crate::telemetry::tests::held;
use flume_fakes::{FakeDriveStore, FakeDriveStores, FakeStore};

const TRACE: &str = "0af7651916cd43dd8448eb211c80319c";

/// A landed place of telemetry's units, whole, under the trace `trace`,
/// its kind read from its source.
fn landed(trace: &str) -> HeldState {
    let mut state = held();
    state.place.address = Some("madswan/atlas".into());
    state.place.kind_from = Some(KindFrom {
        identity: KindIdentity {
            source: "flume".into(),
            name: "fix".into(),
            version: 2,
            spelled: "flume/fix@2".into(),
        },
        source: "flume".into(),
        source_file: None,
        kind_dir: None,
        declaration_file: None,
        revision: None,
        hash: None,
        lock_file: None,
    });
    state.trace = Some(TraceHeld {
        trace: trace.into(),
        span: "b7ad6b7169203331".into(),
        from: 1_764_494_100,
        ended: None,
    });
    state.phase = Phase::Over {
        over: Over::Landed {
            commit: Revision::new("3213e81e"),
        },
        kept: None,
    };
    state
}

/// A join over a fake store holding `states`, each read as its document,
/// at their places, and a fake drive store holding `events`.
fn join(states: &[HeldState], events: &[Event]) -> (Joined, Arc<FakeStore>) {
    let store = Arc::new(FakeStore::default());
    for state in states {
        store.put(&state.place.id, state.clone());
    }
    let drive = Arc::new(FakeDriveStore::default());
    drive.seed(events);
    (
        Joined::new(store.clone(), Arc::new(FakeDriveStores::with_local(drive))),
        store,
    )
}

/// The place's launch and its end, as the acts that make them commit them.
fn launch_and_end(state: &HeldState) -> Vec<Event> {
    let mut events = vec![launched_of(state, false).expect("a place with a trace")];
    events.extend(ended_of(
        state,
        "landed",
        Some(&Revision::new("3213e81e")),
        1_764_500_000,
    ));
    events
}

#[test]
fn a_read_joins_the_document_with_the_store() {
    let state = landed(TRACE);
    let (joined, _) = join(std::slice::from_ref(&state), &launch_and_end(&state));
    let read = joined.read(&state.place.id).expect("the place reads").state;
    assert_eq!(
        (
            read.place.name.as_str(),
            read.place.branch.as_str(),
            read.place.base.as_str(),
            read.place.address.as_deref(),
        ),
        (
            state.place.name.as_str(),
            state.place.branch.as_str(),
            state.place.base.as_str(),
            Some("madswan/atlas"),
        )
    );
    assert_eq!(
        read.place.kind_from.map(|from| from.identity.spelled),
        Some("flume/fix@2".to_string())
    );
    assert_eq!(read.trace.map(|trace| trace.from), Some(1_764_494_100));
    assert_eq!(
        read.phase,
        Phase::Over {
            over: Over::Landed {
                commit: Revision::new("3213e81e"),
            },
            kept: None,
        }
    );
}

#[test]
fn a_document_the_store_lacks_reads_as_no_place() {
    // The store holds no launch of the first, and the launch but no end
    // of the second, whose document is over; it holds the third whole.
    let lacking = landed(TRACE);
    let mut unended = landed("4bf92f3577b34da6a3ce929d0e0e4736");
    unended.place.id = PlaceId::new("/home/someone/r/places/fix--two");
    let mut whole = landed("ffffffffffffffffffffffffffffffff");
    whole.place.id = PlaceId::new("/home/someone/r/places/fix--three");
    let mut events = vec![launched_of(&unended, false).expect("a launch")];
    events.extend(launch_and_end(&whole));
    let (joined, store) = join(&[lacking.clone(), unended.clone(), whole.clone()], &events);
    assert!(joined.read(&lacking.place.id).is_none());
    assert!(joined.read(&unended.place.id).is_none());
    let every: Vec<PlaceId> = joined
        .read_every()
        .into_iter()
        .map(|read| read.state.place.id)
        .collect();
    assert_eq!(every, vec![whole.place.id.clone()]);

    // A document that names no trace reads as no place either, and the
    // documents themselves stand.
    let mut traceless = held();
    traceless.trace = None;
    let (joined, _) = join(&[traceless.clone()], &[]);
    assert!(joined.read(&traceless.place.id).is_none());
    assert!(joined.read_every().is_empty());
    assert_eq!(store.places().len(), 3);
}

#[test]
fn a_reading_names_the_drive_of_a_store_it_could_not_read() {
    let state = landed(TRACE);
    let store = Arc::new(FakeStore::default());
    store.put(&state.place.id, state.clone());
    let drive = Arc::new(FakeDriveStore::default());
    drive.seed(&launch_and_end(&state));
    let joined = Joined::new(
        store.clone(),
        Arc::new(FakeDriveStores::with_local(drive.clone())),
    );
    assert_eq!(joined.every_place().held, vec![state]);
    drive.unreadable(Some("shut"));
    let every = joined.every_place();
    assert!(every.held.is_empty());
    assert_eq!(every.drives, joined.drives());
    assert_eq!(every.drives.len(), 1);
}

#[test]
fn a_joined_read_gives_no_blank() {
    // A live place and a landed one, each read through the join, are the
    // states written, blank in nothing.
    let mut live = landed(TRACE);
    live.phase = Phase::Live;
    let mut over = landed("4bf92f3577b34da6a3ce929d0e0e4736");
    over.place.id = PlaceId::new("/home/someone/r/places/fix--two");
    let mut events = vec![launched_of(&live, false).expect("a launch")];
    events.extend(launch_and_end(&over));
    let (joined, _) = join(&[live.clone(), over.clone()], &events);
    assert_eq!(
        joined.read(&live.place.id).map(|read| read.state),
        Some(live.clone())
    );
    assert_eq!(
        joined.read(&over.place.id).map(|read| read.state),
        Some(over.clone())
    );
    let every: Vec<HeldState> = joined
        .read_every()
        .into_iter()
        .map(|read| read.state)
        .collect();
    assert_eq!(every.len(), 2);
    assert!(every.contains(&live) && every.contains(&over), "{every:?}");
}

/// An end of the code stage's start `start` in `state`, having taken
/// `answered` answers, read at `read_at`.
fn code_end(start: u32, state: StageState, answered: u32, read_at: Seconds) -> EndHeld {
    EndHeld {
        of: EndOf::Stage {
            stage: "code".into(),
            start,
            state,
            quiet_from: None,
            answered,
            end: Box::default(),
        },
        read_at,
        delivery_recorded: false,
        answer: None,
        claim: None,
    }
}

/// A live place under `TRACE` whose code stage stopped short twice in its
/// first run and delivered in its second, each end read at `at` and the
/// next.
fn two_runs(at: Seconds) -> HeldState {
    let mut state = landed(TRACE);
    state.phase = Phase::Live;
    state.stages[0].state = StageState::Delivered;
    state.stages[0].starts = 2;
    state.ends = vec![
        code_end(1, StageState::EndedShort, 0, at),
        code_end(1, StageState::EndedShort, 1, at + 1),
        code_end(2, StageState::Delivered, 0, at + 2),
    ];
    state
}

#[test]
fn a_read_joins_a_stages_runs_from_the_store() {
    // The store's ends read at other times than those the state was put
    // with: the read gives the store's.
    let put = two_runs(100);
    let stored = two_runs(1_764_494_400);
    let mut events = vec![launched_of(&put, false).expect("a launch")];
    events.extend(crate::tests::runs_of(&stored));
    let (joined, _) = join(std::slice::from_ref(&put), &events);
    let read = joined.read(&put.place.id).expect("the place reads").state;
    assert_eq!(read.stages[0].starts, 2);
    let ends: Vec<(u32, StageState, Seconds)> = read
        .ends
        .iter()
        .map(|end| match &end.of {
            EndOf::Stage { start, state, .. } => (*start, *state, end.read_at),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(
        ends,
        [
            (1, StageState::EndedShort, 1_764_494_400),
            (1, StageState::EndedShort, 1_764_494_401),
            (2, StageState::Delivered, 1_764_494_402),
        ]
    );
    assert_eq!(read, stored);
    assert_eq!(
        joined
            .read_every()
            .into_iter()
            .map(|read| read.state)
            .collect::<Vec<_>>(),
        vec![stored]
    );
}

#[test]
fn a_failed_end_joins_as_failed() {
    // A command stage's run that failed: the store holds its end as
    // `v2.StageEnded` `failed`, which the read gives back as the stage
    // state `failed`, at the store's time
    // (a-failed-command-run-ends-in-version-two-of-flumes-store).
    let at = 1_764_494_400;
    let mut stored = landed(TRACE);
    stored.phase = Phase::Live;
    stored.stages[0].state = StageState::Failed;
    stored.stages[0].starts = 1;
    stored.ends = vec![code_end(1, StageState::Failed, 0, at)];
    let mut put = stored.clone();
    put.ends = vec![code_end(1, StageState::Failed, 0, 100)];
    let mut events = vec![launched_of(&put, false).expect("a launch")];
    events.extend(crate::tests::runs_of(&stored));
    // The end is read by its generated name, held to the definition
    // (a-reader-names-each-event-by-its-stores-generated-definition). The
    // test reads a failed run's end, which version 2 alone holds, so
    // version 1's end is passed over.
    let failed_end = name_of::<v2::StageEnded>();
    assert_eq!(
        unclassed(&[failed_end], &[name_of::<v1::StageEnded>()]),
        Vec::<&str>::new()
    );
    assert!(
        events.iter().any(|event| event.name() == failed_end),
        "{events:?}"
    );
    let (joined, _) = join(std::slice::from_ref(&put), &events);
    let read = joined.read(&put.place.id).expect("the place reads").state;
    let ends: Vec<(u32, StageState, Seconds)> = read
        .ends
        .iter()
        .map(|end| match &end.of {
            EndOf::Stage { start, state, .. } => (*start, *state, end.read_at),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(ends, [(1, StageState::Failed, at)]);
    assert_eq!(read, stored);
}

#[test]
fn a_document_with_an_end_the_store_lacks_reads_as_no_place() {
    // The store holds the code stage's two runs, and of the second run no
    // end: the document's delivery of it pairs with none.
    let state = two_runs(1_764_494_400);
    let mut unended = state.clone();
    unended.ends.pop();
    let mut events = vec![launched_of(&state, false).expect("a launch")];
    events.extend(crate::tests::runs_of(&unended));
    let mut other = landed("ffffffffffffffffffffffffffffffff");
    other.place.id = PlaceId::new("/home/someone/r/places/fix--three");
    events.extend(launch_and_end(&other));
    let (joined, _) = join(&[state.clone(), other.clone()], &events);
    assert!(joined.read(&state.place.id).is_none());
    let every: Vec<PlaceId> = joined
        .read_every()
        .into_iter()
        .map(|read| read.state.place.id)
        .collect();
    assert_eq!(every, vec![other.place.id]);
}
