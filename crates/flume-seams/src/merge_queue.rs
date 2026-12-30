//! The merge queue seam's answers, the branches it opens and closes for
//! base places, and the takes of their bases into them.

use crate::{Revision, Seconds};
use serde::{Deserialize, Serialize};
use std::time::Instant;

/// The outcome of a submission as an answer reports it.
/// `place_removed` and `branch_removed` are always false under a merge
/// queue that removes nothing of a place
/// (a-landed-submission-makes-the-work-over-and-flume-tidies-the-place-itself).
/// They stay, since an answer's form only gains fields
/// (each-surface-answers-from-one-core-in-one-form-that-only-gains-fields).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Landed {
        commit: Revision,
        place_removed: bool,
        branch_removed: bool,
    },
    Failed {
        words: String,
    },
    /// The submission conflicted with its base, naming the files
    /// contested.
    Conflict {
        files: Vec<String>,
        words: String,
    },
    Withdrawn,
    Refused {
        reason: String,
    },
}

/// An entry a conflict names as contesting it: its id in the merge
/// queue, and what submitted it in the merge queue's words, the branch,
/// else the worktree it came from, empty where the merge queue says
/// neither
/// (a-conflict-names-what-is-contested-and-every-entry-it-is-contested-with).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contester {
    pub id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub from: String,
}

impl Contester {
    /// The entry as words name it: `#<id> (<from>)`, or `#<id>` where
    /// the merge queue says nothing of what submitted it.
    pub fn named(&self) -> String {
        match self.from.is_empty() {
            true => format!("#{}", self.id),
            false => format!("#{} ({})", self.id, self.from),
        }
    }
}

/// A submission's state as the merge queue records it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubmissionState {
    Waiting,
    UnderTest,
    Landed {
        commit: Revision,
    },
    Failed {
        words: String,
    },
    /// It conflicted with its base, naming the files contested, the
    /// base's revision it was tested against when the merge queue
    /// records one, and each entry it was contested with, none where it
    /// met the base itself.
    Conflict {
        files: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        base: Option<Revision>,
        words: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        with: Vec<Contester>,
    },
    Withdrawn,
    /// The forge refused its landing, which the merge queue holds, with
    /// the forge's words, or words saying the merge queue's record gives
    /// none. It is neither decided nor one a round moves, and stays the
    /// place's open submission until it lands, goes back to the queue,
    /// is withdrawn or is replaced
    /// (a-landing-the-forge-refused-is-held-and-neither-fails-nor-lands).
    Held {
        words: String,
    },
}

impl SubmissionState {
    /// Whether a round of the base's queue moves it: a held landing is
    /// still the place's submission, but no round moves it.
    pub fn open(&self) -> bool {
        matches!(self, SubmissionState::Waiting | SubmissionState::UnderTest)
    }
}

/// A branch offered to the merge queue for a target, and what the merge
/// queue records of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Submission {
    pub id: String,
    pub branch: String,
    pub target: String,
    pub state: SubmissionState,
    /// The request it was taken in from, where the merge queue takes the
    /// base's work as requests, a forge's pull request by its number:
    /// its outcome is delivered to the request, so it is read from the
    /// merge queue's record as well as the place's inbox.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request: Option<String>,
    /// The head it was offered at, none where the merge queue's record
    /// gives none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head: Option<Revision>,
    /// The priority it was offered with, none where the merge queue's
    /// record gives none (a-submission-carries-its-places-priority).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<i64>,
    /// The hold on its target that keeps it waiting, none where no hold
    /// keeps it or the merge queue's record gives none
    /// (a-key-the-tree-does-not-bear-out-holds-the-branch).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch_hold: Option<BranchHold>,
}

/// Why the merge queue holds a branch: a check read a file that the tree
/// it tested does not hold as the check read it. It blames nobody, and
/// each entry behind the hold waits until a change of the branch ends it
/// (a-key-the-tree-does-not-bear-out-holds-the-branch).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BranchHold {
    pub check: String,
    /// The file the check read, as a path of the tree.
    pub file: String,
    /// When the hold began, by the host's clock.
    pub since: Seconds,
}

