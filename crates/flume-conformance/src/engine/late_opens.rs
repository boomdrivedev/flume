//! Starts whose open the terminal gave no answer: each closes its stage at
//! once and keeps its room until the terminal answers for what the open
//! left, which flume then finds, counts and ends as it ends the agent of a
//! start closed never begun
//! (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one,
//! one-observation-says-whether-a-starts-agent-lives,
//! a-start-holds-room-only-while-its-agent-lives).

use super::command_stages::{command_stage, the_move, update_launch, update_of, MOVE, PARAMS};
use super::statecharts::{session, stops_short};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::Retry;
use flume_seams::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::Duration;

/// The fake terminal's words of an open it gives no answer.
const SILENT: &str = "it gave no answer within 10 seconds";

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "late opens: an open with no answer reads unknown and holds its room",
            cites: &["94", "98", "70", "56"],
            run: an_open_with_no_answer,
        },
        Scenario {
            name: "late opens: an unanswered open is still unknown after flume host comes back",
            cites: &["98", "70", "77"],
            run: flume_host_comes_back,
        },
        Scenario {
            name:
                "late opens: an unanswered start ends once the terminal answers that nothing runs",
            cites: &["98", "70", "94"],
            run: nothing_was_left,
        },
        Scenario {
            name: "late opens: a workspace that comes up late is found and closed",
            cites: &["70", "31", "98"],
            run: a_workspace_that_comes_up_late,
        },
        Scenario {
            name: "late opens: an agent that starts late is counted and stopped once quiet",
            cites: &["70", "31", "98", "39"],
            run: an_agent_that_starts_late,
        },
        Scenario {
            name:
                "late opens: a statechart opens no other try of a stage beside an unanswered start",
            cites: &["30", "77", "98"],
            run: a_statechart_that_goes_back,
        },
        Scenario {
            name: "late opens: no act goes past a start the terminal has not answered for",
            cites: &["49", "51", "31", "98"],
            run: no_act_goes_past_it,
        },
        Scenario {
            name: "late opens: a late agent that refuses its end is asked once a settle",
            cites: &["31", "77"],
            run: a_late_agent_that_refuses_its_end,
        },
        Scenario {
            name: "late opens: a retry ends a late agent only once quiet or forced",
            cites: &["49", "31"],
            run: a_retry_beside_a_late_agent,
        },
        Scenario {
            name: "late opens: an open that ends while a settle reads the place is never read never begun",
            cites: &["98", "70", "49"],
            run: an_open_that_ends_while_a_settle_reads,
        },
        Scenario {
            name: "late opens: a command's late run is ended before another runs",
            cites: &["223", "224", "98"],
            run: a_commands_late_run,
        },
        Scenario {
            name: "late opens: a late agent that never goes quiet is said once and not ended",
            cites: &["43", "31", "70"],
            run: a_late_agent_that_never_goes_quiet,
        },
        Scenario {
            name: "late opens: a terminal that never answers is said once",
            cites: &["43", "98", "70"],
            run: a_terminal_that_never_answers,
        },
        Scenario {
            name: "late opens: an answered start whose watch is lost is said with the forced end, which flume takes",
            cites: &["43", "31", "98"],
            run: an_answered_start_whose_watch_is_lost,
        },
        Scenario {
            name: "late opens: a busy agent beside an unanswered start is said with no command",
            cites: &["43", "49", "98"],
            run: a_busy_agent_beside_an_unanswered_start,
        },
        Scenario {
            name: "late opens: an_open_whose_end_the_store_refused_is_ended_by_a_settle: its agent holds the room, and no second one is opened",
            cites: &["70", "98"],
            run: an_open_whose_end_the_store_refused_is_ended_by_a_settle,
        },
    ]
}

/// The fix `one` launched for the recipient `ops`, its code's open left
/// unanswered; its place and its code's first start.
fn unanswered_fix(world: &World) -> (PlaceId, Identity) {
    world.terminal.leave_next_unanswered(SILENT);
    let mut one = launch("fix", "one", Some("x"));
    one.recipients = vec!["ops".into()];
    world.engine.launch(&one);
    (
        World::id("fix", "one"),
        World::identity("fix", "one", "code", 1),
    )
}

