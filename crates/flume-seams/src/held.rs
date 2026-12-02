//! A place's held state: one document per place in the store (62, 73 to
//! 76, 103), enough on its own that a restart loses nothing (77). It
//! keeps no fact of a deliverable, a change or a submission between asks
//! (58); a stage's end keeps only what was reported at that moment (43).

use crate::{
    is_address, Binding, Declared, Forecast, Given, Holds, Identity, Kind, KindFrom, KindIdentity,
    LabelHeld, Material, Materials, PassedOver, PlaceId, PlaceRef, ProfileHeld, Prompt, Readiness,
    RepositoryName, Revision, Seconds, Secret, SessionHeld, Settings, Stage, StopKind, StreamHeld,
    Unsettled, Verdict,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeldState {
    pub place: PlaceRecord,
    pub phase: Phase,
    /// Each readiness step's outcome and words (12, 79).
    pub readiness: Readiness,
    pub stages: Vec<StageHeld>,
    /// The stage the place most recently started.
    pub current: Option<usize>,
    pub submission: SubmissionHeld,
    /// Each end flume asked for that the agent did not take (31).
    pub failures: Vec<String>,
    /// The place's priority, higher first: its launch's, changed by its
    /// caller after (7, 70).
    #[serde(default)]
    pub priority: i64,
    /// The clues last shown for the place, so a settle shows them again
    /// only when they change (139); never read to decide anything.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shown: Option<String>,
    /// Every end the place has had, in order, each recorded once by its
    /// key with what flume read of it, and each delivery of it; an end is
    /// pending for every recipient it has no delivery to (43).
    #[serde(default)]
    pub ends: Vec<EndHeld>,
    /// The role's address `<stream>/<role>` a role's run serves, by
    /// which a command run in it collects for the address (132); none
    /// for any other place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    /// Each hold on a stage or the submission, the launch's and those put
    /// after it, with its words and since when, a retry naming its stage
    /// or the submission ending it and nothing else; and the hold on the
    /// move the place waits on, with its words, since when and its bound,
    /// ended by the move made, a retry or a drop, and lapsed at its bound
    /// (47, 49, 52, 130).
    #[serde(default)]
    pub holds: Vec<Hold>,
    /// The move the place waits on its caller for, since when, and
    /// whether a settle read it stalled; none where it waits on nobody
    /// (56, 130).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waiting: Option<Waiting>,
    /// How long the place waits on its caller under no hold's words
    /// before it is stalled: the launch's bound, five minutes where it
    /// sets none (130).
    #[serde(default = "stall_after")]
    pub stall_after: Seconds,
    /// Why a role's address this place has an end pending for was not
    /// woken at the last settle, by the address: no source declaring a run
    /// for it, or the wake's launch refused; gone once it is woken (132,
    /// 193; core.28).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub unwoken: BTreeMap<String, String>,
    /// Each move of a stage of the place, or of its intent at a start of
    /// the place's, from one account to another, in order (56, 145 to
    /// 147).
    pub moves: Vec<AccountMove>,
    /// Each start of the place's whose agent began without the settings
    /// its start recorded, in order, by its variables' names alone (56,
    /// 161).
    pub unsettled: Vec<UnsettledStart>,
    /// Each start of the place's that carried its stage's conversation and
    /// did not begin, in order, with what happened: its stage started
    /// afresh after it (56, 146, S79).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub uncarried: Vec<UncarriedStart>,
    /// Each terminal a start of the place's opened its agent in, each
    /// once, as it was first opened in, so the place is tidied in each
    /// whatever later starts of its stages record; none in a place
    /// written before, whose stages' starts say theirs (137, 190).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub terminals: Vec<ProfileHeld>,
    /// For a base place whose kind names a fix, the newest forecast a
    /// settle read of its branch against its base, and when, written only
    /// where its outcome, its head or its base's revision changed; none
    /// for any other place, and in a held state written before (56, 203,
    /// 210).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forecast: Option<ForecastHeld>,
    /// For a base place, each fix flume launched for it, in order of its
    /// number, each written before its launch and its end written by the
    /// fix's own settle; none for any other place, and in a held state
    /// written before (203).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fixes: Vec<BaseFix>,
    /// The place's trace and its own span, named at its launch, or at the
    /// first write of a document written before; none until then (217).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trace: Option<TraceHeld>,
    /// Each wait of the place a write read open, with its span, from the
    /// write that first read it to the one that read it ended; none while
    /// it waits on nothing, and in a document written before (217).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub waits: Vec<WaitHeld>,
    /// For a place of a statechart kind, what the engine holds of it, the
    /// answers given its decisions and its stages' entries; none for a
    /// simple kind's place, and in a held state written before (74, 103,
    /// 176).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chart: Option<ChartHeld>,
    /// Each side effect begun and not yet ended, by its key, from its
    /// `EffectBegun` until its outcome or its failure.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub effects: BTreeMap<String, OpenEffect>,
    /// Each request committed of the place, by its id, with its event's
    /// name, so a request asked again commits nothing.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub requests: BTreeMap<String, String>,
    /// Each retry and message asked of the place, the last asked of each
    /// act and stage, as its request's event holds it: what a conclusion
    /// reads of the request it serves.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub asked: Vec<AskedHeld>,
}

/// A retry or a message a caller asked of a place, as its request's event
/// holds it: its request, its act, the stage it names, none for a message
/// and for a retry of the submission, its words, who gave them, the key of
/// the stop-short they answer and when it was asked.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AskedHeld {
    pub request: String,
    pub act: Act,
    #[serde(default)]
    pub stage: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<EndKey>,
    pub at: Seconds,
}

/// A side effect of a place as the machine begins it: what it acts on, by
/// its act.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "act", rename_all = "kebab-case")]
pub enum EffectAct {
    /// Make the place's worktree and branch.
    Make,
    /// Run the place's readiness, and, where an act began it beside the
    /// place's task, what follows it once it is concluded.
    Ready {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        then: Option<ReadyThen>,
    },
    /// Start a stage's agent: its stage, its index, the start's identity
    /// and span, its account, mode and effort, and its settings.
    Start {
        stage: String,
        index: usize,
        identity: Identity,
        span: String,
        account: Option<String>,
        mode: Option<String>,
        effort: Option<String>,
        settings: Material<Settings>,
    },
    /// End a start's agent, for the request it serves.
    Close {
        stage: String,
        start: u32,
        #[serde(rename = "for")]
        serves: CloseFor,
    },
    /// Hand `words` to a start's agent, given at `at` and handed by
    /// `until`, by the profile's take where `offered`; an answer to the
    /// stop-short whose end's key `end` names, where it answers one, whose
    /// answer its conclusion reads from the request that asked it.
    Hand {
        stage: String,
        start: u32,
        end: Option<String>,
        words: String,
        at: Seconds,
        until: Seconds,
        offered: bool,
    },
    /// Submit the place to the merge queue, its submit's number.
    Submit { submit: u32 },
    /// Confirm to the merge queue an outcome flume acted on.
    Confirm { submission: String },
    /// Launch a base place's fix.
    LaunchFix { number: u32, name: String },
    /// Show the place's clues.
    Show,
    /// Send a start's prompt to its agent, the start's `sending`th send.
    Prompt {
        stage: String,
        start: u32,
        sending: u32,
    },
    /// Answer the folder-trust question the agent of a start's program
    /// asked once its open returned, a start's one answer.
    Trust { stage: String, start: u32 },
    /// Ask the merge queue to open a base place's branch.
    OpenBranch { branch: String },
    /// Ask the merge queue to close a base place's branch.
    CloseBranch { branch: String },
    /// Tidy the place.
    Tidy,
    /// Type a recipient's batch of ends, the deliveries `keys` claimed at
    /// `claimed`, into its session `session`, held by the terminal of the
    /// profile `terminal`, none for the host's own; begun by the command
    /// `by`.
    Batch {
        recipient: String,
        session: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        terminal: Option<String>,
        claimed: Seconds,
        keys: Vec<String>,
        by: String,
    },
    /// Remove the place: what its make made first, where `undo` says its
    /// launch is undone, then its own folder; its outcome `PlaceRemoved`.
    Remove { undo: bool },
}

/// Why a close of an agent began, as a reason only: a caller's stop,
/// drop, done, finish or retry, a tidy, a delivered end, a hibernation, a
/// let-go, a spent account, an uncarried or unsettled start, a statechart
/// session ended, a foreign agent ended or a send-back. Its conclusion
/// reads the request's own facts from the place's state, a retry's from
/// its `RetryAsked`, and takes the next step for the state the place is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "is", rename_all = "kebab-case")]
pub enum CloseFor {
    Stop,
    Drop,
    Done,
    Finish,
    Retry,
    Tidy,
    Delivered,
    Hibernation,
    LetGo,
    Spent,
    Uncarried,
    Unsettled,
    Session,
    Foreign,
    SendBack,
}

/// What follows a readiness an act began beside the place's task, once it
/// is concluded: the launch's first stage, or the stage a retry asked to
/// start, whose words its conclusion reads from the retry's `RetryAsked`
/// in the place's state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "is", rename_all = "snake_case")]
pub enum ReadyThen {
    Launch,
    Retry { stage: String },
}

impl EffectAct {
    /// Its act's word, as its key begins.
    pub fn word(&self) -> &'static str {
        match self {
            EffectAct::Make => "make",
            EffectAct::Ready { .. } => "ready",
            EffectAct::Start { .. } => "start",
            EffectAct::Close { .. } => "close",
            EffectAct::Hand { .. } => "hand",
            EffectAct::Submit { .. } => "submit",
            EffectAct::Confirm { .. } => "confirm",
            EffectAct::LaunchFix { .. } => "launch-fix",
            EffectAct::Show => "show",
            EffectAct::Prompt { .. } => "prompt",
            EffectAct::Trust { .. } => "trust",
            EffectAct::OpenBranch { .. } => "open-branch",
            EffectAct::CloseBranch { .. } => "close-branch",
            EffectAct::Tidy => "tidy",
            EffectAct::Remove { .. } => "remove",
            EffectAct::Batch { .. } => "batch",
        }
    }
}

/// A side effect as `EffectBegun` names it: its key, `<act>/<n>`, and what
/// it acts on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Effect {
    pub key: String,
    #[serde(flatten)]
    pub act: EffectAct,
}

