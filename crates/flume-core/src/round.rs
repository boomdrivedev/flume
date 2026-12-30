//! The person's round a stage that proposes waits on, read at each settle
//! of its place (a-stage-that-proposes-waits-on-the-persons-round-in-boom,
//! flume-reads-a-proposing-stages-round-at-each-settle-through-its-claims-seam).
//! A stage that proposes and stands still, stalled or not, has the same
//! round read, since the person can end it whatever became of the agent:
//! lost, never begun, stopped, ended short in flume's words or hibernated
//! for another reason. Only an end of the stage's own moves it: it is then
//! recorded waiting on its round, and that round is taken as any other. A
//! question that its agent asked and nobody answered keeps it as it stands,
//! and so does a talk that its caller has not finished
//! (a-conversation-ends-only-on-its-callers-finish).
//! An accept ends a stage only where its agent came to the stage's end: it
//! ended its own turn with its work proposed, at any time since the stage's
//! entry. One lost before that may have proposed a part of its work alone,
//! so its round is recorded as one of an agent cut off ([`CUT_OFF`]), and an
//! accept of it resumes the stage's session with the acts of the round. The
//! agent proposes what is left, or ends its turn, and the same accept then
//! ends the stage. Where the session cannot be resumed, or was cut off again
//! on the same accept, the stage ends short in flume's words naming what it
//! had proposed, and reads cut off, never done.
//! A talk that its caller has not finished waits on no round: a send back
//! reaches it as a message ([`crate::talk_round`]). So it reaches a stage of
//! claims of an open elaboration while its agent works or asks, or where a
//! newer version waits already.
//! A session of a statechart kind's stage waits on its round by the same
//! functions, each by its index.
//! In a place whose elaboration is open, an answer ends the round alone
//! ([`ends_by_its_round`]): an accept or a drop is taken and leaves the stage
//! as it stands, asleep with its session kept, and the agent hears of it with
//! its next words ([`crate::talk_round`]). A stage that took a round and goes
//! quiet with nothing new is idle, and does not end short
//! (an-elaboration-stays-open-until-it-is-closed).
//! A place whose stage hibernates by its round is settled as an
//! entry of its claim store wakes it, and each minute only while flume host
//! does not hear that store or the last read did not run
//! (news-from-outside-wakes-a-tool-and-decides-nothing), and its
//! settle reads the round on the place's origin once, on the place's
//! drive, through the claim store its binding names, waiting for nothing.
//! A round that waits records the versions that wait; a read that could
//! not run records its words, and changes nothing else. A round of the
//! stage's own, its newest act after the stage's entry
//! and after the last round the stage took, is taken once, in the one
//! write that records its newest act as taken: an accept ends the stage
//! whose agent came to its end as it would have ended, delivered at the head it reads or a
//! conversation finished, and the place goes on as its kind says; a send
//! back resumes the stage's own session with the person's notes as its
//! words, as a message resumes a hibernating stage, and once its agent is
//! quiet again the stage waits on its next round
//! (a-resume-goes-on-with-the-hibernating-stages-own-session); a drop, a
//! reject that says neither or a withdrawal drops the place as its
//! caller's drop does, with no agent to end, its end over/dropped in
//! flume's words naming each act and who made it
//! (a-places-work-is-over-only-when-its-own-branch-landed-or-its-caller-dropped-it-or-declared-it-done).
//! A round that waits on no version, or whose newest act came before the
//! stage's entry or at most at the last round the stage took,
//! is no round of the stage's own: the stage ends short in flume's words
//! naming the origin, with one notice naming `flume retry <place>`, as a
//! stuck stage ends (a-stuck-stage-ends-short-in-flumes-words-with-one-notice,
//! every-act-of-flume-is-safe-to-repeat).

use crate::chart::{first_at, is_at};
use crate::machine::asks::charts::{NoRoundOfItsOwn, RoundAnswered, RoundFound, RoundNoted};
use crate::machine::asks::merges::OverWith;
use crate::machine::asks::runs::Resuming;
use crate::notes::{on_the_words, one_line, quoted};
use crate::open_sessions::agent_asks;
use crate::proposed::ProposedBy;
use crate::talk_round::open_claims;
use crate::Engine;
use flume_seams::*;

/// The `began` of a round whose stage's agent was lost before it came to the
/// stage's end, which no start of a stage has.
pub(crate) const CUT_OFF: Seconds = 0;

/// What flume's words of a stage that ended short cut off say of its agent.
const WAS_CUT_OFF: &str = "its agent was cut off before it came to the end of its work";

/// Whether an accept or a drop ends more than its round: the stage, or the
/// place. It does where the place runs no elaboration, or one that was closed;
/// in an open one it ends the round alone
/// (a-stage-that-proposes-waits-on-the-persons-round-in-boom,
/// an-elaboration-stays-open-until-it-is-closed).
pub(crate) fn ends_by_its_round(held: &HeldState) -> bool {
    held.place.elaboration.is_none() || held.closed.is_some()
}

