//! A decided change of a place in events. A decision leaves the place's
//! state as it is to be, and [`write`] writes the event of each difference
//! from the state that the turn began with. The facts that no event says
//! are named in one list, [`unsaid`]; for each other fact the turn's state,
//! folded from the events, is the decided one, or the write is refused
//! (each-event-of-a-place-holds-its-own-facts,
//! each-place-is-a-state-machine-built-from-its-events).

use super::files::{EntryBefore, Hibernates, ResumeFile, Sending, StartFile};
use super::state::OpenWait;
use super::turn::{Given, Start, Turn, Wait};
use crate::submit::fix_round_of;
use flume_events::v10;
use flume_seams::*;

/// How long each act of the place may run, by its kind.
pub(crate) const MAKES: Seconds = 10 * 60;
const OPENS: Seconds = 150;
pub(super) const CLOSES: Seconds = 60;
const HANDS: Seconds = 10 * 60;
const SUBMITS: Seconds = 10 * 60;
const TAKES: Seconds = 10 * 60;

/// Writes the events that bring the turn's state to `next`, or says which
/// facts of `next` none of them gives.
pub fn write(turn: &mut Turn, next: &HeldState) -> Result<(), String> {
    turn.reads_signed(next);
    record(turn, next);
    made(turn, next);
    waits_over(turn, next);
    asked(turn, next);
    chart(turn, next);
    for index in 0..next.stages.len() {
        ended_runs(turn, next, index);
    }
    claims(turn, next);
    let failed = turn.submission.verdict != next.submission.verdict
        && matches!(
            next.submission.verdict,
            Some(Verdict::Failed { .. } | Verdict::Conflict { .. })
        );
    outcomes(turn, next);
    words_left(turn, next);
    sent_back(turn, next, failed);
    acts(turn, next);
    for index in 0..next.stages.len() {
        stage(turn, next, index);
    }
    for index in 0..next.stages.len() {
        closed(turn, next, index);
    }
    prompts_over(turn);
    reported(turn, next);
    beside(turn, next);
    over(turn, next);
    questions(turn, next);
    answers_over(turn, next);
    waits(turn, next);
    looks(turn, next);
    let mut told = turn.state().held.clone();
    unsaid(next, &mut told);
    let next = &traced(next, &told);
    // The events of the write have its time. A time that the decision read
    // since the place's last event, for what these events say, is that time.
    let read = turn.last_event()..=turn.now();
    let one_time = |told: &serde_json::Value, next: &serde_json::Value| {
        told.as_u64() == Some(turn.now()) && next.as_u64().is_some_and(|at| read.contains(&at))
    };
    match differences_but(&told, next, &one_time) {
        differ if differ.is_empty() => Ok(()),
        differ => Err(format!(
            "no event says what the change of the place {} makes of {}",
            next.place.id,
            differ.join(", ")
        )),
    }
}

/// `next` with the trace and the spans of `told`, which the events make and
/// what is decided names none of, and without the asks that it took, which
/// are said by an event each. A time that says nothing goes: since when a
/// submission waits that waits for nothing, and since when a stage stands
/// that was not reached. A wait or a state with no time has that of its event.
fn traced(next: &HeldState, told: &HeldState) -> HeldState {
    let mut next = next.clone();
    next.asks.clear();
    next.trace.clone_from(&told.trace);
    for (stage, told) in next.stages.iter_mut().zip(&told.stages) {
        if let (Some(start), Some(told)) = (&mut stage.start, &told.start) {
            start.span.clone_from(&told.span);
        }
        let unreached = |of: &StageHeld| of.state == StageState::NotReached;
        if stage.since.is_none() || (unreached(stage) && unreached(told)) {
            stage.since = told.since;
        }
        if stage.state == StageState::WaitingForRoom && stage.wait_recorded.is_none() {
            stage.wait_recorded = told.wait_recorded;
        }
    }
    let ours = &mut next.submission;
    match ours.waiting {
        None => ours.waiting_since = None,
        Some(_) => ours.waiting_since = ours.waiting_since.or(told.submission.waiting_since),
    }
    next
}

/// A turn that makes the place `next`, launched under `lease` where it is
/// given with the parameters `params`.
pub fn launch<'a>(
    next: &HeldState,
    lease: Option<&LeaseFacts>,
    params: Option<&str>,
    given: Given<'a>,
) -> Result<Turn<'a>, String> {
    let mut turn = Turn::launching(next, lease, params, given)?;
    turn.registered(&next.place.id, &next.place.repository, &next.place.location);
    for (at, checkout) in next.place.checkouts.iter().enumerate() {
        let from = checkout.base_from.ok_or_else(|| {
            format!(
                "the launch of {} does not say where the base of its checkout of {} was read",
                next.place.id, checkout.repository
            )
        })?;
        turn.checkout_added(at, checkout, from);
        turn.checkout_registered(at, &checkout.repository, &checkout.folder);
    }
    turn.act_started(v10::CallType::CreateWorktree, None, MAKES);
    if let Some(chart) = &next.chart {
        turn.transition("start", &chart.state);
    }
    write(&mut turn, next).map_err(|why| format!("{why}; {}", first(next)))?;
    Ok(turn)
}

/// What comes first where a place with a history, as an older flume's, is
/// refused for a fact that no event gives by itself.
fn first(next: &HeldState) -> &'static str {
    let ours = &next.submission;
    if ours.submitting || ours.cut_off {
        "take the place once the merge queue answered its submission"
    } else if !ours.earlier.is_empty() {
        "take the place once the merge queue ended its earlier submissions"
    } else if next.stages.iter().any(|stage| stage.untaken.is_some()) {
        "take the place once an agent began with what its retry gave it"
    } else {
        "have the flume that the place is in settle it or retry its stage, then take it"
    }
}

/// The place's own record: its priority, its amendments, its stream, and the revisions that
/// it and its checkouts stand at.
fn record(turn: &mut Turn, next: &HeldState) {
    if turn.place.id != next.place.id {
        let place = &next.place;
        turn.registered(&place.id, &place.repository, &place.location);
    }
    if (turn.priority, &turn.priority_from) != (next.priority, &next.priority_from) {
        turn.priority_changed(next.priority, &next.priority_from);
    }
    let known = turn.amendments.len();
    for of in next.amendments.iter().skip(known) {
        turn.amendment_kept(&of.amendment);
    }
    if turn.place.stream != next.place.stream {
        turn.stream_changed(&next.place.stream);
    }
    let moved = turn.place.base_revision != next.place.base_revision
        || turn.place.base_from != next.place.base_from;
    if let Some(from) = next.place.base_from.filter(|_| moved) {
        turn.base_changed(&next.place.base_revision, from);
    }
    for (at, checkout) in next.place.checkouts.iter().enumerate() {
        let Some(was) = turn.place.checkouts.get(at).cloned() else {
            continue;
        };
        let moved = was.moved_at != checkout.moved_at || was.revision != checkout.revision;
        if let Some(from) = checkout.base_from.filter(|_| moved) {
            turn.checkout_moved(at, &checkout.revision, from);
        }
        if let Some(unmoved) = checkout
            .unmoved
            .as_ref()
            .filter(|_| was.unmoved != checkout.unmoved)
        {
            turn.checkout_unmoved(at, unmoved.tip.as_ref(), &unmoved.reason);
        }
    }
}

/// The place made: its readiness, and its worktree.
fn made(turn: &mut Turn, next: &HeldState) {
    let changed = turn.readiness != next.readiness;
    // A readiness that ran again and failed as it did before holds its stage
    // back again.
    let held_again = turn.stages.iter().zip(&next.stages).any(|(was, stage)| {
        was.state != stage.state && stage.state == StageState::WaitingOnReadiness
    });
    let ran = next.asks.contains(&CallerAsk::Ended(PlaceAct::Setup));
    let begins = next.asks.contains(&CallerAsk::Begins(PlaceAct::Setup));
    if ran || (!begins && (changed || held_again) && !next.readiness.steps.is_empty()) {
        let act = turn.place_act(PlaceAct::Setup);
        // A readiness that ran again gives all its steps again.
        let known = turn.readiness.steps.len();
        let goes_on = changed && next.readiness.steps.starts_with(&turn.readiness.steps);
        let new = if goes_on { known } else { 0 };
        for step in next.readiness.steps.iter().skip(new) {
            turn.readiness_step(&act, step);
        }
        let result = match next.readiness.failed() {
            Some(_) => v10::CallOutcome::Failed,
            None => v10::CallOutcome::Done,
        };
        turn.act_ended(&act, result, None);
    }
    let making = matches!(turn.phase, Phase::Making { .. });
    if making && !matches!(next.phase, Phase::Making { .. }) && next.phase == Phase::Live {
        let act = turn.made();
        let place = &next.place;
        let at = place.take_up.as_ref().unwrap_or(&place.base_revision);
        turn.created(&act, at);
    }
}

