//! A place whose kind lands and whose last stage is manual, in both kind
//! formats: its deliverable stands, and nothing is submitted until its
//! caller's finish, which submits the head that stands then
//! (a-stages-end-takes-the-policy-auto-or-manual).

use super::command_stages::{command_stage, MOVE};
use super::lands_nothing::{begun, delivers, kinds, waits};
use super::question_moves::question;
use super::statecharts::{at, build_test, landing, settles, stops_short, to_passed, BUILD_TEST};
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
        Scenario {
            name: "manual stage: a statechart's manual stage with a deliverable and another stage after it, in a kind that lands and in one that does not, starts nothing more once it delivered, also after flume starts again, its status saying that it waits on its caller's finish with the command, and the finish starts the next stage",
            cites: &["66", "130", "176"],
            run: a_state_before_another_waits,
        },
        Scenario {
            name: "manual stage: a statechart's manual command stage with another stage after it waits for its caller's finish once its run delivered",
            cites: &["130", "223"],
            run: a_command_before_another_waits,
        },
        Scenario {
            name: "manual stage: a simple kind's manual stage with a deliverable and another stage after it, in a kind that lands and in one that does not, starts nothing more once it delivered, also after flume starts again, its status naming the retry of the next stage, which starts it",
            cites: &["66", "130"],
            run: a_simple_stage_before_another_waits,
        },
        Scenario {
            name: "manual stage: a statechart's manual stage that waits for its caller's finish, another stage after it, runs again on its caller's retry with words and then waits for a finish again",
            cites: &["49", "130", "176"],
            run: a_state_before_another_run_again,
        },
        Scenario {
            name: "manual end: a place of either format that waits for the finish of its manual last stage runs that stage again on its caller's retry with words, submits nothing meanwhile, waits for a finish again, and is submitted on it",
            cites: &["49", "66", "130"],
            run: run_again_at_the_end,
        },
        Scenario {
            name: "manual end: a place of either format whose manual last stage, run again at its end, asks a question is submitted once its caller finishes it on that question",
            cites: &["49", "66", "130"],
            run: finished_on_a_question_at_the_end,
        },
        Scenario {
            name: "manual end: a landing of an earlier commit of its branch, by a hand or of the submission before its manual last stage ran again, has no place submitted that waits for the finish of that stage, and the finish submits the newer head",
            cites: &["63", "66", "111"],
            run: a_landing_behind_a_wait,
        },
        Scenario {
            name: "manual end: a statechart that lands nothing and waits for its caller's done runs its manual last stage again on a retry with words, waits on nobody meanwhile, and waits for the done again",
            cites: &["49", "114", "130"],
            run: run_again_where_nothing_lands,
        },
        Scenario {
            name: "manual end: a commit that comes after the finish of a manual last stage is submitted by no settle and no retry until its caller finishes the place again, whether it comes while the merge queue gives no answer, after it refused the submission, or once the submission of the finished commit stands there and lands, also after flume starts again, and the wait names both commits and the command",
            cites: &["66", "111", "130"],
            run: a_commit_after_the_finish_waits_for_another,
        },
        Scenario {
            name: "manual end: a submit of the finished commit that flume's end cut off goes on as that commit's where the merge queue has its entry, and a commit made since is submitted only on another finish, also where the merge queue has none",
            cites: &["66", "130"],
            run: a_commit_after_a_finish_cut_off,
        },
        Scenario {
            name: "manual end: a commit that comes while the merge queue takes the finished one, so that the queue makes its entry of that commit, is withdrawn there and waits for another finish, whether the answer comes, is lost, or flume ends before it, or the entry is made only later, also after flume starts again",
            cites: &["66", "130"],
            run: a_commit_while_the_merge_queue_takes_the_finished_one,
        },
        Scenario {
            name: "manual end: where the entry of such a commit lands before it is withdrawn, the place says so with both commits, stays live and waits for another finish, which ends it as landed",
            cites: &["66", "130"],
            run: a_commit_that_lands_before_it_is_withdrawn,
        },
        Scenario {
            name: "manual end: one finish submits the commit that it was given at where the merge queue still has an entry of a commit which that one does not hold, held or waiting before an amendment, or of a commit that was undone, also where a submit got no answer first",
            cites: &["66", "112", "130"],
            run: an_amended_commit_finished_over_a_held_landing_goes_on_one_finish,
        },
        Scenario {
            name: "manual end: an entry that a hand made of a commit after the finished one is withdrawn also where the branch stands at the finished commit again and that one waits for its caller's retry",
            cites: &["66", "130"],
            run: a_later_entry_goes_while_the_finished_commit_cannot_be_sent,
        },
        Scenario {
            name: "manual end: an entry of a commit before the finished one stays in the merge queue, its landing ends nothing, and the finished commit is submitted with no other finish",
            cites: &["63", "66", "130"],
            run: an_entry_before_the_finished_commit_lands_and_the_finished_one_is_sent,
        },
        Scenario {
            name: "manual end: the notice of an entry that flume withdrew for a commit after the finish says, in this order, that flume took it out of the merge queue, its commit and the finished one, why, and the one command that submits it",
            cites: &["117", "130"],
            run: the_notice_says_that_flume_took_it_out,
        },
        Scenario {
            name: "manual stage: a commit that comes after the finish of a statechart's manual stage and before the next stage starts has the place wait for a finish again, and what the next stage commits asks for none",
            cites: &["66", "130", "176"],
            run: a_commit_between_two_stages,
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

/// `bt`, landing where `lands`, each of its stages of `manual` manual and the
/// others auto.
fn build_test_manual(lands: bool, manual: &[&str]) -> Kind {
    let mut kind = match lands {
        true => landing(false),
        false => build_test(BUILD_TEST, 2, false),
    };
    let stages = kind.statechart.iter_mut().flat_map(|of| &mut of.stages);
    for (path, stage) in stages {
        stage.policy = match manual.contains(&path.as_str()) {
            true => Policy::Manual,
            false => Policy::Auto,
        };
    }
    kind
}

/// The move that the place `id` waits on its caller for: its act, its stage,
/// why, and its words.
fn moves(world: &World, id: &PlaceId) -> Result<(Act, Option<String>, Waits, String), String> {
    let on = world.status(id)?.waiting_on.ok_or("it waits on nobody")?;
    Ok((on.act, on.stage, on.why, on.words.unwrap_or_default()))
}

/// The place `id` waits on its caller's finish of `stage`, whose words name
/// the command.
fn waits_on_finish(world: &World, id: &PlaceId, stage: &str) -> Outcome {
    let (act, of, why, words) = moves(world, id)?;
    ensure_eq!(
        (act, of.as_deref(), why),
        (Act::Finish, Some(stage), Waits::Delivered),
        "the move"
    );
    let command = format!("flume finish {}", id.0.rsplit('/').next().unwrap_or(&id.0));
    ensure!(words.contains(&command), "no command in: {words}");
    Ok(())
}

/// The caller of `id` has `stage` run again with `words`, which its fresh
/// agent is given.
fn runs_again(world: &World, id: &PlaceId, (kind, stage): (&str, &str), words: &str) -> Outcome {
    let retried = world
        .engine()
        .retry(id, Retry::Stage(stage.into()), Some(words.into()), false);
    ensure!(retried.refusal().is_none(), "the retry: {retried:?}");
    settles(world, id, 3);
    ensure!(
        world
            .stage_state(id, stage)
            .is_some_and(StageState::running),
        "{stage} does not run again: {:?}",
        world.stage_state(id, stage)
    );
    let prompt = world
        .prompt(id, &World::identity(kind, "a", stage, 2))
        .ok_or("no second start")?;
    ensure!(
        prompt.contains(words),
        "the prompt lacks the words: {prompt}"
    );
    ensure_eq!(world.status(id)?.waiting_on, None, "while it runs again");
    Ok(())
}

fn a_state_before_another_waits(_: &()) -> Outcome {
    for lands in [true, false] {
        let world = World::new();
        world.queue.plan_submits(vec![Plan::Hold]);
        let kind = build_test_manual(lands, &["main.build", "main.test"]);
        let id = begun(&world, &kind)?;
        world.commit("bt/a", &["build.rs"]);
        settles(&world, &id, 4);
        let opened = |world: &World| world.terminal.log.count("open");
        ensure_eq!(opened(&world), 1, "agents opened unasked");
        waits_on_finish(&world, &id, "main.build#1/1")?;
        ensure_eq!(
            world.engine().line(&id, None).map(|line| line.state),
            Some("waiting on finish".to_string()),
            "the line's state"
        );
        let asked = question(&world, &id, "wait/delivered/")?;
        ensure_eq!(asked.moves, vec!["drop".to_string()], "its moves");
        world.restart();
        world.commit("bt/a", &["more.rs"]);
        settles(&world, &id, 3);
        ensure_eq!(opened(&world), 1, "agents opened after a restart");
        waits_on_finish(&world, &id, "main.build#1/1")?;
        ensure_eq!(at(&world, &id, "main"), Some("build".into()), "its state");

        finishes(&world, &id)?;
        ensure_eq!(at(&world, &id, "main"), Some("test".into()), "its state");
        ensure_eq!(opened(&world), 2, "agents opened after the finish");
        ensure_eq!(world.status(&id)?.waiting_on, None, "once finished");
        let again = world.engine().finish(&id, false);
        ensure!(again.refusal().is_some(), "a second finish: {again:?}");
        ensure_eq!(world.queue.log.count("submit"), 0, "submissions");
        world.restart();
        settles(&world, &id, 2);
        ensure_eq!(opened(&world), 2, "agents opened in all");

        // Its last stage waits as it did: on the finish that submits it, or on
        // the done of a kind that lands nothing.
        world.commit("bt/a", &["report.md"]);
        settles(&world, &id, 4);
        ensure_eq!(at(&world, &id, "main"), Some("passed".into()), "its end");
        if lands {
            waits_on_finish(&world, &id, "main.test#1/1")?;
            finishes(&world, &id)?;
        } else {
            ensure_eq!(moves(&world, &id)?.0, Act::Done, "the move at its end");
        }
        let submits = usize::from(lands);
        ensure_eq!(world.queue.log.count("submit"), submits, "submissions");
    }
    Ok(())
}

/// `bt` landing, its `main.build` a manual command stage.
fn command_then_test() -> Kind {
    let mut kind = build_test_manual(true, &["main.build"]);
    if let Some(chart) = &mut kind.statechart {
        chart.text = chart
            .text
            .replacen("machine = \"stage\"", "machine = \"command\"", 1);
        let runs = command_stage(CommandProgram::Repository(MOVE.into()), &[], None);
        let runs = ChartStage {
            policy: Policy::Manual,
            ..runs
        };
        chart.stages.insert("main.build".into(), runs);
    }
    kind
}

fn a_command_before_another_waits(_: &()) -> Outcome {
    let world = World::new();
    let id = begun(&world, &command_then_test())?;
    let stage = "main.build#1/1";
    let run = World::identity("bt", "a", stage, 1);
    let folder = flume_core::command::run_folder(&world.store.folder(&id), &run);
    let put = |file: &str, text: &str| world.store.put_file(&id, &format!("{folder}/{file}"), text);
    put(
        flume_core::command::LAUNCHED,
        "{\"at\":1,\"matched\":true}\n",
    );
    world.commit("bt/a", &["build.rs"]);
    put(flume_core::command::EXIT, "{\"exit\":0}\n");
    world.terminal.kill(&run);
    settles(&world, &id, 4);
    ensure_eq!(
        world.stage_state(&id, stage),
        Some(StageState::Delivered),
        "the run"
    );
    ensure_eq!(at(&world, &id, "main"), Some("build".into()), "its state");
    waits_on_finish(&world, &id, stage)?;
    finishes(&world, &id)?;
    ensure_eq!(at(&world, &id, "main"), Some("test".into()), "its state");
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    Ok(())
}

fn a_simple_stage_before_another_waits(_: &()) -> Outcome {
    for lands in [true, false] {
        let world = World::new();
        world.queue.plan_submits(vec![Plan::Hold]);
        let build = Stage {
            policy: Policy::Manual,
            ..stage("build", Some(Deliverable::Commits), "{{brief}}")
        };
        let test = stage("test", Some(Deliverable::Commits), "{{brief}}");
        let id = begun(&world, &kind("round", lands, vec![build, test]))?;
        world.commit("round/a", &["build.rs"]);
        settles(&world, &id, 3);
        for part in ["once it delivered", "after a restart"] {
            let (act, stage, why, words) = moves(&world, &id)?;
            ensure_eq!(
                (act, stage.as_deref(), why),
                (Act::Retry, Some("test"), Waits::KindWaits),
                format!("the move {part}")
            );
            ensure!(!words.is_empty(), "no words {part}");
            ensure_eq!(world.terminal.log.count("open"), 1, "agents opened {part}");
            world.restart();
            settles(&world, &id, 2);
        }
        let retried = world
            .engine()
            .retry(&id, Retry::Stage("test".into()), None, false);
        ensure!(retried.refusal().is_none(), "the retry: {retried:?}");
        settles(&world, &id, 2);
        ensure_eq!(
            world.stage_state(&id, "test"),
            Some(StageState::Begun),
            "the next stage"
        );
        ensure_eq!(world.queue.log.count("submit"), 0, "submissions");
    }
    Ok(())
}

fn a_state_before_another_run_again(_: &()) -> Outcome {
    let world = World::new();
    let id = begun(&world, &build_test_manual(true, &["main.build"]))?;
    let stage = "main.build#1/1";
    world.commit("bt/a", &["build.rs"]);
    settles(&world, &id, 4);
    waits_on_finish(&world, &id, stage)?;
    runs_again(&world, &id, ("bt", stage), "keep the old flag")?;
    world.commit("bt/a", &["flag.rs"]);
    settles(&world, &id, 4);
    waits_on_finish(&world, &id, stage)?;
    ensure_eq!(at(&world, &id, "main"), Some("build".into()), "its state");
    finishes(&world, &id)?;
    ensure_eq!(at(&world, &id, "main"), Some("test".into()), "its state");
    Ok(())
}

/// `kind`'s place `a`, its last stage delivered and run again with words.
fn at_its_end_again(world: &World, kind: &Kind, stage: &str) -> Result<PlaceId, String> {
    let id = begun(world, kind)?;
    delivers(world, &id, kind);
    waits(world, &id, Waits::Delivered)?;
    runs_again(world, &id, (&kind.name, stage), "do it like this")?;
    ensure_eq!(world.queue.log.count("submit"), 0, "submissions unasked");
    Ok(id)
}

fn run_again_at_the_end(_: &()) -> Outcome {
    for (kind, stage) in for_a_word() {
        let world = World::new();
        world.queue.plan_submits(vec![Plan::Hold]);
        let id = at_its_end_again(&world, &kind, stage)?;
        starts_again(&world, &id, &kind)?;
        let branch = format!("{}/a", kind.name);
        let head = world.commit(&branch, &["like-this.md"]);
        settles(&world, &id, 4);
        ensure_eq!(world.queue.log.count("submit"), 0, "after it delivered");
        waits_on_finish(&world, &id, stage)?;
        finishes(&world, &id)?;
        ensure_eq!(world.queue.log.count("submit"), 1, "after the finish");
        ensure_eq!(submitted_at(&world, &branch), Some(head), "the head sent");
    }
    Ok(())
}

fn finished_on_a_question_at_the_end(_: &()) -> Outcome {
    for (kind, stage) in for_a_word() {
        let world = World::new();
        world.queue.plan_submits(vec![Plan::Hold]);
        let id = at_its_end_again(&world, &kind, stage)?;
        let who = World::identity(&kind.name, "a", stage, 2);
        world.terminal.set_state(&who, AgentState::Working);
        world.commit(&format!("{}/a", kind.name), &["like-this.md"]);
        let of = (kind.name.as_str(), "a");
        stops_short(&world, of, stage, "Like this?", StopKind::NeedsAnswer)?;
        world.terminal.set_state(&who, AgentState::Waiting);
        settles(&world, &id, 3);
        waits(&world, &id, Waits::Answer)?;
        ensure_eq!(world.queue.log.count("submit"), 0, "while it asks");
        finishes(&world, &id)?;
        ensure_eq!(world.queue.log.count("submit"), 1, "after the finish");
    }
    Ok(())
}

fn run_again_where_nothing_lands(_: &()) -> Outcome {
    let (kind, stage) = kinds(false, true)[1].clone();
    let world = World::new();
    let id = at_its_end_again(&world, &kind, stage)?;
    delivers(&world, &id, &kind);
    waits(&world, &id, Waits::Delivered)?;
    ensure_eq!(moves(&world, &id)?.0, Act::Done, "the move at its end");
    Ok(())
}

fn a_landing_behind_a_wait(_: &()) -> Outcome {
    // By a hand, before anything was submitted.
    for (kind, stage) in for_a_word() {
        let world = World::new();
        world.queue.plan_submits(vec![Plan::Hold]);
        let id = begun(&world, &kind)?;
        let branch = format!("{}/a", kind.name);
        world.git.commit(REPOSITORY, &branch, &["early.md"]);
        world.queue.hand_landing(REPOSITORY, &branch, "main");
        delivers(&world, &id, &kind);
        settles(&world, &id, 2);
        ensure_eq!(world.queue.log.count("submit"), 0, "submissions unasked");
        waits_on_finish(&world, &id, stage)?;
        finishes(&world, &id)?;
        ensure_eq!(world.queue.log.count("submit"), 1, "after the finish");
    }
    // Of the submission that stood when the stage ran again.
    let (kind, stage) = for_a_word()[0].clone();
    let world = World::new();
    world.queue.plan_submits(vec![Plan::Hold, Plan::Hold]);
    let id = begun(&world, &kind)?;
    delivers(&world, &id, &kind);
    finishes(&world, &id)?;
    let again = world
        .engine()
        .retry(&id, Retry::Stage(stage.into()), None, false);
    ensure!(again.refusal().is_none(), "the retry: {again:?}");
    settles(&world, &id, 2);
    let head = world.commit("notes/a", &["later.md"]);
    settles(&world, &id, 3);
    world.queue.decide(REPOSITORY, "notes/a", Plan::Land);
    settles(&world, &id, 3);
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions unasked");
    waits_on_finish(&world, &id, stage)?;
    finishes(&world, &id)?;
    ensure_eq!(world.queue.log.count("submit"), 2, "after the finish");
    ensure_eq!(submitted_at(&world, "notes/a"), Some(head), "the head sent");
    Ok(())
}

/// The place `id` waits on another finish of `stage`, given at `given`, since
/// its branch came to `head`: the wait and the refused retry of its submission
/// name both commits and the command.
fn waits_on_another(
    world: &World,
    id: &PlaceId,
    stage: &str,
    (given, head): (&Revision, &Revision),
) -> Outcome {
    let names_both = |words: &str| {
        words.contains("a commit came after your word")
            && words.contains(&given.0)
            && words.contains(&head.0)
            && words.contains("flume finish")
    };
    waits_on_finish(world, id, stage)?;
    let words = moves(world, id)?.3;
    ensure!(names_both(&words), "the words of the wait: {words}");
    let retried = world.engine().retry(id, Retry::Submission, None, false);
    let why = retried.refusal().ok_or("the submission was retried")?;
    ensure!(names_both(why), "the retry's refusal: {why}");
    Ok(())
}

/// `kind`'s place `a`, its manual stage delivered, and the commit it stands at.
fn delivered(world: &World, kind: &Kind) -> Result<(PlaceId, Revision), String> {
    let id = begun(world, kind)?;
    delivers(world, &id, kind);
    let head = world
        .git
        .branch_head(REPOSITORY, &format!("{}/a", kind.name));
    Ok((id, head.ok_or("the branch has no head")?))
}

fn a_commit_after_the_finish_waits_for_another(_: &()) -> Outcome {
    let no_answer = || Plan::NoAnswer("no answer came".into());
    let refused = || Plan::Refuse("the queue is closed".into());
    for (kind, stage) in for_a_word() {
        let branch = format!("{}/a", kind.name);
        for first in [no_answer(), refused(), Plan::Hold] {
            let world = World::new();
            let lands = matches!(first, Plan::Hold);
            let asks = matches!(first, Plan::Refuse(_));
            world.queue.plan_submits(vec![first, Plan::Hold]);
            let (id, given) = delivered(&world, &kind)?;
            finishes(&world, &id)?;
            ensure_eq!(world.queue.log.count("submit"), 1, "after the finish");
            let head = world.commit(&branch, &["later.md"]);
            if lands {
                ensure_eq!(submitted_at(&world, &branch), Some(given.clone()), "sent");
                world.queue.decide(REPOSITORY, &branch, Plan::Land);
            }
            world.host.advance(24 * 60 * 60);
            settles(&world, &id, 3);
            if asks {
                let retried = world.engine().retry(&id, Retry::Submission, None, false);
                ensure!(retried.refusal().is_some(), "the retry: {retried:?}");
            }
            ensure_eq!(world.queue.log.count("submit"), 1, "submissions unasked");
            waits_on_another(&world, &id, stage, (&given, &head))?;
            starts_again(&world, &id, &kind)?;
            settles(&world, &id, 2);
            waits_on_another(&world, &id, stage, (&given, &head))?;
            ensure_eq!(world.queue.log.count("submit"), 1, "after a restart");
            finishes(&world, &id)?;
            ensure_eq!(world.queue.log.count("submit"), 2, "after another finish");
            ensure_eq!(submitted_at(&world, &branch), Some(head), "the head sent");
            ensure_eq!(world.status(&id)?.waiting_on, None, "once finished");
        }
    }
    Ok(())
}

fn a_commit_after_a_finish_cut_off(_: &()) -> Outcome {
    const STOPPED: &str = "submit: flume host stops";
    for (kind, stage) in for_a_word() {
        let branch = format!("{}/a", kind.name);
        for makes in [true, false] {
            let world = World::new();
            world.queue.plan_submits(vec![Plan::Hold, Plan::Hold]);
            let (id, given) = delivered(&world, &kind)?;
            world.queue.halted_makes_its_entry(makes);
            world.queue.hold_submits().halt(STOPPED);
            halted(|| {
                world.engine().finish(&id, false);
            })?;
            world.restart_after_a_halt();
            let head = world.commit(&branch, &["later.md"]);
            settles(&world, &id, 3);
            let sent = world.queue.submissions(REPOSITORY, &branch);
            ensure_eq!(sent.len(), usize::from(makes), "the entries");
            if makes {
                ensure_eq!(submitted_at(&world, &branch), Some(given.clone()), "sent");
                world.queue.decide(REPOSITORY, &branch, Plan::Land);
                settles(&world, &id, 3);
            }
            waits_on_another(&world, &id, stage, (&given, &head))?;
            finishes(&world, &id)?;
            ensure_eq!(submitted_at(&world, &branch), Some(head), "the head sent");
        }
    }
    Ok(())
}

/// How a submit ends whose entry is of a commit that came after the finish.
#[derive(Clone, Copy, Debug)]
enum Taken {
    Answered,
    Refused,
    Unanswered,
    /// flume ended before the answer.
    Stopped,
    /// The merge queue came to the ask once flume had gone on.
    Late,
}

/// `kind`'s place `a`, finished at the first commit, and the second, which
/// came before the merge queue took the submission and is in its entry.
fn taken_at_another(
    world: &World,
    kind: &Kind,
    taken: Taken,
) -> Result<(PlaceId, Revision, Revision), String> {
    let branch = format!("{}/a", kind.name);
    let hold = || Box::new(Plan::Hold);
    let no_answer = || "no answer came".to_string();
    let first = match taken {
        Taken::Answered | Taken::Stopped => Plan::Hold,
        Taken::Refused => Plan::AnswerLost(hold()),
        Taken::Unanswered => Plan::MadeWithNoAnswer(hold(), no_answer()),
        Taken::Late => Plan::NoAnswer(no_answer()),
    };
    world.queue.plan_submits(vec![first, Plan::Hold]);
    let (id, given) = delivered(world, kind)?;
    let (git, of) = (world.git.clone(), branch.clone());
    world.queue.before_next_taking(move || {
        git.commit(REPOSITORY, &of, &["later.md"]);
    });
    if let Taken::Stopped = taken {
        world.queue.halted_makes_its_entry(true);
        world.queue.hold_submits().halt("submit: flume host stops");
        halted(|| {
            world.engine().finish(&id, false);
        })?;
        world.restart_after_a_halt();
    } else {
        finishes(world, &id)?;
    }
    if let Taken::Late = taken {
        world.host.advance(24 * 60 * 60);
        settles(world, &id, 3);
        let waiting = SubmissionState::Waiting;
        world
            .queue
            .hand_submission(REPOSITORY, &branch, "main", waiting);
    }
    settles(world, &id, 3);
    let head = world.git.branch_head(REPOSITORY, &branch);
    let head = head.ok_or("the branch has no head")?;
    ensure!(head != given, "no commit came meanwhile");
    Ok((id, given, head))
}

fn a_commit_while_the_merge_queue_takes_the_finished_one(_: &()) -> Outcome {
    use Taken::{Answered, Late, Refused, Stopped, Unanswered};
    for (kind, stage) in for_a_word() {
        for taken in [Answered, Refused, Unanswered, Stopped, Late] {
            let world = World::new();
            let branch = format!("{}/a", kind.name);
            let (id, given, head) = taken_at_another(&world, &kind, taken)?;
            let withdrawn = vec![(Some(head.clone()), SubmissionState::Withdrawn)];
            for part in ["at once", "after a restart"] {
                let entries = world.queue.submissions(REPOSITORY, &branch);
                let entries: Vec<_> = entries.into_iter().map(|of| (of.head, of.state)).collect();
                ensure_eq!(entries, withdrawn, format!("the entries, {taken:?} {part}"));
                waits_on_another(&world, &id, stage, (&given, &head))?;
                starts_again(&world, &id, &kind)?;
                settles(&world, &id, 2);
            }
            finishes(&world, &id)?;
            settles(&world, &id, 2);
            let entries = world.queue.submissions(REPOSITORY, &branch);
            ensure_eq!(entries.len(), 2, format!("after another finish, {taken:?}"));
            ensure_eq!(submitted_at(&world, &branch), Some(head), "the head sent");
            ensure_eq!(world.status(&id)?.waiting_on, None, "once finished");
            world.queue.decide(REPOSITORY, &branch, Plan::Land);
            settles(&world, &id, 3);
            ensure!(world.held(&id).is_none(), "the landed place is kept");
        }
    }
    Ok(())
}

fn a_commit_that_lands_before_it_is_withdrawn(_: &()) -> Outcome {
    use Taken::{Answered, Late, Refused, Stopped, Unanswered};
    for (kind, stage) in for_a_word() {
        for taken in [Answered, Refused, Unanswered, Stopped, Late] {
            let world = World::new();
            let branch = format!("{}/a", kind.name);
            world.queue.withdraw_later(true);
            let (id, given, head) = taken_at_another(&world, &kind, taken)?;
            waits_on_another(&world, &id, stage, (&given, &head))?;
            world.queue.decide(REPOSITORY, &branch, Plan::Land);
            for part in ["at once", "after a restart"] {
                settles(&world, &id, 3);
                let phase = world.held(&id).map(|held| held.phase);
                ensure_eq!(phase, Some(Phase::Live), format!("{taken:?} {part}"));
                waits_on_another(&world, &id, stage, (&given, &head))?;
                let words = moves(&world, &id)?.3;
                ensure!(words.contains("landed as"), "the words {part}: {words}");
                starts_again(&world, &id, &kind)?;
            }
            finishes(&world, &id)?;
            settles(&world, &id, 3);
            let entries = world.queue.submissions(REPOSITORY, &branch);
            ensure_eq!(entries.len(), 1, format!("the entries, {taken:?}"));
            ensure!(world.held(&id).is_none(), "the landed place is kept");
        }
    }
    Ok(())
}

/// What the merge queue has of the place as its caller finishes a commit that
/// does not hold that entry's.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Over {
    /// A landing that the forge refused, its commit amended since.
    Held,
    /// An entry that waits, its commit amended since.
    Waiting,
    /// As `Waiting`, and the submit after the finish gets no answer.
    Unanswered,
    /// An entry of a commit that came after the first finish and was undone.
    Undone,
}