/// withdraw: the entry taken out of its queue, now or before; asked, where
/// the merge queue takes it out later; decided, where the entry left the
/// queue by landing or failing first; or refused, in the merge queue's
/// words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Withdrawal {
    Withdrawn,
    Asked,
    Decided,
    Refused { reason: String },
}

/// read-request: whether the merge queue still holds a request that a
/// submit opened and that it has not taken in.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "read", rename_all = "snake_case")]
pub enum RequestRead {
    /// It waits to be taken in.
    Held,
    /// The merge queue takes it in no more as it stands, `words` naming it
    /// and why.
    NotHeld {
        words: String,
    },
    CouldNotRead {
        reason: String,
    },
}

/// submit: the submission once the merge queue holds it, with no wait on
/// its verdict, or why the merge queue would not take it
/// (the-merge-queue-seam-submits-and-reads-and-holds-no-wait).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Submitted {
    Submitted {
        submission: Submission,
    },
    /// The merge queue opened or updated a request for the place's branch,
    /// a forge's pull request by its number, and holds no entry for it
    /// yet: an intake takes the request in later, on whichever host takes
    /// the base's requests in, and the submission is open and undecided
    /// until then.
    Requested {
        request: String,
    },
    /// The submission's number was used before, for another commit than the
    /// one asked for, which `submission` has at its head. Nothing of the one
    /// asked for is submitted.
    Another {
        submission: Submission,
    },
    /// The merge queue decided the submission as it took it in, and its
    /// answer gave the outcome, with the key the place confirms it by
    /// once it has acted on it, none when the merge queue keeps nothing
    /// to confirm. Until then an inbox may give it too.
    Decided {
        submission: Submission,
        outcome: SubmissionOutcome,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        key: Option<String>,
    },
    /// The merge queue will not take it, in its words. flume never submits
    /// it again on its own.
    Refused {
        reason: String,
    },
    /// No answer came, or the merge queue says that a call it makes for the
    /// submit got none, so whether it was made is not known. `reason` is
    /// what was said last. The same submission asked again under its number
    /// makes no second
    /// (an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated).
    Unanswered {
        reason: String,
    },
}

/// One outcome of a place's submission, or the notice of a hold on its
/// branch, which decides nothing of it. A withdrawal is never one: it is
/// read from read-submission.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubmissionOutcome {
    Landed {
        commit: Revision,
    },
    Failed {
        words: String,
    },
    /// The files contested, the base's revision the merge queue tested
    /// against, its words, and each entry it was contested with, none
    /// where it met the base itself
    /// (a-conflict-names-what-is-contested-and-every-entry-it-is-contested-with).
    Conflict {
        files: Vec<String>,
        base: Revision,
        words: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        with: Vec<Contester>,
    },
    /// The forge refused the submission's landing, which the merge queue
    /// holds, with the merge queue's words. It is no decided outcome: it
    /// decides nothing and is never taken as a verdict
    /// (a-landing-the-forge-refused-is-held-and-neither-fails-nor-lands).
    Held {
        words: String,
    },
    /// The merge queue's notice that it holds `branch`, the submission's
    /// target, and the submission waits behind the hold: no outcome of the
    /// submission, which stays undecided. It is given again until it is
    /// confirmed or the hold ends, and a merge queue that sends no such
    /// notice gives none
    /// (a-key-the-tree-does-not-bear-out-holds-the-branch,
    /// flume-confirms-an-outcome-only-once-it-acted-on-it).
    BranchHeld {
        branch: String,
        hold: BranchHold,
    },
}

/// A branch the merge queue keeps that it could not read, passed over
/// with its words. What one branch says, or cannot say, decides that
/// branch alone, and every other branch is still read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PassedOver {
    pub branch: String,
    pub words: String,
}

/// An outcome the inbox gives a place: the submission it decides, by the
/// merge queue's id, the outcome, and the key the place confirms it by
/// once it has acted on it, none when the merge queue keeps nothing to
/// confirm and gives it once
/// (flume-confirms-an-outcome-only-once-it-acted-on-it).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Owed {
    pub submission: String,
    pub outcome: SubmissionOutcome,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
}

