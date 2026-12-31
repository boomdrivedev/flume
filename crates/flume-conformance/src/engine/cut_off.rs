//! A stage that the computer's stop or its user's sign-out cut off: the
//! question that its place then waits on says so, no other question does, and
//! a retry that names the question is taken once
//! (a-lost-stage-waits-for-its-caller,
//! each-wait-of-a-place-on-its-caller-is-one-question).

use super::command_stages::{
    command_stage, exits, launcher_says, update_launch, update_of, MOVE, PARAMS, UPDATE_UNTAKEN,
};
use super::question_moves::{fix_asking, fix_lost, store_id};
use super::restart::starting_when_stopped;
use super::settling::{deliver_fix, fix_begun, write_change};
use super::starts::one_own_key;
use super::statecharts::listed_sessions;
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Answer, Answering, Retry};
use flume_fakes::Plan;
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
            name: "cut off: an agent that ended two seconds before flume host, at the computer's stop, is said to be cut off once the computer started again, by its question's new words",
            cites: &["45", "77", "130"],
            run: an_agent_that_ended_just_before_the_host,
        },
        Scenario {
            name: "cut off: an agent that ended two seconds before flume host, with no restart of the computer after it, is lost for no reason that flume says, a later restart's among them",
            cites: &["45", "77", "130"],
            run: an_agent_that_ended_before_the_host_alone,
        },
        Scenario {
            name: "cut off: a retry given between an agent's end and the computer's stop is not repeated, and the new agent's question alone says the stop",
            cites: &["45", "49", "77", "130"],
            run: a_retry_given_in_between,
        },
        Scenario {
            name: "cut off: an agent that ended in the last moments before a sign-out is said to be cut off by it, and one never begun by the computer's stop",
            cites: &["45", "77", "130"],
            run: other_ends_in_the_last_moments,
        },
        Scenario {
            name: "cut off: an end is judged once more only within 90 seconds of the end of flume host's run, and only where that run wrote its end",
            cites: &["45", "77", "130"],
            run: the_time_that_a_stop_takes,
        },
        Scenario {
            name: "cut off: an agent that asked in words of its own, or was stopped by its caller, just before the computer's stop is never judged anew",
            cites: &["42", "45", "77", "130"],
            run: an_end_that_is_explained,
        },
        Scenario {
            name: "cut off: an agent that ended just before somebody ended flume host by hand was not cut off by the stop that came hours later, nor by one that the system recorded none of, and one is that ended as the computer stopped for a quarter of an hour",
            cites: &["45", "77", "130"],
            run: a_stop_that_the_system_recorded,
        },
        Scenario {
            name: "cut off: an agent whose program exited by itself just before the computer's stop, with 0 or a code of its own, was not cut off by it, and one that a stop's signal ended, or whose code nothing gives, was",
            cites: &["45", "77", "130"],
            run: a_code_that_no_stop_gives,
        },
        Scenario {
            name: "cut off: of two sessions that ended just before the computer's stop, the one that the place waits on is said to be cut off, and the other once the first was retried",
            cites: &["45", "49", "77", "130"],
            run: two_sessions_in_the_last_moments,
        },
        Scenario {
            name: "cut off: a place that did not read as flume host started is judged at the look that reads it, by the stop before that start",
            cites: &["45", "77", "130"],
            run: a_place_that_reads_late,
        },
        Scenario {
            name: "cut off: a command that the computer's stop or a sign-out cut off, in the middle of its run, before it began or just before flume host ended, says so in status and in the question, and one that failed by itself does not",
            cites: &["45", "77", "130", "223"],
            run: a_command_cut_off,
        },
        Scenario {
            name: "cut off: a start that the ending terminal refused, did not answer, never brought up or gave no prompt in the last moments is said to be cut off by the stop, and one whose files were not written, or an hour before, is not",
            cites: &["45", "77", "130"],
            run: a_start_that_the_terminal_failed,
        },
        Scenario {
            name: "cut off: once flume host was asked to end, room that an agent's end frees starts no stage that waits for it, a delivered stage's next one starts nothing, and both start by themselves at the next run",
            cites: &["45", "77", "130"],
            run: nothing_opens_at_the_end,
        },
        Scenario {
            name: "cut off: an agent whose caller's stop had not ended it as the computer stopped is lost for no reason that flume says",
            cites: &["45", "77", "130"],
            run: a_stop_under_way,
        },
        Scenario {
            name: "cut off: a second retry that names an answered question is refused as answered, by its key and by its id, and starts nothing",
            cites: &["45", "49", "74"],
            run: a_question_named_twice,
        },
        Scenario {
            name: "cut off: two callers that name one question at the same moment start one agent, which no close ends, and one of them is refused",
            cites: &["45", "49", "74"],
            run: a_question_named_at_once,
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

/// flume host looks after its places, as it does once it has started.
fn host_looks(world: &World) -> Outcome {
    let engine = world.engine();
    let begun = engine.look(60)?;
    engine.end_look(&begun);
    Ok(())
}

/// Code's agent ends, `before` seconds before flume host, which hears it,
/// closes its stage and stops.
fn ends_before_the_host(world: &World, id: &PlaceId, before: Seconds) -> Outcome {
    let code = World::identity("fix", "one", "code", 1);
    ended_before_the_host(world, id, before, || world.terminal.kill(&code))
}

/// As [`ends_before_the_host`], code's agent ended as `ends` has it.
fn ended_before_the_host(
    world: &World,
    id: &PlaceId,
    before: Seconds,
    ends: impl FnOnce(),
) -> Outcome {
    host_looks(world)?;
    ends();
    world.settle(id);
    // From when flume recorded the exit, whatever the settle took after it.
    let held = world.held(id).ok_or("no held state")?;
    let stage = held.stages.iter().find(|stage| stage.name == "code");
    let ended = stage
        .and_then(|stage| stage.start.as_ref())
        .filter(|start| start.exited())
        .and_then(|start| start.observed.as_ref())
        .ok_or("the agent's exit is not recorded")?
        .at;
    let since = world.host.now().saturating_sub(ended);
    ensure!(since <= before, "the settle took {since} seconds");
    world.host.advance(before - since);
    world.engine().end_own_watch();
    Ok(())
}

/// The new words of a question that the store of the drive took.
fn reworded(world: &World) -> usize {
    let events = world.drive.events();
    let of = |event: &&flume_seams::Event| event.name() == "v1.QuestionWordsChanged";
    events.iter().filter(of).count()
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
    // The place stands while its submission is open.
    world.queue.plan_submits(vec![Plan::Hold]);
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

fn an_agent_that_ended_just_before_the_host(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    ends_before_the_host(&world, &id, 2)?;
    let asked = waits_on(&world, &id, Waits::Lost, None, "lost")?;
    world.host.advance(30);
    computer_restarts(&world);
    let by = Some(CutOff::ComputerStopped);
    let now = waits_on(&world, &id, Waits::Lost, by, RESTARTED)?;
    ensure_eq!(
        (now.id, now.key),
        (asked.id.clone(), asked.key),
        "the question"
    );
    ensure_eq!(reworded(&world), 1, "the changes of its words");
    // It says the same from the stores alone, and nothing judges it twice.
    world.restarts_as_it_stood(&id)?;
    host_looks(&world)?;
    world.engine().end_own_watch();
    computer_restarts(&world);
    let after = waits_on(&world, &id, Waits::Lost, by, RESTARTED)?;
    ensure_eq!(after.id, asked.id, "the question after another restart");
    ensure_eq!(reworded(&world), 1, "the changes of its words by then");
    ensure_eq!(opened(&world), 1, "the agents opened with no retry");
    let answer = retry_of(&world, &id, Retry::Current, &after.key);
    ensure!(answer.refusal().is_none(), "the retry: {answer:?}");
    ensure_eq!(opened(&world), 2, "the agents opened by the retry");
    Ok(())
}

fn an_agent_that_ended_before_the_host_alone(_: &()) -> Outcome {
    let world = World::new();
    world.host.reboot();
    world.host.sign_in_again();
    let id = fix_begun(&world, "one")?;
    ends_before_the_host(&world, &id, 2)?;
    host_starts(&world);
    let asked = waits_on(&world, &id, Waits::Lost, None, "lost")?;
    // The computer's restart an hour later follows another run of flume host.
    host_looks(&world)?;
    world.host.advance(3600);
    world.engine().end_own_watch();
    computer_restarts(&world);
    let after = waits_on(&world, &id, Waits::Lost, None, "lost")?;
    ensure_eq!(after.id, asked.id, "the question after the restart");
    ensure_eq!(reworded(&world), 0, "the changes of its words");
    Ok(())
}

fn a_retry_given_in_between(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    host_looks(&world)?;
    world
        .terminal
        .kill(&World::identity("fix", "one", "code", 1));
    world.settle(&id);
    let first = waits_on(&world, &id, Waits::Lost, None, "lost")?;
    let answer = retry_of(&world, &id, Retry::Current, &first.key);
    ensure!(answer.refusal().is_none(), "the retry: {answer:?}");
    world.settle(&id);
    world.host.advance(2);
    world.engine().end_own_watch();
    computer_restarts(&world);
    let by = Some(CutOff::ComputerStopped);
    let second = waits_on(&world, &id, Waits::Lost, by, RESTARTED)?;
    ensure!(second.id != first.id, "one question for two agents");
    let old = waits(&world, &id)?
        .into_iter()
        .find(|question| question.id == first.id)
        .ok_or("the first question is gone")?;
    ensure_eq!(old.words.as_deref(), Some("lost"), "the first question");
    ensure_eq!(reworded(&world), 0, "the changes of a question's words");
    let again = retry_of(&world, &id, Retry::Current, &first.key);
    ensure!(
        again
            .refusal()
            .is_some_and(|why| why.contains("was answered")),
        "a second retry by the first question: {again:?}"
    );
    ensure_eq!(opened(&world), 2, "the agents opened");
    Ok(())
}

fn other_ends_in_the_last_moments(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    ends_before_the_host(&world, &id, 2)?;
    user_signs_out(&world);
    let by = Some(CutOff::UserSignedOut);
    waits_on(&world, &id, Waits::Lost, by, SIGNED_OUT)?;

    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    starting_when_stopped(&world, &id, &code);
    ends_before_the_host(&world, &id, 2)?;
    waits_on(&world, &id, Waits::NeverBegun, None, "never begun")?;
    computer_restarts(&world);
    let by = Some(CutOff::ComputerStopped);
    let words = "never begun: The computer restarted before the agent began.";
    waits_on(&world, &id, Waits::NeverBegun, by, words)?;
    world.restarts_as_it_stood(&id)
}

fn the_time_that_a_stop_takes(_: &()) -> Outcome {
    let by = Some(CutOff::ComputerStopped);
    for (before, by, words) in [
        (90, by, RESTARTED),
        (91, None, "lost"),
        (3600, None, "lost"),
    ] {
        let world = World::new();
        let id = fix_begun(&world, "one")?;
        ends_before_the_host(&world, &id, before)?;
        computer_restarts(&world);
        waits_on(&world, &id, Waits::Lost, by, words)
            .map_err(|why| format!("an agent that ended {before} seconds before: {why}"))?;
    }
    // A run that was killed says no end, so nothing says how near it was.
    let world = World::new();
    let id = fix_lost(&world, "one")?;
    host_looks(&world)?;
    computer_restarts(&world);
    waits_on(&world, &id, Waits::Lost, None, "lost").map(drop)
}

fn an_end_that_is_explained(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_asking(&world, "one")?;
    let before = world.status(&id)?.waiting_on.ok_or("it asks nobody")?;
    ends_before_the_host(&world, &id, 30)?;
    computer_restarts(&world);
    let after = world.status(&id)?.waiting_on.ok_or("it asks nobody")?;
    ensure_eq!(
        (after.why, after.words, after.cut_off_by),
        (Waits::Answer, before.words, None),
        "what a place whose agent asked waits on"
    );

    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let stopped = world.engine().stop(&id, true);
    ensure!(stopped.refusal().is_none(), "the stop: {stopped:?}");
    ends_before_the_host(&world, &id, 30)?;
    computer_restarts(&world);
    let after = world.status(&id)?.waiting_on.ok_or("it waits on nobody")?;
    ensure_eq!(
        (after.why, after.cut_off_by),
        (Waits::Stopped, None),
        "what a place whose caller stopped its agent waits on"
    );
    ensure_eq!(reworded(&world), 0, "the changes of a question's words");
    Ok(())
}

fn a_stop_that_the_system_recorded(_: &()) -> Outcome {
    let stopped = Some(CutOff::ComputerStopped);
    type Stops = fn(&World);
    let cases: [(&str, Stops, Option<CutOff>, &str); 4] = [
        (
            "a restart hours later",
            |world| {
                world.host.advance(3 * 3600);
                world.host.reboot();
            },
            None,
            "lost",
        ),
        (
            "a sign-out hours later",
            |world| {
                world.host.advance(3 * 3600);
                world.host.sign_in_again();
            },
            None,
            "lost",
        ),
        (
            "a restart that the system recorded no shutdown of",
            |world| world.host.lose_power(),
            None,
            "lost",
        ),
        (
            "a computer that was off for a quarter of an hour",
            |world| world.host.reboot_after(900),
            stopped,
            RESTARTED,
        ),
    ];
    for (named, stops, by, words) in cases {
        let world = World::new();
        let id = fix_begun(&world, "one")?;
        ends_before_the_host(&world, &id, 30)?;
        stops(&world);
        host_starts(&world);
        waits_on(&world, &id, Waits::Lost, by, words).map_err(|why| format!("{named}: {why}"))?;
        ensure_eq!(opened(&world), 1, format!("the opens, {named}"));
    }
    Ok(())
}

fn a_code_that_no_stop_gives(_: &()) -> Outcome {
    let by = Some(CutOff::ComputerStopped);
    let coded = |code| Exit::Code { code };
    for (exit, by, words) in [
        (coded(0), None, "lost"),
        (coded(1), None, "lost"),
        (coded(130), None, "lost"),
        (coded(139), None, "lost"),
        (coded(129), by, RESTARTED),
        (coded(137), by, RESTARTED),
        (coded(143), by, RESTARTED),
        (Exit::Ended, by, RESTARTED),
        (Exit::Gone, by, RESTARTED),
    ] {
        let world = World::new();
        let id = fix_begun(&world, "one")?;
        let code = World::identity("fix", "one", "code", 1);
        ended_before_the_host(&world, &id, 30, || {
            world.terminal.send_exit(&code, exit.clone());
        })?;
        computer_restarts(&world);
        waits_on(&world, &id, Waits::Lost, by, words).map_err(|why| format!("{exit:?}: {why}"))?;
    }
    Ok(())
}

fn two_sessions_in_the_last_moments(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(REPOSITORY, vec![listed_sessions(2)]);
    launched(&world.engine.launch(&launch("one", "a", None)))?;
    let id = World::id("one", "a");
    world.settle(&id);
    host_looks(&world)?;
    let sessions = ["main.work#1/1", "main.work#1/2"];
    for session in sessions {
        world
            .terminal
            .kill(&World::identity("one", "a", session, 1));
    }
    world.settle(&id);
    for session in sessions {
        ensure_eq!(
            world.stage_state(&id, session),
            Some(StageState::Lost),
            session
        );
    }
    world.engine().end_own_watch();
    let first = waits(&world, &id)?.pop().ok_or("nothing is asked")?;
    computer_restarts(&world);
    let cut_off = |named: &str| -> Result<QuestionFacts, String> {
        let on = world.status(&id)?.waiting_on.ok_or("it waits on nobody")?;
        ensure_eq!(
            (on.stage.as_deref(), on.why, on.cut_off_by),
            (Some(named), Waits::Lost, Some(CutOff::ComputerStopped)),
            "what the place waits on"
        );
        let asked = waits(&world, &id)?;
        let of = asked.into_iter().find(|asked| asked.key.contains(named));
        let of = of.ok_or("the store asks nothing of it")?;
        ensure_eq!(of.words.as_deref(), Some(RESTARTED), "the question's words");
        Ok(of)
    };
    let now = cut_off(sessions[0])?;
    ensure_eq!(now.id, first.id, "the first question");
    let answer = retry_of(&world, &id, Retry::Stage(sessions[0].into()), &now.key);
    ensure!(answer.refusal().is_none(), "the retry: {answer:?}");
    world.settle(&id);
    let second = cut_off(sessions[1])?;
    ensure!(second.id != first.id, "one question for two sessions");
    ensure_eq!(opened(&world), 3, "the agents opened");
    world.restarts_as_it_stood(&id)
}

fn a_place_that_reads_late(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let stored = store_id(&world, &id)?;
    ends_before_the_host(&world, &id, 2)?;
    let away = "its drive is not mounted yet";
    world.drives.host().unreadable_place(&stored, Some(away));
    computer_restarts(&world);
    // A look begins flume host's own watch, in place of the last run's.
    host_looks(&world)?;
    world.host.advance(600);
    world.drives.host().unreadable_place(&stored, None);
    waits_on(&world, &id, Waits::Lost, None, "lost")?;
    host_looks(&world)?;
    let by = Some(CutOff::ComputerStopped);
    waits_on(&world, &id, Waits::Lost, by, RESTARTED)?;
    ensure_eq!(reworded(&world), 1, "the changes of its words");
    ensure_eq!(opened(&world), 1, "the agents opened with no retry");
    Ok(())
}

/// What a command's run came to before flume host's next start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Run {
    /// Its launcher said that it matched, and it ran till the stop.
    Runs,
    /// Its launcher had said nothing yet.
    NotBegun,
    /// It told this exit 30 seconds before flume host ended.
    Told(i32),
    /// It ended then with no exit told.
    Killed,
    /// Its terminal refused it then.
    Refused,
    /// It began otherwise than recorded then.
    Otherwise,
    /// It told this exit, and flume host ended before it read it.
    Unread(i32),
}

fn a_command_cut_off(_: &()) -> Outcome {
    const RAN: &str = "command failed: The computer restarted while the command ran.";
    const NOT_BEGUN: &str = "command failed: The computer restarted before the command began.";
    const OUT: &str = "command failed: You signed out while the command ran.";
    let stopped = Some(CutOff::ComputerStopped);
    for (run, signs_out, by, words) in [
        (Run::Runs, false, stopped, RAN),
        (Run::Runs, true, Some(CutOff::UserSignedOut), OUT),
        (Run::NotBegun, false, stopped, NOT_BEGUN),
        (Run::Told(143), false, stopped, RAN),
        (Run::Told(2), false, None, "exited with 2"),
        (Run::Killed, false, stopped, RAN),
        (Run::Refused, false, stopped, NOT_BEGUN),
        (Run::Otherwise, false, None, "began otherwise"),
        (Run::Unread(143), false, stopped, RAN),
        (Run::Unread(2), false, None, "exited with 2"),
    ] {
        command_cut_off(run, signs_out, by, words).map_err(|why| format!("{run:?}: {why}"))?;
    }
    Ok(())
}

fn command_cut_off(run: Run, signs_out: bool, by: Option<CutOff>, words: &str) -> Outcome {
    let world = World::new();
    let moves = command_stage(
        CommandProgram::Repository(MOVE.into()),
        &["--level", "{{params}}"],
        None,
    );
    let kind = update_of(UPDATE_UNTAKEN, moves);
    world.kinds.set_kinds(REPOSITORY, vec![kind]);
    let id = World::id("update", "a");
    host_looks(&world)?;
    if run == Run::Refused {
        world.terminal.refuse_opens("the terminal ends");
    }
    world.engine.launch(&update_launch("a", Some(PARAMS)));
    if !matches!(run, Run::NotBegun | Run::Refused) {
        launcher_says(&world, "a", 1, 1, run != Run::Otherwise);
        world.settle(&id);
    }
    let ran = World::identity("update", "a", "main.move#1/1", 1);
    match run {
        Run::Told(code) => exits(&world, "a", 1, 1, code),
        Run::Killed => world.terminal.kill(&ran),
        _ => {}
    }
    if !matches!(run, Run::Runs | Run::NotBegun) {
        world.settle(&id);
    }
    if let Run::Unread(code) = run {
        exits(&world, "a", 1, 1, code);
    }
    world.host.advance(30);
    world.engine().end_own_watch();
    match signs_out {
        true => user_signs_out(&world),
        false => computer_restarts(&world),
    }
    let on = world.status(&id)?.waiting_on.ok_or("it waits on nobody")?;
    ensure_eq!(
        (on.act, on.stage.as_deref(), on.why, on.cut_off_by),
        (Act::Retry, Some("main.move#1/1"), Waits::Failed, by),
        "what status gives the place waiting on"
    );
    let asked = waits(&world, &id)?.pop().ok_or("the store asks nothing")?;
    let says = asked.words.clone().unwrap_or_default();
    ensure!(
        says == words || (by.is_none() && says.contains(words)),
        "the question's words: {says}"
    );
    world.restarts_as_it_stood(&id)?;
    // flume runs nothing by itself, and a retry of the question runs it once.
    let runs = || world.terminal.log.count("run");
    let before = runs();
    world.settle(&id);
    ensure_eq!(runs(), before, "the runs with no retry");
    world.terminal.allow_opens();
    let answer = retry_of(&world, &id, Retry::Current, &asked.key);
    ensure!(answer.refusal().is_none(), "the retry: {answer:?}");
    let again = retry_of(&world, &id, Retry::Current, &asked.key);
    ensure!(again.refusal().is_some(), "a second retry: {again:?}");
    ensure_eq!(runs(), before + 1, "the runs after the two retries");
    Ok(())
}

/// How a terminal that ends fails a start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fails {
    Refused,
    Unanswered,
    NotUp,
    NoPrompt,
    /// flume's own failure: a file of the start's was not written.
    NoFiles,
}