/// `kind`'s place `a` as `over` says, which waits for its caller's finish at
/// the commit that is answered.
fn finished_over(
    world: &World,
    (kind, stage): (&Kind, &str),
    over: Over,
) -> Result<(PlaceId, Revision), String> {
    let branch = format!("{}/a", kind.name);
    if let Over::Undone = over {
        world.queue.withdraw_later(true);
        let (id, given, _) = taken_at_another(world, kind, Taken::Answered)?;
        world.git.set_branch(REPOSITORY, &branch, &given);
        return Ok((id, given));
    }
    let held = Plan::Held {
        words: "a secret is in the commit".into(),
        recorded: true,
    };
    let first = match over {
        Over::Held => held,
        _ => Plan::Hold,
    };
    let second = match over {
        Over::Unanswered => Plan::NoAnswer("no answer came".into()),
        _ => Plan::Hold,
    };
    world.queue.plan_submits(vec![first, second, Plan::Hold]);
    let base = world.git.branch_head(REPOSITORY, "main");
    let (id, _) = delivered(world, kind)?;
    finishes(world, &id)?;
    runs_again(world, &id, (&kind.name, stage), "take the secret out")?;
    let base = base.ok_or("the base has no head")?;
    world.git.set_branch(REPOSITORY, &branch, &base);
    let amended = world.commit(&branch, &["work.md"]);
    settles(world, &id, 4);
    ensure_eq!(
        world.stage_state(&id, stage),
        Some(StageState::Delivered),
        "the stage that ran again"
    );
    Ok((id, amended))
}

