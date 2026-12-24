//! The caller's acts on a place after its launch: retry, hold, stop,
//! drop, done, finish and message; and the prompt a stage would be sent.
//! Each act ends an agent only through the terminal's close, and only
//! when the agent is quiet or the caller forced it. It answers an end that
//! the agent did not take as a failure
//! (flume-never-ends-an-agent-that-is-not-quiet-unless-forced). A retry
//! ends no agent whose stage it started or began under, so it never ends
//! a working session.

use crate::accounts::{Choice, Programs};
use crate::answer_takes::{mark_sent, same_take, take_words};
use crate::base::base_place;
use crate::held::refresh_waiting;
use crate::hibernate::{hibernated_waiting, hibernating};
use crate::launch::and_list;
use crate::open_sessions::{answer_index, waits_on_answer};
use crate::question_moves::{record_move, take_move, MemberMove};
use crate::start::{Start, Starts};
use crate::status::waiting_on;
use crate::{Act, Answer, Engine, Step, Tidied, MESSAGE_BOUND, POLL, RECEIVED_WITHIN};
use flume_seams::*;

/// The first start of the place whose open went unanswered and which
/// `observed` gives as unknown, with why: while there is one, flume refuses
/// each act that ends the place's agents, forced or not, whichever start
/// the act is for. The refusal observes each start as it is asked, and an
/// end's notice reads the observation flume recorded, so a notice names a
/// forced end only where flume takes it
/// (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
pub(crate) fn unanswered_start(
    held: &HeldState,
    observed: impl Fn(&StartHeld) -> Option<Observation>,
) -> Option<(&StartHeld, String)> {
    held.live_starts()
        .filter(|(_, start)| start.unanswered.is_some())
        .find_map(|(_, start)| match observed(start) {
            Some(Observation::Unknown { why }) => Some((start, why)),
            _ => None,
        })
}

/// What a retry names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Retry {
    /// The current stage.
    Current,
    Stage(String),
    Submission,
}

/// What an answer names beside its words: the key of the stop-short it
/// answers, taken only while the place waits on that stop-short, and who
/// gives it, as the answering command's recipient names it; each none
/// where the caller names none. And the member's move that
/// the act runs, which the act claims in a write of its own before it
/// changes anything else; none for a command's act
/// (flume-host-does-a-members-move-once-while-its-question-takes-it).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Answering {
    pub key: Option<EndKey>,
    pub by: Option<String>,
    pub made: Option<MemberMove>,
}

impl Engine {
    /// The exact prompt the stage would be sent at its next start,
    /// rendered with nothing started, sent, settled or written. A stage
    /// whose layers name no program, on a pool, is filled with the profile
    /// of the program of the account a start would choose over one reading
    /// of the queue, else of the first account in the pool's order whose
    /// program can run it.
    pub fn prompt(&self, place: &PlaceId, stage: &str) -> Answer {
        let Some(read) = self.store.read(place) else {
            return Answer::refused(format!("no place {place} stands on this host"));
        };
        let held = read.state;
        let Some(index) = held.stages.iter().position(|held| held.name == stage) else {
            return Answer::refused(format!("the place {place} has no stage {stage}"));
        };
        let identity = self.next_identity(&held, index);
        let declared = held.declared(index);
        let agent = self
            .resolve(&held.place, declared, None)
            .ok()
            .and_then(|resolved| {
                self.agent_on_pool(&held.place, declared, &resolved)
                    .or_else(|| self.agent_for(&resolved, stage).ok())
            });
        let head = self
            .history
            .head(&held.place.repository, &held.place.branch)
            .unwrap_or_else(|| held.place.base_revision.clone());
        let group = self.group_at(&held, index, &head);
        let listed = self.may_name(&held);
        let kinds = self.kinds_named(&held);
        match self.fill(
            &held,
            index,
            &identity,
            crate::start::fresh_words(
                &held.stages[index],
                untaken_words(&held.stages[index]).as_deref(),
            )
            .as_deref(),
            agent.as_deref(),
            group.as_ref().map(Option::as_ref),
            &listed,
            &kinds,
            None,
        ) {
            Ok(text) => Answer::Prompt {
                place: place.clone(),
                stage: stage.into(),
                text,
            },
            Err(part) => Answer::refused(format!(
                "the stage {stage}'s prompt asks for {}, which has nothing to fill it",
                part.name()
            )),
        }
    }

    /// The agent profile a start of `stage` in `place`, whose settings
    /// `resolved` name no program above flume's default, would fill its
    /// prompt with on its stream's pool: the program of the account
    /// `choose_account` chooses over one reading of the queue, else the
    /// first program in the pool's order that can run it; none where a
    /// layer names its program, it has no pool, or no program of its pool
    /// can run it. It writes nothing
    /// (status-reads-each-fact-where-it-lives-and-changes-nothing).
    fn agent_on_pool(
        &self,
        place: &PlaceRecord,
        stage: &Stage,
        resolved: &crate::settings::Resolved,
    ) -> Option<std::sync::Arc<dyn Agent>> {
        if resolved.names_program() {
            return None;
        }
        let queue = self.queue();
        let pool = queue
            .stream_pool(&place.stream.name)
            .and_then(|(_, room)| room)?;
        let runs = self.runs_on(
            place,
            stage,
            pool.accounts
                .iter()
                .map(|room| room.account.program.as_str()),
        );
        let affinity = self.affinity_unwritten(&place.intent);
        let (chosen, _) = self.choose_account(
            place,
            &stage.name,
            &Programs::of_pool(&runs),
            affinity.as_ref(),
            None,
            &queue,
            self.host.now(),
        );
        let chosen = match &chosen {
            Choice::Chose { account, .. } => Some(account.program.as_str()),
            _ => None,
        };
        runs.into_iter()
            .filter(|(program, _)| chosen.is_none_or(|chosen| chosen == program))
            .find_map(|(_, resolution)| resolution.ok())
            .map(|resolution| resolution.agent)
    }

    /// Why no act that ends the place's agents is taken now: a start of it
    /// whose open went unanswered is still unknown, so there is nothing to
    /// end yet and something may still come up, whether the act is forced
    /// or not; naming the start and the terminal's words. None once the
    /// terminal answered for each
    /// (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
    fn unread_start(&self, held: &HeldState) -> Option<String> {
        let (start, why) = unanswered_start(held, |start| {
            Some(self.observe(&held.place.id, start, crate::Look::Life))
        })?;
        Some(format!(
            "the terminal did not answer the open of {} and has not answered since whether anything of it runs: {why}; the place {} is left as it is until it answers, and force ends nothing before",
            start.identity, held.place.id
        ))
    }

    /// Ends the place's live agent, one that is not quiet only when
    /// forced. A stage it ran that had not ended reads stopped, and one
    /// still starting is reported never begun with what the terminal
    /// showed of it (a-stop-ends-the-agent-and-nothing-else).
    fn end_agent(&self, id: &PlaceId, force: bool) -> Result<(), String> {
        self.end_agent_at(id, None, force)
    }

    /// Ends the live agent of the stage at `at` of a statechart place, a
    /// session's, as [`Engine::end_agent`] ends the place's; a simple
    /// kind's place's agent, whatever `at` names.
    fn end_agent_at(&self, id: &PlaceId, at: Option<usize>, force: bool) -> Result<(), String> {
        let Some(read) = self.store.read(id) else {
            return Ok(());
        };
        let Some((index, start)) = live_at(&read.state, at) else {
            return Ok(());
        };
        let identity = start.identity.clone();
        // A command's run is no agent: it is ended with no force, since it
        // has no quiet to wait for, and reads stopped
        // (a-caller-stops-or-retries-a-command-with-no-force).
        if start.command {
            if let Closed::Refused { reason } = self.agent_on(start).close() {
                if self.agent_on(start).state() != AgentState::Stopped {
                    self.failed_end(id, &identity, &reason);
                    return Err(format!("the run {identity} did not end: {reason}"));
                }
            }
            self.end_start(
                id,
                &identity,
                |_, state| {
                    if *state == StageState::Starting || state.running() {
                        *state = StageState::Stopped;
                    }
                },
                None,
            );
            return Ok(());
        }
        let reading = self.read_agent(id, start);
        let starting = (read.state.stages[index].state == StageState::Starting)
            .then(|| self.read_out(&read.state, start, true));
        if reading.state != AgentState::Stopped {
            if !self.quiet_or_bare(start, &reading) && !force {
                return Err(format!(
                    "the agent {identity} is not quiet; ask again forced to end it"
                ));
            }
            if let Closed::Refused { reason } = self.agent_on(start).close() {
                self.failed_end(id, &identity, &reason);
                return Err(format!("the agent {identity} did not end: {reason}"));
            }
        }
        // An agent kept open for its answer is let go by its caller's
        // stop, recorded as its close in the write that ends it, so its
        // exit reads as the stop's and never as its own end
        // (an-agent-that-needs-an-answer-is-kept-open-for-a-time).
        let now = self.host.now();
        self.update(id, |held| {
            let Some(at) = held.index_of(&identity) else {
                return Step::Keep(());
            };
            let stage = &mut held.stages[at];
            match stage.end.as_mut() {
                Some(end) if stage.state == StageState::EndedShort && end.closed.is_none() => {
                    end.closed = Some(SessionClosed {
                        at: now,
                        by: ClosedBy::Stopped,
                        ended_at: Some(now),
                        left_in_pane: false,
                    });
                    Step::Write(())
                }
                _ => Step::Keep(()),
            }
        });
        self.end_start(
            id,
            &identity,
            |_, state| {
                if *state == StageState::Starting {
                    *state = StageState::NeverBegun;
                } else if state.running() {
                    *state = StageState::Stopped;
                }
            },
            starting,
        );
        Ok(())
    }

    /// Ends the agent flume left in the pane of `start`, a lost
    /// conversation's, as a stop ends the place's agent: one that is not
    /// quiet only when forced.
    fn end_left_in_pane(&self, id: &PlaceId, start: &StartHeld, force: bool) -> Result<(), String> {
        let reading = self.read_agent(id, start);
        let stands = self.stands(id, start);
        if stands == AgentState::Stopped {
            return Ok(());
        }
        if !reading.quiet_as(stands) && !force {
            return Err(format!(
                "the agent {} is not quiet; ask again forced to end it",
                start.identity
            ));
        }
        if let Closed::Refused { reason } = self.agent_on(start).close() {
            self.failed_end(id, &start.identity, &reason);
            return Err(format!(
                "the agent {} did not end: {reason}",
                start.identity
            ));
        }
        Ok(())
    }

