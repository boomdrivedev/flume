//! An agent read from its terminal: where an agent's profile does not
//! build received, asking, own work, ended or last words, the core reads
//! that part from the terminal its start recorded and asks the profile
//! nothing of it; where the profile builds it, the core reads it from the
//! profile alone
//! (flume-runs-every-program-its-terminal-can-start-under-a-profile,
//! the-agent-seam-answers-from-the-programs-own-record-or-says-unknown).

use super::agent_launcher::{through_the_launcher, PID};
use super::place_status::building_every_part;
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Answer, DegradedPart, WaitFor, OWN_WORK_AFTER};
use flume_fakes::FakeAgent;
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "terminal readings: a begun fix's agent whose profile builds asking, holding no asking mark while the terminal reads it asking, reads unknown and not asking, and a message to it is refused with nothing typed",
            cites: &["90", "171"],
            run: a_profile_that_builds_them_reads_no_question,
        },
        Scenario {
            name: "terminal readings: a begun fix's agent that reads asking from its terminal is read asking while the terminal reads it asking, a message to it refused with nothing typed, and read neither once the terminal reads it waiting",
            cites: &["37", "90", "171"],
            run: asking_as_the_terminal_shows_it,
        },
        Scenario {
            name: "terminal readings: a begun fix's agent that reads ended and last words from its terminal, the terminal showing `amp: out of credits` and then reading it stopped with nothing delivered, is reported lost with those last words",
            cites: &["43", "45", "134", "136", "171"],
            run: lost_with_its_screen,
        },
        Scenario {
            name: "terminal readings: such an agent read waiting past the stage's limit with nothing delivered, the terminal showing `nothing to do`, is reported stuck, its stage ended short with those last words",
            cites: &["43", "44", "171"],
            run: stuck_with_its_screen,
        },
        Scenario {
            name: "terminal readings: status asked 90 seconds after a settle read the agent waiting, no settle between, reads its own work running and leaves the place's held state unchanged",
            cites: &["31", "171"],
            run: status_counts_no_settle,
        },
        Scenario {
            name: "terminal readings: a begun fix's agent that reads the five from its terminal, its deliverable committed and the terminal reading it waiting, settled now and 30 seconds later reads its own work running, and is quiet and delivers at the settle 60 seconds later",
            cites: &["31", "91", "171"],
            run: quiet_after_a_minutes_waiting,
        },
        Scenario {
            name: "terminal readings: a wait on a fix's code, its agent reading the five from its terminal and read waiting with its deliverable committed, writes nothing while a caller keeps watch, and while none does its settles record the reading and code delivers at the one a minute after the first, which the wait answers",
            cites: &["31", "171", "225"],
            run: a_wait_records_only_by_its_settles,
        },
        Scenario {
            name: "terminal readings: an agent read waiting at a settle, working at one 30 seconds later, and waiting at those 60, 90 and 120 seconds later delivers at the settle 120 seconds later and at none before it",
            cites: &["31", "171"],
            run: a_reading_between_starts_the_minute_again,
        },
        Scenario {
            name: "terminal readings: a fix's agent read begun in another process than its launcher became, reading the five from its terminal, is read quiet once the terminal reads it stopped, and code is started afresh with no minute's wait",
            cites: &["31", "161", "171"],
            run: a_stopped_agent_runs_no_own_work,
        },
        Scenario {
            name: "terminal readings: a terminal that reads no turn refuses the watched send, and code is reported never begun, its failure naming the terminal's words, nothing typed",
            cites: &["38", "95", "171"],
            run: a_terminal_that_reads_no_turn,
        },
        Scenario {
            name: "terminal readings: a message to a begun fix's agent, waiting and reading received and asking from its terminal, is handed on the turn the terminal saw, sent once by the watched send",
            cites: &["53", "54", "171"],
            run: a_message_handed_on_the_turn,
        },
        Scenario {
            name: "terminal readings: a fix's agent that reads received and asking from its terminal, the terminal answering that it saw the turn its prompt began, is begun after one sending by the watched send and none by a plain send, its prompt received when the terminal answered and its start naming no record",
            cites: &["38", "77", "89", "171"],
            run: the_turn_seen,
        },
        Scenario {
            name: "terminal readings: a prompt whose turn the terminal did not see, the agent read working ten seconds after the sending, is begun at that reading with one sending made",
            cites: &["38", "171"],
            run: the_turn_not_seen_then_read_working,
        },
        Scenario {
            name: "terminal readings: a prompt whose turn the terminal never sees, the agent read waiting throughout, is sent once more 60 seconds after the first, its held input cleared first, and reported never begun with what the terminal shows once 60 seconds pass after the second",
            cites: &["38", "95", "171"],
            run: the_turn_never_seen,
        },
        Scenario {
            name: "terminal readings: a fix over an agent that reads the five from its terminal, its prompt's turn seen, then read asking, then waiting at two settles a minute apart with its deliverable committed, status asked at each settle, delivers with none of the five read of its start from its profile",
            cites: &["93", "171"],
            run: nothing_of_the_five_asked,
        },
        Scenario {
            name: "S73: a fix over an agent that starts through the launcher, reads the five from its terminal and offers no hooks, its program read in the launcher's process 41 and its prompt's turn seen, starts and begins, status naming the nine parts degraded with how each is read, a settle while it works with its commit made leaving code begun and its agent open, and once it is read waiting at two settles a minute apart code delivers and the place is submitted",
            cites: &["35", "38", "171", "S73"],
            run: s73_over_the_fakes,
        },
    ]
}

