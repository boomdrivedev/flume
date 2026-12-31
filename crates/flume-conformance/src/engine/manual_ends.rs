//! A place whose kind lands and whose last stage is manual, in both kind
//! formats: its deliverable stands, and nothing is submitted until its
//! caller's finish, which submits the head that stands then
//! (a-stages-end-takes-the-policy-auto-or-manual).

use super::lands_nothing::{begun, delivers, kinds, waits};
use super::question_moves::question;
use super::statecharts::{landing, settles, to_passed};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Act, Answer, Retry, Waits};
use flume_fakes::Plan;
use flume_seams::*;

/// Every scenario of a manual last stage of a kind that lands.
pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "manual end: a place of either format whose kind lands and whose last stage is manual is submitted at no settle and by no retry of its submission once that stage delivered, also after flume starts again, and its caller's finish submits it once, at the head that stands then",
            cites: &["66", "130"],
            run: submitted_on_the_finish,
        },
        Scenario {
            name: "manual end: while such a place waits, its status, its line, its question and its stall say that it waits on its caller's finish of that stage, with the command that gives it, and none of them after the finish",
            cites: &["130", "43"],
            run: says_what_it_waits_for,
        },
        Scenario {
            name: "manual end: a simple kind's manual last stage that its failed submission sent back waits for a finish of its own once it delivers again",
            cites: &["66", "68", "130"],
            run: sent_back_and_finished_again,
        },
        Scenario {
            name: "manual end: a statechart's manual last stage that delivers again after its submission failed waits for a finish of its own, and the failure it was sent back for takes the run nowhere meanwhile",
            cites: &["66", "68", "176"],
            run: a_run_sent_back_and_finished_again,
        },
    ]
}

