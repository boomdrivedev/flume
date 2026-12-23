//! A statechart kind's runs across its caller's acts: which holds a retry
//! ends and which stand
//! (a-stage-or-submission-on-hold-runs-only-on-a-retry-that-names-it).

use super::statecharts::*;
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Answer, Retry, Waits, WaitsOn};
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
    ]
}

/// The words of the scenarios' holds.
const REVIEW: &str = "Wait for the review.";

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
        "The parser drops a trailing comment.",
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