/// A side effect begun and not yet ended: what it acts on, and when it
/// began.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenEffect {
    #[serde(flatten)]
    pub act: EffectAct,
    pub begun: Seconds,
}

/// What a place of a statechart kind holds of its run: the engine's state
/// of its statechart, the stage template's text as its launch read it,
/// each answer given a decision, each stage's entry recorded and how many
/// times it was sent back, the words its next stage's sessions start with,
/// and whether its run was over at the last tick (21, 74, 103, 176).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChartHeld {
    pub state: ObjectHeld,
    /// The stage template's text, as the launch read it, a material.
    pub template: Material<String>,
    /// Each answer given, in the order given (176).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub answers: Vec<AnswerGiven>,
    /// Each stage entered, by its state's path (175).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub stages: BTreeMap<String, ChartStageHeld>,
    /// Found work's or the merge queue's words, given the first sessions
    /// recorded after them (112, 131, 176).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
    /// Whether every top region held a final state at the last tick (176).
    #[serde(default)]
    pub over: bool,
    /// The decisions standing in `state`, as the engine read them at its
    /// last write, so a wait reads them from held state alone (130, 176).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub decisions: Vec<DecisionHeld>,
}

/// A decision standing: the live region whose state carries it, that
/// state, its kind, the answers it takes and what it shows as written, and
/// when the region entered the state (130, 176; weir 97).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecisionHeld {
    pub region: String,
    pub state: String,
    pub kind: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub answers: Vec<String>,
    /// What it shows a person, as written (weir C.4).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shows: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<Seconds>,
}

impl DecisionHeld {
    /// The decisions standing as the engine gives them.
    pub fn of(standing: &[weir_engine::Standing]) -> Vec<DecisionHeld> {
        standing
            .iter()
            .map(|standing| DecisionHeld {
                region: standing.region.clone(),
                state: standing.state.clone(),
                kind: standing.decision.kind.clone(),
                answers: standing.decision.answers.clone(),
                shows: standing.decision.shows.clone(),
                since: standing.since.map(seconds_of),
            })
            .collect()
    }
}

/// The engine's state of one statechart, its times in seconds since the
/// epoch: each region path with the state it holds and since when, the
/// counters its transitions bumped, the responses it applied and the
/// instances its states set aside (74, 176; weir 97).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObjectHeld {
    pub regions: BTreeMap<String, String>,
    pub entered_at: BTreeMap<String, Seconds>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub counters: BTreeMap<String, u64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub applied: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub set_aside: BTreeMap<String, BTreeMap<String, String>>,
}

impl ObjectHeld {
    /// The engine's state held, each time at its whole second.
    pub fn of(state: &weir_engine::ObjectState) -> ObjectHeld {
        ObjectHeld {
            regions: state.regions.clone(),
            entered_at: state
                .entered_at
                .iter()
                .map(|(path, at)| (path.clone(), seconds_of(*at)))
                .collect(),
            counters: state.counters.clone(),
            applied: state.applied.clone(),
            set_aside: state.set_aside.clone(),
        }
    }

    /// The engine's state as held.
    pub fn state(&self) -> weir_engine::ObjectState {
        weir_engine::ObjectState {
            regions: self.regions.clone(),
            entered_at: self
                .entered_at
                .iter()
                .map(|(path, at)| (path.clone(), time_at(*at)))
                .collect(),
            counters: self.counters.clone(),
            applied: self.applied.clone(),
            set_aside: self.set_aside.clone(),
        }
    }
}

/// A moment as the engine reads it, from seconds since the epoch.
pub fn time_at(at: Seconds) -> time::OffsetDateTime {
    i64::try_from(at)
        .ok()
        .and_then(|at| time::OffsetDateTime::from_unix_timestamp(at).ok())
        .unwrap_or(time::OffsetDateTime::UNIX_EPOCH)
}

/// A moment the engine gave, in seconds since the epoch.
pub fn seconds_of(at: time::OffsetDateTime) -> Seconds {
    u64::try_from(at.unix_timestamp()).unwrap_or(0)
}

/// An answer given a decision: its id, `<region>#<n>`, the region whose
/// state carries the decision, the answer as given, who gave it and when
/// (176; core.54).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnswerGiven {
    pub id: String,
    pub region: String,
    pub answer: String,
    pub by: String,
    pub at: Seconds,
}

/// A stage of a statechart kind as its place holds it: the entry whose
/// sessions it recorded, counting from 1, and how many times it was sent
/// back (112, 175).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChartStageHeld {
    #[serde(default)]
    pub entry: u32,
    #[serde(default)]
    pub send_backs: u32,
}

/// A session of a statechart kind's stage, held as a stage of its place
/// named `<path>#<entry>/<n>`: its stage's path, its entry and number,
/// each from 1, the file its rule gave it, and its declaration, the
/// stage's prompt and deliverables with its parts filled and its entry's
/// settings as its one agent (30, 33, 175).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChartSession {
    pub stage: String,
    pub entry: u32,
    pub n: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<Material<String>>,
    /// Its declaration, with its prompt, a material.
    pub declared: Material<Stage>,
}

impl ChartSession {
    /// Its name, `<path>#<entry>/<n>`, its stage's in its place (33).
    pub fn name(&self) -> String {
        format!("{}#{}/{}", self.stage, self.entry, self.n)
    }
}

/// A place's trace: its 32 hex digits, its place's span's 16, the time
/// the place's span runs from, its launch's or, for a document written
/// before, the first write that named it, and when the place's span went,
/// none until it did (217).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TraceHeld {
    pub trace: String,
    pub span: String,
    pub from: Seconds,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended: Option<Seconds>,
}

/// Whom a place waits on: its caller, the host's room, the merge queue,
/// or a person, at its agent's question or its program's dialog (217).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WaitParty {
    Caller,
    Host,
    MergeQueue,
    Person,
}

impl WaitParty {
    /// Its word, as a signal names it (217).
    pub fn word(self) -> &'static str {
        match self {
            WaitParty::Caller => "caller",
            WaitParty::Host => "host",
            WaitParty::MergeQueue => "merge-queue",
            WaitParty::Person => "person",
        }
    }
}

/// One open wait of a place: its span, whom it waits on, for which move,
/// on which stage, none where it is on the submission or the place,
/// since the write that first read it, and whether a hold stood over it
/// or it stalled while it was open (217).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WaitHeld {
    pub span: String,
    pub on: WaitParty,
    #[serde(rename = "move")]
    pub for_move: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stage: Option<String>,
    pub since: Seconds,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub held: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub stalled: bool,
}

/// The newest forecast a settle read of a base place's branch, and when
/// (56, 203, 210).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ForecastHeld {
    pub at: Seconds,
    pub forecast: Forecast,
}

/// Why flume launched a base place's fix: a forecast in conflict with
/// its base, by the head and the base's revision it was formed on; or a
/// failed or conflicting submission, by the merge queue's id. Each is
/// acted on once (203).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FixCause {
    Forecast {
        head: Revision,
        onto: Revision,
    },
    Failed {
        submission: String,
    },
    /// A conflicting submission, and the base's revision the merge queue
    /// tested it against, where it named one.
    Conflicted {
        submission: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        onto: Option<Revision>,
    },
}

/// How a base place's fix ended, as its own settle wrote it onto its base
/// place: live while it stands, landed with its commit, dropped, or its
/// launch refused with the refusal's words (203).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "ended", rename_all = "snake_case")]
pub enum FixEnded {
    Live,
    Landed { commit: Revision },
    Dropped,
    Refused { reason: String },
}

/// One fix flume launched for a base place: its number from 1, its
/// place's name, its place, why, when it was written to be launched, and
/// how it ended (203).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BaseFix {
    pub number: u32,
    pub name: String,
    /// The fix's place on the host, a material.
    pub place: Material<PlaceId>,
    pub cause: FixCause,
    pub launched: Seconds,
    #[serde(flatten)]
    pub ended: FixEnded,
}

/// The kind a base place's fixes run as, as its launch resolved the name
/// its kind gives, and where it came from; written once, at the launch,
/// and never resolved again (21, 23, 203).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixKind {
    pub identity: KindIdentity,
    pub from: KindFrom,
}

/// The base place flume launched a fix for, the fix's number and why
/// (203).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixOf {
    /// The base place on the host, a material.
    pub place: Material<PlaceId>,
    pub number: u32,
    pub cause: FixCause,
}

/// A start whose agent began without the settings its start recorded:
/// its stage and number, when a settle read it so, and each variable that
/// differed by its name and whether the program did (56, 135, 161).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnsettledStart {
    pub stage: String,
    pub start: u32,
    pub at: Seconds,
    #[serde(flatten)]
    pub unsettled: Unsettled,
}

/// A start that carried its stage's conversation and did not begin: its
/// stage and number, when a settle read it so, and the words saying what
/// happened, naming no session (146, 179, S79).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UncarriedStart {
    pub stage: String,
    pub start: u32,
    pub at: Seconds,
    pub words: String,
}

/// How long a place waits on its caller under no hold's words before it
/// is stalled, where its launch sets no bound (130).
pub const STALL_AFTER: Seconds = 5 * 60;

fn stall_after() -> Seconds {
    STALL_AFTER
}

impl HeldState {
    /// The declaration of the stage at `index`: a session's own, else its
    /// kind's stage at that position (21, 175).
    pub fn declared(&self, index: usize) -> &Stage {
        match self
            .stages
            .get(index)
            .and_then(|stage| stage.session.as_ref())
        {
            Some(session) => &session.declared,
            None => &self.place.materials.kind.stages[index],
        }
    }

    /// The recipients each end stands pending for, as `owing` read the
    /// host's deliveries, in order, each named once (43; weir 105).
    pub fn pending_for(&self, owing: &Owing) -> Vec<String> {
        let mut pending: Vec<String> = vec![];
        for end in &self.ends {
            for recipient in end.pending(&self.place, owing) {
                if !pending.contains(&recipient) {
                    pending.push(recipient);
                }
            }
        }
        pending
    }

    /// The hold on the stage `name`, if it is held (47).
    pub fn hold_on(&self, name: &str) -> Option<&Hold> {
        self.holds
            .iter()
            .find(|hold| matches!(&hold.on, HoldOn::Stage { stage } if stage == name))
    }

    /// The hold on the submission, if it is held (47).
    pub fn submission_hold(&self) -> Option<&Hold> {
        self.holds.iter().find(|hold| hold.on == HoldOn::Submission)
    }

