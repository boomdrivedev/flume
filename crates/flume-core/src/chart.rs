//! A statechart kind's step (74, 175, 176; core.42): each settle of a
//! place under a statechart kind steps its sessions as a simple kind's
//! current stage is stepped, then reads the place's branch's head once,
//! serves every evidence the statechart and the stage template read at
//! it, ticks the statechart once on the family's engine, and in one write
//! by compare-and-set holds the next state with each effect the tick
//! planned performed: `start_sessions` records its stage's entry and the
//! entry's sessions, each held as a stage of the place, and each is
//! started as any stage is. flume moves no region of its own: the engine
//! decides every transition, and an effect whose proof the evidence
//! holds is planned no more, so a settle repeated performs nothing twice.

use crate::start::Start;
use crate::{atoms, Act, Answer, Commit, Engine};
use flume_seams::*;
use std::collections::BTreeMap;
use toml::Value;

impl Engine {
    /// The settle's step for a place of a statechart kind: a session's
    /// step where one moves, else the statechart's one tick of the settle,
    /// which `ticked` says was taken; true when something changed (176).
    pub(crate) fn chart_step(&self, id: &PlaceId, held: &HeldState, ticked: &mut bool) -> bool {
        if (0..held.stages.len()).any(|index| self.step_session(id, held, index)) {
            return true;
        }
        if *ticked {
            return false;
        }
        *ticked = true;
        self.tick_chart(id)
    }

    /// Steps the session at `index` as a simple kind's current stage is
    /// stepped, by its index: its prompt delivered, its beginning read, its
    /// end read, and its stop-short's agent let go once quiet; a session
    /// of a stage that no longer works ended once quiet instead (30, 31,
    /// 175, 198). True when it changed something.
    fn step_session(&self, id: &PlaceId, held: &HeldState, index: usize) -> bool {
        if held.stages[index].session.is_some() && !works(held, index) {
            return self.end_left(id, held, index);
        }
        let at = Some(index);
        match held.stages[index].state {
            // A session waiting on readiness a retry has since passed starts
            // (12, 49).
            StageState::WaitingOnReadiness if held.readiness.failed().is_none() => {
                !matches!(self.start_stage(id, index, None), Start::NoPlace)
            }
            StageState::Starting | StageState::Started => self.deliver(id, at),
            StageState::NeverBegun => self.begun_after(id, at),
            StageState::Begun | StageState::Stuck | StageState::Lost => self.read_end(id, at),
            StageState::EndedShort => self.found_work(id, at) || self.close_session(id, at),
            _ => false,
        }
    }

    /// Ends the session at `index`, whose stage no longer works: its live
    /// agent once quiet or stopped, and a start not yet made never made,
    /// so nothing of it starts after its stage ended; its state reads
    /// stopped where it had not ended, and stays as it ended otherwise
    /// (31, 175; core.10). True when it changed something.
    fn end_left(&self, id: &PlaceId, held: &HeldState, index: usize) -> bool {
        let unstarted = |state: StageState| {
            matches!(
                state,
                StageState::NotReached
                    | StageState::OnHold
                    | StageState::WaitingForRoom
                    | StageState::WaitingOnReadiness
            )
        };
        let stage = &held.stages[index];
        let Some(start) = stage.start.clone().filter(|start| start.live) else {
            if !unstarted(stage.state) {
                return false;
            }
            let name = stage.name.clone();
            return self
                .act_on(id, |held| {
                    let stops = held
                        .stages
                        .get(index)
                        .is_some_and(|stage| stage.name == name && unstarted(stage.state));
                    if !stops {
                        return (false, vec![]);
                    }
                    (
                        true,
                        vec![Commit::of("v1.StageStopped").of_stage(held, index)],
                    )
                })
                .unwrap_or(false);
        };
        // An agent whose open runs beside the task is ended once it has
        // opened.
        if crate::start::opening(held, &start.identity) {
            return false;
        }
        let reading = self.read_agent(id, &start);
        if reading.state != AgentState::Stopped {
            if !reading.quiet() {
                return false;
            }
            return self.close_for(id, &start, CloseFor::Session).is_ok();
        }
        self.session_closed(id, &start.identity);
        true
    }

