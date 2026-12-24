//! A statechart kind's step. Each settle of a place under a statechart
//! kind steps its sessions as a simple kind's current stage is stepped,
//! then reads the place's branch's head once, serves every evidence the
//! statechart and the stage template read at it, ticks the statechart
//! once on the family's engine, and in one write by compare-and-set holds
//! the next state with each effect the tick planned performed:
//! `start_sessions` records its stage's entry and the entry's sessions,
//! each held as a stage of the place, and each is started as any stage
//! is. Where that tick's transitions were written, the settle settles the
//! place again in the same command, its sessions stepped and its
//! statechart ticked once more over a new read at the head, until a tick
//! fires nothing or the settle's steps are spent
//! (a-place-moves-on-as-soon-as-a-settle-reads-that-it-may). flume moves
//! no region of its own: the engine
//! decides every transition, and an effect whose proof the evidence
//! holds is planned no more, so a settle repeated performs nothing twice
//! (flume-runs-a-statechart-kind-on-the-familys-engine-and-decides-no-transition).

use crate::start::Start;
use crate::{atoms, Act, Answer, Engine, Step};
use flume_seams::*;
use std::collections::BTreeMap;
use toml::Value;

/// What one tick of a place's statechart did.
enum Ticked {
    /// It wrote nothing: nothing fired, or it could not tick.
    Nothing,
    /// It changed the place, or another settle's tick stands, and no
    /// transition of its own was written.
    Changed,
    /// The transitions it fired were written.
    Fired,
}

impl Engine {
    /// The settle's step for a place of a statechart kind: a session's
    /// step where one moves, else a tick of the statechart, until
    /// `ticked` says the settle's last tick wrote no transition; true when
    /// something changed. A tick whose transitions were written settles
    /// the place again in the same command: its sessions stepped, then a
    /// new read of its evidence at the head and one tick more, until a
    /// tick fires nothing or the settle's steps are spent. So the settle
    /// that reads a stage's end also moves its region and starts the next
    /// entry's sessions
    /// (a-place-moves-on-as-soon-as-a-settle-reads-that-it-may,
    /// flume-runs-a-statechart-kind-on-the-familys-engine-and-decides-no-transition).
    pub(crate) fn chart_step(&self, id: &PlaceId, held: &HeldState, ticked: &mut bool) -> bool {
        if (0..held.stages.len()).any(|index| self.step_session(id, held, index)) {
            return true;
        }
        if *ticked {
            return false;
        }
        match self.tick_chart(id) {
            Ticked::Fired => true,
            Ticked::Changed => {
                *ticked = true;
                true
            }
            Ticked::Nothing => {
                *ticked = true;
                false
            }
        }
    }

    /// Steps the session at `index` as a simple kind's current stage is
    /// stepped, by its index: its prompt delivered, its beginning read, its
    /// end read, and its stop-short's agent let go once quiet, through the
    /// one dispatch by state, [`Engine::close_step`]; a session of a stage
    /// that no longer works ended once quiet instead. A command stage's
    /// session whose start flume's store refused starts again, and so does
    /// a session waiting on readiness a retry has since passed. True when
    /// it changed something.
    fn step_session(&self, id: &PlaceId, held: &HeldState, index: usize) -> bool {
        let stage = &held.stages[index];
        let goes_on = stage.session.is_none() || works(held, index);
        let command = stage
            .session
            .as_ref()
            .is_some_and(|session| !session.command.is_empty());
        let starts = match (stage.state, command) {
            (StageState::NotReached, true) => stage.start.is_none(),
            (StageState::WaitingOnReadiness, false) => held.readiness.failed().is_none(),
            _ => false,
        };
        if goes_on && starts {
            return !matches!(
                self.start_stage(id, index, crate::acts::untaken_words(stage)),
                Start::NoPlace | Start::Lapsed(_) | Start::Holds(_)
            );
        }
        if goes_on
            && !command
            && stage.state == StageState::EndedShort
            && self.found_work(id, Some(index))
        {
            return true;
        }
        self.close_step(id, held, index)
    }

