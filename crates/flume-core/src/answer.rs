//! Every act's answer: one serde type, written as JSON, the same through
//! every surface, that only ever gains fields
//! (each-surface-answers-from-one-core-in-one-form-that-only-gains-fields).
//! A refusal is an answer of the same form.

use flume_seams::*;
pub use flume_seams::{Act, WaitingOn, Waits};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The session that a retry left as it started its stage anew: the stage, the
/// id of the session where its program's record gives one, and whether its
/// resume waited for room, else it slept. Its transcript is kept.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionLeft {
    pub stage: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    pub waited_for_room: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(clippy::large_enum_variant)] // One answer lives at a time.
pub enum Answer {
    /// Status of one place or every place, and of the host.
    Status {
        places: Vec<PlaceStatus>,
        #[serde(default)]
        host: HostStatus,
        /// Each repository the caller named, its binding, its merge queue
        /// and the kinds flume would run there; none where it named none.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        repositories: Vec<crate::RepositoryStatus>,
    },
    /// A launch's place, once its first stage is started or
    /// waiting (a-launch-answers-without-waiting-on-an-agent).
    Launched { place: PlaceStatus },
    /// An ask of a launch whose id a place has already, which started
    /// nothing: the id, the place's id in the store of its drive, its
    /// launch, its end or null, its status or null where this host holds it
    /// no more, the names of the fields in which the ask differs from the
    /// launch, and whether the brief could be compared, which only a held
    /// place has
    /// (every-act-of-flume-is-safe-to-repeat).
    AlreadyLaunched {
        launch_id: String,
        place: String,
        drive: String,
        launch: LaunchFacts,
        end: Option<EndedFacts>,
        status: Option<PlaceStatus>,
        mismatched_fields: Vec<String>,
        brief_compared: bool,
    },
    /// The exact prompt a stage would be sent, and the standing prompt its
    /// agent would start with: none where no layer is there, and where the
    /// program has no way to take one, so the prompt begins with it.
    Prompt {
        place: PlaceId,
        stage: String,
        text: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        standing: Option<String>,
    },
    /// What one start of a stage was given ([`crate::StartGiven`]).
    Given(crate::StartGiven),
    /// The intent that a place serves: its name; its words, with where they
    /// came from and the version the claims store gave them at, none where
    /// nobody gives any; and each claim accepted under it now, as
    /// `<name>@<version>`, or why the claims cannot be given
    /// (an-agent-that-works-for-an-intent-starts-from-it-and-asks-for-it-again).
    Intent {
        place: PlaceId,
        name: String,
        words: Option<GivenText>,
        claims: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        claims_unread: Option<String>,
    },
    /// A caller's or an agent's act taken on a place; a message recorded at
    /// the address of the place's agent with the key that confirms it.
    Acted {
        act: Act,
        place: PlaceId,
        status: Option<PlaceStatus>,
        tidy: Option<Tidied>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        key: Option<String>,
        /// The session of a sleeping conversation that a retry left, none
        /// where it left none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        left: Option<SessionLeft>,
    },
    /// The places a settle read, and what its tidies did.
    Settled { places: Vec<PlaceId>, tidy: Tidied },
    /// What a tidy removed and kept.
    Tidied { tidy: Tidied },
    /// The stop check's words, or none where the agent may go quiet
    /// (the-stop-check-sends-back-an-agent-that-would-go-quiet-with-nothing-done-and-nothing-said).
    StopCheck { words: Option<String> },
    /// An act refused, naming why.
    Refused { refusal: Refusal },
    /// A relay of a place's live agent's terminal, ended by its caller's
    /// close or its terminal gone: the place, the agent relayed by its
    /// identity, and which ended it
    /// (a-relay-carries-a-persons-screen-and-keys-and-keeps-nothing).
    Relayed {
        place: PlaceId,
        agent: String,
        ended: crate::RelayEnded,
    },
    /// A wait by place: the end of the stage's current start or of the
    /// submission it answers, handed to the recipient by this wait, and
    /// confirmed by it when the wait confirms on receipt, or answered as
    /// a read of one the recipient confirmed. No end when the wait was
    /// still waiting when its timeout passed
    /// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
    Waited {
        place: PlaceId,
        recipient: String,
        end: Option<EndStatus>,
        /// This wait handed the end over; false for a read.
        delivered: bool,
        /// Where the wait confirms on receipt, the end's delivery key
        /// where it handed the end over and left it owed, since a
        /// delivery owed to the recipient before it was not given; none
        /// otherwise
        /// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        left_owed: Vec<String>,
    },
    /// Every end pending for the recipient, of every place on the host,
    /// tidied places kept for their ends among them, each handed to it by
    /// the inbox and confirmed where the inbox confirms on receipt, and
    /// every place that waits on its caller and on this recipient, which
    /// marks nothing
    /// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
    Inbox {
        recipient: String,
        ends: Vec<Collected>,
        #[serde(default)]
        waiting: Vec<WaitingPlace>,
        /// Every message pending at the recipient, in the order recorded,
        /// each handed to it by the inbox; none where the inbox names a
        /// place
        /// (a-roles-deliveries-wait-at-its-address-and-reach-its-session-as-one-batch).
        #[serde(default)]
        messages: Vec<CollectedMessage>,
        /// Where the inbox confirms on receipt, the key of each delivery
        /// it gave and left owed, in the order of their numbers: each
        /// past a delivery owed to the recipient that it did not give;
        /// none otherwise
        /// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        left_owed: Vec<String>,
        /// Each delivery the inbox read and could not hand over, with why:
        /// given in neither `ends` nor `messages`, and owed still; left out
        /// where there is none
        /// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        not_handed: Vec<NotHanded>,
        /// Each store the inbox could not read, with why, so more may be
        /// owed to the recipient than it gives; left out where it read
        /// every store
        /// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        cannot_read: Vec<StoreUnread>,
    },
    /// A read past a reader's own position in a drive's store, `flume
    /// inbox --after`: the drive, every delivery of its store naming the
    /// reader whose number lies past `after`, in order, and the number of
    /// the store's last event read, for the reader to save with the drive;
    /// it records nothing
    /// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position,
    /// a-reader-keeps-its-own-position).
    ReadAfter {
        recipient: String,
        drive: String,
        after: u64,
        deliveries: Vec<DeliveryRead>,
        last: u64,
    },
    /// A read of launches and ends past a reader's own position in a
    /// drive's store, `flume launches`: the drive, each `PlaceLaunched` and
    /// `PlaceEnded` of every writer that its store's settled order holds
    /// past `after`, in that order, and the number of the last event read,
    /// or `after` where it read none, for the reader to save with the
    /// drive; it records nothing (a-reader-keeps-its-own-position).
    Launches {
        drive: String,
        after: u64,
        launches: Vec<LaunchRead>,
        last: u64,
    },
    /// A request to merge a base place's branch, asked or taken back by
    /// `flume merge`: the drive whose store holds it, and the request with
    /// its statuses, none yet where the store waits for the cloud's
    /// confirmation or a later run does the request
    /// (a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live).
    Merge {
        drive: String,
        request: MergeRequestFacts,
    },
    /// Each delivery key a recipient confirmed, with whether it moved the
    /// recipient's position and when, and the position after the call in
    /// the store of the last key, with its drive and when it moved there;
    /// none where the recipient holds none there
    /// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
    Confirmed {
        recipient: String,
        confirmed: Vec<KeyConfirmed>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        position: Option<Position>,
    },
    /// A wake of a role's address: its run launched, or the run that
    /// stands for it, live or waiting, and nothing made
    /// (a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares).
    Woken {
        address: String,
        woke: Woke,
        place: PlaceStatus,
    },
    /// A wake of a role's address the host's configuration gives a
    /// standing agent: nothing made, where the address lives, read at the
    /// ask, and each end pending for it
    /// (a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares).
    Held {
        address: String,
        standing: StandingStatus,
        pending: Vec<PendingEnd>,
    },
    /// A message to a role's address: its delivery's key, the address,
    /// what the act found of it, the run that stands for it where one
    /// does, and why its run was not woken where it was not
    /// (a-roles-deliveries-wait-at-its-address-and-reach-its-session-as-one-batch).
    Messaged {
        key: String,
        address: String,
        found: Found,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        run: Option<PlaceId>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        why: Option<String>,
    },
    /// `flume kinds lock`'s act: the lock it wrote, each kind it recorded
    /// at its content's hash, and each it removed
    /// (nothing-from-outside-runs-unlocked).
    Locked {
        lock_file: String,
        recorded: Vec<LockedKind>,
        removed: Vec<String>,
    },
    /// `flume kinds check`'s act: the identity of each kind that a working
    /// copy declares, each read with no fault
    /// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
    Checked { kinds: Vec<String> },
    /// Each place's line asked alone, of the place named or of every
    /// place on the host, read from its held state, the change at its
    /// head and its live agent's asking mark alone
    /// (status-reads-each-fact-where-it-lives-and-changes-nothing).
    Lines { lines: Vec<PlaceLine> },
    /// A stream's session shown in its view at a person's asking, and
    /// nothing flume holds changed
    /// (a-person-opens-a-streams-session-by-its-name-and-the-window-is-the-persons).
    Opened(StreamOpened),
    /// Every place on the host and every stream it declares, a line each,
    /// read from what flume keeps and each stream's terminal once
    /// (flumes-list-answers-at-once-from-the-held-state).
    List {
        places: Vec<Listed>,
        streams: Vec<StreamListed>,
    },
    /// The host attached to a cloud by an attach code: the host's id, its
    /// account, the cloud's origin, each drive the cloud gave and the file
    /// the attachment was written to; never the code. Beside them the name
    /// that the computer goes by, and the id of the host that the account
    /// still holds under that name, the one that this computer was before a
    /// new key, none where flume knows of none
    /// (a-host-is-named-once-at-its-first-attach)
    /// (flume-host-attach-takes-json-and-exits-0-1-or-2;
    /// flume-host-attach-writes-only-host-toml).
    Attached {
        host: String,
        account: String,
        cloud: String,
        drives: Vec<AttachedDrive>,
        file: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        same_name: Option<String>,
    },
    /// The host's clone of a repository, its folder, the copies the host's
    /// fetcher keeps of it and when it was last fetched, read with no call
    /// to a remote; a repository the host keeps no clone of is an answer
    /// too (flume-hosts-clone-is-the-hosts-one-clone-of-a-repository,
    /// a-rule-two-tools-apply-has-one-owner).
    #[serde(rename = "clone")]
    CloneRead(CloneStatus),
}

/// A drive a host attached to serves: its id, and its name where the cloud
/// gave one, as the host seam gives each attached drive.
pub use flume_seams::AttachedDrive;

/// A place's line in the list and its parts: `<kind>--<name>`, the stage
/// its line names, its state in its line's words, whom it waits on and
/// what keeps it, a part it has none of left out; `line` joins them by `
/// · `. None of a place's long words is among them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Listed {
    pub place: PlaceId,
    pub repository: String,
    /// `<kind>--<name>`.
    pub name: String,
    /// The title that its launch gave, as given, which `line` does not hold;
    /// none where it gave none
    /// (flume-lands-a-place-under-its-title-and-its-kinds-type).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// `<kind>@<version>`.
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stage: Option<String>,
    pub state: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waits_on: Option<WaitsOn>,
    /// What keeps a place whose work is over, in a word
    /// (flume-removes-only-places-it-made-once-their-work-is-over-and-nothing-holds-them).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kept: Option<String>,
    pub line: String,
}

/// Whom a waiting place waits on: its caller for a move of the caller's,
/// the host for room, the merge queue for its submission's outcome, or,
/// for a base place, the places on its branch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WaitsOn {
    Caller,
    Host,
    /// A process runs the conversation its waiting stage's start would
    /// carry, or flume could not read whether one does.
    Session,
    MergeQueue,
    /// A base place whose branch a place is live on, which lands there
    /// before the base place is submitted; never stalled for it
    /// (a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live).
    Places,
}

impl WaitsOn {
    /// Whom the place waits on as its line says it.
    pub fn words(self) -> &'static str {
        match self {
            WaitsOn::Caller => "waits on its caller",
            WaitsOn::Host => "waits on the host",
            WaitsOn::Session => "waits on its session",
            WaitsOn::MergeQueue => "waits on the merge queue",
            WaitsOn::Places => "waits on the places on its branch",
        }
    }
}

/// A stream's line in the list and its parts: the stream, its session as
/// an open resolves it, its multiplexer with where it came from, whether
/// its session runs, or why no terminal was asked, and each other session
/// it names for a kind or a stage with whether it runs; `line` joins them
/// by ` · `.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StreamListed {
    pub stream: String,
    pub session: SessionHeld,
    pub multiplexer: ProfileHeld,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runs: Option<SessionRuns>,
    /// Why no runs was asked: the stream's multiplexer names no profile
    /// flume carries.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uncarried: Option<String>,
    /// Each session the stream names for a kind or a stage but its own,
    /// by name, read in the one runs its own is.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sessions: Vec<SessionListed>,
    pub line: String,
}

/// A session a stream names for a kind or a stage, on the stream's line
/// in the list, with whether it runs, none where no terminal was asked.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionListed {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runs: Option<SessionRuns>,
}