/// inbox: the outcomes pending for a place, each given again at every
/// inbox until the place confirms it, from every branch the merge queue
/// could read, and each branch it passed over, whose outcomes stay
/// pending for a later inbox; or why the merge queue could not be read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Inbox {
    Outcomes {
        outcomes: Vec<Owed>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        passed_over: Vec<PassedOver>,
    },
    CouldNotRead {
        reason: String,
    },
}

/// confirm: the outcome under a key given no more, confirmed now or
/// before; or why the merge queue could not be read, the outcome left
/// pending for the next inbox.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Confirmed {
    Confirmed,
    CouldNotRead { reason: String },
}

/// step: one round of the base's queue driven, or that the merge queue
/// moves on its own, or why it could not be read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stepped {
    Stepped,
    MovesOnItsOwn,
    CouldNotRead { reason: String },
}

/// read-submission: the newest submission of a branch, whoever made it,
/// one taken in from a request opened from the branch among them, or
/// none, or that the merge queue could not be read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(
    clippy::large_enum_variant,
    reason = "one read is held at a time, never a list of them"
)]
pub enum SubmissionRead {
    None,
    Found { submission: Submission },
    CouldNotRead { reason: String },
}

/// read-submission's answer across the branches the merge queue keeps:
/// what it read of the branch on every one it could read, and each one it
/// passed over with its words, which decides nothing of the others.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadAcross {
    pub read: SubmissionRead,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub passed_over: Vec<PassedOver>,
}

impl From<SubmissionRead> for ReadAcross {
    /// A read that passed no branch over.
    fn from(read: SubmissionRead) -> ReadAcross {
        ReadAcross {
            read,
            passed_over: vec![],
        }
    }
}

/// Where the base's current revision lives, or why it cannot be read, or
/// that the merge queue lands no such base, which the core then reads at
/// origin (a-places-base-is-read-where-its-merge-queue-lands-it-else-at-origin).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BaseRevision {
    At { revision: Revision },
    Refused { reason: String },
    Unlanded,
}

/// Where a base's current revision lives, as the merge queue says from
/// the host's copy with no call to a remote: on a remote it names, whose
/// head an act reads through the host's fetcher; in the host's own
/// branch, where work lands with no remote; that the merge queue lands no
/// such base, which the core then reads at origin; or why it cannot say
/// (a-places-base-is-read-where-its-merge-queue-lands-it-else-at-origin,
/// flume-reads-whether-a-host-runs-sluice-from-one-fact).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BaseLives {
    Remote { remote: String },
    Local,
    Unlanded,
    Refused { reason: String },
}

/// One remote's copy of a repository as the merge queue's resident, or
/// the host's fetcher, keeps it: when the last fetch that the remote answered began and ended, each
/// an RFC 3339 time to the second, none where no fetch was answered, and
/// the words of a refusal that stands since
/// (a-host-fetches-only-for-an-act-even-under-load).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteCopy {
    pub remote: String,
    #[serde(default)]
    pub began: Option<String>,
    #[serde(default)]
    pub ended: Option<String>,
    #[serde(default)]
    pub refused: Option<String>,
}

/// copies: each remote's copy of a repository as the merge queue, or the
/// host's fetcher, keeps it, none for a repository whose branches live on no remote; or why it
/// could not be read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CopiesRead {
    Read { copies: Vec<RemoteCopy> },
    CouldNotRead { reason: String },
}

/// What status reads of one repository's merge queue in one read: the
/// newest submission of each branch asked, as read-submission gives them
/// in their order, and the copies of the repository, as copies gives
/// them (a-host-fetches-only-for-an-act-even-under-load). Where the merge
/// queue did not answer in time, both are its last whole read's, which
/// `last_read` says; none where it answered, and where they could not be
/// read (a-read-holds-each-change-before-its-ask-and-waits-for-no-pass).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepositoryRead {
    pub submissions: Vec<ReadAcross>,
    pub copies: CopiesRead,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_read: Option<LastRead>,
}

/// That a read is the last one another tool answered whole, not one made
/// for the ask: when it was read, by the host's clock, and the words
/// saying why none is newer
/// (a-read-holds-each-change-before-its-ask-and-waits-for-no-pass).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastRead {
    pub at: Seconds,
    pub words: String,
}

