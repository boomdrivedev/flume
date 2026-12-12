//! What an event of flume's store means, beside the [`Event`] that weir's
//! generator writes with its name, its version, its arguments, its check
//! and its reader (each-stores-events-have-one-schema-and-one-generator):
//! the place that it names, and the words of its refusal.

use crate::Event;

impl Event {
    /// The id of the place that the event names. Events of a place, of its
    /// questions, and of a member's move and its answer name a place. It is
    /// none for the end of a run, because that event names its place only
    /// through its run. It is also none for an offer, a lease and a live
    /// control, for a delivery's four events of version 4, which name
    /// their place, if any, through a delivery's key alone
    /// (weir-delivery-alone-spells-a-deliverys-records), and for a host's
    /// decline of version 5, which names a launch and no place.
    pub fn place(&self) -> Option<&str> {
        match self {
            Event::PlaceLaunched(event) => Some(&event.place),
            Event::V3PlaceLaunched(event) => Some(&event.place),
            Event::PlacePriorityChanged(event) => Some(&event.place),
            Event::RoomWaitBegan(event) => Some(&event.place),
            Event::RoomWaitEnded(event) => Some(&event.place),
            Event::PlaceEnded(event) => Some(&event.place),
            Event::StageStarted(event) => Some(&event.place),
            Event::QuestionAsked(event) => Some(&event.place),
            Event::QuestionAnswered(event) => Some(&event.place),
            Event::QuestionHeld(event) => Some(&event.place),
            Event::QuestionHoldEnded(event) => Some(&event.place),
            Event::QuestionMovesChanged(event) => Some(&event.place),
            Event::QuestionWordsChanged(event) => Some(&event.place),
            Event::MoveMade(event) => Some(&event.place),
            Event::MoveAnswered(event) => Some(&event.place),
            Event::StageEnded(_)
            | Event::V2StageEnded(_)
            | Event::LaunchOffered(_)
            | Event::LeaseTaken(_)
            | Event::LiveControlAsked(_)
            | Event::LiveControlAnswered(_)
            | Event::Delivery(_)
            | Event::Handover(_)
            | Event::Confirmation(_)
            | Event::Known(_)
            | Event::LaunchDeclined(_) => None,
        }
    }

    /// Holds the event to its version's file through the generated check.
    /// The refusal is in weir's words, which name the event and each place
    /// and keyword that fails, followed by the event's place where it names
    /// one, and holds no value of the event's
    /// (each-stores-schema-is-closed-json-schema-one-folder-per-version).
    /// The drive store's profile and the fake drive store refuse a commit in
    /// these words, so the two refuse alike.
    pub fn fits(&self) -> Result<(), String> {
        self.check().map_err(|refused| match self.place() {
            Some(place) => format!("{refused}, in an event of the place {place}"),
            None => refused.to_string(),
        })
    }
}