    /// The hold on the move the place waits on, if it is held and has not
    /// lapsed (130).
    pub fn waiting_hold(&self) -> Option<&Hold> {
        self.holds
            .iter()
            .find(|hold| hold.on == HoldOn::Waiting && hold.lapsed.is_none())
    }
}

/// A hold on a stage, the submission or the move the place waits on, with
/// its caller's words and since when, and, on the waiting move, its bound
/// and when it lapsed (47, 130).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hold {
    #[serde(flatten)]
    pub on: HoldOn,
    /// What the hold waits for, in its caller's words; the caller's to
    /// make good, since flume watches no event for it (130).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
    pub since: Seconds,
    /// For a hold on the waiting move, how long it holds from its since,
    /// none where it holds until the move is made (130).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bound: Option<Seconds>,
    /// When the settle that read its bound passed lapsed it, after which it
    /// holds nothing and the place stalls again (130).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lapsed: Option<Seconds>,
}

/// What a hold holds: a stage, the submission (47), or the move the place
/// waits on its caller for (130).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "on", rename_all = "snake_case")]
pub enum HoldOn {
    Stage { stage: String },
    Submission,
    Waiting,
}

/// The move a place waits on its caller for, as the settle last read it,
/// and whether it read the place stalled on it (56, 130).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Waiting {
    #[serde(flatten)]
    pub on: WaitingOn,
    #[serde(default)]
    pub stalled: bool,
}

/// The move a place waits on its caller for, why, since when, and the
/// words that go with it: a hold's, the question, or the merge queue's
/// (56, 130).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WaitingOn {
    /// A retry, or done; or a person's answer to the agent program's
    /// dialog, which is no act of flume's.
    pub act: Act,
    /// The stage the retry names; none where it names the submission.
    pub stage: Option<String>,
    pub why: Waits,
    pub since: Option<Seconds>,
    pub words: Option<String>,
    /// For an answer, the time the stage's agent is kept open for it
    /// until, while it is; none for any other move, and in a move written
    /// before (130, 198).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open_until: Option<Seconds>,
    /// For an answer, when and why the stage's agent kept open for it was
    /// let go, once a settle recorded it; none for any other move, and in
    /// a move written before (130, 198).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed: Option<SessionClosed>,
}

impl WaitingOn {
    /// Whether it is the same move as `other`, whatever its words.
    pub fn same_move(&self, other: &WaitingOn) -> bool {
        self.act == other.act && self.stage == other.stage && self.why == other.why
    }

    /// The move, in the words a stall's notice gives it (130).
    pub fn move_words(&self) -> String {
        match (self.act, &self.stage) {
            (Act::Done, _) => "done".into(),
            (Act::Answer, _) => "a person's answer to its agent's dialog".into(),
            (Act::Decide, Some(region)) => format!("an answer to the decision at {region}"),
            (Act::Decide, None) => "an answer to a decision".into(),
            (_, Some(stage)) => format!("a retry of {stage}"),
            (_, None) => "a retry of the submission".into(),
        }
    }
}

/// A caller's act on a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Act {
    Retry,
    Stop,
    Drop,
    Done,
    Finish,
    /// A message to a place's agent, written `message` and read from
    /// `tell`, the verb it replaced, so held state that recorded an
    /// answer by a tell reads it as a message's (53; record 0069).
    #[serde(alias = "tell")]
    Message,
    Needs,
    Priority,
    Hold,
    /// A person's answer, in the agent's terminal, to a dialog its
    /// program shows before it takes its prompt: what a place waits on
    /// for a dialog, never an act a caller asks of flume (34, 35).
    Answer,
    /// A caller's answer to a decision standing in a statechart place's
    /// region, by `flume answer` (130, 176).
    Decide,
    /// A caller's hibernate of a stage whose kind hibernates it (212).
    Hibernate,
    /// A caller's resume of a hibernating stage (213).
    Resume,
    /// A caller's launch of a place, which an answer awaits while the
    /// place's readiness runs beside its task.
    Launch,
    /// A caller's tidy of a place, or of every place, which an answer
    /// awaits while a tidy runs beside its place's task.
    Tidy,
}

/// Why a place waits on its caller (56, 130).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Waits {
    /// A stage, or the submission, on hold (47).
    OnHold,
    /// A stage ended short needing an answer, or having found work that
    /// sends the place back to no fix round before it (42, 131).
    Answer,
    /// A stage whose agent was lost (45).
    Lost,
    /// A stage whose prompt was never begun (38).
    NeverBegun,
    /// A stage whose agent's program shows a person a dialog before it
    /// takes its prompt, which flume does not answer (34, 35).
    Dialog,
    /// A first stage waiting on the place's readiness (12).
    Unready,
    /// A stage whose prompt asks for a part with nothing to fill it
    /// (27).
    Refused,
    /// A stage whose agent the caller stopped (51).
    Stopped,
    /// The place went back as often as its kind allows (23, 112).
    PastBound,
    /// The merge queue withdrew or refused the submission (112).
    Submission,
    /// The last stage delivered, and the kind does not land (114).
    Delivered,
    /// A base place with no place on its branch live, whose submission
    /// its caller has not asked for (203).
    Unsubmitted,
    /// The forge refused the landing of the place's submission, which
    /// the merge queue holds open: the place waits on its caller to
    /// retry its kind's fix round, with the forge's words (112, 130;
    /// core.58).
    ForgeRefused,
    /// A decision standing in a statechart place's region, with no answer
    /// given it unapplied (130, 176).
    Decision,
}

/// An end of a place, recorded once by its key when a settle or an act
/// reads it, with what 43 names of it, its delivery to each recipient
/// recorded in the host's deliveries and owed until that recipient
/// confirms it (43, 74; weir 100, 102).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndHeld {
    /// What ended, which is the end's key with what was read of it.
    #[serde(flatten)]
    pub of: EndOf,
    /// When flume read it.
    pub read_at: Seconds,
    /// Each hand-over of it, to whom, when and by what, as status gives it
    /// from the host's deliveries: in an answer alone, and never in an
    /// event.
    #[serde(default, skip_serializing_if = "unshown")]
    pub deliveries: Vec<Delivery>,
    /// For a stop-short needing an answer, the answer that answered it,
    /// once one did; none for any other end, and in an end written before
    /// (42).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer: Option<AnswerHeld>,
    /// For a stop-short needing an answer, the answer being taken for it
    /// now, claimed before its words are handed to the agent kept open or
    /// a fresh agent is started to carry them, so a second answer at once
    /// is refused with nothing typed; gone once the answer is recorded or
    /// not taken, and none in an end written before (42, 53, 75).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim: Option<AnswerClaim>,
}

/// What the host's deliveries hold of the ends of its places, as one read
/// of them gives it at one time, by each delivery's key: read once for a
/// settle, a wait, an inbox or a status (43; weir 105, 111; core.15).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Owing {
    pub deliveries: BTreeMap<String, EndDelivery>,
    /// Each name a recipient has confirmed under (weir 106).
    pub known: std::collections::BTreeSet<String>,
    /// Each delivery's key in the order the host's deliveries recorded
    /// them, by which a recipient takes what is pending for it (43, 214).
    pub order: Vec<String>,
}

impl Owing {
    /// Each delivery in the order the host's deliveries recorded them
    /// (43, 214).
    pub fn in_order(&self) -> impl Iterator<Item = &EndDelivery> {
        self.order.iter().filter_map(|key| self.deliveries.get(key))
    }
}

/// One end's delivery as the host's deliveries hold it at the time it was
/// read: its readers, when it expires, each reader that has not confirmed
/// it, each confirmation and each hand-over (43; weir 100 to 106).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EndDelivery {
    pub key: String,
    pub readers: Vec<String>,
    /// Its message as recorded, every reader's: the end's notice but the
    /// way to confirm it, which a notice adds for the recipient it goes
    /// to (43; weir 100; core.11).
    pub message: String,
    /// When it was recorded (C.8; weir 100).
    pub recorded_at: Seconds,
    pub expires_at: Seconds,
    /// Each reader that has not confirmed it, in its readers' order.
    pub owed: Vec<OwedTo>,
    /// Each reader's confirmation, in the order added.
    pub confirmed: Vec<ConfirmedBy>,
    /// Each hand-over, to whom, when and by what, in the order added.
    pub handovers: Vec<Delivery>,
}

/// A recipient an end is owed to: whether its delivery has expired, and
/// whether anything was ever confirmed under the recipient's name (43, 56;
/// weir 104, 106).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwedTo {
    pub recipient: String,
    pub expired: bool,
    pub known: bool,
}

/// A recipient's confirmation of an end, and when (43; weir 102).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfirmedBy {
    pub recipient: String,
    pub at: Seconds,
}

/// An answer being taken for a stop-short: who gives it and the key it
/// named, as its command names them, when it was claimed, and until when
/// the claim holds, past which a later answer may take the stop-short, as
/// where the command that claimed it was ended before it let go (42, 75).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnswerClaim {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<EndKey>,
    pub at: Seconds,
    pub until: Seconds,
}

/// An answer to a stop-short: the caller's words, the act they came by,
/// when flume took them, who gave them and the key they named, and, where
/// they were handed to the session of the agent kept open for them, when
/// they were sent and received there (42, 53, 54, 198).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnswerHeld {
    pub words: String,
    pub act: Act,
    pub at: Seconds,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<Handed>,
    /// Who gave the answer, as the answering command's recipient named
    /// it; none where it named none, and in an answer written before (42).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    /// The key of the stop-short the answer named, taken only while the
    /// place waited on it; none where it named none, and in an answer
    /// written before (42).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<EndKey>,
}

/// An answer handed to the session of an agent kept open: when it was
/// last sent, and when the agent's own record read it received (38, 54).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Handed {
    pub sent_at: Seconds,
    pub received_at: Seconds,
}

/// An agent kept open for its answer let go: when a settle read it so,
/// why, when the agent was ended, none until it is, and whether an agent
/// the terminal brought back bare was left in its conversation's pane,
/// written only where one was (31, 77, 96, 134, 146, 198).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionClosed {
    pub at: Seconds,
    pub by: ClosedBy,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended_at: Option<Seconds>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub left_in_pane: bool,
}

