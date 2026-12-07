//! The programs flume runs: a program bound by a profile that names no
//! way to give it a model, an effort or a mode, and passes no
//! instructions, is taken where its settings give none of them, and
//! refused naming the program, the stage and the layer where they give
//! any, nothing made
//! (flume-runs-every-program-its-terminal-can-start-under-a-profile,
//! flume-refuses-a-launch-that-asks-for-more-than-it-runs).

use super::agent_settings::opened;
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_fakes::FakeAgent;
use flume_seams::*;
use std::sync::Arc;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![Scenario {
        name: "agent programs: over the fakes, a program whose profile names no way to give a model, an effort or a mode and passes no instructions is taken given none, its command passing none, and refused given any of them, naming the program, the stage and the layer, nothing made",
        cites: &["4", "8", "170"],
        run: a_profile_with_no_ways,
    }]
}

/// Settings naming the program `program`.
fn program(program: &str) -> Settings {
    Settings {
        program: Some(program.into()),
        ..Settings::default()
    }
}

fn a_profile_with_no_ways(_: &()) -> Outcome {
    let world = World::new();
    let other = Arc::new(FakeAgent::new(world.terminal.clone()));
    other.take_no_model();
    other.pass_no_instructions();
    world.resolver.bind_agent("other", other.clone());
    let mut one = launch("fix", "one", Some("mend it"));
    one.every_stage = program("other");
    launched(&world.engine.launch(&one))?;
    world.settle(&World::id("fix", "one"));
    let command = opened(&world, &World::identity("fix", "one", "code", 1))?;
    ensure!(
        !command
            .args
            .iter()
            .any(|arg| ["--model", "--effort", "--mode", "--instructions"].contains(&arg.as_str())),
        "the command passes a setting none gave: {:?}",
        command.args
    );
    for (name, settings) in [
        (
            "two",
            Settings {
                model: Some("large".into()),
                ..program("other")
            },
        ),
        (
            "three",
            Settings {
                effort: Some("high".into()),
                ..program("other")
            },
        ),
        (
            "four",
            Settings {
                mode: Some(ModeSetting::Flume(Mode::Edits)),
                ..program("other")
            },
        ),
        (
            "five",
            Settings {
                instructions: Some("be-brief".into()),
                ..program("other")
            },
        ),
    ] {
        let mut given = launch("fix", name, Some("mend it"));
        given.every_stage = settings;
        let reason = refused(&world.engine.launch(&given))?;
        ensure!(
            ["`other`", "`code`", "`launch`"]
                .iter()
                .all(|named| reason.contains(named)),
            "the refusal of {name}: {reason}"
        );
        ensure!(
            world.held(&World::id("fix", name)).is_none(),
            "held state written for {name}"
        );
    }
    ensure_eq!(world.place.log.count("make"), 1, "places made");
    Ok(())
}
