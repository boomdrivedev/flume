//! A command stage after a conflict: while its place's newest submission
//! stands in conflict, each command's run is given the base's revision
//! that the merge queue tested against, its start's record holding the
//! variable's digest, so a script makes its change again on that revision
//! with no agent
//! (a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound).
//! Each scenario runs update@1 of [`command_stages`](super::command_stages),
//! its final state `passed` sending a conflict on as the scenario says.

use super::command_stages::{
    command_stage, exits, launcher_says, ran_file, the_move, update_launch, update_of, MOVE,
    PARAMS, UPDATE,
};
use super::statecharts::{at, settles};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::CONFLICT_REVISION_VARIABLE;
use flume_fakes::Plan;
use flume_seams::*;

/// The file that each conflict of these scenarios contests.
const CONTESTED: &str = "pins.lock";

/// The condition that `place.submission` reads `conflict`.
const CONFLICT: &str = r#"{ ev = "place.submission", is = "conflict" }"#;

/// Every scenario of a command stage after a conflict.
pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "command stages: a conflict that update@1's passed state sends to main.move runs the move again with FLUME_CONFLICT_REVISION, the base's revision the merge queue tested against, which its first run was not given, no agent opened and nothing merged, rebased or committed by flume",
            cites: &["112", "223"],
            run: a_conflict_runs_the_move_again,
        },
        Scenario {
            name: "command stages: the move made again after a conflict, committing and exiting 0, is submitted a second time with no caller's act and no agent opened, its goings-back one",
            cites: &["112", "223"],
            run: the_move_made_again_is_submitted_again,
        },
        Scenario {
            name: "command stages: a move run again after a conflict is given FLUME_CONFLICT_REVISION, and one run again after a failed submission is given none",
            cites: &["112", "223"],
            run: a_failed_submission_gives_no_revision,
        },
        Scenario {
            name: "command stages: a caller's retry of a move that failed past its bound after a conflict runs it under start 2 with the same FLUME_CONFLICT_REVISION, though the base moved on",
            cites: &["112", "223"],
            run: a_retry_after_a_conflict,
        },
        Scenario {
            name: "command stages: the start's record of a move run after a conflict holds FLUME_CONFLICT_REVISION's digest and no value, and a launcher with every variable of the run but it reads not matched, naming it alone",
            cites: &["102", "223"],
            run: a_run_that_lost_its_revision,
        },
        Scenario {
            name: "command stages: a move run after a conflict that exits 2 starts main.fix's one agent with the merge queue's words, the files contested and the base's revision tested against, and then the move's failure and its output's path",
            cites: &["112", "223"],
            run: the_move_fails_after_a_conflict,
        },
        Scenario {
            name: "command stages: a move that exits 2 before its place was ever submitted starts main.fix with the move's failure and no word of a conflict",
            cites: &["112", "223"],
            run: a_move_that_fails_before_any_conflict,
        },
        Scenario {
            name: "command stages: a move that took a conflict in and passed starts the stage of agents after it with no word of the conflict",
            cites: &["112", "223"],
            run: a_stage_of_agents_after_the_move,
        },
        Scenario {
            name: "command stages: a kind that sends a conflict to main.move while place.submissions is at most 2 runs the move three times over three conflicts, its goings-back two, and then waits on its caller with the third conflict's words",
            cites: &["112", "223"],
            run: conflicts_past_the_kinds_limit,
        },
        Scenario {
            name: "command stages: a kind that sends a conflict to main.fix starts its agent with the merge queue's words, the files contested and the revision, and runs the move no second time",
            cites: &["112", "223"],
            run: a_kind_that_sends_a_conflict_to_its_agent,
        },
    ]
}

/// update@1's text, its final state `passed` holding `transitions`.
fn passed_sends(transitions: &[(String, &str)]) -> String {
    let listed: Vec<String> = transitions
        .iter()
        .map(|(when, to)| format!("  {{ when = {when}, to = \"{to}\" }},\n"))
        .collect();
    UPDATE.replace(
        "final = true\n",
        &format!("final = true\ntransitions = [\n{}]\n", listed.concat()),
    )
}

/// update@1's text, its final state `passed` sending a conflict to `to`.
pub(super) fn conflict_to(to: &str) -> String {
    passed_sends(&[(CONFLICT.to_string(), to)])
}

/// The merge queue's plan of the place's submission `n`: a conflict.
pub(super) fn conflict(n: u32) -> Plan {
    Plan::Conflict(vec![CONTESTED.into()], said(n))
}

