//! The store seam's answers, and the host's own documents it keeps
//! beside the places' held state.

use crate::{AccountMove, HeldDocument, HeldState, MoveOn, PlaceId, Revision, Seconds, SentNote};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A place's held state, joined with flume's store, with the version its
/// document was read at.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Versioned {
    pub version: u64,
    pub state: HeldState,
}

/// A place's held document as the store seam reads it, with the version
/// it was read at: no held state until it is joined with flume's store
/// (a-read-document-gives-no-fact-of-flumes-store-before-its-join).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeldRead {
    pub version: u64,
    pub document: HeldDocument,
}

/// write: done at a new version, or refused because the place's version
/// moved, or because a first write found held state already.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Written {
    Written { version: u64 },
    Moved,
}

/// The store seam, kept once for the host. It holds nothing in a
/// repository's content, and every flume process on the host reaches the
/// same store
/// (flume-keeps-its-held-state-on-its-host-outside-every-repository).
pub trait Store: Send + Sync {
    /// The place's held document and the version it was read at.
    fn read(&self, place: &crate::PlaceId) -> Option<HeldRead>;

    /// Every place's held document.
    fn read_every(&self) -> Vec<HeldRead>;

    /// The place's next held state, kept as its document, all or nothing,
    /// only if its held state is still at `at`; `at` none is a new place's
    /// first write, which succeeds only if it has none. `next` none removes
    /// the held state and the place's folder
    /// (flume-keeps-only-the-live-state-of-its-places).
    fn write(&self, place: &crate::PlaceId, at: Option<u64>, next: Option<&HeldState>) -> Written;

    /// The place's own folder beside its held state, for what its stages
    /// write for flume
    /// (a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it).
    fn folder(&self, place: &crate::PlaceId) -> String;

    /// Every line of `made.jsonl` in the place's own folder, in order and
    /// as written, where a stage's run records what it made
    /// (a-stage-records-what-it-makes-and-flume-carries-it-as-written);
    /// none when the file is absent. The lines go with the folder.
    fn made(&self, place: &crate::PlaceId) -> Vec<String>;

    /// The file at `path`, an absolute path under the place's own folder,
    /// holding `text` whole: written beside and renamed over, readable by
    /// the host's user alone, so writing it again is the same act
    /// (every-act-of-flume-is-safe-to-repeat). Or why it could not be
    /// written. It goes with the folder.
    fn write_file(&self, place: &crate::PlaceId, path: &str, text: &str) -> Result<(), String>;

    /// The file at `path`, an absolute path under the place's own folder,
    /// written holding `text` whole only where no file stands there,
    /// readable by the host's user alone: none once written, and the text
    /// that stands where a file does, writing nothing; or why it could not
    /// be written, a path outside the folder among it
    /// (a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it,
    /// every-act-of-flume-is-safe-to-repeat). Two writers of one path never
    /// both write. It goes with the folder.
    fn create_file(
        &self,
        place: &crate::PlaceId,
        path: &str,
        text: &str,
    ) -> Result<Option<String>, String>;

    /// The text of the file at `path`, an absolute path under the place's
    /// own folder, as it stands; none where the file is absent, cannot be
    /// read as text, or the path lies outside the folder. It reads what a
    /// command stage's run wrote there
    /// (a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it).
    fn read_file(&self, place: &crate::PlaceId, path: &str) -> Option<String>;

    /// The host's own document under `key` and the version it was read
    /// at; none when there is none.
    fn read_host(&self, key: &HostKey) -> Option<HostVersioned>;

    /// The version the host's own document under `key` stands at, none
    /// when there is none, read without the document, so a reader that
    /// holds the document at that version need not read it again.
    fn host_version(&self, key: &HostKey) -> Option<u64> {
        self.read_host(key).map(|read| read.version)
    }

    /// The host's next document under `key`, whole, only if it is still
    /// at `at`; `at` none is a first write, which succeeds only if there
    /// is none. `next` none removes it.
    fn write_host(&self, key: &HostKey, at: Option<u64>, next: Option<&HostDocument>) -> Written;
}

