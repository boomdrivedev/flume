//! The drive store seam: flume's store for a drive that its host serves,
//! its events and the places they make
//! (each-tool-keeps-its-own-store-for-each-drive). It names no tool, and
//! passes flume's events and the places they make, as flume-events gives
//! them.

use std::sync::Arc;

pub use flume_events::{
    unanswered_of, AnswerFacts, EndedFacts, Event, HoldFacts, LaunchFacts, LeaseFacts,
    MoveAnswerFacts, MoveFacts, PlaceFacts, Places, QuestionFacts, RunEndFacts, RunFacts,
    StageFacts,
};

/// The drive store seam, the host's and no repository's, as the store seam
/// is: one profile on every host, which flume host alone opens
/// (each-seam-is-bound-by-naming-one-profile-and-none-is-guessed).
pub trait DriveStore: Send + Sync {
    /// The store's id: `<store>_<drive>`, `flume_local` for a host that is
    /// not attached.
    fn id(&self) -> &str;

    /// Each place that the store's events make, in order of its id; or
    /// why the store cannot be read. The store keeps a place once it is
    /// launched.
    fn places(&self) -> Result<Vec<PlaceFacts>, String>;

    /// The place of the id `id`, as `places` gives it, or none where the
    /// store does not hold it; or why the store cannot be read.
    fn place(&self, id: &str) -> Result<Option<PlaceFacts>, String>;

    /// Each move that the store holds with no answer, in order of its id;
    /// or why the store cannot be read
    /// (a-members-move-on-a-places-question-is-an-event-in-flumes-store).
    fn unanswered(&self) -> Result<Vec<MoveFacts>, String>;

    /// Commits of `events`, in order, what the guard of a repeated commit
    /// takes ([`Places::admit`]), all or none, and answers how many events
    /// the store took; or why not, naming the place whose launch, end or
    /// run, or the run whose end, the store refuses
    /// (every-act-of-flume-is-safe-to-repeat).
    fn commit(&self, events: &[Event]) -> Result<u64, String>;
}

/// The stores of the drives the host serves, beside the drive store seam:
/// the store of each drive by its id, which the core reads and commits a
/// place through by the place's drive
/// (each-tool-keeps-its-own-store-for-each-drive,
/// a-places-drive-is-the-one-its-launch-names). It names no tool.
pub trait DriveStores: Send + Sync {
    /// The store of the drive `drive`, `flume_<drive>`; where none is
    /// open for it, a store that refuses each read and commit, naming the
    /// drive and why.
    fn store(&self, drive: &str) -> Arc<dyn DriveStore>;

    /// Each drive whose store is open, in order of its id; or why they
    /// cannot be read.
    fn drives(&self) -> Result<Vec<String>, String>;
}