/// The merge queue's words of the conflict of submission `n`.
fn said(n: u32) -> String {
    format!("#{n} conflicts on main")
}

/// The move of these scenarios, its failures taken on no more than
/// `limit` times where it names one.
fn moves(limit: Option<u32>) -> ChartStage {
    command_stage(
        CommandProgram::Repository(MOVE.into()),
        &["--level", "{{params}}"],
        limit,
    )
}

/// The place `a` of `kind` launched, the merge queue deciding its
/// submissions as `plans`.
fn launched_as(world: &World, kind: Kind, plans: Vec<Plan>) -> Result<PlaceId, String> {
    world.queue.plan_submits(plans);
    world.kinds.set_kinds(REPOSITORY, vec![kind]);
    launched(&world.engine.launch(&update_launch("a", Some(PARAMS))))?;
    Ok(World::id("update", "a"))
}

/// The base moved on, then the move's run of entry `entry`, start 1,
/// committing and exiting 0, and the place settled until the merge queue
/// decided its submission and the statechart took the outcome: the base's
/// revision then, and the commit the move made.
fn moved(world: &World, id: &PlaceId, entry: u32) -> (Revision, Revision) {
    let base = world.git.commit(REPOSITORY, "main", &[CONTESTED]);
    launcher_says(world, "a", entry, 1, true);
    let made = world.commit("update/a", &[CONTESTED]);
    exits(world, "a", entry, 1, 0);
    settles(world, id, 4);
    (base, made)
}

/// The `FLUME_CONFLICT_REVISION` that the terminal's run of
/// `main.move#<entry>/1`'s start `start` gave, none where it gave none.
fn given(world: &World, entry: u32, start: u32) -> Result<Option<String>, String> {
    let session = format!("main.move#{entry}/1");
    world
        .terminal
        .ran(&World::identity("update", "a", &session, start))
        .map(|command| command.env.get(CONFLICT_REVISION_VARIABLE).cloned())
        .ok_or(format!("the terminal ran no start {start} of {session}"))
}

/// The place's submits and its goings-back.
fn counts(world: &World, id: &PlaceId) -> Result<(u32, u32), String> {
    let held = world.held(id).ok_or("the place holds no state")?;
    Ok((held.submission.submits, held.submission.send_backs))
}

/// command-stages' "A conflict runs the move again".
fn a_conflict_runs_the_move_again(_: &()) -> Outcome {
    let world = World::new();
    let kind = update_of(&conflict_to("move"), moves(None));
    let id = launched_as(&world, kind, vec![conflict(1), Plan::Hold])?;
    let (base, made) = moved(&world, &id, 1);
    ensure_eq!(given(&world, 1, 1)?, None, "the first run's revision");
    ensure_eq!(
        given(&world, 2, 1)?,
        Some(base.to_string()),
        "the revision of the run after the conflict"
    );
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    ensure_eq!(
        world.git.branch_head(REPOSITORY, "update/a"),
        Some(made),
        "the place's branch, where the move left it"
    );
    ensure_eq!(
        world.git.branch_head(REPOSITORY, "main"),
        Some(base),
        "the base, where it stood"
    );
    Ok(())
}

/// command-stages' "The move made again is submitted again".
fn the_move_made_again_is_submitted_again(_: &()) -> Outcome {
    let world = World::new();
    let kind = update_of(&conflict_to("move"), moves(None));
    let id = launched_as(&world, kind, vec![conflict(1), Plan::Hold])?;
    moved(&world, &id, 1);
    ensure_eq!(counts(&world, &id)?, (1, 1), "after the conflict");
    moved(&world, &id, 2);
    ensure_eq!(world.queue.log.count("submit"), 2, "submissions");
    ensure_eq!(
        counts(&world, &id)?,
        (2, 1),
        "the submits and the goings-back once made again"
    );
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    let held = world.held(&id).ok_or("the place holds no state")?;
    ensure_eq!(
        (held.submission.verdict, held.submission.onto),
        (None, None),
        "the conflict's verdict and its revision once submitted again"
    );
    Ok(())
}

/// command-stages' "A failed submission gives no revision".
fn a_failed_submission_gives_no_revision(_: &()) -> Outcome {
    let world = World::new();
    let either = r#"{ ev = "place.submission", in = ["failed", "conflict"] }"#;
    let kind = update_of(&passed_sends(&[(either.to_string(), "move")]), moves(None));
    let plans = vec![conflict(1), Plan::Fail("a check failed".into()), Plan::Hold];
    let id = launched_as(&world, kind, plans)?;
    let (base, _) = moved(&world, &id, 1);
    moved(&world, &id, 2);
    ensure_eq!(
        given(&world, 2, 1)?,
        Some(base.to_string()),
        "the revision of the run after the conflict"
    );
    ensure_eq!(
        given(&world, 3, 1)?,
        None,
        "the revision of the run after the failed submission"
    );
    Ok(())
}

