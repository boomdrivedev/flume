//! A stage that the computer's stop or its user's sign-out cut off: the
//! question that its place then waits on says so, no other question does, and
//! a retry that names the question is taken once
//! (a-lost-stage-waits-for-its-caller,
//! each-wait-of-a-place-on-its-caller-is-one-question).

use super::question_moves::{fix_asking, fix_lost, store_id};
use super::restart::starting_when_stopped;
use super::settling::{deliver_fix, fix_begun, write_change};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Answer, Answering, Retry};
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "cut off: a restart of the computer in the middle of an agent's work is said in status and in the question, and flume starts nothing",
            cites: &["45", "77", "130"],
            run: a_restart_in_the_middle_of_work,
        },
        Scenario {
            name: "cut off: a restart of the computer before an agent began is said of its never-begun stage",
            cites: &["45", "77", "130"],
            run: a_restart_before_the_agent_began,
        },
        Scenario {
            name: "cut off: a stage whose agent had made its deliverable before the computer's restart closes delivered, and nothing is said of the restart",
            cites: &["45", "77"],
            run: a_restart_after_the_first_commit,
        },
        Scenario {
            name: "cut off: a restart of the computer between two stages starts the next one, and asks nothing",
            cites: &["77", "130"],
            run: a_restart_between_two_stages,
        },
        Scenario {
            name: "cut off: a stage that asks a person keeps its question over a restart of the computer, which it says nothing of",
            cites: &["42", "77", "130"],
            run: a_restart_while_an_agent_asks,
        },
        Scenario {
            name: "cut off: a sign-out is said as one, and still is after the computer's next restart",
            cites: &["45", "77", "130"],
            run: a_sign_out,
        },
        Scenario {
            name: "cut off: an agent that outlived its user's sign-out and died later is lost for no reason that flume says",
            cites: &["45", "130"],
            run: an_agent_that_outlived_the_sign_out,
        },
        Scenario {
            name: "cut off: two restarts of the computer in ten minutes ask two questions, and a retry of each starts one agent",
            cites: &["45", "49", "77", "130"],
            run: two_restarts,
        },
        Scenario {
            name: "cut off: a restart of flume host alone cuts nothing off",
            cites: &["77"],
            run: a_restart_of_flume_host_alone,
        },
        Scenario {
            name: "cut off: an agent that died an hour before the computer's restart was not cut off by it",
            cites: &["45", "77", "130"],
            run: an_agent_that_died_before,
        },
        Scenario {
            name: "cut off: a second retry that names an answered question is refused as answered, by its key and by its id, and starts nothing",
            cites: &["45", "49", "74"],
            run: a_question_named_twice,
        },
        Scenario {
            name: "cut off: a retry that names no question of the place, or another stage than its question's, is refused and starts nothing",
            cites: &["45", "49"],
            run: a_question_misnamed,
        },
    ]
}

/// The computer stops and starts again: no agent lives, and flume host starts
/// anew.
fn computer_restarts(world: &World) {
    world.host.reboot();
    host_starts(world);
}

/// The user signs out, which ends their agents, and in again.
fn user_signs_out(world: &World) {
    world.host.sign_in_again();
    host_starts(world);
}

fn host_starts(world: &World) {
    world.restart();
    world.terminal.forget_all();
    world.engine().on_host_start();
    world.engine().settle(None);
}

/// The questions of waits that the store holds of the place, oldest first.
fn waits(world: &World, id: &PlaceId) -> Result<Vec<QuestionFacts>, String> {
    let place = world
        .drive
        .place(&store_id(world, id)?)?
        .ok_or("the store holds no such place")?;
    let mut waits = place.questions;
    waits.retain(|question| question.key.starts_with("wait/"));
    waits.sort_by(|one, other| one.id.cmp(&other.id));
    Ok(waits)
}

