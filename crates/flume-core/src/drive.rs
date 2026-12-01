//! flume's store for each drive its host serves
//! (each-tool-keeps-its-own-store-for-each-drive): a place's id in the
//! store, the drive a place goes to, and the store's id. A place's state
//! is its events there (each-place-is-a-state-machine-built-from-its-
//! events).

use flume_seams::*;

/// The drive of a host that is not attached: its own, `local`
/// (a-host-that-is-not-attached-serves-one-drive-named-local).
pub const LOCAL_DRIVE: &str = "local";

/// The name of flume's store, which a drive's store's id begins with
/// (a-store-of-a-drive-is-named-by-its-store-and-its-drive).
pub const STORE: &str = "flume";

/// The drive a place's repository goes to. A host that is not attached
/// serves one drive, its own, `local`, so every place goes to it
/// (a-host-that-is-not-attached-serves-one-drive-named-local).
pub fn drive_of(_place: &PlaceRecord) -> &'static str {
    LOCAL_DRIVE
}

/// The id of flume's store of `drive`: `flume_<drive>`.
pub fn store_id_of(drive: &str) -> String {
    format!("{STORE}_{drive}")
}

/// A place's id in flume's store: the 32 hexadecimal digits of its trace,
/// which its launch's request names
/// (a-place-is-named-in-flumes-store-by-its-trace).
pub fn store_id(trace: Option<&TraceHeld>) -> Option<String> {
    trace.map(|trace| trace.trace.clone())
}

#[cfg(test)]
#[path = "tests/drive.rs"]
mod tests;