/// What a caller asked: each retry, stop and finish, and each answer of a
/// decision.
fn asked(turn: &mut Turn, next: &HeldState) {
    for ask in &next.asks {
        // A retry ends each wait for room that stands where it starts over.
        if let CallerAsk::Retry {
            stage: Some(retried),
            ..
        } = ask
        {
            for index in 0..turn.stages.len() {
                let starts_over = turn.chart.is_none() || index == *retried;
                if starts_over && turn.stages[index].wait_recorded.is_some() {
                    turn.room_wait_ended(index);
                }
            }
        }
        // So does the close of an elaboration where a stage that waits is
        // passed over.
        if let CallerAsk::Finish { close: Some(_), .. } = ask {
            for (index, stage) in next.stages.iter().enumerate() {
                let waited = turn.stages.get(index);
                let waited = waited.is_some_and(|was| was.wait_recorded.is_some());
                if waited && stage.state != StageState::WaitingForRoom {
                    turn.room_wait_ended(index);
                }
            }
        }
        turn.caller_asked(ask);
    }
    if let Some(chart) = &next.chart {
        let known = turn.chart.as_ref().map_or(0, |chart| chart.answers.len());
        for answer in chart.answers.iter().skip(known) {
            turn.decision_answered(answer, &[]);
        }
    }
}

/// A statechart's transitions, the work that it sent back, and the
/// sessions of each stage entered.
fn chart(turn: &mut Turn, next: &HeldState) {
    let (Some(was), Some(chart)) = (turn.chart.clone(), &next.chart) else {
        return;
    };
    if was.state != chart.state {
        let known = was.state.applied.len().min(chart.state.applied.len());
        let new: Vec<String> = chart.state.applied[known..].to_vec();
        if new.is_empty() {
            let id = turn.new_id();
            turn.transition(&id, &chart.state);
        }
        for id in new {
            turn.transition(&id, &chart.state);
        }
    }
    // The stage that works next on what the submission, or the stage at a
    // path, sent back.
    let goes_to = |by: Option<&str>| {
        next.asks.iter().find_map(|ask| match ask {
            CallerAsk::SentBack { found_by, to } if found_by.as_deref() == by => to.clone(),
            _ => None,
        })
    };
    let mut count = send_backs(turn);
    let submission = next.submission.send_backs != turn.submission.send_backs;
    if submission {
        count += 1;
        let words = turn.chart.as_ref().and_then(|chart| chart.words.clone());
        turn.sent_back(
            v10::SentBackSource::Submission,
            goes_to(None).as_deref(),
            count,
            words.as_deref(),
        );
    }
    for (path, stage) in &chart.stages {
        let held = was.stages.get(path).cloned().unwrap_or_default();
        if stage.send_backs != held.send_backs {
            let words = chart.words.clone().or_else(|| taken_words(next));
            let source = v10::SentBackSource::LaterStage;
            let to = goes_to(Some(path));
            count += 1;
            turn.sent_back(source, to.as_deref(), count, words.as_deref());
        }
    }
    for (path, stage) in &chart.stages {
        let held = was.stages.get(path).map_or(0, |held| held.entry);
        if stage.entry != held {
            turn.stage_entered(path, stage.entry);
        }
    }
    let known = turn.stages.len();
    for stage in next.stages.iter().skip(known) {
        if let Some(session) = &stage.session {
            turn.session_added(session, stage.sent_back.clone());
        }
    }
}

/// The words of a statechart that no new session took, once the submission's
/// end said its own. Those that the decision let go of, as a command that
/// passed took the conflict in, went with its transition.
fn words_left(turn: &mut Turn, next: &HeldState) {
    let Some(chart) = &next.chart else {
        return;
    };
    let told = turn.chart.as_ref().and_then(|chart| chart.words.clone());
    if chart.words.is_some() && told != chart.words {
        turn.sent_back(
            v10::SentBackSource::Decision,
            None,
            send_backs(turn),
            chart.words.as_deref(),
        );
    }
}

/// How many times work was sent back in the place, by its submissions and by
/// the stages of its statechart that found work.
fn send_backs(held: &HeldState) -> u32 {
    let stages = held.chart.iter().flat_map(|chart| chart.stages.values());
    let found: u32 = stages.map(|stage| stage.send_backs).sum();
    held.submission.send_backs + found
}

/// The words that the new sessions of the place took of the work that sent
/// it back.
fn taken_words(next: &HeldState) -> Option<String> {
    next.stages
        .iter()
        .rev()
        .find_map(|stage| stage.sent_back.clone())
}

/// Whether `next`'s run of the stage is the one that the turn's state has.
fn same_run(was: &StageHeld, next: &StageHeld) -> bool {
    match (&was.start, &next.start) {
        (Some(was), Some(next)) => was.n == next.n,
        _ => false,
    }
}

/// What became of the stage's run that the turn began with, before any new
/// run or wait for room.
fn ended_runs(turn: &mut Turn, next: &HeldState, index: usize) {
    let Some(was) = turn.stages.get(index).cloned() else {
        return;
    };
    let stage = &next.stages[index];
    if !same_run(&was, stage) {
        return;
    }
    let (Some(held), Some(start)) = (&was.start, &stage.start) else {
        return;
    };
    let named = stage.name.clone();
    let answered = next.ends.iter().enumerate().rev().find(|(at, end)| {
        let was = turn.ends.get(*at);
        end.answer.is_some()
            && was.is_some_and(|was| was.answer.is_none())
            && matches!(&end.of, EndOf::Stage { stage, start: n, .. } if *stage == named && *n == start.n)
    });
    if let Some((_, end)) = answered {
        if let Some(answer) = &end.answer {
            let given = answer.session.is_some() || start.asked != held.asked;
            let ask = start.asked.as_ref().filter(|_| given);
            match answer.asks_back() {
                true => turn.asked_back(&end.of, answer),
                false => turn.answer_taken(index, &end.of, answer, ask),
            }
        }
    }
    if start.identity.resume > held.identity.resume {
        return;
    }
    run_goes_on(turn, index, held, start);
    // An agent that is closed for its stage to hibernate.
    let claimed = held.hibernated.is_none() && stage.state != StageState::Hibernating;
    if let Some(of) = start.hibernated.as_ref().filter(|_| claimed) {
        let given = Hibernates { why: of.why };
        turn.act_given(v10::CallType::CloseAgent, Some(index), CLOSES, Some(&given));
    }
    stands(turn, next, index);
}

/// The takes of an answer to a stop-short: each is the hand of its words,
/// which ends with the answer or with none.
fn claims(turn: &mut Turn, next: &HeldState) {
    for (at, end) in next.ends.iter().enumerate() {
        let EndOf::Stage { stage, start, .. } = &end.of else {
            continue;
        };
        let Some(index) = next.stages.iter().position(|held| held.name == *stage) else {
            continue;
        };
        let Some(run_id) = turn.run_id(index, *start).map(str::to_string) else {
            continue;
        };
        let was = turn.ends.get(at).and_then(|end| end.claim.clone());
        let stands = match (&was, &end.claim) {
            (Some(was), Some(claim)) => crate::answer_takes::same_take(was, claim),
            _ => false,
        };
        let short = matches!(
            &end.of,
            EndOf::Stage {
                state: StageState::EndedShort,
                ..
            }
        );
        if stands || !short {
            continue;
        }
        // One whose words were taken ends after its answer.
        let let_go = was.is_some() && end.answer.is_none();
        if let Some(act) = turn.open_given(&run_id, "send_message").filter(|_| let_go) {
            turn.act_ended(&act, v10::CallOutcome::Failed, None);
        }
        if let Some(claim) = &end.claim {
            turn.act_given(v10::CallType::SendMessage, Some(index), HANDS, Some(claim));
        }
    }
}

/// The hand of an answer's words ends with the answer, which holds when they
/// were given.
fn answers_over(turn: &mut Turn, next: &HeldState) {
    for end in next.ends.iter().filter(|end| end.answer.is_some()) {
        let EndOf::Stage { stage, start, .. } = &end.of else {
            continue;
        };
        // A later stop-short of the run has a hand of its own.
        let later = next.ends.iter().any(|other| {
            let of = &other.of;
            other.claim.is_some()
                && matches!(of, EndOf::Stage { stage: s, start: n, .. } if s == stage && n == start)
        });
        if later {
            continue;
        }
        let index = next.stages.iter().position(|held| held.name == *stage);
        let run_id = index.and_then(|index| turn.run_id(index, *start).map(str::to_string));
        let act = run_id.and_then(|run_id| turn.open_given(&run_id, "send_message"));
        if let Some(act) = act {
            turn.act_ended(&act, v10::CallOutcome::Done, None);
        }
    }
}