/// A place whose code never began, since its start failed as `fails` says,
/// `before` seconds before flume host ended.
fn failed_before_the_host(world: &World, fails: Fails, before: Seconds) -> Result<PlaceId, String> {
    host_looks(world)?;
    let id = World::id("fix", "one");
    match fails {
        Fails::Refused => world.terminal.refuse_opens("the terminal ends"),
        Fails::Unanswered => world.terminal.leave_next_unanswered("the terminal ends"),
        Fails::NotUp => world.terminal.opens_never_come_up("nothing"),
        Fails::NoPrompt => world.terminal.answer_sends(Some(Sent::Refused {
            reason: "the terminal ends".into(),
        })),
        Fails::NoFiles => {
            // Settings of its own are what give the start a file to write.
            one_own_key(world);
            world.agent.own_file_at("/elsewhere/own.json");
        }
    }
    let answer = world.engine.launch(&launch("fix", "one", Some("a brief")));
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::NeverBegun),
        format!("code whose start fails, {fails:?}: {answer:?}")
    );
    let on = world.status(&id)?.waiting_on.ok_or("it waits on nobody")?;
    ensure_eq!(
        (on.why, on.cut_off_by),
        (Waits::NeverBegun, None),
        format!("what the place waits on before the stop, {fails:?}")
    );
    let since = world
        .held(&id)
        .and_then(|held| held.stages[0].since)
        .ok_or("code has no since")?;
    let gone = world.host.now().saturating_sub(since);
    ensure!(gone <= before, "the settle took {gone} seconds");
    world.host.advance(before - gone);
    world.engine().end_own_watch();
    Ok(id)
}

