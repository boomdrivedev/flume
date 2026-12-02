//! flume's store's schema and its events: the JSON Schema of each version
//! under `schema/`, in weir's form, the Rust that weir's generator writes
//! from it, and its events: a place's requests, its side effects begun and
//! their outcomes, and what flume read of the world
//! (each-stores-schema-is-closed-json-schema-one-folder-per-version;
//! each-stores-events-have-one-schema-and-one-generator).

// The Rust that `weir schema gen crates/flume-events/schema --rust
// crates/flume-events/src/generated` writes, held byte for byte by
// tests/generated.rs, so neither rustfmt nor any hand edits it.
#[rustfmt::skip]
#[path = "generated/mod.rs"]
mod generated;

pub use generated::v1;

mod event;
pub mod schema;

pub use event::Event;
