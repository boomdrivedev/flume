//! The one observation of a start's agent: whether it lives, from the
//! watch its terminal arms on its exit; what it does and said while it
//! lives; what reads it, the room count, a stop, a message and each step
//! of a settle among them; and flume's record of it as a cache that the
//! observation overrides
//! (one-observation-says-whether-a-starts-agent-lives,
//! an-agent-lives-until-its-machine-sends-its-exit,
//! flumes-record-of-an-agent-follows-what-it-reads-of-the-agent-now).

use super::settling::{deliver_fix, fix_begun};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{AgentStatus, Answer};
use flume_fakes::{Plan, FAKE_LOST};
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "observations: an agent lives until its exit is heard",
            cites: &["96", "98", "56", "45"],
            run: an_agent_lives_until_its_exit_is_heard,
        },
        Scenario {
            name: "observations: an opening that ends with no agent named is never opened",
            cites: &["94", "98", "70", "56"],
            run: an_opening_that_ends_with_no_agent_named,
        },
        Scenario {
            name: "observations: a start whose watch has no sender is never renewed past its limit",
            cites: &["98", "56", "39"],
            run: a_watch_with_no_sender_past_its_limit,
        },
        Scenario {
            name: "observations: a pane read stopped before the exit is heard is not quiet",
            cites: &["96", "98", "31", "45"],
            run: a_pane_read_stopped_before_its_exit,
        },
        Scenario {
            name: "observations: a delivered start holds room until its exit is heard",
            cites: &["70", "98", "39"],
            run: a_delivered_start_holds_room_until_its_exit,
        },
        Scenario {
            name: "observations: a stop of a place whose agent exited closes nothing",
            cites: &["51", "97", "98"],
            run: a_stop_of_a_place_whose_agent_exited,
        },
        Scenario {
            name: "observations: a message to an agent that exited waits for the next session",
            cites: &["53", "95", "98"],
            run: a_message_to_an_agent_that_exited,
        },
        Scenario {
            name: "observations: status gives an exit before a settle writes it",
            cites: &["56", "98", "45"],
            run: status_gives_an_exit_before_a_settle_writes_it,
        },
        Scenario {
            name: "observations: a kept-open start whose agent exits is let go",
            cites: &["42", "130", "70", "98"],
            run: a_kept_open_start_whose_agent_exits,
        },
        Scenario {
            name: "observations: a watch out of reach holds room and is said once",
            cites: &["70", "98", "56"],
            run: a_watch_out_of_reach_holds_room,
        },
        Scenario {
            name: "observations: each start arms one watch",
            cites: &["98", "77"],
            run: each_start_arms_one_watch,
        },
        Scenario {
            name: "observations: a process left with the secret keeps no start living",
            cites: &["70", "45", "98"],
            run: a_process_left_with_the_secret,
        },
        Scenario {
            name: "observations: a start that said it started and exits closes never begun",
            cites: &["98", "70", "56"],
            run: a_started_start_whose_agent_exits,
        },
        Scenario {
            name: "observations: a begun start whose agent exits with its deliverable closes delivered",
            cites: &["70", "98", "39"],
            run: a_begun_start_exits_with_its_deliverable,
        },
        Scenario {
            name: "observations: a copy the terminal brought back is ended before the next start",
            cites: &["77", "70"],
            run: a_copy_brought_back_is_ended_before_the_next_start,
        },
        Scenario {
            name: "observations: a copy the terminal brought back that works holds the next start",
            cites: &["77", "70", "31"],
            run: a_copy_brought_back_that_works_holds_the_next_start,
        },
        Scenario {
            name: "observations: a copy flume cannot read holds the next start",
            cites: &["77", "70", "31"],
            run: a_copy_brought_back_unread_holds_the_next_start,
        },
        Scenario {
            name: "observations: a terminal that holds no agent holds no next start",
            cites: &["77", "70", "32"],
            run: a_terminal_that_holds_none_holds_no_next_start,
        },
        Scenario {
            name: "observations: a never-begun start's agent is stopped once it is quiet",
            cites: &["70", "31", "98"],
            run: a_never_begun_agent_is_stopped_once_quiet,
        },
        Scenario {
            name: "observations: a never-begun start's agent that is not quiet is reported once",
            cites: &["70", "31", "98", "56"],
            run: a_never_begun_agent_that_works_is_reported_once,
        },
        Scenario {
            name: "observations: a status reads each start's observation once",
            cites: &["56", "70", "98"],
            run: a_status_reads_each_start_once,
        },
        Scenario {
            name: "observations: a never-begun start whose exit is heard never goes on as begun",
            cites: &["98", "70", "39"],
            run: a_never_begun_start_whose_exit_is_heard,
        },
        Scenario {
            name: "observations: a lost stage observes its own agent, never the bare one in its pane",
            cites: &["98", "70", "31", "77"],
            run: a_lost_stage_observes_its_own_agent,
        },
        Scenario {
            name: "observations: a start begun before the host's reboot is exited whatever its terminal answers",
            cites: &["77", "98", "70", "56"],
            run: a_start_begun_before_the_hosts_reboot,
        },
    ]
}

