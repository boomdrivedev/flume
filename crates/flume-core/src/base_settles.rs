//! What flume host remembers of its settles of the base places: when each
//! was last settled, and which changes of its merge queue that settle came
//! after. A watch's pass reads from it which base places' base, branch or
//! wait may have moved
//! (a-settle-reads-only-the-places-where-something-is-pending,
//! flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription).
//! It stands in flume host's memory alone and in no place's record, so a
//! flume host that starts settles each base place once.
//!
//! A change is counted by its repository, and a settle serves the changes
//! counted before it ran. So a change stays owed to a base place that the
//! pass passed over, whose settle began before the change, and to one
//! whose turn came while another command held its settle, until a settle
//! that began after the change has run.

use crate::lock;
use flume_seams::{HeldState, PlaceId, Seconds};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

/// flume host's memory of its settles of the base places, one for as long
/// as it runs.
#[derive(Debug, Default)]
pub struct BaseSettles(Mutex<Kept>);

#[derive(Debug, Default)]
struct Kept {
    /// How many times each repository was heard to change.
    changes: BTreeMap<String, u64>,
    /// How many passes read the places.
    passes: u64,
    bases: BTreeMap<PlaceId, Base>,
}

/// One live base place, as the newest pass read it.
#[derive(Debug, Default)]
struct Base {
    repository: String,
    /// Whether the newest pass read that its forecast would be asked.
    forecasts: bool,
    /// The newest pass that read a place on its branch.
    busy_at: u64,
    /// The newest pass whose reading its last forecasting settle ran on.
    forecast_at: u64,
    settled: Option<Settled>,
}

/// A settle that ran: when it began, and how many changes of its
/// repository were counted then.
#[derive(Clone, Copy, Debug)]
struct Settled {
    began: Seconds,
    changes: u64,
}

/// A settle of a base place that runs, as it began.
#[derive(Debug)]
pub(crate) struct Began {
    settled: Settled,
    pass: u64,
}

impl Kept {
    fn changes(&self, repository: &str) -> u64 {
        self.changes.get(repository).copied().unwrap_or_default()
    }
}

impl BaseSettles {
    /// Counts a change in each of `repositories`, each as its places name
    /// it.
    pub fn changed(&self, repositories: &BTreeSet<String>) {
        let mut kept = lock(&self.0);
        for repository in repositories {
            *kept.changes.entry(repository.clone()).or_default() += 1;
        }
    }

    /// Begins a pass over the live base places `live`, and forgets each
    /// base place that is not among them.
    pub(crate) fn pass(&self, live: &BTreeSet<&PlaceId>) {
        let mut kept = lock(&self.0);
        kept.passes += 1;
        kept.bases.retain(|id, _| live.contains(id));
    }

    /// Whether the live base place `held` is to be settled in this pass at
    /// `now`, `busy` where a place stands on its branch and `forecasts`
    /// where its forecast would be asked: no settle of it ran yet, its
    /// repository changed since the last one began, `bound` has passed
    /// since then, or its forecast would be asked and a place stood on its
    /// branch since it was last asked. A clock set back reads as a bound
    /// passed.
    pub(crate) fn due(
        &self,
        held: &HeldState,
        busy: bool,
        forecasts: bool,
        now: Seconds,
        bound: Seconds,
    ) -> bool {
        let mut kept = lock(&self.0);
        let pass = kept.passes;
        let changes = kept.changes(&held.place.repository);
        let base = kept.bases.entry(held.place.id.clone()).or_default();
        base.repository.clone_from(&held.place.repository);
        base.forecasts = forecasts;
        if busy {
            base.busy_at = pass;
        }
        let Some(settled) = base.settled else {
            return true;
        };
        changes > settled.changes
            || now
                .checked_sub(settled.began)
                .is_none_or(|since| since >= bound)
            || (forecasts && base.busy_at > base.forecast_at)
    }

    /// The settle of `id` that begins at `now`, before it asks anything;
    /// none for a place that no pass read as a live base place.
    pub(crate) fn begins(&self, id: &PlaceId, now: Seconds) -> Option<Began> {
        let kept = lock(&self.0);
        let base = kept.bases.get(id)?;
        Some(Began {
            settled: Settled {
                began: now,
                changes: kept.changes(&base.repository),
            },
            // A settle that the newest pass read no forecast for leaves
            // the end of the places on its branch to a later one.
            pass: if base.forecasts {
                kept.passes
            } else {
                base.forecast_at
            },
        })
    }