fn an_amended_commit_finished_over_a_held_landing_goes_on_one_finish(_: &()) -> Outcome {
    for (kind, stage) in for_a_word() {
        for over in [Over::Held, Over::Waiting, Over::Unanswered, Over::Undone] {
            // A statechart whose run is over runs no stage again while the
            // merge queue has its submission.
            if kind.is_statechart() && over != Over::Undone {
                continue;
            }
            let world = World::new();
            let branch = format!("{}/a", kind.name);
            let (id, head) = finished_over(&world, (&kind, stage), over)?;
            finishes(&world, &id)?;
            ensure_eq!(
                world.status(&id)?.waiting_on,
                None,
                format!("once finished, {over:?}")
            );
            if let Over::Unanswered = over {
                world.host.advance(24 * 60 * 60);
                settles(&world, &id, 3);
            }
            let entries = world.queue.submissions(REPOSITORY, &branch);
            ensure_eq!(entries.len(), 2, format!("the entries, {over:?}"));
            ensure_eq!(
                entries[0].state,
                SubmissionState::Withdrawn,
                format!("the entry before, {over:?}")
            );
            ensure_eq!(
                (&entries[1].head, entries[1].state.open()),
                (&Some(head), true),
                format!("the finished commit's, {over:?}")
            );
            starts_again(&world, &id, &kind)?;
            settles(&world, &id, 2);
            ensure_eq!(world.status(&id)?.waiting_on, None, "after a restart");
            world.queue.decide(REPOSITORY, &branch, Plan::Land);
            settles(&world, &id, 3);
            ensure!(world.held(&id).is_none(), "the landed place is kept");
        }
    }
    Ok(())
}