/// Since when the stage at `index`, which waited on its round, is idle: it
/// took the round's end, stands asleep as before, and nothing new waits. None
/// where it is not.
pub(crate) fn idle_since(held: &HeldState, index: usize) -> Option<Seconds> {
    let round = held.stages.get(index)?.round.as_ref()?;
    round.ended.filter(|_| waits_on_round(held, index))
}

/// Whether the agent of the stage at `index`, which delivers claims in an open
/// elaboration, answered a message once it is quiet, whatever it proposed: the
/// stage took a round before, so it stands idle and never ends short
/// (an-elaboration-stays-open-until-it-is-closed).
pub(crate) fn answers_messages(held: &HeldState, index: usize) -> bool {
    let stage = &held.stages[index];
    let took = stage.round.as_ref().is_some_and(|of| of.taken.is_some());
    took && !ends_by_its_round(held) && held.declared(index).proposes()
}

/// Whether the place is at the stage at `index`, and it hibernates by the
/// person's round, waiting on it.
pub(crate) fn waits_on_round(held: &HeldState, index: usize) -> bool {
    if !is_at(held, index) {
        return false;
    }
    let stage = &held.stages[index];
    let by_round = stage
        .start
        .as_ref()
        .and_then(|start| start.hibernated.as_ref())
        .is_some_and(|hibernated| hibernated.why == HibernatedBy::Round);
    held.phase == Phase::Live
        && stage.state == StageState::Hibernating
        && stage.round.is_some()
        && by_round
}

/// Whether the place is at the stage at `index`, and it proposes and stands
/// still, so no step of its own reads that the person's round on it ended:
/// its agent was lost, never began, was stopped, ended short with nothing
/// that its agent asks, or hibernates for another reason than its round. A
/// stage that waits for room starts, and goes on by itself. A talk stands
/// here only once it waited on its round, which its caller's finish began
/// (a-conversation-ends-only-on-its-callers-finish).
pub(crate) fn stands_still(held: &HeldState, index: usize) -> bool {
    if held.phase != Phase::Live || held.place.claims_origin.is_none() || !is_at(held, index) {
        return false;
    }
    let stage = &held.stages[index];
    let Some(start) = stage.start.as_ref() else {
        return false;
    };
    let end = stage.end.as_ref();
    let still = match stage.state {
        StageState::Lost | StageState::NeverBegun | StageState::Stopped => start.exited(),
        // The agent let go of is ended before anything else.
        StageState::EndedShort => start.exited() || end.is_none_or(|end| end.closed.is_none()),
        StageState::Hibernating => !waits_on_round(held, index),
        _ => false,
    };
    let proposes =
        held.declared(index).proposes() || end.is_some_and(|end| end.no_round_on.is_some());
    still && proposes && !agent_asks(held, index)
}

/// Whether a settle of the place reads the person's round for a stage that
/// it is at: one that waits on it, or that proposes and stands still, or a
/// talk that goes on ([`crate::talk_round`]).
pub(crate) fn reads_round(held: &HeldState) -> bool {
    first_at(held, |held, index| {
        waits_on_round(held, index) || stands_still(held, index)
    })
    .is_some()
        || crate::talk_round::open_talk(held).is_some()
}

/// Whether `end` is that of a stage whose agent was cut off, and which flume
/// ended short since it could not resume its session.
pub(crate) fn cut_off(end: &StageEnd) -> bool {
    let said = |words: &String| words.contains(WAS_CUT_OFF);
    end.no_round_on.is_some() && end.words.as_ref().is_some_and(said)
}

/// How the words of a stage begin whose agent ended its turn with no answer to
/// the person's notes.
const NO_ANSWER: &str = "The agent stopped without an answer to your notes.";

/// Whether `end` is that of a stage that flume ended short since its agent gave
/// no answer to the person's notes.
pub(crate) fn gave_no_answer(end: &StageEnd) -> bool {
    let said = |words: &String| words.starts_with(NO_ANSWER);
    end.no_round_on.is_some() && end.words.as_ref().is_some_and(said)
}

/// Why the session of a stage does not go on by itself whose agent was cut off
/// again after the accept that resumed it.
const CUT_OFF_AGAIN: &str = "it was cut off again after that accept resumed it";

/// Whether `end` is that of a stage that flume ended short since its agent was
/// cut off again, whose session is there still.
pub(crate) fn cut_off_again(end: &StageEnd) -> bool {
    let said = |words: &String| words.contains(CUT_OFF_AGAIN);
    cut_off(end) && end.words.as_ref().is_some_and(said)
}

