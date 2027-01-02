//! The caller's acts on a place after its launch: retry, stop,
//! drop, done, finish and message; and the prompt a stage would be sent.
//! Each act ends an agent only through the terminal's close, and only
//! when the agent is quiet or the caller forced it. It answers an end that
//! the agent did not take as a failure
//! (flume-never-ends-an-agent-that-is-not-quiet-unless-forced). A retry
//! ends no agent whose stage it started or began under, so it never ends
//! a working session.

use crate::accounts::{Choice, Programs};
use crate::base::base_place;
use crate::context::{ContextUnread, ContextWanted, StartContext};
use crate::drafts::{BY_A_MEMBER, BY_ITS_CALLER};
use crate::drive::{held_questions, Asked, HeldQuestion};
use crate::ends::tidied_in;
use crate::hibernate::{
    asleep_asking, hibernated_waiting, hibernating, hibernation_claimed, resume_waits, still_asked,
    wakes_on, ResumeKept,
};
use crate::joined::SharedState;
use crate::launch::and_list;
use crate::machine::asks::merges::OverWith;
use crate::machine::asks::requests::{
    being_taken, AnswerClaimed, CallerAsked, ClaimLetGo, DecisionAnswered, HandingEnded,
    HandingMarked, HibernatedStopped, MoveTaken, RetryTaken, SessionStopped, StageFinished,
    WordsSent,
};
use crate::machine::asks::runs::{
    manual_at_the_end, owes_nothing_words, waits_for_word, Resuming, StageEnded, StartEnds,
    WordGiven,
};
use crate::open_sessions::{answer_index, waits_on_answer};
use crate::question_moves::MemberMove;
use crate::reading::{tree_at, Facts};
use crate::start::{headed, Start, Starts};
use crate::status::{merge_queue_by, waiting_on};
use crate::talk_round::{elaborates, talks};
use crate::{
    Act, Answer, Engine, PlaceLanded, SessionLeft, Tidied, ANSWER_BOUND, POLL, RECEIVED_WITHIN,
};
use flume_seams::*;
use std::time::{Duration, Instant};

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

/// What became of a submission that its caller asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Submitted {
    /// The merge queue has it, or holds it landed.
    Made,
    /// The merge queue refused it, in its words.
    Refused(String),
    /// Nothing was submitted, or the submit was not recorded, with why. The
    /// same ask later may do it.
    NotMade(String),
    /// Whether it was made is not known, with why.
    NotKnown(String),
}

/// The refusal of words for the submission of `place`, which runs no agent
/// to read them (a-retry-runs-the-stage-it-names-afresh-with-its-words).
fn no_reader(place: &PlaceId) -> String {
    format!(
        "the submission of the place {place} runs no agent, so nothing of it reads words: retry the stage that they are for, or the submission with none"
    )
}

/// The refusal of an ask whose submission of `place` may have been made,
/// for `why`.
fn not_known_yet(place: &PlaceId, why: &str) -> String {
    format!(
        "whether the submission of the place {place} was made is not known yet, read `flume status {place}`: {why}"
    )
}

/// What an answer names beside its words: the key of the stop-short it
/// answers, taken only while the place waits on that stop-short, and who
/// gives it, as the answering command's recipient names it; each none
/// where the caller names none. And the member's move that
/// the act runs, which the act claims in a write of its own before it
/// changes anything else; none for a command's act
/// (flume-host-does-a-members-move-once-while-its-question-takes-it). And
/// what it gives for each part of a question asked as a set, which its
/// words say as one text; none for an answer in one text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Answering {
    pub key: Option<EndKey>,
    pub by: Option<String>,
    pub made: Option<MemberMove>,
    pub answers: Option<Answers>,
    /// Whether the words answer nothing and ask back, `answers` then what
    /// the person had picked till then.
    pub asks_back: bool,
    /// The question that a retry names, by its key or its id in flume's
    /// store, where its key is no end's: that of a wait, a lost stage's among
    /// them. The retry is taken only while that question takes one, so a
    /// second one that names it starts nothing.
    pub question: Option<String>,
}

impl Answering {
    /// The act that a retry's words come by.
    fn act(&self) -> Act {
        match self.asks_back {
            true => Act::AskBack,
            false => Act::Retry,
        }
    }
}

/// A caller's stop of the agent it ends, asked for by `by`.
struct StopAsked {
    by: Option<String>,
}

/// The refusal of a stop of the place `id`, where no agent lives.
fn no_live_agent(id: &PlaceId) -> String {
    format!("the place {id} has no live agent")
}

/// What became of an agent or a run that an act ended.
#[derive(Default)]
struct AgentEnded {
    /// What ended, named as an agent or a run; none where none ran.
    what: Option<String>,
    /// The words of the store that refused a record of it, which say so.
    unrecorded: Option<String>,
}