/// What an open showed: the stream whose session it is, its multiplexer,
/// the session shown, its view, the title and the terminal app of a
/// window, each with where it came from, the kinds and stages the stream
/// names the session for, the command the window runs by its variables'
/// names, and what the window did.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StreamOpened {
    pub stream: String,
    pub multiplexer: ProfileHeld,
    pub session: SessionHeld,
    /// The kinds and stages the stream names the session for, each with
    /// its layer; none where it names it for none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub named: Option<NamedSession>,
    pub view: ViewHeld,
    /// None for the app's view, whose app titles its own window.
    #[serde(default)]
    pub title: Option<TitleHeld>,
    /// None for the app's view.
    #[serde(default)]
    pub terminal_app: Option<ProfileHeld>,
    /// None for the app's view.
    #[serde(default)]
    pub command: Option<ViewCommandStatus>,
    pub window: WindowOutcome,
}

/// The command a window runs to show a stream's session, by its program,
/// its arguments and its variables' names, never their values.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewCommandStatus {
    pub program: String,
    pub arguments: Vec<String>,
    #[serde(default)]
    pub environment: Vec<String>,
}

/// What showing a stream's session did.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WindowOutcome {
    /// The terminal app opened a window.
    Opened,
    /// No window: the line for a person to run.
    Printed { line: String },
    /// The multiplexer's own app showed the session.
    App,
}

/// A kind `flume kinds lock` recorded: its identity and its content's
/// hash.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LockedKind {
    pub kind: String,
    pub hash: String,
}

/// A delivery key confirmed: whether this call moved the recipient's
/// position to it, and when. When the key lay at or before the position,
/// it gives when the position moved there, writes nothing, and `before`
/// says so. That is how the answer read before positions, kept since an
/// answer only ever gains fields
/// (each-surface-answers-from-one-core-in-one-form-that-only-gains-fields,
/// a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyConfirmed {
    pub key: String,
    pub at: Seconds,
    pub moved: bool,
    pub before: bool,
}

/// What a wake of a role's address came to: its run launched by this
/// wake, or the run that stood, its agent live or the run waiting, for
/// room, on its caller or for another settle's launch to finish.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Woke {
    Launched,
    Live,
    Waiting,
}

/// What a message to a role's address found of it: its run launched by
/// the message, its run's agent live, its run waiting, for room, on its
/// caller or for its launch, its run not woken, with why, a standing
/// agent of its source's, the address carried to another host, or the
/// address's batch handed into its session by the act.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Found {
    Woken,
    Live,
    Waiting,
    Unwoken,
    Standing,
    Carried,
    Handed,
}

impl Answer {
    pub fn refused(reason: impl Into<String>) -> Answer {
        Answer::Refused {
            refusal: Refusal {
                reason: reason.into(),
            },
        }
    }

    /// The refusal's reason, if the act was refused.
    pub fn refusal(&self) -> Option<&str> {
        match self {
            Answer::Refused { refusal } => Some(&refusal.reason),
            _ => None,
        }
    }

    /// The exit a command gives the answer: 1 for a refusal; for a wait,
    /// 0 for a stage delivered or finished, a submission landed or a place
    /// that ended with nothing left to do, 2 for
    /// any other end, and 3 for still waiting at its timeout; 0 for every
    /// other answer.
    pub fn exit(&self) -> u8 {
        match self {
            Answer::Refused { .. } => 1,
            Answer::Waited { end: None, .. } => 3,
            Answer::Waited { end: Some(end), .. } => match &end.end.of {
                EndOf::Stage {
                    state: StageState::Delivered | StageState::Finished,
                    ..
                }
                | EndOf::Submission {
                    verdict: Verdict::Landed { .. },
                    ..
                }
                | EndOf::Nothing { .. } => 0,
                _ => 2,
            },
            _ => 0,
        }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("an answer is always written")
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Refusal {
    pub reason: String,
}

/// A text that a place's agents start with, as status names it: where its
/// launch took it from, the SHA-256 of the text in hex, and the version of
/// the intent whose words it is, where the claims store gave them
/// (status-gives-each-fact-of-each-place-with-where-it-came-from).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextStatus {
    pub from: TextFrom,
    pub digest: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

impl TextStatus {
    pub(crate) fn of(given: &GivenText) -> TextStatus {
        TextStatus {
            from: given.from,
            digest: crate::launch::sha256(&given.text),
            version: given.version.clone(),
        }
    }
}

/// Every fact of one place that status gives, each read where it lives
/// when asked
/// (status-reads-each-fact-where-it-lives-and-changes-nothing).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaceStatus {
    pub place: PlaceId,
    /// The place's id in flume's store: its trace's id, so a reader joins
    /// a place of status to the same place of the store; none where its
    /// document names no trace (a-place-is-named-in-flumes-store-by-its-trace).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub store_id: Option<String>,
    /// The drive whose store holds the place: the one its launch named
    /// where an attachment of the host named it, `local` otherwise
    /// (a-places-drive-is-the-one-its-launch-names).
    #[serde(default = "flume_seams::local_drive")]
    pub drive: String,
    pub repository: String,
    /// The repository's address, `<owner>/<name>`, as the launch read it
    /// from its clone's origin, by which the host's configuration names
    /// it; none where it had none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// The address of the place's agent, the role's for a role's place;
    /// none for a base place
    /// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_address: Option<String>,
    /// Each message at that address, in the order recorded, the confirmed
    /// among them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub messages: Vec<PendingMessage>,
    /// The origin each claim its stages that propose names, as its launch
    /// kept it, apart from the clone's git origin; none for a place whose
    /// repository binds no claims profile
    /// (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claims_origin: Option<String>,
    /// The elaboration that the place runs, and how it stands; none for a
    /// place of no elaboration
    /// (rollway-keeps-each-elaborations-life-and-the-place-that-runs-it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub elaboration: Option<ElaborationStatus>,
    /// The id that the caller gave the launch, or that of the offer it came
    /// from; none where the caller gave none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub launch_id: Option<String>,
    pub kind: String,
    pub version: u32,
    pub declared: Declared,
    /// The kind's identity as its launch read it, `acme/review@2`; none
    /// for a place whose held state keeps no `kind_from`
    /// (a-kinds-name-resolves-to-exactly-one-kind-by-its-identity).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity: Option<String>,
    /// Where the kind came from, as its launch read it
    /// (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind_from: Option<KindFrom>,
    pub name: String,
    /// The title that its launch gave, as given; none where it gave none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The subject that the place is submitted under, the first line of its
    /// landing; none for a place whose kind lands nothing, and for a base
    /// place with no title, whose landing the merge queue words
    /// (flume-lands-a-place-under-its-title-and-its-kinds-type).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    pub branch: String,
    pub base: String,
    /// Where the launch read the base's revision
    /// (a-places-base-is-read-where-its-merge-queue-lands-it-else-at-origin).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_from: Option<BaseFrom>,
    pub mark: Option<String>,
    /// The place's brief whole, as its launch kept it, the caller's and
    /// never its kind's; none where the launch gave none
    /// (the-goals-and-briefs-are-the-callers-or-the-repositorys-and-never-a-kinds).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brief: Option<String>,
    /// Where the goals that the place's agents start with came from, and
    /// their digest; none where the place has none
    /// (the-goals-and-briefs-are-the-callers-or-the-repositorys-and-never-a-kinds).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goals: Option<TextStatus>,
    /// Where the words of the place's intent came from, and their digest;
    /// none where the place has none. Words `from` the claims store are
    /// the intent's words alone, with no signals, since the store keeps
    /// none of an intent; a launch can give both
    /// (an-agent-that-works-for-an-intent-starts-from-it-and-asks-for-it-again).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intent_brief: Option<TextStatus>,
    /// The file in the place's own folder that holds its launch's
    /// parameters, which flume never reads; none where the launch gave
    /// none (a-launch-carries-parameters-that-flume-never-reads).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<String>,
    /// The rules that its launch named for the work, each as
    /// `<name>@<version>`, in the launch's order; none where it named none
    /// (a-plan-and-a-brief-name-each-rule-that-their-work-must-keep).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rules: Vec<String>,
    /// Each entry of context that a stage lists and that its next start
    /// would go on without, by its stage and its entry, with why. None is
    /// left out in silence
    /// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub context_left_out: Vec<String>,
    /// Each source that the place's stages ask, by its name: the file that
    /// sets it and the program that its name finds, so that a wrong one is
    /// seen before a start fails of it
    /// (status-gives-each-fact-of-each-place-with-where-it-came-from).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub context_sources: Vec<ContextSourceStatus>,
    pub lands: bool,
    pub phase: Phase,
    /// Each readiness step's outcome and words.
    pub readiness: Readiness,
    /// Why the place is not set up, in words that also say what its commands
    /// use, where its kind runs no agent; none for any other place
    /// (a-place-is-made-ready-only-by-its-merge-queues-equipping).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub not_set_up: Option<String>,
    pub stages: Vec<StageStatus>,
    /// The stage the place most recently started.
    pub current: Option<String>,
    pub agent: Option<AgentStatus>,
    /// The branch's head the facts below were read at
    /// (a-deliverable-counts-only-when-made-since-its-stage-started).
    pub head: Option<Revision>,
    /// Whether the current stage's deliverable exists.
    pub delivered: Option<bool>,
    /// The change's tasks and which are ticked.
    pub tasks: Option<Vec<Task>>,
    pub submission: Option<SubmissionStatus>,
    /// Each act of an agent's that flume refused
    /// (an-agent-never-submits-merges-or-pushes-and-flume-refuses-each-try).
    pub refused_acts: Vec<String>,
    /// What flume could not read, by what it is.
    pub cannot_read: Vec<String>,
    /// Each end flume asked for that the agent did not take, a make of the
    /// place that was cut off, and what a newer lease of its launch waits on.
    pub failures: Vec<String>,
    /// The recipients of the place's ends, as its launch fixed them
    /// (a-launch-carries-its-callers-settings-holds-recipients-and-mark).
    pub recipients: Vec<String>,
    /// Where the launch took them from, the answerer behind the place's
    /// stream with the source that declares it; none for a role's run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipients_from: Option<RecipientsFrom>,
    /// The move the place waits on its caller for, and since when; none
    /// where it waits on nobody
    /// (a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes).
    pub waiting_on: Option<WaitingOn>,
    /// The place waited on its caller past its bound, read so by a
    /// settle
    /// (a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes).
    #[serde(default)]
    pub stalled: bool,
    /// The take on the answer to the stop-short the place waits on, while
    /// one holds: the place then waits on no move of its caller's and is
    /// never stalled. None otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer_take: Option<AnswerTake>,
    /// The stage that waits for room while a process runs the
    /// conversation its start would carry, or flume could not read
    /// whether one does, each process as the last settle's live read it,
    /// and since when it waits; none where no stage waits so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waits_on_session: Option<SessionWait>,
    /// Since when flume host cannot reach the merge queue, for a place that
    /// waits on it; none where the place waits on anything else or on nobody,
    /// and while the merge queue is reached
    /// (each-wait-names-whom-or-what-it-waits-on).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub merge_queue_unreached_since: Option<Seconds>,
    /// The place's priority, its caller's.
    #[serde(default)]
    pub priority: i64,
    /// Where its priority came from: its launch, an offer, the place it
    /// was launched for, a role's entry, a caller's change, or a live
    /// control with its id
    /// (status-gives-each-fact-of-each-place-with-where-it-came-from).
    #[serde(default)]
    pub priority_from: PriorityHeld,
    /// The stream the place runs in, fixed at its launch, and where it
    /// came from (each-place-runs-in-one-stream-that-the-host-declares).
    pub stream: StreamHeld,
    /// The place's label as it would resolve at a start now, with where
    /// it came from, none where nothing gives one.
    #[serde(default)]
    pub label: Option<LabelHeld>,
    /// The intent the place serves, and where it came from.
    pub intent: IntentKey,
    /// Each move of a stage of the place, or of its intent at a start of
    /// the place's, between accounts, in order, the agents after it
    /// starting without the earlier account's cache.
    pub moves: Vec<MoveStatus>,
    /// Each start of the place's whose agent began without the settings
    /// its start recorded, each variable by its name alone and whether
    /// the program differed, never a value
    /// (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
    pub unsettled: Vec<UnsettledStart>,
    /// Each start of the place's that carried its stage's conversation
    /// and did not begin, with what happened: its stage started afresh
    /// after it.
    #[serde(default)]
    pub uncarried: Vec<UncarriedStart>,
    /// Each amendment of the place in the order kept, each the published
    /// form whole and nothing else
    /// (an-amendment-reaches-a-running-agent-as-a-message-at-the-end-of-its-session).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub amendments: Vec<Amendment>,
    /// For each of `amendments`, in the same order, the agents that have it,
    /// and what one that no agent has waits for.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub amendments_held: Vec<crate::amendments::AmendmentStatus>,
    /// Every end of the place, with whom it was delivered to and when,
    /// and for whom it stands pending
    /// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
    #[serde(default)]
    pub ends: Vec<EndStatus>,
    /// The role's address the place is a run of, none for any other
    /// place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    /// The clues show gives the place while it is live, with where the
    /// terminal shows them.
    #[serde(default)]
    pub clues: Option<PlaceClues>,
    /// The place's one line, made from the facts above, the same as the
    /// line asked alone.
    #[serde(default)]
    pub line: PlaceLine,
    /// Whom a live place waits on, as the list gives it, the places on
    /// its branch among them for a base place; none where it waits on
    /// nobody.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waits_on: Option<WaitsOn>,
    /// Whether the place has a worktree, given for a base place alone,
    /// which has none
    /// (a-base-place-is-a-branch-the-merge-queue-lands-on-and-nothing-more).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worktree: Option<bool>,
    /// The places being made or live whose base is a base place's branch,
    /// given for a base place alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_branch: Option<Vec<PlaceId>>,
    /// For a base place whose kind names a fix, the kind its fixes run
    /// as, as its launch resolved it, with where it came from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fix_kind: Option<FixKind>,
    /// For such a base place, how many fixes it runs before it waits on
    /// its caller: its kind's bound, or flume's default for a stage's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fix_limit: Option<u32>,
    /// For such a base place, the newest forecast a settle held of its
    /// branch, with when it was read, its head and its base's revision:
    /// clear, in conflict with its files and the entries ahead it meets,
    /// or unread with why; status forms none of its own
    /// (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forecast: Option<ForecastHeld>,
    /// For a base place, each fix flume launched for it, with its number,
    /// its place, its cause, when it was launched, the base's revision it
    /// was launched against where it holds one, and how it ended.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fixes: Vec<BaseFix>,
    /// For a place flume launched as a base place's fix, that base place,
    /// the fix's number and its cause.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fix_of: Option<FixOf>,
    /// For a place flume launched for the notes the person sent on what
    /// an earlier place proposed, that place, its origin, the send's entry,
    /// the notes' count and the stem of its name
    /// (flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes_of: Option<NotesOf>,
    /// For a place of a statechart kind, its statechart's run: its
    /// regions, counters, decisions, answers and stages; none for a
    /// simple kind's place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub statechart: Option<ChartStatus>,
    /// For a place of a statechart kind, each live session's agent, as
    /// `agent` gives a simple kind's current stage's; empty for a simple
    /// kind's place.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub agents: Vec<AgentStatus>,
    /// For a standing role's place, which has no branch, each of its
    /// checkouts, as its held state keeps it and as the place seam reads
    /// it at the ask; none for any other place.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub checkouts: Vec<CheckoutStatus>,
    /// For a base place asked a take of its base, its newest take: its
    /// number, its submission, the base's revision it took, when it was
    /// asked, and its state with the merge queue's words; none for every
    /// place asked none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub take: Option<TakeStatus>,
    /// For a base place that waits on the entries its conflict named, its
    /// wait as it holds it: what found the conflict, each entry by its id
    /// and what submitted it, the branch whose queue holds them, the
    /// base's revision tested against, the merge queue's files and words,
    /// and since when; none for every other place
    /// (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time,
    /// each-wait-on-an-agent-or-the-merge-queue-is-a-record).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contested: Option<ContestedHeld>,
    /// The copies of the place's repository that its merge queue keeps,
    /// beside its base and its head, each with its age at the ask; none
    /// where its binding names no merge queue or status reads none of its
    /// facts (a-host-fetches-only-for-an-act-even-under-load).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copies: Option<CopiesStatus>,
    /// That the merge queue's part, the submission and the copies, is as last read, with
    /// its age at the ask and why none is newer; none where it answered
    /// in time, and where nothing was read before
    /// (a-read-holds-each-change-before-its-ask-and-waits-for-no-pass).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_read: Option<LastReadStatus>,
    /// When the facts of a place whose work is over were read, in seconds
    /// since 1970: they stand as read then until something names the place.
    /// None for every other place, whose facts are read again within the
    /// minute (flume-host-answers-status-from-the-status-it-keeps).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read_at: Option<Seconds>,
}

/// A base place's newest take of its base as status gives it: its number
/// from 1, the merge queue's id of its entry, or the request the merge
/// queue answered with, none while neither is read; the base's revision
/// it took and when it was asked, none where flume read neither; and its
/// state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TakeStatus {
    pub number: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub submission: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<Revision>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked: Option<Seconds>,
    #[serde(flatten)]
    pub state: TakeState,
}