/// The fix `two`, launched where the host has room for one agent, which
/// `one` holds.
fn second_fix(world: &World) -> Result<PlaceId, String> {
    launched(&world.engine().launch(&launch("fix", "two", Some("y"))))?;
    Ok(World::id("fix", "two"))
}

/// Settles every place of the host `n` times, a minute apart.
fn settles_all(world: &World, n: usize) {
    for _ in 0..n {
        world.host.advance(60);
        world.engine().settle(None);
    }
}

/// The start of the place's stage `stage` as held.
fn start_of(world: &World, id: &PlaceId, stage: &str) -> Result<StartHeld, String> {
    world
        .held(id)
        .and_then(|held| {
            held.stages
                .into_iter()
                .find(|held| held.name == stage)
                .and_then(|held| held.start)
        })
        .ok_or_else(|| format!("{id}'s {stage} holds no start"))
}

/// The observation behind the host's count of the start under `identity`;
/// none where the count holds no such start.
fn counted(world: &World, identity: &Identity) -> Result<Option<Observation>, String> {
    match world.engine().status(None) {
        flume_core::Answer::Status { host, .. } => Ok(host
            .holding
            .into_iter()
            .find(|start| start.identity == identity.to_string())
            .map(|start| start.observation)),
        other => Err(format!("status answered {other:?}")),
    }
}

/// How many opens of the stage's sessions under `stage` the terminal's log
/// holds.
fn opens_of(world: &World, stage: &str) -> usize {
    world
        .terminal
        .log
        .of("open")
        .iter()
        .filter(|line| line.contains(stage))
        .count()
}

/// The unanswered start holds its room, unknown in the terminal's words,
/// its stage never begun.
fn still_unknown(world: &World, id: &PlaceId, code: &Identity, at: &str) -> Outcome {
    let observation = counted(world, code)?;
    ensure!(
        matches!(&observation, Some(Observation::Unknown { why }) if why.contains(SILENT)),
        "the host's count {at} gives {code} as {observation:?}"
    );
    ensure_eq!(
        (world.stage_state(id, "code"), world.queue_running()),
        (Some(StageState::NeverBegun), 1),
        format!("the first fix's code and the agents running {at}")
    );
    Ok(())
}

fn an_open_with_no_answer(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_bound(Some(1));
    let (one, code) = unanswered_fix(&world);
    let two = second_fix(&world)?;
    settles_all(&world, 3);
    still_unknown(&world, &one, &code, "after three settles")?;
    let end = world
        .held(&one)
        .and_then(|held| held.stages[0].end.clone())
        .and_then(|end| end.words)
        .unwrap_or_default();
    ensure!(
        end.contains("did not answer") && end.contains(SILENT) && !end.contains("refused"),
        "the stage's end says: {end}"
    );
    let agent = world.status(&one)?.agent.ok_or("status gives no agent")?;
    ensure!(
        matches!(&agent.observation, Observation::Unknown { why } if why.contains(SILENT)),
        "status gives the agent {:?}",
        agent.observation
    );
    ensure_eq!(
        world.stage_state(&two, "code"),
        Some(StageState::WaitingForRoom),
        "the second fix's code"
    );
    Ok(())
}