/// lands-on: whether the merge queue lands `base` in a repository, read
/// from what the repository holds with no fetch: it lands it; it does
/// not, in its words naming what the repository lacks for it; or why the
/// merge queue could not say
/// (status-reads-a-repositorys-binding-as-it-holds-its-default-branch-and-fetches-nothing).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LandsOn {
    Lands,
    Not { reason: String },
    CouldNotRead { reason: String },
}

/// What a submission sends: the place's worktree head, from the place,
/// or a branch the merge queue lands on, named with its revision, from
/// the repository, with no worktree as its submitter.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubmitHead {
    Worktree { head: Revision },
    Branch { branch: String, revision: Revision },
}

/// open: the branch made at its base's current revision as one the
/// merge queue lands on, and the revision it was made at; or why the
/// merge queue would not make it, in its words, nothing made
/// (a-base-places-branch-is-the-merge-queues-to-make-and-close).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BranchOpened {
    Made { revision: Revision },
    Refused { reason: String },
}

/// close: the branch removed into the branch its work landed in; or kept,
/// in the merge queue's words, a submission open on it or work of it its
/// base lacks among them; or already gone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BranchClosed {
    Removed,
    Kept { reason: String },
    Gone,
}

/// forecast: the conflicts a branch's head would meet were it submitted
/// to its base now, placed after every entry already submitted. A
/// forecast creates no entry, moves no branch, and is never read as a
/// verdict.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Forecast {
    /// The head merges onto the base's revision `onto` and every entry
    /// ahead of it.
    Clear { head: Revision, onto: Revision },
    /// It does not: the files contested, the base's revision, each entry
    /// ahead it meets as words name it, none where it meets the base
    /// itself, the merge queue's words, and each of those entries by its
    /// id and what submitted it, which the engine decides on.
    Conflict {
        head: Revision,
        onto: Revision,
        files: Vec<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        with: Vec<String>,
        words: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        entries: Vec<Contester>,
    },
    /// The merge queue could not form it, and why.
    CouldNotRead { reason: String },
}

impl Forecast {
    /// The head and the base's revision it was formed on, none where it
    /// could not be read.
    pub fn formed(&self) -> Option<(&Revision, &Revision)> {
        match self {
            Forecast::Clear { head, onto } | Forecast::Conflict { head, onto, .. } => {
                Some((head, onto))
            }
            Forecast::CouldNotRead { .. } => None,
        }
    }
}

/// claim-worktree: a place's worktree, with its branch, claimed for
/// flume host as its one submitter, so the merge queue takes a
/// submission from that worktree only from flume host; or refused in
/// the merge queue's words, nothing claimed; or that the profile offers
/// no claim (a-worktree-names-its-one-submitter). Its names say
/// `worktree` to keep it apart from the claims of the hand-overs in
/// flight.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorktreeClaimed {
    Taken,
    Refused { reason: String },
    NotOffered,
}

/// release-worktree: a place's worktree claim ended; or refused in the
/// merge queue's words; or that the profile offers no claim to release
/// (a-worktree-names-its-one-submitter).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorktreeReleased {
    Released,
    Refused { reason: String },
    NotOffered,
}

/// Whose submission a submit is, so the merge queue's record says it, and
/// one asked again, since its answer was lost, is told from a new one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubmissionOf {
    /// The place's id in the stores.
    pub place: String,
    pub launch: LaunchedBy,
    /// The submission's number in its place, from 1, as the event of the
    /// merge queue's answer holds it.
    pub number: u32,
    /// The one line that the work lands under, a Conventional Commits
    /// subject, which the merge queue writes as given. None for a base
    /// place whose launch gave no title. It tells no submission from another
    /// (flume-lands-a-place-under-its-title-and-its-kinds-type).
    pub subject: Option<String>,
}

impl SubmissionOf {
    /// Whether `other` is this submission asked again: of the same place,
    /// launch and number, whatever subject each has.
    pub fn same_as(&self, other: &SubmissionOf) -> bool {
        (&self.place, &self.launch, self.number) == (&other.place, &other.launch, other.number)
    }
}

/// What launched a place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LaunchedBy {
    /// A caller, by the id that it gave the launch, if any.
    Caller { launch: Option<String> },
    /// A lease of a launch of the drive, by its number.
    Lease { launch: String, number: i64 },
}

