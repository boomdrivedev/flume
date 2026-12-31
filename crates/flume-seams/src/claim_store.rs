//! The claim store seam: the store of claims a stage proposes to. It says
//! whether it serves a repository, gives the variables of an agent whose
//! claims carry an origin, reads the person's round on an origin once,
//! reads the person's sends of notes after a reader's position, withdraws
//! a version for the agent that proposed it, reads an intent with the claims accepted
//! under it, gives the kinds of claims its store keeps, and names the files
//! that move with its store
//! (a-stage-that-proposes-waits-on-the-persons-round-in-boom,
//! a-reader-keeps-its-own-position,
//! the-author-of-a-proposal-withdraws-it,
//! an-agent-that-works-for-an-intent-starts-from-it-and-asks-for-it-again).
//! A repository binds it by the `claims` key of its `[profiles]` table, as
//! it binds its merge queue. A stage that proposes reaches it, and a place
//! that serves a named intent
//! (each-seam-is-bound-by-naming-one-profile-and-none-is-guessed). It is
//! apart from the claims of the hand-overs in flight, which flume host
//! holds (flume-host-holds-the-claims-of-hand-overs-in-flight).

use crate::Seconds;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// The store of claims a repository's stages propose to. Each call
/// answers at once and waits for nothing, as the merge queue's submit
/// holds no wait (the-merge-queue-seam-submits-and-reads-and-holds-no-wait).
pub trait ClaimStore: Send + Sync {
    /// The name of the plugin that the store gives an agent's program, none
    /// by default
    /// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
    fn plugin(&self) -> Option<&str> {
        None
    }

    /// Whether the store serves the repository at `repository` on the drive
    /// `drive`, or its words where it does not
    /// (a-places-drive-is-the-one-its-launch-names).
    fn serves(&self, repository: &str, drive: &str) -> Result<(), String>;

    /// The variables of an agent whose claims carry the correlation id `id`,
    /// by which the store writes it on each version that the agent proposes,
    /// and takes no origin of an elaboration beside it. None for an older
    /// store, which knows no such id, and for one that cannot be asked, since
    /// a store that takes the id takes an origin alone too. A store is asked
    /// with nothing written
    /// (a-version-carries-the-correlation-id-of-the-place-that-proposed-it).
    fn variables(&self, id: &str) -> BTreeMap<String, String>;

    /// The origin by which an agent of a place whose claims carry the id
    /// `id` names a version in an older store, for the repository at
    /// `repository` on the drive `drive`. None where the store does not serve
    /// that repository, so no version of it has one; or the words of a store
    /// that could not be asked.
    fn origin(&self, repository: &str, drive: &str, id: &str) -> Result<Option<String>, String>;

    /// The person's round on what one place proposed, read once on the drive
    /// `drive`, with no wait on its end: the versions of `correlation`, where
    /// one is given and the store takes one, and those of `origin`, which a
    /// place that began under an older store named. An `origin` that is the id
    /// itself names none
    /// (a-persons-round-on-a-batch-ends-in-accept-send-back-or-drop).
    fn round(&self, origin: &str, correlation: Option<&str>, drive: &str) -> RoundRead;

    /// The person's round on `version` alone, a `<name>@<version>` as a round
    /// names it, or on the newer draft that took its place, read once on the drive
    /// `drive` with no wait on its end. It gives the act that closed a version
    /// also while others of the version's origin wait.
    fn round_on(&self, version: &str, drive: &str) -> RoundRead;

    /// The entry of the store's log on the drive `drive` that proposed
    /// `version`, a `<name>@<version>` as a round names it, or the words of
    /// a read that could not run
    /// (a-deliverable-counts-only-when-made-since-its-stages-last-ask).
    fn proposed_in(&self, version: &str, drive: &str) -> Result<u64, String>;

    /// Withdraws `version`, a `<name>@<version>` as a round names it, on
    /// the drive `drive`, with `reason`, in the name of the agent that
    /// proposed it. A version that waits on nobody, and one that a person
    /// proposed, stay as they are, so a repeat withdraws nothing twice
    /// (the-author-of-a-proposal-withdraws-it).
    fn withdraw(&self, version: &str, drive: &str, reason: &str) -> VersionWithdrawal;

    /// Whether a person wrote a note on `version`, a `<name>@<version>` as a
    /// round names it, on the drive `drive`, sent or not, or the words of a
    /// read that could not run. A store that keeps no such notes to read says
    /// that one did, so what a person may have written on is left alone.
    fn noted(&self, version: &str, drive: &str) -> Result<bool, String>;

    /// Each send of the person's notes on the drive `drive` after the
    /// entry `after` of the store's log, the oldest first, with the
    /// store's last entry, read once with no wait. The store keeps no
    /// position for any reader: the reader keeps the last entry as its
    /// next `after` (a-reader-keeps-its-own-position).
    fn sends(&self, drive: &str, after: u64) -> SendsRead;

    /// The intent named `name` on the drive `drive`, read once with no
    /// wait: its accepted words and each claim accepted under it
    /// (an-agent-that-works-for-an-intent-starts-from-it-and-asks-for-it-again).
    fn intent(&self, name: &str, drive: &str) -> IntentRead;

