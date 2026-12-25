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

use super::files::{Declaration, KindFile, SettingsFile, StartFile};
use flume_events::{host, v1, v10, Event};
use flume_seams::*;
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

/// What a place's state is built with beside its events.
pub trait Reads {
    /// The text of a material by its fingerprint, none where this computer
    /// has none.
    fn file(&self, fingerprint: &str) -> Option<String>;

    /// The decisions that stand in `chart`, a place's of the kind `kind`,
    /// and whether its run is over, as the family's engine reads them of
    /// the statechart and its template
    /// (flume-runs-a-statechart-kind-on-the-familys-engine-and-decides-no-transition).
    /// None where they cannot be read.
    fn standing(&self, kind: &Kind, chart: &ChartHeld) -> Option<(Vec<DecisionHeld>, bool)>;
}

type Files<'a> = &'a dyn Reads;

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
    pub stalled: bool,
    pub limit_passed: bool,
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
    pub acts: Vec<OpenAct>,
    pub waits: Vec<OpenWait>,
    /// Each question asked with no answer, by its id, with its key.
    pub questions: BTreeMap<String, String>,
    /// The commit of the newest work saved, and its stage.
    pub saved: Option<(Revision, String)>,
    pub promotion: String,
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
fn at(time: &str) -> Seconds {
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

/// `word`, a word of an event, as the state's type `T` spells it: the events
/// join a word's parts by `_`, and some types of the state by `-`.
fn word<T: DeserializeOwned>(word: &str) -> Option<T> {
    [word.to_string(), word.replace('_', "-"), word.replace('-', "_")]
        .into_iter()
        .find_map(|word| serde_json::from_value(serde_json::Value::String(word)).ok())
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

fn text(files: Files, of: &v10::Text) -> String {
    whole(files, &of.words, &of.file)
}

fn text_of(files: Files, of: &v10::TextOrNone) -> Option<String> {
    of.as_ref().map(|of| whole(files, &of.words, &of.file))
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
    let submission = || cause.entry.0.clone().unwrap_or_default();
    match cause.kind {
        v10::FixCauseKind::Forecast => FixCause::Forecast {
            head: revision(cause.head.as_deref().unwrap_or_default()),
            onto: revision(cause.onto.as_deref().unwrap_or_default()),
        },
        v10::FixCauseKind::SubmissionFailed => FixCause::Failed {
            submission: submission(),
        },
        v10::FixCauseKind::SubmissionConflicted => FixCause::Conflicted {
            submission: submission(),
        },
        v10::FixCauseKind::TakeConflicted => FixCause::TakeConflicted {
            submission: submission(),
        },
        v10::FixCauseKind::TakeFailed => FixCause::TakeFailed {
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
        v10::Verdict::Refused => Verdict::Refused { reason: words() },
    }
}

fn settings_differ(of: &v10::SettingsDifference, mode: Option<ModeBegan>) -> Unsettled {
    Unsettled {
        missing: of.missing.iter().map(|name| name.to_string()).collect(),
        different: of.different.iter().map(|name| name.to_string()).collect(),
        program: *of.program,
        session: *of.session,
        mode,
        process: *of.process,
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
    let source = || of.source.0.clone().unwrap_or_default();
    match of.from {
        v10::RecipientsFrom::Launch => RecipientsFrom::Launch,
        v10::RecipientsFrom::Environment => RecipientsFrom::Environment,
        v10::RecipientsFrom::Session => RecipientsFrom::Session,
        v10::RecipientsFrom::Answerer => RecipientsFrom::Answerer { source: source() },
        v10::RecipientsFrom::Standing => RecipientsFrom::Standing {
            agent: of.agent.0.clone().unwrap_or_default(),
            source: source(),
        },
        v10::RecipientsFrom::BasePlace => RecipientsFrom::BasePlace,
        v10::RecipientsFrom::RoleRun => RecipientsFrom::RoleRun,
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

fn counted(of: &v10::CountedOrNoneInner) -> Counted {
    Counted {
        start: count(*of.run),
        at: at(&of.at),
        head: revision(&of.head),
        made_from: size(*of.made_count),
        boom: of.boom_entry.map(boom_entry),
    }
}

fn boom_entry(entry: i64) -> BoomEntry {
    BoomEntry::Read {
        entry: u64::try_from(entry).unwrap_or_default(),
    }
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
        let settings: SettingsFile =
            read(files, &Some(of.settings_file.to_string())).unwrap_or_default();
        let (kind, kind_from) = match kind {
            Some(file) => (file.kind, file.from),
            None => (unread_kind(of), None),
        };
        let launched_at = at(&of.at);
        let id = of.place.to_string();
        let chart = of.template_file.as_deref().map(|file| ChartHeld {
            state: ObjectHeld::default(),
            template: files.file(file).unwrap_or_default(),
            answers: vec![],
            stages: BTreeMap::new(),
            words: None,
            over: false,
            decisions: vec![],
        });
        let held = HeldState {
            place: PlaceRecord {
                id: PlaceId(id.clone()),
                repository: String::new(),
                address: of.repository.0.clone(),
                kind,
                declared: same(&of.declared_by).unwrap_or(Declared::Launch),
                kind_from,
                name: of.name.to_string(),
                branch: of.branch.to_string(),
                base: of.base.to_string(),
                base_revision: revision(&of.base_revision),
                base_from: same(&of.base_source),
                location: String::new(),
                binding: binding(&of.binding),
                brief: text_of(files, &of.brief),
                mark: of.mark.0.clone(),
                settings: settings.settings,
                every_stage: settings.every_stage,
                repository_settings: settings.repository_settings,
                repository_agents: settings.repository_agents,
                recipients: of.recipients.iter().map(|to| to.to_string()).collect(),
                recipients_from: Some(settings.recipients_from.unwrap_or_else(|| {
                    recipients_from(&of.recipients_source)
                })),
                stream: StreamHeld {
                    name: of.stream.to_string(),
                    from: same(&of.stream_source).unwrap_or(StreamFrom::Default),
                    selector: selector(&of.stream_selector),
                    control: of.stream_control.0.clone(),
                },
                intent: settings.intent.unwrap_or_else(|| {
                    let intent = of.intent.as_ref();
                    IntentKey::Launch {
                        name: intent.map_or(of.name.to_string(), |of| of.name.to_string()),
                        digest: intent.map_or(String::new(), |of| of.digest.to_string()),
                    }
                }),
                fixes_as: settings.fixes_as,
                fix_of: of.fix_of.as_ref().map(|of| FixOf {
                    place: settings.of_place.clone().unwrap_or(PlaceId(of.place.to_string())),
                    number: count(*of.fix),
                    cause: cause_of(&of.cause),
                }),
                notes_of: of.notes_of.as_ref().map(|of| NotesOf {
                    place: settings.of_place.clone().unwrap_or(PlaceId(of.place.to_string())),
                    origin: of.origin.to_string(),
                    entry: u64::try_from(*of.entry).unwrap_or_default(),
                    notes: u64::try_from(*of.notes).unwrap_or_default(),
                    stem: of.stem.to_string(),
                }),
                token: Some(of.token.to_string()),
                checkouts: vec![],
                drive: drive.to_string(),
                params: of.params_file.as_deref().and_then(|file| files.file(file)),
                claims_origin: of.claims_origin.0.clone(),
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
                control: of.priority_control.0.clone(),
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
            done_controls: vec![],
            take: TakeHeld {
                follows: *of.follows_takes,
                ..TakeHeld::default()
            },
            start_holds: vec![],
        };
        PlaceState {
            id,
            held,
            lease: of.lease.as_ref().map(|lease| LeaseHeld {
                launch: lease.launch.to_string(),
                number: *lease.number,
            }),
            registered: false,
            runs: BTreeMap::new(),
            acts: vec![],
            waits: vec![],
            questions: BTreeMap::new(),
            saved: None,
            promotion: spelled(&of.promotion_policy),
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

    /// Puts the current start of `run_id` in `state`, from `at` on.
    fn stand(&mut self, run_id: &str, state: StageState, at: Seconds) {
        if let Some(stage) = self.running(run_id) {
            put(stage, state, at);
        }
    }

    /// Applies one event of the place. An event of an older form, which no
    /// place of this version has, changes nothing.
    pub fn apply(&mut self, event: &Event, files: Files) {
        let at = self.facts_of(event, files);
        let Some(at) = at else {
            return;
        };
        crate::held::record_ends(&mut self.held, at);
    }

    /// Applies the facts of `event`, and answers its time, none where the
    /// event is none that a place's state holds.
    fn facts_of(&mut self, event: &Event, files: Files) -> Option<Seconds> {
        use Event::*;
        Some(match event {
            ActStarted(of) => self.act_started(of),
            ActEnded(of) => self.act_ended(of, files),
            ReadinessStepFinished(of) => {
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
            PlaceCreated(of) => {
                self.held.phase = Phase::Live;
                self.held.place.base_revision = revision(&of.revision);
                at(&of.at)
            }
            V10PlaceEnded(of) => self.ended(of, files),
            PlaceRemoved(of) => {
                if let Some(over) = over_of(&self.held.phase) {
                    self.held.phase = Phase::Gone {
                        over,
                        at: Some(at(&of.at)),
                    };
                }
                at(&of.at)
            }
            PlaceTidied(of) => {
                if let Some(over) = over_of(&self.held.phase) {
                    self.held.phase = Phase::Tidied {
                        over,
                        at: at(&of.at),
                        pending_for: vec![],
                    };
                }
                at(&of.at)
            }
            V10PlacePriorityChanged(of) => {
                self.held.priority = *of.priority;
                self.held.priority_from = PriorityHeld {
                    from: same(&of.source).unwrap_or_default(),
                    control: of.control.0.clone(),
                };
                at(&of.at)
            }
            PromotionPolicyRaised(of) => {
                self.promotion = "manual".to_string();
                at(&of.at)
            }
            PlaceStreamChanged(of) => {
                self.held.place.stream = StreamHeld {
                    name: of.stream.to_string(),
                    from: same(&of.source).unwrap_or(StreamFrom::Move),
                    selector: selector(&of.selector),
                    control: of.control.0.clone(),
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
                    address: of.address.0.clone(),
                    folder: String::new(),
                    base: of.base.to_string(),
                    binding: binding(&of.binding),
                    revision: revision(&of.revision),
                    base_from: same(&of.source),
                    moved_at: None,
                    unmoved: None,
                });
                at(&of.at)
            }
            CheckoutMoved(of) => {
                if let Some(checkout) = self.checkout(*of.checkout) {
                    checkout.revision = revision(&of.revision);
                    checkout.base_from = same(&of.source);
                    checkout.moved_at = Some(at(&of.at));
                    checkout.unmoved = None;
                }
                at(&of.at)
            }
            CheckoutMoveFailed(of) => {
                let reason = text(files, &of.words);
                if let Some(checkout) = self.checkout(*of.checkout) {
                    checkout.unmoved = Some(Unmoved {
                        at: at(&of.at),
                        tip: revision_of(&of.tip.0),
                        reason,
                    });
                }
                at(&of.at)
            }
            StageEntered(of) => {
                if let Some(chart) = &mut self.held.chart {
                    let stage = chart.stages.entry(of.stage.to_string()).or_default();
                    stage.entry = count(*of.entry);
                }
                at(&of.at)
            }
            SessionAdded(of) => {
                let file = Some(of.declaration_file.to_string());
                if let Some(read) = read::<Declaration>(files, &file) {
                    let entry = count(*of.entry);
                    let n = count(*of.session);
                    let mut stage = stage_held(&read.name);
                    stage.session = Some(ChartSession {
                        stage: of.stage.to_string(),
                        entry,
                        n,
                        file: read.file,
                        declared: read.declared,
                        command: read.command,
                    });
                    stage.since = Some(at(&of.at));
                    stage.sent_back = read.sent_back;
                    if let Some(chart) = &mut self.held.chart {
                        if stage.sent_back.is_some() && chart.words == stage.sent_back {
                            chart.words = None;
                        }
                    }
                    self.held.stages.push(stage);
                }
                at(&of.at)
            }
            TransitionApplied(of) => {
                if let Some(chart) = &mut self.held.chart {
                    transition(&mut chart.state, of);
                    let standing = files.standing(&self.held.place.kind, chart);
                    if let Some((decisions, over)) = standing {
                        chart.decisions = decisions;
                        chart.over = over;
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
                        by: of.by.to_string(),
                        at: at(&of.at),
                    });
                }
                at(&of.at)
            }
            WorkSentBack(of) => self.sent_back(of, files),
            V10RoomWaitBegan(of) => self.room_began(of, files),
            V10RoomWaitEnded(of) => {
                if let Some(index) = self.stage_at(&of.stage) {
                    let stage = &mut self.held.stages[index];
                    stage.room = None;
                    stage.wait_recorded = None;
                }
                at(&of.at)
            }
            WaitBegan(of) => self.wait_began(of, files),
            WaitChanged(of) => self.wait_changed(of, files),
            WaitEnded(of) => self.wait_ended(of),
            WaitLimitPassed(of) => {
                if let Some(wait) = self.waits.iter_mut().find(|wait| wait.id == *of.wait) {
                    wait.limit_passed = true;
                }
                at(&of.at)
            }
            WaitStalled(of) => self.wait_stalled(of, files),
            StageRefused(of) => {
                let words = text(files, &of.words);
                if let Some(index) = self.stage_at(&of.stage) {
                    self.held.current = Some(index);
                    let stage = &mut self.held.stages[index];
                    put(stage, StageState::Refused, at(&of.at));
                    stage.refused_part = of.part.0.clone().map(|_| words.clone());
                    stage.refused_setting = of.setting.0.clone().map(|_| words);
                }
                at(&of.at)
            }
            V10StageStarted(of) => self.stage_started(of, files),
            AgentOpened(of) => {
                if let Some(start) = self.start_of(&of.run_id) {
                    start.opening = None;
                }
                self.stand(&of.run_id, StageState::Started, at(&of.at));
                at(&of.at)
            }
            PromptSent(of) => {
                let prompt = files.file(&of.prompt_file);
                if let Some(start) = self.start_of(&of.run_id) {
                    if let Some(text) = prompt {
                        start.prompt.text = text;
                    }
                    start.prompt.carried = *of.carried;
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
                    start.dialog = None;
                }
                if let Some(stage) = self.running(&of.run_id) {
                    stage.untaken = None;
                    stage.sent_back = None;
                }
                self.stand(&of.run_id, StageState::Begun, at(&of.at));
                at(&of.at)
            }
            AgentHeadMoved(of) => {
                if let Some(start) = self.start_of(&of.run_id) {
                    start.last_head = revision(&of.head);
                    start.last_head_move = at(&of.at);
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
            StageLimitPassed(of) => {
                if let Some(start) = self.start_of(&of.run_id) {
                    start.past_limit = true;
                }
                at(&of.at)
            }
            WorkSaved(of) => {
                self.saved = Some((revision(&of.head), of.stage.to_string()));
                at(&of.at)
            }
            StageStuck(of) => {
                let words = text_of(files, &of.words);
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
                self.stand(&of.run_id, StageState::Begun, at(&of.at));
                at(&of.at)
            }
            StageStopped(of) => {
                self.stand(&of.run_id, StageState::Stopped, at(&of.at));
                at(&of.at)
            }
            V10StageEnded(of) => self.stage_ended(of, files),
            StartSettingsDiffered(of) => {
                if let Some(run) = self.runs.get(&*of.run_id).copied() {
                    let stage = &self.held.stages[run.stage];
                    let mode = mode_began(&of.difference.mode.0, stage.start.as_ref());
                    self.held.unsettled.push(UnsettledStart {
                        stage: stage.name.clone(),
                        start: run.n,
                        at: at(&of.at),
                        unsettled: settings_differ(&of.difference, mode),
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
                        words: text(files, &of.words),
                    });
                }
                at(&of.at)
            }
            AccountChanged(of) => {
                let on = match (&of.on, &of.stage.0) {
                    (v10::AccountOn::Stage, Some(stage)) => MoveOn::Stage {
                        stage: stage.clone(),
                    },
                    _ => MoveOn::Intent { program: None },
                };
                let why = same(&of.why).unwrap_or(MoveWhy::Spent);
                self.held.moves.push(AccountMove {
                    on,
                    from: of.from.to_string(),
                    to: of.to.to_string(),
                    why,
                    at: at(&of.at),
                    carried: (why == MoveWhy::Spent).then_some(*of.carried),
                    window: of.window.0.clone(),
                    until: at_of(&of.until_at.0),
                });
                at(&of.at)
            }
            SessionKeptOpen(of) => {
                if let Some(end) = self.end_of(&of.run_id) {
                    end.open_until = Some(at(&of.until_at));
                }
                at(&of.at)
            }
            SessionIdled(of) => {
                if let Some(end) = self.end_of(&of.run_id) {
                    end.idle_since = Some(at(&of.at));
                }
                at(&of.at)
            }
            SessionClosed(of) => {
                let closed = flume_seams::SessionClosed {
                    at: at(&of.at),
                    by: same(&of.by).unwrap_or(ClosedBy::Time),
                    ended_at: None,
                    left_in_pane: false,
                };
                if let Some(end) = self.end_of(&of.run_id) {
                    end.open_until = None;
                    end.closed = Some(closed);
                }
                at(&of.at)
            }
            StageHibernated(of) => {
                let why = same(&of.why).unwrap_or(HibernatedBy::Caller);
                if let Some(start) = self.start_of(&of.run_id) {
                    start.hibernated = Some(HibernationHeld {
                        since: at(&of.at),
                        why,
                        account: start.account.as_ref().map(|account| account.name.clone()),
                    });
                    start.first_quiet = None;
                }
                self.stand(&of.run_id, StageState::Hibernating, at(&of.at));
                at(&of.at)
            }
            StageResumed(of) => self.resumed(of),
            AnswerReceived(of) => self.answer_received(of, files),
            StopRequested(of) => at(&of.at),
            FinishRequested(of) => at(&of.at),
            RetryRequested(of) => {
                let words = text_of(files, &of.words);
                if let (Some(words), Some(name)) = (words, &of.stage.0) {
                    if let Some(index) = self.stage_at(name) {
                        let question = self.held.stages[index]
                            .untaken
                            .as_ref()
                            .and_then(|untaken| untaken.question.clone());
                        self.held.stages[index].untaken = Some(Untaken {
                            question,
                            words: Some(words),
                        });
                    }
                }
                at(&of.at)
            }
            SubmissionRequested(of) => {
                let submission = &mut self.held.submission;
                submission.due = true;
                submission.cut_off = false;
                submission.waiting = None;
                submission.waiting_since = None;
                submission.landing_refused = false;
                at(&of.at)
            }
            SubmissionQueued(of) => self.queued(of),
            SubmissionBlocked(of) => {
                let submission = &mut self.held.submission;
                submission.due = false;
                submission.waiting = Some(text(files, &of.words));
                submission.waiting_since = Some(at(&of.at));
                submission.landing_refused = false;
                at(&of.at)
            }
            LandingRefused(of) => {
                let words = text(files, &of.words);
                match of.of {
                    v10::LandingOf::Submission => {
                        let submission = &mut self.held.submission;
                        submission.waiting = Some(words);
                        submission.waiting_since = Some(at(&of.at));
                        submission.landing_refused = true;
                    }
                    v10::LandingOf::Take => self.held.take.held = Some(words),
                }
                at(&of.at)
            }
            SubmissionEnded(of) => self.submission_ended(of, files),
            TakeRequested(of) => {
                let take = &mut self.held.take;
                take.asked = Some(at(&of.at));
                at(&of.at)
            }
            TakeQueued(of) => {
                let take = &mut self.held.take;
                take.takes = count(*of.take);
                take.id = of.entry.0.clone();
                take.request = of.request.0.clone();
                take.before = of.previous_entry.0.clone();
                take.revision = revision_of(&of.revision.0);
                take.verdict = None;
                take.held = None;
                take.cut_off = false;
                take.failed_at = None;
                at(&of.at)
            }
            TakeEnded(of) => {
                let take = &mut self.held.take;
                take.takes = count(*of.take);
                take.verdict = Some(verdict(
                    files,
                    &Ending {
                        outcome: &of.outcome,
                        commit: &of.commit.0,
                        words: &of.words,
                        files_file: &of.files_file.0,
                        place_removed: false,
                        branch_removed: false,
                    },
                ));
                take.held = None;
                take.asking = false;
                take.cut_off = false;
                if let Some(onto) = revision_of(&of.onto.0) {
                    take.revision = Some(onto);
                }
                at(&of.at)
            }
            ForecastChanged(of) => self.forecast(of, files),
            FixLaunched(of) => {
                self.held.fixes.push(BaseFix {
                    number: count(*of.fix),
                    name: of.name.to_string(),
                    place: PlaceId(of.fix_place.to_string()),
                    cause: cause_of(&of.fix_cause),
                    launched: at(&of.at),
                    onto: revision_of(&of.onto.0),
                    ended: flume_seams::FixEnded::Live,
                });
                at(&of.at)
            }
            FixEnded(of) => {
                let words = text_of(files, &of.words).unwrap_or_default();
                let ended = match of.outcome {
                    v10::FixOutcome::Landed => flume_seams::FixEnded::Landed {
                        commit: revision(of.commit.as_deref().unwrap_or_default()),
                    },
                    v10::FixOutcome::Dropped => flume_seams::FixEnded::Dropped,
                    v10::FixOutcome::Refused => flume_seams::FixEnded::Refused { reason: words },
                };
                let number = count(*of.fix);
                let fixes = &mut self.held.fixes;
                if let Some(fix) = fixes.iter_mut().find(|fix| fix.number == number) {
                    fix.ended = ended;
                }
                at(&of.at)
            }
            RoleWakeFailed(of) => {
                let words = text(files, &of.words);
                self.held.unwoken.insert(of.role.to_string(), words);
                at(&of.at)
            }
            RoleWoken(of) => {
                self.held.unwoken.remove(&*of.role);
                at(&of.at)
            }
            V10QuestionAsked(of) => {
                self.questions
                    .insert(of.id.to_string(), of.question.to_string());
                at(&of.at)
            }
            V10QuestionAnswered(of) => {
                self.questions.remove(&*of.question);
                at(&of.at)
            }
            MoveClaimed(of) => {
                self.move_done(&of.made).taken |= *of.taken;
                at(&of.at)
            }
            MoveTaken(of) => {
                self.move_done(&of.made).taken = true;
                at(&of.at)
            }
            MoveAnswered(of) => {
                self.held.done_moves.retain(|done| *done.id != **of.id);
                return None;
            }
            LiveControlAnswered(v1::LiveControlAnswered { id, .. }) => {
                self.held.done_controls.retain(|done| *done.id != **id);
                return None;
            }
            _ => return None,
        })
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

    /// The end of `run_id` while it is its stage's current start.
    fn end_of(&mut self, run_id: &str) -> Option<&mut StageEnd> {
        self.running(run_id)
            .map(|stage| stage.end.get_or_insert_with(StageEnd::default))
    }

    fn act_started(&mut self, of: &v10::ActStarted) -> Seconds {
        let kind = spelled(&of.kind);
        match (kind.as_str(), of.run_id.0.as_deref()) {
            ("submit", _) => {
                self.held.submission.submitting = true;
                self.held.submission.due = false;
            }
            ("take_base", _) => self.held.take.asking = true,
            ("create_place", _) => self.held.phase = Phase::Making { by: of.act.to_string() },
            ("hand_words", Some(run_id)) => {
                let began = at(&of.at);
                if let Some(start) = self.start_of(run_id) {
                    start.handing = Some(began);
                }
            }
            ("open_agent", Some(run_id)) => {
                let act = of.act.to_string();
                if let Some(start) = self.start_of(run_id) {
                    start.opening = Some(act);
                }
            }
            _ => {}
        }
        self.acts.push(OpenAct {
            id: of.act.to_string(),
            kind,
            stage: of.stage.0.clone(),
            run_id: of.run_id.0.clone(),
            limit: u64::try_from(*of.limit_seconds).unwrap_or_default(),
            cause: of.cause.to_string(),
            at: at(&of.at),
        });
        at(&of.at)
    }

    fn act_ended(&mut self, of: &v10::ActEnded, files: Files) -> Seconds {
        let done = matches!(of.result, v10::ActResult::Done);
        let words = text_of(files, &of.words);
        let Some(index) = self.acts.iter().position(|act| act.id == *of.act) else {
            return at(&of.at);
        };
        let act = self.acts.remove(index);
        match (act.kind.as_str(), act.run_id.as_deref()) {
            ("submit", _) => self.held.submission.submitting = false,
            ("take_base", _) => self.held.take.asking = false,
            ("hand_words", Some(run_id)) => {
                if let Some(start) = self.start_of(run_id) {
                    start.handing = None;
                }
            }
            ("open_agent", Some(run_id)) => {
                if let Some(start) = self.start_of(run_id) {
                    start.opening = None;
                }
            }
            ("close_agent", _) if !done => self.held.failures.extend(words.clone()),
            ("remove_place", _) if !done => {
                if let Phase::Over { kept, .. } = &mut self.held.phase {
                    let step = of.words.as_ref().and_then(|of| of.file.0.clone());
                    *kept = words.clone().map(|words| {
                        read::<Kept>(files, &step).unwrap_or(Kept::Unreadable { reason: words })
                    });
                }
            }
            _ => {}
        }
        at(&of.at)
    }

    fn ended(&mut self, of: &v10::PlaceEnded, files: Files) -> Seconds {
        let read_at = at(&of.at);
        let over = match of.outcome {
            v10::Ended::Landed => Over::Landed {
                commit: revision(of.commit.as_deref().unwrap_or_default()),
            },
            v10::Ended::Done => Over::Done,
            v10::Ended::Dropped | v10::Ended::Refused => Over::Dropped,
        };
        let words = text_of(files, &of.words);
        // A place that ended by itself, with nothing left to do, says so in
        // its end's words.
        if let (Over::Done, Some(words)) = (&over, &words) {
            self.held.ends.push(EndHeld {
                of: EndOf::Nothing {
                    words: words.clone(),
                    head: revision_of(&of.head.0),
                },
                read_at,
                delivery_recorded: false,
                answer: None,
                claim: None,
            });
        }
        self.held.phase = Phase::Over { over, kept: None };
        self.held.waiting = None;
        self.held.contested = None;
        self.waits.clear();
        self.questions.clear();
        if let Some(trace) = &mut self.held.trace {
            trace.ended = Some(read_at);
        }
        for stage in &mut self.held.stages {
            stage.room = None;
            stage.wait_recorded = None;
        }
        read_at
    }

    fn sent_back(&mut self, of: &v10::WorkSentBack, files: Files) -> Seconds {
        let words = text_of(files, &of.words);
        let n = count(*of.count);
        match of.source {
            v10::SentBackSource::Submission => {
                self.held.submission.send_backs = n;
                if let Some(chart) = &mut self.held.chart {
                    chart.words = words.clone();
                }
            }
            v10::SentBackSource::FoundWork => match &mut self.held.chart {
                Some(chart) => {
                    if let Some(stage) = &of.stage.0 {
                        chart.stages.entry(stage.clone()).or_default().send_backs = n;
                    }
                    chart.words = words.clone();
                }
                None => self.held.submission.send_backs = n,
            },
            v10::SentBackSource::Decision => {
                if let Some(chart) = &mut self.held.chart {
                    chart.words = words.clone();
                }
            }
        }
        if let Some(index) = of.stage.0.as_deref().and_then(|name| self.stage_at(name)) {
            self.held.stages[index].sent_back = words;
        }
        at(&of.at)
    }

    fn room_began(&mut self, of: &v10::RoomWaitBegan, files: Files) -> Seconds {
        let began = at(&of.at);
        let Some(index) = self.stage_at(&of.stage) else {
            return began;
        };
        let carry = of.carry.as_ref().map(|carry| CarryFrom {
            start: Identity {
                repository: self.held.place.repository.clone(),
                place: self.held.place.name.clone(),
                stage: of.stage.to_string(),
                start: self.runs.get(&*carry.run_id).map_or(0, |run| run.n),
                resume: count(*carry.resume),
            },
            cause: same(&carry.cause).unwrap_or_default(),
            carry: *carry.carried,
            why: text_of(files, &carry.words),
            resumed_by: carry.resumed_by.as_deref().and_then(word),
        });
        self.held.current = Some(index);
        let stage = &mut self.held.stages[index];
        put(stage, StageState::WaitingForRoom, began);
        stage.wait_recorded = Some(began);
        stage.room = Some(RoomWait {
            words: Some(text(files, &of.words)).filter(|words| !words.is_empty()),
            carry,
            ..RoomWait::default()
        });
        began
    }

    fn wait_began(&mut self, of: &v10::WaitBegan, files: Files) -> Seconds {
        let since = at(&of.since_at);
        let words = text_of(files, &of.words);
        let on = spelled(&of.on);
        match on.as_str() {
            "round" => {
                if let Some(index) = of.stage.0.as_deref().and_then(|name| self.stage_at(name)) {
                    self.held.stages[index].round = Some(RoundHeld {
                        began: u64::try_from(of.round_from.unwrap_or_default())
                            .unwrap_or_default(),
                        since,
                        waiting: vec![],
                        unread: None,
                        taken: None,
                    });
                }
            }
            "work" | "merge_queue" => {
                if let Some(contest) = of.contest.as_ref() {
                    self.held.contested = Some(ContestedHeld {
                        cause: cause_of(&contest.cause),
                        queue: contest.queue.to_string(),
                        with: contesters(&of.entries),
                        onto: revision_of(&contest.onto.0),
                        files: lines(files, &contest.files_file.0),
                        words: words.clone().unwrap_or_default(),
                        since,
                    });
                } else if of.work.is_none() && on == "work" {
                    self.held.take.fix_waits = true;
                }
            }
            _ => {}
        }
        self.waits.push(OpenWait {
            id: of.wait.to_string(),
            on,
            stage: of.stage.0.clone(),
            question: of.question.0.clone(),
            work: of.work.as_ref().map(|work| Work {
                name: work.name.to_string(),
                repository: work.repository.0.clone(),
                place: work.place.0.clone(),
                installation: work.installation.0.clone(),
                channel: work.channel.0.clone(),
                soak_time: work.soak_time.0.clone(),
            }),
            since,
            stalled: false,
            limit_passed: false,
        });
        at(&of.at)
    }

    fn wait_changed(&mut self, of: &v10::WaitChanged, files: Files) -> Seconds {
        let words = text_of(files, &of.words);
        let Some(wait) = self.waits.iter().find(|wait| wait.id == *of.wait).cloned() else {
            return at(&of.at);
        };
        match wait.on.as_str() {
            "round" => {
                let index = wait.stage.as_deref().and_then(|name| self.stage_at(name));
                if let Some(round) = index.and_then(|at| self.held.stages[at].round.as_mut()) {
                    round.unread = words;
                    if of.waiting.is_some() {
                        round.waiting = of.entries.iter().map(|entry| entry.id.to_string()).collect();
                    }
                }
            }
            "work" | "merge_queue" => {
                if let Some(contested) = &mut self.held.contested {
                    contested.with = contesters(&of.entries);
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
        let Some(index) = self.waits.iter().position(|wait| wait.id == *of.wait) else {
            return at(&of.at);
        };
        let wait = self.waits.remove(index);
        match wait.on.as_str() {
            "round" => {
                let index = wait.stage.as_deref().and_then(|name| self.stage_at(name));
                if let Some(index) = index {
                    let stage = &mut self.held.stages[index];
                    match of.taken.0 {
                        Some(taken) => {
                            if let Some(round) = &mut stage.round {
                                round.taken = u64::try_from(taken).ok();
                            }
                        }
                        None => stage.round = None,
                    }
                }
            }
            "work" | "merge_queue" if wait.work.is_none() => {
                if self.held.contested.take().is_none() {
                    self.held.take.fix_waits = false;
                    self.held.take.failed_at = None;
                }
            }
            "person" => self.held.waiting = None,
            _ => {}
        }
        at(&of.at)
    }

    fn wait_stalled(&mut self, of: &v10::WaitStalled, files: Files) -> Seconds {
        let stalled_at = at(&of.at);
        let Some(wait) = self.waits.iter_mut().find(|wait| wait.id == *of.wait) else {
            return stalled_at;
        };
        wait.stalled = true;
        let since = wait.since;
        let Some(waiting) = &mut self.held.waiting else {
            return stalled_at;
        };
        waiting.stalled = true;
        let on = waiting.on.clone();
        let stop_short = crate::held::stop_short_waited(&self.held, &on);
        let of = EndOf::Stall {
            since,
            waiting: on.move_words(),
            answerer: of.answerer.0.clone(),
            stop_short: stop_short.map(Box::new),
            answerer_read: text_of(files, &of.answerer_words).is_none(),
        };
        if !self.held.ends.iter().any(|end| end.same(&of)) {
            self.held.ends.push(EndHeld {
                of,
                read_at: stalled_at,
                delivery_recorded: false,
                answer: None,
                claim: None,
            });
        }
        stalled_at
    }

    fn stage_started(&mut self, of: &v10::StageStarted, files: Files) -> Seconds {
        let began = at(&of.at);
        let Some(index) = self.stage_at(&of.stage) else {
            return began;
        };
        let n = count(*of.run);
        let run_id = of.run_id.to_string();
        self.runs.insert(run_id.clone(), Run { stage: index, n });
        let file: StartFile = read(files, &Some(of.start_file.to_string())).unwrap_or_default();
        let from = match file.from.is_empty() {
            false => file.from,
            true => of
                .settings_from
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
            pool: of.pool.clone().unwrap_or_default(),
            name: name.clone(),
            from: of
                .account_source
                .as_deref()
                .and_then(word)
                .unwrap_or(AccountFrom::Strategy),
            pool_from: file.pool_from,
        });
        let counts = of.counted.as_ref().map(counted);
        let head = revision(&of.start_head);
        self.held.current = Some(index);
        let identity = Identity {
            repository: self.held.place.repository.clone(),
            place: self.held.place.name.clone(),
            stage: of.stage.to_string(),
            start: n,
            resume: 0,
        };
        let stage = &mut self.held.stages[index];
        put(stage, StageState::Starting, began);
        stage.starts = stage.starts.max(n);
        stage.refused_part = None;
        stage.refused_setting = None;
        stage.end = None;
        stage.room = None;
        stage.round = None;
        stage.made_from = None;
        stage.counts = counts.clone();
        stage.start = Some(StartHeld {
            command: *of.command,
            n,
            started_at: began,
            start_head: head.clone(),
            made_from: size(*of.made_count),
            words: text_of(files, &of.words),
            identity,
            secret: Secret::default(),
            program: of.program.to_string(),
            settings: file.settings,
            from,
            account,
            start_record: file.start_record,
            record: None,
            prompt: Prompt::default(),
            begun_at: None,
            first_quiet: None,
            last_head: head,
            last_head_move: began,
            past_limit: false,
            printed: None,
            group: file.group.or_else(|| {
                of.group.as_ref().map(|group| GroupHeld {
                    index: size(*group.index),
                    number: group.number.0.clone(),
                    ..GroupHeld::default()
                })
            }),
            may_name: of.may_name.iter().map(|name| name.to_string()).collect(),
            opening: None,
            dialog: None,
            conversation: of.conversation.as_ref().map(|carried| Conversation {
                from: count(*carried.run),
                cause: same(&carried.cause).unwrap_or_default(),
                carried: *carried.carried,
                why: text_of(files, &carried.words),
            }),
            session: Some(SessionHeld {
                name: of.session_name.0.clone(),
                from: same(&of.session_source).unwrap_or(SessionFrom::Own),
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
            hibernated: None,
            resumes: vec![],
            handing: None,
            counts,
            boom: file.boom.or_else(|| of.boom_entry.map(boom_entry)),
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
        });
        began
    }

    fn stage_ended(&mut self, of: &v10::StageEnded, files: Files) -> Seconds {
        let ended = at(&of.at);
        let Some(stage) = self.running(&of.run_id) else {
            return ended;
        };
        let state = match of.outcome {
            v10::Outcome::Delivered => StageState::Delivered,
            v10::Outcome::EndedShort => StageState::EndedShort,
            v10::Outcome::Finished => StageState::Finished,
            v10::Outcome::Lost => StageState::Lost,
            v10::Outcome::NeverBegun => StageState::NeverBegun,
            v10::Outcome::Failed => StageState::Failed,
        };
        let group = stage.start.as_ref().and_then(|start| start.group.clone());
        let unsettled = of.settings_missing.as_ref().map(|missing| {
            let difference = v10::SettingsDifference {
                different: missing.different.clone(),
                missing: missing.missing.clone(),
                mode: missing.mode.clone(),
                process: missing.process.clone(),
                program: missing.program.clone(),
                session: missing.session.clone(),
            };
            let mode = mode_began(&missing.mode.0, stage.start.as_ref());
            Box::new(settings_differ(&difference, mode))
        });
        let ran = (of.exit_code.is_some() || of.output_file.is_some()).then(|| Ran {
            exit: of.exit_code.0.and_then(|code| i32::try_from(code).ok()),
            output: of.output_file.as_deref().and_then(|file| files.file(file)).unwrap_or_default(),
        });
        stage.end = Some(StageEnd {
            head: revision_of(&of.head.0),
            report: of.report_file.as_deref().and_then(|file| files.file(file)),
            words: text_of(files, &of.words),
            needs: of.needs.as_deref().and_then(word),
            addressee: of.addressee.0.clone(),
            last_words: of.last_words_file.as_deref().and_then(|file| files.file(file)),
            commits: of.commits.iter().map(|commit| revision(commit)).collect(),
            screen: None,
            made: read(files, &of.made_file.0).unwrap_or_default(),
            group: of.group.as_ref().and(group).map(Box::new),
            unsettled,
            left_in_pane: false,
            open_until: None,
            closed: None,
            idle_since: None,
            no_round_on: of.no_round_on.0.clone(),
            ran,
        });
        put(stage, state, ended);
        ended
    }

    fn resumed(&mut self, of: &v10::StageResumed) -> Seconds {
        let began = at(&of.at);
        let by = same(&of.by).unwrap_or(ResumedBy::Caller);
        let resume = count(*of.resume);
        if let Some(stage) = self.running(&of.run_id) {
            stage.end = None;
            stage.room = None;
            if let Some(start) = &mut stage.start {
                let account = start.hibernated.take().and_then(|held| held.account);
                let _ = account;
                start.identity.resume = resume;
                start.started_at = began;
                start.begun_at = None;
                start.first_quiet = None;
                start.record = None;
                start.observed = None;
                start.prompt = Prompt::default();
                start.resumes.push(ResumeHeld {
                    at: began,
                    by,
                    identity: start.identity.clone(),
                    words: None,
                    conversation: Conversation {
                        from: start.n,
                        cause: CarryCause::Hibernated,
                        carried: true,
                        why: None,
                    },
                });
            }
        }
        self.stand(&of.run_id, StageState::Starting, began);
        began
    }

    fn answer_received(&mut self, of: &v10::AnswerReceived, files: Files) -> Seconds {
        let received = at(&of.at);
        let words = text(files, &of.words);
        let act = match of.act {
            v10::AnswerAct::Message => Act::Message,
            v10::AnswerAct::Retry => Act::Retry,
        };
        let asked = Ask {
            at: at(&of.counted.at),
            head: revision(&of.counted.head),
            made_from: size(*of.counted.made_count),
            boom: of.counted.boom_entry.map(boom_entry),
        };
        self.questions.remove(&*of.question);
        let Some(run) = self.runs.get(&*of.run_id).copied() else {
            return received;
        };
        let name = self.held.stages[run.stage].name.clone();
        let sent_at = at_of(&of.sent_at.0);
        let answered = self.held.ends.iter_mut().rev().find(|end| {
            matches!(&end.of, EndOf::Stage { stage, start, .. } if *stage == name && *start == run.n)
        });
        if let Some(end) = answered {
            let key = of.key.as_ref().map(|_| end.of.end_key());
            end.claim = None;
            end.answer = Some(AnswerHeld {
                words,
                act,
                at: received,
                session: sent_at.map(|sent_at| Handed {
                    sent_at,
                    received_at: received,
                }),
                by: of.by.0.clone(),
                key,
            });
        }
        if sent_at.is_some() {
            if let Some(stage) = self.running(&of.run_id) {
                stage.end = None;
                if let Some(start) = &mut stage.start {
                    start.answered += 1;
                    start.asked = Some(asked);
                    start.first_quiet = None;
                }
            }
            self.stand(&of.run_id, StageState::Begun, received);
        }
        received
    }

    fn queued(&mut self, of: &v10::SubmissionQueued) -> Seconds {
        let submission = &mut self.held.submission;
        // The submission before, whose end nobody read, stands among the
        // earlier ones until it is.
        if submission.verdict.is_none() && submission.submits > 0 {
            if let Some(id) = submission.id.take() {
                submission.earlier.push(EarlierSubmission {
                    submit: submission.submits,
                    id,
                    replaced: true,
                    verdict: None,
                });
            }
        }
        submission.submits = count(*of.submission);
        submission.id = of.entry.0.clone();
        submission.request = of.request.0.clone();
        submission.before = of.previous_entry.0.clone();
        submission.verdict = None;
        submission.onto = None;
        submission.waiting = None;
        submission.waiting_since = None;
        submission.landing_refused = false;
        submission.due = false;
        submission.cut_off = false;
        submission.unread = None;
        submission.request_read = of.request.as_ref().map(|_| at(&of.at));
        at(&of.at)
    }

    fn submission_ended(&mut self, of: &v10::SubmissionEnded, files: Files) -> Seconds {
        let read = verdict(
            files,
            &Ending {
                outcome: &of.outcome,
                commit: &of.commit.0,
                words: &of.words,
                files_file: &of.files_file.0,
                place_removed: *of.place_removed,
                branch_removed: *of.branch_removed,
            },
        );
        let submit = count(*of.submission);
        let submission = &mut self.held.submission;
        let earlier = |entry: &&mut EarlierSubmission| entry.submit == submit;
        if submit != submission.submits {
            if let Some(entry) = submission.earlier.iter_mut().find(earlier) {
                entry.verdict = Some(read);
            }
            return at(&of.at);
        }
        submission.onto = revision_of(&of.onto.0);
        submission.verdict = Some(read);
        submission.waiting = None;
        submission.waiting_since = None;
        submission.landing_refused = false;
        submission.cut_off = false;
        at(&of.at)
    }

    fn forecast(&mut self, of: &v10::ForecastChanged, files: Files) -> Seconds {
        let head = revision(&of.head);
        let onto = revision(&of.onto);
        let entries = contesters(&of.entries);
        let forecast = match of.result {
            v10::Forecast::Clear => Forecast::Clear { head, onto },
            v10::Forecast::Conflict => Forecast::Conflict {
                head,
                onto,
                files: lines(files, &of.files_file.0),
                with: entries.iter().map(|entry| entry.from.clone()).collect(),
                words: text_of(files, &of.words).unwrap_or_default(),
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
        use host::Event::*;
        match event {
            PlaceRegistered(of) => {
                let place = &mut self.held.place;
                self.registered = true;
                place.id = PlaceId(of.path.to_string());
                place.repository = of.repository_path.to_string();
                place.location = of.location_path.to_string();
                let repository = place.repository.clone();
                for stage in &mut self.held.stages {
                    if let Some(carry) = stage.room.as_mut().and_then(|room| room.carry.as_mut()) {
                        carry.start.repository = repository.clone();
                    }
                    if let Some(start) = &mut stage.start {
                        start.identity.repository = repository.clone();
                        for resume in &mut start.resumes {
                            resume.identity.repository = repository.clone();
                        }
                    }
                }
            }
            PlaceUnregistered(_) => self.registered = false,
            CheckoutRegistered(of) => {
                if let Some(checkout) = self.checkout(*of.checkout) {
                    checkout.repository = of.repository_path.to_string();
                    checkout.folder = of.folder_path.to_string();
                }
            }
            CluesShown(of) => self.held.shown = Some(of.clues.to_string()),
            TerminalUsed(of) => {
                let from = self
                    .held
                    .stages
                    .iter()
                    .filter_map(|stage| stage.start.as_ref()?.terminal.as_ref())
                    .find(|held| held.profile == *of.terminal)
                    .map_or(NamedBy::Neither, |held| held.from);
                if !self.held.terminals.iter().any(|held| held.profile == *of.terminal) {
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
                    let from = start.terminal.as_ref().map_or(NamedBy::Neither, |of| of.from);
                    start.terminal = Some(ProfileHeld {
                        profile: of.terminal.to_string(),
                        from,
                    });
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
                    repository: self.held.place.repository.clone(),
                    place: self.held.place.name.clone(),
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
                let Some(room) = self.held.stages[index].room.as_mut() else {
                    return;
                };
                room.live = of.processes.iter().map(process).collect();
                room.live_unread = of.unread_words.0.clone();
                room.left = of
                    .left
                    .as_ref()
                    .and_then(|_| room.carry.as_ref().map(|carry| carry.start.clone()));
            }
            ScreenRead(of) => {
                let screen = files.file(&of.screen_file);
                if let Some(end) = self.end_of(&of.run_id) {
                    end.screen = screen;
                }
            }
            AgentLeft(of) => {
                if let Some(end) = self.end_of(&of.run_id) {
                    end.left_in_pane = true;
                }
            }
            SubmissionUnread(of) => {
                if let host::v1::LandingOf::Submission = of.of {
                    self.held.submission.unread = Some(of.words.to_string());
                }
            }
            EntryPassedOver(of) => self.held.submission.passed_over.push(PassedOver {
                branch: of.entry.to_string(),
                words: of.words.to_string(),
            }),
            _ => {}
        }
    }

    fn local_start(&mut self, run_id: &str, resume: i64) -> Option<&mut StartHeld> {
        self.start_of(run_id)
            .filter(|start| start.identity.resume == count(resume))
    }

    fn agent_read(&mut self, of: &host::v1::AgentRead) {
        let read_at = at(&of.at);
        let Some(start) = self.local_start(&of.run_id, *of.resume) else {
            return;
        };
        start.first_quiet = at_of(&of.quiet_since_at.0).or(start.first_quiet);
        start.asking_since = at_of(&of.asking_since_at.0);
        start.waiting_read = at_of(&of.waiting_since_at.0).map(|since| WaitingRead {
            since,
            at: read_at,
        });
        start.unread_since = at_of(&of.unread_since_at.0);
        start.own_work_since = at_of(&of.own_work_since_at.0);
        start.outlives_since = at_of(&of.outlives_since_at.0);
        start.ended_quiet_at = at_of(&of.ended_quiet_at.0);
        start.observed = of.exited.as_ref().map(|exit| {
            let exit_at = at(&exit.at);
            let code = exit.code.0.and_then(|code| i32::try_from(code).ok());
            let exit = match (code, *exit.gone) {
                (Some(code), _) => Exit::Code { code },
                (None, true) => Exit::Gone,
                (None, false) => Exit::Ended,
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
    for aside in &of.set_aside {
        state
            .set_aside
            .entry(aside.region.to_string())
            .or_default()
            .insert(aside.inner.to_string(), aside.state.to_string());
    }
    let transition = of.transition.to_string();
    if !state.applied.contains(&transition) {
        state.applied.push(transition);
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
        lands: *of.lands,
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