/// What the agent of `stage` had proposed before it was cut off, where the
/// stage waits for room to go on in that agent's session alone; none for any
/// other.
pub(crate) fn goes_on_alone(stage: &StageHeld) -> Option<&str> {
    let waits = stage.state == StageState::WaitingForRoom;
    let room = stage.room.as_ref().filter(|_| waits)?;
    let carry = room.carry.as_ref().filter(|carry| carry.carry)?;
    carry.why.as_deref()
}

/// Whether the round of `stage` found that its agent, at some time since the
/// stage's entry, came to the stage's end.
fn waited_at_its_end(stage: &StageHeld, start: &StartHeld) -> bool {
    let round = stage.round.as_ref();
    round.is_some_and(|round| round.began != CUT_OFF && round.began >= start.counted().at)
}

/// Why flume waits on `round`, as the begin of its wait says it: that the
/// stage's agent was cut off, and nothing for any other.
pub(crate) fn why_it_waits(round: &RoundHeld) -> Option<String> {
    (round.began == CUT_OFF).then(|| WAS_CUT_OFF.to_string())
}

/// [`RoundHeld::began`] of a wait that `stage` came to at `since`, whose begin
/// says `why`. The event holds an entry of Boom's log and no time, so the time
/// is that of the stage's start, or of its last resume.
pub(crate) fn began_as_told(stage: &StageHeld, since: Seconds, why: Option<&str>) -> Seconds {
    if why == Some(WAS_CUT_OFF) {
        return CUT_OFF;
    }
    stage.start.as_ref().map_or(since, began)
}

/// The entry of Boom's log that the round of `stage` began at, whose own acts
/// come after it: the last one at the stage's entry, at its agent's last ask
/// or `taken`, the newest act of the round before, whichever is newest. None
/// where none of them was read.
pub(crate) fn began_at_entry(stage: &StageHeld, taken: Option<u64>) -> Option<u64> {
    let read = |boom| match boom {
        Some(BoomEntry::Read { entry }) => Some(entry),
        _ => None,
    };
    let start = stage.start.as_ref()?;
    let entries = [
        read(start.counted().boom),
        read(start.last_ask().boom),
        taken,
    ];
    entries.into_iter().flatten().max()
}

/// When the start that proposed began, the last resume's start for a
/// resumed session.
pub(crate) fn began(start: &StartHeld) -> Seconds {
    let resumed = start.resumes.last();
    resumed.map_or(start.started_at, |resume| resume.at)
}

/// The newest of `acts`, which ended a round on the origin of the stage at
/// `index` as `end` says, where the round is the stage's own, or why it is
/// not. It counts from the stage's entry and not from its newest start, as
/// its deliverable does: an accept that came while the stage was being ended
/// or started again is the accept of what it proposed. Boom's log says which
/// came first where the entry holds its last entry, else the times do
/// (a-deliverable-counts-only-when-made-since-its-stages-last-ask).
fn own_round<'a>(
    held: &HeldState,
    index: usize,
    end: RoundEnd,
    acts: &'a [RoundAct],
) -> Result<&'a RoundAct, NoRound> {
    let stage = &held.stages[index];
    let newest = acts.iter().max_by_key(|act| act.entry);
    let (Some(newest), Some(start)) = (newest, stage.start.as_ref()) else {
        return Err(NoRound::Nothing);
    };
    let entry = start.counted();
    let since = match entry.boom {
        Some(BoomEntry::Read { entry }) => newest.entry > entry,
        _ => newest.at >= entry.at,
    };
    // A fresh start holds no round that an earlier start took. An accept or a
    // drop taken left no start to follow it, but a send back can have.
    let again = end == RoundEnd::SentBack && entry.start != start.n && newest.at < began(start);
    if !since || again {
        return Err(NoRound::Before);
    }
    // An accept that resumed an agent that was cut off ends the stage once
    // that agent came to its end.
    if end != RoundEnd::Accepted && took(stage, newest.entry) {
        return Err(NoRound::Taken);
    }
    Ok(newest)
}

/// Whether `stage` took a round whose newest act is in `entry`, or a later
/// one.
fn took(stage: &StageHeld, entry: u64) -> bool {
    let taken = stage.round.as_ref().and_then(|round| round.taken);
    taken.is_some_and(|taken| entry <= taken)
}

