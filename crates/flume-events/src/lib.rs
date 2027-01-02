//! flume's store's events, in the Rust that weir's generator writes from
//! `stores/flume/` of the published schemas that flume pins, each version of
//! which the cloud speaks and flume writes
//! (a-tool-builds-each-schema-only-from-its-pinned-set,
//! each-stores-events-have-one-schema-and-one-generator):
//!
//! - Version 1: every event of a place, of a launch's offer and of a live
//!   control.
//! - Version 2: a run's end that failed.
//! - Version 3: a place's launch with its stream and priority, each change
//!   of its priority, and each wait for room of its stages
//!   (flumes-store-records-each-wait-for-room-and-each-priority).
//! - Version 4: a delivery's four events as weir-delivery spells them
//!   (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it,
//!   weir-delivery-alone-spells-a-deliverys-records).
//! - Version 5: a host's decline of a launch's offer
//!   (a-launch-is-offered-only-to-hosts-that-can-take-it).
//! - Version 6: an account's reading.
//! - Version 7: a launch's offer with its parameters.
//! - Version 8: a run's start, which says whether it runs an agent or a
//!   command.
//! - Version 9: a delivery's four events in weir's one form, a member's
//!   signed claim of a move, an offer that names a saved commit, and a merge
//!   that a caller asks for.
//! - Version 10: every fact of a place, each event naming its place, its
//!   lease, its cause and its time; a launch's offer that names its
//!   elaboration; and a host's decline of one, which says why in one word of
//!   five.
//!
//! flume makes no event of versions 6 and 7, and does nothing of one. Of
//! version 9 it makes and does the three events of a merge that a caller
//! asks for, and no other.
//! [`host`] holds the events of the computer's own store, which never leave
//! it. This crate also says what the events mean.

// The Rust that `cargo run -p flume-events --example schema-generated --
// --write` writes from the pinned copy. events:schema-generated checks it
// byte for byte, so neither rustfmt nor a person edits it.
#[rustfmt::skip]
#[path = "generated/mod.rs"]
mod generated;

pub use generated::{
    check, checker, v1, v10, v2, v3, v4, v5, v6, v7, v8, v9, Event, NAMES, SKIPPABLE, VERSIONS,
};
pub use weir_instance::{Checker, Checkers, Failure, Refused, Version};

/// The events of the computer's own store, in the Rust that weir's generator
/// writes from `stores/flume-host-store/` of the published schemas. They say
/// what is so on this computer alone, such as a path, a pane or a process, and
/// the store that holds them has no way to sync
/// (a-hosts-own-bookkeeping-stays-apart-from-every-drive).
#[rustfmt::skip]
#[path = "generated-host/mod.rs"]
pub mod host;

/// The version of flume's store that holds a delivery's four events,
/// `Delivery`, `Handover`, `Confirmation` and `Known`, as flume makes
/// them. It is among [`VERSIONS`], so flume commits a delivery to each
/// store that flume host opens. flume commits an event of it only to a
/// store that speaks it, and records no delivery in a store that does not
/// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it,
/// flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds).
pub const DELIVERIES: u32 = 4;

/// The version of flume's store that holds a host's decline of a launch's
/// offer, `LaunchDeclined`, as flume makes it; one of version 5 is read
/// beside it. It is among [`VERSIONS`], so flume host commits a decline to
/// each store that it opens. flume commits a decline only to a
/// store that speaks it, and takes the offers of a store that does not all
/// the same
/// (a-host-declines-an-offer-once-for-each-lack-it-names,
/// a-launch-is-offered-only-to-hosts-that-can-take-it).
pub const DECLINES: u32 = 10;

/// The version of flume's store that holds a request to merge a base
/// place's branch, its cancel and its statuses. flume commits an event of
/// it only to a store that speaks it.
pub const MERGES: u32 = 9;

/// Each event that names its maker, `v<N>.<Name>`, with the field that
/// names it, as the cloud names them for flume's store
/// (an-event-that-names-its-maker-is-pushed-by-its-maker).
pub const MAKERS: &[(&str, &str)] = &[
    (name_of::<v1::MoveMade>(), "by"),
    (name_of::<v9::MoveSigned>(), "by"),
    (name_of::<v10::MoveMade>(), "by"),
    (name_of::<v10::MemberMessageSent>(), "by"),
];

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

mod elaborations;
mod event;
mod merges;
mod offers;
mod places;
mod questions;

pub use elaborations::{
    close_requests_of, member_messages_of, CloseFacts, CloseRequestFacts, MemberMessageAnswerFacts,
    MemberMessageFacts, SaidFacts, SignedFacts,
};

pub use merges::{
    merge_cancel_requested_event, merge_requested_event, MergeRequestFacts, MergeRequests,
    MergeStatusFacts, MergeStatusWord,
};

pub use offers::{
    launch_declined_event, lease_taken_event, made_up_work_id, DeclineFacts, NumberFacts,
    OfferFacts, OfferedFacts, Offers, PlannedWorkFacts, SavedFacts, TakeFacts, UnreadFacts,
};

pub use places::{
    question_words_changed, unanswered_of, AmendedClaim, Amendment, AnswerFacts, AskedBackFacts,
    ClosedFacts, ControlActFacts, ControlAnswerFacts, ControlFacts, Controls, EndedFacts,
    HoldFacts, LaunchFacts, LeaseFacts, MoveAnswerFacts, MoveFacts, PlaceFacts, Places,
    QuestionFacts, RoomWaitFacts, RunEndFacts, RunFacts, Runs, StageFacts,
};

pub use questions::{as_seen, Answers, QuestionSet};