    /// The session under `identity` left by its statechart's tick, its
    /// agent closed or read stopped: gone, its stage stopped where it had
    /// not ended (31, 175).
    pub(crate) fn session_closed(&self, id: &PlaceId, identity: &Identity) {
        self.on_start(id, identity, |held, index| {
            let state = held.stages[index].state;
            let mut facts = vec![Commit::of("v1.AgentGone").of_start(held, index)];
            if state == StageState::Starting || state.running() {
                facts.push(Commit::of("v1.StageStopped").of_stage(held, index));
            }
            facts
        });
    }

    /// The statechart's one tick: its held text and the stage template's
    /// read back through the kinds seam, the head read once, the evidence
    /// served at it, the engine's tick run over the held state, and, where
    /// anything fired, the next state written by compare-and-set with
    /// `start_sessions` performed for each stage it was planned at, then
    /// each session it recorded started (74, 75, 175, 176, 178); whether
    /// the run is over held, a run turned over submitted or ended, and a
    /// failure no transition takes left waiting on the caller (111, 112,
    /// 114, 130). True when it wrote anything.
    fn tick_chart(&self, id: &PlaceId) -> bool {
        let Some(read) = self.held(id) else {
            return false;
        };
        let held = read;
        if held.phase != Phase::Live {
            return false;
        }
        let (Some(chart), Some(statechart)) = (&held.chart, &held.place.materials.kind.statechart)
        else {
            return false;
        };
        let charts = match self
            .resolver
            .kinds()
            .read_statechart(statechart, &chart.template)
        {
            Ok(charts) => charts,
            Err(reason) => {
                self.chart_failed(
                    id,
                    format!(
                        "the statechart of {} could not be read back: {reason}",
                        held.place.id
                    ),
                );
                return false;
            }
        };
        let place = &held.place;
        let head = self
            .history
            .head(&place.materials.repository, &place.branch)
            .unwrap_or_else(|| place.base_revision.clone());
        let state = chart.state.state();
        let now = self.host.now();
        let ends = stage_ends(&held, statechart, chart, &state, self.defaults.send_backs);
        let snapshot = snapshot_of(&held, chart, &state, &ends, now);
        let proofs = BTreeMap::from([(
            atoms::START_SESSIONS.to_string(),
            atoms::STAGE_STARTED.to_string(),
        )]);
        let tick =
            match weir_engine::tick(&charts.chart, &charts.templates, &proofs, &state, &snapshot) {
                Ok(tick) => tick,
                Err(refusal) => {
                    self.chart_failed(
                        id,
                        format!(
                            "the statechart of {} did not tick at {}: {} (176)",
                            place.id, refusal.path, refusal.reason
                        ),
                    );
                    return false;
                }
            };
        // The run is over once every top region holds a final state, as the
        // tick leaves it (176).
        let over = charts.chart.regions.iter().all(|(name, region)| {
            tick.next
                .regions
                .get(name)
                .and_then(|held| region.states.get(held))
                .is_some_and(|state| state.is_final)
        });
        // A submission failed or conflicting that the tick takes nowhere
        // leaves the run over and the place waiting on its caller with the
        // merge queue's words (112, 130).
        let untaken = (over && held.submission.waiting.is_none() && !held.submission.due)
            .then(|| failure_words(&held.submission))
            .flatten();
        if tick.fired.is_empty() && over == chart.over && untaken.is_none() {
            return false;
        }
        // Each stage `start_sessions` was planned at, by its path, with the
        // entry it records and the sessions of that entry (175, 178).
        let planned: Vec<(String, u32, Vec<ChartSession>)> = tick
            .fired
            .iter()
            .flat_map(|fired| &fired.effects)
            .filter(|effect| effect.atom == atoms::START_SESSIONS)
            .filter_map(|effect| stage_of(&effect.region))
            .filter(|path| state.is_live(&template_region(path)))
            .filter_map(|path| {
                let stage = statechart.stages.get(&path)?;
                let entry = entry_of(&state, &path);
                let sessions = self.sessions_of(&held, &path, entry, stage, &head);
                Some((path, entry, sessions))
            })
            .collect();
        // Each stage the tick sent back, by its path, with the words of the
        // session that found work (112, 131, 175).
        let sent_back: Vec<(String, Option<String>)> = tick
            .fired
            .iter()
            .filter(|fired| fired.to == atoms::SENT_BACK && fired.from != fired.to)
            .filter_map(|fired| stage_of(&fired.region))
            .map(|path| {
                let words = ends.get(&path).and_then(|end| end.words.clone());
                (path, words)
            })
            .collect();
        let decisions = weir_engine::decisions(&charts.chart, &charts.templates, &tick.next)
            .map(|standing| DecisionHeld::of(&standing))
            .unwrap_or_default();
        let from = chart.state.clone();
        let next = ObjectHeld::of(&tick.next);
        let started = self.act_on(id, |held| {
            if held.phase != Phase::Live {
                return (vec![], vec![]);
            }
            let Some(chart) = held.chart.as_ref() else {
                return (vec![], vec![]);
            };
            // A settle beside this one ticked first: its tick stands, and
            // this one's is not taken (75).
            if chart.state != from {
                return (vec![], vec![]);
            }
            let turned = over && !chart.over;
            // Submitted once no session of it is live; a role's run is done
            // at its run's end, with no caller's word.
            let due = turned && held.place.materials.kind.lands;
            let done = turned && !due && held.role.is_some();
            let mut words = chart.words.clone();
            let mut sent = vec![];
            for (path, said) in &sent_back {
                let mut back = serde_json::json!({ "path": path });
                if let Some(said) = said {
                    back["words"] = serde_json::json!(said);
                    words = Some(said.clone());
                }
                sent.push(back);
            }
            let mut entered = vec![];
            let mut failures = vec![];
            let mut stages = vec![];
            let mut started = vec![];
            for (path, entry, sessions) in &planned {
                let recorded = chart.stages.get(path).map_or(0, |stage| stage.entry);
                if recorded == *entry {
                    continue;
                }
                if sessions.is_empty() {
                    // A rule that matched no file ends its stage stopped at
                    // the next tick, and status says so (56, 175).
                    if let Some(ChartAgents::Rule { rule, pattern }) = held
                        .place
                        .materials
                        .kind
                        .statechart
                        .as_ref()
                        .and_then(|statechart| statechart.stages.get(path))
                        .map(|stage| &stage.agents)
                    {
                        failures.push(format!(
                            "the stage {path}'s rule {rule} matched no file of {} at {head}, so it gave no session (175)",
                            pattern.as_deref().unwrap_or_default()
                        ));
                    }
                }
                let taken = (!sessions.is_empty()).then(|| words.take()).flatten();
                entered.push(serde_json::json!({
                    "path": path,
                    "entry": entry,
                    "words_taken": !sessions.is_empty(),
                }));
                for session in sessions {
                    // A hold naming the stage's path, or the session, holds
                    // it until a retry names either (47, 175).
                    let name = session.name();
                    let on_hold = held.holds.iter().any(|hold| {
                        matches!(&hold.on, HoldOn::Stage { stage } if *stage == *path || *stage == name)
                    });
                    // A place whose readiness failed starts no session, as a
                    // simple kind's first stage waits on it (12, 175).
                    let unready =
                        held.readiness.failed().is_some() && !held.place.materials.kind.starts_unready;
                    if !on_hold && !unready {
                        started.push((held.stages.len() + stages.len(), taken.clone()));
                    }
                    stages.push(StageHeld {
                        name,
                        state: if on_hold {
                            StageState::OnHold
                        } else if unready {
                            StageState::WaitingOnReadiness
                        } else {
                            StageState::NotReached
                        },
                        starts: 0,
                        refused_part: None,
                        refused_setting: None,
                        end: None,
                        start: None,
                        since: None,
                        room: None,
                        counts: None,
                        session: Some(session.clone()),
                    });
                }
            }
            let mut ticked = Commit::of("v1.ChartTicked")
                .with("state", &next)
                .with("over", over)
                .with("due", due)
                .with("done", done)
                .with_some("waiting", untaken.as_ref());
            if !decisions.is_empty() {
                ticked = ticked.with("decisions", &decisions);
            }
            if !sent.is_empty() {
                ticked = ticked.with("sent_back", sent);
            }
            if !entered.is_empty() {
                ticked = ticked.with("entered", entered);
            }
            if !failures.is_empty() {
                ticked = ticked.with("failures", failures);
            }
            if !stages.is_empty() {
                ticked = ticked.with("stages", stages);
            }
            (started, vec![ticked])
        });
        for (index, words) in started.unwrap_or_default() {
            self.start_stage(id, index, words);
        }
        true
    }

