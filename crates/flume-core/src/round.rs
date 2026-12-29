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
//! A place whose current stage hibernates by its round is settled as an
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
//! as it would have ended, delivered at the head it reads or a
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

use crate::machine::asks::charts::{NoRoundOfItsOwn, RoundFound, RoundNoted};
use crate::machine::asks::merges::OverWith;
use crate::machine::asks::runs::Resuming;
use crate::open_sessions::agent_asks;
use crate::Engine;
use flume_seams::*;

/// The index of the place's current stage where it hibernates by the
/// person's round, waiting on it.
pub(crate) fn waits_on_round(held: &HeldState) -> Option<usize> {
    let index = held.current?;
    let stage = &held.stages[index];
    let by_round = stage
        .start
        .as_ref()
        .and_then(|start| start.hibernated.as_ref())
        .is_some_and(|hibernated| hibernated.why == HibernatedBy::Round);
    (held.phase == Phase::Live
        && stage.state == StageState::Hibernating
        && stage.round.is_some()
        && by_round)
        .then_some(index)
}

/// The index of the place's current stage where it proposes and stands
/// still, so no step of its own reads that the person's round on it ended:
/// its agent was lost, never began, was stopped, ended short with nothing
/// that its agent asks, or hibernates for another reason than its round. A
/// stage that waits for room starts, and goes on by itself. A talk stands
/// here only once it waited on its round, which its caller's finish began
/// (a-conversation-ends-only-on-its-callers-finish).
fn stands_still(held: &HeldState) -> Option<usize> {
    let index = held.current?;
    if held.phase != Phase::Live || held.chart.is_some() || held.place.claims_origin.is_none() {
        return None;
    }
    let stage = &held.stages[index];
    let start = stage.start.as_ref()?;
    let end = stage.end.as_ref();
    let still = match stage.state {
        StageState::Lost | StageState::NeverBegun | StageState::Stopped => start.exited(),
        // The agent let go of is ended before anything else.
        StageState::EndedShort => start.exited() || end.is_none_or(|end| end.closed.is_none()),
        StageState::Hibernating => waits_on_round(held).is_none(),
        _ => false,
    };
    let proposes =
        held.declared(index).proposes() || end.is_some_and(|end| end.no_round_on.is_some());
    (still && proposes && !agent_asks(held, index)).then_some(index)
}

/// Whether a settle of the place reads the person's round for its current
/// stage: one that waits on it, or that proposes and stands still.
pub(crate) fn reads_round(held: &HeldState) -> bool {
    waits_on_round(held)
        .or_else(|| stands_still(held))
        .is_some()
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
    let taken = stage.round.as_ref().and_then(|round| round.taken);
    if taken.is_some_and(|taken| newest.entry <= taken) {
        return Err(NoRound::Taken);
    }
    Ok(newest)
}

impl Engine {
    /// One read of the round on the stage at `index`, which proposes and
    /// stands still: where it ended and is the stage's own, the stage waits
    /// on it from now on, its agent ended once quiet where one is kept open,
    /// so the settle's next step takes its end. Any other read changes
    /// nothing. A send back starts no stage that its caller stopped, which
    /// waits on its caller's retry. True where it changed something.
    pub(crate) fn round_of_a_still_stage(
        &self,
        id: &PlaceId,
        held: &HeldState,
        index: usize,
    ) -> bool {
        if stands_still(held) != Some(index) {
            return false;
        }
        let (Some(start), Ok(bound)) = (&held.stages[index].start, self.bound(&held.place)) else {
            return false;
        };
        let stage = &held.stages[index];
        let closed = stage.end.as_ref().and_then(|end| end.closed);
        let stopped = stage.state == StageState::Stopped
            || closed.is_some_and(|closed| closed.by == ClosedBy::Stopped);
        let moves = match self.round_of(held, &bound) {
            RoundRead::Waiting { .. } => false,
            // It is read again in a minute.
            RoundRead::CouldNotRead { .. } => return false,
            RoundRead::Ended { end, acts } => {
                own_round(held, index, end, &acts).is_ok()
                    && !(stopped && end == RoundEnd::SentBack)
            }
        };
        if !moves {
            self.store.wakes().round_goes_on(id);
            return false;
        }
        let mut close = false;
        if !start.exited() {
            let reading = self.read_agent(id, start);
            close = reading.state != AgentState::Stopped;
            if close && !reading.quiet() {
                return false;
            }
        }
        self.wait_on_round(id, index, start, close).unwrap_or(false)
    }