    /// Ends the session at `index`, whose stage no longer works: its live
    /// agent once quiet or stopped, and a start not yet made never made,
    /// so nothing of it starts after its stage ended; its state reads
    /// stopped where it had not ended, and stays as it ended otherwise.
    /// True when it changed something.
    pub(crate) fn end_left(&self, id: &PlaceId, held: &HeldState, index: usize) -> bool {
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
        let Some(start) = stage.start.clone().filter(|start| !start.exited()) else {
            if !unstarted(stage.state) {
                return false;
            }
            let name = stage.name.clone();
            return self
                .update(id, |held| {
                    let Some(stage) = held
                        .stages
                        .get_mut(index)
                        .filter(|stage| stage.name == name && unstarted(stage.state))
                    else {
                        return Step::Keep(false);
                    };
                    stage.state = StageState::Stopped;
                    stage.room = None;
                    Step::Write(true)
                })
                .unwrap_or(false);
        };
        // A command's run whose open went unanswered closed its stage
        // already: what it left is ended once found, and its exit is its
        // watch's to say.
        if start.command && start.unanswered.is_some() {
            return self.end_late_run(id, &start);
        }
        // A command's run is no agent: it is ended at once, with no force
        // and no quiet to wait for
        // (a-caller-stops-or-retries-a-command-with-no-force).
        if start.command {
            if let Closed::Refused { reason } = self.agent_on(&start).close() {
                if self.agent_on(&start).state() != AgentState::Stopped {
                    self.failed_end(id, &start.identity, &reason);
                }
            }
            self.end_start(
                id,
                &start.identity,
                |_, state| {
                    if *state == StageState::Starting || state.running() {
                        *state = StageState::Stopped;
                    }
                },
                None,
            );
            return true;
        }
        let reading = self.read_agent(id, &start);
        if reading.state != AgentState::Stopped {
            if !self.quiet_or_bare(&start, &reading) {
                return stage.state == StageState::NeverBegun
                    && start.ended_quiet_at.is_none()
                    && self.outlives(id, &start);
            }
            if let Closed::Refused { reason } = self.agent_on(&start).close() {
                self.failed_end(id, &start.identity, &reason);
                return false;
            }
        }
        self.end_start(
            id,
            &start.identity,
            |_, state| {
                if *state == StageState::Starting || state.running() {
                    *state = StageState::Stopped;
                }
            },
            None,
        );
        true
    }

    /// Ends what the unanswered run of the command's `start` left, as soon
    /// as it is found, with no force and no quiet to wait for, and writes
    /// no exit of its own: the start's exit is what its watch hears, so
    /// nothing is done while the terminal does not answer. True when the
    /// close was heard
    /// (a-command-stage-runs-one-declared-command-in-place-of-an-agent,
    /// a-caller-stops-or-retries-a-command-with-no-force).
    pub(crate) fn end_late_run(&self, id: &PlaceId, start: &StartHeld) -> bool {
        if !matches!(
            self.observe(id, start, crate::Look::Life),
            Observation::Lives { .. }
        ) {
            return false;
        }
        if let Closed::Refused { reason } = self.agent_on(start).close() {
            self.failed_end(id, &start.identity, &reason);
            return false;
        }
        self.record_of(id, Some(&start.identity));
        self.observe(id, start, crate::Look::Life).exited()
    }

    /// Before the session at `index` starts, ends the live agent of each
    /// other session of the place whose stage no longer works, as a stop
    /// with no force would: once quiet or stopped. An agent that works on
    /// is left, and the start waits for its end, so no agent of an entry
    /// that is over works on once a later one starts
    /// (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one,
    /// flume-never-ends-an-agent-that-is-not-quiet-unless-forced). Each
    /// such session not started, one that waits for room among them, reads
    /// stopped, so its wait ends before the later session starts or waits
    /// (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
    pub(crate) fn end_over_agents(&self, id: &PlaceId, held: &HeldState, index: usize) {
        let over: Vec<usize> = (0..held.stages.len())
            .filter(|&at| at != index && !works(held, at))
            .collect();
        for at in over {
            self.end_left(id, held, at);
        }
    }