/// The merge queue seam, bound once for each repository. Landed is said
/// only of a submission of that branch that the merge queue itself
/// landed, never inferred from what the base holds. The merge queue
/// removes nothing of a place
/// (a-landed-submission-makes-the-work-over-and-flume-tidies-the-place-itself).
///
/// A call that waits on the merge queue once its process's halt is set
/// gives no answer: it ends through [`crate::Halted::end`], and so ends
/// its caller's whole call
/// (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
pub trait MergeQueue: Send + Sync {
    /// The name of the plugin that the merge queue gives an agent's
    /// program, none by default
    /// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
    fn plugin(&self) -> Option<&str> {
        None
    }

    /// What `head` names submitted to the place's base, answered once the
    /// merge queue holds it, with no wait on its verdict: the place's
    /// branch at its worktree's head, from the place, or a branch named
    /// at its revision, from the repository
    /// (the-merge-queue-seam-submits-and-reads-and-holds-no-wait). It goes
    /// with `priority` as given, a higher one first, zero and a negative
    /// one too (a-submission-carries-its-places-priority). `of` says whose
    /// submission it is, the same each time that one is asked.
    fn submit(
        &self,
        place: &crate::PlaceRef,
        of: &SubmissionOf,
        head: &SubmitHead,
        priority: i64,
    ) -> Submitted;

    /// The outcomes of the place's submissions pending for it, each
    /// given again until the place confirms it.
    fn inbox(&self, place: &crate::PlaceRef) -> Inbox;

    /// The outcome the inbox or a decided submit gave the place under
    /// `key` confirmed, once the place has acted on it, so no inbox gives
    /// it again (flume-confirms-an-outcome-only-once-it-acted-on-it).
    fn confirm(&self, place: &crate::PlaceRef, key: &str) -> Confirmed;

    /// The newest submission of each of `branches`, whoever made it, on
    /// the branches the merge queue could read, passing over each it
    /// could not, one answer for each branch in their order: the
    /// repository's records read once for them all, so a status of every
    /// place asks each repository once.
    fn read_submissions(&self, repository: &str, branches: &[&str]) -> Vec<ReadAcross>;

    /// The newest submission of `branch` alone, as
    /// [`MergeQueue::read_submissions`] reads it.
    fn read_submission(&self, repository: &str, branch: &str) -> ReadAcross {
        self.read_submissions(repository, &[branch])
            .pop()
            .unwrap_or_else(|| {
                SubmissionRead::CouldNotRead {
                    reason: format!("the merge queue gave no answer for {branch}"),
                }
                .into()
            })
    }

    /// What the profile's subscription heard of `branch`, submitted to
    /// `base`: its newest submission as [`MergeQueue::read_submission`]
    /// gives it, or none where nothing it heard names the branch, for which
    /// the merge queue is asked nothing. No answer where nothing is heard of
    /// the repository, as for a profile with no subscription
    /// (flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription).
    fn heard(&self, _repository: &str, _base: &str, _branch: &str) -> Option<ReadAcross> {
        None
    }

    /// The entry `id` of `branch`'s queue, one a conflict named, with its
    /// state, whoever made it: none where the merge queue holds no such
    /// entry, or that it could not be read. It reads that entry alone,
    /// never the queue around it, and moves nothing
    /// (a-conflict-names-what-is-contested-and-every-entry-it-is-contested-with).
    /// A profile that cannot read an entry by its id could not read it,
    /// saying so.
    fn read_entry(&self, _repository: &str, branch: &str, id: &str) -> SubmissionRead {
        SubmissionRead::CouldNotRead {
            reason: format!(
                "its merge queue profile cannot read an entry by its id, so #{id} of {branch} is unread"
            ),
        }
    }

    /// The entry `id` of `base`'s queue taken out of it, whoever made it,
    /// answered with no wait: withdrawn, also where it was before; asked,
    /// where the merge queue takes it out later; decided, where it landed
    /// or failed first; or refused, with the words
    /// (the-merge-queue-seam-submits-and-reads-and-holds-no-wait). A
    /// profile that cannot withdraw refuses, saying so.
    fn withdraw(&self, _repository: &str, base: &str, id: &str) -> Withdrawal {
        Withdrawal::Refused {
            reason: format!(
                "its merge queue profile cannot withdraw an entry, so #{id} of {base} stays in its queue"
            ),
        }
    }