    /// Before a retry opens the next start of the stage at `index`, ends
    /// what stands in the pane of its last start, where the stage is not a
    /// conversation and that start's observation is exited, lost or never
    /// begun among it: a process flume did not start, an agent the terminal
    /// restored after its own restart among them, is never the stage's,
    /// and none stands beside its next start, as an open that fails closes
    /// the pane it made
    /// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages,
    /// a-retry-runs-the-stage-it-names-afresh-with-its-words). Unforced it
    /// ends it only once quiet, and answers why not, naming it, where it is
    /// not; forced, at once
    /// (flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
    fn end_left_behind(&self, id: &PlaceId, index: usize, force: bool) -> Result<(), String> {
        let Some(read) = self.store.read(id) else {
            return Ok(());
        };
        let held = read.state;
        if held.declared(index).conversation {
            return Ok(());
        }
        let stage = &held.stages[index];
        let Some(start) = stage.start.as_ref() else {
            return Ok(());
        };
        if !self.observe(id, start, crate::Look::Life).exited() {
            return Ok(());
        }
        self.end_left_in_pane(id, start, force).map_err(|reason| {
            format!(
                "a retry ends what stands in the pane of the stage {}'s last start before its next start, which is not the stage's agent, and {reason}",
                stage.name
            )
        })
    }

    /// Why the place's live agent may not be ended: it is not quiet and
    /// the act is not forced; none where it may, or no agent is live
    /// (flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
    fn not_quiet(&self, id: &PlaceId, force: bool) -> Option<String> {
        let read = self.store.read(id)?;
        let (_, start) = live_at(&read.state, None)?;
        let reading = self.read_agent(id, start);
        let quiet = self.quiet_or_bare(start, &reading);
        (reading.state != AgentState::Stopped && !quiet && !force).then(|| {
            format!(
                "the agent {} is not quiet; ask again forced to end it",
                start.identity
            )
        })
    }

    /// Why a retry leaves the place's agent be: it is live, and the stage
    /// it runs started or began under it, a stage read never begun whose
    /// agent said so since among them, so ending it would end a working
    /// session. The refusal names the agent and the stop that ends it
    /// first; none where the agent is not so.
    fn working(&self, id: &PlaceId, at: Option<usize>) -> Option<String> {
        let read = self.store.read(id)?;
        self.begun_after(id, at.filter(|_| read.state.chart.is_some()));
        let read = self.store.read(id)?;
        let (index, start) = live_at(&read.state, at)?;
        let stage = &read.state.stages[index];
        let what = match stage.state {
            StageState::Started => "said it started",
            StageState::Begun => "has begun",
            _ => return None,
        };
        Some(format!(
            "the agent {} of the stage {} is live and {what}, and a retry never ends a working session; end it first with flume stop {id}, --force where it is not quiet, then retry",
            start.identity, stage.name
        ))
    }

    /// Ends each agent that runs in the place, as a stop does and with its
    /// record, but those `keeps` keeps by their stage's index, so a place
    /// runs the agents of one stage entry at a time
    /// (a-retry-runs-the-stage-it-names-afresh-with-its-words,
    /// a-stop-ends-the-agent-and-nothing-else). Unforced, it ends none
    /// where one is not quiet, naming the first such agent with `then`,
    /// what the caller does to go on. A command's run is ended with no
    /// force (a-caller-stops-or-retries-a-command-with-no-force).
    pub(crate) fn end_each_agent(
        &self,
        id: &PlaceId,
        keeps: impl Fn(&HeldState, usize) -> bool,
        force: bool,
        then: &str,
    ) -> Result<(), String> {
        let Some(read) = self.store.read(id) else {
            return Ok(());
        };
        let held = read.state;
        if let Some(reason) = self.unread_start(&held) {
            return Err(reason);
        }
        let ending: Vec<usize> = held
            .live_starts()
            .map(|(at, _)| at)
            .filter(|&at| !keeps(&held, at))
            .collect();
        if !force {
            for &at in &ending {
                let Some(start) = held.stages[at]
                    .start
                    .as_ref()
                    .filter(|start| !start.command)
                else {
                    continue;
                };
                let reading = self.read_agent(id, start);
                if reading.state != AgentState::Stopped && !self.quiet_or_bare(start, &reading) {
                    return Err(format!(
                        "the agent {} of {} runs in the place {id} and is not quiet, and {then}",
                        start.identity, held.stages[at].name
                    ));
                }
            }
        }
        for at in ending {
            self.end_agent_at(id, Some(at), force)?;
        }
        Ok(())
    }

    /// Starts the stage a retry names with a fresh agent and the retry's
    /// words, after the question of the stop-short the stage ended with.
    /// The stages after it then run again in order
    /// (a-retry-runs-the-stage-it-names-afresh-with-its-words). A retry
    /// that names the submission submits the place's head again and starts
    /// no agent. Each agent that runs in the place is ended first, as a
    /// stop ends one, but the other sessions of the statechart entry the
    /// retry runs, so the place runs the agents of one stage entry at a
    /// time; a retry naming a session of an entry that is over is refused,
    /// naming the entry that works and its retry. When the stage started
    /// or began under that agent, the retry is refused, forced or not,
    /// naming the agent and its stop. A retry of a conversation reported
    /// lost ends no agent of its stage, forced or not. Its stage waits to
    /// carry the lost start's conversation, and its start opens once no
    /// process runs it;
    /// its answer names each process that does. So does a retry of a
    /// conversation whose agent, kept open for its answer, was let go
    /// ended, or lost with its terminal or its host, and each later retry
    /// while its stage still waits so. A retry of a conversation
    /// closed never begun, whose pane holds an agent the terminal brought
    /// back, left there for a person, carries no conversation: its stage
    /// waits while that agent stands, its answer saying so, and nothing of
    /// it is ended or sent anything, and each later retry before its start
    /// is made waits so too
    /// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    /// A retry of a stage that is not a conversation ends what stands in
    /// the pane of the stage's last start first, where that start is
    /// exited, lost or never begun: a process flume did not start, an agent
    /// the terminal restored after its own restart among them, is never the
    /// stage's, and none stands beside its next start. Unforced it ends it
    /// once quiet and is refused naming it otherwise; forced, at once
    /// (flume-never-ends-an-agent-that-is-not-quiet-unless-forced). A retry with words
    /// that names a stage whose agent is kept open for its answer is that
    /// answer. It is handed to the agent's session, and ends and starts no
    /// agent (an-agent-that-needs-an-answer-is-kept-open-for-a-time). It
    /// names no key and no one who gives it: [`Engine::retry_answering`]
    /// with neither.
    pub fn retry(
        &self,
        place: &PlaceId,
        target: Retry,
        words: Option<String>,
        force: bool,
    ) -> Answer {
        self.retry_answering(place, target, words, force, &Answering::default())
    }