/// Why an agent kept open for its answer was let go: its time passed, its
/// caller stopped it, it was read stopped, its session ended by its own
/// record or an agent the terminal brought back bare stands in its pane,
/// or its account was spent (51, 77, 96, 134, 146, 198).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClosedBy {
    Time,
    Stopped,
    AgentEnded,
    AccountSpent,
    /// Its time passed and its stage's kind hibernates it: its session is
    /// kept, and its answer resumes it (198, 212, 213).
    Hibernated,
}

fn is_zero(count: &u32) -> bool {
    *count == 0
}

/// Whether `deliveries` stays out of what is written: in an event, where
/// an end holds none; an answer shows them.
fn unshown(deliveries: &[Delivery]) -> bool {
    deliveries.is_empty() && !crate::material::is_shown()
}

impl EndHeld {
    /// Whether this end is the one `other` keys.
    pub fn same(&self, other: &EndOf) -> bool {
        self.of.key() == other.key()
    }

    /// The recipients of the end, of a place whose recipients are
    /// `recipients`: for a stop-short that named a role, that role's
    /// address alone; otherwise those, then, for a stall, the role the
    /// stop-short it waits on named and the answerer behind the place's
    /// stream, each once; and for a drop's or a done's end, those that are
    /// no role's address, each once, so no role's run is woken and no
    /// tidied document kept for a role alone (41, 43, 52, 114, 130, 132,
    /// 193).
    pub fn recipients(&self, recipients: &[String]) -> Vec<String> {
        match &self.of {
            EndOf::Stage { end, .. } => {
                if let Some(addressee) = &end.addressee {
                    return vec![addressee.clone()];
                }
            }
            EndOf::Over { .. } => {
                let mut every: Vec<String> = vec![];
                for recipient in recipients {
                    if !is_address(recipient) && !every.contains(recipient) {
                        every.push(recipient.clone());
                    }
                }
                return every;
            }
            EndOf::Submission { .. } | EndOf::Stall { .. } => {}
        }
        let mut every = recipients.to_vec();
        if let EndOf::Stall {
            answerer,
            stop_short,
            ..
        } = &self.of
        {
            let addressee = stop_short
                .as_ref()
                .and_then(|stop_short| stop_short.addressee.as_ref());
            for also in [addressee, answerer.as_ref()].into_iter().flatten() {
                if !every.contains(also) {
                    every.push(also.clone());
                }
            }
        }
        every
    }

    /// The end's delivery as the host's deliveries hold it, of the place
    /// `place`; none where none is recorded, as for an end with no
    /// recipient or of a document written before (43; weir 100).
    pub fn delivery<'a>(&self, place: &PlaceRecord, owing: &'a Owing) -> Option<&'a EndDelivery> {
        owing.deliveries.get(&place.delivery_key(&self.of)?)
    }

    /// The recipients the end stands pending for, of the place `place`:
    /// each reader of its delivery that has not confirmed it, as `owing`
    /// read it; or, where no delivery of it is recorded yet, each of its
    /// recipients the old form delivered nothing to, as its record would
    /// read (43, 130; weir 102, 105).
    pub fn pending(&self, place: &PlaceRecord, owing: &Owing) -> Vec<String> {
        match self.delivery(place, owing) {
            Some(delivery) => delivery
                .owed
                .iter()
                .map(|owed| owed.recipient.clone())
                .collect(),
            None => self.recipients(&place.recipients),
        }
    }

    /// Whether the end stands pending for `recipient`, of the place
    /// `place` (43).
    pub fn pending_to(&self, place: &PlaceRecord, owing: &Owing, recipient: &str) -> bool {
        self.pending(place, owing)
            .iter()
            .any(|pending| pending == recipient)
    }

    /// Each hand-over of the end, to whom, when and by what, in the order
    /// added: its delivery's, none where none is recorded yet.
    pub fn handovers(&self, place: &PlaceRecord, owing: &Owing) -> Vec<Delivery> {
        self.delivery(place, owing)
            .map(|delivery| delivery.handovers.clone())
            .unwrap_or_default()
    }

    /// Whether anything handed the end to `recipient`: a hand-over of its
    /// delivery.
    pub fn handed_to(&self, place: &PlaceRecord, owing: &Owing, recipient: &str) -> bool {
        self.handovers(place, owing)
            .iter()
            .any(|handover| handover.recipient == recipient)
    }

    /// Whether a notice carries it to a recipient a pane holds, and a wake
    /// is owed for it: every end but a drop's or a done's, which stands
    /// pending until its recipient collects it by the inbox or a wait (43,
    /// 52, 114, 132).
    pub fn noticed(&self) -> bool {
        !matches!(self.of, EndOf::Over { .. })
    }
}

/// What ended: a stage's start, ended, lost, never begun or stuck; a
/// submission's outcome from the merge queue; a stall, each with what
/// flume read of it; or the place's work, by a drop or a done (43, 45,
/// 52, 114, 130, 133).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "of", rename_all = "snake_case")]
pub enum EndOf {
    Stage {
        stage: String,
        /// The start's number (48).
        start: u32,
        /// How the start ended: delivered, ended short, finished, lost,
        /// never begun or stuck.
        state: StageState,
        /// For a stuck start, the first quiet reading it ran from (44).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        quiet_from: Option<Seconds>,
        /// How many answers the start had taken in its session when the
        /// end was read, so a stop-short after an answer is an end of its
        /// own; zero, written by no field, for every other end and in an
        /// end written before (42, 43).
        #[serde(default, skip_serializing_if = "is_zero")]
        answered: u32,
        /// What was read of it: the head or report, the agent's words and
        /// whether it needs an answer or found work, or what flume read of
        /// an agent lost, never begun or stuck; boxed, so an end stays
        /// small beside a submission's or a stall's.
        end: Box<StageEnd>,
    },
    Submission {
        /// The submit's number (48).
        submit: u32,
        /// The outcome, the commit landed as or the merge queue's words.
        verdict: Verdict,
    },
    Stall {
        /// Since when the place waited on its caller under no hold's
        /// words: since the move, or since the hold on it lapsed (130).
        since: Seconds,
        /// The move it waits on.
        waiting: String,
        /// The answerer behind the place's stream as its sources declared
        /// it when the stall was read, delivered the stall besides the
        /// place's recipients; none where no role stood behind the stream,
        /// where the place is that answerer's own run, or where an earlier
        /// flume wrote none (130, 132, 193).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        answerer: Option<String>,
        /// The stop-short the place waits on, where the move answers one,
        /// so a reader who never saw the place has the question whole;
        /// none where it answers none, or an earlier flume wrote none
        /// (41, 42, 130, 193); boxed, so an end stays small.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        stop_short: Option<Box<StopShortWaited>>,
        /// The words of the hold on the waiting move whose bound passed,
        /// stalling the place again; none for a stall under no hold
        /// (130, 193).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        lapsed: Option<String>,
    },
    /// The end of the place's work by a drop or a done, recorded for those
    /// alone, in the write that makes the work over: a landing is its
    /// submission's end. No notice carries it, and it stands pending for
    /// the place's recipients that are no role's address (43, 52, 114).
    Over { over: Over },
}

/// The stop-short a stalled place waits on, as the stall read it: its
/// words, whether it needs an answer or found work, its end's key, and the
/// role's address it named, whole, none where it named none (41, 42, 43,
/// 130, 193).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StopShortWaited {
    pub words: Option<String>,
    #[serde(default)]
    pub needs: Option<StopKind>,
    /// The key of the stop-short's end, as callers name it (42, 43).
    pub key: EndKey,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub addressee: Option<String>,
}

impl EndOf {
    /// The end's key as held state records it, by which a settle records
    /// the end once: what ended, without what was read of it. A stage's
    /// names the answers its start had taken only where there are some, so
    /// every key written before reads as it did (43). Callers see it as
    /// [`EndKey`], made from the same parts.
    pub fn key(&self) -> String {
        match self {
            EndOf::Stage {
                stage,
                start,
                state,
                quiet_from,
                answered,
                ..
            } => {
                let key = format!(
                    "stage {stage} {start} {state:?} {}",
                    quiet_from.map(|at| at.to_string()).unwrap_or_default()
                );
                if *answered == 0 {
                    key
                } else {
                    format!("{key} {answered}")
                }
            }
            EndOf::Submission { submit, verdict } => {
                format!("submission {submit} {}", KeyOutcome::of(verdict).word())
            }
            EndOf::Stall { since, .. } => format!("stall {since}"),
            EndOf::Over { over } => format!("over {}", over.word()),
        }
    }

    /// The end's key as callers see it and name it, made from the parts
    /// [`EndOf::key`] is made from (42, 43).
    pub fn end_key(&self) -> EndKey {
        match self {
            EndOf::Stage {
                stage,
                start,
                state,
                answered,
                ..
            } => EndKey::Stage {
                stage: stage.clone(),
                start: *start,
                state: *state,
                answered: *answered,
            },
            EndOf::Submission { submit, verdict } => EndKey::Submission {
                submit: *submit,
                outcome: KeyOutcome::of(verdict),
            },
            EndOf::Stall { since, .. } => EndKey::Stall { since: *since },
            EndOf::Over { over } => EndKey::Over { over: over.clone() },
        }
    }
}

/// An end's key as callers see it and name it, one token:
/// `stage/<stage>/<start>/<state>`, with `/<answered>` after it where the
/// start had taken that many answers in its session when the end was read,
/// so a second stop-short of one start kept open is a key of its own;
/// `submission/<n>/<outcome>`; `stall/<since>`; or `over/<dropped|done>`,
/// a landing keyed by its submission alone. Each notice, collected
/// end, waiting place and status gives it, and an answer names the
/// stop-short it answers by it. It is read back from that token alone,
/// refused in any other form, naming the forms (42, 43, 198).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum EndKey {
    Stage {
        stage: String,
        start: u32,
        state: StageState,
        answered: u32,
    },
    Submission {
        submit: u32,
        outcome: KeyOutcome,
    },
    Stall {
        since: Seconds,
    },
    Over {
        over: Over,
    },
}

/// The forms an end's key takes, as a refusal names them (42, 43).
pub const END_KEY_FORMS: &str = "stage/<stage>/<start>/<state>, with /<answered> after it where its start had taken answers in its session, submission/<n>/<outcome>, stall/<since>, or over/<dropped|done>";

