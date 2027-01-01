//! How the elaboration that a place runs stands, as status and the place's
//! line give it: its agent works, it waits on the person, it is open and idle
//! since a time, or it was closed
//! (an-elaboration-stays-open-until-it-is-closed,
//! rollway-keeps-each-elaborations-life-and-the-place-that-runs-it).

use crate::chart::{first_at, unstarted, works};
use crate::held::waiting_now;
use crate::line::SEPARATOR;
use crate::machine::asks::merges::OverWith;
use crate::machine::asks::runs::{
    give_word, stands_at, waits_for_finish, waits_for_word, StageEnded,
};
use crate::machine::decide::{Decides, Step};
use crate::round::{idle_since, waits_on_round};
use crate::talk_round::{open_talk, sleeping_claims};
use crate::{Act, Answer, ElaborationStands, ElaborationStatus, Engine};
use flume_seams::*;

/// Whether the stage declared as `declared` runs no more once an elaboration
/// was closed as `closed` says: it talks, or it delivers claims, and nobody is
/// there to answer it.
pub(crate) fn passes_in(closed: Option<&ClosedHeld>, declared: &Stage) -> bool {
    closed.is_some() && (declared.talk() || declared.proposes())
}

/// [`passes_in`] of the place `held`.
pub(crate) fn passes(held: &HeldState, declared: &Stage) -> bool {
    passes_in(held.closed.as_ref(), declared)
}

/// The stage of a kind with no statechart that comes after the one at `index`,
/// past each that a close passes over; none where it is the last to run.
pub(crate) fn next_stage(held: &HeldState, index: usize) -> Option<usize> {
    (index + 1..held.stages.len()).find(|later| !passes(held, held.declared(*later)))
}

/// Whether no stage of `held` started yet.
fn none_started(held: &HeldState) -> bool {
    held.stages.iter().all(|stage| stage.starts == 0)
}

/// Whether the live place `held`, whose elaboration was closed, runs nothing
/// more: the close says that no later stage runs, or it came before any stage
/// started.
pub(crate) fn runs_nothing_more(held: &HeldState) -> bool {
    let closed = held.closed.as_ref();
    held.phase == Phase::Live
        && closed.is_some_and(|closed| !closed.later_stages || none_started(held))
}

/// Whether the place `held` stands at its stage at `index`: the current one, or
/// a session of a state that its statechart is in.
fn is_at(held: &HeldState, index: usize) -> bool {
    match held.chart {
        Some(_) => works(held, index),
        None => held.current == Some(index),
    }
}

/// Closes the elaboration that `held` runs, as `closed` says. Each later stage
/// that talks or delivers claims is passed over. A stage that the place stands
/// at and that no agent runs in is finished: one that was stopped or refused,
/// one that waits to start again, and one that waits for its caller's word. One
/// whose agent runs, sleeps, was lost or waits on an answer ends by its own
/// end, which comes in the same write.
///
/// The place's event of the close is read back by the same function, so its
/// state says nothing that the event does not.
pub(crate) fn close(held: &mut HeldState, closed: ClosedHeld) {
    held.closed = Some(closed);
    for index in 0..held.stages.len() {
        let (at, passed) = (is_at(held, index), passes(held, held.declared(index)));
        let word = held.declared(index).waits_for_word();
        let simple = held.chart.is_none();
        let stage = &mut held.stages[index];
        let waits = unstarted(stage.state);
        let over = match stage.state {
            StageState::Stopped | StageState::Refused | StageState::Repeating => at,
            StageState::Delivered => at && word,
            _ => waits && ((passed && (at || simple)) || (at && stage.starts > 0)),
        };
        if over {
            stage.room = None;
            match stage.state {
                StageState::Delivered => give_word(held, index),
                _ => stage.state = StageState::Finished,
            }
        } else if stage.state == StageState::WaitingOnCaller {
            stage.state = StageState::NotReached;
        }
    }
    // The close is the word too that a statechart whose run is over waits for
    // before it is submitted.
    while let Some(index) = waits_for_finish(held) {
        give_word(held, index);
    }
}