/// The place's current agent as status gives it.
fn agent_of(world: &World, id: &PlaceId) -> Result<AgentStatus, String> {
    world
        .status(id)?
        .agent
        .ok_or_else(|| "status gives no agent".to_string())
}

/// The observation status gives of the place's current agent.
fn observed(world: &World, id: &PlaceId) -> Result<Observation, String> {
    Ok(agent_of(world, id)?.observation)
}

/// Whether the observation is of an agent living, doing `doing`.
fn lives_doing(observation: &Observation, doing: Doing) -> bool {
    matches!(observation, Observation::Lives { doing: Some(read), .. } if *read == doing)
}

/// The start of the place's stage at `index` as held.
fn start_at(world: &World, id: &PlaceId, index: usize) -> Result<StartHeld, String> {
    world
        .held(id)
        .and_then(|held| held.stages.get(index).and_then(|stage| stage.start.clone()))
        .ok_or_else(|| format!("{id}'s stage {index} holds no start"))
}

/// The host's pool `work` of the one account `work-1`, every agent of the
/// host on it, and each fix under the label `operation`.
fn on_work_1_as_operation(world: &World) {
    world.host.set_pool(
        "work",
        Some(Pool {
            strategy: Strategy::FillFirst,
            threshold: None,
            accounts: vec![Account {
                name: "work-1".into(),
                program: "agent".into(),
                env: std::collections::BTreeMap::new(),
                agents: None,
                usage: None,
            }],
        }),
    );
    world.host.set_host_pool(Some("work"));
    world.host.name_label(None, Some("fix"), Some("operation"));
}

/// The records the fake telemetry holds of `event`, each with its span
/// and attributes.
fn records(world: &World, event: &str) -> Vec<(String, Attributes)> {
    world
        .telemetry
        .signals()
        .into_iter()
        .filter_map(|signal| match signal {
            Signal::Record {
                event: named,
                span,
                attributes,
                ..
            } if named == event => Some((span, attributes)),
            _ => None,
        })
        .collect()
}

/// The lines of flume host's log that hold `words`.
fn logged(world: &World, words: &str) -> Vec<String> {
    world
        .host
        .logged
        .calls()
        .into_iter()
        .filter(|line| line.contains(words))
        .collect()
}

/// The room a start of the default stream holds on `work-1` under
/// `operation`, as a log line names it.
const ROOM: &str = "in the stream default, the label operation, on the account work/work-1";

/// How many times the fake terminal armed a watch on `identity`.
fn arms(world: &World, identity: &Identity) -> usize {
    world
        .terminal
        .log
        .of("watch")
        .iter()
        .filter(|line| **line == format!("watch {identity}"))
        .count()
}

/// The agent-observation spec's scenario "An agent lives until its exit
/// is heard".
fn an_agent_lives_until_its_exit_is_heard(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code"
    );
    world.terminal.set_state(&code, AgentState::Working);
    world.terminal.log.clear();
    world.agent.log.clear();
    let sent = world.terminal.sent_to(&code).len();
    for at in ["the first settle", "the second settle"] {
        world.settle(&id);
        let observation = observed(&world, &id)?;
        ensure!(
            lives_doing(&observation, Doing::Working),
            "status at {at} gave {observation:?}"
        );
    }
    world.terminal.send_exit(&code, Exit::Code { code: 3 });
    ensure_eq!(
        observed(&world, &id)?,
        Observation::Exited {
            exit: Exit::Code { code: 3 }
        },
        "status once the exit is sent"
    );
    ensure_eq!(
        (
            world.terminal.sent_to(&code).len(),
            world.terminal.log.count("process"),
            world.agent.log.count("live")
        ),
        (sent, 0, 0),
        "what was sent to the agent, and the processes read, between its begin and its exit"
    );
    Ok(())
}

/// The agent-observation spec's scenario "An opening that ends with no
/// agent named": the fix's start as another command of flume's left it
/// opening, that command then ending before its terminal's open answered.
fn an_opening_that_ends_with_no_agent_named(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let opener = world.host.another_command();
    world.engine().update(&id, |held| {
        held.stages[0].state = StageState::Starting;
        if let Some(start) = held.stages[0].start.as_mut() {
            start.named = false;
            start.observed = None;
            start.opening = Some(opener.clone());
            start.prompt = Prompt {
                text: start.prompt.text.clone(),
                ..Prompt::default()
            };
            start.begun_at = None;
        }
        flume_core::Step::Write(())
    });
    let code = World::identity("fix", "one", "code", 1);
    world.agent.set_started(&code, Reading::No);
    ensure_eq!(
        observed(&world, &id)?,
        Observation::ComingUp,
        "status while the opening runs"
    );
    world.host.end_command(&opener);
    ensure_eq!(
        observed(&world, &id)?,
        Observation::Exited {
            exit: Exit::NeverOpened
        },
        "status once the opening ended"
    );
    world.settle(&id);
    ensure_eq!(
        (world.stage_state(&id, "code"), world.queue_running()),
        (Some(StageState::NeverBegun), 0),
        "code and the agents running after the next settle"
    );
    Ok(())
}

