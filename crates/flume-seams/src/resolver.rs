//! From a binding's profile names to the seams that answer for them. The
//! core is built over one resolver, which chooses each profile from the
//! binding alone
//! (each-seam-is-bound-by-naming-one-profile-and-none-is-guessed).

use crate::{Agent, Binding, Change, ClaimStore, Kinds, MergeQueue, Place, Terminal, Window};
use std::sync::Arc;

pub trait Resolver: Send + Sync {
    /// The kinds seam, which reads every declaration in the one form.
    fn kinds(&self) -> Arc<dyn Kinds>;

    /// The names of the place profiles it holds, so that a binding naming
    /// another is refused with their names.
    fn place_profiles(&self) -> Vec<String>;

    /// The place profile `binding` names for `repository`, or where it
    /// names none the one that needs nothing beyond git, bound with the
    /// data the binding's merge queue profile declares for the place: its
    /// readiness, its teardown and where the base lives. Neither profile
    /// calls the other
    /// (a-profile-implements-its-seams-interface-and-nothing-of-the-core).
    fn place(&self, repository: &str, binding: &Binding) -> Option<Arc<dyn Place>>;

    /// The change profile a binding names.
    fn change(&self, profile: &str) -> Option<Arc<dyn Change>>;

    /// The merge-queue profile a binding names.
    fn merge_queue(&self, profile: &str) -> Option<Arc<dyn MergeQueue>>;

    /// The claims profile a binding names, none for a name it does not
    /// hold (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
    fn claims(&self, profile: &str) -> Option<Arc<dyn ClaimStore>>;

    /// The agent profile a stage's settings name by its program.
    fn agent(&self, program: &str) -> Option<Arc<dyn Agent>>;

    /// The terminal profile named `profile`, none when it carries none.
    /// The one the host's multiplexer names is the terminal the core is
    /// built with.
    fn terminal(&self, profile: &str) -> Option<Arc<dyn Terminal>>;

    /// The names of the terminal profiles it carries, so that a stream
    /// naming another is refused with their names.
    fn terminal_profiles(&self) -> Vec<String>;

    /// The window profile named `profile`, none when it carries none.
    fn window(&self, profile: &str) -> Option<Arc<dyn Window>>;

    /// The names of the window profiles it carries, so that a stream
    /// naming another is refused with their names.
    fn window_profiles(&self) -> Vec<String>;
}