/// A take's state as status gives it: open, its landing held by the merge
/// queue with the forge's words, landed with its commit, failed, in
/// conflict with the files contested, refused or withdrawn, with the
/// merge queue's words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum TakeState {
    Open,
    Held { words: String },
    Landed { commit: Revision },
    Failed { words: String },
    Conflict { files: Vec<String>, words: String },
    Refused { words: String },
    Withdrawn,
}

impl TakeStatus {
    /// The take `take` holds, none where the place was asked none.
    pub fn of(take: &TakeHeld) -> Option<TakeStatus> {
        if take.takes == 0 && !take.asking {
            return None;
        }
        let state = match (&take.verdict, &take.held) {
            (Some(Verdict::Landed { commit, .. }), _) => TakeState::Landed {
                commit: commit.clone(),
            },
            (Some(Verdict::Failed { words }), _) => TakeState::Failed {
                words: words.clone(),
            },
            (Some(Verdict::Conflict { files, words }), _) => TakeState::Conflict {
                files: files.clone(),
                words: words.clone(),
            },
            (Some(Verdict::Refused { reason }), _) => TakeState::Refused {
                words: reason.clone(),
            },
            (Some(Verdict::Withdrawn), _) => TakeState::Withdrawn,
            (None, Some(words)) => TakeState::Held {
                words: words.clone(),
            },
            (None, None) => TakeState::Open,
        };
        Some(TakeStatus {
            number: take.takes + u32::from(take.asking),
            submission: take.id.clone(),
            request: take.request.clone(),
            revision: take.revision.clone(),
            asked: take.asked,
            state,
        })
    }
}

/// A statechart place's run as status gives it: each live region with the
/// state it holds, since when and whether it is final; its counters;
/// whether its run is over; each decision standing; each answer given
/// with whether the engine applied it; and each stage entered with its
/// entry, join, send-backs and sessions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChartStatus {
    pub regions: Vec<RegionStatus>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub counters: BTreeMap<String, u64>,
    pub over: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub decisions: Vec<DecisionHeld>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub answers: Vec<AnswerStatus>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stages: Vec<ChartStageStatus>,
}

/// A live region of a statechart place: its path, the state it holds,
/// since when, and whether that state is final.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegionStatus {
    pub region: String,
    pub state: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<Seconds>,
    #[serde(rename = "final")]
    pub is_final: bool,
}

/// An answer given a decision, with whether the engine applied it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnswerStatus {
    #[serde(flatten)]
    pub given: AnswerGiven,
    pub applied: bool,
}

/// A stage of a statechart place entered: its path, the entry its
/// sessions run, how they join, how many times it was sent back, and its
/// sessions of every entry by name, in order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChartStageStatus {
    pub stage: String,
    pub entry: u32,
    pub join: Join,
    pub send_backs: u32,
    pub sessions: Vec<String>,
}

/// A checkout of a standing role's place as status gives it: its
/// repository, its address where its clone has one, its folder under the
/// place's location, its base, the revision it stands at, when it was
/// last moved and where its base was read then, its last move not made
/// with when, the tip and why, and what the place seam reads of it at the
/// ask, its head and what it holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckoutStatus {
    pub repository: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    pub folder: String,
    pub base: String,
    pub revision: Revision,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moved_at: Option<Seconds>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_from: Option<BaseFrom>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unmoved: Option<Unmoved>,
    pub read: PlaceRead,
    /// The copies of the checkout's repository that its merge queue
    /// keeps, beside its base, each with its age at the ask; none where
    /// its binding names no merge queue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copies: Option<CopiesStatus>,
    /// That the merge queue's part, the copies, is as last read, with
    /// its age at the ask and why none is newer; none where it answered
    /// in time, and where nothing was read before
    /// (a-read-holds-each-change-before-its-ask-and-waits-for-no-pass).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_read: Option<LastReadStatus>,
}

/// The host's clone of the repository at an address, as the core reads
/// it for a caller: the address as asked, the folder the host gives for
/// it, `fetched`, when the newest answered fetch of any of its remotes
/// began, and the copies the host's fetcher keeps of the folder, each
/// with its age at the ask. Each is written, `null` where it is none: no
/// folder where the host keeps no clone, and then no copies; no
/// `fetched` where no fetch was answered or the copies could not be read
/// (a-host-fetches-only-for-an-act-even-under-load).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloneStatus {
    pub repository: String,
    pub folder: Option<String>,
    pub fetched: Option<String>,
    pub copies: Option<CopiesStatus>,
}

/// That a part of status is as flume host last read it, since the merge
/// queue, or the host's fetcher, did not answer within the status
/// answer's bound: when it was read, its `age`, the seconds from then to
/// the ask by the host's clock, and the words saying why none is newer
/// (a-read-holds-each-change-before-its-ask-and-waits-for-no-pass).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastReadStatus {
    pub at: Seconds,
    pub age: Seconds,
    pub words: String,
}

impl LastReadStatus {
    /// `read` as status gives it at the host's clock `now`.
    pub fn of(read: LastRead, now: Seconds) -> LastReadStatus {
        LastReadStatus {
            at: read.at,
            age: now.saturating_sub(read.at),
            words: read.words,
        }
    }
}

/// One remote's copy of a repository as its merge queue keeps it: when
/// the last fetch the remote answered began and ended, the words of a
/// refusal that stands, and its age, the seconds from `began` to the
/// host's clock at the ask, none where no fetch was answered
/// (a-host-fetches-only-for-an-act-even-under-load).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CopyStatus {
    pub remote: String,
    pub began: Option<String>,
    pub ended: Option<String>,
    pub refused: Option<String>,
    pub age: Option<Seconds>,
}

/// The copies of a repository that status gives beside a base, a head or
/// a binding, `{"read": [...]}`, or why its merge queue could not give
/// them, `{"could_not_read": <words>}`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CopiesStatus {
    Read(Vec<CopyStatus>),
    CouldNotRead(String),
}

impl CopiesStatus {
    /// `read` as status gives it at the host's clock `now`.
    pub fn of(read: CopiesRead, now: Seconds) -> CopiesStatus {
        match read {
            CopiesRead::Read { copies } => CopiesStatus::Read(
                copies
                    .into_iter()
                    .map(|copy| CopyStatus {
                        age: copy
                            .began
                            .as_deref()
                            .and_then(rfc3339_read)
                            .map(|began| now.saturating_sub(began)),
                        remote: copy.remote,
                        began: copy.began,
                        ended: copy.ended,
                        refused: copy.refused,
                    })
                    .collect(),
            ),
            CopiesRead::CouldNotRead { reason } => CopiesStatus::CouldNotRead(reason),
        }
    }
}

/// A stage waiting for room while a process runs the conversation its
/// start would carry: the stage, each process by its id and when it
/// started as live last read it, or what live could not read, naming a
/// variable and never a path, and since when the stage waits.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionWait {
    pub stage: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub processes: Vec<LiveProcess>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unread: Option<String>,
    pub since: Option<Seconds>,
}

/// A place's one line and its parts: `<kind>--<name>`,
/// `<kind>@<version>`, its current stage with a repeating stage's group,
/// how many times that stage started, its change's tasks ticked at the
/// head, and its state in words; `full` joins them by ` · `, a part it
/// has none of left out, and `short` is `full` less its name and kind. A
/// full line asked for a session that is not the current stage's live
/// agent ends saying so; a short one never does.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaceLine {
    pub name: String,
    pub kind: String,
    pub stage: Option<String>,
    pub run: Option<u32>,
    pub tasks: Option<String>,
    pub state: String,
    pub full: String,
    pub short: String,
    /// For a place launched for the notes the person sent on what an
    /// earlier place proposed, the words saying so, which the full line
    /// gives after its kind
    /// (flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

/// A move between accounts as status gives it: what moved, from, to, why
/// and when, and that the agents after it start without the earlier
/// account's cache.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoveStatus {
    #[serde(flatten)]
    pub moved: AccountMove,
    pub cache: Cache,
}

impl MoveStatus {
    pub fn of(moved: &AccountMove) -> MoveStatus {
        MoveStatus {
            moved: moved.clone(),
            cache: Cache::Lost,
        }
    }

    /// The move as a person reads it: a move off an account past its
    /// threshold with the window that held it and its end, and with whether
    /// the stage's conversation went with it where its agent stopped at its
    /// account's usage limit.
    pub fn words(&self) -> String {
        let moved = &self.moved;
        let MoveOn::Stage { stage } = &moved.on;
        let conversation = match moved.carried {
            Some(true) => ", its conversation with it",
            Some(false) => ", its conversation stayed behind",
            None => "",
        };
        let why = match (moved.why, &moved.window, moved.until) {
            (MoveWhy::Spent, ..) => "spent".to_string(),
            (MoveWhy::Threshold, Some(window), Some(until)) => {
                format!("past its threshold in {window} until {until}")
            }
            (MoveWhy::Threshold, ..) => "past its threshold".to_string(),
            (MoveWhy::Full, ..) => "at its bound".to_string(),
        };
        format!(
            "{stage} moved from {} to {} at {}, {} {why}{conversation}, its agents after starting without {}'s cache",
            moved.from, moved.to, moved.at, moved.from, moved.from
        )
    }
}