impl Engine {
    /// One read of the round on the stage at `index`, which proposes and
    /// stands still: where it ended and is the stage's own, the stage waits
    /// on it from now on, its agent ended once quiet where one is kept open,
    /// so the settle's next step takes its end. Any other read changes
    /// nothing. A stage that its caller stopped waits on its caller's retry:
    /// neither a send back nor an accept of what an agent that was cut off
    /// proposed starts it. One that ended short cut off stands until its
    /// caller's retry or a newer act. True where it changed something.
    pub(crate) fn round_of_a_still_stage(
        &self,
        id: &PlaceId,
        held: &HeldState,
        index: usize,
    ) -> bool {
        if !stands_still(held, index) {
            return false;
        }
        let (Some(start), Ok(bound)) = (&held.stages[index].start, self.bound(&held.place)) else {
            return false;
        };
        let stage = &held.stages[index];
        let closed = stage.end.as_ref().and_then(|end| end.closed);
        let stopped = stage.state == StageState::Stopped
            || closed.is_some_and(|closed| closed.by == ClosedBy::Stopped);
        let read = self.round_of(held, &bound);
        // It is read again in a minute.
        if matches!(read, RoundRead::CouldNotRead { .. }) {
            return false;
        }
        if let Err(why) = self.tell_earlier_rounds(held, index, bound.claims.as_deref(), &read) {
            self.rounds_unread(held, &why);
            return false;
        }
        let own = match read {
            RoundRead::Waiting { .. } | RoundRead::CouldNotRead { .. } => None,
            RoundRead::Ended { end, acts } => {
                // One that its agent was told of by a message waits there for
                // the stage's next session.
                let told = end == RoundEnd::SentBack && self.told_send_back(held, index, &acts);
                let own = own_round(held, index, end, &acts).ok().filter(|_| !told);
                let own = own.map(|newest| (end, newest.entry));
                own.map(|own| (own, acts))
            }
        };
        let (own, acts) = own.unzip();
        let ends = ends_by_its_round(held);
        let reading = own
            .filter(|_| !start.exited())
            .map(|_| self.read_agent(id, start));
        let lives = reading.filter(|reading| reading.state != AgentState::Stopped);
        let came = waited_at_its_end(stage, start)
            || (own.is_some() && !self.lost_in_turn(held, index, start, lives.is_none()));
        let moves = own.is_some_and(|(end, entry)| match end {
            RoundEnd::Dropped => ends,
            RoundEnd::SentBack => !stopped,
            RoundEnd::Accepted => {
                let stands = |end| cut_off(end) || crate::uncarried::session_gone(end);
                let ended = stage.end.as_ref().is_some_and(stands) && took(stage, entry);
                (came && ends) || !(came || stopped || ended)
            }
        });
        if !moves {
            // The stage stands as it stood, and its agent hears of it later.
            let answers = own.is_some_and(|(end, _)| end != RoundEnd::SentBack);
            if let Some(acts) = acts.filter(|_| answers && !ends) {
                if let Err(why) = self.keep_untold(held, index, &acts) {
                    self.log(&why);
                }
            }
            self.store.wakes().round_goes_on(id);
            return false;
        }
        if lives.as_ref().is_some_and(|reading| !reading.quiet()) {
            return false;
        }
        let began = if came { began(start) } else { CUT_OFF };
        self.wait_on_round_from(id, index, start, lives.is_some(), began)
            .unwrap_or(false)
    }

    /// One read of the round the stage at `index` waits on. True where it
    /// took the round's end, so the settle steps on; false where the round
    /// goes on or the read could not run, which it records alone.
    pub(crate) fn read_round(&self, id: &PlaceId, index: usize) -> bool {
        let Some(read) = self.store.read(id) else {
            return false;
        };
        let held = read.state;
        if !waits_on_round(&held, index) {
            return false;
        }
        let mut unanswered = false;
        let read = match self.bound(&held.place) {
            Err(reason) => RoundRead::CouldNotRead { reason },
            Ok(bound) => match self.round_of(&held, &bound) {
                unread @ RoundRead::CouldNotRead { .. } => unread,
                // A round that ended while a newer version waits is told first.
                read => {
                    let claims = bound.claims.as_deref();
                    let told = self.tell_earlier_rounds(&held, index, claims, &read);
                    let owes = told.and_then(|()| match claims {
                        Some(claims) => self.stopped_unanswered(&held, index, claims, &read),
                        None => Ok(false),
                    });
                    match owes {
                        Ok(owes) => {
                            unanswered = owes;
                            read
                        }
                        Err(reason) => RoundRead::CouldNotRead { reason },
                    }
                }
            },
        };
        match read {
            // A talk that did not answer stays open and idle, and status says it.
            RoundRead::Waiting { .. } | RoundRead::Ended { .. }
                if unanswered && !open_claims(&held, index) =>
            {
                self.no_answer_to_the_notes(id, &held, index)
            }
            RoundRead::Waiting { versions } if !versions.is_empty() => {
                if !ends_by_its_round(&held) {
                    if let Err(why) = self.waited_with(id, &versions) {
                        self.log(&why);
                        return false;
                    }
                }
                self.ask(
                    id,
                    RoundNoted {
                        index,
                        found: RoundFound::Waiting(versions),
                    },
                );
                self.store.wakes().round_goes_on(id);
                false
            }
            RoundRead::CouldNotRead { reason } => {
                if idle_since(&held, index).is_some() {
                    self.rounds_unread(&held, &reason);
                }
                self.ask(
                    id,
                    RoundNoted {
                        index,
                        found: RoundFound::Unread(reason),
                    },
                );
                false
            }
            RoundRead::Ended { end, acts }
                if !ends_by_its_round(&held) && self.goes_idle(id, &held, index, end, &acts) =>
            {
                false
            }
            RoundRead::Ended { end, acts } => {
                let newest = match own_round(&held, index, end, &acts) {
                    Ok(newest) => newest,
                    Err(why) => return self.no_round_of_its_own(id, &held, index, why),
                };
                let round = held.stages[index].round.as_ref();
                let cut_off = round.is_some_and(|round| round.began == CUT_OFF);
                match end {
                    RoundEnd::Accepted if cut_off => {
                        self.accepted_cut_off(id, &held, index, &acts, newest.entry)
                    }
                    RoundEnd::Accepted => self.round_accepted(id, &held, index, newest.entry),
                    RoundEnd::SentBack => {
                        self.round_sent_back(id, &held, index, &acts, newest.entry)
                    }
                    RoundEnd::Dropped => self.round_dropped(id, &held, index, &acts, newest.entry),
                }
            }
            RoundRead::Waiting { .. } if answers_messages(&held, index) => {
                let taken = held.stages[index]
                    .round
                    .as_ref()
                    .and_then(|round| round.taken);
                self.stands_idle(id, &held, index, taken.unwrap_or_default());
                false
            }
            RoundRead::Waiting { .. } => {
                self.no_round_of_its_own(id, &held, index, NoRound::Nothing)
            }
        }
    }