    /// A retry, as [`Engine::retry`] takes one, whose words answer the
    /// stop-short the place waits on as `answering` names it: one naming a
    /// key is taken only while the place waits on the stop-short the key
    /// names, with words, naming that stop-short's stage or the current
    /// one, and is otherwise refused before anything is ended, started or
    /// typed, naming the answer that stop-short took, who gave it and
    /// when, or the move the place waits on now. A retry with words of the
    /// stage whose stop-short the place waits on records on that
    /// stop-short's end its words, who gave them, the key it named, none
    /// where it named none, and when, whether they reach the agent kept
    /// open for them or a fresh agent.
    pub fn retry_answering(
        &self,
        place: &PlaceId,
        target: Retry,
        words: Option<String>,
        force: bool,
        answering: &Answering,
    ) -> Answer {
        self.settle_acting(place);
        let Some(read) = self.store.read(place) else {
            return Answer::refused(format!("no place {place} stands on this host"));
        };
        let held = read.state;
        if held.phase != Phase::Live {
            return Answer::refused(format!("the work of the place {place} is over"));
        }
        if let Some(reason) = self.unread_start(&held) {
            return Answer::refused(reason);
        }
        // A base place has no stage, and its submission waits on the
        // places on its branch, which land there first
        // (a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live).
        if base_place(&held.place.kind) {
            if target != Retry::Submission {
                return Answer::refused(format!(
                    "the base place {place} has no stage; a retry names its submission"
                ));
            }
            let on_branch = self.on_branch(&held.place);
            if !on_branch.is_empty() {
                return Answer::refused(format!(
                    "the base place {place} is submitted once no place on its branch {} is live, and {} {} (203)",
                    held.place.branch,
                    and_list(on_branch.iter().map(ToString::to_string).collect()),
                    if on_branch.len() == 1 { "is" } else { "are" }
                ));
            }
            // Its submission waits on its take, so it never lands on its
            // base with a take still queued on its branch.
            if held.take.open() {
                return Answer::refused(format!(
                    "the base place {place} is submitted once its take {} of {} is decided, and it is open (212)",
                    held.take.takes + u32::from(held.take.asking),
                    held.place.base
                ));
            }
        }
        // The member's move the retry runs is claimed, while its question
        // takes it, before the retry changes anything else, and taken by its
        // first write that changes the place; a refusal before that write
        // lets the claim go, and one after it is the move's answer's words
        // (flume-host-does-a-members-move-once-while-its-question-takes-it).
        if let Err(why) = self.claim_move(place, answering.made.as_ref()) {
            return Answer::refused(why);
        }
        let index = match &target {
            Retry::Current => Some(held.current.unwrap_or(0)),
            Retry::Stage(name) => match held.stages.iter().position(|stage| &stage.name == name) {
                Some(index) => Some(index),
                // A command stage by its path: its newest session, its run
                // run again.
                None if latest_run(&held, name).is_some() => latest_run(&held, name),
                // A statechart kind's stage by its path: its hold ended and
                // each of its sessions it held started.
                None if crate::chart::is_chart_stage(&held, name) => {
                    return self.retry_chart_stage(
                        place,
                        name,
                        words,
                        force,
                        answering.made.as_ref(),
                    );
                }
                None => return Answer::refused(format!("the place {place} has no stage {name}")),
            },
            Retry::Submission if !held.place.kind.lands => {
                return Answer::refused(format!(
                    "the place {place}'s kind does not land, so it has no submission"
                ))
            }
            Retry::Submission => None,
        };
        // A submission runs no agent to read words
        // (a-retry-runs-the-stage-it-names-afresh-with-its-words).
        if index.is_none() && words.is_some() {
            return Answer::refused(format!(
                "the submission of the place {place} runs no agent, so nothing of it reads words: retry the stage that they are for, or the submission with none"
            ));
        }
        // A session of a stage's entry that is over is never retried, before
        // anything of it is ended or answered: an agent of it would work
        // beside the stage's later entry or the stages after it, so the
        // refusal names the sessions of the entry that works
        // (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
        if let Some(words) = index.and_then(|at| crate::chart::over(&held, at)) {
            return Answer::refused(words);
        }
        // A command stage's session: its run run again, a working one ended
        // first with no force; refused with words, since a command takes
        // no prompt (a-caller-stops-or-retries-a-command-with-no-force).
        if let Some(at) = index.filter(|&at| is_run(&held, at)) {
            return self.retry_run(place, at, words.as_deref(), force, answering);
        }
        // An answer naming its key is taken once, while the place waits on
        // the stop-short it names, before anything is ended, started or
        // typed.
        if let Some(key) = &answering.key {
            let stage =
                Some(index.map_or("the submission", |index| held.stages[index].name.as_str()));
            let on_branch = self.on_branch_count(&held);
            if let Err(reason) = keyed(&held, on_branch, place, key, stage, words.is_some()) {
                return Answer::refused(reason);
            }
        }
        // An answer to the agent kept open for it: handed to its session,
        // which carries the stage on
        // (an-agent-that-needs-an-answer-is-kept-open-for-a-time).
        if let (Some(index), Some(words)) = (index, words.as_deref()) {
            if let Some(kept) = self.kept_open_at(&held, index) {
                return self.answer(place, &kept, words, Act::Retry, None, answering);
            }
            // An answer to an agent hibernated waiting on it resumes its
            // session (a-resume-goes-on-with-the-hibernating-stages-own-session).
            if hibernated_waiting(&held) == Some(index) {
                return self.answer_hibernated(place, index, words, Act::Retry, answering);
            }
        }
        // Words for a fresh agent whose prompt has no place for them would
        // reach nobody. A lost conversation's go to its session where its
        // program carries it
        // (a-retry-runs-the-stage-it-names-afresh-with-its-words).
        if let Some(index) = index.filter(|_| words.is_some()) {
            let carried = held.declared(index).conversation && carries_lost(&held.stages[index]);
            if !carried {
                if let Some(why) = takes_no_words(&held, index) {
                    return Answer::refused(why);
                }
            }
        }
        // An answer naming its key, carried by a fresh agent: claimed on
        // its stop-short before any agent is ended or started, so a second
        // answer at once is refused, and let go where it is not recorded.
        let _claimed = match (&answering.key, words.as_deref()) {
            (Some(key), Some(words)) => {
                let taking = Taking {
                    words,
                    act: Act::Retry,
                    handed: false,
                    asks: false,
                };
                match self.claim_answer(place, key, answering, MESSAGE_BOUND, &taking) {
                    Ok(claimed) => Some(claimed),
                    Err(reason) => return Answer::refused(reason),
                }
            }
            _ => None,
        };
        if let Some(reason) = self.working(place, index) {
            return Answer::refused(reason);
        }
        // A conversation reported lost, or whose agent kept open for its
        // answer was lost with its terminal or its host: its start carries
        // the lost start's conversation, and no agent of the stage is
        // ended. An agent that the terminal brought back in its pane, and
        // any process that runs its session, are left as they are
        // (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
        let lost = index
            .filter(|&index| held.declared(index).conversation && carries_lost(&held.stages[index]))
            .and_then(|index| held.stages[index].start.as_ref())
            .map(|start| start.identity.clone());
        // A conversation closed never begun, or not started since, whose
        // pane holds an agent the terminal brought back, left there for a
        // person: its retry, each one until its start is made, carries no
        // conversation, and its start waits while that agent stands
        // (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
        let left = index
            .filter(|&index| held.declared(index).conversation && left_beside(&held.stages[index]))
            .and_then(|index| held.stages[index].start.as_ref())
            .map(|start| start.identity.clone());
        // Each agent that runs in the place is ended first, as a stop ends
        // one: a simple kind's place's one agent, and each of a statechart
        // place's but the other sessions of the entry the retry runs, so
        // the place runs the agents of one stage entry at a time
        // (a-retry-runs-the-stage-it-names-afresh-with-its-words,
        // a-stop-ends-the-agent-and-nothing-else).
        let entry = index.and_then(|at| entry_at(&held, at));
        let keeps = |held: &HeldState, at: usize| {
            if Some(at) == index {
                return lost.is_some() || left.is_some();
            }
            held.chart.is_some() && entry.is_some() && entry_at(held, at) == entry
        };
        if let Err(reason) = self.end_each_agent(
            place,
            keeps,
            force,
            "a retry ends each agent of the place before it runs its stage, as a stop does: ask again forced to end it",
        ) {
            return Answer::refused(reason);
        }
        if let Some(index) = index {
            if let Err(reason) = self.end_left_behind(place, index, force) {
                return Answer::refused(reason);
            }
        }
        // The answer a fresh agent will carry, recorded on the stop-short
        // it answers.
        let answer = words.as_ref().and_then(|words| {
            let key = waited_key(&held).filter(|_| index.is_some() && held.current == index)?;
            Some((
                key,
                AnswerHeld {
                    words: words.clone(),
                    act: Act::Retry,
                    at: self.host.now(),
                    session: None,
                    by: answering.by.clone(),
                    key: answering.key.clone(),
                },
            ))
        });
        // What the stage's fresh agent is given is kept with the stage until
        // an agent has read it, so a start that never begins loses none.
        let given = words.is_some();
        let untaken = index.and_then(|index| untaken_after(&held.stages[index], words));
        self.update(place, |held| {
            take_move(held, answering.made.as_ref());
            if let Some(index) = index {
                held.stages[index].untaken = untaken.clone();
                // The stages after a simple kind's run again from nothing,
                // so what they were sent back with is over.
                if held.chart.is_none() {
                    for stage in held.stages.iter_mut().skip(index + 1) {
                        stage.sent_back = None;
                        stage.untaken = None;
                    }
                }
            }
            match index {
                Some(index) => end_holds(held, index),
                None => held.holds.retain(|hold| hold.on != HoldOn::Submission),
            }
            held.holds.retain(|hold| hold.on != HoldOn::Waiting);
            // The retry replaces the run that holds the place: a wait for
            // room ends in this write, before the fresh run starts or
            // waits again, its words and its carry gone with it, so the
            // retry's words reach the fresh run alone. A simple kind's
            // place ends its one wait, whichever stage's; a statechart
            // place the session's own, its other sessions running as their
            // join says (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
            if let Some(index) = index {
                let chart = held.chart.is_some();
                for (at, stage) in held.stages.iter_mut().enumerate() {
                    if !chart || at == index {
                        crate::start::end_wait(stage);
                    }
                }
            }
            if let Some((key, answer)) = &answer {
                if let Some(end) = held
                    .ends
                    .iter_mut()
                    .find(|end| end.answer.is_none() && end.of.end_key() == *key)
                {
                    end.answer = Some(answer.clone());
                    end.claim = None;
                }
            }
            Step::Write(())
        });
        let Some(index) = index else {
            let made = self.submit(place, true);
            self.settle_place(place);
            return self.submit_answered(place, held.submission.submits, made);
        };
        // A simple kind's first stage, or a statechart place's session,
        // waiting on readiness runs it again
        // (a-failed-readiness-holds-the-first-stage-unless-its-kind-goes-on).
        let unready = if held.chart.is_some() {
            held.stages[index].state == StageState::WaitingOnReadiness
        } else {
            index == 0
        };
        if unready && held.readiness.failed().is_some() {
            let Ok(bound) = self.bound(&held.place) else {
                return Answer::refused(format!("the place {place}'s seams are not bound"));
            };
            let readiness = bound
                .place
                .ready(&held.place.place_ref(), &held.place.base_revision);
            let failed = readiness
                .failed()
                .map(|step| format!("{}: {}", step.step, step.words));
            let waits = failed.is_some() && !held.place.kind.starts_unready;
            self.update(place, |held| {
                held.readiness = readiness.clone();
                if waits {
                    held.stages[index].state = StageState::WaitingOnReadiness;
                }
                Step::Write(())
            });
            if let Some(failed) = failed.filter(|_| waits) {
                if given {
                    return Answer::refused(format!(
                        "readiness failed again, so no agent of {} read the retry's words: {failed}. The words are kept, and the next retry with none gives them",
                        held.stages[index].name
                    ));
                }
                return self.acted(Act::Retry, place);
            }
        }
        let words = untaken.as_ref().and_then(asked_of);
        let room = lost.as_ref().or(left.as_ref()).map(|_| self.host.room());
        let order = lost
            .as_ref()
            .or(left.as_ref())
            .map(|_| self.queue().next_order());
        self.update(place, |held| {
            match (&lost, &left, order) {
                // A lost conversation's start waits to carry its
                // conversation, as a spent agent's does.
                (Some(lost), _, Some(order)) => {
                    let stage = &mut held.stages[index];
                    stage.state = StageState::WaitingForRoom;
                    stage.room = Some(RoomWait {
                        order,
                        words: words.clone(),
                        carry: Some(CarryFrom {
                            start: lost.clone(),
                            cause: CarryCause::Lost,
                            carry: true,
                            why: None,
                            resumed_by: None,
                        }),
                        ..RoomWait::default()
                    });
                    held.current = Some(index);
                }
                // A never-begun conversation's start waits beside the agent
                // left in its last start's pane, carrying nothing.
                (None, Some(left), Some(order)) => {
                    let stage = &mut held.stages[index];
                    stage.state = StageState::WaitingForRoom;
                    stage.room = Some(RoomWait {
                        order,
                        words: words.clone(),
                        left: Some(left.clone()),
                        ..RoomWait::default()
                    });
                    held.current = Some(index);
                }
                // Any other retry's start carries no conversation, though
                // the stage waits after an agent stopped at its account's
                // usage limit.
                _ => {
                    if let Some(room) = held.stages[index].room.as_mut() {
                        room.carry = None;
                    }
                }
            }
            // A statechart place's sessions stand side by side, and its run
            // decides its submission
            // (flume-runs-a-statechart-kind-on-the-familys-engine-and-decides-no-transition).
            if held.chart.is_none() {
                for stage in held.stages.iter_mut().skip(index + 1) {
                    stage.state = StageState::NotReached;
                    stage.made_from = None;
                }
                held.submission.due = false;
                // A submit cut off is over with the head it was asked at:
                // the stages' next delivery is submitted anew.
                held.submission.cut_off = false;
                held.submission.waiting = None;
                // A held landing's wait ends with the retry: the submission
                // after the stages withdraws the held one.
                held.submission.landing_refused = false;
            }
            Step::Write(())
        });
        drop(room);
        let start = self.start_stage(place, index, words);
        match came_to(start, place, &held.stages[index].name) {
            Ok(()) => self.acted(Act::Retry, place),
            Err(reason) => Answer::refused(reason),
        }
    }

    /// Puts the place's stage, or its submission, on hold with the
    /// caller's words. It is taken for a stage not started since the
    /// place's current stage began, one waiting for room taken out of the
    /// queue; for a repeating stage whose repetition runs, as a hold on its
    /// next repetition, the running one going on; or for a submission not
    /// made. It is refused, naming why, for any other stage started, a
    /// submission made and undecided, a hold already put, or a place whose
    /// work is over. Only a retry that names it ends it
    /// (a-stage-or-submission-on-hold-runs-only-on-a-retry-that-names-it).
    ///
    /// Or holds the move the place waits on its caller for, with the
    /// caller's words and the `bound` it holds for, none holding until the
    /// move is made. A later hold on the move replaces the words, the
    /// bound and since when. The place is not stalled while the hold
    /// holds, and the move made, a retry or a drop ends it. It is refused
    /// on a place that waits on no move of its caller's. A bound is the
    /// waiting move's alone. The hold records who put it, `by`
    /// (a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes).
    pub fn hold(
        &self,
        place: &PlaceId,
        on: HoldOn,
        words: &str,
        bound: Option<Seconds>,
        by: Option<&str>,
    ) -> Answer {
        self.hold_made(place, on, words, bound, by, None)
    }