/// The fix `name` launched with its code agent reading `parts` from its
/// terminal, opened but not yet read waiting, so nothing is sent until the
/// scenario sets its state and settles: its place and its code start's
/// identity.
fn opened_reading(
    world: &World,
    name: &str,
    parts: &[Part],
) -> Result<(PlaceId, Identity), String> {
    world.agent.reads_from_its_terminal(parts);
    world.terminal.comes_up(AgentState::Unknown);
    launched(&world.engine.launch(&launch("fix", name, Some("mend it"))))?;
    Ok((
        World::id("fix", name),
        World::identity("fix", name, "code", 1),
    ))
}

/// The code start of the place `id` as it is held.
fn code_start(world: &World, id: &PlaceId) -> Result<StartHeld, String> {
    world
        .held(id)
        .and_then(|held| held.stages[0].start.clone())
        .ok_or("no start of code".into())
}

/// The fix `name` begun, its code agent then reading the five from its
/// terminal and read working at a settle since, so no settle has read it
/// waiting: its place and its code start's identity.
fn begun_working(world: &World, name: &str) -> Result<(PlaceId, Identity), String> {
    let (id, code) = fix_reading(world, name, &[])?;
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code"
    );
    world
        .agent
        .reads_from_its_terminal(&FakeAgent::FROM_TERMINAL);
    world.terminal.set_state(&code, AgentState::Working);
    world.settle(&id);
    ensure_eq!(
        code_start(world, &id)?.waiting_read,
        None,
        "the settles' reading of the agent waiting, while it works"
    );
    Ok((id, code))
}

/// A fix whose code delivered: its agent ended and the place submitted.
fn delivered(world: &World, what: &str) -> Outcome {
    ensure_eq!(
        world.terminal.log.count("close"),
        1,
        format!("{what}: agents ended")
    );
    ensure_eq!(
        world.queue.log.count("submit"),
        1,
        format!("{what}: submissions")
    );
    Ok(())
}

/// The fix `name` launched with its code agent reading `parts` from its
/// terminal, settled once: its place and its code start's identity.
pub(crate) fn fix_reading(
    world: &World,
    name: &str,
    parts: &[Part],
) -> Result<(PlaceId, Identity), String> {
    world.agent.reads_from_its_terminal(parts);
    launched(&world.engine.launch(&launch("fix", name, Some("mend it"))))?;
    let id = World::id("fix", name);
    world.settle(&id);
    Ok((id, World::identity("fix", name, "code", 1)))
}

