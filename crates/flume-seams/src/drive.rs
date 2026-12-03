//! The drive store seam: flume's store for a drive that its host serves,
//! its events and the places they make
//! (each-tool-keeps-its-own-store-for-each-drive). It names no tool, and
//! passes flume's events and the places they make, as flume-events gives
//! them.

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