fn an_open_whose_end_the_store_refused_is_ended_by_a_settle(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_bound(Some(1));
    // The terminal opens the agent, and the drive's store takes no end of an
    // act from then on.
    let drive = world.drive.clone();
    world.terminal.before_next_open(move || {
        drive.refuse_holding("v10.ExternalCallFinished", Some("the store is shut"));
    });
    world.engine().launch(&launch("fix", "one", Some("x")));
    let (one, code) = (
        World::id("fix", "one"),
        World::identity("fix", "one", "code", 1),
    );
    world.settle(&one);
    ensure_eq!(
        counted(&world, &code)?,
        Some(Observation::ComingUp),
        "the start while the store refuses its end"
    );
    // One settle writes it, with no start of flume host between. The agent
    // works, so nothing ends it.
    world.terminal.set_state(&code, AgentState::Working);
    world.drive.refuse_holding("v10.ExternalCallFinished", None);
    world.settle(&one);
    ensure!(
        start_of(&world, &one, "code")?.opening.is_none(),
        "the start still reads opening"
    );
    ensure_eq!(
        world.stage_state(&one, "code"),
        Some(StageState::NeverBegun),
        "the stage"
    );
    ensure!(
        counted(&world, &code)?.is_some(),
        "the agent that may live holds no room"
    );
    world
        .engine()
        .retry(&one, Retry::Stage("code".into()), None, false);
    ensure_eq!(opens_of(&world, "code"), 1, "agents opened");
    Ok(())
}

/// An open writes what names its agent to the computer's own store and its end
/// to the drive's, and a settle that reads the place meanwhile finds the one
/// and the other alike, whichever of its reads the open ends at.
fn an_open_that_ends_while_a_settle_reads(_: &()) -> Outcome {
    for own in [true, false] {
        for at in 1.. {
            ensure!(at < 1000, "a settle never stops reading the place");
            if !an_open_that_ends_at_a_read(own, at)? {
                ensure!(at > 1, "a settle reads the place");
                break;
            }
        }
    }
    Ok(())
}

/// Has the open of a fix's agent end at the read `at` that a settle makes of
/// the place, in the computer's `own` store or in the drive's. Whether the
/// settle came to that read.
fn an_open_that_ends_at_a_read(own: bool, at: usize) -> Result<bool, String> {
    let world = World::new();
    let one = World::id("fix", "one");
    let (opens, opening) = mpsc::channel();
    let (go_on, goes_on) = mpsc::channel::<()>();
    let (ended, ends) = mpsc::channel();
    world.terminal.before_next_open(move || {
        let _ = opens.send(());
        let _ = goes_on.recv_timeout(Duration::from_secs(20));
    });
    let settled = Arc::new(AtomicBool::new(false));
    let came = Arc::new(AtomicBool::new(false));
    let came = std::thread::scope(|scope| {
        let engine = world.engine();
        scope.spawn(move || {
            engine.launch(&launch("fix", "one", Some("x")));
            let _ = ended.send(());
        });
        let _ = opening.recv();
        let mut reads = 0;
        let (over, lets_go, comes) = (settled.clone(), go_on.clone(), came.clone());
        let read = move || {
            if over.load(Ordering::SeqCst) {
                return true;
            }
            reads += 1;
            if reads == at {
                comes.store(true, Ordering::SeqCst);
                let _ = lets_go.send(());
                // A read inside a write of the settle's own holds the open's
                // write back, so the open ends after it.
                let _ = ends.recv_timeout(Duration::from_millis(200));
            }
            reads == at
        };
        match own {
            true => world.drives.host().after_each_records(read),
            false => world.drive.after_each_events(read),
        }
        world.settle(&one);
        settled.store(true, Ordering::SeqCst);
        let _ = go_on.send(());
        came.load(Ordering::SeqCst)
    });
    let state = world.stage_state(&one, "code");
    ensure!(
        state != Some(StageState::NeverBegun),
        "the open ended at the read {at} of the {}, and the stage reads {state:?}",
        if own {
            "computer's own store"
        } else {
            "drive's store"
        }
    );
    ensure_eq!(opens_of(&world, "code"), 1, "agents opened");
    Ok(came)
}

fn flume_host_comes_back(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_bound(Some(1));
    let (one, code) = unanswered_fix(&world);
    world.restart();
    still_unknown(&world, &one, &code, "at the host's start")?;
    world.terminal.came_up(&code, AgentState::Working);
    world.settle(&one);
    let observation = counted(&world, &code)?;
    ensure!(
        matches!(observation, Some(Observation::Lives { .. })),
        "the late agent, under the same start, reads {observation:?}"
    );
    ensure_eq!(start_of(&world, &one, "code")?.identity, code, "the start");
    Ok(())
}