/// Each act that hands a start its prompt ends once its start takes no prompt
/// any more: done where the agent received it or began, failed where the
/// start ended before.
fn prompts_over(turn: &mut Turn) {
    let stages = turn.state().held.stages.clone();
    let runs: Vec<_> = (0..stages.len())
        .map(|index| turn.current_run(index).map(str::to_string))
        .collect();
    end_prompts(turn, |run_id| {
        let index = runs.iter().position(|run| run.as_deref() == run_id);
        let stage = index.and_then(|index| stages.get(index));
        let start = stage.and_then(|stage| stage.start.as_ref());
        match (stage, start) {
            (_, Some(start)) if start.prompt.received_at.or(start.begun_at).is_some() => {
                Some(v10::CallOutcome::Done)
            }
            (Some(stage), Some(_)) if stage.state.running() => None,
            _ => Some(v10::CallOutcome::Failed),
        }
    });
}

/// Ends each act that hands a start its prompt with what `ends` gives for its
/// run; one for which it gives none goes on.
fn end_prompts(turn: &mut Turn, ends: impl Fn(Option<&str>) -> Option<v10::CallOutcome>) {
    for (act, run_id) in turn.prompts_open() {
        if let Some(result) = ends(run_id.as_deref()) {
            turn.act_ended(&act, result, None);
        }
    }
}

/// The close of an agent for its stage to hibernate, once it is over.
fn closed(turn: &mut Turn, next: &HeldState, index: usize) {
    let stage = &next.stages[index];
    let Some(run_id) = turn.current_run(index).map(str::to_string) else {
        return;
    };
    let Some(act) = turn.open_given(&run_id, "close_agent") else {
        return;
    };
    let hibernated = stage
        .start
        .as_ref()
        .is_some_and(|of| of.hibernated.is_some());
    let end = stage.end.as_ref().and_then(|end| end.closed);
    let over = stage.state != StageState::EndedShort && !stage.state.running()
        || end.is_some_and(|closed| closed.ended_at.is_some());
    if !hibernated {
        let words = next.failures.get(turn.failures.len()).map(String::as_str);
        turn.act_ended(&act, v10::CallOutcome::Failed, words);
    } else if over {
        turn.act_ended(&act, v10::CallOutcome::Done, None);
    }
}

/// The state that the run of the stage at `index` came to, where it is not
/// the turn's.
fn stands(turn: &mut Turn, next: &HeldState, index: usize) {
    let stage = &next.stages[index];
    let was = turn.stages[index].clone();
    let (Some(held), Some(start)) = (&was.start, &stage.start) else {
        return;
    };
    // Another question, or the same words asked after an answer, is one of its
    // own, by its key's count.
    let why = |of: &StartHeld| of.hibernated.as_ref().map(|of| of.why);
    // A stage that hibernates for another reason hibernates anew.
    let anew = stage.state == StageState::Hibernating && why(held) != why(start);
    let same = was.state == stage.state && held.answered == start.answered && !anew;
    if same && end_core(&was) == end_core(stage) {
        return;
    }
    if same && found_cut_off(&was, stage) {
        question_reworded(turn, next);
        return;
    }
    // A run that began and ended since the last write says both.
    let begun = held.begun_at.is_none() && start.begun_at.is_some();
    if begun && stage.state != StageState::Begun {
        turn.agent_started(index, start.inbox);
    }
    let words = stage.end.as_ref().and_then(|end| end.last_words.clone());
    match stage.state {
        StageState::Started if was.state == StageState::NeverBegun => turn.stage_recovered(index),
        StageState::Begun if was.state == StageState::Begun => {}
        // A stage read stuck whose agent was not read out yet was told as no
        // stuck stage.
        StageState::Begun if was.state == StageState::Stuck && was.end.is_none() => {}
        // The decision that begins a run gives it the time that it began, so
        // one that has a time already is a recovery.
        StageState::Begun if held.begun_at.is_some() => turn.stage_recovered(index),
        StageState::Begun => turn.agent_started(index, start.inbox),
        StageState::Stuck if stage.end.is_none() => {}
        StageState::Stuck => {
            if let Some(quiet) = start.first_quiet {
                turn.stage_stuck(index, quiet, words.as_deref());
            }
        }
        StageState::Stopped => turn.stage_stopped(index),
        StageState::Hibernating => {
            // With no reason in the decision, no event says the change, and
            // it is refused.
            if let Some(of) = &start.hibernated {
                turn.hibernated(index, of.why);
            }
        }
        state if state.ends_a_run() || state == StageState::Repeating => {
            // A repetition with a task group left records no end of its
            // stage.
            let repeats = StageEnd {
                head: Some(start.last_head.clone()),
                ..StageEnd::default()
            };
            let end = stage.end.as_ref();
            if let Some(end) = end.or((state == StageState::Repeating).then_some(&repeats)) {
                let last_words = next.asks.iter().find_map(|ask| match ask {
                    CallerAsk::LastWords { stage, words } if *stage == index => {
                        Some(words.as_str())
                    }
                    _ => None,
                });
                let answers = answers_taken(next, &stage.name, start.n);
                turn.stage_ended(index, state, end, last_words, answers);
            }
        }
        _ => {}
    }
}

/// How many answers the run `n` of `stage` took: no question that another
/// took the place of, and none that a person asked back on.
fn answers_taken(held: &HeldState, stage: &str, n: u32) -> usize {
    let answered = held.ends.iter().filter(|end| {
        let ours = matches!(&end.of, EndOf::Stage { stage: of, start, .. }
            if of == stage && *start == n);
        ours && end
            .answer
            .as_ref()
            .is_some_and(|answer| !answer.asks_back())
    });
    answered.count()
}

/// The facts of a run's end that its `StageEnded` says.
#[derive(PartialEq)]
struct EndCore<'a> {
    words: Option<&'a String>,
    report: Option<&'a String>,
    needs: Option<StopKind>,
    ran: bool,
}

/// The facts of the end of the run of `stage`, so a later look at its screen
/// or its session is no new end.
fn end_core(stage: &StageHeld) -> Option<EndCore<'_>> {
    let end = stage.end.as_ref()?;
    Some(EndCore {
        words: end.words.as_ref(),
        report: end.report.as_ref(),
        needs: end.needs,
        ran: end.ran.is_some(),
    })
}

/// Whether flume found only after the stage ended what cut its work off:
/// the run ended once, and its question alone has new words, in place of none
/// or of how its terminal failed.
fn found_cut_off(was: &StageHeld, stage: &StageHeld) -> bool {
    let words = |of: &StageHeld| of.end.as_ref().and_then(|end| end.words.clone());
    let says = |of: &StageHeld| words(of).is_some_and(|words| CutOff::of_words(&words).is_some());
    let ended = matches!(
        stage.state,
        StageState::Lost | StageState::NeverBegun | StageState::Failed
    );
    ended && was.end.is_some() && !says(was) && says(stage)
}

/// The new words of the question of the move that the place waits on its
/// caller for (each-wait-of-a-place-on-its-caller-is-one-question).
fn question_reworded(turn: &mut Turn, next: &HeldState) {
    let Some(on) = next.waiting.as_ref().map(|waiting| &waiting.on) else {
        return;
    };
    let question = crate::drive::wait_key(on).and_then(|key| turn.questions.get(&key));
    if let Some(id) = question.map(|question| question.id.clone()) {
        turn.question_words_changed(&id, &crate::drive::wait_words(on));
    }
}

