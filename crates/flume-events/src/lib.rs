//! The schema of flume's store and the store's events. The JSON Schema of
//! each version is under `schema/`, in weir's form
//! (each-stores-schema-is-closed-json-schema-one-folder-per-version).
//! weir's generator writes Rust from it
//! (each-stores-events-have-one-schema-and-one-generator). This crate also
//! says what the events mean.

// The Rust that `weir schema gen crates/flume-events/schema --rust
// crates/flume-events/src/generated` writes. events:schema-generated checks
// it byte for byte, so neither rustfmt nor a person edits it.
#[rustfmt::skip]
#[path = "generated/mod.rs"]
mod generated;

pub use generated::{v1, v2};

mod event;
mod places;
pub mod schema;

pub use event::Event;
pub use places::{
    unanswered_of, AnswerFacts, EndedFacts, HoldFacts, LaunchFacts, LeaseFacts, MoveAnswerFacts,
    MoveFacts, PlaceFacts, Places, QuestionFacts, RunEndFacts, RunFacts, StageFacts,
};
