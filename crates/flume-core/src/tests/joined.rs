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
    let read = joined
        .read(&state.place.id)
        .expect("the place reads")
        .state
        .into_owned();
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
        .map(|read| read.state.place.id.clone())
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
    assert_eq!(joined.every_place().held, [state.into()]);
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
        joined
            .read(&live.place.id)
            .map(|read| read.state.into_owned()),
        Some(live.clone())
    );
    assert_eq!(
        joined
            .read(&over.place.id)
            .map(|read| read.state.into_owned()),
        Some(over.clone())
    );
    let every: Vec<HeldState> = joined
        .read_every()
        .into_iter()
        .map(|read| read.state.into_owned())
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
    let read = joined
        .read(&put.place.id)
        .expect("the place reads")
        .state
        .into_owned();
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
            .map(|read| read.state.into_owned())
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
    let read = joined
        .read(&put.place.id)
        .expect("the place reads")
        .state
        .into_owned();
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
        .map(|read| read.state.place.id.clone())
        .collect();
    assert_eq!(every, vec![other.place.id]);
}

/// The `n`th place of the drive `drive` in `phase`, under a trace of its
/// own.
fn numbered(n: usize, drive: &str, phase: Phase) -> HeldState {
    let mut state = landed(&format!("{n:032x}"));
    state.place.id = PlaceId::new(format!("/home/someone/r/places/fix--{n}"));
    state.place.drive = drive.to_string();
    state.phase = phase;
    state
}

/// The places the fake store `drive` was asked for by their ids, a list for
/// each reading, once it is shown that no reading asked for every place.
fn asked_of(drive: &FakeDriveStore) -> Vec<Vec<String>> {
    assert_eq!(drive.log.count("places"), 0, "{:?}", drive.log.calls());
    drive
        .log
        .of("places_of")
        .iter()
        .map(|call| call.split(' ').skip(1).map(str::to_string).collect())
        .collect()
}

#[test]
fn a_reading_of_every_place_asks_for_the_documents_places_alone() {
    // The store holds 50 places that ended, whose documents went with
    // their tidies, and 5 that stand.
    let store = Arc::new(FakeStore::default());
    let drive = Arc::new(FakeDriveStore::default());
    for n in 0..50 {
        let over = Over::Landed {
            commit: Revision::new("3213e81e"),
        };
        drive.seed(&launch_and_end(&numbered(
            n,
            LOCAL_DRIVE,
            Phase::Over { over, kept: None },
        )));
    }
    let standing: Vec<HeldState> = (50..55)
        .map(|n| numbered(n, LOCAL_DRIVE, Phase::Live))
        .collect();
    for state in &standing {
        store.put(&state.place.id, state.clone());
        drive.seed(&[launched_of(state, false).expect("a launch")]);
    }
    let joined = Joined::new(store, Arc::new(FakeDriveStores::with_local(drive.clone())));
    let traces: Vec<String> = (50..55).map(|n| format!("{n:032x}")).collect();
    let standing: Vec<SharedState> = standing.into_iter().map(SharedState::from).collect();
    assert_eq!(joined.every_place().held, standing);
    assert_eq!(asked_of(&drive), std::slice::from_ref(&traces));
    drive.log.clear();
    assert_eq!(joined.read_every().len(), 5);
    assert_eq!(asked_of(&drive), [traces]);
}

#[test]
fn a_reading_by_ids_gives_what_a_reading_of_whole_stores_gives() {
    // Places of each phase in two drives, one more in a drive whose store
    // cannot be read, one whose store holds no launch of it, and one whose
    // document names no trace.
    let landed_at = || Over::Landed {
        commit: Revision::new("3213e81e"),
    };
    let phases = [
        Phase::Making {
            by: "flume launch".into(),
        },
        Phase::Live,
        Phase::Over {
            over: landed_at(),
            kept: None,
        },
        Phase::Gone {
            over: landed_at(),
            at: Some(1_764_500_001),
        },
        Phase::Tidied {
            over: landed_at(),
            at: 1_764_500_001,
            pending_for: vec!["ops".into()],
        },
    ];
    let store = Arc::new(FakeStore::default());
    let drives = Arc::new(FakeDriveStores::default());
    let mut whole = vec![];
    for (n, phase) in phases.iter().enumerate() {
        for (at, drive) in [(n, LOCAL_DRIVE), (n + 10, "drv-a")] {
            whole.push(numbered(at, drive, phase.clone()));
        }
    }
    let unread = numbered(20, "drv-b", Phase::Live);
    for state in whole.iter().chain([&unread]) {
        let drive = drives.open(crate::drive::drive_of(&state.place));
        let over = !matches!(state.phase, Phase::Making { .. } | Phase::Live);
        drive.seed(&if over {
            launch_and_end(state)
        } else {
            vec![launched_of(state, false).expect("a launch")]
        });
    }
    // Each store holds a place that ended and has no document.
    for (n, drive) in [(30, LOCAL_DRIVE), (31, "drv-a")] {
        let gone = numbered(n, drive, phases[2].clone());
        drives.open(drive).seed(&launch_and_end(&gone));
    }
    let lacking = numbered(21, "drv-a", Phase::Live);
    let mut traceless = numbered(22, LOCAL_DRIVE, Phase::Live);
    traceless.trace = None;
    for state in whole.iter().chain([&unread, &lacking, &traceless]) {
        store.put(&state.place.id, state.clone());
    }
    drives.open("drv-b").unreadable(Some("shut"));

    let joined = Joined::new(store, drives.clone());
    let stores: BTreeMap<String, Vec<PlaceFacts>> = [LOCAL_DRIVE, "drv-a"]
        .into_iter()
        .map(|drive| {
            let places = drives.open(drive).places().expect("its places");
            (drive.to_string(), places)
        })
        .collect();
    let by_ids = joined.read_every();
    let by_stores = joined.read_every_in(&stores);
    let seen = |reads: &[Read]| -> Vec<(u64, SharedState)> {
        reads
            .iter()
            .map(|read| (read.version, read.state.clone()))
            .collect()
    };
    assert_eq!(seen(&by_ids), seen(&by_stores));
    assert_eq!(by_ids.len(), whole.len());
    for state in &whole {
        assert!(
            by_ids.iter().any(|read| *read.state == *state),
            "{:?}",
            state.place.id
        );
    }
    assert_eq!(
        joined.every_place().drives,
        BTreeSet::from([LOCAL_DRIVE, "drv-a", "drv-b"].map(String::from))
    );
}