/// What the run itself went through, from `was` to `start`.
fn run_goes_on(turn: &mut Turn, index: usize, was: &StartHeld, start: &StartHeld) {
    if was.opening.is_none() && start.opening.is_some() {
        turn.act_started(v10::CallType::OpenAgent, Some(index), OPENS);
    }
    let opens = was.opening.is_some() && start.opening.is_none();
    if let Some(act) = turn.open(index, "open_agent").filter(|_| opens) {
        let result = match start.named {
            true => v10::CallOutcome::Done,
            false => v10::CallOutcome::Failed,
        };
        if start.named {
            turn.agent_opened(&act, index);
        }
        let own = |of: &StartHeld| of.own.as_ref().and_then(|own| own.passed.clone());
        match own(start).filter(|passed| own(was).as_ref() != Some(passed)) {
            Some(passed) => turn.agent_open_ended(&act, result, &passed),
            None => turn.act_ended(&act, result, None),
        }
    }
    let registers = (&was.secret, &was.printed) != (&start.secret, &start.printed)
        || was.terminal.as_ref().map(|of| &of.profile)
            != start.terminal.as_ref().map(|of| &of.profile);
    if registers {
        let terminal = start.terminal.as_ref().map(|of| of.profile.clone());
        turn.agent_registered(
            index,
            &start.secret,
            terminal.as_deref(),
            start.printed.as_deref(),
        );
    }
    if let Some(record) = start.record.as_ref().filter(|_| was.record != start.record) {
        turn.record_found(index, record);
    }
    if start.named && !was.named {
        turn.session_named(index);
    }
    let sent = was.prompt.sendings.len();
    let own = turn.current_run(index).map(str::to_string);
    let own = |run_id: Option<&str>| run_id == own.as_deref();
    for attempt in sent..start.prompt.sendings.len() {
        end_prompts(turn, |run_id| {
            own(run_id).then_some(v10::CallOutcome::Failed)
        });
        turn.prompt_sent(index, &start.prompt.text, attempt + 1, start.prompt.carried);
        let given = Sending {
            sending: attempt + 1,
        };
        turn.act_given(v10::CallType::SendMessage, Some(index), HANDS, Some(&given));
    }
    let taken = sent == start.prompt.sendings.len()
        && was.prompt.sendings.last() != start.prompt.sendings.last();
    if taken {
        end_prompts(turn, |run_id| own(run_id).then_some(v10::CallOutcome::Done));
    }
    if was.prompt.received_at.is_none() && start.prompt.received_at.is_some() {
        turn.prompt_received(index);
    }
    if was.handing.is_none() && start.handing.is_some() {
        turn.act_started(v10::CallType::SendMessage, Some(index), HANDS);
    }
    if was.handing.is_some() && start.handing.is_none() {
        if let Some(act) = turn.open(index, "send_message") {
            turn.act_ended(&act, v10::CallOutcome::Done, None);
        }
    }
    if was.last_head != start.last_head || was.last_head_move != start.last_head_move {
        turn.head_moved(index, &start.last_head);
    }
    if start.past_limit && !turn.limit_told(index) {
        let limit = turn.declared(index).quiet_limit;
        turn.limit_passed(index, limit.unwrap_or(crate::QUIET_LIMIT));
    }
    match (&was.dialog, &start.dialog) {
        (Some(_), None) => turn.dialog_closed(index),
        (was, Some(dialog)) if was.as_ref().is_none_or(|was| was.words != dialog.words) => {
            turn.dialog_opened(index, &dialog.words);
        }
        _ => {}
    }
}

/// The end of each earlier submission that `next` tells and that no event
/// says yet.
fn earlier_told(turn: &mut Turn, next: &HeldState) {
    for end in &next.ends {
        if let EndOf::Submission {
            submit,
            verdict,
            earlier: true,
        } = &end.of
        {
            if !turn.ends.iter().any(|held| held.same(&end.of)) {
                turn.submission_ended(*submit, verdict, None, &[]);
            }
        }
    }
}

/// The end of each earlier submission that `next` holds as open no more: as
/// it was decided or told; as withdrawn, where a later submission took its
/// place and that alone ended it; or as one of which the merge queue holds no
/// record any more.
fn earlier_ended(turn: &mut Turn, next: &HeldState) {
    let ours = &next.submission;
    let told = |submit: u32| {
        next.ends.iter().rev().find_map(|end| match &end.of {
            EndOf::Submission {
                submit: of,
                verdict,
                earlier: true,
                ..
            } if *of == submit => Some(verdict.clone()),
            _ => None,
        })
    };
    let mut over = vec![];
    for was in &turn.submission.earlier {
        let stands = ours.earlier.iter().find(|one| one.id == was.id);
        let verdict = match stands {
            _ if was.verdict.is_some() || Some(&was.id) == ours.id.as_ref() => None,
            Some(one) => one.verdict.clone().map(Some),
            None if next.asks.contains(&CallerAsk::NoRecord(was.submit)) => Some(None),
            None => Some(told(was.submit).or(was.replaced.then_some(Verdict::Withdrawn))),
        };
        over.extend(verdict.map(|verdict| (was.submit, verdict)));
    }
    for (submit, verdict) in over {
        match verdict {
            Some(verdict) => turn.submission_ended(submit, &verdict, None, &[]),
            None => turn.submission_unrecorded(submit),
        }
    }
    // One that had no entry yet, whose end alone names it.
    earlier_told(turn, next);
}

/// What came of the place's submission and its take, before the stage that
/// one sends it back to.
fn outcomes(turn: &mut Turn, next: &HeldState) {
    let ours = &next.submission;
    let counted = ours.submits > turn.submission.submits;
    // One that the merge queue refused as it was asked is in no queue: its
    // end alone counts it.
    let refused = match &ours.verdict {
        Some(Verdict::Refused { reason }) if ours.id.is_none() && ours.request.is_none() => {
            counted.then_some(reason.as_str())
        }
        _ => None,
    };
    if turn.submission.submitting && !ours.submitting {
        let act = turn.act_of("submit", None, v10::CallType::Submit, SUBMITS);
        if refused.is_some() {
            turn.act_ended(&act, v10::CallOutcome::Failed, refused);
        } else if counted {
            turn.submission_queued(
                &act,
                ours.submits,
                ours.id.clone(),
                ours.request.clone(),
                ours.before.clone(),
            );
            turn.submit_taken(&act, ours.sent.as_ref());
        } else if let Some(unanswered) = ours
            .unanswered
            .as_ref()
            .filter(|_| ours.unanswered != turn.submission.unanswered)
        {
            turn.act_ended(&act, v10::CallOutcome::TimedOut, Some(&unanswered.words));
        } else {
            turn.act_ended(&act, v10::CallOutcome::Failed, None);
        }
    } else if !ours.submitting && refused.is_none() {
        let held = &turn.submission;
        let moved = counted
            || (ours.id != held.id && ours.id.is_some())
            || (ours.request != held.request && ours.request.is_some())
            || (held.verdict.is_some() && ours.verdict.is_none() && ours.submits == held.submits);
        if moved {
            let act = turn.act_started(v10::CallType::Submit, None, SUBMITS);
            // The end of the one that it takes the place of was read first.
            earlier_told(turn, next);
            turn.submission_queued(
                &act,
                ours.submits,
                ours.id.clone(),
                ours.request.clone(),
                ours.before.clone(),
            );
            turn.submit_taken(&act, ours.sent.as_ref());
        }
    }
    if let Some(verdict) = ours
        .verdict
        .as_ref()
        .filter(|_| turn.submission.verdict != ours.verdict)
    {
        let named = next.asks.iter().find_map(|ask| match ask {
            CallerAsk::Entries(named) => Some(named.as_slice()),
            _ => None,
        });
        let named = named.unwrap_or_default();
        turn.submission_ended(ours.submits, verdict, ours.onto.as_ref(), named);
    }
    // Where a submit begins, what it takes the place of ends after that.
    if !(ours.submitting && !turn.submission.submitting) {
        earlier_ended(turn, next);
    }
    let take = &next.take;
    let counted = take.takes > turn.take.takes;
    let refused = match &take.verdict {
        Some(Verdict::Refused { reason }) if take.id.is_none() && take.request.is_none() => {
            counted.then_some(reason.as_str())
        }
        _ => None,
    };
    let asked = turn
        .open_act("merge_base_branch", None)
        .map(|act| act.id.clone());
    if refused.is_some() {
        if let Some(act) = asked {
            turn.act_ended(&act, v10::CallOutcome::Failed, refused);
        }
    } else if counted || (take.id != turn.take.id && take.id.is_some()) {
        // A take that flume found in the merge queue was asked by no act of
        // flume's, and its id names none.
        let act = asked.clone().unwrap_or_else(|| turn.new_id());
        turn.take_queued(
            &act,
            take.takes,
            take.id.clone(),
            take.request.clone(),
            take.before.clone(),
            take.revision.as_ref(),
        );
        if let Some(act) = asked {
            turn.act_ended(&act, v10::CallOutcome::Done, None);
        }
    } else if take.cut_off && !turn.take.cut_off {
        if let Some(act) = asked {
            turn.act_ended(&act, v10::CallOutcome::Failed, None);
        }
    }
    if let Some(verdict) = take
        .verdict
        .as_ref()
        .filter(|_| turn.take.verdict != take.verdict)
    {
        let contested = next.contested.as_ref().filter(|of| {
            matches!(
                of.cause,
                FixCause::TakeConflicted { .. } | FixCause::TakeFailed { .. }
            )
        });
        turn.take_ended(
            take.takes,
            verdict,
            take.revision.as_ref(),
            contested.map_or(&[], |of| of.with.as_slice()),
            take.head.as_ref(),
        );
    }
    if let Some(words) = take.held.as_ref().filter(|_| turn.take.held != take.held) {
        turn.landing_refused(v10::LandingOf::BaseMerge, words);
    }
}