/// The agent-observation spec's scenario "A watch with no sender past its
/// stage's limit".
fn a_watch_with_no_sender_past_its_limit(_: &()) -> Outcome {
    let world = World::new();
    let code = World::identity("fix", "one", "code", 1);
    world.terminal.no_sender(&code);
    world.agent.set_started(&code, Reading::No);
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    ensure_eq!(
        observed(&world, &id)?,
        Observation::ComingUp,
        "status before the limit"
    );
    let start = start_at(&world, &id, 0)?;
    world
        .host
        .advance((start.started_at + flume_core::QUIET_LIMIT).saturating_sub(world.host.now()));
    ensure_eq!(
        observed(&world, &id)?,
        Observation::Exited {
            exit: Exit::NeverRenewed
        },
        "status past the limit"
    );
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::NeverBegun),
        "code after the next settle"
    );
    Ok(())
}

/// The agent-observation spec's scenario "A pane read stopped before its
/// exit is heard".
fn a_pane_read_stopped_before_its_exit(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    world.terminal.hold_exit(&code);
    world.terminal.set_state(&code, AgentState::Stopped);
    world.settle(&id);
    let observation = observed(&world, &id)?;
    ensure!(
        lives_doing(&observation, Doing::Unknown),
        "status of a pane read stopped before its exit: {observation:?}"
    );
    ensure_eq!(
        (
            world.stage_state(&id, "code"),
            world.terminal.log.count("close")
        ),
        (Some(StageState::Begun), 0),
        "code and the agents closed"
    );
    world.terminal.send_exit(&code, Exit::Ended);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Lost),
        "code once its exit is heard"
    );
    Ok(())
}

/// The agent-observation spec's scenario "A delivered start holds room
/// until its exit is heard".
fn a_delivered_start_holds_room_until_its_exit(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_bound(Some(1));
    let one = fix_begun(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    world.terminal.hold_exit(&code);
    deliver_fix(&world, &one);
    world.settle(&one);
    ensure_eq!(
        world.stage_state(&one, "code"),
        Some(StageState::Delivered),
        "the first fix's code"
    );
    launched(&world.engine().launch(&launch("fix", "two", Some("y"))))?;
    let two = World::id("fix", "two");
    world.engine().settle(None);
    ensure_eq!(
        world.stage_state(&two, "code"),
        Some(StageState::WaitingForRoom),
        "the second fix's code while the first's exit is held back"
    );
    ensure!(
        !start_at(&world, &one, 0)?.exited(),
        "the delivered start's exit is recorded before it is heard"
    );
    world.terminal.send_exit(&code, Exit::Code { code: 0 });
    world.engine().settle(None);
    ensure!(
        world
            .stage_state(&two, "code")
            .is_some_and(StageState::running),
        "the second fix's code after the settle that heard the exit: {:?}",
        world.stage_state(&two, "code")
    );
    Ok(())
}

/// The agent-observation spec's scenario "A stop of a place whose agent
/// exited".
fn a_stop_of_a_place_whose_agent_exited(_: &()) -> Outcome {
    let world = World::new();
    // A caller keeps watch, so the stop settles nothing first.
    world.engine.settle_every(30);
    let id = fix_begun(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    world.terminal.send_exit(&code, Exit::Ended);
    let closes = world.terminal.log.count("close");
    taken(&world.engine().stop(&id, false))?;
    ensure_eq!(
        (
            world.terminal.log.count("close"),
            world.stage_state(&id, "code")
        ),
        (closes, Some(StageState::Stopped)),
        "the agents closed and code once stopped"
    );
    Ok(())
}

/// The agent-observation spec's scenario "A message to a place whose agent
/// exited".
fn a_message_to_an_agent_that_exited(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    world.terminal.send_exit(&code, Exit::Code { code: 3 });
    let sent = world.terminal.sent_to(&code).len();
    let key = world.message(&id, "ops", "go on")?;
    let waits: Vec<(String, Option<flume_core::MessageWaits>)> = world
        .status(&id)?
        .messages
        .into_iter()
        .map(|message| (message.key, message.waits))
        .collect();
    ensure_eq!(
        waits,
        vec![(key, Some(flume_core::MessageWaits::NextSession))],
        "the messages at the agent's address and what each waits on"
    );
    ensure_eq!(
        world.terminal.sent_to(&code).len(),
        sent,
        "what was typed to the agent"
    );
    Ok(())
}

/// The agent-observation spec's scenario "Status gives an exit before a
/// settle writes it".
fn status_gives_an_exit_before_a_settle_writes_it(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    let written = start_at(&world, &id, 0)?
        .observed
        .ok_or("no observation written by the settle that began code")?;
    world.terminal.send_exit(&code, Exit::Code { code: 3 });
    let agent = agent_of(&world, &id)?;
    ensure_eq!(
        (agent.observation, agent.recorded),
        (
            Observation::Exited {
                exit: Exit::Code { code: 3 }
            },
            Some(written)
        ),
        "status's observation and the record beside it"
    );
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Lost),
        "code once settled"
    );
    ensure!(
        start_at(&world, &id, 0)?.exited(),
        "the settle wrote no exit"
    );
    ensure!(
        world
            .status(&id)?
            .agent
            .is_none_or(|agent| agent.recorded.is_none()),
        "status gives a record beside the observation once the settle wrote it"
    );
    Ok(())
}