impl std::fmt::Display for EndKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EndKey::Stage {
                stage,
                start,
                state,
                answered,
            } => {
                write!(f, "stage/{stage}/{start}/{}", state.word())?;
                if *answered != 0 {
                    write!(f, "/{answered}")?;
                }
                Ok(())
            }
            EndKey::Submission { submit, outcome } => {
                write!(f, "submission/{submit}/{}", outcome.word())
            }
            EndKey::Stall { since } => write!(f, "stall/{since}"),
            EndKey::Over { over } => write!(f, "over/{}", over.word()),
        }
    }
}

impl std::str::FromStr for EndKey {
    type Err = String;

    /// Reads a key from its token, refusing any other form, a number
    /// written otherwise than the key writes it among them, naming the
    /// forms (42, 43).
    fn from_str(given: &str) -> Result<EndKey, String> {
        let refused = || format!("`{given}` is no end's key: a key is {END_KEY_FORMS}");
        let number = |part: &str| part.parse::<u64>().map_err(|_| refused());
        let small = |part: &str| part.parse::<u32>().map_err(|_| refused());
        let parts: Vec<&str> = given.split('/').collect();
        // A stage's name may hold `/`, as a statechart session's does
        // (`<path>#<entry>/<n>`): its start, its state and its answers are
        // read from the key's end.
        if let ["stage", rest @ ..] = parts.as_slice() {
            let stage_key = |name: &[&str], start: &str, state: &str, answered: Option<&str>| {
                let key = EndKey::Stage {
                    stage: name.join("/"),
                    start: start.parse().ok()?,
                    state: StageState::from_word(state)?,
                    answered: match answered {
                        Some(answered) => answered.parse().ok()?,
                        None => 0,
                    },
                };
                (!name.is_empty() && !name.join("/").is_empty() && key.to_string() == given)
                    .then_some(key)
            };
            let n = rest.len();
            let plain = (n >= 3)
                .then(|| stage_key(&rest[..n - 2], rest[n - 2], rest[n - 1], None))
                .flatten();
            let answered = (n >= 4)
                .then(|| stage_key(&rest[..n - 3], rest[n - 3], rest[n - 2], Some(rest[n - 1])))
                .flatten();
            return answered.or(plain).ok_or_else(refused);
        }
        let key = match parts.as_slice() {
            ["submission", submit, outcome] => EndKey::Submission {
                submit: small(submit)?,
                outcome: KeyOutcome::from_word(outcome).ok_or_else(refused)?,
            },
            ["stall", since] => EndKey::Stall {
                since: number(since)?,
            },
            ["over", "dropped"] => EndKey::Over {
                over: Over::Dropped,
            },
            ["over", "done"] => EndKey::Over { over: Over::Done },
            _ => return Err(refused()),
        };
        if key.to_string() != given {
            return Err(refused());
        }
        Ok(key)
    }
}

impl TryFrom<String> for EndKey {
    type Error = String;

    fn try_from(given: String) -> Result<EndKey, String> {
        given.parse()
    }
}

impl From<EndKey> for String {
    fn from(key: EndKey) -> String {
        key.to_string()
    }
}

/// A submission's outcome as its end's key names it (43).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyOutcome {
    Landed,
    Failed,
    Conflict,
    Withdrawn,
    Refused,
}

impl KeyOutcome {
    const ALL: [KeyOutcome; 5] = [
        KeyOutcome::Landed,
        KeyOutcome::Failed,
        KeyOutcome::Conflict,
        KeyOutcome::Withdrawn,
        KeyOutcome::Refused,
    ];

    /// The outcome of the merge queue's verdict.
    pub fn of(verdict: &Verdict) -> KeyOutcome {
        match verdict {
            Verdict::Landed { .. } => KeyOutcome::Landed,
            Verdict::Failed { .. } => KeyOutcome::Failed,
            Verdict::Conflict { .. } => KeyOutcome::Conflict,
            Verdict::Withdrawn => KeyOutcome::Withdrawn,
            Verdict::Refused { .. } => KeyOutcome::Refused,
        }
    }

    /// The outcome's word in a key.
    pub fn word(self) -> &'static str {
        match self {
            KeyOutcome::Landed => "landed",
            KeyOutcome::Failed => "failed",
            KeyOutcome::Conflict => "conflict",
            KeyOutcome::Withdrawn => "withdrawn",
            KeyOutcome::Refused => "refused",
        }
    }

    fn from_word(word: &str) -> Option<KeyOutcome> {
        KeyOutcome::ALL
            .into_iter()
            .find(|outcome| outcome.word() == word)
    }
}

/// A delivery of an end to one recipient: to whom, when, and by what
/// (43).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Delivery {
    pub recipient: String,
    pub at: Seconds,
    pub by: DeliveredBy,
}

/// What handed an end or a message over: a notice through the terminal,
/// a wait by place, the inbox, a session's start collecting it, or a
/// message handed into its address's session at its wait (43, 214, C.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeliveredBy {
    Notice,
    Wait,
    Inbox,
    SessionStart,
    Message,
}

impl DeliveredBy {
    /// The way a hand-over records it by in the host's deliveries (43;
    /// weir 103).
    pub fn way(self) -> &'static str {
        match self {
            DeliveredBy::Notice => "notice",
            DeliveredBy::Wait => "wait",
            DeliveredBy::Inbox => "inbox",
            DeliveredBy::SessionStart => "session-start",
            DeliveredBy::Message => "message",
        }
    }

    /// The hand-over a way of the host's deliveries names; none for a way
    /// flume records none by.
    pub fn of_way(way: &str) -> Option<DeliveredBy> {
        [
            DeliveredBy::Notice,
            DeliveredBy::Wait,
            DeliveredBy::Inbox,
            DeliveredBy::SessionStart,
            DeliveredBy::Message,
        ]
        .into_iter()
        .find(|by| by.way() == way)
    }
}

/// Where a launch took a place's recipients from, the first of these
/// that gave any: the recipients the launch named, `FLUME_RECIPIENT` in
/// the launching command's environment, the address of the role's run
/// the launching command runs in, the address the standing agent the
/// launching command ran in holds, with that agent and the source that
/// declares it, the session the launching command ran in as the
/// terminal names it, or the answerer behind the place's stream, with
/// the source that declares it (7, 132, 190, 193, 214).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "from", rename_all = "kebab-case")]
pub enum RecipientsFrom {
    Launch,
    Environment,
    Session,
    Answerer {
        source: String,
    },
    /// The address a source gives the standing agent the launch ran in:
    /// `agent` the agent's name in its session, `source` the source that
    /// declares it standing for the address (7, 132; core.28).
    Standing {
        agent: String,
        source: String,
    },
    /// A base place's fix takes its base place's recipients, who asked for
    /// the work (43, 203; core.54).
    BasePlace,
    /// A launch from a role's run, naming no recipient, reports to the
    /// run's address (7, 132, 214).
    RoleRun,
}

/// Where a launch read its base's revision (9, 56, 126, C.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BaseFrom {
    /// Where the merge queue's profile says the base lives, the merge
    /// queue landing it.
    MergeQueue,
    /// `origin/<base>`, after flume's own fetch.
    Origin,
    /// The host's own branch, the repository having no remote `origin`.
    NoOrigin,
    /// The host's own branch, `origin` holding no such branch.
    OriginLacks,
}

/// What a launch fixed of a place: the parts flume's store holds, and its
/// materials, which the store names by their digest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaceRecord {
    /// The place on its host, by its location, which the core gives a place
    /// it read: no event holds it.
    #[serde(skip)]
    pub id: PlaceId,
    /// What the launch fixed that the store does not hold: the repository's
    /// folder, the location, the kind with its prompts, the binding, the
    /// brief and the settings.
    pub materials: Material<Materials>,
    /// The digest of the place's location, by which flume finds the live
    /// place at a location.
    #[serde(rename = "location")]
    pub location_digest: String,
    /// The repository as flume's store names it: its `owner/name` on its
    /// forge, or its id where it has no forge origin.
    #[serde(rename = "repository")]
    pub repository_key: String,
    /// The repository's address, `<owner>/<name>`, as the launch read it
    /// from its clone's origin; none where the clone had no forge origin.
    /// No other part of the origin's URL is kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// The kind as it resolved at the launch, by its name, version,
    /// identity and stages by name; the kind whole is a material.
    pub kind: KindHeld,
    pub declared: Declared,
    pub name: String,
    pub branch: String,
    pub base: String,
    /// The base's revision the place was cut from (9).
    pub base_revision: Revision,
    /// Where the launch read the base's revision.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_from: Option<BaseFrom>,
    pub mark: Option<String>,
    pub hold: Vec<String>,
    pub hold_submission: bool,
    /// The words of each hold the launch put, by stage name (7, 130).
    #[serde(default)]
    pub hold_words: BTreeMap<String, String>,
    /// The recipients of the place's ends, as the launch fixed them (7,
    /// 8, 43, 193).
    #[serde(default)]
    pub recipients: Vec<String>,
    /// Where the launch took its recipients from, the first of the four
    /// that gave any; none for a role's run, which has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipients_from: Option<RecipientsFrom>,
    /// The stream the place runs in, fixed at its launch, and where it
    /// came from (8, 143).
    pub stream: StreamHeld,
    /// The intent the place serves, as its launch named it or its
    /// repository and base give it (147).
    pub intent: IntentKey,
    /// For a place flume launched as a base place's fix, that base place,
    /// the fix's number and why; none for any other place (203).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fix_of: Option<FixOf>,
    /// The token the place's launch took, by which its ends' deliveries are
    /// keyed, so two launches of one place never share a key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    /// A standing role's checkouts, one for each repository its entry
    /// names, in its order, the first the place's own repository; none for
    /// every other place.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub checkouts: Vec<CheckoutHeld>,
}

/// The kind a place runs as, by name: its name, its version, its identity
/// `<source>/<name>@<version>` where the launch kept one, and its stages by
/// name in order, none for a statechart kind.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KindHeld {
    pub name: String,
    pub version: u32,
    pub identity: Option<String>,
    pub stages: Vec<String>,
}

impl KindHeld {
    /// The kind by name, as `kind` and where it came from give it.
    pub fn of(kind: &Kind, from: Option<&KindFrom>) -> KindHeld {
        KindHeld {
            name: kind.name.clone(),
            version: kind.version,
            identity: from.map(|from| from.identity.spelled.clone()),
            stages: kind.stages.iter().map(|stage| stage.name.clone()).collect(),
        }
    }
}

impl std::fmt::Display for KindHeld {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}