    /// The statechart's one tick: its held text and the stage template's
    /// read back through the kinds seam, the head read once, the evidence
    /// served at it, the engine's tick run over the held state, and, where
    /// anything fired, the next state written by compare-and-set with
    /// `start_sessions` performed for each stage it was planned at, then
    /// each session it recorded started; whether the run is over held, a
    /// run turned over submitted or ended, a run over taken back into a
    /// stage on its submission's failure counted one going-back of the
    /// submission, and a failure no transition takes left waiting on the
    /// caller. A command stage's failure is taken where the tick ends its
    /// template's region `failed`, or leaves the stage while that region
    /// still works, as a transition on the run's exit does. Either counts
    /// one failure taken and keeps the failure's words, once where one
    /// tick does both
    /// (a-command-stages-failure-goes-on-only-where-its-kind-reads-it).
    /// While the place's newest submission stands in conflict and no
    /// agent was given the merge queue's words of it, a command stage's
    /// failure is kept after those words, for the agent that takes over,
    /// and a command stage's pass clears them, since its command took the
    /// conflict in; both before a stage that the tick enters takes words
    /// (a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound).
    /// It gives what it did.
    fn tick_chart(&self, id: &PlaceId) -> Ticked {
        let Some(read) = self.store.read(id) else {
            return Ticked::Nothing;
        };
        let held = read.state;
        if held.phase != Phase::Live {
            return Ticked::Nothing;
        }
        let (Some(chart), Some(statechart)) = (&held.chart, &held.place.kind.statechart) else {
            return Ticked::Nothing;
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
                return Ticked::Nothing;
            }
        };
        let place = &held.place;
        let head = self
            .history
            .head(&place.repository, &place.branch)
            .unwrap_or_else(|| place.base_revision.clone());
        let state = chart.state.state();
        let now = self.host.now();
        let ends = stage_ends(
            &held,
            statechart,
            chart,
            &state,
            self.defaults.send_backs,
            &charts.chart,
        );
        let commands = crate::launch::command_paths(&charts.chart);
        let mut runs = self.runs_ended(id, &held, statechart, chart, &state, &commands);
        let proofs = BTreeMap::from([(
            atoms::START_SESSIONS.to_string(),
            atoms::STAGE_STARTED.to_string(),
        )]);
        let tick_over = |runs: &BTreeMap<String, RunEnded>| {
            let snapshot = snapshot_of(&held, chart, &state, &ends, runs, now);
            weir_engine::tick(&charts.chart, &charts.templates, &proofs, &state, &snapshot)
        };
        serve_last_exits(&mut runs, |path, runs| {
            tick_over(runs).is_ok_and(|tick| goes_to_an_end(&charts.chart, &tick, path))
        });
        let tick = match tick_over(&runs) {
            Ok(tick) => tick,
            Err(refusal) => {
                self.chart_failed(
                    id,
                    format!(
                        "the statechart of {} did not tick at {}: {} (176)",
                        place.id, refusal.path, refusal.reason
                    ),
                );
                return Ticked::Nothing;
            }
        };
        // The run is over once every top region holds a final state, as the
        // tick leaves it.
        let over = charts.chart.regions.iter().all(|(name, region)| {
            tick.next
                .regions
                .get(name)
                .and_then(|held| region.states.get(held))
                .is_some_and(|state| state.is_final)
        });
        // A submission failed or conflicting that the tick takes nowhere
        // leaves the run over and the place waiting on its caller with the
        // merge queue's words. The tick that turns the run over holds the
        // outcome of the submission before it went back, which no
        // transition could take: that run is submitted again.
        let untaken =
            (over && chart.over && held.submission.waiting.is_none() && !held.submission.due)
                .then(|| failure_words(&held.submission))
                .flatten();
        // A run over that the tick takes back into a stage, on its
        // submission's failure or conflict, is one going-back of the
        // submission, as the engine decided it
        // (a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound).
        let sent_back_by_submission = chart.over
            && failure_words(&held.submission).is_some()
            && tick.fired.iter().any(|fired| {
                !fired.region.contains('.')
                    && statechart
                        .stages
                        .contains_key(&format!("{}.{}", fired.region, fired.to))
            });
        if tick.fired.is_empty() && over == chart.over && untaken.is_none() {
            return Ticked::Nothing;
        }
        // Each stage `start_sessions` was planned at, by its path, with the
        // entry it records and the sessions of that entry: a command stage's
        // one, its command's run.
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
                let sessions = if commands.contains(&path) {
                    vec![command_session(&path, entry, stage, &held.place)]
                } else {
                    self.sessions_of(&held, &path, entry, stage, &head)
                };
                Some((path, entry, sessions))
            })
            .collect();
        // Each stage the tick sent back, by its path, with the words of the
        // session that found work, and each command stage whose failure the
        // tick took, with the failure's words.
        let mut sent_back: Vec<(String, Option<String>)> = tick
            .fired
            .iter()
            .filter(|fired| {
                (fired.to == atoms::SENT_BACK || fired.to == atoms::FAILED)
                    && fired.from != fired.to
            })
            .filter_map(|fired| stage_of(&fired.region))
            .map(|path| {
                let words = ends.get(&path).and_then(|end| end.words.clone());
                (path, words)
            })
            .collect();
        // A failure taken by the run's exit, or by any other transition out
        // of its stage while the template's region still works.
        for fired in tick.fired.iter().filter(|fired| fired.from != fired.to) {
            let path = format!("{}.{}", fired.region, fired.from);
            if let Some(run) = runs.get(&path).filter(|run| run.untaken) {
                if !sent_back.iter().any(|(taken, _)| *taken == path) {
                    sent_back.push((path, run.words.clone()));
                }
            }
        }
        // Whether the tick passed a command stage.
        let command_passed = tick
            .fired
            .iter()
            .filter(|fired| fired.to == atoms::PASSED && fired.from != fired.to)
            .filter_map(|fired| stage_of(&fired.region))
            .any(|path| commands.contains(&path));
        let decisions = weir_engine::decisions(&charts.chart, &charts.templates, &tick.next)
            .map(|standing| DecisionHeld::of(&standing))
            .unwrap_or_default();
        let from = chart.state.clone();
        let next = ObjectHeld::of(&tick.next);
        let started = self.update(id, |held| {
            if held.phase != Phase::Live {
                return Step::Keep(None);
            }
            // A settle beside this one ticked first: its tick stands, and
            // this one's is not taken.
            if held.chart.as_ref().is_none_or(|chart| chart.state != from) {
                return Step::Keep(None);
            }
            // A role's run is done at its run's end, with no caller's word,
            // its end committed before the write; where the store refuses
            // it, nothing of the tick is written, and the next settle ticks
            // again.
            let done = over
                && held.chart.as_ref().is_some_and(|chart| !chart.over)
                && !held.place.kind.lands
                && held.role.is_some();
            if done && self.commit_end(held, "done", None).is_err() {
                return Step::Keep(None);
            }
            // The merge queue's words of the conflict the newest submission
            // stands in, read before this tick makes another due.
            let conflict = held
                .submission
                .conflict_revision()
                .and_then(|_| failure_words(&held.submission));
            let Some(chart) = held.chart.as_mut() else {
                return Step::Keep(None);
            };
            // They are held only until an agent is given them.
            let untold = conflict.filter(|conflict| {
                chart
                    .words
                    .as_ref()
                    .is_some_and(|words| words.starts_with(conflict.as_str()))
            });
            // A command that passed took the conflict in: a failure this
            // tick takes beside it stands alone.
            let untold = if command_passed && untold.is_some() {
                chart.words = None;
                None
            } else {
                untold
            };
            chart.state = next.clone();
            chart.decisions = decisions.clone();
            let turned = over && !chart.over;
            chart.over = over;
            if turned && held.place.kind.lands {
                // Submitted once no session of it is live.
                held.submission.due = true;
                held.submission.cut_off = false;
                held.submission.waiting = None;
            } else if turned && held.role.is_some() {
                held.phase = Phase::Over {
                    over: Over::Done,
                    kept: None,
                };
            }
            if let Some(words) = &untaken {
                held.submission.waiting = Some(words.clone());
                held.submission.waiting_since = Some(now);
            }
            if sent_back_by_submission {
                held.submission.send_backs += 1;
            }
            for (path, words) in &sent_back {
                chart.stages.entry(path.clone()).or_default().send_backs += 1;
                if let Some(words) = words {
                    chart.words = Some(match &untold {
                        Some(conflict) if commands.contains(path) => {
                            format!("{conflict}\n\n{words}")
                        }
                        _ => words.clone(),
                    });
                }
            }
            let mut started = vec![];
            for (path, entry, sessions) in &planned {
                let recorded = chart.stages.entry(path.clone()).or_default();
                if recorded.entry == *entry {
                    continue;
                }
                let last = std::mem::replace(&mut recorded.entry, *entry);
                if sessions.is_empty() {
                    // A rule that matched no file ends its stage stopped at
                    // the next tick, and status says so.
                    if let Some(ChartAgents::Rule { rule, pattern }) = held
                        .place
                        .kind
                        .statechart
                        .as_ref()
                        .and_then(|statechart| statechart.stages.get(path))
                        .map(|stage| &stage.agents)
                    {
                        held.failures.push(format!(
                            "the stage {path}'s rule {rule} matched no file of {} at {head}, so it gave no session (175)",
                            pattern.as_deref().unwrap_or_default()
                        ));
                    }
                }
                // The words go to the first entry whose sessions run agents,
                // never to a command's run, which takes no prompt. A stage
                // entered again with no newer words, its last entry not
                // passed, keeps that entry's: the work it was sent back for
                // is not done. Each session holds them, one on hold or
                // unready too, and each fresh agent of it gets them
                // (a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound).
                let agents = sessions.iter().any(|session| session.command.is_empty());
                let passed = next
                    .set_aside
                    .get(&format!("{path}#{last}"))
                    .and_then(|regions| regions.get(atoms::TEMPLATE_REGION))
                    .is_some_and(|state| state == atoms::PASSED);
                let sent_back = agents
                    .then(|| {
                        chart.words.take().or_else(|| {
                            held.stages
                                .iter()
                                .filter(|_| !passed)
                                .find(|stage| {
                                    stage.session.as_ref().is_some_and(|session| {
                                        session.stage == *path && session.entry == last
                                    })
                                })?
                                .sent_back
                                .clone()
                        })
                    })
                    .flatten();
                for session in sessions {
                    // A hold naming the stage's path, or the session, holds
                    // it until a retry names either.
                    let name = session.name();
                    let on_hold = held.holds.iter().any(|hold| {
                        matches!(&hold.on, HoldOn::Stage { stage } if *stage == *path || *stage == name)
                    });
                    // A place whose readiness failed starts no session, as a
                    // simple kind's first stage waits on it.
                    let unready =
                        held.readiness.failed().is_some() && !held.place.kind.starts_unready;
                    if !on_hold && !unready {
                        started.push(held.stages.len());
                    }
                    held.stages.push(StageHeld {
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
                        wait_recorded: None,
                        made_from: None,
                        counts: None,
                        session: Some(session.clone()),
                        round: None,
                        sent_back: sent_back.clone(),
                        untaken: None,
                    });
                }
            }
            Step::Write(Some(started))
        });
        // Nothing of this tick was written where another settle's tick
        // stands, or the store refused its write: the next settle ticks
        // again.
        let Some(started) = started.flatten() else {
            return Ticked::Changed;
        };
        for index in started {
            self.start_stage(id, index, None);
        }
        if tick.fired.is_empty() {
            Ticked::Changed
        } else {
            Ticked::Fired
        }
    }

    /// The run of each of the `commands` stages that is live, at the entry
    /// it is recorded for, once that run delivered or failed. Its exit is
    /// given where the run recorded one and its launcher does not say that
    /// it began otherwise than recorded, since that exit is the launcher's.
    /// A failed run's is given only while its stage's failures taken are
    /// fewer than its bound, or once its failure was taken and the
    /// template's region reads `failed`; past the bound it is withheld,
    /// for [`serve_last_exits`] to give where it ends the work
    /// (a-command-stages-failure-goes-on-only-where-its-kind-reads-it).
    fn runs_ended(
        &self,
        id: &PlaceId,
        held: &HeldState,
        statechart: &KindStatechart,
        chart: &ChartHeld,
        state: &weir_engine::ObjectState,
        commands: &[String],
    ) -> BTreeMap<String, RunEnded> {
        let mut runs = BTreeMap::new();
        for path in commands {
            let region = template_region(path);
            let Some(recorded) = chart
                .stages
                .get(path)
                .filter(|recorded| recorded.entry == entry_of(state, path))
                .filter(|_| state.is_live(&region))
            else {
                continue;
            };
            let Some(run) = held.stages.iter().find(|stage| {
                stage.session.as_ref().is_some_and(|session| {
                    session.stage == *path && session.entry == recorded.entry
                })
            }) else {
                continue;
            };
            let failed = match run.state {
                StageState::Delivered => false,
                StageState::Failed => true,
                _ => continue,
            };
            let limit = statechart
                .stages
                .get(path)
                .and_then(|stage| stage.send_back_limit)
                .unwrap_or(self.defaults.send_backs);
            let at = state.regions.get(&region).map(String::as_str);
            let served = !failed || recorded.send_backs < limit || at == Some(atoms::FAILED);
            let exit = run
                .end
                .as_ref()
                .and_then(|end| end.ran.as_ref())
                .and_then(|ran| ran.exit)
                .filter(|_| {
                    run.start
                        .as_ref()
                        .and_then(|start| self.launched_word(id, &start.identity))
                        .is_none_or(|word| word.matched)
                });
            runs.insert(
                path.clone(),
                RunEnded {
                    exit: exit.filter(|_| served),
                    withheld: exit.filter(|_| !served),
                    untaken: failed && at == Some(atoms::WORKING),
                    words: run.end.as_ref().and_then(|end| end.words.clone()),
                },
            );
        }
        runs
    }

    /// The sessions of the stage at `path` for its entry `entry`: one for
    /// each agent it lists, with that agent's settings as its own, or, for
    /// `every-file`, one for each file of the place's branch at `head` its
    /// pattern matches, in path order, with the file held and no settings
    /// of its own; each numbered from 1 in that order.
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
                    .files(&held.place.repository, head)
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

    /// A retry naming a statechart place's stage by its path: each agent
    /// that runs in the place but the sessions of the stage's entry ended
    /// first, as a stop ends one, one not quiet only when `force`d, so the
    /// place runs the agents of one stage entry at a time
    /// (a-retry-runs-the-stage-it-names-afresh-with-its-words); then the
    /// hold on it ended, and each of its sessions it held, but those held
    /// by their own names, started; refused, naming its sessions, where no
    /// hold names it
    /// (a-stage-or-submission-on-hold-runs-only-on-a-retry-that-names-it).
    /// The retry's `words` go to each session it starts, after that
    /// session's own question; words are refused, the hold standing, where
    /// the hold alone keeps no session to read them. Where a start is
    /// refused, the answer names its session and why, and the others run.
    /// The member's move `made` the retry runs, claimed before, is taken in
    /// the write that ends the hold.
    pub(crate) fn retry_chart_stage(
        &self,
        place: &PlaceId,
        path: &str,
        words: Option<String>,
        force: bool,
        made: Option<&crate::MemberMove>,
    ) -> Answer {
        let on = HoldOn::Stage {
            stage: path.to_string(),
        };
        let read = self.store.read(place).map(|read| read.state);
        if let Some(held) = read
            .as_ref()
            .filter(|held| words.is_some() && held.holds.iter().any(|hold| hold.on == on))
        {
            let kept = kept_by(held, path);
            let why = if kept.is_empty() {
                Some(format!(
                    "no run of the stage {path} of the place {place} is there to read the words: retry it with none, or name the run"
                ))
            } else {
                kept.into_iter()
                    .find_map(|index| crate::acts::takes_no_words(held, index))
            };
            if let Some(why) = why {
                return Answer::refused(why);
            }
        }
        let entry = read.and_then(|held| {
            held.holds
                .iter()
                .any(|hold| hold.on == on)
                .then(|| {
                    held.chart
                        .as_ref()?
                        .stages
                        .get(path)
                        .map(|stage| stage.entry)
                })
                .flatten()
        });
        if entry.is_some() {
            let keeps = |held: &HeldState, at: usize| {
                crate::acts::entry_at(held, at)
                    .is_some_and(|(stage, at_entry)| stage == path && Some(at_entry) == entry)
            };
            if let Err(reason) = self.end_each_agent(
                place,
                keeps,
                force,
                "a retry ends each agent of the place before it runs its stage, as a stop does: ask again forced to end it",
            ) {
                return Answer::refused(reason);
            }
        }
        let held_sessions = self.update(place, |held| {
            if !held.holds.iter().any(|hold| hold.on == on) {
                return Step::Keep(None);
            }
            crate::question_moves::take_move(held, made);
            held.holds.retain(|hold| hold.on != on);
            let sessions: Vec<(usize, String, Option<String>)> = kept_by(held, path)
                .into_iter()
                .map(|index| {
                    let stage = &mut held.stages[index];
                    stage.untaken = crate::acts::untaken_after(stage, words.clone());
                    (index, stage.name.clone(), crate::acts::untaken_words(stage))
                })
                .collect();
            Step::Write(Some(sessions))
        });
        let Some(Some(sessions)) = held_sessions else {
            let names = self
                .store
                .read(place)
                .map(|read| {
                    read.state
                        .stages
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
        let mut refused = vec![];
        for (index, name, words) in sessions {
            let start = self.start_stage(place, index, words);
            if let Err(why) = crate::acts::came_to(start, place, &name) {
                refused.push(format!("{name} did not start: {why}"));
            }
        }
        self.settle_place(place);
        if refused.is_empty() {
            self.acted(Act::Retry, place)
        } else {
            Answer::refused(refused.join("; "))
        }
    }

    /// A tick that could not be made, recorded once among the place's
    /// failures.
    fn chart_failed(&self, id: &PlaceId, failure: String) {
        self.log(&failure);
        self.update(id, |held| {
            if held.failures.last() != Some(&failure) {
                held.failures.push(failure.clone());
            }
            Step::Write(())
        });
    }
}

/// The sessions on hold of the stage at `path` that no hold of their own
/// name keeps, by their index: those a hold on the path alone keeps.
fn kept_by(held: &HeldState, path: &str) -> Vec<usize> {
    (0..held.stages.len())
        .filter(|&index| {
            let stage = &held.stages[index];
            stage.state == StageState::OnHold
                && held.hold_on(&stage.name).is_none()
                && stage
                    .session
                    .as_ref()
                    .is_some_and(|session| session.stage == path)
        })
        .collect()
}

/// The session `n` of the stage at `path` for its entry `entry`: its
/// declaration the stage's prompt, its deliverables with `{{session}}` and
/// `{{file}}` filled, and `settings` as its one agent.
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
        file,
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
            proposes: vec![],
        },
        command: vec![],
    };
    session.declared.name = session.name();
    session
}

