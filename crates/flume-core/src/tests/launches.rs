//! `flume launches` over a place as its events make it.

use crate::telemetry::tests::World;
use crate::{Answer, LaunchOrEnd};

#[test]
fn a_places_launch_and_its_end_are_listed() {
    let world = World::new();
    let place = world.launch("one");
    let id = world.engine().store.id_of(&place).expect("its id");
    let read = |after: u64| match world.engine().launches(None, after) {
        Answer::Launches { launches, last, .. } => (launches, last),
        other => panic!("{other:?}"),
    };
    let (launches, last) = read(0);
    assert_eq!(launches.len(), 1, "{launches:?}");
    assert_eq!(launches[0].place, id);
    let LaunchOrEnd::Launch(launch) = &launches[0].facts else {
        panic!("{launches:?}");
    };
    assert_eq!(
        (launch.name.as_str(), launch.base.as_str()),
        ("one", "main")
    );
    let dropped = world.engine().drop_place(&place, true);
    assert!(dropped.refusal().is_none(), "{dropped:?}");
    let (ends, _) = read(last);
    assert_eq!(ends.len(), 1, "{ends:?}");
    assert_eq!(ends[0].place, id);
    let LaunchOrEnd::End(end) = &ends[0].facts else {
        panic!("{ends:?}");
    };
    assert_eq!(end.outcome, "dropped");
}