/// The reads of the fake agent's log of `operation` for `who`'s start.
pub(crate) fn reads_of(world: &World, operation: &str, who: &Identity) -> Vec<String> {
    world
        .agent
        .log
        .of(operation)
        .into_iter()
        .filter(|line| line.contains(&who.to_string()))
        .collect()
}

pub(crate) fn agent_status(
    world: &World,
    place: &PlaceId,
) -> Result<flume_core::AgentStatus, String> {
    world
        .status(place)?
        .agent
        .ok_or("no agent in status".into())
}

/// The terminal-readings spec's scenario "A profile that builds them
/// reads no question from the terminal".
fn a_profile_that_builds_them_reads_no_question(_: &()) -> Outcome {
    let world = World::new();
    let (id, code) = fix_reading(&world, "one", &[])?;
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code"
    );
    let prompt = world.prompt(&id, &code).ok_or("no prompt")?;
    world.terminal.set_state(&code, AgentState::Asking);
    world.settle(&id);
    let agent = agent_status(&world, &id)?;
    ensure_eq!(agent.state, AgentState::Unknown, "the agent's state");
    ensure_eq!(agent.asking, Reading::No, "the agent's asking");
    let told = world.engine().message(&id, "go on", Some(30));
    ensure!(
        told.refusal().is_some(),
        "a message into a question flume cannot name was taken"
    );
    ensure_eq!(
        world.terminal.sent_to(&code),
        vec![prompt],
        "what was typed into the agent"
    );
    Ok(())
}

/// The terminal-readings spec's scenario "Asking as the terminal shows
/// it".
fn asking_as_the_terminal_shows_it(_: &()) -> Outcome {
    let world = World::new();
    let (id, code) = fix_reading(&world, "one", &[Part::Asking])?;
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code"
    );
    let prompt = world.prompt(&id, &code).ok_or("no prompt")?;
    world.terminal.set_state(&code, AgentState::Asking);
    world.settle(&id);
    let agent = agent_status(&world, &id)?;
    ensure_eq!(agent.state, AgentState::Asking, "the agent's state");
    ensure_eq!(agent.asking, Reading::Yes, "the agent's asking");
    let told = world.engine().message(&id, "go on", Some(30));
    ensure!(
        told.refusal().is_some(),
        "a message to an asking agent was taken"
    );
    ensure_eq!(
        world.terminal.sent_to(&code),
        vec![prompt.clone()],
        "what was typed into the agent"
    );
    world.terminal.set_state(&code, AgentState::Waiting);
    world.settle(&id);
    let agent = agent_status(&world, &id)?;
    ensure_eq!(agent.state, AgentState::Waiting, "the agent's state");
    ensure_eq!(agent.asking, Reading::No, "the agent's asking");
    ensure!(
        reads_of(&world, "asking", &code).is_empty(),
        "the profile was asked whether its agent asks"
    );
    Ok(())
}

/// The terminal-readings spec's scenario "Lost with its screen".
fn lost_with_its_screen(_: &()) -> Outcome {
    let world = World::new();
    let (id, code) = fix_reading(&world, "one", &[Part::Ended, Part::LastWords])?;
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code"
    );
    world.agent.set_last_words(&code, "words of the record");
    world
        .terminal
        .set_screen(&code, Some("amp: out of credits\n\n"));
    world.terminal.set_state(&code, AgentState::Stopped);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Lost),
        "code"
    );
    let end = world.status(&id)?.stages[0].end.clone().ok_or("no end")?;
    ensure_eq!(
        end.last_words.as_deref(),
        Some("amp: out of credits"),
        "the last words the end carries"
    );
    for operation in ["ended", "last_words"] {
        ensure!(
            reads_of(&world, operation, &code).is_empty(),
            "the profile was asked {operation}"
        );
    }
    Ok(())
}

