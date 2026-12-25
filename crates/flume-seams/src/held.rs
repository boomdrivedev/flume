//! A place's held state: one document per place in the store
//! (flume-keeps-its-held-state-on-its-host-outside-every-repository). It
//! is enough on its own that a restart loses nothing
//! (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
//! It keeps no fact of a deliverable, a change or a submission between
//! asks (status-reads-each-fact-where-it-lives-and-changes-nothing). A
//! stage's end keeps only what was reported at that moment.

use crate::{
    is_address, Binding, Contester, Declared, Forecast, Given, Holds, Identity, Kind, KindFrom,
    KindIdentity, KindSettings, LabelHeld, PassedOver, PlaceId, PlaceRef, ProfileHeld, Prompt,
    Readiness, RepositoryName, Revision, Seconds, Secret, SessionHeld, Settings, Stage, StopKind,
    StreamHeld, Unsettled, Verdict,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeldState {
    pub place: PlaceRecord,
    pub phase: Phase,
    /// Each readiness step's outcome and words.
    pub readiness: Readiness,
    pub stages: Vec<StageHeld>,
    /// The stage the place most recently started.
    pub current: Option<usize>,
    pub submission: SubmissionHeld,
    /// Each end flume asked for that the agent did not take.
    pub failures: Vec<String>,
    /// The place's priority, higher first: its launch's, changed by its
    /// caller after.
    #[serde(default)]
    pub priority: i64,
    /// Where its priority came from, written in the write that sets the
    /// priority; read as its launch's where a document holds none, as one
    /// written before does
    /// (status-gives-each-fact-of-each-place-with-where-it-came-from,
    /// an-upgrade-of-flume-or-sluice-starts-with-no-state).
    #[serde(default)]
    pub priority_from: PriorityHeld,
    /// The clues last shown for the place, so a settle shows them again
    /// only when they change. Never read to decide anything.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shown: Option<String>,
    /// Every end the place has had, in order, each recorded once by its
    /// key with what flume read of it, and each delivery of it. An end is
    /// pending for every recipient it has no delivery to
    /// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
    #[serde(default)]
    pub ends: Vec<EndHeld>,
    /// The role's address `<stream>/<role>` a role's run serves, by
    /// which a command run in it collects for the address. None for any
    /// other place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    /// Each hold on a stage or the submission, the launch's and those put
    /// after it, with its words and since when, a retry naming its stage
    /// or the submission ending it and nothing else; and the hold on the
    /// move the place waits on, with its words, since when and its bound,
    /// ended by the move made, a retry or a drop, and lapsed at its bound
    /// (a-stage-or-submission-on-hold-runs-only-on-a-retry-that-names-it).
    #[serde(default)]
    pub holds: Vec<Hold>,
    /// The move the place waits on its caller for, since when, and
    /// whether a settle read it stalled. None when it waits on nobody
    /// (a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waiting: Option<Waiting>,
    /// How long the place waits on its caller under no hold's words
    /// before it is stalled: the launch's bound, five minutes when it
    /// sets none.
    #[serde(default = "stall_after")]
    pub stall_after: Seconds,
    /// Why a role's address this place has an end pending for was not
    /// woken at the last settle, by the address: no source declaring a run
    /// for it, or the wake's launch refused. Gone once it is woken
    /// (a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub unwoken: BTreeMap<String, String>,
    /// Each move of a stage of the place, or of its intent at a start of
    /// the place's, from one account to another, in order.
    pub moves: Vec<AccountMove>,
    /// Each start of the place's whose agent began without the settings
    /// its start recorded, in order, by its variables' names alone
    /// (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
    pub unsettled: Vec<UnsettledStart>,
    /// Each start of the place's that carried its stage's conversation and
    /// did not begin, in order, with what happened: its stage started
    /// afresh after it
    /// (a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub uncarried: Vec<UncarriedStart>,
    /// Each terminal a start of the place's opened its agent in, each
    /// once, as it was first opened in, so the place is tidied in each
    /// whatever later starts of its stages record. None in a place
    /// written before, whose stages' starts say theirs
    /// (when-a-place-goes-what-the-terminal-made-for-it-goes-and-nothing-a-person-put-there).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub terminals: Vec<ProfileHeld>,
    /// For a base place whose kind names a fix, the newest forecast a
    /// settle read of its branch against its base, and when, written only
    /// when its outcome, its head or its base's revision changed. None
    /// for any other place, and in a held state written before
    /// (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forecast: Option<ForecastHeld>,
    /// For a base place, each fix flume launched for it, in order of its
    /// number, each written before its launch and its end written by the
    /// fix's own settle. None for any other place, and in a held state
    /// written before.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fixes: Vec<BaseFix>,
    /// For a base place whose take's, forecast's or submission's conflict
    /// named entries still in the merge queue, its wait on them, read and
    /// ended by one step of the settle. None while it waits on no entry,
    /// for any other place, and in a held state written before
    /// (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contested: Option<ContestedHeld>,
    /// The place's trace and its own span, named at its launch, or at the
    /// first write of a document written before. None until then
    /// (each-place-is-one-trace-and-no-telemetry-carries-words-or-paths).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trace: Option<TraceHeld>,
    /// Each wait of the place a write read open, with its span, from the
    /// write that first read it to the one that read it ended. None while
    /// it waits on nothing, and in a document written before.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub waits: Vec<WaitHeld>,
    /// For a place of a statechart kind, what the engine holds of it, the
    /// answers given its decisions and its stages' entries. None for a
    /// simple kind's place, and in a held state written before
    /// (flume-runs-a-statechart-kind-on-the-familys-engine-and-decides-no-transition).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chart: Option<ChartHeld>,
    /// Each member's move that an act claimed on the place, written by the
    /// act's own write and let go of once flume's store holds the move's
    /// answer, or, where the act never took it, once the move is answered
    /// not done; an empty list is not written
    /// (flume-host-does-a-members-move-once-while-its-question-takes-it).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub done_moves: Vec<MoveDone>,
    /// Each live control of the place that flume host did, with its words,
    /// written by the act's own write that changed the place's priority,
    /// and let go of once flume's store holds the host's answer of it; a
    /// move is no act and records nothing; an empty list is not written
    /// (flume-host-does-each-live-control-once-and-its-record-decides-the-answer).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub done_controls: Vec<crate::ControlDone>,
    /// For a base place, its caller's newest take of its base into its
    /// branch through the merge queue, and how many it asked; nothing is
    /// written for a place asked none, and a held state written before
    /// reads as holding no take
    /// (a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask).
    #[serde(default, skip_serializing_if = "TakeHeld::is_empty")]
    pub take: TakeHeld,
    /// Each start's hold over its processes, an agent's and a run's, in
    /// order, each kept until the host answers its end ended, so an end
    /// survives a restart and a start its stage's next start replaced. An
    /// empty list is not written, and a place written before reads with
    /// none (every-process-of-a-stages-agent-ends-with-the-agent).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub start_holds: Vec<HoldHeld>,
}

/// A start's hold as the place records it: the start's identity, its
/// secret, by which the host ends the hold, the scope its hold made, none
/// where the host made none, why the host made none where it holds its
/// starts in scopes, and when the host answered its end ended, none until
/// it does (every-process-of-a-stages-agent-ends-with-the-agent,
/// a-memory-kill-ends-only-the-work-it-kills-in).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HoldHeld {
    pub identity: Identity,
    pub secret: Secret,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unscoped: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended_at: Option<Seconds>,
}

/// A base place's take of its base, the base submitted by name to its
/// branch through the merge queue at its caller's ask: how many takes
/// flume asked, each counted in the write that records the merge queue's
/// answer; marked asking before the merge queue is called and cleared in
/// that write, as a submit is; the base's revision taken and when it was
/// asked; the merge queue's id of the entry, or the request it answered
/// with; the newest take of the base into the branch read before the
/// submit, never read as this take; its outcome, or its refusal at
/// submit; and the merge queue's words for a landing the forge refused,
/// which keeps the take open
/// (a-landing-the-forge-refused-is-held-and-neither-fails-nor-lands);
/// whether the base place follows every take of its branch, whoever made
/// it, which its launch sets and a held state written before reads as
/// not (a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask);
/// and whether the fix of its conflicting or failed take waits for the
/// places on its branch, decided at the first settle that finds none
/// (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time);
/// the branch's head as the host's copy held it when a failed take's fix
/// began to wait, none where it was unread or no such fix waits, so the
/// end of the wait tells whether the branch has moved since;
/// and whether flume host ended before the merge queue answered the take
/// it is still marked asking, so the next settle follows the take's entry
/// or refuses the take (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
/// It is a fact of the place's document alone.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TakeHeld {
    #[serde(default, skip_serializing_if = "is_zero")]
    pub takes: u32,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub asking: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<Revision>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked: Option<Seconds>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verdict: Option<Verdict>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub follows: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fix_waits: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed_at: Option<Revision>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cut_off: bool,
}

impl TakeHeld {
    /// Whether a take is open: flume is asking it now, or asked one and
    /// holds no outcome of it.
    pub fn open(&self) -> bool {
        self.asking || (self.takes > 0 && self.verdict.is_none())
    }

    /// Whether the place was asked no take, so nothing of it is written.
    pub fn is_empty(&self) -> bool {
        *self == TakeHeld::default()
    }
}

/// A member's move that an act of the place claimed, by its id: whether
/// the act took it, in its first write that changed the place, and what
/// flume says of it, the act's refusal after it took the move, none where
/// the act refused nothing. A move taken is answered done, with these
/// words; a move claimed and not taken changed nothing, and is answered
/// not done
/// (flume-host-does-a-members-move-once-while-its-question-takes-it).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoveDone {
    pub id: String,
    pub taken: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
}

/// What a place of a statechart kind holds of its run: the engine's state
/// of its statechart, the stage template's text as its launch read it,
/// each answer given a decision, each stage's entry recorded and how many
/// times it was sent back, the words its next stage's sessions start with,
/// and whether its run was over at the last tick.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChartHeld {
    pub state: ObjectHeld,
    /// The stage template's text, as the launch read it
    /// (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them).
    pub template: String,
    /// Each answer given, in the order given.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub answers: Vec<AnswerGiven>,
    /// Each stage entered, by its state's path.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub stages: BTreeMap<String, ChartStageHeld>,
    /// Found work's, a failed command's or the merge queue's words, given
    /// the first sessions of agents recorded after them. A command stage
    /// entered on a conflict leaves the merge queue's here: a failure of
    /// its command goes after them, and its pass clears them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
    /// Whether every top region held a final state at the last tick.
    #[serde(default)]
    pub over: bool,
    /// The decisions standing in `state`, as the engine read them at its
    /// last write, so a wait reads them from held state alone.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub decisions: Vec<DecisionHeld>,
}

/// A decision standing: the live region whose state carries it, that
/// state, its kind, the answers it takes and what it shows as written, and
/// when the region entered the state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecisionHeld {
    pub region: String,
    pub state: String,
    pub kind: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub answers: Vec<String>,
    /// What it shows a person, as written.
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
/// instances its states set aside.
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
/// state carries the decision, the answer as given, who gave it and when.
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
/// back.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChartStageHeld {
    pub entry: u32,
    #[serde(default)]
    pub send_backs: u32,
}

/// A session of a statechart kind's stage, held as a stage of its place
/// named `<path>#<entry>/<n>`: its stage's path, its entry and number,
/// each from 1, the file its rule gave it, and its declaration, the
/// stage's prompt and deliverables with its parts filled and its entry's
/// settings as its one agent; for a command stage's one session, the
/// run's words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChartSession {
    pub stage: String,
    pub entry: u32,
    pub n: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    pub declared: Stage,
    /// For a command stage's session, the command's words, its program's
    /// path made absolute and each `{{params}}` filled with the path of
    /// the place's parameters. Empty for a stage of agents, and in a
    /// session written before.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub command: Vec<String>,
}

impl ChartSession {
    /// Its name, `<path>#<entry>/<n>`, its stage's in its place.
    pub fn name(&self) -> String {
        format!("{}#{}/{}", self.stage, self.entry, self.n)
    }
}

/// A place's trace: its 32 hex digits, its place's span's 16, the time
/// the place's span runs from, its launch's or, for a document written
/// before, the first write that named it, and when the place's span went,
/// none until it did (each-place-is-one-trace-and-no-telemetry-carries-words-or-paths).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TraceHeld {
    pub trace: String,
    pub span: String,
    pub from: Seconds,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended: Option<Seconds>,
}

/// Whom a place waits on: its caller, the host's room, the merge queue,
/// or a person, at its agent's question or its program's dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WaitParty {
    Caller,
    Host,
    MergeQueue,
    Person,
}

impl WaitParty {
    /// Its word, as a signal names it.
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
/// on which stage, none when it is on the submission or the place,
/// since the write that first read it, and whether a hold stood over it
/// or it stalled while it was open.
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

/// The newest forecast a settle read of a base place's branch, and when.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ForecastHeld {
    pub at: Seconds,
    pub forecast: Forecast,
}

/// Why flume launched a base place's fix: a forecast in conflict with
/// its base, by the head and the base's revision it was formed on; a
/// failed or conflicting submission, by the merge queue's id; or a take
/// of its base that conflicted or failed, by the merge queue's id of the
/// take. Each is acted on once
/// (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FixCause {
    Forecast { head: Revision, onto: Revision },
    Failed { submission: String },
    Conflicted { submission: String },
    TakeConflicted { submission: String },
    TakeFailed { submission: String },
}