/// The agent-observation spec's scenario "A kept-open start whose agent
/// exits".
fn a_kept_open_start_whose_agent_exits(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    let start = start_at(&world, &id, 0)?;
    taken(&world.engine().needs(
        &code.to_string(),
        &start.secret.0,
        "which way?",
        StopKind::NeedsAnswer,
    ))?;
    world.settle(&id);
    ensure_eq!(
        (world.stage_state(&id, "code"), world.queue_running()),
        (Some(StageState::EndedShort), 1),
        "code kept open and the agents running"
    );
    world.terminal.send_exit(&code, Exit::Code { code: 0 });
    world.settle(&id);
    let held = world.held(&id).ok_or("no place")?;
    let closed = held.stages[0]
        .end
        .as_ref()
        .and_then(|end| end.closed)
        .ok_or("code's agent was not let go")?;
    ensure_eq!(closed.by, ClosedBy::AgentEnded, "why it was let go");
    ensure!(
        held.stages[0].start.as_ref().is_some_and(StartHeld::exited),
        "the settle wrote no exit"
    );
    ensure_eq!(world.queue_running(), 0, "the agents running");
    Ok(())
}

/// The agent-observation spec's scenario "A sender out of reach, then its
/// exit".
fn a_watch_out_of_reach_holds_room(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_bound(Some(1));
    on_work_1_as_operation(&world);
    let one = fix_begun(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    world.telemetry.clear();
    world.terminal.lose(&code);
    launched(&world.engine().launch(&launch("fix", "two", Some("y"))))?;
    let two = World::id("fix", "two");
    let first = world.host.now();
    for _ in 0..3 {
        world.engine().settle(None);
        world.host.advance(60);
    }
    let agent = agent_of(&world, &one)?;
    ensure_eq!(
        agent.observation,
        Observation::Unknown {
            why: FAKE_LOST.into()
        },
        "status of the first fix's agent"
    );
    ensure!(
        agent.since.is_some_and(|since| since <= first + 60),
        "status gives it unknown since {:?}",
        agent.since
    );
    ensure_eq!(
        world.stage_state(&two, "code"),
        Some(StageState::WaitingForRoom),
        "the second fix's code"
    );
    let unknown = records(&world, "agent unknown");
    ensure_eq!(unknown.len(), 1, "the records of the unknown");
    ensure_eq!(
        unknown[0]
            .1
            .get(telemetry::ACCOUNT)
            .map(ToString::to_string),
        Some("work/work-1".to_string()),
        "the account the unknown's record names"
    );
    let said = logged(&world, "is out of reach");
    ensure!(
        said.len() == 1 && said[0].contains(&code.to_string()) && said[0].contains(ROOM),
        "the log's lines of the unknown name not the start and its room: {said:?}"
    );
    world.terminal.reach(&code);
    world.terminal.send_exit(&code, Exit::Code { code: 0 });
    world.engine().settle(None);
    ensure!(
        start_at(&world, &one, 0)?.exited(),
        "the first fix's start once its exit is sent"
    );
    ensure!(
        world
            .stage_state(&two, "code")
            .is_some_and(StageState::running),
        "the second fix's code once the first's exit is heard: {:?}",
        world.stage_state(&two, "code")
    );
    Ok(())
}

/// The agent-observation spec's scenario "One watch for each start": a
/// place of two stages, each settled five times, the first's watch put out
/// of reach once and brought back.
fn each_start_arms_one_watch(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(
        REPOSITORY,
        vec![kind(
            "pair",
            false,
            vec![
                stage("first", Some(Deliverable::Commits), "{{brief}}"),
                stage("second", Some(Deliverable::Commits), "{{brief}}"),
            ],
        )],
    );
    launched(&world.engine.launch(&launch("pair", "one", Some("x"))))?;
    let id = World::id("pair", "one");
    let first = World::identity("pair", "one", "first", 1);
    let second = World::identity("pair", "one", "second", 1);
    for settle in 0..5 {
        if settle == 1 {
            world.terminal.lose(&first);
        }
        if settle == 2 {
            world.terminal.reach(&first);
        }
        world.settle(&id);
    }
    ensure_eq!(
        world.stage_state(&id, "first"),
        Some(StageState::Begun),
        "the first stage"
    );
    world.commit("pair/one", &["first.rs"]);
    for _ in 0..5 {
        world.settle(&id);
    }
    ensure!(
        start_at(&world, &id, 0)?.exited(),
        "the first stage's start once delivered and closed"
    );
    ensure_eq!(
        world.stage_state(&id, "second"),
        Some(StageState::Begun),
        "the second stage"
    );
    ensure_eq!(
        (arms(&world, &first), arms(&world, &second)),
        (2, 1),
        "the arms of the first start's watch and of the second's"
    );
    Ok(())
}

/// The agent-observation spec's scenario "A process left with the secret".
fn a_process_left_with_the_secret(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    let left = "the process 4242 carrying the start's secret";
    world.host.leave_at_next_end(left);
    world.terminal.send_exit(&code, Exit::Ended);
    world.settle(&id);
    ensure_eq!(
        (world.stage_state(&id, "code"), world.queue_running()),
        (Some(StageState::Lost), 0),
        "code and the agents running"
    );
    ensure!(
        start_at(&world, &id, 0)?.exited(),
        "the start's exit recorded"
    );
    let held = world.held(&id).ok_or("no place")?;
    ensure!(
        held.failures.iter().any(|failure| failure.contains(left)),
        "the failures name not the process its hold left: {:?}",
        held.failures
    );
    Ok(())
}

/// The agent-observation spec's scenario "A started start whose agent
/// exits": the fix's agent says it started and takes its prompt's first
/// sending without receiving it, and its program exits before a second.
fn a_started_start_whose_agent_exits(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    let code = World::identity("fix", "one", "code", 1);
    world.agent.receives_at(&code, None);
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    ensure_eq!(
        (
            world.stage_state(&id, "code"),
            world.terminal.sent_to(&code).len()
        ),
        (Some(StageState::Started), 1),
        "code and its prompt's sendings before the exit"
    );
    world.terminal.send_exit(&code, Exit::Code { code: 0 });
    world.settle(&id);
    ensure_eq!(
        (
            world.stage_state(&id, "code"),
            world.terminal.sent_to(&code).len(),
            world.queue_running()
        ),
        (Some(StageState::NeverBegun), 1, 0),
        "code, its prompt's sendings and the agents running once its exit is heard"
    );
    ensure!(
        world
            .delivery_key("fix--one", "stage/code/1/never-begun")
            .is_some(),
        "no delivery of code's never-begun end"
    );
    ensure!(
        world
            .delivery_key("fix--one", "stage/code/1/lost")
            .is_none(),
        "code's end was delivered lost"
    );
    ensure_eq!(
        world.status(&id)?.waiting_on.map(|waiting| waiting.why),
        Some(Waits::NeverBegun),
        "what the place waits on its caller for"
    );
    Ok(())
}

/// The agent-observation spec's scenario "A begun start whose agent exits
/// with its deliverable": the fix's code, delivered at its exit, is
/// followed by its place's submission, a fix's step after its one stage.
fn a_begun_start_exits_with_its_deliverable(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_begun(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    world.terminal.set_state(&code, AgentState::Working);
    deliver_fix(&world, &id);
    world.terminal.send_exit(&code, Exit::Code { code: 0 });
    world.settle(&id);
    ensure_eq!(
        (world.stage_state(&id, "code"), world.queue_running()),
        (Some(StageState::Delivered), 0),
        "code and the agents running once its exit is heard"
    );
    ensure!(
        world
            .delivery_key("fix--one", "stage/code/1/lost")
            .is_none(),
        "code's end was delivered lost"
    );
    ensure_eq!(
        world.queue.log.count("submit"),
        1,
        "the fix's submission after its code"
    );
    Ok(())
}

/// The place `pair/one` of two stages, its first begun and its
/// deliverable committed; and the identities of both stages' starts.
fn pair_ready_to_deliver(world: &World) -> Result<(PlaceId, Identity, Identity), String> {
    world.kinds.set_kinds(
        REPOSITORY,
        vec![kind(
            "pair",
            false,
            vec![
                stage("first", Some(Deliverable::Commits), "{{brief}}"),
                stage("second", Some(Deliverable::Commits), "{{brief}}"),
            ],
        )],
    );
    launched(&world.engine.launch(&launch("pair", "one", Some("x"))))?;
    let id = World::id("pair", "one");
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "first"),
        Some(StageState::Begun),
        "the first stage"
    );
    world.commit("pair/one", &["first.rs"]);
    Ok((
        id,
        World::identity("pair", "one", "first", 1),
        World::identity("pair", "one", "second", 1),
    ))
}

