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
//! `v10.RelayEnded` only of a relay that the cloud asked, `v10.Amendments`
//! only where it named 10, `v10.AmendmentAnswered` only of an amendment that
//! the cloud sent, and no message of version 6, 7 or 8. The cloud sends `v2.Drives`,
//! `v3.DriveRepositories`, `v4.Spoken`, `v7.DriveFollows`, `v8.Drives`,
//! each drive with its stores, `v10.RelayAsked`, `v10.RelayKeys`,
//! `v10.RelayLeft` and `v10.Amendment`, which flume host reads, and `v8.DrivePhases`, which it
//! leaves unread, under `boomdrive.account.write`
//! (a-stores-schema-holds-one-file-for-each-event-with-its-permission).

// The Rust that weir's generator writes from the version folders of the
// pinned copy, which `examples/schema-generated` writes with `--write` and
// checks without it, as `host-socket:schema-generated` runs it, held byte
// for byte, so neither rustfmt nor any hand edits it.
#[rustfmt::skip]
#[path = "generated/mod.rs"]
mod generated;

pub use generated::{check, v1, v10, v2, v3, v4, v5, v6, v7, v8, v9, NAMES, VERSIONS};
pub use weir_instance::{Failure, Refused};
