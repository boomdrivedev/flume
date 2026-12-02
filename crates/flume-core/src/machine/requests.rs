//! The events of the requests whose acts read the world before they are
//! decided: a hold, a priority, a statechart decision's answer, a
//! stop-short and a launch. Each is decided here from the place's state,
//! the request and what its act read, and no act makes its event
//! (each-place-is-a-state-machine-built-from-its-events).

use super::Refused;
use crate::launch::and_list;
use crate::prompt::{addressed, listed_names};
use crate::Commit;
use flume_seams::*;

/// What the act of a request read of the world, which the machine decides
/// the request against beside the place's state: the host's clock, how
/// many places stand on a base place's branch, and, for a stop-short,
/// what was read of its agent.
#[derive(Clone, Debug, Default)]
pub struct Readings {
    pub now: Seconds,
    pub on_branch: Option<usize>,
    pub stop_short: Option<StopShortRead>,
}

/// What a stop-short's act read of its agent: whether its agent is live,
/// the lines its stage made, until when the agent is kept open for its
/// answer, and the record of its prompt's receipt where it was read now.
#[derive(Clone, Debug)]
pub struct StopShortRead {
    pub live: bool,
    pub made: Material<Vec<Made>>,
    pub open_until: Option<Seconds>,
    pub record: Option<String>,
}

fn refused(words: String) -> Refused {
    Refused(words)
}

/// The event of a hold on `on` of the place `state`, with `words` and a
/// bound where it holds the move the place waits on; refused naming why.
pub(crate) fn hold(
    state: &HeldState,
    on: &HoldOn,
    words: &str,
    bound: Option<Seconds>,
    readings: &Readings,
) -> Result<Commit, Refused> {
    let place = &state.place.id;
    let asked = hold_asked(on).with("words", words);
    if state.phase != Phase::Live {
        return Err(refused(format!("the work of the place {place} is over")));
    }
    if *on == HoldOn::Waiting {
        let Some(mut waiting) =
            crate::held::waiting_read(state, readings.on_branch, Some(readings.now))
        else {
            return Err(refused(format!(
                "the place {place} waits on no move of its caller's"
            )));
        };
        waiting.stalled = false;
        return Ok(asked.with_some("bound", bound).with("waiting", waiting));
    }
    if bound.is_some() {
        return Err(refused(
            "a bound is given only to a hold on the move the place waits on".into(),
        ));
    }
    let index = match on {
        HoldOn::Stage { stage } => {
            match state.stages.iter().position(|held| &held.name == stage) {
                Some(index) => Some(index),
                // A statechart kind's stage by its path holds each of its
                // sessions not yet started.
                None if crate::chart::is_chart_stage(state, stage) => None,
                None => return Err(refused(format!("the place {place} has no stage {stage}"))),
            }
        }
        HoldOn::Submission if !state.place.materials.kind.lands => {
            return Err(refused(format!(
                "the place {place}'s kind does not land, so it has no submission"
            )))
        }
        HoldOn::Submission | HoldOn::Waiting => None,
    };
    if let Some(hold) = state.holds.iter().find(|hold| hold.on == *on) {
        let what = match on {
            HoldOn::Stage { stage } => format!("the stage {stage}"),
            HoldOn::Submission => "the submission".into(),
            HoldOn::Waiting => "the move it waits on".into(),
        };
        return Err(refused(format!(
            "{what} of the place {place} is on hold already, since {}",
            hold.since
        )));
    }
    let mut on_hold = vec![];
    match index {
        Some(index) => {
            let repeats = state.declared(index).repeats;
            let stage = &state.stages[index];
            let unstarted = matches!(
                stage.state,
                StageState::NotReached
                    | StageState::OnHold
                    | StageState::WaitingForRoom
                    | StageState::WaitingOnReadiness
            );
            let next_repetition =
                repeats && (stage.state.running() || stage.state == StageState::Repeating);
            let current = state.current == Some(index) || state.chart.is_some();
            if current && !unstarted && !next_repetition {
                return Err(refused(format!(
                    "the stage {} of the place {place} has started; a hold is put on a stage not started, or on a repeating stage's next repetition while one runs",
                    stage.name
                )));
            }
            if stage.state == StageState::WaitingForRoom {
                on_hold.push(index);
            }
        }
        None => match on {
            HoldOn::Stage { stage: path } => {
                for (index, _) in state.stages.iter().enumerate().filter(|(_, stage)| {
                    stage.state == StageState::WaitingForRoom
                        && stage
                            .session
                            .as_ref()
                            .is_some_and(|session| &session.stage == path)
                }) {
                    on_hold.push(index);
                }
            }
            _ => {
                let submission = &state.submission;
                if submission.submits > 0 && submission.verdict.is_none() {
                    return Err(refused(format!(
                        "the submission of the place {place} is made and not yet decided"
                    )));
                }
            }
        },
    }
    Ok(if on_hold.is_empty() {
        asked
    } else {
        asked.with("held", on_hold)
    })
}

/// The event of a hold asked on `on`, its words to follow.
fn hold_asked(on: &HoldOn) -> Commit {
    match on {
        HoldOn::Stage { stage } => Commit::of("v1.HoldAsked")
            .with("on", "stage")
            .with("stage", stage),
        HoldOn::Submission => Commit::of("v1.HoldAsked").with("on", "submission"),
        HoldOn::Waiting => Commit::of("v1.HoldAsked").with("on", "waiting"),
    }
}

