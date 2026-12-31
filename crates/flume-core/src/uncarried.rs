//! A carried start that does not begin: where a start that carries the
//! conversation of its stage's agent stopped at its account's usage limit
//! would be read never begun, at its agent's stop, at the stage's limit
//! or on a prompt it did not receive, it is recorded so on the place with
//! what happened, its agent is sent nothing more, and once quiet it is
//! ended and its stage started afresh with flume's words after the start
//! that stopped, or after a lost conversation with its retry's words, or
//! after a hibernated agent with its resume's words, carrying nothing
//! (a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another).
//! No end is delivered of it, no caller is waited on and no bound of the
//! kind's counted.
//!
//! The talk of an open elaboration is not started afresh so: where its session
//! does not go on, it ends short and says so. A further retry tries a session
//! that was not carried once more, since its account can be usable again, and
//! else starts the talk anew ([`stops`], a-lost-stage-waits-for-its-caller).

use crate::hibernate::{without_waking, ResumeKept};
use crate::machine::asks::runs::{SessionGone, UncarriedRead, WaitsAgain};
use crate::start::{then_words, StartReason};
use crate::talk_round::elaborates;
use crate::Engine;
use flume_seams::*;

/// What happened to a carried start whose agent stopped before it said it
/// started.
pub(crate) const ENDED_FIRST: &str =
    "the start that carried its conversation ended before it said it started";

/// What happened to a carried start whose agent did not say it started by
/// the stage's limit.
pub(crate) const NOT_BY_THE_LIMIT: &str =
    "the start that carried its conversation did not say it started by the stage's limit";

/// What happened to a carried start whose agent did not receive its
/// prompt.
pub(crate) const NOT_RECEIVED: &str =
    "the start that carried its conversation did not receive its prompt";

/// Whether `start` carries its stage's conversation.
pub(crate) fn carries(start: &StartHeld) -> bool {
    start
        .conversation
        .as_ref()
        .is_some_and(|conversation| conversation.carried)
}

/// The words a carried start that did not begin was recorded with, none
/// where it was not.
pub(crate) fn uncarried<'a>(held: &'a HeldState, start: &StartHeld) -> Option<&'a str> {
    held.uncarried
        .iter()
        .find(|read| read.stage == start.identity.stage && read.start == start.n)
        .map(|read| read.words.as_str())
}

/// The wait of a stage whose carried start `start` did not begin: after
/// the start whose agent stopped at its account's usage limit, was
/// reported lost or hibernated, for the same cause, carrying nothing,
/// with `why`. A resume names the hibernated agent by its whole identity,
/// the resume before its own among it.
pub(crate) fn after_uncarried(start: &StartHeld, why: String) -> Option<CarryFrom> {
    let conversation = start.conversation.as_ref()?;
    let resume = match conversation.cause {
        CarryCause::Hibernated => start.identity.resume.saturating_sub(1),
        _ => 0,
    };
    Some(CarryFrom {
        start: Identity {
            start: conversation.from,
            resume,
            ..start.identity.clone()
        },
        cause: conversation.cause,
        carry: false,
        why: Some(why),
        resumed_by: None,
    })
}

/// The words the fresh start after the carried start `start` that did not
/// begin is given, as its cause has them: [`StartReason::Spent`]'s after
/// a spent agent, then what its stage was told before; after a lost
/// conversation, the retry's words the carried start was given, which its claim puts after
/// [`StartReason::Lost`]'s; after a resume, the resume's words, which its
/// claim puts after [`StartReason::Hibernated`]'s.
pub(crate) fn words_after(start: &StartHeld) -> Option<String> {
    match start
        .conversation
        .as_ref()
        .map(|conversation| conversation.cause)
    {
        Some(CarryCause::Lost) => start.words.clone(),
        Some(CarryCause::Hibernated) => {
            start.resumes.last().and_then(|resume| resume.words.clone())
        }
        _ => {
            let told = start
                .words
                .as_deref()
                .and_then(|words| StartReason::Carried.rest(words));
            Some(then_words(StartReason::Spent.words(), told))
        }
    }
}

/// How the words of a talk begin whose session does not go on.
const SESSION_GONE: &str = "The session of this talk does not go on";