    /// The request `request` that a submit of the place opened, as the
    /// merge queue reads it while it has not yet taken it in: held, not
    /// held, or that it could not be read. It submits nothing. A profile
    /// that opens no requests could not read one, saying so
    /// (a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes).
    fn read_request(&self, _place: &crate::PlaceRef, request: &str) -> RequestRead {
        RequestRead::CouldNotRead {
            reason: format!(
                "its merge queue profile reads no request, so request {request} is unread"
            ),
        }
    }

    /// One round of `base`'s queue, so it moves when nothing else drives
    /// it.
    fn step(&self, repository: &str, base: &str) -> Stepped;

    /// Where `base` lives, where work lands on it, read from the host's
    /// copy with no call to a remote: on a remote it names, in the host's
    /// own branch, that the merge queue lands no such base, or why it
    /// cannot say. An act, a launch's base, a move of a checkout, a submit
    /// of a base place or a take, reads the head there through the host's
    /// fetcher, and the merge queue fetches nothing
    /// (flume-reads-whether-a-host-runs-sluice-from-one-fact,
    /// a-host-fetches-only-for-an-act-even-under-load).
    fn base_lives(&self, repository: &str, base: &str) -> BaseLives;

    /// Where `branch`, one that the merge queue opens from `base`, lives:
    /// as [`MergeQueue::base_lives`] says, and where the host's copy holds
    /// no ref of it to say so, where the merge queue would open it, read
    /// from the copy of `base` with no call to a remote. So a computer that
    /// never held the branch knows where to ask for it
    /// (a-launch-granted-again-starts-from-its-base). This form takes it to
    /// live where its base does.
    fn branch_lives(&self, repository: &str, branch: &str, base: &str) -> BaseLives {
        match self.base_lives(repository, branch) {
            BaseLives::Unlanded => self.base_lives(repository, base),
            lives => lives,
        }
    }

    /// Where `base`'s revision lives, as the host's copy holds it, with no
    /// call to a remote: what status, a settle and an offer's decision read
    /// (a-host-fetches-only-for-an-act-even-under-load).
    fn base_held(&self, repository: &str, base: &str) -> BaseRevision;

    /// The age of each remote's copy of `repository`, as the merge queue
    /// keeps it, with no call to a remote
    /// (a-host-fetches-only-for-an-act-even-under-load).
    fn copies(&self, repository: &str) -> CopiesRead;

    /// The newest submission of each of `branches`, as
    /// [`MergeQueue::read_submissions`] reads them, and the copies of
    /// `repository`, as [`MergeQueue::copies`] reads them, in one read of
    /// the merge queue, so a status of every place reads each repository
    /// once; with no branch, no submission is read. A profile whose two
    /// reads ask one thing asks it once here.
    ///
    /// It answers by `until`, the moment by which status needs it: a
    /// profile that waits on another process gives, where that process did
    /// not answer in time, its last whole read with when and why, or could
    /// not read where it holds none
    /// (no-wait-on-another-tool-holds-a-resident-past-its-bounds). This
    /// form is of a profile whose reads wait on none, so it reads no
    /// bound.
    fn read_repository(
        &self,
        repository: &str,
        branches: &[&str],
        _until: Instant,
    ) -> RepositoryRead {
        RepositoryRead {
            submissions: match branches {
                [] => vec![],
                branches => self.read_submissions(repository, branches),
            },
            copies: self.copies(repository),
            last_read: None,
        }
    }

    /// `branch` made at `base`'s current revision as a branch the merge
    /// queue lands on, or refused in its words.
    fn open(&self, repository: &str, branch: &str, base: &str) -> BranchOpened;

    /// `branch`, one the merge queue lands on, removed into `into`, the
    /// branch its work landed in; or kept in its words, or gone.
    fn close(&self, repository: &str, branch: &str, into: &str) -> BranchClosed;