/// How a base place's fix ended, as its own settle wrote it onto its base
/// place: live while it stands, landed with its commit, dropped, or its
/// launch refused with the refusal's words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "ended", rename_all = "snake_case")]
pub enum FixEnded {
    Live,
    Landed { commit: Revision },
    Dropped,
    Refused { reason: String },
}

/// One fix flume launched for a base place: its number from 1, its
/// place's name, its place, why, when it was written to be launched, the
/// base's revision it was launched against, none where it was unread and
/// in a fix written before, and how it ended. The kind's bound counts the
/// fixes against one revision
/// (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BaseFix {
    pub number: u32,
    pub name: String,
    pub place: PlaceId,
    pub cause: FixCause,
    pub launched: Seconds,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub onto: Option<Revision>,
    #[serde(flatten)]
    pub ended: FixEnded,
}

/// A base place's wait on the entries its conflict named, still in the
/// merge queue: what found the conflict, as a fix's cause names it; the
/// branch whose queue holds the entries, the base for a submission or a
/// forecast, the base place's own branch for a take; the entries, as the
/// conflict named them; the base's revision tested against, where the
/// merge queue gave one; the merge queue's files and words, for the fix's
/// brief; and since when it waits
/// (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time,
/// each-wait-on-an-agent-or-the-merge-queue-is-a-record).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContestedHeld {
    pub cause: FixCause,
    pub queue: String,
    pub with: Vec<Contester>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub onto: Option<Revision>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub words: String,
    pub since: Seconds,
}

/// The kind a base place's fixes run as, as its launch resolved the name
/// its kind gives, and where it came from. It is written once, at the
/// launch, and never resolved again
/// (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixKind {
    pub identity: KindIdentity,
    pub from: KindFrom,
}

/// The base place flume launched a fix for, the fix's number and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixOf {
    pub place: PlaceId,
    pub number: u32,
    pub cause: FixCause,
}

/// The notes a place was launched for: the earlier place whose proposals
/// they are on and its origin, the entry of the send that held them, how
/// many they are, and the stem the place's name was made from, the
/// earlier place's own stem or its name
/// (flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotesOf {
    pub place: PlaceId,
    pub origin: String,
    pub entry: u64,
    pub notes: u64,
    pub stem: String,
}

/// A start whose agent began without the settings its start recorded:
/// its stage and number, when a settle read it so, and each variable that
/// differed by its name and whether the program did
/// (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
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
/// happened, naming no session.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UncarriedStart {
    pub stage: String,
    pub start: u32,
    pub at: Seconds,
    pub words: String,
}

/// How long a place waits on its caller under no hold's words before it
/// is stalled, when its launch sets no bound
/// (a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes).
pub const STALL_AFTER: Seconds = 5 * 60;

fn stall_after() -> Seconds {
    STALL_AFTER
}

impl HeldState {
    /// The declaration of the stage at `index`: a session's own, else its
    /// kind's stage at that position.
    pub fn declared(&self, index: usize) -> &Stage {
        match self
            .stages
            .get(index)
            .and_then(|stage| stage.session.as_ref())
        {
            Some(session) => &session.declared,
            None => &self.place.kind.stages[index],
        }
    }

    /// The recipients each end stands pending for, as `owing` read the
    /// stores' deliveries, in order, each named once
    /// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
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

    /// The hold on the stage `name`, if it is held.
    pub fn hold_on(&self, name: &str) -> Option<&Hold> {
        self.holds
            .iter()
            .find(|hold| matches!(&hold.on, HoldOn::Stage { stage } if stage == name))
    }

    /// The hold on the submission, if it is held.
    pub fn submission_hold(&self) -> Option<&Hold> {
        self.holds.iter().find(|hold| hold.on == HoldOn::Submission)
    }

    /// The hold on the move the place waits on, if it is held and has not
    /// lapsed.
    pub fn waiting_hold(&self) -> Option<&Hold> {
        self.holds
            .iter()
            .find(|hold| hold.on == HoldOn::Waiting && hold.lapsed.is_none())
    }
}

/// A hold on a stage, the submission or the move the place waits on, with
/// its caller's words and since when, and, on the waiting move, its bound
/// and when it lapsed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hold {
    #[serde(flatten)]
    pub on: HoldOn,
    /// What the hold waits for, in its caller's words. It is the caller's
    /// to make good, since flume watches no event for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
    pub since: Seconds,
    /// For a hold on the waiting move, how long it holds from its since,
    /// none when it holds until the move is made.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bound: Option<Seconds>,
    /// When the settle that read its bound passed lapsed it, after which it
    /// holds nothing and the place stalls again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lapsed: Option<Seconds>,
    /// Who put the hold: the member whose move put it, or the recipient
    /// that `flume hold` acts as; none where no recipient is read
    /// (flume-host-does-a-members-move-once-while-its-question-takes-it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
}

/// What a hold holds: a stage, the submission, or the move the place
/// waits on its caller for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "on", rename_all = "snake_case")]
pub enum HoldOn {
    Stage { stage: String },
    Submission,
    Waiting,
}

/// The move a place waits on its caller for, as the settle last read it,
/// and whether it read the place stalled on it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Waiting {
    #[serde(flatten)]
    pub on: WaitingOn,
    #[serde(default)]
    pub stalled: bool,
}

/// The move a place waits on its caller for, why, since when, and the
/// words that go with it: a hold's, the question, or the merge queue's
/// (a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes).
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
    /// until, while it is. None for any other move, and in a move written
    /// before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open_until: Option<Seconds>,
    /// For an answer, when and why the stage's agent kept open for it was
    /// let go, once a settle recorded it. None for any other move, and in
    /// a move written before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed: Option<SessionClosed>,
}

impl WaitingOn {
    /// Whether it is the same move as `other`, whatever its words.
    pub fn same_move(&self, other: &WaitingOn) -> bool {
        self.act == other.act && self.stage == other.stage && self.why == other.why
    }

    /// The move, in the words a stall's notice gives it.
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
    /// answer by a tell reads it as a message's.
    #[serde(alias = "tell")]
    Message,
    Needs,
    Priority,
    Hold,
    /// A person's answer, in the agent's terminal, to a dialog its
    /// program shows before it takes its prompt: what a place waits on
    /// for a dialog, never an act a caller asks of flume.
    Answer,
    /// A caller's answer to a decision standing in a statechart place's
    /// region, by `flume answer`.
    Decide,
    /// A caller's hibernate of a stage whose kind hibernates it.
    Hibernate,
    /// A caller's resume of a hibernating stage.
    Resume,
    /// A caller's ask that a base place take its base in through the
    /// merge queue.
    Take,
}

/// Why a place waits on its caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Waits {
    /// A stage, or the submission, on hold.
    OnHold,
    /// A stage ended short needing an answer, or having found work that
    /// sends the place back to no fix round before it.
    Answer,
    /// A stage whose agent was lost (a-lost-stage-waits-for-its-caller).
    Lost,
    /// A stage whose prompt was never begun.
    NeverBegun,
    /// A stage whose agent's program shows a person a dialog before it
    /// takes its prompt, which flume does not answer.
    Dialog,
    /// A first stage waiting on the place's readiness
    /// (a-failed-readiness-holds-the-first-stage-unless-its-kind-goes-on).
    Unready,
    /// A stage whose prompt asks for a part with nothing to fill it
    /// (a-prompt-is-filled-whole-and-never-sent-with-a-blank).
    Refused,
    /// A stage whose agent the caller stopped.
    Stopped,
    /// The place went back as often as its kind allows.
    PastBound,
    /// The merge queue does not hold the submission: it withdrew or
    /// refused it, or its records hold nothing of it. The wait's words say
    /// which.
    Submission,
    /// The last stage delivered, and the kind does not land.
    Delivered,
    /// A base place with no place on its branch live, whose submission
    /// its caller has not asked for
    /// (a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live).
    Unsubmitted,
    /// The forge refused the landing of the place's submission, which
    /// the merge queue holds open: the place waits on its caller to
    /// retry its kind's fix round, with the forge's words
    /// (a-landing-the-forge-refused-is-held-and-neither-fails-nor-lands).
    ForgeRefused,
    /// A decision standing in a statechart place's region, with no answer
    /// given it unapplied.
    Decision,
    /// A command stage whose run failed, which no stage of its kind takes
    /// on: no transition of its state reads the failure, or its failures
    /// taken reached its bound
    /// (a-command-stages-failure-goes-on-only-where-its-kind-reads-it).
    Failed,
}

/// An end of a place, recorded once by its key when a settle or an act
/// reads it, with what was read of it. Its delivery to each recipient is
/// an event of the store of its place's drive, committed with the write
/// that records the end, and owed until that recipient confirms it
/// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndHeld {
    /// What ended, which is the end's key with what was read of it.
    #[serde(flatten)]
    pub of: EndOf,
    /// When flume read it.
    pub read_at: Seconds,
    /// Whether the store of its place's drive holds its delivery: set by
    /// the write that committed it, or that found it held, and never
    /// unset; false, written by no field, until then and where a document
    /// holds none
    /// (an-ends-delivery-is-committed-with-the-write-that-records-the-end).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub delivery_recorded: bool,
    /// For a stop-short needing an answer, the answer that answered it,
    /// once one did. None for any other end, and in an end written before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer: Option<AnswerHeld>,
    /// For a stop-short needing an answer, the answer being taken for it
    /// now, claimed before its words are handed to the agent kept open or
    /// a fresh agent is started to carry them, so a second answer at once
    /// is refused with nothing typed. Gone once the answer is recorded or
    /// not taken, and none in an end written before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim: Option<AnswerClaim>,
}

/// What the stores of the host's drives hold of the deliveries of its
/// places' ends and its roles' messages, as one read of them gives it at
/// one time, by each delivery's key, each naming the drive of its store:
/// read once for a settle, a wait, an inbox or a status
/// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Owing {
    pub deliveries: BTreeMap<String, EndDelivery>,
    /// Each name a recipient has confirmed under, in any store.
    pub known: std::collections::BTreeSet<String>,
    /// Each delivery's key in the order a recipient takes what is pending
    /// for it: by when it was recorded, then by its store's drive, then by
    /// its number there
    /// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
    pub order: Vec<String>,
    /// Each reader's position in each store, by the store's drive and the
    /// reader's name: the delivery its furthest confirm there named, and
    /// when the position last moved; none for a reader that never
    /// confirmed there
    /// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position,
    /// a-reader-keeps-its-own-position).
    pub positions: BTreeMap<(String, String), Position>,
    /// Each store's last number read, by its drive: the number of the
    /// last delivery event its store gave, 0 when it gave none
    /// (a-reader-keeps-its-own-position).
    pub lasts: BTreeMap<String, u64>,
    /// Each drive whose store could not be read for this reading, so
    /// nothing of its deliveries is handed over, recorded or confirmed,
    /// and its ends read owed with no key, with why
    /// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
    pub unread: BTreeMap<String, String>,
    /// Why the drives the host serves could not be read for this reading,
    /// so no store of one was; none where they were.
    pub drives_unread: Option<String>,
    /// Each reader the host names a reader with storage of its own, as
    /// this reading took them
    /// (a-reader-with-storage-of-its-own-is-named-by-the-hosts-configuration).
    pub own: Vec<String>,
}

impl Owing {
    /// Each delivery in the order a recipient takes them: by when it was
    /// recorded, then by drive, then by number.
    pub fn in_order(&self) -> impl Iterator<Item = &EndDelivery> {
        self.order.iter().filter_map(|key| self.deliveries.get(key))
    }

    /// `reader`'s position in the store of `drive`, where it confirmed
    /// anything there (a-reader-keeps-its-own-position).
    pub fn position(&self, drive: &str, reader: &str) -> Option<&Position> {
        self.positions.get(&(drive.to_string(), reader.to_string()))
    }

    /// Whether the store of `drive` could not be read for this reading.
    pub fn unread(&self, drive: &str) -> bool {
        self.unread.contains_key(drive)
    }

    /// Whether the host names `reader` a reader with storage of its own
    /// (a-reader-with-storage-of-its-own-is-named-by-the-hosts-configuration).
    pub fn keeps_its_own(&self, reader: &str) -> bool {
        self.own.iter().any(|own| own == reader)
    }
}

/// A reader's position in the store of a drive: the drive, the number of
/// the delivery its furthest confirm there named, that delivery's key,
/// and when the position moved there
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position,
/// a-reader-keeps-its-own-position).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Position {
    pub drive: String,
    pub number: u64,
    pub key: String,
    pub at: Seconds,
}