    /// The round on the stage at `index` of an open elaboration ended by
    /// `acts`, as `end` says, where that leaves the stage as it stands: an
    /// accept or a drop, taken now or before, or a round that ended before the
    /// message that its agent answered. False where the round is still to be
    /// acted on: a send back that its agent was not told of, an accept of what an
    /// agent that was cut off proposed, or no round of the stage's own while
    /// it never took one.
    fn goes_idle(
        &self,
        id: &PlaceId,
        held: &HeldState,
        index: usize,
        end: RoundEnd,
        acts: &[RoundAct],
    ) -> bool {
        let stage = &held.stages[index];
        let cut_off = stage.round.as_ref().is_some_and(|of| of.began == CUT_OFF);
        let entry = match own_round(held, index, end, acts) {
            Ok(_) if cut_off && end == RoundEnd::Accepted => return false,
            Ok(_) if end == RoundEnd::SentBack && !self.told_send_back(held, index, acts) => {
                return false
            }
            Ok(newest) => newest.entry,
            Err(_) if answers_messages(held, index) => {
                let taken = stage.round.as_ref().and_then(|round| round.taken);
                taken.unwrap_or_default()
            }
            Err(_) => return false,
        };
        // Kept first, so that a stop between the two loses none.
        if let Err(why) = self.keep_untold(held, index, acts) {
            self.log(&why);
            return true;
        }
        self.stands_idle(id, held, index, entry);
        true
    }

    /// Records that the stage at `index` took the round whose newest act is in
    /// `entry` and stands idle, where it does not yet.
    fn stands_idle(&self, id: &PlaceId, held: &HeldState, index: usize, entry: u64) {
        self.rounds_read(held);
        self.ask(id, RoundAnswered { index, entry });
        self.store.wakes().round_goes_on(id);
    }

    /// The stage at `index` read no round of its own, as `why` says: it
    /// ends short in flume's words naming its place's origin, needing an
    /// answer, as a stuck stage ends, in one write where it still waits on
    /// its round. Its agent hibernated, so none is ended; its end is the
    /// one notice its place's recipients are sent, naming the command that
    /// clears it.
    fn no_round_of_its_own(
        &self,
        id: &PlaceId,
        held: &HeldState,
        index: usize,
        why: NoRound,
    ) -> bool {
        let Some(start) = held.stages[index].start.clone() else {
            return false;
        };
        let origin = self.round_named(held);
        let stage = &held.stages[index].name;
        let words = format!(
            "flume ended {stage} short: the store holds no round of its own on {origin}, since {}. To clear it, run `{}`, which starts {stage} again with a fresh agent.",
            why.words(stage),
            crate::ends::clear_command(held, stage)
        );
        let end = StageEnd {
            words: Some(words),
            needs: Some(StopKind::NeedsAnswer),
            no_round_on: held.place.claims_origin.clone(),
            ..self.read_out(held, &start, false)
        };
        self.ask(id, NoRoundOfItsOwn { index, end })
            .unwrap_or(false)
    }