/// The work sent back to a stage of a kind without a statechart: by its
/// submission where this write holds that it `failed`, and by the stage that
/// found work otherwise. Past the bound of its kind nothing goes back, which
/// no event says.
fn sent_back(turn: &mut Turn, next: &HeldState, failed: bool) {
    let count = next.submission.send_backs;
    if next.chart.is_some() || count == turn.submission.send_backs {
        return;
    }
    let source = match failed {
        true => v10::SentBackSource::Submission,
        false => v10::SentBackSource::LaterStage,
    };
    let back = fix_round_of(next).map(|index| &next.stages[index]);
    let named = back.map(|stage| stage.name.clone());
    let words = back.and_then(|stage| stage.sent_back.clone());
    turn.sent_back(source, named.as_deref(), count, words.as_deref());
}

/// The submission and the take asked for, and why the place waits on its
/// caller for them.
fn acts(turn: &mut Turn, next: &HeldState) {
    let ours = &next.submission;
    if ours.due && !turn.submission.due {
        turn.submission_asked();
    }
    if ours.submitting && !turn.submission.submitting {
        let submits = turn.submission.submits;
        let unnamed = turn.submission.id.is_none();
        let taken_in = ours.earlier.iter().find(|one| one.submit == submits);
        let given = EntryBefore {
            before: ours.before.clone(),
            own: taken_in.filter(|_| unnamed).map(|one| one.id.clone()),
        };
        turn.act_given(v10::CallType::Submit, None, SUBMITS, Some(&given));
        // The submission that this one takes the place of may have ended.
        earlier_ended(turn, next);
    }
    if next.take.asking && !turn.take.asking {
        let given = EntryBefore {
            before: next.take.before.clone(),
            own: None,
        };
        turn.act_given(v10::CallType::MergeBaseBranch, None, TAKES, Some(&given));
    }
    if let Some(words) = &ours.waiting {
        let refused = ours.landing_refused && !turn.submission.landing_refused;
        let blocked = turn.submission.waiting != ours.waiting;
        turn.begun_at(ours.waiting_since, |turn| {
            if refused {
                turn.landing_refused(v10::LandingOf::Submission, words);
            } else if blocked {
                turn.submission_blocked(words);
            }
        });
    }
}

/// The stage's next run, its wait for room, and what stands between them.
fn stage(turn: &mut Turn, next: &HeldState, index: usize) {
    let stage = &next.stages[index];
    let Some(was) = turn.stages.get(index).cloned() else {
        return;
    };
    let open = matches!(next.phase, Phase::Making { .. } | Phase::Live);
    let waits = stage.state == StageState::WaitingForRoom && open;
    // Each retry's wait is one of its own.
    if was.wait_recorded.is_some() && (!waits || stage.since != was.since) {
        turn.room_wait_ended(index);
    }
    let resumed = match (&was.start, &stage.start) {
        (Some(was), Some(start)) if was.n == start.n => start.identity.resume > was.identity.resume,
        _ => false,
    };
    if resumed {
        // A resume that says not who asked for it is said by no event, and
        // refused.
        let by = stage.start.as_ref().and_then(|of| of.resumes.last());
        if let (Some(start), Some(by)) = (&stage.start, by.map(|of| of.by)) {
            turn.resumed(index, by, &resume_file(start));
            start_goes_on(turn, index, start);
            stands(turn, next, index);
        }
    } else if let Some(start) = stage.start.as_ref().filter(|_| !same_run(&was, stage)) {
        begin(turn, next, index, start);
        start_goes_on(turn, index, start);
        stands(turn, next, index);
    }
    if stage.state == StageState::Refused
        && (was.state, &was.refused_part, &was.refused_setting)
            != (stage.state, &stage.refused_part, &stage.refused_setting)
    {
        let words = stage
            .refused_part
            .as_ref()
            .or(stage.refused_setting.as_ref());
        if let Some(words) = words.cloned() {
            turn.stage_refused(
                index,
                stage.refused_part.as_deref(),
                stage.refused_setting.as_deref(),
                &words,
            );
        }
    }
    if waits {
        if let Some(waits) = &stage.room {
            room(turn, index, stage, waits);
        }
    }
    session(turn, index, stage);
}

/// The stage's wait for room begun, or what a look read of what it waits
/// beside.
fn room(turn: &mut Turn, index: usize, stage: &StageHeld, room: &RoomWait) {
    let held = turn.stages[index].room.clone();
    let stands = turn.stages[index].state == StageState::WaitingForRoom;
    let same = held.as_ref().is_some_and(|held| {
        (held.order, &held.words, &held.carry) == (room.order, &room.words, &room.carry)
    });
    if !stands || !same {
        // One that stands already keeps the time that it has.
        let since = stage.since.filter(|_| !stands);
        turn.begun_at(since, |turn| {
            turn.room_wait(index, room, stage.counts.as_ref());
        });
        return;
    }
    let looked = held.is_some_and(|held| {
        (held.live, held.live_unread, held.left)
            != (
                room.live.clone(),
                room.live_unread.clone(),
                room.left.clone(),
            )
    });
    if looked {
        turn.waits_beside(index, room);
    }
}

/// Writes the start of the run `start`.
fn begin(turn: &mut Turn, next: &HeldState, index: usize, start: &StartHeld) {
    turn.stage_started(Start {
        stage: index,
        run: start.n,
        command: start.command,
        program: start.program.clone(),
        account: start.account.clone(),
        head: start.start_head.clone(),
        made_from: start.made_from,
        counts: start.counts.clone(),
        words: start.words.clone(),
        may_name: start.may_name.clone(),
        conversation: start.conversation.clone(),
        session: start.session.clone(),
        stream: start
            .stream
            .clone()
            .unwrap_or(next.place.stream.name.clone()),
        file: start_file(start),
    });
}

fn start_file(start: &StartHeld) -> StartFile {
    StartFile {
        repository: start.identity.repository.clone(),
        program: start.program.clone(),
        settings: start.settings.clone(),
        start_record: start.start_record.clone(),
        holds: start.holds.clone(),
        standing: start.standing.clone(),
        parts: start.parts.clone(),
        from: start.from.clone(),
        pool_from: start.account.as_ref().and_then(|of| of.pool_from),
        group: start.group.clone(),
        label: start.label.clone(),
        terminal: start.terminal.clone(),
        own: start.own.clone(),
        boom: start.boom.clone(),
        prompt: start.prompt.text.clone(),
        carried: start.prompt.carried,
        amendments: start.amendments.clone(),
    }
}

/// The start that a resume made.
fn resume_file(start: &StartHeld) -> ResumeFile {
    let resume = start.resumes.last();
    ResumeFile {
        start: start_file(start),
        account: start.account.clone(),
        session: start.session.clone(),
        stream: start.stream.clone(),
        may_name: start.may_name.clone(),
        words: start.words.clone(),
        with: resume.and_then(|of| of.words.clone()),
        conversation: resume.map(|of| of.conversation.clone()),
        head: Some(start.last_head.clone()),
        counts: start.counts.clone(),
    }
}

/// What the write that begins a run says of it already.
fn start_goes_on(turn: &mut Turn, index: usize, start: &StartHeld) {
    let Some(was) = turn.stages[index].start.clone() else {
        return;
    };
    run_goes_on(turn, index, &was, start);
}

/// What became of a session after its run's end.
fn session(turn: &mut Turn, index: usize, stage: &StageHeld) {
    let (Some(was), Some(end)) = (turn.stages[index].end.clone(), &stage.end) else {
        return;
    };
    if turn.current_run(index).is_none() {
        return;
    }
    if was.open_until != end.open_until {
        if let Some(until) = end.open_until {
            turn.kept_open(index, until);
        }
    }
    if let Some(since) = end.idle_since.filter(|_| was.idle_since != end.idle_since) {
        turn.session_idled(index, since);
    }
    // The close that hibernates a stage is said once its agent ended.
    let over = |of: &Option<flume_seams::SessionClosed>| {
        of.is_some_and(|of| of.by != ClosedBy::Hibernated || of.ended_at.is_some())
    };
    if !over(&was.closed) && over(&end.closed) {
        if let Some(closed) = &end.closed {
            let why = stage
                .start
                .as_ref()
                .and_then(|start| start.hibernated.as_ref());
            turn.session_closed(index, closed.by, why.map(|of| of.why));
        }
    }
    // A stop of a hibernated session closes it for good.
    let by = |of: &Option<flume_seams::SessionClosed>| of.map(|of| of.by);
    if over(&was.closed) && by(&was.closed) == Some(ClosedBy::Hibernated) {
        if let Some(by) = by(&end.closed).filter(|by| *by != ClosedBy::Hibernated) {
            turn.session_closed(index, by, None);
        }
    }
    if let Some(screen) = end.screen.as_ref().filter(|_| was.screen != end.screen) {
        turn.screen_read(index, screen);
    }
    let left = |of: &StageEnd| {
        let closed = of.closed.is_some_and(|closed| closed.left_in_pane);
        (of.left_in_pane, closed)
    };
    if left(end) != left(&was) && left(end) != (false, false) {
        turn.agent_left(index);
    }
}