/// What a move between accounts did to the prompt cache its agents read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cache {
    Lost,
}

/// An end of a place as status gives it: what ended and what was read of
/// it, its key as callers name it, the answer that answered a stop-short
/// once one did, with who gave it and when, each delivery, and the
/// recipients it stands pending for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndStatus {
    #[serde(flatten)]
    pub end: EndHeld,
    /// The end's key as callers name it, by which an answer names the
    /// stop-short it answers.
    pub key: EndKey,
    pub pending_for: Vec<String>,
    /// For a stop-short's end, the time its agent was kept open for the
    /// answer until when the end was read; none where it was not kept
    /// open, and for every other end
    /// (an-agent-that-needs-an-answer-is-kept-open-for-a-time).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open_until: Option<Seconds>,
    /// The key of its delivery, `<kind>--<name>/<token>/<end key>`, by
    /// which a recipient confirms it, given only once the store of its
    /// place's drive holds it; none for an end with no recipient, one
    /// whose delivery is not recorded, one whose store cannot be read or
    /// speaks no version of deliveries, and one of a document that holds
    /// no token.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delivery: Option<String>,
    /// The drive whose store holds its delivery; none where `delivery` is
    /// none (a-places-drive-is-the-one-its-launch-names).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drive: Option<String>,
    /// Each hand-over of its delivery, to whom, when and by what, in the
    /// order added.
    #[serde(default)]
    pub deliveries: Vec<Delivery>,
    /// When its delivery expires, by the host's clock, fixed when it was
    /// recorded; none where none is recorded
    /// (a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<Seconds>,
    /// Its delivery's number in its store's settled order; none where
    /// none is given
    /// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<u64>,
    /// Each recipient that has not confirmed it, whether it is expired
    /// for it, and whether anything was ever confirmed under its name
    /// (an-answer-of-what-is-pending-says-whether-the-readers-name-is-known).
    #[serde(default)]
    pub owed: Vec<OwedTo>,
    /// Each recipient whose position passed it, and when the confirm that
    /// first moved the position there was made
    /// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
    #[serde(default)]
    pub confirmed: Vec<ConfirmedBy>,
    /// Each recipient the host names a reader with storage of its own,
    /// which keeps its own position: never owed, never expired
    /// (a-reader-keeps-its-own-position).
    #[serde(default)]
    pub own: Vec<String>,
}

impl EndStatus {
    /// The end `end` of the place `place` as status gives it, its
    /// delivery read from `owing`, the host's deliveries as one read gave
    /// them: each hand-over of it, and the recipients it stands pending
    /// for.
    pub fn of(end: &EndHeld, place: &PlaceRecord, owing: &Owing) -> EndStatus {
        // An end whose store gives no delivery of it is owed to each
        // recipient with no storage of its own, with no key
        // (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
        let delivery = end.delivery(place, owing);
        let (owed, confirmed, expires_at, own) = match delivery {
            Some(delivery) => (
                delivery.owed.clone(),
                delivery.confirmed.clone(),
                Some(delivery.expires_at),
                delivery.own.clone(),
            ),
            None => {
                let owed = end
                    .pending(place, owing)
                    .into_iter()
                    .map(|recipient| OwedTo {
                        noticed_at: None,
                        known: owing.known.contains(&recipient),
                        recipient,
                        expired: false,
                    })
                    .collect();
                let own = end
                    .recipients(&place.recipients)
                    .into_iter()
                    .filter(|recipient| owing.keeps_its_own(recipient))
                    .collect();
                (owed, vec![], None, own)
            }
        };
        EndStatus {
            end: end.clone(),
            key: end.of.end_key(),
            pending_for: owed
                .iter()
                .map(|owed: &OwedTo| owed.recipient.clone())
                .collect(),
            // Only a key a store holds is named, so a recipient never
            // confirms a key flume has not recorded.
            delivery: delivery.map(|delivery| delivery.key.clone()),
            drive: delivery.map(|delivery| delivery.drive.clone()),
            deliveries: end.handovers(place, owing),
            expires_at,
            number: delivery.map(|delivery| delivery.number),
            owed,
            confirmed,
            own,
            open_until: match &end.of {
                EndOf::Stage {
                    state: StageState::EndedShort,
                    end,
                    ..
                } => end.open_until,
                _ => None,
            },
        }
    }
}

/// An end the inbox collected: the place it is of, by its location and as
/// its agents name it, and the end whole with its deliveries, this one
/// among them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Collected {
    pub place: PlaceId,
    pub kind: String,
    pub name: String,
    pub end: EndStatus,
    /// This inbox confirmed it, as one that confirms on receipt does.
    #[serde(default)]
    pub confirmed: bool,
    /// It is expired for the recipient: pending past the host's span
    /// since it was read
    /// (a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown).
    #[serde(default)]
    pub expired: bool,
}

/// A delivery a read past a position gave: the drive whose store holds
/// it, its number in that store's settled order, its key and its message
/// as recorded, and, for an end while a document of its place stands, the
/// end whole with its place
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeliveryRead {
    pub drive: String,
    pub number: u64,
    pub key: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<EndRead>,
}

/// A launch or an end that a read of launches gave: its number in the
/// drive's store's settled order, the id of its place in that store, and
/// its event's own facts, under `launch` or `end`
/// (each-event-of-a-place-holds-its-own-facts).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaunchRead {
    pub number: u64,
    pub place: String,
    #[serde(flatten)]
    pub facts: LaunchOrEnd,
}

/// The facts of a launch's event or an end's, written under `launch` or
/// `end`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LaunchOrEnd {
    Launch(LaunchFacts),
    End(EndedFacts),
}

/// An end a read past a position gave whole: the place it is of, by its
/// location and its kind and name, the drive whose store holds its
/// delivery, and the end as status gives it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndRead {
    pub place: PlaceId,
    pub kind: String,
    pub name: String,
    pub drive: String,
    pub end: EndStatus,
}

/// A message the inbox collected: its delivery's key, the drive of the
/// store that holds it, `host` for flume's store of the host and `local`
/// for a message an earlier release recorded there, the address it waits
/// at, who sent it where its first line names one, when it was recorded,
/// its words, and whether this inbox confirmed it and it is expired for
/// the recipient
/// (a-message-to-a-roles-address-is-a-delivery-of-flumes-store-of-the-host).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollectedMessage {
    pub key: String,
    pub drive: String,
    pub address: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    pub at: Seconds,
    pub words: String,
    #[serde(default)]
    pub confirmed: bool,
    #[serde(default)]
    pub expired: bool,
}

/// A delivery an inbox read and could not hand over to its recipient: its
/// key, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotHanded {
    pub key: String,
    pub why: String,
}

/// A store of deliveries an inbox could not read: its drive, `host` for
/// flume's store of the host, or none where the drives the host serves
/// could not be read, so no store of one was; and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoreUnread {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drive: Option<String>,
    pub why: String,
}

/// An end expired for a recipient on the host, as status gives it: its
/// place, as `flume status` names it, the end's key, its delivery's key
/// and the drive whose store holds it, the recipient, whether anything was
/// ever confirmed under its name, and when it expired.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExpiredEnd {
    pub place: PlaceId,
    pub key: EndKey,
    pub delivery: String,
    pub drive: String,
    pub recipient: String,
    pub known: bool,
    pub expires_at: Seconds,
}

/// A place the inbox gives as waiting on its recipient: one that waits on
/// its caller and that the recipient is a recipient of, was named by the
/// stop-short it waits on, or was given a stall of as the answerer behind
/// its stream; given whether anything of it was delivered or not, and
/// marked nothing for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WaitingPlace {
    pub place: PlaceId,
    pub kind: String,
    pub name: String,
    pub stream: String,
    /// The first line of its brief, none where it has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brief: Option<String>,
    /// The move it waits on, since when and its words, and for an answer
    /// whether its agent is kept open for it and until when.
    pub waiting_on: WaitingOn,
    /// The stop-short the move answers, with its words, whether it needs
    /// an answer or found work, its key and the address it named; none
    /// where the move answers none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_short: Option<StopShortWaited>,
    /// Whether `flume finish` may end the stage whose question it waits on,
    /// where what stands is right as it is.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub finishes: bool,
}

/// The role a stop-short named, in the words status gives it: handed to
/// the role where the stop-short found work, whose work goes back with no
/// answer, and asking it where the stop-short needs an answer or says
/// neither
/// (a-question-for-the-caller-needs-an-answer-and-found-work-is-what-a-stage-before-settles).
pub fn to_role(needs: Option<StopKind>, role: &str) -> String {
    match needs {
        Some(StopKind::FoundWork) => format!("handed to {role}"),
        Some(StopKind::NeedsAnswer) | None => format!("asking {role}"),
    }
}

/// The host's agents running, its bound, the room left and the stages
/// waiting for room in the order they would start; a host that states no
/// bound has no room to judge and no queue
/// (how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it).
/// Each of its streams gives the same of its own.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostStatus {
    pub running: u32,
    /// Each start behind `running`, as one reading of the host's starts
    /// gave it (how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it).
    #[serde(default)]
    pub holding: Vec<HoldingStart>,
    pub bound: Option<u32>,
    pub room: Option<u32>,
    pub queue: Vec<Queued>,
    /// Each stream of the host, in the order its stages would start: the
    /// streams the configuration declares and any a live place still runs
    /// in.
    pub streams: Vec<StreamStatus>,
    /// Each pool a stream of the host takes its accounts from, by name.
    pub pools: Vec<PoolStatus>,
    /// What the terminal made and keeps for what it did not make, each
    /// named with what holds it.
    #[serde(default)]
    pub terminal_kept: Vec<String>,
    /// Each role's address an end stands pending for, and each the host's
    /// configuration gives a standing agent, with the run the
    /// configuration names for it, the run standing, why it was not
    /// woken, and where a standing agent lives.
    #[serde(default)]
    pub addresses: Vec<AddressStatus>,
    /// The watch a caller keeps over the host, with the bound it stated,
    /// or none while none is kept.
    #[serde(default = "no_watch")]
    pub watch: HostWatch,
    /// When the newest settle a caller asked as its watch began, by the
    /// host's clock; none where the host holds no watch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub watch_settled: Option<Seconds>,
    /// When that settle ended, by the host's clock; none while it runs,
    /// where its command died with no end and where the host holds no
    /// watch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub watch_ended: Option<Seconds>,
    /// When the watch lapsed, twice its bound after its newest settle
    /// ended, or after it began where its command died with no end, given
    /// while flume runs attended after one; none while a watch is kept or
    /// none was ever held.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub watch_lapsed: Option<Seconds>,
    /// Each terminal the host binds, its own first, then each stream's by
    /// the stream's name, each once: its profile, what it made and keeps
    /// for what it did not make, and its watch, none.
    #[serde(default)]
    pub terminals: Vec<TerminalStatus>,
    /// Each repository's base a live place stands on, with the count of
    /// its places show gives and where the terminal shows it.
    #[serde(default)]
    pub bases: Vec<BaseClues>,
    /// What the terminal's own configuration lacks for flume's plugin,
    /// each in the terminal profile's words; none where it lacks nothing.
    #[serde(default)]
    pub terminal_setup: Vec<String>,
    /// The host's configuration as it stands: whether its local layer was
    /// taken, every value with its layer, an account's variables by name
    /// and `<set>`, and each local key passed over with its pin
    /// (the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it).
    #[serde(default)]
    pub configuration: HostConfiguration,
    /// The name that the host goes by, and whether its attach kept it; none
    /// from a flume that gave none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub computer: Option<ComputerName>,
    /// The kinds that the host's settings take, in the words that refuse any
    /// other; none where they take every kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kinds_taken: Option<String>,
    /// Each source the host declares, by name, read when asked
    /// (a-hosts-sources-declare-where-its-packages-lie-and-holding-one-runs-nothing).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<SourceStatus>,
    /// Each end expired for a recipient on the host, of every place and
    /// every tidied document, read from one read of the host's deliveries
    /// (a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown).
    #[serde(default)]
    pub expired: Vec<ExpiredEnd>,
    /// Each message unconfirmed at the address of a place that ended, in
    /// the order recorded
    /// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub undelivered: Vec<UndeliveredMessage>,
    /// The notes of each drive the host serves whose notes keep an
    /// origin, in order of the drive's id
    /// (flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<DriveNotesStatus>,
    /// Each place of the host that does not read, so that no act of it goes
    /// on, and why.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unread_places: Vec<UnreadPlace>,
    /// Each offer of a launch that the last look at its drive left for a
    /// later one, and why.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub waiting_offers: Vec<WaitingOffer>,
}

/// The name that a host goes by
/// (a-host-is-named-once-at-its-first-attach).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComputerName {
    pub name: String,
    /// Whether a `host.toml` of the host keeps the name; false where it is
    /// the operating system's.
    pub kept: bool,
}

