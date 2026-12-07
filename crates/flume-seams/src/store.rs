//! The store seam's answers, and the host's own documents it keeps
//! beside the places' held state.

use crate::{AccountMove, HeldDocument, HeldState, MoveOn, Seconds};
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
/// an intent by its digest, the host's watch, one for the host, or the
/// host's deliveries, one for the host.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(tag = "of", rename_all = "snake_case")]
pub enum HostKey {
    Account { pool: String, account: String },
    Intent { digest: String },
    Watch,
    Deliveries,
}

impl std::fmt::Display for HostKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HostKey::Account { pool, account } => write!(f, "account {pool}/{account}"),
            HostKey::Intent { digest } => write!(f, "intent {digest}"),
            HostKey::Watch => write!(f, "the host's watch"),
            HostKey::Deliveries => write!(f, "the host's deliveries"),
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
/// intent's affinity, the host's watch, or the host's deliveries.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "of", rename_all = "snake_case")]
pub enum HostDocument {
    Account(AccountDocument),
    Intent(Affinity),
    Watch(Watched),
    Deliveries(Deliveries),
}

/// The host's deliveries: every one of weir's delivery records for the
/// ends of the host's places and the messages to its roles' addresses, in
/// the order added, and beside them each claim of a delivery being
/// handed, written whole by compare-and-set
/// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Deliveries {
    pub records: Vec<DeliveryRecord>,
    /// Each delivery claimed for a recipient before it is handed, none in
    /// a document written before. A claim is flume's own, spelled as no
    /// weir record, and weir's pack passes over it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub claims: Vec<DeliveryClaim>,
}

/// A delivery claimed for a recipient before it is handed: the
/// delivery's key, the recipient, when it was claimed, whether its send is
/// still unanswered, and, where a start of a role's run claimed it for its
/// prompt, that start's identity. A claim holds its delivery out of every
/// later batch to its recipient, so two settles hand it once. It goes once
/// its hand-over is added or its send refused.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeliveryClaim {
    pub key: String,
    pub recipient: String,
    pub at: Seconds,
    /// True from the claim until the send is answered; a claim a settle
    /// ended mid-send leaves sending is recorded by no other settle, since
    /// the terminal may have typed it, and its delivery waits for the
    /// recipient's inbox, a wait or its session's start.
    pub sending: bool,
    /// The start of a role's run whose prompt carries the delivery, read
    /// received before its hand-over is added.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<String>,
}

/// One of weir's delivery records, written as the object weir's
/// `json::write` spells it and read back through weir's `json::read`, a
/// refusal naming weir's field: flume spells no field of it
/// (weir-delivery-alone-spells-a-deliverys-records).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeliveryRecord(pub weir_delivery::Record);

impl From<weir_delivery::Record> for DeliveryRecord {
    fn from(record: weir_delivery::Record) -> Self {
        DeliveryRecord(record)
    }
}

impl Serialize for DeliveryRecord {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let spelled = weir_delivery::json::write(&self.0);
        let raw =
            serde_json::value::RawValue::from_string(spelled).map_err(serde::ser::Error::custom)?;
        raw.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for DeliveryRecord {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let object = serde_json::Value::deserialize(deserializer)?;
        weir_delivery::json::read(&object.to_string())
            .map(DeliveryRecord)
            .map_err(|refused| serde::de::Error::custom(format!("a delivery record {refused}")))
    }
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
/// agent's record gave, when flume recorded it, and whether flume read no
/// reset in the words, so the time is an hour after flume recorded it;
/// false in a document written before
/// (a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountSpent {
    pub until: Seconds,
    pub words: Option<String>,
    pub recorded_at: Seconds,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unread: bool,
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
