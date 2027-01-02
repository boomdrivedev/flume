//! A place's state, built from its events and nothing else
//! (each-place-is-a-state-machine-built-from-its-events). One function,
//! [`PlaceState::apply`], takes each event of the place in the order of its
//! store. The drive's events come first, then those of the host's own store,
//! which say what is so on this computer alone.
//!
//! An event names each long text, and what only this computer reads, by the
//! fingerprint of a material ([`super::materials`]). `Files` gives a
//! material's text. On another computer it gives none, and the state then
//! holds what the events themselves say.

use super::asks::runs::{
    ended_by_word, give_word, says_it_owes_nothing, waits_for_word, word_lapses,
};
use super::files::{
    Declaration, EntryBefore, Hibernates, KindFile, Passed, ResumeFile, Sending, Sent,
    SettingsFile, StartFile,
};
use crate::amendments::runs_no_agent;
use flume_events::{host, v10, Event};
use flume_seams::*;
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

/// What stands in a statechart's state, as the family's engine reads it of the
/// statechart and its template.
pub struct StandingRead {
    pub decisions: Vec<DecisionHeld>,
    /// Whether its run is over.
    pub over: bool,
    /// The manual stages at work whose pass ends their region
    /// ([`ChartHeld::last`]).
    pub last: Vec<String>,
}

/// What a place's state is built with beside its events.
pub trait Reads {
    /// The text of a material by its fingerprint, none where this computer
    /// has none.
    fn file(&self, fingerprint: &str) -> Option<String>;

    /// What stands in `chart`, a place's of the kind `kind`
    /// (flume-runs-a-statechart-kind-on-the-familys-engine-and-decides-no-transition).
    /// None where they cannot be read.
    fn standing(&self, kind: &Kind, chart: &ChartHeld) -> Option<StandingRead>;
}

pub(crate) type Files<'a> = &'a dyn Reads;

/// One run of a stage: its stage by its index, and its number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    pub stage: usize,
    pub n: u32,
}

/// An act that began and has no end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenAct {
    pub id: String,
    pub kind: String,
    pub stage: Option<String>,
    pub run_id: Option<String>,
    pub limit: Seconds,
    pub cause: String,
    pub at: Seconds,
    /// Whether its event names a file of what it was given, by which a
    /// settle after a restart carries it on.
    pub given: bool,
    /// Whether it hands the start its prompt.
    pub prompt: bool,
}

/// A wait of the place that has not ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenWait {
    pub id: String,
    pub on: String,
    pub stage: Option<String>,
    pub question: Option<String>,
    pub work: Option<Work>,
    pub since: Seconds,
    /// What it waits for, in its own words.
    pub words: Option<String>,
    pub overdue: bool,
    /// Whether it is the place's wait on a move of its caller: on a person,
    /// on the role that its question names, or after a stop. A wait on an
    /// agent's own look names its run.
    pub caller: bool,
    /// Whether it waits on the entries that contest the place's work.
    pub contests: bool,
    /// Whether a base place's fix waits for the places on its branch.
    pub fix_waits: bool,
    /// Whether the place's submission waited on its caller as it began.
    pub blocked: bool,
    /// What the place reports once the wait is past its limit.
    pub reports: Option<EndOf>,
}

/// What a look read of an agent, as `AgentRead` says it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Look {
    pub quiet: Option<Seconds>,
    pub asking: Option<Seconds>,
    pub waiting: Option<Seconds>,
    pub unread: Option<Seconds>,
    pub own_work: Option<Seconds>,
    pub unanswered: Option<Seconds>,
    pub outlives: Option<Seconds>,
    pub ended_quiet: Option<Seconds>,
    pub exited: bool,
}

impl Look {
    /// What `start` holds of the last look at its agent. `was` is the look
    /// before, which says since when an agent gives no answer.
    pub fn of(start: &StartHeld, was: &Look, now: Seconds) -> Look {
        let exited = |of: &Observed| matches!(of.observation, Observation::Exited { .. });
        Look {
            quiet: start.first_quiet,
            asking: start.asking_since,
            waiting: start.waiting_read.as_ref().map(|read| read.since),
            unread: start.unread_since,
            own_work: start.own_work_since,
            unanswered: start
                .unanswered
                .as_ref()
                .map(|_| was.unanswered.unwrap_or(now)),
            outlives: start.outlives_since,
            ended_quiet: start.ended_quiet_at,
            exited: start.observed.as_ref().is_some_and(exited),
        }
    }
}

/// What is answered of a priority that was set.
pub(crate) fn priority_set(name: &str, priority: i64) -> String {
    format!("the place {name}'s priority is {priority} now")
}

/// What is answered of a place's move to another stream.
pub(crate) fn stream_set(name: &str, stream: &str, from: &str) -> String {
    format!(
        "the place {name} runs in the stream {stream} now, moved from {from}: its later agents start in {stream}, and an agent of it that runs stays where it opened"
    )
}

/// Why an agent gave no answer, where flume host has started since it read
/// why.
const UNANSWERED: &str = "its program gave no answer";

/// A question that the place asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    pub id: String,
    pub answered: bool,
}

/// Work that a wait names: a unit of a repository, or a place of flume.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Work {
    pub name: String,
    pub repository: Option<String>,
    pub place: Option<String>,
    pub installation: Option<String>,
    pub channel: Option<String>,
    pub soak_time: Option<String>,
}

/// The place's last setup, as its events say it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum LastSetup {
    #[default]
    None,
    /// Its act has no end. It has the steps that ended.
    Runs { stepped: bool },
    /// It ran to its end, and is on record with each step that it ran.
    Ended,
    /// It ran past its limit, with these words.
    PastLimit(String),
    /// It ended with no word of its steps: nobody was left to say how.
    CutOff,
}

/// A place's state: what flume's checks read, and beside it what its next
/// events must name.
#[derive(Clone, Debug, PartialEq)]
pub struct PlaceState {
    /// The place's id in the stores.
    pub id: String,
    pub held: HeldState,
    /// The launch's lease, which each event of the place names.
    pub lease: Option<LeaseHeld>,
    /// Whether this computer registered the place in its own store.
    pub registered: bool,
    /// Each run by its id.
    pub runs: BTreeMap<String, Run>,
    /// The last look at each run's agent, by the run's id and its resume.
    pub looks: BTreeMap<(String, u32), Look>,
    /// The runs that were told as past their limit.
    pub limits_told: BTreeSet<String>,
    /// What named each terminal at the first start that opened in it, by the
    /// terminal's profile.
    pub terminals_named: BTreeMap<String, NamedBy>,
    /// The number of the newest end of each run, by the run's id.
    pub run_ends: BTreeMap<String, i64>,
    pub acts: Vec<OpenAct>,
    /// The act that made what the place stands on, once it ended done.
    pub made: Option<String>,
    pub setup: LastSetup,
    /// Whether its repository made the place ready, all of it or a part: what
    /// removes it is then its repository's teardown
    /// (flume-removes-a-place-through-its-repositorys-teardown).
    pub made_ready: bool,
    pub waits: Vec<OpenWait>,
    /// The stages of the statechart whose found work or failure its last
    /// transition took, by their paths, until a `WorkSentBack` counts each.
    pub finders: Vec<String>,
    /// The cause of the newest failure of a submission whose words the place
    /// keeps.
    pub failure_cause: Option<String>,
    /// The cause that ended the place's last wait on a landing that the forge
    /// refused: a retry by the same cause goes past that landing.
    pub refusal_cause: Option<String>,
    /// Each question asked, by its key.
    pub questions: BTreeMap<String, Question>,
    pub promotion: String,
    /// How many events of the place both stores hold.
    pub written: u64,
    /// The time of the newest event of the place in its drive's store.
    pub last: Seconds,
    /// Whether the launch ended as refused, with what it made still to
    /// remove.
    pub refused: bool,
    /// The id of the place's repository on this computer, as its starts name
    /// it.
    pub repository: String,
}

/// A launch's lease by its launch and its number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeaseHeld {
    pub launch: String,
    pub number: i64,
}

impl std::ops::Deref for PlaceState {
    type Target = HeldState;

    fn deref(&self) -> &HeldState {
        &self.held
    }
}

/// The time of an event, zero where it reads as none.
pub(crate) fn at(time: &str) -> Seconds {
    rfc3339_read(time).unwrap_or_default()
}

fn at_of(time: &Option<String>) -> Option<Seconds> {
    time.as_deref().and_then(rfc3339_read)
}

fn count(n: i64) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

fn size(n: i64) -> usize {
    usize::try_from(n).unwrap_or(usize::MAX)
}

fn revision(id: &str) -> Revision {
    Revision(id.to_string())
}

fn revision_of(id: &Option<String>) -> Option<Revision> {
    id.as_deref().map(revision)
}

/// Each word that an event has for what the state calls otherwise, the
/// state's first.
const EVENT_WORDS: [(&str, &str); 6] = [
    ("spent", "usage_limit_reached"),
    ("threshold", "usage_threshold_passed"),
    ("full", "agent_limit_reached"),
    ("time", "time_ran_out"),
    ("account_spent", "account_limit_reached"),
    ("round", "claims_review"),
];

/// `word` as one of `T`, in whose type it is a word.
fn worded<T: DeserializeOwned>(word: impl Into<String>) -> Option<T> {
    serde_json::from_value(serde_json::Value::String(word.into())).ok()
}

/// `word`, a word of an event, as the state's type `T` spells it: the events
/// join a word's parts by `_`, and some types of the state by `-`, and some
/// words are other ones ([`EVENT_WORDS`]).
fn word<T: DeserializeOwned>(word: &str) -> Option<T> {
    let own = || EVENT_WORDS.iter().find(|(_, event)| *event == word);
    worded(word)
        .or_else(|| worded(word.replace('_', "-")))
        .or_else(|| worded(word.replace('-', "_")))
        .or_else(|| worded(own()?.0))
}

/// `of`, a word of the state, as the event's type `T` spells it.
pub(super) fn enumed<T: DeserializeOwned>(of: &impl Serialize) -> T {
    let word = spelled(of).replace('-', "_");
    let other = || EVENT_WORDS.iter().find(|(own, _)| *own == word);
    worded(&*word)
        .or_else(|| worded(other()?.1))
        .expect("an event's type has each word of the state's")
}

/// The state's word for `of`, a word that an event's type holds.
fn same<T: DeserializeOwned>(of: &impl Serialize) -> Option<T> {
    match serde_json::to_value(of) {
        Ok(serde_json::Value::String(text)) => word(&text),
        _ => None,
    }
}

/// How `of` is spelled in its event.
pub(super) fn spelled(of: &impl Serialize) -> String {
    match serde_json::to_value(of) {
        Ok(serde_json::Value::String(text)) => text,
        _ => String::new(),
    }
}

/// The whole words that `file` names, else the cleaned `words`.
fn whole(files: Files, words: &str, file: &Option<String>) -> String {
    file.as_deref()
        .and_then(|file| files.file(file))
        .unwrap_or_else(|| words.to_string())
}

pub(crate) fn text(files: Files, of: &v10::Text) -> String {
    whole(files, &of.text, &of.full_text_file)
}

fn text_of(files: Files, of: &v10::TextOrNone) -> Option<String> {
    of.as_ref()
        .map(|of| whole(files, &of.text, &of.full_text_file))
}

/// A material's JSON as `T`.
fn read<T: DeserializeOwned>(files: Files, file: &Option<String>) -> Option<T> {
    file.as_deref()
        .and_then(|file| files.file(file))
        .and_then(|text| serde_json::from_str(&text).ok())
}

fn lines(files: Files, file: &Option<String>) -> Vec<String> {
    read(files, file).unwrap_or_default()
}

fn contesters(entries: &[v10::Entry]) -> Vec<Contester> {
    entries
        .iter()
        .map(|entry| Contester {
            id: entry.id.to_string(),
            from: entry.branch.0.clone().unwrap_or_default(),
        })
        .collect()
}

fn cause_of(cause: &v10::FixCause) -> FixCause {
    let submission = || cause.merge_queue_number.0.clone().unwrap_or_default();
    match cause.kind {
        v10::FixCauseKind::Forecast => FixCause::Forecast {
            head: revision(cause.branch_head.as_deref().unwrap_or_default()),
            onto: revision(cause.base_revision.as_deref().unwrap_or_default()),
        },
        v10::FixCauseKind::SubmissionFailed => FixCause::Failed {
            submission: submission(),
        },
        v10::FixCauseKind::SubmissionConflicted => FixCause::Conflicted {
            submission: submission(),
        },
        v10::FixCauseKind::BaseMergeConflicted => FixCause::TakeConflicted {
            submission: submission(),
        },
        v10::FixCauseKind::BaseMergeFailed => FixCause::TakeFailed {
            submission: submission(),
        },
    }
}

/// A verdict, from the fields that an end of a submission and of a take
/// share.
struct Ending<'a> {
    outcome: &'a v10::Verdict,
    commit: &'a Option<String>,
    words: &'a v10::TextOrNone,
    files_file: &'a Option<String>,
    place_removed: bool,
    branch_removed: bool,
}

fn verdict(files: Files, of: &Ending) -> Verdict {
    let words = || text_of(files, of.words).unwrap_or_default();
    match of.outcome {
        v10::Verdict::Landed => Verdict::Landed {
            commit: revision(of.commit.as_deref().unwrap_or_default()),
            place_removed: of.place_removed,
            branch_removed: of.branch_removed,
        },
        v10::Verdict::Failed => Verdict::Failed { words: words() },
        v10::Verdict::Conflict => Verdict::Conflict {
            files: lines(files, of.files_file),
            words: words(),
        },
        v10::Verdict::Withdrawn => Verdict::Withdrawn,
        // An earlier submission with no record goes before this is read, so
        // this is a take, which its place holds refused.
        v10::Verdict::NoRecord => Verdict::Refused {
            reason: crate::machine::asks::merges::GONE.to_string(),
        },
        v10::Verdict::Refused => Verdict::Refused { reason: words() },
    }
}

fn settings_differ(of: &v10::SettingsDifference, mode: Option<ModeBegan>) -> Unsettled {
    Unsettled {
        missing: of
            .missing_variables
            .iter()
            .map(|name| name.to_string())
            .collect(),
        different: of
            .differing_variables
            .iter()
            .map(|name| name.to_string())
            .collect(),
        program: *of.program_differs,
        session: *of.session_differs,
        mode,
        process: *of.process_differs,
    }
}

/// The mode that a start asked for and the one that its agent began under,
/// none where the event names none.
fn mode_began(began: &Option<String>, start: Option<&StartHeld>) -> Option<ModeBegan> {
    let asked = start?.start_record.mode.clone()?;
    began.as_ref().map(|began| ModeBegan {
        asked,
        began: Some(began.clone()).filter(|began| began != NO_MODE),
    })
}

/// What `mode` of a difference of settings says where the agent gave no
/// mode.
pub const NO_MODE: &str = "none";

fn binding(of: &v10::Binding) -> Binding {
    Binding {
        place: of.place.0.clone(),
        change: of.change.0.clone(),
        merge_queue: of.merge_queue.0.clone(),
        claims: of.claims.0.clone(),
    }
}