impl Engine {
    /// The exact prompt the stage would be sent at its next start, and the
    /// standing prompt its agent would start with apart from it,
    /// rendered with nothing started, sent, settled or written. A stage
    /// whose layers name no program, on a pool, is filled with the profile
    /// of the program of the account a start would choose over one reading
    /// of the queue, else of the first account in the pool's order whose
    /// program can run it. The sources that its context asks are asked as a
    /// start asks them, and nothing is kept of what they give.
    pub fn prompt(&self, place: &PlaceId, stage: &str) -> Answer {
        let Some(read) = self.store.read(place) else {
            return Answer::refused(self.no_place(place));
        };
        let held = read.state;
        let Some(index) = held.stages.iter().position(|held| held.name == stage) else {
            return Answer::refused(format!("the place {place} has no stage {stage}"));
        };
        let identity = self.next_identity(&held, index);
        let declared = held.declared(index);
        let resolved = self.resolve(&held.place, declared, None);
        let agent = resolved.as_ref().ok().and_then(|resolved| {
            self.agent_on_pool(&held.place, declared, resolved)
                .or_else(|| self.agent_for(resolved, stage).ok())
        });
        let context = resolved
            .as_ref()
            .map_err(Clone::clone)
            .and_then(|resolved| {
                let sources = self.sources_of(&held.place.repository);
                ContextWanted::of(&held.place, declared, resolved, sources)
            })
            .map(|wanted| self.read_context(&wanted));
        let context = match context {
            Ok(Ok(context)) => context,
            Ok(Err(ContextUnread { source, why, .. })) => {
                return Answer::refused(format!(
                    "the stage {stage} starts with what {source} gives, which flume could not read: {why}"
                ))
            }
            // Its settings refuse its start, and its prompt is given all
            // the same.
            Err(_) => StartContext::default(),
        };
        let settings = resolved
            .map(|resolved| resolved.settings)
            .unwrap_or_default();
        let standing = context.standing(&held.place.kind, declared, &settings);
        let head = self
            .history
            .head(&held.place.repository, &held.place.branch)
            .unwrap_or_else(|| held.place.base_revision.clone());
        let group = self.group_at(&held, index, &head);
        let listed = self.may_name(&held);
        let kinds = self.kinds_named(&held);
        let tells = declared.proposes() || declared.talk();
        let by = tells.then(|| self.proposed_by(&held).ok()).flatten();
        match self.fill(
            &held,
            index,
            &identity,
            crate::start::fresh_words(
                &held.stages[index],
                untaken_words(&held.stages[index]).as_deref(),
            )
            .map(|words| crate::parted::given_words(&held, &words))
            .as_ref(),
            agent.as_deref(),
            group.as_ref().map(Option::as_ref),
            &listed,
            &kinds,
            None,
            by.as_ref(),
        ) {
            Ok(text) => {
                let takes =
                    |agent: &std::sync::Arc<dyn Agent>| agent.parts().builds(Part::Instructions);
                let takes = agent.as_ref().is_none_or(takes);
                Answer::Prompt {
                    place: place.clone(),
                    stage: stage.into(),
                    text: match &agent {
                        Some(agent) => headed(standing.as_ref(), agent.as_ref(), text).text,
                        None => text.text,
                    },
                    standing: standing.filter(|_| takes).map(|standing| standing.text),
                }
            }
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
        let chosen =
            self.choose_account(place, &stage.name, &Programs::of_pool(&runs), None, &queue);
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
    /// `asked`, the caller's stop, is committed before the agent is ended
    /// (an-act-is-done-only-after-its-event-is-committed), and refused where
    /// no agent lives.
    fn end_agent(
        &self,
        id: &PlaceId,
        force: bool,
        asked: Option<StopAsked>,
    ) -> Result<AgentEnded, String> {
        self.end_agent_at(id, None, force, asked)
    }

    /// Ends the live agent of the stage at `at` of a statechart place, a
    /// session's, as [`Engine::end_agent`] ends the place's; a simple
    /// kind's place's agent, whatever `at` names. Or why the agent or
    /// the run did not end.
    fn end_agent_at(
        &self,
        id: &PlaceId,
        at: Option<usize>,
        force: bool,
        asked: Option<StopAsked>,
    ) -> Result<AgentEnded, String> {
        // A caller's stop waits for the settle of the place that runs, reads
        // what it left and is recorded before the next one, which then reads
        // it. The close takes its time after that, with no settle held.
        let settling = asked.as_ref().and_then(|_| self.settling(id, true));
        let Some(read) = self.store.read(id) else {
            return Ok(AgentEnded::default());
        };
        let Some((index, start)) = live_at(&read.state, at) else {
            return match asked {
                Some(_) => Err(no_live_agent(id)),
                None => Ok(AgentEnded::default()),
            };
        };
        let identity = start.identity.clone();
        let stops = asked.is_some();
        // Whether a write from here on says that it ended: not where its
        // stage was over before, but that a stop is the end of a session let
        // go to hibernate, which that stop records next.
        let stage = &read.state.stages[index];
        let let_go = stage.end.as_ref().and_then(|end| end.closed);
        let says = match (stage.state, let_go) {
            (StageState::EndedShort, Some(closed)) => stops && closed.by == ClosedBy::Hibernated,
            (StageState::EndedShort, None) => true,
            (state, _) => state.running(),
        };
        let stop = asked.map(|asked| CallerAsk::Stop {
            stage: Some(index),
            by: asked.by,
            forced: force,
        });
        let record = move || {
            let recorded = match stop {
                Some(ask) => self.ask_or_why(id, CallerAsked { ask }).map(drop),
                None => Ok(()),
            };
            drop(settling);
            recorded
        };
        // A command's run is no agent: it is ended with no force, since it
        // has no quiet to wait for, and reads stopped
        // (a-caller-stops-or-retries-a-command-with-no-force).
        if start.command {
            record()?;
            let closed = self.close_agent(id, start).map_err(|reason| {
                did_not_end(&format!("the run {identity}"), &reason, id, stops)
            })?;
            let what = format!("the run {identity}");
            let ended = self.end_start_or_why(id, &identity, StartEnds::Stopped, None);
            return Ok(AgentEnded {
                unrecorded: unrecorded(&what, ended.err(), closed, says),
                what: Some(what),
            });
        }
        let reading = self.read_agent(id, start);
        let starting = (read.state.stages[index].state == StageState::Starting)
            .then(|| self.read_out(&read.state, start, true));
        let mut closed = None;
        let lives = reading.state != AgentState::Stopped;
        if lives && !self.quiet_or_bare(start, &reading) && !force {
            return Err(format!(
                "the agent {identity} is not quiet; ask again forced to end it"
            ));
        }
        // The ask is recorded also of an agent that exited before a settle
        // judged it, whose last words can still come: its caller's stop has
        // the last word over them.
        record()?;
        if lives {
            closed = self.close_agent(id, start).map_err(|reason| {
                did_not_end(&format!("the agent {identity}"), &reason, id, stops)
            })?;
        }
        // An agent kept open for its answer is let go by its caller's
        // stop, recorded as its close in the write that ends it, so its
        // exit reads as the stop's and never as its own end
        // (an-agent-that-needs-an-answer-is-kept-open-for-a-time).
        let stopped = self.ask_or_why(
            id,
            SessionStopped {
                identity: identity.clone(),
            },
        );
        let ended = self.end_start_or_why(id, &identity, StartEnds::StoppedByCaller, starting);
        let what = format!("the agent {identity}");
        Ok(AgentEnded {
            unrecorded: unrecorded(&what, stopped.and(ended).err(), closed, says),
            what: lives.then_some(what),
        })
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
        let what = format!("the agent {}", start.identity);
        match self.close_agent(id, start) {
            // No other write says that it ended.
            Ok(closed) => unrecorded(&what, None, closed, false).map_or(Ok(()), Err),
            Err(reason) => Err(format!("{what} did not end: {reason}")),
        }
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
    /// (flume-never-ends-an-agent-that-is-not-quiet-unless-forced). It names
    /// what it ended, none where nothing stood.
    fn end_left_behind(
        &self,
        id: &PlaceId,
        index: usize,
        force: bool,
    ) -> Result<Option<String>, String> {
        let Some(read) = self.store.read(id) else {
            return Ok(None);
        };
        let held = read.state;
        if talks(&held, index) {
            return Ok(None);
        }
        let stage = &held.stages[index];
        let Some(start) = stage.start.as_ref() else {
            return Ok(None);
        };
        if !self.observe(id, start, crate::Look::Life).exited() {
            return Ok(None);
        }
        let stood = self.stands(id, start) != AgentState::Stopped;
        self.end_left_in_pane(id, start, force).map_err(|reason| {
            format!(
                "a retry ends what stands in the pane of the stage {}'s last start before its next start, which is not the stage's agent, and {reason}",
                stage.name
            )
        })?;
        Ok(stood.then(|| format!("the agent {}", start.identity)))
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
    /// force (a-caller-stops-or-retries-a-command-with-no-force). It names
    /// each that it ended.
    pub(crate) fn end_each_agent(
        &self,
        id: &PlaceId,
        keeps: impl Fn(&HeldState, usize) -> bool,
        force: bool,
        then: &str,
    ) -> Result<Vec<String>, String> {
        let Some(read) = self.store.read(id) else {
            return Ok(vec![]);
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
        let mut ended = vec![];
        for at in ending {
            match self.end_agent_at(id, Some(at), force, None) {
                Ok(AgentEnded {
                    unrecorded: Some(why),
                    ..
                })
                | Err(why) => return Err(after_ends(&ended, why)),
                Ok(one) => ended.extend(one.what),
            }
        }
        Ok(ended)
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

    /// Asks back `words` on the question that the stage named `stage`, else
    /// the place's current stage, stopped short with, in place of an answer:
    /// the question ends with none under its id, with what the person had
    /// `picked` till then, and the words reach the agent as an answer's do,
    /// saying that nothing is answered and how it asks again. What the stage
    /// made counts from where it counted before. Refused where no agent asked
    /// anything, or where something picked is none of the question's
    /// (a-question-has-one-form-in-each-store-and-on-each-page).
    pub fn ask_back(
        &self,
        place: &PlaceId,
        stage: Option<&str>,
        words: &str,
        picked: Option<&Answers>,
        answering: &Answering,
    ) -> Answer {
        if words.trim().is_empty() {
            return Answer::refused(
                "asking back takes words, and these are only white space".to_string(),
            );
        }
        if let Some(refused) = picked.and_then(|picked| self.picked_secret(picked)) {
            return refused;
        }
        self.settle_acting(place);
        let Some(read) = self.store.read(place) else {
            return Answer::refused(self.no_place(place));
        };
        let held = read.state;
        let open = |asked: &HeldQuestion| match &asked.asked {
            Asked::StopShort { stage: of, .. } => {
                asked.facts.open() && stage.is_none_or(|stage| stage == of)
            }
            _ => false,
        };
        let asked = held_questions(&held).into_iter().rev().find(open);
        let takes = |asked: &HeldQuestion| asked.facts.moves.iter().any(|takes| takes == "ask");
        let asked = match asked {
            Some(asked) if takes(&asked) => asked,
            Some(asked) => {
                let key = asked.facts.key;
                let own = held.ends.iter().any(|end| match &end.of {
                    EndOf::Stage { end: of, .. } => {
                        of.is_flumes_own() && end.of.end_key().to_string() == key
                    }
                    _ => false,
                });
                return Answer::refused(match own {
                    true => format!("flume ended the stage of {key} short itself, so no agent asked anything that a person could ask back on: retry the stage, with words where it needs some"),
                    false => format!("the place {place} does not wait on the question {key} now, so it takes no asking back"),
                });
            }
            None => {
                let of = stage.map_or(String::new(), |stage| format!(" in its stage {stage}"));
                return Answer::refused(format!(
                    "no agent of the place {place} has a question open{of}, so there is nothing to ask back on"
                ));
            }
        };
        let picked = picked.filter(|picked| **picked != Answers::none());
        if let Some(why) = unpicked(&asked, picked) {
            return Answer::refused(why);
        }
        let Asked::StopShort { stage, key } = asked.asked else {
            unreachable!("only a stop-short's question is one that an agent asked");
        };
        let known = self.known_words(&held);
        let picked = picked.map(|picked| {
            picked.with_words(|words| {
                let words = match &answering.made {
                    Some(_) => limits::Words::given(words, &known),
                    None => limits::Words::or_nothing(words, &known),
                };
                words.as_str().into()
            })
        });
        let answering = Answering {
            key: Some(key),
            answers: picked,
            asks_back: true,
            ..answering.clone()
        };
        let target = Retry::Stage(stage);
        self.retry_answering(place, target, Some(words.to_string()), false, &answering)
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
        let what = format!("the retry of {place}");
        if let Some(refused) = self.refused_secret(&what, words.as_deref()) {
            return refused;
        }
        // A retry taken now would start nothing, and its question would be
        // answered.
        if self.watches.are_over() {
            return Answer::refused(format!(
                "flume host was asked to end, so {what} was not taken: ask again once it runs again"
            ));
        }
        let named = answering.question.as_deref();
        let Some(_retrying) = self.watches.retries(place, named.is_some()) else {
            let of = named.map_or(String::new(), |named| format!(", which names {named},"));
            return Answer::refused(format!(
                "{what}{of} was not taken: another retry of the place is being taken now, so read its status before you ask again"
            ));
        };
        self.settle_acting(place);
        let Some(read) = self.store.read(place) else {
            return Answer::refused(self.no_place(place));
        };
        let held = read.state;
        if held.phase != Phase::Live {
            return Answer::refused(format!("the work of the place {place} is over"));
        }
        if let Some(reason) = self.unread_start(&held) {
            return Answer::refused(reason);
        }
        // The question that the retry names is read before anything is ended
        // or started (each-wait-of-a-place-on-its-caller-is-one-question).
        let (target, answering) = match &answering.question {
            Some(question) => match self.retry_named(&held, question, &target) {
                Ok((of, named)) => (
                    of,
                    Answering {
                        key: named.key,
                        question: named.question,
                        ..answering.clone()
                    },
                ),
                Err(why) => return Answer::refused(why),
            },
            None => (target, answering.clone()),
        };
        let answering = &answering;
        // A base place has no stage, and its submission waits on the
        // places on its branch, which land there first
        // (a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live).
        if base_place(&held.place.kind) {
            if target != Retry::Submission {
                return Answer::refused(format!(
                    "the base place {place} has no stage; a retry names its submission"
                ));
            }
            return match self.submit_base(
                &held,
                &self.new_id(32),
                words.as_deref(),
                force,
                answering,
            ) {
                Submitted::Made => self.acted(Act::Retry, place),
                Submitted::Refused(why) | Submitted::NotMade(why) => Answer::refused(why),
                Submitted::NotKnown(why) => Answer::refused(not_known_yet(place, &why)),
            };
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
                // A statechart kind's stage by its path: its runs are
                // retried each by its own name.
                None if crate::chart::is_chart_stage(&held, name) => {
                    return Answer::refused(crate::chart::names_its_runs(&held, name));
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
            return Answer::refused(no_reader(place));
        }
        // Work with an amendment that no agent has is not submitted, asked
        // or not: the refusal names the retry that gives it to one.
        if index.is_none() && !crate::amendments::queued(&held) {
            if let Some(why) = crate::amendments::refuses_submission(&held) {
                return Answer::refused(why);
            }
        }
        // A session of a stage's entry that is over is never retried, before
        // anything of it is ended or answered: an agent of it would work
        // beside the stage's later entry or the stages after it, so the
        // refusal names the sessions of the entry that works
        // (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
        if let Some(words) = index.and_then(|at| crate::chart::over(&held, at)) {
            return Answer::refused(words);
        }
        // A stage that a close passed over starts no more, so its retry is
        // refused while the agent of the later stage still works
        // (rollway-keeps-each-elaborations-life-and-the-place-that-runs-it).
        if let Some(words) = index.and_then(|at| self.closed_before(&held, at)) {
            return Answer::refused(words);
        }
        // A command stage's session: its run run again, a working one ended
        // first with no force; refused with words, since a command takes
        // no prompt (a-caller-stops-or-retries-a-command-with-no-force).
        if let Some(at) = index.filter(|&at| is_run(&held, at)) {
            return self.retry_run(place, at, words.as_deref(), force, answering);
        }
        // A talk that wakes in its own session with its question open takes the
        // answer there. Its words start no new agent beside that session
        // (a-resume-goes-on-with-the-hibernating-stages-own-session).
        if let Some(index) = index.filter(|&at| words.is_some() && elaborates(&held, at)) {
            let key = still_asked(&held, index).map(|key| key.to_string());
            if let Some(key) = key.filter(|key| wakes_on(&held, index, key)) {
                let name = &held.stages[index].name;
                return Answer::refused(format!(
                    "{name} of {place} wakes in its own session with its question {key} open, and the question takes its answer once its agent has begun: nothing was started and nothing was recorded, so give the words again then"
                ));
            }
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
        // The stages come before the submission, whoever asks for it, and the
        // word that a manual one waits for: the refusal names the stage, and
        // nothing of the ask is kept.
        if index.is_none() {
            if let Err(why) = crate::sending::may_send(&held) {
                return Answer::refused(why);
            }
        }
        // An answer to the agent kept open for it: handed to its session,
        // which carries the stage on
        // (an-agent-that-needs-an-answer-is-kept-open-for-a-time).
        if let (Some(index), Some(words)) = (index, words.as_deref()) {
            if let Some(kept) = self.kept_open_at(&held, index) {
                return self.answer(place, &kept, words, answering.act(), answering);
            }
            // An answer to an agent hibernated waiting on it resumes its
            // session (a-resume-goes-on-with-the-hibernating-stages-own-session).
            if hibernated_waiting(&held) == Some(index) {
                return self.answer_hibernated(place, index, words, answering.act(), answering);
            }
        }
        // An answer naming its key, carried by a fresh agent: claimed on
        // its stop-short before any agent is ended or started, so a second
        // answer at once is refused, and let go where it is not recorded.
        let _claimed = match (&answering.key, words.as_deref()) {
            (Some(key), Some(words)) => {
                let taking = Taking {
                    words,
                    act: answering.act(),
                    handed: false,
                    asks: false,
                    amendments: vec![],
                };
                match self.claim_answer(place, key, answering, ANSWER_BOUND, &taking) {
                    Ok(claimed) => Some(claimed),
                    Err(reason) => return Answer::refused(reason),
                }
            }
            _ => None,
        };
        // A quiet talk that did not answer the notes of a send back is sent
        // them once more, and nothing of it is ended. So this comes before the
        // refusal of a retry whose agent is live
        // (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
        if let Some(index) = index.filter(|_| !force) {
            match self.tell_again(&held, index, words.as_deref()) {
                Ok(Some(key)) => {
                    self.message_told(&held, &key);
                    return self.move_taken(place, answering.made.as_ref());
                }
                Ok(None) => {}
                Err(why) => return Answer::refused(why),
            }
        }
        // A member's page asks for the resume of a talk that sleeps by the
        // move of a retry, and never for a new agent
        // (a-resume-goes-on-with-the-hibernating-stages-own-session).
        if let (Some(index), Some(made), None) = (index, &answering.made, &words) {
            if let Some(answer) = self.resumed_for_a_member(&held, index, made) {
                return answer;
            }
        }
        if let Some(reason) = self.working(place, index) {
            return Answer::refused(reason);
        }
        // A conversation reported lost, or whose agent kept open for its
        // answer was lost with its terminal or its host: its start carries
        // the lost start's conversation, and no agent of the stage is
        // ended. An agent that the terminal brought back in its pane, and
        // any process that runs its session, are left as they are
        // (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
        // So does the talk of an open elaboration whose agent was let go while
        // it asked, which is ended first where it still runs.
        let conversation =
            index.filter(|&index| talks(&held, index) && carries_lost(&held.stages[index]));
        let let_go = index.filter(|&index| conversation.is_none() && let_go_asking(&held, index));
        let lost = conversation
            .or(let_go)
            .and_then(|index| held.stages[index].start.as_ref())
            .map(|start| start.identity.clone());
        // A conversation closed never begun, or not started since, whose
        // pane holds an agent the terminal brought back, left there for a
        // person: its retry, each one until its start is made, carries no
        // conversation, and its start waits while that agent stands
        // (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
        let left = index
            .filter(|&index| talks(&held, index) && left_beside(&held.stages[index]))
            .and_then(|index| held.stages[index].start.as_ref())
            .map(|start| start.identity.clone());
        // A stage whose start went on with a session and was refused: this
        // retry goes on with that session, and with the words that it was to
        // be given (a-resume-goes-on-with-the-hibernating-stages-own-session).
        // So does one whose agent stopped with no answer to the person's notes,
        // and a talk whose session was not carried before.
        let refused_resume = index.and_then(|index| {
            let refused = self.refused_resume(&held, index);
            refused
                .or_else(|| self.unanswered_resume(&held, index))
                .or_else(|| self.gone_resume(&held, index))
        });
        // Each agent that runs in the place is ended first, as a stop ends
        // one: a simple kind's place's one agent, and each of a statechart
        // place's but the other sessions of the entry the retry runs, so
        // the place runs the agents of one stage entry at a time
        // (a-retry-runs-the-stage-it-names-afresh-with-its-words,
        // a-stop-ends-the-agent-and-nothing-else).
        let entry = index.and_then(|at| entry_at(&held, at));
        let keeps = |held: &HeldState, at: usize| {
            if Some(at) == index {
                return conversation.is_some() || left.is_some() || refused_resume.is_some();
            }
            held.chart.is_some() && entry.is_some() && entry_at(held, at) == entry
        };
        let ended = self.end_each_agent(
            place,
            keeps,
            force,
            "a retry ends each agent of the place before it runs its stage, as a stop does: ask again forced to end it",
        );
        let mut ended = match ended {
            Ok(ended) => ended,
            Err(reason) => return Answer::refused(reason),
        };
        if let Some(index) = index {
            match self.end_left_behind(place, index, force) {
                Ok(left) => ended.extend(left),
                Err(reason) => return Answer::refused(after_ends(&ended, reason)),
            }
        }
        // A refusal from here on says what this retry ended.
        let refused = |why| Answer::refused(after_ends(&ended, why));
        // The answer a fresh agent will carry, recorded on the stop-short
        // it answers.
        let answer = words.as_ref().and_then(|words| {
            let key = waited_key(&held).filter(|_| index.is_some() && held.current == index)?;
            Some((
                key,
                AnswerHeld {
                    words: words.clone(),
                    answers: answering.answers.clone(),
                    act: answering.act(),
                    at: self.host.now(),
                    session: None,
                    by: answering.by.clone(),
                    key: answering.key.clone(),
                    typed: None,
                },
            ))
        });
        // What the stage's fresh agent is given is kept with the stage until
        // an agent has read it, so a start that never begins loses none.
        let words = match (&answering.key, words) {
            (Some(key), Some(words)) => Some(given_words(&held, key, answering.act(), &words)),
            (_, words) => words,
        };
        // The talk of an elaboration hears of the round as it stands now.
        let untold = match index.filter(|&index| elaborates(&held, index)) {
            Some(_) => self.untold(&held),
            None => vec![],
        };
        let words = match index {
            Some(index) => {
                let resumes = refused_resume.as_ref();
                let resumes = resumes.and_then(|kept| kept.words.as_deref());
                self.words_again(&held, index, resumes, &untold, words)
            }
            None => words,
        };
        let given = words.is_some();
        let untaken = index.and_then(|index| untaken_after(&held.stages[index], words.clone()));
        let asked_words = untaken.as_ref().and_then(asked_of);
        let asked_words = match &refused_resume {
            Some(ResumeKept {
                words: Some(kept), ..
            }) => Some(match &words {
                Some(words) => format!("{kept}\n\n{words}"),
                None => kept.clone(),
            }),
            _ => asked_words,
        };
        // Kept first, so that a start that is refused loses no session.
        let goes_on = match (index, &refused_resume, &lost) {
            (Some(at), Some(kept), _) => Some((at, kept.cause)),
            (Some(at), None, Some(_)) => Some((at, CarryCause::Lost)),
            _ => None,
        };
        let asleep = index.filter(|_| goes_on.is_none());
        let asleep = asleep.and_then(|index| self.left_asleep(&held, index));
        let kept = match goes_on {
            Some((at, cause)) => {
                let told = refused_resume.as_ref().is_some_and(|kept| kept.told);
                self.keep_resume(place, at, cause, asked_words.as_deref(), told)
            }
            None => self.forget_resume(place),
        };
        if let Err(why) = kept {
            return refused(why);
        }
        let waits = refused_resume.is_some() || lost.is_some() || left.is_some();
        let room = waits.then(|| self.host.room());
        let order = waits.then(|| self.queue().next_order());
        let wait = match (lost, left, order) {
            _ if refused_resume.is_some() => {
                refused_resume.zip(order).map(|(kept, order)| RoomWait {
                    order,
                    words: asked_words.clone(),
                    carry: Some(CarryFrom {
                        start: kept.start,
                        cause: kept.cause,
                        carry: true,
                        why: None,
                        // None says that a retry goes on with it, and no
                        // resume ([`crate::uncarried::stops`]).
                        resumed_by: None,
                    }),
                    ..RoomWait::default()
                })
            }
            // A lost conversation's start waits to carry its
            // conversation, as a spent agent's does.
            (Some(lost), _, Some(order)) => Some(RoomWait {
                order,
                words: asked_words.clone(),
                carry: Some(CarryFrom {
                    start: lost,
                    cause: CarryCause::Lost,
                    carry: true,
                    why: None,
                    resumed_by: None,
                }),
                ..RoomWait::default()
            }),
            // A never-begun conversation's start waits beside the agent
            // left in its last start's pane, carrying nothing.
            (None, Some(left), Some(order)) => Some(RoomWait {
                order,
                words: asked_words.clone(),
                left: Some(left),
                ..RoomWait::default()
            }),
            _ => None,
        };
        let taken = self.ask_or_why(
            place,
            RetryTaken {
                made: answering.made.clone(),
                question: answering.question.clone(),
                stage: index,
                words,
                by: answering.by.clone(),
                forced: force,
                answer,
                wait,
            },
        );
        drop(room);
        let sets_up = match taken {
            Ok(Some(Err(why))) | Err(why) => return refused(why),
            Ok(taken) => taken == Some(Ok(true)),
        };
        // An act is told once its start is made, since one that is refused
        // reaches no agent, and the next retry can come with words of its own.
        let last = index.and_then(|index| held.stages[index].start.as_ref());
        if let Some(last) = last.filter(|_| !untold.is_empty()) {
            self.given_to_a_start(place, &last.identity, &untold);
        }
        let Some(index) = index else {
            return match self.submit_asked(place, held.submission.submits) {
                Submitted::Made => self.acted(Act::Retry, place),
                Submitted::Refused(why) | Submitted::NotMade(why) => refused(why),
                Submitted::NotKnown(why) => refused(not_known_yet(place, &why)),
            };
        };
        // The place is set up again before a stage of it runs
        // (a-failed-readiness-holds-the-first-stage-unless-its-kind-goes-on).
        if sets_up {
            match self.set_up_again(place, &held, index) {
                Ok(None) => {}
                Ok(Some(failed)) if given => {
                    return refused(format!(
                        "readiness failed again, so no agent of {} read the retry's words: {failed}. The words are kept, and the next retry with none gives them",
                        held.stages[index].name
                    ));
                }
                Ok(Some(_)) => return self.retried(place, asleep),
                Err(why) => return refused(why),
            }
        }
        let start = self.start_stage(place, index, asked_words);
        if sets_up && self.started_first(place, index, &start) {
            return self.retried(place, asleep);
        }
        match came_to(start, place, &held.stages[index].name) {
            Ok(()) => self.retried(place, asleep),
            Err(reason) => refused(reason),
        }
    }

    /// What a retry of `held` that names the question `named`, by its key or
    /// its id, starts, and what it answers: a wait's own stage or submission,
    /// with that question's key; or a stop-short's stage, with that end's key.
    /// Or why it is refused: the store holds no such question of the place, the
    /// question was answered or takes no retry, or it is of another stage than
    /// `target` names
    /// (each-wait-of-a-place-on-its-caller-is-one-question).
    fn retry_named(
        &self,
        held: &HeldState,
        named: &str,
        target: &Retry,
    ) -> Result<(Retry, Answering), String> {
        let place = &held.place.id;
        let asked = held_questions(held)
            .into_iter()
            .find(|asked| asked.facts.key == named || asked.facts.id == named);
        let Some(asked) = asked else {
            let id = crate::drive::store_id(held.trace.as_ref());
            let stored = id.map(|id| self.drive_of(&held.place).place(&id));
            let known = stored.transpose()?.flatten().is_some_and(|stored| {
                let mut questions = stored.questions.iter();
                questions.any(|asked| asked.key == named || asked.id == named)
            });
            let now = match waiting_on(held, self.on_branch_count(held)) {
                Some(waiting) => format!("it waits on {} now", waiting.move_words()),
                None => "it waits on no move of its caller's now".to_string(),
            };
            return Err(match known {
                true => format!(
                    "the question {named} of the place {place} was answered and takes no more moves: a question is answered once, and {now}"
                ),
                false => format!("the place {place} holds no question {named}: {now}"),
            });
        };
        let (of, answering) = match asked.asked {
            Asked::StopShort { stage, key } => {
                let answering = Answering {
                    key: Some(key),
                    ..Answering::default()
                };
                (Retry::Stage(stage), answering)
            }
            Asked::Wait => {
                let key = asked.facts.key;
                crate::question_moves::taking(held, &key, "retry")?;
                let answering = Answering {
                    question: Some(key),
                    ..Answering::default()
                };
                let of = asked.facts.stage.map_or(Retry::Submission, Retry::Stage);
                (of, answering)
            }
            Asked::Decision { region } => {
                return Err(format!(
                    "the question {named} of the place {place} is the decision at {region}, which takes no retry: answer it by flume answer"
                ))
            }
        };
        if !matches!(target, Retry::Current) && *target != of {
            let of = match of {
                Retry::Stage(stage) => format!("{stage}'s"),
                _ => "the submission's".to_string(),
            };
            return Err(format!(
                "the question {named} of the place {place} is {of}, and the retry names another"
            ));
        }
        Ok((of, answering))
    }

    /// The answer to a retry taken, which `left` the session of a sleeping
    /// conversation.
    fn retried(&self, place: &PlaceId, left: Option<SessionLeft>) -> Answer {
        let mut answer = self.acted(Act::Retry, place);
        if let Answer::Acted { left: said, .. } = &mut answer {
            *said = left;
        }
        answer
    }

    /// The session that a retry leaves as it starts the stage at `index` of
    /// `held` anew: that of a conversation that sleeps, or whose resume waits
    /// for room.
    fn left_asleep(&self, held: &HeldState, index: usize) -> Option<SessionLeft> {
        let stage = &held.stages[index];
        let waited_for_room = resume_waits(held, index);
        let sleeps = stage.state == StageState::Hibernating
            || hibernated_waiting(held) == Some(index)
            || waited_for_room;
        let start = stage
            .start
            .as_ref()
            .filter(|_| sleeps && talks(held, index))?;
        let folder = self.store.folder(&held.place.id);
        let agent = self.agent(&start.program);
        Some(SessionLeft {
            stage: stage.name.clone(),
            session: agent.and_then(|agent| agent.conversation(&folder, &start.identity)),
            waited_for_room,
        })
    }

    /// The answer to a retry that did what it asked with no start of its own,
    /// the member's move `made` that it runs taken.
    fn move_taken(&self, place: &PlaceId, made: Option<&MemberMove>) -> Answer {
        let made = made.cloned();
        let taken = made.map(|made| self.ask_or_why(place, MoveTaken { made: Some(made) }));
        match taken {
            Some(Err(why)) => Answer::refused(why),
            _ => self.acted(Act::Retry, place),
        }
    }

    /// What the retry that a member's move `made` asks with no words does to
    /// the talk of an open elaboration at `index` that sleeps: its resume. One
    /// whose resume stands already, or whose agent is kept open on its
    /// question, goes on as it is. None for any other stage.
    fn resumed_for_a_member(
        &self,
        held: &HeldState,
        index: usize,
        made: &MemberMove,
    ) -> Option<Answer> {
        if !elaborates(held, index) {
            return None;
        }
        let place = &held.place.id;
        if resume_waits(held, index) || self.kept_open_at(held, index).is_some() {
            return Some(self.move_taken(place, Some(made)));
        }
        let resumed = self.resume_asleep(held, index, Resuming::Moved(made.clone()))?;
        Some(match resumed {
            Ok(()) => self.acted(Act::Retry, place),
            Err(why) => Answer::refused(why),
        })
    }

    /// Ends the place's agent and nothing else: the stage neither ends nor
    /// moves on, and waits for a retry or a drop
    /// (a-stop-ends-the-agent-and-nothing-else). A stop of a place whose
    /// stage hibernates ends no agent. The hibernation is over and the
    /// stage reads stopped. When the stage waits on its answer, it stays
    /// ended short with its close read stopped, so nothing resumes it
    /// after. A stop is recorded only between two settles of its place, so
    /// no settle starts a stage again beside it, and what a settle started
    /// just before is what it stops
    /// (flume-host-decides-each-places-events-in-turn). It waits on nothing
    /// that another place does, and answers once the agent ended, or with
    /// why it did not and what to do (places-are-independent).
    pub fn stop(&self, place: &PlaceId, force: bool) -> Answer {
        self.stop_by(place, force, self.giver(None))
    }

    /// As [`Engine::stop`], asked for by `by`, as [`Engine::giver`] names who
    /// runs the command.
    pub fn stop_by(&self, place: &PlaceId, force: bool, by: Option<String>) -> Answer {
        self.settle_stopping(place);
        let Some(read) = self.store.read(place) else {
            return Answer::refused(self.no_place(place));
        };
        if hibernating(&read.state).is_some() || hibernated_waiting(&read.state).is_some() {
            return match self.stop_hibernated(place) {
                Ok(true) => self.stopped(place),
                Ok(false) => Answer::refused(format!(
                    "the place {place} moved before its hibernating stage was stopped"
                )),
                Err(why) => Answer::refused(why),
            };
        }
        if read.state.live_start().is_none() {
            // The agent flume left in a lost conversation's pane is its
            // caller's to end (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
            if let Some((_, left)) = self.left_agent(&read.state) {
                let left = left.clone();
                return match self.end_left_in_pane(place, &left, force) {
                    Ok(()) => self.stopped(place),
                    Err(reason) => Answer::refused(reason),
                };
            }
            return Answer::refused(no_live_agent(place));
        }
        if let Some(reason) = self.unread_start(&read.state) {
            return Answer::refused(reason);
        }
        let ended = match self.end_agent(place, force, Some(StopAsked { by })) {
            Ok(ended) => ended,
            Err(reason) => return Answer::refused(reason),
        };
        // An agent kept open whose close read hibernated, not yet ended: its
        // caller's stop is the cause now, also where the store refused what
        // came of the close, so no answer resumes what its caller stopped.
        let stopped = self.stop_hibernated(place);
        let what: Vec<String> = ended.what.into_iter().collect();
        match (ended.unrecorded, stopped) {
            // The hibernation stands, so this is told before all else.
            (_, Err(why)) => Answer::refused(after_ends(&what, why)),
            (Some(why), Ok(_)) => Answer::refused(why),
            (None, Ok(_)) => self.stopped(place),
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
        if made.is_none() && self.store.read_or_why(place).is_err() {
            return self.drop_unread(place, force);
        }
        let words = match made {
            Some(_) => BY_A_MEMBER,
            None => BY_ITS_CALLER,
        };
        self.drop_for(place, force, made, words)
    }

    /// A drop, as [`Engine::drop_made`] makes one, whose end says `words`
    /// of what dropped the place.
    pub(crate) fn drop_for(
        &self,
        place: &PlaceId,
        force: bool,
        made: Option<&MemberMove>,
        words: &str,
    ) -> Answer {
        if self.store.read_or_why(place).is_err() {
            return Answer::refused(self.no_place(place));
        }
        if let Some(read) = self.store.read(place) {
            let held = read.state;
            if base_place(&held.place.kind) && held.phase == Phase::Live {
                let on_branch = self.on_branch(&held.place);
                if !on_branch.is_empty() {
                    return Answer::refused(format!(
                        "the base place {place}'s branch {} is the base of {}, which {} live; drop {} first (52, 204){}",
                        held.place.branch,
                        and_list(on_branch.iter().map(ToString::to_string).collect()),
                        if on_branch.len() == 1 { "is" } else { "are" },
                        if on_branch.len() == 1 { "it" } else { "them" },
                        self.unread_words(&held.place)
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
            let documents: Vec<SharedState> = tidied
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
            let mut removed = vec![];
            for held in &documents {
                let id = &held.place.id;
                if let Err(why) = self.let_go_of(id) {
                    return Answer::refused(format!("the place {id} was not let go of: {why}"));
                }
                removed.push(id.clone());
            }
            return Answer::Acted {
                act: Act::Drop,
                place: place.clone(),
                status: None,
                tidy: Some(Tidied {
                    removed,
                    ..Tidied::default()
                }),
                key: None,
                left: None,
            };
        }
        self.give_up(place, force, Act::Drop, (Over::Dropped, words), made)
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
        let over = (Over::Done, "its caller said that it is done");
        self.give_up(place, force, Act::Done, over, None)
    }

    pub(crate) fn give_up(
        &self,
        place: &PlaceId,
        force: bool,
        act: Act,
        (over, words): (Over, &str),
        made: Option<&MemberMove>,
    ) -> Answer {
        let mut tidy = Tidied::default();
        let before = self.store.read(place).map(|read| read.state);
        crate::lock(&self.ending).insert(place.clone());
        let settled = self.settle_ending(place);
        crate::lock(&self.ending).remove(place);
        tidy.add(settled);
        let Some(read) = self.store.read(place) else {
            // It landed and was tidied as this act settled it.
            let tidied = self.tidied_of(place).into_iter();
            let newest = tidied.filter_map(|id| self.store.read(&id)).last();
            let landed = newest.and_then(|read| landed_as(&read.state, place));
            // A place that owes nobody its end keeps no document, and its
            // drive's store alone says that it landed.
            let landed = landed.filter(|_| tidy.removed.contains(place));
            let landed = landed.or_else(|| self.landed_in_store(before.as_ref()?, place));
            tidy.landed.extend(landed);
            return Answer::Acted {
                act,
                place: place.clone(),
                status: None,
                tidy: Some(only(tidy, place)),
                key: None,
                left: None,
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
            // What the merge queue holds of a dropped place is taken back
            // before its end is written, so one that landed first is over as
            // landed (a-places-work-is-over-only-when-its-own-branch-landed-or-its-caller-dropped-it-or-declared-it-done).
            let landed = match over {
                Over::Dropped => match self.withdraw_for_drop(&read.state) {
                    Ok(landed) => landed,
                    Err(why) => return Answer::refused(why),
                },
                Over::Landed { .. } | Over::Done => None,
            };
            let (over, words) = match landed {
                Some(commit) => (Over::Landed { commit }, None),
                None => (over, Some(words.to_string())),
            };
            // The place's end and the caller's move are one write.
            let ended = self.over_or_why(place, over, words, OverWith::MoveTaken(made.cloned()));
            if let Err(why) = ended {
                return Answer::refused(why);
            }
            match self.end_agent(place, force, None) {
                Ok(AgentEnded {
                    unrecorded: None, ..
                }) => {}
                // The end stands, whatever became of the agent, which a
                // later settle ends where it runs on.
                Ok(AgentEnded {
                    unrecorded: Some(why),
                    ..
                })
                | Err(why) => {
                    return Answer::refused(format!(
                        "the work of the place {place} is over, and {why}; flume tidy removes it once nothing runs in it"
                    ))
                }
            }
        }
        let ended = self.store.read(place).map(|read| read.state);
        tidy.landed
            .extend(ended.and_then(|held| landed_as(&held, place)));
        tidy.add(self.settle_place(place));
        Answer::Acted {
            act,
            place: place.clone(),
            status: self
                .store
                .read(place)
                .map(|read| self.place_status(&read.state)),
            tidy: Some(only(tidy, place)),
            key: None,
            left: None,
        }
    }

    /// The place `place` as landed, where the store of its drive holds that
    /// end of `held`, whose state this computer let go of.
    fn landed_in_store(&self, held: &HeldState, place: &PlaceId) -> Option<PlaceLanded> {
        let id = crate::drive::store_id(held.trace.as_ref())?;
        let ended = self.drive_of(&held.place).place(&id).ok()??.ended?;
        let commit = ended.commit.filter(|_| ended.outcome == "landed")?;
        Some(PlaceLanded {
            place: place.clone(),
            commit: Revision::new(commit),
        })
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
    /// (a-stage-that-proposes-waits-on-the-persons-round-in-boom). A stage
    /// that stopped short on a question is finished too, as
    /// [`Engine::finish_asking`] finishes it, and a manual stage that delivered
    /// and waits for its word, as [`Engine::finish_delivered`] does. Of two that
    /// wait in a statechart, the first is finished.
    pub fn finish(&self, place: &PlaceId, force: bool) -> Answer {
        self.finish_with(place, force, false)
    }

    /// A finish, as [`Engine::finish`] takes one, by a caller who says that
    /// the stage owes nothing: one that waits on its question and whose
    /// deliverable does not exist ends finished, never delivered, its end's
    /// words saying that no deliverable was made and who said that it owes
    /// none. A stage whose deliverable exists ends as at any finish
    /// (a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open).
    pub fn finish_owing_nothing(&self, place: &PlaceId, force: bool) -> Answer {
        self.finish_with(place, force, true)
    }

    fn finish_with(&self, place: &PlaceId, force: bool, owes_nothing: bool) -> Answer {
        self.settle_attended();
        let Some(read) = self.store.read(place) else {
            return Answer::refused(self.no_place(place));
        };
        let held = read.state;
        if let Some(why) = crate::elaborations::finish_closes_nothing(&held) {
            return Answer::refused(why);
        }
        let current = held.current.filter(|index| {
            let state = held.stages[*index].state;
            held.declared(*index).talk()
                && (state.running()
                    || state == StageState::Lost
                    || state == StageState::Hibernating)
        });
        let Some(index) = current else {
            let asks = answer_index(&held);
            let word = waits_for_word(&held);
            if let Some(index) = word.filter(|index| asks.is_none_or(|asks| asks > *index)) {
                return self.finish_delivered(&held, index, force);
            }
            return self.finish_asking(place, force, owes_nothing);
        };
        let Some(start) = held.stages[index].start.clone() else {
            return Answer::refused(format!("the place {place}'s conversation has no agent"));
        };
        if start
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
        // A talk whose claims still wait ends by the person's round on them
        // (a-stages-end-takes-the-policy-auto-or-manual).
        let proposes = match self.versions_wait(&held, force) {
            Ok(versions) => !versions.is_empty(),
            Err(why) => return Answer::refused(why),
        };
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
        }
        let finish = CallerAsk::Finish {
            stage: Some(index),
            words: None,
            by: self.giver(None),
            forced: force,
            close: None,
            head: None,
        };
        if let Err(why) = self.ask_or_why(place, CallerAsked { ask: finish }) {
            return Answer::refused(why);
        }
        let mut closed = None;
        if running && !proposes {
            closed = match self.close_agent(place, &start) {
                Ok(closed) => closed,
                Err(reason) => {
                    return Answer::refused(format!(
                        "the agent {} did not end: {reason}",
                        start.identity
                    ))
                }
            };
        }
        if proposes {
            if let Err(why) = self.wait_on_round(place, index, &start, running) {
                return Answer::refused(why);
            }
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
            .unwrap_or_else(Revision::unread);
        let ended = self.ended_or_why(
            place,
            &start.identity,
            StageState::Finished,
            head,
            None,
            None,
        );
        let what = format!("the conversation {}", held.stages[index].name);
        if let Some(why) = unrecorded(&what, ended.err(), closed, true) {
            return Answer::refused(why);
        }
        self.settle_place(place);
        self.acted(Act::Finish, place)
    }

    /// Gives the word that the manual stage `stage` waits for: its deliverable
    /// stands and its agent ended, so the place goes on to the stage after it,
    /// or is submitted, at the head that its branch has then. The word holds
    /// for that head alone, so none is given while it cannot be read
    /// (a-stages-end-takes-the-policy-auto-or-manual).
    fn finish_delivered(&self, held: &HeldState, index: usize, force: bool) -> Answer {
        let (place, stage) = (&held.place.id, held.stages[index].name.as_str());
        let (repository, branch) = (&held.place.repository, &held.place.branch);
        self.history.anew();
        let head = match self.history.branch_held(repository, branch) {
            Ok(head) => head,
            Err(reason) => {
                return Answer::refused(format!(
                    "nothing was finished: the word holds for the head of {branch}, which could not be read: {reason}"
                ))
            }
        };
        let given = WordGiven {
            head,
            stage: stage.to_string(),
            by: self.giver(None),
            forced: force,
        };
        match self.ask_or_why(place, given) {
            Ok(Some(true)) => {}
            Ok(Some(false)) => {
                return Answer::refused(format!(
                    "the stage {stage} of {place} waits for no finish any more"
                ))
            }
            Ok(None) => return Answer::refused(self.no_place(place)),
            Err(why) => return Answer::refused(why),
        }
        self.settle_place(place);
        self.acted(Act::Finish, place)
    }

    /// The versions of the place `held` that wait on the person, or why that
    /// could not be read, which a forced finish passes over.
    fn versions_wait(&self, held: &HeldState, force: bool) -> Result<Vec<String>, String> {
        if held.place.claims_origin.is_none() {
            return Ok(vec![]);
        }
        let bound = self.bound(&held.place)?;
        match self.round_of(held, &bound) {
            RoundRead::Waiting { versions } => Ok(versions),
            RoundRead::Ended { .. } => Ok(vec![]),
            RoundRead::CouldNotRead { .. } if force => Ok(vec![]),
            RoundRead::CouldNotRead { reason } => Err(format!(
                "whether claims of the place {} wait on the person could not be read: {reason}; ask again forced to finish it without that",
                held.place.id
            )),
        }
    }

    /// Finishes the stage that the place waits on an answer of: its caller
    /// wants nothing more, so its agent is asked nothing and ended, once
    /// quiet or forced, and the stage ends delivered. It counts what the
    /// stage made since its entry, whatever answers it took since
    /// (a-deliverable-counts-only-when-made-since-its-stages-last-ask). It is
    /// refused, naming why, where the deliverable is missing, unless its
    /// caller says by `owes_nothing` that it owes none, where a file
    /// that git tracks holds an uncommitted change, while an answer's take
    /// holds, for a stage that delivers claims, and where versions of the
    /// place wait on the person
    /// (a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open).
    /// The stage ends in the write that takes the finish, before its agent is
    /// ended, so no answer is taken between the two. No next stage starts
    /// and nothing is submitted while the agent lives, and a settle ends one
    /// that did not end here.
    fn finish_asking(&self, place: &PlaceId, force: bool, owes_nothing: bool) -> Answer {
        let settling = self.settling(place, true);
        self.settle_takes(place);
        let Some(read) = self.store.read(place) else {
            return Answer::refused(self.no_place(place));
        };
        let held = read.state;
        let asking = waited_key(&held).zip(answer_index(&held));
        let Some((key, index)) = asking else {
            return Answer::refused(format!(
                "the place {place} runs no conversation, and waits on no answer to a question"
            ));
        };
        let stage = &held.stages[index];
        let Some(start) = stage.start.clone() else {
            return Answer::refused(format!("the stage {} of {place} has no start", stage.name));
        };
        let taking = held
            .ends
            .iter()
            .find(|end| end.of.end_key() == key)
            .and_then(|end| being_taken(end, place, self.host.now()));
        if let Some(taking) = taking {
            return Answer::refused(format!("{taking}, so nothing was finished"));
        }
        if held.declared(index).proposes() {
            return Answer::refused(format!(
                "the stage {} of {place} delivers claims, which the person's round ends and no finish does",
                stage.name
            ));
        }
        match self.versions_wait(&held, force) {
            Ok(versions) if versions.is_empty() => {}
            Ok(versions) => {
                return Answer::refused(format!(
                    "versions of the place {place} wait on the person, so its stage {} is not finished: {}",
                    stage.name,
                    versions.join(", ")
                ))
            }
            Err(why) => return Answer::refused(why),
        }
        // An agent that is closed to hibernate goes on closing first.
        if hibernation_claimed(&held, index) {
            return Answer::refused(format!(
                "the agent {} is being ended to hibernate; ask again once it ended",
                start.identity
            ));
        }
        let lives = !start.exited() && {
            let reading = self.read_agent(place, &start);
            let lives = reading.state != AgentState::Stopped;
            if lives && !reading.quiet() && !force {
                return Answer::refused(format!(
                    "the agent {} is not quiet; ask again forced to finish it",
                    start.identity
                ));
            }
            lives
        };
        let by = self.giver(None);
        let (state, facts, words) = match self.finished_facts(&held, index, owes_nothing) {
            // A finish is the word that a manual stage waits for, so its place
            // waits for no other (a-stages-end-takes-the-policy-auto-or-manual).
            Ok((facts, true)) if held.declared(index).policy == Policy::Manual => {
                (StageState::Finished, facts, None)
            }
            Ok((facts, true)) => (StageState::Delivered, facts, None),
            Ok((facts, false)) => (
                StageState::Finished,
                facts,
                Some(owes_nothing_words(by.as_deref())),
            ),
            Err(missing) => {
                return Answer::refused(format!(
                    "the stage {} of {place} is not finished: {missing}",
                    stage.name
                ))
            }
        };
        let finished = self.ask_or_why(
            place,
            StageFinished {
                key,
                finish: CallerAsk::Finish {
                    stage: Some(index),
                    words: None,
                    by,
                    forced: force,
                    close: None,
                    head: None,
                },
                ended: StageEnded {
                    identity: start.identity.clone(),
                    state,
                    head: facts.head,
                    report: facts.report,
                    last_words: self.words_recorded(place, &start.identity),
                    words,
                    lines: self.store.made(place),
                    round: None,
                },
            },
        );
        match finished {
            Ok(Some(Ok(()))) => {}
            Ok(Some(Err(why))) | Err(why) => return Answer::refused(why),
            Ok(None) => return Answer::refused(self.no_place(place)),
        }
        if lives {
            let what = format!("the agent {}", start.identity);
            let unended = match self.close_agent(place, &start) {
                Ok(closed) => unrecorded(&what, None, closed, true),
                Err(reason) => Some(format!(
                    "the stage {} of {place} is finished, and {what} did not end: {reason}; a settle ends it once it is quiet",
                    stage.name
                )),
            };
            if let Some(why) = unended {
                return Answer::refused(why);
            }
        }
        drop(settling);
        self.settle_place(place);
        self.acted(Act::Finish, place)
    }

    /// What the stage at `index` made since its entry, and whether its
    /// deliverable is among it, which it always is but where its caller says
    /// by `owes_nothing` that the stage owes none. Or each thing that is
    /// missing: its deliverable, with each task still open and the option
    /// that says it owes none, a line of a thing it makes, and each file that
    /// git tracks and that holds an uncommitted change, which `owes_nothing`
    /// never passes over.
    fn finished_facts(
        &self,
        held: &HeldState,
        index: usize,
        owes_nothing: bool,
    ) -> Result<(Facts, bool), String> {
        let bound = self.bound(&held.place)?;
        // At a finish the stage's last ask is its entry.
        let mut entry = held.clone();
        if let Some(start) = entry.stages[index].start.as_mut() {
            start.asked = None;
        }
        let facts = self.facts(&entry, &bound, Some(index));
        let declared = held.declared(index);
        let mut missing = vec![];
        // A commits deliverable that only the tree holds back is made.
        let made = facts.deliverable || !facts.changed.is_empty() || facts.tree.is_some();
        let open: Vec<&str> = match (&facts.change, declared.deliverables.first()) {
            (Some(ChangeRead::Read { facts }), Some(Deliverable::TasksTicked)) => facts
                .tasks
                .iter()
                .filter(|task| !task.ticked)
                .map(|task| task.text.as_str())
                .collect(),
            _ => vec![],
        };
        let delivers = declared.talk() || (made && open.is_empty());
        // A stage that owes nothing owes no line of what it makes either.
        let owes = delivers || !owes_nothing;
        if owes && !delivers {
            let start = entry.stages[index].start.as_ref();
            let owed = start
                .and_then(|start| self.owed_words(&entry, &bound, index, start, &facts))
                .unwrap_or_else(|| "a deliverable that flume can read".into());
            let open = match open.as_slice() {
                [] => String::new(),
                open => format!("; still open: {}", open.join("; ")),
            };
            missing.push(format!(
                "its deliverable does not exist, {owed}{open}; where this stage owes nothing, finish it with --owes-nothing, and it ends with no deliverable made"
            ));
        }
        if owes && !facts.unmade.is_empty() {
            missing.push(format!(
                "no line names what it makes, {}",
                facts.unmade.join(", ")
            ));
        }
        let place = &held.place;
        let read = bound.place.read(&place.place_ref());
        let (changed, unread) = tree_at(read, place.counts_from(&facts.head));
        missing.extend(unread);
        if !changed.is_empty() {
            missing.push(format!(
                "files that git tracks hold uncommitted changes, {}",
                changed.join(", ")
            ));
        }
        match missing.is_empty() {
            true => Ok((facts, delivers)),
            false => Err(missing.join("; and ")),
        }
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
    /// a-stop-ends-the-agent-and-nothing-else). It comes from a command line,
    /// where no member signs and no page asked about a word first, so one that
    /// only looks like it holds a secret is refused too.
    pub fn answer_decision(&self, place: &PlaceId, region: &str, answer: &str, by: &str) -> Answer {
        if let Some(refused) = self.refused_likeness(&format!("the answer to {place}"), answer) {
            return refused;
        }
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
        let what = format!("the answer to {place}");
        if let Some(refused) = self.refused_secret(&what, [answer]) {
            return refused;
        }
        self.settle_attended();
        let read = self.store.read(place);
        // One that the decision does not offer is refused while the agents
        // still run.
        if let Some(why) = read
            .as_ref()
            .and_then(|read| crate::chart::not_offered(&read.state, region, answer))
        {
            return Answer::refused(why);
        }
        // The answer runs the entry the decision offers, so each agent that
        // runs in the place is ended first, once the decision stands to
        // take the answer and the member's move is claimed.
        let ends = read.is_some_and(|read| {
            let held = read.state;
            held.phase == Phase::Live
                && held.live_start().is_some()
                && crate::chart::decision_at(&held, region).is_some()
                && held
                    .chart
                    .as_ref()
                    .is_some_and(|chart| crate::chart::unapplied(chart, region).is_none())
        });
        let mut ended = vec![];
        if ends {
            if let Err(why) = self.claim_move(place, made) {
                return Answer::refused(why);
            }
            match self.end_each_agent(
                place,
                |_, _| false,
                false,
                &format!(
                    "an answer to a decision ends each agent of the place first, as a stop does: end it with flume stop {place} --force, then answer"
                ),
            ) {
                Ok(each) => ended = each,
                Err(reason) => return Answer::refused(reason),
            }
        }
        let refused = self.ask_or_why(
            place,
            DecisionAnswered {
                region: region.to_string(),
                answer: answer.to_string(),
                by: by.to_string(),
                at: self.host.now(),
                made: made.cloned(),
            },
        );
        match refused {
            Err(why) => Answer::refused(after_ends(&ended, why)),
            Ok(None) => Answer::refused(self.no_place(place)),
            Ok(Some(Some(reason))) => Answer::refused(after_ends(&ended, reason)),
            Ok(Some(None)) => self.acted(Act::Decide, place),
        }
    }

    /// Messages the agent of the place: the words are recorded in the log
    /// at the address of the place's agent, whatever the agent does, and
    /// answered at once, typed into nothing and waited for by no one. A
    /// notice then tells the agent that they wait
    /// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
    /// It is refused, recording nothing, for a place whose work is over and
    /// a base place, which runs no agent. A message to a place whose stage ended
    /// short needing an answer is that answer while its agent is kept open
    /// for it, and carries the stage on in its session; when the agent
    /// hibernated, the answer resumes its session; and once the agent is
    /// let go it waits as any other, the retry that answers the stage named
    /// by the status answered. A message to a place whose stage hibernates
    /// resumes it. While flume host keeps watch, the message waits for no
    /// settle of the place and for no store of claims: what is recorded is
    /// answered, and a settle of the place, or the start of its resume, goes on
    /// behind it
    /// (no-wait-on-another-tool-holds-a-resident-past-its-bounds). It names no
    /// key and no one who gives it: [`Engine::message_answering`] with neither.
    pub fn message(&self, place: &PlaceId, words: &str) -> Answer {
        self.message_answering(place, words, &Answering::default())
    }

    /// A message, as [`Engine::message`] takes one, whose words, where they
    /// answer the agent kept open, record who gave them and the key they
    /// named, none where they named none, on the stop-short they answer.
    /// One naming a key is taken only while the place waits on the
    /// stop-short the key names, and is otherwise refused with nothing
    /// typed, naming the answer that stop-short took, who gave it and
    /// when, or the move the place waits on now.
    pub fn message_answering(&self, place: &PlaceId, words: &str, answering: &Answering) -> Answer {
        let what = format!("the message to {place}");
        if let Some(refused) = self.refused_secret(&what, [words]) {
            return refused;
        }
        let over = |place: &PlaceId| {
            format!("the work of the place {place} is over; nothing was recorded")
        };
        match self.attended() {
            true => drop(self.settle_acting(place)),
            // A settle can stand on a tool that does not answer.
            false => self.word_taken(place),
        }
        let Some(read) = self.store.read(place) else {
            return Answer::refused(match tidied_in(&self.every_held(), place).next() {
                Some(_) => over(place),
                None => self.no_place(place),
            });
        };
        if let Some(key) = &answering.key {
            let on_branch = self.on_branch_count(&read.state);
            if let Err(reason) = keyed(&read.state, on_branch, place, key, None, true) {
                return Answer::refused(reason);
            }
        }
        if let Some(stage) = waits_on_answer(&read.state) {
            if let Some(kept) = self.kept_open(&read.state) {
                return self.answer(place, &kept, words, Act::Message, answering);
            }
            if let Some(index) = hibernated_waiting(&read.state) {
                return self.answer_hibernated(place, index, words, Act::Message, answering);
            }
            // Its agent let go, the stage takes its answer as a retry
            // alone, so words that name the stop-short are refused, and a
            // message waits for the next session.
            if answering.key.is_some() {
                return Answer::refused(format!(
                    "the stage {stage} of {place} waits on an answer and its agent is no longer kept open; give the answer as a retry: flume retry {place} --words <answer>"
                ));
            }
        }
        // Any other message waits in the log at the address of the place's
        // agent, whatever it does
        // (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
        let held = &read.state;
        if !matches!(held.phase, Phase::Making { .. } | Phase::Live) {
            return Answer::refused(over(place));
        }
        let Some(address) = Self::address_of(held) else {
            return Answer::refused(format!(
                "{place} is a base place, which runs no agent to message; nothing was recorded"
            ));
        };
        let recorded = self.new_message_key(&address).and_then(|key| {
            self.record_for_agent(held, key, &address, answering.by.as_deref(), words)
        });
        let key = match recorded {
            Ok(key) => key,
            Err(why) => return Answer::refused(why),
        };
        self.message_told(held, &key);
        self.messaged(place, key)
    }

    /// Has the agent of `held` go on with the message `key`, recorded at its
    /// address: a message to a hibernating stage resumes it, what waits at its
    /// address the resumed agent's prompt
    /// (a-resume-goes-on-with-the-hibernating-stages-own-session).
    pub(crate) fn message_told(&self, held: &HeldState, key: &str) {
        let place = &held.place.id;
        // What the message says may be what mends a source of its context
        // that could not be read, so the source is asked again at once.
        if self.unread_contexts.ask_again(place) {
            self.wake_the_hosts_queues();
        }
        // A talk of an open elaboration that sleeps on its question wakes too,
        // and the question stays open
        // (a-message-reaches-its-agent-or-waits-and-never-answers-its-question).
        let asleep = hibernating(held).map(|index| (index, None));
        let asleep =
            asleep.or_else(|| asleep_asking(held).map(|(index, words)| (index, Some(words))));
        if let Some((index, words)) = asleep {
            let resumed = self.resume_told(place, index, ResumedBy::Message, words, Resuming::Any);
            if let Err(why) = resumed {
                self.log(&format!(
                    "the place {place} was not resumed by the message {key}: {why}"
                ));
            }
        } else if self.attended() {
            self.settle_place(place);
        }
    }

    /// Messages the agent whose address is `address`, a place's own, as
    /// [`Engine::message_answering`] does for that place; refused where no
    /// place that stands holds the address, as once it was launched again
    /// under its name.
    pub fn message_agent(&self, address: &str, words: &str, answering: &Answering) -> Answer {
        let place = self
            .place_where(|held| crate::wakes::at_address(held, address))
            .map(|held| held.place.id.clone());
        match place {
            Some(place) => self.message_answering(&place, words, answering),
            None => Answer::refused(format!(
                "no place that stands holds the address {address}; nothing was recorded"
            )),
        }
    }

    /// The answer to a message taken, whose status asks no store of claims
    /// while flume host keeps watch.
    pub(crate) fn message_status(&self, place: &PlaceId) -> Answer {
        if self.attended() {
            return self.acted(Act::Message, place);
        }
        let status = |held: &HeldState| {
            let from = crate::under_way::FactsFrom::NoClaims;
            self.place_status_from(held, merge_queue_by(), from)
        };
        Answer::Acted {
            act: Act::Message,
            place: place.clone(),
            status: self.store.read(place).map(|read| status(&read.state)),
            tidy: None,
            key: None,
            left: None,
        }
    }

    /// The answer to a message recorded under `key` for the agent of
    /// `place`: the place's status as it then stands, with the key.
    fn messaged(&self, place: &PlaceId, key: String) -> Answer {
        match self.message_status(place) {
            Answer::Acted {
                act,
                place,
                status,
                tidy,
                ..
            } => Answer::Acted {
                act,
                place,
                status,
                tidy,
                key: Some(key),
                left: None,
            },
            answer => answer,
        }
    }

    /// Hands the agent of `start` `words` through its session's own channel,
    /// whatever it does, so that a line somebody typed there and did not send
    /// stays as it is: posted once, and read received within 60 seconds in
    /// its program's own record. None where the channel was not reached,
    /// flume's log saying why, so the words are typed; the message's words
    /// where the agent is not live, or did not take what the channel took,
    /// which is never typed besides, and is the answer still where it turns up
    /// while the question is open ([`Engine::take_late`])
    /// (a-message-reaches-its-agent-or-waits-and-never-answers-its-question).
    fn hand_posted(
        &self,
        place: &PlaceId,
        start: &StartHeld,
        agent: &dyn Agent,
        words: &str,
    ) -> Result<Option<Handed>, String> {
        let identity = &start.identity;
        let folder = self.store.folder(place);
        if self.state_of(Some(agent), place, start) == AgentState::Stopped {
            return Err(format!(
                "the agent {identity} is not live; nothing was sent"
            ));
        }
        let sent_at = self.host.now();
        let sending = WordsSent {
            identity: identity.clone(),
            command: self.host.command(),
            sent_at,
        };
        self.ask_or_why(place, sending).map_err(|why| {
            format!(
                "a sending to the agent {identity} was not recorded, so nothing was sent: {why}"
            )
        })?;
        self.note_posted(place, start);
        if let Posted::NotReached { why } = agent.post(&folder, identity, words) {
            self.log(&format!(
                "the channel of the agent {identity} was not reached, so its terminal types the answer: {why}"
            ));
            return Ok(None);
        }
        loop {
            if let Received::Received { .. } = agent.took(&folder, identity, words, sent_at) {
                return Ok(Some(Handed {
                    sent_at,
                    received_at: self.host.now(),
                }));
            }
            let waited = self.host.now().saturating_sub(sent_at);
            if waited >= RECEIVED_WITHIN {
                return Err(format!("the agent {identity} did not receive the words"));
            }
            self.host.sleep(POLL.min(RECEIVED_WITHIN - waited));
            self.reads_anew();
        }
    }

    /// Hands the agent of `start` `words`: through its session's channel
    /// where it has one ([`Engine::hand_posted`]), and else as a prompt, as
    /// a message hands them: once it said it started, waits and asks nothing, within
    /// [`ANSWER_BOUND`], its input cleared by the terminal's send, and read received within 60 seconds of each
    /// sending or sent once more. It answers when the words were last sent
    /// and read received, or the message's words saying why nothing more
    /// was typed (flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt).
    /// The start is marked handing, in one write before the agent is read,
    /// until the bound and the readings of its receipt pass. The mark is
    /// cleared once the hand ends, whatever it came to. So no settle
    /// hibernates the agent, and no caller's hibernate is taken unforced,
    /// while the mark stands. Nothing is typed where the store refuses the
    /// mark or the record of a sending, and the answer is the store's words
    /// (an-act-is-done-only-after-its-event-is-committed).
    pub(crate) fn hand(
        &self,
        place: &PlaceId,
        start: &StartHeld,
        words: &str,
    ) -> Result<Handed, String> {
        let identity = &start.identity;
        let Some(agent) = self.agent(&start.program) else {
            return Err(format!(
                "no agent profile runs the program {}",
                start.program
            ));
        };
        let folder = self.store.folder(place);
        let deadline = self.host.now() + ANSWER_BOUND;
        let _handing = Handing::mark(self, place, identity, deadline + 2 * RECEIVED_WITHIN)?;
        if agent.posts(&folder, identity) {
            if let Some(handed) = self.hand_posted(place, start, agent.as_ref(), words)? {
                return Ok(handed);
            }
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
            self.reads_anew();
        }
        // A profile that does not build received has the words sent by the
        // send that watches the turn they began, read received on the
        // terminal's word that it saw it, or where a reading within the 60
        // seconds reads the agent working or asking
        // (a-message-reaches-a-waiting-agent-or-nothing-at-all).
        let watched = !agent.parts().builds(Part::Received);
        let command = self.host.command();
        self.note_sent(place, start, words);
        for _ in 0..2 {
            // A sending starts the agent's waiting afresh, and is marked on
            // this command's take of the stop-short's answer, where it
            // hands one, before a word is typed.
            let sent_at = self.host.now();
            self.ask_or_why(
                place,
                WordsSent {
                    identity: identity.clone(),
                    command: command.clone(),
                    sent_at,
                },
            )
            .map_err(|why| {
                format!("a sending to the agent {identity} was not recorded, so nothing more was typed: {why}")
            })?;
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
                self.reads_anew();
            }
        }
        Err(format!("the agent {identity} did not receive the words"))
    }

    /// A stop of the place's hibernating stage: no agent to end, its
    /// hibernation over and the stage stopped, or, where it waits on its
    /// answer and its agent's close reads hibernated, its close read
    /// stopped, in one write; true when it was written, or why the store
    /// refused it.
    fn stop_hibernated(&self, place: &PlaceId) -> Result<bool, String> {
        Ok(self.ask_or_why(place, HibernatedStopped)?.unwrap_or(false))
    }

    /// Submits the base place `held`, as the last read of the store gives it,
    /// at its caller's ask, a retry or a request to merge: refused while a
    /// place on its branch is being made or is live, or while its take is
    /// open, and otherwise submitted and settled. The ask is recorded as a
    /// retry of the submission, so the cloud's request and the command's
    /// retry are one act, and names `cause` as what caused it
    /// (a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live).
    pub(crate) fn submit_base(
        &self,
        held: &HeldState,
        cause: &str,
        words: Option<&str>,
        forced: bool,
        answering: &Answering,
    ) -> Submitted {
        let place = &held.place.id;
        let on_branch = self.on_branch(&held.place);
        if !on_branch.is_empty() {
            return Submitted::NotMade(format!(
                "the base place {place} is submitted once no place on its branch {} is live, and {} {} (203){}",
                held.place.branch,
                and_list(on_branch.iter().map(ToString::to_string).collect()),
                if on_branch.len() == 1 { "is" } else { "are" },
                self.unread_words(&held.place)
            ));
        }
        // Its submission waits on its take, so it never lands on its base
        // with a take still queued on its branch.
        if held.take.open() {
            return Submitted::NotMade(format!(
                "the base place {place} is submitted once its take {} of {} is decided, and it is open (212)",
                held.take.takes + u32::from(held.take.asking),
                held.place.base
            ));
        }
        // As a retry of a stage claims it: a refusal before the retry's
        // write lets the claim go
        // (flume-host-does-a-members-move-once-while-its-question-takes-it).
        if let Err(why) = self.claim_move(place, answering.made.as_ref()) {
            return Submitted::NotMade(why);
        }
        if words.is_some() {
            return Submitted::NotMade(no_reader(place));
        }
        if let Some(key) = &answering.key {
            let stage = Some("the submission");
            if let Err(why) = keyed(held, Some(0), place, key, stage, false) {
                return Submitted::NotMade(why);
            }
        }
        let taken = self.ask_caused(
            place,
            cause,
            RetryTaken {
                made: answering.made.clone(),
                question: answering.question.clone(),
                stage: None,
                words: None,
                by: answering.by.clone(),
                forced,
                answer: None,
                wait: None,
            },
        );
        if let Ok(Some(Err(why))) | Err(why) = taken {
            return Submitted::NotMade(why);
        }
        self.submit_asked(place, held.submission.submits)
    }

    /// Submits the place at its caller's ask and settles it, `submits` its
    /// count before, and says what became of the submission, from how its
    /// submit was answered and the place as that settle left it: submitted
    /// where the merge queue took it, gave its entry back or holds it
    /// landed; refused with the merge queue's words; not made, with why; and
    /// where no answer came and the place does not show it, not known
    /// (flume-confirms-an-outcome-only-once-it-acted-on-it).
    fn submit_asked(&self, place: &PlaceId, submits: u32) -> Submitted {
        let made = self.submit(place, true);
        self.settle_place(place);
        let after = self.store.read(place).map(|read| read.state);
        let refused = after.as_ref().and_then(|held| crate::submit::refusal(held));
        let unanswered = after
            .as_ref()
            .and_then(|held| held.submission.unanswered.as_ref());
        if let (Ok(()), Some(unanswered)) = (&made, unanswered) {
            return Submitted::NotKnown(format!(
                "{}. flume asks again by itself",
                unanswered.words
            ));
        }
        // A place gone or over by now had its work landed.
        let shown = after
            .as_ref()
            .is_none_or(|held| held.phase != Phase::Live || held.submission.submits > submits);
        match (made, refused) {
            (Ok(()), Some(words)) => Submitted::Refused(words),
            (Ok(()), None) => Submitted::Made,
            (Err(_), None) if shown => Submitted::Made,
            (Err(NotMade::Refused(words)), _) => Submitted::NotMade(words),
            (Err(NotMade::Unanswered(words)), _) => Submitted::NotKnown(words),
        }
    }

    /// The answer to an act taken: the place's status as it then stands.
    pub(crate) fn acted(&self, act: Act, place: &PlaceId) -> Answer {
        self.acted_by(act, place, merge_queue_by())
    }

    /// The answer to a stop taken. The agent ended, so its caller hears so
    /// without the wait that a status gives a merge queue that is slow to
    /// answer: the status then gives what was last read.
    fn stopped(&self, place: &PlaceId) -> Answer {
        self.acted_by(Act::Stop, place, Instant::now() + STOP_READS_WITHIN)
    }

    /// [`Engine::acted`], whose status waits for the merge queue until
    /// `until`.
    fn acted_by(&self, act: Act, place: &PlaceId, until: Instant) -> Answer {
        Answer::Acted {
            act,
            place: place.clone(),
            status: self
                .store
                .read(place)
                .map(|read| self.place_status_by(&read.state, until)),
            tidy: None,
            key: None,
            left: None,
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
    fn mark(
        engine: &'a Engine,
        place: &PlaceId,
        identity: &Identity,
        until: Seconds,
    ) -> Result<Self, String> {
        let marked = HandingMarked {
            identity: identity.clone(),
            until,
        };
        engine
            .ask_or_why(place, marked)
            .map_err(|why| format!("nothing was typed to the agent {identity}: {why}"))?;
        Ok(Handing {
            engine,
            place: place.clone(),
            identity: identity.clone(),
            until,
        })
    }
}

impl Drop for Handing<'_> {
    fn drop(&mut self) {
        self.engine.ask(
            &self.place,
            HandingEnded {
                identity: self.identity.clone(),
                until: self.until,
            },
        );
    }
}

/// How long the status in a stop's answer waits for the merge queue.
const STOP_READS_WITHIN: Duration = Duration::from_secs(1);

/// That `what` of the place `id` did not end, for `reason`, and, to the
/// caller of a stop, what to do.
fn did_not_end(what: &str, reason: &str, id: &PlaceId, stops: bool) -> String {
    let next = if stops {
        format!("; it can still run: ask flume stop {id} again, or end it in its terminal")
    } else {
        String::new()
    };
    format!("{what} did not end: {reason}{next}")
}

/// What is not recorded of `what`, which ended: its end, for `ended`, or, where
/// a write that the store took `says` that end, only how its close ended, for
/// `closed`. Where none says it, the close's end was all that would. None where
/// the store took both.
fn unrecorded(
    what: &str,
    ended: Option<String>,
    closed: Option<String>,
    says: bool,
) -> Option<String> {
    match (ended, closed) {
        (Some(why), _) => Some(format!("{what} ended, which was not recorded: {why}")),
        (None, Some(why)) if !says => Some(format!("{what} ended, which was not recorded: {why}")),
        (None, Some(why)) => Some(format!(
            "{what} ended, which is recorded, but not the end of its close: {why}"
        )),
        (None, None) => None,
    }
}

/// Why an act was refused after it ended `ended`, each named as an agent or a
/// run, so its asker knows that they run no more.
fn after_ends(ended: &[String], why: String) -> String {
    match ended {
        [] => why,
        ended => format!("{} ended, and then: {why}", and_list(ended.to_vec())),
    }
}

/// The start under `identity` in `held`, where a stage holds it.
pub(crate) fn start_under<'a>(
    held: &'a mut HeldState,
    identity: &Identity,
) -> Option<&'a mut StartHeld> {
    let index = held.index_of(identity)?;
    held.stages[index].start.as_mut()
}

/// The stage at `index` is due to run again by a retry with `words`: it
/// stands not reached and current, and keeps the words until an agent read
/// them. The retry replaces the run that holds the place, so a wait for room
/// ends, its words and its carry gone with it: the one wait of a simple
/// kind's place, whichever stage's, and a statechart session's own, whose
/// other sessions run as their join says
/// (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
/// The stages after a simple kind's run again from nothing, with nothing to
/// submit before that: a submit cut off is over with the head it was asked
/// at, and the submission after the stages withdraws a landing that was
/// refused. A statechart's run decides its own submission
/// (flume-runs-a-statechart-kind-on-the-familys-engine-and-decides-no-transition).
/// Once that run is over, the retry takes its session up again, so that an
/// agent has each amendment or its caller's words, and moves no region: a kind
/// that lands is submitted once the session delivers, and its caller finished
/// it where it is manual.
pub(crate) fn retry_due(held: &mut HeldState, index: usize, words: Option<String>) {
    let chart = held.chart.is_some();
    held.stages[index].untaken = untaken_after(&held.stages[index], words);
    for (at, stage) in held.stages.iter_mut().enumerate() {
        if !chart || at == index {
            crate::start::end_wait(stage);
        }
    }
    // Nothing of a place that is not ready starts before its setup is read
    // again, so nothing starts beside the setup
    // (a-failed-readiness-holds-the-first-stage-unless-its-kind-goes-on).
    held.stages[index].state = match held.unready() {
        true => StageState::WaitingOnReadiness,
        false => StageState::NotReached,
    };
    held.current = Some(index);
    if chart {
        // One whose last stage is manual is submitted on its caller's finish
        // of that stage (a-stages-end-takes-the-policy-auto-or-manual).
        let owes_word = manual_at_the_end(held);
        let name = held.stages[index].name.clone();
        let over = held.chart.as_mut().filter(|chart| chart.over);
        if let Some(chart) = over {
            chart.again = Some(name);
            let submission = &mut held.submission;
            submission.due = held.place.kind.lands && !owes_word;
            submission.cut_off = false;
            submission.waiting = None;
            submission.past_refusal |= submission.landing_refused;
            submission.landing_refused = false;
        }
        return;
    }
    for later in index + 1..held.stages.len() {
        let passed = crate::elaborations::passes(held, held.declared(later));
        let stage = &mut held.stages[later];
        stage.sent_back = None;
        stage.untaken = None;
        stage.state = match passed {
            true => StageState::Finished,
            false => StageState::NotReached,
        };
        stage.made_from = None;
    }
    let submission = &mut held.submission;
    submission.due = false;
    submission.cut_off = false;
    submission.unanswered = None;
    submission.waiting = None;
    submission.past_refusal |= submission.landing_refused;
    submission.landing_refused = false;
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
        | Start::Stopping(reason)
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

/// That another question of its agent's took the place of the unanswered
/// question `key` of `held`, in words for a person, which name that question by
/// its first line and no question by its key; none where none did. Of several,
/// it is the first that took an answer, or else the newest.
pub(crate) fn replaced(held: &HeldState, key: &str) -> Option<String> {
    let of = held
        .ends
        .iter()
        .position(|end| end.of.end_key().to_string() == key && end.answer.is_none())?;
    let EndKey::Stage { stage, start, .. } = held.ends[of].of.end_key() else {
        return None;
    };
    let index = held.stages.iter().position(|held| held.name == stage)?;
    let mut since = held.ends[of + 1..].iter().filter(|end| {
        matches!(&end.of, EndOf::Stage { stage: name, start: n, state: StageState::EndedShort, end, .. }
            if *name == stage && *n == start && crate::open_sessions::needs_answer(held, index, end))
    });
    let newest = since.clone().next_back()?;
    let other = since.find(|end| end.answer.is_some()).unwrap_or(newest);
    let EndOf::Stage { end, .. } = &other.of else {
        return None;
    };
    let words = end.words.as_deref().unwrap_or_default();
    let line = crate::message::first_line(words.trim_start());
    let now = match &other.answer {
        Some(answer) if answer.asks_back() => ", which a person asked back on already",
        Some(_) => ", which was answered already",
        None if waited_key(held) == Some(other.of.end_key()) => ", which waits for its answer",
        None => "",
    };
    Some(format!(
        "its agent asked another question in its place, \u{201c}{line}\u{201d}{now}"
    ))
}

/// Whether an answer naming `key` is taken: only while the place waits on
/// the stop-short `key` names and no answer was recorded on it, where the
/// answer names a stage or the submission, `stage`, that stop-short's, and
/// where it gives words; otherwise why not, naming the answer that
/// stop-short took, who gave it and when, or the move the place waits on
/// now.
pub(crate) fn keyed(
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
                "the stop-short {key} of the place {place} {} {} at {}: {}; an answer is taken once, and {now}",
                ended_by(answer),
                answer.giver(),
                answer.at,
                answer.words
            ),
            None => match replaced(held, &key.to_string()) {
                Some(why) => format!("the question takes no answer: {why}, so nobody was given this answer"),
                None => format!("the place {place} waits on no answer to the stop-short {key}: {now}"),
            },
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

/// How `answer` ended its question, before its giver's name.
pub(crate) fn ended_by(answer: &AnswerHeld) -> &'static str {
    match answer.asks_back() {
        true => "was asked back by",
        false => "was answered by",
    }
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
        engine.ask(
            place,
            ClaimLetGo {
                key: key.clone(),
                claim: claim.clone(),
            },
        );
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
    /// The amendments that an answer typed to the agent ends with.
    pub amendments: Vec<String>,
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
            answers: answering.answers.clone(),
            act: Some(taking.act),
            handed: taking.handed,
            sent: None,
            ask,
            amendments: taking.amendments.clone(),
        };
        let on_branch = read.and_then(|read| self.on_branch_count(&read.state));
        let claimed = self
            .ask_or_why(
                place,
                AnswerClaimed {
                    key: key.clone(),
                    claim: claim.clone(),
                    on_branch,
                },
            )
            .map_err(|why| {
                format!("the answer to the stop-short {key} of the place {place} was not taken, and nothing was typed: {why}")
            })?;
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

/// Why the question `asked` holds nothing that could be `picked` so; none
/// where it does, or nothing was picked.
fn unpicked(asked: &HeldQuestion, picked: Option<&Answers>) -> Option<String> {
    match &asked.facts.set {
        Some(set) => set.holds(picked?).err(),
        None => picked.map(|_| {
            format!(
                "the question {} was asked in one text and has no parts, so nothing of it can be picked",
                asked.facts.key
            )
        }),
    }
}

/// What an agent is given of `words`, which came by `act` to its question
/// `key`: themselves, or, where they ask back, that nothing is answered, with
/// how it asks again.
pub(crate) fn given_words(held: &HeldState, key: &EndKey, act: Act, words: &str) -> String {
    if act != Act::AskBack {
        return words.to_string();
    }
    let key = key.to_string();
    let mut asked = held_questions(held).into_iter();
    let id = asked.find(|asked| asked.facts.key == key);
    asked_back_words(words, &id.map_or(key, |asked| asked.facts.id))
}

/// `words`, which a person asked back on the question `id`, as its agent is
/// given them (a-question-has-one-form-in-each-store-and-on-each-page).
pub(crate) fn asked_back_words(words: &str, id: &str) -> String {
    format!(
        "none. Nothing is answered: the person asks back, and this question is over. They ask:\n\n{words}\n\nReply by asking the same set of questions again, with `flume needs --set`. In the set, `replies` holds what you say to each thing that they asked, and `follows` is the id of this question, {id}"
    )
}

/// Whether a retry of a conversation's stage carries its last start's
/// conversation as a lost one's: the stage reported lost, or its agent
/// kept open for its answer let go ended, or an agent the terminal brought
/// back bare left in its pane, either lost with its terminal or its host.
/// So does a talk that flume ended short since its agent was cut off again
/// after the accept that resumed it.
/// So does one that waits already to carry its last start's conversation
/// as a lost one's, its earlier retry's, or that stands not reached with
/// that wait refused by the store.
fn carries_lost(stage: &StageHeld) -> bool {
    match stage.state {
        StageState::Lost => true,
        StageState::WaitingForRoom | StageState::NotReached => stage
            .room
            .as_ref()
            .and_then(|room| room.carry.as_ref())
            .zip(stage.start.as_ref())
            .is_some_and(|(carry, start)| {
                carry.cause == CarryCause::Lost && carry.start == start.identity
            }),
        StageState::EndedShort => stage.end.as_ref().is_some_and(|end| {
            let closed =
                |closed: SessionClosed| closed.by == ClosedBy::AgentEnded || closed.left_in_pane;
            crate::round::cut_off_again(end) || end.closed.is_some_and(closed)
        }),
        _ => false,
    }
}

/// Whether the stage at `index` is the talk of an open elaboration whose agent
/// flume let go while it waited on its answer, since its account was spent or
/// its time passed: its retry goes on with that session, as a lost one's does
/// (a-lost-stage-waits-for-its-caller).
fn let_go_asking(held: &HeldState, index: usize) -> bool {
    let stage = &held.stages[index];
    let closed = stage.end.as_ref().and_then(|end| end.closed);
    stage.state == StageState::EndedShort
        && closed.is_some_and(|of| matches!(of.by, ClosedBy::AccountSpent | ClosedBy::Time))
        && elaborates(held, index)
}

/// Whether an agent the terminal brought back was left for a person in the
/// pane of the last start of `stage`, a conversation's that carries no lost
/// conversation: closed never begun, or not started again since, waiting
/// for room after an earlier retry, or reached no more. The
/// stage's end keeps it until its next start is made, so every retry before
/// that waits while the agent stands, not the first alone.
fn left_beside(stage: &StageHeld) -> bool {
    matches!(
        stage.state,
        StageState::NeverBegun
            | StageState::WaitingForRoom
            | StageState::WaitingOnReadiness
            | StageState::WaitingOnCaller
            | StageState::NotReached
    ) && !carries_lost(stage)
        && stage.end.as_ref().is_some_and(|end| {
            end.left_in_pane || end.closed.is_some_and(|closed| closed.left_in_pane)
        })
}

/// The place `place` as landed, where the work of `held` is over so.
pub(crate) fn landed_as(held: &HeldState, place: &PlaceId) -> Option<PlaceLanded> {
    match &held.phase {
        Phase::Over {
            over: Over::Landed { commit },
            ..
        }
        | Phase::Gone {
            over: Over::Landed { commit },
            ..
        }
        | Phase::Tidied {
            over: Over::Landed { commit },
            ..
        } => Some(PlaceLanded {
            place: place.clone(),
            commit: commit.clone(),
        }),
        _ => None,
    }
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
        landed: tidy
            .landed
            .into_iter()
            .filter(|landed| &landed.place == place)
            .collect(),
        taken_back: tidy
            .taken_back
            .into_iter()
            .filter(|taken| &taken.place == place)
            .collect(),
        worktree_claims_kept: tidy
            .worktree_claims_kept
            .into_iter()
            .filter(|kept| &kept.place == place)
            .collect(),
    }
}

/// The statechart stage, by its path, and its entry, whose session is the
/// stage at `index`; none for a simple kind's stage.
pub(crate) fn entry_at(held: &HeldState, index: usize) -> Option<(String, u32)> {
    held.stages[index]
        .session
        .as_ref()
        .map(|session| (session.stage.clone(), session.entry))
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
    /// Whether a settle that came first once a retry's setup ended started
    /// the stage at `index`, so that the retry's own `start` found it held.
    fn started_first(&self, place: &PlaceId, index: usize, start: &Start) -> bool {
        let held = matches!(start, Start::Holds(_));
        let read = self.store.read(place).filter(|_| held);
        read.is_some_and(|read| read.state.stages[index].state.running())
    }

    /// A retry of the command stage's session at `index`. It is refused
    /// with `words`, naming the session as a command stage's, since a
    /// command takes no prompt
    /// (a-caller-stops-or-retries-a-command-with-no-force). Otherwise a run
    /// that works is ended with no force, and each agent of the place, as
    /// a stop ends one, one not quiet only when forced; and the session's
    /// next start runs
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
            return Answer::refused(self.no_place(place));
        };
        let held = read.state;
        let name = held.stages[index].name.clone();
        if words.is_some() {
            return Answer::refused(format!(
                "{name} is a command stage's session, whose command takes no words: retry it with none (224)"
            ));
        }
        let ended = self.end_each_agent(
            place,
            |_, _| false,
            force,
            "a retry ends each agent of the place before it runs its stage, as a stop does: ask again forced to end it",
        );
        let ended = match ended {
            Ok(ended) => ended,
            Err(reason) => return Answer::refused(reason),
        };
        let refused = |why| Answer::refused(after_ends(&ended, why));
        // Its command runs in no unready place either, unless its kind lets
        // the first stage go on, whose retry sets the place up again
        // (a-failed-readiness-holds-the-first-stage-unless-its-kind-goes-on).
        let sets_up = RetryTaken::sets_up(&held, index);
        if sets_up {
            let retry = RetryTaken {
                made: answering.made.clone(),
                question: answering.question.clone(),
                stage: Some(index),
                words: None,
                by: answering.by.clone(),
                forced: force,
                answer: None,
                wait: None,
            };
            if let Ok(Some(Err(why))) | Err(why) = self.ask_or_why(place, retry) {
                return refused(why);
            }
            match self.set_up_again(place, &held, index) {
                Ok(None) => {}
                Ok(Some(_)) => return self.acted(Act::Retry, place),
                Err(why) => return refused(why),
            }
        } else {
            let taken = MoveTaken {
                made: answering.made.clone(),
            };
            if let Err(why) = self.ask_or_why(place, taken) {
                return refused(why);
            }
        }
        let start = self.start_stage(place, index, None);
        if sets_up && self.started_first(place, index, &start) {
            return self.acted(Act::Retry, place);
        }
        match start {
            Start::Opened(_) | Start::Held(_) | Start::NeverBegun(_) | Start::WaitingForRoom => {
                self.settle_place(place);
                self.acted(Act::Retry, place)
            }
            Start::NotOpened(reason) => {
                refused(format!("the terminal did not run {name}: {reason}"))
            }
            Start::Unanswered(words) => refused(words),
            Start::Holds(words) => refused(words),
            Start::Refused(part) => refused(format!(
                "{name} asks for {}, which has nothing to fill it",
                part.name()
            )),
            Start::Unrecorded(reason)
            | Start::Unresolved(reason)
            | Start::Lapsed(reason)
            | Start::Stopping(reason)
            | Start::Over(reason) => refused(reason),
            Start::NoPlace => Answer::refused(self.no_place(place)),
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