/// The terminal-readings spec's scenario "Stuck with its screen".
fn stuck_with_its_screen(_: &()) -> Outcome {
    let world = World::new();
    let (id, code) = fix_reading(&world, "one", &[Part::Ended, Part::LastWords])?;
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code"
    );
    world.terminal.set_state(&code, AgentState::Waiting);
    world.terminal.set_screen(&code, Some("nothing to do"));
    world.settle(&id);
    world.host.advance(flume_core::QUIET_LIMIT);
    world.settle(&id);
    // Stuck: quiet past its limit with nothing delivered, it ends short
    // in flume's words, its agent not ended.
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::EndedShort),
        "code, quiet past its limit"
    );
    let end = world.status(&id)?.stages[0].end.clone().ok_or("no end")?;
    ensure_eq!(
        end.last_words.as_deref(),
        Some("nothing to do"),
        "the last words the end carries"
    );
    ensure!(
        reads_of(&world, "last_words", &code).is_empty(),
        "the profile was asked its agent's last words"
    );
    Ok(())
}

/// The terminal-readings spec's scenario "Status counts no settle".
fn status_counts_no_settle(_: &()) -> Outcome {
    let world = World::new();
    let (id, code) = begun_working(&world, "one")?;
    world.keep_watch();
    world.commit("fix/one", &["fix.rs"]);
    world.terminal.set_state(&code, AgentState::Waiting);
    world.settle(&id);
    let version = world.store.read(&id).ok_or("no place")?.version;
    world.host.advance(90);
    let agent = agent_status(&world, &id)?;
    ensure_eq!(agent.own_work, Reading::Yes, "its own work, in status");
    ensure_eq!(
        world.store.read(&id).ok_or("no place")?.version,
        version,
        "the place's version after status"
    );
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code"
    );
    Ok(())
}

/// The fix `name` launched for the recipient `ops`, begun, its code agent
/// then reading the five from its terminal, its deliverable committed and
/// the terminal reading it waiting, no settle having read it so: its
/// place and its code start's identity.
fn waiting_for_ops(world: &World, name: &str) -> Result<(PlaceId, Identity), String> {
    let mut given = launch("fix", name, Some("mend it"));
    given.recipients = vec!["ops".into()];
    launched(&world.engine.launch(&given))?;
    let id = World::id("fix", name);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code"
    );
    let code = World::identity("fix", name, "code", 1);
    world
        .agent
        .reads_from_its_terminal(&FakeAgent::FROM_TERMINAL);
    world.commit(&format!("fix/{name}"), &["fix.rs"]);
    world.terminal.set_state(&code, AgentState::Waiting);
    Ok((id, code))
}

/// The terminal-readings spec's scenario "A wait records only by its
/// settles".
fn a_wait_records_only_by_its_settles(_: &()) -> Outcome {
    let watched = World::new();
    let (id, _) = waiting_for_ops(&watched, "one")?;
    watched.keep_watch();
    let version = watched.store.read(&id).ok_or("no place")?.version;
    let answer = watched
        .engine()
        .wait(&id, &WaitFor::Stage("code".into()), "ops", Some(90), false);
    ensure!(
        matches!(answer, Answer::Waited { end: None, .. }),
        "the wait while a caller keeps watch: {answer:?}"
    );
    ensure_eq!(
        (
            watched.store.read(&id).ok_or("no place")?.version,
            code_start(&watched, &id)?.waiting_read
        ),
        (version, None),
        "the place's version and the reading of the agent waiting after the watched wait"
    );

    let world = World::new();
    let (id, _) = waiting_for_ops(&world, "one")?;
    let began = world.host.now();
    let answer = world
        .engine()
        .wait(&id, &WaitFor::Stage("code".into()), "ops", Some(90), false);
    ensure!(
        matches!(answer, Answer::Waited { end: Some(_), .. }),
        "the wait while no caller keeps watch: {answer:?}"
    );
    // Code delivers a minute after the wait's first settle read the agent
    // waiting, so that settle recorded it.
    ensure_eq!(
        world.host.now() - began,
        OWN_WORK_AFTER,
        "how long the wait followed before code delivered"
    );
    delivered(&world, "code, under the wait's settles")
}