    /// A hold, as [`Engine::hold`] puts one, that runs the member's move
    /// `made`: taken only while its question takes it, read in the write
    /// that puts the hold, and recorded done in that write
    /// (flume-host-does-a-members-move-once-while-its-question-takes-it).
    pub(crate) fn hold_made(
        &self,
        place: &PlaceId,
        on: HoldOn,
        words: &str,
        bound: Option<Seconds>,
        by: Option<&str>,
        made: Option<&MemberMove>,
    ) -> Answer {
        self.settle_attended();
        let now = self.host.now();
        let refused = self.update(place, |held| {
            if held.phase != Phase::Live {
                return Step::Keep(Some(format!("the work of the place {place} is over")));
            }
            if let Err(why) = record_move(held, made) {
                return Step::Keep(Some(why));
            }
            if on == HoldOn::Waiting {
                let on_branch = self.on_branch_count(held);
                return hold_waiting(held, on_branch, place, (words, by), bound, now);
            }
            if bound.is_some() {
                return Step::Keep(Some(
                    "a bound is given only to a hold on the move the place waits on".into(),
                ));
            }
            let index = match &on {
                HoldOn::Stage { stage } => {
                    match held.stages.iter().position(|held| &held.name == stage) {
                        Some(index) => Some(index),
                        // A statechart kind's stage by its path holds each of
                        // its sessions not yet started.
                        None if crate::chart::is_chart_stage(held, stage) => None,
                        None => {
                            return Step::Keep(Some(format!(
                                "the place {place} has no stage {stage}"
                            )))
                        }
                    }
                }
                HoldOn::Submission if !held.place.kind.lands => {
                    return Step::Keep(Some(format!(
                        "the place {place}'s kind does not land, so it has no submission"
                    )))
                }
                HoldOn::Submission | HoldOn::Waiting => None,
            };
            if let Some(hold) = held.holds.iter().find(|hold| hold.on == on) {
                let what = match &on {
                    HoldOn::Stage { stage } => format!("the stage {stage}"),
                    HoldOn::Submission => "the submission".into(),
                    HoldOn::Waiting => "the move it waits on".into(),
                };
                return Step::Keep(Some(format!(
                    "{what} of the place {place} is on hold already, since {}",
                    hold.since
                )));
            }
            match index {
                Some(index) => {
                    let repeats = held.declared(index).repeats;
                    let stage = &mut held.stages[index];
                    let unstarted = matches!(
                        stage.state,
                        StageState::NotReached
                            | StageState::OnHold
                            | StageState::WaitingForRoom
                            | StageState::WaitingOnReadiness
                    );
                    let next_repetition = repeats
                        && (stage.state.running() || stage.state == StageState::Repeating);
                    let current = held.current == Some(index) || held.chart.is_some();
                    if current && !unstarted && !next_repetition {
                        return Step::Keep(Some(format!(
                            "the stage {} of the place {place} has started; a hold is put on a stage not started, or on a repeating stage's next repetition while one runs",
                            stage.name
                        )));
                    }
                    if stage.state == StageState::WaitingForRoom {
                        stage.state = StageState::OnHold;
                        stage.room = None;
                    }
                }
                None if matches!(on, HoldOn::Stage { .. }) => {
                    let HoldOn::Stage { stage: path } = &on else {
                        unreachable!("matched above");
                    };
                    for stage in held.stages.iter_mut().filter(|stage| {
                        stage.state == StageState::WaitingForRoom
                            && stage
                                .session
                                .as_ref()
                                .is_some_and(|session| &session.stage == path)
                    }) {
                        stage.state = StageState::OnHold;
                        stage.room = None;
                    }
                }
                None => {
                    let submission = &held.submission;
                    if submission.submits > 0 && submission.verdict.is_none() {
                        return Step::Keep(Some(format!(
                            "the submission of the place {place} is made and not yet decided"
                        )));
                    }
                }
            }
            held.holds.push(Hold {
                on: on.clone(),
                words: Some(words.to_string()),
                since: now,
                bound: None,
                lapsed: None,
                by: by.map(str::to_string),
            });
            Step::Write(None)
        });
        match refused {
            None => Answer::refused(format!("no place {place} stands on this host")),
            Some(Some(reason)) => Answer::refused(reason),
            Some(None) => self.acted(Act::Hold, place),
        }
    }

    /// Ends the place's agent and nothing else: the stage neither ends nor
    /// moves on, and waits for a retry or a drop
    /// (a-stop-ends-the-agent-and-nothing-else). A stop of a place whose
    /// stage hibernates ends no agent. The hibernation is over and the
    /// stage reads stopped. When the stage waits on its answer, it stays
    /// ended short with its close read stopped, so nothing resumes it
    /// after.
    pub fn stop(&self, place: &PlaceId, force: bool) -> Answer {
        self.settle_ending(place);
        let Some(read) = self.store.read(place) else {
            return Answer::refused(format!("no place {place} stands on this host"));
        };
        if hibernating(&read.state).is_some() || hibernated_waiting(&read.state).is_some() {
            return match self.stop_hibernated(place) {
                true => self.acted(Act::Stop, place),
                false => Answer::refused(format!(
                    "the place {place} moved before its hibernating stage was stopped"
                )),
            };
        }
        if read.state.live_start().is_none() {
            // The agent flume left in a lost conversation's pane is its
            // caller's to end (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
            if let Some((_, left)) = self.left_agent(&read.state) {
                let left = left.clone();
                return match self.end_left_in_pane(place, &left, force) {
                    Ok(()) => self.acted(Act::Stop, place),
                    Err(reason) => Answer::refused(reason),
                };
            }
            return Answer::refused(format!("the place {place} has no live agent"));
        }
        if let Some(reason) = self.unread_start(&read.state) {
            return Answer::refused(reason);
        }
        match self.end_agent(place, force) {
            Ok(()) => {
                // An agent kept open whose close read hibernated, not yet
                // ended: its caller's stop is the cause now.
                self.stop_hibernated(place);
                self.acted(Act::Stop, place)
            }
            Err(reason) => Answer::refused(reason),
        }
    }

    /// Gives up the place's work: its agent ended, nothing more started,
    /// and the place tidied (a-drop-or-a-done-makes-the-work-over). A
    /// base place's drop is refused while a place on its branch is live,
    /// since those land there and are dropped first.
    pub fn drop_place(&self, place: &PlaceId, force: bool) -> Answer {
        self.drop_made(place, force, None)
    }

    /// A drop, as [`Engine::drop_place`] makes one, that runs the member's
    /// move `made`, claimed while its question takes it before the drop
    /// commits the place's end
    /// (flume-host-does-a-members-move-once-while-its-question-takes-it).
    pub(crate) fn drop_made(
        &self,
        place: &PlaceId,
        force: bool,
        made: Option<&MemberMove>,
    ) -> Answer {
        if let Some(read) = self.store.read(place) {
            let held = read.state;
            if base_place(&held.place.kind) && held.phase == Phase::Live {
                let on_branch = self.on_branch(&held.place);
                if !on_branch.is_empty() {
                    return Answer::refused(format!(
                        "the base place {place}'s branch {} is the base of {}, which {} live; drop {} first (52, 204)",
                        held.place.branch,
                        and_list(on_branch.iter().map(ToString::to_string).collect()),
                        if on_branch.len() == 1 { "is" } else { "are" },
                        if on_branch.len() == 1 { "it" } else { "them" }
                    ));
                }
            }
        }
        let live = self
            .store
            .read(place)
            .is_some_and(|read| !matches!(read.state.phase, Phase::Tidied { .. }));
        let tidied = if live { vec![] } else { self.tidied_of(place) };
        if !tidied.is_empty() {
            let documents: Vec<HeldState> = tidied
                .iter()
                .filter_map(|id| self.store.read(id))
                .map(|read| read.state)
                .collect();
            let owing = self.owing();
            let mut pending: Vec<String> = vec![];
            for held in &documents {
                for recipient in held.pending_for(&owing) {
                    if !pending.contains(&recipient) {
                        pending.push(recipient);
                    }
                }
            }
            if !pending.is_empty() {
                return Answer::refused(format!(
                    "the tidied place {place} stays while its ends stand pending for {}: each \
                     confirms them by flume confirm --recipient <recipient> <key>…, or by flume \
                     inbox --recipient <recipient> --confirm naming the place, and the next \
                     settle removes it (62; weir I9)",
                    and_list(pending)
                ));
            }
            let removed = documents
                .iter()
                .filter(|held| self.remove_held(&held.place.id))
                .map(|held| held.place.id.clone())
                .collect();
            return Answer::Acted {
                act: Act::Drop,
                place: place.clone(),
                status: None,
                tidy: Some(Tidied {
                    removed,
                    ..Tidied::default()
                }),
            };
        }
        self.give_up(place, force, Act::Drop, Over::Dropped, made)
    }

    /// Declares the work of a place whose kind does not land complete
    /// (a-drop-or-a-done-makes-the-work-over).
    pub fn done(&self, place: &PlaceId, force: bool) -> Answer {
        if let Some(read) = self.store.read(place) {
            if read.state.place.kind.lands {
                return Answer::refused(format!(
                    "the place {place}'s kind lands, so it is never done; drop it instead"
                ));
            }
        }
        self.give_up(place, force, Act::Done, Over::Done, None)
    }

    fn give_up(
        &self,
        place: &PlaceId,
        force: bool,
        act: Act,
        over: Over,
        made: Option<&MemberMove>,
    ) -> Answer {
        let mut tidy = Tidied::default();
        tidy.add(self.settle_ending(place));
        let Some(read) = self.store.read(place) else {
            return Answer::Acted {
                act,
                place: place.clone(),
                status: None,
                tidy: Some(only(tidy, place)),
            };
        };
        if read.state.phase == Phase::Live {
            // A drop or a done refused before it acts commits nothing; one
            // it takes commits its end before its agent ends, and one the
            // store refuses ends no agent (a-drop-or-a-done-makes-the-work-over,
            // an-act-is-done-only-after-its-event-is-committed).
            if let Some(reason) = self
                .unread_start(&read.state)
                .or_else(|| self.not_quiet(place, force))
            {
                return Answer::refused(reason);
            }
            if let Err(why) = self.claim_move(place, made) {
                return Answer::refused(why);
            }
            if let Err(why) = self.commit_end(&read.state, over.word(), None) {
                return Answer::refused(why);
            }
            // The place's end is committed: the move is taken.
            if made.is_some() {
                self.update(place, |held| {
                    take_move(held, made);
                    Step::Write(())
                });
            }
            if let Err(reason) = self.end_agent(place, force) {
                return Answer::refused(reason);
            }
            self.over(place, over);
        }
        tidy.add(self.settle_place(place));
        Answer::Acted {
            act,
            place: place.clone(),
            status: self
                .store
                .read(place)
                .map(|read| self.place_status(&read.state)),
            tidy: Some(only(tidy, place)),
        }
    }

