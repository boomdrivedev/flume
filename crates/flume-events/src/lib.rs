//! The schema of flume's store and the store's events. The JSON Schema of
//! each version is under `schema/`, in weir's form
//! (each-stores-schema-is-closed-json-schema-one-folder-per-version):
//! version 1, every event of a place; version 2, a run's end that failed;
//! version 3, a place's stream and priority and each wait for room of its
//! stages (flumes-store-records-each-wait-for-room-and-each-priority); and
//! version 4, a delivery's four events as weir-delivery spells them
//! (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it,
//! weir-delivery-alone-spells-a-deliverys-records); and version 5, a host's
//! decline of a launch's offer
//! (a-launch-is-offered-only-to-hosts-that-can-take-it).
//! weir's generator writes Rust from it
//! (each-stores-events-have-one-schema-and-one-generator). The cloud speaks
//! each version whose folder is in its schema of flume's store
//! (each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published), and
//! this crate lists, in [`SPOKEN`], each version that flume writes: versions
//! 1, 2, 4 and 5, and not version 3. This crate also says what the events
//! mean.

// The Rust that `weir schema gen crates/flume-events/schema --rust
// crates/flume-events/src/generated` writes. events:schema-generated checks
// it byte for byte, so neither rustfmt nor a person edits it.
#[rustfmt::skip]
#[path = "generated/mod.rs"]
mod generated;

pub use generated::{check, v1, v2, v3, v4, v5, Event, NAMES, VERSIONS};
pub use weir_instance::{Failure, Refused};

/// The versions of flume's store that flume writes, each one of
/// [`VERSIONS`] and each one that the cloud speaks. The cloud speaks each
/// version whose folder is in its schema of flume's store, so a version
/// that the tree holds is listed here only in flume's commit that follows
/// the cloud's, and flume commits no event that the cloud would refuse
/// (each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published,
/// flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds).
/// flume writes versions 1, 2, 4 and 5, so every store that flume host
/// opens takes a delivery and a host's decline. The cloud speaks version 3
/// too, but flume does not write it, so every such store refuses a place's
/// stream, priority and wait for room
/// (flume-commits-version-three-of-its-store-only-where-the-store-speaks-it).
pub const SPOKEN: &[u32] = &[1, 2, 4, 5];

/// The version of flume's store that holds a delivery's four events,
/// `Delivery`, `Handover`, `Confirmation` and `Known`. It is among
/// [`SPOKEN`], so flume commits a delivery to each store that flume host
/// opens. flume still commits an event of it only to a store that speaks
/// it, and records no delivery in a store that does not
/// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it,
/// flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds).
pub const DELIVERIES: u32 = 4;

/// The version of flume's store that holds a host's decline of a launch's
/// offer, `LaunchDeclined`. The cloud speaks it, since its folder is in the
/// cloud's schema of flume's store, and it is among [`SPOKEN`], so flume
/// host commits a decline to each store that it opens. flume still commits
/// a decline only to a store that speaks it, and takes and launches the
/// offers of a store that does not all the same
/// (each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published,
/// a-host-declines-an-offer-once-for-each-lack-it-names,
/// a-launch-is-offered-only-to-hosts-that-can-take-it).
pub const DECLINES: u32 = 5;

/// Each event that names its maker, `v<N>.<Name>`, with the field that
/// names it, as the cloud names them for flume's store
/// (an-event-that-names-its-maker-is-pushed-by-its-maker).
pub const MAKERS: &[(&str, &str)] = &[(name_of::<v1::MoveMade>(), "by")];

/// The name `v<N>.<Name>` of the event of type `T`, as weir's generator
/// writes it on the type. A reader names an event by its type, so a type
/// that the definition no longer holds fails the reader's build
/// (a-reader-names-each-event-by-its-stores-generated-definition).
#[must_use]
pub const fn name_of<T: livestore_schema::Event>() -> &'static str {
    T::NAME
}

/// What a selection of names leaves unclassed against [`NAMES`]: each
/// name of `read` or `passed_over` that the definition lacks, then each
/// name of the definition that names an event of `read` in another version
/// and that neither list holds. A selection held to the definition answers
/// nothing, and a new version of an event that it reads is answered until
/// the selection reads it or passes it over
/// (a-reader-names-each-event-by-its-stores-generated-definition).
#[must_use]
pub fn unclassed<'a>(read: &[&'a str], passed_over: &[&'a str]) -> Vec<&'a str> {
    let held = |name: &str| read.contains(&name) || passed_over.contains(&name);
    let mut answered: Vec<&'a str> = vec![];
    for name in read.iter().chain(passed_over) {
        if !NAMES.contains(name) && !answered.contains(name) {
            answered.push(name);
        }
    }
    let events: Vec<&str> = read.iter().filter_map(|name| event_of(name)).collect();
    for name in NAMES {
        if event_of(name).is_some_and(|event| events.contains(&event)) && !held(name) {
            answered.push(name);
        }
    }
    answered
}

/// The `<Name>` of a name `v<N>.<Name>`, which each version of one event
/// shares.
fn event_of(name: &str) -> Option<&str> {
    name.split_once('.').map(|(_, event)| event)
}

mod event;
mod offers;
mod places;

pub use offers::{
    launch_declined_event, lease_taken_event, DeclineFacts, NumberFacts, OfferFacts, OfferedFacts,
    Offers, TakeFacts,
};

pub use places::{
    unanswered_of, AnswerFacts, ControlActFacts, ControlAnswerFacts, ControlFacts, Controls,
    EndedFacts, HoldFacts, LaunchFacts, LeaseFacts, MoveAnswerFacts, MoveFacts, PlaceFacts, Places,
    QuestionFacts, RoomWaitFacts, RunEndFacts, RunFacts, StageFacts,
};
