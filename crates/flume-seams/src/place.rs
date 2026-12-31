//! The place seam's answers.

use crate::Revision;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A place as the place seam is handed it, with the drive whose store
/// holds it, which the merge queue is given with its submission
/// (a-submissions-drive-is-the-one-its-caller-names).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaceRef {
    pub repository: String,
    pub location: String,
    pub branch: String,
    pub base: String,
    #[serde(default = "crate::local_drive")]
    pub drive: String,
}

/// make: a worktree on a new branch, or a refusal because the branch or
/// the location already exists.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MakeOutcome {
    Made,
    BranchExists,
    LocationExists,
    Refused { reason: String },
}

/// take-up: a worktree made on a branch that stands at the head given; or
/// a refusal, touching neither the branch nor the location, because the
/// branch stands at another head, `head` that one, or stands not, `head`
/// none, or because something stands at the location
/// (one-live-place-for-each-repository-kind-and-name).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TakenUp {
    Made,
    NotAt { head: Option<Revision> },
    LocationExists,
    Refused { reason: String },
}

/// One readiness step's outcome and its words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadyStep {
    pub step: String,
    pub passed: bool,
    pub words: String,
}

/// ready: each step run in order, stopping at the first that fails.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Readiness {
    pub steps: Vec<ReadyStep>,
}

impl Readiness {
    /// The step that failed, if one did.
    pub fn failed(&self) -> Option<&ReadyStep> {
        self.steps.iter().find(|step| !step.passed)
    }
}

/// What a place holds that keeps it from being removed
/// (flume-removes-only-places-it-made-once-their-work-is-over-and-nothing-holds-them).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Holds {
    pub uncommitted: Vec<String>,
    pub untracked: Vec<String>,
    pub lock: Option<String>,
}

impl Holds {
    pub fn any(&self) -> bool {
        !self.uncommitted.is_empty() || !self.untracked.is_empty() || self.lock.is_some()
    }
}

/// read: a place's branch, its head and what it holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaceRead {
    Live {
        branch: String,
        head: Revision,
        holds: Holds,
    },
    Gone,
    CouldNotRead {
        reason: String,
    },
}

/// remove and let-go: the place removed with its teardown run, or with what
/// its merge queue holds let go, or the step that failed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Removed {
    Removed,
    Refused { step: String, words: String },
}

/// remove-branch: the branch removed, or the commits it holds whose
/// change the base lacks, or refused, in git's words, where git does not
/// delete a branch that may go. For a base place's branch, which the merge
/// queue closes, refused is the branch the merge queue kept, in its words
/// (a-base-places-branch-is-the-merge-queues-to-make-and-close).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BranchRemoved {
    Removed,
    Kept { commits: Vec<Revision> },
    Gone,
    Refused { reason: String },
}

/// One checkout of a standing role's place to make: its repository by
/// its location on the host, its folder under the place's location, and
/// the revision it is detached at, on no branch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Checkout {
    pub repository: String,
    pub folder: String,
    pub revision: Revision,
}

/// A checkout's move to a revision: moved there; kept where it stood,
/// with the profile's words, when the move would overwrite a change or
/// was refused; or gone when no checkout stands there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Moved {
    Moved,
    Kept { reason: String },
    Gone,
}

/// answer: all that a command of the repository printed, or why there is no
/// text, with the command's last words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Answered {
    Printed { text: String },
    Not { why: String },
}

/// The place seam: a worktree of one repository on a branch of its own,
/// or a standing role's folder of checkouts of its repositories, each
/// detached on no branch. Make never touches a branch or a location that
/// already exists. Take-up is apart from make, so no caller of make takes
/// up a branch by mistake: it makes a worktree on a branch that stands,
/// only at the head it is given, and refuses touching neither the branch
/// nor the location (one-live-place-for-each-repository-kind-and-name).
/// No operation on a standing role's checkouts makes, moves or removes a
/// branch or runs a readiness or a teardown. Each operation is all or
/// nothing (the-place-seam-makes-and-removes-a-worktree-all-or-nothing).
pub trait Place: Send + Sync {
    /// Where the place `place`, `<kind>--<name>`, of `repository` is
    /// made: inside no working tree or directory of the repository, as
    /// the profile says
    /// (a-place-is-a-git-worktree-under-flumes-own-data-directory). Or
    /// why it cannot say.
    fn location(&self, repository: &str, place: &str) -> Result<String, String>;

    /// Whether anything stands at `location`, whoever put it there. A launch
    /// is refused before it is recorded where something does, so what stands
    /// there later is its own.
    fn stands(&self, location: &str) -> bool;

    /// Where a make of `place` was cut off in the middle and what it left
    /// still stands at its location: that, and what a person runs to clear it,
    /// in words. None for anything else that stands there, which can be
    /// somebody's work, and where nothing does.
    fn cut_off(&self, _place: &PlaceRef) -> Option<String> {
        None
    }