/// A document of the host's own, by what it is of: an account of a pool,
/// an intent by its digest, the host's watch, one for the host, the notes
/// or the live controls of a drive, one of each for each drive, or a kept
/// branch by its repository and branch. The host keeps no document of
/// deliveries: each is an event of the store of
/// its drive
/// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(tag = "of", rename_all = "snake_case")]
pub enum HostKey {
    Account {
        pool: String,
        account: String,
    },
    Intent {
        digest: String,
    },
    Watch,
    /// The notes of the drive `drive`, by its id
    /// (flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work).
    Notes {
        drive: String,
    },
    /// The live controls of the drive `drive` on this host, by its id
    /// (a-paused-stream-starts-no-agent-and-a-draining-stream-takes-no-place).
    Controls {
        drive: String,
    },
    /// The branch `branch` of the clone at `repository`, the folder as the
    /// place names it, that a tidy kept, kept on the host whose clone holds
    /// it and apart from every drive
    /// (one-live-place-for-each-repository-kind-and-name,
    /// a-hosts-own-bookkeeping-stays-apart-from-every-drive).
    Kept {
        repository: String,
        branch: String,
    },
}

impl std::fmt::Display for HostKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HostKey::Account { pool, account } => write!(f, "account {pool}/{account}"),
            HostKey::Intent { digest } => write!(f, "intent {digest}"),
            HostKey::Watch => write!(f, "the host's watch"),
            HostKey::Notes { drive } => write!(f, "the notes of the drive {drive}"),
            HostKey::Controls { drive } => write!(f, "the live controls of the drive {drive}"),
            HostKey::Kept { repository, branch } => {
                write!(f, "the kept branch `{branch}` of `{repository}`")
            }
        }
    }
}

/// A host's own document with the version it was read at.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostVersioned {
    pub version: u64,
    pub document: HostDocument,
}

/// A host's own document: an account's spent time and reading, an
/// intent's affinity, the host's watch, a drive's notes, a drive's live
/// controls, or a kept branch's record.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "of", rename_all = "snake_case")]
pub enum HostDocument {
    Account(AccountDocument),
    Intent(Affinity),
    Watch(Watched),
    Notes(DriveNotes),
    Controls(DriveControls),
    Kept(KeptBranch),
}

/// The record of a branch that a place's tidy kept, because it holds a
/// change its base lacks: the place's kind and name, the place, the
/// branch's head when it was kept, and when, by the host's clock. A later
/// launch of the same repository, kind and name takes the branch up by
/// naming its head, and the record goes with the take-up or with a tidy
/// that removes the branch. It is a fact of the host whose clone holds the
/// branch, so it never syncs
/// (one-live-place-for-each-repository-kind-and-name,
/// a-hosts-own-bookkeeping-stays-apart-from-every-drive).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeptBranch {
    pub kind: String,
    pub name: String,
    pub place: PlaceId,
    pub head: Revision,
    pub kept_at: Seconds,
}

/// A drive's live controls on this host, a document of the host's own: for
/// each stream, its marks for the drive's places, and each control of a
/// stream that this host did and whose answer the store does not hold yet,
/// with its words. flume host does a stream's control by one
/// compare-and-set write of it that sets the mark and records the control
/// together, so a control recorded is done
/// (a-paused-stream-starts-no-agent-and-a-draining-stream-takes-no-place,
/// flume-host-does-each-live-control-once-and-its-record-decides-the-answer).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DriveControls {
    /// Each stream's marks, by the stream's name. A stream with neither
    /// mark is not written.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub streams: BTreeMap<String, StreamMarks>,
    /// Each control of a stream that this host did, in the order done, let
    /// go of once the store holds this host's answer of it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub done: Vec<ControlDone>,
}

impl DriveControls {
    /// The marks of the stream `stream`, none where it holds neither.
    pub fn marks(&self, stream: &str) -> Option<&StreamMarks> {
        self.streams.get(stream)
    }

    /// The control that pauses the stream `stream`, where one does.
    pub fn paused(&self, stream: &str) -> Option<&ControlMark> {
        self.marks(stream).and_then(|marks| marks.paused.as_ref())
    }

