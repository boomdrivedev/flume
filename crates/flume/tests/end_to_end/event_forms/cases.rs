//! The table: what flume's code can say in each event, field by field. Each
//! case leaves the state that a decision leaves, and names the field that it
//! is there for.

use super::doors::{self, told, Door};
use super::forms::{shapes, Forms, Says};
use super::{now, own, reads};
use crate::real_stores::RealStores;
use flume_conformance::engine::world::{launch, launched, World};
use flume_core::machine::words::Known;
use flume_core::{amendments::AmendmentAnswer, Joined, Writes};
use flume_fakes::{commit, not_begun};
use flume_seams::*;
use serde::de::DeserializeOwned;
use std::collections::BTreeMap;
use std::sync::Arc;

type Set = Box<dyn Fn(&mut HeldState)>;
type ByAnother = Box<dyn Fn(&RealStores, &PlaceId) -> Result<(), String>>;

/// The place that a case begins with: what it is launched as, and the turns
/// after that.
#[derive(Clone, Copy)]
pub struct Base {
    pub launch: fn(&mut HeldState),
    pub turns: &'static [fn(&mut HeldState)],
}

pub enum Step {
    /// What the door of the value said, where it let it not in.
    Door(Result<(), String>),
    /// The launch itself writes the event.
    Launch(Set),
    Turn(Set),
    /// Flume writes it by another of its writers.
    Act(ByAnother),
}

pub struct Case {
    pub event: &'static str,
    pub field: &'static str,
    pub says: Says,
    /// What more there is to say of the case.
    pub what: &'static str,
    pub base: Base,
    /// What the launch has beside the base, where a turn after it writes the
    /// event.
    pub launched: Option<Set>,
    /// Whether an act ends the place that it is beside.
    pub ends: bool,
    /// The most characters that the door takes, where they are fewer than the
    /// form's.
    pub most: Option<usize>,
    pub step: Step,
}

/// What no code of flume's says.
pub struct Never {
    /// The event, or every event that has the field where it is empty.
    event: &'static str,
    /// The field, with every part of it; the whole event where it is empty.
    pub field: &'static str,
    /// The words, `empty`, `given`, `largest` with what is past it, `past`
    /// alone, or everything where there are none.
    says: &'static [&'static str],
}

impl Never {
    pub fn is_of(&self, event: &str, field: &str, says: &Says) -> bool {
        let part = field.strip_prefix(self.field);
        let within = part.is_some_and(|rest| rest.is_empty() || rest.starts_with('/'));
        let named = match says {
            Says::Word(word) => self.says.contains(&word.as_str()),
            Says::Empty => self.says.contains(&"empty"),
            Says::Given => self.says.contains(&"given"),
            Says::Full => self.says.contains(&"largest"),
            Says::Past | Says::Shaped(_) => {
                self.says.contains(&"largest") || self.says.contains(&"past")
            }
            Says::Written => false,
        };
        (self.event.is_empty() || self.event == event) && within && (self.says.is_empty() || named)
    }
}

const fn never(event: &'static str, field: &'static str, says: &'static [&'static str]) -> Never {
    Never { event, field, says }
}

pub const NEVER: &[Never] = &[
    // No decision hands a turn the work that comes first (turn.rs, `Work`).
    never("AnswerReceived", "/prerequisites", &[]),
    never("DecisionAnswered", "/prerequisites", &[]),
    never("QuestionAnswered", "/prerequisites", &[]),
    never("RetryRequested", "/prerequisites", &[]),
    never("WaitStarted", "/prerequisite", &[]),
    never("WaitEnded", "/prerequisite_end", &[]),
    // turn.rs, `launch_event`: the launch says these one way.
    never("PlaceLaunched", "/planned_work", &[]),
    // A member's event, which the cloud writes and flume keeps.
    never("MoveMade", "", &[]),
    never("PlaceLaunched", "/promotion_policy", &["manual"]),
    // turn.rs, `account_changed`: a move is a stage's.
    never("AccountChanged", "/stage", &["empty"]),
    // The acts that a turn begins (changes.rs), and how each ends. The queue
    // alone ends one timed out (act_limits.rs holds that).
    never(
        "ExternalCallStarted",
        "/call_type",
        &[
            "end_processes",
            "open_branch",
            "close_branch",
            "move_checkout",
            "launch_place",
            "wake_role",
            "save_work",
            "remove_saved_work",
        ],
    ),
    never(
        "ExternalCallFinished",
        "/outcome",
        &["timed_out", "not_started"],
    ),
    // typed.rs, `named_prompts`: an answer names one prompt at least.
    never("AnswerReceived", "/typed/prompts", &["empty"]),
    // An end's key has a stage's name, at most 300 characters, and 30 more.
    never("AnswerReceived", "/end_key", &["largest"]),
    never("QuestionAsked", "/question_key", &["largest"]),
    // A region's or a state's path has at most 300 characters (launch.rs,
    // `chart_runs`), and the key has the region's with a number behind it.
    never("QuestionAsked", "/region_state/region", &["largest"]),
    never("QuestionAsked", "/region_state/state", &["largest"]),
    // changes.rs, `questions`: at most the four moves.
    never("QuestionAsked", "/allowed_moves", &["empty", "largest"]),
    // changes.rs, `waits`: a place waits on an answer, a retry or a drop.
    never("WaitStarted", "/awaited_move", &["ask"]),
    // questions.rs, `QuestionSet::read`: a list of a set has an item or is
    // left out, and `answer` and `takes` are each a word that flume knows.
    never("QuestionAsked", "/question_set/questions", &["empty"]),
    never(
        "QuestionAsked",
        "/question_set/questions/*/answer",
        &["largest"],
    ),
    never(
        "QuestionAsked",
        "/question_set/questions/*/takes",
        &["largest"],
    ),
    // The parts of a set that flume keeps as it is given them and does
    // nothing of.
    never("QuestionAsked", "/question_set/follows", &[]),
    never("QuestionAsked", "/question_set/replies", &[]),
    never("QuestionAsked", "/question_set/questions/*/shows", &[]),
    never("QuestionAsked", "/question_set/questions/*/steps", &[]),
    never(
        "QuestionAsked",
        "/question_set/questions/*/options/*/shows",
        &[],
    ),
    never(
        "QuestionAsked",
        "/question_set/questions/*/options/*/stakes",
        &[],
    ),
    // A place that stands changes its priority by its caller or a control,
    // and its stream by a control's move (requests.rs).
    never(
        "PlacePriorityChanged",
        "/priority_source",
        &["launch", "offer", "origin", "role"],
    ),
    never(
        "PlaceStreamChanged",
        "/stream_source",
        &[
            "launch",
            "intent",
            "host_repository_kind",
            "host_repository",
            "host_kind",
            "drive",
            "default",
        ],
    ),
    never(
        "PlaceStreamChanged",
        "/stream_selector",
        &["given", "largest"],
    ),
    never("PlaceStreamChanged", "/stream_selector/repository", &[]),
    never("PlaceStreamChanged", "/stream_selector/kind", &[]),
    never("PlaceStreamChanged", "/control_id", &["empty"]),
    // Kinds, seams::Layer: the source of a setting is one of nine words.
    never("StageStarted", "/setting_sources/*/source", &["largest"]),
    // turn.rs, `started`: a program that refuses its settings starts nothing.
    never("StageStarted", "/program_settings_status", &["refused"]),
    never("WaitStarted", "/waiting_on", &["prerequisite"]),
    // changes.rs, `rounds`: a wait on a round alone changes, by its claims.
    never("WaitChanged", "/unanswered_claim_count", &["empty"]),
    // changes.rs, `waits`: a stall gives one reason why nobody is known.
    never("WaitOverdue", "/answerer_unknown_reason", &["largest"]),
    // amendments.rs, `past_its_form`: an amendment names a claim at least.
    never("AmendmentKept", "/amendment/claims", &["empty"]),
    // changes.rs: each problem has its words.
    never("PlaceProblemFound", "/error_text", &["empty"]),
    never("AgentRead", "/exited/kind", &["signal"]),
    never("AgentRead", "/exited/signal", &["given"]),
    never("AgentLeft", "/end", &["empty"]),
    never("ScreenRead", "/end", &["empty"]),
    never("WatchStarted", "/by", &["given"]),
    // The questions of stop-shorts are answered by `AnswerReceived`: this
    // answers a decision, by a word of its kind and by somebody (drive.rs).
    never("QuestionAnswered", "/answer_text", &["largest"]),
    never("QuestionAnswered", "/answered_by", &["empty"]),
    // A drive's id has at most 128 characters (weir-drive-id).
    never("PlaceRegistered", "/drive_id", &["largest"]),
    never("NotesRead", "/drive_id", &["largest"]),
    never("NotesLaunchOwed", "/drive_id", &["largest"]),
    never("NotesLaunchEnded", "/drive_id", &["largest"]),
    never("OriginAdded", "/drive_id", &["largest"]),
    never("StreamPaused", "/drive_id", &["largest"]),
    never("StreamDrained", "/drive_id", &["largest"]),
    never("StreamResumed", "/drive_id", &["largest"]),
    never("RepositoriesChanged", "/drive_id", &["largest"]),
    // The socket's schema refuses these first (host/repositories.rs, `give`).
    never("RepositoriesChanged", "/repositories/*", &["largest"]),
    never("RepositoriesChanged", "/repositories", &["past"]),
    // A path of this computer has fewer than 4096 bytes.
    never("AgentRecordFound", "/record_path", &["past"]),
    never("BranchKept", "/repository_path", &["past"]),
    never("BranchReleased", "/repository_path", &["past"]),
    never("OriginAdded", "/repository_path", &["past"]),
    never("OriginAdded", "/place_path", &["past"]),
    // The names of flume's own profiles alone (profiles.rs, `terminal` and
    // `agent`).
    never("AgentRegistered", "/terminal", &["largest"]),
    never("TerminalUsed", "/terminal", &["largest"]),
    never("TerminalRecordChanged", "/terminal", &["largest"]),
    never("TerminalRecordRemoved", "/terminal", &["largest"]),
    never("AccountRead", "/program", &["largest"]),
    // terminal_records.rs: a key has at most 200 characters.
    never("TerminalRecordChanged", "/key", &["past"]),
    never("TerminalRecordRemoved", "/key", &["past"]),
    // Cut to what an event holds before the state holds them (live.rs,
    // `hold`; runs/starts.rs, `hold_held`).
    never("ConversationProcessesRead", "/unread_words", &["past"]),
    never("ProcessTrackingStarted", "/unscoped_words", &["past"]),
    // settle.rs, `show`: a stage's name, a state and a line of a few words.
    never("CluesShown", "/clues", &["largest"]),
    // runs/starts.rs, `part.name()`: the name of a part of flume's own.
    never("StageStartRefused", "/unfilled_part", &["largest"]),
    // The place's launch holds the same text, of the same form or a narrower.
    never("OriginAdded", "/address", &["past"]),
    never("OriginAdded", "/base", &["past"]),
    never("OriginAdded", "/intent", &["past"]),
    never("OriginAdded", "/kind", &["past"]),
    never("OriginAdded", "/launched_name", &["past"]),
    never("OriginAdded", "/origin", &["past"]),
    never("OriginAdded", "/profile", &["past"]),
    never("OriginAdded", "/recipients", &["past"]),
    never("OriginAdded", "/source", &["past"]),
    never("OriginAdded", "/stem", &["past"]),
    never("NotesRead", "/profile", &["past"]),
    never("NotesLaunchOwed", "/origin", &["past"]),
    never("StageEnded", "/claims_origin_without_review", &["past"]),
    never("StageStarted", "/stream", &["past"]),
    never("WaitStarted", "/blocked_branch/branch", &["past"]),
    never("WaitStarted", "/merge_problem/queue_branch", &["past"]),
    // A request is a number of the merge queue.
    never("SubmissionQueued", "/queue_request_id", &["past"]),
    never("BaseMergeQueued", "/queue_request_id", &["past"]),
    // The name of a scope is flume's own (host/hold.rs).
    never("ProcessTrackingStarted", "/scope", &["past"]),
    // A path in a repository has fewer than 4096 bytes.
    never("WaitStarted", "/blocked_branch/path", &["past"]),
    // An event before it holds the same text.
    never("AccountChanged", "/pool", &["past"]),
    never("BranchKept", "/branch", &["past"]),
    never("BranchKept", "/kind", &["past"]),
    never("BranchKept", "/name", &["past"]),
    never("BranchReleased", "/branch", &["past"]),
    never("NotesLaunchEnded", "/name", &["past"]),
    never("NotesLaunchEnded", "/origin", &["past"]),
    never("QuestionAsked", "/addressee", &["past"]),
    never("QuestionAnswered", "/answered_by", &["past"]),
    never("RoleWakeFailureEnded", "/role", &["past"]),
    never("StageSessionAdded", "/stage_path", &["past"]),
    // agent_acts.rs, `needs_to`: one of the addressees that its start names.
    never("StageEnded", "/addressee", &["past"]),
    never("StageEnded", "/task_group/written_number", &["past"]),
];

/// `word`, an event's, as the state's type spells it.
fn of<T: DeserializeOwned>(word: &str) -> T {
    let word = match word {
        "usage_limit_reached" => "spent",
        "usage_threshold_passed" => "threshold",
        "agent_limit_reached" => "full",
        "time_ran_out" => "time",
        "account_limit_reached" => "account_spent",
        "claims_review" => "round",
        word => word,
    };
    let spelled = [word.to_string(), word.replace('_', "-")];
    let read = |word: String| serde_json::from_value(serde_json::Value::String(word)).ok();
    spelled
        .into_iter()
        .find_map(read)
        .unwrap_or_else(|| panic!("no state says {word}"))
}

/// A UUID of version 7, as the ids of moves are.
const MOVE: &str = "0198c0de-0000-7000-8000-000000000001";
/// A time past every case's.
const LATER: Seconds = 4_000_000_000;

fn some(words: &str) -> Option<String> {
    Some(words.to_string())
}

/// The change that the world launches and whose first agent begins, with an
/// account and a mode, as the state that each case is made from.
pub fn template() -> HeldState {
    let world = World::new();
    let mut given = launch("change", "one", Some("the brief"));
    given.recipients = vec!["ops".into()];
    launched(&world.engine().launch(&given)).expect("the launch");
    let id = World::id("change", "one");
    world.settle(&id);
    let mut held = world.held(&id).expect("the place");
    assert_eq!(held.stages[0].state, StageState::Begun, "the template");
    held.trace = None;
    held.shown = None;
    held.waits.clear();
    let start = start(&mut held);
    start.account = Some(AccountHeld {
        pool: "seats".into(),
        name: "a".into(),
        from: AccountFrom::Strategy,
        pool_from: None,
    });
    start.start_record.mode = some("plan");
    start.first_quiet = None;
    held
}

fn stage(held: &mut HeldState) -> &mut StageHeld {
    &mut held.stages[0]
}

fn start(held: &mut HeldState) -> &mut StartHeld {
    held.stages[0].start.as_mut().expect("a start")
}

/// Has each identity of the place name it and its stage as they are.
fn identified(held: &mut HeldState) {
    let short = held.place.short();
    let stage = held.stages[0].name.clone();
    for hold in &mut held.start_holds {
        hold.identity.place.clone_from(&short);
        hold.identity.stage.clone_from(&stage);
    }
    for (at, held) in held.stages.iter_mut().enumerate() {
        if let Some(start) = &mut held.start {
            start.identity.place.clone_from(&short);
            if at == 0 {
                start.identity.stage.clone_from(&stage);
            }
        }
    }
}

/// Makes the template a place of its own, named `name`.
pub fn named(held: &mut HeldState, name: &str) {
    held.place.name = name.to_string();
    held.place.branch = format!("change/{name}");
    let short = held.place.short();
    let folder = |path: &str| {
        path.rfind('/')
            .map_or(String::new(), |at| path[..=at].to_string())
    };
    held.place.id = PlaceId::new(format!("{}{short}", folder(&held.place.id.0)));
    held.place.location = format!("{}{short}", folder(&held.place.location));
    identified(held);
}

/// The first stage named `name`, wherever the state names it.
fn renamed(held: &mut HeldState, name: String) {
    held.stages[0].name = name;
    identified(held);
}

// The places that cases begin with.

fn begun(_: &mut HeldState) {}

/// The first stage's start counts from an entry of Boom's log.
fn begun_at_an_entry(held: &mut HeldState) {
    let counts = Some(counted(Some(BoomEntry::Read { entry: 5 })));
    start(held).counts.clone_from(&counts);
    stage(held).counts = counts;
}

/// No stage was reached.
pub fn fresh(held: &mut HeldState) {
    for stage in &mut held.stages {
        *stage = StageHeld {
            state: StageState::NotReached,
            starts: 0,
            refused_part: None,
            refused_setting: None,
            end: None,
            start: None,
            since: None,
            room: None,
            wait_recorded: None,
            made_from: None,
            counts: None,
            session: None,
            round: None,
            sent_back: None,
            untaken: None,
            name: stage.name.clone(),
        };
    }
    held.current = None;
    held.start_holds.clear();
    held.terminals.clear();
}

/// The kind has its first stage alone.
fn one_stage(held: &mut HeldState) {
    held.stages.truncate(1);
    held.place.kind.stages.truncate(1);
}

/// The first stage's agent was not opened.
fn unopened(held: &mut HeldState) {
    let start = start(held);
    start.named = false;
    start.opening = None;
    not_begun(start);
    stage(held).state = StageState::Starting;
}

fn charted(held: &mut HeldState) {
    fresh(held);
    held.stages.clear();
    held.place.kind.stages.clear();
    held.chart = Some(ChartHeld {
        state: ObjectHeld {
            regions: BTreeMap::from([("run".into(), "apply".into())]),
            entered_at: BTreeMap::from([("run".into(), now())]),
            ..ObjectHeld::default()
        },
        template: "title = \"t\"".into(),
        answers: vec![],
        stages: BTreeMap::new(),
        words: None,
        over: false,
        decisions: vec![],
        last: vec![],
        again: None,
    });
}

/// A kind whose one region ends in a decision.
const ASKS: &str = r#"[kinds.asks]
title = "Asks"

[kinds.asks.regions.run]
initial = "apply"

[kinds.asks.regions.run.states.apply]
transitions = [{ when = { always = true }, to = "asks" }]

[kinds.asks.regions.run.states.asks]
decision = { kind = "approve", answers = ["yes", "no"] }
transitions = [{ when = { response = "yes" }, to = "done" }, { when = { response = "no" }, to = "done" }]

[kinds.asks.regions.run.states.done]
final = true
"#;

fn asks_a_person(held: &mut HeldState) {
    charted(held);
    held.place.kind.statechart = Some(KindStatechart {
        title: "Asks".into(),
        text: ASKS.into(),
        stages: BTreeMap::new(),
    });
    held.chart.as_mut().expect("a chart").template = flume_core::atoms::TEMPLATES.into();
}

fn with_a_checkout(held: &mut HeldState) {
    held.place.checkouts = vec![CheckoutHeld {
        repository: "/repositories/other".into(),
        address: some("acme/other"),
        folder: "other".into(),
        base: "main".into(),
        binding: Binding::default(),
        revision: commit(1),
        base_from: Some(BaseFrom::Origin),
        moved_at: None,
        unmoved: None,
    }];
}

fn ended(held: &mut HeldState, state: StageState, end: StageEnd) {
    start(held).first_quiet = None;
    let stage = stage(held);
    stage.state = state;
    stage.end = Some(end);
    if matches!(state, StageState::Delivered | StageState::Finished) {
        stage.counts = None;
    }
}

fn short_end() -> StageEnd {
    StageEnd {
        words: some("which one?"),
        needs: Some(StopKind::NeedsAnswer),
        open_until: Some(LATER),
        ..StageEnd::default()
    }
}

fn stops_short(held: &mut HeldState) {
    ended(held, StageState::EndedShort, short_end());
}

fn hibernates(held: &mut HeldState) {
    let start = start(held);
    let account = start.account.as_ref().map(|account| account.name.clone());
    start.hibernated = Some(HibernationHeld {
        since: now(),
        why: HibernatedBy::Caller,
        account,
    });
    start.first_quiet = None;
    stage(held).state = StageState::Hibernating;
}