fn a_later_entry_goes_while_the_finished_commit_cannot_be_sent(_: &()) -> Outcome {
    for (kind, _) in for_a_word() {
        let world = World::new();
        let branch = format!("{}/a", kind.name);
        world.queue.plan_submits(vec![Plan::Hold]);
        let (id, given) = delivered(&world, &kind)?;
        finishes(&world, &id)?;
        // Withdrawn by a hand, so that the place waits for its caller's retry.
        world.queue.decide(REPOSITORY, &branch, Plan::Withdraw);
        settles(&world, &id, 2);
        world.commit(&branch, &["later.md"]);
        let waiting = SubmissionState::Waiting;
        let later = world
            .queue
            .hand_submission(REPOSITORY, &branch, "main", waiting);
        world.queue.plan_entry(&later.id, Plan::Hold);
        world.git.set_branch(REPOSITORY, &branch, &given);
        settles(&world, &id, 3);
        let entries = world.queue.submissions(REPOSITORY, &branch);
        let last = entries.last().map(|last| (&last.id, &last.state));
        ensure_eq!(
            last,
            Some((&later.id, &SubmissionState::Withdrawn)),
            "the later commit's entry"
        );
        ensure_eq!(world.queue.log.count("submit"), 1, "submissions unasked");
    }
    Ok(())
}