/// Whether the place waits on a retry of code for `why`, status and its newest
/// question saying `cut_off_by` and `words`; that question.
fn waits_on(
    world: &World,
    id: &PlaceId,
    why: Waits,
    cut_off_by: Option<CutOff>,
    words: &str,
) -> Result<QuestionFacts, String> {
    let on = world.status(id)?.waiting_on.ok_or("it waits on nobody")?;
    ensure_eq!(
        (on.act, on.stage.as_deref(), on.why, on.cut_off_by),
        (Act::Retry, Some("code"), why, cut_off_by),
        "what status gives the place waiting on"
    );
    let asked = waits(world, id)?.pop().ok_or("the store asks nothing")?;
    ensure_eq!(asked.words.as_deref(), Some(words), "the question's words");
    Ok(asked)
}

/// A retry of the place that names the question `named`.
fn retry_of(world: &World, id: &PlaceId, target: Retry, named: &str) -> Answer {
    let answering = Answering {
        question: Some(named.to_string()),
        ..Answering::default()
    };
    world
        .engine()
        .retry_answering(id, target, None, false, &answering)
}

fn opened(world: &World) -> usize {
    world.terminal.log.count("open")
}

const RESTARTED: &str = "lost: The computer restarted while the agent was at work.";
const SIGNED_OUT: &str = "lost: You signed out while the agent was at work.";

fn a_restart_in_the_middle_of_work(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    computer_restarts(&world);
    let by = Some(CutOff::ComputerStopped);
    let asked = waits_on(&world, &id, Waits::Lost, by, RESTARTED)?;
    // It says the same once flume host starts again from the stores alone.
    world.restart();
    world.engine().settle(None);
    let again = waits_on(&world, &id, Waits::Lost, by, RESTARTED)?;
    ensure_eq!(again.id, asked.id, "the question after another start");
    ensure_eq!(opened(&world), 1, "the agents opened with no retry");
    Ok(())
}

fn a_restart_before_the_agent_began(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    starting_when_stopped(&world, &id, &code);
    computer_restarts(&world);
    waits_on(
        &world,
        &id,
        Waits::NeverBegun,
        Some(CutOff::ComputerStopped),
        "never begun: The computer restarted before the agent began.",
    )?;
    ensure_eq!(opened(&world), 1, "the agents opened with no retry");
    Ok(())
}

fn a_restart_after_the_first_commit(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    deliver_fix(&world, &id);
    computer_restarts(&world);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Delivered),
        "code, whose agent had committed"
    );
    ensure_eq!(waits(&world, &id)?, vec![], "the questions asked");
    Ok(())
}

fn a_restart_between_two_stages(_: &()) -> Outcome {
    let world = World::new();
    launched(&world.engine.launch(&launch("change", "plan", Some("x"))))?;
    let id = World::id("change", "plan");
    world.settle(&id);
    write_change(&world, "plan");
    computer_restarts(&world);
    ensure_eq!(
        world.stage_state(&id, "construct"),
        Some(StageState::Delivered),
        "construct"
    );
    ensure!(
        world
            .stage_state(&id, "code")
            .is_some_and(StageState::running),
        "code did not start by itself: {:?}",
        world.stage_state(&id, "code")
    );
    ensure_eq!(waits(&world, &id)?, vec![], "the questions asked");
    Ok(())
}

fn a_restart_while_an_agent_asks(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_asking(&world, "one")?;
    let before = world.status(&id)?.waiting_on.ok_or("it asks nobody")?;
    computer_restarts(&world);
    let after = world.status(&id)?.waiting_on.ok_or("it asks nobody")?;
    ensure_eq!(
        (after.why, after.since, after.words, after.cut_off_by),
        (Waits::Answer, before.since, before.words, None),
        "what the place waits on after the restart"
    );
    ensure_eq!(waits(&world, &id)?, vec![], "the other questions asked");
    Ok(())
}

fn a_sign_out(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    user_signs_out(&world);
    let by = Some(CutOff::UserSignedOut);
    let asked = waits_on(&world, &id, Waits::Lost, by, SIGNED_OUT)?;
    world.host.advance(60);
    computer_restarts(&world);
    let after = waits_on(&world, &id, Waits::Lost, by, SIGNED_OUT)?;
    ensure_eq!(after.id, asked.id, "the question after the restart");
    Ok(())
}

