//! The title that a launch gives its place's work: kept with the place as
//! given, and a launch whose title is no line refused with nothing made
//! (flume-lands-a-place-under-its-title-and-its-kinds-type).

use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "titles: a place keeps its launch's title",
            cites: &["2"],
            run: a_place_keeps_its_launchs_title,
        },
        Scenario {
            name: "titles: a title that is no line refuses the launch",
            cites: &["2", "70"],
            run: a_title_that_is_no_line,
        },
    ]
}

const TITLE: &str = "A settle reads each place once";

/// The fix named `name`, launched under `title`.
fn titled(name: &str, title: Option<&str>) -> Launch {
    Launch {
        title: title.map(str::to_string),
        ..launch("fix", name, Some("x"))
    }
}

/// launching's "A title kept over a restart".
fn a_place_keeps_its_launchs_title(_: &()) -> Outcome {
    let world = World::new();
    launched(&world.engine.launch(&titled("one", Some(TITLE))))?;
    launched(&world.engine.launch(&titled("two", None)))?;
    world.restart();
    let engine = world.engine();
    engine.settle(None);
    for (name, title) in [("one", Some(TITLE)), ("two", None)] {
        let held = world.held(&World::id("fix", name)).ok_or("no held state")?;
        ensure_eq!(
            held.place.title.as_deref(),
            title,
            format!("{name}'s title")
        );
    }
    Ok(())
}

/// launching's "A title that is no line".
fn a_title_that_is_no_line(_: &()) -> Outcome {
    let world = World::new();
    let long = "a".repeat(201);
    for (title, wrong) in [
        ("  ", "is blank"),
        ("one\ntwo", "holds a line break"),
        (long.as_str(), "has 201 characters"),
    ] {
        let reason = refused(&world.engine.launch(&titled("one", Some(title))))?;
        ensure!(
            reason.contains(&format!("title {title:?}")) && reason.contains(wrong),
            "the refusal names not the title and what is wrong with it: {reason}"
        );
        ensure!(
            world.held(&World::id("fix", "one")).is_none(),
            "a refused launch is held"
        );
        ensure!(
            !world.git.branch_exists(REPOSITORY, "fix/one"),
            "a refused launch made its branch"
        );
    }
    ensure_eq!(world.drive.events().len(), 0, "the store's events");
    ensure_eq!(world.place.log.count("make"), 0, "makes");
    launched(&world.engine.launch(&titled("one", Some(&"a".repeat(200))))).map(drop)
}