/// The terminal-readings spec's scenario "Quiet after a minute's
/// waiting".
fn quiet_after_a_minutes_waiting(_: &()) -> Outcome {
    let world = World::new();
    let (id, code) = begun_working(&world, "one")?;
    world.commit("fix/one", &["fix.rs"]);
    world.terminal.set_state(&code, AgentState::Waiting);
    world.agent.log.clear();
    let at = world.host.now();
    for after in [0, 30] {
        world.host.advance(after);
        world.settle(&id);
        ensure_eq!(
            world.stage_state(&id, "code"),
            Some(StageState::Begun),
            format!("code, {after} seconds after the first settle read it waiting")
        );
        let agent = agent_status(&world, &id)?;
        ensure_eq!(
            agent.own_work,
            Reading::Yes,
            format!("its own work, {after} seconds after")
        );
    }
    ensure_eq!(
        code_start(&world, &id)?.waiting_read,
        Some(WaitingRead {
            since: at,
            at: at + 30
        }),
        "the settles' readings of the agent waiting"
    );
    world.host.advance(OWN_WORK_AFTER - 30);
    world.settle(&id);
    delivered(
        &world,
        "code, a minute after the first settle read it waiting",
    )?;
    for operation in ["own_work", "ended"] {
        ensure!(
            reads_of(&world, operation, &code).is_empty(),
            "the profile was asked {operation}"
        );
    }
    Ok(())
}

/// The terminal-readings spec's scenario "A reading between starts the
/// minute again".
fn a_reading_between_starts_the_minute_again(_: &()) -> Outcome {
    let world = World::new();
    let (id, code) = begun_working(&world, "one")?;
    world.commit("fix/one", &["fix.rs"]);
    for (after, state) in [
        (0, AgentState::Waiting),
        (30, AgentState::Working),
        (30, AgentState::Waiting),
        (30, AgentState::Waiting),
    ] {
        world.host.advance(after);
        world.terminal.set_state(&code, state);
        world.settle(&id);
        ensure_eq!(
            world.stage_state(&id, "code"),
            Some(StageState::Begun),
            format!("code, read {state:?}")
        );
    }
    world.host.advance(30);
    world.settle(&id);
    delivered(&world, "code, at the settle 120 seconds after the first")
}

/// The terminal-readings spec's scenario "A stopped agent runs no own
/// work".
fn a_stopped_agent_runs_no_own_work(_: &()) -> Outcome {
    let world = World::new();
    let (id, first) = through_the_launcher(&world, "one", Some(ProgramProcess::Runs { pid: PID }))?;
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code, its prompt taken in the launcher's process"
    );
    world
        .agent
        .reads_from_its_terminal(&FakeAgent::FROM_TERMINAL);
    world.terminal.set_state(&first, AgentState::Working);
    world
        .terminal
        .process_of(&first, ProgramProcess::Runs { pid: PID + 1 });
    world.settle(&id);
    ensure_eq!(
        code_start(&world, &id)?.n,
        1,
        "code's start, while its agent works"
    );
    world.terminal.set_state(&first, AgentState::Stopped);
    world.settle(&id);
    ensure_eq!(
        code_start(&world, &id)?.n,
        2,
        "code's start, started afresh at once"
    );
    Ok(())
}