    /// Keeps that the settle `began` of `id` ran.
    pub(crate) fn ran(&self, id: &PlaceId, began: Began) {
        if let Some(base) = lock(&self.0).bases.get_mut(id) {
            base.settled = Some(began.settled);
            base.forecast_at = began.pass;
        }
    }

    /// Whether the repository of the base place `id` changed since its
    /// last settle that ran began.
    pub fn owed(&self, id: &PlaceId) -> bool {
        let kept = lock(&self.0);
        kept.bases.get(id).is_some_and(|base| {
            base.settled
                .is_some_and(|settled| kept.changes(&base.repository) > settled.changes)
        })
    }

    /// How long after `now` the first of the base places, those of `begun`
    /// aside, has gone `bound` without a settle; none where each has
    /// already, or was never settled.
    pub(crate) fn next(&self, begun: &[PlaceId], now: Seconds, bound: Seconds) -> Option<Seconds> {
        let kept = lock(&self.0);
        kept.bases
            .iter()
            .filter(|(id, _)| !begun.contains(id))
            .filter_map(|(_, base)| base.settled)
            .filter_map(|settled| (settled.began + bound).checked_sub(now))
            .filter(|left| *left > 0)
            .min()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::telemetry::tests::{World, REPOSITORY};

    /// One place's readings by passes a second apart, and its settles.
    struct Passes {
        bases: BaseSettles,
        held: HeldState,
        now: Seconds,
    }

    impl Passes {
        fn new() -> Passes {
            let world = World::new();
            let id = world.launch("one");
            Passes {
                bases: BaseSettles::default(),
                held: world.store.held(&id).expect("the place"),
                now: 1_000,
            }
        }

        /// Whether the next pass reads the place due, `busy` where a place
        /// stands on its branch, its forecast asked where none does.
        fn due(&mut self, busy: bool) -> bool {
            self.now += 1;
            self.bases.pass(&BTreeSet::from([&self.held.place.id]));
            self.bases.due(&self.held, busy, !busy, self.now, 60)
        }

        fn begins(&self) -> Began {
            let began = self.bases.begins(&self.held.place.id, self.now);
            began.expect("a place that a pass read")
        }

        fn ran(&self, began: Began) {
            self.bases.ran(&self.held.place.id, began);
        }

        fn change(&self) {
            self.bases
                .changed(&BTreeSet::from([REPOSITORY.to_string()]));
        }
    }

    #[test]
    fn a_change_is_served_only_by_a_settle_that_began_after_it_and_ran() {
        let mut passes = Passes::new();
        assert!(passes.due(true), "never settled");
        assert!(passes.due(true), "its settle did not run");
        let began = passes.begins();
        passes.change();
        passes.ran(began);
        assert!(passes.bases.owed(&passes.held.place.id));
        assert!(passes.due(true), "the change came while the settle ran");
        passes.ran(passes.begins());
        assert!(!passes.bases.owed(&passes.held.place.id));
        assert!(!passes.due(true), "served");
        passes
            .bases
            .changed(&BTreeSet::from(["/other".to_string()]));
        assert!(!passes.due(true), "another repository's change");
    }

    #[test]
    fn a_minute_is_measured_from_the_settles_begin_and_a_clock_set_back_ends_it() {
        let mut passes = Passes::new();
        assert!(passes.due(true));
        passes.ran(passes.begins());
        let next = |passes: &Passes| passes.bases.next(&[], passes.now, 60);
        passes.now += 58;
        assert_eq!(next(&passes), Some(2));
        assert!(!passes.due(true), "59 seconds after");
        assert!(passes.due(true), "60 seconds after");
        assert_eq!(next(&passes), None, "its minute has ended");
        passes.now -= 600;
        assert!(passes.due(true), "the clock set back");
    }

    #[test]
    fn the_end_of_the_last_place_on_its_branch_is_owed_a_forecast() {
        let mut passes = Passes::new();
        assert!(passes.due(false));
        passes.ran(passes.begins());
        assert!(!passes.due(false));
        assert!(!passes.due(true), "work begun");
        // A settle while the work stands asks no forecast.
        passes.ran(passes.begins());
        assert!(passes.due(false), "the work ended");
        // Work seen while that settle runs, and ended after it, is owed
        // another.
        let began = passes.begins();
        passes.due(true);
        passes.ran(began);
        assert!(passes.due(false), "the second work ended");
        passes.ran(passes.begins());
        assert!(!passes.due(false), "forecast since");
    }
}
