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

use crate::hibernate::hibernation_claimed;
use crate::machine::asks::charts::{ChartFailed, ChartTicked};
use crate::machine::asks::runs::{
    goes_by_word_of, holds_for_word, owed_before_submission, waits_at_the_end, word_of, StartEnds,
    WordPassed,
};
use crate::{atoms, Engine};
use flume_seams::limits::Name;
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
        // An agent that its caller's finish left alive holds the statechart:
        // its stage goes on, and the run is over, once the agent ended
        // (a-conversation-ends-only-on-its-callers-finish).
        let left = |index| crate::settle::left_by_finish(held, index).is_some();
        if *ticked || (0..held.stages.len()).any(left) {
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
    /// that no longer works ended once quiet instead. A session, an agent's
    /// or a command's, whose start flume's store refused with nothing
    /// written of it starts again, and so does
    /// a session waiting on readiness a retry has since passed. The person's
    /// round is read for one that waits on it or stands still. True when it
    /// changed something.
    fn step_session(&self, id: &PlaceId, held: &HeldState, index: usize) -> bool {
        let stage = &held.stages[index];
        let goes_on = stage.session.is_none() || works(held, index);
        let command = stage
            .session
            .as_ref()
            .is_some_and(|session| !session.command.is_empty());
        let starts = match (stage.state, command) {
            (StageState::NotReached, _) => stage.start.as_ref().is_none_or(StartHeld::exited),
            (StageState::WaitingOnReadiness, false) => held.readiness.failed().is_none(),
            _ => false,
        };
        if goes_on && starts {
            return self.start_due(id, index, crate::acts::untaken_words(stage));
        }
        if goes_on
            && !command
            && stage.state == StageState::EndedShort
            && self.found_work(id, Some(index))
        {
            return true;
        }
        // A session that proposes waits on the person's round as a simple
        // kind's stage does, by the same functions
        // (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
        if hibernation_claimed(held, index) {
            return self.carry_hibernation_on(id, index);
        }
        if goes_on && stage.state == StageState::Hibernating {
            return self.read_round(id, index);
        }
        self.close_step(id, held, index) || self.round_of_a_still_stage(id, held, index)
    }

    /// Ends the session at `index`, whose stage no longer works: its live
    /// agent once quiet or stopped, and a start not yet made never made,
    /// so nothing of it starts after its stage ended; its state reads
    /// stopped where it had not ended, and stays as it ended otherwise.
    /// True when it changed something.
    pub(crate) fn end_left(&self, id: &PlaceId, held: &HeldState, index: usize) -> bool {
        let stage = &held.stages[index];
        let Some(start) = stage.start.clone().filter(|start| !start.exited()) else {
            // One that never started was stopped by the tick that ended its
            // stage.
            return false;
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
            if self.close_agent(id, &start).is_err() {
                return false;
            }
            self.end_start(id, &start.identity, StartEnds::Stopped, None);
            return true;
        }
        let reading = self.read_agent(id, &start);
        if reading.state != AgentState::Stopped {
            if !self.quiet_or_bare(&start, &reading) {
                return stage.state == StageState::NeverBegun
                    && start.ended_quiet_at.is_none()
                    && self.outlives(id, &start);
            }
            if self.close_agent(id, &start).is_err() {
                return false;
            }
        }
        self.end_start(id, &start.identity, StartEnds::Stopped, None);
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
        if self.close_agent(id, start).is_err() {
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
        // A commit that came after the word of a stage, and before the run went
        // on from it, asks for the word again.
        let stands = self.history.head(&place.repository, &place.branch);
        let head = stands
            .clone()
            .unwrap_or_else(|| place.base_revision.clone());
        let passed = stands.filter(|_| !chart.over).and_then(|head| {
            let passed = |index: &usize| {
                goes_by_word_of(&held, *index)
                    && word_of(&held, *index).is_some_and(|given| *given != head)
            };
            let index = (0..held.stages.len()).find(passed)?;
            Some(WordPassed { index, head })
        });
        if let Some(passed) = passed {
            self.ask(id, passed);
            return Ticked::Nothing;
        }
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
        let over = is_over(&charts.chart, &tick.next);
        // A submission failed or conflicting that the tick takes nowhere
        // leaves the run over and the place waiting on its caller with the
        // merge queue's words. The tick that turns the run over holds the
        // outcome of the submission before it went back, which no
        // transition could take: that run is submitted again.
        // So does the run over again whose manual last stage waits for its
        // caller's finish.
        let submits = held.submission.due || owed_before_submission(&held).is_some();
        let untaken = (over && chart.over && held.submission.waiting.is_none() && !submits)
            .then(|| failure_words(&held.submission))
            .flatten();
        // A run over that the tick takes back into a stage, on its
        // submission's failure or conflict, is one going-back of the
        // submission, as the engine decided it
        // (a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound).
        let entered = |fired: &weir_engine::Fired| {
            let path = format!("{}.{}", fired.region, fired.to);
            statechart.stages.contains_key(&path).then_some(path)
        };
        let mut top = tick.fired.iter().filter(|of| !of.region.contains('.'));
        let taken_by = (chart.over && failure_words(&held.submission).is_some())
            .then(|| top.find_map(entered))
            .flatten();
        let sent_back_by_submission = taken_by.is_some();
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
        // The stage that works on what each found: the one that the stage's
        // own region goes to, in this tick or in those after it.
        let after = |state: &weir_engine::ObjectState| {
            let bound = self.defaults.send_backs;
            let ends = stage_ends(&held, statechart, chart, state, bound, &charts.chart);
            let snapshot = snapshot_of(&held, chart, state, &ends, &runs, now);
            weir_engine::tick(&charts.chart, &charts.templates, &proofs, state, &snapshot).ok()
        };
        let mut next_of = BTreeMap::new();
        for (path, _) in &sent_back {
            let mut ticked = Some(tick.clone());
            for _ in 0..TICKS_TO_A_STAGE {
                let Some(tick) = ticked.take().filter(|tick| !tick.fired.is_empty()) else {
                    break;
                };
                let of_path = |fired: &&weir_engine::Fired| {
                    fired.from != fired.to && path.starts_with(&format!("{}.", fired.region))
                };
                if let Some(to) = tick.fired.iter().filter(of_path).find_map(entered) {
                    next_of.insert(path.clone(), to);
                    break;
                }
                ticked = after(&tick.next);
            }
        }
        let decisions = weir_engine::decisions(&charts.chart, &charts.templates, &tick.next)
            .map(|standing| DecisionHeld::of(&standing))
            .unwrap_or_default();
        let ends_run = over && !held.place.kind.lands;
        let kept = ends_run.then(|| self.kept_head(&held.place)).flatten();
        let started = self.ask(
            id,
            ChartTicked {
                from: chart.state.clone(),
                next: ObjectHeld::of(&tick.next),
                over,
                decisions,
                last: last_at_work(statechart, &charts, &tick.next),
                untaken,
                sent_back_by_submission,
                sent_back,
                taken_by,
                next_of,
                commands,
                planned,
                head,
                kept,
                ending: crate::lock(&self.ending).contains(id),
            },
        );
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

    /// The state that the kind takes the exit of the command's run at
    /// `index` to, the run just read ended as `end` and its exit not 0 or
    /// with nothing committed: where the engine's ticks over the place take
    /// the run's stage by a transition that reads the exit. None where the
    /// stage stays, or where the same tick with no exit to read takes it to
    /// the same state, as a transition on `failed` does. An exit 0 is read
    /// with its run delivered, and in the first tick alone, since a
    /// transition on `passed` asks for the commit that the run did not make.
    /// The kind gives the exit its meaning, and flume none, so it asks the
    /// engine as
    /// [`Engine::tick_chart`] does, before the write that records the run's
    /// end and its deliveries, and writes nothing
    /// (a-command-stages-failure-goes-on-only-where-its-kind-reads-it).
    pub(crate) fn exit_goes_to(
        &self,
        id: &PlaceId,
        held: &HeldState,
        index: usize,
        end: &StageEnd,
    ) -> Option<String> {
        let mut held = held.clone();
        let (read_as, ticks) = match end.ran.as_ref().and_then(|ran| ran.exit) {
            // Read as though its caller had given the word that a manual one
            // waits for, since where its exit leads is asked before that.
            Some(0) => (StageState::Finished, 1),
            _ => (StageState::Failed, TICKS_TO_A_STAGE),
        };
        held.stages[index].state = read_as;
        held.stages[index].end = Some(end.clone());
        let path = held.stages[index].session.as_ref()?.stage.clone();
        let (region, stage) = path.rsplit_once('.')?;
        let chart = held.chart.as_ref()?;
        let statechart = held.place.kind.statechart.as_ref()?;
        // A statechart that cannot be read back takes nothing, and the
        // place's tick says why.
        let charts = self
            .resolver
            .kinds()
            .read_statechart(statechart, &chart.template)
            .ok()?;
        let mut state = chart.state.state();
        let now = self.host.now();
        let commands = crate::launch::command_paths(&charts.chart);
        let mut runs = self.runs_ended(id, &held, statechart, chart, &state, &commands);
        let proofs = BTreeMap::from([(
            atoms::START_SESSIONS.to_string(),
            atoms::STAGE_STARTED.to_string(),
        )]);
        let tick = |state: &weir_engine::ObjectState, runs: &BTreeMap<String, RunEnded>| {
            let bound = self.defaults.send_backs;
            let ends = stage_ends(&held, statechart, chart, state, bound, &charts.chart);
            let snapshot = snapshot_of(&held, chart, state, &ends, runs, now);
            weir_engine::tick(&charts.chart, &charts.templates, &proofs, state, &snapshot).ok()
        };
        serve_last_exits(&mut runs, |path, runs| {
            tick(&state, runs).is_some_and(|tick| goes_to_an_end(&charts.chart, &tick, path))
        });
        runs.get(&path)?.exit?;
        let mut unread = runs.clone();
        unread.get_mut(&path)?.exit = None;
        let left = |tick: &weir_engine::Tick| {
            tick.fired
                .iter()
                .find(|fired| fired.region == region && fired.from == stage)
                .map(|fired| fired.to.clone())
        };
        // A transition that joins the exit and the failure is taken at the
        // tick after the one that reads the failure.
        for _ in 0..ticks {
            let next = tick(&state, &runs).filter(|tick| !tick.fired.is_empty())?;
            if let Some(to) = left(&next) {
                let without = tick(&state, &unread).as_ref().and_then(left);
                return (without.as_ref() != Some(&to)).then_some(to);
            }
            state = next.next;
        }
        None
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
            let Some(index) = held.stages.iter().position(|stage| {
                stage.session.as_ref().is_some_and(|session| {
                    session.stage == *path && session.entry == recorded.entry
                })
            }) else {
                continue;
            };
            let run = &held.stages[index];
            let failed = match run.state {
                // The exit of one that waits for its caller's word leads
                // nowhere before it.
                StageState::Delivered if holds_for_word(held, index) => continue,
                StageState::Delivered | StageState::Finished => false,
                StageState::Failed | StageState::Exited => true,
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
    /// pattern matches, in path order, with the file held and what its stage
    /// names for its sessions alone; each numbered from 1 in that order.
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
                names,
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
                    .map(|file| ((**names).clone(), Some(file)))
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

    /// A tick that could not be made, recorded once among the place's
    /// failures.
    fn chart_failed(&self, id: &PlaceId, failure: String) {
        self.log(&failure);
        self.ask(id, ChartFailed { failure });
    }
}

/// Whether a session in `state` has no start made yet.
pub(crate) fn unstarted(state: StageState) -> bool {
    matches!(
        state,
        StageState::NotReached
            | StageState::WaitingOnCaller
            | StageState::WaitingForRoom
            | StageState::WaitingOnReadiness
    )
}

/// Stops each session that never started and whose stage no longer works, so
/// nothing of it starts after its stage ended.
pub(crate) fn stop_unstarted(held: &mut HeldState) {
    for index in 0..held.stages.len() {
        if unstarted(held.stages[index].state) && !works(held, index) {
            let stage = &mut held.stages[index];
            stage.state = StageState::Stopped;
            stage.room = None;
        }
    }
}

/// The session `n` of the stage at `path` for its entry `entry`: its
/// declaration the stage's prompt and its standing instructions, each as
/// written, its deliverables with `{{session}}` and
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
            policy: stage.policy,
            deliverables,
            agents: vec![settings],
            quiet_limit: None,
            send_back_to: None,
            send_back_limit: None,
            makes: vec![],
            repeats: false,
            hibernates: false,
            standing: stage.standing.clone(),
            context: stage.context.clone(),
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
            policy: stage.policy,
            deliverables: vec![Deliverable::Commits],
            agents: vec![],
            quiet_limit: None,
            send_back_to: None,
            send_back_limit: None,
            makes: vec![],
            repeats: false,
            hibernates: false,
            standing: None,
            context: None,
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

/// Why a retry of the place `held` that names its stage by the path `path`
/// is refused: a retry names one run of the stage, and this names them, or
/// says that there is none yet
/// (a-retry-runs-the-stage-it-names-afresh-with-its-words).
pub(crate) fn names_its_runs(held: &HeldState, path: &str) -> String {
    let runs: Vec<&str> = held
        .stages
        .iter()
        .filter(|stage| {
            stage
                .session
                .as_ref()
                .is_some_and(|session| session.stage == path)
        })
        .map(|stage| stage.name.as_str())
        .collect();
    let runs = if runs.is_empty() {
        ", and it has none yet".to_string()
    } else {
        format!(": {}", runs.join(", "))
    };
    format!(
        "a retry of the stage {path} of the place {} names one of its runs{runs}",
        held.place.id
    )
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
/// Whether every top region of the chart holds a final state.
pub(crate) fn is_over(chart: &weir_engine::Statechart, state: &weir_engine::ObjectState) -> bool {
    chart.regions.iter().all(|(name, region)| {
        let held = state.regions.get(name);
        held.and_then(|held| region.states.get(held))
            .is_some_and(|state| state.is_final)
    })
}

/// The manual stages of `kind` that work in `state` and whose pass takes their
/// top region to a final state, by their paths. The engine says it of
/// `charts`, asked with no evidence, so the same state always gives the same
/// stages: a pass that evidence takes to an end is no such pass here
/// (flume-runs-a-statechart-kind-on-the-familys-engine-and-decides-no-transition).
pub(crate) fn last_at_work(
    kind: &KindStatechart,
    charts: &Charts,
    state: &weir_engine::ObjectState,
) -> Vec<String> {
    let works = |path: &str| {
        let region = template_region(path);
        state.is_live(&region)
            && state.regions.get(&region).map(String::as_str) == Some(atoms::WORKING)
    };
    kind.stages
        .iter()
        .filter(|(path, stage)| stage.policy == Policy::Manual && works(path))
        .filter(|(path, _)| passes_to_an_end(charts, state, path))
        .map(|(path, _)| path.clone())
        .collect()
}

/// Whether the top region of the stage at `path` holds a final state once that
/// stage passed in `state`.
fn passes_to_an_end(charts: &Charts, state: &weir_engine::ObjectState, path: &str) -> bool {
    let Some((name, _)) = path.rsplit_once('.') else {
        return false;
    };
    let Some(region) = charts.chart.regions.get(name) else {
        return false;
    };
    let proofs = BTreeMap::from([(
        atoms::START_SESSIONS.to_string(),
        atoms::STAGE_STARTED.to_string(),
    )]);
    let snapshot = weir_engine::Snapshot {
        at: time_at(0),
        evidence: BTreeMap::new(),
        regions: BTreeMap::new(),
        responses: vec![],
        owner: None,
        children: vec![],
    };
    let mut state = state.clone();
    let passed = atoms::PASSED.to_string();
    state.regions.insert(template_region(path), passed);
    for _ in 0..TICKS_TO_A_STAGE {
        let tick = weir_engine::tick(&charts.chart, &charts.templates, &proofs, &state, &snapshot);
        let Some(tick) = tick.ok().filter(|tick| !tick.fired.is_empty()) else {
            break;
        };
        state = tick.next;
    }
    let held = state.regions.get(name);
    held.and_then(|held| region.states.get(held))
        .is_some_and(|state| state.is_final)
}

pub(crate) fn entry_of(state: &weir_engine::ObjectState, path: &str) -> u32 {
    let prefix = format!("{path}#");
    let aside = state
        .set_aside
        .keys()
        .filter(|key| key.starts_with(&prefix))
        .count();
    u32::try_from(aside).unwrap_or(u32::MAX).saturating_add(1)
}

/// How many ticks a stage's found work takes at most to the stage that works
/// on it: its own end, its region's move, and one that a state between makes.
const TICKS_TO_A_STAGE: usize = 3;

/// The stages, by their paths, whose found work or failed command `next`
/// took, where the place was `held` before it: each worked, with a session
/// that ended so, and works there no more. One stopped past its bound sent
/// nothing back.
pub(crate) fn finders(held: &HeldState, next: &ObjectHeld) -> Vec<String> {
    let Some(chart) = &held.chart else {
        return vec![];
    };
    let found = |stage: &StageHeld, session: &ChartSession| match session.command.is_empty() {
        true => {
            let needs = stage.end.as_ref().and_then(|end| end.needs);
            stage.state == StageState::EndedShort && needs == Some(StopKind::FoundWork)
        }
        false => matches!(stage.state, StageState::Failed | StageState::Exited),
    };
    let took = |session: &ChartSession| {
        let aside = format!("{}#{}", session.stage, session.entry);
        let aside = next.set_aside.get(&aside);
        let left = aside.and_then(|regions| regions.get(atoms::TEMPLATE_REGION));
        let end = left.or_else(|| next.regions.get(&template_region(&session.stage)));
        match session.command.is_empty() {
            true => end.is_some_and(|end| end == atoms::SENT_BACK),
            false => true,
        }
    };
    let paths = chart.stages.keys().filter(|path| {
        held.stages.iter().any(|stage| {
            stage.session.as_ref().is_some_and(|session| {
                session.stage == **path
                    && works_in(&chart.state, session)
                    && found(stage, session)
                    && !works_in(next, session)
                    && took(session)
            })
        })
    });
    paths.cloned().collect()
}

/// Whether the session at `index` belongs to a stage that works: its
/// stage's template region live and `working`, at the entry it was
/// recorded for. A simple kind's stage always works, and so does the session
/// that a retry took up again after the run's end.
pub(crate) fn works(held: &HeldState, index: usize) -> bool {
    let (Some(session), Some(chart)) = (&held.stages[index].session, &held.chart) else {
        return true;
    };
    works_in(&chart.state, session) || crate::amendments::works_again(held, index)
}

/// Whether the place is at the stage at `index`, so what becomes of that
/// stage moves the place: a simple kind's current stage, and each session of
/// a statechart kind's stage that works.
pub(crate) fn is_at(held: &HeldState, index: usize) -> bool {
    match held.chart {
        None => held.current == Some(index),
        Some(_) => {
            held.stages
                .get(index)
                .is_some_and(|stage| stage.session.is_some())
                && works(held, index)
        }
    }
}

/// The first stage that the place is at, [`is_at`], for which `holds` is true.
pub(crate) fn first_at(
    held: &HeldState,
    holds: impl Fn(&HeldState, usize) -> bool,
) -> Option<usize> {
    (0..held.stages.len()).find(|&index| is_at(held, index) && holds(held, index))
}

/// Whether `session`'s stage works in `state` at the entry it was recorded
/// for.
fn works_in(state: &ObjectHeld, session: &ChartSession) -> bool {
    let state = state.state();
    let region = template_region(&session.stage);
    state.is_live(&region)
        && state.regions.get(&region).map(String::as_str) == Some(atoms::WORKING)
        && entry_of(&state, &session.stage) == session.entry
}

/// The merge queue's words of the conflict that the newest submission stands
/// in, where the place holds them until an agent is given them.
pub(crate) fn conflict_told(held: &HeldState) -> Option<String> {
    held.submission.conflict_revision()?;
    let conflict = failure_words(&held.submission)?;
    let words = held.chart.as_ref()?.words.as_ref()?;
    words.starts_with(conflict.as_str()).then_some(conflict)
}

/// The sessions of the command stages whose run delivered a commit and whose
/// stage still works, so the statechart did not take that in yet. A run that
/// its kind took by its exit committed nothing, so it took no conflict in.
pub(crate) fn commands_delivered(held: &HeldState) -> Vec<ChartSession> {
    let took_its_exit = |stage: &StageHeld| {
        let ran = stage.end.as_ref().and_then(|end| end.ran.as_ref());
        ran.is_some_and(|ran| ran.went_to.is_some())
    };
    (0..held.stages.len())
        .filter(|index| {
            let state = held.stages[*index].state;
            matches!(state, StageState::Delivered | StageState::Finished) && works(held, *index)
        })
        .filter(|index| !took_its_exit(&held.stages[*index]))
        .filter_map(|index| held.stages[index].session.clone())
        .filter(|session| !session.command.is_empty())
        .collect()
}

/// Whether one of the commands `delivered` passed on the way to `next`: its
/// stage works at that entry no more.
pub(crate) fn passed(delivered: &[ChartSession], next: &ObjectHeld) -> bool {
    delivered.iter().any(|session| !works_in(next, session))
}

/// Why the session at `index` starts no agent: its stage no longer works
/// at the entry it was recorded for, so an agent of it would work beside
/// the stage's later entry or the stages after it. The words name the
/// sessions of the stage's entry that works, if one does, and the retry
/// that runs each; else each decision standing, whose answer is the retry
/// of the entry it offers; else, after the run's end, the retry that gives an
/// amendment to an agent. None for a session whose stage works, for the one
/// that this retry names, and for a simple kind's stage
/// (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one,
/// a-retry-runs-the-stage-it-names-afresh-with-its-words).
pub(crate) fn over(held: &HeldState, index: usize) -> Option<String> {
    let session = held.stages[index].session.as_ref()?;
    // After the run's end no entry works, so one retry of the newest session
    // that ran an agent stands beside nothing: it gives an amendment to an
    // agent.
    let owed = crate::amendments::owed(held).and_then(|owed| owed.stage);
    // So does one of the session whose word the place waits for there
    // (a-stages-end-takes-the-policy-auto-or-manual).
    let named = owed.as_ref() == Some(&held.stages[index].name);
    if works(held, index) || named || waits_at_the_end(held, index) {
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
    } else if let Some(newest) = owed {
        format!(
            "; an amendment that no agent has is given by the retry of the newest session, as flume retry {place} --stage {newest}"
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
#[derive(Clone)]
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
/// sessions delivered; else none. A manual stage's session with a deliverable
/// counts as delivered once its caller finished it, where the stage does not
/// end its region (a-stages-end-takes-the-policy-auto-or-manual). A session
/// that asks, is lost, stuck or never begun keeps its stage working. A command stage of `read`, the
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
        let of: Vec<usize> = (0..held.stages.len())
            .filter(|index| {
                let session = held.stages[*index].session.as_ref();
                session.is_some_and(|session| {
                    session.stage == *path && session.entry == recorded.entry
                })
            })
            .collect();
        let sessions: Vec<&StageHeld> = of.iter().map(|index| &held.stages[*index]).collect();
        let found = sessions.iter().find(|session| {
            session.state == StageState::EndedShort
                && session.end.as_ref().and_then(|end| end.needs) == Some(StopKind::FoundWork)
        });
        let done = |index: &usize| {
            let state = held.stages[*index].state;
            matches!(state, StageState::Delivered | StageState::Finished)
                && !holds_for_word(held, *index)
        };
        let delivered = of.iter().filter(|index| done(index)).count();
        let left = sessions
            .iter()
            .filter(|session| session.state != StageState::Stopped)
            .count();
        let needed = stage.join.needs(sessions.len());
        let limit = stage.send_back_limit.unwrap_or(send_backs);
        let ended = |end: &'static str, words: Option<String>| StageEnded { end, words };
        if commands.contains(path) {
            let end = sessions.first().and_then(|run| match run.state {
                _ if delivered > 0 => Some(ended(atoms::PASSED, None)),
                StageState::Failed | StageState::Exited
                    if takes_failure(read, path) && recorded.send_backs < limit =>
                {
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
        // So it is once the run is over again and waits for its caller's
        // finish to be submitted.
        Some(_) if owed_before_submission(held).is_some() => Some("open"),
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

/// Why the decision standing at `region` does not take `answer`: it offers
/// others. None where no decision stands there, where it was answered
/// already, or where it says not which answers it takes and this one is a
/// name that its event holds.
pub(crate) fn not_offered(held: &HeldState, region: &str, answer: &str) -> Option<String> {
    let decision = decision_at(held, region)?;
    if unapplied(held.chart.as_ref()?, region).is_some() {
        return None;
    }
    let place = &held.place.id;
    if decision.answers.is_empty() {
        let what = format!("the answer to the decision at {region} of the place {place}");
        return Name::asked(&what, answer).err();
    }
    (!decision.answers.iter().any(|offered| offered == answer)).then(|| {
        format!(
            "the decision at {region} of the place {place} takes {}, and no other answer",
            decision.answers.join(" or ")
        )
    })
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