/// What a person checks before the host takes work, a line each: the name
/// that it goes by, and which kinds its settings take, every kind where
/// `kinds_taken` is none. An answer that names no computer is an older flume's,
/// which gives no word of it. Status and flume host's start say both.
pub fn computer_lines(computer: Option<&ComputerName>, kinds_taken: Option<&str>) -> Vec<String> {
    let name = computer.map(|ComputerName { name, kept }| {
        if *kept {
            format!("this computer's name is {name}")
        } else {
            format!("this computer's name is {name}, the system's own: its first `flume host attach` can give it another, with --name")
        }
    });
    let taken = match kinds_taken {
        Some(words) => Some(words.to_string()),
        None => computer.map(|_| format!("{} every kind", flume_seams::KINDS_TAKEN)),
    };
    name.into_iter().chain(taken).collect()
}

/// An offer of planning's that this host left for a later look.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WaitingOffer {
    pub drive: String,
    pub launch_id: String,
    pub lease: i64,
    pub reason: String,
}

/// A place that the host registers and cannot read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnreadPlace {
    /// The place's path, or its id in flume's store where the path does not
    /// read either.
    pub place: String,
    pub reason: String,
}

/// A drive's notes as status gives them: its read of the sends through
/// each claims profile, and each launch owed or refused
/// (flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DriveNotesStatus {
    pub drive: String,
    #[serde(default)]
    pub reads: Vec<NotesReadStatus>,
    #[serde(default)]
    pub launches: Vec<NotesLaunchStatus>,
}

/// A drive's read of the sends through one claims profile: its position,
/// none before a read first ran; the words of the last read that could
/// not run, none once a read ran; and when it last read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotesReadStatus {
    pub profile: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unread: Option<String>,
    pub read_at: Seconds,
}

/// A launch owed or refused for the notes of one send: the earlier place
/// whose proposals they are on and its origin, the send's entry, the new
/// place as `<kind>--<name>`, how many notes, and the refusal's words once
/// refused.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotesLaunchStatus {
    pub place: PlaceId,
    pub origin: String,
    pub entry: u64,
    pub name: String,
    pub notes: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused: Option<String>,
}

/// A source the host declares as status gives it: its name, its file, the
/// directory its packages lie in, the identity of every package that
/// directory holds, and why the file or the directory cannot be read
/// where either cannot; and its roles: the file its declaration names for
/// them, none where it names none, each address it declares, each entry
/// of it that declares nothing for its address, with why, and why the
/// roles file cannot be read where it cannot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceStatus {
    pub name: String,
    pub source_file: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kinds_dir: Option<String>,
    #[serde(default)]
    pub kinds: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cannot_read: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roles_file: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub roles: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub roles_refused: Vec<RoleRefused>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roles_cannot_read: Option<String>,
}

fn no_watch() -> HostWatch {
    HostWatch::None
}

impl Default for HostStatus {
    fn default() -> HostStatus {
        HostStatus {
            running: 0,
            holding: vec![],
            bound: None,
            room: None,
            queue: vec![],
            streams: vec![],
            pools: vec![],
            terminal_kept: vec![],
            addresses: vec![],
            watch: HostWatch::None,
            watch_settled: None,
            watch_ended: None,
            watch_lapsed: None,
            terminals: vec![],
            bases: vec![],
            terminal_setup: vec![],
            configuration: HostConfiguration::default(),
            computer: None,
            kinds_taken: None,
            sources: vec![],
            expired: vec![],
            undelivered: vec![],
            notes: vec![],
            unread_places: vec![],
            waiting_offers: vec![],
        }
    }
}

/// A repository's base as show counts it: the count of its live places
/// running, asking, waiting on their caller and stalled, that count in
/// its one line, and where the terminal shows it, in the terminal's
/// words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BaseClues {
    pub repository: String,
    pub base: String,
    pub count: BaseCount,
    pub line: String,
    pub shown_at: Option<String>,
}

/// A live place's clues as show gives them: its current stage and that
/// stage's state, the title `<stage> · <state>` its agent is shown under,
/// the name `<kind>--<name>` the agent is shown as, and where the
/// terminal shows them, in the terminal's words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaceClues {
    pub stage: String,
    pub state: String,
    pub title: String,
    pub display_agent: String,
    pub shown_at: ShownAt,
}

/// A role's address with ends pending for it, one a source gives a
/// standing agent, pending or not, or one whose run's stall reached no
/// one: the run a source declares for it, none where it declares none;
/// its run where one stands; each end pending for it; why the last settle
/// did not wake it, none for a standing address; for a standing address,
/// where it lives; for a carried one, its entry; and, where no source
/// declares anything for it, why, so it wakes nothing; and, where its run
/// stalled and its stall reached no one, its run being its own stream's
/// answerer or no role standing behind its stream, that stall, so status
/// names what no one was told; each message pending at it, and each place
/// whose work is not over that reports to it: each read at the ask.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddressStatus {
    pub address: String,
    pub role: Option<RoleStatus>,
    pub run: Option<PlaceId>,
    pub pending: Vec<PendingEnd>,
    pub unwoken: Option<String>,
    #[serde(default)]
    pub standing: Option<StandingStatus>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carried: Option<CarriedRole>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wakes_nothing: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stalled: Option<PendingEnd>,
    /// Each message pending at the address, in the order recorded.
    #[serde(default)]
    pub messages: Vec<PendingMessage>,
    /// Each place whose work is not over that names the address among its
    /// recipients.
    #[serde(default)]
    pub reporting: Vec<PlaceId>,
    /// The address's standing role's place where one stands, and since
    /// when its stage hibernates where it does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub standing_role: Option<StandingRoleStatus>,
}

/// A take on the answer to a stop-short, as status gives it: the
/// stop-short's key, and the take, who gives the answer and the key it
/// named, since when and until when it holds, the host and the command of
/// flume's that took it, the answer's words and act, whether they are
/// handed to the agent kept open and when they were last sent there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnswerTake {
    pub stop_short: EndKey,
    pub take: AnswerClaim,
}

/// A standing role's place as status gives it under its address: the
/// place, and since when its stage hibernates, none where it does not.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StandingRoleStatus {
    pub place: PlaceId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hibernating_since: Option<Seconds>,
}

/// Where a message at an address stands: before its first notice, after it
/// or once its agent read it, and once its agent confirmed it
/// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageState {
    #[default]
    Waiting,
    Noticed,
    Confirmed,
}

/// What a message that no notice covered yet waits on: the next settle;
/// the wait of the notice that stands, over at `at`; the next session of
/// its agent, as where none is live or a conversation's pane takes no
/// line; its agent's receipt of its prompt; the answer its stage waits on;
/// or, where nothing reaches its agent while it works or asks a person, or
/// a notice stands, the end of that work or that question.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageWaits {
    NextSettle,
    NextNotice { at: Seconds },
    NextSession,
    Prompt,
    Answer,
    Work,
    Question,
}

/// What ends the wait of a message at an address: its agent's confirm, and
/// nothing else, no time among it
/// (a-message-reaches-its-agent-or-waits-and-never-answers-its-question).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageWaitsUntil {
    Confirmed,
}

/// A message unconfirmed at the address of a place that ended, as status
/// of the host gives it, read from the log alone: the address, the
/// message's key, who sent it, when, its first line, whether it is
/// expired, whether its sender was told, and the command that confirms it
/// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UndeliveredMessage {
    pub address: String,
    pub key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    pub at: Seconds,
    pub line: String,
    pub expired: bool,
    pub told: bool,
    pub confirm: String,
}

/// A message at an agent's address, as status gives it: its delivery's
/// key, who sent it where its first line names one, when it was recorded,
/// its words' first line, each hand-over with its way and when, whether it
/// is expired for the address, its state and since when, when its last
/// notice was posted, when and by what its agent read it, what one that no
/// notice covered waits on, and, until its agent confirms it, that it waits
/// until then.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingMessage {
    pub key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    pub at: Seconds,
    pub line: String,
    pub handovers: Vec<Delivery>,
    pub expired: bool,
    #[serde(default)]
    pub state: MessageState,
    #[serde(default)]
    pub since: Seconds,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub noticed_at: Option<Seconds>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read: Option<Delivery>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waits: Option<MessageWaits>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waits_until: Option<MessageWaitsUntil>,
}

/// A role's run as status gives it under its address: what its source's
/// entry declares for the run, and the stream it runs in, its address's,
/// which the form gives as `role.stream` though an entry names no stream
/// of its own.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoleStatus {
    #[serde(flatten)]
    pub run: RoleRun,
    pub stream: String,
}

/// Where a role's address a standing agent holds lives, read at the ask
/// and kept by nothing: the agent's name as the terminal knows it, the
/// stream it is sought in, the session there with where that came from,
/// the profile the stream's terminal names, none where the host declares
/// no such stream, and what the terminal found.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StandingStatus {
    pub agent: String,
    pub stream: String,
    pub session: SessionHeld,
    pub terminal: Option<String>,
    pub found: StandingFound,
}

/// What the terminal found of a standing agent in its session: the one
/// agent of its name, at the session name a notice reaches it by, with
/// its state; none of that name; more than one, which takes no notice; or
/// why it could not read, the host declaring no such stream or its
/// terminal naming no profile flume carries among the reasons.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StandingFound {
    One { at: String, state: AgentState },
    None,
    Several { count: usize },
    Unread { reason: String },
}

/// An end pending for a role's address: the place it is of, its key as
/// callers name it, and what ended in a notice's words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingEnd {
    pub place: PlaceId,
    pub key: EndKey,
    pub what: String,
}

/// A stage waiting for room on the host: it waits on the host, never on
/// its caller, in its stream, held by the one reason it names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Queued {
    pub place: PlaceId,
    pub stage: String,
    pub stream: String,
    /// The label its place resolves to now, none where nothing gives one.
    #[serde(default)]
    pub label: Option<String>,
    pub priority: i64,
    pub since: Option<Seconds>,
    pub wants: RoomWanted,
}

/// The one reason that holds a stage waiting for room, the first that
/// holds in the order of
/// `status-gives-each-fact-of-each-place-with-where-it-came-from`: a
/// process that runs the conversation its start would carry, or what
/// flume could not read of whether one does, tagged `conversation`; its
/// stream's resume, a live control having paused the stream for its
/// place's drive, tagged `paused`; its stream's room, whose bound its
/// agents running have reached; its stream's room past what the stream's
/// other labels hold reserved and do not use, naming those labels, tagged
/// `kept-free`; the host's room, at the bound it names; its pool's, every account that runs its program spent,
/// past its threshold or at its own bound, with the soonest time one is
/// back, none where each is only at its bound; else its turn, with how
/// many stages ahead of it can start, tagged `turn`. The tag stays `room`
/// and every tag stays, as callers match on them
/// (each-surface-answers-from-one-core-in-one-form-that-only-gains-fields).
/// A stage whose pool holds no account of its program waits on no room:
/// it is refused.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "room", rename_all = "kebab-case")]
pub enum RoomWanted {
    Host {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        bound: Option<u32>,
    },
    Stream {
        stream: String,
        bound: u32,
    },
    /// Its stream's room, the rest held reserved for other labels; its
    /// tag, `kept-free`, kept as callers match on it
    /// (each-surface-answers-from-one-core-in-one-form-that-only-gains-fields).
    KeptFree {
        stream: String,
        labels: Vec<String>,
    },
    Pool {
        pool: String,
        until: Option<Seconds>,
    },
    /// Its stream's resume for its place's drive: a live control paused
    /// the stream for that drive's places on this host
    /// (a-paused-stream-starts-no-agent-and-a-draining-stream-takes-no-place).
    Paused {
        stream: String,
        drive: String,
        control: String,
    },
    /// The live controls of its place's drive, which this host could not
    /// read, so whether one paused the stream is not known, with why
    /// (a-document-flume-cannot-read-is-never-taken-as-absent-or-written-over).
    ControlsUnread {
        drive: String,
        why: String,
    },
    /// Its conversation: each process that live last read running it, or
    /// what live could not read, naming a variable and never a path
    /// (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
    Conversation {
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        processes: Vec<LiveProcess>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        unread: Option<String>,
    },
    /// The source of its stage's context that flume could not ask, with why.
    /// The host asks it again by itself
    /// (a-stage-that-plans-designs-or-judges-starts-with-every-rule-of-its-repository).
    Context {
        source: String,
        why: String,
        /// The file that sets the source, none where flume knows of none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        set_in: Option<String>,
    },
    /// Its turn: its room and its account are free, and `ahead` stages of
    /// other places stand before it in the order stages start and can
    /// start now; at none, the next settle starts it
    /// (how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it).
    Turn {
        ahead: u32,
    },
}