    /// The control that drains the stream `stream`, where one does.
    pub fn draining(&self, stream: &str) -> Option<&ControlMark> {
        self.marks(stream).and_then(|marks| marks.draining.as_ref())
    }

    /// The record of the control `id`, where this host did it.
    pub fn done_of(&self, id: &str) -> Option<&ControlDone> {
        self.done.iter().find(|done| done.id == id)
    }
}

/// A stream's marks for a drive's places: the control that paused it and
/// the control that drains it, each none where none does
/// (a-paused-stream-starts-no-agent-and-a-draining-stream-takes-no-place).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StreamMarks {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paused: Option<ControlMark>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub draining: Option<ControlMark>,
}

impl StreamMarks {
    /// Whether the stream holds neither mark.
    pub fn is_empty(&self) -> bool {
        self.paused.is_none() && self.draining.is_none()
    }
}

/// A mark of a stream: the id of the live control that set it, and when
/// flume host did that control, by the host's clock.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControlMark {
    pub control: String,
    pub at: Seconds,
}

/// A live control that flume host did, by its id, with the words of what
/// it did. The act writes it in the write that changes what the control
/// asks; it is answered done with these words, and never done again
/// (flume-host-does-each-live-control-once-and-its-record-decides-the-answer).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControlDone {
    pub id: String,
    pub words: String,
}

/// A drive's notes, a document of the host's own: each origin a place of
/// the host's named on the drive, kept after the place is tidied; the
/// host's read of the person's sends through each claims profile those
/// origins name; and each launch owed or refused for the notes a send
/// holds on what a kept origin proposed. Only the host that ran a place
/// keeps its origin, so only that host launches its kind again
/// (flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DriveNotes {
    /// Each origin kept, by the origin as its claims profile named it.
    #[serde(default)]
    pub origins: BTreeMap<String, OriginKept>,
    /// The read of the sends through each claims profile, by its name.
    #[serde(default)]
    pub reads: BTreeMap<String, NotesRead>,
    /// Each launch owed or refused, in the order its send was read.
    #[serde(default)]
    pub launches: Vec<NotesLaunch>,
}

/// An origin kept on the host with what launching its place's kind again
/// needs, as the place's launch fixed it
/// (flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OriginKept {
    /// The claims profile that named the origin, as the repository's
    /// binding named it.
    pub profile: String,
    /// The repository's folder on the host.
    pub repository: String,
    /// The repository's address, `<owner>/<name>`, as the place's launch
    /// read it, none where its clone had no forge origin: with the new
    /// place's name and base, it finds that place in flume's store once
    /// its document is gone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// The place that named it.
    pub place: PlaceId,
    /// The source of the place's kind, and its name, with no version: a
    /// launch names the kind again as `<source>/<name>`, so it resolves at
    /// its base's revision then.
    pub source: String,
    pub kind: String,
    /// The file of the declaration the place's launch carried; none where
    /// it carried none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declaration: Option<String>,
    /// The place's name, and its stem, the name less the `-notes-<entry>`
    /// of a place launched for notes.
    pub name: String,
    pub stem: String,
    pub base: String,
    pub stream: String,
    pub priority: i64,
    #[serde(default)]
    pub recipients: Vec<String>,
    /// The intent the place's launch named; none where it named none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intent: Option<String>,
    /// When the place was launched, by the host's clock.
    pub launched_at: Seconds,
}

/// The host's read of the person's sends through one claims profile: the
/// last entry it read to, its position, none before a read first ran; the
/// words of the last read that could not run, none once a read ran; and
/// when it last read
/// (flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work,
/// a-reader-keeps-its-own-position).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotesRead {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unread: Option<String>,
    pub read_at: Seconds,
}

/// A launch owed for the notes one send holds on what one kept origin
/// proposed: the send's entry, person and time, the earlier origin, the
/// new place's name, the notes in the order written, and the refusal's
/// words once the launch was refused, which hold it from being launched
/// again
/// (flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotesLaunch {
    pub entry: u64,
    pub person: String,
    pub at: Seconds,
    pub origin: String,
    pub name: String,
    pub notes: Vec<SentNote>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused: Option<String>,
}

