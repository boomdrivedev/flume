//! What wakes a place of flume host: each event names the place that it is
//! for, or the branch whose places it can move, and wakes those alone
//! (flume-host-decides-each-places-events-in-turn,
//! a-settle-reads-only-the-places-where-something-is-pending).

use crate::base::base_place;
use crate::pending::moved_by_its_merge_queue;
use crate::Engine;
use flume_seams::{HeldState, PlaceId, PlaceRecord};
use std::collections::{BTreeMap, BTreeSet};

/// What a merge queue was heard to change, by its repositories, each as the
/// places name it: the branches that moved, or the whole of a repository
/// where what moved in it is not known.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QueueChanges(BTreeMap<String, Moved>);

#[derive(Clone, Debug, PartialEq, Eq)]
enum Moved {
    Whole,
    Branches(BTreeSet<String>),
}

impl QueueChanges {
    /// `branch` of `repository` moved.
    pub fn branch(&mut self, repository: &str, branch: &str) {
        let moved = self.0.entry(repository.to_string());
        let moved = moved.or_insert_with(|| Moved::Branches(BTreeSet::new()));
        if let Moved::Branches(branches) = moved {
            branches.insert(branch.to_string());
        }
    }

    /// Any branch of `repository` may have moved.
    pub fn whole(&mut self, repository: &str) {
        self.0.insert(repository.to_string(), Moved::Whole);
    }

    /// What `others` holds too.
    pub fn extend(&mut self, others: QueueChanges) {
        for (repository, moved) in others.0 {
            match moved {
                Moved::Whole => self.whole(&repository),
                Moved::Branches(branches) => {
                    for branch in branches {
                        self.branch(&repository, &branch);
                    }
                }
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn holds(&self, repository: &str, branch: &str) -> bool {
        match self.0.get(repository) {
            Some(Moved::Whole) => true,
            Some(Moved::Branches(branches)) => branches.contains(branch),
            None => false,
        }
    }

    /// Whether `place` is on a branch that moved: the one that it lands on,
    /// where its submission waits, or, for a base place, its own, which
    /// takes its base in and which other places land on.
    fn reach(&self, place: &PlaceRecord) -> bool {
        self.holds(&place.repository, &place.base)
            || (base_place(&place.kind) && self.holds(&place.repository, &place.branch))
    }

    /// Whether these changes can move the place `held`.
    pub(crate) fn move_place(&self, held: &HeldState) -> bool {
        moved_by_its_merge_queue(held) && self.reach(&held.place)
    }
}

impl Engine {
    /// The places that `changes` of their merge queue can move: those on a
    /// branch that moved whose submission is in flight, and the base places
    /// of such a branch. It reads held state alone.
    pub fn moved_by(&self, changes: &QueueChanges) -> Vec<PlaceId> {
        let every = self.every_held().into_iter();
        every
            .filter(|held| changes.move_place(held))
            .map(|held| held.place.id.clone())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_changes_of_a_repository_name_its_branches_until_one_is_not_known() {
        let mut changes = QueueChanges::default();
        assert!(changes.is_empty());
        changes.branch("/one", "main");
        assert!(changes.holds("/one", "main"));
        assert!(!changes.holds("/one", "bolt/a"));
        assert!(!changes.holds("/two", "main"));
        let mut more = QueueChanges::default();
        more.branch("/one", "bolt/a");
        more.whole("/two");
        changes.extend(more);
        assert!(changes.holds("/one", "bolt/a") && changes.holds("/two", "main"));
        changes.whole("/one");
        changes.branch("/one", "main");
        assert!(changes.holds("/one", "bolt/b"), "the whole stands");
    }
}
