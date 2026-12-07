//! A start through flume's launcher: where an agent's profile does not
//! build started, the core runs its program through the launcher, the
//! host's launcher with `ack launched --` before the program, and where
//! it builds started, through none
//! (flume-runs-every-program-its-terminal-can-start-under-a-profile).

use super::agent_settings::opened;
use super::world::*;
use crate::{ensure_eq, Outcome, Scenario};
use flume_fakes::LAUNCHER;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![Scenario {
        name: "agent launcher: a fix on a fake agent that starts through the launcher opens a command carrying the host's launcher and ack launched --, and one on the fake as a new fake makes it carries no launcher's words",
        cites: &["35"],
        run: the_command_of_a_start_through_the_launcher,
    }]
}

/// The launcher's words a command carries under the fake host.
fn launchers_words() -> Vec<String> {
    [LAUNCHER, "ack", "launched", "--"]
        .map(String::from)
        .to_vec()
}

/// The agent-launcher spec's scenario "The command of a start through
/// the launcher".
fn the_command_of_a_start_through_the_launcher(_: &()) -> Outcome {
    let world = World::new();
    launched(&world.engine.launch(&launch("fix", "one", Some("mend it"))))?;
    world.settle(&World::id("fix", "one"));
    ensure_eq!(
        opened(&world, &World::identity("fix", "one", "code", 1))?.launcher,
        Vec::<String>::new(),
        "the launcher's words of a start whose profile builds started"
    );
    world.agent.start_through_the_launcher();
    launched(&world.engine.launch(&launch("fix", "two", Some("mend it"))))?;
    world.settle(&World::id("fix", "two"));
    ensure_eq!(
        opened(&world, &World::identity("fix", "two", "code", 1))?.launcher,
        launchers_words(),
        "the launcher's words of a start through the launcher"
    );
    Ok(())
}
