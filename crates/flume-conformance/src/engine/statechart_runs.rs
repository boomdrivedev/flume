//! A statechart kind's runs across its caller's acts: which holds a retry
//! ends and which stand, and the words each run is given
//! (a-stage-or-submission-on-hold-runs-only-on-a-retry-that-names-it,
//! a-retry-runs-the-stage-it-names-afresh-with-its-words).

use super::kept_words::{in_order, never_begins};
use super::statecharts::*;
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Answer, Retry, Waits, WaitsOn};
use flume_fakes::Plan;
use flume_seams::*;
use std::collections::BTreeMap;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name:
                "statechart: a retry of a held run ends its stage's hold, and the next entry runs",
            cites: &["50", "175"],
            run: a_held_runs_retry_ends_its_stages_hold,
        },
        Scenario {
            name: "statechart: a retry of a run no hold kept leaves the stage's hold",
            cites: &["50", "175"],
            run: a_later_hold_stands,
        },
        Scenario {
            name: "statechart: a retry of one held run leaves its siblings on hold",
            cites: &["50", "175"],
            run: a_held_runs_siblings_stay_held,
        },
        Scenario {
            name: "statechart: a stage's next entry on hold reads held in status and in the list",
            cites: &["50", "175"],
            run: the_next_entry_on_hold_reads_held,
        },
        Scenario {
            name: "statechart: a retry by the stage's path gives each run it starts the words",
            cites: &["42", "50", "175"],
            run: a_paths_retry_gives_its_words,
        },
        Scenario {
            name: "statechart: a retry with words of a stage with no run on hold is refused",
            cites: &["42", "50", "175"],
            run: words_with_no_run_on_hold,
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

/// The words of the scenarios' holds.
const REVIEW: &str = "Wait for the review.";

/// What test finds at its first entry.
const FINDINGS: &str = "The parser drops a trailing comment.";

/// `kind` launched as the place `a`, the stage at `path` on hold with
/// [`REVIEW`].
fn launched_on_hold(world: &World, kind: Kind, path: &str) -> Result<PlaceId, String> {
    let name = kind.name.clone();
    world.kinds.set_kinds(REPOSITORY, vec![kind]);
    let mut asked = launch(&name, "a", None);
    asked.hold = vec![path.into()];
    asked.hold_words = BTreeMap::from([(path.to_string(), REVIEW.to_string())]);
    launched(&world.engine.launch(&asked))?;
    Ok(World::id(&name, "a"))
}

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

/// The caller holds the stage at `path`, with [`REVIEW`].
fn hold(world: &World, id: &PlaceId, path: &str) -> Outcome {
    let answer = world
        .engine
        .hold(id, HoldOn::Stage { stage: path.into() }, REVIEW, None, None);
    ensure!(
        answer.refusal().is_none(),
        "the hold on {path} was refused: {answer:?}"
    );
    Ok(())
}

/// The holds of the place, in order.
fn holds(world: &World, id: &PlaceId) -> Result<Vec<Hold>, String> {
    Ok(world.held(id).ok_or("the place holds no state")?.holds)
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

fn a_held_runs_retry_ends_its_stages_hold(_: &()) -> Outcome {
    let world = World::new();
    let id = launched_on_hold(&world, build_test(BUILD_TEST, 2, false), "main.build")?;
    retried(&world, &id, "main.build#1/1", None)?;
    ensure_eq!(holds(&world, &id)?, vec![], "the holds after the retry");
    to_test(&world, 1)?;
    build_again(&world)?;
    ensure!(
        session(&world, &id, "main.build#2/1").is_some_and(|(_, live)| live),
        "build's second entry did not start with no retry"
    );
    Ok(())
}

fn a_later_hold_stands(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(REPOSITORY, vec![listed_sessions(1)]);
    launched(&world.engine.launch(&launch("one", "a", None)))?;
    let id = World::id("one", "a");
    world.settle(&id);
    hold(&world, &id, "main.work")?;
    world
        .terminal
        .kill(&World::identity("one", "a", "main.work#1/1", 1));
    world.settle(&id);
    retried(&world, &id, "main.work#1/1", None)?;
    ensure!(
        session(&world, &id, "main.work#1/1").is_some_and(|(_, live)| live),
        "the lost run did not start"
    );
    ensure_eq!(
        holds(&world, &id)?
            .into_iter()
            .map(|hold| hold.on)
            .collect::<Vec<_>>(),
        vec![HoldOn::Stage {
            stage: "main.work".into()
        }],
        "the holds after the retry"
    );
    Ok(())
}

fn a_held_runs_siblings_stay_held(_: &()) -> Outcome {
    let world = World::new();
    let id = launched_on_hold(&world, listed_sessions(2), "main.work")?;
    let [put]: [Hold; 1] = holds(&world, &id)?
        .try_into()
        .map_err(|holds| format!("not one hold: {holds:?}"))?;
    world.host.advance(60);
    retried(&world, &id, "main.work#1/1", None)?;
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    ensure_eq!(
        session(&world, &id, "main.work#1/2"),
        Some((StageState::OnHold, false)),
        "the second run"
    );
    ensure_eq!(
        holds(&world, &id)?,
        vec![Hold {
            on: HoldOn::Stage {
                stage: "main.work#1/2".into()
            },
            ..put
        }],
        "the holds after the first retry"
    );
    let waiting = world
        .status(&id)?
        .waiting_on
        .ok_or("the place waits on nobody")?;
    ensure_eq!(
        (
            waiting.stage.as_deref(),
            waiting.why,
            waiting.words.as_deref()
        ),
        (Some("main.work#1/2"), Waits::OnHold, Some(REVIEW)),
        "the move the place waits on"
    );
    retried(&world, &id, "main.work#1/2", None)?;
    ensure_eq!(world.terminal.log.count("open"), 2, "agents opened");
    ensure_eq!(holds(&world, &id)?, vec![], "the holds after both");
    Ok(())
}

fn the_next_entry_on_hold_reads_held(_: &()) -> Outcome {
    let world = World::new();
    let id = launched_on_hold(&world, build_test(BUILD_TEST, 2, false), "main.build")?;
    retried(&world, &id, "main.build#1/1", None)?;
    to_test(&world, 1)?;
    hold(&world, &id, "main.build")?;
    build_again(&world)?;
    let waiting = world
        .status(&id)?
        .waiting_on
        .ok_or("the place waits on nobody")?;
    ensure_eq!(
        (
            waiting.stage.as_deref(),
            waiting.why,
            waiting.words.as_deref()
        ),
        (Some("main.build#2/1"), Waits::OnHold, Some(REVIEW)),
        "the move the place waits on"
    );
    let Answer::List { places, .. } = world.engine().list(false) else {
        return Err("the list was refused".into());
    };
    let listed = places
        .iter()
        .find(|listed| listed.place == id)
        .ok_or("the list has no line of the place")?;
    ensure_eq!(
        (listed.state.as_str(), listed.waits_on),
        ("held", Some(WaitsOn::Caller)),
        "the place's state in the list"
    );
    ensure!(
        listed.line.contains("held · waits on its caller"),
        "its line in the list: {}",
        listed.line
    );
    Ok(())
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

/// [`listed_sessions`] of `n` agents, whose prompt asks for the words.
fn worded_sessions(n: usize) -> Kind {
    let mut kind = listed_sessions(n);
    let chart = kind.statechart.as_mut().expect("a statechart kind");
    for stage in chart.stages.values_mut() {
        stage.prompt = Some("Work.{{#words}} {{words}}{{/words}}".into());
    }
    kind
}

fn a_paths_retry_gives_its_words(_: &()) -> Outcome {
    for n in [1, 2] {
        let world = World::new();
        let id = launched_on_hold(&world, worded_sessions(n), "main.work")?;
        retried(&world, &id, "main.work", Some(WORDS))?;
        ensure_eq!(world.terminal.log.count("open"), n, "agents opened");
        for session in 1..=n {
            in_order(
                &prompt_of(&world, &id, &format!("main.work#1/{session}"))?,
                &[WORDS],
            )?;
        }
        ensure_eq!(holds(&world, &id)?, vec![], "the holds after the retry");
    }
    Ok(())
}

fn words_with_no_run_on_hold(_: &()) -> Outcome {
    let world = World::new();
    world
        .kinds
        .set_kinds(REPOSITORY, vec![build_test(BUILD_TEST, 2, false)]);
    launched(&world.engine.launch(&launch("bt", "a", None)))?;
    let id = World::id("bt", "a");
    world.settle(&id);
    hold(&world, &id, "main.test")?;
    let reason = refused(&retry(&world, &id, "main.test", Some(WORDS)))?;
    ensure!(
        reason.contains("no run of the stage main.test"),
        "the refusal says not that no run is there: {reason}"
    );
    ensure_eq!(holds(&world, &id)?.len(), 1, "the holds after the refusal");
    retried(&world, &id, "main.test", None)?;
    ensure_eq!(holds(&world, &id)?, vec![], "the holds after the retry");
    Ok(())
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