fn a_start_that_the_terminal_failed(_: &()) -> Outcome {
    let says = "never begun: The computer restarted before the agent began.";
    for fails in [
        Fails::Refused,
        Fails::Unanswered,
        Fails::NotUp,
        Fails::NoPrompt,
    ] {
        let world = World::new();
        let id = failed_before_the_host(&world, fails, 60)?;
        let asked = waits(&world, &id)?.pop().ok_or("nothing is asked")?;
        world
            .terminal
            .left_nothing(&World::identity("fix", "one", "code", 1));
        let opens = opened(&world);
        computer_restarts(&world);
        let by = Some(CutOff::ComputerStopped);
        let now = waits_on(&world, &id, Waits::NeverBegun, by, says)
            .map_err(|why| format!("{fails:?}: {why}"))?;
        ensure_eq!(now.id, asked.id, format!("the question, {fails:?}"));
        ensure_eq!(opened(&world), opens, format!("the opens, {fails:?}"));
        world
            .restarts_as_it_stood(&id)
            .map_err(|why| format!("{fails:?}: {why}"))?;
    }
    for (fails, before) in [(Fails::NoFiles, 60), (Fails::Refused, 3600)] {
        let world = World::new();
        let id = failed_before_the_host(&world, fails, before)?;
        let words = world.status(&id)?.waiting_on.and_then(|on| on.words);
        computer_restarts(&world);
        let on = world.status(&id)?.waiting_on.ok_or("it waits on nobody")?;
        ensure_eq!(
            (on.why, on.cut_off_by, on.words),
            (Waits::NeverBegun, None, words),
            format!("what the place waits on after the stop, {fails:?}")
        );
        ensure_eq!(reworded(&world), 0, "the changes of a question's words");
    }
    Ok(())
}