fn nothing_was_left(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_bound(Some(1));
    let (one, code) = unanswered_fix(&world);
    let two = second_fix(&world)?;
    settles_all(&world, 3);
    still_unknown(&world, &one, &code, "while the terminal does not answer")?;
    world.terminal.left_nothing(&code);
    settles_all(&world, 1);
    ensure_eq!(
        start_of(&world, &one, "code")?
            .observed
            .map(|observed| observed.observation),
        Some(Observation::Exited { exit: Exit::Gone }),
        "the start's exit once the terminal answered"
    );
    settles_all(&world, 1);
    ensure!(
        world
            .stage_state(&two, "code")
            .is_some_and(StageState::running),
        "the second fix's code once the room is free: {:?}",
        world.stage_state(&two, "code")
    );
    ensure_eq!(
        (
            world.stage_state(&one, "code"),
            opens_of(&world, "fix--one")
        ),
        (Some(StageState::NeverBegun), 1),
        "the first fix's code, and its opens"
    );
    let on = world
        .status(&one)?
        .waiting_on
        .ok_or("the first fix waits on nothing")?;
    ensure_eq!(on.stage.as_deref(), Some("code"), "the stage it waits on");
    Ok(())
}

fn a_workspace_that_comes_up_late(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_bound(Some(1));
    let (one, code) = unanswered_fix(&world);
    let two = second_fix(&world)?;
    settles_all(&world, 1);
    world.terminal.left_no_program(&code);
    world.terminal.log.clear();
    settles_all(&world, 1);
    ensure_eq!(
        world.terminal.log.of("close"),
        vec![format!("close {code}")],
        "what the settle after it came up closed"
    );
    settles_all(&world, 1);
    ensure!(
        start_of(&world, &one, "code")?.exited(),
        "the first fix's start is not exited"
    );
    ensure!(
        world
            .stage_state(&two, "code")
            .is_some_and(StageState::running),
        "the second fix's code: {:?}",
        world.stage_state(&two, "code")
    );
    Ok(())
}

fn an_agent_that_starts_late(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    let (one, code) = unanswered_fix(&world);
    world.terminal.came_up(&code, AgentState::Working);
    world.agent.set_started(&code, Reading::Yes);
    for at in ["the first settle", "the second settle"] {
        settles_all(&world, 1);
        let observation = counted(&world, &code)?;
        ensure!(
            matches!(
                observation,
                Some(Observation::Lives {
                    doing: Some(Doing::Working),
                    ..
                })
            ),
            "the late agent at {at}: {observation:?}"
        );
        ensure_eq!(world.queue_running(), 1, "the agents running");
        ensure_eq!(world.terminal.log.count("close"), 0, "the agents closed");
    }
    world.terminal.set_state(&code, AgentState::Waiting);
    settles_all(&world, 1);
    ensure_eq!(
        world.terminal.log.of("close"),
        vec![format!("close {code}")],
        "the agents closed once it waits"
    );
    ensure_eq!(
        (
            world.stage_state(&one, "code"),
            world.terminal.sent_to(&code).len()
        ),
        (Some(StageState::NeverBegun), 0),
        "the stage, and what was sent to its late agent"
    );
    settles_all(&world, 40);
    ensure_eq!(outlives(&world, &one)?.len(), 0, "the outlives ends");
    Ok(())
}

/// One region `main` whose one stage `work`, of two sessions, goes back to
/// itself when a session finds work, bumping a counter so the engine takes
/// the move.
const AGAIN: &str = r#"[kinds.again]
title = "Work, again"

[kinds.again.regions.main]
initial = "work"

[kinds.again.regions.main.states.work]
machine = "stage"
transitions = [
  { when = { final = "passed" }, to = "passed" },
  { when = { final = "sent-back" }, to = "work", bump = "worked-again" },
]

[kinds.again.regions.main.states.passed]
final = true
"#;