/// One delivery as the store of its drive holds it at the time it was
/// read: its drive, its number in that store's settled order, its readers,
/// when it expires, each reader it is owed to, each reader whose position
/// passed it, each reader with storage of its own, and each hand-over
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EndDelivery {
    pub key: String,
    /// The drive whose store holds it.
    pub drive: String,
    /// Its number in its store's settled order, which the store gave it
    /// (a-reader-keeps-its-own-position).
    pub number: u64,
    pub readers: Vec<String>,
    /// Its message as recorded, every reader's: the end's notice but the
    /// way to confirm it, which a notice adds for the recipient it goes
    /// to.
    pub message: String,
    /// When it was recorded.
    pub recorded_at: Seconds,
    pub expires_at: Seconds,
    /// Each reader with no storage of its own whose position lies before
    /// it, in its readers' order.
    pub owed: Vec<OwedTo>,
    /// Each reader whose position stands at or past it, with the time of
    /// the confirm that first moved the position there, in the order those
    /// confirms were added.
    pub confirmed: Vec<ConfirmedBy>,
    /// Each of its readers the host names a reader with storage of its
    /// own, which keeps its own position, in its readers' order
    /// (a-reader-keeps-its-own-position).
    pub own: Vec<String>,
    /// Each hand-over, to whom, when and by what, in the order added.
    pub handovers: Vec<Delivery>,
}

/// A recipient an end is owed to: whether its delivery has expired,
/// whether anything was ever confirmed under the recipient's name, and,
/// where status gives it, when the last notice that covered the end was
/// posted to the recipient.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwedTo {
    pub recipient: String,
    pub expired: bool,
    pub known: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub noticed_at: Option<Seconds>,
}

/// A recipient whose position passed an end, and when the confirm that
/// first moved it there was made
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfirmedBy {
    pub recipient: String,
    pub at: Seconds,
}

/// An answer being taken for a stop-short, its take: who gives it and the
/// key it named, as its command names them, when it was claimed, and until
/// when the claim holds, past which a later answer may take the
/// stop-short; the host it was taken on and the command of flume's that
/// took it, its process's id and start, so a reused id never reads as the
/// same process; the answer's words and the act they came by; whether
/// they are handed to the session of the agent kept open, and when they
/// were last sent there. All but the sending are written before any word
/// is typed, so the next settle or answer on that host settles a take
/// whose command ended before it recorded the answer or let it go
/// (a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open).
/// A take written before names no host, command or words, and holds until
/// it lapses.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnswerClaim {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<EndKey>,
    pub at: Seconds,
    pub until: Seconds,
    /// The host it was taken on, by the name its machine gives it; none
    /// where the host gives none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// The command of flume's that took it, as the host names a command:
    /// its process's id and start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub process: Option<String>,
    /// The answer's words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
    /// The act the words came by.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub act: Option<Act>,
    /// Whether the words are handed to the session of the agent kept open,
    /// rather than carried by a fresh agent or a resume, which record them
    /// in the write that starts it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub handed: bool,
    /// When the words were last sent to the agent kept open, written before
    /// each sending: typed into its terminal, or put on its start for its
    /// program to take. None while nothing was sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sent: Option<Seconds>,
    /// The ask the answer makes, read before its words are typed, for an
    /// answer handed to the agent kept open or one that resumes a
    /// hibernated stage: the write that records the answer moves its
    /// start's last ask there. None for an answer a fresh agent carries,
    /// and in a take written before
    /// (a-deliverable-counts-only-when-made-since-its-stages-last-ask).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ask: Option<Ask>,
}

/// An answer to a stop-short: the caller's words, the act they came by,
/// when flume took them, who gave them and the key they named, and, when
/// they were handed to the session of the agent kept open for them, when
/// they were sent and received there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnswerHeld {
    pub words: String,
    pub act: Act,
    pub at: Seconds,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<Handed>,
    /// Who gave the answer, as the answering command's recipient named
    /// it. None when it named none, and in an answer written before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    /// The key of the stop-short the answer named, taken only while the
    /// place waited on it. None when it named none, and in an answer
    /// written before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<EndKey>,
}

/// An answer handed to the session of an agent kept open: when it was
/// last sent, and when the agent's own record read it received.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Handed {
    pub sent_at: Seconds,
    pub received_at: Seconds,
}

/// An agent kept open for its answer let go: when a settle read it so,
/// why, when the agent was ended, none until it is, and whether an agent
/// the terminal brought back bare was left in its conversation's pane,
/// written only when one was.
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
/// caller stopped it, it was read stopped, its watch having heard its
/// exit, or an agent the terminal brought back bare stands in its pane,
/// or its account was spent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClosedBy {
    Time,
    Stopped,
    AgentEnded,
    AccountSpent,
    /// Its time passed and its stage's kind hibernates it: its session is
    /// kept, and its answer resumes it
    /// (a-resume-goes-on-with-the-hibernating-stages-own-session).
    Hibernated,
}

fn is_zero(count: &u32) -> bool {
    *count == 0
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
    /// tidied document kept for a role alone
    /// (the-answerer-behind-a-stream-gets-each-stall-of-its-places).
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
            EndOf::Submission { .. }
            | EndOf::Take { .. }
            | EndOf::Unread { .. }
            | EndOf::OwnWork { .. }
            | EndOf::Outlives { .. }
            | EndOf::BranchHeld { .. }
            | EndOf::Nothing { .. }
            | EndOf::Stall { .. } => {}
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

    /// The end's delivery as the store of its place's drive holds it, of
    /// the place `place`. None when the store holds none, could not be
    /// read, or speaks no version of deliveries, as for an end with no
    /// recipient or of a document that holds no token.
    pub fn delivery<'a>(&self, place: &PlaceRecord, owing: &'a Owing) -> Option<&'a EndDelivery> {
        owing.deliveries.get(&place.delivery_key(&self.of)?)
    }

    /// The recipients the end stands pending for, of the place `place`:
    /// each reader of its delivery with no storage of its own whose
    /// position does not reach its number, as `owing` read it; or, when
    /// the store gives no delivery of it, each of its recipients with no
    /// storage of its own, owed with no key
    /// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position,
    /// each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
    pub fn pending(&self, place: &PlaceRecord, owing: &Owing) -> Vec<String> {
        match self.delivery(place, owing) {
            Some(delivery) => delivery
                .owed
                .iter()
                .map(|owed| owed.recipient.clone())
                .collect(),
            None => self
                .recipients(&place.recipients)
                .into_iter()
                .filter(|recipient| !owing.keeps_its_own(recipient))
                .collect(),
        }
    }

    /// Whether the end stands pending for `recipient`, of the place
    /// `place`.
    pub fn pending_to(&self, place: &PlaceRecord, owing: &Owing, recipient: &str) -> bool {
        self.pending(place, owing)
            .iter()
            .any(|pending| pending == recipient)
    }

    /// Each hand-over of the end's delivery, to whom, when and by what,
    /// in the order added; none while the store gives no delivery of it.
    pub fn handovers(&self, place: &PlaceRecord, owing: &Owing) -> Vec<Delivery> {
        self.delivery(place, owing)
            .map(|delivery| delivery.handovers.clone())
            .unwrap_or_default()
    }

    /// Whether anything but a notice handed the end's delivery to
    /// `recipient`: a notice says that it waits, and gives nothing of it
    /// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
    pub fn read_by(&self, place: &PlaceRecord, owing: &Owing, recipient: &str) -> bool {
        self.handovers(place, owing)
            .iter()
            .any(|handover| handover.recipient == recipient && handover.by != DeliveredBy::Notice)
    }

    /// Whether a notice carries it to a recipient a pane holds, and a wake
    /// is owed for it: every end but a drop's or a done's, which stands
    /// pending until its recipient collects it by the inbox or a wait. The
    /// end of a place with nothing left to do is noticed, since flume
    /// itself read it and no caller declared it.
    pub fn noticed(&self) -> bool {
        !matches!(self.of, EndOf::Over { .. })
    }
}

/// What ended: a stage's start, ended, lost, never begun or stuck; a
/// submission's outcome from the merge queue; a stall; a start whose agent
/// flume could not read past its stage's working limit, or whose agent
/// waited on its own work past it, each with what flume read of it; a start
/// closed never begun whose agent outlived it past that limit; a branch
/// that the merge queue holds while the place's work waits for it, which
/// ends nothing of the place; or the place's work, by a drop, by a done or
/// with nothing left to do.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "of", rename_all = "snake_case")]
pub enum EndOf {
    Stage {
        stage: String,
        /// The start's number.
        start: u32,
        /// How the start ended: delivered, ended short, finished, lost,
        /// never begun or stuck.
        state: StageState,
        /// For a stuck start, the first quiet reading it ran from.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        quiet_from: Option<Seconds>,
        /// How many answers the start had taken in its session when the
        /// end was read, so a stop-short after an answer is an end of its
        /// own. Zero, written by no field, for every other end and in an
        /// end written before.
        #[serde(default, skip_serializing_if = "is_zero")]
        answered: u32,
        /// What was read of it: the head or report, the agent's words and
        /// whether it needs an answer or found work, or what flume read of
        /// an agent lost, never begun or stuck; boxed, so an end stays
        /// small beside a submission's or a stall's.
        end: Box<StageEnd>,
    },
    Submission {
        /// The submit's number.
        submit: u32,
        /// The outcome, the commit landed as or the merge queue's words.
        verdict: Verdict,
        /// A later submission of the place was made since, so this end
        /// moves the place no more. Its key is the same either way. False
        /// in an end written before
        /// (flume-confirms-an-outcome-only-once-it-acted-on-it).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        earlier: bool,
    },
    Stall {
        /// Since when the place waited on its caller under no hold's
        /// words: since the move, or since the hold on it lapsed.
        since: Seconds,
        /// The move it waits on.
        waiting: String,
        /// The answerer behind the place's stream as its sources declared
        /// it when the stall was read, delivered the stall besides the
        /// place's recipients. None when no role stood behind the stream,
        /// when the place is that answerer's own run, or when an earlier
        /// flume wrote none
        /// (the-answerer-behind-a-stream-gets-each-stall-of-its-places).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        answerer: Option<String>,
        /// The stop-short the place waits on, when the move answers one,
        /// so a reader who never saw the place has the question whole.
        /// None when it answers none, or an earlier flume wrote none.
        /// Boxed, so an end stays small.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        stop_short: Option<Box<StopShortWaited>>,
        /// Whether the flume that recorded it read the answerer and the
        /// stop-short: false only for a stall an earlier flume recorded,
        /// which the first settle that reads it, while the place still
        /// waits on its caller under no hold's words, reads them for.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        answerer_read: bool,
        /// The words of the hold on the waiting move whose bound passed,
        /// stalling the place again. None for a stall under no hold.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        lapsed: Option<String>,
    },
    /// A start whose agent a settle read neither quiet nor working,
    /// asking or waiting on work of its own, a part of it unread, past its
    /// stage's working limit: its stage, its start's number, since when it
    /// was read unread and what flume could not read of it. The agent is
    /// not quiet, so its stage is not read stuck and the agent is not
    /// ended; this is the one report of it for its start, as an agent
    /// working past its limit is reported
    /// (a-quiet-stage-is-reported-stuck-and-a-long-one-working-past-its-limit-and-neither-is-ended,
    /// flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
    Unread {
        stage: String,
        /// The start's number.
        start: u32,
        /// Since when the settles read its agent unread.
        since: Seconds,
        /// What flume could not read of the agent, as status names it.
        unread: Vec<String>,
    },
    /// A start whose agent a settle read waiting, asking no one, with its
    /// own work running, past its stage's working limit counted from the
    /// wait: its stage, its start's number, since when it was read so and
    /// each task of its own work its profile named. The agent is not
    /// quiet, so its stage is not read stuck and the agent is not ended;
    /// this is the one report of it for its start, as an agent working
    /// past its limit is reported
    /// (the-stop-check-sends-back-an-agent-that-would-go-quiet-with-nothing-done-and-nothing-said,
    /// a-quiet-stage-is-reported-stuck-and-a-long-one-working-past-its-limit-and-neither-is-ended,
    /// flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
    OwnWork {
        stage: String,
        /// The start's number.
        start: u32,
        /// Since when the settles read its agent waiting on its own work.
        since: Seconds,
        /// Each task of its own work its profile named, none where it
        /// names none.
        #[serde(default)]
        tasks: Vec<crate::OwnTask>,
    },
    /// A start closed never begun whose agent the settles have read not
    /// quiet, or could not read, for its stage's working limit: its stage,
    /// its start's number and since when a settle first read it so. The
    /// agent holds its room and flume does not end it; this is the one
    /// report of it for its start
    /// (a-start-holds-room-only-while-its-agent-lives,
    /// flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
    Outlives {
        stage: String,
        /// The start's number.
        start: u32,
        /// When a settle first read its agent not quiet past its close.
        since: Seconds,
    },
    /// A base place's take of its base that did not land: its number, and
    /// the merge queue's verdict on it, failed, in conflict, refused or
    /// withdrawn. A landed take is no end.
    Take {
        /// The take's number.
        take: u32,
        /// The outcome, with the merge queue's words.
        verdict: Verdict,
    },
    /// The merge queue holds a branch that the place's submission, or a
    /// base place's take, waits for: the branch, the check and the file it
    /// holds on and since when. It ends nothing of the place, whose work
    /// goes on waiting; it is the one report of the hold for the place,
    /// however many settles, notices or submissions read it
    /// (a-key-the-tree-does-not-bear-out-holds-the-branch,
    /// each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
    BranchHeld {
        branch: String,
        check: String,
        /// The file the check read, as a path of the tree.
        file: String,
        /// When the hold began, by the host's clock.
        since: Seconds,
    },
    /// The end of the place's work by a drop or a done, recorded for those
    /// alone, in the write that makes the work over: a landing is its
    /// submission's end. No notice carries it, and it stands pending for
    /// the place's recipients that are no role's address
    /// (a-drop-or-a-done-makes-the-work-over). A drop by the person's
    /// round on a stage that proposes carries flume's words naming each
    /// act that ended the round and who made it; none for any other drop
    /// or done, and in an end written before
    /// (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
    Over {
        over: Over,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        words: Option<String>,
    },
    /// The end of the work of a landing place that held no change against
    /// its base, so flume submitted nothing: flume's words of it, naming
    /// the base, its revision and the branch's last commit. It is recorded
    /// in the write that makes the work over as done, in place of a done's
    /// end. A notice carries it, and it is owed to each of the place's
    /// recipients
    /// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
    /// `head` is the commit at the branch's head that flume compared, at
    /// which the branch goes with its place; none where an older flume
    /// recorded the end
    /// (a-branch-goes-only-when-its-base-holds-each-change-of-it).
    Nothing {
        words: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        head: Option<Revision>,
    },
}