/// The ends that a look reports of a wait past its limit.
fn reported(turn: &mut Turn, next: &HeldState) {
    let new: Vec<EndOf> = next
        .ends
        .iter()
        .filter(|end| !turn.ends.iter().any(|held| held.same(&end.of)))
        .map(|end| end.of.clone())
        .collect();
    for of in new {
        let run = |stage: &str, n: u32| {
            let index = next.stages.iter().position(|held| held.name == stage)?;
            turn.run_id(index, n).map(str::to_string)
        };
        let wait = match &of {
            EndOf::Unread {
                stage,
                start,
                since,
                unread,
            } => Wait {
                on: "unreadable_agent",
                stage: Some(stage.clone()),
                run_id: run(stage, *start),
                since: *since,
                words: Some(unread.join("\n")),
                ..Wait::default()
            },
            EndOf::OwnWork {
                stage,
                start,
                since,
                tasks,
            } => Wait {
                on: "agent_tasks",
                stage: Some(stage.clone()),
                run_id: run(stage, *start),
                since: *since,
                tasks: tasks.clone(),
                ..Wait::default()
            },
            EndOf::Outlives {
                stage,
                start,
                since,
            } => Wait {
                on: "agent_still_running",
                stage: Some(stage.clone()),
                run_id: run(stage, *start),
                since: *since,
                ..Wait::default()
            },
            EndOf::BranchHeld {
                branch,
                check,
                file,
                since,
            } => Wait {
                on: "merge_queue",
                since: *since,
                blocked: Some((branch.clone(), check.clone(), file.clone())),
                ..Wait::default()
            },
            _ => continue,
        };
        let id = turn.wait(wait);
        turn.wait_overdue(&id, None, None, None);
    }
}

/// The facts beside the stages: the fixes and the forecast of a base place,
/// the accounts, the roles, the moves of members, the runs whose agents have
/// an amendment, and what this computer
/// alone keeps.
fn beside(turn: &mut Turn, next: &HeldState) {
    if let Some(forecast) = &next.forecast {
        if turn.forecast.as_ref().map(|held| &held.forecast) != Some(&forecast.forecast) {
            turn.forecast(&forecast.forecast);
        }
    }
    for fix in &next.fixes {
        let was = turn
            .fixes
            .iter()
            .find(|held| held.number == fix.number)
            .cloned();
        if was.is_none() {
            turn.fix_launched(fix);
        }
        if was.map_or(FixEnded::Live, |was| was.ended) != fix.ended {
            turn.fix_ended(fix.number, &fix.ended);
        }
    }
    let known = turn.moves.len();
    for of in next.moves.iter().skip(known) {
        let pool = next.stages.iter().find_map(|stage| {
            let on = matches!(&of.on, MoveOn::Stage { stage: named } if *named == stage.name);
            let account = stage.start.as_ref().filter(|_| on)?.account.as_ref()?;
            Some(account.pool.clone())
        });
        if let Some(pool) = pool {
            turn.account_changed(&pool, of);
        }
    }
    let known = turn.unsettled.len();
    for of in next.unsettled.iter().skip(known) {
        if let Some(index) = at_run(next, &of.stage, of.start) {
            turn.settings_differed(index, &of.unsettled);
        }
    }
    for (at, of) in next.amendments.iter().enumerate() {
        let known = turn.amendments.get(at).map_or(0, |of| of.receipts.len());
        for receipt in of.receipts.iter().skip(known) {
            if let Some(index) = at_run(next, &receipt.stage, receipt.start) {
                turn.amendment_received(index, receipt.start, &of.amendment.id, receipt.by);
            }
        }
    }
    let known = turn.uncarried.len();
    for of in next.uncarried.iter().skip(known) {
        if let Some(index) = at_run(next, &of.stage, of.start) {
            turn.carry_failed(index, of.start, &of.words);
        }
    }
    let woken: Vec<String> = turn
        .unwoken
        .keys()
        .filter(|role| !next.unwoken.contains_key(*role))
        .cloned()
        .collect();
    for role in woken {
        turn.role_wake_over(&role);
    }
    for (role, why) in &next.unwoken {
        if turn.unwoken.get(role) != Some(why) {
            turn.role_wake_failed(role, why);
        }
    }
    for done in &next.done_moves {
        match turn
            .done_moves
            .iter()
            .find(|held| held.id == done.id)
            .cloned()
        {
            None => turn.move_claimed(&done.id, done.taken),
            Some(held) if done.taken && !held.taken => turn.move_taken(&done.id),
            Some(_) => {}
        }
    }
    let known = turn.failures.len();
    for words in next.failures.iter().skip(known) {
        turn.problem_found(words);
    }
    if let Some(shown) = next.shown.as_ref().filter(|_| turn.shown != next.shown) {
        turn.clues_shown(shown);
    }
    let known = turn.terminals.len();
    for terminal in next.terminals.iter().skip(known) {
        turn.terminal_used(&terminal.profile);
    }
    for hold in &next.start_holds {
        let was = turn
            .start_holds
            .iter()
            .find(|held| held.identity == hold.identity)
            .cloned();
        if was.is_none() {
            turn.tracking_started(hold);
        }
        if hold.ended_at.is_some() && was.is_none_or(|was| was.ended_at.is_none()) {
            turn.tracking_ended(&hold.identity);
        }
    }
}

/// The index of the stage named `stage`, whose run `n` the place knows.
fn at_run(next: &HeldState, stage: &str, _: u32) -> Option<usize> {
    next.stages.iter().position(|held| held.name == stage)
}

/// What keeps a place whose work is over.
fn kept_words(kept: &Kept) -> String {
    match kept {
        Kept::Holds { holds } => {
            let mut held = vec![];
            if !holds.uncommitted.is_empty() || !holds.untracked.is_empty() {
                let files = holds.uncommitted.len() + holds.untracked.len();
                held.push(format!("work that is not committed, in {files} files"));
            }
            if holds.lock.is_some() {
                held.push("a lock on its worktree".to_string());
            }
            format!("the place holds {}", held.join(" and "))
        }
        Kept::Teardown { step, words } => format!("{step}: {words}"),
        Kept::AgentLive { identity } => format!("its agent {identity} still runs"),
        Kept::Unreadable { reason } => reason.clone(),
        Kept::SessionRuns {
            unread: Some(reason),
            ..
        } => format!("whether its session still runs could not be read: {reason}"),
        Kept::SessionRuns { processes, .. } => {
            let count = processes.len();
            format!("its session still runs, in {count} processes of this computer")
        }
    }
}

/// The end of the place's work, and of the place.
fn over(turn: &mut Turn, next: &HeldState) {
    let of = |phase: &Phase| match phase {
        Phase::Making { .. } | Phase::Live => None,
        Phase::Over { over, .. } | Phase::Gone { over, .. } | Phase::Tidied { over, .. } => {
            Some(over.clone())
        }
    };
    let Some(over) = of(&next.phase) else {
        return;
    };
    if of(&turn.phase).is_none() {
        // The withdrawal that the drop began is over: what the merge queue
        // did not take out, the place's open submission or take says.
        if let Some(act) = turn.open_act("withdraw", None).map(|act| act.id.clone()) {
            turn.act_ended(&act, v10::CallOutcome::Done, None);
        }
        let said = next.ends.iter().rev().find_map(|end| match &end.of {
            EndOf::Nothing { words, head } => Some((words, head, true)),
            EndOf::Over { words, head, .. } => Some((words.as_ref()?, head, false)),
            _ => None,
        });
        // An end with no words, as a landing's, holds no head itself.
        let kept = next.asks.iter().find_map(|ask| match ask {
            CallerAsk::BranchKept(head) => Some(head),
            _ => None,
        });
        match said {
            Some((words, head, nothing)) => {
                turn.ended(&over, Some(words), head.as_ref(), nothing);
            }
            None => turn.ended(&over, None, kept, false),
        }
    }
    let kept = |phase: &Phase| match phase {
        Phase::Over { kept, .. } => kept.clone(),
        _ => None,
    };
    let (was, now) = (kept(&turn.phase), kept(&next.phase));
    let tried = next.asks.contains(&CallerAsk::Ended(PlaceAct::Remove));
    if tried || was != now {
        let act = turn.place_act(PlaceAct::Remove);
        if let Some(kept) = &now {
            turn.act_kept(&act, kept, &kept_words(kept));
        }
    }
    let gone = matches!(next.phase, Phase::Gone { .. } | Phase::Tidied { .. });
    if gone && matches!(turn.phase, Phase::Over { .. }) {
        let act = turn.place_act(PlaceAct::Remove);
        turn.removed(&act);
    }
    // A tidied place that still owes an outcome stands on, its removal over.
    if matches!(next.phase, Phase::Tidied { .. }) && !matches!(turn.phase, Phase::Tidied { .. }) {
        let act = turn.place_act(PlaceAct::Remove);
        turn.act_ended(&act, v10::CallOutcome::Done, None);
        turn.tidied();
    }
}