fn a_statechart_that_goes_back(_: &()) -> Outcome {
    let world = World::new();
    let mut work = chart_stage(listed(2), Deliverable::Commits, "Work.");
    work.on_fail = Some("work".into());
    work.send_back_limit = Some(3);
    world.kinds.set_kinds(
        REPOSITORY,
        vec![chart_kind("again", AGAIN, vec![("main.work", work)])],
    );
    let id = World::id("again", "a");
    let first = World::identity("again", "a", "main.work#1/1", 1);
    // The first session's open goes unanswered: the second of the same
    // entry waits for its exit.
    world.terminal.leave_next_unanswered(SILENT);
    world.engine.launch(&launch("again", "a", None));
    settles_all(&world, 3);
    ensure_eq!(
        (
            session(&world, &id, "main.work#1/1"),
            opens_of(&world, "main.work")
        ),
        (Some((StageState::NeverBegun, true)), 1),
        "the first session, and the stage's opens while it is unknown"
    );
    world.terminal.came_up(&first, AgentState::Working);
    settles_all(&world, 3);
    ensure_eq!(
        opens_of(&world, "main.work"),
        1,
        "the stage's opens while the late agent lives"
    );
    world.terminal.set_state(&first, AgentState::Waiting);
    settles_all(&world, 2);
    ensure_eq!(
        (
            session(&world, &id, "main.work#1/1"),
            session(&world, &id, "main.work#1/2"),
            opens_of(&world, "main.work")
        ),
        (
            Some((StageState::NeverBegun, false)),
            Some((StageState::Begun, true)),
            2
        ),
        "both sessions, and the stage's opens, after the late agent's exit"
    );
    // The stage goes back to itself beside a second unanswered start: the
    // first session's retry goes unanswered, and the second finds work.
    world.terminal.leave_next_unanswered(SILENT);
    world
        .engine()
        .retry(&id, Retry::Stage("main.work#1/1".into()), None, false);
    let again = World::identity("again", "a", "main.work#1/1", 2);
    stops_short(
        &world,
        ("again", "a"),
        "main.work#1/2",
        "The parser drops a comment.",
        StopKind::FoundWork,
    )?;
    settles_all(&world, 4);
    ensure!(
        session(&world, &id, "main.work#2/1").is_some(),
        "the stage did not go back to itself"
    );
    ensure_eq!(
        opens_of(&world, "main.work#2"),
        0,
        "the opens of the stage's second entry beside the unanswered start"
    );
    world.terminal.came_up(&again, AgentState::Working);
    settles_all(&world, 3);
    ensure_eq!(
        opens_of(&world, "main.work#2"),
        0,
        "the opens of the second entry while the late agent lives"
    );
    world.terminal.set_state(&again, AgentState::Waiting);
    settles_all(&world, 2);
    ensure!(
        opens_of(&world, "main.work#2") > 0,
        "the second entry opened nothing after the late agent's exit"
    );
    Ok(())
}

fn no_act_goes_past_it(_: &()) -> Outcome {
    let world = World::new();
    let (one, code) = unanswered_fix(&world);
    settles_all(&world, 1);
    let held = world.held(&one);
    let opened = world.terminal.log.count("open");
    let retry = |force| world.engine().retry(&one, Retry::Current, None, force);
    for (act, answer) in [
        ("a retry", retry(false)),
        ("a forced retry", retry(true)),
        ("a stop", world.engine().stop(&one, false)),
        ("a forced stop", world.engine().stop(&one, true)),
        ("a drop", world.engine().drop_place(&one, false)),
        ("a forced drop", world.engine().drop_place(&one, true)),
    ] {
        refused_naming(act, &answer, &code)?;
        ensure!(world.held(&one) == held, "{act} changed the held state");
    }
    ensure_eq!(world.terminal.log.count("open"), opened, "agents opened");
    // A kind that lands nothing is the one that takes a done.
    world
        .kinds
        .set_kinds(REPOSITORY, vec![research_that_hibernates()]);
    world.terminal.leave_next_unanswered(SILENT);
    world.engine().launch(&launch("research", "r", Some("x")));
    let research = World::id("research", "r");
    let talk = World::identity("research", "r", "talk", 1);
    settles_all(&world, 1);
    let held = world.held(&research);
    for force in [false, true] {
        refused_naming("a done", &world.engine().done(&research, force), &talk)?;
        ensure!(
            world.held(&research) == held,
            "a done changed the held state"
        );
    }
    world.terminal.left_nothing(&code);
    let answer = retry(false);
    ensure!(
        answer.refusal().is_none(),
        "the retry once the terminal answered was refused: {answer:?}"
    );
    let start = start_of(&world, &one, "code")?;
    ensure!(
        start.n == 2 && !start.exited(),
        "the stage's start after the retry: {start:?}"
    );
    Ok(())
}