fn a_stop_under_way(_: &()) -> Outcome {
    for signs_out in [false, true] {
        let world = World::new();
        let id = fix_begun(&world, "one")?;
        world
            .terminal
            .refuse_close(&World::identity("fix", "one", "code", 1));
        let stopped = world.engine().stop(&id, true);
        ensure!(
            stopped
                .refusal()
                .is_some_and(|why| why.contains("did not end")),
            "the stop: {stopped:?}"
        );
        match signs_out {
            true => user_signs_out(&world),
            false => computer_restarts(&world),
        }
        waits_on(&world, &id, Waits::Lost, None, "lost")?;
        ensure_eq!(opened(&world), 1, "the agents opened with no retry");
    }
    Ok(())
}

fn nothing_opens_at_the_end(_: &()) -> Outcome {
    // One agent at work, one stage that waits for its room.
    let world = World::new();
    world.host.set_bound(Some(1));
    let one = fix_begun(&world, "one")?;
    launched(&world.engine().launch(&launch("fix", "two", Some("y"))))?;
    let two = World::id("fix", "two");
    ensure_eq!(
        world.stage_state(&two, "code"),
        Some(StageState::WaitingForRoom),
        "the second fix's code"
    );
    host_looks(&world)?;
    // The computer stops: flume host is asked to end, and the agent ends
    // after it.
    world.engine().end_own_watch();
    world
        .terminal
        .kill(&World::identity("fix", "one", "code", 1));
    world.settle(&one);
    world.engine().settle(None);
    ensure_eq!(
        world.stage_state(&two, "code"),
        Some(StageState::WaitingForRoom),
        "the second fix's code once the room was free"
    );
    ensure_eq!(opened(&world), 1, "the opens asked while flume host ended");
    let asked = waits(&world, &one)?.pop().ok_or("nothing is asked")?;
    let answer = retry_of(&world, &one, Retry::Current, &asked.key);
    ensure!(
        answer
            .refusal()
            .is_some_and(|why| why.contains("asked to end")),
        "a retry while flume host ended: {answer:?}"
    );
    computer_restarts(&world);
    let by = Some(CutOff::ComputerStopped);
    let after = waits_on(&world, &one, Waits::Lost, by, RESTARTED)?;
    ensure_eq!(after.id, asked.id, "the first fix's question");
    ensure!(
        world
            .stage_state(&two, "code")
            .is_some_and(StageState::running),
        "the second fix's code did not start by itself: {:?}",
        world.stage_state(&two, "code")
    );

    // One whose agent delivered as flume host ended.
    let world = World::new();
    launched(&world.engine.launch(&launch("change", "plan", Some("x"))))?;
    let id = World::id("change", "plan");
    world.settle(&id);
    write_change(&world, "plan");
    host_looks(&world)?;
    world.engine().end_own_watch();
    world
        .terminal
        .kill(&World::identity("change", "plan", "construct", 1));
    world.settle(&id);
    ensure_eq!(
        (
            world.stage_state(&id, "construct"),
            world.stage_state(&id, "code")
        ),
        (Some(StageState::Delivered), Some(StageState::NotReached)),
        "the stages once flume host was asked to end"
    );
    ensure_eq!(opened(&world), 1, "the opens asked while flume host ended");
    computer_restarts(&world);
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

fn a_question_named_at_once(_: &()) -> Outcome {
    // The second asks while the terminal opens the first one's agent.
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    computer_restarts(&world);
    let asked = waits(&world, &id)?.pop().ok_or("nothing is asked")?;
    let second = std::sync::Arc::new(std::sync::Mutex::new(None));
    let (other, into) = (world.engine(), second.clone());
    let (place, named) = (id.clone(), asked.key.clone());
    world.terminal.before_next_open(move || {
        let answering = Answering {
            question: Some(named),
            ..Answering::default()
        };
        let answer = other.retry_answering(&place, Retry::Current, None, false, &answering);
        *into.lock().expect("the second answer") = Some(answer);
    });
    let first = retry_of(&world, &id, Retry::Current, &asked.key);
    ensure!(first.refusal().is_none(), "the first retry: {first:?}");
    let second = second.lock().expect("the second answer").take();
    let second = second.ok_or("the second retry was not asked")?;
    ensure!(
        second
            .refusal()
            .is_some_and(|why| why.contains("is being taken now") && why.contains(&asked.key)),
        "the second retry, asked while the first was taken: {second:?}"
    );
    ensure_eq!(opened(&world), 2, "the agents opened");

    // The two begin together, however their steps then fall.
    for round in 0..40 {
        let world = World::new();
        let id = fix_begun(&world, "one")?;
        computer_restarts(&world);
        let asked = waits(&world, &id)?.pop().ok_or("nothing is asked")?;
        world.terminal.log.clear();
        let both = std::sync::Barrier::new(2);
        let retries = |named: &str| {
            both.wait();
            retry_of(&world, &id, Retry::Current, named)
        };
        let answers = std::thread::scope(|scope| {
            let one = scope.spawn(|| retries(&asked.key));
            let two = scope.spawn(|| retries(&asked.id));
            [one.join(), two.join()]
        });
        let mut taken = 0;
        for answer in answers {
            let answer = answer.map_err(|_| "a retry panicked")?;
            taken += usize::from(answer.refusal().is_none());
        }
        ensure_eq!(taken, 1, format!("the retries taken, round {round}"));
        ensure_eq!(opened(&world), 1, format!("the opens, round {round}"));
        let fresh = World::identity("fix", "one", "code", 2);
        ensure!(
            !world
                .terminal
                .log
                .of("close")
                .contains(&format!("close {fresh}")),
            "the fresh agent was closed, round {round}"
        );
        let held = world.held(&id).ok_or("no held state")?;
        ensure!(
            held.stages[0]
                .start
                .as_ref()
                .is_some_and(|start| start.n == 2 && !start.exited()),
            "the one agent does not live, round {round}"
        );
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
