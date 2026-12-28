//! The schema of flume host's socket: the Rust that weir's generator
//! writes from the socket's JSON Schema, each version of the messages on
//! its host's socket, those that flume host sends and those that it reads
//! from the cloud, the socket's check among it, each version's files held
//! in the build (each-stores-schema-is-closed-json-schema-one-folder-per-version,
//! each-stores-events-have-one-schema-and-one-generator). The schema is
//! `sockets/flume-host/` of the published schemas at the commit flume's
//! devenv shell pins, which `FLUME_PUBLISHED_SCHEMAS` names, and the crate
//! holds no schema of its own
//! (a-tool-builds-each-schema-only-from-its-pinned-set).
//!
//! flume host sends `v1.Capacity`, `v2.Repositories`, `v4.Capacity` and
//! `v5.Versions`, under `boomdrive.host.report`, `v5.Versions` only where
//! the cloud named 5 in a `v4.Spoken`
//! (flume-hosts-socket-version-5-carries-the-hosts-set-and-tool-versions),
//! `v9.Kinds` only where it named 9, `v10.Terminals` only where it named
//! 10, `v10.RelayOffered`, `v10.RelayRefused`, `v10.RelayScreen` and
//! `v10.RelayEnded` only of a relay that the cloud asked, and no message of
//! version 6, 7 or 8. The cloud sends `v2.Drives`,
//! `v3.DriveRepositories`, `v4.Spoken`, `v7.DriveFollows`, `v8.Drives`,
//! each drive with its stores, `v10.RelayAsked`, `v10.RelayKeys` and
//! `v10.RelayLeft`, which flume host reads, and `v8.DrivePhases`, which it
//! leaves unread, under `boomdrive.account.write`
//! (a-stores-schema-holds-one-file-for-each-event-with-its-permission).
//!
//! Versions 9 and 10 are not in the pinned copy: the cloud has defined them
//! and not yet published them. Their Rust, `src/unpublished/v9.rs` and
//! `src/unpublished/v10.rs`, is what weir's generator writes from the
//! cloud's own `sockets/flume-host/schema/v9/` and `v10/`, apart from
//! `src/generated/`, which is the pinned copy's alone. This departs from
//! a-tool-builds-each-schema-only-from-its-pinned-set until the pin moves to
//! a copy that holds them. A test of each fails from then on while its file
//! stands.

// The Rust that weir's generator writes from the version folders of the
// pinned copy, which `examples/schema-generated` writes with `--write` and
// checks without it, as `host-socket:schema-generated` runs it, held byte
// for byte, so neither rustfmt nor any hand edits it.
#[rustfmt::skip]
#[path = "generated/mod.rs"]
mod generated;

/// Version 9, as weir's generator writes it from the cloud's schema, which
/// the pinned copy does not hold yet.
#[rustfmt::skip]
#[path = "unpublished/v9.rs"]
pub mod v9;

/// Version 10, the relays of agents' terminals, as weir's generator writes
/// it from the cloud's schema, which the pinned copy does not hold yet.
#[rustfmt::skip]
#[path = "unpublished/v10.rs"]
pub mod v10;

pub use generated::{v1, v2, v3, v4, v5, v6, v7, v8, NAMES, VERSIONS};
pub use weir_instance::{Failure, Refused};

/// Holds `args` to the file of `name`, `v<N>.<Name>`, as weir's one check
/// does: a message of version 9 or 10 to that version's files, and any other
/// by the check that weir's generator writes for the pinned copy.
pub fn check(name: &str, args: &serde_json::Value) -> Result<(), Refused> {
    if name.starts_with("v9.") {
        return weir_instance::check(&[v9::SCHEMA], name, args);
    }
    if name.starts_with("v10.") {
        return weir_instance::check(&[v10::SCHEMA], name, args);
    }
    generated::check(name, args)
}