/// What the place waits on: its caller's move, a person's round, the
/// entries that contest its work, and the places on its branch.
fn waits(turn: &mut Turn, next: &HeldState) {
    let live = next.phase == Phase::Live;
    rounds(turn, next);
    let open = |turn: &Turn, of: fn(&OpenWait) -> bool| {
        turn.waits
            .iter()
            .find(|wait| of(wait))
            .map(|wait| wait.id.clone())
    };
    if turn.contested != next.contested {
        if let Some(id) = open(turn, |wait| wait.contests) {
            turn.wait_ended(&id, None);
        }
        if let Some(contested) = &next.contested {
            turn.wait(Wait {
                on: "merge_queue",
                since: contested.since,
                words: Some(contested.words.clone()),
                entries: contested.with.clone(),
                contest: Some(contested.clone()),
                ..Wait::default()
            });
        }
    }
    if turn.take.fix_waits != next.take.fix_waits {
        match next.take.fix_waits {
            true => {
                let since = turn.now();
                turn.wait(Wait {
                    on: "places_on_branch",
                    since,
                    ..Wait::default()
                });
            }
            false => {
                if let Some(id) = open(turn, |wait| wait.fix_waits) {
                    turn.wait_ended(&id, None);
                }
            }
        }
    }
    let person = turn.waits.iter().any(|wait| wait.caller);
    let waiting = next.waiting.as_ref().map(|waiting| &waiting.on);
    if let Some(on) = waiting.filter(|_| live && !person) {
        let mut asked = crate::drive::held_questions(next).into_iter().rev();
        let asked = asked
            .find(|asked| asked.facts.open())
            .filter(|_| on.why != Waits::Stopped);
        let role = asked.as_ref().and_then(|of| of.facts.addressee.clone());
        let question = asked
            .and_then(|asked| turn.questions.get(&asked.facts.key))
            .map(|question| question.id.clone());
        turn.wait(Wait {
            question,
            on: match (on.why, role) {
                (Waits::Stopped, _) => "restart_after_stop",
                (_, Some(_)) => "answering_agent",
                (_, None) => "person",
            },
            stage: on
                .stage
                .clone()
                .filter(|stage| next.stages.iter().any(|held| held.name == *stage)),
            // No move of the store's is a finish.
            on_move: match on.act {
                Act::Retry => Some("retry"),
                Act::Done => Some("drop"),
                Act::Finish => None,
                _ => Some("answer"),
            },
            // One with no time begins in this turn.
            since: on.since.unwrap_or(turn.now()),
            words: on.words.clone(),
            ..Wait::default()
        });
    }
    turn.reads_waiting();
    let stalled = next.waiting.as_ref().is_some_and(|waiting| waiting.stalled);
    if stalled && !turn.waiting.as_ref().is_some_and(|waiting| waiting.stalled) {
        if let Some(id) = open(turn, |wait| wait.caller) {
            let stall = next.ends.iter().rev().find_map(|end| match &end.of {
                EndOf::Stall {
                    answerer,
                    answerer_read,
                    ..
                } => Some((answerer.clone(), *answerer_read)),
                _ => None,
            });
            let (answerer, read) = stall.unwrap_or((None, true));
            let unread =
                (!read).then_some("the roles that the host's sources declare were not read");
            let asked = turn.waits.iter().find(|wait| wait.id == id);
            let question = asked.and_then(|wait| wait.question.clone());
            turn.wait_overdue(&id, question, answerer, unread);
        }
    }
}

/// Ends the wait on the place's caller where the place waits on another move
/// of its caller, or on none, before what follows it is written.
fn waits_over(turn: &mut Turn, next: &HeldState) {
    let next = next.waiting.as_ref().filter(|_| next.phase == Phase::Live);
    let stands = match (&turn.waiting, next) {
        // A question asked again has a wait of its own, from when it was.
        (Some(was), Some(next)) => {
            let again = next.on.why == Waits::Answer && was.on.since != next.on.since;
            was.on.same_move(&next.on) && !again
        }
        _ => false,
    };
    let person = turn.waits.iter().find(|wait| wait.caller);
    if let Some(id) = person.filter(|_| !stands).map(|wait| wait.id.clone()) {
        turn.wait_ended(&id, None);
    }
}

/// Each question that the place asks now, and each that its caller answered
/// (each-wait-of-a-place-on-its-caller-is-one-question).
fn questions(turn: &mut Turn, next: &HeldState) {
    for question in crate::drive::held_questions(next) {
        let facts = question.facts;
        let held = turn.questions.get(&facts.key).cloned();
        if held.is_none() {
            let moves = facts.moves.iter().filter_map(|word| match word.as_str() {
                "answer" => Some(v10::Move::Answer),
                "retry" => Some(v10::Move::Retry),
                "drop" => Some(v10::Move::Drop),
                "ask" => Some(v10::Move::Ask),
                _ => None,
            });
            // A decision is asked by its region, in the state that carries it.
            let (stage, region) = match (question.asked, facts.stage) {
                (crate::drive::Asked::Decision { region }, state) => {
                    let region = state.map(|state| v10::RegionStateOrNoneInner {
                        entered_at: facts.asked_at.clone().into(),
                        region: region.into(),
                        state: state.into(),
                    });
                    (None, region)
                }
                (_, stage) => (stage, None),
            };
            turn.asked(
                &facts.id,
                &facts.key,
                stage,
                region,
                facts.words.as_deref(),
                facts.addressee.clone(),
                moves.collect(),
                facts.set.as_ref(),
            );
        }
        let open = held.as_ref().is_none_or(|held| !held.answered);
        if let Some(answer) = facts.answer.filter(|_| open) {
            let id = held.map_or(facts.id, |held| held.id);
            turn.answered(&id, answer, &[]);
        }
    }
}

/// Each stage's wait for a person's round.
fn rounds(turn: &mut Turn, next: &HeldState) {
    for (index, stage) in next.stages.iter().enumerate() {
        let Some(was) = turn.stages.get(index).map(|stage| stage.round.clone()) else {
            continue;
        };
        let name = stage.name.clone();
        let id = turn
            .waits
            .iter()
            .find(|wait| wait.on == "claims_review" && wait.stage.as_deref() == Some(&name))
            .map(|wait| wait.id.clone());
        if was == stage.round {
            // The accept that resumed an agent cut off ends its stage too, and
            // the wait that began since. A fresh start holds no round, so the
            // wait of the start before it is over.
            let ends = matches!(stage.state, StageState::Delivered | StageState::Finished);
            let fresh = was.is_none();
            let taken = was.and_then(|was| was.taken).filter(|_| ends);
            if let Some(id) = id.filter(|_| fresh || taken.is_some()) {
                turn.wait_ended(&id, taken);
            }
            continue;
        }
        let Some(round) = &stage.round else {
            if let Some(id) = id {
                turn.wait_ended(&id, None);
            }
            continue;
        };
        let began = was.as_ref().is_some_and(|was| was.began == round.began);
        let before = was.as_ref().and_then(|was| was.taken);
        if let Some(id) = id.as_ref().filter(|_| !began) {
            turn.wait_ended(id, before);
        }
        let stood = id.filter(|_| began);
        let again = stood.is_none() && began;
        let id = match stood {
            Some(id) => id,
            None => turn.wait(Wait {
                on: "claims_review",
                stage: Some(name),
                since: round.since,
                words: crate::round::why_it_waits(round),
                round_from: crate::round::began_at_entry(stage, before),
                origin: next.place.claims_origin.clone(),
                ..Wait::default()
            }),
        };
        let held = turn.stages[index].round.clone();
        let moved = held.map(|held| (held.waiting != round.waiting, held.unread != round.unread));
        if let Some((claims, unread)) = moved.filter(|(claims, unread)| *claims || *unread) {
            // Claims that a look could not read stand as they were.
            let read = claims || (unread && round.unread.is_none());
            let claims = read.then_some(&round.waiting[..]);
            turn.wait_changed(&id, round.unread.as_deref(), claims);
        }
        // What the last round took ends no wait on this one.
        let ended = was.as_ref().and_then(|was| was.ended);
        if round.ended.is_some() && (again || round.ended != ended || round.taken != before) {
            turn.wait_ended(&id, round.taken);
        }
    }
}

/// What the last look read of each agent, where it is not what the look
/// before left.
fn looks(turn: &mut Turn, next: &HeldState) {
    for (index, stage) in next.stages.iter().enumerate() {
        if let Some(start) = &stage.start {
            turn.agent_read(index, start);
        }
    }
}

