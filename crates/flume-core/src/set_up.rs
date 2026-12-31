//! Whether the repository sets a place up and takes it down: its merge queue
//! equips a place for an agent alone. For a place whose kind runs no agent,
//! flume runs nothing of the repository beside the kind's own commands
//! (a-place-is-made-ready-only-by-its-merge-queues-equipping). What the
//! repository stood up for a place goes through its teardown, and a place that
//! it never made ready has none
//! (flume-removes-a-place-through-its-repositorys-teardown).

use crate::amendments::runs_no_agent;
use crate::base::base_place;
use crate::Engine;
use flume_seams::{Place, PlaceRecord, Readiness, Removed, Revision};

/// The readiness of `place` at `base`, the revision that its launch read: its
/// merge queue's equipping, or no step where its kind runs no agent.
pub(crate) fn readied(seam: &dyn Place, place: &PlaceRecord, base: &Revision) -> Readiness {
    match runs_no_agent(&place.kind) {
        true => Readiness::default(),
        false => seam.ready(&place.place_ref(), base),
    }
}

impl Engine {
    /// The removal of `place`: through its repository's teardown where its
    /// repository made it ready, all of it or a part, as the place's events
    /// say; else once the merge queue let go of what it holds for the place,
    /// with nothing of the repository run
    /// (flume-removes-a-place-through-its-repositorys-teardown,
    /// flume-releases-what-the-merge-queue-holds-for-a-place-before-it-removes-it).
    pub(crate) fn removed(&self, seam: &dyn Place, place: &PlaceRecord) -> Removed {
        let state = self.store.place_state(&place.id);
        match state.map_or(!runs_no_agent(&place.kind), |state| state.made_ready) {
            true => seam.remove(&place.place_ref()),
            false => seam.let_go(&place.place_ref()),
        }
    }
}

/// What status says of a place that is not set up since its kind runs no
/// agent; none for any other, a base place, which runs nothing, among them.
pub(crate) fn not_set_up(place: &PlaceRecord) -> Option<String> {
    (runs_no_agent(&place.kind) && !base_place(&place.kind)).then(|| {
        "not set up: its kind runs no agent, and its commands use the computer's own tools".into()
    })
}