/// command-stages' "A retry after a conflict".
fn a_retry_after_a_conflict(_: &()) -> Outcome {
    let world = World::new();
    let kind = update_of(&conflict_to("move"), moves(Some(0)));
    let id = launched_as(&world, kind, vec![conflict(1), Plan::Hold])?;
    let (base, _) = moved(&world, &id, 1);
    launcher_says(&world, "a", 2, 1, true);
    exits(&world, "a", 2, 1, 2);
    settles(&world, &id, 2);
    ensure_eq!(
        the_move(&world, "a", 2)?.state,
        StageState::Failed,
        "the move past its bound"
    );
    world.git.commit(REPOSITORY, "main", &["later.rs"]);
    let answer = world.engine.retry(
        &id,
        flume_core::Retry::Stage("main.move".into()),
        None,
        false,
    );
    ensure!(
        answer.refusal().is_none(),
        "the retry was refused: {answer:?}"
    );
    ensure_eq!(
        given(&world, 2, 2)?,
        Some(base.to_string()),
        "the revision of the retry's run"
    );
    Ok(())
}

/// command-stages' "A run that lost its revision".
fn a_run_that_lost_its_revision(_: &()) -> Outcome {
    let world = World::new();
    let kind = update_of(&conflict_to("move"), moves(None));
    let id = launched_as(&world, kind, vec![conflict(1), Plan::Hold])?;
    let (base, _) = moved(&world, &id, 1);
    let start = the_move(&world, "a", 2)?
        .start
        .ok_or("the move has no start after the conflict")?;
    ensure_eq!(
        start.start_record.env.get(CONFLICT_REVISION_VARIABLE),
        Some(&flume_core::variable_digest(
            &start.secret,
            CONFLICT_REVISION_VARIABLE,
            &base.to_string()
        )),
        "the digest of FLUME_CONFLICT_REVISION its record holds"
    );
    let mut env = world
        .terminal
        .ran(&start.identity)
        .ok_or("the terminal ran no move after the conflict")?
        .env;
    env.remove(CONFLICT_REVISION_VARIABLE);
    let launch = world.engine.launched(
        &start.identity.to_string(),
        &start.secret.0,
        &env,
        &start.start_record.program,
        &|program| Some(program.to_string()),
        1,
    )?;
    ensure!(!launch.word.matched, "the launcher's word reads matched");
    ensure_eq!(
        launch.word.differed,
        vec![CONFLICT_REVISION_VARIABLE.to_string()],
        "the variables that differed"
    );
    let path = ran_file(&world, "a", 2, 1, flume_core::command::LAUNCHED);
    let (text, _) = world
        .store
        .file(&path)
        .ok_or("the launcher's word was not written")?;
    ensure!(
        !text.contains(&base.to_string()),
        "the launcher's word holds the revision: {text}"
    );
    Ok(())
}

/// The prompt of `session`'s start 1 in the place `a`.
fn prompt_of(world: &World, id: &PlaceId, session: &str) -> Result<String, String> {
    world
        .prompt(id, &World::identity("update", "a", session, 1))
        .ok_or(format!("{session} was given no prompt"))
}

/// Where `prompt` holds each of `parts`, each found after the one before.
fn holds_in_order(prompt: &str, parts: &[String]) -> Outcome {
    let mut from = 0;
    for part in parts {
        let found = prompt[from..]
            .find(part.as_str())
            .ok_or(format!("no \"{part}\" in its place: {prompt}"))?;
        from += found + part.len();
    }
    Ok(())
}

/// What an agent is told of the conflict of submission `n`, tested
/// against `base`: the merge queue's words, the files contested and the
/// revision.
fn told_of(n: u32, base: &Revision) -> Vec<String> {
    vec![
        said(n),
        format!("The files contested: {CONTESTED}."),
        format!("The base's revision the merge queue tested against: {base}."),
    ]
}