/// The stop-short a stalled place waits on, as the stall read it: its
/// words, whether it needs an answer or found work, its end's key, and the
/// role's address it named, whole, none when it named none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StopShortWaited {
    pub words: Option<String>,
    #[serde(default)]
    pub needs: Option<StopKind>,
    /// The key of the stop-short's end, as callers name it.
    pub key: EndKey,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub addressee: Option<String>,
}

impl EndOf {
    /// The end's key as held state records it, by which a settle records
    /// the end once: what ended, without what was read of it. A stage's
    /// names the answers its start had taken only when there are some, so
    /// every key written before reads as it did. Callers see it as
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
            EndOf::Submission {
                submit, verdict, ..
            } => {
                format!("submission {submit} {}", KeyOutcome::of(verdict).word())
            }
            EndOf::Unread { stage, start, .. } => format!("unread {stage} {start}"),
            EndOf::OwnWork { stage, start, .. } => format!("own work {stage} {start}"),
            EndOf::Outlives { stage, start, .. } => format!("outlives {stage} {start}"),
            EndOf::Take { take, .. } => format!("take {take}"),
            EndOf::BranchHeld { branch, since, .. } => format!("branch held {branch} {since}"),
            EndOf::Stall { since, .. } => format!("stall {since}"),
            EndOf::Over { over, .. } => format!("over {}", over.word()),
            EndOf::Nothing { .. } => "over nothing".into(),
        }
    }

    /// The end's key as callers see it and name it, made from the parts
    /// [`EndOf::key`] is made from.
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
            EndOf::Submission {
                submit, verdict, ..
            } => EndKey::Submission {
                submit: *submit,
                outcome: KeyOutcome::of(verdict),
            },
            EndOf::Unread { stage, start, .. } => EndKey::Unread {
                stage: stage.clone(),
                start: *start,
            },
            EndOf::OwnWork { stage, start, .. } => EndKey::OwnWork {
                stage: stage.clone(),
                start: *start,
            },
            EndOf::Outlives { stage, start, .. } => EndKey::Outlives {
                stage: stage.clone(),
                start: *start,
            },
            EndOf::Take { take, .. } => EndKey::Take { take: *take },
            EndOf::BranchHeld { branch, since, .. } => EndKey::BranchHeld {
                branch: branch.clone(),
                since: *since,
            },
            EndOf::Stall { since, .. } => EndKey::Stall { since: *since },
            EndOf::Over { over, .. } => EndKey::Over { over: over.clone() },
            EndOf::Nothing { .. } => EndKey::Nothing,
        }
    }
}

/// An end's key as callers see it and name it, one token:
/// `stage/<stage>/<start>/<state>`, with `/<answered>` after it where the
/// start had taken that many answers in its session when the end was read,
/// so a second stop-short of one start kept open is a key of its own;
/// `submission/<n>/<outcome>`; `take/<n>`, a base place's take that did
/// not land; `unread/<stage>/<start>`, a start whose agent flume could not
/// read past its stage's working limit; `own-work/<stage>/<start>`, a
/// start whose agent waited on its own work past that limit;
/// `outlives/<stage>/<start>`, a start closed never begun whose agent
/// outlived it past that limit;
/// `branch-held/<branch>/<since>`, a hold of the merge queue's on a branch
/// that the place's work waits for;
/// `stall/<since>`; or
/// `over/<dropped|done|nothing>`, `nothing` where a landing place held no
/// change to submit, and a landing keyed by its submission alone. Each notice, collected
/// end, waiting place and status gives it, and an answer names the
/// stop-short it answers by it. It is read back from that token alone,
/// refused in any other form, naming the forms.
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
    Take {
        take: u32,
    },
    Unread {
        stage: String,
        start: u32,
    },
    OwnWork {
        stage: String,
        start: u32,
    },
    Outlives {
        stage: String,
        start: u32,
    },
    BranchHeld {
        branch: String,
        since: Seconds,
    },
    Stall {
        since: Seconds,
    },
    Over {
        over: Over,
    },
    Nothing,
}

/// The forms an end's key takes, as a refusal names them.
pub const END_KEY_FORMS: &str = "stage/<stage>/<start>/<state>, with /<answered> after it where its start had taken answers in its session, submission/<n>/<outcome>, take/<n>, unread/<stage>/<start>, own-work/<stage>/<start>, outlives/<stage>/<start>, branch-held/<branch>/<since>, stall/<since>, or over/<dropped|done|nothing>";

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
            EndKey::Take { take } => write!(f, "take/{take}"),
            EndKey::Unread { stage, start } => write!(f, "unread/{stage}/{start}"),
            EndKey::OwnWork { stage, start } => write!(f, "own-work/{stage}/{start}"),
            EndKey::Outlives { stage, start } => write!(f, "outlives/{stage}/{start}"),
            EndKey::BranchHeld { branch, since } => write!(f, "branch-held/{branch}/{since}"),
            EndKey::Stall { since } => write!(f, "stall/{since}"),
            EndKey::Over { over } => write!(f, "over/{}", over.word()),
            EndKey::Nothing => write!(f, "over/nothing"),
        }
    }
}

impl std::str::FromStr for EndKey {
    type Err = String;

    /// Reads a key from its token, refusing any other form, a number
    /// written otherwise than the key writes it among them, naming the
    /// forms.
    fn from_str(given: &str) -> Result<EndKey, String> {
        let refused = || format!("`{given}` is no end's key: a key is {END_KEY_FORMS}");
        let number = |part: &str| part.parse::<u64>().map_err(|_| refused());
        let small = |part: &str| part.parse::<u32>().map_err(|_| refused());
        let parts: Vec<&str> = given.split('/').collect();
        let key = match parts.as_slice() {
            // A stage's name may hold `/`, as a statechart session's does,
            // so a stage's key is read from its end: the answers where its
            // last part is a number, then the state and the start.
            ["stage", rest @ ..] if rest.len() >= 3 => {
                let (answered, rest) = match rest.split_last() {
                    Some((last, rest)) if StageState::from_word(last).is_none() => {
                        (small(last)?, rest)
                    }
                    _ => (0, rest),
                };
                let [stage @ .., start, state] = rest else {
                    return Err(refused());
                };
                if stage.is_empty() || stage.iter().any(|part| part.is_empty()) {
                    return Err(refused());
                }
                EndKey::Stage {
                    stage: stage.join("/"),
                    start: small(start)?,
                    state: StageState::from_word(state).ok_or_else(refused)?,
                    answered,
                }
            }
            ["submission", submit, outcome] => EndKey::Submission {
                submit: small(submit)?,
                outcome: KeyOutcome::from_word(outcome).ok_or_else(refused)?,
            },
            ["take", take] => EndKey::Take { take: small(take)? },
            // A stage's name may hold `/`, so the start is the last part.
            ["unread", stage @ .., start]
                if !stage.is_empty() && stage.iter().all(|part| !part.is_empty()) =>
            {
                EndKey::Unread {
                    stage: stage.join("/"),
                    start: small(start)?,
                }
            }
            ["own-work", stage @ .., start]
                if !stage.is_empty() && stage.iter().all(|part| !part.is_empty()) =>
            {
                EndKey::OwnWork {
                    stage: stage.join("/"),
                    start: small(start)?,
                }
            }
            ["outlives", stage @ .., start]
                if !stage.is_empty() && stage.iter().all(|part| !part.is_empty()) =>
            {
                EndKey::Outlives {
                    stage: stage.join("/"),
                    start: small(start)?,
                }
            }
            // A branch's name may hold `/`, so the time is the last part.
            ["branch-held", branch @ .., since]
                if !branch.is_empty() && branch.iter().all(|part| !part.is_empty()) =>
            {
                EndKey::BranchHeld {
                    branch: branch.join("/"),
                    since: number(since)?,
                }
            }
            ["stall", since] => EndKey::Stall {
                since: number(since)?,
            },
            ["over", "dropped"] => EndKey::Over {
                over: Over::Dropped,
            },
            ["over", "done"] => EndKey::Over { over: Over::Done },
            ["over", "nothing"] => EndKey::Nothing,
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

/// A submission's outcome as its end's key names it.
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

/// A delivery of an end to one recipient: to whom, when, and by what.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Delivery {
    pub recipient: String,
    pub at: Seconds,
    pub by: DeliveredBy,
}

/// What handed an end or a message over: a notice through the terminal,
/// a wait by place, the inbox, a session's start collecting it, or a
/// message handed into its address's session at its wait.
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
    /// The way a hand-over is recorded by in the store of its delivery.
    pub fn way(self) -> &'static str {
        match self {
            DeliveredBy::Notice => "notice",
            DeliveredBy::Wait => "wait",
            DeliveredBy::Inbox => "inbox",
            DeliveredBy::SessionStart => "session-start",
            DeliveredBy::Message => "message",
        }
    }

    /// The hand-over a way of a store's hand-over names; none for a way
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
/// the source that declares it
/// (a-launch-carries-its-callers-settings-holds-recipients-and-mark).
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
    /// declares it standing for the address.
    Standing {
        agent: String,
        source: String,
    },
    /// A base place's fix takes its base place's recipients, who asked for
    /// the work.
    BasePlace,
    /// A launch from a role's run, naming no recipient, reports to the
    /// run's address.
    RoleRun,
    /// A launch by a place's agent, naming no recipient, reports to that
    /// agent's address
    /// (a-launch-carries-its-callers-settings-holds-recipients-and-mark).
    PlaceAgent,
}

/// Where a launch read its base's revision
/// (a-places-base-is-read-where-its-merge-queue-lands-it-else-at-origin).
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

/// What a launch fixed of a place (a-launch-fixes-what-its-place-runs).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaceRecord {
    pub id: PlaceId,
    pub repository: String,
    /// The repository's address, `<owner>/<name>`, as the launch read it
    /// from its clone's origin. None when the clone had no forge origin
    /// or the place was launched before flume kept one. No other part of
    /// the origin's URL is kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// The kind as it resolved at the launch, its stages with it
    /// (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them).
    pub kind: Kind,
    pub declared: Declared,
    /// Where the kind came from, as the launch read it. None in a held
    /// state written before a launch kept it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind_from: Option<KindFrom>,
    pub name: String,
    pub branch: String,
    pub base: String,
    /// The base's revision the place was cut from
    /// (a-place-is-a-worktree-on-its-own-branch-cut-from-its-bases-current-revision).
    pub base_revision: Revision,
    /// Where the launch read the base's revision. None for a place
    /// launched before flume said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_from: Option<BaseFrom>,
    pub location: String,
    /// The repository's binding as it resolved at the launch.
    pub binding: Binding,
    pub brief: Option<String>,
    pub mark: Option<String>,
    /// The launch's settings by stage, kept since each later start reads
    /// the launch's layer as the launch gave it and the caller who gave
    /// it may be gone.
    pub settings: BTreeMap<String, Settings>,
    /// The launch's settings for every stage's agent, kept as `settings`
    /// is.
    #[serde(default)]
    pub every_stage: Settings,
    /// The repository's settings for the kind, which it does not
    /// declare, as the launch read them at the base's revision.
    #[serde(default)]
    pub repository_settings: KindSettings,
    /// The repository's settings for every kind, its `[agents]`, as the
    /// launch read them at the base's revision. None in a held state
    /// written before.
    #[serde(default)]
    pub repository_agents: Settings,
    pub hold: Vec<String>,
    pub hold_submission: bool,
    /// The words of each hold the launch put, by stage name.
    #[serde(default)]
    pub hold_words: BTreeMap<String, String>,
    /// The recipients of the place's ends, as the launch fixed them.
    #[serde(default)]
    pub recipients: Vec<String>,
    /// Where the launch took its recipients from, the first source of
    /// [`RecipientsFrom`] that gave any. None for a role's run, which has
    /// none, and for a place launched before flume kept it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipients_from: Option<RecipientsFrom>,
    /// The stream the place runs in, fixed at its launch, and where it
    /// came from.
    pub stream: StreamHeld,
    /// The intent the place serves, as its launch named it or its
    /// repository and base give it.
    pub intent: IntentKey,
    /// For a base place whose kind names a fix, the kind its fixes run
    /// as, resolved at its launch. None for any other place, and in a
    /// record written before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fixes_as: Option<FixKind>,
    /// For a place flume launched as a base place's fix, that base place,
    /// the fix's number and why. None for any other place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fix_of: Option<FixOf>,
    /// For a place flume launched for the notes the person sent on what
    /// an earlier place proposed, those notes. None for any other place,
    /// and in a record written before
    /// (flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes_of: Option<NotesOf>,
    /// The token the place's launch took, by which its ends' deliveries
    /// are keyed, so two launches of one place never share a key; none in
    /// a document that holds none, whose ends are keyed by none and
    /// recorded as no delivery
    /// (a-delivery-is-recorded-once-per-key-and-never-changes).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    /// A standing role's checkouts, one for each repository its entry
    /// names, in its order, the first the place's own repository; none
    /// for every other place, and in a record written before.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub checkouts: Vec<CheckoutHeld>,
    /// The drive whose store holds the place's events, fixed at its
    /// launch and never changed after it: the one its launch named where
    /// an attachment of the host named it, else `local`, which the
    /// document does not write and a document that names no drive reads
    /// as (a-places-drive-is-the-one-its-launch-names).
    #[serde(
        default = "crate::local_drive",
        skip_serializing_if = "crate::is_local_drive"
    )]
    pub drive: String,
    /// The absolute path of the file in the place's own folder that holds
    /// its launch's parameters whole; none where the launch gave none,
    /// and in a record written before
    /// (a-launch-carries-parameters-that-flume-never-reads).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<String>,
    /// The origin each claim a stage of the place proposes names, as the
    /// repository's claims profile named it at the launch, apart from the
    /// clone's git origin that `address` is read from. Every prompt and
    /// every read of the place's rounds uses it. None for a place whose
    /// kind has no stage that proposes, and in a record written before
    /// (a-stage-that-proposes-waits-on-the-persons-round-in-boom,
    /// a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claims_origin: Option<String>,
}