/// Whether `end` is that of a talk that flume ended short since its session
/// does not go on.
pub(crate) fn session_gone(end: &StageEnd) -> bool {
    let said = |words: &String| words.starts_with(SESSION_GONE);
    end.no_round_on.is_some() && end.words.as_ref().is_some_and(said)
}

/// Whether the stage at `index`, which is to go on after `after`, is not
/// started afresh where that session is not carried: the talk of an open
/// elaboration that its caller retried, or whose carried start did not begin. A
/// resume of a sleeping talk whose session cannot be carried goes on afresh
/// (a-resume-goes-on-with-the-hibernating-stages-own-session), as does a stage
/// whose account was spent.
pub(crate) fn stops(held: &HeldState, index: usize, after: &CarryFrom) -> bool {
    let retried = match after.cause {
        CarryCause::Lost => true,
        // A resume names who resumed it, and a retry of one names nobody.
        CarryCause::Hibernated => !after.carry || after.resumed_by.is_none(),
        CarryCause::Spent => false,
    };
    retried && elaborates(held, index)
}

impl Engine {
    /// Ends short the talk at `index`, which waits to go on after `after` and
    /// whose session does not go on, as `why` says, needing an answer as a stuck
    /// stage does, with one notice that names the command that starts it anew.
    /// `words`, what that session was to be given, are kept for the new agent.
    /// It answers the end's words, or why it was not recorded.
    pub(crate) fn end_session_gone(
        &self,
        id: &PlaceId,
        held: &HeldState,
        index: usize,
        after: &CarryFrom,
        words: Option<&str>,
        why: &str,
    ) -> Result<String, String> {
        let stage = &held.stages[index];
        let name = &stage.name;
        let start = stage.start.clone();
        let start = start.ok_or_else(|| format!("the stage {name} has no start"))?;
        let kept = self.resume_kept(id).filter(|kept| {
            let starts = [&after.start, &start.identity];
            starts.contains(&&kept.start)
        });
        let words = words.map(Into::into).or(kept.and_then(|kept| kept.words));
        // This end takes the place of the question that the session slept on, so
        // no later start is told that its answer comes.
        let words = words.and_then(|words| without_waking(&words).map(str::to_string));
        // The session was not carried, and no start of it was made, so a later
        // retry can find that it goes on.
        let again = after.carry && after.start == start.identity;
        self.write_resume(
            id,
            &ResumeKept {
                start: start.identity.clone(),
                cause: after.cause,
                words,
                told: again,
            },
        )?;
        let run = crate::ends::clear_command(held, name);
        let next = match again {
            true => format!("Run `{run}` to try the session once more. Where it still does not go on, that starts {name} with a new agent."),
            false => format!("To start {name} with a new agent, run `{run}`."),
        };
        let account = start.account.as_ref().filter(|_| again);
        let waits = match account.map(|account| self.spent_now(account)) {
            Some(Ok(true)) => " The account that the session ran under is spent, so wait for its reset to go on with the session.",
            _ => "",
        };
        let says = format!(
            "{SESSION_GONE}, since {why}. No new agent was started.{waits} {next} A new agent gets each question with its answer, the messages, the notes and the words that wait, and nothing else that was said."
        );
        let origin = held.place.claims_origin.clone();
        let end = StageEnd {
            words: Some(says.clone()),
            needs: Some(StopKind::NeedsAnswer),
            no_round_on: origin.or_else(|| held.place.elaboration.clone()),
            ..self.read_out(held, &start, false)
        };
        let after = after.clone();
        match self.ask_or_why(id, SessionGone { index, after, end })? {
            Some(true) => Ok(says),
            _ => Err(format!("the place {id} moved before {name} ended")),
        }
    }

    /// The session that a retry of the talk at `index` tries once more, where
    /// flume ended the talk short since that session was not carried.
    pub(crate) fn gone_resume(&self, held: &HeldState, index: usize) -> Option<ResumeKept> {
        let stage = &held.stages[index];
        stage.end.as_ref().filter(|end| session_gone(end))?;
        let start = stage.start.as_ref().filter(|start| start.exited())?;
        let kept = self.resume_kept(&held.place.id)?;
        let tries = stage.state == StageState::EndedShort && kept.told;
        (tries && kept.start == start.identity).then_some(kept)
    }