    /// The kinds of claims the store keeps, each once, by the names a
    /// kind's stage proposes them by.
    fn kinds(&self) -> Vec<String>;

    /// The files that change with each entry of the store's log on the drive
    /// `drive`, and with no read of it, all in one folder and the log's own
    /// first. flume host watches them, so an entry wakes what waits on the
    /// store. None by default, and then what waits is read each minute
    /// (news-from-outside-wakes-a-tool-and-decides-nothing).
    fn files(&self, _drive: &str) -> Vec<PathBuf> {
        vec![]
    }
}

/// withdrawal: what became of a version whose withdrawal was asked.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VersionWithdrawal {
    /// It is withdrawn now, in the name that proposed it.
    Withdrawn,
    /// It was accepted, rejected, superseded or withdrawn already.
    Closed,
    /// A person proposed it, so it is theirs to withdraw.
    APersons,
    /// It waits still, or its state could not be read, as these words say.
    CouldNot { reason: String },
}

/// intent: an intent as one read found it. Read gives its words, none
/// where no version of it is accepted, and each claim accepted under it as
/// `<name>@<version>`; unknown says that the store holds no intent of the
/// name; could not read gives the words of a read that did not run.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IntentRead {
    Read {
        words: Option<IntentWords>,
        claims: Vec<String>,
    },
    Unknown,
    CouldNotRead {
        reason: String,
    },
}

/// The accepted words of an intent and the version they are.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntentWords {
    pub text: String,
    pub version: String,
}

/// round: the person's round on an origin as one read found it. Waiting
/// gives each version that waits, none where no version names the origin
/// yet; ended gives what ended it and each act of it, in the order of the
/// store's log; could not read gives the words of a read that did not run
/// (a-persons-round-on-a-batch-ends-in-accept-send-back-or-drop).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoundRead {
    Waiting { versions: Vec<String> },
    Ended { end: RoundEnd, acts: Vec<RoundAct> },
    CouldNotRead { reason: String },
}

/// What ended a round: an accept, a send back with its notes, or a drop,
/// which a reject that says neither and a withdrawal by its author make
/// too (a-persons-round-on-a-batch-ends-in-accept-send-back-or-drop).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoundEnd {
    Accepted,
    SentBack,
    Dropped,
}

impl RoundEnd {
    /// The end's word, as the held state and status spell it.
    pub fn word(self) -> &'static str {
        match self {
            RoundEnd::Accepted => "accepted",
            RoundEnd::SentBack => "sent_back",
            RoundEnd::Dropped => "dropped",
        }
    }
}

/// One act of a round: the entry of the store's log that closed some of
/// its versions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoundAct {
    /// What it did, as the store words it: `accepted`, `sent_back`,
    /// `dropped`, `rejected`, `withdrawn` or `superseded`.
    pub act: String,
    /// Its entry's number in the store's log.
    pub entry: u64,
    /// The person who made it, none for an agent's, as a withdrawal is.
    pub person: Option<String>,
    /// When, by its maker's clock.
    pub at: Seconds,
    /// Its reason, where it gives one.
    pub reason: Option<String>,
    /// The versions it closed, each `<name>@<version>`.
    pub versions: Vec<String>,
    /// The notes a send back names, in the order written.
    #[serde(default)]
    pub notes: Vec<RoundNote>,
}

/// A person's note on one paragraph of a version a send back names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoundNote {
    /// The note's name.
    pub name: String,
    /// The claim whose version it is on.
    pub claim: String,
    /// The version it is on.
    pub version: String,
    /// The paragraph's number.
    pub paragraph: u64,
    /// Its words.
    pub words: String,
    /// The words selected in the paragraph, none where it is on the
    /// whole paragraph.
    pub selected: Option<SelectedWords>,
}

/// The words a note selected, between the words before and after them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectedWords {
    pub words: String,
    pub before: String,
    pub after: String,
}

/// sends: the person's sends after a reader's position as one read found
/// them. Read gives the store's last entry, which the reader keeps as its
/// next position, and each send after the position, the oldest first;
/// could not read gives the words of a read that did not run
/// (a-reader-keeps-its-own-position).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SendsRead {
    Read { last: u64, sends: Vec<NotesSent> },
    CouldNotRead { reason: String },
}

/// One send: the act by which the person sent the notes they wrote
/// outside a round, at once (a-reader-keeps-its-own-position).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotesSent {
    /// Its entry's number in the store's log.
    pub entry: u64,
    /// The person who sent it.
    pub person: String,
    /// When, by the person's clock.
    pub at: Seconds,
    /// Its notes, in the order written.
    pub notes: Vec<SentNote>,
}

/// A note of a send, on one paragraph of a version of a claim
/// (a-reader-keeps-its-own-position).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SentNote {
    /// The note's name.
    pub name: String,
    /// The claim whose version it is on.
    pub claim: String,
    /// The version it is on.
    pub version: String,
    /// The paragraph's number.
    pub paragraph: u64,
    /// Its words.
    pub words: String,
    /// The person who wrote it.
    pub person: String,
    /// The words selected in the paragraph, none where it is on the
    /// whole paragraph.
    pub selected: Option<SelectedWords>,
    /// The origin of the version it is on, as the store names origins, else
    /// the correlation id that the version carries; none where that version
    /// names neither.
    pub origin: Option<String>,
}