/// `items` as a person reads a list: `a`, `a and b`, `a, b and c`.
pub(crate) fn and_list(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// A command's words, which may stand on several lines, in one.
fn in_one_line(words: &str) -> String {
    words.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl RoomWanted {
    /// Which source of a stage's context could not be read, by which program
    /// and with what words, and what is done about it: what the place's
    /// caller reads. None for any other reason.
    pub fn unread(&self) -> Option<String> {
        let RoomWanted::Context {
            source,
            why,
            set_in,
        } = self
        else {
            return None;
        };
        let set = set_in.as_ref().map(|file| format!(", set in {file},"));
        Some(format!(
            "the source {source} of its context{} could not be read: {}. flume asks it again by itself, and a retry asks it at once",
            set.unwrap_or_default(),
            in_one_line(why).trim_end_matches('.')
        ))
    }

    /// `words`, which say why a stage could not start, with what its start
    /// asks another tool for now, this one, after them.
    pub(crate) fn beside(&self, words: &str) -> String {
        match self {
            RoomWanted::Context { source, why, .. } => format!("{words}. {source}: {why}"),
            _ => words.to_string(),
        }
    }

    /// What a stage's start asks another tool for now, this one, where
    /// `before` held the stage till then: a source that could not be read
    /// stays named, with why and with what is asked now.
    pub(crate) fn after(self, before: &RoomWanted) -> RoomWanted {
        match before {
            RoomWanted::Context {
                source,
                why,
                set_in,
            } => RoomWanted::Context {
                source: source.clone(),
                why: self.beside(why.trim_end_matches('.')),
                set_in: set_in.clone(),
            },
            _ => self,
        }
    }

    /// The reason as a person reads it: what holds the stage, then what
    /// of it holds it.
    pub fn words(&self) -> String {
        match self {
            RoomWanted::Conversation { processes, unread } => match (processes.as_slice(), unread) {
                ([one], _) => format!("its conversation, which process {} still runs", one.pid),
                ([], Some(unread)) => format!(
                    "its conversation, of which flume cannot read whether a process runs it: {unread}"
                ),
                ([], None) => "its conversation, which a process may still run".into(),
                (several, _) => format!(
                    "its conversation, which processes {} still run",
                    and_list(
                        &several
                            .iter()
                            .map(|process| process.pid.to_string())
                            .collect::<Vec<_>>()
                    )
                ),
            },
            RoomWanted::Context {
                source,
                why,
                set_in,
            } => {
                let set = set_in.as_ref().map(|file| format!(", set in {file},"));
                format!(
                    "the text of its context that {source}{} gives, which flume could not read: {}",
                    set.unwrap_or_default(),
                    in_one_line(why)
                )
            }
            RoomWanted::Paused {
                stream,
                drive,
                control,
            } => format!(
                "a pause, the live control {control} paused the stream {stream} for the drive {drive}'s places"
            ),
            RoomWanted::ControlsUnread { drive, why } => format!(
                "the live controls of the drive {drive}, which flume cannot read: {why}"
            ),
            RoomWanted::Stream { stream, bound } => {
                format!("room, the stream {stream} at its bound of {bound}")
            }
            RoomWanted::KeptFree { stream, labels } => format!(
                "room, the stream {stream}'s room left, held reserved for {}",
                and_list(labels)
            ),
            RoomWanted::Host { bound: Some(bound) } => {
                format!("room, the host at its bound of {bound}")
            }
            RoomWanted::Host { bound: None } => "room, the host at its bound".into(),
            RoomWanted::Pool {
                pool,
                until: Some(until),
            } => format!("an account, none of the pool {pool} usable, the soonest free at {until}"),
            RoomWanted::Pool { pool, until: None } => {
                format!("an account, none of the pool {pool} usable, each at its own bound")
            }
            RoomWanted::Turn { ahead: 0 } => {
                "its turn, no stage ahead of it, so the next settle starts it".into()
            }
            RoomWanted::Turn { ahead: 1 } => "its turn, 1 stage ahead of it can start".into(),
            RoomWanted::Turn { ahead } => format!("its turn, {ahead} stages ahead of it can start"),
        }
    }
}

/// A stream of the host: its own session, the one its agents open in
/// where neither their launch nor its word for their kind or stage names
/// one, with where it came from; each session it names for its kinds and
/// their stages, with the kinds and stages it names it for and each one's
/// layer; each fault of those tables, with the refusal it causes the
/// starts that read it; its multiplexer, view and terminal app, each with
/// where it came from, and the title a window on it carries, its priority
/// among streams, its agents running, the bound it states, none where the
/// host's alone holds it, its room, none where it states no bound, its
/// stages waiting for room in the order they would start, its labels'
/// shares, whether what they are owed is held, and why it refuses: its
/// labels' fault, its multiplexer naming a terminal profile flume does
/// not carry, or, for a terminal view, its terminal app naming a window
/// profile flume does not carry, that last also given alone, since it
/// refuses the stream's open and none of its stages, none where none
/// holds; who stands behind it; the pool its agents take their accounts
/// from, its own or the host's, none where neither names one; and the
/// threshold it states on that pool's accounts, none where it states
/// none, with each account of the pool that the stream's threshold alone
/// holds past, none where none is
/// (a-stream-may-hold-its-own-threshold-below-its-pools).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StreamStatus {
    pub name: String,
    pub session: SessionHeld,
    /// The name that the stream's terminal knows `session` by, where it is
    /// another than the session's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub known_as: Option<String>,
    #[serde(default)]
    pub sessions: Vec<NamedSession>,
    #[serde(default)]
    pub faults: Vec<TableFault>,
    pub multiplexer: ProfileHeld,
    pub view: ViewHeld,
    pub terminal_app: ProfileHeld,
    pub title: TitleHeld,
    pub priority: i64,
    /// Its agents running: the number of `starts`.
    pub running: u32,
    /// Each live start that its agents running counts, from the same read
    /// of the places' starts as the count, each with the label it started
    /// under; read as none where a status holds none
    /// (how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it,
    /// status-gives-each-fact-of-each-place-with-where-it-came-from).
    #[serde(default)]
    pub starts: Vec<StreamStart>,
    /// Each start behind the stream's `running`.
    #[serde(default)]
    pub holding: Vec<HoldingStart>,
    pub bound: Option<u32>,
    pub room: Option<u32>,
    pub queue: Vec<Queued>,
    #[serde(default)]
    pub labels: Vec<LabelStatus>,
    #[serde(default)]
    pub reserves: Reserves,
    #[serde(default)]
    pub refused: Option<String>,
    /// The terminal app's refusal alone, the last part of `refused` where
    /// it holds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view_refused: Option<String>,
    /// Who stands behind the stream as the host's sources declare it: the
    /// one role, with its source, or the roles that each declare to; none
    /// where no role does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answerer: Option<StreamAnswerer>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pool: Option<String>,
    /// Where its pool came from, its own `pool` or the host's, none where
    /// it has none
    /// (status-gives-each-fact-of-each-place-with-where-it-came-from).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pool_from: Option<PoolFrom>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub threshold: Option<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub past: Vec<AccountPast>,
    /// Each drive for which a live control paused the stream or drains
    /// it, in order of the drive's id, with each control and since when;
    /// none where no control did
    /// (a-paused-stream-starts-no-agent-and-a-draining-stream-takes-no-place).
    #[serde(default)]
    pub controls: Vec<StreamControls>,
    /// Each stage of its live places that waits to start on its caller's
    /// word, as its kind says or on its place's failed readiness, the earliest
    /// first; read as none where a status holds none. Its `queue` keeps
    /// the stages waiting for room alone, the order they would start in
    /// (status-gives-each-fact-of-each-place-with-where-it-came-from).
    #[serde(default)]
    pub waiting_on_caller: Vec<CallerWait>,
}

/// A stage of a stream's live place that waits to start on its caller's
/// word: its place, its stage, the label its place resolves to now, none
/// where nothing gives one, its place's priority, and the one reason that
/// holds it, with since when
/// (status-gives-each-fact-of-each-place-with-where-it-came-from).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallerWait {
    pub place: PlaceId,
    pub stage: String,
    #[serde(default)]
    pub label: Option<String>,
    pub priority: i64,
    pub waits: StageWait,
}

/// A live start that counts toward its stream's agents running: its
/// place, its stage, the start's number, and the label it started under,
/// none where it started under none, left out of the JSON then
/// (a-label-is-a-share-of-its-streams-agents-and-nothing-more).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StreamStart {
    pub place: PlaceId,
    pub stage: String,
    pub start: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

/// An account of a stream's pool that the stream's threshold holds past:
/// the account, the window that holds it, and when it stops holding it
/// (a-stream-may-hold-its-own-threshold-below-its-pools).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountPast {
    pub account: String,
    pub window: String,
    pub until: Seconds,
}

/// A stream's marks for one drive's places: the live control that paused
/// it and the one that drains it, each with when flume host did it, none
/// where none did.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StreamControls {
    pub drive: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paused: Option<ControlMark>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub draining: Option<ControlMark>,
}

/// The title a window on a stream's part of its terminal carries, and
/// where it came from: for the stream's own session, the stream's
/// `title`, else its name, and for a session it names for a kind or a
/// stage, that session's name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TitleHeld {
    pub title: String,
    pub from: TitleFrom,
}

/// Where a window's title came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TitleFrom {
    Stream,
    StreamName,
    /// The name of a session the stream names for a kind or a stage.
    Session,
}

/// A terminal the host binds: the profile a stream takes it by, none for
/// the host's own where no profile flume carries is it, what it made and
/// keeps for what it did not make, each named with what holds it, and its
/// watch, none since no terminal keeps one or settles; nothing of a
/// terminal decides the host's watch (no-terminal-settles-a-place).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TerminalStatus {
    pub profile: Option<String>,
    pub kept: Vec<String>,
    pub watch: HostWatch,
}

/// A start that holds room, behind a count of agents running: its place,
/// its stage, its identity, its stage's state, delivered and never begun
/// among them, its stream, the label and the account it runs under, none
/// where it runs under none, and its observation, whole where status gave
/// its place's agent so. A start holds room from when it takes it until
/// its agent exits, whatever its close
/// (a-start-holds-room-only-while-its-agent-lives,
/// how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HoldingStart {
    pub place: PlaceId,
    pub stage: String,
    pub identity: String,
    pub state: StageState,
    pub stream: String,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub account: Option<HoldingAccount>,
    pub observation: Observation,
}

/// The account a start runs under: its pool and its name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HoldingAccount {
    pub pool: String,
    pub name: String,
}

/// A label of a stream: the stream's agents it is owed, those of them it
/// holds reserved, its agents running, each counted by the label it
/// started under, and its stages waiting for room. `reserve` and
/// `keep_free` give the same numbers as `owed` and `reserved`, under the
/// names a label's table gave before, kept since the form only ever gains
/// fields
/// (each-surface-answers-from-one-core-in-one-form-that-only-gains-fields).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LabelStatus {
    pub name: String,
    #[serde(default)]
    pub owed: u32,
    #[serde(default)]
    pub reserved: u32,
    pub reserve: u32,
    pub keep_free: u32,
    pub running: u32,
    /// Each start behind the label's `running`.
    #[serde(default)]
    pub holding: Vec<HoldingStart>,
    pub waiting: u32,
}

/// Whether what a stream's labels are owed is held: held where it states
/// a bound, passed over where it states none, and none where it gives no
/// label a share.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reserves {
    Held,
    PassedOver,
    #[default]
    None,
}

/// A pool of the host: its strategy, its threshold, 100 where it states
/// none, and its accounts in order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PoolStatus {
    pub name: String,
    pub strategy: Strategy,
    #[serde(default = "threshold")]
    pub threshold: u32,
    pub accounts: Vec<AccountStatus>,
}

/// The threshold of a pool that states none
/// (an-account-past-its-threshold-takes-no-new-start).
fn threshold() -> u32 {
    crate::THRESHOLD
}

/// An account of a pool: the program it runs, flume's agents running on
/// it, its own bound, none where it states none, the time it is spent
/// until, none where it is not spent or a reading ended its pause, and,
/// where that time is an hour on because flume read no reset in its
/// agent's words or its reading, those words, or, where it is the reset
/// of its reading's window because flume read none in its words, that
/// window and those words
/// (a-held-seat-takes-no-start-before-the-reset-its-reading-names), its
/// reading or why it has none, why the
/// host's reading its `usage` names was not read, none where it names
/// none or it was read, and what holds it past its threshold, none where
/// nothing does
/// (an-account-past-its-threshold-takes-no-new-start,
/// a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another,
/// an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started);
/// and its configuration home, the value of the
/// variable its program's profile names in its environment, read against
/// the host user's login environment as a start reads it, none where the
/// profile names none or the environment gives none or an empty one, or,
/// where the login environment lacks a variable the value names, none and
/// why, naming the variables and no value
/// (status-names-each-accounts-configuration-home). The home is the one
/// value of its environment and the one path it gives.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountStatus {
    pub name: String,
    pub program: String,
    pub running: u32,
    /// Each start behind the account's `running`.
    #[serde(default)]
    pub holding: Vec<HoldingStart>,
    pub bound: Option<u32>,
    pub spent_until: Option<Seconds>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spent_unread: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spent_window: Option<SpentWindow>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reading: Option<ReadingStatus>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage_unread: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub past: Option<Past>,
    #[serde(default)]
    pub home: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub home_unread: Option<String>,
}