/// `answer`, of `act`, is a refusal naming the start `identity` and that
/// the terminal did not answer.
fn refused_naming(act: &str, answer: &flume_core::Answer, identity: &Identity) -> Outcome {
    let refusal = refused(answer).map_err(|why| format!("{act} was taken: {why}"))?;
    ensure!(
        refusal.contains(&identity.to_string())
            && refusal.contains("did not answer")
            && refusal.contains(SILENT),
        "{act}'s refusal: {refusal}"
    );
    Ok(())
}

fn a_retry_beside_a_late_agent(_: &()) -> Outcome {
    let world = World::new();
    let (one, code) = unanswered_fix(&world);
    world.terminal.came_up(&code, AgentState::Working);
    let answer = world.engine().retry(&one, Retry::Current, None, false);
    let refusal = refused(&answer)?;
    ensure!(
        refusal.contains(&code.to_string()),
        "the refusal names not the agent: {refusal}"
    );
    ensure_eq!(world.terminal.log.count("close"), 0, "the agents closed");
    world.terminal.log.clear();
    let answer = world.engine().retry(&one, Retry::Current, None, true);
    ensure!(
        answer.refusal().is_none(),
        "the forced retry was refused: {answer:?}"
    );
    let calls = world.terminal.log.calls();
    let second = World::identity("fix", "one", "code", 2);
    let closed = calls
        .iter()
        .position(|call| *call == format!("close {code}"));
    let opened = calls
        .iter()
        .position(|call| call.starts_with(&format!("open {second} ")));
    ensure!(
        closed.is_some() && opened.is_some() && closed < opened,
        "the late agent was not closed before the second start opened: {calls:?}"
    );
    Ok(())
}

/// update@1 whose move's failure goes back to the move, bumping a counter
/// so the engine takes it.
const MOVE_AGAIN: &str = r#"[kinds.update]
title = "An update's move, again when it fails"
lands = true

[kinds.update.regions.main]
initial = "move"

[kinds.update.regions.main.states.move]
machine = "command"
transitions = [
  { when = { final = "passed" }, to = "passed" },
  { when = { final = "failed" }, to = "move", bump = "moved-again" },
]

[kinds.update.regions.main.states.fix]
machine = "stage"
transitions = [{ when = { final = "passed" }, to = "passed" }]

[kinds.update.regions.main.states.passed]
final = true
"#;

fn a_commands_late_run(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(
        REPOSITORY,
        vec![update_of(
            MOVE_AGAIN,
            command_stage(
                CommandProgram::Repository(MOVE.into()),
                &["--level", "{{params}}"],
                Some(3),
            ),
        )],
    );
    world.terminal.leave_next_unanswered(SILENT);
    world.engine.launch(&update_launch("a", Some(PARAMS)));
    let id = World::id("update", "a");
    let first = World::identity("update", "a", "main.move#1/1", 1);
    settles_all(&world, 4);
    let run = the_move(&world, "a", 1)?;
    let words = run.end.and_then(|end| end.words).unwrap_or_default();
    ensure_eq!(run.state, StageState::Failed, "the first run's stage");
    ensure!(
        words.contains("did not answer") && words.contains(SILENT),
        "the failure's words: {words}"
    );
    ensure_eq!(world.queue_running(), 0, "the agents running");
    ensure_eq!(
        world.terminal.log.count("run"),
        1,
        "the runs while the first is unread"
    );
    world.terminal.came_up(&first, AgentState::Working);
    world.terminal.log.clear();
    settles_all(&world, 3);
    let calls = world.terminal.log.calls();
    let second = World::identity("update", "a", "main.move#2/1", 1);
    let closed = calls
        .iter()
        .position(|call| *call == format!("close {first}"));
    let ran = calls
        .iter()
        .position(|call| call.starts_with(&format!("run {second}")));
    ensure!(
        closed.is_some() && ran.is_some() && closed < ran,
        "the late run was not closed before the second ran: {calls:?}"
    );
    ensure!(
        start_of(&world, &id, "main.move#1/1")?.exited(),
        "the late run's start is not exited"
    );
    Ok(())
}