    /// The sessions of the stage at `path` for its entry `entry`: one for
    /// each agent it lists, with that agent's settings as its own, or, for
    /// `every-file`, one for each file of the place's branch at `head` its
    /// pattern matches, in path order, with the file held and no settings
    /// of its own; each numbered from 1 in that order (175, 178, C.2).
    fn sessions_of(
        &self,
        held: &HeldState,
        path: &str,
        entry: u32,
        stage: &ChartStage,
        head: &Revision,
    ) -> Vec<ChartSession> {
        let given: Vec<(Settings, Option<String>)> = match &stage.agents {
            ChartAgents::Entries(entries) => entries
                .iter()
                .map(|settings| (settings.clone(), None))
                .collect(),
            ChartAgents::Rule {
                rule,
                pattern: Some(pattern),
            } if rule == atoms::EVERY_FILE => {
                let mut files: Vec<String> = self
                    .history
                    .files(&held.place.materials.repository, head)
                    .into_iter()
                    .filter(|file| crate::glob::matches(pattern, file))
                    .collect();
                files.sort();
                files.dedup();
                files
                    .into_iter()
                    .map(|file| (Settings::default(), Some(file)))
                    .collect()
            }
            ChartAgents::Rule { .. } => vec![],
        };
        given
            .into_iter()
            .zip(1..)
            .map(|((settings, file), n)| session(path, entry, n, file, settings, stage))
            .collect()
    }