/// The recipient's source. `source` is a file on the host that the launch
/// ran on, or the stream's answerer.
fn recipients_from(of: &v10::RecipientsSource) -> RecipientsFrom {
    let source = || of.address_source.0.clone().unwrap_or_default();
    match of.source_kind {
        v10::RecipientsFrom::Launch => RecipientsFrom::Launch,
        v10::RecipientsFrom::Environment => RecipientsFrom::Environment,
        v10::RecipientsFrom::Session => RecipientsFrom::Session,
        v10::RecipientsFrom::Answerer => RecipientsFrom::Answerer { source: source() },
        v10::RecipientsFrom::Standing => RecipientsFrom::Standing {
            agent: of.standing_agent.0.clone().unwrap_or_default(),
            source: source(),
        },
        v10::RecipientsFrom::BasePlace => RecipientsFrom::BasePlace,
        v10::RecipientsFrom::RoleRun => RecipientsFrom::RoleRun,
        v10::RecipientsFrom::PlaceAgent => RecipientsFrom::PlaceAgent,
    }
}

fn selector(of: &v10::SelectorOrNone) -> Option<SelectorMatch> {
    of.as_ref().map(|of| SelectorMatch {
        repository: of.repository.0.clone(),
        kind: of.kind.0.clone(),
    })
}

fn stage_held(name: &str) -> StageHeld {
    StageHeld {
        name: name.to_string(),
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
    }
}

fn counted(files: Files, of: &v10::CountedOrNoneInner) -> Counted {
    Counted {
        start: count(*of.run_number),
        at: at(&of.started_at),
        head: revision(of.branch_head.as_deref().unwrap_or_default()),
        made_from: size(*of.recorded_item_count),
        boom: boom_entry(files, &of.boom_entry, &of.boom_entry_unread_reason),
    }
}

/// Boom's entry as an event says it: the one read, or why none was.
fn boom_entry(files: Files, entry: &v10::IntOrNone, unread: &v10::TextOrNone) -> Option<BoomEntry> {
    let read = entry.map(|entry| BoomEntry::Read {
        entry: u64::try_from(entry).unwrap_or_default(),
    });
    read.or_else(|| text_of(files, unread).map(|reason| BoomEntry::Unread { reason }))
}

/// The trace that a span of the place is in begins with its launch. A span's
/// id is made from the id of what it spans
/// (each-place-is-one-trace-and-no-telemetry-carries-words-or-paths).
pub fn span_id(of: &str) -> String {
    let mut id = super::materials::fingerprint(of);
    id.truncate(16);
    id
}

impl PlaceState {
    /// The place that `launched` makes, whose events are in the store of
    /// `drive`.
    fn launched(drive: &str, of: &v10::PlaceLaunched, files: Files) -> PlaceState {
        let from = Some(of.kind_file.to_string());
        let kind = read::<KindFile>(files, &from);
        // Where this computer has no file of its settings, as for a place of
        // another, the event's own fields say what they can.
        let settings = read(files, &Some(of.settings_file.to_string()));
        let settings = settings.unwrap_or_else(|| SettingsFile {
            recipients_from: Some(recipients_from(&of.recipients_source)),
            ..SettingsFile::default()
        });
        let (kind, kind_from) = match kind {
            Some(file) => (file.kind, file.from),
            None => (unread_kind(of), None),
        };
        let launched_at = at(&of.at);
        let id = of.place_id.to_string();
        let chart = of.template_file.as_deref().map(|file| ChartHeld {
            state: ObjectHeld::default(),
            template: files.file(file).unwrap_or_default(),
            answers: vec![],
            stages: BTreeMap::new(),
            words: None,
            over: false,
            decisions: vec![],
            last: vec![],
            again: None,
        });
        let held = HeldState {
            place: PlaceRecord {
                id: PlaceId(id.clone()),
                repository: String::new(),
                address: of.repository.0.clone(),
                kind,
                declared: same(&of.declared_by).unwrap_or(Declared::Launch),
                kind_from,
                name: of.place_name.to_string(),
                branch: of.branch.to_string(),
                base: of.base_branch.to_string(),
                base_revision: revision(&of.base_revision),
                base_from: settings.base_from.or_else(|| same(&of.base_source)),
                location: String::new(),
                binding: binding(&of.binding),
                brief: text_of(files, &of.brief),
                mark: of.caller_reference.0.clone(),
                settings: settings.settings,
                every_stage: settings.every_stage,
                repository_settings: settings.repository_settings,
                repository_agents: settings.repository_agents,
                recipients: of.recipients.iter().map(|to| to.to_string()).collect(),
                recipients_from: settings.recipients_from,
                stream: StreamHeld {
                    name: of.stream.to_string(),
                    from: same(&of.stream_source).unwrap_or(StreamFrom::Default),
                    selector: settings.selector.or_else(|| selector(&of.stream_selector)),
                    control: of.stream_control_id.0.clone(),
                },
                intent: settings.intent.unwrap_or_else(|| match of.intent.as_ref() {
                    Some(intent) => IntentKey::Launch {
                        name: intent.name.to_string(),
                        // The event's digest is that of the intent's words.
                        digest: super::materials::fingerprint(&format!("name:{}", *intent.name)),
                    },
                    None => IntentKey::Base {
                        repository: of.repository.0.clone().unwrap_or_default(),
                        base: of.base_branch.to_string(),
                        digest: String::new(),
                    },
                }),
                fixes_as: settings.fixes_as,
                fix_of: of.fix_reference.as_ref().map(|of| FixOf {
                    place: settings
                        .of_place
                        .clone()
                        .unwrap_or(PlaceId(of.place_id.to_string())),
                    number: count(*of.fix_number),
                    cause: cause_of(&of.cause),
                }),
                notes_of: of.notes_reference.as_ref().map(|of| NotesOf {
                    place: settings
                        .of_place
                        .clone()
                        .unwrap_or(PlaceId(of.place_id.to_string())),
                    origin: of.claims_origin.to_string(),
                    entry: u64::try_from(*of.entry).unwrap_or_default(),
                    notes: u64::try_from(*of.note_count).unwrap_or_default(),
                    stem: of.place_name_stem.to_string(),
                }),
                token: Some(of.delivery_key_random_part.to_string()),
                checkouts: vec![],
                drive: drive.to_string(),
                params: settings.params,
                claims_origin: of.claims_origin.0.clone(),
                launch_id: of.launch_id.0.clone(),
                elaboration: of.elaboration.clone(),
                take_up: settings.take_up,
                title: settings.title,
                goals: settings.goals,
                intent_brief: settings.intent_brief,
                rules: settings.rules,
            },
            phase: Phase::Making { by: String::new() },
            readiness: Readiness::default(),
            stages: of.stages.iter().map(|stage| stage_held(stage)).collect(),
            current: None,
            submission: SubmissionHeld {
                before: settings.before,
                ..SubmissionHeld::default()
            },
            failures: vec![],
            priority: *of.priority,
            priority_from: PriorityHeld {
                from: same(&of.priority_source).unwrap_or_default(),
                control: of.priority_control_id.0.clone(),
            },
            shown: None,
            ends: vec![],
            role: of.role.0.clone(),
            waiting: None,
            stall_after: u64::try_from(*of.stall_after_seconds).unwrap_or_default(),
            unwoken: BTreeMap::new(),
            moves: vec![],
            unsettled: vec![],
            uncarried: vec![],
            amendments: vec![],
            terminals: vec![],
            forecast: None,
            fixes: vec![],
            contested: None,
            trace: Some(TraceHeld {
                trace: id.clone(),
                span: span_id(&id),
                from: launched_at,
                ended: None,
            }),
            waits: vec![],
            chart,
            done_moves: vec![],
            answered_controls: BTreeMap::new(),
            take: TakeHeld {
                follows: *of.merges_base_after_landing,
                ..TakeHeld::default()
            },
            start_holds: vec![],
            closed: None,
            asks: vec![],
        };
        PlaceState {
            id,
            held,
            // A launch has an id without a lease too, so the number says
            // whether a lease gave the place.
            lease: of
                .lease_number
                .0
                .zip(of.launch_id.0.clone())
                .map(|(number, launch)| LeaseHeld { launch, number }),
            registered: false,
            runs: BTreeMap::new(),
            looks: BTreeMap::new(),
            limits_told: BTreeSet::new(),
            terminals_named: BTreeMap::new(),
            run_ends: BTreeMap::new(),
            acts: vec![],
            made: None,
            setup: LastSetup::None,
            made_ready: false,
            waits: vec![],
            finders: vec![],
            failure_cause: None,
            refusal_cause: None,
            questions: BTreeMap::new(),
            promotion: spelled(&of.promotion_policy),
            written: 1,
            last: at(&of.at),
            refused: false,
            repository: String::new(),
        }
    }