    /// The agent of the stage of claims at `index`, which is no elaboration's
    /// talk, ended its turn with no answer to the notes that it was sent: the
    /// stage ends short in flume's words, as a stuck stage ends, with one notice
    /// that names the command by which its session is given the same notes again
    /// (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
    fn no_answer_to_the_notes(&self, id: &PlaceId, held: &HeldState, index: usize) -> bool {
        let Some(start) = held.stages[index].start.clone() else {
            return false;
        };
        let stage = &held.stages[index].name;
        let words = format!(
            "{NO_ANSWER} To give its session the same notes again, run `{}`.",
            crate::ends::clear_command(held, stage)
        );
        let end = StageEnd {
            words: Some(words),
            needs: Some(StopKind::NeedsAnswer),
            no_round_on: held.place.claims_origin.clone(),
            ..self.read_out(held, &start, false)
        };
        self.ask(id, NoRoundOfItsOwn { index, end })
            .unwrap_or(false)
    }

    /// The round on the stage at `index` ended accepted, its newest act in
    /// `entry`: the stage ends as it would have ended without proposing,
    /// delivered at the head it reads, or a conversation finished at its
    /// branch's head, in the one write that takes the round. Its
    /// hibernated session is not resumed.
    fn round_accepted(&self, id: &PlaceId, held: &HeldState, index: usize, entry: u64) -> bool {
        let Some(start) = held.stages[index].start.clone() else {
            return false;
        };
        let declared = held.declared(index);
        let (state, head, report) = if declared.talk() {
            let head = self
                .history
                .head(&held.place.repository, &held.place.branch)
                .unwrap_or_else(Revision::unread);
            (StageState::Finished, head, None)
        } else {
            let Ok(bound) = self.bound(&held.place) else {
                return false;
            };
            let facts = self.facts(held, &bound, Some(index));
            let state = crate::end::delivered_state(held, index, &facts);
            (state, facts.head, facts.report)
        };
        self.ended_with(id, &start.identity, state, head, report, Some(entry))
    }

    /// The round on the stage at `index`, whose agent was cut off before it
    /// came to the stage's end, ended accepted by `acts`, its newest act in
    /// `entry`: the accept holds, and the stage's own session goes on, resumed
    /// by its round with the acts as its prompt's words, in the one write
    /// that takes the round. An accept that resumed it once already resumes
    /// it no second time: the stage ends short cut off, as it does where its
    /// session cannot be resumed ([`Engine::end_cut_off`]).
    fn accepted_cut_off(
        &self,
        id: &PlaceId,
        held: &HeldState,
        index: usize,
        acts: &[RoundAct],
        entry: u64,
    ) -> bool {
        let by = match self.proposed_by(held) {
            Ok(by) => by,
            Err(why) => {
                self.log(&format!("the round of {id} is taken later: {why}"));
                return false;
            }
        };
        let proposed = acts_words(acts);
        if took(&held.stages[index], entry) {
            return self.end_cut_off(id, held, index, &proposed, CUT_OFF_AGAIN);
        }
        let words = accepted_words(&by, acts);
        let taken = Resuming::CutOff { entry, proposed };
        match self.resume_stage(id, index, ResumedBy::Round, Some(words), taken) {
            Ok(()) => {
                self.told_in_a_resume(id, acts);
                true
            }
            Err(why) => {
                self.log(&format!(
                    "the stage of the place {id} whose agent was cut off was not resumed: {why}"
                ));
                // Its start can have found that the session does not go on.
                self.store.read(id).is_some_and(|read| {
                    let end = read.state.stages[index].end.as_ref();
                    end.is_some_and(cut_off)
                })
            }
        }
    }

    /// Ends short the stage at `index`, whose agent was cut off and whose
    /// session does not go on, as `why` says, in flume's words with what it
    /// had `proposed`, needing an answer as a stuck stage does, with one
    /// notice that names the command that starts it again. True where this
    /// ended it.
    pub(crate) fn end_cut_off(
        &self,
        id: &PlaceId,
        held: &HeldState,
        index: usize,
        proposed: &str,
        why: &str,
    ) -> bool {
        let Some(start) = held.stages[index].start.clone() else {
            return false;
        };
        let origin = self.round_named(held);
        let stage = &held.stages[index].name;
        // Its session is there still, and the retry of a talk goes on with it.
        let again = match why == CUT_OFF_AGAIN && open_claims(held, index) {
            true => "goes on with its session".to_string(),
            false => format!("starts {stage} again with a fresh agent"),
        };
        let words = format!(
            "flume ended {stage} short: {WAS_CUT_OFF}, and its session does not go on, since {why}. What it had proposed on {origin} is decided and stands: {proposed}. More may be missing. To clear it, run `{}`, which {again}.",
            crate::ends::clear_command(held, stage)
        );
        let end = StageEnd {
            words: Some(words),
            needs: Some(StopKind::NeedsAnswer),
            no_round_on: held.place.claims_origin.clone(),
            ..self.read_out(held, &start, false)
        };
        self.ask(id, NoRoundOfItsOwn { index, end })
            .unwrap_or(false)
    }