/// The newest settle a caller asked as its watch: when it began by the
/// host's clock, the bound it stated, the command running it and when it
/// ended. A caller keeps watch while that settle runs, and until twice
/// its bound after it ended, or after it began where its command died
/// with no end or a document written before names no command. A host that
/// holds none has no watch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Watched {
    pub began: Seconds,
    pub bound: Seconds,
    /// The command running the watch's settle, as held state names a
    /// launch's making; none in a document written before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    /// When the watch's settle ended, none while it runs and in a
    /// document written before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended: Option<Seconds>,
}

impl Watched {
    /// Whether the watch is kept at `now`: while its settle runs, its
    /// command living by `alive` and no end held, and otherwise until
    /// [`Watched::lapses`].
    pub fn kept(&self, now: Seconds, alive: impl Fn(&str) -> bool) -> bool {
        self.lapses(alive).is_none_or(|lapses| now < lapses)
    }

    /// When the watch lapses: twice its bound after its settle ended, or
    /// after it began when its command died with no end or none is
    /// named; none while its settle runs.
    pub fn lapses(&self, alive: impl Fn(&str) -> bool) -> Option<Seconds> {
        let twice = self.bound.saturating_mul(2);
        match (self.ended, &self.by) {
            (Some(ended), _) => Some(ended.saturating_add(twice)),
            (None, Some(by)) if alive(by) => None,
            (None, _) => Some(self.began.saturating_add(twice)),
        }
    }
}

/// An account's own document: the time it is spent until, none when it
/// is not spent, its keys at the document's top as an earlier release
/// wrote them; and its reading under `reading`, none when no session
/// flume started has reported its windows
/// (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).
/// A document an earlier release wrote reads as spent with no reading;
/// one with a reading and no spent time reads with none.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountDocument {
    #[serde(flatten)]
    pub spent: Option<AccountSpent>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reading: Option<crate::AccountReading>,
}

/// An account spent until a time by the host's clock, with the words its
/// agent's record gave, when flume recorded it, whether flume read no
/// reset in the words or the account's reading, so the time is an hour
/// after flume recorded it, whether an agent that started while an
/// earlier pause stood marked it again, so no reading ends it before its
/// time, and the window of the account's reading whose reset the time is,
/// where flume read none in the words; each false or none in a document
/// written before
/// (a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another,
/// a-held-seat-takes-no-start-before-the-reset-its-reading-names).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountSpent {
    pub until: Seconds,
    pub words: Option<String>,
    pub recorded_at: Seconds,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unread: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub again: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window: Option<String>,
}

/// An intent's affinity: the stream its agents keep to, the pool and
/// account they keep to for each program they run, each move it made
/// between accounts, and when its last place went, none while a place of
/// it stands
/// (an-intents-agents-keep-to-one-account-for-each-program-while-it-is-usable).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Affinity {
    pub stream: String,
    /// For each program the intent's agents run, as its accounts name
    /// it, the account the first of them on that program started on, as
    /// moved since.
    #[serde(default)]
    pub accounts: BTreeMap<String, AffinityAccount>,
    pub moves: Vec<AccountMove>,
    pub gone: Option<Seconds>,
    /// The one account a document written before an intent kept one
    /// per program holds, and its pool; read and never written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pool: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// The program the intent's last agent ran, which a stage whose layers
    /// name no program keeps to while that program can run it; none while
    /// no start with a pool has run, and in a document written before
    /// (an-intents-agents-keep-to-one-account-for-each-program-while-it-is-usable).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last: Option<String>,
}

/// The account an intent's agents on one program keep to, and its pool.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AffinityAccount {
    pub pool: String,
    pub account: String,
}

impl Affinity {
    /// Whether the affinity for `program` once left `account`.
    pub fn left(&self, program: &str, account: &str) -> bool {
        self.moves.iter().any(|moved| {
            moved.from == account
                && matches!(&moved.on, MoveOn::Intent { program: Some(moved) } if moved == program)
        })
    }
}

/// The name of the file in a place's own folder that a stage's run
/// records what it made in, one line per thing.
pub const MADE: &str = "made.jsonl";