/// The one session of the command stage at `path` for its entry `entry`,
/// its command's run: its declaration a stage delivering commits with no
/// prompt and no agent, and its words the command's, its program made
/// absolute, a repository's joined to the place's location, and each
/// `{{params}}` filled with the path of the place's own `params`, nothing
/// else filled (a-launch-carries-parameters-that-flume-never-reads).
fn command_session(
    path: &str,
    entry: u32,
    stage: &ChartStage,
    place: &PlaceRecord,
) -> ChartSession {
    let fill = |word: &str| match &place.params {
        Some(params) => word.replace(crate::launch::PARAMS_PART, params),
        None => word.to_string(),
    };
    let command = stage
        .command
        .as_ref()
        .map(|command| {
            let program = match &command.program {
                CommandProgram::Repository(path) => format!(
                    "{}/{}",
                    place.location.trim_end_matches('/'),
                    path.trim_start_matches("./")
                ),
                CommandProgram::Host(path) | CommandProgram::Named(path) => path.clone(),
            };
            std::iter::once(fill(&program))
                .chain(command.arguments.iter().map(|word| fill(word)))
                .collect()
        })
        .unwrap_or_default();
    let mut session = ChartSession {
        stage: path.to_string(),
        entry,
        n: 1,
        file: None,
        declared: Stage {
            name: String::new(),
            prompt: String::new(),
            conversation: false,
            deliverables: vec![Deliverable::Commits],
            agents: vec![],
            waits: false,
            quiet_limit: None,
            send_back_to: None,
            send_back_limit: None,
            makes: vec![],
            repeats: false,
            hibernates: false,
            proposes: vec![],
        },
        command,
    };
    session.declared.name = session.name();
    session
}