    /// A retry naming a statechart place's stage by its path: the hold on
    /// it ended, and each of its sessions it held, but those held by their
    /// own names, started; refused, naming its sessions, where no hold names
    /// it (47, 49, 175).
    pub(crate) fn retry_chart_stage(&self, place: &PlaceId, path: &str) -> Answer {
        let on = HoldOn::Stage {
            stage: path.to_string(),
        };
        let held_sessions = self.act_on(place, |held| {
            if !held.holds.iter().any(|hold| hold.on == on) {
                return (None, vec![]);
            }
            let sessions: Vec<usize> = (0..held.stages.len())
                .filter(|index| {
                    let stage = &held.stages[*index];
                    stage.state == StageState::OnHold
                        && (stage.name == path || held.hold_on(&stage.name).is_none())
                        && stage
                            .session
                            .as_ref()
                            .is_some_and(|session| session.stage == path)
                })
                .collect();
            (
                Some(sessions),
                vec![Commit::of("v1.HoldLifted")
                    .with("on", "stage")
                    .with("stage", path)],
            )
        });
        let Some(Some(sessions)) = held_sessions else {
            let names = self
                .held(place)
                .map(|read| {
                    read.stages
                        .iter()
                        .filter(|stage| {
                            stage
                                .session
                                .as_ref()
                                .is_some_and(|session| session.stage == path)
                        })
                        .map(|stage| stage.name.clone())
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            return Answer::refused(format!(
                "the stage {path} of the place {place} is not on hold; a retry names one of its sessions{}",
                if names.is_empty() {
                    ", and it has none yet".to_string()
                } else {
                    format!(": {}", names.join(", "))
                }
            ));
        };
        for index in sessions {
            self.start_stage(place, index, None);
        }
        self.settle_place(place);
        self.acted(Act::Retry, place)
    }

    /// A tick that could not be made, recorded once among the place's
    /// failures (56).
    fn chart_failed(&self, id: &PlaceId, failure: String) {
        self.log(&failure);
        self.act_on(id, |held| {
            let facts = if held.failures.last() == Some(&failure) {
                vec![]
            } else {
                vec![Commit::of("v1.FailureRead").with("words", &failure)]
            };
            ((), facts)
        });
    }
}

/// The session `n` of the stage at `path` for its entry `entry`: its
/// declaration the stage's prompt, its deliverables with `{{session}}` and
/// `{{file}}` filled, and `settings` as its one agent (30, 33, 175, C.2).
fn session(
    path: &str,
    entry: u32,
    n: u32,
    file: Option<String>,
    settings: Settings,
    stage: &ChartStage,
) -> ChartSession {
    let fill = |text: &str| {
        let text = text.replace(
            &format!("{{{{{}}}}}", PromptPart::Session.name()),
            &n.to_string(),
        );
        match &file {
            Some(file) => text.replace(
                &format!("{{{{{}}}}}", PromptPart::File.name()),
                file.as_str(),
            ),
            None => text,
        }
    };
    let deliverables = stage
        .deliverables
        .iter()
        .map(|deliverable| match deliverable {
            Deliverable::Report { path } => Deliverable::Report { path: fill(path) },
            Deliverable::CommittedReport { path } => {
                Deliverable::CommittedReport { path: fill(path) }
            }
            other => other.clone(),
        })
        .collect();
    let mut session = ChartSession {
        stage: path.to_string(),
        entry,
        n,
        file: file.map(Material::new),
        declared: Stage {
            name: String::new(),
            prompt: stage.prompt.clone().unwrap_or_default(),
            conversation: false,
            deliverables,
            agents: vec![settings],
            waits: false,
            quiet_limit: None,
            send_back_to: None,
            send_back_limit: None,
            makes: vec![],
            repeats: false,
            hibernates: false,
        }
        .into(),
    };
    let name = session.name();
    session.declared.edit(|declared| declared.name = name);
    session
}

/// Whether `name` is a stage of `held`'s statechart kind, by its path
/// (175).
pub(crate) fn is_chart_stage(held: &HeldState, name: &str) -> bool {
    held.place
        .materials
        .kind
        .statechart
        .as_ref()
        .is_some_and(|statechart| statechart.stages.contains_key(name))
}

/// The stage template's region under the stage at `path` (175).
pub(crate) fn template_region(path: &str) -> String {
    format!("{path}.{}", atoms::TEMPLATE_REGION)
}

/// The stage whose template region is `region`, by its path; none for any
/// other region (175).
pub(crate) fn stage_of(region: &str) -> Option<String> {
    region
        .strip_suffix(&format!(".{}", atoms::TEMPLATE_REGION))
        .map(str::to_string)
}

/// The entry of the stage at `path` its template's region now runs: one
/// more than the instances the engine set aside under `<path>#`, so a
/// settle repeated reads the same entry (74, 175; weir 97).
pub(crate) fn entry_of(state: &weir_engine::ObjectState, path: &str) -> u32 {
    let prefix = format!("{path}#");
    let aside = state
        .set_aside
        .keys()
        .filter(|key| key.starts_with(&prefix))
        .count();
    u32::try_from(aside).unwrap_or(u32::MAX).saturating_add(1)
}

/// Whether the session at `index` belongs to a stage that works: its
/// stage's template region live and `working`, at the entry it was
/// recorded for (175, 176). A simple kind's stage always works.
pub(crate) fn works(held: &HeldState, index: usize) -> bool {
    let (Some(session), Some(chart)) = (&held.stages[index].session, &held.chart) else {
        return true;
    };
    let state = chart.state.state();
    let region = template_region(&session.stage);
    state.is_live(&region)
        && state.regions.get(&region).map(String::as_str) == Some(atoms::WORKING)
        && entry_of(&state, &session.stage) == session.entry
}

/// A stage's end as `stage.end` reads it, with the words of the session
/// that found work where one did (175, 178).
pub(crate) struct StageEnded {
    pub end: &'static str,
    pub words: Option<String>,
}

/// `stage.end` of each stage whose template region is live and working at
/// the entry its sessions were recorded for, from those sessions' held
/// states (31, 112, 131, 175; design 10): sent back where one ended short
/// having found work and the stage was sent back fewer times than its
/// bound, `send_backs` flume's own where it names none; else stopped where
/// one found work, where its rule gave no session, or where too few of its
/// sessions are left that were not stopped for its join; else passed
/// where its join is met by sessions delivered; else none. A session that
/// asks, is lost, stuck or never begun keeps its stage working.
pub(crate) fn stage_ends(
    held: &HeldState,
    statechart: &KindStatechart,
    chart: &ChartHeld,
    state: &weir_engine::ObjectState,
    send_backs: u32,
) -> BTreeMap<String, StageEnded> {
    let mut ends = BTreeMap::new();
    for (path, recorded) in &chart.stages {
        let region = template_region(path);
        let working = state.is_live(&region)
            && state.regions.get(&region).map(String::as_str) == Some(atoms::WORKING);
        if !working || recorded.entry != entry_of(state, path) {
            continue;
        }
        let Some(stage) = statechart.stages.get(path) else {
            continue;
        };
        let sessions: Vec<&StageHeld> = held
            .stages
            .iter()
            .filter(|held| {
                held.session.as_ref().is_some_and(|session| {
                    session.stage == *path && session.entry == recorded.entry
                })
            })
            .collect();
        let found = sessions.iter().find(|session| {
            session.state == StageState::EndedShort
                && session.end.as_ref().and_then(|end| end.needs) == Some(StopKind::FoundWork)
        });
        let delivered = sessions
            .iter()
            .filter(|session| matches!(session.state, StageState::Delivered | StageState::Finished))
            .count();
        let left = sessions
            .iter()
            .filter(|session| session.state != StageState::Stopped)
            .count();
        let needed = stage.join.needs(sessions.len());
        let limit = stage.send_back_limit.unwrap_or(send_backs);
        let ended = |end: &'static str, words: Option<String>| StageEnded { end, words };
        let end = match found {
            Some(found) => {
                let words = found.end.as_ref().and_then(|end| end.words.clone());
                if recorded.send_backs < limit {
                    Some(ended(atoms::SENT_BACK, words))
                } else {
                    Some(ended(atoms::STOPPED, words))
                }
            }
            None if sessions.is_empty() || left < needed => Some(ended(atoms::STOPPED, None)),
            None if delivered >= needed => Some(ended(atoms::PASSED, None)),
            None => None,
        };
        if let Some(end) = end {
            ends.insert(path.clone(), end);
        }
    }
    ends
}

/// The tick's one snapshot of the place at `now` (176, 178): at each live
/// region, `region.entered`, when it entered the state it holds; at each
/// stage template's region, `stage.started`, whether the entry it runs is
/// recorded, read true where the region is not live, so nothing is
/// started for a stage its region has left, and `stage.end` as
/// [`stage_ends`] reads it; and for the object,
/// `place.submission`, its newest submission's outcome as flume confirmed
/// it, `open` while one is in flight and none before the first, and
/// `place.submissions`, how many times flume submitted it.
fn snapshot_of(
    held: &HeldState,
    chart: &ChartHeld,
    state: &weir_engine::ObjectState,
    ends: &BTreeMap<String, StageEnded>,
    now: Seconds,
) -> weir_engine::Snapshot {
    let mut regions: BTreeMap<String, BTreeMap<String, Value>> = BTreeMap::new();
    for (path, at) in &chart.state.entered_at {
        if !state.is_live(path) {
            continue;
        }
        let at = i64::try_from(*at)
            .ok()
            .and_then(|at| chrono::DateTime::from_timestamp(at, 0));
        if let Some(at) = at {
            regions.entry(path.clone()).or_default().insert(
                atoms::REGION_ENTERED.into(),
                Value::String(at.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)),
            );
        }
    }
    for region in state.regions.keys() {
        let Some(path) = stage_of(region) else {
            continue;
        };
        let started = !state.is_live(region)
            || chart
                .stages
                .get(&path)
                .is_some_and(|recorded| recorded.entry == entry_of(state, &path));
        let values = regions.entry(region.clone()).or_default();
        values.insert(atoms::STAGE_STARTED.into(), Value::Boolean(started));
        if let Some(end) = ends.get(&path) {
            values.insert(atoms::STAGE_END.into(), Value::String(end.end.into()));
        }
    }
    let submission = &held.submission;
    let mut evidence = BTreeMap::from([(
        atoms::PLACE_SUBMISSIONS.to_string(),
        Value::Integer(i64::from(submission.submits)),
    )]);
    let outcome = match &submission.verdict {
        // A submission due is one in flight: the outcome of the one before
        // it is no longer the newest (111, 133).
        _ if submission.due => Some("open"),
        Some(verdict) => Some(verdict_word(verdict)),
        None if submission.submits > 0 => Some("open"),
        None => None,
    };
    if let Some(outcome) = outcome {
        evidence.insert(
            atoms::PLACE_SUBMISSION.into(),
            Value::String(outcome.into()),
        );
    }
    // One answer a tick, the oldest the engine has not applied (97, 176;
    // design 12).
    let responses = chart
        .answers
        .iter()
        .find(|answer| !state.applied.contains(&answer.id))
        .map(|answer| weir_engine::Response {
            id: answer.id.clone(),
            answer: answer.answer.clone(),
        })
        .into_iter()
        .collect();
    weir_engine::Snapshot {
        at: time_at(now),
        evidence,
        regions,
        responses,
        owner: None,
        children: vec![],
    }
}

/// The merge queue's words of a failed or conflicting submission, as a
/// statechart place's held state words them; none for any other outcome
/// (112, 133).
pub(crate) fn failure_words(submission: &SubmissionHeld) -> Option<String> {
    match submission.verdict.as_ref()? {
        Verdict::Failed { words } => Some(format!("the submission failed: {words}")),
        Verdict::Conflict { words, .. } => {
            Some(format!("the submission conflicted with its base: {words}"))
        }
        _ => None,
    }
}

/// The decision standing at `region` of a statechart place, where one
/// does (130, 176).
pub(crate) fn decision_at<'a>(held: &'a HeldState, region: &str) -> Option<&'a DecisionHeld> {
    held.chart
        .as_ref()?
        .decisions
        .iter()
        .find(|decision| decision.region == region)
}

/// The answer given the decision at `region` that the engine has not yet
/// applied, where one was (176).
pub(crate) fn unapplied<'a>(chart: &'a ChartHeld, region: &str) -> Option<&'a AnswerGiven> {
    chart
        .answers
        .iter()
        .find(|answer| answer.region == region && !chart.state.applied.contains(&answer.id))
}

/// A verdict's word, as `place.submission` reads it (133, 178).
pub(crate) fn verdict_word(verdict: &Verdict) -> &'static str {
    match verdict {
        Verdict::Landed { .. } => "landed",
        Verdict::Failed { .. } => "failed",
        Verdict::Conflict { .. } => "conflict",
        Verdict::Withdrawn => "withdrawn",
        Verdict::Refused { .. } => "refused",
    }
}