    /// Whether the caller of `id` was told that the session of `after` does not
    /// go on, and asked again: its talk then starts anew where it still does not.
    pub(crate) fn asked_anew(&self, id: &PlaceId, after: &CarryFrom) -> bool {
        let kept = self.resume_kept(id);
        kept.is_some_and(|kept| kept.told && kept.start == after.start)
    }

    /// The words that the session of the talk at `index` was to be given, where
    /// flume ended the talk short since that session does not go on.
    pub(crate) fn words_left(&self, held: &HeldState, index: usize) -> Option<String> {
        let stage = &held.stages[index];
        stage.end.as_ref().filter(|end| session_gone(end))?;
        let kept = self.resume_kept(&held.place.id)?;
        let start = stage.start.as_ref()?;
        (kept.start == start.identity).then_some(kept.words)?
    }

    /// The words that a retry with `words` gives the stage at `index`: what no
    /// agent read yet of an earlier retry, then the acts of the round `untold`
    /// that its agent is still to hear of, the notes that no agent answered yet,
    /// and `words` last. `resumes` are the words that its session is given
    /// before them, and nothing that they hold is given twice.
    pub(crate) fn words_again(
        &self,
        held: &HeldState,
        index: usize,
        resumes: Option<&str>,
        untold: &[RoundAct],
        words: Option<String>,
    ) -> Option<String> {
        let declared = held.declared(index);
        if !(declared.talk() || declared.proposes()) {
            return words;
        }
        let stage = &held.stages[index];
        let left = self.words_left(held, index).filter(|_| resumes.is_none());
        // With words of its own, a retry takes the place of the one before it.
        let unread = || {
            let kept = stage.untaken.as_ref()?.words.clone();
            kept.filter(|_| words.is_none() && resumes.is_none())
        };
        let earlier = left.or_else(unread);
        let known = [resumes, earlier.as_deref()];
        let new = |told: &String| !known.iter().flatten().any(|known| known.contains(told));
        let mut acts = untold.to_vec();
        acts.retain(|act| {
            let mut known = known.iter().flatten();
            !known.any(|known| crate::round::told_in(known, act))
        });
        let round =
            (!acts.is_empty()).then(|| crate::round::untold_words(&self.round_named(held), &acts));
        let notes = self.notes_owed(held).filter(new);
        let parts: Vec<String> = [earlier, round, notes, words]
            .into_iter()
            .flatten()
            .collect();
        (!parts.is_empty()).then(|| parts.join("\n\n"))
    }

    /// The carried start `start` of the stage at `index` read as not
    /// begun, as `words` say: recorded on the place once; once its agent
    /// is quiet, at once where it stopped, the agent ended and the stage
    /// started afresh after the start whose agent stopped at its
    /// account's usage limit or whose conversation was lost, carrying
    /// nothing, with the words its cause gives ([`words_after`]); true
    /// when the stage moved.
    pub(crate) fn read_uncarried(
        &self,
        id: &PlaceId,
        index: usize,
        start: &StartHeld,
        words: &str,
    ) -> bool {
        let Some(words) = self.ask(
            id,
            UncarriedRead {
                index,
                start: start.clone(),
                words: words.to_string(),
            },
        ) else {
            return false;
        };
        let reading = self.read_agent(id, start);
        if !reading.quiet() {
            return false;
        }
        let identity = &start.identity;
        if reading.state != AgentState::Stopped && self.close_agent(id, start).is_err() {
            return false;
        }
        let again = words_after(start);
        let carry = after_uncarried(start, words);
        let waits = {
            let _room = self.host.room();
            let order = self.queue().next_order();
            self.ask(
                id,
                WaitsAgain {
                    identity: identity.clone(),
                    limit_over: true,
                    order,
                    words: again.clone(),
                    carry,
                },
            )
        };
        if waits == Some(false) {
            return false;
        }
        // The ended agent's exit its watch heard is written once its stage
        // no longer runs it, so it holds no room and no place.
        self.record_of(id, Some(identity));
        self.start_stage(id, index, again);
        true
    }
}
