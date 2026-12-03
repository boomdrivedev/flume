//! The store the core reads through, as units over the fakes: a place's
//! document joined with flume's store by its trace, and a document the
//! store does not hold read as no place.

use super::*;
use crate::drive::{ended_of, launched_of};
use crate::telemetry::tests::held;
use flume_fakes::{FakeDriveStore, FakeStore};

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

/// The document of `state` as it is kept, read back with its blanks.
fn document(state: &HeldState) -> HeldState {
    read_document(document_of(state)).expect("the document reads")
}

/// A join over a fake store holding the documents of `states`, at their
/// places, and a fake drive store holding `events`.
fn join(states: &[HeldState], events: &[Event]) -> (Joined, Arc<FakeStore>) {
    let store = Arc::new(FakeStore::default());
    for state in states {
        store.put(&state.place.id, document(state));
    }
    let drive = Arc::new(FakeDriveStore::default());
    drive.seed(events);
    (Joined::new(store.clone(), drive), store)
}

/// The place's launch and its end, as the acts that make them commit them.
fn launch_and_end(state: &HeldState) -> Vec<Event> {
    let mut events = vec![launched_of(state).expect("a place with a trace")];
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
    let mut events = vec![launched_of(&unended).expect("a launch")];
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
fn a_joined_read_gives_no_blank() {
    // A live place and a landed one, each read through the join, are the
    // states written, blank in nothing.
    let mut live = landed(TRACE);
    live.phase = Phase::Live;
    let mut over = landed("4bf92f3577b34da6a3ce929d0e0e4736");
    over.place.id = PlaceId::new("/home/someone/r/places/fix--two");
    let mut events = vec![launched_of(&live).expect("a launch")];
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