/// Whether `name` is a stage of `held`'s statechart kind, by its path.
pub(crate) fn is_chart_stage(held: &HeldState, name: &str) -> bool {
    held.place
        .kind
        .statechart
        .as_ref()
        .is_some_and(|statechart| statechart.stages.contains_key(name))
}

/// The stage template's region under the stage at `path`.
pub(crate) fn template_region(path: &str) -> String {
    format!("{path}.{}", atoms::TEMPLATE_REGION)
}

/// The stage whose template region is `region`, by its path; none for any
/// other region.
pub(crate) fn stage_of(region: &str) -> Option<String> {
    region
        .strip_suffix(&format!(".{}", atoms::TEMPLATE_REGION))
        .map(str::to_string)
}

/// The entry of the stage at `path` its template's region now runs: one
/// more than the instances the engine set aside under `<path>#`, so a
/// settle repeated reads the same entry.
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
/// recorded for. A simple kind's stage always works.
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

/// Why the session at `index` starts no agent: its stage no longer works
/// at the entry it was recorded for, so an agent of it would work beside
/// the stage's later entry or the stages after it. The words name the
/// sessions of the stage's entry that works, if one does, and the retry
/// that runs each; else each decision standing, whose answer is the retry
/// of the entry it offers. None for a session whose stage works, and for
/// a simple kind's stage
/// (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one,
/// a-retry-runs-the-stage-it-names-afresh-with-its-words).
pub(crate) fn over(held: &HeldState, index: usize) -> Option<String> {
    let session = held.stages[index].session.as_ref()?;
    if works(held, index) {
        return None;
    }
    let working: Vec<&str> = held
        .stages
        .iter()
        .enumerate()
        .filter(|(at, stage)| {
            stage
                .session
                .as_ref()
                .is_some_and(|other| other.stage == session.stage)
                && works(held, *at)
        })
        .map(|(_, stage)| stage.name.as_str())
        .collect();
    let place = &held.place.id;
    let decisions: Vec<String> = held
        .chart
        .iter()
        .flat_map(|chart| &chart.decisions)
        .map(|decision| {
            let answers = if decision.answers.is_empty() {
                "answer".to_string()
            } else {
                decision.answers.join("|")
            };
            format!("flume answer {place} {} <{answers}>", decision.region)
        })
        .collect();
    let then = if !working.is_empty() {
        let retries: Vec<String> = working
            .iter()
            .map(|name| format!("flume retry {place} --stage {name}"))
            .collect();
        format!("; a retry runs that entry, as {}", retries.join(" or "))
    } else if !decisions.is_empty() {
        format!(
            "; the answer to the decision standing runs the entry it offers, as {}",
            decisions.join(" or ")
        )
    } else {
        String::new()
    };
    let now = if working.is_empty() {
        format!("the stage {} does not work now", session.stage)
    } else {
        format!("its entry that works runs {}", working.join(", "))
    };
    Some(format!(
        "the session {} is of the stage {}'s entry {}, which is over, and {now}: no agent of it starts{then}",
        held.stages[index].name, session.stage, session.entry
    ))
}