/// The two kinds of [`kinds`], landing, their one stage manual.
fn for_a_word() -> [(Kind, &'static str); 2] {
    kinds(true, true).map(|(mut kind, stage)| {
        for stage in &mut kind.stages {
            stage.policy = Policy::Manual;
        }
        for stage in kind
            .statechart
            .iter_mut()
            .flat_map(|chart| chart.stages.values_mut())
        {
            stage.policy = Policy::Manual;
        }
        (kind, stage)
    })
}

/// The commit that the newest entry of `branch` in the merge queue was
/// offered at.
fn submitted_at(world: &World, branch: &str) -> Option<Revision> {
    let read = world.queue.read_submission(REPOSITORY, branch);
    match read.read {
        SubmissionRead::Found { submission } => submission.head,
        _ => None,
    }
}

/// flume starts again over the place `id` of `kind`, whose events alone say
/// how it stood. Whether a statechart's run is over is read of its kind by the
/// engine, so the settles after this read such a place.
fn starts_again(world: &World, id: &PlaceId, kind: &Kind) -> Outcome {
    if kind.is_statechart() {
        world.restart();
        return Ok(());
    }
    world.restarts_as_it_stood(id)
}

/// The caller of `id` says that its manual stage is done.
fn finishes(world: &World, id: &PlaceId) -> Outcome {
    let answer = world.engine().finish(id, false);
    ensure!(
        matches!(
            answer,
            Answer::Acted {
                act: Act::Finish,
                ..
            }
        ),
        "the finish of {id} answered {answer:?}"
    );
    settles(world, id, 3);
    Ok(())
}

fn submitted_on_the_finish(_: &()) -> Outcome {
    for (kind, stage) in for_a_word() {
        let world = World::new();
        world.queue.plan_submits(vec![Plan::Hold]);
        let id = begun(&world, &kind)?;
        delivers(&world, &id, &kind);
        ensure_eq!(world.queue.log.count("submit"), 0, "submissions unasked");
        waits(&world, &id, Waits::Delivered)?;
        let retried = world.engine.retry(&id, Retry::Submission, None, false);
        let why = retried.refusal().ok_or("the submission was retried")?;
        ensure!(why.contains("flume finish"), "the retry's refusal: {why}");
        starts_again(&world, &id, &kind)?;
        settles(&world, &id, 2);
        ensure_eq!(world.queue.log.count("submit"), 0, "after a restart");
        waits(&world, &id, Waits::Delivered)?;

        let branch = format!("{}/a", kind.name);
        let head = world.commit(&branch, &["looked-at.md"]);
        settles(&world, &id, 2);
        ensure_eq!(world.queue.log.count("submit"), 0, "after a commit");
        finishes(&world, &id)?;
        ensure_eq!(world.queue.log.count("submit"), 1, "after the finish");
        ensure_eq!(submitted_at(&world, &branch), Some(head), "the head sent");
        ensure_eq!(
            world.stage_state(&id, stage),
            Some(StageState::Finished),
            "the stage"
        );
        starts_again(&world, &id, &kind)?;
        settles(&world, &id, 2);
        ensure_eq!(world.queue.log.count("submit"), 1, "submissions in all");
        let again = world.engine().finish(&id, false);
        ensure!(again.refusal().is_some(), "a second finish: {again:?}");
    }
    Ok(())
}

fn says_what_it_waits_for(_: &()) -> Outcome {
    for (kind, stage) in for_a_word() {
        let world = World::new();
        world.queue.plan_submits(vec![Plan::Hold]);
        let id = begun(&world, &kind)?;
        delivers(&world, &id, &kind);
        let on = world.status(&id)?.waiting_on.ok_or("it waits on nobody")?;
        ensure_eq!(
            (on.act, on.stage.as_deref(), on.why),
            (Act::Finish, Some(stage), Waits::Delivered),
            "the move"
        );
        let command = format!("flume finish {}--a", kind.name);
        ensure!(
            on.words.as_ref().is_some_and(|of| of.contains(&command)),
            "the words name no command: {:?}",
            on.words
        );
        let line = |world: &World| world.engine().line(&id, None).map(|line| line.state);
        ensure_eq!(
            line(&world),
            Some("waiting on finish".to_string()),
            "the line's state"
        );
        let asked = question(&world, &id, "wait/delivered/")?;
        ensure_eq!(asked.moves, vec!["drop".to_string()], "its moves");
        ensure!(
            asked.words.as_ref().is_some_and(|of| of.contains(&command)),
            "the question's words: {:?}",
            asked.words
        );
        world.host.advance(STALL_AFTER);
        world.settle(&id);
        ensure!(world.status(&id)?.stalled, "not stalled at five minutes");
        let stalls = world.held(&id).ok_or("no held state")?.ends;
        ensure!(
            stalls.iter().any(|end| matches!(&end.of,
                EndOf::Stall { waiting, .. } if *waiting == format!("a finish of {stage}"))),
            "no stall says what it waits for: {stalls:?}"
        );
        finishes(&world, &id)?;
        ensure_eq!(world.status(&id)?.waiting_on, None, "once finished");
        ensure!(
            line(&world).as_deref() != Some("waiting on finish"),
            "its line waits still"
        );
    }
    Ok(())
}

fn sent_back_and_finished_again(_: &()) -> Outcome {
    let (kind, stage) = for_a_word()[0].clone();
    let world = World::new();
    world
        .queue
        .plan_submits(vec![Plan::Fail("a test failed".into()), Plan::Hold]);
    let id = begun(&world, &kind)?;
    delivers(&world, &id, &kind);
    finishes(&world, &id)?;
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    ensure!(
        world
            .stage_state(&id, stage)
            .is_some_and(StageState::running),
        "the failure did not send the place back"
    );
    let head = world.commit("notes/a", &["mended.md"]);
    settles(&world, &id, 3);
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions unasked");
    waits(&world, &id, Waits::Delivered)?;
    finishes(&world, &id)?;
    ensure_eq!(world.queue.log.count("submit"), 2, "after the finish");
    ensure_eq!(submitted_at(&world, "notes/a"), Some(head), "the head sent");
    Ok(())
}

/// `bt`, landing and taken back to `build` by a failure, its last stage
/// `test` manual and `build` before it auto.
fn build_test_for_a_word() -> Kind {
    let mut kind = landing(true);
    for (path, stage) in kind
        .statechart
        .iter_mut()
        .flat_map(|chart| &mut chart.stages)
    {
        if path == "main.test" {
            stage.policy = Policy::Manual;
        }
    }
    kind
}

fn a_run_sent_back_and_finished_again(_: &()) -> Outcome {
    let world = World::new();
    world
        .queue
        .plan_submits(vec![Plan::Fail("a test failed".into()), Plan::Hold]);
    world
        .kinds
        .set_kinds(REPOSITORY, vec![build_test_for_a_word()]);
    let id = to_passed(&world)?;
    settles(&world, &id, 2);
    ensure_eq!(world.queue.log.count("submit"), 0, "submissions unasked");
    waits(&world, &id, Waits::Delivered)?;
    finishes(&world, &id)?;
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    let state = |world: &World| {
        let chart = world.held(&id)?.chart?;
        chart.state.regions.get("main").cloned()
    };
    ensure_eq!(state(&world), Some("build".to_string()), "sent back");
    world.commit("bt/a", &["src/mended.rs"]);
    settles(&world, &id, 3);
    ensure_eq!(state(&world), Some("test".to_string()), "build delivered");
    world.commit("bt/a", &["report.md"]);
    settles(&world, &id, 4);
    ensure_eq!(state(&world), Some("passed".to_string()), "test delivered");
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions unasked");
    waits(&world, &id, Waits::Delivered)?;
    finishes(&world, &id)?;
    ensure_eq!(world.queue.log.count("submit"), 2, "after the finish");
    Ok(())
}