/// That `copy` was closed before `next` opened, and the second stage runs.
fn closed_before_the_second_opened(
    world: &World,
    id: &PlaceId,
    copy: &Identity,
    next: &Identity,
) -> Outcome {
    let calls = world.terminal.log.calls();
    let closed = calls
        .iter()
        .position(|call| *call == format!("close {copy}"))
        .ok_or_else(|| format!("the copy was not closed: {calls:?}"))?;
    let opened = calls
        .iter()
        .position(|call| call.starts_with(&format!("open {next} ")))
        .ok_or_else(|| format!("the second stage's start did not open: {calls:?}"))?;
    ensure!(
        closed < opened,
        "the copy was closed after the second stage's start opened: {calls:?}"
    );
    ensure!(
        world
            .stage_state(id, "second")
            .is_some_and(StageState::running),
        "the second stage: {:?}",
        world.stage_state(id, "second")
    );
    Ok(())
}

/// The agent-observation spec's scenario "A copy that waits, after a
/// delivery": the first stage's agent ends as at its terminal's restart,
/// which brings it back bare, waiting, in its pane.
fn a_copy_brought_back_is_ended_before_the_next_start(_: &()) -> Outcome {
    let world = World::new();
    let (id, first, second) = pair_ready_to_deliver(&world)?;
    world.terminal.send_exit(&first, Exit::Ended);
    world.agent.bring_back_bare(&first);
    world.terminal.log.clear();
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "first"),
        Some(StageState::Delivered),
        "the first stage once its exit is heard"
    );
    ensure_eq!(
        world.terminal.state(&first),
        AgentState::Stopped,
        "the copy once ended"
    );
    closed_before_the_second_opened(&world, &id, &first, &second)
}