/// The terminal-readings spec's scenario "A terminal that reads no turn".
fn a_terminal_that_reads_no_turn(_: &()) -> Outcome {
    let world = World::new();
    let (id, code) = opened_reading(&world, "one", &[Part::Received, Part::Asking])?;
    world.terminal.set_state(&code, AgentState::Waiting);
    world.terminal.watch_as(
        &code,
        SentWatching::Refused {
            reason: NO_TURN.into(),
        },
    );
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::NeverBegun),
        "code"
    );
    let held = world.held(&id).ok_or("no held state")?;
    ensure!(
        held.failures
            .iter()
            .any(|failure| failure.contains(NO_TURN)),
        "no failure names the terminal's words: {:?}",
        held.failures
    );
    ensure!(
        world.terminal.sent_to(&code).is_empty(),
        "something was typed"
    );
    Ok(())
}

/// The terminal-readings spec's scenario "A message handed on the turn".
fn a_message_handed_on_the_turn(_: &()) -> Outcome {
    let world = World::new();
    let (id, code) = fix_reading(&world, "one", &[Part::Received, Part::Asking])?;
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code"
    );
    let watched = world.terminal.log.count("send-watching");
    let told = world.engine().message(&id, "look again", Some(30));
    ensure!(
        told.refusal().is_none(),
        "the message was refused: {:?}",
        told.refusal()
    );
    ensure_eq!(
        world.terminal.log.count("send-watching"),
        watched + 1,
        "watched sends of the message"
    );
    ensure_eq!(world.terminal.log.count("send"), 0, "plain sends");
    ensure_eq!(
        world.terminal.sent_to(&code).last().cloned(),
        Some("look again".to_string()),
        "the words typed"
    );
    Ok(())
}

/// The terminal-readings spec's scenario "The turn seen".
fn the_turn_seen(_: &()) -> Outcome {
    let world = World::new();
    let (id, code) = opened_reading(&world, "one", &[Part::Received, Part::Asking])?;
    world.terminal.set_state(&code, AgentState::Waiting);
    let at = world.host.now();
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code"
    );
    let start = code_start(&world, &id)?;
    ensure_eq!(start.prompt.sendings, vec![at], "the sendings");
    ensure_eq!(start.prompt.received_at, Some(at), "received at");
    ensure_eq!(start.begun_at, Some(at), "begun at");
    ensure_eq!(start.record, None, "the record the start names");
    ensure_eq!(
        world.terminal.log.count("send-watching"),
        1,
        "watched sends"
    );
    ensure_eq!(world.terminal.log.count("send"), 0, "plain sends");
    ensure!(
        reads_of(&world, "received", &code).is_empty(),
        "the profile was asked whether its agent received the prompt"
    );
    Ok(())
}

/// The terminal-readings spec's scenario "The turn not seen, then read
/// working".
fn the_turn_not_seen_then_read_working(_: &()) -> Outcome {
    let world = World::new();
    let (id, code) = opened_reading(&world, "one", &[Part::Received, Part::Asking])?;
    world.terminal.set_state(&code, AgentState::Waiting);
    world.terminal.watch_as(
        &code,
        SentWatching::NotSeen {
            why: "no turn began".into(),
        },
    );
    let at = world.host.now();
    world.terminal.schedule(&code, at + 10, AgentState::Working);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code"
    );
    let start = code_start(&world, &id)?;
    ensure_eq!(start.prompt.sendings, vec![at], "the sendings");
    ensure_eq!(start.begun_at, Some(at + 10), "begun at");
    ensure_eq!(world.terminal.sent_to(&code).len(), 1, "the sendings typed");
    Ok(())
}