    /// One read of the round the stage at `index` waits on. True where it
    /// took the round's end, so the settle steps on; false where the round
    /// goes on or the read could not run, which it records alone.
    pub(crate) fn read_round(&self, id: &PlaceId, index: usize) -> bool {
        let Some(read) = self.store.read(id) else {
            return false;
        };
        let held = read.state;
        if waits_on_round(&held) != Some(index) {
            return false;
        }
        let read = match self.bound(&held.place) {
            Err(reason) => RoundRead::CouldNotRead { reason },
            Ok(bound) => self.round_of(&held, &bound),
        };
        match read {
            RoundRead::Waiting { versions } if !versions.is_empty() => {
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
                self.ask(
                    id,
                    RoundNoted {
                        index,
                        found: RoundFound::Unread(reason),
                    },
                );
                false
            }
            RoundRead::Ended { end, acts } => {
                let newest = match own_round(&held, index, end, &acts) {
                    Ok(newest) => newest,
                    Err(why) => return self.no_round_of_its_own(id, &held, index, why),
                };
                match end {
                    RoundEnd::Accepted => self.round_accepted(id, &held, index, newest.entry),
                    RoundEnd::SentBack => {
                        self.round_sent_back(id, &held, index, &acts, newest.entry)
                    }
                    RoundEnd::Dropped => self.round_dropped(id, &held, index, &acts, newest.entry),
                }
            }
            RoundRead::Waiting { .. } => {
                self.no_round_of_its_own(id, &held, index, NoRound::Nothing)
            }
        }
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
        let origin = held.place.claims_origin.clone().unwrap_or_default();
        let stage = &held.stages[index].name;
        let words = format!(
            "flume ended {stage} short: the store holds no round of its own on {origin}, since {}. To clear it, run `{}`, which starts {stage} again with a fresh agent.",
            why.words(stage),
            crate::ends::clear_command(held, stage)
        );
        let end = StageEnd {
            words: Some(words),
            needs: Some(StopKind::NeedsAnswer),
            no_round_on: Some(origin),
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
        let origin = held.place.claims_origin.as_deref().unwrap_or_default();
        let words = sent_back_words(origin, acts);
        let taken = Resuming::Round { entry };
        match self.resume_stage(id, index, ResumedBy::Round, Some(words), taken) {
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
        let origin = held.place.claims_origin.as_deref().unwrap_or_default();
        self.over_when(
            id,
            Over::Dropped,
            Some(dropped_words(origin, acts)),
            OverWith::RoundTaken { index, entry },
        )
    }
}

/// Takes the round the stage at `index` waits on, its newest act in
/// `entry`, where it still waits on it and has not taken it: true once
/// recorded taken.
pub(crate) fn take(held: &mut HeldState, index: usize, entry: u64) -> bool {
    if waits_on_round(held) != Some(index) {
        return false;
    }
    let Some(round) = held.stages[index].round.as_mut() else {
        return false;
    };
    if round.taken.is_some_and(|taken| entry <= taken) {
        return false;
    }
    round.taken = Some(entry);
    round.unread = None;
    true
}

/// The words a stage sent back resumes with: that the person sent its
/// proposal back, each act of the round with who made it and its entry,
/// the person's own words on lines of their own, each note with its claim
/// and version, its paragraph, its words and its selected words between
/// the words before and after them, and that the agent proposes new
/// versions under the same origin that do what the person asks and answer
/// each note, and then stops
/// (a-stage-that-proposes-waits-on-the-persons-round-in-boom). Where the
/// round has more than one act, the versions that a person's words are on
/// stand before them.
pub(crate) fn sent_back_words(origin: &str, acts: &[RoundAct]) -> String {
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
                format!("On {}:\n{asked}", act.versions.join(", "))
            } else {
                asked.to_string()
            })
        })
        .collect();
    if !asked.is_empty() {
        words.push_str(&format!(
            "\n\nThe person's words:\n\n{}",
            asked.join("\n\n")
        ));
    }
    let notes: Vec<&RoundNote> = acts.iter().flat_map(|act| &act.notes).collect();
    if !notes.is_empty() {
        words.push_str("\n\nThe person's notes:\n");
        for note in notes {
            let on = match &note.selected {
                Some(selected) => format!(
                    ", on the words \"{}\" in \"{}{}{}\"",
                    selected.words, selected.before, selected.words, selected.after
                ),
                None => String::new(),
            };
            words.push_str(&format!(
                "\n- {}@{}, paragraph {}{on}: {}",
                note.claim, note.version, note.paragraph, note.words
            ));
        }
    }
    words.push_str(&format!(
        "\n\nPropose new versions under the origin {origin} that do what the person asks, answer each note there is with one of them, and then stop."
    ));
    words
}

/// The words of a place dropped by the person's round: the round's origin
/// and each act that ended it, with who made it, its entry, the versions
/// it closed and its reason.
pub(crate) fn dropped_words(origin: &str, acts: &[RoundAct]) -> String {
    let named: Vec<String> = acts.iter().map(act_words).collect();
    format!(
        "the person's round on {origin} dropped the proposal: {}",
        named.join("; ")
    )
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
        words.push_str(&format!(" ({reason})"));
    }
    words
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