/// The place's ends of an agent that outlives its start.
fn outlives(world: &World, id: &PlaceId) -> Result<Vec<String>, String> {
    Ok(world
        .status(id)?
        .ends
        .iter()
        .filter(|end| matches!(end.end.of, EndOf::Outlives { .. }))
        .map(|end| end.end.of.end_key().to_string())
        .collect())
}

/// The notices `ops` was given of an agent that outlives its start.
fn outlives_notices(world: &World) -> Vec<String> {
    let owing = world.owing();
    owing
        .in_order()
        .filter(|delivery| delivery.message.contains("[outlives/"))
        .flat_map(|delivery| {
            delivery
                .handovers
                .iter()
                .filter(|handover| {
                    handover.recipient == "ops" && handover.by == DeliveredBy::Notice
                })
                .map(|_| delivery.message.clone())
        })
        .collect()
}

/// Settles `one` every five minutes for an hour: no notice of its start
/// short of the 30-minute limit, and the one past it.
fn said_once(world: &World, one: &PlaceId) -> Result<String, String> {
    world.settle(one);
    for five in 1..=12 {
        world.reads("ops");
        world.host.advance(5 * 60);
        world.settle(one);
        let said = outlives_notices(world).len();
        ensure_eq!(
            said,
            usize::from(five >= 6),
            format!("the notices to ops {} minutes on", five * 5)
        );
    }
    ensure_eq!(
        outlives(world, one)?,
        vec!["outlives/code/1".to_string()],
        "the place's ends of it"
    );
    ensure_eq!(world.terminal.log.count("close"), 0, "the agents closed");
    ensure_eq!(world.queue_running(), 1, "the agents running");
    Ok(outlives_notices(world).remove(0))
}

fn a_late_agent_that_refuses_its_end(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    let (one, code) = unanswered_fix(&world);
    world.terminal.came_up(&code, AgentState::Working);
    world.agent.set_started(&code, Reading::Yes);
    settles_all(&world, 1);
    world.terminal.refuse_close(&code);
    world.terminal.set_state(&code, AgentState::Waiting);
    for settles in 1..=2 {
        world.settle(&one);
        ensure_eq!(
            world.terminal.log.count("close"),
            settles,
            "the closes asked"
        );
    }
    Ok(())
}

fn a_late_agent_that_never_goes_quiet(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    let (one, code) = unanswered_fix(&world);
    world.terminal.came_up(&code, AgentState::Working);
    let notice = said_once(&world, &one)?;
    ensure!(
        notice.contains(&code.to_string())
            && notice.contains("holds room")
            && notice.contains("[outlives/code/1]")
            && notice.contains("flume stop fix--one --force"),
        "the notice: {notice}"
    );
    Ok(())
}

fn a_terminal_that_never_answers(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    let (one, code) = unanswered_fix(&world);
    let notice = said_once(&world, &one)?;
    ensure!(
        notice.contains("the terminal has not answered whether")
            && notice.contains(&code.to_string())
            && notice.contains("holds its room")
            && notice.contains("There is nothing to run")
            && notice.contains("[outlives/code/1]; read: flume ")
            && !notice.contains("--force"),
        "the notice: {notice}"
    );
    refused_naming("a forced stop", &world.engine().stop(&one, true), &code)
}