/// Copies to `told`, a state folded from events, each fact of `held` that no
/// event says, where what it belongs to stands in both. Flume host keeps
/// these facts while it runs, and after a start it reads each again from the
/// place that its line here names. No decision needs one that a start loses
/// (each-event-of-a-place-holds-its-own-facts).
pub fn unsaid(held: &HeldState, told: &mut HeldState) {
    // The spans of the waits: the trace alone reads them.
    told.waits.clone_from(&held.waits);
    // The command that makes the place: the host's processes say whether it
    // lives.
    if let (Phase::Making { by }, Phase::Making { by: told }) = (&held.phase, &mut told.phase) {
        told.clone_from(by);
    }
    // Whom a tidied place waits for: the deliveries of its drive's store.
    if let (
        Phase::Tidied { pending_for, .. },
        Phase::Tidied {
            pending_for: told, ..
        },
    ) = (&held.phase, &mut told.phase)
    {
        told.clone_from(pending_for);
    }
    // The words that an act refused with after it took a move: the answer
    // that the same run writes next holds them.
    for (done, told) in held.done_moves.iter().zip(&mut told.done_moves) {
        if done.id == told.id {
            told.words.clone_from(&done.words);
        }
    }
    let (ours, submission) = (&held.submission, &mut told.submission);
    // What each settle reads again from the merge queue: its entries, the
    // request's outcome and the entries that it replaced.
    submission.unread.clone_from(&ours.unread);
    submission.passed_over.clone_from(&ours.passed_over);
    if (ours.submits, &ours.id) == (submission.submits, &submission.id) {
        submission.request_read = ours.request_read;
        for one in &mut submission.earlier {
            if let Some(ours) = ours.earlier.iter().find(|ours| ours.id == one.id) {
                one.replaced = ours.replaced;
            }
        }
    }
    // The words of the wait on the caller, before they were cut to what an
    // event holds: worked out from the stage at each read. Another question is
    // the same move, and has words and a time of its own.
    if let (Some(held), Some(told)) = (&held.waiting, &mut told.waiting) {
        let another = told.on.why == Waits::Answer && held.on.since != told.on.since;
        if held.on.same_move(&told.on) && !another {
            told.on = held.on.clone();
        }
    }
    // A forecast that could not be read, and the time of the last look: the
    // next look asks the merge queue again.
    let unread = |of: &ForecastHeld| matches!(of.forecast, Forecast::CouldNotRead { .. });
    if held.forecast.as_ref().is_some_and(unread) {
        told.forecast.clone_from(&held.forecast);
    }
    if let (Some(held), Some(told)) = (&held.forecast, &mut told.forecast) {
        if held.forecast == told.forecast {
            told.at = held.at;
        }
    }
    // Whether an end's delivery is recorded: the deliveries of the drive's
    // store. Whether the claimed words were sent: the agent's own record.
    for (end, told) in held.ends.iter().zip(&mut told.ends) {
        if end.same(&told.of) {
            told.delivery_recorded = end.delivery_recorded;
            if let (Some(claim), Some(told)) = (&end.claim, &mut told.claim) {
                told.sent = claim.sent;
            }
        }
    }
    for (stage, told) in held.stages.iter().zip(&mut told.stages) {
        stage_unsaid(stage, told);
    }
    // How often a stage of the statechart sent work back, where what its
    // transition took does not say which stage found it: the place goes on,
    // and a start may give that stage one round more.
    if let (Some(held), Some(told)) = (&held.chart, &mut told.chart) {
        for (path, stage) in &held.stages {
            if let Some(told) = told.stages.get_mut(path) {
                told.send_backs = stage.send_backs;
            }
        }
    }
}

fn stage_unsaid(stage: &StageHeld, told: &mut StageHeld) {
    // An agent's word that it started, and a stage read stuck whose agent
    // was not read out yet, are read again at the next look.
    let looked = |from: &[StageState], to: StageState| {
        stage.state == to && from.contains(&told.state) && same_run(told, stage)
    };
    if looked(&[StageState::Starting], StageState::Started)
        || looked(
            &[StageState::Starting, StageState::Started, StageState::Begun],
            StageState::Stuck,
        ) && stage.end.is_none()
        || looked(&[StageState::Stuck], StageState::Begun) && told.end.is_none()
    {
        told.state = stage.state;
        told.since = stage.since;
    }
    // The claims of a round past the first that an event names: the next look
    // at the round.
    if let (Some(round), Some(told)) = (&stage.round, &mut told.round) {
        let first = round.waiting.get(..super::turn::CLAIMS);
        if first == Some(&told.waiting[..]) {
            told.waiting.clone_from(&round.waiting);
        }
    }
    // The agent in the pane that a start waits beside: the terminal.
    if let (Some(room), Some(told)) = (&stage.room, &mut told.room) {
        told.left.clone_from(&room.left);
        // The source of its context that was not read, whose words the wait
        // on the caller has as first read: the source, asked again.
        told.context.clone_from(&room.context);
    }
    if let (Some(end), Some(told)) = (&stage.end, &mut told.end) {
        if let (Some(closed), Some(told)) = (&end.closed, &mut told.closed) {
            // When the agent of a session let go was seen to have exited:
            // the terminal.
            told.ended_at = closed.ended_at;
        }
    }
    let (Some(start), Some(told)) = (&stage.start, &mut told.start) else {
        return;
    };
    if (start.n, start.identity.resume) != (told.n, told.identity.resume) {
        return;
    }
    // Each look works it out from the times that the start holds.
    told.past_limit = start.past_limit;
    // The commands that open the agent and hand it words: the open acts,
    // which a start takes up.
    if told.opening.is_some() && start.opening.is_some() {
        told.opening.clone_from(&start.opening);
    }
    if told.handing.is_some() && start.handing.is_some() {
        told.handing = start.handing;
    }
    // The prompt before it was sent: composed again for the start.
    if told.prompt.sendings.is_empty() {
        told.prompt.text.clone_from(&start.prompt.text);
        told.prompt.carried = start.prompt.carried;
    }
    // What the agent shows now, and when flume last looked: the agent.
    if start.unanswered.is_some() == told.unanswered.is_some() {
        told.unanswered.clone_from(&start.unanswered);
    }
    if let (Some(held), Some(told)) = (&start.waiting_read, &mut told.waiting_read) {
        if held.since == told.since {
            told.at = held.at;
        }
    }
    let exited = |of: &Option<Observed>| {
        of.as_ref()
            .is_some_and(|of| matches!(of.observation, Observation::Exited { .. }))
    };
    if !exited(&start.observed) && !exited(&told.observed) {
        told.observed.clone_from(&start.observed);
    }
}

/// Each fact in which `told` is not `next`, by its path.
pub fn differences(told: &HeldState, next: &HeldState) -> Vec<String> {
    differences_but(told, next, &|_, _| false)
}

/// Whether two values that differ say one thing all the same.
type Same<'a> = &'a dyn Fn(&serde_json::Value, &serde_json::Value) -> bool;

/// [`differences`] but for those that are the `same`.
fn differences_but(told: &HeldState, next: &HeldState, same: Same) -> Vec<String> {
    if told == next {
        return vec![];
    }
    let json = |of: &HeldState| serde_json::to_value(of).unwrap_or_default();
    let mut found = vec![];
    let passed = std::cell::Cell::new(false);
    let same = |told: &serde_json::Value, next: &serde_json::Value| {
        let same = same(told, next);
        passed.set(passed.get() || same);
        same
    };
    differ("", &json(told), &json(next), &same, &mut found);
    if found.is_empty() && !passed.get() {
        found.push("a fact that its document leaves out".to_string());
    }
    found
}

/// Adds to `found` each path under `path` at which `told` and `next`
/// differ and are not the `same`.
fn differ(
    path: &str,
    told: &serde_json::Value,
    next: &serde_json::Value,
    same: Same,
    found: &mut Vec<String>,
) {
    use serde_json::Value::{Array, Null, Object};
    let under = |key: &str| match path {
        "" => key.to_string(),
        path => format!("{path}.{key}"),
    };
    match (told, next) {
        (told, next) if told == next || same(told, next) => {}
        (Object(told), Object(next)) => {
            let keys: std::collections::BTreeSet<&String> =
                told.keys().chain(next.keys()).collect();
            for key in keys {
                let (told, next) = (told.get(key), next.get(key));
                differ(
                    &under(key),
                    told.unwrap_or(&Null),
                    next.unwrap_or(&Null),
                    same,
                    found,
                );
            }
        }
        (Array(told), Array(next)) if told.len() == next.len() => {
            for (at, (told, next)) in told.iter().zip(next).enumerate() {
                differ(&under(&at.to_string()), told, next, same, found);
            }
        }
        _ => found.push(shown(path, told, next)),
    }
}

/// The path of a fact, with both its values in a build with its checks on
/// alone: a value can be a secret.
fn shown(path: &str, told: &serde_json::Value, next: &serde_json::Value) -> String {
    match cfg!(debug_assertions) {
        true => format!("{path} (the events say {told}, the change {next})"),
        false => path.to_string(),
    }
}