fn an_entry_before_the_finished_commit_lands_and_the_finished_one_is_sent(_: &()) -> Outcome {
    for (kind, _) in for_a_word() {
        let world = World::new();
        let branch = format!("{}/a", kind.name);
        world.queue.plan_submits(vec![Plan::Hold]);
        let id = begun(&world, &kind)?;
        world.git.commit(REPOSITORY, &branch, &["early.md"]);
        let waiting = SubmissionState::Waiting;
        let early = world
            .queue
            .hand_submission(REPOSITORY, &branch, "main", waiting);
        world.queue.plan_entry(&early.id, Plan::Hold);
        delivers(&world, &id, &kind);
        let head = world.git.branch_head(REPOSITORY, &branch);
        finishes(&world, &id)?;
        let entries = world.queue.submissions(REPOSITORY, &branch);
        ensure_eq!(entries.len(), 1, "the entries");
        ensure!(
            entries[0].state.open(),
            "the earlier commit's was taken out"
        );
        world.queue.decide(REPOSITORY, &branch, Plan::Land);
        settles(&world, &id, 3);
        let phase = world.held(&id).map(|held| held.phase);
        ensure_eq!(phase, Some(Phase::Live), "after the earlier landing");
        ensure_eq!(submitted_at(&world, &branch), head, "the commit sent");
        ensure_eq!(world.status(&id)?.waiting_on, None, "once finished");
    }
    Ok(())
}

