//! The drive store seam: flume's store for a drive that its host serves,
//! its events, and each place's state as its events give it
//! (each-tool-keeps-its-own-store-for-each-drive;
//! each-place-is-a-state-machine-built-from-its-events). It names no tool.

use crate::HeldState;

pub use flume_events::{v1, Event};

/// The drive store seam, the host's and no repository's, as the store seam
/// is: one profile on every host, which flume host alone opens
/// (each-seam-is-bound-by-naming-one-profile-and-none-is-guessed).
pub trait DriveStore: Send + Sync {
    /// The store's id: `<store>_<drive>`, `flume_local` for a host that is
    /// not attached.
    fn id(&self) -> &str;

    /// Commits `events` in order, all or none; or why not.
    fn commit(&self, events: &[Event]) -> Result<(), String>;

    /// The state of the place whose id in the store is `place`, as its
    /// events give it, where the store holds it and it is not removed; or
    /// why the store cannot be read. Its materials are named, not read.
    fn place(&self, place: &str) -> Result<Option<HeldState>, String>;

    /// Each place that the store's events make and that is not removed,
    /// in order of its id; or why the store cannot be read.
    fn places(&self) -> Result<Vec<HeldState>, String>;

    /// The id of the place live at the location whose digest is
    /// `location`, where one is; or why the store cannot be read.
    fn at(&self, location: &str) -> Result<Option<String>, String>;

    /// Each event of the place `place`, in the order committed, a removed
    /// place's too; or why the store cannot be read.
    fn events(&self, place: &str) -> Result<Vec<Event>, String>;

    /// The id of the place whose events hold the request `request`, a
    /// removed place's too, where one does; or why the store cannot be
    /// read.
    fn asked(&self, request: &str) -> Result<Option<String>, String>;
}