    /// Ends a conversation's agent once quiet, one not quiet only when
    /// forced, and the conversation then counts as delivered
    /// (a-conversation-ends-only-on-its-callers-finish). A conversation
    /// whose agent was lost, or that hibernates, has no agent to end, and
    /// waits on a retry or this finish. A conversation that proposes takes
    /// the step a delivered stage that proposes takes in place of this
    /// end: its agent hibernates, its session kept, and it waits on the
    /// person's round, whose end ends it; one that waits on its round
    /// already is refused, naming its origin
    /// (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
    pub fn finish(&self, place: &PlaceId, force: bool) -> Answer {
        self.settle_attended();
        let Some(read) = self.store.read(place) else {
            return Answer::refused(format!("no place {place} stands on this host"));
        };
        let held = read.state;
        let current = held.current.filter(|index| {
            let state = held.stages[*index].state;
            held.declared(*index).conversation
                && (state.running()
                    || state == StageState::Lost
                    || state == StageState::Hibernating)
        });
        let Some(index) = current else {
            return Answer::refused(format!("the place {place} runs no conversation"));
        };
        let Some(start) = held.stages[index].start.clone() else {
            return Answer::refused(format!("the place {place}'s conversation has no agent"));
        };
        let proposes = held.declared(index).proposes();
        if proposes
            && start
                .hibernated
                .as_ref()
                .is_some_and(|hibernated| hibernated.why == HibernatedBy::Round)
        {
            return Answer::refused(format!(
                "the place {place}'s conversation {} waits on the person's round on {}, whose end ends it",
                held.stages[index].name,
                held.place.claims_origin.as_deref().unwrap_or("its origin")
            ));
        }
        let reading = (!start.exited()).then(|| self.read_agent(place, &start));
        let running = reading
            .as_ref()
            .is_some_and(|reading| reading.state != AgentState::Stopped);
        if let Some(reading) = reading.filter(|reading| reading.state != AgentState::Stopped) {
            if !reading.quiet() && !force {
                return Answer::refused(format!(
                    "the agent {} is not quiet; ask again forced to finish it",
                    start.identity
                ));
            }
            if !proposes {
                if let Closed::Refused { reason } = self.agent_on(&start).close() {
                    self.failed_end(place, &start.identity, &reason);
                    return Answer::refused(format!(
                        "the agent {} did not end: {reason}",
                        start.identity
                    ));
                }
            }
        }
        if proposes {
            self.wait_on_round(place, index, &start, running);
            let waits = self.store.read(place).is_some_and(|read| {
                read.state.stages[index]
                    .start
                    .as_ref()
                    .is_some_and(|start| {
                        start.hibernated.is_some()
                            && self.observe(place, start, crate::Look::Life).exited()
                    })
            });
            if !waits {
                return Answer::refused(format!(
                    "the agent {} did not end, so the conversation waits on no round yet",
                    start.identity
                ));
            }
            self.settle_place(place);
            return self.acted(Act::Finish, place);
        }
        let head = self
            .history
            .head(&held.place.repository, &held.place.branch)
            .unwrap_or_else(|| held.place.base_revision.clone());
        self.ended(place, &start.identity, StageState::Finished, head, None);
        self.settle_place(place);
        self.acted(Act::Finish, place)
    }

    /// Answers the decision standing at `region` of a statechart place
    /// with `answer`, given by `by`: taken by compare-and-set only while a
    /// decision stands there and no answer given it is unapplied, recorded
    /// as `<region>#<n>` with who gave it and when, and given to the tick
    /// of the next settle, which applies it once
    /// (every-act-of-flume-is-safe-to-repeat).
    /// Refused naming the region where no decision stands there, with the
    /// regions where one does, and naming the answer taken, who gave it and
    /// when, where one is not yet applied. The answer is a retry of the
    /// entry the decision offers: before it is recorded, each agent that
    /// runs in the place is ended, as a stop with no force ends one, and
    /// the answer is refused, recording nothing, naming an agent that is
    /// not quiet and the forced stop that ends it
    /// (a-retry-runs-the-stage-it-names-afresh-with-its-words,
    /// a-stop-ends-the-agent-and-nothing-else).
    pub fn answer_decision(&self, place: &PlaceId, region: &str, answer: &str, by: &str) -> Answer {
        self.answer_decision_made(place, region, answer, by, None)
    }

    /// An answer to a decision, as [`Engine::answer_decision`] takes one,
    /// that runs the member's move `made`: taken only while its question
    /// takes it, read in the write that records the answer, and recorded
    /// done in that write
    /// (flume-host-does-a-members-move-once-while-its-question-takes-it).
    pub(crate) fn answer_decision_made(
        &self,
        place: &PlaceId,
        region: &str,
        answer: &str,
        by: &str,
        made: Option<&MemberMove>,
    ) -> Answer {
        self.settle_attended();
        let now = self.host.now();
        // The answer runs the entry the decision offers, so each agent that
        // runs in the place is ended first, once the decision stands to
        // take the answer and the member's move is claimed.
        let ends = self.store.read(place).is_some_and(|read| {
            let held = read.state;
            held.phase == Phase::Live
                && held.live_start().is_some()
                && crate::chart::decision_at(&held, region).is_some()
                && held
                    .chart
                    .as_ref()
                    .is_some_and(|chart| crate::chart::unapplied(chart, region).is_none())
        });
        if ends {
            if let Err(why) = self.claim_move(place, made) {
                return Answer::refused(why);
            }
            if let Err(reason) = self.end_each_agent(
                place,
                |_, _| false,
                false,
                &format!(
                    "an answer to a decision ends each agent of the place first, as a stop does: end it with flume stop {place} --force, then answer"
                ),
            ) {
                return Answer::refused(reason);
            }
        }
        let refused = self.update(place, |held| {
            if held.phase != Phase::Live {
                return Step::Keep(Some(format!("the work of the place {place} is over")));
            }
            if let Err(why) = record_move(held, made) {
                return Step::Keep(Some(why));
            }
            take_move(held, made);
            if held.chart.is_none() {
                return Step::Keep(Some(format!(
                    "the place {place}'s kind is no statechart kind, so it has no decision"
                )));
            }
            if crate::chart::decision_at(held, region).is_none() {
                let standing: Vec<String> = held
                    .chart
                    .iter()
                    .flat_map(|chart| &chart.decisions)
                    .map(|decision| decision.region.clone())
                    .collect();
                return Step::Keep(Some(format!(
                    "the region {region} of the place {place} carries no decision standing; {}",
                    if standing.is_empty() {
                        "none stands".to_string()
                    } else {
                        format!("one stands at {}", and_list(standing))
                    }
                )));
            }
            let Some(chart) = held.chart.as_mut() else {
                return Step::Keep(None);
            };
            if let Some(taken) = crate::chart::unapplied(chart, region) {
                return Step::Keep(Some(format!(
                    "the decision at {region} of the place {place} was answered {} by {} at {}, and the next settle applies it; an answer is taken once",
                    taken.answer, taken.by, taken.at
                )));
            }
            let n = 1 + chart
                .answers
                .iter()
                .filter(|given| given.region == region)
                .count();
            chart.answers.push(AnswerGiven {
                id: format!("{region}#{n}"),
                region: region.to_string(),
                answer: answer.to_string(),
                by: by.to_string(),
                at: now,
            });
            Step::Write(None)
        });
        match refused {
            None => Answer::refused(format!("no place {place} stands on this host")),
            Some(Some(reason)) => Answer::refused(reason),
            Some(None) => self.acted(Act::Decide, place),
        }
    }

    /// Hands the agent of the place's current stage `words` as a prompt,
    /// once it said it started and waits; the words are received or sent
    /// once more. It is refused with nothing typed when the place has no
    /// live agent, its agent is asking, or the words are not delivered
    /// within the bound (a-message-reaches-a-waiting-agent-or-nothing-at-all).
    /// A message to a place whose stage ended short needing an answer is
    /// that answer while its agent is kept open for it, and carries the
    /// stage on in its session. Once the agent is not kept open, the
    /// message is refused, naming the retry that answers it; but when the
    /// agent hibernated, the answer resumes its session. A message to a
    /// place whose stage hibernates resumes it with the message's words. It
    /// names no key and no one who gives it: [`Engine::message_answering`]
    /// with neither.
    pub fn message(&self, place: &PlaceId, words: &str, bound: Option<Seconds>) -> Answer {
        self.message_answering(place, words, bound, &Answering::default())
    }

    /// A message, as [`Engine::message`] takes one, whose words, where they
    /// answer the agent kept open, record who gave them and the key they
    /// named, none where they named none, on the stop-short they answer.
    /// One naming a key is taken only while the place waits on the
    /// stop-short the key names, and is otherwise refused with nothing
    /// typed, naming the answer that stop-short took, who gave it and
    /// when, or the move the place waits on now.
    pub fn message_answering(
        &self,
        place: &PlaceId,
        words: &str,
        bound: Option<Seconds>,
        answering: &Answering,
    ) -> Answer {
        self.settle_acting(place);
        let Some(read) = self.store.read(place) else {
            return Answer::refused(format!("no place {place} stands on this host"));
        };
        if let Some(key) = &answering.key {
            let on_branch = self.on_branch_count(&read.state);
            if let Err(reason) = keyed(&read.state, on_branch, place, key, None, true) {
                return Answer::refused(reason);
            }
        }
        if let Some(stage) = waits_on_answer(&read.state) {
            return match (
                self.kept_open(&read.state),
                hibernated_waiting(&read.state),
            ) {
                (Some(kept), _) => self.answer(place, &kept, words, Act::Message, bound, answering),
                (None, Some(index)) => {
                    self.answer_hibernated(place, index, words, Act::Message, answering)
                }
                (None, None) => Answer::refused(format!(
                    "the stage {stage} of {place} waits on an answer and its agent is no longer kept open; give the answer as a retry: flume retry {place} --words <answer>"
                )),
            };
        }
        // A message to a hibernating stage resumes it, its words the resumed
        // agent's prompt (a-resume-goes-on-with-the-hibernating-stages-own-session).
        if let Some(index) = hibernating(&read.state) {
            return self.message_hibernating(place, index, words);
        }
        let Some((_, start)) = read.state.live_start() else {
            // An agent whose exit a settle wrote is named with it.
            let exited = read
                .state
                .current
                .and_then(|index| read.state.stages[index].start.as_ref())
                .and_then(|start| {
                    let observed = start.observed.as_ref()?;
                    let exit = observed.observation.exit()?;
                    Some(format!(": its agent {} {}", start.identity, exit.words()))
                })
                .unwrap_or_default();
            return Answer::refused(format!("the place {place} has no live agent{exited}"));
        };
        // An agent whose exit its watch heard takes no message, whether or
        // not a settle wrote it yet (one-observation-says-whether-a-starts-agent-lives).
        if let Some(exit) = self.observe(place, start, crate::Look::Life).exit() {
            return Answer::refused(format!(
                "the agent {} {}; nothing was typed",
                start.identity,
                exit.words()
            ));
        }
        match self.hand(place, start, words, bound, answering.by.as_deref()) {
            Ok(_) => self.acted(Act::Message, place),
            Err(reason) => Answer::refused(reason),
        }
    }