/// A checkout of a standing role's place as its wake fixed it and its
/// starts moved it: the repository by its location on the host, its
/// address when its clone had one, its folder under the place's
/// location, its base, its binding as the wake read it, the revision it
/// stands detached at, where its base was read, when it was last moved,
/// none until a start moved it, and its last move not made, none once a
/// later move is made.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckoutHeld {
    pub repository: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    pub folder: String,
    pub base: String,
    pub binding: Binding,
    pub revision: Revision,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_from: Option<BaseFrom>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moved_at: Option<Seconds>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unmoved: Option<Unmoved>,
}

/// A checkout's move not made: when, the base's tip it was not moved
/// to, none when the base could not be read, and why, the fetch's or
/// the profile's words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unmoved {
    pub at: Seconds,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tip: Option<Revision>,
    pub reason: String,
}

impl CheckoutHeld {
    /// The checkout as the place seam is handed it, under the place's
    /// `location`: its own location, on no branch.
    pub fn place_ref(&self, location: &str) -> PlaceRef {
        PlaceRef {
            repository: self.repository.clone(),
            location: format!("{location}/{}", self.folder),
            branch: String::new(),
            base: self.base.clone(),
            drive: crate::local_drive(),
        }
    }
}

/// An intent's key: the name a launch gave it, else the repository and
/// base the place is cut from, each with its digest, the SHA-256 in hex
/// of `name:<name>` or `base:<repository id>:<base>`. It is a fact of the
/// place, and chooses nothing of where or when its agents run
/// (flume-chooses-where-and-when-an-agent-runs-from-declared-settings-alone).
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
    /// The intent's digest, as its key holds it.
    pub fn digest(&self) -> &str {
        match self {
            IntentKey::Launch { digest, .. } | IntentKey::Base { digest, .. } => digest,
        }
    }
}

impl PlaceRecord {
    /// The repository as the host's configuration names it: by the
    /// address its launch kept, else by its folder.
    pub fn repository_name(&self) -> RepositoryName {
        RepositoryName {
            address: self.address.clone(),
            folder: self.repository.clone(),
        }
    }

    pub fn place_ref(&self) -> PlaceRef {
        PlaceRef {
            repository: self.repository.clone(),
            location: self.location.clone(),
            branch: self.branch.clone(),
            base: self.base.clone(),
            drive: self.drive.clone(),
        }
    }

    /// Whether the place is a standing role's, holding a checkout of each
    /// repository its entry names and no branch.
    pub fn standing_role(&self) -> bool {
        !self.checkouts.is_empty()
    }

    /// The place as its agents' identities name it, `<kind>--<name>`.
    pub fn short(&self) -> String {
        format!("{}--{}", self.kind.name, self.name)
    }

    /// The key of the delivery of its end `of`, `<kind>--<name>/<token>/<end
    /// key>`, so two launches of one place never share one; none while it
    /// holds no token, as a document written before.
    pub fn delivery_key(&self, of: &EndOf) -> Option<String> {
        let token = self.token.as_ref()?;
        Some(format!("{}/{token}/{}", self.short(), of.end_key()))
    }

    /// The address its agent's messages are recorded at,
    /// `place/<kind>--<name>/<token>` ([`crate::place_address`]), a role's
    /// place aside, whose agent has the role's alone; none while it holds no
    /// token, as a document written before
    /// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
    pub fn address(&self) -> Option<String> {
        let token = self.token.as_ref()?;
        Some(crate::place_address(&self.short(), token))
    }

    /// The first line of its brief that holds anything, trimmed; none
    /// when it has no brief or a blank one.
    pub fn brief_line(&self) -> Option<&str> {
        self.brief
            .as_deref()?
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
    }
}

/// The paths of a held state that flume's store holds and its document
/// does not: the place's name, branch, base and repository, the spelling
/// of its kind's identity, and its launch's time
/// (each-event-of-a-place-holds-its-own-facts).
const IN_THE_LAUNCH: [&[&str]; 6] = [
    &["place", "name"],
    &["place", "branch"],
    &["place", "base"],
    &["place", "address"],
    &["place", "kind_from", "identity", "spelled"],
    &["trace", "from"],
];

/// The words of a phase that hold why the place's work is over, which the
/// store's end of the place holds and the document does not.
const ENDED_PHASES: [&str; 3] = ["over", "gone", "tidied"];

/// A place's held document, as it is kept and as the store seam reads it:
/// its held state without the facts that flume's store holds. Each of them
/// is absent from it, and none is a blank: the place's name, branch, base
/// and repository, the spelling of its kind's identity, its launch's time,
/// why its work is over, each stage's count of starts, and the outcome and
/// time of each end of a run. It gives each end of a run by its stage and
/// start alone, and no held state but by [`HeldDocument::joined`], which
/// fills each fact from the store. So a reader that has not joined it reads
/// no outcome at all
/// (a-read-document-gives-no-fact-of-flumes-store-before-its-join). A
/// clone shares the document and copies nothing of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct HeldDocument(Arc<serde_json::Value>);

/// An end of a run as a held document gives it: the stage and the start
/// it ended, with no outcome and no time, which flume's store holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunEndRead {
    pub stage: String,
    pub start: u32,
}

/// What a join fills a held document with, each fact from flume's store:
/// the place's launch, why its work is over, each stage's count of runs by
/// its name, and the state and time of each end of a run, in the order
/// [`HeldDocument::run_ends`] gives them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Filling {
    pub name: String,
    pub branch: String,
    pub base: String,
    pub repository: Option<String>,
    /// The kind's identity as its source spells it.
    pub kind: String,
    pub launched_at: Seconds,
    /// Why the place's work is over, where the store holds its end.
    pub over: Option<Over>,
    /// The number of each stage's runs, by the stage's name; a stage the
    /// store holds no run of has none.
    pub runs: BTreeMap<String, u32>,
    /// The state and time of each end of a run, as the store's end gives
    /// its outcome and time.
    pub ends: Vec<(StageState, Seconds)>,
}

/// Whether `end`, an end as a held state writes it, is an end of a run:
/// an end of a stage whose state ends a run, as flume's store holds it.
fn ends_a_run(end: &serde_json::Map<String, serde_json::Value>) -> bool {
    end.get("of").and_then(serde_json::Value::as_str) == Some("stage")
        && end
            .get("state")
            .and_then(|state| serde_json::from_value::<StageState>(state.clone()).ok())
            .is_some_and(StageState::ends_a_run)
}

/// The fields of each object in the array at `field` of `document`.
fn each_of<'a>(
    document: &'a mut serde_json::Value,
    field: &str,
) -> impl Iterator<Item = &'a mut serde_json::Map<String, serde_json::Value>> {
    document
        .get_mut(field)
        .and_then(serde_json::Value::as_array_mut)
        .into_iter()
        .flatten()
        .filter_map(serde_json::Value::as_object_mut)
}

/// The fields of the object at `path` in `document`, where it stands.
fn fields_at<'a>(
    document: &'a mut serde_json::Value,
    path: &[&str],
) -> Option<&'a mut serde_json::Map<String, serde_json::Value>> {
    path.iter()
        .try_fold(document, |at, name| at.get_mut(*name))?
        .as_object_mut()
}

impl HeldDocument {
    /// The document of `state` as it is kept: its JSON without each fact
    /// that flume's store holds. No fact lives in both
    /// (each-event-of-a-place-holds-its-own-facts).
    pub fn of(state: &HeldState) -> HeldDocument {
        let mut document = serde_json::to_value(state).expect("a held state writes as JSON");
        for path in IN_THE_LAUNCH {
            let (last, parents) = path.split_last().expect("a path names a field");
            if let Some(fields) = fields_at(&mut document, parents) {
                fields.remove(*last);
            }
        }
        for word in ENDED_PHASES {
            if let Some(fields) = fields_at(&mut document, &["phase", word]) {
                fields.remove("over");
            }
        }
        for stage in each_of(&mut document, "stages") {
            stage.remove("starts");
        }
        for end in each_of(&mut document, "ends") {
            if ends_a_run(end) {
                end.remove("state");
                end.remove("read_at");
            }
        }
        HeldDocument(Arc::new(document))
    }

    /// Whether this and `other` are one document shared, and not only two
    /// that hold the same.
    pub fn is_shared_with(&self, other: &HeldDocument) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    /// The id of flume's store's place the document is of: its trace's;
    /// none for a document that names no trace.
    pub fn trace(&self) -> Option<&str> {
        self.0.pointer("/trace/trace")?.as_str()
    }

    /// The token its place's launch took, by which the deliveries of its
    /// ends are keyed: a fact the document holds and flume's store does
    /// not. None for a document that holds none.
    pub fn token(&self) -> Option<&str> {
        self.0.pointer("/place/token")?.as_str()
    }

    /// The drive whose store holds the place the document is of: the one
    /// its place names, `local` where it names none
    /// (a-places-drive-is-the-one-its-launch-names).
    pub fn drive(&self) -> &str {
        self.0
            .pointer("/place/drive")
            .and_then(serde_json::Value::as_str)
            .unwrap_or(crate::LOCAL_DRIVE)
    }

    /// Each end of a run the document holds, in its order, by its stage
    /// and start alone.
    pub fn run_ends(&self) -> Vec<RunEndRead> {
        let ends = self.0.get("ends").and_then(serde_json::Value::as_array);
        ends.into_iter()
            .flatten()
            .filter(|end| {
                end.get("of").and_then(serde_json::Value::as_str) == Some("stage")
                    && end.get("state").is_none()
            })
            .filter_map(|end| {
                Some(RunEndRead {
                    stage: end.get("stage")?.as_str()?.to_string(),
                    start: u32::try_from(end.get("start")?.as_u64()?).ok()?,
                })
            })
            .collect()
    }

    /// The held state the document is, each fact it lacks filled from
    /// `filling`; or why not: its work is over and `filling` holds no end
    /// of it, `filling` gives another number of ends of runs than the
    /// document holds, or the document, filled, cannot be read as a held
    /// state (a-read-document-gives-no-fact-of-flumes-store-before-its-join).
    pub fn joined(&self, filling: &Filling) -> Result<HeldState, String> {
        let mut document = serde_json::Value::clone(&self.0);
        let launch: [serde_json::Value; 6] = [
            filling.name.clone().into(),
            filling.branch.clone().into(),
            filling.base.clone().into(),
            filling.repository.clone().into(),
            filling.kind.clone().into(),
            filling.launched_at.into(),
        ];
        for (path, fact) in IN_THE_LAUNCH.iter().zip(launch) {
            let (last, parents) = path.split_last().expect("a path names a field");
            if let Some(fields) = fields_at(&mut document, parents) {
                fields.insert((*last).to_string(), fact);
            }
        }
        for word in ENDED_PHASES {
            if let Some(fields) = fields_at(&mut document, &["phase", word]) {
                let over = filling.over.as_ref().ok_or(
                    "a held document whose work is over, of a place flume's store holds no end of",
                )?;
                let over = serde_json::to_value(over).expect("an end writes as JSON");
                fields.insert("over".into(), over);
            }
        }
        for stage in each_of(&mut document, "stages") {
            let runs = stage
                .get("name")
                .and_then(serde_json::Value::as_str)
                .and_then(|name| filling.runs.get(name))
                .copied()
                .unwrap_or(0);
            stage.insert("starts".into(), runs.into());
        }
        let mut ends = filling.ends.iter();
        for end in each_of(&mut document, "ends") {
            if end.get("of").and_then(serde_json::Value::as_str) != Some("stage")
                || end.contains_key("state")
            {
                continue;
            }
            let (state, read_at) = ends.next().ok_or(
                "a held document holding an end of a run that flume's store holds no end of",
            )?;
            let state = serde_json::to_value(state).expect("a state writes as JSON");
            end.insert("state".into(), state);
            end.insert("read_at".into(), (*read_at).into());
        }
        if ends.next().is_some() {
            return Err(
                "flume's store gives more ends of runs than the held document holds".into(),
            );
        }
        serde_json::from_value(document).map_err(|error| format!("a held document: {error}"))
    }
}