/// A checkout of a standing role's place as its wake fixed it and its
/// starts moved it: the repository by its location on the host, its
/// address where its clone had one, its folder under the place's
/// location, its base, its binding as the wake read it, the revision it
/// stands detached at, where its base was read, when it was last moved,
/// none until a start moved it, and its last move not made, none once a
/// later move is made (9, 21, 56, 126, 193, 213; core.55).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckoutHeld {
    /// The repository's folder on the host, a material.
    pub repository: Material<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    pub folder: String,
    pub base: String,
    /// The binding as the wake read it, a material.
    pub binding: Material<Binding>,
    pub revision: Revision,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_from: Option<BaseFrom>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moved_at: Option<Seconds>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unmoved: Option<Unmoved>,
}

/// A checkout's move not made: when, the base's tip it was not moved
/// to, none where the base could not be read, and why, the fetch's or
/// the profile's words (193, 213; core.18).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unmoved {
    pub at: Seconds,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tip: Option<Revision>,
    pub reason: String,
}

impl CheckoutHeld {
    /// The checkout as the place seam is handed it, under the place's
    /// `location`: its own location, on no branch (80, 193).
    pub fn place_ref(&self, location: &str) -> PlaceRef {
        PlaceRef {
            repository: self.repository.value().clone(),
            location: format!("{location}/{}", self.folder),
            branch: String::new(),
            base: self.base.clone(),
        }
    }
}

/// An intent's key: the name a launch gave it, else the repository and
/// base the place is cut from, each with the digest that names the
/// intent's document on the host, the SHA-256 in hex of `name:<name>` or
/// `base:<repository id>:<base>` (147, 153).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "from", rename_all = "kebab-case")]
pub enum IntentKey {
    /// The launch named it.
    Launch { name: String, digest: String },
    /// The launch named none: the repository and base give it.
    Base {
        repository: String,
        base: String,
        digest: String,
    },
}

impl IntentKey {
    /// The digest that names the intent's document (153).
    pub fn digest(&self) -> &str {
        match self {
            IntentKey::Launch { digest, .. } | IntentKey::Base { digest, .. } => digest,
        }
    }
}

impl PlaceRecord {
    /// The repository as the host's configuration names it: by the
    /// address its launch kept, else by its folder (143, C.7).
    pub fn repository_name(&self) -> RepositoryName {
        RepositoryName {
            address: self.address.clone(),
            folder: self.materials.repository.clone(),
        }
    }

    pub fn place_ref(&self) -> PlaceRef {
        PlaceRef {
            repository: self.materials.repository.clone(),
            location: self.materials.location.clone(),
            branch: self.branch.clone(),
            base: self.base.clone(),
        }
    }

    /// Whether the place is a standing role's, holding a checkout of each
    /// repository its entry names and no branch (193).
    pub fn standing_role(&self) -> bool {
        !self.checkouts.is_empty()
    }

    /// The place as its agents' identities name it, `<kind>--<name>`.
    pub fn short(&self) -> String {
        format!("{}--{}", self.kind.name, self.name)
    }

    /// The key of the delivery of its end `of`, `<kind>--<name>/<token>/<end
    /// key>`, so two launches of one place never share one; none while it
    /// holds no token, as a document written before (43, C.7; weir 101).
    pub fn delivery_key(&self, of: &EndOf) -> Option<String> {
        let token = self.token.as_ref()?;
        Some(format!("{}/{token}/{}", self.short(), of.end_key()))
    }

    /// The first line of its brief that holds anything, trimmed; none
    /// where it has no brief or a blank one (43; design 9).
    pub fn brief_line(&self) -> Option<&str> {
        self.materials
            .brief
            .as_deref()?
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
    }
}

/// Where a place stands as a whole.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    /// Being made by a launch, the command named.
    Making {
        by: String,
    },
    Live,
    /// Its work is over (63); `kept` names what keeps it from removal.
    Over {
        over: Over,
        kept: Option<Kept>,
    },
    /// Removed, its branch and held state still to go (66), since `at`.
    Gone {
        over: Over,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at: Option<Seconds>,
    },
    /// Its worktree and branch removed, its document kept apart from a
    /// live place's for the ends pending for `pending_for`, since `at`
    /// (43, 62, 66).
    Tidied {
        over: Over,
        at: Seconds,
        pending_for: Vec<String>,
    },
}

/// Why a place's work is over (63).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Over {
    Landed { commit: Revision },
    Dropped,
    Done,
}

impl Over {
    /// Its word: `landed`, `dropped` or `done` (43, 63).
    pub fn word(&self) -> &'static str {
        match self {
            Over::Landed { .. } => "landed",
            Over::Dropped => "dropped",
            Over::Done => "done",
        }
    }
}

/// Why a place whose work is over still stands (64 to 66, 68).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kept {
    /// What the place holds, a material, since no event holds a path.
    Holds {
        holds: Material<Holds>,
    },
    Teardown {
        step: String,
        words: String,
    },
    AgentLive {
        identity: String,
    },
    Unreadable {
        reason: String,
    },
    /// A process of the host runs the conversation of its last
    /// conversation start, each as the agent profile's live read it, or
    /// what could not be read where it could not read whether one does
    /// (64, 207; core.18).
    SessionRuns {
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        processes: Vec<LiveProcess>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        unread: Option<String>,
    },
}

/// Where a stage stands (vocabulary: stage state).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StageState {
    NotReached,
    OnHold,
    WaitingOnReadiness,
    /// Due to start, waiting for room on the host (70).
    WaitingForRoom,
    Refused,
    /// Its agent opened, and not yet said it started (35, 135).
    Starting,
    Started,
    Begun,
    NeverBegun,
    Stuck,
    Lost,
    Stopped,
    Delivered,
    /// A repetition of a repeating stage delivered its group, its agent
    /// to be ended, and a task of the change still unticked: the next
    /// repetition is due, and nothing of the stage has ended (140).
    Repeating,
    EndedShort,
    Finished,
    /// Its kind hibernates it, and its agent was ended with its session
    /// kept, once idle past its hibernate time or at its caller's word:
    /// the stage neither ended nor moved on, and a resume, a message or a
    /// caller's word resumes it (212, 213).
    Hibernating,
}

impl StageState {
    const ALL: [StageState; 17] = [
        StageState::NotReached,
        StageState::OnHold,
        StageState::WaitingOnReadiness,
        StageState::WaitingForRoom,
        StageState::Refused,
        StageState::Starting,
        StageState::Started,
        StageState::Begun,
        StageState::NeverBegun,
        StageState::Stuck,
        StageState::Lost,
        StageState::Stopped,
        StageState::Delivered,
        StageState::Repeating,
        StageState::EndedShort,
        StageState::Finished,
        StageState::Hibernating,
    ];

    /// The state's word in an end's key, `ended-short` for
    /// [`StageState::EndedShort`] (43).
    pub fn word(self) -> &'static str {
        match self {
            StageState::NotReached => "not-reached",
            StageState::OnHold => "on-hold",
            StageState::WaitingOnReadiness => "waiting-on-readiness",
            StageState::WaitingForRoom => "waiting-for-room",
            StageState::Refused => "refused",
            StageState::Starting => "starting",
            StageState::Started => "started",
            StageState::Begun => "begun",
            StageState::NeverBegun => "never-begun",
            StageState::Stuck => "stuck",
            StageState::Lost => "lost",
            StageState::Stopped => "stopped",
            StageState::Delivered => "delivered",
            StageState::Repeating => "repeating",
            StageState::EndedShort => "ended-short",
            StageState::Finished => "finished",
            StageState::Hibernating => "hibernating",
        }
    }

    fn from_word(word: &str) -> Option<StageState> {
        StageState::ALL
            .into_iter()
            .find(|state| state.word() == word)
    }

    /// The stage ended: delivered, ended short or finished.
    pub fn ended(self) -> bool {
        matches!(
            self,
            StageState::Delivered | StageState::EndedShort | StageState::Finished
        )
    }

    /// The stage runs: its agent started and its end not yet read.
    pub fn running(self) -> bool {
        matches!(
            self,
            StageState::Starting | StageState::Started | StageState::Begun | StageState::Stuck
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageHeld {
    pub name: String,
    pub state: StageState,
    /// How many times the stage has started (48).
    pub starts: u32,
    /// The part a refused stage could not fill (27).
    pub refused_part: Option<String>,
    /// The setting a stage was refused at its start for, with its layer:
    /// a program no agent profile binds, or a variable its account names
    /// that the host user's login environment lacks (27, 32, 144).
    #[serde(default)]
    pub refused_setting: Option<String>,
    pub end: Option<StageEnd>,
    pub start: Option<StartHeld>,
    /// Since when the stage has stood in its state, so since when it
    /// waits, on its caller or for room on the host (56, 70, 130).
    #[serde(default, alias = "waiting_since")]
    pub since: Option<Seconds>,
    /// What a stage waiting for room starts with, and its place in the
    /// host's queue (70).
    #[serde(default)]
    pub room: Option<RoomWait>,
    /// The start the stage's deliverable counts from, the first of its
    /// starts since it last delivered; none once it delivers or a fix
    /// round sends the place back to it, and in a document written
    /// before, so its next start begins one (25, 112, 129).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub counts: Option<Counted>,
    /// For a session of a statechart kind's stage, its stage, entry,
    /// number, file and declaration; none for a simple kind's stage, and
    /// in a held state written before (175).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<ChartSession>,
}

/// The start a stage's deliverable counts from, the first of the stage's
/// starts since it last delivered, or for a repetition the first start
/// given its group: its number, when it began, the branch's head it began
/// at and how many lines `made.jsonl` held then (25, 129, 140).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Counted {
    /// The number of the start that began the count.
    pub start: u32,
    /// When that start began, which a report's write time is read
    /// against (25).
    pub at: Seconds,
    /// The branch's head that start began at, which a commit since, the
    /// newest commit touching the change and a committed report are read
    /// against (24, 25).
    pub head: Revision,
    /// How many lines `made.jsonl` held when that start began: the lines
    /// after them count (129).
    pub made_from: usize,
}

/// A stage waiting for room on the host (70).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomWait {
    /// The order it came to wait in, host-wide, so equals in priority
    /// start in the order they came to wait.
    pub order: u64,
    /// The words it starts with: a fix round's or a retry's (49, 112).
    pub words: Option<String>,
    /// For a stage waiting after its agent stopped at its account's usage
    /// limit, or after a caller's retry of a conversation reported lost,
    /// that start, why it ended and whether the next may carry its
    /// conversation; none for any other wait, so no other start carries
    /// one (30, 49, 146, 179).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carry: Option<CarryFrom>,
    /// For a stage whose start would carry a conversation, or start a
    /// lost conversation afresh, each process of the host the agent
    /// profile's live last read running that conversation; none where it
    /// read none, and in a wait written before (49, 207).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub live: Vec<LiveProcess>,
    /// What the agent profile's live last could not read, so the stage
    /// waits as if a process ran its conversation, naming a variable and
    /// never a path; none where it read, and in a wait written before
    /// (207; core.30).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live_unread: Option<String>,
}