fn the_notice_says_that_flume_took_it_out(_: &()) -> Outcome {
    for (kind, _) in for_a_word() {
        for taken in [Taken::Answered, Taken::Late] {
            let world = World::new();
            let (_, given, head) = taken_at_another(&world, &kind, taken)?;
            let owing = world.owing();
            let mut told = owing
                .in_order()
                .filter(|one| one.key.ends_with("withdrawn"));
            let message = &told.next().ok_or("nobody was told of it")?.message;
            ensure!(told.next().is_none(), "it was told twice");
            let finish = format!("flume finish {}--a", kind.name);
            let parts = [
                "flume took submission #",
                "out of the merge queue",
                &head.0,
                &given.0,
                "came after your word",
                &finish,
            ];
            let places: Vec<_> = parts.iter().map(|part| message.find(part)).collect();
            ensure!(
                places.iter().all(Option::is_some) && places.is_sorted(),
                "the notice has not its parts in order, {places:?}: {message}"
            );
            ensure_eq!(message.matches("flume finish").count(), 1, "the commands");
        }
    }
    Ok(())
}

fn a_commit_between_two_stages(_: &()) -> Outcome {
    let stage = "main.build#1/1";
    for lands in [true, false] {
        let world = World::new();
        world.queue.plan_submits(vec![Plan::Hold]);
        let id = begun(&world, &build_test_manual(lands, &["main.build"]))?;
        let given = world.commit("bt/a", &["build.rs"]);
        settles(&world, &id, 4);
        waits_on_finish(&world, &id, stage)?;
        // The commit comes as the finish is written, before the run goes on.
        let git = world.git.clone();
        world.store.before_next_write(move || {
            git.commit(REPOSITORY, "bt/a", &["more.rs"]);
        });
        finishes(&world, &id)?;
        let head = world.git.branch_head(REPOSITORY, "bt/a");
        let head = head.ok_or("the branch has no head")?;
        ensure!(head != given, "no commit came meanwhile");
        world.restart();
        settles(&world, &id, 3);
        ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
        ensure_eq!(at(&world, &id, "main"), Some("build".into()), "its state");
        waits_on_finish(&world, &id, stage)?;
        let words = moves(&world, &id)?.3;
        ensure!(
            words.contains(&given.0) && words.contains(&head.0),
            "the words of the wait: {words}"
        );
        finishes(&world, &id)?;
        ensure_eq!(at(&world, &id, "main"), Some("test".into()), "its state");

        let last = world.commit("bt/a", &["report.md"]);
        settles(&world, &id, 4);
        let submits = usize::from(lands);
        ensure_eq!(world.queue.log.count("submit"), submits, "submissions");
        if lands {
            ensure_eq!(submitted_at(&world, "bt/a"), Some(last), "the head sent");
            ensure_eq!(
                world.stage_state(&id, stage),
                Some(StageState::Finished),
                "the stage that was finished"
            );
        }
    }
    Ok(())
}
