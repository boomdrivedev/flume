//! The drive store seam. flume keeps one store for each drive that its
//! host serves (each-tool-keeps-its-own-store-for-each-drive). The seam
//! passes flume's events, and the places that the events make, as
//! flume-events gives them. It names no tool.

use std::sync::Arc;

pub use flume_events::{
    unanswered_of, AnswerFacts, EndedFacts, Event, HoldFacts, LaunchFacts, LeaseFacts,
    MoveAnswerFacts, MoveFacts, PlaceFacts, Places, QuestionFacts, RunEndFacts, RunFacts,
    StageFacts,
};

/// The drive store seam. Like the store seam, it belongs to the host and to
/// no repository. Every host binds one profile, and only flume host opens it
/// (each-seam-is-bound-by-naming-one-profile-and-none-is-guessed).
pub trait DriveStore: Send + Sync {
    /// The store's id, `<store>_<drive>`. A host that is not attached has
    /// the id `flume_local`.
    fn id(&self) -> &str;

    /// Each place that the store's events make, in order of id. It answers
    /// why when the store cannot be read. The store keeps a place from its
    /// launch on.
    fn places(&self) -> Result<Vec<PlaceFacts>, String>;

    /// The place whose id is `id`, as `places` gives it. It is none when the
    /// store does not hold the place. It answers why when the store cannot
    /// be read.
    fn place(&self, id: &str) -> Result<Option<PlaceFacts>, String>;

    /// Each move that the store holds with no answer, in order of id. It
    /// answers why when the store cannot be read
    /// (a-members-move-on-a-places-question-is-an-event-in-flumes-store).
    fn unanswered(&self) -> Result<Vec<MoveFacts>, String>;

    /// Commits `events` in order, all or none. The guard against a repeated
    /// commit ([`Places::admit`]) chooses which events the store takes. It
    /// answers how many events the store took
    /// (every-act-of-flume-is-safe-to-repeat). When the store refuses, it
    /// answers why. The answer names the place whose launch, end or run the
    /// store refuses, or the run whose end it refuses.
    fn commit(&self, events: &[Event]) -> Result<u64, String>;
}

/// The stores of the drives that the host serves, beside the drive store
/// seam. It gives the store of each drive by the drive's id
/// (each-tool-keeps-its-own-store-for-each-drive). The core reads and
/// commits a place through the store of the place's drive
/// (a-places-drive-is-the-one-its-launch-names). It names no tool.
pub trait DriveStores: Send + Sync {
    /// The store of the drive `drive`, `flume_<drive>`. When no store is
    /// open for the drive, it gives a store that refuses each read and
    /// commit. Each refusal names the drive and why.
    fn store(&self, drive: &str) -> Arc<dyn DriveStore>;

    /// Each drive whose store is open, in order of id. It answers why when
    /// the drives cannot be read.
    fn drives(&self) -> Result<Vec<String>, String>;
}