/// Why a finish of the place `held` that gives no fact of a close is refused:
/// the end of a place ends no elaboration.
pub(crate) fn finish_closes_nothing(held: &HeldState) -> Option<String> {
    let id = held.place.elaboration.as_ref()?;
    let open = held.closed.is_none() && matches!(held.phase, Phase::Making { .. } | Phase::Live);
    open.then(|| {
        format!(
            "the place {} runs the elaboration {id}, which no finish alone ends: close it on its page or with Rollway's command, which gives flume whether the later stages run and the entry of Boom's log, by --later-stages <run|skip> and --boom-entry <number>",
            held.place.id
        )
    })
}

/// The close of the elaboration of a place, in one turn: the finish that holds
/// both facts of the close, and the end of each stage in `ended`. The first
/// close counts (every-act-of-flume-is-safe-to-repeat).
#[derive(Clone, Debug)]
pub(crate) struct PlaceClosed {
    pub close: CloseFacts,
    pub by: Option<String>,
    pub forced: bool,
    /// The end of each stage whose agent runs, sleeps, was lost or waits on an
    /// answer.
    pub ended: Vec<StageEnded>,
    /// The head of the place's branch, none where it was not read.
    pub head: Option<Revision>,
}

impl Decides for PlaceClosed {
    /// Whether this close is the one that counts, or why nothing was closed.
    type Told = Result<bool, String>;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<Self::Told> {
        if held.closed.is_some() {
            return Step::Keep(Ok(false));
        }
        if held.phase != Phase::Live {
            return Step::Keep(Err(format!("the place {} is not live", held.place.id)));
        }
        let ends = to_end(held);
        let named = |index: &usize| {
            let start = held.stages[*index].start.as_ref();
            start.is_some_and(|start| self.ended.iter().any(|of| of.identity == start.identity))
        };
        if ends.len() != self.ended.len() || !ends.iter().all(named) {
            return Step::Keep(Err(format!(
                "the place {} moved on before its elaboration was closed",
                held.place.id
            )));
        }
        held.asks.push(CallerAsk::Finish {
            stage: ends.first().copied(),
            words: None,
            by: self.by.clone(),
            forced: self.forced,
            close: Some(self.close),
            head: self.head.clone(),
        });
        if let Some(index) = waits_for_word(held) {
            stands_at(held, index, self.head.as_ref(), now);
        }
        let word = waits_for_finish(held).is_some();
        close(
            held,
            ClosedHeld {
                later_stages: self.close.runs_later_stages,
                boom_entry: self.close.boom_entry,
                by: self.by.clone(),
                at: now,
            },
        );
        for (index, ended) in ends.iter().zip(&self.ended) {
            // Since when its agent is quiet is this computer's own reading, as
            // at any finish of a question.
            let quiet = held.stages[*index].start.as_ref();
            let quiet = quiet.and_then(|start| start.first_quiet);
            if !ended.decide(held, now).told() {
                return Step::Keep(Err(format!(
                    "the stage {} of {} did not end",
                    held.stages[*index].name, held.place.id
                )));
            }
            if let Some(start) = held.stages[*index].start.as_mut() {
                start.first_quiet = quiet;
            }
        }
        // A take of an answer goes with its question.
        for end in &mut held.ends {
            if end.answer.is_none() {
                end.claim = None;
            }
        }
        let nothing_more = runs_nothing_more(held);
        let done = held.current.is_some_and(|current| {
            let state = held.stages[current].state;
            next_stage(held, current).is_none()
                && matches!(state, StageState::Finished | StageState::Delivered)
        });
        let simple = held.chart.is_none() && held.place.kind.lands;
        if word || (simple && (nothing_more || done)) {
            held.submission.due = !nothing_more;
            held.submission.cut_off = false;
            held.submission.unanswered = None;
        }
        Step::Write(Ok(true))
    }
}

