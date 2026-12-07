//! The schema of flume host's socket: the JSON Schema of each version of
//! the messages on its host's socket, those that flume host sends and
//! those that it reads from the cloud, under `schema/`, in weir's form, and
//! the Rust that weir's generator writes from it, the socket's check among
//! it, each version's files held in the build
//! (each-stores-schema-is-closed-json-schema-one-folder-per-version,
//! each-stores-events-have-one-schema-and-one-generator).

// The Rust that `weir schema gen crates/flume-host-socket/schema --rust
// crates/flume-host-socket/src/generated` writes, held byte for byte by
// tests/generated.rs, so neither rustfmt nor any hand edits it.
#[rustfmt::skip]
#[path = "generated/mod.rs"]
mod generated;

pub use generated::{check, v1, v2, v3, NAMES, VERSIONS};
pub use weir_instance::{Failure, Refused};