/// The terminal-readings spec's scenario "The turn never seen".
fn the_turn_never_seen(_: &()) -> Outcome {
    let world = World::new();
    let (id, code) = opened_reading(&world, "one", &[Part::Received, Part::Asking])?;
    world.terminal.set_state(&code, AgentState::Waiting);
    world.terminal.watch_as(
        &code,
        SentWatching::NotSeen {
            why: "no turn began".into(),
        },
    );
    world.terminal.leaves_next_typed(&code);
    world.terminal.set_screen(&code, Some("amp> "));
    let at = world.host.now();
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::NeverBegun),
        "code"
    );
    let start = code_start(&world, &id)?;
    ensure_eq!(
        start.prompt.sendings,
        vec![at, at + flume_core::RECEIVED_WITHIN],
        "the sendings"
    );
    let prompt = world.prompt(&id, &code).ok_or("no prompt")?;
    ensure_eq!(
        world.terminal.sent_to(&code),
        vec![prompt.clone(), prompt],
        "the sendings typed"
    );
    ensure_eq!(
        world.terminal.typed(&code),
        Some((String::new(), 1)),
        "what is left typed, and how often a send cleared it"
    );
    let end = world.status(&id)?.stages[0].end.clone().ok_or("no end")?;
    ensure_eq!(
        end.screen.as_deref(),
        Some("amp> "),
        "what the terminal shows"
    );
    ensure!(
        world.host.now() >= at + 2 * flume_core::RECEIVED_WITHIN,
        "read never begun before 60 seconds passed after the second sending"
    );
    Ok(())
}

/// The terminal-readings spec's scenario "Nothing of the five asked of a
/// profile that does not build them".
fn nothing_of_the_five_asked(_: &()) -> Outcome {
    let world = World::new();
    let (id, code) = opened_reading(&world, "one", &FakeAgent::FROM_TERMINAL)?;
    world.terminal.set_state(&code, AgentState::Waiting);
    world.settle(&id);
    world.status(&id)?;
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code, its prompt's turn seen"
    );
    world.terminal.set_state(&code, AgentState::Asking);
    world.settle(&id);
    world.status(&id)?;
    world.commit("fix/one", &["fix.rs"]);
    world.terminal.set_state(&code, AgentState::Waiting);
    for after in [0, OWN_WORK_AFTER] {
        world.host.advance(after);
        world.settle(&id);
        if world.held(&id).is_some() {
            world.status(&id)?;
        }
    }
    delivered(&world, "code")?;
    for operation in ["received", "asking", "own_work", "ended", "last_words"] {
        ensure!(
            reads_of(&world, operation, &code).is_empty(),
            "the profile was asked {operation}: {:?}",
            reads_of(&world, operation, &code)
        );
    }
    Ok(())
}

/// The terminal-readings spec's scenario "S73 over the fakes": the common
/// profile's shape, a program read from its launcher and its terminal.
fn s73_over_the_fakes(_: &()) -> Outcome {
    let world = World::new();
    building_every_part(&world);
    world.agent.no_send_back();
    world.agent.no_guard();
    world.agent.no_on_quiet();
    world
        .agent
        .reads_from_its_terminal(&FakeAgent::FROM_TERMINAL);
    let (id, code) = through_the_launcher(&world, "one", Some(ProgramProcess::Runs { pid: PID }))?;
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code, its program read in the launcher's process and its prompt's turn seen"
    );
    ensure_eq!(
        world.terminal.log.count("send-watching"),
        1,
        "watched sends"
    );
    let agent = agent_status(&world, &id)?;
    let nine = [
        Part::Started,
        Part::Received,
        Part::Asking,
        Part::OwnWork,
        Part::Ended,
        Part::LastWords,
        Part::SendBack,
        Part::Guard,
        Part::OnQuiet,
    ];
    ensure_eq!(
        agent.degraded,
        nine.map(|part| DegradedPart {
            part,
            read: part.read().into(),
        })
        .to_vec(),
        "the agent's degraded parts"
    );
    world.commit("fix/one", &["fix.rs"]);
    world.terminal.set_state(&code, AgentState::Working);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code, its agent working in the launcher's process with its commit made"
    );
    ensure_eq!(
        world.terminal.log.count("close"),
        0,
        "agents closed while it works"
    );
    world.terminal.set_state(&code, AgentState::Waiting);
    for after in [0, OWN_WORK_AFTER] {
        world.host.advance(after);
        world.settle(&id);
    }
    delivered(&world, "code")
}