/// command-stages' "The move fails after a conflict".
fn the_move_fails_after_a_conflict(_: &()) -> Outcome {
    let world = World::new();
    let kind = update_of(&conflict_to("move"), moves(None));
    let id = launched_as(&world, kind, vec![conflict(1), Plan::Hold])?;
    let (base, _) = moved(&world, &id, 1);
    launcher_says(&world, "a", 2, 1, true);
    exits(&world, "a", 2, 1, 2);
    settles(&world, &id, 3);
    ensure_eq!(
        at(&world, &id, "main"),
        Some("fix".to_string()),
        "the place once the move failed"
    );
    let mut parts = told_of(1, &base);
    parts.extend([
        "main.move#2/1".to_string(),
        "exited with 2".to_string(),
        ran_file(&world, "a", 2, 1, flume_core::command::OUTPUT),
    ]);
    holds_in_order(&prompt_of(&world, &id, "main.fix#1/1")?, &parts)?;
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    Ok(())
}

/// command-stages' "A move that fails before any conflict".
fn a_move_that_fails_before_any_conflict(_: &()) -> Outcome {
    let world = World::new();
    let kind = update_of(&conflict_to("move"), moves(None));
    let id = launched_as(&world, kind, vec![Plan::Hold])?;
    launcher_says(&world, "a", 1, 1, true);
    exits(&world, "a", 1, 1, 2);
    settles(&world, &id, 3);
    let prompt = prompt_of(&world, &id, "main.fix#1/1")?;
    holds_in_order(
        &prompt,
        &["main.move#1/1".to_string(), "exited with 2".to_string()],
    )?;
    ensure!(
        !prompt.contains("conflict"),
        "the fix is told of a conflict: {prompt}"
    );
    Ok(())
}

/// command-stages' "A stage of agents after the move".
fn a_stage_of_agents_after_the_move(_: &()) -> Outcome {
    let world = World::new();
    let text = conflict_to("move")
        .replace(
            r#"{ when = { final = "passed" }, to = "passed" },"#,
            r#"{ when = { final = "passed" }, to = "check" },"#,
        )
        .replace("states.fix]", "states.check]")
        .replace(
            r#"  { when = { final = "failed" }, to = "fix" },
"#,
            "",
        );
    let check = chart_stage(
        listed(1),
        Deliverable::Commits,
        "Check the move: {{brief}}.{{#words}} {{words}}{{/words}}",
    );
    let kind = chart_kind(
        "update",
        &text,
        vec![("main.move", moves(None)), ("main.check", check)],
    );
    let id = launched_as(&world, kind, vec![conflict(1), Plan::Hold])?;
    moved(&world, &id, 1);
    world.commit("update/a", &["checked.rs"]);
    settles(&world, &id, 4);
    ensure!(
        given(&world, 2, 1)?.is_some(),
        "the move after the conflict was given no revision"
    );
    moved(&world, &id, 2);
    let prompt = prompt_of(&world, &id, "main.check#2/1")?;
    ensure!(
        prompt.contains("bump the pins") && !prompt.contains("conflict"),
        "the check after the move is told of the conflict: {prompt}"
    );
    Ok(())
}

/// command-stages' "Conflicts past the kind's limit".
fn conflicts_past_the_kinds_limit(_: &()) -> Outcome {
    let world = World::new();
    let within = format!(r#"{{ all = [{CONFLICT}, {{ ev = "place.submissions", lte = 2 }}] }}"#);
    let kind = update_of(&passed_sends(&[(within, "move")]), moves(None));
    let id = launched_as(&world, kind, (1..=3).map(conflict).collect())?;
    for entry in 1..=3 {
        moved(&world, &id, entry);
    }
    ensure_eq!(world.terminal.log.count("run"), 3, "the move's runs");
    ensure!(
        the_move(&world, "a", 4).is_err(),
        "the move was entered past the limit"
    );
    ensure_eq!(
        counts(&world, &id)?,
        (3, 2),
        "the submits and the goings-back past the limit"
    );
    let on = world
        .status(&id)?
        .waiting_on
        .ok_or("the place waits on no caller past the limit")?;
    ensure!(
        on.words
            .as_deref()
            .is_some_and(|words| words.contains(&said(3))),
        "the wait's words: {:?}",
        on.words
    );
    Ok(())
}

/// command-stages' "A kind that sends a conflict to its agent".
fn a_kind_that_sends_a_conflict_to_its_agent(_: &()) -> Outcome {
    let world = World::new();
    let kind = update_of(&conflict_to("fix"), moves(None));
    let id = launched_as(&world, kind, vec![conflict(1), Plan::Hold])?;
    let (base, _) = moved(&world, &id, 1);
    holds_in_order(&prompt_of(&world, &id, "main.fix#1/1")?, &told_of(1, &base))?;
    ensure_eq!(world.terminal.log.count("run"), 1, "the move's runs");
    ensure!(
        the_move(&world, "a", 2).is_err(),
        "the move was entered again"
    );
    Ok(())
}