/// The index of each stage of `held` that a close ends by an end of its run.
fn to_end(held: &HeldState) -> Vec<usize> {
    let ends = |index: &usize| {
        let stage = &held.stages[*index];
        let open = stage.state.running()
            || matches!(
                stage.state,
                StageState::Lost | StageState::Hibernating | StageState::EndedShort
            );
        open && stage.start.is_some() && is_at(held, *index)
    };
    (0..held.stages.len()).filter(ends).collect()
}

/// A close of an elaboration as it is asked of its place.
#[derive(Clone, Debug)]
pub(crate) struct Closing {
    pub close: CloseFacts,
    pub by: Option<String>,
    /// Whether an agent that works is ended too.
    pub forced: bool,
    /// The id of the request that asks it; none where a caller does.
    pub cause: Option<String>,
}

impl Engine {
    /// Closes the elaboration of `place`, as Rollway's command does on a drive
    /// with no cloud: with both facts of the close, by `by` where they gave a
    /// name, once its agent is quiet or when `force` says so
    /// (rollway-keeps-each-elaborations-life-and-the-place-that-runs-it). A
    /// place of no elaboration is refused, and so is one of the two facts with
    /// no other, and neither changes anything.
    pub fn finish_closing(
        &self,
        place: &PlaceId,
        force: bool,
        later_stages: Option<bool>,
        boom_entry: Option<i64>,
        by: Option<String>,
    ) -> Answer {
        let close = match (later_stages, boom_entry) {
            (Some(runs_later_stages), Some(boom_entry)) => CloseFacts {
                runs_later_stages,
                boom_entry,
            },
            (given, _) => {
                let (given, lacks) = match given {
                    Some(_) => ("--later-stages", "--boom-entry"),
                    None => ("--boom-entry", "--later-stages"),
                };
                return Answer::refused(format!(
                    "{given} closes an elaboration only together with {lacks}, so nothing was closed"
                ));
            }
        };
        self.settle_attended();
        let Some(read) = self.store.read(place) else {
            return Answer::refused(self.no_place(place));
        };
        if read.state.place.elaboration.is_none() {
            return Answer::refused(format!(
                "the place {place} runs no elaboration, so there is none to close: finish it with neither --later-stages nor --boom-entry"
            ));
        }
        drop(read);
        let closing = Closing {
            close,
            by: by.or_else(|| self.giver(None)),
            forced: force,
            cause: None,
        };
        match self.close_elaboration(place, &closing) {
            Ok(_) => self.acted(Act::Finish, place),
            Err(why) => Answer::refused(why),
        }
    }

    /// Closes the elaboration of `place`: the finish and the end of its running
    /// stage in one write, then its agent ended, and then the settle, which
    /// withdraws what waits and goes on to the next stage. Whether this close is
    /// the one that counts, or why nothing was closed. An agent that did not
    /// end is ended by a later settle.
    pub(crate) fn close_elaboration(
        &self,
        place: &PlaceId,
        closing: &Closing,
    ) -> Result<bool, String> {
        let settling = self.settling(place, true);
        let Some(read) = self.store.read(place) else {
            return Err(self.no_place(place));
        };
        let held = read.state;
        match &held.phase {
            _ if held.closed.is_some() => return Ok(false),
            Phase::Live => {}
            Phase::Making { .. } => {
                return Err(format!("the place {place} is still being made"));
            }
            _ => return Err(format!("the work of the place {place} is over")),
        }
        let ends = to_end(&held);
        let starts = ends
            .iter()
            .filter_map(|index| held.stages[*index].start.as_ref());
        let starts: Vec<&StartHeld> = starts.collect();
        let head = self
            .history
            .head(&held.place.repository, &held.place.branch);
        let mut lives = vec![];
        for start in &starts {
            let reading = (!start.exited()).then(|| self.read_agent(place, start));
            let Some(reading) = reading.filter(|of| of.state != AgentState::Stopped) else {
                continue;
            };
            if !reading.quiet() && !closing.forced {
                return Err(format!(
                    "the agent {} is not quiet; ask again forced to close its elaboration",
                    start.identity
                ));
            }
            lives.push(*start);
        }
        let ended = starts.iter().map(|start| StageEnded {
            identity: start.identity.clone(),
            state: StageState::Finished,
            head: head.clone().unwrap_or_else(Revision::unread),
            report: None,
            last_words: self.words_recorded(place, &start.identity),
            words: None,
            lines: self.store.made(place),
            round: None,
        });
        let closed = PlaceClosed {
            close: closing.close,
            by: closing.by.clone(),
            forced: closing.forced,
            ended: ended.collect(),
            head,
        };
        let told = match &closing.cause {
            Some(cause) => self.ask_caused(place, cause, closed)?,
            None => self.ask_or_why(place, closed)?,
        };
        let counts = told.ok_or_else(|| self.no_place(place))??;
        for start in lives {
            if let Err(why) = self.close_agent(place, start) {
                self.log(&format!(
                    "the elaboration of {place} was closed, and its agent {} did not end: {why}; a settle ends it",
                    start.identity
                ));
            }
        }
        drop(settling);
        self.settle_place(place);
        Ok(counts)
    }