/// The second stage waiting for room with no agent closed, its wait naming
/// the copy of the first's, which its terminal reads `state`, after two
/// settles.
fn a_copy_read(world: &World, state: AgentState) -> Result<(PlaceId, Identity, Identity), String> {
    let (id, first, second) = pair_ready_to_deliver(world)?;
    world.terminal.send_exit(&first, Exit::Ended);
    world.agent.bring_back_bare(&first);
    world.terminal.set_state(&first, state);
    world.terminal.log.clear();
    for _ in 0..2 {
        world.settle(&id);
    }
    ensure_eq!(
        (
            world.stage_state(&id, "first"),
            world.stage_state(&id, "second"),
            world.terminal.log.count("close")
        ),
        (
            Some(StageState::Delivered),
            Some(StageState::WaitingForRoom),
            0
        ),
        format!("both stages and the agents closed while the copy reads {state:?}")
    );
    let wait = world
        .status(&id)?
        .waits_on_session
        .ok_or("the second stage's wait names nothing")?;
    ensure!(
        wait.unread
            .as_deref()
            .is_some_and(|unread| unread.contains(&first.to_string())),
        "the second stage's wait names not the copy: {wait:?}"
    );
    Ok((id, first, second))
}

/// The agent-observation spec's scenario "A copy that works holds the
/// next start".
fn a_copy_brought_back_that_works_holds_the_next_start(_: &()) -> Outcome {
    let world = World::new();
    let (id, first, second) = a_copy_read(&world, AgentState::Working)?;
    world.terminal.set_state(&first, AgentState::Waiting);
    world.settle(&id);
    closed_before_the_second_opened(&world, &id, &first, &second)
}

/// The agent-observation spec's scenario "A copy that flume cannot read".
fn a_copy_brought_back_unread_holds_the_next_start(_: &()) -> Outcome {
    a_copy_read(&World::new(), AgentState::Unknown).map(|_| ())
}

/// The agent-observation spec's scenario "A terminal that holds no agent":
/// it reads every agent's state unknown, as one that only prints its
/// command does.
fn a_terminal_that_holds_none_holds_no_next_start(_: &()) -> Outcome {
    let world = World::new();
    let (id, first, second) = pair_ready_to_deliver(&world)?;
    world.terminal.holds_nothing();
    world.terminal.send_exit(&first, Exit::Ended);
    world.terminal.log.clear();
    world.settle(&id);
    let calls = world.terminal.log.calls();
    ensure!(
        calls
            .iter()
            .any(|call| call.starts_with(&format!("open {second} "))),
        "the second stage's start did not open: {calls:?}"
    );
    ensure_eq!(world.terminal.log.count("close"), 0, "the agents closed");
    Ok(())
}