/// A stage's end as `stage.end` reads it, with the words of the session
/// that found work where one did.
pub(crate) struct StageEnded {
    pub end: &'static str,
    pub words: Option<String>,
}

/// A command stage's run that ended, as a tick reads it.
struct RunEnded {
    /// The exit that `stage.exit` reads, none where it reads nothing.
    exit: Option<i32>,
    /// The exit of a run that failed past its stage's bound, which
    /// `stage.exit` reads only where it ends the work.
    withheld: Option<i32>,
    /// Whether it failed and its kind took the failure on by nothing yet.
    untaken: bool,
    /// The failure's words.
    words: Option<String>,
}

/// Gives `stage.exit` each exit of `runs` withheld past its stage's bound
/// where `ends`, asked of the run's path with that exit given, says that
/// the kind then takes its stage to a final state: such an exit asks for
/// no other try, which is what the bound counts. Any other stays withheld
/// (a-command-stages-failure-goes-on-only-where-its-kind-reads-it).
fn serve_last_exits(
    runs: &mut BTreeMap<String, RunEnded>,
    ends: impl Fn(&str, &BTreeMap<String, RunEnded>) -> bool,
) {
    let withheld: Vec<(String, i32)> = runs
        .iter()
        .filter_map(|(path, run)| Some((path.clone(), run.withheld?)))
        .collect();
    for (path, exit) in withheld {
        let give = |runs: &mut BTreeMap<String, RunEnded>, exit| {
            if let Some(run) = runs.get_mut(&path) {
                run.exit = exit;
            }
        };
        give(runs, Some(exit));
        if !ends(&path, runs) {
            give(runs, None);
        }
    }
}