/// A held document read from its JSON, as it is kept; or why it is no
/// document: its JSON is no object. It gives no held state until it is
/// joined with flume's store
/// (a-read-document-gives-no-fact-of-flumes-store-before-its-join).
pub fn read_document(document: serde_json::Value) -> Result<HeldDocument, String> {
    if document.is_object() {
        Ok(HeldDocument(Arc::new(document)))
    } else {
        Err(format!("a held document is a JSON object, not {document}"))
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
    /// Its work is over, and `kept` names what keeps it from removal.
    Over {
        over: Over,
        kept: Option<Kept>,
    },
    /// Removed, its branch and held state still to go, since `at`.
    Gone {
        over: Over,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at: Option<Seconds>,
    },
    /// Its worktree and branch removed, its document kept apart from a
    /// live place's for the ends pending for `pending_for`, since `at`.
    Tidied {
        over: Over,
        at: Seconds,
        pending_for: Vec<String>,
    },
}

/// Why a place's work is over.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Over {
    Landed { commit: Revision },
    Dropped,
    Done,
}

impl Over {
    /// Its word: `landed`, `dropped` or `done`.
    pub fn word(&self) -> &'static str {
        match self {
            Over::Landed { .. } => "landed",
            Over::Dropped => "dropped",
            Over::Done => "done",
        }
    }
}

/// Why a place whose work is over still stands
/// (flume-removes-only-places-it-made-once-their-work-is-over-and-nothing-holds-them).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kept {
    Holds {
        holds: Holds,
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
    /// what could not be read when it could not read whether one does.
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
    /// Due to start, waiting for room on the host.
    WaitingForRoom,
    Refused,
    /// Its agent opened, and not yet said it started.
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
    /// repetition is due, and nothing of the stage has ended.
    Repeating,
    EndedShort,
    Finished,
    /// Its kind hibernates it, and its agent was ended with its session
    /// kept, once idle past its hibernate time or at its caller's word:
    /// the stage neither ended nor moved on, and a resume, a message or a
    /// caller's word resumes it.
    Hibernating,
    /// A command stage's run that failed: its command exited otherwise
    /// than 0, or exited 0 with nothing committed, began otherwise than
    /// its start recorded, or stopped with no exit recorded.
    Failed,
}

impl StageState {
    const ALL: [StageState; 18] = [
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
        StageState::Failed,
    ];

    /// The state's word in an end's key, `ended-short` for
    /// [`StageState::EndedShort`].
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
            StageState::Failed => "failed",
        }
    }

    fn from_word(word: &str) -> Option<StageState> {
        StageState::ALL
            .into_iter()
            .find(|state| state.word() == word)
    }

    /// The state ends a run, as flume's store holds the run's end: its
    /// outcome, delivered, ended short, finished, lost, never begun or, for
    /// a command stage's run, failed
    /// (a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone).
    pub fn ends_a_run(self) -> bool {
        matches!(
            self,
            StageState::Delivered
                | StageState::EndedShort
                | StageState::Finished
                | StageState::Lost
                | StageState::NeverBegun
                | StageState::Failed
        )
    }

    /// The state of a run's end whose outcome is `outcome`, in status's
    /// word; none for a word that is no outcome of a run.
    pub fn of_outcome(outcome: &str) -> Option<StageState> {
        StageState::from_word(outcome).filter(|state| state.ends_a_run())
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
    /// How many times the stage has started.
    pub starts: u32,
    /// The part a refused stage could not fill.
    pub refused_part: Option<String>,
    /// The setting a stage was refused at its start for, with its layer:
    /// a program no agent profile binds, or a variable its account names
    /// that the host user's login environment lacks.
    #[serde(default)]
    pub refused_setting: Option<String>,
    pub end: Option<StageEnd>,
    pub start: Option<StartHeld>,
    /// Since when the stage has stood in its state, so since when it
    /// waits, on its caller or for room on the host.
    #[serde(default, alias = "waiting_since")]
    pub since: Option<Seconds>,
    /// What a stage waiting for room starts with, and its place in the
    /// host's queue.
    #[serde(default)]
    pub room: Option<RoomWait>,
    /// When the wait for room that flume's store holds open for the stage
    /// began, none where the store holds none open for it: the write that
    /// leaves the stage waiting for room commits the wait's begin and sets
    /// it, and the write that takes the stage out of the wait commits its
    /// end and clears it. Read as none from a document written before
    /// (a-wait-for-room-begins-and-ends-in-the-store-with-the-write-that-makes-or-ends-it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wait_recorded: Option<Seconds>,
    /// In a document written before stages kept their count, for a
    /// repeating stage between its repetitions, how many lines
    /// `made.jsonl` held when the first repetition whose lines no end yet
    /// carries started: the stage's end carries every line from there and
    /// lets it go, and no start writes it now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub made_from: Option<usize>,
    /// The start the stage's deliverable counts from, the first of its
    /// starts since it last delivered; none once it delivers or a fix
    /// round sends the place back to it, and in a document written
    /// before, so its next start begins one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub counts: Option<Counted>,
    /// For a session of a statechart kind's stage, its stage, entry,
    /// number, file and declaration. None for a simple kind's stage, and
    /// in a held state written before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<ChartSession>,
    /// For a stage that proposes, the person's round it waits on, its
    /// agent hibernated, or the last it took. None for any other stage,
    /// and in a held state written before
    /// (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub round: Option<RoundHeld>,
    /// The words the stage was sent back with, a failed or conflicting
    /// submission's or found work's, which each fresh agent of it gets
    /// first in its words. It stands until a later send-back replaces it or
    /// a retry of an earlier stage clears it; none in a held state written
    /// before
    /// (a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sent_back: Option<String>,
    /// What a retry gave the stage that no agent has read yet; none once a
    /// start of it began, and in a held state written before
    /// (a-retry-runs-the-stage-it-names-afresh-with-its-words).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub untaken: Option<Untaken>,
}

impl StageHeld {
    /// The stage's start read begun: an agent has read what its retry gave
    /// it.
    pub fn begun(&mut self) {
        self.state = StageState::Begun;
        self.untaken = None;
    }
}

/// What a retry gave a stage whose start has not begun: the question the
/// stage's last agent stopped with, and the retry's own words
/// (a-retry-runs-the-stage-it-names-afresh-with-its-words).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Untaken {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub question: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
}

/// The person's round a stage that proposes waits on: when the start that
/// proposed began, the resume's start for a resumed session; since when
/// the stage waits; the versions the last read gave waiting; the words of
/// the last read that could not run, none once a read runs; and the entry
/// of the newest act of the last round the stage took, none before it
/// took one, so a round's end is taken once
/// (a-stage-that-proposes-waits-on-the-persons-round-in-boom,
/// every-act-of-flume-is-safe-to-repeat).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoundHeld {
    pub began: Seconds,
    pub since: Seconds,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub waiting: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unread: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub taken: Option<u64>,
}

/// The start a stage's deliverable counts from, the first of the stage's
/// starts since it last delivered, or for a repetition the first start
/// given its group: its number, when it began, the branch's head it began
/// at, how many lines `made.jsonl` held then and, for a stage that
/// proposes, Boom's last log entry then. It is the stage's entry, its
/// first ask (a-deliverable-counts-only-when-made-since-its-stages-last-ask).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Counted {
    /// The number of the start that began the count.
    pub start: u32,
    /// When that start began, which a report's write time is read
    /// against.
    pub at: Seconds,
    /// The branch's head that start began at, which a commit since, the
    /// newest commit touching the change and a committed report are read
    /// against.
    pub head: Revision,
    /// How many lines `made.jsonl` held when that start began: the lines
    /// after them count.
    pub made_from: usize,
    /// Boom's last log entry on the place's drive when that start began,
    /// for a stage that proposes through a claims profile; none for any
    /// other stage, and in a count written before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boom: Option<BoomEntry>,
}

impl Counted {
    /// The ask the count begins at, the stage's entry.
    pub fn ask(&self) -> Ask {
        Ask {
            at: self.at,
            head: self.head.clone(),
            made_from: self.made_from,
            boom: self.boom.clone(),
        }
    }
}

/// An ask of a stage, which its deliverable counts from: its entry, as its
/// count holds it, or the newest answer its start took. When it was made,
/// the branch's head then, how many lines `made.jsonl` held then and, for
/// a stage that proposes through a claims profile, Boom's last log entry
/// then, none for any other stage
/// (a-deliverable-counts-only-when-made-since-its-stages-last-ask).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ask {
    /// When it was made, which a report's write time is read against.
    pub at: Seconds,
    /// The branch's head then, else the place's base revision, which a
    /// commit since, the newest commit touching the change and a committed
    /// report are read against.
    pub head: Revision,
    /// How many lines `made.jsonl` held then: the lines after them count.
    pub made_from: usize,
    /// Boom's last log entry on the place's drive then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boom: Option<BoomEntry>,
}

/// Boom's last log entry at an ask, as one read of the claim store's sends
/// found it: the entry read, or the words of a read that could not run
/// (a-reader-keeps-its-own-position).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BoomEntry {
    Read { entry: u64 },
    Unread { reason: String },
}

/// A stage waiting for room on the host
/// (how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomWait {
    /// The order it came to wait in, host-wide, so equals in priority
    /// start in the order they came to wait.
    pub order: u64,
    /// The words it starts with: a fix round's or a retry's.
    pub words: Option<String>,
    /// For a stage waiting after its agent stopped at its account's usage
    /// limit, or after a caller's retry of a conversation reported lost,
    /// that start, why it ended and whether the next may carry its
    /// conversation. None for any other wait, so no other start carries
    /// one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carry: Option<CarryFrom>,
    /// For a stage whose start would carry a conversation, or start a
    /// lost conversation afresh, each process of the host the agent
    /// profile's live last read running that conversation. None when it
    /// read none, and in a wait written before.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub live: Vec<LiveProcess>,
    /// What the agent profile's live last could not read, so the stage
    /// waits as if a process ran its conversation, naming a variable and
    /// never a path. None when it read, and in a wait written before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live_unread: Option<String>,
    /// For a conversation's stage retried while an agent the terminal
    /// brought back stands in the pane of its never-begun start, that
    /// start, whose pane the wait reads: it holds while the terminal reads
    /// that agent standing, and ends once it exits
    /// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    /// None for any other wait, and in a wait written before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left: Option<Identity>,
}

/// A stage's wait to carry the conversation of a start whose agent
/// stopped at its account's usage limit or was reported lost: that start,
/// why it ended, whether the next start may carry its conversation, and
/// why not when it may not.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CarryFrom {
    /// The start whose agent stopped at its account's usage limit, whose
    /// conversation was reported lost, or whose agent hibernated.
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
    /// or its answer. None for any other carry, and in a wait written
    /// before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resumed_by: Option<ResumedBy>,
}

/// Why the start whose conversation a start carries ended: its agent
/// stopped at its account's usage limit, its conversation was reported
/// lost and its caller retried it, or its agent hibernated and a resume
/// carries it. Spent is written by no
/// field, so a wait or a conversation written before reads as spent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CarryCause {
    #[default]
    Spent,
    Lost,
    /// Its agent was hibernated, and a resume carries its session.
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
/// live reads it: its id, and when it started by the host's clock.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveProcess {
    pub pid: u32,
    pub started: Seconds,
}

/// A stage's end as reported when it ended.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageEnd {
    pub head: Option<Revision>,
    pub report: Option<String>,
    /// A stop-short's words, whole.
    pub words: Option<String>,
    /// Whether the stop-short needs an answer or found work.
    #[serde(default)]
    pub needs: Option<StopKind>,
    /// The role's address, whole, a stop-short named as the one its words
    /// are for, which its end goes to in place of the place's recipients;
    /// none when it named none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub addressee: Option<String>,
    /// For a stuck, lost or never-begun end, the agent's last words as
    /// its own record held them.
    #[serde(default)]
    pub last_words: Option<String>,
    /// For a stuck, lost or never-begun end, the commits on the place's
    /// branch since the start.
    #[serde(default)]
    pub commits: Vec<Revision>,
    /// For a never-begun end, what the terminal showed of the agent.
    #[serde(default)]
    pub screen: Option<String>,
    /// What the stage's run recorded it made since the start, each line
    /// as written (a-stage-records-what-it-makes-and-flume-carries-it-as-written).
    #[serde(default)]
    pub made: Vec<Made>,
    /// For a repetition of a repeating stage that ended short, stuck,
    /// lost or never begun, the task group it was given. Boxed, so an end
    /// stays small beside a submission's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<Box<GroupHeld>>,
    /// For a start never begun because its agent began without its
    /// settings a second time in a row, how it began otherwise, by its
    /// variables' names alone. Boxed, so an end stays small.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unsettled: Option<Box<Unsettled>>,
    /// For a conversation's stage read lost while an agent the terminal
    /// brought back stands in its last start's pane, that flume left that
    /// agent there, sent nothing
    /// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub left_in_pane: bool,
    /// For a stop-short needing an answer whose agent was kept open for
    /// it, the time it is kept open until: its stop-short's time and its
    /// start's `keep_open`. None when it was not kept open, and in an end
    /// written before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open_until: Option<Seconds>,
    /// For an agent kept open, when and why a settle read it let go, once
    /// one did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed: Option<SessionClosed>,
    /// For a stage flume ended short because its agent was quiet past the
    /// stage's limit with nothing delivered and nothing said, flume's
    /// first reading of it quiet, the time that limit ran from; none for
    /// an agent's own stop-short and every other end, and in an end
    /// written before (a-stuck-stage-ends-short-in-flumes-words-with-one-notice).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idle_since: Option<Seconds>,
    /// For a stage that proposes flume ended short because the store held
    /// no round of its own on its place's origin, that origin; none for
    /// every other end, and in an end written before
    /// (a-stage-that-proposes-waits-on-the-persons-round-in-boom,
    /// a-stuck-stage-ends-short-in-flumes-words-with-one-notice).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub no_round_on: Option<String>,
    /// For a command stage's run, what it ran to: its exit, and the path
    /// of its output. None for an agent's end, and in an end written
    /// before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ran: Option<Ran>,
}