/// The agent-observation spec's scenario "A never-begun agent that
/// waits": a host of one agent, the first fix's prompt not received after
/// two sendings while its agent waits and its exit is held back, and a
/// second fix waiting for room.
fn a_never_begun_agent_is_stopped_once_quiet(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_bound(Some(1));
    let one = World::id("fix", "one");
    let code = World::identity("fix", "one", "code", 1);
    world.agent.receives_at(&code, None);
    world.terminal.hold_exit(&code);
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    launched(&world.engine().launch(&launch("fix", "two", Some("y"))))?;
    let two = World::id("fix", "two");
    for _ in 0..3 {
        world.host.advance(60);
        world.engine().settle(None);
    }
    ensure_eq!(
        (
            world.stage_state(&one, "code"),
            world.terminal.sent_to(&code).len()
        ),
        (Some(StageState::NeverBegun), 2),
        "the first fix's code after two sendings not received"
    );
    for _ in 0..2 {
        world.host.advance(60);
        world.engine().settle(None);
    }
    ensure_eq!(
        (
            world.terminal.log.of("close"),
            world.stage_state(&two, "code")
        ),
        (
            vec![format!("close {code}")],
            Some(StageState::WaitingForRoom)
        ),
        "the agents closed and the second fix's code while the first's exit is held back"
    );
    let start = start_at(&world, &one, 0)?;
    ensure!(
        start.ended_quiet_at.is_some() && start.outlives_since.is_none(),
        "the first fix's start records no end once quiet, or a report: {start:?}"
    );
    world.terminal.send_exit(&code, Exit::Ended);
    world.engine().settle(None);
    ensure!(
        world
            .stage_state(&two, "code")
            .is_some_and(StageState::running),
        "the second fix's code after the settle that heard the exit: {:?}",
        world.stage_state(&two, "code")
    );
    ensure_eq!(
        world.stage_state(&one, "code"),
        Some(StageState::NeverBegun),
        "the first fix's code"
    );
    Ok(())
}

/// The agent-observation spec's scenarios "A never-begun agent that
/// works" and "Reported once while it works": the fix, on `work-1` under
/// `operation`, read never begun after two sendings while its agent works.
fn a_never_begun_agent_that_works_is_reported_once(_: &()) -> Outcome {
    let world = World::new();
    on_work_1_as_operation(&world);
    let id = World::id("fix", "one");
    let code = World::identity("fix", "one", "code", 1);
    world.agent.receives_at(&code, None);
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    // It works once its prompt's second sending is typed, a minute after
    // the first.
    world
        .terminal
        .schedule(&code, world.host.now() + 61, AgentState::Working);
    world.telemetry.clear();
    let mut first = None;
    for settle in 0..3 {
        world.host.advance(60);
        world.settle(&id);
        if settle == 0 {
            first = Some(world.host.now());
        }
    }
    ensure_eq!(
        (
            world.stage_state(&id, "code"),
            world.terminal.log.count("close")
        ),
        (Some(StageState::NeverBegun), 0),
        "code and the agents closed while its agent works"
    );
    let agent = agent_of(&world, &id)?;
    ensure!(
        agent.outlives_since.is_some() && agent.outlives_since <= first,
        "status gives the agent holding room past its close since {:?}, the first settle at {first:?}",
        agent.outlives_since
    );
    let span = start_at(&world, &id, 0)?.span;
    let held = records(&world, "agent holds room");
    ensure_eq!(held.len(), 1, "the records of the room it holds");
    ensure_eq!(
        (
            Some(held[0].0.clone()),
            held[0].1.get(telemetry::ACCOUNT).map(ToString::to_string)
        ),
        (span, Some("work/work-1".to_string())),
        "the record's span and the account it names"
    );
    let said = logged(&world, "closed never begun, is not quiet");
    ensure!(
        said.len() == 1 && said[0].contains(&code.to_string()) && said[0].contains(ROOM),
        "the log's lines of the room it holds name not the start and its room: {said:?}"
    );
    world.terminal.set_state(&code, AgentState::Waiting);
    world.settle(&id);
    ensure_eq!(
        (
            world.terminal.log.of("close"),
            world.stage_state(&id, "code")
        ),
        (vec![format!("close {code}")], Some(StageState::NeverBegun)),
        "the agents closed once it waits, and code"
    );
    ensure_eq!(
        logged(&world, "closed never begun, is not quiet").len(),
        1,
        "the log's lines of the room it holds, once it was ended"
    );
    Ok(())
}

/// The agent-observation spec's scenario "One read of each watch": two
/// fixes whose agents live, the first working, and a third whose exit the
/// fake terminal sent and no settle wrote.
fn a_status_reads_each_start_once(_: &()) -> Outcome {
    let world = World::new();
    let names = ["one", "two", "three"];
    let mut ids = vec![];
    for name in names {
        ids.push(fix_begun(&world, name)?);
    }
    let codes: Vec<Identity> = names
        .iter()
        .map(|name| World::identity("fix", name, "code", 1))
        .collect();
    world.terminal.set_state(&codes[0], AgentState::Working);
    world.terminal.send_exit(&codes[2], Exit::Code { code: 0 });
    world.terminal.log.clear();
    let (places, host) = match world.engine().status(None) {
        Answer::Status { places, host, .. } => (places, host),
        other => return Err(format!("status answered {other:?}")),
    };
    for code in &codes {
        ensure_eq!(
            world
                .terminal
                .log
                .of("heard")
                .iter()
                .filter(|line| **line == format!("heard {code}"))
                .count(),
            1,
            format!("the reads of {code}'s watch for one status")
        );
    }
    let agent = |id: &PlaceId| {
        places
            .iter()
            .find(|status| status.place == *id)
            .and_then(|status| status.agent.clone())
            .ok_or_else(|| format!("status gives no agent of {id}"))
    };
    let stream = host
        .streams
        .iter()
        .find(|stream| stream.name == "default")
        .ok_or("status gives no stream default")?;
    for (id, code) in ids.iter().zip(&codes).take(2) {
        let given = agent(id)?.observation;
        let held = stream
            .holding
            .iter()
            .find(|start| start.identity == code.to_string())
            .ok_or_else(|| format!("the stream's starts give not {code}"))?;
        ensure_eq!(
            &held.observation,
            &given,
            format!("{code}'s observation among the stream's starts and as its place's agent")
        );
    }
    ensure!(
        lives_doing(&agent(&ids[0])?.observation, Doing::Working),
        "the first fix's agent does not live working"
    );
    ensure!(
        !host
            .holding
            .iter()
            .any(|start| start.identity == codes[2].to_string()),
        "a count gives the third fix's start, whose exit was sent"
    );
    ensure_eq!(
        agent(&ids[2])?.observation,
        Observation::Exited {
            exit: Exit::Code { code: 0 }
        },
        "the third fix's agent"
    );
    Ok(())
}