/// Whether `tick` took the stage at `path` to a final state of `chart`'s
/// own: out of its state and into a final one of a top region. A final
/// state of a region nested in a state ends that state's work alone.
fn goes_to_an_end(chart: &weir_engine::Statechart, tick: &weir_engine::Tick, path: &str) -> bool {
    let Some((name, stage)) = path.rsplit_once('.') else {
        return false;
    };
    let Some(region) = chart.regions.get(name) else {
        return false;
    };
    tick.fired
        .iter()
        .any(|fired| fired.region == name && fired.from == stage && fired.to != stage)
        && tick
            .next
            .regions
            .get(name)
            .and_then(|held| region.states.get(held))
            .is_some_and(|state| state.is_final)
}

/// `stage.end` of each stage whose template region is live and working at
/// the entry its sessions were recorded for, from those sessions' held
/// states: sent back where one ended short having found work and the
/// stage was sent back fewer times than its bound, `send_backs` flume's
/// own where it names none; else stopped where one found work, where its
/// rule gave no session, or where too few of its sessions are left that
/// were not stopped for its join; else passed where its join is met by
/// sessions delivered; else none. A session that asks, is lost, stuck or
/// never begun keeps its stage working. A command stage of `read`, the
/// statechart as read back at the tick, reads from its one session:
/// passed where it delivered, and failed where it failed, its state has a
/// transition reading `{ final = "failed" }` and its failures taken are
/// fewer than its bound; else none, so a failure no stage takes, and a
/// stopped run, keep it working
/// (a-command-stages-failure-goes-on-only-where-its-kind-reads-it).
pub(crate) fn stage_ends(
    held: &HeldState,
    statechart: &KindStatechart,
    chart: &ChartHeld,
    state: &weir_engine::ObjectState,
    send_backs: u32,
    read: &weir_engine::Statechart,
) -> BTreeMap<String, StageEnded> {
    let commands = crate::launch::command_paths(read);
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
        if commands.contains(path) {
            let end = sessions.first().and_then(|run| match run.state {
                StageState::Delivered => Some(ended(atoms::PASSED, None)),
                StageState::Failed if takes_failure(read, path) && recorded.send_backs < limit => {
                    Some(ended(
                        atoms::FAILED,
                        run.end.as_ref().and_then(|end| end.words.clone()),
                    ))
                }
                _ => None,
            });
            if let Some(end) = end {
                ends.insert(path.clone(), end);
            }
            continue;
        }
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

/// The state at `path` of `chart`, `<region>.<state>` and so on down
/// through its states' own regions.
pub(crate) fn state_at<'a>(
    chart: &'a weir_engine::Statechart,
    path: &str,
) -> Option<&'a weir_engine::State> {
    let parts: Vec<&str> = path.split('.').collect();
    let mut regions = &chart.regions;
    let mut found = None;
    for pair in parts.chunks(2) {
        let [region, state] = pair else {
            return None;
        };
        let held = regions.get(*region)?.states.get(*state)?;
        regions = &held.regions;
        found = Some(held);
    }
    found
}