    /// Withdraws what waits on the origin of the place `id`, whose elaboration
    /// was closed, once the agent of its talk ended, and keeps what the claim
    /// store did not take. Whether it asked, or nothing is left to ask.
    pub(crate) fn withdraw_closed(&self, id: &PlaceId) -> bool {
        let Some(held) = self.store.read(id).map(|read| read.state) else {
            return true;
        };
        if held.closed.is_none() || held.phase != Phase::Live || self.withdrew_at_the_close(id) {
            return true;
        }
        let mut stages = 0..held.stages.len();
        let left = stages.any(|index| crate::settle::left_by_finish(&held, index).is_some());
        if left || self.bound(&held.place).is_err() {
            return false;
        }
        let owed = self.drafts_owed(&held, &mut crate::Tidied::default());
        self.keep_withdrawn(id, owed);
        true
    }

    /// Ends the place `held`, whose elaboration was closed and which runs
    /// nothing more, as a drop does, once each agent of it ended. True where it
    /// changed something.
    pub(crate) fn end_closed(&self, id: &PlaceId, held: &HeldState) -> bool {
        let lives = |index: &usize| {
            let start = held.stages[*index].start.as_ref();
            start.is_some_and(|start| !start.exited())
        };
        if let Some(index) = (0..held.stages.len()).find(lives) {
            return self.end_finished(id, held, index);
        }
        let by = held.closed.as_ref().and_then(|closed| closed.by.as_deref());
        let by = by.map_or(String::new(), |by| format!(" by {by}"));
        let words = match none_started(held) {
            true => format!("its elaboration was closed{by} before a stage of it started"),
            false => format!("its elaboration was closed{by}, and no later stage runs"),
        };
        self.over_or_why(id, Over::Dropped, Some(words), OverWith::Nothing)
            .unwrap_or_else(|why| {
                self.log(&why);
                false
            })
    }

    /// Why the stage at `index` of the place `held` starts no agent: its
    /// elaboration was closed, or a request to close names its launch before
    /// any stage of it started. None where it can start, and where the store's
    /// requests cannot be read, as a command's engine's cannot
    /// (rollway-keeps-each-elaborations-life-and-the-place-that-runs-it).
    pub(crate) fn closed_before(&self, held: &HeldState, index: usize) -> Option<String> {
        let place = &held.place;
        let id = place.elaboration.as_ref()?;
        if held.closed.is_some() {
            let over = runs_nothing_more(held) || passes(held, held.declared(index));
            return over.then(|| {
                format!(
                    "the elaboration {id} of the place {} was closed, so its stage {} starts no more",
                    place.id, held.stages[index].name
                )
            });
        }
        if !none_started(held) {
            return None;
        }
        let launch = self.store.place_state(&place.id)?.launch_id()?;
        let requests = self.drive_of(place).close_requests().ok()?;
        let asked = requests.iter().any(|request| request.launch == launch);
        asked.then(|| {
            format!(
                "the elaboration {id} was closed before the place {} started a stage, so none starts",
                place.id
            )
        })
    }