/// What a command stage's run ran to: its command's exit, none when its
/// run recorded none, and the absolute path of the file in the place's
/// own folder that keeps its output whole
/// (a-commands-run-script-keeps-its-output-and-tells-its-exit).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ran {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit: Option<i32>,
    pub output: String,
}

/// One line a stage's run wrote of what it made: a JSON object naming the
/// thing, kept whole with every field as the run wrote it, or a line that
/// is no such object, kept as its text so the run's mistake is seen and
/// not dropped. flume builds, checks and rewrites no address of it
/// (a-stage-records-what-it-makes-and-flume-carries-it-as-written).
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

/// One start of a stage and its agent, or of a command stage's run.
/// Whether its agent lives is never a flag of its own: it is the one
/// observation of the agent, which [`StartHeld::observed`] caches
/// (one-observation-says-whether-a-starts-agent-lives). A start written
/// before with a `live` flag reads it once, as [`StartHeld::deserialize`]
/// says, and is written back with none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(remote = "Self")]
pub struct StartHeld {
    /// Whether it is a command stage's run, which is no agent: it took no
    /// room and no account, and its terminal runs its command; false for
    /// an agent's start, and in a start written before.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub command: bool,
    pub n: u32,
    pub started_at: Seconds,
    /// The branch's head when the stage started.
    pub start_head: Revision,
    /// How many lines `made.jsonl` in the place's folder held when the
    /// stage started: the lines after them are this start's.
    #[serde(default)]
    pub made_from: usize,
    /// A retry's or a failed submission's words.
    pub words: Option<String>,
    pub identity: Identity,
    pub secret: Secret,
    pub program: String,
    /// The settings it started with, each value as its layer wrote it.
    pub settings: Settings,
    /// Each setting's layer and value as written, by `program`, `model`,
    /// `effort`, `instructions` or `env.<NAME>`, a variable's from its
    /// account and its value [`crate::SET`], so no value is kept.
    #[serde(default)]
    pub from: BTreeMap<String, Given>,
    /// The account it runs under, none when its stream and the host
    /// name no pool.
    pub account: Option<AccountHeld>,
    /// What its agent is to run under, which the agent's word that it
    /// started is compared with: its program, its account and each
    /// variable's digest keyed by its secret, never a value
    /// (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
    pub start_record: StartRecord,
    /// The agent's own record, once a reading names it.
    pub record: Option<String>,
    pub prompt: Prompt,
    pub begun_at: Option<Seconds>,
    /// flume's first reading of the agent quiet with nothing delivered.
    pub first_quiet: Option<Seconds>,
    pub last_head: Revision,
    pub last_head_move: Seconds,
    /// Reported working past its limit.
    pub past_limit: bool,
    /// The command a person runs in the place to start the agent, when
    /// the terminal printed it rather than ran it.
    #[serde(default)]
    pub printed: Option<String>,
    /// For a repetition of a repeating stage, the task group it was
    /// given: the first holding a task unticked at `start_head`, or none
    /// when every task was ticked there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<GroupHeld>,
    /// Each role's address, whole, its prompt listed for a stop-short to
    /// name, in the prompt's order, read from the host's sources at the
    /// start. None when it listed none, and in a start written before.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub may_name: Vec<String>,
    /// The command of flume's opening the agent, as the host names it,
    /// until the terminal's open answers: while it lives, the terminal may
    /// still be bringing the program up, and no other command sends the
    /// prompt or answers the program's questions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opening: Option<String>,
    /// The question the agent's program shows a person before it takes
    /// its prompt, which flume does not answer, as the terminal last read
    /// it: the place waits on a person while it shows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dialog: Option<Dialog>,
    /// For a start after its stage's agent stopped at its account's usage
    /// limit, or after a caller's retry of a conversation reported lost,
    /// whether it carries that agent's conversation, or why not. None for
    /// any other start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conversation: Option<Conversation>,
    /// The session its agent opened in, with where it came from; none
    /// for an agent opened beside a pane, and in a start written before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<SessionHeld>,
    /// The label its place started under, with where it came from, which
    /// its agent counts toward until it ends. None when it had none, and
    /// in a start written before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<LabelHeld>,
    /// The terminal its agent opened in, with where it came from; none in
    /// a start written before, which is the host's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terminal: Option<ProfileHeld>,
    /// The name of the stream its agent opened in, which a live control's
    /// move of the place leaves the agent in. None in a start written
    /// before, which opened in its place's stream
    /// (each-stream-runs-its-agents-in-its-own-terminal-and-an-agent-stays-where-it-opened).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stream: Option<String>,
    /// Its program's own settings beyond the keys its settings hold: each
    /// file a layer named for its program, and how its command passed the
    /// keys. None when no layer gave its program an entry, and in a start
    /// written before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own: Option<OwnHeld>,
    /// How many answers its agent took in its session, each handed to it
    /// while it was kept open. Zero, written by no field, in a start
    /// written before.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub answered: u32,
    /// Its agent hibernated: since when, why, and the account it ran
    /// under. None while it has not, and in a start written before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hibernated: Option<HibernationHeld>,
    /// Each resume of the start, in order, the last its current agent's;
    /// none for a start never resumed, and in a start written before.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub resumes: Vec<ResumeHeld>,
    /// Until when a message is being handed to its agent, marked in one
    /// write before the message reads the agent and cleared once it ends:
    /// no settle hibernates the agent, and no caller's hibernate is taken
    /// unforced, while it stands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handing: Option<Seconds>,
    /// The earlier start of its stage its deliverable counts from, where
    /// it began at one: none when it counts from itself, and in a start
    /// written before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub counts: Option<Counted>,
    /// Boom's last log entry on the place's drive when it began, which its
    /// own count holds, for a stage that proposes through a claims
    /// profile; a resume's its start's. None for any other stage, and in a
    /// start written before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boom: Option<BoomEntry>,
    /// The ask of the newest answer it took, handed to its agent kept open
    /// or resuming it hibernated, which its deliverable counts from; a
    /// resume's its start's. None while it took none, for a retry's start,
    /// whose prompt is no ask, and in a start written before
    /// (a-deliverable-counts-only-when-made-since-its-stages-last-ask).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked: Option<Ask>,
    /// Its span in its place's trace, 16 hex digits, named as the write
    /// that claims it is made, before its agent's command is built; none
    /// in a start written before, until its next write.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub span: Option<String>,
    /// Since when a settle read its agent asking a person, none while it
    /// is not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asking_since: Option<Seconds>,
    /// When a settle first read its agent waiting and when one last did,
    /// none while none has, or once a settle read it otherwise; the core
    /// reads its own work from it where its profile does not build own
    /// work (flume-runs-every-program-its-terminal-can-start-under-a-profile).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waiting_read: Option<WaitingRead>,
    /// Since when the settles have read its agent neither quiet nor at
    /// work, asking or waiting on work of its own, a part of it unread;
    /// none while they read it otherwise
    /// (flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unread_since: Option<Seconds>,
    /// Since when the settles have read its agent waiting, asking no one,
    /// with its own work running; none while they read it otherwise
    /// (the-stop-check-sends-back-an-agent-that-would-go-quiet-with-nothing-done-and-nothing-said).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own_work_since: Option<Seconds>,
    /// Whether the terminal's open named its agent, answering opened or
    /// holding it at its program's question: written once, where the open
    /// answers; false while flume's opening command runs, and for a start
    /// the terminal never opened
    /// (one-observation-says-whether-a-starts-agent-lives).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub named: bool,
    /// The terminal's words of its open, or its run, where the terminal
    /// gave it no answer in time: what the open left may come up late, so
    /// the start's watch says whether anything of it runs, as a named
    /// one's does, and its stage is closed. None for an open the terminal
    /// answered, and in a start written before
    /// (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one,
    /// one-observation-says-whether-a-starts-agent-lives).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unanswered: Option<String>,
    /// The last observation of its agent a settle wrote, with when: a cache
    /// that the observation overrides, none until a settle wrote one
    /// (flumes-record-of-an-agent-follows-what-it-reads-of-the-agent-now).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observed: Option<Observed>,
    /// When a settle first read the agent of the start, closed never
    /// begun, not quiet, so it holds room past its close; none while no
    /// settle has (a-start-holds-room-only-while-its-agent-lives).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outlives_since: Option<Seconds>,
    /// When a settle ended the agent of the start, closed never begun,
    /// read quiet, so no settle ends or reports it again before its exit;
    /// none while none has
    /// (flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended_quiet_at: Option<Seconds>,
}

/// How a start's agent exited, as its watch heard it or its record
/// holds it: its code read; ended with no code read, as an exit notice on
/// a process that is not flume's child gives it; gone, the process,
/// block or lease absent when its watch was armed; a lease lapsed with no
/// renewal; never opened, no agent named once flume's opening command no
/// longer ran; never renewed, a watch with no sender by its stage's
/// limit; read from a record written with `live: false` before
/// (an-agent-lives-until-its-machine-sends-its-exit); or rebooted, the
/// start begun before the host's last boot, which no process outlives
/// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "why", rename_all = "snake_case")]
pub enum Exit {
    Code { code: i32 },
    Ended,
    Gone,
    Lapsed,
    NeverOpened,
    NeverRenewed,
    RecordedBefore,
    Rebooted,
}

impl Exit {
    /// The exit in a person's words, as status gives it.
    pub fn words(&self) -> String {
        match self {
            Exit::Code { code } => format!("exited with code {code}"),
            Exit::Ended => "exited".into(),
            Exit::Gone => "exited, gone".into(),
            Exit::Lapsed => "exited, its lease lapsed".into(),
            Exit::NeverOpened => "exited, never opened".into(),
            Exit::NeverRenewed => "exited, never renewed".into(),
            Exit::RecordedBefore => "exited, read from a record written before".into(),
            Exit::Rebooted => "exited, the host rebooted".into(),
        }
    }
}

/// What a living agent does, as its terminal reads it: working, waiting,
/// asking a person, or unknown, a reading of it stopped while its watch
/// heard no exit among them, so it is never quiet by that reading
/// (one-observation-says-whether-a-starts-agent-lives).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Doing {
    Working,
    Waiting,
    Asking,
    Unknown,
}

impl Doing {
    pub fn name(self) -> &'static str {
        match self {
            Doing::Working => "working",
            Doing::Waiting => "waiting",
            Doing::Asking => "asking",
            Doing::Unknown => "unknown",
        }
    }
}

/// What a living agent said, from its own record: whether it started
/// under its start's identity, received its prompt, and asks a person
/// (the-agent-seam-answers-from-the-programs-own-record-or-says-unknown).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Said {
    pub started: crate::Reading,
    pub received: crate::Reading,
    pub asking: crate::Reading,
}

/// The one observation of a start's agent: coming up, while flume's
/// opening command runs before the terminal names it or its watch has no
/// sender yet; living until its watch hears its exit, with what it does
/// and what it said where the observation read them whole; unknown, with
/// why, while its watch's sender is out of reach; or exited, with how
/// (one-observation-says-whether-a-starts-agent-lives).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "is", rename_all = "snake_case")]
pub enum Observation {
    ComingUp,
    Lives {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        doing: Option<Doing>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        said: Option<Said>,
    },
    Unknown {
        why: String,
    },
    Exited {
        exit: Exit,
    },
}

impl Observation {
    /// A living agent, its doing and words unread.
    pub fn lives() -> Observation {
        Observation::Lives {
            doing: None,
            said: None,
        }
    }

    /// The exit, where it exited.
    pub fn exit(&self) -> Option<&Exit> {
        match self {
            Observation::Exited { exit } => Some(exit),
            _ => None,
        }
    }

    /// Whether it exited.
    pub fn exited(&self) -> bool {
        self.exit().is_some()
    }

    /// Whether it differs from `other` by its kind or why, never by what
    /// a living agent does or said, so a record is written only where
    /// it would say another thing
    /// (flumes-record-of-an-agent-follows-what-it-reads-of-the-agent-now).
    pub fn differs(&self, other: &Observation) -> bool {
        match (self, other) {
            (Observation::ComingUp, Observation::ComingUp)
            | (Observation::Lives { .. }, Observation::Lives { .. }) => false,
            (Observation::Unknown { why }, Observation::Unknown { why: other }) => why != other,
            (Observation::Exited { exit }, Observation::Exited { exit: other }) => exit != other,
            _ => true,
        }
    }