    /// A place's state from its events: `events` of the store of `drive`,
    /// each in the store's order, then `local`, those of the host's own
    /// store. None where no launch of it is among them.
    pub fn build<'a>(
        drive: &str,
        events: impl IntoIterator<Item = &'a Event>,
        local: impl IntoIterator<Item = &'a host::Event>,
        files: Files,
    ) -> Option<PlaceState> {
        let mut state: Option<PlaceState> = None;
        for event in events {
            match (&mut state, event) {
                (None, Event::V10PlaceLaunched(launched)) => {
                    state = Some(PlaceState::launched(drive, launched, files));
                }
                (None, _) => {}
                (Some(state), event) => state.apply(event, files),
            }
        }
        let mut state = state?;
        for event in local {
            state.apply_local(event, files);
        }
        // The tidy ended each process that the host tracked for the place,
        // whatever its own store says of them.
        if matches!(state.held.phase, Phase::Tidied { .. }) {
            state.held.start_holds.clear();
        }
        state.read_waiting();
        Some(state)
    }

    /// The id of the run `n` of the stage at `index`.
    pub fn run_id(&self, index: usize, n: u32) -> Option<&str> {
        self.runs
            .iter()
            .find(|(_, run)| (run.stage, run.n) == (index, n))
            .map(|(id, _)| id.as_str())
    }

    /// The id of the run of the current start of the stage at `index`.
    pub fn current_run(&self, index: usize) -> Option<&str> {
        let n = self.held.stages.get(index)?.start.as_ref()?.n;
        self.run_id(index, n)
    }

    /// The launch that gave the place, by its id: its lease's, or the one that
    /// the caller gave it.
    pub fn launch_id(&self) -> Option<String> {
        let leased = self.lease.as_ref().map(|lease| lease.launch.clone());
        leased.or_else(|| self.held.place.launch_id.clone())
    }

    /// The act of `kind` that runs, of the run `run_id` where it is given.
    pub fn open_act(&self, kind: &str, run_id: Option<&str>) -> Option<&OpenAct> {
        self.acts
            .iter()
            .find(|act| act.kind == kind && (run_id.is_none() || act.run_id.as_deref() == run_id))
    }

    fn stage_at(&self, name: &str) -> Option<usize> {
        self.held.stages.iter().position(|stage| stage.name == name)
    }

    /// The stage at which `run_id` runs, while that run is the stage's
    /// current start.
    fn running(&mut self, run_id: &str) -> Option<&mut StageHeld> {
        let run = *self.runs.get(run_id)?;
        let stage = self.held.stages.get_mut(run.stage)?;
        (stage.start.as_ref()?.n == run.n).then_some(stage)
    }

    fn start_of(&mut self, run_id: &str) -> Option<&mut StartHeld> {
        self.running(run_id)?.start.as_mut()
    }

    /// The index of the stage whose current run is `run_id`.
    fn index_of_run(&self, run_id: &str) -> Option<usize> {
        (0..self.held.stages.len()).find(|index| self.current_run(*index) == Some(run_id))
    }

    /// Puts the current start of `run_id` in `state`, from `at` on.
    fn stand(&mut self, run_id: &str, state: StageState, at: Seconds) {
        if let Some(stage) = self.running(run_id) {
            put(stage, state, at);
        }
    }

    /// Applies one event of the place. An event of an older form, which no
    /// place of this version has, changes nothing.
    pub fn apply(&mut self, event: &Event, files: Files) {
        self.written += 1;
        let at = self.facts_of(event, files);
        let Some(at) = at else {
            return;
        };
        // A wait's event has the time that the wait began, which can come
        // before the event that it follows.
        self.last = self.last.max(at);
        crate::held::record_ends(&mut self.held, at);
        // What the write tells its notices of an end, no event says.
        self.held.asks.clear();
    }

    /// Applies the facts of `event`, and answers its time, none where the
    /// event is none that a place's state holds.
    fn facts_of(&mut self, event: &Event, files: Files) -> Option<Seconds> {
        use Event::*;
        Some(match event {
            ExternalCallStarted(of) => self.act_started(of, files),
            ExternalCallFinished(of) => self.act_ended(of, files),
            SetupStepFinished(of) => {
                self.setup = LastSetup::Runs { stepped: true };
                // An earlier flume had each place equipped, whatever its kind
                // runs. A step that says why no setup ran is flume's own.
                self.made_ready |=
                    *of.passed || of.step.to_string() != crate::launch_ids::NOT_SET_UP;
                let words = of.output_file.as_deref().and_then(|file| files.file(file));
                let steps = &mut self.held.readiness.steps;
                if steps.last().is_some_and(|step| !step.passed) {
                    steps.clear();
                }
                steps.push(ReadyStep {
                    step: of.step.to_string(),
                    passed: *of.passed,
                    words: words.unwrap_or_default(),
                });
                at(&of.at)
            }
            PlaceProblemFound(of) => {
                self.held.failures.extend(text_of(files, &of.error_text));
                at(&of.at)
            }
            WorktreeCreated(of) => {
                self.held.phase = Phase::Live;
                // A place goes live once its setup ended.
                self.made_ready |= !runs_no_agent(&self.held.place.kind);
                at(&of.at)
            }
            V10PlaceEnded(of) => self.ended(of, files),
            WorktreeRemoved(of) => {
                if let Some(over) = over_of(&self.held.phase) {
                    self.held.phase = Phase::Gone {
                        over,
                        at: Some(at(&of.at)),
                        stopped: None,
                    };
                }
                at(&of.at)
            }
            PlaceCleanedUp(of) => {
                if let Some(over) = over_of(&self.held.phase) {
                    // The place is named by when its worktree went, however
                    // late this is recorded.
                    let gone = match &self.held.phase {
                        Phase::Gone { at, .. } => *at,
                        _ => None,
                    };
                    self.held.phase = Phase::Tidied {
                        over,
                        at: gone.unwrap_or(at(&of.at)),
                        pending_for: vec![],
                    };
                }
                // The tidy ended each agent, and what the place made went
                // with its worktree.
                self.held.start_holds.clear();
                for end in self
                    .held
                    .stages
                    .iter_mut()
                    .filter_map(|stage| stage.end.as_mut())
                {
                    end.made.clear();
                }
                at(&of.at)
            }
            V10PlacePriorityChanged(of) => {
                self.held.priority = *of.priority;
                self.held.priority_from = PriorityHeld {
                    from: same(&of.priority_source).unwrap_or_default(),
                    control: of.control_id.0.clone(),
                };
                at(&of.at)
            }
            AmendmentKept(of) => {
                let known = |held: &AmendmentHeld| held.amendment.id == of.amendment.id;
                if !self.held.amendments.iter().any(known) {
                    let queued = crate::amendments::queued(&self.held);
                    self.held.amendments.push(AmendmentHeld {
                        amendment: (&of.amendment).into(),
                        kept_at: at(&of.at),
                        queued,
                        receipts: vec![],
                    });
                }
                at(&of.at)
            }
            AmendmentReceived(of) => {
                if let Some(run) = self.runs.get(&*of.run_id).copied() {
                    let stage = self.held.stages[run.stage].name.clone();
                    let by = match of.by {
                        v10::AmendmentReceivedBy::Message => AmendmentBy::Message,
                        v10::AmendmentReceivedBy::Prompt => AmendmentBy::Prompt,
                    };
                    crate::amendments::received(
                        &mut self.held,
                        (&stage, run.n),
                        std::slice::from_ref(&*of.amendment_id),
                        by,
                        at(&of.at),
                    );
                }
                at(&of.at)
            }
            PlaceStreamChanged(of) => {
                self.held.place.stream = StreamHeld {
                    name: of.stream.to_string(),
                    from: same(&of.stream_source).unwrap_or(StreamFrom::Move),
                    selector: selector(&of.stream_selector),
                    control: of.control_id.0.clone(),
                };
                at(&of.at)
            }
            BaseRevisionChanged(of) => {
                self.held.place.base_revision = revision(&of.revision);
                self.held.place.base_from = same(&of.source);
                at(&of.at)
            }
            CheckoutAdded(of) => {
                self.held.place.checkouts.push(CheckoutHeld {
                    repository: String::new(),
                    address: of.repository.0.clone(),
                    folder: String::new(),
                    base: of.base_branch.to_string(),
                    binding: binding(&of.binding),
                    revision: revision(&of.revision),
                    base_from: same(&of.source),
                    moved_at: None,
                    unmoved: None,
                });
                at(&of.at)
            }
            CheckoutMoved(of) => {
                if let Some(checkout) = self.checkout(*of.checkout_number) {
                    checkout.revision = revision(&of.revision);
                    checkout.base_from = same(&of.source);
                    checkout.moved_at = Some(at(&of.at));
                    checkout.unmoved = None;
                }
                at(&of.at)
            }
            CheckoutMoveFailed(of) => {
                let reason = text(files, &of.reason);
                if let Some(checkout) = self.checkout(*of.checkout_number) {
                    checkout.unmoved = Some(Unmoved {
                        at: at(&of.at),
                        tip: revision_of(&of.target_revision.0),
                        reason,
                    });
                }
                at(&of.at)
            }
            StageEntered(of) => {
                if let Some(chart) = &mut self.held.chart {
                    let stage = chart.stages.entry(of.stage_path.to_string()).or_default();
                    stage.entry = count(*of.entry_number);
                }
                at(&of.at)
            }
            StageSessionAdded(of) => {
                let file = Some(of.declaration_file.to_string());
                if let Some(read) = read::<Declaration>(files, &file) {
                    let entry = count(*of.entry_number);
                    let n = count(*of.session_number);
                    let mut stage = stage_held(&read.name);
                    let read_declared = read.declared.clone();
                    stage.session = Some(ChartSession {
                        stage: of.stage_path.to_string(),
                        entry,
                        n,
                        file: read.file,
                        declared: read.declared,
                        command: read.command,
                    });
                    if crate::elaborations::passes(&self.held, &read_declared) {
                        stage.state = StageState::Finished;
                    }
                    stage.since = Some(at(&of.at));
                    stage.sent_back = read.sent_back;
                    if let Some(chart) = &mut self.held.chart {
                        if stage.sent_back.is_some() && chart.words == stage.sent_back {
                            chart.words = None;
                        }
                    }
                    self.held.stages.push(stage);
                    self.stand_unready(at(&of.at));
                }
                at(&of.at)
            }
            TransitionApplied(of) => {
                let conflict = crate::chart::conflict_told(&self.held);
                let delivered = crate::chart::commands_delivered(&self.held);
                let state = self.held.chart.as_ref().map(|chart| chart.state.clone());
                let mut state = state.unwrap_or_default();
                transition(&mut state, of);
                let found = crate::chart::finders(&self.held, &state);
                if !found.is_empty() {
                    self.finders = found;
                }
                if let Some(chart) = &mut self.held.chart {
                    chart.state = state;
                    chart.again = None;
                    if conflict.is_some() && crate::chart::passed(&delivered, &chart.state) {
                        chart.words = None;
                    }
                    let id = of.transition.to_string();
                    // An answer is applied by the transition of its own id.
                    if chart.answers.iter().any(|answer| answer.id == id)
                        && !chart.state.applied.contains(&id)
                    {
                        chart.state.applied.push(id);
                    }
                    let standing = files.standing(&self.held.place.kind, chart);
                    if let Some(read) = standing {
                        chart.decisions = read.decisions;
                        chart.over = read.over;
                        chart.last = read.last;
                    }
                }
                let were: Vec<_> = self.held.stages.iter().map(|of| of.state).collect();
                crate::chart::stop_unstarted(&mut self.held);
                for (stage, was) in self.held.stages.iter_mut().zip(were) {
                    if stage.state != was {
                        stage.since = Some(at(&of.at));
                    }
                }
                at(&of.at)
            }
            DecisionAnswered(of) => {
                if let Some(chart) = &mut self.held.chart {
                    chart.answers.push(AnswerGiven {
                        id: of.answer_id.to_string(),
                        region: of.region.to_string(),
                        answer: of.answer.to_string(),
                        by: of.answered_by.0.clone().unwrap_or(UNNAMED.to_string()),
                        at: at(&of.at),
                    });
                }
                at(&of.at)
            }
            WorkSentBack(of) => self.sent_back(of, files),
            StageStartDelayed(of) => self.room_began(of, files),
            StageStartDelayEnded(of) => {
                if let Some(index) = self.stage_at(&of.stage) {
                    let stage = &mut self.held.stages[index];
                    if stage.state == StageState::WaitingForRoom {
                        put(stage, StageState::NotReached, at(&of.at));
                    }
                    stage.room = None;
                    stage.wait_recorded = None;
                }
                at(&of.at)
            }
            WaitStarted(of) => self.wait_began(of, files),
            WaitChanged(of) => self.wait_changed(of, files),
            WaitEnded(of) => self.wait_ended(of),
            WaitOverdue(of) => self.wait_overdue(of, files),
            StageStartRefused(of) => {
                let words = text(files, &of.reason);
                if let Some(index) = self.stage_at(&of.stage) {
                    self.held.current = Some(index);
                    let stage = &mut self.held.stages[index];
                    put(stage, StageState::Refused, at(&of.at));
                    stage.refused_part = of.unfilled_part.0.clone().map(|_| words.clone());
                    stage.refused_setting = of.is_setting_missing.then_some(words);
                }
                at(&of.at)
            }
            V10StageStarted(of) => self.stage_started(of, files),
            AgentOpened(of) => {
                if let Some(start) = self.start_of(&of.run_id) {
                    start.opening = None;
                }
                at(&of.at)
            }
            PromptSent(of) => {
                let prompt = files.file(&of.prompt_file);
                if let Some(start) = self.start_of(&of.run_id) {
                    if let Some(text) = prompt {
                        start.prompt.text = text;
                    }
                    start.prompt.carried = *of.conversation_carried;
                    start.prompt.sendings.push(at(&of.at));
                }
                at(&of.at)
            }
            PromptReceived(of) => {
                if let Some(start) = self.start_of(&of.run_id) {
                    start.prompt.received_at.get_or_insert(at(&of.at));
                }
                at(&of.at)
            }
            AgentStarted(of) => {
                if let Some(start) = self.start_of(&of.run_id) {
                    start.begun_at = Some(at(&of.at));
                    start.inbox = of.inbox;
                    start.dialog = None;
                }
                if let Some(stage) = self.running(&of.run_id) {
                    stage.untaken = None;
                    stage.end = None;
                }
                self.stand(&of.run_id, StageState::Begun, at(&of.at));
                at(&of.at)
            }
            BranchHeadMoved(of) => {
                let head = revision(&of.branch_head);
                if let Some(start) = self.start_of(&of.run_id) {
                    start.last_head = head.clone();
                    start.last_head_move = at(&of.at);
                }
                if let Some(index) = self.index_of_run(&of.run_id) {
                    word_lapses(&mut self.held, index, &head, at(&of.at));
                }
                at(&of.at)
            }
            AgentDialogOpened(of) => {
                let words = files.file(&of.dialog_file).unwrap_or_default();
                if let Some(start) = self.start_of(&of.run_id) {
                    start.dialog = Some(Dialog {
                        words,
                        since: at(&of.at),
                    });
                }
                at(&of.at)
            }
            AgentDialogClosed(of) => {
                if let Some(start) = self.start_of(&of.run_id) {
                    start.dialog = None;
                }
                at(&of.at)
            }
            StageTimeLimitPassed(of) => {
                self.limits_told.insert(of.run_id.to_string());
                at(&of.at)
            }
            StageStuck(of) => {
                let file = of.last_words_file.as_deref();
                let words = file.and_then(|file| files.file(file));
                if let Some(stage) = self.running(&of.run_id) {
                    if let Some(start) = &mut stage.start {
                        start.first_quiet = Some(at(&of.quiet_since_at));
                    }
                    stage.end = Some(StageEnd {
                        last_words: words,
                        ..StageEnd::default()
                    });
                }
                self.stand(&of.run_id, StageState::Stuck, at(&of.at));
                at(&of.at)
            }
            StageRecovered(of) => {
                if let Some(stage) = self.running(&of.run_id) {
                    stage.end = None;
                    if let Some(start) = &mut stage.start {
                        start.first_quiet = None;
                    }
                }
                // A start read never begun goes on as it was before that.
                let begun = self
                    .start_of(&of.run_id)
                    .is_some_and(|of| of.begun_at.is_some());
                let state = match begun {
                    true => StageState::Begun,
                    false => StageState::Starting,
                };
                self.stand(&of.run_id, state, at(&of.at));
                at(&of.at)
            }
            StageStopped(of) => {
                if let Some(start) = self.start_of(&of.run_id) {
                    start.hibernated = None;
                }
                self.stand(&of.run_id, StageState::Stopped, at(&of.at));
                at(&of.at)
            }
            V10StageEnded(of) => self.stage_ended(of, files),
            StartSettingsDiffered(of) => {
                if let Some(run) = self.runs.get(&*of.run_id).copied() {
                    let stage = &self.held.stages[run.stage];
                    let mode =
                        mode_began(&of.settings_difference.actual_mode.0, stage.start.as_ref());
                    self.held.unsettled.push(UnsettledStart {
                        stage: stage.name.clone(),
                        start: run.n,
                        at: at(&of.at),
                        unsettled: settings_differ(&of.settings_difference, mode),
                    });
                }
                at(&of.at)
            }
            ConversationCarryFailed(of) => {
                if let Some(run) = self.runs.get(&*of.run_id).copied() {
                    self.held.uncarried.push(UncarriedStart {
                        stage: self.held.stages[run.stage].name.clone(),
                        start: run.n,
                        at: at(&of.at),
                        words: text(files, &of.reason),
                    });
                }
                at(&of.at)
            }
            AccountChanged(of) => {
                // A move that the state holds is a stage's: an event that
                // names no stage adds none.
                if let Some(stage) = &of.stage.0 {
                    let why = same(&of.reason).unwrap_or(MoveWhy::Spent);
                    self.held.moves.push(AccountMove {
                        on: MoveOn::Stage {
                            stage: stage.clone(),
                        },
                        from: of.from_account.to_string(),
                        to: of.to_account.to_string(),
                        why,
                        at: at(&of.at),
                        carried: of.conversation_carried.0,
                        window: of.usage_window.0.clone(),
                        until: at_of(&of.account_full_until_at.0),
                    });
                }
                at(&of.at)
            }
            SessionKeptOpen(of) => {
                let (kept, until) = (at(&of.at), at(&of.until_at));
                if let Some(end) = self.end_of(&of.run_id) {
                    end.open_until = Some(until);
                    // One let go for its time, which starts anew, is kept
                    // open still.
                    end.closed = None;
                }
                // The end that is owed says it as the stop-short was read.
                self.owed_end(&of.run_id, |_, read_at, end| {
                    if read_at == kept {
                        end.open_until = Some(until);
                    }
                });
                at(&of.at)
            }
            SessionWentIdle(of) => {
                let (since, now) = (at(&of.quiet_since_at), at(&of.at));
                if let Some(end) = self.end_of(&of.run_id) {
                    end.idle_since = Some(since);
                }
                // The end that is owed says it as flume ended the stage.
                self.owed_end(&of.run_id, |_, read_at, end| {
                    if read_at == now {
                        end.idle_since = Some(since);
                    }
                });
                now
            }
            SessionClosed(of) => {
                let closed = flume_seams::SessionClosed {
                    at: at(&of.at),
                    by: same(&of.reason).unwrap_or(ClosedBy::Time),
                    ended_at: of.hibernation_reason.is_some().then_some(at(&of.at)),
                    left_in_pane: false,
                };
                let mut stopped = false;
                if let Some(end) = self.end_of(&of.run_id) {
                    let held = end.closed.get_or_insert(closed);
                    // A hibernated session that is closed again no longer
                    // hibernates, whether its agent ended then or has yet
                    // to: when it ended stays as it is held.
                    stopped = held.by == ClosedBy::Hibernated && closed.by != ClosedBy::Hibernated;
                    match stopped {
                        true => held.by = closed.by,
                        false => held.ended_at = closed.ended_at,
                    }
                }
                if stopped {
                    if let Some(start) = self.start_of(&of.run_id) {
                        start.hibernated = None;
                    }
                }
                if let Some(why) = of.hibernation_reason.as_deref().and_then(word) {
                    // It hibernates from when its agent ended.
                    if let Some(start) = self.start_of(&of.run_id) {
                        start.hibernated = None;
                    }
                    self.hibernates(&of.run_id, at(&of.at), why);
                }
                at(&of.at)
            }
            SessionHibernated(of) => {
                let why = same(&of.reason).unwrap_or(HibernatedBy::Caller);
                self.hibernates(&of.run_id, at(&of.at), why);
                if let Some(stage) = self.running(&of.run_id) {
                    stage.end = None;
                }
                self.stand(&of.run_id, StageState::Hibernating, at(&of.at));
                at(&of.at)
            }
            SessionResumed(of) => self.resumed(of, files),
            AnswerReceived(of) => self.answer_received(of, files),
            StopRequested(of) => {
                let run_id = of.run_id.0.as_deref();
                if let Some(stage) = run_id.and_then(|run_id| self.running(run_id)) {
                    stage.stop_asked();
                }
                at(&of.at)
            }
            FinishRequested(of) => {
                let at = at(&of.at);
                if let Some(close) = &of.close {
                    let close = CloseFacts::from(close);
                    let were: Vec<_> = self.held.stages.iter().map(|of| of.state).collect();
                    crate::elaborations::close(
                        &mut self.held,
                        ClosedHeld {
                            later_stages: close.runs_later_stages,
                            boom_entry: close.boom_entry,
                            by: of.requested_by.0.clone(),
                            at,
                        },
                    );
                    for (stage, was) in self.held.stages.iter_mut().zip(were) {
                        if stage.state != was {
                            stage.since = Some(at);
                        }
                    }
                } else if let Some(index) = waits_for_word(&self.held).filter(|index| {
                    let run = of.run_id.0.as_deref();
                    run.is_none() || run == self.current_run(*index)
                }) {
                    // It gives the word that a manual stage waits for.
                    give_word(&mut self.held, index);
                    self.held.stages[index].since = Some(at);
                }
                at
            }
            RetryRequested(of) => {
                let words = text_of(files, &of.instructions);
                if let Some(index) = of.stage.0.as_deref().and_then(|name| self.stage_at(name)) {
                    let were: Vec<_> = self.held.stages.iter().map(|of| of.state).collect();
                    for at in 0..self.held.stages.len() {
                        if self.held.chart.is_none() || at == index {
                            self.wait_over(at);
                        }
                    }
                    crate::acts::retry_due(&mut self.held, index, words);
                    for (stage, was) in self.held.stages.iter_mut().zip(were) {
                        if stage.state != was {
                            stage.since = Some(at(&of.at));
                        }
                    }
                    let past = self.refusal_cause.as_deref() == Some(of.cause.to_string().as_str());
                    let submission = &mut self.held.submission;
                    submission.past_refusal |= past;
                    submission.waiting_since = None;
                }
                at(&of.at)
            }
            WorkBecameReadyToSubmit(of) => {
                let submission = &mut self.held.submission;
                submission.due = true;
                submission.cut_off = false;
                submission.unanswered = None;
                submission.waiting = None;
                submission.waiting_since = None;
                submission.landing_refused = false;
                at(&of.at)
            }
            SubmissionQueued(of) => self.queued(of),
            SubmissionBlocked(of) => {
                // Found work past the bound of its kind goes back to no
                // stage, and the stage of the fix round keeps its words. A
                // submission that failed by the same cause gave it newer ones.
                let failed = self.failure_cause.as_deref() == Some(of.cause.to_string().as_str());
                let last = self.held.stages.len().checked_sub(1);
                let last = last.filter(|_| !failed);
                let finder = last.filter(|last| crate::submit::sent_back_by(&self.held, *last));
                if let Some(finder) = finder {
                    let end = self.held.stages[finder].end.as_ref();
                    let words = end.and_then(|end| end.words.clone()).unwrap_or_default();
                    if let Some(target) = crate::submit::fix_round_of(&self.held) {
                        self.keeps_words(target, Some(words));
                    }
                }
                let submission = &mut self.held.submission;
                submission.due = false;
                submission.waiting = Some(text(files, &of.reason));
                submission.waiting_since = Some(at(&of.at));
                submission.landing_refused = false;
                at(&of.at)
            }
            LandingRefused(of) => {
                let words = text(files, &of.reason);
                match of.refused_operation {
                    v10::LandingOf::Submission => {
                        let submission = &mut self.held.submission;
                        submission.waiting = Some(words);
                        submission.waiting_since = Some(at(&of.at));
                        submission.landing_refused = true;
                    }
                    v10::LandingOf::BaseMerge => self.held.take.held = Some(words),
                }
                at(&of.at)
            }
            SubmissionEnded(of) => self.submission_ended(of, files),
            BaseMergeQueued(of) => {
                let take = &mut self.held.take;
                // Its number can come later, in an event of its own.
                if count(*of.base_merge_number) > take.takes {
                    take.asked = Some(at(&of.at));
                }
                take.takes = count(*of.base_merge_number);
                take.id = of.merge_queue_number.0.clone();
                take.request = of.queue_request_id.0.clone();
                take.before = of.previous_merge_queue_number.0.clone();
                take.revision = revision_of(&of.base_revision.0);
                take.verdict = None;
                take.held = None;
                take.asking = false;
                take.cut_off = false;
                take.head = None;
                at(&of.at)
            }
            BaseMergeEnded(of) => {
                let take = &mut self.held.take;
                // One that the merge queue refused as it was asked is counted
                // by its end alone.
                if count(*of.base_merge_number) > take.takes {
                    take.asked = Some(at(&of.at));
                    take.revision = None;
                }
                take.takes = count(*of.base_merge_number);
                take.verdict = Some(verdict(
                    files,
                    &Ending {
                        outcome: &of.outcome,
                        commit: &of.landed_revision.0,
                        words: &of.merge_queue_message,
                        files_file: &of.conflicting_paths_file.0,
                        place_removed: false,
                        branch_removed: false,
                    },
                ));
                take.head = revision_of(&of.branch_head.0);
                take.held = None;
                take.asking = false;
                take.cut_off = false;
                if let Some(onto) = revision_of(&of.base_revision.0) {
                    take.revision = Some(onto);
                }
                at(&of.at)
            }
            MergeForecastChanged(of) => self.forecast(of, files),
            FixLaunched(of) => {
                self.held.fixes.push(BaseFix {
                    number: count(*of.fix_number),
                    name: of.fix_place_name.to_string(),
                    place: PlaceId::new(of.fix_place_name.to_string()),
                    cause: cause_of(&of.fix_cause),
                    launched: at(&of.at),
                    onto: revision_of(&of.base_revision.0),
                    ended: flume_seams::FixEnded::Live,
                });
                self.place_fixes();
                at(&of.at)
            }
            FixEnded(of) => {
                let words = text_of(files, &of.reason).unwrap_or_default();
                let ended = match of.outcome {
                    v10::FixOutcome::Landed => flume_seams::FixEnded::Landed {
                        commit: revision(of.landed_revision.as_deref().unwrap_or_default()),
                    },
                    v10::FixOutcome::Dropped => flume_seams::FixEnded::Dropped,
                    v10::FixOutcome::Refused => flume_seams::FixEnded::Refused { reason: words },
                };
                let number = count(*of.fix_number);
                let fixes = &mut self.held.fixes;
                if let Some(fix) = fixes.iter_mut().find(|fix| fix.number == number) {
                    fix.ended = ended;
                }
                at(&of.at)
            }
            RoleWakeFailed(of) => {
                let words = text(files, &of.reason);
                self.held.unwoken.insert(of.role.to_string(), words);
                at(&of.at)
            }
            RoleWakeFailureEnded(of) => {
                self.held.unwoken.remove(&*of.role);
                at(&of.at)
            }
            V10QuestionAsked(of) => {
                let question = Question {
                    id: of.question_id.to_string(),
                    answered: false,
                };
                self.questions.insert(of.question_key.to_string(), question);
                self.asked_anew(&of.question_key, at(&of.at));
                // The end of a question that was asked anew is read here.
                crate::held::record_ends(&mut self.held, at(&of.at));
                let set = of.question_set.as_ref().map(QuestionSet::from);
                self.asked_as(&of.question_key, set);
                at(&of.at)
            }
            V10QuestionAnswered(of) => {
                self.question_answered(&of.question_id);
                at(&of.at)
            }
            QuestionAskedBack(of) => self.asked_back(of, files),
            MoveClaimed(of) => {
                self.move_done(&of.move_id).taken |= *of.is_applied;
                at(&of.at)
            }
            MoveApplied(of) => {
                self.move_done(&of.move_id).taken = true;
                at(&of.at)
            }
            QuestionWordsChanged(of) => {
                self.question_words(&of.question, &of.words);
                at(&of.at.0)
            }
            MoveAnswered(of) => {
                self.held.done_moves.retain(|done| *done.id != **of.id);
                return None;
            }
            LiveControlAnswered(of) => {
                let answer = ControlAnswerFacts {
                    done: of.done,
                    words: of.words.clone(),
                    host: of.host.clone(),
                    at: of.at.0.clone(),
                };
                let answers = &mut self.held.answered_controls;
                answers.entry(of.id.0.clone()).or_insert(answer);
                return None;
            }
            _ => return None,
        })
    }

    /// Gives each fix of a base place its path: its base's folder, with the
    /// name of the kind that it is launched as. The base's own path comes
    /// from this computer's store, so it is known once that is applied.
    fn place_fixes(&mut self) {
        let place = &self.held.place;
        let base = &place.id.0;
        let kind = place
            .fixes_as
            .as_ref()
            .map_or(&place.kind.name, |of| &of.identity.name);
        let folder = base.rfind('/').map_or("", |at| &base[..=at]);
        for fix in &mut self.held.fixes {
            fix.place = PlaceId::new(format!("{folder}{kind}--{}", fix.name));
        }
    }

    /// The question `id` waits on `words` now. Where they say what cut the
    /// work of its stage off, the stage's end closes with them, as it does
    /// where flume read so as the stage ended.
    fn question_words(&mut self, id: &str, words: &str) {
        let Some((key, _)) = self.questions.iter().find(|(_, of)| of.id == *id) else {
            return;
        };
        for (why, state) in [
            (Waits::Lost, StageState::Lost),
            (Waits::NeverBegun, StageState::NeverBegun),
            (Waits::Failed, StageState::Failed),
        ] {
            let own = words
                .strip_prefix(crate::line::wait_word(why))
                .and_then(|rest| rest.strip_prefix(": "));
            let Some(own) = own.filter(|own| CutOff::of_words(own).is_some()) else {
                continue;
            };
            let ended =
                self.held.stages.iter_mut().rev().find(|stage| {
                    stage.state == state && crate::drive::asks_of(key, why, &stage.name)
                });
            if let Some(end) = ended.and_then(|stage| stage.end.as_mut()) {
                end.words = Some(own.to_string());
            }
        }
    }

    fn question_answered(&mut self, id: &str) {
        for question in self.questions.values_mut() {
            question.answered |= question.id == *id;
        }
    }

    fn checkout(&mut self, n: i64) -> Option<&mut CheckoutHeld> {
        self.held.place.checkouts.get_mut(size(n))
    }

    fn move_done(&mut self, made: &str) -> &mut MoveDone {
        let moves = &mut self.held.done_moves;
        let index = moves.iter().position(|done| done.id == made);
        let index = index.unwrap_or_else(|| {
            moves.push(MoveDone {
                id: made.to_string(),
                taken: false,
                words: None,
            });
            moves.len() - 1
        });
        &mut moves[index]
    }

    /// The end of `run_id` while it is its stage's current start and has one.
    fn end_of(&mut self, run_id: &str) -> Option<&mut StageEnd> {
        self.running(run_id)?.end.as_mut()
    }

    /// The number of the newest end of the run of the stage at `index`, which
    /// stands.
    pub fn newest_end(&self, index: usize) -> Option<i64> {
        let run = self.current_run(index)?;
        self.held.stages[index].end.as_ref()?;
        self.run_ends.get(run).copied()
    }

    /// The end `number` of the run `run_id`, where it is the one that stands.
    fn end_at(&mut self, run_id: &str, number: Option<i64>) -> Option<&mut StageEnd> {
        if self.run_ends.get(run_id).copied() != number {
            return None;
        }
        self.end_of(run_id)
    }

    /// Has `say` say more of the newest end of `run_id`, as the place owes
    /// it: given the state that the run ended in and when its end was read.
    fn owed_end(&mut self, run_id: &str, say: impl FnOnce(StageState, Seconds, &mut StageEnd)) {
        let Some(run) = self.runs.get(run_id).copied() else {
            return;
        };
        let name = &self.held.stages[run.stage].name;
        let owed = self.held.ends.iter_mut().rev().find_map(|held| {
            let read_at = held.read_at;
            match &mut held.of {
                EndOf::Stage {
                    stage,
                    start,
                    state,
                    end,
                    ..
                } if stage == name && *start == run.n => Some((*state, read_at, &mut **end)),
                _ => None,
            }
        });
        if let Some((state, read_at, end)) = owed {
            say(state, read_at, end);
        }
    }

    /// Ends the wait of the stage at `index` for room, with what it was to
    /// carry.
    fn wait_over(&mut self, index: usize) {
        let stage = &mut self.held.stages[index];
        stage.wait_recorded = None;
        crate::start::end_wait(stage);
    }

    /// Puts each stage that a failed readiness holds back in its wait on
    /// it, or lets each go once the readiness passed: a kind's first stage,
    /// the one that a retry runs again, or each session of a statechart that
    /// has not run
    /// (a-failed-readiness-holds-the-first-stage-unless-its-kind-goes-on).
    fn stand_unready(&mut self, at: Seconds) {
        let held = &mut self.held;
        // No stage goes on once the work ended.
        if !matches!(held.phase, Phase::Making { .. } | Phase::Live) {
            return;
        }
        let failed = held.unready();
        let (chart, current) = (held.chart.is_some(), held.current);
        for (index, stage) in held.stages.iter_mut().enumerate() {
            let due = chart || index == 0 || current == Some(index);
            match stage.state {
                StageState::NotReached if failed && due => {
                    put(stage, StageState::WaitingOnReadiness, at)
                }
                StageState::WaitingOnReadiness if !failed => put(stage, StageState::NotReached, at),
                _ => {}
            }
        }
    }

    /// Records the end `of` that a wait past its limit makes, once.
    fn report(&mut self, of: EndOf, at: Seconds) {
        if !self.held.ends.iter().any(|end| end.same(&of)) {
            self.held.ends.push(EndHeld {
                of,
                read_at: at,
                delivery_recorded: false,
                answer: None,
                claim: None,
            });
        }
    }

    /// Reads the move that the place waits on its caller for from its
    /// stages, its submission and its questions, while a wait on a person
    /// stands. An earlier version of flume had a place whose kind lands
    /// nothing wait at its kind's end for its caller's done. That wait, and
    /// its stall, stand as its events say until the next write of the place
    /// ends it, though the place is over by itself there now.
    pub(super) fn read_waiting(&mut self) {
        let Some(wait) = self.waits.iter().find(|wait| wait.caller) else {
            self.held.waiting = None;
            return;
        };
        let (since, stalled, words) = (wait.since, wait.overdue, wait.words.clone());
        let earlier = || {
            crate::machine::asks::runs::at_its_end(&self.held)
                .then(|| crate::status::waits_for_done(Some(since)))
        };
        let on = crate::status::waiting_on(&self.held, Some(0)).or_else(earlier);
        self.held.waiting = on.map(|mut on| {
            on.since = Some(since);
            // No state of the stage says what it waits for.
            if on.why == Waits::KindWaits {
                on.words = words.or(on.words);
            }
            Waiting { on, stalled }
        });
    }

    /// The submission before the one that an act begins, whose end nobody
    /// read, kept among the earlier ones until it is.
    fn submission_replaced(&mut self) {
        let submission = &mut self.held.submission;
        let open = submission.verdict.is_none() && submission.submits > 0;
        let Some(id) = submission.id.take() else {
            return;
        };
        let known = submission.earlier.iter().any(|one| one.id == id);
        if open && !known {
            submission.earlier.push(EarlierSubmission {
                submit: submission.submits,
                id: id.clone(),
                replaced: false,
                verdict: None,
                sent: submission.sent.clone(),
            });
        }
        submission.before = Some(id);
    }

    /// The last look at the agent of the current run of the stage at
    /// `index`.
    pub(super) fn looked(&self, index: usize) -> Look {
        let run = self.current_run(index);
        let resume = self.held.stages[index].start.as_ref();
        let resume = resume.map_or(0, |start| start.identity.resume);
        run.and_then(|run| self.looks.get(&(run.to_string(), resume)))
            .cloned()
            .unwrap_or_default()
    }

    fn act_started(&mut self, of: &v10::ExternalCallStarted, files: Files) -> Seconds {
        let given = &of.input_file.0;
        let kind = spelled(&of.call_type);
        let prompt = kind == "send_message" && read::<Sending>(files, given).is_some();
        match (kind.as_str(), of.run_id.0.as_deref()) {
            // Its `PromptSent` says the rest.
            ("send_message", _) if prompt => {}
            ("submit", _) => {
                let entry = read::<EntryBefore>(files, given).unwrap_or_default();
                let submission = &mut self.held.submission;
                submission.id = submission.id.take().or(entry.own);
                self.submission_replaced();
                if let Some(chart) = &mut self.held.chart {
                    chart.again = None;
                }
                let submission = &mut self.held.submission;
                submission.submitting = true;
                submission.due = false;
                submission.cut_off = false;
                submission.request = None;
                submission.request_read = None;
                submission.verdict = None;
                submission.onto = None;
                submission.waiting = None;
                submission.waiting_since = None;
                submission.landing_refused = false;
                submission.sent = None;
                submission.past_refusal = false;
                submission.before = entry.before.or(submission.before.take());
            }
            ("run_setup", _) => {
                self.setup = LastSetup::Runs { stepped: false };
                // A setup that began can have stood something up before its
                // first step ended. One of a kind that runs no agent runs
                // nothing.
                self.made_ready |= !runs_no_agent(&self.held.place.kind);
            }
            ("merge_base_branch", _) => {
                let take = &mut self.held.take;
                take.asking = true;
                take.cut_off = false;
                if let Some(previous) = take.id.take() {
                    take.before = Some(previous);
                }
                take.request = None;
                take.verdict = None;
                take.held = None;
                take.fix_waits = false;
                take.head = None;
                let entry = read::<EntryBefore>(files, given).unwrap_or_default();
                take.before = entry.before.or(take.before.take());
            }
            ("remove_worktree", _) => {
                if let Phase::Over { kept, .. } = &mut self.held.phase {
                    *kept = None;
                }
            }
            ("create_worktree", _) => {
                self.held.phase = Phase::Making {
                    by: of.call_id.to_string(),
                }
            }
            ("send_message", Some(run_id)) if given.is_some() => {
                // Whether its words were sent since is known in memory
                // alone, so a restart reads them as sent, and looks for them
                // in the agent before the answer is taken again.
                let claim = read::<AnswerClaim>(files, given).map(|claim| AnswerClaim {
                    sent: claim.handed.then_some(at(&of.at)),
                    ..claim
                });
                if let Some(end) = self.stopped_short(run_id) {
                    end.claim = claim;
                }
            }
            ("close_agent", Some(run_id)) if given.is_some() => {
                if let Some(Hibernates { why }) = read(files, given) {
                    self.hibernation_claimed(run_id, at(&of.at), why);
                }
            }
            ("send_message", Some(run_id)) => {
                let began = at(&of.at);
                if let Some(start) = self.start_of(run_id) {
                    start.handing = Some(began);
                }
            }
            ("open_agent", Some(run_id)) => {
                let act = of.call_id.to_string();
                if let Some(start) = self.start_of(run_id) {
                    start.opening = Some(act);
                }
            }
            _ => {}
        }
        self.acts.push(OpenAct {
            id: of.call_id.to_string(),
            kind,
            stage: of.stage.0.clone(),
            run_id: of.run_id.0.clone(),
            limit: u64::try_from(*of.limit_seconds).unwrap_or_default(),
            cause: of.cause.to_string(),
            at: at(&of.at),
            given: given.is_some(),
            prompt,
        });
        at(&of.at)
    }

    fn act_ended(&mut self, of: &v10::ExternalCallFinished, files: Files) -> Seconds {
        let done = matches!(of.outcome, v10::CallOutcome::Done);
        let words = text_of(files, &of.external_message);
        let Some(index) = self.acts.iter().position(|act| act.id == *of.call_id) else {
            return at(&of.at);
        };
        let act = self.acts.remove(index);
        match (act.kind.as_str(), act.run_id.as_deref()) {
            // An act that ended with no answer leaves its submit due again,
            // and its take to be read in the merge queue's records.
            ("submit", _) => {
                let submission = &mut self.held.submission;
                submission.submitting = false;
                if !done {
                    submission.cut_off = true;
                    submission.due = true;
                } else if let Some(file) = read::<Sent>(files, &of.result_file.0) {
                    submission.sent = Some(file.sent);
                }
                // One whose time ran out got no answer: the next waits a
                // while.
                if matches!(of.outcome, v10::CallOutcome::TimedOut) {
                    let earlier = submission.unanswered.as_ref();
                    submission.unanswered = Some(SubmitUnanswered {
                        times: earlier.map_or(0, |earlier| earlier.times) + 1,
                        at: at(&of.at),
                        words: words.unwrap_or_default(),
                    });
                }
            }
            ("create_worktree", _) if done => self.made = Some(act.id),
            ("run_setup", _) => {
                let stepped = self.setup == LastSetup::Runs { stepped: true };
                self.setup = match of.outcome {
                    v10::CallOutcome::TimedOut => {
                        self.made_ready = true;
                        LastSetup::PastLimit(words.clone().unwrap_or_default())
                    }
                    _ if done || stepped => LastSetup::Ended,
                    _ => LastSetup::CutOff,
                };
                // One that passed with no step to run has none of an earlier
                // one's either.
                if done && !stepped {
                    self.held.readiness.steps.clear();
                }
                if self.setup == LastSetup::Ended {
                    self.stand_unready(at(&of.at));
                }
            }
            ("merge_base_branch", _) if done => self.held.take.asking = false,
            ("merge_base_branch", _) => self.held.take.cut_off = true,
            // The terminal took the prompt, or its bound passed with no
            // answer: its receipt is read from now on.
            ("send_message", Some(run_id)) if act.prompt => {
                let start = self.start_of(run_id).filter(|start| {
                    done && start.prompt.received_at.is_none() && start.begun_at.is_none()
                });
                if let Some(last) = start.and_then(|start| start.prompt.sendings.last_mut()) {
                    *last = at(&of.at);
                }
            }
            ("send_message", Some(run_id)) if act.given => {
                if let Some(end) = self.stopped_short(run_id) {
                    end.claim = None;
                }
            }
            ("close_agent", Some(run_id)) if act.given => {
                if !done {
                    self.hibernation_let_go(run_id);
                    self.not_closed(words);
                }
            }
            ("send_message", Some(run_id)) => {
                if let Some(start) = self.start_of(run_id) {
                    start.handing = None;
                }
            }
            ("open_agent", Some(run_id)) => {
                let passed = read::<Passed>(files, &of.result_file.0).map(|of| of.passed);
                if let Some(start) = self.start_of(run_id) {
                    start.opening = None;
                    if let (Some(own), Some(passed)) = (&mut start.own, passed) {
                        own.passed = Some(passed);
                    }
                }
            }
            ("close_agent", Some(_)) if !done => self.not_closed(words),
            ("remove_worktree", _) if !done => match &mut self.held.phase {
                Phase::Over { kept, .. } => {
                    *kept = words.map(|words| {
                        let kept = read::<Kept>(files, &of.result_file.0);
                        kept.unwrap_or(Kept::Unreadable { reason: words })
                    });
                }
                Phase::Gone { stopped, .. } => *stopped = words,
                _ => {}
            },
            _ => {}
        }
        at(&of.at)
    }

    fn ended(&mut self, of: &v10::PlaceEnded, files: Files) -> Seconds {
        let read_at = at(&of.at);
        if matches!(of.outcome, v10::Ended::Refused) {
            self.refused = true;
            return read_at;
        }
        let over = match of.outcome {
            v10::Ended::Landed => Over::Landed {
                commit: revision(of.landed_revision.as_deref().unwrap_or_default()),
            },
            v10::Ended::Done => Over::Done,
            v10::Ended::Dropped | v10::Ended::Refused => Over::Dropped,
        };
        let words = text_of(files, &of.reason);
        // One with nothing to land names the head that it was read at, and any
        // other end that of the branch flume keeps.
        if let Some(words) = words {
            let head = revision_of(&of.branch_head.0);
            let of = match *of.had_nothing_to_land {
                true => EndOf::Nothing { words, head },
                false => EndOf::Over {
                    over: over.clone(),
                    words: Some(words),
                    head,
                },
            };
            self.report(of, read_at);
        }
        self.held.phase = Phase::Over { over, kept: None };
        self.held.waiting = None;
        self.held.submission.due = false;
        self.waits.clear();
        if let Some(trace) = &mut self.held.trace {
            trace.ended = Some(read_at);
        }
        for stage in &mut self.held.stages {
            stage.wait_recorded = None;
        }
        read_at
    }

    fn sent_back(&mut self, of: &v10::WorkSentBack, files: Files) -> Seconds {
        let words = text_of(files, &of.correction_needed);
        let n = count(*of.sent_back_count);
        match of.sent_back_by {
            v10::SentBackSource::Submission => {
                if let Some(chart) = &mut self.held.chart {
                    self.held.submission.send_backs += 1;
                    if words.is_some() {
                        chart.words = words.clone();
                    }
                }
            }
            v10::SentBackSource::LaterStage => {
                if let Some(chart) = &mut self.held.chart {
                    // The event names the stage that works next, and the
                    // transition before it says which stage found the work.
                    if !self.finders.is_empty() {
                        let found_by = self.finders.remove(0);
                        chart.stages.entry(found_by).or_default().send_backs += 1;
                    }
                    chart.words = words.clone();
                }
            }
            v10::SentBackSource::Decision => {
                if let Some(chart) = &mut self.held.chart {
                    chart.words = words.clone();
                }
            }
        }
        if self.held.chart.is_none() {
            let index = of.stage.0.as_deref().and_then(|name| self.stage_at(name));
            self.goes_back(index, n, words, at(&of.at));
        }
        at(&of.at)
    }

    /// The words of what the place's work is sent back for, or was past its
    /// kind's bound, which the stage at `target` keeps for its next start
    /// (a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound).
    fn keeps_words(&mut self, target: usize, words: Option<String>) {
        for stage in self.held.stages.iter_mut().skip(target) {
            stage.sent_back = None;
            stage.untaken = None;
        }
        self.held.stages[target].sent_back = words;
    }

    /// The place's work sent back to the stage at `target` of a kind without
    /// a statechart, the `n`th time that it was.
    fn goes_back(&mut self, target: Option<usize>, n: u32, words: Option<String>, at: Seconds) {
        self.held.submission.send_backs = n;
        let Some(target) = target else {
            return;
        };
        self.keeps_words(target, words);
        let submission = &mut self.held.submission;
        submission.waiting = None;
        submission.waiting_since = None;
        submission.due = false;
        self.held.stages[target].counts = None;
        for stage in self.held.stages.iter_mut().skip(target) {
            put(stage, StageState::NotReached, at);
            stage.room = None;
            stage.wait_recorded = None;
            stage.made_from = None;
        }
        self.held.current = Some(target);
    }

    fn room_began(&mut self, of: &v10::StageStartDelayed, files: Files) -> Seconds {
        let began = at(&of.at);
        let Some(index) = self.stage_at(&of.stage) else {
            return began;
        };
        let carry = of.earlier_conversation.as_ref().map(|carry| CarryFrom {
            start: Identity {
                repository: self.repository.clone(),
                place: self.held.place.short(),
                stage: of.stage.to_string(),
                start: self.runs.get(&*carry.run_id).map_or(0, |run| run.n),
                resume: count(*carry.resume_number),
            },
            cause: same(&carry.reason).unwrap_or_default(),
            carry: *carry.conversation_carried,
            why: text_of(files, &carry.carry_failure_reason),
            resumed_by: carry.resumed_by.as_deref().and_then(word),
        });
        self.held.current = Some(index);
        // A wait on the caller for the stage's context goes on past this.
        let context = self
            .waits
            .iter()
            .any(|wait| wait.caller && wait.stage.as_deref() == Some(&*of.stage.0))
            .then(|| self.held.stages[index].room.as_ref()?.context.clone())
            .flatten();
        let stage = &mut self.held.stages[index];
        stage.counts = of
            .deliverable_baseline
            .as_ref()
            .map(|of| counted(files, of));
        put(stage, StageState::WaitingForRoom, began);
        // A stage that waits already waits since then.
        stage.wait_recorded = stage.since;
        stage.room = Some(RoomWait {
            words: text_of(files, &of.instructions),
            carry,
            context,
            ..RoomWait::default()
        });
        began
    }

    fn wait_began(&mut self, of: &v10::WaitStarted, files: Files) -> Seconds {
        let since = at(&of.waiting_since_at);
        let words = text_of(files, &of.reason);
        let on = spelled(&of.waiting_on);
        match on.as_str() {
            "claims_review" => {
                if let Some(index) = of.stage.0.as_deref().and_then(|name| self.stage_at(name)) {
                    // A stage that waits again keeps what its last round took.
                    let stage = &mut self.held.stages[index];
                    let taken = stage.round.as_ref().and_then(|round| round.taken);
                    let began = crate::round::began_as_told(stage, since, words.as_deref());
                    stage.round = Some(RoundHeld {
                        began,
                        since,
                        waiting: vec![],
                        unread: None,
                        taken,
                        ended: None,
                    });
                }
            }
            "places_on_branch" => self.held.take.fix_waits = true,
            "merge_queue" => {
                if let Some(contest) = of.merge_problem.as_ref() {
                    self.held.contested = Some(ContestedHeld {
                        cause: cause_of(&contest.cause),
                        queue: contest.queue_branch.to_string(),
                        with: contesters(&of.conflicting_submissions),
                        onto: revision_of(&contest.base_revision.0),
                        files: lines(files, &contest.conflicting_paths_file.0),
                        words: words.clone().unwrap_or_default(),
                        since,
                    });
                }
            }
            _ => {}
        }
        let caller = matches!(
            on.as_str(),
            "person" | "answering_agent" | "restart_after_stop"
        );
        self.waits.push(OpenWait {
            id: of.wait_id.to_string(),
            caller,
            stage: of.stage.0.clone(),
            question: of.question_id.0.clone(),
            work: of.prerequisite.as_ref().map(|work| Work {
                name: work.name.to_string(),
                repository: work.repository.0.clone(),
                place: work.place_id.0.clone(),
                installation: work.installation.0.clone(),
                channel: work.channel.0.clone(),
                soak_time: work.soak_time.0.clone(),
            }),
            since,
            words: words.clone(),
            overdue: false,
            contests: of.merge_problem.is_some(),
            fix_waits: on == "places_on_branch",
            blocked: self.held.submission.waiting.is_some(),
            reports: self.reported(of, words, since),
            on: on.clone(),
        });
        if caller {
            self.stand_unread(of, files);
            self.stand_waiting(of.stage.0.as_deref(), at(&of.at));
            self.read_waiting();
        }
        at(&of.at)
    }

    /// What the wait that `of` begins reports once it is past its limit: a
    /// message that an agent does not read, an agent's own work, an agent
    /// that outlives its run, or a branch that the merge queue holds.
    fn reported(
        &self,
        of: &v10::WaitStarted,
        words: Option<String>,
        since: Seconds,
    ) -> Option<EndOf> {
        if let Some(blocked) = of.blocked_branch.as_ref() {
            return Some(EndOf::BranchHeld {
                branch: blocked.branch.to_string(),
                check: blocked.check.to_string(),
                file: blocked.path.text.to_string(),
                since,
            });
        }
        let run = self.runs.get(of.run_id.0.as_deref()?)?;
        let stage = self.held.stages.get(run.stage)?.name.clone();
        let start = run.n;
        Some(match (&of.waiting_on, words) {
            (v10::WaitOn::AgentTasks, _) => EndOf::OwnWork {
                stage,
                start,
                since,
                tasks: of
                    .agent_tasks
                    .iter()
                    .map(|task| OwnTask {
                        id: task.id.to_string(),
                        description: None,
                        since: at_of(&task.running_since_at.0),
                    })
                    .collect(),
            },
            (v10::WaitOn::UnreadableAgent, words) => EndOf::Unread {
                stage,
                start,
                since,
                unread: words
                    .iter()
                    .flat_map(|words| words.lines())
                    .map(str::to_string)
                    .collect(),
            },
            _ => EndOf::Outlives {
                stage,
                start,
                since,
            },
        })
    }

    /// A stage due to start that the place waits on its caller for, while
    /// nothing else has it wait on them: a source of the stage's context was
    /// not read, as the wait's words say
    /// (each-wait-names-whom-or-what-it-waits-on).
    fn stand_unread(&mut self, of: &v10::WaitStarted, files: Files) {
        if crate::status::waiting_on(&self.held, Some(0)).is_some() {
            return;
        }
        let index = of.stage.0.as_deref().and_then(|name| self.stage_at(name));
        let Some(stage) = index.map(|index| &mut self.held.stages[index]) else {
            return;
        };
        if stage.state == StageState::WaitingForRoom {
            if let Some(room) = &mut stage.room {
                room.context = text_of(files, &of.reason);
            }
        }
    }

    /// A stage not reached that the place waits on its caller's word for
    /// (a-stages-end-takes-the-policy-auto-or-manual).
    fn stand_waiting(&mut self, stage: Option<&str>, at: Seconds) {
        if self.held.submission.waiting.is_some() {
            return;
        }
        let index = stage.and_then(|name| self.stage_at(name));
        let stage = index.map(|index| &mut self.held.stages[index]);
        if let Some(stage) = stage.filter(|stage| stage.state == StageState::NotReached) {
            put(stage, StageState::WaitingOnCaller, at);
        }
    }

    fn wait_changed(&mut self, of: &v10::WaitChanged, files: Files) -> Seconds {
        let words = text_of(files, &of.reason);
        let Some(wait) = self
            .waits
            .iter()
            .find(|wait| wait.id == *of.wait_id)
            .cloned()
        else {
            return at(&of.at);
        };
        match wait.on.as_str() {
            "claims_review" => {
                let index = wait.stage.as_deref().and_then(|name| self.stage_at(name));
                if let Some(round) = index.and_then(|at| self.held.stages[at].round.as_mut()) {
                    round.unread = words;
                    if of.unanswered_claim_count.is_some() {
                        round.waiting = of
                            .unanswered_claims
                            .iter()
                            .map(ToString::to_string)
                            .collect();
                    }
                }
            }
            "merge_queue" => {
                if let Some(contested) = &mut self.held.contested {
                    if let Some(words) = words {
                        contested.words = words;
                    }
                }
            }
            _ => {}
        }
        at(&of.at)
    }

    fn wait_ended(&mut self, of: &v10::WaitEnded) -> Seconds {
        let Some(index) = self.waits.iter().position(|wait| wait.id == *of.wait_id) else {
            return at(&of.at);
        };
        let wait = self.waits.remove(index);
        match wait.on.as_str() {
            "claims_review" => {
                let index = wait.stage.as_deref().and_then(|name| self.stage_at(name));
                if let Some(index) = index {
                    let stage = &mut self.held.stages[index];
                    match of.review_end_boom_entry.0 {
                        Some(taken) => {
                            if let Some(round) = &mut stage.round {
                                round.taken = u64::try_from(taken).ok();
                                round.ended = Some(at(&of.at));
                            }
                        }
                        None => stage.round = None,
                    }
                }
            }
            "merge_queue" if wait.contests => self.held.contested = None,
            "places_on_branch" => {
                self.held.take.fix_waits = false;
            }
            _ if wait.caller => {
                if wait.blocked {
                    let submission = &mut self.held.submission;
                    submission.waiting = None;
                    submission.waiting_since = None;
                    if std::mem::take(&mut submission.landing_refused) {
                        self.refusal_cause = Some(of.cause.to_string());
                    }
                }
                self.held.waiting = None;
                let rooms = self.held.stages.iter_mut();
                for room in rooms.filter_map(|stage| stage.room.as_mut()) {
                    room.context = None;
                }
            }
            _ => {}
        }
        at(&of.at)
    }

    /// A wait on the place's caller is a stall of the place, and any other
    /// reports what it says of itself.
    fn wait_overdue(&mut self, of: &v10::WaitOverdue, files: Files) -> Seconds {
        let stalled_at = at(&of.at);
        let Some(wait) = self.waits.iter_mut().find(|wait| wait.id == *of.wait_id) else {
            return stalled_at;
        };
        wait.overdue = true;
        let since = wait.since;
        if !wait.caller {
            if let Some(reports) = wait.reports.clone() {
                self.report(reports, stalled_at);
            }
            return stalled_at;
        }
        self.read_waiting();
        let Some(waiting) = &self.held.waiting else {
            return stalled_at;
        };
        let on = waiting.on.clone();
        let stop_short = crate::held::stop_short_waited(&self.held, &on);
        let of = EndOf::Stall {
            since,
            waiting: on.move_words(),
            answerer: of.answerer.0.clone(),
            stop_short: stop_short.map(Box::new),
            answerer_read: text_of(files, &of.answerer_unknown_reason).is_none(),
        };
        self.report(of, stalled_at);
        stalled_at
    }

    fn stage_started(&mut self, of: &v10::StageStarted, files: Files) -> Seconds {
        let began = at(&of.at);
        let Some(index) = self.stage_at(&of.stage) else {
            return began;
        };
        let n = count(*of.run_number);
        let run_id = of.run_id.to_string();
        self.runs.insert(run_id.clone(), Run { stage: index, n });
        let file: StartFile = read(files, &Some(of.start_file.to_string())).unwrap_or_default();
        let from = match file.from.is_empty() {
            false => file.from,
            true => of
                .setting_sources
                .iter()
                .filter_map(|of| {
                    let layer = word(&of.source)?;
                    let given = Given {
                        layer,
                        value: String::new(),
                        file: None,
                    };
                    Some((of.setting.to_string(), given))
                })
                .collect(),
        };
        let account = of.account.0.as_ref().map(|name| AccountHeld {
            pool: of.pool.0.clone().unwrap_or_default(),
            name: name.clone(),
            from: of
                .account_source
                .as_deref()
                .and_then(word)
                .unwrap_or(AccountFrom::Strategy),
            pool_from: file.pool_from,
        });
        let counts = of
            .deliverable_baseline
            .as_ref()
            .map(|of| counted(files, of));
        let head = revision(of.branch_head.as_deref().unwrap_or_default());
        self.held.current = Some(index);
        self.repository.clone_from(&file.repository);
        let boom = file
            .boom
            .or_else(|| boom_entry(files, &of.boom_entry, &of.boom_entry_unread_reason));
        let own = Counted {
            start: n,
            at: began,
            head: head.clone(),
            made_from: size(*of.recorded_item_count),
            boom: boom.clone(),
        };
        let identity = Identity {
            repository: self.repository.clone(),
            place: self.held.place.short(),
            stage: of.stage.to_string(),
            start: n,
            resume: 0,
        };
        let conversation = of
            .earlier_conversation
            .as_ref()
            .map(|carried| Conversation {
                from: count(*carried.run_number),
                cause: same(&carried.reason).unwrap_or_default(),
                carried: *carried.conversation_carried,
                why: text_of(files, &carried.carry_failure_reason),
            });
        let stage = &mut self.held.stages[index];
        let carries = crate::amendments::carried(stage.start.as_ref(), conversation.as_ref());
        put(stage, StageState::Starting, began);
        stage.starts = stage.starts.max(n);
        stage.refused_part = None;
        stage.refused_setting = None;
        stage.end = None;
        stage.room = None;
        stage.wait_recorded = None;
        stage.round = None;
        stage.made_from = None;
        // The stage counts from its first start since it last delivered.
        stage.counts = stage.counts.take().or_else(|| counts.clone()).or(Some(own));
        if let Some(of) = &file.terminal {
            let named = self.terminals_named.entry(of.profile.clone());
            named.or_insert(of.from);
        }
        stage.start = Some(StartHeld {
            command: *of.runs_command,
            n,
            started_at: began,
            start_head: head.clone(),
            made_from: size(*of.recorded_item_count),
            words: text_of(files, &of.instructions),
            identity,
            secret: Secret::default(),
            program: file.program,
            settings: file.settings.clone(),
            from,
            account,
            start_record: file.start_record,
            holds: file.holds,
            standing: file.standing,
            parts: file.parts,
            record: None,
            prompt: Prompt {
                text: file.prompt,
                carried: file.carried,
                ..Prompt::default()
            },
            begun_at: None,
            inbox: None,
            first_quiet: None,
            last_head: head,
            last_head_move: began,
            past_limit: false,
            printed: None,
            group: file.group.or_else(|| {
                of.task_group.as_ref().map(|group| GroupHeld {
                    index: size(*group.index),
                    number: group.written_number.0.clone(),
                    ..GroupHeld::default()
                })
            }),
            may_name: of
                .allowed_addressees
                .iter()
                .map(|name| name.to_string())
                .collect(),
            opening: None,
            dialog: None,
            conversation,
            // An agent opened beside a pane opens in no session of its own.
            session: file.settings.beside.is_none().then(|| SessionHeld {
                name: of.session_name.0.clone(),
                from: of
                    .session_source
                    .as_deref()
                    .and_then(word)
                    .unwrap_or(SessionFrom::Own),
            }),
            label: file.label.or_else(|| {
                Some(LabelHeld {
                    name: of.label.0.clone()?,
                    from: of.label_source.as_deref().and_then(word)?,
                    selector: None,
                })
            }),
            terminal: file.terminal,
            stream: Some(of.stream.to_string()),
            own: file.own,
            answered: 0,
            amendments: file.amendments,
            carries,
            hibernated: None,
            resumes: vec![],
            handing: None,
            counts,
            boom,
            asked: None,
            span: Some(span_id(&run_id)),
            asking_since: None,
            waiting_read: None,
            unread_since: None,
            own_work_since: None,
            named: false,
            unanswered: None,
            observed: None,
            outlives_since: None,
            ended_quiet_at: None,
            stop_asked: false,
            word_at: None,
        });
        began
    }

    /// The set that the stop-short of `of` asked where it is one told again,
    /// as the end that it was told with first holds it.
    fn set_asked(&self, of: &v10::StageEnded, files: Files) -> Option<QuestionSet> {
        let run = self.runs.get(&*of.run_id)?;
        let stage = &self.held.stages[run.stage];
        let name = &stage.name;
        let words = text_of(files, &of.closing_message);
        let held = stage.start.as_ref().map_or(0, |start| start.answered);
        let count = count(*of.answer_count).max(held);
        self.held.ends.iter().rev().find_map(|end| match &end.of {
            EndOf::Stage {
                stage,
                start,
                state: StageState::EndedShort,
                answered,
                end,
                ..
            } if stage == name && *start == run.n && *answered == count && end.words == words => {
                end.set.clone()
            }
            _ => None,
        })
    }

    /// Whether `of` ends its run short on another question than the one that
    /// stands unanswered under the key that the run's next end has. One that
    /// says the same is told again. Where flume ended the run itself before,
    /// the event of the question says it by its key ([`Self::asked_anew`]).
    fn asks_another(&self, of: &v10::StageEnded, files: Files) -> bool {
        let Some(index) = self.index_of_run(&of.run_id) else {
            return false;
        };
        let stage = &self.held.stages[index];
        let Some(start) = &stage.start else {
            return false;
        };
        let needs: Option<StopKind> = of.stop_short_reason.as_deref().and_then(word);
        let words = text_of(files, &of.closing_message);
        matches!(of.outcome, v10::Outcome::EndedShort)
            && self.held.ends.iter().any(|end| {
                let open = end.answer.is_none();
                matches!(&end.of, EndOf::Stage { stage: name, start: n, state: StageState::EndedShort, answered, end, .. }
                    if open && *name == stage.name && *n == start.n && *answered == start.answered
                        && (needs == Some(StopKind::FoundWork) || !end.is_flumes_own())
                        && (&end.words, end.needs, &end.addressee)
                            != (&words, needs, &of.addressee.0))
            })
    }

    /// The question `key` was asked: where it is the next of the run that
    /// stands ended short on it, and no end has that key yet, the run asks it
    /// in place of the one before, which said the same in its text.
    fn asked_anew(&mut self, key: &str, asked: Seconds) {
        let Ok(EndKey::Stage {
            stage,
            start: n,
            state: StageState::EndedShort,
            answered,
        }) = key.parse()
        else {
            return;
        };
        let ours = self.held.stages.iter_mut().find(|held| {
            held.name == stage
                && held.state == StageState::EndedShort
                && held.start.as_ref().is_some_and(|start| start.n == n)
        });
        let Some(held) = ours else {
            return;
        };
        if let Some(start) = held.start.as_mut().filter(|of| answered > of.answered) {
            start.answered = answered;
            held.since = Some(asked);
        }
    }

    fn stage_ended(&mut self, of: &v10::StageEnded, files: Files) -> Seconds {
        let ended = at(&of.at);
        let another = self.asks_another(of, files);
        self.run_ends.insert(of.run_id.to_string(), *of.end_number);
        let asked = self.set_asked(of, files);
        let Some(stage) = self.running(&of.run_id) else {
            return ended;
        };
        let state = match of.outcome {
            v10::Outcome::Delivered if *of.runs_again => StageState::Repeating,
            v10::Outcome::Delivered => StageState::Delivered,
            v10::Outcome::EndedShort => StageState::EndedShort,
            v10::Outcome::Finished => StageState::Finished,
            v10::Outcome::Lost => StageState::Lost,
            v10::Outcome::NeverBegun => StageState::NeverBegun,
            v10::Outcome::Failed => StageState::Failed,
        };
        let group = stage.start.as_ref().and_then(|start| start.group.clone());
        let unsettled = of.settings_difference.as_ref().map(|missing| {
            let difference = v10::SettingsDifference {
                differing_variables: missing.differing_variables.clone(),
                missing_variables: missing.missing_variables.clone(),
                actual_mode: missing.actual_mode.clone(),
                process_differs: missing.process_differs.clone(),
                program_differs: missing.program_differs.clone(),
                session_differs: missing.session_differs.clone(),
            };
            let mode = mode_began(&missing.actual_mode.0, stage.start.as_ref());
            Box::new(settings_differ(&difference, mode))
        });
        let closing = text_of(files, &of.closing_message);
        let exit = of.exit_code.0.and_then(|code| i32::try_from(code).ok());
        // The store holds an exit that its kind took as a failed run's end,
        // or an exit 0 as a delivered run's, whose words say where it went.
        let went_to = exit
            .filter(|_| matches!(state, StageState::Failed | StageState::Delivered))
            .zip(closing.as_deref())
            .and_then(|(exit, words)| crate::command::went_to(&stage.name, exit, words));
        // A good end closes with its agent's last words, which are the
        // event's alone and no words of the end. A command has no agent, so
        // what its delivered run closes with is the end's own, as are the
        // words of a finish with no deliverable made.
        let good = matches!(
            state,
            StageState::Delivered | StageState::Finished | StageState::Repeating
        );
        let words = closing.filter(|words| {
            let owed_nothing = state == StageState::Finished && says_it_owes_nothing(words);
            !good || went_to.is_some() || owed_nothing
        });
        let state = match went_to {
            Some(_) if state == StageState::Failed => StageState::Exited,
            _ => state,
        };
        let ran = (of.exit_code.is_some() || of.output_file.is_some()).then(|| Ran {
            exit,
            output: of
                .output_file
                .as_deref()
                .and_then(|file| files.file(file))
                .unwrap_or_default(),
            went_to,
        });
        // An end that is told again asks what it asked, also where its agent
        // slept and was woken since, which leaves it to the ends.
        let set = stage.end.take().filter(|end| end.words == words);
        let set = set.and_then(|end| end.set).or(asked);
        let counted = count(*of.answer_count);
        if let Some(start) = &mut stage.start {
            // A question asked in place of an open one has the next key, and
            // the stage stands on it from its own time. An earlier flume
            // counted it among the answers.
            let next = match another {
                true => counted.max(start.answered + 1),
                false => counted,
            };
            if next > start.answered {
                start.answered = next;
                stage.since = None;
            }
        }
        stage.end = Some(StageEnd {
            set,
            head: revision_of(&of.branch_head.0),
            report: of.report_file.as_deref().and_then(|file| files.file(file)),
            words,
            needs: of.stop_short_reason.as_deref().and_then(word),
            addressee: of.addressee.0.clone(),
            last_words: of
                .last_words_file
                .as_deref()
                .and_then(|file| files.file(file)),
            commits: of
                .undelivered_commits
                .iter()
                .map(|commit| revision(commit))
                .collect(),
            commit_count: count(*of.undelivered_commit_count),
            screen: None,
            made: read(files, &of.recorded_items_file.0).unwrap_or_default(),
            group: of.task_group.as_ref().and(group).map(Box::new),
            unsettled,
            left_in_pane: false,
            open_until: None,
            closed: None,
            idle_since: None,
            no_round_on: of.claims_origin_without_review.0.clone(),
            ran,
        });
        if matches!(state, StageState::Delivered | StageState::Finished) {
            stage.counts = None;
        }
        // A repetition with a task group left records no end of its stage.
        if state == StageState::Repeating {
            stage.end = None;
        }
        // An agent stops short on words that it read, also where no receipt
        // of its prompt was read before.
        if state == StageState::EndedShort {
            stage.untaken = None;
        }
        put(stage, state, ended);
        if let Some(index) = self.index_of_run(&of.run_id) {
            ended_by_word(&mut self.held, index);
        }
        ended
    }

    fn resumed(&mut self, of: &v10::SessionResumed, files: Files) -> Seconds {
        let began = at(&of.at);
        let by = same(&of.resumed_by).unwrap_or(ResumedBy::Caller);
        let resume = count(*of.resume_number);
        let file: ResumeFile = read(files, &Some(of.start_file.to_string())).unwrap_or_default();
        if let Some(of) = &file.start.terminal {
            let named = self.terminals_named.entry(of.profile.clone());
            named.or_insert(of.from);
        }
        if let Some(stage) = self.running(&of.run_id) {
            // The resume of a refused stage is that stage's start made.
            stage.refused_part = None;
            stage.refused_setting = None;
            stage.end = None;
            stage.room = None;
            if let Some(start) = &mut stage.start {
                let identity = Identity {
                    resume,
                    ..start.identity.clone()
                };
                let mut resumes = std::mem::take(&mut start.resumes);
                resumes.push(ResumeHeld {
                    at: began,
                    by,
                    identity: identity.clone(),
                    words: file.with.clone(),
                    conversation: file.conversation.clone().unwrap_or(Conversation {
                        from: start.n,
                        cause: CarryCause::Hibernated,
                        carried: true,
                        why: None,
                    }),
                });
                let head = file.head.clone().unwrap_or(start.last_head.clone());
                let made = file.start.clone();
                let carries = crate::amendments::resumed(start, file.conversation.as_ref());
                *start = StartHeld {
                    started_at: began,
                    words: file.words.clone(),
                    identity,
                    secret: Secret::default(),
                    program: file.start.program.clone(),
                    settings: made.settings,
                    from: made.from,
                    account: file.account.clone(),
                    start_record: made.start_record,
                    holds: made.holds,
                    standing: made.standing,
                    parts: made.parts,
                    record: None,
                    prompt: Prompt {
                        text: made.prompt,
                        carried: made.carried,
                        ..Prompt::default()
                    },
                    begun_at: None,
                    inbox: None,
                    first_quiet: None,
                    last_head: head,
                    last_head_move: began,
                    past_limit: false,
                    printed: None,
                    may_name: file.may_name.clone(),
                    opening: None,
                    dialog: None,
                    conversation: file.conversation.clone(),
                    session: file.session.clone(),
                    label: made.label,
                    terminal: made.terminal,
                    stream: file.stream.clone(),
                    own: made.own,
                    amendments: made.amendments,
                    carries,
                    hibernated: None,
                    resumes,
                    handing: None,
                    asking_since: None,
                    waiting_read: None,
                    unread_since: None,
                    own_work_since: None,
                    named: false,
                    unanswered: None,
                    observed: None,
                    outlives_since: None,
                    ended_quiet_at: None,
                    stop_asked: false,
                    word_at: None,
                    counts: file.counts.clone(),
                    ..start.clone()
                };
            }
        }
        self.stand(&of.run_id, StageState::Starting, began);
        began
    }

    fn hibernates(&mut self, run_id: &str, since: Seconds, why: HibernatedBy) {
        if let Some(start) = self.start_of(run_id) {
            let account = start.account.as_ref().map(|account| account.name.clone());
            // One that hibernated for another reason hibernates anew.
            if start.hibernated.as_ref().is_none_or(|held| held.why != why) {
                start.hibernated = Some(HibernationHeld {
                    since,
                    why,
                    account,
                });
            }
            start.first_quiet = None;
        }
    }

    /// The agent of `run_id` is being closed, for its stage to hibernate.
    fn hibernation_claimed(&mut self, run_id: &str, since: Seconds, why: HibernatedBy) {
        if let Some(start) = self.start_of(run_id) {
            start.hibernated = Some(HibernationHeld {
                since,
                why,
                account: start.account.as_ref().map(|account| account.name.clone()),
            });
        }
        let stage = self.running(run_id);
        if let Some(end) = stage
            .filter(|stage| stage.state == StageState::EndedShort)
            .and_then(|stage| stage.end.as_mut())
        {
            end.closed.get_or_insert(flume_seams::SessionClosed {
                at: since,
                by: ClosedBy::Hibernated,
                ended_at: None,
                left_in_pane: false,
            });
        }
    }

    /// The agent of `run_id` refused its close, so nothing hibernates.
    /// An agent did not take its end, as `words` say. The same failure again,
    /// right after itself, is not repeated.
    fn not_closed(&mut self, words: Option<String>) {
        if words.is_some() && self.held.failures.last() != words.as_ref() {
            self.held.failures.extend(words);
        }
    }

    fn hibernation_let_go(&mut self, run_id: &str) {
        if let Some(start) = self.start_of(run_id) {
            start.hibernated = None;
        }
        if let Some(end) = self.end_of(run_id) {
            if end.closed.is_some_and(|of| of.by == ClosedBy::Hibernated) {
                end.closed = None;
            }
        }
    }

    /// The newest stop-short of `run_id` that has no answer.
    fn stopped_short(&mut self, run_id: &str) -> Option<&mut EndHeld> {
        let run = self.runs.get(run_id).copied()?;
        let name = self.held.stages[run.stage].name.clone();
        self.held.ends.iter_mut().rev().find(|end| {
            end.answer.is_none()
                && matches!(
                    &end.of,
                    EndOf::Stage { stage, start, state: StageState::EndedShort, .. }
                        if *stage == name && *start == run.n
                )
        })
    }

    /// The stop-short of the question `key` asked `set`, or one text and no
    /// set: no other event says it of the end, which the same turn made, and
    /// which can have the words of the set before it.
    fn asked_as(&mut self, key: &str, set: Option<QuestionSet>) {
        let HeldState { ends, stages, .. } = &mut self.held;
        let of = ends.iter_mut().rev().map(|end| &mut end.of);
        for of in of.filter(|of| of.end_key().to_string() == key) {
            let EndOf::Stage {
                stage, start, end, ..
            } = of
            else {
                continue;
            };
            end.set.clone_from(&set);
            let ours = stages.iter_mut().find(|held| {
                held.name == *stage
                    && held.state == StageState::EndedShort
                    && held.start.as_ref().is_some_and(|held| held.n == *start)
            });
            if let Some(end) = ours.and_then(|held| held.end.as_mut()) {
                end.set = set;
            }
            return;
        }
    }

    fn answer_received(&mut self, of: &v10::AnswerReceived, files: Files) -> Seconds {
        let received = at(&of.at);
        let words = text(files, &of.answer_text);
        let act = match of.delivery_method {
            v10::AnswerAct::Message => Act::Message,
            v10::AnswerAct::Retry => Act::Retry,
        };
        let asked = of.deliverable_baseline.as_ref().map(|from| Ask {
            at: at(&from.started_at),
            head: revision(from.branch_head.as_deref().unwrap_or_default()),
            made_from: size(*from.recorded_item_count),
            boom: boom_entry(files, &from.boom_entry, &from.boom_entry_unread_reason),
        });
        self.question_answered(&of.question_id);
        let Some(run) = self.runs.get(&*of.run_id).copied() else {
            return received;
        };
        let name = self.held.stages[run.stage].name.clone();
        let sent_at = at_of(&of.sent_at.0);
        let answered = self.held.ends.iter_mut().rev().find(|end| {
            matches!(&end.of, EndOf::Stage { stage, start, .. } if *stage == name && *start == run.n)
        });
        if let Some(end) = answered {
            let key = of.end_key.as_ref().map(|_| end.of.end_key());
            // It was given when it was claimed.
            let given = end.claim.take().map_or(received, |claim| claim.at);
            end.answer = Some(AnswerHeld {
                words: words.clone(),
                answers: of.answers.as_ref().map(Answers::from),
                act,
                at: given,
                session: sent_at.map(|sent_at| Handed {
                    sent_at,
                    received_at: received,
                }),
                by: of.answered_by.0.clone(),
                key,
                typed: of.typed.as_ref().map(|typed| TypedHeld {
                    host: typed.host.0.clone(),
                    prompts: typed
                        .prompts
                        .iter()
                        .map(|prompt| TypedPrompt {
                            words: text(files, &prompt.text),
                            at: at(&prompt.typed_at),
                        })
                        .collect(),
                }),
            });
        }
        if sent_at.is_some() {
            if let Some(stage) = self.running(&of.run_id) {
                stage.end = None;
                if let Some(start) = &mut stage.start {
                    start.answered += 1;
                    start.asked = asked;
                    start.first_quiet = None;
                }
            }
            self.stand(&of.run_id, StageState::Begun, received);
        } else if let Some(stage) = self.running(&of.run_id) {
            // The hibernated session takes it at its resume, and its words
            // are kept until an agent read them.
            let question = stage.end.as_ref().and_then(|end| end.words.clone());
            if let Some(start) = stage.start.as_mut().filter(|of| of.hibernated.is_some()) {
                start.answered += 1;
                start.asked = asked;
                stage.untaken = Some(Untaken {
                    question: Some(question.unwrap_or_default()),
                    words: Some(words),
                });
            }
        }
        received
    }

    /// A person asked back on a question, which ends with no answer: the run
    /// that asked it goes on with their words, and counts from what it did
    /// before (a-deliverable-counts-only-when-made-since-its-stages-last-ask).
    fn asked_back(&mut self, of: &v10::QuestionAskedBack, files: Files) -> Seconds {
        let received = at(&of.at);
        self.question_answered(&of.question_id);
        let mut asked = self.questions.iter();
        let key = asked.find(|(_, question)| question.id == *of.question_id);
        let Some(key) = key.map(|(key, _)| key.clone()) else {
            return received;
        };
        let HeldState { ends, stages, .. } = &mut self.held;
        let mut ends = ends.iter_mut().rev();
        let Some(end) = ends.find(|end| end.of.end_key().to_string() == key) else {
            return received;
        };
        let EndOf::Stage { stage, start, .. } = &end.of else {
            return received;
        };
        let run = stages.iter_mut().find(|held| {
            held.name == *stage && held.start.as_ref().is_some_and(|held| held.n == *start)
        });
        let asleep = run.as_ref().is_some_and(|stage| {
            let start = stage.start.as_ref();
            start.is_some_and(|start| start.hibernated.is_some())
        });
        let words = text(files, &of.words);
        let claim = end.claim.take();
        // One posted before, whose take went since, was read in its session.
        let handed = claim.as_ref().map_or(!asleep, |claim| claim.handed);
        let picked = Answers::from(&of.picked);
        end.answer = Some(AnswerHeld {
            words: words.clone(),
            answers: (picked != Answers::none()).then_some(picked),
            act: Act::AskBack,
            at: claim.map_or(received, |claim| claim.at),
            session: handed.then_some(Handed {
                sent_at: received,
                received_at: received,
            }),
            by: of.asked_by.0.clone(),
            key: Some(end.of.end_key()),
            typed: None,
        });
        let Some(stage) = run else {
            return received;
        };
        if handed {
            stage.end = None;
            if let Some(start) = &mut stage.start {
                start.answered += 1;
                start.first_quiet = None;
            }
            put(stage, StageState::Begun, received);
        } else if asleep {
            let question = stage.end.as_ref().and_then(|end| end.words.clone());
            if let Some(start) = &mut stage.start {
                start.answered += 1;
            }
            stage.untaken = Some(Untaken {
                question: Some(question.unwrap_or_default()),
                words: Some(crate::acts::asked_back_words(&words, &of.question_id)),
            });
        }
        received
    }

    fn queued(&mut self, of: &v10::SubmissionQueued) -> Seconds {
        let submission = &mut self.held.submission;
        submission
            .earlier
            .retain(|one| Some(&one.id) != of.merge_queue_number.0.as_ref());
        // One that the merge queue refused takes the place of none.
        if of.merge_queue_number.is_some() || of.queue_request_id.is_some() {
            for one in &mut submission.earlier {
                one.replaced = true;
            }
        }
        submission.submits = count(*of.submission_number);
        submission.id = of.merge_queue_number.0.clone();
        submission.request = of.queue_request_id.0.clone();
        submission.before = of.previous_merge_queue_number.0.clone();
        submission.verdict = None;
        submission.onto = None;
        submission.waiting = None;
        submission.waiting_since = None;
        submission.landing_refused = false;
        submission.due = false;
        submission.cut_off = false;
        submission.unanswered = None;
        submission.unread = None;
        submission.request_read = of.queue_request_id.as_ref().map(|_| at(&of.at));
        at(&of.at)
    }

    fn submission_ended(&mut self, of: &v10::SubmissionEnded, files: Files) -> Seconds {
        let submit = count(*of.submission_number);
        // One of which the merge queue holds no record any more goes, and is
        // told to nobody.
        if matches!(of.outcome, v10::Verdict::NoRecord) {
            let earlier = &mut self.held.submission.earlier;
            earlier.retain(|one| one.submit != submit);
            return at(&of.at);
        }
        let read = verdict(
            files,
            &Ending {
                outcome: &of.outcome,
                commit: &of.landed_revision.0,
                words: &of.merge_queue_message,
                files_file: &of.conflicting_paths_file.0,
                place_removed: *of.worktree_removed,
                branch_removed: *of.branch_removed,
            },
        );
        let submission = &mut self.held.submission;
        // One that the merge queue refused as it was asked is counted by its
        // end alone.
        let refused = matches!(of.outcome, v10::Verdict::Refused);
        if refused && submit > submission.submits {
            submission.submits = submit;
            submission.due = false;
        }
        let earlier = submission.earlier.iter().any(|one| one.submit == submit);
        if earlier || submit != submission.submits {
            // The withdrawal of one that a later submission replaced is
            // flume's own, and is told to nobody.
            if read == Verdict::Withdrawn {
                let own = |one: &EarlierSubmission| one.submit == submit && one.replaced;
                submission.earlier.retain(|one| !own(one));
            }
            let mut each = submission.earlier.iter_mut();
            match each.find(|one| one.submit == submit) {
                Some(one) => one.verdict = Some(read),
                // One that the merge queue gave no entry by its end.
                None if !earlier => submission.earlier.push(EarlierSubmission {
                    submit,
                    id: String::new(),
                    replaced: false,
                    verdict: Some(read),
                    sent: None,
                }),
                None => {}
            }
            return at(&of.at);
        }
        submission.onto = revision_of(&of.base_revision.0);
        submission.verdict = Some(read);
        submission.waiting = None;
        submission.waiting_since = None;
        submission.landing_refused = false;
        submission.cut_off = false;
        submission.unanswered = None;
        self.failure_kept(&of.cause.to_string());
        at(&of.at)
    }

    /// The words of the submission's failure that a live place keeps: a
    /// statechart's for the stage that it enters next, any other kind's at
    /// the stage of its fix round.
    fn failure_kept(&mut self, cause: &str) {
        let words = match &self.held.submission.verdict {
            Some(Verdict::Failed { words } | Verdict::Conflict { words, .. }) => words.clone(),
            _ => return,
        };
        if self.held.phase != Phase::Live {
            return;
        }
        self.failure_cause = Some(cause.to_string());
        if let Some(chart) = &mut self.held.chart {
            chart.words = crate::chart::failure_words(&self.held.submission);
        } else if !crate::base::base_place(&self.held.place.kind) {
            if let Some(target) = crate::submit::fix_round_of(&self.held) {
                self.keeps_words(target, Some(words));
            }
        }
    }

    fn forecast(&mut self, of: &v10::MergeForecastChanged, files: Files) -> Seconds {
        let head = revision(&of.branch_head);
        let onto = revision(&of.base_revision);
        let entries = contesters(&of.conflicting_submissions);
        let forecast = match of.forecast {
            v10::Forecast::Clear => Forecast::Clear { head, onto },
            v10::Forecast::Conflict => Forecast::Conflict {
                head,
                onto,
                files: lines(files, &of.conflicting_paths_file.0),
                with: entries.iter().map(Contester::named).collect(),
                words: text_of(files, &of.merge_queue_message).unwrap_or_default(),
                entries,
            },
        };
        self.held.forecast = Some(ForecastHeld {
            at: at(&of.at),
            forecast,
        });
        at(&of.at)
    }

    /// Applies one event of the host's own store that names the place. Where
    /// it names a run or a resume that is no longer the stage's, it changes
    /// nothing.
    pub fn apply_local(&mut self, event: &host::Event, files: Files) {
        self.written += 1;
        use host::Event::*;
        match event {
            PlaceRegistered(of) => {
                let place = &mut self.held.place;
                self.registered = true;
                place.id = PlaceId(of.path.to_string());
                place.repository = of.repository_path.to_string();
                place.location = of.location_path.to_string();
                self.place_fixes();
            }
            PlaceUnregistered(_) => self.registered = false,
            CheckoutRegistered(of) => {
                let within = format!("{}/", self.held.place.location);
                let folder = of
                    .folder_path
                    .strip_prefix(&within)
                    .unwrap_or(&of.folder_path);
                let folder = folder.to_string();
                if let Some(checkout) = self.checkout(*of.checkout) {
                    checkout.repository = of.repository_path.to_string();
                    checkout.folder = folder;
                }
            }
            CluesShown(of) => self.held.shown = Some(of.clues.to_string()),
            TerminalUsed(of) => {
                let from = self.terminals_named.get(&*of.terminal).copied();
                let from = from.unwrap_or(NamedBy::Neither);
                if !self
                    .held
                    .terminals
                    .iter()
                    .any(|held| held.profile == *of.terminal)
                {
                    self.held.terminals.push(ProfileHeld {
                        profile: of.terminal.to_string(),
                        from,
                    });
                }
            }
            AgentRegistered(of) => {
                let secret = files.file(&of.secret_file).map(Secret);
                let printed = of.printed_file.as_deref().and_then(|file| files.file(file));
                if let Some(start) = self.local_start(&of.run_id, *of.resume) {
                    start.secret = secret.unwrap_or_default();
                    start.printed = printed;
                    if let Some(profile) = of.terminal.0.clone() {
                        let from = start
                            .terminal
                            .as_ref()
                            .map_or(NamedBy::Neither, |of| of.from);
                        start.terminal = Some(ProfileHeld { profile, from });
                    }
                }
            }
            AgentRecordFound(of) => {
                if let Some(start) = self.local_start(&of.run_id, *of.resume) {
                    start.record = Some(of.record_path.to_string());
                }
            }
            SessionNamed(of) => {
                if let Some(start) = self.local_start(&of.run_id, *of.resume) {
                    start.named = true;
                }
            }
            ProcessTrackingStarted(of) => {
                let Some(run) = self.runs.get(&*of.run_id).copied() else {
                    return;
                };
                let identity = Identity {
                    repository: self.repository.clone(),
                    place: self.held.place.short(),
                    stage: self.held.stages[run.stage].name.clone(),
                    start: run.n,
                    resume: count(*of.resume),
                };
                self.held.start_holds.push(HoldHeld {
                    identity,
                    secret: files.file(&of.secret_file).map(Secret).unwrap_or_default(),
                    scope: of.scope.0.clone(),
                    unscoped: of.unscoped_words.0.clone(),
                    ended_at: None,
                });
            }
            ProcessTrackingEnded(of) => {
                let Some(run) = self.runs.get(&*of.run_id).copied() else {
                    return;
                };
                let stage = self.held.stages[run.stage].name.clone();
                let key = (stage, run.n, count(*of.resume));
                for hold in &mut self.held.start_holds {
                    let of_hold = &hold.identity;
                    if (of_hold.stage.clone(), of_hold.start, of_hold.resume) == key {
                        hold.ended_at = Some(at(&of.at));
                    }
                }
            }
            AgentRead(of) => self.agent_read(of),
            StageOrdered(of) => {
                if let Some(index) = self.stage_at(&of.stage) {
                    if let Some(room) = &mut self.held.stages[index].room {
                        room.order = u64::try_from(*of.order).unwrap_or_default();
                    }
                }
            }
            ConversationProcessesRead(of) => {
                let index = self.stage_at(&of.stage);
                let Some(index) = index else { return };
                let stage = &mut self.held.stages[index];
                let Some(room) = stage.room.as_mut() else {
                    return;
                };
                room.live = of.processes.iter().map(process).collect();
                room.live_unread = of.unread_words.0.clone();
            }
            ScreenRead(of) => {
                let screen = files.file(&of.screen_file);
                if let Some(end) = self.end_at(&of.run_id, of.end.0) {
                    end.screen = screen;
                }
            }
            AgentLeft(of) => {
                // Of a conversation let go before, the close says it.
                match self.end_at(&of.run_id, of.end.0) {
                    Some(StageEnd {
                        closed: Some(closed),
                        ..
                    }) => closed.left_in_pane = true,
                    Some(end) => end.left_in_pane = true,
                    None => {}
                }
                // The end that is owed says it of a conversation that never
                // began or was lost, whatever runs in its stage now.
                if self.run_ends.get(&*of.run_id).copied() == of.end.0 {
                    self.owed_end(&of.run_id, |state, _, end| {
                        if matches!(state, StageState::NeverBegun | StageState::Lost) {
                            end.left_in_pane = true;
                        }
                    });
                }
            }
            _ => {}
        }
    }

    fn local_start(&mut self, run_id: &str, resume: i64) -> Option<&mut StartHeld> {
        self.start_of(run_id)
            .filter(|start| start.identity.resume == count(resume))
    }

    fn agent_read(&mut self, of: &host::v1::AgentRead) {
        let read_at = at(&of.at);
        let look = Look {
            quiet: at_of(&of.quiet_since_at.0),
            asking: at_of(&of.asking_since_at.0),
            waiting: at_of(&of.waiting_since_at.0),
            unread: at_of(&of.unread_since_at.0),
            own_work: at_of(&of.own_work_since_at.0),
            unanswered: at_of(&of.unanswered_since_at.0),
            outlives: at_of(&of.outlives_since_at.0),
            ended_quiet: at_of(&of.ended_quiet_at.0),
            exited: of.exited.is_some(),
        };
        self.looks
            .insert((of.run_id.to_string(), count(*of.resume)), look);
        let Some(start) = self.local_start(&of.run_id, *of.resume) else {
            return;
        };
        start.first_quiet = at_of(&of.quiet_since_at.0);
        start.asking_since = at_of(&of.asking_since_at.0);
        start.waiting_read =
            at_of(&of.waiting_since_at.0).map(|since| WaitingRead { since, at: read_at });
        start.unread_since = at_of(&of.unread_since_at.0);
        start.own_work_since = at_of(&of.own_work_since_at.0);
        start.outlives_since = at_of(&of.outlives_since_at.0);
        start.ended_quiet_at = at_of(&of.ended_quiet_at.0);
        start.unanswered = of
            .unanswered_since_at
            .as_ref()
            .map(|_| UNANSWERED.to_string());
        start.observed = of.exited.as_ref().map(|exit| {
            let exit_at = at(&exit.at);
            let code = exit.code.0.and_then(|code| i32::try_from(code).ok());
            let exit = match spelled(&exit.kind).as_str() {
                "code" => Exit::Code {
                    code: code.unwrap_or_default(),
                },
                "gone" => Exit::Gone,
                "lapsed" => Exit::Lapsed,
                "never_opened" => Exit::NeverOpened,
                "never_renewed" => Exit::NeverRenewed,
                "rebooted" => Exit::Rebooted,
                _ => Exit::Ended,
            };
            Observed {
                observation: Observation::Exited { exit },
                at: exit_at,
            }
        });
    }

    /// What the place's stores know already, by which a message that comes
    /// again is told from a new one: each act, run and wait that is open or
    /// done.
    pub fn known_runs(&self) -> BTreeSet<&str> {
        self.runs.keys().map(String::as_str).collect()
    }
}