    /// Hands the agent of `start` `words` as a prompt, as a message hands
    /// them: once it said it started, waits and asks nothing, within the
    /// bound, ten minutes where none is given, its input cleared by the
    /// terminal's send, and read received within 60 seconds of each
    /// sending or sent once more. It answers when the words were last sent
    /// and read received, or the message's words saying why nothing more
    /// was typed (flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt).
    /// The start is marked handing, in one write before the agent is read,
    /// until the bound and the readings of its receipt pass. The mark is
    /// cleared once the hand ends, whatever it came to. So no settle
    /// hibernates the agent, and no caller's hibernate is taken unforced,
    /// while the mark stands.
    pub(crate) fn hand(
        &self,
        place: &PlaceId,
        start: &StartHeld,
        words: &str,
        bound: Option<Seconds>,
        by: Option<&str>,
    ) -> Result<Handed, String> {
        let identity = &start.identity;
        let Some(agent) = self.agent(&start.program) else {
            return Err(format!(
                "no agent profile runs the program {}",
                start.program
            ));
        };
        let folder = self.store.folder(place);
        let deadline = self.host.now() + bound.unwrap_or(MESSAGE_BOUND);
        let _handing = Handing::mark(self, place, identity, deadline + 2 * RECEIVED_WITHIN);
        if agent.deliver() == Offered::Offered {
            return self.hand_by_take(place, start, agent.as_ref(), words, deadline, by);
        }
        loop {
            let state = self.state_of(Some(agent.as_ref()), place, start);
            let asking = self.read_asking(agent.as_ref(), &folder, start);
            if state == AgentState::Asking || asking == Reading::Yes {
                return Err(format!(
                    "the agent {identity} is asking a person; nothing was typed"
                ));
            }
            if state == AgentState::Stopped {
                return Err(format!(
                    "the agent {identity} is not live; nothing was typed"
                ));
            }
            if state == AgentState::Waiting
                && asking == Reading::No
                && self.started(agent.as_ref(), place, start) == Reading::Yes
            {
                break;
            }
            if self.host.now() >= deadline {
                return Err(format!(
                    "the agent {identity} did not wait for input within the bound; nothing was typed"
                ));
            }
            self.host.sleep(POLL);
        }
        // A profile that does not build received has the words sent by the
        // send that watches the turn they began, read received on the
        // terminal's word that it saw it, or where a reading within the 60
        // seconds reads the agent working or asking
        // (a-message-reaches-a-waiting-agent-or-nothing-at-all).
        let watched = !agent.parts().builds(Part::Received);
        let command = self.host.command();
        for _ in 0..2 {
            // A sending starts the agent's waiting afresh, and is marked on
            // this command's take of the stop-short's answer, where it
            // hands one, before a word is typed.
            let sent_at = self.host.now();
            self.update(place, |held| {
                if let Some(start) = start_under(held, identity) {
                    start.waiting_read = None;
                }
                mark_sent(held, identity, &command, sent_at);
                Step::Write(())
            });
            let answer = if watched {
                match self
                    .agent_on(start)
                    .send_watching(words, std::time::Duration::from_secs(RECEIVED_WITHIN))
                {
                    SentWatching::Began => {
                        return Ok(Handed {
                            sent_at,
                            received_at: self.host.now(),
                        })
                    }
                    SentWatching::NotSeen { .. } => Sent::Sent,
                    SentWatching::Refused { reason } => Sent::Refused { reason },
                }
            } else {
                self.agent_on(start).send(words)
            };
            if let Sent::Refused { reason } = answer {
                return Err(format!("the terminal did not send the words: {reason}"));
            }
            let sent_at = if watched { sent_at } else { self.host.now() };
            loop {
                let received = if watched {
                    matches!(
                        self.state_of(Some(agent.as_ref()), place, start),
                        AgentState::Working | AgentState::Asking
                    )
                } else {
                    matches!(
                        agent.received(&folder, identity, words),
                        Received::Received { .. }
                    )
                };
                if received {
                    return Ok(Handed {
                        sent_at,
                        received_at: self.host.now(),
                    });
                }
                let waited = self.host.now().saturating_sub(sent_at);
                if waited >= RECEIVED_WITHIN {
                    break;
                }
                self.host.sleep(POLL.min(RECEIVED_WITHIN - waited));
            }
        }
        Err(format!("the agent {identity} did not receive the words"))
    }

    /// A stop of the place's hibernating stage: no agent to end, its
    /// hibernation over and the stage stopped, or, where it waits on its
    /// answer and its agent's close reads hibernated, its close read
    /// stopped, in one write; true when it was written.
    fn stop_hibernated(&self, place: &PlaceId) -> bool {
        self.update(place, |held| {
            if let Some(index) = hibernating(held) {
                let stage = &mut held.stages[index];
                stage.state = StageState::Stopped;
                if let Some(start) = stage.start.as_mut() {
                    start.hibernated = None;
                }
                return Step::Write(true);
            }
            let Some(index) = held.current.filter(|_| held.phase == Phase::Live) else {
                return Step::Keep(false);
            };
            let stage = &mut held.stages[index];
            if stage.state != StageState::EndedShort {
                return Step::Keep(false);
            }
            match stage.end.as_mut().and_then(|end| end.closed.as_mut()) {
                Some(closed) if closed.by == ClosedBy::Hibernated => {
                    closed.by = ClosedBy::Stopped;
                    if let Some(start) = stage.start.as_mut() {
                        start.hibernated = None;
                    }
                    Step::Write(true)
                }
                _ => Step::Keep(false),
            }
        })
        .unwrap_or(false)
    }

    /// Hands the agent of `start`, whose profile offers deliver, `words`
    /// by its take, nothing sent through the terminal: refused with nothing
    /// typed while it asks or is not live; otherwise the message written
    /// on the start and the held state followed until `deadline`. Once
    /// taken, it is read received within 60 seconds of the take, or put
    /// back untaken once for one more take and refused after a second;
    /// where the bound passes untaken, it is taken back by compare-and-set
    /// and refused with nothing typed, one taken meanwhile read as any
    /// taken is. A message read received leaves the start
    /// (a-message-reaches-a-waiting-agent-or-nothing-at-all).
    fn hand_by_take(
        &self,
        place: &PlaceId,
        start: &StartHeld,
        agent: &dyn Agent,
        words: &str,
        deadline: Seconds,
        by: Option<&str>,
    ) -> Result<Handed, String> {
        let identity = &start.identity;
        let folder = self.store.folder(place);
        let state = self.state_of(Some(agent), place, start);
        if state == AgentState::Asking || self.read_asking(agent, &folder, start) == Reading::Yes {
            return Err(format!(
                "the agent {identity} is asking a person; nothing was typed"
            ));
        }
        if state == AgentState::Stopped {
            return Err(format!(
                "the agent {identity} is not live; nothing was typed"
            ));
        }
        let at = self.host.now();
        let command = self.host.command();
        let message = MessageHeld {
            words: words.to_string(),
            at,
            by: by.map(str::to_string),
            taken_at: None,
        };
        let mine = |held: &mut HeldState| -> Option<(usize, usize)> {
            let index = held.index_of(identity)?;
            let start = held.stages[index].start.as_ref()?;
            let at = start
                .messages
                .iter()
                .position(|held| held.words == message.words && held.at == message.at)?;
            Some((index, at))
        };
        let written = self
            .update(place, |held| {
                let Some(start) = held
                    .index_of(identity)
                    .and_then(|index| held.stages[index].start.as_mut())
                    .filter(|start| !start.exited())
                else {
                    return Step::Keep(false);
                };
                start.messages.push(message.clone());
                mark_sent(held, identity, &command, at);
                Step::Write(true)
            })
            .unwrap_or(false);
        if !written {
            return Err(format!(
                "the agent {identity} is not live; nothing was typed"
            ));
        }
        // Takes the message back off the start, untaken where `untaken`.
        let take_back = |untaken: bool| -> bool {
            self.update(place, |held| {
                let Some((index, at)) = mine(held) else {
                    return Step::Keep(false);
                };
                let start = held.stages[index].start.as_mut().expect("a start");
                if untaken && start.messages[at].taken_at.is_some() {
                    return Step::Keep(false);
                }
                start.messages.remove(at);
                Step::Write(true)
            })
            .unwrap_or(false)
        };
        let mut takes = 0;
        loop {
            let taken = self.store.read(place).and_then(|read| {
                let mut held = read.state;
                let (index, at) = mine(&mut held)?;
                held.stages[index].start.as_ref()?.messages[at].taken_at
            });
            if let Some(taken_at) = taken {
                takes += 1;
                loop {
                    if let Received::Received { .. } = agent.received(&folder, identity, words) {
                        take_back(false);
                        return Ok(Handed {
                            sent_at: taken_at,
                            received_at: self.host.now(),
                        });
                    }
                    let waited = self.host.now().saturating_sub(taken_at);
                    if waited >= RECEIVED_WITHIN {
                        break;
                    }
                    self.host.sleep(POLL.min(RECEIVED_WITHIN - waited));
                }
                if takes >= 2 {
                    take_back(false);
                    return Err(format!(
                        "the agent {identity} did not receive the words, taken twice"
                    ));
                }
                // Put back untaken, once, for one more take, as a prompt
                // not received is sent once more.
                self.update(place, |held| {
                    let Some((index, at)) = mine(held) else {
                        return Step::Keep(());
                    };
                    held.stages[index].start.as_mut().expect("a start").messages[at].taken_at =
                        None;
                    Step::Write(())
                });
                continue;
            }
            if self.host.now() >= deadline {
                if take_back(true) {
                    return Err(format!(
                        "the agent {identity} did not take the words within the bound; nothing was typed"
                    ));
                }
                let stands = self.store.read(place).is_some_and(|read| {
                    let mut held = read.state;
                    mine(&mut held).is_some()
                });
                if !stands {
                    return Err(format!(
                        "the agent {identity} is not live; nothing was typed"
                    ));
                }
                // Taken meanwhile: read as any taken is.
                continue;
            }
            self.host.sleep(POLL);
        }
    }

    /// The answer to a retry of the submission, from what became of it:
    /// `made`, how its submit was answered, and the place as the settle
    /// after it left it, `submits` its count before. Done where the merge
    /// queue took it, gave its entry back or holds it landed; refused with
    /// the words where the merge queue refused it or it was not made; and
    /// where no answer came and the place does not show it, refused as not
    /// known yet
    /// (flume-confirms-an-outcome-only-once-it-acted-on-it).
    fn submit_answered(&self, place: &PlaceId, submits: u32, made: Result<(), NotMade>) -> Answer {
        let after = self.store.read(place).map(|read| read.state);
        let refused = after.as_ref().and_then(crate::submit::refusal);
        // A place gone or over by now had its work landed.
        let shown = after
            .as_ref()
            .is_none_or(|held| held.phase != Phase::Live || held.submission.submits > submits);
        match (made, refused) {
            (Ok(()), Some(words)) => Answer::refused(words),
            (Ok(()), None) => self.acted(Act::Retry, place),
            (Err(_), None) if shown => self.acted(Act::Retry, place),
            (Err(NotMade::Refused(words)), _) => Answer::refused(words),
            (Err(NotMade::Unanswered(words)), _) => Answer::refused(format!(
                "whether the submission of the place {place} was made is not known yet, read `flume status {place}`: {words}"
            )),
        }
    }