    /// The observation in a person's words: `coming up`, `lives` and
    /// what it does, `unknown` and why, or its exit.
    pub fn words(&self) -> String {
        match self {
            Observation::ComingUp => "coming up".into(),
            Observation::Lives { doing: None, .. } => "lives".into(),
            Observation::Lives {
                doing: Some(doing), ..
            } => format!("lives, {}", doing.name()),
            Observation::Unknown { why } => format!("unknown: {why}"),
            Observation::Exited { exit } => exit.words(),
        }
    }
}

/// An observation a settle wrote, and when
/// (flumes-record-of-an-agent-follows-what-it-reads-of-the-agent-now).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Observed {
    pub observation: Observation,
    pub at: Seconds,
}

impl Serialize for StartHeld {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        StartHeld::serialize(self, serializer)
    }
}

impl<'de> Deserialize<'de> for StartHeld {
    /// A start as written, a `live` flag of a start written before read
    /// once: live as named by its terminal with no observation, which the
    /// next settle observes, and not live as named and exited, read from a
    /// record written before at its start's time; neither is written back
    /// (flumes-record-of-an-agent-follows-what-it-reads-of-the-agent-now).
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        let mut written = serde_json::Value::deserialize(deserializer)?;
        let live = written
            .as_object_mut()
            .and_then(|fields| fields.remove("live"))
            .and_then(|live| live.as_bool());
        let mut start = StartHeld::deserialize(written).map_err(D::Error::custom)?;
        match live {
            Some(true) => start.named = true,
            Some(false) => {
                start.named = true;
                if !start.exited() {
                    start.observed = Some(Observed {
                        observation: Observation::Exited {
                            exit: Exit::RecordedBefore,
                        },
                        at: start.started_at,
                    });
                }
            }
            None => {}
        }
        Ok(start)
    }
}

/// When settles read a start's agent waiting: `since`, the first that did
/// in a row, and `at`, the last.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WaitingRead {
    pub since: Seconds,
    pub at: Seconds,
}

impl StartHeld {
    /// Whether its record holds its agent's exit, which is final: no
    /// watch is armed for it again, and only a start whose record holds
    /// none may still be live
    /// (one-observation-says-whether-a-starts-agent-lives).
    pub fn exited(&self) -> bool {
        self.observed
            .as_ref()
            .is_some_and(|observed| observed.observation.exited())
    }

    /// The start its deliverable counts from: its `counts`, or else its
    /// own number, time, head and lines of `made.jsonl`.
    pub fn counted(&self) -> Counted {
        self.counts.clone().unwrap_or_else(|| self.own_count())
    }

    /// This start's own point, which a count it begins holds.
    pub fn own_count(&self) -> Counted {
        Counted {
            start: self.n,
            at: self.started_at,
            head: self.start_head.clone(),
            made_from: self.made_from,
            boom: self.boom.clone(),
        }
    }

    /// The stage's last ask, which its deliverable counts from: the ask of
    /// the newest answer this start took, else the stage's entry, the ask
    /// its [`StartHeld::counted`] holds
    /// (a-deliverable-counts-only-when-made-since-its-stages-last-ask).
    pub fn last_ask(&self) -> Ask {
        self.asked.clone().unwrap_or_else(|| self.counted().ask())
    }
}

/// A start's agent hibernated: since when, why, and the account it ran
/// under, none when it ran under none
/// (a-stage-that-hibernates-ends-its-agent-and-keeps-its-session-for-a-resume).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HibernationHeld {
    pub since: Seconds,
    pub why: HibernatedBy,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
}

/// Why a start's agent hibernated: idle past its hibernate time, at its
/// caller's word, at the end of its keep-open wait, or where a stage that
/// proposes would end, to wait on the person's round
/// (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HibernatedBy {
    Idle,
    Caller,
    KeptOpen,
    Round,
}

impl HibernatedBy {
    pub fn name(self) -> &'static str {
        match self {
            HibernatedBy::Idle => "idle",
            HibernatedBy::Caller => "caller",
            HibernatedBy::KeptOpen => "kept_open",
            HibernatedBy::Round => "round",
        }
    }
}

/// One resume of a start: when, what started it, its agent's identity,
/// the words it was given, none at a bare resume, and whether it carried
/// the start's conversation or why not
/// (a-resume-goes-on-with-the-hibernating-stages-own-session).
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
/// answer to the stop-short its agent waits on, a batch pending at its
/// role's address, or the person's round that sent its proposal back
/// (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResumedBy {
    Caller,
    Message,
    Answer,
    Delivery,
    Round,
}

impl ResumedBy {
    pub fn name(self) -> &'static str {
        match self {
            ResumedBy::Caller => "caller",
            ResumedBy::Message => "message",
            ResumedBy::Answer => "answer",
            ResumedBy::Delivery => "delivery",
            ResumedBy::Round => "round",
        }
    }
}

/// A start's own settings beyond its keys: each file a layer named for
/// its program, most specific first, and how its command passed the keys,
/// its arguments naming the files it lists, none when it passed none or
/// until it is opened.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnHeld {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<crate::OwnFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub passed: Option<String>,
}

/// Whether a start carries the conversation of its stage's start before
/// it, whose agent stopped at its account's usage limit or was reported
/// lost: that start's number, why it ended, and why not when it does not.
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
/// read it shown.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dialog {
    pub words: String,
    pub since: Seconds,
}

/// What a start's agent is to run under
/// (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word):
/// the program its settings resolved, the account it runs under, none
/// when it has none, and, by
/// each variable's name, the variable's digest, HMAC-SHA256 keyed by the
/// start's secret over its name, a zero byte and its value, in hex. It
/// covers each variable of the start's resolved environment and
/// `FLUME_AGENT`, `FLUME_PLACE` and `FLUME_STAGE`; never `PATH` or `SHELL`,
/// which a terminal sets for its own sake, the login environment beneath
/// the settings, or `FLUME_SECRET`, which the started ack checks itself.
/// No value is kept, and no guessed value is tested against a digest
/// without the secret. Its mode is the value the start's profile passes,
/// none when the settings give no mode, and in a record written before.
/// Its session is the one the start resumes, none when it carries no
/// conversation, and in a record written before.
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

/// Where a place's priority came from, and, for a live control's
/// reprioritise, the control's id
/// (status-gives-each-fact-of-each-place-with-where-it-came-from).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriorityHeld {
    pub from: PriorityFrom,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub control: Option<String>,
}

/// What gave a place's priority: its launch, zero where it gave none; an
/// offer's; the place it was launched for, a fix's base place or the
/// earlier place of a place for notes; a role's entry; a caller's change;
/// or a live control's reprioritise.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PriorityFrom {
    #[default]
    Launch,
    Offer,
    Origin,
    Role,
    Caller,
    Control,
}

/// The account a start runs under: its pool, its name, and whether the
/// pool's strategy or the conversation it carries chose it, or an
/// intent's affinity where an earlier version chose it; and where its
/// pool came from, its stream's or the host's, left out of the JSON where
/// none and read as none where a start recorded before holds none
/// (status-gives-each-fact-of-each-place-with-where-it-came-from).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountHeld {
    pub pool: String,
    pub name: String,
    pub from: AccountFrom,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pool_from: Option<crate::PoolFrom>,
}

/// What chose a start's account: the pool's strategy, or, for a lost or
/// hibernated conversation's start, the account its earlier start ran
/// under, which holds its conversation
/// (flume-chooses-an-account-at-each-start-under-the-room-lock).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccountFrom {
    /// An intent's affinity, which an earlier version wrote: no start of
    /// this version gives it, and a held state that holds it reads as
    /// written (an-upgrade-of-flume-or-sluice-starts-with-no-state).
    Affinity,
    Strategy,
    Conversation,
}

/// A move from one account to another: of a stage, whose start went to
/// another account than its last, or of an intent, as an earlier version
/// wrote it; why, and when. The agents after it start without the earlier
/// account's cache. A stage's move after its agent stopped at its
/// account's usage limit says whether its conversation went with it, none
/// for any other. A move off an account past its threshold names the
/// window that held it and when that window resets, none for any other
/// and on a move recorded before.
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

/// What moved between accounts: a stage, or, as an earlier version wrote
/// it, an intent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "on", rename_all = "snake_case")]
pub enum MoveOn {
    Stage {
        stage: String,
    },
    /// An intent's affinity's move for the program whose account moved,
    /// none where the version that wrote it kept one account for the
    /// intent. Only an earlier version wrote it: no start of this version
    /// gives it, and a held state that holds it reads as written
    /// (an-upgrade-of-flume-or-sluice-starts-with-no-state).
    Intent {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        program: Option<String>,
    },
}

/// Why a start went to another account: the one before was spent, past
/// its threshold, or at its own bound.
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
/// title and its tasks' texts.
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

/// A landing kind's submission as flume keeps it, with no wait held on
/// it (flume-submits-a-landing-place-after-its-last-stage-and-holds-no-wait-on-the-verdict).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubmissionHeld {
    /// The last stage delivered and its submission is to be made.
    pub due: bool,
    /// How many times flume submitted the place, each counted in the
    /// write that records the merge queue's answer to it, so no reader
    /// finds a submit counted without its answer.
    pub submits: u32,
    /// flume called the merge queue to submit the place and has not yet
    /// recorded its answer: marked, with no count, before the call, so a
    /// command stopped during the call leaves it known, and cleared in
    /// the write that counts the submit with its answer.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub submitting: bool,
    /// How many send-backs the place has taken.
    pub send_backs: u32,
    /// The submission flume last made, by the merge queue's id, so a
    /// withdrawal of it is told from a hand's. For a request,
    /// the entry its intake took it in as, once read.
    #[serde(default)]
    pub id: Option<String>,
    /// The request the merge queue answered flume's last submit with, a
    /// forge's pull request by its number, when it takes the base's work
    /// as requests: the submission is the entry an intake takes it in as.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request: Option<String>,
    /// The newest submission of the branch the merge queue held when the
    /// place was launched, and again before each submit of flume's, by
    /// its id: an earlier place's of the same name, or the entry of the
    /// place's submission before, which this place never reads as its
    /// own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    /// The last outcome flume collected, or its refusal at submit.
    pub verdict: Option<Verdict>,
    /// The base's revision that the merge queue tested against, where the
    /// verdict is a conflict at one, held and cleared with the verdict:
    /// [`SubmissionHeld::conflict_revision`] gives it. None in a state
    /// written before
    /// (a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub onto: Option<Revision>,
    /// Why the place waits for its caller's retry or drop.
    pub waiting: Option<String>,
    /// Since when it has waited so.
    #[serde(default)]
    pub waiting_since: Option<Seconds>,
    /// Why the place's inbox could not be read at the last settle that
    /// read it, which acted on nothing.
    #[serde(default)]
    pub unread: Option<String>,
    /// Each branch the place's inbox passed over at the last settle that
    /// read it, with its words, its outcomes left pending for a later
    /// one; the outcomes of every other branch were acted on.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub passed_over: Vec<PassedOver>,
    /// The place's wait in `waiting` is a held landing's: the forge
    /// refused the landing of its open submission, which the merge queue
    /// holds, and the place waits on its caller. False in a state written
    /// before (a-landing-the-forge-refused-is-held-and-neither-fails-nor-lands).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub landing_refused: bool,
    /// flume host ended before the merge queue answered the submit it was
    /// making, as its next start marked it: the submission is due, whatever
    /// holds it, and the next settle takes the entry that the merge queue
    /// made of it, or submits again where it made none. False in a state
    /// written before
    /// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages,
    /// an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cut_off: bool,
    /// The place's submissions before the last whose ends are not known
    /// yet, or are known and not yet told, in the order they were made:
    /// each leaves once its end is recorded, or once nobody is to be told
    /// (flume-confirms-an-outcome-only-once-it-acted-on-it).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub earlier: Vec<EarlierSubmission>,
    /// When the merge queue answered the last submit with its request, or
    /// the request was last read since, by the host's clock, so a settle
    /// reads it again only after a time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_read: Option<Seconds>,
}

/// One of the place's submissions that a later one followed before flume
/// knew its end. It starts nothing and moves the place no more.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EarlierSubmission {
    /// The number it was counted as.
    pub submit: u32,
    /// Its entry, by the merge queue's id.
    pub id: String,
    /// flume's own later submit took its place, so its withdrawal is
    /// flume's own and told to nobody.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub replaced: bool,
    /// Its end once read, until that end is recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verdict: Option<Verdict>,
}

impl SubmissionHeld {
    /// Whether flume submitted the place or is submitting it now.
    pub fn made(&self) -> bool {
        self.submits > 0 || self.submitting
    }

    /// Whether the merge queue has the place's submission, as far as the
    /// last settle read: the submit is being asked, or was cut off before
    /// its answer, or it was made with nothing due, no verdict and no wait
    /// on the place's caller
    /// (a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes).
    pub fn in_merge_queue(&self) -> bool {
        self.submitting
            || self.cut_off
            || (self.submits > 0 && !self.due && self.verdict.is_none() && self.waiting.is_none())
    }

    /// The base's revision that the merge queue tested against, while the
    /// place's newest submission stands in conflict: none for any other
    /// verdict, and none once a submission is due, which is then the
    /// newest.
    pub fn conflict_revision(&self) -> Option<&Revision> {
        match self.verdict {
            Some(Verdict::Conflict { .. }) if !self.due => self.onto.as_ref(),
            _ => None,
        }
    }
}