/// A stage's wait to carry the conversation of a start whose agent
/// stopped at its account's usage limit or was reported lost: that start,
/// why it ended, whether the next start may carry its conversation, and
/// why not where it may not (49, 146, 179, S79).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CarryFrom {
    /// The start whose agent stopped at its account's usage limit, whose
    /// conversation was reported lost, or whose agent hibernated (213).
    pub start: Identity,
    /// Why that start ended, spent in a wait written before.
    #[serde(default, skip_serializing_if = "CarryCause::is_spent")]
    pub cause: CarryCause,
    /// Whether the next start may carry its conversation.
    pub carry: bool,
    /// Why it does not, where it may not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// What resumed a hibernated start: its caller's resume, a message
    /// or its answer; none for any other carry, and in a wait written before
    /// (213).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resumed_by: Option<ResumedBy>,
}

/// Why the start whose conversation a start carries ended: its agent
/// stopped at its account's usage limit, its conversation was reported
/// lost and its caller retried it, or its agent hibernated and a resume
/// carries it (49, 146, 179, 213). Spent is written by no
/// field, so a wait or a conversation written before reads as spent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CarryCause {
    #[default]
    Spent,
    Lost,
    /// Its agent was hibernated, and a resume carries its session (213).
    Hibernated,
}

impl CarryCause {
    pub fn name(self) -> &'static str {
        match self {
            CarryCause::Spent => "spent",
            CarryCause::Lost => "lost",
            CarryCause::Hibernated => "hibernated",
        }
    }

    pub fn is_spent(&self) -> bool {
        *self == CarryCause::Spent
    }
}

/// A process of the host running a conversation, as an agent profile's
/// live reads it: its id, and when it started by the host's clock (207).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveProcess {
    pub pid: u32,
    pub started: Seconds,
}

/// A stage's end as reported when it ended (43).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageEnd {
    pub head: Option<Revision>,
    /// The report as read, a material.
    pub report: Option<Material<String>>,
    /// A stop-short's words, whole (42).
    pub words: Option<String>,
    /// Whether the stop-short needs an answer or found work (41, 131).
    #[serde(default)]
    pub needs: Option<StopKind>,
    /// The role's address, whole, a stop-short named as the one its words
    /// are for, which its end goes to in place of the place's recipients;
    /// none where it named none (41, 43, 132).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub addressee: Option<String>,
    /// For a stuck, lost or never-begun end, the agent's last words as its
    /// own record held them, a material.
    #[serde(default)]
    pub last_words: Option<Material<String>>,
    /// For a stuck, lost or never-begun end, the commits on the place's
    /// branch since the start (43).
    #[serde(default)]
    pub commits: Vec<Revision>,
    /// For a never-begun end, what the terminal showed of the agent, a
    /// material.
    #[serde(default)]
    pub screen: Option<Material<String>>,
    /// What the stage's run recorded it made since the start, each line as
    /// written, a material.
    #[serde(default)]
    pub made: Material<Vec<Made>>,
    /// For a repetition of a repeating stage that ended short, stuck, lost
    /// or never begun, the task group it was given; boxed, so a material.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<Material<GroupHeld>>,
    /// For a start never begun because its agent began without its
    /// settings a second time in a row, how it began otherwise, by its
    /// variables' names alone (35, 161); boxed, so an end stays small.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unsettled: Option<Box<Unsettled>>,
    /// For a conversation's stage read lost while an agent the terminal
    /// brought back stands in its last start's pane, that flume left that
    /// agent there, sent nothing (43, 77; core.10).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub left_in_pane: bool,
    /// For a stop-short needing an answer whose agent was kept open for
    /// it, the time it is kept open until: its stop-short's time and its
    /// start's `keep_open`; none where it was not kept open, and in an end
    /// written before (198).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open_until: Option<Seconds>,
    /// For an agent kept open, when and why a settle read it let go, once
    /// one did (198).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed: Option<SessionClosed>,
}

/// One line a stage's run wrote of what it made (129): a JSON object
/// naming the thing, kept whole with every field as the run wrote it, or
/// a line that is no such object, kept as its text so the run's mistake
/// is seen and not dropped. flume builds, checks and rewrites no address
/// of it (core.23).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Made {
    Thing(serde_json::Map<String, serde_json::Value>),
    Text(String),
}

impl Made {
    /// A line of `made.jsonl` as flume carries it.
    pub fn read(line: &str) -> Made {
        match serde_json::from_str::<serde_json::Value>(line) {
            Ok(serde_json::Value::Object(thing))
                if thing.get("name").is_some_and(serde_json::Value::is_string) =>
            {
                Made::Thing(thing)
            }
            _ => Made::Text(line.to_string()),
        }
    }

    /// The thing's name, none for a line that names none.
    pub fn name(&self) -> Option<&str> {
        match self {
            Made::Thing(thing) => thing.get("name").and_then(serde_json::Value::as_str),
            Made::Text(_) => None,
        }
    }
}

/// One start of a stage and its agent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartHeld {
    pub n: u32,
    pub started_at: Seconds,
    /// The branch's head when the stage started (25).
    pub start_head: Revision,
    /// How many lines `made.jsonl` in the place's folder held when the
    /// stage started: the lines after them are this start's (129).
    #[serde(default)]
    pub made_from: usize,
    /// A retry's or a failed submission's words.
    pub words: Option<String>,
    pub identity: Identity,
    /// Its secret, a material, which no event holds.
    pub secret: Material<Secret>,
    pub program: String,
    /// The settings it started with, each value as its layer wrote it, a
    /// material.
    pub settings: Material<Settings>,
    /// Each setting's layer and value as written, by `program`, `model`,
    /// `effort`, `instructions` or `env.<NAME>`, a variable's from its
    /// account and its value [`crate::SET`], so no value is kept, a
    /// material.
    #[serde(default)]
    pub from: Material<BTreeMap<String, Given>>,
    /// The account it runs under, none where its stream and the host
    /// name no pool (144, 145).
    pub account: Option<AccountHeld>,
    /// What its agent is to run under, which the agent's word that it
    /// started is compared with: its program, its account and each
    /// variable's digest keyed by its secret, never a value (161).
    pub start_record: StartRecord,
    /// The agent's own record, once a reading names it (77).
    pub record: Option<String>,
    pub prompt: Prompt,
    /// Started and not yet read ended.
    pub live: bool,
    pub begun_at: Option<Seconds>,
    /// flume's first reading of the agent quiet with nothing delivered
    /// (44).
    pub first_quiet: Option<Seconds>,
    pub last_head: Revision,
    pub last_head_move: Seconds,
    /// Reported working past its limit (118).
    pub past_limit: bool,
    /// The command a person runs in the place to start the agent, where the
    /// terminal printed it rather than ran it, a material.
    #[serde(default)]
    pub printed: Option<Material<String>>,
    /// For a repetition of a repeating stage, the task group it was given:
    /// the first holding a task unticked at `start_head`, or none where
    /// every task was ticked there, a material.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<Material<GroupHeld>>,
    /// Each role's address, whole, its prompt listed for a stop-short to
    /// name, in the prompt's order, read from the host's sources at the
    /// start; none where it listed none, and in a start written before
    /// (28, 41, 193).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub may_name: Vec<String>,
    /// The command of flume's opening the agent, as the host names it,
    /// until the terminal's open answers: while it lives, the terminal may
    /// still be bringing the program up, and no other command sends the
    /// prompt or answers the program's questions (34, 35, 37).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opening: Option<String>,
    /// The question the agent's program shows a person before it takes
    /// its prompt, which flume does not answer, as the terminal last read
    /// it: the place waits on a person while it shows (34, 35).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dialog: Option<Dialog>,
    /// When flume answered the folder-trust question the agent's program
    /// asked once its open returned, where it did: a start answers it
    /// once, and a question shown again is a dialog a person answers (34,
    /// 35).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trusted: Option<Seconds>,
    /// For a start after its stage's agent stopped at its account's usage
    /// limit, or after a caller's retry of a conversation reported lost,
    /// whether it carries that agent's conversation, or why not; none for
    /// any other start (49, 56, 146, 179).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conversation: Option<Conversation>,
    /// The session its agent opened in, with where it came from; none
    /// for an agent opened beside a pane, and in a start written before
    /// (56, 107, 143).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<SessionHeld>,
    /// The label its place started under, with where it came from, which
    /// its agent counts toward until it ends; none where it had none, and
    /// in a start written before (56, 180, 181).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<LabelHeld>,
    /// The terminal its agent opened in, with where it came from; none in
    /// a start written before, which is the host's (56, 190).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terminal: Option<ProfileHeld>,
    /// Its program's own settings beyond the keys its settings hold: each
    /// file a layer named for its program, and how its command passed the
    /// keys; none where no layer gave its program an entry, and in a start
    /// written before, a material.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own: Option<Material<OwnHeld>>,
    /// How many answers its agent took in its session, each handed to it
    /// while it was kept open; zero, written by no field, in a start
    /// written before (42, 198).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub answered: u32,
    /// Its agent hibernated: since when, why, and the account it ran
    /// under; none while it has not, and in a start written before (212).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hibernated: Option<HibernationHeld>,
    /// Each resume of the start, in order, the last its current agent's;
    /// none for a start never resumed, and in a start written before
    /// (56, 213).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub resumes: Vec<ResumeHeld>,
    /// Until when a message is being handed to its agent, marked in one
    /// write before the message reads the agent and cleared once it ends:
    /// no settle hibernates the agent, and no caller's hibernate is taken
    /// unforced, while it stands (54, 212).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handing: Option<Seconds>,
    /// Each message to its place waiting for its agent's take, where its
    /// agent's profile offers deliver, in the order sent; none in a start
    /// written before (53, 54, 75, 215).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub messages: Vec<MessageHeld>,
    /// The earlier start of its stage its deliverable counts from, where
    /// it began at one: none where it counts from itself, and in a start
    /// written before (25, 129, 140).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub counts: Option<Counted>,
    /// Its span in its place's trace, 16 hex digits, named as the write
    /// that claims it is made, before its agent's command is built; none
    /// in a start written before, until its next write (217, 219).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub span: Option<String>,
    /// Since when a settle read its agent asking a person, none while it
    /// is not (90, 217).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asking_since: Option<Seconds>,
}

