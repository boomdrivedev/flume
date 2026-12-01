//! The core's naming of flume's store, as units: a place's id and its
//! store's.

use super::*;
use crate::telemetry::tests::held;

#[test]
fn a_place_is_named_by_its_trace_alone() {
    // A place that names no trace has no id in the store; one naming its
    // trace is named by it.
    let mut place = held();
    assert_eq!(store_id(place.trace.as_ref()), None);
    let trace = "0af7651916cd43dd8448eb211c80319c";
    place.trace = Some(TraceHeld {
        trace: trace.into(),
        span: "b7ad6b7169203331".into(),
        from: 1_764_494_100,
        ended: None,
    });
    assert_eq!(store_id(place.trace.as_ref()), Some(trace.into()));
    assert_eq!(place.store_id(), Some(trace));

    // Every place goes to the host's own drive, whose store is flume_local.
    assert_eq!(store_id_of(drive_of(&place.place)), "flume_local");
}
