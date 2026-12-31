//! A start through flume's launcher: where an agent's profile does not
//! build started, the core runs its program through the launcher, the
//! host's launcher with `ack launched --` before the program, and where
//! it builds started, through none
//! (flume-runs-every-program-its-terminal-can-start-under-a-profile). The
//! core takes such a start only once the launcher's word names a process,
//! the terminal reads the program running in that process and the agent
//! waiting; until then it stays starting, sent nothing, and a terminal
//! that cannot read the process leaves it so, never failed. A program the
//! terminal reads running in another process than the launcher became, as
//! a person running it again by hand in the pane starts it, is no agent of
//! the start's: it is read begun otherwise, sent no prompt, ended once
//! quiet and its stage started afresh
//! (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).

use super::agent_settings::opened;
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::command::{run_folder, LaunchedWord, LAUNCHED};
use flume_fakes::LAUNCHER;
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "agent launcher: a fix on a fake agent that starts through the launcher opens a command carrying the host's launcher and ack launched --, and one on the fake as a new fake makes it carries no launcher's words",
            cites: &["35"],
            run: the_command_of_a_start_through_the_launcher,
        },
        Scenario {
            name: "agent launcher: a fix on an agent that starts through the launcher, its word naming the process 41 and the terminal reading the program running in 41 and the agent waiting, starts and is sent its prompt",
            cites: &["35"],
            run: the_word_and_its_process_read,
        },
        Scenario {
            name: "agent launcher: a start whose word names the process 41 while the terminal reads nothing running the program stays starting with nothing sent, and starts and is sent its prompt once the terminal reads the program running in 41",
            cites: &["35"],
            run: the_word_alone,
        },
        Scenario {
            name: "agent launcher: a start whose word names the process 41 under a terminal that reads no process stays starting with nothing sent, and no end is read at any settle before the stage's limit",
            cites: &["35"],
            run: a_terminal_that_reads_no_process,
        },
        Scenario {
            name: "agent launcher: a fix's agent started through the launcher in the process 41 took its prompt, and once the terminal reads its program running in 42, the agent quiet, flume ends it and starts code afresh, the start read begun in another process than the one its start's launcher became",
            cites: &["161", "S74"],
            run: s74_amp_started_again_by_hand,
        },
        Scenario {
            name: "agent launcher: a start whose word names the process 41 while the terminal first reads its program running in 42 is sent no prompt and read begun otherwise, naming the process",
            cites: &["161", "S74"],
            run: before_its_prompt,
        },
    ]
}

/// The process the launcher's word names in these scenarios.
pub(crate) const PID: u32 = 41;

/// The fix `name` launched on the fake agent scripted to start through
/// the launcher, its first code start's word naming [`PID`] with nothing
/// differing, the terminal reading its program as `process` where one is
/// given, and settled once: the place and that start's identity.
pub(crate) fn through_the_launcher(
    world: &World,
    name: &str,
    process: Option<ProgramProcess>,
) -> Result<(PlaceId, Identity), String> {
    world.agent.start_through_the_launcher();
    launched(&world.engine.launch(&launch("fix", name, Some("mend it"))))?;
    let id = World::id("fix", name);
    let who = World::identity("fix", name, "code", 1);
    let word = LaunchedWord {
        at: world.host.now(),
        matched: true,
        differed: vec![],
        program: false,
        pid: Some(PID),
        missing: None,
    };
    let path = format!("{}/{LAUNCHED}", run_folder(&world.store.folder(&id), &who));
    world.store.put_file(
        &id,
        &path,
        &serde_json::to_string(&word).map_err(|error| error.to_string())?,
    );
    if let Some(process) = process {
        world.terminal.process_of(&who, process);
    }
    world.settle(&id);
    Ok((id, who))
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

/// The agent-launcher spec's scenario "The word and its process read".
fn the_word_and_its_process_read(_: &()) -> Outcome {
    let world = World::new();
    let (id, who) = through_the_launcher(&world, "one", Some(ProgramProcess::Runs { pid: PID }))?;
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code, its program read in the launcher's process"
    );
    ensure!(
        !world.terminal.sent_to(&who).is_empty(),
        "no prompt was sent"
    );
    ensure!(
        world.terminal.log.count("process") > 0,
        "the terminal was never asked the process"
    );
    Ok(())
}