fn waits_for_room(held: &mut HeldState) {
    let stage = stage(held);
    stage.state = StageState::WaitingForRoom;
    stage.room = Some(RoomWait {
        order: 7,
        words: some("the words"),
        ..RoomWait::default()
    });
    held.current = Some(0);
}

fn waits_on_a_round(held: &mut HeldState) {
    hibernates(held);
    let start = start(held);
    start.hibernated.as_mut().expect("it hibernates").why = HibernatedBy::Round;
    let resumed = start.resumes.last().map(|resume| resume.at);
    let began = resumed.unwrap_or(start.started_at);
    stage(held).round = Some(RoundHeld {
        began,
        since: now(),
        waiting: vec![],
        unread: None,
        taken: None,
        ended: None,
    });
}

fn submits(held: &mut HeldState) {
    let submission = &mut held.submission;
    submission.submits += 1;
    submission.id = some("e1");
}

/// The submission after the first, which it replaced.
fn submits_again(held: &mut HeldState) {
    submits(held);
    held.submission.id = some("e2");
    held.submission.earlier = vec![EarlierSubmission {
        submit: 1,
        id: "e1".into(),
        replaced: true,
        verdict: None,
        sent: None,
    }];
}

fn takes(held: &mut HeldState) {
    held.take.takes += 1;
    held.take.asked = Some(now());
    held.take.id = some("t1");
}

fn drops(held: &mut HeldState) {
    held.phase = Phase::Over {
        over: Over::Dropped,
        kept: None,
    };
}

fn goes(held: &mut HeldState) {
    held.phase = Phase::Gone {
        over: Over::Dropped,
        at: Some(now()),
        stopped: None,
    };
}

fn claims_a_move(held: &mut HeldState) {
    held.done_moves.push(MoveDone {
        id: MOVE.into(),
        taken: false,
        words: None,
    });
}

fn launches_a_fix(held: &mut HeldState) {
    let fix = fix_of(
        held,
        "f".into(),
        FixCause::Failed {
            submission: "e1".into(),
        },
    );
    held.fixes.push(fix);
}

fn cannot_wake(held: &mut HeldState) {
    held.unwoken
        .insert("ops".into(), "it does not answer".into());
}

fn fix_of(held: &HeldState, name: String, cause: FixCause) -> BaseFix {
    let place = &held.place;
    let folder = place.id.0.rfind('/').map_or("", |at| &place.id.0[..=at]);
    BaseFix {
        number: 1,
        place: PlaceId::new(format!("{folder}{}--{name}", place.kind.name)),
        name,
        cause,
        launched: now(),
        onto: Some(commit(3)),
        ended: FixEnded::Live,
    }
}

fn at(launch: fn(&mut HeldState)) -> Base {
    Base { launch, turns: &[] }
}

const BEGUN: Base = Base {
    launch: begun,
    turns: &[],
};
const AT_AN_ENTRY: Base = Base {
    launch: begun_at_an_entry,
    turns: &[],
};
const FRESH: Base = Base {
    launch: fresh,
    turns: &[],
};
const CHART: Base = Base {
    launch: charted,
    turns: &[],
};
const SHORT: Base = Base {
    launch: begun,
    turns: &[stops_short],
};
const HIBERNATES: Base = Base {
    launch: begun,
    turns: &[hibernates],
};
const ROUND: Base = Base {
    launch: begun,
    turns: &[waits_on_a_round],
};
const ROOM: Base = Base {
    launch: fresh,
    turns: &[waits_for_room],
};
const SUBMITTED: Base = Base {
    launch: fresh,
    turns: &[submits],
};
const TAKEN: Base = Base {
    launch: fresh,
    turns: &[takes],
};
const OVER: Base = Base {
    launch: fresh,
    turns: &[drops],
};

/// The cases, as they are added.
struct Table<'a> {
    forms: &'a Forms,
    cases: Vec<Case>,
    event: &'static str,
}