fn an_agent_that_outlived_the_sign_out(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    world.host.sign_in_again();
    world.restart();
    world.engine().on_host_start();
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code, whose agent lives on"
    );
    world.host.advance(600);
    world
        .terminal
        .kill(&World::identity("fix", "one", "code", 1));
    world.settle(&id);
    waits_on(&world, &id, Waits::Lost, None, "lost").map(drop)
}

fn two_restarts(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let by = Some(CutOff::ComputerStopped);
    computer_restarts(&world);
    let first = waits_on(&world, &id, Waits::Lost, by, RESTARTED)?;
    let answer = retry_of(&world, &id, Retry::Current, &first.key);
    ensure!(answer.refusal().is_none(), "the first retry: {answer:?}");
    world.settle(&id);
    ensure_eq!(opened(&world), 2, "the agents opened after the first");
    world.host.advance(600);
    computer_restarts(&world);
    let second = waits_on(&world, &id, Waits::Lost, by, RESTARTED)?;
    ensure!(first.id != second.id, "one question for two restarts");
    let answer = retry_of(&world, &id, Retry::Current, &first.key);
    ensure!(
        answer.refusal().is_some(),
        "a retry named the first question"
    );
    ensure_eq!(opened(&world), 2, "the agents opened by the first's name");
    let answer = retry_of(&world, &id, Retry::Current, &second.key);
    ensure!(answer.refusal().is_none(), "the second retry: {answer:?}");
    ensure_eq!(opened(&world), 3, "the agents opened after both");
    Ok(())
}

fn a_restart_of_flume_host_alone(_: &()) -> Outcome {
    let world = World::new();
    world.host.reboot();
    world.host.sign_in_again();
    let id = fix_begun(&world, "one")?;
    world.restart();
    world.engine().on_host_start();
    world.engine().settle(None);
    ensure_eq!(
        (
            world.stage_state(&id, "code"),
            world.status(&id)?.waiting_on
        ),
        (Some(StageState::Begun), None),
        "code, and what its place waits on"
    );
    ensure_eq!(waits(&world, &id)?, vec![], "the questions asked");
    // An agent that ended meanwhile is lost, and no stop's.
    host_starts(&world);
    waits_on(&world, &id, Waits::Lost, None, "lost").map(drop)
}

fn an_agent_that_died_before(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_lost(&world, "one")?;
    let asked = waits_on(&world, &id, Waits::Lost, None, "lost")?;
    world.host.advance(3600);
    computer_restarts(&world);
    let after = waits_on(&world, &id, Waits::Lost, None, "lost")?;
    ensure_eq!(after.id, asked.id, "the question after the restart");
    Ok(())
}

fn a_question_named_twice(_: &()) -> Outcome {
    for by_id in [false, true] {
        let world = World::new();
        let id = fix_begun(&world, "one")?;
        computer_restarts(&world);
        let by = Some(CutOff::ComputerStopped);
        let asked = waits_on(&world, &id, Waits::Lost, by, RESTARTED)?;
        let named = if by_id { &asked.id } else { &asked.key };
        let first = retry_of(&world, &id, Retry::Current, named);
        ensure!(first.refusal().is_none(), "the first retry: {first:?}");
        // The caller was cut off too, and asks again.
        for named in [&asked.key, &asked.id] {
            let second = retry_of(&world, &id, Retry::Current, named);
            let why = second.refusal().unwrap_or_default().to_string();
            ensure!(
                why.contains(named.as_str()) && why.contains("was answered"),
                "the second retry was not refused as answered: {second:?}"
            );
        }
        ensure_eq!(opened(&world), 2, "the agents opened");
    }
    Ok(())
}

fn a_question_misnamed(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    computer_restarts(&world);
    let by = Some(CutOff::ComputerStopped);
    let asked = waits_on(&world, &id, Waits::Lost, by, RESTARTED)?;
    for (target, named, says) in [
        (Retry::Current, "wait/lost/code/1", "holds no question"),
        (Retry::Submission, asked.key.as_str(), "is code's"),
    ] {
        let answer = retry_of(&world, &id, target, named);
        ensure!(
            answer.refusal().is_some_and(|why| why.contains(says)),
            "the retry that names {named}: {answer:?}"
        );
    }
    ensure_eq!(opened(&world), 1, "the agents opened");
    Ok(())
}