fn an_answered_start_whose_watch_is_lost(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    let one = World::id("fix", "one");
    let code = World::identity("fix", "one", "code", 1);
    world.agent.receives_at(&code, None);
    let mut fix = launch("fix", "one", Some("x"));
    fix.recipients = vec!["ops".into()];
    launched(&world.engine.launch(&fix))?;
    // It works once its prompt's second sending is typed, so its stage
    // closes never begun while it works.
    world
        .terminal
        .schedule(&code, world.host.now() + 61, AgentState::Working);
    settles_all(&world, 3);
    ensure_eq!(
        world.stage_state(&one, "code"),
        Some(StageState::NeverBegun),
        "the fix's code"
    );
    world.terminal.lose(&code);
    settles_all(&world, 40);
    let start = start_of(&world, &one, "code")?;
    ensure!(
        start.unanswered.is_none()
            && matches!(
                start
                    .observed
                    .as_ref()
                    .map(|observed| &observed.observation),
                Some(Observation::Unknown { .. })
            ),
        "the start's open was not answered, or its watch is not lost: {start:?}"
    );
    let notices = outlives_notices(&world);
    ensure!(
        notices.len() == 1
            && notices[0].contains("flume stop fix--one --force")
            && !notices[0].contains("There is nothing to run"),
        "the notices: {notices:?}"
    );
    let answer = world.engine().stop(&one, true);
    ensure!(
        answer.refusal().is_none(),
        "the forced stop that the notice names was refused: {answer:?}"
    );
    ensure_eq!(
        world.terminal.log.of("close"),
        vec![format!("close {code}")],
        "the agents closed"
    );
    Ok(())
}

fn a_busy_agent_beside_an_unanswered_start(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    world.kinds.set_kinds(
        REPOSITORY,
        vec![chart_kind(
            "again",
            AGAIN,
            vec![(
                "main.work",
                chart_stage(listed(2), Deliverable::Commits, "Work."),
            )],
        )],
    );
    let id = World::id("again", "a");
    let busy = World::identity("again", "a", "main.work#1/1", 1);
    let unanswered = World::identity("again", "a", "main.work#1/2", 1);
    // The first session's agent never takes its prompt, and works once the
    // second sending of it is typed; the second's open, the one after the
    // first's, goes unanswered.
    let (terminal, first) = (world.terminal.clone(), busy.clone());
    let works_at = world.host.now() + 61;
    world.terminal.before_next_open(move || {
        let second = terminal.clone();
        terminal.before_next_open(move || {
            second.schedule(&first, works_at, AgentState::Working);
            second.leave_next_unanswered(SILENT);
        });
    });
    world.agent.receives_at(&busy, None);
    let mut again = launch("again", "a", None);
    again.recipients = vec!["ops".into()];
    launched(&world.engine.launch(&again))?;
    world.settle(&id);
    ensure_eq!(opens_of(&world, "main.work"), 2, "the sessions opened");
    settles_all(&world, 45);
    ensure_eq!(
        (
            session(&world, &id, "main.work#1/1"),
            session(&world, &id, "main.work#1/2")
        ),
        (
            Some((StageState::NeverBegun, true)),
            Some((StageState::NeverBegun, true))
        ),
        "both sessions"
    );
    let notices = outlives_notices(&world);
    let of_busy: Vec<&String> = notices
        .iter()
        .filter(|notice| notice.contains("[outlives/main.work#1/1/1]"))
        .collect();
    ensure!(
        of_busy.len() == 1
            && of_busy[0].contains("it is not quiet")
            && of_busy[0].contains("There is nothing to run")
            && of_busy[0].contains(&unanswered.to_string())
            && !of_busy[0].contains("--force"),
        "the notices of the busy session: {notices:?}"
    );
    refused_naming(
        "a forced stop",
        &world.engine().stop(&id, true),
        &unanswered,
    )?;
    let retry = Retry::Stage("main.work#1/1".into());
    refused_naming(
        "a forced retry",
        &world.engine().retry(&id, retry, None, true),
        &unanswered,
    )
}