    /// The elaboration of the place `held` as it stands, none for a place of
    /// none. `waits` says that a terminal reads the agent of a talk waiting for
    /// input, which the held state does not say of a talk that never
    /// hibernates.
    pub(crate) fn elaboration_status(
        &self,
        held: &HeldState,
        waits: bool,
    ) -> Option<ElaborationStatus> {
        let id = held.place.elaboration.clone()?;
        let kept = self.rounds_kept(held);
        let mut status = ElaborationStatus {
            id,
            stands: ElaborationStands::Works,
            since: None,
            waiting: vec![],
            untold: kept.untold,
            unanswered: vec![],
            unread: kept.unread,
            closed_by: None,
            passed_over: vec![],
            owed: None,
        };
        if let Some(closed) = &held.closed {
            status.stands = ElaborationStands::Closed;
            status.since = Some(closed.at);
            status.closed_by.clone_from(&closed.by);
            let over = held.stages.iter().enumerate();
            let over = over.filter(|(index, stage)| {
                stage.starts == 0
                    && stage.state == StageState::Finished
                    && passes(held, held.declared(*index))
            });
            status.passed_over = over.map(|(_, stage)| stage.name.clone()).collect();
            // Of a place whose work is over, the reason that keeps it says it.
            status.owed = kept.owed.filter(|_| held.phase == Phase::Live);
            // They went with the talk.
            status.untold.clear();
            status.unread = None;
            return Some(status);
        }
        if held.phase != Phase::Live {
            return Some(status);
        }
        let on_round = |held: &HeldState, index| {
            waits_on_round(held, index) && idle_since(held, index).is_none()
        };
        let idles = |held: &HeldState, index| idle_since(held, index).is_some();
        // While they wait at its address, the agent has yet to read them.
        let unanswered = || match self.notes_owed(held) {
            Some(_) => kept.unanswered.clone(),
            None => vec![],
        };
        if let Some(index) = first_at(held, on_round) {
            let round = held.stages[index].round.clone().unwrap_or_default();
            status.stands = ElaborationStands::Waits;
            status.since = Some(round.since);
            status.waiting = round.waiting;
            status.unanswered = unanswered();
        } else if let Some(waiting) = waiting_now(held, None) {
            status.stands = ElaborationStands::Waits;
            status.since = waiting.on.since;
        } else if let Some(index) = first_at(held, idles) {
            status.stands = ElaborationStands::Idle;
            status.since = idle_since(held, index);
            status.unanswered = unanswered();
        } else if let Some(index) = open_talk(held).or_else(|| sleeping_claims(held)) {
            let stage = &held.stages[index];
            let start = stage.start.as_ref()?;
            let asleep = start.hibernated.as_ref().map(|of| of.since);
            let quiet = asleep.or(start.first_quiet);
            // One that delivers claims is read idle by a settle alone, which
            // first takes what it proposed.
            if waits && held.declared(index).talk() || quiet.is_some() {
                status.stands = match kept.waits.is_empty() {
                    true => ElaborationStands::Idle,
                    false => ElaborationStands::Waits,
                };
                status.since = quiet.max(kept.answered_at);
                status.unanswered = unanswered();
                status.waiting = kept.waits;
            }
        }
        Some(status)
    }
}

/// The state `state` of a live place's line, as [`crate::line::state_words`]
/// gives it, with how its elaboration stands: in place of the words of an agent
/// that is asleep or in conversation, and beside any others once it was closed.
pub(crate) fn state_with(state: String, of: Option<&ElaborationStatus>) -> String {
    let Some(of) = of else {
        return state;
    };
    let quiet = [
        "in conversation",
        "hibernating",
        "waits on the person's round",
    ];
    match of.stands {
        ElaborationStands::Closed => format!("{state}{SEPARATOR}{}", of.words()),
        ElaborationStands::Waits | ElaborationStands::Idle if quiet.contains(&state.as_str()) => {
            of.words()
        }
        _ => state,
    }
}
