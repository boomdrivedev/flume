//! The drive store seam: flume's store for a drive that its host serves,
//! its events and the places they make
//! (each-tool-keeps-its-own-store-for-each-drive). It names no tool, and
//! passes flume's events and the places they make, as flume-events gives
//! them.

pub use flume_events::{
    AnswerFacts, EndFacts, Event, LaunchFacts, LeaseFacts, PlaceFacts, Places, QuestionFacts,
    StageFacts,
};

/// The drive store seam, the host's and no repository's, as the store seam
/// is: one profile on every host, which flume host alone opens
/// (each-seam-is-bound-by-naming-one-profile-and-none-is-guessed).
pub trait DriveStore: Send + Sync {
    /// The store's id: `<store>_<drive>`, `flume_local` for a host that is
    /// not attached.
    fn id(&self) -> &str;

    /// Each place that the store's events make and that is not removed, in
    /// order of its id; or why the store cannot be read.
    fn places(&self) -> Result<Vec<PlaceFacts>, String>;

    /// Commits `events` in order, all or none; or why not.
    fn commit(&self, events: &[Event]) -> Result<(), String>;
}