    /// A worktree at `location` on a new branch at `revision`.
    fn make(
        &self,
        repository: &str,
        revision: &Revision,
        branch: &str,
        location: &str,
    ) -> MakeOutcome;

    /// A worktree at `location` on the branch `branch`, whoever made it,
    /// which stands at `head`, with no hook run and no branch cut, moved or removed. It is
    /// refused naming the branch's head where the branch stands at another,
    /// or none where it stands not, and refused where something stands at
    /// the location; a take-up that fails leaves nothing of its own at the
    /// location (one-live-place-for-each-repository-kind-and-name).
    fn take_up(&self, repository: &str, branch: &str, head: &Revision, location: &str) -> TakenUp;

    /// The branch `branch` moved to the name `to`, with every commit that it
    /// holds, and its head there; or why it was not, with the branch as it
    /// stood. It is refused where a branch `to` stands, and no commit and no
    /// other branch is touched
    /// (one-live-place-for-each-repository-kind-and-name).
    fn set_aside(&self, repository: &str, branch: &str, to: &str) -> Result<Revision, String>;

    /// Each readiness step the repository declares at `revision`, run in
    /// the place with an environment that carries nothing of the
    /// caller's, stopping at the first that fails
    /// (a-place-is-made-ready-only-by-its-merge-queues-equipping).
    fn ready(&self, place: &PlaceRef, revision: &Revision) -> Readiness;

    /// What a command of the repository, `words`, prints in the place, byte
    /// for byte. It reads `input` on its standard input. It runs through no
    /// shell, under the login environment with `env` and nothing of the
    /// caller's, and ends with its process group
    /// at the profile's bound. No text is given of one that failed, that
    /// did not end in time, or whose output is not whole.
    fn answer(
        &self,
        place: &PlaceRef,
        words: &[String],
        input: &str,
        env: &BTreeMap<String, String>,
    ) -> Answered;

    /// The place's branch, its head and what it holds.
    fn read(&self, place: &PlaceRef) -> PlaceRead;

    /// The place removed through its repository's teardown
    /// (flume-removes-a-place-through-its-repositorys-teardown).
    fn remove(&self, place: &PlaceRef) -> Removed;

    /// The place removed as [`Place::remove`] removes it, but with no
    /// command of its repository run: its merge queue only lets go of the
    /// ports and the runs that it holds for the place, and one that does not
    /// keeps the place, named as a failed teardown is. So a place that was
    /// never made ready is removed
    /// (a-place-is-made-ready-only-by-its-merge-queues-equipping,
    /// flume-releases-what-the-merge-queue-holds-for-a-place-before-it-removes-it).
    fn let_go(&self, place: &PlaceRef) -> Removed;

    /// The branch removed when it holds no commit whose change its base
    /// lacks, judged by change and never by ancestry alone. `ended_at` is
    /// the commit that the place's work ended at with nothing left to do,
    /// or none: a branch whose head is that commit is removed whatever
    /// commits it holds, and one at another head is judged as any other
    /// (a-branch-goes-only-when-its-base-holds-each-change-of-it).
    fn remove_branch(
        &self,
        repository: &str,
        branch: &str,
        base: &str,
        ended_at: Option<&Revision>,
    ) -> BranchRemoved;

    /// The head of `branch` where [`Place::remove_branch`], given no commit
    /// that its work ended at, would keep it: by the same judgement, with
    /// nothing moved or removed. None where the base holds each change of
    /// the branch, and where no such branch stands. Where the judgement
    /// cannot be made, the branch is kept, so its head is given.
    fn unmerged_head(&self, repository: &str, branch: &str, base: &str) -> Option<Revision>;

    /// A standing role's checkouts made under `location`, each at
    /// `<location>/<folder>` detached at its revision on no branch, with
    /// no hook and no readiness run. It is refused as an existing location
    /// when anything stands there. When one cannot be made, every one made
    /// is undone with what stands at the location, so the place is made
    /// whole or not at all.
    fn make_checkouts(&self, location: &str, checkouts: &[Checkout]) -> MakeOutcome;

    /// The checkout `checkout`, read as a place on no branch, moved to
    /// `revision`, detached. It is kept where it stands, with the
    /// profile's words, when the move would overwrite a change in it or
    /// was refused, and gone when no checkout stands there. No change is
    /// discarded and no branch moved.
    fn move_checkout(&self, checkout: &PlaceRef, revision: &Revision) -> Moved;

    /// A standing role's checkouts under `location` removed with no
    /// teardown, then what stands at the location; or, with nothing
    /// removed, the checkout that cannot be read or holds work, or that
    /// the profile refused, with its words. No branch is removed.
    fn remove_checkouts(&self, location: &str, checkouts: &[Checkout]) -> Removed;
}