    /// The round on the stage at `index` ended sent back by `acts`, its
    /// newest act in `entry`: the stage's own session resumed by its round,
    /// with flume's words of the send back and each note as its prompt's
    /// words, in the one write that takes the round.
    fn round_sent_back(
        &self,
        id: &PlaceId,
        held: &HeldState,
        index: usize,
        acts: &[RoundAct],
        entry: u64,
    ) -> bool {
        let by = match self.proposed_by(held) {
            Ok(by) => by,
            Err(why) => {
                self.log(&format!("the round of {id} is taken later: {why}"));
                return false;
            }
        };
        let words = sent_back_words(&by, acts);
        if let Err(why) = self.owe_an_answer(held, acts, &words, None) {
            self.log(&format!("the round of {id} is taken later: {why}"));
            return false;
        }
        let taken = Resuming::Round { entry };
        let resumed = self.telling(held, &format!("round {entry}"), &words, |words| {
            let words = Some(words.to_string());
            self.resume_stage(id, index, ResumedBy::Round, words, taken)
        });
        match resumed {
            Ok(()) => true,
            Err(why) => {
                self.log(&format!(
                    "the place {id}'s stage sent back was not resumed: {why}"
                ));
                false
            }
        }
    }

    /// The round on the stage at `index` ended dropped by `acts`, its
    /// newest act in `entry`: the place dropped as its caller's drop drops
    /// it, `over/dropped`, its end carrying flume's words naming each act
    /// and who made it, in the one write that takes the round. Its agent
    /// hibernated, so no agent is ended; the place's settle tidies it as
    /// any dropped place's
    /// (a-places-work-is-over-only-when-its-own-branch-landed-or-its-caller-dropped-it-or-declared-it-done,
    /// which departs from that claim by the person's drop alone).
    fn round_dropped(
        &self,
        id: &PlaceId,
        held: &HeldState,
        index: usize,
        acts: &[RoundAct],
        entry: u64,
    ) -> bool {
        let origin = self.round_named(held);
        self.over_when(
            id,
            Over::Dropped,
            Some(dropped_words(&origin, acts)),
            OverWith::RoundTaken { index, entry },
        )
    }
}

/// Takes the round the stage at `index` waits on, its newest act in
/// `entry`, at `now`, where it still waits on it and has not taken it: true
/// once recorded taken.
pub(crate) fn take(held: &mut HeldState, index: usize, entry: u64, now: Seconds) -> bool {
    waits_on_round(held, index)
        && !took(&held.stages[index], entry)
        && take_at_the_end(held, index, entry, now)
}

/// [`take`] for the accept that ends the stage at `index`, which can be the
/// one that resumed its agent after it was cut off.
pub(crate) fn take_at_the_end(
    held: &mut HeldState,
    index: usize,
    entry: u64,
    now: Seconds,
) -> bool {
    if !waits_on_round(held, index) {
        return false;
    }
    let Some(round) = held.stages[index].round.as_mut() else {
        return false;
    };
    if round.taken.is_some_and(|taken| entry < taken) {
        return false;
    }
    round.taken = Some(entry);
    round.ended = Some(now);
    round.unread = None;
    true
}

/// The words a stage sent back resumes with: that the person sent its
/// proposal back, each act of the round with who made it and its entry,
/// the person's own words on lines of their own, each note with its claim
/// and version, its paragraph, its words and its selected words between
/// the words before and after them, and that the agent proposes new
/// versions named as `by` says that do what the person asks and answer
/// each note, and then stops
/// (a-stage-that-proposes-waits-on-the-persons-round-in-boom). Where the
/// round has more than one act, the versions that a person's words are on
/// stand before them.
pub(crate) fn sent_back_words(by: &ProposedBy, acts: &[RoundAct]) -> String {
    format!(
        "{}\n\nPropose new versions {} that do what the person asks, answer each note there is with one of them, and then stop.",
        round_words(by.named(), acts),
        by.how()
    )
}

/// The words of the message by which a send back reaches the agent of a talk
/// that goes on: [`sent_back_words`], but that the talk goes on
/// (a-stages-end-takes-the-policy-auto-or-manual).
pub(crate) fn talk_sent_back_words(by: &ProposedBy, acts: &[RoundAct]) -> String {
    format!(
        "{}\n\nPropose new versions {} that do what the person asks, and answer each note there is with one of them. This talk goes on.",
        round_words(by.named(), acts),
        by.how()
    )
}