/// An account's reading as status gives it: when it was read, its age in
/// seconds at the host's clock, the agent whose start's program reported
/// it, by its identity, and its session, none where its record named
/// none, or, where it is the host's own reading, no agent and `host`,
/// whether it is fresh at the host's clock, and each of its windows; or
/// why it has none, in words that name no path
/// (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ReadingStatus {
    Read {
        read_at: Seconds,
        #[serde(default)]
        age: Seconds,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        agent: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        session: Option<String>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        host: bool,
        fresh: bool,
        windows: Vec<WindowStatus>,
    },
    Unread {
        unread: String,
    },
}

/// A window of an account's reading as status gives it: its name, how
/// much of it is used now, in hundredths of a percent and a percentage in
/// the JSON form, none where its reset has passed, when it resets, none
/// where the reading gives none, whether that reset has passed at the
/// host's clock with no reading since, given only where it has, and
/// whether it holds the account past its threshold
/// (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowStatus {
    pub name: String,
    #[serde(with = "as_percentage")]
    pub used: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resets_at: Option<Seconds>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reset: bool,
    pub past: bool,
}

/// What holds an account spent where its agent's words named no reset:
/// the window of its reading whose reset the spent time is, and the words
/// (a-held-seat-takes-no-start-before-the-reset-its-reading-names).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpentWindow {
    pub window: String,
    pub words: String,
}

/// What holds an account past its threshold: the window, and when it
/// stops holding it, its reset, or, where it names none, when the reading
/// stops being fresh; the account takes no start before then
/// (an-account-past-its-threshold-takes-no-new-start).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Past {
    pub window: String,
    pub until: Seconds,
}

/// Hundredths of a percent as a percentage, a whole number where it is
/// one, as a reading's file writes it.
pub fn percentage(hundredths: u32) -> String {
    match hundredths % 100 {
        0 => (hundredths / 100).to_string(),
        _ => format!("{}", f64::from(hundredths) / 100.0),
    }
}

/// Hundredths of a percent given as a percentage in the JSON form, a
/// whole number where it is one.
mod as_percentage {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(hundredths: &u32, serializer: S) -> Result<S::Ok, S::Error> {
        match hundredths % 100 {
            0 => serializer.serialize_u32(hundredths / 100),
            _ => serializer.serialize_f64(f64::from(*hundredths) / 100.0),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u32, D::Error> {
        let percent = f64::deserialize(deserializer)?;
        if !(0.0..=100.0).contains(&percent) {
            return Err(serde::de::Error::custom(format!(
                "{percent} is not a percentage from 0 to 100"
            )));
        }
        Ok((percent * 100.0).round() as u32)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageStatus {
    pub name: String,
    pub state: StageState,
    /// How many times the stage has started.
    pub starts: u32,
    /// How it ended, with what it delivered or the agent's words.
    pub end: Option<StageEnd>,
    /// The part a refused stage could not fill
    /// (a-prompt-is-filled-whole-and-never-sent-with-a-blank).
    pub refused_part: Option<String>,
    /// The setting a stage was refused at its start for, with its layer.
    #[serde(default)]
    pub refused_setting: Option<String>,
    pub conversation: bool,
    /// For a repeating stage, the task group its current repetition works
    /// on, or the one its next would take, read from the change at the
    /// head when status is asked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<GroupStatus>,
    /// Each answer the stage's current start took in its session, in the
    /// order it took them, each with the question it answered.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub answers: Vec<SessionAnswer>,
    /// Whether flume hibernates the stage, as its kind says or as the talk of
    /// an open elaboration; false, written by no field,
    /// where it does not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hibernates: bool,
    /// For a stage that flume hibernates, its current start's
    /// `hibernate_after` as written, with the layer it came from, flume's
    /// own hour named `default`; none before its first start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hibernate_after: Option<Given>,
    /// Its current start's hibernation: since when, why, `idle`, `caller`
    /// or `kept_open`, and the account it ran under; none where it has
    /// not hibernated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hibernated: Option<HibernationHeld>,
    /// Each resume of its current start, in order: when, by what,
    /// `caller`, `message` or `answer`, its agent's identity, the words
    /// it was given and whether it carried its conversation or why not.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub resumes: Vec<ResumeHeld>,
    /// For a stage that waits on the person's round, its agent hibernated,
    /// the round: its place's origin, each version that waits as the last
    /// read gave it, since when the stage waits, and the words of the last
    /// read that could not run until a read runs; none for any other stage
    /// (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub round: Option<RoundStatus>,
    /// For a stage that waits to start, the one reason that holds it,
    /// with since when; none for any other stage
    /// (status-gives-each-fact-of-each-place-with-where-it-came-from).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waits: Option<StageWait>,
}

/// A source of context as its repository, or its host, sets it: the file that
/// sets it, by which layer, the command it runs with the file that its
/// program's name finds in the login environment, or the text file it reads,
/// and the file of the host's source of the same name that it stands over
/// (status-gives-each-fact-of-each-place-with-where-it-came-from).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextSourceStatus {
    pub name: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub run: Vec<String>,
    /// None where the name finds no program, or the source runs none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    pub from: Layer,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub set_in: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub over: Option<String>,
}

/// The one reason that holds a stage that waits to start, tagged `on`: its
/// caller, whose retry its kind has it wait for, with words that say so; its
/// place's readiness, which failed and waits on its caller's retry, with
/// the step that failed and its words, as `waiting_on` words it; its context,
/// a source of which could not be read, with which source and why; or the
/// host, with the reason its entry in the host's queue gives, the same as
/// that entry; each with since when the stage waits
/// (status-gives-each-fact-of-each-place-with-where-it-came-from,
/// a-stage-or-submission-on-hold-runs-only-on-a-retry-that-names-it,
/// a-failed-readiness-holds-the-first-stage-unless-its-kind-goes-on).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "on", rename_all = "snake_case")]
pub enum StageWait {
    Caller {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        words: Option<String>,
        since: Option<Seconds>,
    },
    Readiness {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        words: Option<String>,
        since: Option<Seconds>,
    },
    Context {
        words: String,
        since: Option<Seconds>,
    },
    Host {
        wants: RoomWanted,
        since: Option<Seconds>,
    },
}

impl StageWait {
    /// Since when the stage waits.
    pub fn since(&self) -> Option<Seconds> {
        match self {
            StageWait::Caller { since, .. }
            | StageWait::Readiness { since, .. }
            | StageWait::Context { since, .. }
            | StageWait::Host { since, .. } => *since,
        }
    }
}

/// The elaboration that a place runs, as status gives it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElaborationStatus {
    pub id: String,
    pub stands: ElaborationStands,
    /// Since when it stands so, none while its agent works and where flume
    /// does not know it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<Seconds>,
    /// The versions that wait on the person.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub waiting: Vec<String>,
    /// Each answer that its agent was not told of yet, which its next words
    /// begin with.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub untold: Vec<RoundAct>,
    /// The versions that were sent back with notes that its agent, quiet now,
    /// did not answer.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unanswered: Vec<String>,
    /// Why the last read of its rounds could not run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unread: Option<String>,
    /// Who closed it, none where nobody gave a name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed_by: Option<String>,
    /// Each stage that the close passed over, since it talks or delivers
    /// claims and nobody is there to answer it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub passed_over: Vec<String>,
    /// What the close still owes the claim store.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owed: Option<String>,
}

impl ElaborationStatus {
    /// How it stands, in words
    /// (an-elaboration-stays-open-until-it-is-closed).
    pub fn words(&self) -> String {
        let since = |words: &str| match self.since {
            Some(since) => format!("{words} since {}", rfc3339_of(since)),
            None => words.to_string(),
        };
        match self.stands {
            ElaborationStands::Works => "its agent works".into(),
            ElaborationStands::Waits => "waits on the person".into(),
            ElaborationStands::Idle if !self.unanswered.is_empty() => {
                format!("{}, your notes aren't answered", since("open and idle"))
            }
            ElaborationStands::Idle => since("open and idle"),
            ElaborationStands::Closed => match &self.closed_by {
                Some(by) => format!("closed by {by}"),
                None => "closed".into(),
            },
        }
    }
}

/// How an elaboration stands in its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ElaborationStands {
    /// An agent of it works.
    Works,
    /// It waits on the person: a version waits for their round, or a question
    /// for their answer.
    Waits,
    /// It is open, and nothing of it works or waits.
    Idle,
    /// It was closed.
    Closed,
}

/// The person's round a stage waits on, as status gives it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoundStatus {
    pub origin: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub waiting: Vec<String>,
    pub since: Seconds,
    /// When the round was answered, where the stage stands idle since.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended: Option<Seconds>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unread: Option<String>,
}

/// An answer a stage's start took in its session: the stop-short's words
/// it answered, whole, and the answer's words, the act it came by, when
/// flume took it and when it was sent and received there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionAnswer {
    pub question: Option<String>,
    #[serde(flatten)]
    pub answer: AnswerHeld,
}

impl StageStatus {
    /// The stage as a person reads it: its name, and a repeating stage's
    /// group's place among the change's groups, `code 3/7`.
    pub fn label(&self) -> String {
        label(&self.name, self.group.as_ref())
    }
}

/// A stage's name, and for a repeating stage its group's place among the
/// change's groups, `code 3/7`.
pub fn label(stage: &str, group: Option<&GroupStatus>) -> String {
    match group {
        Some(group) => format!("{stage} {}/{}", group.place, group.of),
        None => stage.to_string(),
    }
}

/// A repeating stage's task group as status gives it: its place among the
/// change's groups at the head, counted from one, how many groups the
/// change holds there, and its number and title.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupStatus {
    pub place: usize,
    pub of: usize,
    #[serde(default)]
    pub number: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
}

/// A task of an agent's own work as status gives it: its `id`, its
/// `description`, `since` when it began by the host's clock, and `running`,
/// how long it had run when status read the place, each of the last three
/// none where its profile gives none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnTaskStatus {
    pub id: String,
    pub description: Option<String>,
    pub since: Option<Seconds>,
    pub running: Option<Seconds>,
}

/// The current stage's agent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentStatus {
    pub identity: String,
    pub stage: String,
    pub program: String,
    pub settings: AgentSettings,
    /// The account it runs under, and whether its conversation or the
    /// strategy chose it, as its start recorded; none where it runs under
    /// no account.
    pub account: Option<AccountHeld>,
    pub state: AgentState,
    /// Whether the agent said it started under its start's identity.
    #[serde(default = "unknown")]
    pub started: Reading,
    pub asking: Reading,
    pub own_work: Reading,
    /// Each task of its own work that runs, as its profile names it, with
    /// how long it had run when status read the place; none where its
    /// profile names none or its own work does not run
    /// (the-stop-check-sends-back-an-agent-that-would-go-quiet-with-nothing-done-and-nothing-said).
    #[serde(default)]
    pub own_tasks: Vec<OwnTaskStatus>,
    /// Working past its stage's limit.
    pub past_limit: bool,
    /// While the start is starting, what the terminal shows of the agent.
    #[serde(default)]
    pub screen: Option<String>,
    /// The dialog the agent's program shows a person before it takes its
    /// prompt, which flume does not answer, in its words as the terminal
    /// shows them: the place waits on a person to answer it in the
    /// agent's terminal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dialog: Option<String>,
    /// The command a person runs in the place to start the agent, where
    /// the terminal printed it.
    #[serde(default)]
    pub printed: Option<String>,
    /// The agent's last words as its own record holds them, a failed
    /// turn's reason among them.
    #[serde(default)]
    pub last_words: Option<String>,
    /// What the agent's own record says of its start that no reading
    /// answers, a plugin of another version than flume's among it.
    #[serde(default)]
    pub notes: Vec<String>,
    /// Its mode as its start passed it, none where no layer gave one; the
    /// mode as written and its layer are its settings'.
    #[serde(default)]
    pub mode: Option<ModeStatus>,
    /// For the agent of a start after its stage's agent stopped at its
    /// account's usage limit, that start's number and whether this agent
    /// carries its conversation, or why not, naming a variable and never
    /// a path; none for any other.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conversation: Option<Conversation>,
    /// The session the agent opened in, with where it came from; none for
    /// an agent opened beside a pane.
    #[serde(default)]
    pub session: Option<SessionHeld>,
    /// The terminal the agent opened in, with where it came from; none is
    /// the host's.
    #[serde(default)]
    pub terminal: Option<ProfileHeld>,
    /// The stream the agent opened in, its start's, which a live control's
    /// move of its place leaves it in; none is its place's stream
    /// (each-stream-runs-its-agents-in-its-own-terminal-and-an-agent-stays-where-it-opened).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stream: Option<String>,
    /// For the agent of a conversation's stage read lost, one the
    /// terminal brought back in its last start's pane, that flume left it
    /// there, sent nothing; written only where it did
    /// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub left_in_pane: bool,
    /// Its program's own settings beyond the keys its settings give: how
    /// its profile passed them, that they were not read back, and each
    /// file a layer named for its program; none where no layer gave its
    /// program an entry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own: Option<OwnStatus>,
    /// Its effort as its start passed it, with its layer, and the
    /// account's variable that outranks it; none where no layer gave one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effort: Option<EffortStatus>,
    /// Its model as its start passed it, with its layer and the program
    /// whose table entry it took; none where no layer gave one
    /// (status-gives-each-fact-of-each-place-with-where-it-came-from).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<ModelStatus>,
    /// What its session was started with, as its start recorded it: each
    /// thing with the layer that named it, and what was named and not got,
    /// or that it holds its person's own setup; none for a start that
    /// recorded nothing of it, as an older flume's
    /// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_contents: Option<Held>,
    /// Each part of the agent seam its program's profile does not build,
    /// in the parts' order, with how flume reads it; none where its profile
    /// builds every part or no profile binds its program
    /// (flume-runs-every-program-its-terminal-can-start-under-a-profile).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub degraded: Vec<DegradedPart>,
    /// Why the host, which holds its starts in scopes, could hold this
    /// start in none, so the agent runs in its terminal's cgroup, which a
    /// memory kill shares; none where its hold made a scope or the host
    /// makes none (a-memory-kill-ends-only-the-work-it-kills-in).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unscoped: Option<String>,
    /// The one observation of the agent, read whole as status asks it:
    /// coming up, living with what it does and said, unknown with why, or
    /// exited with how (one-observation-says-whether-a-starts-agent-lives).
    #[serde(default = "Observation::lives")]
    pub observation: Observation,
    /// flume's record of the agent where it differs from the observation
    /// by its kind or why, with when a settle wrote it, which the next
    /// settle writes again; none where it does not
    /// (flumes-record-of-an-agent-follows-what-it-reads-of-the-agent-now).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recorded: Option<Observed>,
    /// Since when the record holds the observation, for an agent observed
    /// unknown that the record holds so; none otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<Seconds>,
    /// Since when a settle read the agent of the start, closed never
    /// begun, not quiet, so it holds room past its close, while the
    /// start's record holds no exit; none otherwise
    /// (a-start-holds-room-only-while-its-agent-lives).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outlives_since: Option<Seconds>,
}