    /// The conflicts `branch`'s head would meet were it submitted to
    /// `base` now, placed after every entry already submitted. It creates
    /// no entry and moves nothing, and is never read as a verdict.
    fn forecast(&self, repository: &str, branch: &str, base: &str) -> Forecast;

    /// The command, one line, that runs in the place's worktree the
    /// checks the merge queue names for what its head touched against
    /// `place.base`, with nothing after it. Forming it creates no entry,
    /// asks the merge queue nothing and runs nothing, and flume runs none
    /// of it and reads nothing it reports
    /// (an-agent-checks-its-places-changes-with-the-merge-queues-own-command).
    fn checks(&self, place: &crate::PlaceRef) -> String;

    /// The command, one line, that has the merge queue's resident bring
    /// the host's copy of the place's repository up from its remotes, run
    /// in the place's worktree, which a refusal of a call to a remote
    /// quotes; or none, where the profile names none. Forming it asks the
    /// merge queue nothing and runs nothing. It never says whether flume
    /// fetches for itself: the host's fetcher says that, never the merge
    /// queue (an-agent-in-a-place-calls-no-git-remote-where-sluice-runs,
    /// flume-reads-whether-a-host-runs-sluice-from-one-fact).
    fn refresh(&self, _place: &crate::PlaceRef) -> Option<String> {
        None
    }

    /// Whether the merge queue lands `base` in `repository`, as the
    /// repository holds it, fetching nothing and moving nothing. A
    /// profile that cannot say refuses.
    fn lands_on(&self, _repository: &str, base: &str) -> LandsOn {
        LandsOn::CouldNotRead {
            reason: format!("its merge queue profile cannot say whether it lands {base}"),
        }
    }

    /// The place's base, named by its branch at `revision`, submitted to
    /// the place's own branch, one the merge queue lands on, from the
    /// repository with no worktree as its submitter, answered as a submit
    /// is answered, with no wait on its verdict, with `priority` as a
    /// submit's
    /// (a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask).
    /// A profile that cannot take a base in refuses, saying so.
    fn take(&self, place: &crate::PlaceRef, _revision: &Revision, _priority: i64) -> Submitted {
        Submitted::Refused {
            reason: format!(
                "its merge queue profile cannot take a base in, so {} takes nothing into {}",
                place.base, place.branch
            ),
        }
    }

    /// The newest submission of `base` into `branch`, whoever made it,
    /// with its state and the merge queue's words; none where nothing was
    /// taken in; or that it could not be read. Never a submission of
    /// `branch` itself. A profile that cannot take a base in could not
    /// read it, saying so.
    fn read_taken(&self, _repository: &str, branch: &str, base: &str) -> ReadAcross {
        SubmissionRead::CouldNotRead {
            reason: format!(
                "its merge queue profile cannot take a base in, so nothing of {base} into {branch} is read"
            ),
        }
        .into()
    }

    /// The take `id` of `base` into `branch`, whoever made it, with its
    /// state as [`MergeQueue::read_taken`] gives the newest one's, a
    /// conflict at the base's revision taken. None only where the merge
    /// queue holds it no longer: where the records read may be older than
    /// the entry, it could not be read. A profile that cannot read a take
    /// by its id could not read it, saying so
    /// (a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask).
    fn read_take(&self, _repository: &str, branch: &str, base: &str, id: &str) -> SubmissionRead {
        SubmissionRead::CouldNotRead {
            reason: format!(
                "its merge queue profile cannot read a take by its id, so #{id} of {base} into {branch} is unread"
            ),
        }
    }

    /// The place's worktree, its location, claimed with its branch for
    /// flume host as its one submitter, so the merge queue takes a
    /// submission from it only from flume host
    /// (a-worktree-names-its-one-submitter). It is a worktree's claim,
    /// never a claim of a hand-over in flight. A profile that offers no
    /// claim answers not offered.
    fn claim_worktree(&self, _place: &crate::PlaceRef) -> WorktreeClaimed {
        WorktreeClaimed::NotOffered
    }