fn process(of: &host::v1::Process) -> LiveProcess {
    LiveProcess {
        pid: count(*of.pid),
        started: at(&of.started_at),
    }
}

/// Puts `stage` in `state`, which it stands in from `at` where it did not
/// before.
fn put(stage: &mut StageHeld, state: StageState, at: Seconds) {
    if stage.state != state || stage.since.is_none() {
        stage.since = Some(at);
    }
    stage.state = state;
}

fn over_of(phase: &Phase) -> Option<Over> {
    match phase {
        Phase::Making { .. } | Phase::Live => None,
        Phase::Over { over, .. } | Phase::Gone { over, .. } | Phase::Tidied { over, .. } => {
            Some(over.clone())
        }
    }
}

fn transition(state: &mut ObjectHeld, of: &v10::TransitionApplied) {
    state.regions = of
        .regions
        .iter()
        .map(|region| (region.region.to_string(), region.state.to_string()))
        .collect();
    state.entered_at = of
        .regions
        .iter()
        .map(|region| (region.region.to_string(), at(&region.entered_at)))
        .collect();
    state.counters = of
        .counters
        .iter()
        .map(|counter| {
            let value = u64::try_from(*counter.value).unwrap_or_default();
            (counter.name.to_string(), value)
        })
        .collect();
    state.set_aside = BTreeMap::new();
    for aside in &of.returnable_states {
        state
            .set_aside
            .entry(aside.region.to_string())
            .or_default()
            .insert(aside.inner.to_string(), aside.state.to_string());
    }
}

/// The kind of a place whose kind's file is on another computer: what its
/// launch says of it.
fn unread_kind(of: &v10::PlaceLaunched) -> Kind {
    Kind {
        name: of.kind.to_string(),
        version: 1,
        branch_prefix: String::new(),
        starts_unready: false,
        lands: *of.uses_merge_queue,
        agents: KindSettings::default(),
        stages: of
            .stages
            .iter()
            .map(|name| Stage {
                name: name.to_string(),
                ..Stage::default()
            })
            .collect(),
        label: None,
        ..Kind::default()
    }
}

#[cfg(test)]
#[path = "../tests/forms.rs"]
mod tests;
