//! The name of each event of flume's store that a scenario selects by
//! name, by filtering, finding, counting or comparing an event's name, each
//! from its generated type. Every scenario selects through these, and one
//! test holds them to the definition
//! (a-reader-names-each-event-by-its-stores-generated-definition).

use flume_seams::{name_of, v1, v10, v4};

/// A run's start.
pub const STAGE_STARTED: &str = name_of::<v10::StageStarted>();

/// A run's end.
pub const STAGE_ENDED: &str = name_of::<v10::StageEnded>();

/// A place's launch.
pub const PLACE_LAUNCHED: &str = name_of::<v10::PlaceLaunched>();

/// A place's end.
pub const PLACE_ENDED: &str = name_of::<v10::PlaceEnded>();

/// A launch's offer.
pub const LAUNCH_OFFERED: &str = name_of::<v1::LaunchOffered>();

/// A change of a place's priority.
pub const PLACE_PRIORITY_CHANGED: &str = name_of::<v10::PlacePriorityChanged>();

/// The start of a stage's wait for room.
pub const ROOM_WAIT_BEGAN: &str = name_of::<v10::StageStartDelayed>();

/// The end of a stage's wait for room.
pub const ROOM_WAIT_ENDED: &str = name_of::<v10::StageStartDelayEnded>();

/// A question of a place.
pub const QUESTION_ASKED: &str = name_of::<v10::QuestionAsked>();

/// The answer of a place's question.
pub const QUESTION_ANSWERED: &str = name_of::<v10::QuestionAnswered>();

/// An amendment kept with a place.
pub const AMENDMENT_KEPT: &str = name_of::<v10::AmendmentKept>();

/// A run whose agent has an amendment.
pub const AMENDMENT_RECEIVED: &str = name_of::<v10::AmendmentReceived>();

/// A delivery.
pub const DELIVERY: &str = name_of::<v4::Delivery>();

/// A delivery's hand-over.
pub const HANDOVER: &str = name_of::<v4::Handover>();

/// The start and the end of a wait for room.
pub const ROOM_WAITS: [&str; 2] = [ROOM_WAIT_BEGAN, ROOM_WAIT_ENDED];

/// Each name that a scenario selects.
pub const SELECTED: &[&str] = &[
    STAGE_STARTED,
    STAGE_ENDED,
    PLACE_LAUNCHED,
    PLACE_ENDED,
    LAUNCH_OFFERED,
    PLACE_PRIORITY_CHANGED,
    ROOM_WAIT_BEGAN,
    ROOM_WAIT_ENDED,
    QUESTION_ASKED,
    QUESTION_ANSWERED,
    AMENDMENT_KEPT,
    AMENDMENT_RECEIVED,
    DELIVERY,
    HANDOVER,
];

#[cfg(test)]
mod tests {
    use super::*;
    use flume_seams::{unclassed, v2, v3, v7, v8, v9};

    /// The names that the scenarios pass over. A place that an engine
    /// launches is in events of version 10 alone. An offer that flume
    /// refuses before its launch is in `v3.PlaceLaunched` and
    /// `v10.PlaceEnded`, which its own scenarios name. The offers that the
    /// scenarios select by name are of version 1, and flume makes a delivery's events
    /// of version 4.
    const PASSED_OVER: &[&str] = &[
        name_of::<v1::StageStarted>(),
        name_of::<v8::StageStarted>(),
        name_of::<v1::StageEnded>(),
        name_of::<v2::StageEnded>(),
        name_of::<v1::PlaceLaunched>(),
        name_of::<v3::PlaceLaunched>(),
        name_of::<v9::PlaceLaunched>(),
        name_of::<v1::PlaceEnded>(),
        name_of::<v9::PlaceEnded>(),
        name_of::<v7::LaunchOffered>(),
        name_of::<v9::LaunchOffered>(),
        name_of::<v10::LaunchOffered>(),
        name_of::<v3::PlacePriorityChanged>(),
        name_of::<v3::RoomWaitBegan>(),
        name_of::<v3::RoomWaitEnded>(),
        name_of::<v1::QuestionAsked>(),
        name_of::<v1::QuestionAnswered>(),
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
                "v10.StageStarted",
                "v10.StageEnded",
                "v10.PlaceLaunched",
                "v10.PlaceEnded",
                "v1.LaunchOffered",
                "v10.PlacePriorityChanged",
                "v10.StageStartDelayed",
                "v10.StageStartDelayEnded",
                "v10.QuestionAsked",
                "v10.QuestionAnswered",
                "v10.AmendmentKept",
                "v10.AmendmentReceived",
                "v4.Delivery",
                "v4.Handover",
            ]
        );
        assert_eq!(unclassed(SELECTED, PASSED_OVER), Vec::<&str>::new());
    }
}
