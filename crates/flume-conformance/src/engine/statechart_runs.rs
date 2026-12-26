//! A statechart kind's runs across its caller's acts: the runs a retry
//! names, and the words each run is given
//! (a-retry-runs-the-stage-it-names-afresh-with-its-words).

use super::kept_words::{in_order, never_begins};
use super::statecharts::*;
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Answer, Retry};
use flume_fakes::Plan;
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "statechart: a retry of an agent stage's path is refused naming its runs, or that it has none yet, and opens and ends nothing",
            cites: &["42", "50", "175"],
            run: a_retry_of_a_stages_path_names_its_runs,
        },
        Scenario {
            name: "statechart: a run sent back keeps its words through a start that never began",
            cites: &["117", "175"],
            run: a_run_sent_back_keeps_its_words,
        },
        Scenario {
            name: "statechart: a stage entered again after a stop keeps the words it was sent back with",
            cites: &["117", "175"],
            run: an_entry_after_a_stop_keeps_the_words,
        },
    ]
}

/// What test finds at its first entry.
const FINDINGS: &str = "The parser drops a trailing comment.";

/// The place's caller retries `stage`, a run or a stage by its path.
fn retry(world: &World, id: &PlaceId, stage: &str, words: Option<&str>) -> Answer {
    world.engine.retry(
        id,
        Retry::Stage(stage.into()),
        words.map(str::to_string),
        false,
    )
}

/// The retry of `stage` is taken.
fn retried(world: &World, id: &PlaceId, stage: &str, words: Option<&str>) -> Outcome {
    let answer = retry(world, id, stage, words);
    ensure!(
        answer.refusal().is_none(),
        "the retry of {stage} was refused: {answer:?}"
    );
    Ok(())
}

/// `bt`'s test at its first entry finds work, and build is entered again.
fn build_again(world: &World) -> Outcome {
    stops_short(
        world,
        ("bt", "a"),
        "main.test#1/1",
        FINDINGS,
        StopKind::FoundWork,
    )?;
    settles(world, &World::id("bt", "a"), 3);
    Ok(())
}

fn a_retry_of_a_stages_path_names_its_runs(_: &()) -> Outcome {
    let refused_with = |world: &World, id: &PlaceId, path: &str, words: &[&str]| -> Outcome {
        let done = |world: &World| {
            (
                world.terminal.log.count("open"),
                world.terminal.log.count("close"),
            )
        };
        let before = (done(world), world.held(id));
        let reason = refused(&retry(world, id, path, Some(WORDS)))?;
        ensure!(
            words.iter().all(|word| reason.contains(word)),
            "the refusal of {path}: {reason}"
        );
        ensure_eq!((done(world), world.held(id)), before, "the place");
        Ok(())
    };
    let world = World::new();
    world.kinds.set_kinds(
        REPOSITORY,
        vec![listed_sessions(2), build_test(BUILD_TEST, 2, false)],
    );
    launched(&world.engine.launch(&launch("one", "a", None)))?;
    launched(&world.engine.launch(&launch("bt", "a", None)))?;
    let (one, bt) = (World::id("one", "a"), World::id("bt", "a"));
    world.settle(&one);
    world.settle(&bt);
    refused_with(
        &world,
        &one,
        "main.work",
        &["main.work#1/1", "main.work#1/2"],
    )?;
    refused_with(&world, &bt, "main.test", &["it has none yet"])
}

/// The retry's words of the scenarios.
const WORDS: &str = "Keep the public name.";

/// The prompt of the last start of the run `session`.
fn prompt_of(world: &World, id: &PlaceId, session: &str) -> Result<String, String> {
    world
        .held(id)
        .ok_or("the place holds no state")?
        .stages
        .into_iter()
        .find(|stage| stage.name == session)
        .and_then(|stage| stage.start)
        .map(|start| start.prompt.text)
        .ok_or(format!("the run {session} has no start"))
}

fn a_run_sent_back_keeps_its_words(_: &()) -> Outcome {
    let world = World::new();
    let mut kind = landing(true);
    let chart = kind.statechart.as_mut().expect("a statechart kind");
    chart.text = chart.text.replace("is = \"failed\"", "is = \"conflict\"");
    world.kinds.set_kinds(REPOSITORY, vec![kind]);
    let conflict = "the parser conflicts with main";
    world.queue.plan_submits(vec![
        Plan::Conflict(vec!["src/lib.rs".into()], conflict.into()),
        Plan::Hold,
    ]);
    let run = "main.build#2/1";
    let lost = World::identity("bt", "a", run, 1);
    world.agent.receives_at(&lost, None);
    let id = to_passed(&world)?;
    settles(&world, &id, 2);
    never_begins(&world, &id, &lost, run)?;
    retried(&world, &id, run, Some(WORDS))?;
    in_order(&prompt_of(&world, &id, run)?, &[conflict, WORDS])
}

fn an_entry_after_a_stop_keeps_the_words(_: &()) -> Outcome {
    let world = World::new();
    let text = BUILD_TEST
        .replace(
            "transitions = [{ when = { final = \"passed\" }, to = \"test\" }]",
            "transitions = [{ when = { final = \"passed\" }, to = \"test\" }, { when = { final = \"stopped\" }, to = \"stalled\" }]",
        )
        .replace(
            "[kinds.bt.regions.main.states.passed]",
            "[kinds.bt.regions.main.states.stalled]\ndecision = { kind = \"stalled\", answers = [\"retry\", \"drop\"] }\ntransitions = [\n  { when = { response = \"retry\" }, to = \"build\" },\n  { when = { response = \"drop\" }, to = \"stopped\" },\n]\n\n[kinds.bt.regions.main.states.passed]",
        );
    let mut kind = build_test(&text, 2, false);
    let chart = kind.statechart.as_mut().expect("a statechart kind");
    if let Some(build) = chart.stages.get_mut("main.build") {
        build.send_back_limit = Some(0);
    }
    world.kinds.set_kinds(REPOSITORY, vec![kind]);
    let id = to_test(&world, 1)?;
    build_again(&world)?;
    let stuck = "The parser is another change's.";
    stops_short(
        &world,
        ("bt", "a"),
        "main.build#2/1",
        stuck,
        StopKind::FoundWork,
    )?;
    settles(&world, &id, 2);
    ensure_eq!(
        at(&world, &id, "main"),
        Some("stalled".to_string()),
        "the region main"
    );
    let answer = world
        .engine
        .answer_decision(&id, "main", "retry", "planner");
    ensure!(answer.refusal().is_none(), "the answer: {answer:?}");
    settles(&world, &id, 2);
    in_order(&prompt_of(&world, &id, "main.build#3/1")?, &[FINDINGS])
}