/// The answer taken, or why not.
fn taken(answer: &Answer) -> Outcome {
    match answer.refusal() {
        None => Ok(()),
        Some(reason) => Err(format!("the act was refused: {reason}")),
    }
}

/// The agent-observation spec's scenario "A terminal that still answers
/// for the agent after a reboot": no process flume recorded outlives a
/// reboot, so the start is exited by it, its terminal asked nothing
/// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
fn a_start_begun_before_the_hosts_reboot(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    ensure_eq!(
        world.queue_running(),
        1,
        "the agents running before the reboot"
    );
    world.host.reboot();
    world.restart();
    world.terminal.set_state(&code, AgentState::Working);
    world.terminal.log.clear();
    ensure_eq!(
        observed(&world, &id)?,
        Observation::Exited {
            exit: Exit::Rebooted
        },
        "status after the reboot, before any settle"
    );
    ensure_eq!(
        world.queue_running(),
        0,
        "the agents the room count holds after the reboot"
    );
    ensure_eq!(
        arms(&world, &code),
        0,
        "the watches armed on code after the reboot"
    );
    Ok(())
}

/// The agent-observation spec's scenario "A never-begun start's agent that
/// speaks after its exit": the step of a never-begun stage observes its
/// agent first, so a word that comes after the exit is heard never makes
/// the start the stage's
/// (every-step-of-a-start-reads-whether-its-agent-lives-first).
fn a_never_begun_start_whose_exit_is_heard(_: &()) -> Outcome {
    let world = World::new();
    let code = World::identity("fix", "one", "code", 1);
    world.agent.set_started(&code, Reading::No);
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    let start = start_at(&world, &id, 0)?;
    world
        .host
        .advance((start.started_at + flume_core::QUIET_LIMIT).saturating_sub(world.host.now()));
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::NeverBegun),
        "code at its limit"
    );
    world.terminal.send_exit(&code, Exit::Ended);
    world.agent.set_started(&code, Reading::Yes);
    world.agent.receives_at(&code, Some(1));
    world.settle(&id);
    ensure!(
        start_at(&world, &id, 0)?.exited(),
        "the never-begun start's exit, written at the settle after it was heard"
    );
    ensure_eq!(
        (world.stage_state(&id, "code"), world.queue_running()),
        (Some(StageState::NeverBegun), 0),
        "code and the agents running once its agent spoke after its exit"
    );
    Ok(())
}

/// The agent-observation spec's scenario "A lost stage whose pane holds a
/// bare agent": status and each settle observe the stage's own start,
/// exited, never the agent the terminal brought back under its identity,
/// which the first settle that reads it quiet ends
/// (every-step-of-a-start-reads-whether-its-agent-lives-first,
/// flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
fn a_lost_stage_observes_its_own_agent(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    world.terminal.kill(&code);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Lost),
        "code at its agent's exit"
    );
    world.agent.bring_back_bare(&code);
    world.terminal.set_state(&code, AgentState::Working);
    world.terminal.log.clear();
    for at in ["the first settle", "the second settle"] {
        ensure!(
            start_at(&world, &id, 0)?.exited() && world.queue_running() == 0,
            "code's start before {at}"
        );
        world.settle(&id);
        ensure_eq!(
            world.terminal.log.count("close"),
            0,
            "the agents closed at {at}, the bare agent working"
        );
    }
    world.terminal.set_state(&code, AgentState::Waiting);
    world.settle(&id);
    ensure_eq!(
        (
            world.terminal.log.of("close"),
            world.queue_running(),
            world.stage_state(&id, "code")
        ),
        (vec![format!("close {code}")], 0, Some(StageState::Lost)),
        "the agents closed, the agents running and code once the bare agent is quiet"
    );
    Ok(())
}