/// An agent's model at its start: `name`, as its layer wrote it, a table
/// of programs as written; `layer`, the first of the eight that gave it;
/// `entry`, the program whose entry of a table it took, none for a name
/// given whole; and `passed`, the name its command passed, as written
/// (a-model-and-an-effort-are-the-programs-own-words-passed-as-written).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelStatus {
    pub name: String,
    pub layer: Layer,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry: Option<String>,
    pub passed: String,
}

/// A part of the agent seam an agent's profile does not build: the part,
/// by its word, and how flume reads it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DegradedPart {
    pub part: Part,
    pub read: String,
}

/// An agent's effort at its start: `word`, as its layer wrote it, a table
/// of programs as written, and `layer`, the first of the eight that gave
/// it; `entry`, the program whose entry of a table it took, none for a
/// word given whole; `passed`, the value its profile passed, which takes its program's words as written;
/// `read_back`, whether its program read it back, which no profile does;
/// and `outranked_by`, the variable its program reads over the effort
/// where the agent's account's environment names it, by its name and
/// never its value, none otherwise
/// (a-model-and-an-effort-are-the-programs-own-words-passed-as-written).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EffortStatus {
    pub word: String,
    pub layer: Layer,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry: Option<String>,
    pub passed: String,
    pub read_back: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outranked_by: Option<String>,
}

/// An agent's own settings at its start beyond their keys: `passed`, its
/// command's arguments naming the files it lists, none where it passed no
/// key; `read_back`, whether its program read them back, which no release
/// does; and `files`, each file a layer named for its program, most
/// specific first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnStatus {
    pub passed: Option<String>,
    pub read_back: bool,
    #[serde(default)]
    pub files: Vec<OwnFileStatus>,
}

/// A file a layer named for an agent's program: its layer, its path as
/// written and as read, and each key its program's profile reserves left
/// out of it, unread, with the setting or the account that owns it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnFileStatus {
    pub layer: Layer,
    pub written: String,
    pub read: String,
    #[serde(default)]
    pub left_out: Vec<Reserved>,
}

/// An agent's mode at its start: `passed`, the value its profile passed,
/// as the start's record holds it; `entry`, the program whose entry of a
/// table of programs it took, none for one of flume's four given whole;
/// and `read_back`, whether its profile reads back the mode its program
/// began in, so its start was compared with it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModeStatus {
    pub passed: String,
    pub entry: Option<String>,
    pub read_back: bool,
}

/// The settings an agent started with, each value as its layer wrote it,
/// each variable its account gave by its name alone, its value
/// [`flume_seams::SET`], and where each came from
/// (an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentSettings {
    #[serde(flatten)]
    pub settings: Settings,
    pub env: BTreeMap<String, String>,
    /// Each setting's layer and value as written, by `program`, `model`,
    /// `instructions`, `mode`, `memories`, `keep_open`, `drive_variables`, its names as
    /// JSON text (an-agents-settings-give-it-its-places-drive), or
    /// `env.<NAME>`, an environment variable's value
    /// [`flume_seams::SET`] and its layer `account`; a drive variable is
    /// no `env.<NAME>`.
    #[serde(default)]
    pub from: BTreeMap<String, Given>,
}

fn unknown() -> Reading {
    Reading::Unknown
}

/// The place's submission as the merge queue holds it, and how often
/// flume submitted it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubmissionStatus {
    pub read: SubmissionRead,
    /// The request the merge queue answered flume's last submit with,
    /// where it takes the base's work as requests: a forge's pull request
    /// by its number, which an intake takes in as the entry
    /// read-submission reads.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request: Option<String>,
    /// How many times flume submitted the place, each counted once the
    /// merge queue's answer to it is recorded.
    pub submits: u32,
    /// flume is submitting the place now: it called the merge queue and
    /// has not yet recorded its answer, which comes with the submit's
    /// count.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub submitting: bool,
    pub send_backs: u32,
    /// The last outcome flume collected, or its refusal at submit, with
    /// the merge queue's words.
    pub verdict: Option<Verdict>,
    /// Why the place waits for its caller.
    pub waiting: Option<String>,
    /// The submits in a row that got no answer, while flume asks again by
    /// itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unanswered: Option<SubmitUnanswered>,
    /// When flume asks again after them, by the host's clock.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub again_at: Option<Seconds>,
}

/// What a tidy removed and kept, a kept branch named once
/// (a-branch-goes-only-when-its-base-holds-each-change-of-it).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tidied {
    pub removed: Vec<PlaceId>,
    pub kept: Vec<KeptPlace>,
    pub branches_kept: Vec<BranchKept>,
    /// Places asked of whose work is not over.
    pub not_over: Vec<PlaceId>,
    /// What each terminal closed and kept of what it made for each place
    /// removed, by the terminal.
    #[serde(default)]
    pub terminal: Vec<TerminalTidied>,
    /// Each place removed whose worktree's claim the merge queue would not
    /// release, with its words: the place is removed all the same
    /// (a-worktree-names-its-one-submitter).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub worktree_claims_kept: Vec<WorktreeClaimKept>,
    /// The place that its caller dropped and whose work had landed first, so
    /// it is over because it landed; none for any other act.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub landed: Vec<PlaceLanded>,
    /// Each place dropped on purpose, with what it proposed that waited and
    /// was taken back of the claim store.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub taken_back: Vec<TakenBack>,
}

impl Tidied {
    pub fn add(&mut self, other: Tidied) {
        self.removed.extend(other.removed);
        self.kept.extend(other.kept);
        self.branches_kept.extend(other.branches_kept);
        self.not_over.extend(other.not_over);
        self.terminal.extend(other.terminal);
        self.worktree_claims_kept.extend(other.worktree_claims_kept);
        self.landed.extend(other.landed);
        self.taken_back.extend(other.taken_back);
    }
}

/// The versions, each `<name>@<version>`, that stood in the claim store as
/// their place was dropped and that flume withdrew: they waited on a person, or
/// they were `drafts`, of an elaboration that stays open
/// (the-author-of-a-proposal-withdraws-it).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TakenBack {
    pub place: PlaceId,
    pub versions: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub drafts: bool,
}

/// A place whose work landed as `commit` before its caller's drop.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaceLanded {
    pub place: PlaceId,
    pub commit: Revision,
}

/// A place removed whose worktree's claim the merge queue would not
/// release, with its words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreeClaimKept {
    pub place: PlaceId,
    pub words: String,
}

/// What a terminal closed of what it made for a place removed, and what
/// it kept, each named with what holds it, under the name of the
/// terminal's profile: none for the host's own where no profile the
/// resolver carries gives it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TerminalTidied {
    pub place: PlaceId,
    #[serde(default)]
    pub profile: Option<String>,
    pub closed: Vec<String>,
    pub kept: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeptPlace {
    pub place: PlaceId,
    pub why: Kept,
}

/// A branch a tidy kept, named once: the commits it holds whose change
/// its base lacks, or, for a base place's branch the merge queue kept at
/// its close, the merge queue's words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BranchKept {
    pub place: PlaceId,
    pub branch: String,
    pub commits: Vec<Revision>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// Each age that an answer gives, as `each` changes it: how long since a
/// fetch, a last read or an account's reading, and how long a task of an
/// agent's own has run. An age grows with the clock alone, so a status whose
/// ages alone differ is the same status
/// (flume-host-answers-status-from-the-status-it-keeps).
pub(crate) trait Ages {
    fn ages(&mut self, each: &mut dyn FnMut(&mut Seconds));

    /// Grows each age by the seconds `by`.
    fn older(&mut self, by: Seconds) {
        self.ages(&mut |age| *age = age.saturating_add(by));
    }
}

impl<T: Ages> Ages for Option<T> {
    fn ages(&mut self, each: &mut dyn FnMut(&mut Seconds)) {
        self.iter_mut().for_each(|of| of.ages(each));
    }
}

impl<T: Ages> Ages for Vec<T> {
    fn ages(&mut self, each: &mut dyn FnMut(&mut Seconds)) {
        self.iter_mut().for_each(|of| of.ages(each));
    }
}

impl Ages for LastReadStatus {
    fn ages(&mut self, each: &mut dyn FnMut(&mut Seconds)) {
        each(&mut self.age);
    }
}

impl Ages for CopiesStatus {
    fn ages(&mut self, each: &mut dyn FnMut(&mut Seconds)) {
        if let CopiesStatus::Read(copies) = self {
            copies
                .iter_mut()
                .filter_map(|copy| copy.age.as_mut())
                .for_each(each);
        }
    }
}

impl Ages for AgentStatus {
    fn ages(&mut self, each: &mut dyn FnMut(&mut Seconds)) {
        let running = self.own_tasks.iter_mut();
        running
            .filter_map(|task| task.running.as_mut())
            .for_each(each);
    }
}

impl Ages for PlaceStatus {
    fn ages(&mut self, each: &mut dyn FnMut(&mut Seconds)) {
        self.agent.ages(each);
        self.agents.ages(each);
        self.copies.ages(each);
        self.last_read.ages(each);
        for checkout in &mut self.checkouts {
            checkout.copies.ages(each);
            checkout.last_read.ages(each);
        }
    }
}

impl Ages for HostStatus {
    fn ages(&mut self, each: &mut dyn FnMut(&mut Seconds)) {
        let accounts = self.pools.iter_mut().flat_map(|pool| &mut pool.accounts);
        for reading in accounts.filter_map(|account| account.reading.as_mut()) {
            if let ReadingStatus::Read { age, .. } = reading {
                each(age);
            }
        }
    }
}

impl Ages for crate::RepositoryStatus {
    fn ages(&mut self, each: &mut dyn FnMut(&mut Seconds)) {
        self.copies.ages(each);
        self.last_read.ages(each);
    }
}

impl Ages for Answer {
    fn ages(&mut self, each: &mut dyn FnMut(&mut Seconds)) {
        if let Answer::Status {
            places,
            host,
            repositories,
        } = self
        {
            places.ages(each);
            host.ages(each);
            repositories.ages(each);
        }
    }
}

impl Answer {
    /// The answer `by` seconds after it was put together: each age grown by
    /// them, and nothing else changed.
    pub fn aged(mut self, by: Seconds) -> Answer {
        self.older(by);
        self
    }

    /// The answer with each of its ages left out, by which one status is told
    /// from another.
    pub fn ageless(mut self) -> Answer {
        self.ages(&mut |age| *age = 0);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attached_is_written_as_json_and_read_back() {
        let answer = Answer::Attached {
            host: "hst-1".into(),
            account: "acct-1".into(),
            cloud: "https://cloud.example".into(),
            drives: vec![
                AttachedDrive {
                    id: "drv-1".into(),
                    name: Some("atlas".into()),
                },
                AttachedDrive {
                    id: "drv-2".into(),
                    name: None,
                },
            ],
            file: "/home/me/.config/flume/host.toml".into(),
            name: None,
            same_name: None,
        };
        let json = answer.to_json();
        assert_eq!(
            json,
            r#"{"attached":{"host":"hst-1","account":"acct-1","cloud":"https://cloud.example","drives":[{"id":"drv-1","name":"atlas"},{"id":"drv-2"}],"file":"/home/me/.config/flume/host.toml"}}"#
        );
        let read: Answer = serde_json::from_str(&json).expect("the answer reads back");
        assert_eq!(read, answer);
        assert_eq!(answer.exit(), 0);
    }
}