/// Whether the state at `path` of `chart` has a transition whose guard
/// reads its command's failure, `{ final = "failed" }` or its region's
/// `{ final = "run.failed" }`, as the kind takes a failure on whatever its
/// exit. A transition that reads the run's exit alone is not one: it takes
/// the failure by leaving the stage, while the template's region works.
pub(crate) fn takes_failure(chart: &weir_engine::Statechart, path: &str) -> bool {
    fn reads(guard: &weir_engine::Guard) -> bool {
        match guard {
            weir_engine::Guard::Final(name) => {
                name == atoms::FAILED
                    || name == &format!("{}.{}", atoms::TEMPLATE_REGION, atoms::FAILED)
            }
            weir_engine::Guard::All(guards) | weir_engine::Guard::Any(guards) => {
                guards.iter().any(reads)
            }
            _ => false,
        }
    }
    state_at(chart, path).is_some_and(|state| {
        state
            .transitions
            .iter()
            .any(|transition| reads(&transition.when))
    })
}

/// The tick's one snapshot of the place at `now`: at each live
/// region, `region.entered`, when it entered the state it holds; at each
/// stage template's region, `stage.started`, whether the entry it runs is
/// recorded, read true where the region is not live, so nothing is
/// started for a stage its region has left, and `stage.end` as
/// [`stage_ends`] reads it; at each region whose state runs a command
/// stage, `stage.exit`, the exit of its run in `runs`, so the transitions
/// of that state alone read it; and for the object,
/// `place.submission`, its newest submission's outcome as flume confirmed
/// it, `open` while one is in flight and none before the first, and
/// `place.submissions`, how many times flume submitted it.
fn snapshot_of(
    held: &HeldState,
    chart: &ChartHeld,
    state: &weir_engine::ObjectState,
    ends: &BTreeMap<String, StageEnded>,
    runs: &BTreeMap<String, RunEnded>,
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
    for (path, run) in runs {
        if let (Some((region, _)), Some(exit)) = (path.rsplit_once('.'), run.exit) {
            regions
                .entry(region.to_string())
                .or_default()
                .insert(atoms::STAGE_EXIT.into(), Value::Integer(i64::from(exit)));
        }
    }
    let submission = &held.submission;
    let mut evidence = BTreeMap::from([(
        atoms::PLACE_SUBMISSIONS.to_string(),
        Value::Integer(i64::from(submission.submits)),
    )]);
    let outcome = match &submission.verdict {
        // A submission due is one in flight: the outcome of the one before
        // it is no longer the newest.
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
    // One answer a tick, the oldest the engine has not applied.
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
/// statechart place's held state words them; none for any other outcome.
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
/// does.
pub(crate) fn decision_at<'a>(held: &'a HeldState, region: &str) -> Option<&'a DecisionHeld> {
    held.chart
        .as_ref()?
        .decisions
        .iter()
        .find(|decision| decision.region == region)
}

/// The answer given the decision at `region` that the engine has not yet
/// applied, where one was.
pub(crate) fn unapplied<'a>(chart: &'a ChartHeld, region: &str) -> Option<&'a AnswerGiven> {
    chart
        .answers
        .iter()
        .find(|answer| answer.region == region && !chart.state.applied.contains(&answer.id))
}

/// A verdict's word, as `place.submission` reads it.
pub(crate) fn verdict_word(verdict: &Verdict) -> &'static str {
    match verdict {
        Verdict::Landed { .. } => "landed",
        Verdict::Failed { .. } => "failed",
        Verdict::Conflict { .. } => "conflict",
        Verdict::Withdrawn => "withdrawn",
        Verdict::Refused { .. } => "refused",
    }
}
