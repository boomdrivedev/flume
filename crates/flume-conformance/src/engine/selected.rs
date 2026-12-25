//! The name of each event of flume's store that a scenario selects by
//! name, by filtering, finding, counting or comparing an event's name, each
//! from its generated type. Every scenario selects through these, and one
//! test holds them to the definition
//! (a-reader-names-each-event-by-its-stores-generated-definition).

use flume_seams::{name_of, v1, v2, v3, v4, v8};

/// A run's start, with what it runs.
pub const V8_STAGE_STARTED: &str = name_of::<v8::StageStarted>();

/// A run's end, version 1's.
pub const V1_STAGE_ENDED: &str = name_of::<v1::StageEnded>();

/// A run's end that failed, version 2's.
pub const V2_STAGE_ENDED: &str = name_of::<v2::StageEnded>();

/// A place's launch, with its stream and priority.
pub const V3_PLACE_LAUNCHED: &str = name_of::<v3::PlaceLaunched>();

/// A place's end.
pub const V1_PLACE_ENDED: &str = name_of::<v1::PlaceEnded>();

/// A launch's offer.
pub const V1_LAUNCH_OFFERED: &str = name_of::<v1::LaunchOffered>();

/// A change of a place's priority.
pub const V3_PLACE_PRIORITY_CHANGED: &str = name_of::<v3::PlacePriorityChanged>();

/// The start of a stage's wait for room.
pub const V3_ROOM_WAIT_BEGAN: &str = name_of::<v3::RoomWaitBegan>();

/// The end of a stage's wait for room.
pub const V3_ROOM_WAIT_ENDED: &str = name_of::<v3::RoomWaitEnded>();

/// A delivery.
pub const V4_DELIVERY: &str = name_of::<v4::Delivery>();

/// A delivery's hand-over.
pub const V4_HANDOVER: &str = name_of::<v4::Handover>();

/// A run's end of either version.
pub const STAGE_ENDS: [&str; 2] = [V1_STAGE_ENDED, V2_STAGE_ENDED];

/// The start and the end of a wait for room.
pub const ROOM_WAITS: [&str; 2] = [V3_ROOM_WAIT_BEGAN, V3_ROOM_WAIT_ENDED];

/// Each name that a scenario selects. It holds both versions of a run's
/// end.
pub const SELECTED: &[&str] = &[
    V8_STAGE_STARTED,
    V1_STAGE_ENDED,
    V2_STAGE_ENDED,
    V3_PLACE_LAUNCHED,
    V1_PLACE_ENDED,
    V1_LAUNCH_OFFERED,
    V3_PLACE_PRIORITY_CHANGED,
    V3_ROOM_WAIT_BEGAN,
    V3_ROOM_WAIT_ENDED,
    V4_DELIVERY,
    V4_HANDOVER,
];

#[cfg(test)]
mod tests {
    use super::*;
    use flume_seams::{unclassed, v7, v9};

    /// The names that the scenarios pass over: flume host commits none of
    /// them over the fakes. It makes a start of version 8 alone and a
    /// launch of version 3 alone, planning's offers of the scenarios are of
    /// version 1, and flume makes a delivery's events of version 4.
    const PASSED_OVER: &[&str] = &[
        name_of::<v1::StageStarted>(),
        name_of::<v1::PlaceLaunched>(),
        name_of::<v7::LaunchOffered>(),
        name_of::<v9::Delivery>(),
        name_of::<v9::Handover>(),
    ];

    /// clause-coverage's "The suite's selections held to the definition":
    /// the names that the scenarios select, and the check of them as read,
    /// with those passed over, answers nothing
    /// (a-reader-names-each-event-by-its-stores-generated-definition).
    #[test]
    fn the_suites_selections_are_held_to_the_definition() {
        assert_eq!(
            SELECTED,
            [
                "v8.StageStarted",
                "v1.StageEnded",
                "v2.StageEnded",
                "v3.PlaceLaunched",
                "v1.PlaceEnded",
                "v1.LaunchOffered",
                "v3.PlacePriorityChanged",
                "v3.RoomWaitBegan",
                "v3.RoomWaitEnded",
                "v4.Delivery",
                "v4.Handover",
            ]
        );
        assert_eq!(unclassed(SELECTED, PASSED_OVER), Vec::<&str>::new());
    }
}