impl Table<'_> {
    fn add(&mut self, field: &'static str, says: Says, base: Base, step: Step) -> &mut Case {
        self.cases.push(Case {
            event: self.event,
            field,
            says,
            what: "",
            base,
            launched: None,
            ends: false,
            most: None,
            step,
        });
        self.cases.last_mut().expect("the case")
    }

    /// A turn that writes the event.
    fn turn(
        &mut self,
        field: &'static str,
        says: Says,
        base: Base,
        set: impl Fn(&mut HeldState) + 'static,
    ) -> &mut Case {
        self.add(field, says, base, Step::Turn(Box::new(set)))
    }

    /// A launch that writes the event.
    fn launch(
        &mut self,
        field: &'static str,
        says: Says,
        base: Base,
        set: impl Fn(&mut HeldState) + 'static,
    ) -> &mut Case {
        self.add(field, says, base, Step::Launch(Box::new(set)))
    }

    fn act(
        &mut self,
        field: &'static str,
        says: Says,
        act: impl Fn(&RealStores, &PlaceId) -> Result<(), String> + 'static,
    ) -> &mut Case {
        self.add(field, says, BEGUN, Step::Act(Box::new(act)))
    }

    /// The two lengths of the field, its largest and one past it, but for
    /// one that [`NEVER`] has.
    fn sizes(&self, field: &str) -> Vec<(Says, usize)> {
        let most = self.forms.most(self.event, field);
        let mut sizes = vec![(Says::Full, most), (Says::Past, most + 1)];
        sizes.retain(|(says, _)| {
            !NEVER
                .iter()
                .any(|never| never.is_of(self.event, field, says))
        });
        sizes
    }

    fn door(&self, field: &str) -> Option<Door> {
        doors::of(self.event, field, self.forms.definition(self.event, field))
    }

    /// The longest text that comes in and one longer, as the field's door
    /// lets each in. One that it refuses is a case that writes nothing.
    fn texts(&mut self, field: &'static str) -> Vec<(Says, String, Option<usize>)> {
        let mut texts = vec![];
        for (says, size) in self.sizes(field) {
            let text = |length: usize| self.forms.text(self.event, field, length);
            match self.door(field) {
                Some(Door::Refuses(most, door)) if says == Says::Past => {
                    let shut = door(&text(most + 1));
                    self.add(field, says, BEGUN, Step::Door(shut));
                }
                Some(Door::Refuses(most, door)) => {
                    let words = text(most.min(size));
                    door(&words).expect("the door takes its longest");
                    texts.push((says, words, Some(most.min(size))));
                }
                Some(Door::Fits(door)) => texts.push((says, door(&text(size)), None)),
                Some(Door::Makes(most, door)) => {
                    let past = usize::from(says == Says::Past);
                    let words = door(&text(most + past));
                    assert_eq!(
                        words.chars().count(),
                        most,
                        "what the door makes fills its room"
                    );
                    assert_eq!(
                        words == text(most + past),
                        past == 0,
                        "only a longer one is shortened"
                    );
                    texts.push((says, words, Some(most)));
                }
                _ => texts.push((says, text(size), None)),
            }
        }
        // A path of this computer has any of these.
        let shaped = self.forms.definition(self.event, field) != "host_path";
        for (what, text) in shapes().into_iter().filter(|_| shaped) {
            let says = Says::Shaped(what);
            if NEVER
                .iter()
                .any(|never| never.is_of(self.event, field, &says))
            {
                continue;
            }
            let text = match self.door(field) {
                Some(Door::Refuses(_, door)) => match door(&text) {
                    Ok(()) => text,
                    shut => {
                        self.add(field, says, BEGUN, Step::Door(shut));
                        continue;
                    }
                },
                Some(Door::Fits(door) | Door::Makes(_, door)) => door(&text),
                _ => text,
            };
            texts.push((says, text, None));
        }
        texts
    }

    /// As [`Table::texts`], how long a list is.
    fn counts(&mut self, field: &'static str) -> Vec<(Says, usize)> {
        let mut counts = vec![];
        for (says, size) in self.sizes(field) {
            match self.door(field) {
                Some(Door::Counts(door)) => match door(size) {
                    Ok(count) => counts.push((says, count)),
                    Err(why) => {
                        self.add(field, says, BEGUN, Step::Door(Err(why)));
                    }
                },
                _ => counts.push((says, size)),
            }
        }
        counts
    }

    /// Two turns: one says the longest text, one a longer.
    fn text(
        &mut self,
        field: &'static str,
        base: Base,
        set: impl Fn(&mut HeldState, String) + Clone + 'static,
    ) {
        for (says, words, most) in self.texts(field) {
            let set = set.clone();
            self.turn(field, says, base, move |held| set(held, words.clone()))
                .most = most;
        }
    }

    /// [`Table::text`] of launches.
    fn launch_text(
        &mut self,
        field: &'static str,
        base: Base,
        set: impl Fn(&mut HeldState, String) + Clone + 'static,
    ) {
        for (says, words, most) in self.texts(field) {
            let set = set.clone();
            self.launch(field, says, base, move |held| set(held, words.clone()))
                .most = most;
        }
    }

    /// [`Table::text`] of a text that the launch has, and that `set` has the
    /// turn after it say.
    fn text_of_launch(
        &mut self,
        field: &'static str,
        base: Base,
        launched: impl Fn(&mut HeldState, String) + Clone + 'static,
        set: impl Fn(&mut HeldState) + Clone + 'static,
    ) {
        for (says, words, most) in self.texts(field) {
            let launched = launched.clone();
            let case = self.turn(field, says, base, set.clone());
            case.launched = Some(Box::new(move |held| launched(held, words.clone())));
            case.most = most;
        }
    }

    fn act_text(
        &mut self,
        field: &'static str,
        act: impl Fn(&RealStores, &PlaceId, String) -> Result<(), String> + Clone + 'static,
    ) {
        for (says, words, most) in self.texts(field) {
            let act = act.clone();
            self.act(field, says, move |real, place| {
                act(real, place, words.clone())
            })
            .most = most;
        }
    }

    fn list(
        &mut self,
        field: &'static str,
        base: Base,
        set: impl Fn(&mut HeldState, usize) + Clone + 'static,
    ) {
        for (says, size) in self.counts(field) {
            let set = set.clone();
            self.turn(field, says, base, move |held| set(held, size));
        }
    }

    fn launch_list(
        &mut self,
        field: &'static str,
        base: Base,
        set: impl Fn(&mut HeldState, usize) + Clone + 'static,
    ) {
        for (says, size) in self.counts(field) {
            let set = set.clone();
            self.launch(field, says, base, move |held| set(held, size));
        }
    }

    fn words(
        &mut self,
        field: &'static str,
        base: Base,
        words: &[&'static str],
        set: impl Fn(&mut HeldState, &str) + Clone + 'static,
    ) {
        for word in words {
            let (word, set) = (*word, set.clone());
            self.turn(field, Says::Word(word.into()), base, move |held| {
                set(held, word)
            });
        }
    }

    fn launch_words(
        &mut self,
        field: &'static str,
        base: Base,
        words: &[&'static str],
        set: impl Fn(&mut HeldState, &str) + Clone + 'static,
    ) {
        for word in words {
            let (word, set) = (*word, set.clone());
            self.launch(field, Says::Word(word.into()), base, move |held| {
                set(held, word)
            });
        }
    }
}

const CAUSES: &[&str] = &[
    "forecast",
    "submission_failed",
    "submission_conflicted",
    "base_merge_conflicted",
    "base_merge_failed",
];

fn cause(word: &str, submission: String) -> FixCause {
    match word {
        "forecast" => FixCause::Forecast {
            head: commit(4),
            onto: commit(5),
        },
        "submission_failed" => FixCause::Failed { submission },
        "submission_conflicted" => FixCause::Conflicted { submission },
        "base_merge_conflicted" => FixCause::TakeConflicted { submission },
        _ => FixCause::TakeFailed { submission },
    }
}

const BASES: &[&str] = &["merge_queue", "origin", "no_origin", "origin_lacks"];
const RESUMES: &[&str] = &["caller", "message", "answer", "delivery", "claims_review"];
const CARRIES: &[&str] = &["usage_limit_reached", "lost", "hibernated"];

fn entries(count: usize) -> Vec<Contester> {
    let entry = |n| Contester {
        id: format!("e{n}"),
        from: format!("change/e{n}"),
    };
    (0..count).map(entry).collect()
}

fn entry(id: String, from: String) -> Vec<Contester> {
    vec![Contester { id, from }]
}

fn contested(with: Vec<Contester>) -> ContestedHeld {
    ContestedHeld {
        cause: FixCause::Conflicted {
            submission: "e1".into(),
        },
        queue: "main".into(),
        with,
        onto: Some(commit(2)),
        files: vec!["src/lib.rs".into()],
        words: "they conflict".into(),
        since: now(),
    }
}

fn verdict(word: &str, words: String) -> Verdict {
    match word {
        "landed" => Verdict::Landed {
            commit: commit(6),
            place_removed: false,
            branch_removed: false,
        },
        "failed" => Verdict::Failed { words },
        "conflict" => Verdict::Conflict {
            files: vec!["src/lib.rs".into()],
            words,
        },
        "withdrawn" => Verdict::Withdrawn,
        _ => Verdict::Refused { reason: words },
    }
}

const VERDICTS: &[&str] = &["landed", "failed", "conflict", "withdrawn", "refused"];

fn unsettled() -> Unsettled {
    Unsettled {
        missing: vec!["ONE".into()],
        different: vec!["TWO".into()],
        program: true,
        session: true,
        mode: Some(ModeBegan {
            asked: "plan".into(),
            began: some("ask"),
        }),
        process: false,
    }
}

fn counted(boom: Option<BoomEntry>) -> Counted {
    Counted {
        start: 1,
        at: 900,
        head: commit(1),
        made_from: 2,
        boom,
    }
}

fn unread_boom(reason: String) -> Option<BoomEntry> {
    Some(BoomEntry::Unread { reason })
}

fn names(count: usize) -> Vec<String> {
    (0..count).map(|n| format!("name-{n}")).collect()
}

pub fn every(forms: &Forms) -> Vec<Case> {
    let mut table = Table {
        forms,
        cases: vec![],
        event: "",
    };
    launches(&mut table);
    place(&mut table);
    chart(&mut table);
    waits(&mut table);
    starts(&mut table);
    ends(&mut table);
    sessions(&mut table);
    asks(&mut table);
    merges(&mut table);
    amendments(&mut table);
    of_the_computer(&mut table);
    documents(&mut table);
    table.cases
}

fn launches(t: &mut Table) {
    t.event = "PlaceLaunched";
    use Says::{Empty, Given};
    t.launch("/launch_id", Empty, FRESH, |h| h.place.launch_id = None);
    t.launch("/launch_id", Given, FRESH, |h| {
        h.place.launch_id = some("lch-1")
    });
    t.launch("/elaboration", Empty, FRESH, |h| h.place.elaboration = None);
    t.launch("/elaboration", Given, FRESH, |h| {
        h.place.elaboration = some("5e0c3b1f9a2d47c8b6e1d0a4f7c92b35")
    });
    t.launch("/intent", Empty, FRESH, |_| {});
    let intended = |h: &mut HeldState| {
        h.place.intent = IntentKey::Launch {
            name: "n".into(),
            digest: "d".into(),
        }
    };
    t.launch("/intent", Given, FRESH, intended);
    t.launch("/intent/digest", Empty, FRESH, intended);
    t.launch("/intent/digest", Given, FRESH, |h| {
        h.place.intent = IntentKey::Launch {
            name: "n".into(),
            digest: "d".into(),
        };
        h.place.intent_brief = Some(GivenText {
            from: TextFrom::Launch,
            text: "the words".into(),
            version: None,
        });
    });
    t.launch_text("/intent/name", FRESH, |h, s| {
        h.place.intent = IntentKey::Launch {
            name: s,
            digest: "d".into(),
        };
    });
    t.launch_text("/place_name", FRESH, |h, s| {
        h.place.name = s;
        identified(h);
    });
    t.launch_text("/kind", FRESH, |h, s| {
        h.place.kind.name = s;
        identified(h);
    });
    t.launch("/repository", Empty, FRESH, |h| h.place.address = None);
    t.launch_text("/repository", FRESH, |h, s| h.place.address = Some(s));
    t.launch_text("/branch", FRESH, |h, s| h.place.branch = s);
    t.launch_text("/base_branch", FRESH, |h, s| h.place.base = s);
    t.launch_words("/base_source", FRESH, BASES, |h, w| {
        h.place.base_from = Some(of(w))
    });
    t.launch_words(
        "/declared_by",
        FRESH,
        &["launch", "repository", "flume", "host"],
        |h, w| {
            h.place.declared = of(w);
        },
    );
    let from = |identity: String, source: String| {
        Some(KindFrom {
            identity: KindIdentity {
                source: "acme".into(),
                name: "change".into(),
                version: 1,
                spelled: identity,
            },
            source,
            source_file: None,
            kind_dir: None,
            declaration_file: None,
            revision: None,
            hash: None,
            lock_file: None,
        })
    };
    t.launch_text("/kind_source/identity", FRESH, move |h, s| {
        h.place.kind_from = from(s, "acme".into())
    });
    t.launch_text("/kind_source/source", FRESH, move |h, s| {
        h.place.kind_from = from("acme/change@1".into(), s)
    });
    let known = move |h: &mut HeldState, revision: Option<Revision>, hash: Option<String>| {
        h.place.kind_from = from("acme/change@1".into(), "acme".into());
        let kind = h.place.kind_from.as_mut().expect("where it is from");
        (kind.revision, kind.hash) = (revision, hash);
    };
    t.launch("/kind_source/revision", Empty, FRESH, move |h| {
        known(h, None, None)
    });
    t.launch("/kind_source/revision", Given, FRESH, move |h| {
        known(h, Some(commit(1)), None)
    });
    t.launch("/kind_source/hash", Empty, FRESH, move |h| {
        known(h, None, None)
    });
    t.launch("/kind_source/hash", Given, FRESH, move |h| {
        known(h, None, some("sha256-aa"))
    });
    t.launch("/template_file", Empty, FRESH, |_| {});
    t.launch("/template_file", Given, CHART, |_| {});
    t.launch("/params_file", Empty, FRESH, |h| h.place.params = None);
    t.launch("/params_file", Given, FRESH, |h| {
        h.place.params = some("{}")
    });
    t.launch("/stages", Empty, CHART, |_| {});
    t.launch_list("/stages", FRESH, |h, count| {
        let one = h.stages[0].clone();
        let named = |n| StageHeld {
            name: format!("stage-{n}"),
            ..one.clone()
        };
        h.stages = (0..count).map(named).collect();
    });
    t.launch_text("/stages/*", FRESH, renamed);
    t.launch_words("/promotion_policy", FRESH, &["auto"], |_, _| {});
    bindings(t, |h| &mut h.place.binding, FRESH);
    t.launch("/brief", Empty, FRESH, |h| h.place.brief = None);
    t.launch_text("/brief", FRESH, |h, s| h.place.brief = Some(s));
    t.launch("/caller_reference", Empty, FRESH, |h| h.place.mark = None);
    t.launch_text("/caller_reference", FRESH, |h, s| h.place.mark = Some(s));
    t.launch("/recipients", Empty, FRESH, |h| h.place.recipients.clear());
    t.launch_list("/recipients", FRESH, |h, count| {
        h.place.recipients = names(count)
    });
    t.launch_text("/recipients/*", FRESH, |h, s| h.place.recipients = vec![s]);
    let sources = [
        "launch",
        "environment",
        "session",
        "answerer",
        "standing",
        "base_place",
        "role_run",
        "place_agent",
    ];
    t.launch_words("/recipients_source/source_kind", FRESH, &sources, |h, w| {
        let source = || "the host's".to_string();
        h.place.recipients_from = Some(match w {
            "launch" => RecipientsFrom::Launch,
            "environment" => RecipientsFrom::Environment,
            "session" => RecipientsFrom::Session,
            "answerer" => RecipientsFrom::Answerer { source: source() },
            "standing" => RecipientsFrom::Standing {
                agent: "ops".into(),
                source: source(),
            },
            "base_place" => RecipientsFrom::BasePlace,
            "role_run" => RecipientsFrom::RoleRun,
            _ => RecipientsFrom::PlaceAgent,
        });
    });
    let standing = |agent: String, source: String| Some(RecipientsFrom::Standing { agent, source });
    let launch = |h: &mut HeldState| h.place.recipients_from = Some(RecipientsFrom::Launch);
    t.launch("/recipients_source/standing_agent", Empty, FRESH, launch);
    t.launch_text("/recipients_source/standing_agent", FRESH, move |h, s| {
        h.place.recipients_from = standing(s, "acme".into())
    });
    t.launch("/recipients_source/address_source", Empty, FRESH, launch);
    t.launch_text("/recipients_source/address_source", FRESH, move |h, s| {
        h.place.recipients_from = standing("ops".into(), s)
    });
    t.launch("/role", Empty, FRESH, |h| h.role = None);
    t.launch_text("/role", FRESH, |h, s| h.role = Some(s));
    t.launch_text("/stream", FRESH, |h, s| h.place.stream.name = s);
    let streams = [
        "launch",
        "intent",
        "host_repository_kind",
        "host_repository",
        "host_kind",
        "drive",
        "default",
        "move",
    ];
    t.launch_words("/stream_source", FRESH, &streams, |h, w| {
        h.place.stream.from = of(w)
    });
    let selects = |h: &mut HeldState, repository: Option<String>, kind: Option<String>| {
        h.place.stream.selector = Some(SelectorMatch { repository, kind });
    };
    t.launch("/stream_selector", Empty, FRESH, |h| {
        h.place.stream.selector = None
    });
    t.launch("/stream_selector", Given, FRESH, move |h| {
        selects(h, None, None)
    });
    t.launch("/stream_selector/repository", Empty, FRESH, move |h| {
        selects(h, None, some("change"))
    });
    t.launch_text("/stream_selector/repository", FRESH, move |h, s| {
        h.place.address = None;
        selects(h, Some(s), None);
    });
    t.launch("/stream_selector/kind", Empty, FRESH, move |h| {
        selects(h, some("/repositories/acme"), None)
    });
    t.launch_text("/stream_selector/kind", FRESH, move |h, s| {
        selects(h, None, Some(s))
    });
    t.launch("/stream_control_id", Empty, FRESH, |h| {
        h.place.stream.control = None
    });
    t.launch("/stream_control_id", Given, FRESH, |h| {
        h.place.stream.control = some("ctl-1")
    });
    let priorities = ["launch", "offer", "origin", "role", "caller", "control"];
    t.launch_words("/priority_source", FRESH, &priorities, |h, w| {
        h.priority_from.from = of(w)
    });
    t.launch("/priority_control_id", Empty, FRESH, |h| {
        h.priority_from.control = None
    });
    t.launch("/priority_control_id", Given, FRESH, |h| {
        h.priority_from.control = some("ctl-1")
    });
    let large = |priority: i64| flume_seams::doors::priority("the priority", priority);
    t.add("", Says::Past, FRESH, Step::Door(large(i64::MAX).map(drop)))
        .what = " with a priority past the largest";
    let most = large((1 << 53) - 1).expect("the largest priority");
    t.launch("", Says::Written, FRESH, move |h| h.priority = most)
        .what = " with the largest priority";
    t.launch("/fix_kind", Empty, FRESH, |h| h.place.fixes_as = None);
    t.launch_text("/fix_kind", FRESH, move |h, s| {
        let from = from(s, "acme".into()).expect("where it is from");
        h.place.fixes_as = Some(FixKind {
            identity: from.identity.clone(),
            from,
        });
    });
    let fixes = |h: &mut HeldState, cause: FixCause| {
        h.place.fix_of = Some(FixOf {
            place: PlaceId::new("/repositories/places/base--b"),
            number: 1,
            cause,
        });
    };
    t.launch("/fix_reference", Empty, FRESH, |h| h.place.fix_of = None);
    t.launch("/fix_reference", Given, FRESH, move |h| {
        fixes(h, cause("base_merge_failed", "e1".into()))
    });
    t.launch_words("/fix_reference/cause/kind", FRESH, CAUSES, move |h, w| {
        fixes(h, cause(w, "e1".into()))
    });
    for field in [
        "/fix_reference/cause/branch_head",
        "/fix_reference/cause/base_revision",
    ] {
        t.launch(field, Empty, FRESH, move |h| {
            fixes(h, cause("base_merge_failed", "e1".into()))
        });
        t.launch(field, Given, FRESH, move |h| {
            fixes(h, cause("forecast", String::new()))
        });
    }
    t.launch(
        "/fix_reference/cause/merge_queue_number",
        Empty,
        FRESH,
        move |h| fixes(h, cause("base_merge_failed", String::new())),
    );
    t.launch_text(
        "/fix_reference/cause/merge_queue_number",
        FRESH,
        move |h, s| fixes(h, cause("base_merge_failed", s)),
    );
    let noted = |h: &mut HeldState, origin: String, stem: String| {
        h.place.notes_of = Some(NotesOf {
            place: PlaceId::new("/repositories/places/change--o"),
            origin,
            entry: 7,
            notes: 2,
            stem,
        });
    };
    t.launch("/notes_reference", Empty, FRESH, |h| {
        h.place.notes_of = None
    });
    t.launch("/notes_reference", Given, FRESH, move |h| {
        noted(h, "o".into(), "s".into())
    });
    t.launch_text("/notes_reference/claims_origin", FRESH, move |h, s| {
        noted(h, s, "s".into())
    });
    t.launch_text("/notes_reference/place_name_stem", FRESH, move |h, s| {
        noted(h, "o".into(), s)
    });
    t.launch("/claims_origin", Empty, FRESH, |h| {
        h.place.claims_origin = None
    });
    t.launch_text("/claims_origin", FRESH, |h, s| {
        h.place.claims_origin = Some(s)
    });

    t.event = "CheckoutAdded";
    let one = at(|h| {
        fresh(h);
        with_a_checkout(h);
    });
    t.launch("/repository", Empty, one, |h| {
        h.place.checkouts[0].address = None
    });
    t.launch_text("/repository", one, |h, s| {
        h.place.checkouts[0].address = Some(s)
    });
    t.launch_text("/base_branch", one, |h, s| h.place.checkouts[0].base = s);
    bindings(t, |h| &mut h.place.checkouts[0].binding, one);
    t.launch_words("/source", one, BASES, |h, w| {
        h.place.checkouts[0].base_from = Some(of(w))
    });
}

/// The four profiles of a binding, each empty and each at its largest.
fn bindings(t: &mut Table, of: fn(&mut HeldState) -> &mut Binding, base: Base) {
    type Part = fn(&mut Binding) -> &mut Option<String>;
    let parts: [(&'static str, Part); 4] = [
        ("/binding/place", |of| &mut of.place),
        ("/binding/change", |of| &mut of.change),
        ("/binding/merge_queue", |of| &mut of.merge_queue),
        ("/binding/claims", |of| &mut of.claims),
    ];
    for (field, part) in parts {
        t.launch(field, Says::Empty, base, move |h| *part(of(h)) = None);
        t.launch_text(field, base, move |h, s| *part(of(h)) = Some(s));
    }
}

fn place(t: &mut Table) {
    use Says::{Empty, Given, Written};
    t.event = "ExternalCallStarted";
    let kind = |word: &str| Says::Word(word.into());
    t.launch("/call_type", kind("create_worktree"), FRESH, |_| {});
    t.turn("/call_type", kind("run_setup"), FRESH, |h| {
        h.asks.push(CallerAsk::Begins(PlaceAct::Setup))
    });
    let unopened = at(unopened);
    let opens = |h: &mut HeldState| start(h).opening = some("a command");
    t.turn("/call_type", kind("open_agent"), unopened, opens);
    t.turn("/call_type", kind("close_agent"), BEGUN, |h| {
        // Its close is asked first, and the stage hibernates once it ended.
        let was = stage(h).state;
        hibernates(h);
        stage(h).state = was;
    });
    t.turn("/call_type", kind("send_message"), BEGUN, |h| {
        start(h).handing = Some(LATER)
    });
    let submitting = |h: &mut HeldState| h.submission.submitting = true;
    t.turn("/call_type", kind("submit"), FRESH, submitting);
    t.turn("/call_type", kind("merge_base_branch"), FRESH, |h| {
        h.take.asking = true
    });
    t.turn("/call_type", kind("remove_worktree"), OVER, |h| {
        h.asks.push(CallerAsk::Begins(PlaceAct::Remove))
    });
    t.turn("/call_type", kind("withdraw"), FRESH, |h| {
        h.asks.push(CallerAsk::Begins(PlaceAct::Withdraw))
    });
    t.turn("/stage", Empty, FRESH, submitting);
    t.text_of_launch("/stage", unopened, renamed, opens);
    t.turn("/run_id", Empty, FRESH, submitting);
    t.turn("/run_id", Given, unopened, opens);
    t.turn("/input_file", Empty, unopened, opens);
    t.turn("/input_file", Given, FRESH, submitting);

    t.event = "ExternalCallFinished";
    t.launch("/outcome", kind("done"), FRESH, |_| {});
    t.launch("/external_message", Empty, FRESH, |_| {});
    t.text("/external_message", OVER, |h, reason| {
        h.phase = Phase::Over {
            over: Over::Dropped,
            kept: Some(Kept::Unreadable { reason }),
        };
        h.asks.push(CallerAsk::Ended(PlaceAct::Remove));
    });
    t.launch("/result_file", Empty, FRESH, |_| {});
    t.turn("/result_file", Given, OVER, |h| {
        h.phase = Phase::Over {
            over: Over::Dropped,
            kept: Some(Kept::AgentLive {
                identity: "acme/c/code/1".into(),
            }),
        };
        h.asks.push(CallerAsk::Ended(PlaceAct::Remove));
    });
    let step = "a path /repositories/acme/setup.sh in it";
    for (what, kept) in [
        (
            " of a teardown",
            Kept::Teardown {
                step: "./teardown".into(),
                words: step.into(),
            },
        ),
        (
            " of a place that is not read",
            Kept::Unreadable {
                reason: step.into(),
            },
        ),
        (
            " of a live agent",
            Kept::AgentLive {
                identity: "acme/c/code/1".into(),
            },
        ),
        (
            " of work not committed",
            Kept::Holds {
                holds: Holds {
                    uncommitted: vec!["a.rs".into()],
                    untracked: vec![],
                    lock: None,
                },
            },
        ),
        (
            " of a session that runs",
            Kept::SessionRuns {
                processes: vec![LiveProcess {
                    pid: 9,
                    started: 900,
                }],
                unread: some("ps"),
            },
        ),
    ] {
        let case = t.turn("/outcome", kind("failed"), OVER, move |h| {
            h.phase = Phase::Over {
                over: Over::Dropped,
                kept: Some(kept.clone()),
            };
            h.asks.push(CallerAsk::Ended(PlaceAct::Remove));
        });
        case.what = what;
    }

    t.event = "PlaceProblemFound";
    t.text("/error_text", BEGUN, |h, s| h.failures.push(s));

    t.event = "SetupStepFinished";
    let readied = |h: &mut HeldState, step: String, words: String| {
        h.readiness = Readiness {
            steps: vec![ReadyStep {
                step,
                passed: true,
                words,
            }],
        };
        h.asks.push(CallerAsk::Ended(PlaceAct::Setup));
    };
    t.text("/step", FRESH, move |h, s| readied(h, s, String::new()));
    t.turn("/step", Says::Given, FRESH, move |h| {
        readied(h, told("sh /repositories/acme/setup.sh"), String::new())
    })
    .what = " with a path in it";
    t.turn("/output_file", Empty, FRESH, move |h| {
        readied(h, "install".into(), String::new())
    });
    t.turn("/output_file", Given, FRESH, move |h| {
        readied(h, "install".into(), "it installed".into())
    });

    t.event = "PlaceEnded";
    let over = |over: Over, words: Option<String>, head: Option<Revision>| {
        move |h: &mut HeldState| {
            h.phase = Phase::Over {
                over: over.clone(),
                kept: None,
            };
            if words.is_some() {
                h.ends.push(end(EndOf::Over {
                    over: over.clone(),
                    words: words.clone(),
                    head: head.clone(),
                }));
            }
        }
    };
    let landed = || Over::Landed { commit: commit(6) };
    t.turn("/launch_id", Empty, FRESH, over(Over::Dropped, None, None));
    let launch_id = t.turn("/launch_id", Given, FRESH, over(Over::Dropped, None, None));
    launch_id.launched = Some(Box::new(|h| h.place.launch_id = some("lch-1")));
    t.turn(
        "/outcome",
        kind("landed"),
        FRESH,
        over(landed(), None, None),
    );
    t.turn(
        "/outcome",
        kind("dropped"),
        FRESH,
        over(Over::Dropped, None, None),
    );
    t.turn(
        "/outcome",
        kind("done"),
        FRESH,
        over(Over::Done, None, None),
    );
    let refused = t.act("/outcome", kind("refused"), |real, place| {
        real.engine().let_go_as_refused(place, "it was not made")
    });
    (refused.base, refused.ends) = (FRESH, true);
    refused.launched = Some(Box::new(|h| {
        h.phase = Phase::Making {
            by: "flume launch".into(),
        }
    }));
    // A host's won take that it refused before its place was launched has its
    // end alone (offers.rs, `refused_take`).
    t.act("/outcome", kind("refused"), |real, _| {
        let place = "0f".repeat(16);
        real.engine()
            .refused_offer("acme/atlas", &place, "lch-1", "its kind does not read")?;
        reads(place);
        Ok(())
    })
    .what = " of an offer that never became a place";
    // A caller's forced drop of a place whose events do not read here
    // (unread.rs).
    let unread = t.act("/outcome", kind("dropped"), |real, place| {
        real.world.store.files.remove(place);
        let answer = real.restarted().drop_place(place, true);
        answer.refusal().map_or(Ok(()), |why| Err(why.to_string()))
    });
    unread.ends = true;
    unread.what = " by force, of a place that does not read";
    t.turn(
        "/landed_revision",
        Empty,
        FRESH,
        over(Over::Dropped, None, None),
    );
    t.turn("/landed_revision", Given, FRESH, over(landed(), None, None));
    let keeps = t.turn("/branch_head", Given, FRESH, |h| {
        h.phase = Phase::Over {
            over: Over::Landed { commit: commit(6) },
            kept: None,
        };
        h.asks.push(CallerAsk::BranchKept(commit(1)));
    });
    keeps.what = " of a place that landed with its branch kept";
    t.turn(
        "/branch_head",
        Empty,
        FRESH,
        over(Over::Dropped, some("no more"), None),
    );
    t.turn(
        "/branch_head",
        Given,
        FRESH,
        over(Over::Dropped, some("no more"), Some(commit(1))),
    );
    t.turn("/reason", Empty, FRESH, over(Over::Dropped, None, None));
    t.text("/reason", FRESH, move |h, s| {
        over(Over::Dropped, Some(s), None)(h)
    });
    // A role's run, whose kind lands nothing (runs/ends.rs, `run_ended`).
    let run = t.turn(
        "/branch_head",
        Given,
        FRESH,
        over(Over::Done, some("its run is over"), Some(commit(1))),
    );
    run.launched = Some(Box::new(|h| h.place.kind.lands = false));
    run.what = " of a run that is over with its branch kept";
    let nothing = |head: Option<Revision>| {
        move |h: &mut HeldState| {
            h.phase = Phase::Over {
                over: Over::Done,
                kept: None,
            };
            h.ends.push(end(EndOf::Nothing {
                words: "nothing to land".into(),
                head: head.clone(),
            }));
        }
    };
    t.turn("/branch_head", Given, FRESH, nothing(Some(commit(1))))
        .what = " with nothing to land";

    t.event = "WorktreeCreated";
    t.launch("", Written, FRESH, |_| {});
    t.event = "WorktreeRemoved";
    t.turn("", Written, OVER, goes);
    t.event = "PlaceCleanedUp";
    const GONE: Base = Base {
        launch: fresh,
        turns: &[drops, goes],
    };
    t.turn("", Written, GONE, |h| {
        h.phase = Phase::Tidied {
            over: Over::Dropped,
            at: now() - 10,
            pending_for: vec![],
        }
    });
    const ENDED: Base = Base {
        launch: begun,
        turns: &[stops_short, drops, goes],
    };
    t.turn("", Written, ENDED, |h| {
        h.phase = Phase::Tidied {
            over: Over::Dropped,
            at: now() - 10,
            pending_for: vec!["ops".into()],
        };
        h.start_holds.clear();
    })
    .what = " after an agent";

    t.event = "PlacePriorityChanged";
    let priority = move |h: &mut HeldState, priority: i64, control: Option<String>| {
        h.priority = priority;
        let from = if control.is_some() {
            PriorityFrom::Control
        } else {
            PriorityFrom::Caller
        };
        h.priority_from = PriorityHeld {
            from,
            control: control.clone(),
        };
    };
    t.turn("/priority_source", kind("caller"), FRESH, move |h| {
        priority(h, 3, None)
    });
    t.turn("/priority_source", kind("control"), FRESH, move |h| {
        priority(h, 3, some("ctl-1"))
    });
    t.turn("/control_id", Empty, FRESH, move |h| priority(h, 3, None));
    t.turn("/control_id", Given, FRESH, move |h| {
        priority(h, 3, some("ctl-1"))
    });
    let small = |priority: i64| flume_seams::doors::priority("the priority", priority);
    t.add("", Says::Past, FRESH, Step::Door(small(i64::MIN).map(drop)))
        .what = " with a priority past the smallest";
    let least = small(1 - (1 << 53)).expect("the smallest priority");
    t.turn("", Written, FRESH, move |h| priority(h, least, None))
        .what = " with the smallest priority";

    t.event = "PlaceStreamChanged";
    let moved = move |h: &mut HeldState, stream: String| {
        h.place.stream = StreamHeld {
            name: stream,
            from: StreamFrom::Move,
            selector: None,
            control: some("ctl-1"),
        };
    };
    t.text("/stream", FRESH, moved);
    t.turn("/stream_source", kind("move"), FRESH, move |h| {
        moved(h, "personal".into())
    });
    t.turn("/stream_selector", Empty, FRESH, move |h| {
        moved(h, "personal".into())
    });
    t.turn("/control_id", Given, FRESH, move |h| {
        moved(h, "personal".into())
    });

    t.event = "BaseRevisionChanged";
    t.words("/source", FRESH, BASES, |h, w| {
        h.place.base_revision = commit(9);
        h.place.base_from = Some(of(w));
    });
    t.event = "CheckoutMoved";
    let one = at(|h| {
        fresh(h);
        with_a_checkout(h);
    });
    t.words("/source", one, BASES, |h, w| {
        let checkout = &mut h.place.checkouts[0];
        checkout.revision = commit(9);
        checkout.base_from = Some(of(w));
        checkout.moved_at = Some(now());
    });
    t.event = "CheckoutMoveFailed";
    let failed = |h: &mut HeldState, tip: Option<Revision>, reason: String| {
        h.place.checkouts[0].unmoved = Some(Unmoved {
            at: now(),
            tip,
            reason,
        });
    };
    t.turn("/target_revision", Empty, one, move |h| {
        failed(h, None, "no".into())
    });
    t.turn("/target_revision", Given, one, move |h| {
        failed(h, Some(commit(9)), "no".into())
    });
    t.text("/reason", one, move |h, s| failed(h, None, s));

    t.event = "RoleWakeFailed";
    t.text("/role", FRESH, |h, s| {
        drop(h.unwoken.insert(s, "no".into()))
    });
    t.text("/reason", FRESH, |h, s| {
        drop(h.unwoken.insert("ops".into(), s))
    });
    t.event = "RoleWakeFailureEnded";
    const UNWOKEN: Base = Base {
        launch: fresh,
        turns: &[cannot_wake],
    };
    t.turn("", Written, UNWOKEN, |h| h.unwoken.clear());
    for (says, size) in t.sizes("/role") {
        let role = t.forms.text("RoleWakeFailureEnded", "/role", size);
        let case = t.launch("/role", says, FRESH, move |h| {
            drop(h.unwoken.insert(role.clone(), "no".into()))
        });
        let Step::Launch(launched) =
            std::mem::replace(&mut case.step, Step::Turn(Box::new(|h| h.unwoken.clear())))
        else {
            unreachable!("the case launches");
        };
        case.launched = Some(launched);
    }
}

fn end(of: EndOf) -> EndHeld {
    EndHeld {
        of,
        read_at: now(),
        delivery_recorded: false,
        answer: None,
        claim: None,
    }
}

fn chart(t: &mut Table) {
    use Says::{Empty, Written};
    fn of_chart(h: &mut HeldState) -> &mut ChartHeld {
        h.chart.as_mut().expect("a chart")
    }
    t.event = "TransitionApplied";
    t.text("/transition", CHART, |h, s| {
        // An answer's id is its region's name with `#1`.
        let region = s[..s.len() - 2].to_string();
        let id = format!("{region}#1");
        let chart = of_chart(h);
        chart.answers.push(AnswerGiven {
            id: id.clone(),
            region,
            answer: "yes".into(),
            by: "ops".into(),
            at: now(),
        });
        chart.state.applied.push(id);
        chart.state.counters.insert("n".into(), 1);
    });
    fn region(h: &mut HeldState, region: String, state: String) {
        let object = &mut of_chart(h).state;
        object.entered_at.insert(region.clone(), now());
        object.regions.insert(region, state);
    }
    t.turn("/regions", Empty, CHART, |h| {
        let object = &mut of_chart(h).state;
        object.regions.clear();
        object.entered_at.clear();
    });
    t.list("/regions", CHART, |h, count| {
        for n in 1..count {
            region(h, format!("r{n}"), "s".into());
        }
    });
    t.text("/regions/*/region", CHART, |h, s| region(h, s, "s".into()));
    t.text("/regions/*/state", CHART, |h, s| region(h, "r".into(), s));
    t.turn("/counters", Empty, CHART, |h| {
        region(h, "r".into(), "s".into())
    });
    t.list("/counters", CHART, |h, count| {
        of_chart(h).state.counters = names(count).into_iter().map(|of| (of, 1)).collect()
    });
    t.text("/counters/*/name", CHART, |h, s| {
        of_chart(h).state.counters.extend([(s, 1)])
    });
    t.turn("/returnable_states", Empty, CHART, |h| {
        region(h, "r".into(), "s".into())
    });
    let aside = |h: &mut HeldState, region: &str, inner: String, state: String| {
        let aside = &mut of_chart(h).state.set_aside;
        aside.entry(region.into()).or_default().insert(inner, state);
    };
    t.list("/returnable_states", CHART, move |h, count| {
        for name in names(count) {
            aside(h, "r", name, "s".into());
        }
    });
    t.text("/returnable_states/*/region", CHART, move |h, s| {
        aside(h, &s, "i".into(), "s".into())
    });
    t.text("/returnable_states/*/inner", CHART, move |h, s| {
        aside(h, "r", s, "s".into())
    });
    t.text("/returnable_states/*/state", CHART, move |h, s| {
        aside(h, "r", "i".into(), s)
    });

    t.event = "DecisionAnswered";
    let answered = |h: &mut HeldState, region: String, answer: String, by: String| {
        of_chart(h).answers.push(AnswerGiven {
            id: format!("{region}#1"),
            region,
            answer,
            by,
            at: now(),
        });
    };
    t.text("/answer_id", CHART, move |h, s| {
        answered(h, s[..s.len() - 2].into(), "yes".into(), "ops".into())
    });
    t.text("/region", CHART, move |h, s| {
        answered(h, s, "yes".into(), "ops".into())
    });
    t.text("/answer", CHART, move |h, s| {
        answered(h, "r".into(), s, "ops".into())
    });
    t.turn("/answered_by", Empty, CHART, move |h| {
        answered(h, "r".into(), "yes".into(), UNNAMED.into())
    });
    t.text("/answered_by", CHART, move |h, s| {
        answered(h, "r".into(), "yes".into(), s)
    });

    let enters = |h: &mut HeldState, path: String| {
        let session = ChartSession {
            stage: path.clone(),
            entry: 1,
            n: 1,
            file: None,
            declared: Stage::default(),
            command: vec![],
        };
        let name = session.name();
        of_chart(h).stages.insert(
            path,
            ChartStageHeld {
                entry: 1,
                send_backs: 0,
            },
        );
        h.stages.push(StageHeld {
            name,
            state: StageState::NotReached,
            starts: 0,
            refused_part: None,
            refused_setting: None,
            end: None,
            start: None,
            since: None,
            room: None,
            wait_recorded: None,
            made_from: None,
            counts: None,
            session: Some(session),
            round: None,
            sent_back: None,
            untaken: None,
        });
    };
    t.event = "StageEntered";
    t.text("/stage_path", CHART, enters);
    t.event = "StageSessionAdded";
    t.text("/stage_path", CHART, enters);

    t.event = "WorkSentBack";
    let word = |word: &str| Says::Word(word.into());
    let found = |h: &mut HeldState, path: String| {
        let chart = of_chart(h);
        chart.stages.entry(path).or_default().send_backs = 1;
        chart.words = some("mend it");
    };
    let decided = |h: &mut HeldState, words: Option<String>| of_chart(h).words = words;
    t.turn("/stage", Empty, CHART, move |h| decided(h, some("mend it")));
    t.text("/stage", CHART, move |h, s| {
        enters(h, "apply".into());
        found(h, "apply".into());
        h.asks.push(CallerAsk::SentBack {
            found_by: some("apply"),
            to: Some(s),
        });
    });
    t.turn("/sent_back_by", word("later_stage"), CHART, move |h| {
        enters(h, "apply".into());
        found(h, "apply".into());
    });
    t.turn("/sent_back_by", word("decision"), CHART, move |h| {
        decided(h, some("mend it"))
    });
    t.turn("/sent_back_by", word("submission"), CHART, |h| {
        h.submission.send_backs = 1
    });
    t.turn("/correction_needed", Empty, CHART, |h| {
        h.submission.send_backs = 1
    });
    t.text("/correction_needed", CHART, move |h, s| decided(h, Some(s)));
    t.turn("", Written, SHORT, |h| {
        h.submission.send_backs = 1;
        let stage = stage(h);
        stage.sent_back = some("mend it");
        stage.state = StageState::NotReached;
        stage.counts = None;
        stage.room = None;
        stage.made_from = None;
    })
    .launched = Some(Box::new(one_stage));
}

fn waits(t: &mut Table) {
    use Says::{Empty, Given, Written};
    let word = |word: &str| Says::Word(word.into());
    t.event = "StageStartDelayed";
    fn room(h: &mut HeldState) -> &mut RoomWait {
        waits_for_room(h);
        h.stages[0].room.as_mut().expect("the wait")
    }
    t.text_of_launch("/stage", FRESH, renamed, waits_for_room);
    t.text("/instructions", FRESH, |h, s| room(h).words = Some(s));
    t.turn("/instructions", Empty, FRESH, |h| room(h).words = None);
    fn carries(h: &mut HeldState) -> &mut CarryFrom {
        let start = start(h).identity.clone();
        let carry = CarryFrom {
            start,
            cause: CarryCause::Spent,
            carry: true,
            why: None,
            resumed_by: None,
        };
        room(h).carry.insert(carry)
    }
    t.turn("/earlier_conversation", Empty, FRESH, waits_for_room);
    t.turn("/earlier_conversation", Given, SHORT, |h| {
        carries(h).carry = true
    });
    t.words("/earlier_conversation/reason", SHORT, CARRIES, |h, w| {
        carries(h).cause = of(w)
    });
    t.turn(
        "/earlier_conversation/carry_failure_reason",
        Empty,
        SHORT,
        |h| carries(h).why = None,
    );
    t.text(
        "/earlier_conversation/carry_failure_reason",
        SHORT,
        |h, s| {
            let carry = carries(h);
            (carry.carry, carry.why) = (false, Some(s));
        },
    );
    t.turn("/earlier_conversation/resumed_by", Empty, SHORT, |h| {
        carries(h).resumed_by = None
    });
    t.words(
        "/earlier_conversation/resumed_by",
        SHORT,
        RESUMES,
        |h, w| carries(h).resumed_by = Some(of(w)),
    );
    let counts = |h: &mut HeldState, boom: Option<BoomEntry>| {
        waits_for_room(h);
        stage(h).counts = Some(counted(boom));
    };
    t.turn("/deliverable_baseline", Empty, FRESH, waits_for_room);
    t.turn("/deliverable_baseline", Given, FRESH, move |h| {
        counts(h, None)
    });
    t.turn("/deliverable_baseline/branch_head", Empty, FRESH, |h| {
        waits_for_room(h);
        stage(h).counts = Some(Counted {
            head: Revision::unread(),
            ..counted(None)
        });
    });
    t.turn(
        "/deliverable_baseline/branch_head",
        Given,
        FRESH,
        move |h| counts(h, None),
    );
    t.turn("/deliverable_baseline/boom_entry", Empty, FRESH, move |h| {
        counts(h, None)
    });
    t.turn("/deliverable_baseline/boom_entry", Given, FRESH, move |h| {
        counts(h, Some(BoomEntry::Read { entry: 5 }))
    });
    t.turn(
        "/deliverable_baseline/boom_entry_unread_reason",
        Empty,
        FRESH,
        move |h| counts(h, None),
    );
    t.text(
        "/deliverable_baseline/boom_entry_unread_reason",
        FRESH,
        move |h, s| counts(h, unread_boom(s)),
    );

    t.event = "StageStartDelayEnded";
    let over = |h: &mut HeldState| {
        let stage = stage(h);
        stage.state = StageState::NotReached;
        stage.room = None;
        stage.wait_recorded = None;
    };
    t.text_of_launch("/stage", ROOM, renamed, over);

    t.event = "WaitStarted";
    let unread = |h: &mut HeldState, unread: Vec<String>| {
        let name = stage(h).name.clone();
        h.ends.push(end(EndOf::Unread {
            stage: name,
            start: 1,
            since: now(),
            unread,
        }));
    };
    let works = |h: &mut HeldState, tasks: Vec<OwnTask>| {
        let name = stage(h).name.clone();
        h.ends.push(end(EndOf::OwnWork {
            stage: name,
            start: 1,
            since: now(),
            tasks,
        }));
    };
    let task = |id: String, description: Option<String>, since: Option<Seconds>| OwnTask {
        id,
        description,
        since,
    };
    let contest = |h: &mut HeldState, set: &dyn Fn(&mut ContestedHeld)| {
        let mut of = contested(entries(2));
        set(&mut of);
        h.contested = Some(of);
    };
    let blocked = |h: &mut HeldState, branch: String, check: String, file: String| {
        let hold = BranchHold {
            check,
            file,
            since: now(),
        };
        h.ends
            .push(end(flume_core::doors::held_branch(&branch, &hold, None)));
    };
    let asked = |h: &mut HeldState| stops_short(h);
    t.turn("/waiting_on", word("person"), BEGUN, asked);
    t.turn("/waiting_on", word("unreadable_agent"), BEGUN, move |h| {
        unread(h, names(2))
    });
    t.turn("/waiting_on", word("answering_agent"), BEGUN, |h| {
        let end = StageEnd {
            addressee: some("ops"),
            ..short_end()
        };
        ended(h, StageState::EndedShort, end);
    });
    t.turn("/waiting_on", word("agent_still_running"), BEGUN, |h| {
        let name = stage(h).name.clone();
        h.ends.push(end(EndOf::Outlives {
            stage: name,
            start: 1,
            since: now(),
        }));
    });
    t.turn("/waiting_on", word("restart_after_stop"), BEGUN, |h| {
        stage(h).state = StageState::Stopped
    });
    t.turn("/waiting_on", word("agent_tasks"), BEGUN, move |h| {
        works(h, vec![task("t".into(), None, Some(900))])
    });
    t.turn("/waiting_on", word("places_on_branch"), TAKEN, |h| {
        h.take.fix_waits = true
    });
    t.turn("/waiting_on", word("merge_queue"), FRESH, move |h| {
        contest(h, &|_| {})
    });
    t.turn(
        "/waiting_on",
        word("claims_review"),
        BEGUN,
        waits_on_a_round,
    );
    t.turn("/question_id", Empty, FRESH, move |h| contest(h, &|_| {}));
    t.turn("/question_id", Given, BEGUN, asked);
    t.turn("/stage", Empty, FRESH, move |h| contest(h, &|_| {}));
    t.text_of_launch("/stage", BEGUN, renamed, asked);
    t.turn("/run_id", Empty, BEGUN, asked);
    t.turn("/run_id", Given, BEGUN, |h| {
        let name = stage(h).name.clone();
        h.ends.push(end(EndOf::Outlives {
            stage: name,
            start: 1,
            since: now(),
        }));
    });
    t.turn("/awaited_move", Empty, FRESH, move |h| contest(h, &|_| {}));
    t.turn("/awaited_move", word("retry"), BEGUN, asked);
    // The program's dialog waits for a person.
    t.turn("/awaited_move", word("answer"), at(unopened), |h| {
        start(h).dialog = Some(Dialog {
            words: "trust it?".into(),
            since: now(),
        })
    });
    // The last stage of a kind that lands nothing is manual, and its caller
    // has not finished it; an auto one's place is over by itself there.
    let delivers = t.turn("/awaited_move", word("drop"), BEGUN, |h| {
        ended(h, StageState::Delivered, StageEnd::default());
    });
    delivers.launched = Some(Box::new(|h| {
        one_stage(h);
        h.place.kind.lands = false;
        h.place.kind.stages[0].policy = Policy::Manual;
    }));
    t.turn("/reason", Empty, BEGUN, |h| {
        let name = stage(h).name.clone();
        h.ends.push(end(EndOf::Outlives {
            stage: name,
            start: 1,
            since: now(),
        }));
    });
    t.text("/reason", FRESH, move |h, s| {
        contest(h, &|of| of.words.clone_from(&s))
    });
    t.text("/reason", BEGUN, move |h, s| {
        ended(
            h,
            StageState::EndedShort,
            StageEnd {
                words: Some(s),
                ..short_end()
            },
        );
    });
    t.turn("/agent_tasks", Empty, BEGUN, asked);
    t.list("/agent_tasks", BEGUN, move |h, count| {
        works(
            h,
            names(count)
                .into_iter()
                .map(|id| task(id, None, None))
                .collect(),
        )
    });
    t.text("/agent_tasks/*/id", BEGUN, move |h, s| {
        works(h, vec![task(s, None, None)])
    });
    t.turn("/agent_tasks/*/running_since_at", Empty, BEGUN, move |h| {
        works(h, vec![task("t".into(), None, None)])
    });
    t.turn("/agent_tasks/*/running_since_at", Given, BEGUN, move |h| {
        works(h, vec![task("t".into(), None, Some(900))])
    });
    t.turn("/conflicting_submissions", Empty, BEGUN, asked);
    t.list("/conflicting_submissions", FRESH, move |h, count| {
        contest(h, &|of| of.with = entries(count))
    });
    t.text("/conflicting_submissions/*/id", FRESH, move |h, s| {
        contest(h, &|of| of.with = entry(s.clone(), "b".into()))
    });
    t.turn(
        "/conflicting_submissions/*/branch",
        Empty,
        FRESH,
        move |h| contest(h, &|of| of.with = entry("e".into(), String::new())),
    );
    t.text("/conflicting_submissions/*/branch", FRESH, move |h, s| {
        contest(h, &|of| of.with = entry("e".into(), s.clone()))
    });
    t.turn("/merge_problem", Empty, BEGUN, asked);
    t.turn("/merge_problem", Given, FRESH, move |h| contest(h, &|_| {}));
    t.words("/merge_problem/cause/kind", FRESH, CAUSES, move |h, w| {
        contest(h, &|of| of.cause = cause(w, "e1".into()))
    });
    for field in [
        "/merge_problem/cause/branch_head",
        "/merge_problem/cause/base_revision",
    ] {
        t.turn(field, Empty, FRESH, move |h| contest(h, &|_| {}));
        t.turn(field, Given, FRESH, move |h| {
            contest(h, &|of| of.cause = cause("forecast", String::new()))
        });
    }
    t.turn(
        "/merge_problem/cause/merge_queue_number",
        Empty,
        FRESH,
        move |h| {
            contest(h, &|of| {
                of.cause = cause("base_merge_failed", String::new())
            })
        },
    );
    t.text(
        "/merge_problem/cause/merge_queue_number",
        FRESH,
        move |h, s| contest(h, &|of| of.cause = cause("base_merge_failed", s.clone())),
    );
    t.text("/merge_problem/queue_branch", FRESH, move |h, s| {
        contest(h, &|of| of.queue.clone_from(&s))
    });
    t.turn("/merge_problem/base_revision", Empty, FRESH, move |h| {
        contest(h, &|of| of.onto = None)
    });
    t.turn("/merge_problem/base_revision", Given, FRESH, move |h| {
        contest(h, &|_| {})
    });
    t.turn(
        "/merge_problem/conflicting_paths_file",
        Empty,
        FRESH,
        move |h| contest(h, &|of| of.files.clear()),
    );
    t.turn(
        "/merge_problem/conflicting_paths_file",
        Given,
        FRESH,
        move |h| contest(h, &|_| {}),
    );
    t.turn("/blocked_branch", Empty, BEGUN, asked);
    t.turn("/blocked_branch", Given, FRESH, move |h| {
        blocked(h, "main".into(), "check".into(), "a.rs".into())
    });
    t.text("/blocked_branch/branch", FRESH, move |h, s| {
        blocked(h, s, "check".into(), "a.rs".into())
    });
    t.text("/blocked_branch/check", FRESH, move |h, s| {
        blocked(h, "main".into(), s, "a.rs".into())
    });
    let lints = "sh /repositories/acme/lint.sh";
    t.turn("/blocked_branch/check", Says::Given, FRESH, move |h| {
        blocked(h, "main".into(), lints.into(), "a.rs".into())
    })
    .what = " with a path in it";
    let file = "/repositories/acme/a.rs";
    t.turn("/blocked_branch/path", Says::Given, FRESH, move |h| {
        blocked(h, "main".into(), "check".into(), file.into())
    })
    .what = " that is whole";
    t.text("/blocked_branch/path", FRESH, move |h, s| {
        blocked(h, "main".into(), "check".into(), s)
    });
    t.turn("/review_start_boom_entry", Empty, BEGUN, asked);
    t.turn(
        "/review_start_boom_entry",
        Given,
        AT_AN_ENTRY,
        waits_on_a_round,
    );
    t.turn("/claims_origin", Empty, BEGUN, asked);
    t.text_of_launch(
        "/claims_origin",
        BEGUN,
        |h, s| h.place.claims_origin = Some(s),
        waits_on_a_round,
    );

    t.event = "WaitChanged";
    fn round(h: &mut HeldState) -> &mut RoundHeld {
        h.stages[0].round.as_mut().expect("a round")
    }
    let claims = |count: usize| {
        (0..count)
            .map(|n| format!("claim-{n}@1"))
            .collect::<Vec<_>>()
    };
    t.turn("/reason", Empty, ROUND, move |h| {
        round(h).waiting = claims(2)
    });
    t.text("/reason", ROUND, |h, s| round(h).unread = Some(s));
    t.turn("/unanswered_claim_count", Given, ROUND, move |h| {
        round(h).waiting = claims(2)
    });
    t.turn("/unanswered_claims", Empty, ROUND, |h| {
        round(h).unread = some("no")
    });
    t.list("/unanswered_claims", ROUND, move |h, count| {
        round(h).waiting = claims(count)
    });
    t.text("/unanswered_claims/*", ROUND, |h, s| {
        round(h).waiting = vec![s]
    });
    t.event = "WaitEnded";
    t.turn("/review_end_boom_entry", Empty, ROUND, |h| {
        stage(h).round = None
    });
    t.turn("/review_end_boom_entry", Given, ROUND, |h| {
        round(h).taken = Some(9);
        round(h).ended = Some(now());
    });
    t.event = "WaitOverdue";
    t.turn("", Written, BEGUN, move |h| unread(h, names(1)));
    t.turn("/question_id", Empty, BEGUN, move |h| unread(h, names(1)));
    let stalled = |h: &mut HeldState, answerer: Option<String>, answerer_read: bool| {
        let waiting = h.waiting.as_mut().expect("the place waits");
        waiting.stalled = true;
        let (since, words) = (
            waiting.on.since.expect("since when"),
            waiting.on.move_words(),
        );
        let of = &h.ends[0].of;
        let stop_short = StopShortWaited {
            words: some("which one?"),
            needs: Some(StopKind::NeedsAnswer),
            key: of.end_key(),
            addressee: None,
        };
        h.ends.push(end(EndOf::Stall {
            since,
            waiting: words,
            answerer,
            stop_short: Some(Box::new(stop_short)),
            answerer_read,
        }));
    };
    let stalls = move |h: &mut HeldState, answerer: Option<String>| stalled(h, answerer, true);
    t.turn("/question_id", Given, SHORT, move |h| stalls(h, None));
    t.turn("/answerer", Empty, SHORT, move |h| stalls(h, None));
    t.text("/answerer", SHORT, move |h, s| stalls(h, Some(s)));
    t.turn("/answerer_unknown_reason", Empty, SHORT, move |h| {
        stalls(h, None)
    });
    t.turn("/answerer_unknown_reason", Given, SHORT, move |h| {
        stalled(h, None, false)
    });
}

fn starts(t: &mut Table) {
    use Says::{Empty, Given, Written};
    let word = |word: &str| Says::Word(word.into());
    t.event = "StageStarted";
    t.launch_text("/stage", BEGUN, renamed);
    t.launch_text("/program", BEGUN, |h, s| start(h).program = s);
    let given = |layer: Layer| flume_seams::Given {
        layer,
        value: "v".into(),
        file: None,
    };
    t.launch("/setting_sources", Empty, BEGUN, |h| start(h).from.clear());
    t.launch_list("/setting_sources", BEGUN, move |h, count| {
        start(h).from = names(count)
            .into_iter()
            .map(|of| (of, given(Layer::Host)))
            .collect()
    });
    t.launch_text("/setting_sources/*/setting", BEGUN, move |h, s| {
        drop(start(h).from.insert(s, given(Layer::Host)))
    });
    fn account(h: &mut HeldState) -> &mut AccountHeld {
        start(h).account.as_mut().expect("an account")
    }
    t.launch("/pool", Empty, BEGUN, |h| start(h).account = None);
    t.launch_text("/pool", BEGUN, |h, s| account(h).pool = s);
    t.launch("/account", Empty, BEGUN, |h| start(h).account = None);
    t.launch_text("/account", BEGUN, |h, s| account(h).name = s);
    t.launch("/account_source", Empty, BEGUN, |h| start(h).account = None);
    t.launch_words(
        "/account_source",
        BEGUN,
        &["affinity", "strategy", "conversation"],
        |h, w| account(h).from = of(w),
    );
    let counts = |h: &mut HeldState, counts: Option<Counted>| {
        start(h).counts.clone_from(&counts);
        if counts.is_some() {
            stage(h).counts = counts;
        }
    };
    t.launch("/deliverable_baseline", Empty, BEGUN, move |h| {
        counts(h, None)
    });
    t.launch("/deliverable_baseline", Given, BEGUN, move |h| {
        counts(h, Some(counted(None)))
    });
    t.launch(
        "/deliverable_baseline/branch_head",
        Empty,
        BEGUN,
        move |h| {
            counts(
                h,
                Some(Counted {
                    head: Revision::unread(),
                    ..counted(None)
                }),
            )
        },
    );
    t.launch(
        "/deliverable_baseline/branch_head",
        Given,
        BEGUN,
        move |h| counts(h, Some(counted(None))),
    );
    t.launch("/deliverable_baseline/boom_entry", Empty, BEGUN, move |h| {
        counts(h, Some(counted(None)))
    });
    t.launch("/deliverable_baseline/boom_entry", Given, BEGUN, move |h| {
        counts(h, Some(counted(Some(BoomEntry::Read { entry: 5 }))))
    });
    t.launch(
        "/deliverable_baseline/boom_entry_unread_reason",
        Empty,
        BEGUN,
        move |h| counts(h, Some(counted(None))),
    );
    t.launch_text(
        "/deliverable_baseline/boom_entry_unread_reason",
        BEGUN,
        move |h, s| counts(h, Some(counted(unread_boom(s)))),
    );
    let boom = |h: &mut HeldState, boom: Option<BoomEntry>| {
        start(h).boom.clone_from(&boom);
        if let Some(counts) = &mut stage(h).counts {
            counts.boom = boom;
        }
    };
    t.launch("/boom_entry", Empty, BEGUN, move |h| boom(h, None));
    t.launch("/boom_entry", Given, BEGUN, move |h| {
        boom(h, Some(BoomEntry::Read { entry: 5 }))
    });
    t.launch("/boom_entry_unread_reason", Empty, BEGUN, move |h| {
        boom(h, None)
    });
    t.launch_text("/boom_entry_unread_reason", BEGUN, move |h, s| {
        boom(h, unread_boom(s))
    });
    t.launch("/instructions", Empty, BEGUN, |h| start(h).words = None);
    t.launch_text("/instructions", BEGUN, |h, s| start(h).words = Some(s));
    let group = |h: &mut HeldState, number: Option<String>| {
        start(h).group = Some(GroupHeld {
            index: 1,
            number,
            title: some("a group"),
            tasks: names(3),
        });
    };
    t.launch("/task_group", Empty, BEGUN, |h| start(h).group = None);
    t.launch("/task_group", Given, BEGUN, move |h| group(h, some("1")));
    t.launch("/task_group/written_number", Empty, BEGUN, move |h| {
        group(h, None)
    });
    t.launch_text("/task_group/written_number", BEGUN, move |h, s| {
        group(h, Some(s))
    });
    t.launch("/allowed_addressees", Empty, BEGUN, |h| {
        start(h).may_name.clear()
    });
    t.launch_list("/allowed_addressees", BEGUN, |h, count| {
        start(h).may_name = names(count)
    });
    t.launch_text("/allowed_addressees/*", BEGUN, |h, s| {
        start(h).may_name = vec![s]
    });
    fn conversation(h: &mut HeldState) -> &mut Conversation {
        let of = Conversation {
            from: 1,
            cause: CarryCause::Spent,
            carried: false,
            why: None,
        };
        start(h).conversation.insert(of)
    }
    // A claim that goes on with a conversation names the starts whose
    // conversation it is (amendments.rs, `carried`).
    let goes_on = |h: &mut HeldState| {
        conversation(h).carried = true;
        start(h).carries = vec![1];
    };
    t.launch("/earlier_conversation", Empty, BEGUN, |h| {
        start(h).conversation = None
    });
    t.launch("/earlier_conversation", Given, BEGUN, goes_on);
    t.launch_words("/earlier_conversation/reason", BEGUN, CARRIES, |h, w| {
        conversation(h).cause = of(w)
    });
    t.launch(
        "/earlier_conversation/carry_failure_reason",
        Empty,
        BEGUN,
        goes_on,
    );
    t.launch_text(
        "/earlier_conversation/carry_failure_reason",
        BEGUN,
        |h, s| conversation(h).why = Some(s),
    );
    let session = |h: &mut HeldState, name: Option<String>, from: SessionFrom| {
        start(h).session = Some(SessionHeld { name, from })
    };
    t.launch("/session_name", Empty, BEGUN, move |h| {
        session(h, None, SessionFrom::Own)
    });
    t.launch_text("/session_name", BEGUN, move |h, s| {
        session(h, Some(s), SessionFrom::Launch)
    });
    let sessions = [
        "launch",
        "stream_stage",
        "stream_kind",
        "stream",
        "stream_name",
        "own",
        "role",
    ];
    t.launch_words("/session_source", BEGUN, &sessions, move |h, w| {
        session(h, some("s"), of(w))
    });
    let label = |h: &mut HeldState, name: String, from: LabelFrom| {
        start(h).label = Some(LabelHeld {
            name,
            from,
            selector: None,
        })
    };
    t.launch("/label", Empty, BEGUN, |h| start(h).label = None);
    t.launch_text("/label", BEGUN, move |h, s| label(h, s, LabelFrom::Kind));
    t.launch("/label_source", Empty, BEGUN, |h| start(h).label = None);
    let labels = [
        "host_repository_kind",
        "host_kind",
        "host_repository",
        "kind",
    ];
    t.launch_words("/label_source", BEGUN, &labels, move |h, w| {
        label(h, "l".into(), of(w))
    });
    t.launch_text("/stream", BEGUN, |h, s| start(h).stream = Some(s));
    t.launch("/session_source", Empty, BEGUN, |h| {
        // An agent opened beside a pane opens in no session of its own.
        start(h).settings.beside = some("{{pane}}");
        start(h).session = None;
    });
    t.launch("/branch_head", Empty, BEGUN, |h| {
        let start = start(h);
        (start.start_head, start.last_head) = (Revision::unread(), Revision::unread());
        // As a start decides it: its head has not moved since its own write.
        start.last_head_move = now();
        stage(h).counts = None;
    });
    t.launch("/branch_head", Given, BEGUN, |_| {});
    let own = |h: &mut HeldState, left_out: Vec<String>| {
        let file = OwnFile {
            layer: Layer::Host,
            written: "a.json".into(),
            read: "/a.json".into(),
            left_out,
        };
        start(h).own = Some(OwnHeld {
            files: vec![file],
            passed: some("--settings"),
        });
    };
    t.launch("/program_settings_status", word("none"), BEGUN, |h| {
        start(h).own = None
    });
    t.launch(
        "/program_settings_status",
        word("passed"),
        BEGUN,
        move |h| own(h, vec![]),
    );
    t.launch(
        "/program_settings_status",
        word("passed"),
        BEGUN,
        move |h| own(h, vec!["hooks".into()]),
    )
    .what = "a key left out";

    t.event = "StageStartRefused";
    let refused = |h: &mut HeldState, part: Option<String>, setting: Option<String>| {
        let stage = stage(h);
        stage.state = StageState::Refused;
        (stage.refused_part, stage.refused_setting) = (part, setting);
        h.current = Some(0);
    };
    t.text_of_launch("/stage", FRESH, renamed, move |h| {
        refused(h, some("brief"), None)
    });
    t.turn("/unfilled_part", Empty, FRESH, move |h| {
        refused(h, None, some("no model"))
    });
    t.text("/reason", FRESH, move |h, s| refused(h, None, Some(s)));

    // Only the store's own check refuses a path of the computer in a name.
    let path = "the file /repositories/acme/.config/settings.json could not be read";
    t.turn("", Written, FRESH, move |h| refused(h, None, some(path)))
        .what = " with a path in its words";

    t.event = "AgentOpened";
    const OPENING: Base = Base {
        launch: unopened,
        turns: &[|h| start(h).opening = some("a command")],
    };
    t.turn("", Written, OPENING, |h| {
        start(h).opening = None;
        start(h).named = true;
    });
    t.event = "PromptSent";
    t.turn("", Written, at(unopened), |h| {
        start(h).prompt.sendings.push(now())
    });
    t.event = "PromptReceived";
    t.turn("", Written, at(unopened), |h| {
        start(h).prompt.received_at = Some(now())
    });
    t.event = "AgentStarted";
    t.turn("", Written, at(unopened), |h| {
        start(h).begun_at = Some(now());
        stage(h).state = StageState::Begun;
    });
    for (inbox, what) in [(true, " with an inbox"), (false, " with no inbox")] {
        t.turn("", Written, at(unopened), move |h| {
            start(h).begun_at = Some(now());
            start(h).inbox = Some(inbox);
            stage(h).state = StageState::Begun;
        })
        .what = what;
    }
    t.event = "BranchHeadMoved";
    t.turn("", Written, BEGUN, |h| {
        start(h).last_head = commit(8);
        start(h).last_head_move = now();
    });
    t.event = "AgentDialogOpened";
    let asks = |h: &mut HeldState| {
        start(h).dialog = Some(Dialog {
            words: "trust it?".into(),
            since: now(),
        })
    };
    t.turn("", Written, BEGUN, asks);
    t.event = "AgentDialogClosed";
    const ASKING: Base = Base {
        launch: begun,
        turns: &[|h| {
            start(h).dialog = Some(Dialog {
                words: "trust it?".into(),
                since: now(),
            })
        }],
    };
    t.turn("", Written, ASKING, |h| start(h).dialog = None);
    t.event = "StageTimeLimitPassed";
    t.turn("", Written, BEGUN, |h| start(h).past_limit = true);
    t.event = "ConversationCarryFailed";
    t.text("/reason", BEGUN, |h, s| {
        let name = stage(h).name.clone();
        h.uncarried.push(UncarriedStart {
            stage: name,
            start: 1,
            at: now(),
            words: s,
        });
    });
    t.event = "StartSettingsDiffered";
    differences(t, "", BEGUN, |h, of| {
        let name = stage(h).name.clone();
        h.unsettled.push(UnsettledStart {
            stage: name,
            start: 1,
            at: now(),
            unsettled: of,
        });
    });

    t.event = "AccountChanged";
    let moves = |h: &mut HeldState, set: &dyn Fn(&mut AccountMove)| {
        let name = stage(h).name.clone();
        let mut of = AccountMove {
            on: MoveOn::Stage { stage: name },
            from: "a".into(),
            to: "b".into(),
            why: MoveWhy::Spent,
            at: now(),
            carried: None,
            window: None,
            until: None,
        };
        set(&mut of);
        h.moves.push(of);
    };
    t.text_of_launch("/stage", BEGUN, renamed, move |h| moves(h, &|_| {}));
    t.text_of_launch(
        "/pool",
        BEGUN,
        |h, s| account(h).pool = s,
        move |h| moves(h, &|_| {}),
    );
    t.text("/from_account", BEGUN, move |h, s| {
        moves(h, &|of| of.from.clone_from(&s))
    });
    t.text("/to_account", BEGUN, move |h, s| {
        moves(h, &|of| of.to.clone_from(&s))
    });
    t.words(
        "/reason",
        BEGUN,
        &[
            "usage_limit_reached",
            "usage_threshold_passed",
            "agent_limit_reached",
        ],
        move |h, w| moves(h, &|of_| of_.why = of(w)),
    );
    t.turn("/conversation_carried", Empty, BEGUN, move |h| {
        moves(h, &|_| {})
    });
    t.turn("/conversation_carried", Given, BEGUN, move |h| {
        moves(h, &|of| of.carried = Some(false))
    });
    t.turn("/usage_window", Empty, BEGUN, move |h| moves(h, &|_| {}));
    t.text("/usage_window", BEGUN, move |h, s| {
        moves(h, &|of| of.window = Some(s.clone()))
    });
    t.turn("/account_full_until_at", Empty, BEGUN, move |h| {
        moves(h, &|_| {})
    });
    t.turn("/account_full_until_at", Given, BEGUN, move |h| {
        moves(h, &|of| of.until = Some(LATER))
    });
}

/// The parts of a difference of settings, under the field `at`.
fn differences(
    t: &mut Table,
    _: &str,
    base: Base,
    set: impl Fn(&mut HeldState, Unsettled) + Clone + 'static,
) {
    use Says::Empty;
    let with = move |h: &mut HeldState, change: &dyn Fn(&mut Unsettled)| {
        let mut of = unsettled();
        change(&mut of);
        set(h, of);
    };
    let one = with.clone();
    t.turn(
        "/settings_difference/missing_variables",
        Empty,
        base,
        move |h| one(h, &|of| of.missing.clear()),
    );
    let one = with.clone();
    t.list(
        "/settings_difference/missing_variables",
        base,
        move |h, count| one(h, &|of| of.missing = names(count)),
    );
    let one = with.clone();
    t.text(
        "/settings_difference/missing_variables/*",
        base,
        move |h, s| one(h, &|of| of.missing = vec![s.clone()]),
    );
    let one = with.clone();
    t.turn(
        "/settings_difference/differing_variables",
        Empty,
        base,
        move |h| one(h, &|of| of.different.clear()),
    );
    let one = with.clone();
    t.list(
        "/settings_difference/differing_variables",
        base,
        move |h, count| one(h, &|of| of.different = names(count)),
    );
    let one = with.clone();
    t.text(
        "/settings_difference/differing_variables/*",
        base,
        move |h, s| one(h, &|of| of.different = vec![s.clone()]),
    );
    let one = with.clone();
    t.turn("/settings_difference/actual_mode", Empty, base, move |h| {
        one(h, &|of| of.mode = None)
    });
    let one = with.clone();
    t.turn(
        "/settings_difference/actual_mode",
        Says::Given,
        base,
        move |h| one(h, &|of| of.mode.as_mut().expect("a mode").began = None),
    )
    .what = " of an agent that gave none";
    t.text("/settings_difference/actual_mode", base, move |h, s| {
        with(h, &|of| {
            of.mode.as_mut().expect("a mode").began = Some(s.clone())
        })
    });
}

fn ends(t: &mut Table) {
    use Says::{Empty, Given, Written};
    let word = |word: &str| Says::Word(word.into());
    t.event = "StageEnded";
    let short = |h: &mut HeldState, set: &dyn Fn(&mut StageEnd)| {
        let mut of = short_end();
        set(&mut of);
        ended(h, StageState::EndedShort, of);
    };
    t.text_of_launch("/stage", BEGUN, renamed, stops_short);
    for (name, state) in [
        ("delivered", StageState::Delivered),
        ("ended_short", StageState::EndedShort),
        ("finished", StageState::Finished),
        ("lost", StageState::Lost),
        ("never_begun", StageState::NeverBegun),
        ("failed", StageState::Failed),
    ] {
        t.turn("/outcome", word(name), BEGUN, move |h| {
            ended(h, state, StageEnd::default())
        });
    }
    t.turn("/branch_head", Empty, BEGUN, stops_short);
    t.turn("/branch_head", Given, BEGUN, move |h| {
        short(h, &|of| of.head = Some(commit(8)))
    });
    t.turn("/report_file", Empty, BEGUN, stops_short);
    t.turn("/report_file", Given, BEGUN, move |h| {
        short(h, &|of| of.report = some("a report"))
    });
    t.turn("/closing_message", Empty, BEGUN, move |h| {
        short(h, &|of| of.words = None)
    });
    t.text("/closing_message", BEGUN, move |h, s| {
        short(h, &|of| of.words = Some(s.clone()))
    });
    t.turn("/stop_short_reason", Empty, BEGUN, |h| {
        ended(h, StageState::Lost, StageEnd::default())
    });
    t.words(
        "/stop_short_reason",
        BEGUN,
        &["needs_answer", "found_work"],
        move |h, w| short(h, &|end| end.needs = Some(of(w))),
    );
    t.turn("/addressee", Empty, BEGUN, stops_short);
    t.text("/addressee", BEGUN, move |h, s| {
        short(h, &|of| of.addressee = Some(s.clone()))
    });
    t.turn("/last_words_file", Empty, BEGUN, stops_short);
    t.turn("/last_words_file", Given, BEGUN, move |h| {
        short(h, &|of| of.last_words = some("I wait"))
    });
    t.turn("/undelivered_commits", Empty, BEGUN, stops_short);
    t.list("/undelivered_commits", BEGUN, move |h, count| {
        short(h, &|of| {
            of.commits = (0..count as u64).map(commit).collect()
        })
    });
    t.turn("/recorded_items_file", Empty, BEGUN, stops_short);
    t.turn("/recorded_items_file", Given, BEGUN, move |h| {
        short(h, &|of| {
            of.made = vec![Made::Text("a line".into()), Made::read("{\"name\":\"a\"}")]
        })
    });
    let grouped = |number: Option<String>| GroupHeld {
        index: 1,
        number,
        title: some("a group"),
        tasks: names(3),
    };
    let ends_with = move |h: &mut HeldState| {
        let group = start(h).group.clone().map(Box::new);
        short(h, &|of| of.group.clone_from(&group));
    };
    t.turn("/task_group", Empty, BEGUN, stops_short);
    t.turn("/task_group", Given, BEGUN, ends_with).launched =
        Some(Box::new(move |h| start(h).group = Some(grouped(some("1")))));
    t.turn("/task_group/written_number", Empty, BEGUN, ends_with)
        .launched = Some(Box::new(move |h| start(h).group = Some(grouped(None))));
    t.text_of_launch(
        "/task_group/written_number",
        BEGUN,
        move |h, s| start(h).group = Some(grouped(Some(s))),
        ends_with,
    );
    let ran = |exit: Option<i32>| {
        move |h: &mut HeldState| {
            ended(
                h,
                StageState::Failed,
                StageEnd {
                    ran: Some(Ran {
                        exit,
                        output: "it ran".into(),
                        went_to: None,
                    }),
                    ..StageEnd::default()
                },
            )
        }
    };
    t.turn("/exit_code", Empty, BEGUN, ran(None));
    t.turn("/exit_code", Given, BEGUN, ran(Some(i32::MAX)));
    t.turn("/output_file", Empty, BEGUN, stops_short);
    t.turn("/output_file", Given, BEGUN, ran(None));
    t.turn("/settings_difference", Empty, BEGUN, stops_short);
    t.turn("/settings_difference", Given, BEGUN, move |h| {
        short(h, &|of| of.unsettled = Some(Box::new(unsettled())))
    });
    differences(t, "", BEGUN, move |h, of| {
        short(h, &|end| end.unsettled = Some(Box::new(of.clone())))
    });
    t.turn("/claims_origin_without_review", Empty, BEGUN, stops_short);
    t.text("/claims_origin_without_review", BEGUN, move |h, s| {
        short(h, &|of| of.no_round_on = Some(s.clone()))
    });
    t.turn("", Written, BEGUN, |h| {
        let stage = stage(h);
        stage.state = StageState::Repeating;
        stage.end = None;
    })
    .what = " of a repetition";

    t.event = "StageStuck";
    let stuck = |h: &mut HeldState, end: StageEnd| {
        start(h).first_quiet = Some(now());
        let stage = stage(h);
        stage.state = StageState::Stuck;
        stage.end = Some(end);
    };
    let said = |last_words: Option<String>| StageEnd {
        last_words,
        ..StageEnd::default()
    };
    t.turn("/last_words_file", Empty, BEGUN, move |h| {
        stuck(h, said(None))
    });
    t.turn("/last_words_file", Given, BEGUN, move |h| {
        stuck(h, said(some("I wait")))
    });
    // end.rs, `mark_stuck`: its last words alone.
    t.turn("", Written, BEGUN, move |h| stuck(h, said(some("I wait"))))
        .what = " as a settle reads it";
    t.event = "StageRecovered";
    const LOST: Base = Base {
        launch: begun,
        turns: &[|h| {
            start(h).first_quiet = Some(now());
            stage(h).state = StageState::Stuck;
            stage(h).end = Some(StageEnd::default());
        }],
    };
    t.turn("", Written, LOST, |h| {
        start(h).first_quiet = None;
        stage(h).state = StageState::Begun;
        stage(h).end = None;
    });
    t.event = "StageStopped";
    t.turn("", Written, BEGUN, |h| stage(h).state = StageState::Stopped);
}

fn sessions(t: &mut Table) {
    use Says::{Empty, Written};
    fn end_of(h: &mut HeldState) -> &mut StageEnd {
        h.stages[0].end.as_mut().expect("an end")
    }
    t.event = "SessionKeptOpen";
    t.turn("", Written, BEGUN, stops_short);
    // A `keep_open` of nine thousand years, and of the longest.
    let kept = |seconds: Seconds| {
        flume_seams::limits::Span::asked("keep_open", seconds).map(|span| span.seconds())
    };
    t.add(
        "",
        Says::Past,
        BEGUN,
        Step::Door(kept(280_000_000_000).map(drop)),
    )
    .what = " past the year 9999";
    let year = kept(flume_seams::limits::LONGEST_SPAN).expect("the longest span");
    t.turn("", Written, BEGUN, move |h| {
        ended(
            h,
            StageState::EndedShort,
            StageEnd {
                open_until: Some(now() + year),
                ..short_end()
            },
        )
    })
    .what = " for a year";
    t.event = "SessionWentIdle";
    t.turn("", Written, BEGUN, |h| {
        ended(
            h,
            StageState::EndedShort,
            StageEnd {
                idle_since: Some(now()),
                ..short_end()
            },
        )
    });
    t.event = "SessionClosed";
    let closes = |h: &mut HeldState, by: ClosedBy| {
        end_of(h).closed = Some(SessionClosed {
            at: now(),
            by,
            ended_at: None,
            left_in_pane: false,
        });
    };
    t.words(
        "/reason",
        SHORT,
        &[
            "time_ran_out",
            "stopped",
            "agent_ended",
            "account_limit_reached",
        ],
        move |h, w| closes(h, of(w)),
    );
    t.turn("/hibernation_reason", Empty, SHORT, move |h| {
        closes(h, ClosedBy::Time)
    });
    // The close is claimed in one turn, and over in the next.
    macro_rules! hibernated {
        ($($word:literal: $why:ident),*) => {$({
            const CLAIMED: Base = Base { launch: begun, turns: &[stops_short, |h| {
                end_of(h).closed = Some(SessionClosed { at: now(), by: ClosedBy::Hibernated, ended_at: None, left_in_pane: false });
                start(h).hibernated = Some(HibernationHeld { since: now(), why: HibernatedBy::$why, account: some("a") });
            }] };
            let over = |h: &mut HeldState| {
                end_of(h).closed.as_mut().expect("a close").ended_at = Some(now());
                start(h).hibernated.as_mut().expect("it hibernates").since = now();
            };
            t.turn("/hibernation_reason", Says::Word($word.into()), CLAIMED, over);
            t.turn("/reason", Says::Word("hibernated".into()), CLAIMED, over);
        })*};
    }
    hibernated!("idle": Idle, "caller": Caller, "kept_open": KeptOpen, "claims_review": Round);
    t.event = "SessionHibernated";
    t.words(
        "/reason",
        BEGUN,
        &["idle", "caller", "kept_open", "claims_review"],
        |h, w| {
            hibernates(h);
            start(h).hibernated.as_mut().expect("it hibernates").why = of(w);
        },
    );
    t.event = "SessionResumed";
    t.words("/resumed_by", HIBERNATES, RESUMES, |h, w| {
        let time = now();
        let by = of(w);
        let start = start(h);
        let conversation = Conversation {
            from: start.n,
            cause: CarryCause::Hibernated,
            carried: true,
            why: None,
        };
        start.identity.resume += 1;
        let identity = start.identity.clone();
        start.resumes.push(ResumeHeld {
            at: time,
            by,
            identity: identity.clone(),
            words: some("go on"),
            conversation: conversation.clone(),
        });
        start.conversation = Some(conversation);
        start.started_at = time;
        start.last_head_move = time;
        start.secret = Secret("another secret".into());
        not_begun(start);
        start.prompt = Prompt {
            text: "go on".into(),
            ..Prompt::default()
        };
        start.hibernated = None;
        start.printed = None;
        start.handing = None;
        start.waiting_read = None;
        start.named = false;
        start.opening = some("a command");
        start.words = some("go on");
        let secret = start.secret.clone();
        stage(h).state = StageState::Starting;
        stage(h).room = None;
        h.start_holds.push(HoldHeld {
            identity,
            secret,
            scope: None,
            unscoped: None,
            ended_at: None,
        });
    });
}

fn asks(t: &mut Table) {
    use Says::{Empty, Given, Written};
    let word = |word: &str| Says::Word(word.into());
    t.event = "AnswerReceived";
    let answers = |h: &mut HeldState,
                   words: String,
                   by: Option<String>,
                   keyed: bool,
                   boom: Option<BoomEntry>| {
        let key = h.ends[0].of.end_key();
        h.ends[0].answer = Some(AnswerHeld {
            words,
            act: Act::Message,
            at: now(),
            session: Some(Handed {
                sent_at: now(),
                received_at: now(),
            }),
            by,
            key: keyed.then_some(key),
            answers: None,
            typed: None,
        });
        let start = start(h);
        start.answered += 1;
        start.asked = Some(Ask {
            at: now(),
            head: commit(8),
            made_from: 1,
            boom,
        });
        start.first_quiet = None;
        let stage = stage(h);
        stage.state = StageState::Begun;
        stage.end = None;
    };
    let retried = |h: &mut HeldState| {
        h.asks.push(CallerAsk::Retry {
            stage: Some(0),
            words: some("this one"),
            by: None,
            forced: false,
        });
        h.ends[0].answer = Some(AnswerHeld {
            words: "this one".into(),
            act: Act::Retry,
            at: now(),
            session: None,
            by: None,
            key: None,
            answers: None,
            typed: None,
        });
        let stage = stage(h);
        stage.untaken = Some(Untaken {
            question: some("which one?"),
            words: some("this one"),
        });
        stage.state = StageState::NotReached;
        for stage in h.stages.iter_mut().skip(1) {
            stage.made_from = None;
        }
    };
    t.turn("/delivery_method", word("message"), SHORT, move |h| {
        answers(h, "this".into(), None, false, None)
    });
    t.turn("/delivery_method", word("retry"), SHORT, retried);
    t.turn("/deliverable_baseline", Empty, SHORT, retried);
    t.turn("/deliverable_baseline", Given, SHORT, move |h| {
        answers(h, "this".into(), None, false, None)
    });
    t.turn("/end_key", Empty, SHORT, move |h| {
        answers(h, "this".into(), None, false, None)
    });
    t.text("/answer_text", SHORT, move |h, s| {
        answers(h, s, some("ops"), true, None)
    });
    t.turn("/answered_by", Empty, SHORT, move |h| {
        answers(h, "this".into(), None, true, None)
    });
    t.text("/answered_by", SHORT, move |h, s| {
        answers(h, "this".into(), Some(s), true, None)
    });
    t.turn("/sent_at", Empty, SHORT, retried);
    t.turn("/sent_at", Given, SHORT, move |h| {
        answers(h, "this".into(), None, true, None)
    });
    t.turn(
        "/deliverable_baseline/branch_head",
        Empty,
        SHORT,
        move |h| {
            answers(h, "this".into(), None, true, None);
            start(h).asked.as_mut().expect("its ask").head = Revision::unread();
        },
    );
    t.turn(
        "/deliverable_baseline/branch_head",
        Given,
        SHORT,
        move |h| answers(h, "this".into(), None, true, None),
    );
    t.turn("/deliverable_baseline/boom_entry", Empty, SHORT, move |h| {
        answers(h, "this".into(), None, true, None)
    });
    t.turn("/deliverable_baseline/boom_entry", Given, SHORT, move |h| {
        answers(
            h,
            "this".into(),
            None,
            true,
            Some(BoomEntry::Read { entry: 5 }),
        )
    });
    t.turn(
        "/deliverable_baseline/boom_entry_unread_reason",
        Empty,
        SHORT,
        move |h| answers(h, "this".into(), None, true, None),
    );
    t.text(
        "/deliverable_baseline/boom_entry_unread_reason",
        SHORT,
        move |h, s| answers(h, "this".into(), None, true, unread_boom(s)),
    );
    t.turn("", Written, SHORT, move |h| {
        answers(h, "this".into(), None, true, None);
        let picks = serde_json::json!({
            "who": { "options": ["second"], "words": "On a weekend, the lead." },
            "days": { "number": 14 },
            "mail": { "words": "w".repeat(8000) },
        });
        let answer = h.ends[0].answer.as_mut().expect("the answer");
        answer.answers = Some(serde_json::from_value(picks).expect("the answers"));
    })
    .what = " with the answer of each part";
    let typed = move |h: &mut HeldState, host: Option<String>, prompts: Vec<String>| {
        answers(h, "this".into(), None, true, None);
        let prompt = |words| TypedPrompt { words, at: now() };
        h.ends[0].answer.as_mut().expect("the answer").typed = Some(TypedHeld {
            host,
            prompts: prompts.into_iter().map(prompt).collect(),
        });
    };
    t.turn("/typed/host", Empty, SHORT, move |h| {
        typed(h, None, vec!["this".into()])
    });
    t.text("/typed/host", SHORT, move |h, s| {
        typed(h, Some(s), vec!["this".into()])
    });
    t.list("/typed/prompts", SHORT, move |h, count| {
        typed(h, some("a-computer"), vec!["this".into(); count])
    });
    t.text("/typed/prompts/*/text", SHORT, move |h, s| {
        typed(h, some("a-computer"), vec!["this".into(), s])
    });

    t.event = "QuestionAnswered";
    t.text("/answered_by", CHART, |h, by| {
        let answer = AnswerGiven {
            id: "r#1".into(),
            region: "r".into(),
            answer: "yes".into(),
            by,
            at: now(),
        };
        h.chart.as_mut().expect("a chart").answers.push(answer);
    });

    t.event = "QuestionAsked";
    let asked = |h: &mut HeldState, words: Option<String>, addressee: Option<String>| {
        ended(
            h,
            StageState::EndedShort,
            StageEnd {
                words,
                addressee,
                ..short_end()
            },
        );
    };
    t.turn("/stage", Empty, SUBMITTED, |h| {
        h.submission.waiting = some("the merge queue withdrew it")
    });
    t.text_of_launch("/stage", BEGUN, renamed, stops_short);
    t.turn("/region_state", Empty, BEGUN, stops_short);
    // The engine reads which decisions stand from the kind's own text.
    t.turn("/region_state", Given, at(asks_a_person), |h| {
        let chart = h.chart.as_mut().expect("a chart");
        chart.state.regions.insert("run".into(), "asks".into());
        chart.state.entered_at.insert("run".into(), now());
        let answers = vec!["yes".into(), "no".into()];
        chart.decisions.push(DecisionHeld {
            region: "run".into(),
            state: "asks".into(),
            kind: "approve".into(),
            answers,
            shows: vec![],
            since: Some(now()),
        });
    });
    t.turn("/question_text", Empty, BEGUN, move |h| {
        asked(h, None, None)
    });
    t.text("/question_text", BEGUN, move |h, s| asked(h, Some(s), None));
    t.turn("/addressee", Empty, BEGUN, stops_short);
    t.text("/addressee", BEGUN, move |h, s| {
        asked(h, some("which?"), Some(s))
    });
    t.words(
        "/allowed_moves/*",
        BEGUN,
        &["answer", "retry", "drop", "ask"],
        |h, _| stops_short(h),
    );
    let asks_set = |h: &mut HeldState, set: QuestionSet| {
        let end = StageEnd {
            words: Some(set.text()),
            set: Some(set),
            ..short_end()
        };
        ended(h, StageState::EndedShort, end);
    };
    t.turn("", Written, BEGUN, move |h| asks_set(h, doors::whole_set()))
        .what = " of a set with each place of the form";
    // What a part leaves out, its lists among it, is not in the event.
    t.turn("", Written, BEGUN, move |h| {
        let set = QuestionSet::read(r#"{"questions": [{"text": "What is the street now?"}]}"#);
        asks_set(h, set.expect("a set"))
    })
    .what = " of a set of one text";
    for field in [
        "/question_set/view",
        "/question_set/questions/*/id",
        "/question_set/questions/*/advice/option",
        "/question_set/questions/*/only_if/question",
        "/question_set/questions/*/only_if/option",
        "/question_set/questions/*/options/*/id",
        "/question_set/questions/*/options/*/writes/*/claim",
        "/question_set/questions/*/options/*/writes/*/context",
        "/question_set/questions/*/writes/*/claim",
        "/question_set/questions/*/writes/*/context",
    ] {
        t.text(field, BEGUN, move |h, s| {
            asks_set(h, doors::set_with(field, &s))
        });
    }

    t.event = "QuestionAskedBack";
    let asks_back = |h: &mut HeldState, words: String, by: Option<String>| {
        h.ends[0].answer = Some(AnswerHeld {
            words,
            act: Act::AskBack,
            at: now(),
            session: Some(Handed {
                sent_at: now(),
                received_at: now(),
            }),
            by,
            key: Some(h.ends[0].of.end_key()),
            answers: None,
            typed: None,
        });
        let start = start(h);
        start.answered += 1;
        start.first_quiet = None;
        let stage = stage(h);
        stage.state = StageState::Begun;
        stage.end = None;
    };
    t.text("/words", SHORT, move |h, s| asks_back(h, s, some("ops")));
    t.turn("/asked_by", Empty, SHORT, move |h| {
        asks_back(h, "why?".into(), None)
    });
    t.text("/asked_by", SHORT, move |h, s| {
        asks_back(h, "why?".into(), Some(s))
    });
    t.turn("", Written, SHORT, move |h| {
        asks_back(h, "why?".into(), None);
        let picks = serde_json::json!({
            "who": { "options": ["second"], "words": "w".repeat(8000) },
            "days": { "number": 14 },
        });
        let answer = h.ends[0].answer.as_mut().expect("the asking back");
        answer.answers = Some(serde_json::from_value(picks).expect("the picks"));
    })
    .what = " with what was picked";

    t.event = "RetryRequested";
    let retry = |h: &mut HeldState, words: Option<String>| {
        h.asks.push(CallerAsk::Retry {
            stage: Some(0),
            words: words.clone(),
            by: None,
            forced: true,
        });
        let stage = stage(h);
        stage.untaken = words.map(|words| Untaken {
            question: None,
            words: Some(words),
        });
        stage.state = StageState::NotReached;
        h.current = Some(0);
    };
    let resubmits = |h: &mut HeldState| {
        h.asks.push(CallerAsk::Retry {
            stage: None,
            words: None,
            by: None,
            forced: false,
        });
        h.submission.due = true;
    };
    t.turn("/retry_target", word("stage"), BEGUN, move |h| {
        retry(h, None)
    });
    t.turn("/retry_target", word("submission"), FRESH, resubmits);
    t.turn("/stage", Empty, FRESH, resubmits);
    t.text_of_launch("/stage", BEGUN, renamed, move |h| retry(h, None));
    t.turn("/instructions", Empty, BEGUN, move |h| retry(h, None));
    t.text("/instructions", BEGUN, move |h, s| retry(h, Some(s)));
    t.turn("/requested_by", Empty, FRESH, resubmits);
    t.text("/requested_by", FRESH, |h, s| {
        h.asks.push(CallerAsk::Retry {
            stage: None,
            words: None,
            by: Some(s),
            forced: false,
        });
        h.submission.due = true;
    });

    t.event = "StopRequested";
    let stop = |h: &mut HeldState, stage: Option<usize>, by: Option<String>| {
        if let Some(index) = stage {
            h.stages[index].stop_asked();
        }
        h.asks.push(CallerAsk::Stop {
            stage,
            by,
            forced: true,
        })
    };
    t.turn("/run_id", Empty, BEGUN, move |h| stop(h, None, None));
    t.turn("/run_id", Given, BEGUN, move |h| stop(h, Some(0), None));
    t.turn("/requested_by", Empty, BEGUN, move |h| {
        stop(h, Some(0), None)
    });
    t.text("/requested_by", BEGUN, move |h, s| {
        stop(h, Some(0), Some(s))
    });
    t.event = "FinishRequested";
    let finish = |h: &mut HeldState, words: Option<String>, by: Option<String>| {
        h.asks.push(CallerAsk::Finish {
            stage: Some(0),
            words,
            by,
            forced: false,
            close: None,
            head: None,
        })
    };
    t.turn("/instructions", Empty, BEGUN, move |h| {
        finish(h, None, None)
    });
    t.text("/instructions", BEGUN, move |h, s| finish(h, Some(s), None));
    t.turn("/requested_by", Empty, BEGUN, move |h| {
        finish(h, None, None)
    });
    t.turn("/close", Empty, BEGUN, move |h| finish(h, None, None));
    t.turn("/close", Given, BEGUN, |h| {
        let close = CloseFacts {
            runs_later_stages: true,
            boom_entry: 9120,
        };
        h.asks.push(CallerAsk::Finish {
            stage: Some(0),
            words: None,
            by: None,
            forced: true,
            close: Some(close),
            head: None,
        });
        h.closed = Some(ClosedHeld {
            later_stages: close.runs_later_stages,
            boom_entry: close.boom_entry,
            by: None,
            at: now(),
        });
    });
    t.turn("/run_id", Empty, FRESH, move |h| finish(h, None, None));
    t.turn("/run_id", Given, BEGUN, move |h| finish(h, None, None));
    t.text("/requested_by", BEGUN, move |h, s| finish(h, None, Some(s)));

    t.event = "MoveClaimed";
    t.turn("", Written, BEGUN, claims_a_move);
    t.event = "MoveApplied";
    const CLAIMED: Base = Base {
        launch: begun,
        turns: &[claims_a_move],
    };
    t.turn("", Written, CLAIMED, |h| h.done_moves[0].taken = true);
}

fn merges(t: &mut Table) {
    use Says::{Empty, Given, Written};
    let word = |word: &str| Says::Word(word.into());
    t.event = "WorkBecameReadyToSubmit";
    t.turn("", Written, FRESH, |h| h.submission.due = true);
    t.event = "SubmissionQueued";
    let queued = |h: &mut HeldState, set: &dyn Fn(&mut SubmissionHeld)| {
        h.submission.submits += 1;
        set(&mut h.submission);
        h.submission.request_read = h.submission.request.as_ref().map(|_| now());
    };
    t.turn("/merge_queue_number", Empty, FRESH, move |h| {
        queued(h, &|of| of.request = some("r1"))
    });
    t.text("/merge_queue_number", FRESH, move |h, s| {
        queued(h, &|of| of.id = Some(s.clone()))
    });
    t.turn("/queue_request_id", Empty, FRESH, move |h| {
        queued(h, &|of| of.id = some("e1"))
    });
    t.text("/queue_request_id", FRESH, move |h, s| {
        queued(h, &|of| of.request = Some(s.clone()))
    });
    t.turn("/previous_merge_queue_number", Empty, FRESH, move |h| {
        queued(h, &|of| of.id = some("e1"))
    });
    t.text("/previous_merge_queue_number", FRESH, move |h, s| {
        queued(h, &|of| {
            of.id = some("e1");
            of.before = Some(s.clone());
        })
    });
    t.event = "SubmissionBlocked";
    t.text("/reason", FRESH, |h, s| h.submission.waiting = Some(s));
    t.event = "LandingRefused";
    t.turn("/refused_operation", word("submission"), SUBMITTED, |h| {
        h.submission.waiting = some("the forge refused it");
        h.submission.landing_refused = true;
    });
    t.turn("/refused_operation", word("base_merge"), TAKEN, |h| {
        h.take.held = some("the forge refused it")
    });
    t.text("/reason", TAKEN, |h, s| h.take.held = Some(s));

    let given = |h: &mut HeldState, verdict: Verdict| {
        let waits = match &verdict {
            Verdict::Withdrawn => some("the merge queue withdrew the submission"),
            Verdict::Refused { reason } => Some(reason.clone()),
            _ => None,
        };
        let conflict = matches!(verdict, Verdict::Conflict { .. });
        h.submission.onto = conflict.then(|| commit(2));
        // The stage of the fix round keeps the words.
        if let Verdict::Failed { words } | Verdict::Conflict { words, .. } = &verdict {
            let last = h
                .place
                .kind
                .stages
                .last()
                .and_then(|last| last.send_back_to.clone());
            let named = last.and_then(|name| h.stages.iter().position(|stage| stage.name == name));
            let target = named.unwrap_or(h.stages.len() - 1);
            h.stages[target].sent_back = Some(words.clone());
        }
        if let Verdict::Landed { commit, .. } = &verdict {
            h.phase = Phase::Over {
                over: Over::Landed {
                    commit: commit.clone(),
                },
                kept: None,
            };
        }
        h.submission.verdict = Some(verdict);
        h.submission.waiting = waits;
    };
    let conflicts = move |h: &mut HeldState, with: Vec<Contester>| {
        given(h, verdict("conflict", "they conflict".into()));
        h.asks.push(CallerAsk::Entries(with));
    };
    t.event = "SubmissionEnded";
    t.words("/outcome", SUBMITTED, VERDICTS, move |h, w| {
        given(h, verdict(w, "so it is".into()))
    });
    const REPLACED: Base = Base {
        launch: fresh,
        turns: &[submits, submits_again],
    };
    t.turn("/outcome", word("no_record"), REPLACED, |h| {
        h.submission.earlier.clear();
        h.asks.push(CallerAsk::NoRecord(1));
    });
    t.turn("/base_revision", Empty, SUBMITTED, move |h| {
        given(h, verdict("failed", "no".into()))
    });
    t.turn("/base_revision", Given, SUBMITTED, move |h| {
        given(h, verdict("conflict", "no".into()))
    });
    t.turn("/landed_revision", Empty, SUBMITTED, move |h| {
        given(h, verdict("failed", "no".into()))
    });
    t.turn("/landed_revision", Given, SUBMITTED, move |h| {
        given(h, verdict("landed", String::new()))
    });
    t.turn("/merge_queue_message", Empty, SUBMITTED, move |h| {
        given(h, Verdict::Withdrawn)
    });
    t.text("/merge_queue_message", SUBMITTED, move |h, s| {
        given(h, verdict("failed", s))
    });
    t.turn("/conflicting_paths_file", Empty, SUBMITTED, move |h| {
        given(h, verdict("failed", "no".into()))
    });
    t.turn("/conflicting_paths_file", Given, SUBMITTED, move |h| {
        given(h, verdict("conflict", "no".into()))
    });
    t.turn("/conflicting_submissions", Empty, SUBMITTED, move |h| {
        given(h, verdict("failed", "no".into()))
    });
    t.list("/conflicting_submissions", SUBMITTED, move |h, count| {
        conflicts(h, entries(count))
    });
    t.text("/conflicting_submissions/*/id", SUBMITTED, move |h, s| {
        conflicts(h, entry(s, "b".into()))
    });
    t.turn(
        "/conflicting_submissions/*/branch",
        Empty,
        SUBMITTED,
        move |h| conflicts(h, entry("e".into(), String::new())),
    );
    t.text(
        "/conflicting_submissions/*/branch",
        SUBMITTED,
        move |h, s| conflicts(h, entry("e".into(), s)),
    );

    t.event = "BaseMergeQueued";
    let taken = |h: &mut HeldState, set: &dyn Fn(&mut TakeHeld)| {
        takes(h);
        set(&mut h.take);
    };
    t.turn("/merge_queue_number", Empty, FRESH, move |h| {
        taken(h, &|of| of.id = None)
    });
    t.text("/merge_queue_number", FRESH, move |h, s| {
        taken(h, &|of| of.id = Some(s.clone()))
    });
    t.turn("/queue_request_id", Empty, FRESH, takes);
    t.text("/queue_request_id", FRESH, move |h, s| {
        taken(h, &|of| of.request = Some(s.clone()))
    });
    t.turn("/previous_merge_queue_number", Empty, FRESH, takes);
    t.text("/previous_merge_queue_number", FRESH, move |h, s| {
        taken(h, &|of| of.before = Some(s.clone()))
    });
    t.turn("/base_revision", Empty, FRESH, takes);
    t.turn("/base_revision", Given, FRESH, move |h| {
        taken(h, &|of| of.revision = Some(commit(2)))
    });
    t.event = "BaseMergeEnded";
    let took = |h: &mut HeldState, verdict: Verdict| h.take.verdict = Some(verdict);
    let clashes = move |h: &mut HeldState, with: Vec<Contester>| {
        took(h, verdict("conflict", "they conflict".into()));
        h.contested = Some(ContestedHeld {
            cause: FixCause::TakeConflicted {
                submission: "t1".into(),
            },
            ..contested(with)
        });
    };
    t.words("/outcome", TAKEN, VERDICTS, move |h, w| {
        took(h, verdict(w, "so it is".into()))
    });
    t.turn("/outcome", word("no_record"), TAKEN, move |h| {
        took(
            h,
            Verdict::Refused {
                reason: flume_core::TAKE_GONE.into(),
            },
        )
    });
    t.turn("/base_revision", Empty, TAKEN, move |h| {
        took(h, Verdict::Withdrawn)
    });
    t.turn("/base_revision", Given, TAKEN, move |h| {
        took(h, verdict("landed", String::new()));
        h.take.revision = Some(commit(2));
    });
    t.turn("/landed_revision", Empty, TAKEN, move |h| {
        took(h, Verdict::Withdrawn)
    });
    t.turn("/landed_revision", Given, TAKEN, move |h| {
        took(h, verdict("landed", String::new()))
    });
    t.turn("/merge_queue_message", Empty, TAKEN, move |h| {
        took(h, Verdict::Withdrawn)
    });
    t.text("/merge_queue_message", TAKEN, move |h, s| {
        took(h, verdict("failed", s))
    });
    t.turn("/conflicting_paths_file", Empty, TAKEN, move |h| {
        took(h, Verdict::Withdrawn)
    });
    t.turn("/conflicting_paths_file", Given, TAKEN, move |h| {
        took(h, verdict("conflict", "no".into()))
    });
    t.turn("/conflicting_submissions", Empty, TAKEN, move |h| {
        took(h, Verdict::Withdrawn)
    });
    t.list("/conflicting_submissions", TAKEN, move |h, count| {
        clashes(h, entries(count))
    });
    t.text("/conflicting_submissions/*/id", TAKEN, move |h, s| {
        clashes(h, entry(s, "b".into()))
    });
    t.turn(
        "/conflicting_submissions/*/branch",
        Empty,
        TAKEN,
        move |h| clashes(h, entry("e".into(), String::new())),
    );
    t.text("/conflicting_submissions/*/branch", TAKEN, move |h, s| {
        clashes(h, entry("e".into(), s))
    });
    t.turn("/branch_head", Empty, TAKEN, move |h| {
        took(h, Verdict::Withdrawn)
    });
    t.turn("/branch_head", Given, TAKEN, move |h| {
        took(h, verdict("failed", "no".into()));
        h.take.head = Some(commit(8));
    });

    t.event = "MergeForecastChanged";
    let clear = |h: &mut HeldState| {
        h.forecast = Some(ForecastHeld {
            at: now(),
            forecast: Forecast::Clear {
                head: commit(1),
                onto: commit(2),
            },
        });
    };
    let forecast =
        |h: &mut HeldState, files: Vec<String>, words: String, entries: Vec<Contester>| {
            let with = entries.iter().map(Contester::named).collect();
            let forecast = Forecast::Conflict {
                head: commit(1),
                onto: commit(2),
                files,
                with,
                words,
                entries,
            };
            h.forecast = Some(ForecastHeld {
                at: now(),
                forecast,
            });
        };
    t.turn("/forecast", word("clear"), FRESH, clear);
    t.turn("/forecast", word("conflict"), FRESH, move |h| {
        forecast(h, vec![], "no".into(), vec![])
    });
    t.turn("/conflicting_paths_file", Empty, FRESH, move |h| {
        forecast(h, vec![], "no".into(), vec![])
    });
    t.turn("/conflicting_paths_file", Given, FRESH, move |h| {
        forecast(h, names(2), "no".into(), vec![])
    });
    t.turn("/conflicting_submissions", Empty, FRESH, clear);
    t.list("/conflicting_submissions", FRESH, move |h, count| {
        forecast(h, names(2), "no".into(), entries(count))
    });
    t.text("/conflicting_submissions/*/id", FRESH, move |h, s| {
        forecast(h, vec![], "no".into(), entry(s, "b".into()))
    });
    t.turn(
        "/conflicting_submissions/*/branch",
        Empty,
        FRESH,
        move |h| forecast(h, vec![], "no".into(), entry("e".into(), String::new())),
    );
    t.text("/conflicting_submissions/*/branch", FRESH, move |h, s| {
        forecast(h, vec![], "no".into(), entry("e".into(), s))
    });
    t.turn("/merge_queue_message", Empty, FRESH, clear);
    t.text("/merge_queue_message", FRESH, move |h, s| {
        forecast(h, vec![], s, vec![])
    });

    t.event = "FixLaunched";
    let fix = |h: &mut HeldState, name: String, cause: FixCause| {
        let fix = fix_of(h, name, cause);
        h.fixes.push(fix);
    };
    t.text("/fix_place_name", FRESH, move |h, s| {
        fix(h, s, cause("base_merge_failed", "e1".into()))
    });
    t.words("/fix_cause/kind", FRESH, CAUSES, move |h, w| {
        fix(h, "f".into(), cause(w, "e1".into()))
    });
    for field in ["/fix_cause/branch_head", "/fix_cause/base_revision"] {
        t.turn(field, Empty, FRESH, launches_a_fix);
        t.turn(field, Given, FRESH, move |h| {
            fix(h, "f".into(), cause("forecast", String::new()))
        });
    }
    t.turn("/fix_cause/merge_queue_number", Empty, FRESH, move |h| {
        fix(h, "f".into(), cause("base_merge_failed", String::new()))
    });
    t.text("/fix_cause/merge_queue_number", FRESH, move |h, s| {
        fix(h, "f".into(), cause("base_merge_failed", s))
    });
    t.turn("/base_revision", Empty, FRESH, |h| {
        launches_a_fix(h);
        h.fixes[0].onto = None;
    });
    t.turn("/base_revision", Given, FRESH, launches_a_fix);
    t.event = "FixEnded";
    const FIXED: Base = Base {
        launch: fresh,
        turns: &[launches_a_fix],
    };
    let landed = |h: &mut HeldState| h.fixes[0].ended = FixEnded::Landed { commit: commit(6) };
    let dropped = |h: &mut HeldState| h.fixes[0].ended = FixEnded::Dropped;
    t.turn("/outcome", word("landed"), FIXED, landed);
    t.turn("/outcome", word("dropped"), FIXED, dropped);
    t.turn("/outcome", word("refused"), FIXED, |h| {
        h.fixes[0].ended = FixEnded::Refused {
            reason: "no".into(),
        }
    });
    t.turn("/landed_revision", Empty, FIXED, dropped);
    t.turn("/landed_revision", Given, FIXED, landed);
    t.turn("/reason", Empty, FIXED, dropped);
    t.text("/reason", FIXED, |h, s| {
        h.fixes[0].ended = FixEnded::Refused { reason: s }
    });
}

/// An amendment of one claim that follows none, by the id that `digit` makes.
fn amendment(digit: &str) -> Amendment {
    Amendment {
        id: digit.repeat(32),
        follows: None,
        made_by: None,
        claims: vec![AmendedClaim {
            claim: "a-lock-is-one-files@5ae0c91b7d24".into(),
            replaces: "a-lock-is-one-files@4f0d6b7c8a91".into(),
        }],
        words: "Lock the file.".into(),
        change: "Take the lock on the file.".into(),
    }
}

/// Amends the place with each of `given`, by the door of flume's command and
/// of the cloud alike. What is kept must read back whole from the events.
fn amends(real: &RealStores, place: &PlaceId, given: &[Amendment]) -> Result<(), String> {
    let mut kept = vec![];
    for of in given {
        let told = real.engine().amend(place, of);
        let told = told.map_err(|why| why.words().to_string())?;
        if matches!(told.answer, AmendmentAnswer::Kept { .. }) {
            kept.push(of.clone());
        }
    }
    let held = real.restarted().held(place).ok_or("no place")?.state;
    let read: Vec<_> = held.amendments.into_iter().map(|of| of.amendment).collect();
    match read == kept {
        true => Ok(()),
        false => Err("its events alone say other amendments".into()),
    }
}

fn amendments(t: &mut Table) {
    use Says::{Empty, Given};
    t.event = "AmendmentKept";
    // Each on a place of its own, which the amendments of no other case reach.
    fn amended(t: &mut Table, field: &'static str, says: Says, given: Vec<Amendment>) {
        let act = move |real: &RealStores, place: &PlaceId| amends(real, place, &given);
        t.act(field, says, act).launched = Some(Box::new(|_| {}));
    }
    let follows = Amendment {
        follows: Some(amendment("a").id),
        ..amendment("b")
    };
    let made = Amendment {
        made_by: Some("c".repeat(32)),
        ..amendment("a")
    };
    amended(t, "/amendment/follows", Empty, vec![amendment("a")]);
    amended(
        t,
        "/amendment/follows",
        Given,
        vec![amendment("a"), follows],
    );
    amended(t, "/amendment/made_by", Empty, vec![amendment("a")]);
    amended(t, "/amendment/made_by", Given, vec![made]);
    type Sets = fn(&mut Amendment, String);
    let texts: [(&'static str, Sets); 2] = [
        ("/amendment/words", |of, s| of.words = s),
        ("/amendment/change", |of, s| of.change = s),
    ];
    for (field, set) in texts {
        for (says, words, _) in t.texts(field) {
            let mut given = amendment("a");
            set(&mut given, words);
            amended(t, field, says, vec![given]);
        }
    }
    let versions: [(&'static str, Sets); 2] = [
        ("/amendment/claims/*/claim", |of, s| of.claims[0].claim = s),
        ("/amendment/claims/*/replaces", |of, s| {
            of.claims[0].replaces = s
        }),
    ];
    for (field, set) in versions {
        // A claim's version ends its name.
        const VERSION: &str = "@5ae0c91b7d24";
        let sized = t.sizes(field).into_iter();
        let sized = sized.map(|(says, size)| (says, "n".repeat(size - VERSION.len()) + VERSION));
        let shaped = shapes().map(|(what, text)| (Says::Shaped(what), text));
        for (says, text) in sized.chain(shaped) {
            let mut given = amendment("a");
            set(&mut given, text);
            amended(t, field, says, vec![given]);
        }
    }

    t.event = "AmendmentReceived";
    const AMENDED: Base = Base {
        launch: begun,
        turns: &[|h| {
            h.amendments.push(AmendmentHeld {
                amendment: amendment("a"),
                kept_at: now(),
                queued: false,
                receipts: vec![],
            })
        }],
    };
    t.words("/by", AMENDED, &["message", "prompt"], |h, w| {
        let receipt = AmendmentReceipt {
            stage: stage(h).name.clone(),
            start: 1,
            by: of(w),
            at: now(),
        };
        h.amendments[0].receipts.push(receipt);
    });
}

/// The events of the computer's own store that are of a place.
fn of_the_computer(t: &mut Table) {
    use Says::{Empty, Given, Written};
    let word = |word: &str| Says::Word(word.into());
    t.event = "PlaceRegistered";
    t.launch_text("/path", FRESH, |h, s| h.place.id = PlaceId::new(s));
    t.launch_text("/repository_path", FRESH, |h, s| h.place.repository = s);
    t.launch_text("/location_path", FRESH, |h, s| h.place.location = s);
    t.event = "PlaceUnregistered";
    t.act("", Written, |real, place| {
        joined(real).remove(place, &writes(real))
    })
    .ends = true;
    t.event = "CheckoutRegistered";
    let one = at(|h| {
        fresh(h);
        with_a_checkout(h);
    });
    t.launch_text("/repository_path", one, |h, s| {
        h.place.checkouts[0].repository = s
    });
    t.launch_text("/folder_path", one, |h, s| {
        let within = h.place.location.len() + 1;
        h.place.checkouts[0].folder = s[within..].to_string();
    });
    t.event = "CluesShown";
    t.turn("", Written, BEGUN, |h| {
        h.shown = some("code · begun; working; 1")
    });
    t.event = "TerminalUsed";
    t.turn("", Written, BEGUN, |h| {
        h.terminals.push(ProfileHeld {
            profile: "rex".into(),
            from: NamedBy::Neither,
        })
    });

    t.event = "AgentRegistered";
    t.launch("/terminal", Empty, BEGUN, |h| {
        start(h).terminal = None;
        h.terminals.clear();
    });
    t.turn("/printed_file", Empty, BEGUN, |h| {
        start(h).secret = Secret("a new secret".into())
    });
    t.turn("/printed_file", Given, BEGUN, |h| {
        start(h).printed = some("open it by hand")
    });
    t.event = "AgentRecordFound";
    t.launch_text("/record_path", BEGUN, |h, s| start(h).record = Some(s));
    t.event = "SessionNamed";
    t.turn("", Written, at(unopened), |h| start(h).named = true);

    t.event = "AgentRead";
    type Part = fn(&mut StartHeld);
    let parts: [(&'static str, Part); 8] = [
        ("/quiet_since_at", |of| of.first_quiet = Some(now())),
        ("/asking_since_at", |of| of.asking_since = Some(now())),
        ("/waiting_since_at", |of| {
            of.waiting_read = Some(WaitingRead {
                since: now(),
                at: now(),
            })
        }),
        ("/unread_since_at", |of| of.unread_since = Some(now())),
        ("/own_work_since_at", |of| of.own_work_since = Some(now())),
        ("/unanswered_since_at", |of| {
            of.unanswered = some("it hangs")
        }),
        ("/outlives_since_at", |of| of.outlives_since = Some(now())),
        ("/ended_quiet_at", |of| of.ended_quiet_at = Some(now())),
    ];
    for (n, (field, set)) in parts.into_iter().enumerate() {
        let other = parts[(n + 1) % parts.len()].1;
        t.turn(field, Given, BEGUN, move |h| set(start(h)));
        t.turn(field, Empty, BEGUN, move |h| other(start(h)));
    }
    let exits = |h: &mut HeldState, exit: Exit| {
        start(h).observed = Some(Observed {
            observation: Observation::Exited { exit },
            at: now(),
        });
    };
    t.turn("/exited", Empty, BEGUN, |h| {
        start(h).asking_since = Some(now())
    });
    t.turn("/exited", Given, BEGUN, move |h| exits(h, Exit::Ended));
    t.turn("/exited/code", Empty, BEGUN, move |h| exits(h, Exit::Gone));
    t.turn("/exited/code", Given, BEGUN, move |h| {
        exits(h, Exit::Code { code: 137 })
    });
    t.turn("/exited/signal", Empty, BEGUN, move |h| {
        exits(h, Exit::Gone)
    });
    for (name, exit) in [
        ("code", Exit::Code { code: 0 }),
        ("ended", Exit::Ended),
        ("gone", Exit::Gone),
        ("lapsed", Exit::Lapsed),
        ("never_opened", Exit::NeverOpened),
        ("never_renewed", Exit::NeverRenewed),
        ("rebooted", Exit::Rebooted),
    ] {
        t.turn("/exited/kind", word(name), BEGUN, move |h| {
            exits(h, exit.clone())
        });
    }

    t.event = "StageOrdered";
    t.text_of_launch("/stage", FRESH, renamed, waits_for_room);
    t.event = "ConversationProcessesRead";
    t.text_of_launch("/stage", FRESH, renamed, waits_for_room);
    let waits = |h: &mut HeldState, live: usize, unread: Option<String>| {
        waits_for_room(h);
        let room = stage(h).room.as_mut().expect("the wait");
        room.live = (0..live)
            .map(|n| LiveProcess {
                pid: n as u32 + 1,
                started: 900,
            })
            .collect();
        room.live_unread = unread;
    };
    t.turn("/processes", Empty, FRESH, move |h| waits(h, 0, None));
    t.list("/processes", FRESH, move |h, count| waits(h, count, None));
    t.turn("/unread_words", Empty, FRESH, move |h| waits(h, 0, None));
    t.text("/unread_words", FRESH, move |h, s| waits(h, 0, Some(s)));

    t.event = "ProcessTrackingStarted";
    let holds = |h: &mut HeldState, scope: Option<String>, unscoped: Option<String>| {
        let mut hold = h.start_holds.first().cloned().unwrap_or_else(|| {
            let start = start(h);
            HoldHeld {
                identity: start.identity.clone(),
                secret: start.secret.clone(),
                scope: None,
                unscoped: None,
                ended_at: None,
            }
        });
        (hold.scope, hold.unscoped, hold.ended_at) = (scope, unscoped, None);
        h.start_holds = vec![hold];
    };
    t.launch("/scope", Empty, BEGUN, move |h| holds(h, None, None));
    t.launch_text("/scope", BEGUN, move |h, s| holds(h, Some(s), None));
    t.launch("/unscoped_words", Empty, BEGUN, move |h| {
        holds(h, None, None)
    });
    t.launch_text("/unscoped_words", BEGUN, move |h, s| {
        holds(h, None, Some(s))
    });
    t.event = "ProcessTrackingEnded";
    let over = t.turn("", Written, BEGUN, |h| {
        h.start_holds[0].ended_at = Some(now())
    });
    over.launched = Some(Box::new(move |h| holds(h, None, None)));

    t.event = "ScreenRead";
    t.turn("/end", Given, SHORT, |h| {
        h.stages[0].end.as_mut().expect("an end").screen = some("a screen")
    });
    t.event = "AgentLeft";
    t.turn("/end", Given, SHORT, |h| {
        h.stages[0].end.as_mut().expect("an end").left_in_pane = true
    });
}

// The computer's own documents, each by the writer of documents.

/// The places and documents of the stores, by their own writer.
pub fn joined(real: &RealStores) -> Joined {
    let host = real.world.host.clone();
    let clock = Arc::new(move || (host.now(), "a-test".to_string(), None));
    let store = real.world.store.files.clone();
    Joined::new(store, real.opened.clone(), Arc::new(|_, _| None), clock)
        .with_states(real.states.clone())
}

pub fn writes(real: &RealStores) -> Writes {
    Writes {
        now: real.world.host.now(),
        cause: "a-test".into(),
        random: real.world.host.secret().0,
        known: Known::default(),
        with: vec![],
    }
}

/// A document as its events hold it, which `computer.rs`, `unsaid`, tells:
/// its words as the event shows them.
fn cut(document: &HostDocument) -> serde_json::Value {
    fn within(value: &mut serde_json::Value) {
        match value {
            serde_json::Value::String(words) => {
                *words = flume_core::machine::words::clean(words, &Known::default()).words
            }
            serde_json::Value::Array(items) => items.iter_mut().for_each(within),
            serde_json::Value::Object(parts) => parts.values_mut().for_each(within),
            _ => {}
        }
    }
    let mut json = serde_json::to_value(document).expect("its JSON");
    within(&mut json);
    // The event names the program of the agent that reported a reading.
    if let Some(agent) = json.pointer_mut("/reading/agent") {
        agent.take();
    }
    json
}

/// Has `change` make the next document under `key`, and reads it back from
/// its events alone.
fn wrote(
    real: &RealStores,
    key: &HostKey,
    change: impl FnOnce(Option<HostDocument>) -> Option<HostDocument>,
) -> Result<(), String> {
    let joined = joined(real);
    let was = joined.read_host_or_why(key)?;
    let at = was.as_ref().map(|was| was.version);
    let next = change(was.map(|was| was.document));
    match joined.write_host_or_why(key, at, next.as_ref())? {
        Written::Written { .. } => {}
        Written::Moved => return Err("the document moved".into()),
    }
    let read = joined.with_states(Arc::default()).read_host_or_why(key)?;
    let read = read.map(|read| cut(&read.document));
    let next = next.as_ref().map(cut);
    match read == next {
        true => Ok(()),
        false => Err(format!("its events alone say {read:?} of {next:?}")),
    }
}

fn documents(t: &mut Table) {
    use Says::{Empty, Given, Written};
    t.event = "AccountSpent";
    let spends_by = |real: &RealStores,
                     unread: bool,
                     pool: String,
                     account: String,
                     words: Option<String>,
                     window: Option<String>| {
        let at = real.world.host.now();
        wrote(real, &HostKey::Account { pool, account }, |_| {
            let spent = AccountSpent {
                until: LATER,
                words: words.clone(),
                recorded_at: at,
                unread,
                again: false,
                window: window.clone(),
            };
            Some(HostDocument::Account(AccountDocument {
                spent: Some(spent),
                reading: None,
            }))
        })
    };
    let spends = move |real: &RealStores, pool, account, words, window| {
        spends_by(real, false, pool, account, words, window)
    };
    for (source, unread, window) in [
        ("guess", true, None),
        ("usage_reading", false, some("5h")),
        ("program", false, None),
    ] {
        t.act(
            "/reset_source",
            Says::Word(source.into()),
            move |real, _| spends_by(real, unread, "p".into(), own(), None, window.clone()),
        );
    }
    t.act_text("/pool", move |real, _, s| {
        spends(real, s, own(), None, None)
    });
    t.act_text("/account", move |real, _, s| {
        spends(real, own(), s, None, None)
    });
    t.act("/words", Empty, move |real, _| {
        spends(real, "p".into(), own(), None, None)
    });
    t.act_text("/words", move |real, _, s| {
        spends(real, "p".into(), own(), Some(s), None)
    });
    t.act("/window", Empty, move |real, _| {
        spends(real, "p".into(), own(), None, None)
    });
    t.act_text("/window", move |real, _, s| {
        spends(real, "p".into(), own(), None, Some(s))
    });

    t.event = "AccountRead";
    let reads = |real: &RealStores,
                 place: &PlaceId,
                 pool: String,
                 account: String,
                 session: Option<String>,
                 windows: Vec<UsageWindow>| {
        let held = real.engine().held(place).ok_or("no place")?.state;
        let agent = held.stages[0]
            .start
            .as_ref()
            .ok_or("no start")?
            .identity
            .to_string();
        let taken_at = real.world.host.now();
        wrote(real, &HostKey::Account { pool, account }, |_| {
            let reading = AccountReading {
                taken_at,
                agent: agent.clone(),
                session,
                windows,
            };
            Some(HostDocument::Account(AccountDocument {
                spent: None,
                reading: Some(reading),
            }))
        })
        .map_err(|why| why.replace(&agent, "the agent"))
    };
    let window = |name: String, resets_at: Option<Seconds>| UsageWindow {
        name,
        used: 4200,
        resets_at,
    };
    t.act_text("/pool", move |real, place, s| {
        reads(real, place, s, own(), None, vec![])
    });
    t.act_text("/account", move |real, place, s| {
        reads(real, place, own(), s, None, vec![])
    });
    t.act("/session", Empty, move |real, place| {
        reads(real, place, "p".into(), own(), None, vec![])
    });
    t.act_text("/session", move |real, place, s| {
        reads(real, place, "p".into(), own(), Some(s), vec![])
    });
    t.act("/windows", Empty, move |real, place| {
        reads(real, place, "p".into(), own(), None, vec![])
    });
    for (says, count) in t.counts("/windows") {
        t.act("/windows", says, move |real, place| {
            let windows = names(count)
                .into_iter()
                .map(|name| window(name, None))
                .collect();
            reads(real, place, "p".into(), own(), None, windows)
        });
    }
    t.act_text("/windows/*/name", move |real, place, s| {
        reads(real, place, "p".into(), own(), None, vec![window(s, None)])
    });
    t.act("/windows/*/resets_at", Empty, move |real, place| {
        reads(
            real,
            place,
            "p".into(),
            own(),
            None,
            vec![window("w".into(), None)],
        )
    });
    t.act("/windows/*/resets_at", Given, move |real, place| {
        reads(
            real,
            place,
            "p".into(),
            own(),
            None,
            vec![window("w".into(), Some(LATER))],
        )
    });
    for (says, size) in t.sizes("/program") {
        let program = t.forms.text("AccountRead", "/program", size);
        t.act("/program", says, move |real, place| {
            reads(real, place, "p".into(), own(), None, vec![])
        })
        .launched = Some(Box::new(move |h| start(h).program.clone_from(&program)));
    }

    t.event = "WatchStarted";
    let watches = |real: &RealStores, by: Option<String>, ended: bool| {
        let now = real.world.host.now();
        wrote(real, &HostKey::Watch, |_| {
            Some(HostDocument::Watch(Watched {
                began: now,
                bound: 60,
                by,
                ended: ended.then_some(now),
                own: true,
            }))
        })
    };
    t.act("/by", Empty, move |real, _| watches(real, None, false));
    t.event = "WatchFinished";
    t.act("", Written, move |real, _| watches(real, None, true));

    let notes = |real: &RealStores, drive: String, change: &dyn Fn(&mut DriveNotes)| {
        wrote(real, &HostKey::Notes { drive }, |was| {
            let mut notes = match was {
                Some(HostDocument::Notes(notes)) => notes,
                _ => DriveNotes::default(),
            };
            change(&mut notes);
            Some(HostDocument::Notes(notes))
        })
    };
    t.event = "NotesRead";
    let read = move |real: &RealStores,
                     drive: String,
                     profile: String,
                     position: Option<u64>,
                     unread: Option<String>| {
        let read_at = real.world.host.now();
        notes(real, drive, &|of| {
            drop(of.reads.insert(
                profile.clone(),
                NotesRead {
                    position,
                    unread: unread.clone(),
                    read_at,
                },
            ))
        })
    };
    t.act_text("/profile", move |real, _, s| {
        read(real, own(), s, None, None)
    });
    t.act("/position", Empty, move |real, _| {
        read(real, own(), "boom".into(), None, None)
    });
    t.act("/position", Given, move |real, _| {
        read(real, own(), "boom".into(), Some(5), None)
    });
    t.act("/unread_words", Empty, move |real, _| {
        read(real, own(), "boom".into(), Some(5), None)
    });
    t.act_text("/unread_words", move |real, _, s| {
        read(real, own(), "boom".into(), None, Some(s))
    });

    let owed = |person: String, origin: String, name: String| NotesLaunch {
        entry: 5,
        person,
        at: 900,
        origin,
        name,
        notes: vec![],
        refused: None,
    };
    t.event = "NotesLaunchOwed";
    t.act_text("/origin", move |real, _, s| {
        notes(real, own(), &|of| {
            of.launches.push(owed("p".into(), s.clone(), "n".into()))
        })
    });
    t.act_text("/name", move |real, _, s| {
        notes(real, own(), &|of| {
            of.launches.push(owed("p".into(), "o".into(), s.clone()))
        })
    });
    t.act_text("/person", move |real, _, s| {
        notes(real, own(), &|of| {
            of.launches.push(owed(s.clone(), "o".into(), "n".into()))
        })
    });
    t.event = "NotesLaunchEnded";
    let ends = move |real: &RealStores, drive: String, of: NotesLaunch, refused: Option<String>| {
        notes(real, drive.clone(), &|notes| {
            notes.launches.push(of.clone())
        })?;
        notes(real, drive, &|notes| match &refused {
            None => notes.launches.clear(),
            Some(_) => notes.launches[0].refused.clone_from(&refused),
        })
    };
    t.act_text("/name", move |real, _, s| {
        ends(real, own(), owed("p".into(), "o".into(), s), None)
    });
    t.act_text("/origin", move |real, _, s| {
        ends(real, own(), owed("p".into(), s, "n".into()), None)
    });
    t.act("/refused_words", Empty, move |real, _| {
        ends(real, own(), owed("p".into(), "o".into(), "n".into()), None)
    });
    t.act_text("/refused_words", move |real, _, s| {
        ends(
            real,
            own(),
            owed("p".into(), "o".into(), "n".into()),
            Some(s),
        )
    });

    t.event = "OriginAdded";
    let origin =
        move |real: &RealStores, drive: String, name: String, set: &dyn Fn(&mut OriginKept)| {
            let mut kept = OriginKept {
                profile: "boom".into(),
                repository: "/repositories/acme".into(),
                address: some("acme/acme"),
                place: PlaceId::new("/places/change--one"),
                source: "acme".into(),
                kind: "acme/change@1".into(),
                declaration: None,
                name: "one".into(),
                stem: "one".into(),
                base: "main".into(),
                priority: 0,
                recipients: vec!["ops".into()],
                intent: None,
                launched_at: real.world.host.now(),
            };
            set(&mut kept);
            notes(real, drive, &|of| {
                drop(of.origins.insert(name.clone(), kept.clone()))
            })
        };
    t.act_text("/origin", move |real, _, s| origin(real, own(), s, &|_| {}));
    type Text = fn(&mut OriginKept, String);
    let texts: [(&'static str, Text); 11] = [
        ("/profile", |of, s| of.profile = s),
        ("/address", |of, s| of.address = Some(s)),
        ("/repository_path", |of, s| of.repository = s),
        ("/place_path", |of, s| of.place = PlaceId::new(s)),
        ("/kind", |of, s| of.kind = s),
        ("/source", |of, s| of.source = s),
        ("/launched_name", |of, s| of.name = s),
        ("/stem", |of, s| of.stem = s),
        ("/base", |of, s| of.base = s),
        ("/recipients/*", |of, s| of.recipients = vec![s]),
        ("/intent", |of, s| of.intent = Some(s)),
    ];
    for (field, set) in texts {
        t.act_text(field, move |real, _, s| {
            origin(real, own(), "o".into(), &|of| set(of, s.clone()))
        });
    }
    t.act("/address", Empty, move |real, _| {
        origin(real, own(), "o".into(), &|of| of.address = None)
    });
    t.act("/intent", Empty, move |real, _| {
        origin(real, own(), "o".into(), &|_| {})
    });
    t.act("/declaration_file", Empty, move |real, _| {
        origin(real, own(), "o".into(), &|_| {})
    });
    t.act("/declaration_file", Given, move |real, _| {
        origin(real, own(), "o".into(), &|of| {
            of.declaration = some("/a/flume.toml")
        })
    });
    t.act("/recipients", Empty, move |real, _| {
        origin(real, own(), "o".into(), &|of| of.recipients.clear())
    });
    for (says, count) in t.sizes("/recipients") {
        t.act("/recipients", says, move |real, _| {
            origin(real, own(), "o".into(), &|of| of.recipients = names(count))
        });
    }

    let controls = |real: &RealStores, drive: String, stream: String, did: &'static str| {
        let at = real.world.host.now();
        let key = HostKey::Controls {
            drive: drive.clone(),
        };
        let control = |held: &mut DriveControls, act: &str, id: &str| {
            use flume_core::machine::computer::{control_words, StreamAct};
            let marks = held.streams.entry(stream.clone()).or_default();
            let mark = Some(ControlMark {
                control: id.into(),
                at,
            });
            let done = match act {
                "pause" => StreamAct::Pause,
                "drain" => StreamAct::Drain,
                _ => StreamAct::Resume,
            };
            let words = control_words(done, &drive, &stream, marks);
            match act {
                "pause" => marks.paused = mark,
                "drain" => marks.draining = mark,
                _ => drop(held.streams.remove(&stream)),
            }
            held.done.push(ControlDone {
                id: id.into(),
                words,
            });
        };
        let mut held = DriveControls::default();
        if did == "resume" {
            control(&mut held, "pause", "ctl-0");
            wrote(real, &key, |_| Some(HostDocument::Controls(held.clone())))?;
        }
        control(&mut held, did, "ctl-1");
        wrote(real, &key, |_| Some(HostDocument::Controls(held)))
    };
    for (event, did) in [
        ("StreamPaused", "pause"),
        ("StreamDrained", "drain"),
        ("StreamResumed", "resume"),
    ] {
        t.event = event;
        t.act_text("/stream", move |real, _, s| controls(real, own(), s, did));
    }

    let keeps = |real: &RealStores,
                 repository: String,
                 branch: String,
                 set: &dyn Fn(&mut KeptBranch),
                 releases: bool| {
        let mut kept = KeptBranch {
            kind: "change".into(),
            name: "one".into(),
            head: commit(1),
            kept_at: real.world.host.now(),
        };
        set(&mut kept);
        let key = HostKey::Kept { repository, branch };
        wrote(real, &key, |_| Some(HostDocument::Kept(kept.clone())))?;
        match releases {
            true => wrote(real, &key, |_| None),
            false => Ok(()),
        }
    };
    let repository = || "/repositories/acme".to_string();
    t.event = "BranchKept";
    t.act_text("/repository_path", move |real, _, s| {
        keeps(real, s, "b".into(), &|_| {}, false)
    });
    t.act_text("/branch", move |real, _, s| {
        keeps(real, repository(), s, &|_| {}, false)
    });
    t.act_text("/kind", move |real, _, s| {
        keeps(
            real,
            repository(),
            own(),
            &|of| of.kind.clone_from(&s),
            false,
        )
    });
    t.act_text("/name", move |real, _, s| {
        keeps(
            real,
            repository(),
            own(),
            &|of| of.name.clone_from(&s),
            false,
        )
    });
    t.event = "BranchReleased";
    t.act_text("/repository_path", move |real, _, s| {
        keeps(real, s, "c".into(), &|_| {}, true)
    });
    t.act_text("/branch", move |real, _, s| {
        keeps(real, repository(), format!("{}r", &s[1..]), &|_| {}, true)
    });

    let records = |real: &RealStores, terminal: &str| {
        let host = real.world.host.clone();
        let clock = Arc::new(move || (host.now(), "a-test".to_string(), None));
        let store = real.world.store.files.clone();
        flume_core::machine::terminals::Terminals::new(real.opened.clone(), store, clock)
            .of(terminal)
    };
    let kept = move |real: &RealStores, terminal: &str, key: &str, removes: bool| {
        records(real, terminal).put(key, "a record")?;
        if records(real, terminal).get(key)?.as_deref() != Some("a record") {
            return Err("its record is not read back".into());
        }
        match removes {
            true => records(real, terminal).remove(key),
            false => Ok(()),
        }
    };
    for (event, removes) in [
        ("TerminalRecordChanged", false),
        ("TerminalRecordRemoved", true),
    ] {
        t.event = event;
        t.act_text("/key", move |real, _, s| {
            kept(
                real,
                "t",
                &format!("{}{}", &s[1..], if removes { "r" } else { "c" }),
                removes,
            )
        });
    }

    t.event = "RepositoriesChanged";
    let gives = |real: &RealStores, drive: String, repositories: Vec<String>| {
        let held = BTreeMap::from([(drive, repositories)]);
        flume::host::repositories::Repositories::over(real.host.clone())
            .0
            .give(held)
    };
    t.act("/repositories", Empty, move |real, _| {
        gives(real, own(), vec!["acme/acme".into()])?;
        gives(real, own(), vec![])
    });
    for (says, count) in t.sizes("/repositories") {
        t.act("/repositories", says, move |real, _| {
            gives(
                real,
                own(),
                names(count)
                    .into_iter()
                    .map(|name| format!("acme/{name}"))
                    .collect(),
            )
        });
    }
}