/// What the person did in a round that sent something back: each act, their
/// own words and each note, each of the two quoted, so that nothing in them
/// reads as flume's own voice.
fn round_words(origin: &str, acts: &[RoundAct]) -> String {
    let mut words = format!("The person's round on {origin} ended: your proposal was sent back.\n");
    for act in acts {
        let said = match persons_words(act) {
            Some(_) => act_closed(act),
            None => act_words(act),
        };
        words.push_str(&format!("\n- {said}"));
    }
    let asked: Vec<String> = acts
        .iter()
        .filter_map(|act| {
            let asked = persons_words(act)?;
            Some(if acts.len() > 1 {
                format!("On {}:\n{}", act.versions.join(", "), quoted(asked))
            } else {
                quoted(asked)
            })
        })
        .collect();
    if !asked.is_empty() {
        words.push_str(&format!(
            "\n\nThe person's words, quoted:\n\n{}",
            asked.join("\n\n")
        ));
    }
    let notes: Vec<&RoundNote> = acts.iter().flat_map(|act| &act.notes).collect();
    if !notes.is_empty() {
        words.push_str("\n\nThe person's notes:\n");
        for note in notes {
            words.push_str(&format!(
                "\n- {}@{}, paragraph {}{}, quoted:\n{}",
                note.claim,
                note.version,
                note.paragraph,
                on_the_words(note.selected.as_ref()),
                quoted(&note.words)
            ));
        }
    }
    words
}

/// The words that a stage whose agent was cut off resumes with, once the
/// person accepted what it had proposed: each act of the round, that they
/// hold, and that the agent proposes what is left named as `by` says, or
/// ends its turn where nothing is
/// (flume-reads-a-proposing-stages-round-at-each-settle-through-its-claims-seam).
pub(crate) fn accepted_words(by: &ProposedBy, acts: &[RoundAct]) -> String {
    let origin = by.named();
    let mut words = format!(
        "You were cut off before you came to the end of your work. The person's round on {origin} ended since, and what you had proposed was accepted:\n"
    );
    for act in acts {
        words.push_str(&format!("\n- {}", act_words(act)));
    }
    words.push_str(&format!(
        "\n\nThose versions stand: do not propose them again. Propose what is left of your work {}, and then stop. Where nothing is left, end your turn, and your stage is done.",
        by.how().trim_end_matches(',')
    ));
    words
}

/// The words of a place dropped by the person's round: the round's origin
/// and each act that ended it, with who made it, its entry, the versions
/// it closed and its reason.
pub(crate) fn dropped_words(origin: &str, acts: &[RoundAct]) -> String {
    format!(
        "the person's round on {origin} dropped the proposal: {}",
        acts_words(acts)
    )
}

/// Each act of a round in flume's words, on one line.
fn acts_words(acts: &[RoundAct]) -> String {
    let named: Vec<String> = acts.iter().map(act_words).collect();
    named.join("; ")
}

/// The words a person gave as the reason of `act`, none where an agent made
/// it or where they hold nothing.
fn persons_words(act: &RoundAct) -> Option<&str> {
    act.person.as_ref()?;
    let words = act.reason.as_deref()?.trim();
    (!words.is_empty()).then_some(words)
}

/// One act of a round in flume's words: what it did, by whom, in which
/// entry, the versions it closed, and its reason where it gives one.
fn act_words(act: &RoundAct) -> String {
    let mut words = act_closed(act);
    if let Some(reason) = &act.reason {
        words.push_str(&format!(" ({})", one_line(reason)));
    }
    words
}

/// The words that the next words of a stage's agent begin with, where the
/// person answered its versions under `origin` since it last heard: each of
/// `acts`, with its versions and who made it
/// (an-elaboration-stays-open-until-it-is-closed).
pub(crate) fn untold_words(origin: &str, acts: &[RoundAct]) -> String {
    let mut words = format!("Since you last heard, these were answered under {origin}:\n");
    for act in acts {
        words.push_str(&format!("\n- {}", act_words(act)));
    }
    words
}

/// Whether `words` hold `act` as [`untold_words`] gives it.
pub(crate) fn told_in(words: &str, act: &RoundAct) -> bool {
    words.contains(&format!("- {}", act_words(act)))
}

/// One act of a round in flume's words without its reason: what it did, by
/// whom, in which entry, and the versions it closed.
fn act_closed(act: &RoundAct) -> String {
    let by = act.person.as_deref().map_or_else(
        || "by its author".to_string(),
        |person| format!("by {person}"),
    );
    format!(
        "{} {by} in entry {}: {}",
        act.act.replace('_', " "),
        act.entry,
        act.versions.join(", ")
    )
}

/// Why a read found no round of the stage's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NoRound {
    /// No version of the origin waits, and no round of it ended.
    Nothing,
    /// The round that ended last ended before the stage's entry, an earlier
    /// place's of the same name, or sent back an earlier start.
    Before,
    /// The round that ended last is one the stage took already.
    Taken,
}

impl NoRound {
    fn words(self, stage: &str) -> String {
        match self {
            NoRound::Nothing => format!("{stage} proposed nothing under it"),
            NoRound::Before => {
                format!("the round that ended last there ended before this start of {stage} began")
            }
            NoRound::Taken => format!(
                "the round that ended last there is one {stage} took already, and it proposed nothing after it"
            ),
        }
    }
}

#[cfg(test)]
#[path = "tests/round.rs"]
mod tests;