/// The event of the place `state` given the priority `priority`, none
/// where it holds that priority already; refused where its work is over.
pub(crate) fn priority(state: &HeldState, priority: i64) -> Result<Option<Commit>, Refused> {
    if state.phase != Phase::Live {
        return Err(refused(format!(
            "the work of the place {} is over",
            state.place.id
        )));
    }
    Ok(
        (state.priority != priority)
            .then(|| Commit::of("v1.PriorityAsked").with("given", priority)),
    )
}

/// The event of the answer `answer` by `by` to the decision standing at
/// `region` of the statechart place `state`, numbered `<region>#<n>`;
/// refused naming the region where no decision stands there, with the
/// regions where one does, and naming the answer taken where one is not
/// yet applied.
pub(crate) fn answer(
    state: &HeldState,
    region: &str,
    answer: &str,
    by: &str,
) -> Result<Commit, Refused> {
    let place = &state.place.id;
    if state.phase != Phase::Live {
        return Err(refused(format!("the work of the place {place} is over")));
    }
    let Some(chart) = state.chart.as_ref() else {
        return Err(refused(format!(
            "the place {place}'s kind is no statechart kind, so it has no decision"
        )));
    };
    if crate::chart::decision_at(state, region).is_none() {
        let standing: Vec<String> = chart
            .decisions
            .iter()
            .map(|decision| decision.region.clone())
            .collect();
        return Err(refused(format!(
            "the region {region} of the place {place} carries no decision standing; {}",
            if standing.is_empty() {
                "none stands".to_string()
            } else {
                format!("one stands at {}", and_list(standing))
            }
        )));
    }
    if let Some(taken) = crate::chart::unapplied(chart, region) {
        return Err(refused(format!(
            "the decision at {region} of the place {place} was answered {} by {} at {}, and the next settle applies it; an answer is taken once",
            taken.answer, taken.by, taken.at
        )));
    }
    let n = 1 + chart
        .answers
        .iter()
        .filter(|given| given.region == region)
        .count();
    Ok(Commit::of("v1.AnswerGiven")
        .with("question", region)
        .with("words", answer)
        .with("by", by)
        .with("id", format!("{region}#{n}")))
}

/// The event of the stop-short of the start at `index` of `state` with
/// `words`, needing an answer or having found work, naming the role `to`
/// where it names one, as its act read its agent `read`: its stage ended
/// short, the lines it made, its group and until when its agent is kept
/// open; refused where the secret is not the start's, the stop-short names
/// a role its prompt did not list, its stage is not running or its agent
/// is not live.
pub(crate) fn stop_short(
    state: &HeldState,
    index: usize,
    said: &Said<'_>,
    read: &StopShortRead,
) -> Result<Commit, Refused> {
    let Said {
        identity,
        secret,
        words,
        kind,
        to,
    } = *said;
    let Some(start) = state.stages[index].start.as_ref() else {
        return Err(refused(format!(
            "no live agent of a place's current stage is {identity}"
        )));
    };
    if start.secret.0 != secret {
        return Err(refused(format!("the secret is not {identity}'s start's")));
    }
    if !read.live {
        return Err(refused(format!("the agent {identity} is not live")));
    }
    let stream = &state.place.stream.name;
    let addressee = to.map(|to| addressed(to, stream));
    if let Some(addressee) = &addressee {
        if !start.may_name.contains(addressee) {
            let to = to.unwrap_or_default();
            return Err(refused(if start.may_name.is_empty() {
                format!(
                    "the stop-short names `{to}`, and its prompt listed no role it may name: stop short naming none"
                )
            } else {
                format!(
                    "the stop-short names `{to}`, which its prompt did not list: it may name {}, or none",
                    listed_names(&start.may_name, stream)
                )
            }));
        }
    }
    if !state.stages[index].state.running() {
        return Err(refused(format!("the stage of {identity} is not running")));
    }
    Ok(Commit::of("v1.NeedsSaid")
        .of_start(state, index)
        .with("words", words)
        .with("needs", kind)
        .with_some("addressee", addressee.as_ref())
        .with("made", &read.made)
        .with_some("group", start.group.as_ref())
        .with_some("open_until", read.open_until)
        .with_some("record", read.record.as_ref()))
}

/// A stop-short as its agent's command says it: the agent and its secret,
/// its words, whether it needs an answer or found work, and the role it
/// names.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Said<'a> {
    pub identity: &'a str,
    pub secret: &'a str,
    pub words: &'a str,
    pub kind: StopKind,
    pub to: Option<&'a str>,
}

/// The event of a launch's request, `first` the place it makes as its act
/// resolved it, named by its trace, and `request` the request's id.
pub(crate) fn launch(first: &HeldState, request: &str) -> Commit {
    let by = match &first.phase {
        Phase::Making { by } => by.clone(),
        _ => String::new(),
    };
    let mut launch = Commit::of("v1.LaunchAsked")
        .with("request", request)
        .with("by", by)
        .with("record", &first.place)
        .with("priority", first.priority)
        .with("stall_after", first.stall_after)
        .with_some("role", first.role.as_ref())
        .with("trace", &first.trace)
        .with_some("before", first.submission.before.as_ref())
        .with_some("chart", first.chart.as_ref());
    if !first.holds.is_empty() {
        launch = launch.with("holds", &first.holds);
    }
    launch
}