    /// The claim of the place's worktree released, before flume removes
    /// the place (a-worktree-names-its-one-submitter). A profile that
    /// offers no claim answers not offered.
    fn release_worktree(&self, _place: &crate::PlaceRef) -> WorktreeReleased {
        WorktreeReleased::NotOffered
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PlaceRef;

    /// A merge queue that gives only the seam's required parts, each
    /// answering nothing it is not asked.
    struct Required;

    impl MergeQueue for Required {
        fn submit(
            &self,
            _place: &PlaceRef,
            _of: &SubmissionOf,
            _head: &SubmitHead,
            _priority: i64,
        ) -> Submitted {
            Submitted::Refused {
                reason: "not asked".into(),
            }
        }
        fn inbox(&self, _place: &PlaceRef) -> Inbox {
            Inbox::Outcomes {
                outcomes: vec![],
                passed_over: vec![],
            }
        }
        fn confirm(&self, _place: &PlaceRef, _key: &str) -> Confirmed {
            Confirmed::Confirmed
        }
        fn read_submissions(&self, _repository: &str, branches: &[&str]) -> Vec<ReadAcross> {
            branches
                .iter()
                .map(|_| SubmissionRead::None.into())
                .collect()
        }
        fn step(&self, _repository: &str, _base: &str) -> Stepped {
            Stepped::MovesOnItsOwn
        }
        fn base_lives(&self, _repository: &str, _base: &str) -> BaseLives {
            BaseLives::Unlanded
        }
        fn base_held(&self, _repository: &str, _base: &str) -> BaseRevision {
            BaseRevision::Unlanded
        }
        fn copies(&self, _repository: &str) -> CopiesRead {
            CopiesRead::Read { copies: vec![] }
        }
        fn open(&self, _repository: &str, _branch: &str, _base: &str) -> BranchOpened {
            BranchOpened::Refused {
                reason: "not asked".into(),
            }
        }
        fn close(&self, _repository: &str, _branch: &str, _into: &str) -> BranchClosed {
            BranchClosed::Gone
        }
        fn forecast(&self, _repository: &str, _branch: &str, _base: &str) -> Forecast {
            Forecast::CouldNotRead {
                reason: "not asked".into(),
            }
        }
        fn checks(&self, _place: &PlaceRef) -> String {
            "checks".into()
        }
    }

    #[test]
    fn a_merge_queue_that_keeps_the_seams_default_reads_no_entry() {
        match Required.read_entry("r1", "main", "1205") {
            SubmissionRead::CouldNotRead { reason } => {
                assert!(reason.contains("#1205 of main"), "{reason}");
                assert!(
                    reason.contains("cannot read an entry by its id"),
                    "{reason}"
                );
            }
            other => panic!("the seam's default read {other:?}"),
        }
        match Required.read_take("r1", "train/x", "main", "1206") {
            SubmissionRead::CouldNotRead { reason } => {
                assert!(reason.contains("#1206 of main into train/x"), "{reason}");
            }
            other => panic!("the seam's default read the take {other:?}"),
        }
    }

    #[test]
    fn a_merge_queue_that_keeps_the_seams_default_withdraws_nothing() {
        match Required.withdraw("r1", "main", "1205") {
            Withdrawal::Refused { reason } => {
                assert!(reason.contains("#1205 of main"), "{reason}");
                assert!(reason.contains("cannot withdraw"), "{reason}");
            }
            other => panic!("the seam's default answered {other:?}"),
        }
    }

    #[test]
    fn a_merge_queue_that_keeps_the_seams_default_reads_no_request() {
        let place = PlaceRef {
            repository: "r1".into(),
            location: "/places/fix--one".into(),
            branch: "fix/one".into(),
            base: "main".into(),
            drive: crate::local_drive(),
        };
        match Required.read_request(&place, "56") {
            RequestRead::CouldNotRead { reason } => {
                assert!(reason.contains("request 56"), "{reason}");
                assert!(reason.contains("reads no request"), "{reason}");
            }
            other => panic!("the seam's default read {other:?}"),
        }
    }

    #[test]
    fn a_merge_queue_names_no_refresh_unless_its_profile_does() {
        let place = PlaceRef {
            repository: "r1".into(),
            location: "/places/fix--one".into(),
            branch: "fix/one".into(),
            base: "main".into(),
            drive: crate::local_drive(),
        };
        assert_eq!(Required.refresh(&place), None, "its profile names none");
    }
}