impl StartHeld {
    /// The start its deliverable counts from: its `counts`, or else its
    /// own number, time, head and lines of `made.jsonl` (25, 129).
    pub fn counted(&self) -> Counted {
        self.counts.clone().unwrap_or_else(|| self.own_count())
    }

    /// This start's own point, which a count it begins holds (25, 129).
    pub fn own_count(&self) -> Counted {
        Counted {
            start: self.n,
            at: self.started_at,
            head: self.start_head.clone(),
            made_from: self.made_from,
        }
    }
}

/// A start's agent hibernated: since when, why, and the account it ran
/// under, none where it ran under none (212).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HibernationHeld {
    pub since: Seconds,
    pub why: HibernatedBy,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
}

/// Why a start's agent hibernated: idle past its hibernate time, at its
/// caller's word, or at the end of its keep-open wait (198, 212).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HibernatedBy {
    Idle,
    Caller,
    KeptOpen,
}

impl HibernatedBy {
    pub fn name(self) -> &'static str {
        match self {
            HibernatedBy::Idle => "idle",
            HibernatedBy::Caller => "caller",
            HibernatedBy::KeptOpen => "kept_open",
        }
    }
}

/// One resume of a start: when, what started it, its agent's identity,
/// the words it was given, none at a bare resume, and whether it carried
/// the start's conversation or why not (56, 213).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResumeHeld {
    pub at: Seconds,
    pub by: ResumedBy,
    pub identity: Identity,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
    pub conversation: Conversation,
}

/// What resumed a hibernating stage: its caller's resume, a message, the
/// answer to the stop-short its agent waits on, or a batch pending at
/// its role's address (213, 214).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResumedBy {
    Caller,
    Message,
    Answer,
    Delivery,
}

impl ResumedBy {
    pub fn name(self) -> &'static str {
        match self {
            ResumedBy::Caller => "caller",
            ResumedBy::Message => "message",
            ResumedBy::Answer => "answer",
            ResumedBy::Delivery => "delivery",
        }
    }
}

/// A message to a place waiting on its start for its agent's deliver
/// part: its words, when it was sent, who sent it where the sending
/// command named one, and when the agent took it, none until it did (53,
/// 54, 215).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageHeld {
    pub words: String,
    pub at: Seconds,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub taken_at: Option<Seconds>,
}

/// A start's own settings beyond its keys: each file a layer named for
/// its program, most specific first, and how its command passed the keys,
/// its arguments naming the files it lists, none where it passed none or
/// until it is opened (56, 195, 196).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnHeld {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<crate::OwnFile>,
    /// The program's own settings as the layers resolved them, which its
    /// profile takes when the start's command is resolved again.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub keys: BTreeMap<String, serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub passed: Option<String>,
}

/// Whether a start carries the conversation of its stage's start before
/// it, whose agent stopped at its account's usage limit or was reported
/// lost: that start's number, why it ended, and why not where it does not
/// (49, 56, 146, 179).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conversation {
    /// The number of the start whose agent stopped or was lost.
    pub from: u32,
    /// Why that start ended, spent in a conversation written before.
    #[serde(default, skip_serializing_if = "CarryCause::is_spent")]
    pub cause: CarryCause,
    pub carried: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// A question an agent's program shows a person before it takes its
/// prompt, its words as the terminal shows them, and since when flume
/// read it shown (34, 35).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dialog {
    pub words: String,
    pub since: Seconds,
}

/// What a start's agent is to run under (161): the program its settings
/// resolved, the account it runs under, none where it has none, and, by
/// each variable's name, the variable's digest, HMAC-SHA256 keyed by the
/// start's secret over its name, a zero byte and its value, in hex. It
/// covers each variable of the start's resolved environment and
/// `FLUME_AGENT`, `FLUME_PLACE` and `FLUME_STAGE`; never `PATH` or `SHELL`,
/// which a terminal sets for its own sake, the login environment beneath
/// the settings, or `FLUME_SECRET`, which the started ack checks itself.
/// No value is kept, and no guessed value is tested against a digest
/// without the secret (core.30). Its mode is the value the start's
/// profile passes, none where the settings give no mode, and in a record
/// written before (161, 162). Its session is the one the start resumes,
/// none where it carries no conversation, and in a record written before
/// (161, 179).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartRecord {
    pub program: String,
    pub account: Option<String>,
    pub env: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
}

/// The account a start runs under: its pool, its name, and whether the
/// intent's affinity, the pool's strategy or the conversation it carries
/// chose it (144, 145, 147).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountHeld {
    pub pool: String,
    pub name: String,
    pub from: AccountFrom,
}

/// What chose a start's account (145, 147): the intent's affinity, the
/// pool's strategy, or, for a lost conversation's start, the account its
/// lost start ran under, which holds its conversation (145, 179).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccountFrom {
    Affinity,
    Strategy,
    Conversation,
}

/// A move from one account to another: of a stage, whose start went to
/// another account than its last, or of an intent, whose affinity moved;
/// why, and when. The agents after it start without the earlier
/// account's cache (56, 145 to 147). A stage's move after its agent
/// stopped at its account's usage limit says whether its conversation
/// went with it, none for any other (56, 179). A move off an account past
/// its threshold names the window that held it and when that window
/// resets, none for any other and on a move recorded before (185).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountMove {
    #[serde(flatten)]
    pub on: MoveOn,
    pub from: String,
    pub to: String,
    pub why: MoveWhy,
    pub at: Seconds,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carried: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<Seconds>,
}

/// What moved between accounts: a stage, or the intent's affinity for
/// the program whose account moved, none on a move recorded before an
/// intent kept an account per program (147).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "on", rename_all = "snake_case")]
pub enum MoveOn {
    Stage {
        stage: String,
    },
    Intent {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        program: Option<String>,
    },
}

/// Why a start went to another account: the one before was spent, past
/// its threshold, or at its own bound (145, 146, 185).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MoveWhy {
    Spent,
    Threshold,
    Full,
}

impl MoveWhy {
    pub fn name(self) -> &'static str {
        match self {
            MoveWhy::Spent => "spent",
            MoveWhy::Threshold => "threshold",
            MoveWhy::Full => "full",
        }
    }
}

/// The task group a repetition was given, as the change gave it at the
/// start's head: its place among the change's groups, its number, its
/// title and its tasks' texts (86, 140).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupHeld {
    /// Its index among the change's groups.
    pub index: usize,
    #[serde(default)]
    pub number: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub tasks: Vec<String>,
}

/// A send-back awaiting its stage's start: the stage, by its index, and the
/// words it starts with.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackHeld {
    pub index: usize,
    pub words: String,
}

/// A landing kind's submission as flume keeps it, with no wait held on
/// it (48, 111, 112, 124, 133).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubmissionHeld {
    /// The last stage delivered and its submission is to be made.
    pub due: bool,
    /// How many times flume submitted the place (48), each counted in the
    /// write that records the merge queue's answer to it, so no reader
    /// finds a submit counted without its answer.
    pub submits: u32,
    /// flume called the merge queue to submit the place and has not yet
    /// recorded its answer: marked, with no count, before the call, so a
    /// command stopped during the call leaves it known, and cleared in
    /// the write that counts the submit with its answer (48, 111).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub submitting: bool,
    /// How many send-backs the place has taken (112).
    pub send_backs: u32,
    /// The submission flume last made, by the merge queue's id, so a
    /// withdrawal of it is told from a hand's (99, 112); for a request,
    /// the entry its intake took it in as, once read.
    #[serde(default)]
    pub id: Option<String>,
    /// The request the merge queue answered flume's last submit with, a
    /// forge's pull request by its number, where it takes the base's work
    /// as requests: the submission is the entry an intake takes it in as
    /// (124, C.6).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request: Option<String>,
    /// The newest submission of the branch the merge queue held when the
    /// place was launched, and again before each submit of flume's, by
    /// its id: an earlier place's of the same name, or the entry of the
    /// place's submission before, which this place never reads as its
    /// own (3, 99, 124, 132).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    /// The last outcome flume collected, or its refusal at submit.
    pub verdict: Option<Verdict>,
    /// The stage the last outcome sent the work back to, by its index, and
    /// the words it starts with once the outcome is confirmed; none once a
    /// start of it is begun (`flume-confirms-an-outcome-only-once-it-acted-on-it`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub back: Option<BackHeld>,
    /// Why the place waits for its caller's retry or drop (112, 130).
    pub waiting: Option<String>,
    /// Since when it has waited so (56, 130).
    #[serde(default)]
    pub waiting_since: Option<Seconds>,
    /// Why the place's inbox could not be read at the last settle that
    /// read it, which acted on nothing (133, 68).
    #[serde(default)]
    pub unread: Option<String>,
    /// Each branch the place's inbox passed over at the last settle that
    /// read it, with its words, its outcomes left pending for a later
    /// one; the outcomes of every other branch were acted on (133).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub passed_over: Vec<PassedOver>,
    /// The place's wait in `waiting` is a held landing's: the forge
    /// refused the landing of its open submission, which the merge queue
    /// holds, and the place waits on its caller; false in a state written
    /// before (112, 130; core.58).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub landing_refused: bool,
    /// The outcome the merge queue decided at once for the last submit,
    /// as its `Submitted` holds it, until flume acts on it; none for an
    /// open or a refused submission.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decided: Option<DecidedHeld>,
}

/// The outcome the merge queue decided at once for a submit: its verdict,
/// the base's revision it tested a conflict against, or its words where it
/// holds the landing; and the key its confirm names.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecidedHeld {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verdict: Option<Verdict>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub onto: Option<Revision>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confirm: Option<String>,
}

impl SubmissionHeld {
    /// Whether flume submitted the place or is submitting it now (48).
    pub fn made(&self) -> bool {
        self.submits > 0 || self.submitting
    }
}