    /// The answer to an act taken: the place's status as it then stands.
    pub(crate) fn acted(&self, act: Act, place: &PlaceId) -> Answer {
        Answer::Acted {
            act,
            place: place.clone(),
            status: self
                .store
                .read(place)
                .map(|read| self.place_status(&read.state)),
            tidy: None,
        }
    }
}

/// A start's mark that a message is being handed to its agent, written
/// when made and cleared when dropped, where it still stands as written.
/// While it stands, no settle hibernates the agent.
struct Handing<'a> {
    engine: &'a Engine,
    place: PlaceId,
    identity: Identity,
    until: Seconds,
}

impl<'a> Handing<'a> {
    fn mark(engine: &'a Engine, place: &PlaceId, identity: &Identity, until: Seconds) -> Self {
        engine.update(place, |held| match start_under(held, identity) {
            Some(start) => {
                start.handing = Some(until);
                Step::Write(())
            }
            None => Step::Keep(()),
        });
        Handing {
            engine,
            place: place.clone(),
            identity: identity.clone(),
            until,
        }
    }
}

impl Drop for Handing<'_> {
    fn drop(&mut self) {
        let until = self.until;
        self.engine.update(&self.place, |held| {
            match start_under(held, &self.identity) {
                Some(start) if start.handing == Some(until) => {
                    start.handing = None;
                    Step::Write(())
                }
                _ => Step::Keep(()),
            }
        });
    }
}

/// The start under `identity` in `held`, where a stage holds it.
fn start_under<'a>(held: &'a mut HeldState, identity: &Identity) -> Option<&'a mut StartHeld> {
    let index = held.index_of(identity)?;
    held.stages[index].start.as_mut()
}

/// What the stage keeps of a retry with `words` until an agent has read it:
/// the question its last agent stopped with, where the stage ended short,
/// else the one no agent has read an answer to yet; and the retry's words,
/// else those of an earlier retry that no agent read. None where there is
/// neither (a-retry-runs-the-stage-it-names-afresh-with-its-words).
pub(crate) fn untaken_after(stage: &StageHeld, words: Option<String>) -> Option<Untaken> {
    let kept = stage.untaken.clone().unwrap_or_default();
    let question = match stage.state {
        StageState::EndedShort => stage.end.as_ref().and_then(|end| end.words.clone()),
        _ => kept.question,
    };
    let untaken = Untaken {
        question,
        words: words.or(kept.words),
    };
    (untaken != Untaken::default()).then_some(untaken)
}

/// The words a fresh agent is given of a retry: the question, then the
/// retry's words as the answer.
pub(crate) fn asked_of(untaken: &Untaken) -> Option<String> {
    match (&untaken.question, &untaken.words) {
        (Some(question), Some(answer)) => Some(asked(question, answer)),
        (Some(question), None) => Some(format!("The question: {question}")),
        (None, words) => words.clone(),
    }
}

/// What the stage keeps of a retry that no agent has read, as a fresh agent
/// is given it.
pub(crate) fn untaken_words(stage: &StageHeld) -> Option<String> {
    stage.untaken.as_ref().and_then(asked_of)
}

/// Why words can reach no fresh agent of the stage at `index`, where its
/// prompt asks for none; none where it asks for them.
pub(crate) fn takes_no_words(held: &HeldState, index: usize) -> Option<String> {
    let stage = held.declared(index);
    (!crate::prompt::asks(&stage.prompt, PromptPart::Words)).then(|| {
        format!(
            "the prompt of the stage {} takes no words, so its agent would read none: retry it with none",
            held.stages[index].name
        )
    })
}

/// What the start of the stage `name` a retry asked came to: made, or why
/// not.
pub(crate) fn came_to(start: Start, place: &PlaceId, name: &str) -> Result<(), String> {
    match start {
        Start::Opened(_) | Start::Held(_) | Start::NeverBegun(_) | Start::WaitingForRoom => Ok(()),
        Start::Refused(part) => Err(format!(
            "the stage {name}'s prompt asks for {}, which has nothing to fill it",
            part.name()
        )),
        Start::NotOpened(reason) => Err(format!("the terminal did not open the agent: {reason}")),
        Start::Holds(reason)
        | Start::Unanswered(reason)
        | Start::Unrecorded(reason)
        | Start::Lapsed(reason)
        | Start::Over(reason)
        | Start::Unresolved(reason) => Err(reason),
        Start::NoPlace => Err(format!("no place {place} stands on this host")),
    }
}

/// The key of the stop-short the place waits on its caller's answer to,
/// as its current stage's start records it; none where it waits on none.
pub(crate) fn waited_key(held: &HeldState) -> Option<EndKey> {
    let name = waits_on_answer(held)?;
    let start = held.stages[answer_index(held)?].start.as_ref()?;
    Some(EndKey::Stage {
        stage: name.to_string(),
        start: start.n,
        state: StageState::EndedShort,
        answered: start.answered,
    })
}

/// Whether an answer naming `key` is taken: only while the place waits on
/// the stop-short `key` names and no answer was recorded on it, where the
/// answer names a stage or the submission, `stage`, that stop-short's, and
/// where it gives words; otherwise why not, naming the answer that
/// stop-short took, who gave it and when, or the move the place waits on
/// now.
fn keyed(
    held: &HeldState,
    on_branch: Option<usize>,
    place: &PlaceId,
    key: &EndKey,
    stage: Option<&str>,
    words: bool,
) -> Result<(), String> {
    let taken = held
        .ends
        .iter()
        .find(|end| end.of.end_key() == *key)
        .and_then(|end| end.answer.as_ref());
    if taken.is_some() || waited_key(held).as_ref() != Some(key) {
        let now = match waiting_on(held, on_branch) {
            Some(waiting) => format!("it waits on {} now", waiting.move_words()),
            None => "it waits on no move of its caller's now".to_string(),
        };
        return Err(match taken {
            Some(answer) => format!(
                "the stop-short {key} of the place {place} was answered by {} at {}: {}; an answer is taken once, and {now}",
                answer
                    .by
                    .as_deref()
                    .unwrap_or("a caller that named no recipient"),
                answer.at,
                answer.words
            ),
            None => format!("the place {place} waits on no answer to the stop-short {key}: {now}"),
        });
    }
    let EndKey::Stage { stage: asked, .. } = key else {
        unreachable!("the stop-short a place waits on is a stage's end");
    };
    if let Some(stage) = stage.filter(|stage| stage != asked) {
        return Err(format!(
            "the stop-short {key} of the place {place} is {asked}'s, and the retry names {stage}: retry {asked} with its answer"
        ));
    }
    if !words {
        return Err(format!(
            "an answer to the stop-short {key} of the place {place} gives its words: retry with --words <answer>"
        ));
    }
    Ok(())
}

/// How long past the hand's own bound a claim on a stop-short's answer
/// holds, the two sendings' reading of receipt among it, before a later
/// answer may take the stop-short.
const CLAIM_PAST_HAND: Seconds = 5 * 60;

/// A claim on the answer to a stop-short, its take, taken by
/// compare-and-set on its end before the answer's words are typed or a
/// fresh agent is started to carry them; let go when dropped where the
/// answer was not recorded and the take stands as this command wrote it,
/// its sendings marked on it or not, which clears it. So two answers at
/// once never both take a stop-short. A command ended before it dropped
/// one leaves its take for the next settle or answer on its host
/// ([`Engine::settle_takes`]).
pub(crate) struct Claimed<'a> {
    engine: &'a Engine,
    place: PlaceId,
    key: EndKey,
    claim: AnswerClaim,
}

impl Claimed<'_> {
    /// The ask the answer makes, as its take holds it; none for an answer
    /// a fresh agent carries.
    pub(crate) fn ask(&self) -> Option<&Ask> {
        self.claim.ask.as_ref()
    }
}

impl Drop for Claimed<'_> {
    fn drop(&mut self) {
        let Claimed {
            engine,
            place,
            key,
            claim,
        } = self;
        engine.update(place, |held| {
            match held.ends.iter_mut().find(|end| {
                end.of.end_key() == *key
                    && end
                        .claim
                        .as_ref()
                        .is_some_and(|held| same_take(held, claim))
            }) {
                Some(end) => {
                    end.claim = None;
                    Step::Write(())
                }
                None => Step::Keep(()),
            }
        });
    }
}

/// What an answer takes its stop-short with: its words, the act they
/// come by, whether they are handed to the session of the agent kept
/// open, rather than carried by a fresh agent or a resume, and whether
/// they make an ask, as an answer handed to the agent kept open or one
/// that resumes a hibernated stage does, and one a fresh agent carries
/// does not (a-deliverable-counts-only-when-made-since-its-stages-last-ask).
pub(crate) struct Taking<'a> {
    pub words: &'a str,
    pub act: Act,
    pub handed: bool,
    pub asks: bool,
}

impl Engine {
    /// Claims the answer to the stop-short `key`, the one the place waits
    /// on, for the answer `answering` gives with what `taking` names, held
    /// for `bound` and [`CLAIM_PAST_HAND`] past it, in one write taken only
    /// while the stop-short is unanswered and no other answer's take holds;
    /// refused otherwise, as [`keyed`] refuses, or naming the answer being
    /// taken, who gives it, since when and when its take lapses, with
    /// nothing typed. The take names this host and this command, and the
    /// answer's words, before any word is typed, and, for an answer that
    /// `taking` says asks, the ask it makes, read before that write; a take
    /// whose command ended on this host, or that lapsed, is settled first
    /// ([`Engine::settle_takes`]). So a stop-short takes one answer
    /// (a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open),
    /// and a commit its agent makes once it takes the answer counts
    /// (a-deliverable-counts-only-when-made-since-its-stages-last-ask).
    pub(crate) fn claim_answer(
        &self,
        place: &PlaceId,
        key: &EndKey,
        answering: &Answering,
        bound: Seconds,
        taking: &Taking,
    ) -> Result<Claimed<'_>, String> {
        self.settle_takes(place);
        let read = self.store.read(place);
        let ask = read.as_ref().filter(|_| taking.asks).and_then(|read| {
            let EndKey::Stage { stage, .. } = key else {
                return None;
            };
            let index = read
                .state
                .stages
                .iter()
                .position(|held| held.name == *stage)?;
            Some(self.ask_now(&read.state, index))
        });
        let now = self.host.now();
        let machine = self.host.machine();
        let claim = AnswerClaim {
            by: answering.by.clone(),
            key: answering.key.clone(),
            at: now,
            until: now + bound + CLAIM_PAST_HAND,
            host: (!machine.is_empty()).then_some(machine),
            process: Some(self.host.command()),
            words: Some(taking.words.to_string()),
            act: Some(taking.act),
            handed: taking.handed,
            sent: None,
            ask,
        };
        let on_branch = read.and_then(|read| self.on_branch_count(&read.state));
        let claimed = self.update(place, |held| {
            if let Err(reason) = keyed(held, on_branch, place, key, None, true) {
                return Step::Keep(Err(reason));
            }
            let Some(end) = held.ends.iter_mut().find(|end| end.of.end_key() == *key) else {
                return Step::Keep(Err(format!(
                    "the place {place} holds no stop-short {key}"
                )));
            };
            if let Some(other) = end.claim.as_ref().filter(|other| now < other.until) {
                return Step::Keep(Err(format!(
                    "an answer to the stop-short {key} of the place {place} is being taken, {}: an answer is taken once, and nothing was typed",
                    take_words(other)
                )));
            }
            end.claim = Some(claim.clone());
            Step::Write(Ok(()))
        });
        match claimed {
            Some(Ok(())) => Ok(Claimed {
                engine: self,
                place: place.clone(),
                key: key.clone(),
                claim,
            }),
            Some(Err(reason)) => Err(reason),
            None => Err(format!(
                "the place {place} moved under the answer to the stop-short {key}; nothing was typed"
            )),
        }
    }
}