/// The agent-launcher spec's scenario "The word alone".
fn the_word_alone(_: &()) -> Outcome {
    let world = World::new();
    let (id, who) = through_the_launcher(&world, "one", Some(ProgramProcess::Nothing))?;
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Starting),
        "code, nothing read running its program"
    );
    ensure!(
        world.terminal.sent_to(&who).is_empty(),
        "a prompt was sent to a start nothing was read running"
    );
    world
        .terminal
        .process_of(&who, ProgramProcess::Runs { pid: PID });
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code, its program read in the launcher's process"
    );
    ensure!(
        !world.terminal.sent_to(&who).is_empty(),
        "no prompt was sent"
    );
    Ok(())
}

/// The agent-launcher spec's scenario "A terminal that reads no process".
fn a_terminal_that_reads_no_process(_: &()) -> Outcome {
    let world = World::new();
    let (id, who) = through_the_launcher(&world, "one", None)?;
    // Settled at once, then three times more before the stage's limit.
    for settle in 0..4 {
        if settle > 0 {
            world.host.advance(flume_core::QUIET_LIMIT / 4);
            world.settle(&id);
        }
        ensure_eq!(
            world.stage_state(&id, "code"),
            Some(StageState::Starting),
            format!("code, under a terminal that reads no process, at settle {settle}")
        );
        ensure!(
            world.terminal.sent_to(&who).is_empty(),
            "a prompt was sent to a start whose process was never read"
        );
        let held = world.held(&id).ok_or("no held state")?;
        ensure!(held.ends.is_empty(), "an end was read: {:?}", held.ends);
        ensure!(
            held.stages[0].end.is_none(),
            "the stage's end was read: {:?}",
            held.stages[0].end
        );
    }
    ensure_eq!(
        world.terminal.program_process(&who),
        ProgramProcess::Unknown {
            why: NO_PROCESS.into()
        },
        "the terminal's reading"
    );
    Ok(())
}

/// The words a start read begun in another process gives.
const ANOTHER_PROCESS: &str = "in another process than the one its start's launcher became";

/// The agent-launcher spec's scenario "amp started again by hand", S74
/// over the fakes.
fn s74_amp_started_again_by_hand(_: &()) -> Outcome {
    let world = World::new();
    let (id, first) = through_the_launcher(&world, "one", Some(ProgramProcess::Runs { pid: PID }))?;
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code, its prompt taken in the launcher's process"
    );
    world
        .terminal
        .process_of(&first, ProgramProcess::Runs { pid: PID + 1 });
    world.settle(&id);
    ensure_eq!(
        world.terminal.log.of("close"),
        vec![format!("close {first}")],
        "the agents ended"
    );
    let held = world.held(&id).ok_or("no held state")?;
    let start = held.stages[0].start.clone().ok_or("no start of code")?;
    ensure_eq!(start.n, 2, "code's start, started afresh");
    let status = world.status(&id)?;
    let read: Vec<(u32, String)> = status
        .unsettled
        .iter()
        .map(|read| (read.start, read.unsettled.words()))
        .collect();
    ensure_eq!(
        read,
        vec![(1, ANOTHER_PROCESS.to_string())],
        "the start read begun otherwise"
    );
    Ok(())
}

/// The agent-launcher spec's scenario "Before its prompt".
fn before_its_prompt(_: &()) -> Outcome {
    let world = World::new();
    let who = World::identity("fix", "one", "code", 1);
    // At work, so it is not yet ended.
    world.agent.set_own_work(&who, Reading::Yes);
    let (id, who) =
        through_the_launcher(&world, "one", Some(ProgramProcess::Runs { pid: PID + 1 }))?;
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Starting),
        "code, its program read in another process"
    );
    ensure!(
        world.terminal.sent_to(&who).is_empty(),
        "a prompt was sent to a program in another process than the launcher became"
    );
    let status = world.status(&id)?;
    ensure_eq!(
        status.agent.map(|agent| agent.started),
        Some(Reading::No),
        "started"
    );
    ensure_eq!(
        status
            .unsettled
            .iter()
            .map(|read| (read.stage.as_str(), read.start, read.unsettled.clone()))
            .collect::<Vec<_>>(),
        vec![(
            "code",
            1,
            Unsettled {
                process: true,
                ..Unsettled::default()
            }
        )],
        "the start read begun otherwise"
    );
    ensure!(
        status.unsettled[0]
            .unsettled
            .words()
            .contains("another process"),
        "the words name no process: {}",
        status.unsettled[0].unsettled.words()
    );
    Ok(())
}