/// Whether `one` and `two` are one state shared, joined once.
fn one_join(one: &SharedState, two: &SharedState) -> bool {
    Arc::ptr_eq(&one.0, &two.0)
}

#[test]
fn a_place_that_stands_as_it_did_is_joined_once_for_every_core() {
    // Two joins that keep their states in one memory, as two cores of flume
    // host do, over a store that gives each document again, shared.
    let mut live = landed(TRACE);
    live.phase = Phase::Live;
    let (one, store) = join(
        std::slice::from_ref(&live),
        &[launched_of(&live, false).expect("a launch")],
    );
    let kept = Arc::new(HeldStates::default());
    let one = one.with_states(kept.clone());
    let two = Joined::new(store.clone(), one.drives.clone()).with_states(kept);
    let first = one.read(&live.place.id).expect("the place reads").state;
    let again = two.read(&live.place.id).expect("the place reads").state;
    let every = two.read_every().remove(0).state;
    assert!(one_join(&first, &again) && one_join(&first, &every));

    // A write moves the document, so the next read joins it again.
    live.current = Some(0);
    store.put(&live.place.id, live.clone());
    let moved = one.read(&live.place.id).expect("the place reads").state;
    assert_eq!(moved.into_owned(), live);

    // A place removed is let go of at the next reading of every place.
    let version = store.versioned(&live.place.id).map(|read| read.version);
    store.write(&live.place.id, version, None);
    assert!(two.read(&live.place.id).is_none());
    assert!(two.read_every().is_empty());
    assert!(two.kept.lock().is_empty());
}

#[test]
fn a_run_and_its_end_in_the_store_are_in_the_next_read_of_an_unchanged_document() {
    // The document names one end of the code stage's first run. The store
    // holds a second run after the first read, and the read after it gives
    // two starts, the document as it stood.
    let mut state = two_runs(1_764_494_400);
    state.ends.truncate(1);
    let mut one_run = state.clone();
    one_run.stages[0].starts = 1;
    let store = Arc::new(FakeStore::default());
    store.put(&state.place.id, state.clone());
    let drive = Arc::new(FakeDriveStore::default());
    drive.seed(&[launched_of(&state, false).expect("a launch")]);
    let joined = Joined::new(
        store.clone(),
        Arc::new(FakeDriveStores::with_local(drive.clone())),
    );
    let document = store.read(&state.place.id).expect("the document").document;

    // The end the document names is not in the store yet, so the join gives
    // no state, and that is not kept.
    assert!(joined.read(&state.place.id).is_none());
    let runs = crate::tests::runs_of(&one_run);
    drive.seed(&runs);
    let read = joined.read(&state.place.id).expect("the place reads").state;
    assert_eq!(read.stages[0].starts, 1);
    assert_eq!(read.ends[0].read_at, 1_764_494_400);

    let mut second = crate::tests::runs_of(&state);
    second.retain(|event| !runs.contains(event));
    assert_eq!(second.len(), 1, "the second run's start alone");
    drive.seed(&second);
    let read = joined.read(&state.place.id).expect("the place reads").state;
    assert_eq!(read.stages[0].starts, 2);
    let same = store.read(&state.place.id).expect("the document").document;
    assert!(document.is_shared_with(&same));
}

#[test]
fn a_places_end_in_the_store_is_in_the_next_read_of_an_unchanged_document() {
    let state = landed(TRACE);
    let store = Arc::new(FakeStore::default());
    store.put(&state.place.id, state.clone());
    let drive = Arc::new(FakeDriveStore::default());
    let events = launch_and_end(&state);
    drive.seed(&events[..1]);
    let joined = Joined::new(store, Arc::new(FakeDriveStores::with_local(drive.clone())));
    assert!(joined.read(&state.place.id).is_none());
    assert!(joined.read_every().is_empty());
    drive.seed(&events[1..]);
    let read = joined.read(&state.place.id).expect("the place reads").state;
    assert_eq!(read.into_owned(), state);
}

#[test]
fn a_change_to_a_state_read_leaves_the_kept_one_as_it_was() {
    let state = landed(TRACE);
    let (joined, _) = join(std::slice::from_ref(&state), &launch_and_end(&state));
    let mut changed = joined.read(&state.place.id).expect("the place reads").state;
    changed.phase = Phase::Live;
    changed.stages.clear();
    let read = joined.read(&state.place.id).expect("the place reads").state;
    assert_eq!(read.into_owned(), state);
    assert_eq!(changed.phase, Phase::Live);
}