/// A question a stop-short asked and its answer, as a retry's prompt and
/// an answer handed to a session give them.
pub(crate) fn asked(question: &str, answer: &str) -> String {
    format!("The question: {question}\n\nThe answer: {answer}")
}

/// Whether a retry of a conversation's stage carries its last start's
/// conversation as a lost one's: the stage reported lost, or its agent
/// kept open for its answer let go ended, or an agent the terminal brought
/// back bare left in its pane, either lost with its terminal or its host.
/// So does one that waits already to carry its last start's conversation
/// as a lost one's, its earlier retry's.
fn carries_lost(stage: &StageHeld) -> bool {
    match stage.state {
        StageState::Lost => true,
        StageState::WaitingForRoom => stage
            .room
            .as_ref()
            .and_then(|room| room.carry.as_ref())
            .zip(stage.start.as_ref())
            .is_some_and(|(carry, start)| {
                carry.cause == CarryCause::Lost && carry.start == start.identity
            }),
        StageState::EndedShort => stage
            .end
            .as_ref()
            .and_then(|end| end.closed)
            .is_some_and(|closed| closed.by == ClosedBy::AgentEnded || closed.left_in_pane),
        _ => false,
    }
}

/// Whether an agent the terminal brought back was left for a person in the
/// pane of the last start of `stage`, a conversation's that carries no lost
/// conversation: closed never begun, or not started again since, waiting
/// for room after an earlier retry, on hold, or reached no more. The
/// stage's end keeps it until its next start is made, so every retry before
/// that waits while the agent stands, not the first alone.
fn left_beside(stage: &StageHeld) -> bool {
    matches!(
        stage.state,
        StageState::NeverBegun
            | StageState::WaitingForRoom
            | StageState::WaitingOnReadiness
            | StageState::OnHold
            | StageState::NotReached
    ) && !carries_lost(stage)
        && stage.end.as_ref().is_some_and(|end| {
            end.left_in_pane || end.closed.is_some_and(|closed| closed.left_in_pane)
        })
}

/// What a tidy did for one place.
fn only(tidy: Tidied, place: &PlaceId) -> Tidied {
    Tidied {
        removed: tidy.removed.into_iter().filter(|id| id == place).collect(),
        kept: tidy
            .kept
            .into_iter()
            .filter(|kept| &kept.place == place)
            .collect(),
        branches_kept: tidy
            .branches_kept
            .into_iter()
            .filter(|kept| &kept.place == place)
            .collect(),
        not_over: vec![],
        terminal: tidy
            .terminal
            .into_iter()
            .filter(|tidied| &tidied.place == place)
            .collect(),
        worktree_claims_kept: tidy
            .worktree_claims_kept
            .into_iter()
            .filter(|kept| &kept.place == place)
            .collect(),
    }
}

/// Holds the move the place waits on its caller for with `words`, put by
/// `by`, for `bound` where given, in place of any hold on it before, lapsed
/// or not, the place no longer stalled; refused, naming the place, where it
/// waits on no move of its caller's, and naming the bound, where its words
/// hold more characters than a question's hold holds in flume's store
/// (each-wait-of-a-place-on-its-caller-is-one-question).
fn hold_waiting(
    held: &mut HeldState,
    on_branch: Option<usize>,
    place: &PlaceId,
    (words, by): (&str, Option<&str>),
    bound: Option<Seconds>,
    now: Seconds,
) -> Step<Option<String>> {
    let count = words.chars().count();
    if count > crate::drive::WORDS {
        return Step::Keep(Some(format!(
            "a hold's words hold at most {} characters, and these hold {count}",
            crate::drive::WORDS
        )));
    }
    if waiting_on(held, on_branch).is_none() {
        return Step::Keep(Some(format!(
            "the place {place} waits on no move of its caller's"
        )));
    }
    refresh_waiting(held, now, on_branch);
    held.holds.retain(|hold| hold.on != HoldOn::Waiting);
    held.holds.push(Hold {
        on: HoldOn::Waiting,
        words: Some(words.to_string()),
        since: now,
        bound,
        lapsed: None,
        by: by.map(str::to_string),
    });
    if let Some(waiting) = &mut held.waiting {
        waiting.stalled = false;
    }
    Step::Write(None)
}

/// The statechart stage, by its path, and its entry, whose session is the
/// stage at `index`; none for a simple kind's stage.
pub(crate) fn entry_at(held: &HeldState, index: usize) -> Option<(String, u32)> {
    held.stages[index]
        .session
        .as_ref()
        .map(|session| (session.stage.clone(), session.entry))
}

/// Ends each hold that kept the stage at `index`, in the write of the retry
/// that starts it: the hold on its name, and, where it is a statechart
/// kind's run on hold, the hold on its stage's path, so no later entry of
/// the stage waits on it. Each other run of the entry that only the path's
/// hold kept stays on hold by its own name, with that hold's words, since
/// and maker, which a retry naming it ends. A hold on the path that kept
/// nothing of the run stands
/// (a-stage-or-submission-on-hold-runs-only-on-a-retry-that-names-it).
fn end_holds(held: &mut HeldState, index: usize) {
    let name = held.stages[index].name.clone();
    let entry = entry_at(held, index).filter(|_| held.stages[index].state == StageState::OnHold);
    if let Some((path, _)) = &entry {
        let kept_it = |hold: &Hold| matches!(&hold.on, HoldOn::Stage { stage } if stage == path);
        if let Some(at) = held.holds.iter().position(kept_it) {
            let hold = held.holds.remove(at);
            let others: Vec<String> = (0..held.stages.len())
                .filter(|&other| {
                    other != index
                        && held.stages[other].state == StageState::OnHold
                        && entry_at(held, other) == entry
                        && held.hold_on(&held.stages[other].name).is_none()
                })
                .map(|other| held.stages[other].name.clone())
                .collect();
            held.holds.extend(others.into_iter().map(|stage| Hold {
                on: HoldOn::Stage { stage },
                ..hold.clone()
            }));
        }
    }
    held.holds
        .retain(|hold| !matches!(&hold.on, HoldOn::Stage { stage } if *stage == name));
}

/// Whether the stage at `index` is a command stage's session.
fn is_run(held: &HeldState, index: usize) -> bool {
    held.stages[index]
        .session
        .as_ref()
        .is_some_and(|session| !session.command.is_empty())
}

/// The newest session of the command stage at `path`, by its index; none
/// where `path` is no command stage's, or it has no session yet.
fn latest_run(held: &HeldState, path: &str) -> Option<usize> {
    (0..held.stages.len())
        .filter(|&index| is_run(held, index))
        .filter(|&index| {
            held.stages[index]
                .session
                .as_ref()
                .is_some_and(|session| session.stage == path)
        })
        .max_by_key(|&index| {
            held.stages[index]
                .session
                .as_ref()
                .map(|session| session.entry)
        })
}

impl Engine {
    /// A retry of the command stage's session at `index`. It is refused
    /// with `words`, naming the session as a command stage's, since a
    /// command takes no prompt
    /// (a-caller-stops-or-retries-a-command-with-no-force). Otherwise a run
    /// that works is ended with no force, and each agent of the place, as
    /// a stop ends one, one not quiet only when forced; the hold on the
    /// session or its stage is ended, and the session's next start runs
    /// its command again from the place's head, committing its own
    /// `StageStarted`
    /// (a-retry-runs-the-stage-it-names-afresh-with-its-words).
    fn retry_run(
        &self,
        place: &PlaceId,
        index: usize,
        words: Option<&str>,
        force: bool,
        answering: &Answering,
    ) -> Answer {
        let Some(read) = self.store.read(place) else {
            return Answer::refused(format!("no place {place} stands on this host"));
        };
        let held = read.state;
        let name = held.stages[index].name.clone();
        if words.is_some() {
            return Answer::refused(format!(
                "{name} is a command stage's session, whose command takes no words: retry it with none (224)"
            ));
        }
        if let Err(reason) = self.end_each_agent(
            place,
            |_, _| false,
            force,
            "a retry ends each agent of the place before it runs its stage, as a stop does: ask again forced to end it",
        ) {
            return Answer::refused(reason);
        }
        self.update(place, |held| {
            take_move(held, answering.made.as_ref());
            end_holds(held, index);
            held.holds.retain(|hold| hold.on != HoldOn::Waiting);
            Step::Write(())
        });
        match self.start_stage(place, index, None) {
            Start::Opened(_) | Start::Held(_) | Start::NeverBegun(_) | Start::WaitingForRoom => {
                self.settle_place(place);
                self.acted(Act::Retry, place)
            }
            Start::NotOpened(reason) => {
                Answer::refused(format!("the terminal did not run {name}: {reason}"))
            }
            Start::Unanswered(words) => Answer::refused(words),
            Start::Holds(words) => Answer::refused(words),
            Start::Refused(part) => Answer::refused(format!(
                "{name} asks for {}, which has nothing to fill it",
                part.name()
            )),
            Start::Unrecorded(reason)
            | Start::Unresolved(reason)
            | Start::Lapsed(reason)
            | Start::Over(reason) => Answer::refused(reason),
            Start::NoPlace => Answer::refused(format!("no place {place} stands on this host")),
        }
    }
}

/// The live start of the stage at `at` of a statechart place, a
/// session's; else the place's live start, a simple kind's place's one.
fn live_at(held: &HeldState, at: Option<usize>) -> Option<(usize, &StartHeld)> {
    match (held.chart.is_some(), at) {
        (true, Some(at)) => held.stages[at]
            .start
            .as_ref()
            .filter(|start| !start.exited())
            .map(|start| (at, start)),
        _ => held.live_start(),
    }
}
