//! A restart: a core built anew over the same store and seams reads every
//! place again, and loses nothing flume held
//! (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).

use super::carried_conversations::{retry_talk, talk, talking};
use super::hibernation::taken;
use super::settling::{deliver_fix, fix_begun};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::Retry;
use flume_fakes::Plan;
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "restart: while code works, the held state is whole, the start's watch armed anew hears its agent gone, and the stage reads lost with its room free",
            cites: &["S12", "77", "45", "48", "73", "I8"],
            run: s12_the_host_restarts,
        },
        Scenario {
            name: "restart: an agent its terminal kept running under the stage's identity is the stage's with its own record and reads lost with another, and one the terminal brought back after it lost every agent reads lost, its start's watch hearing it gone",
            cites: &["77", "35"],
            run: a_resumed_agent_with_another_record,
        },
        Scenario {
            name: "restart: an agent its terminal kept running under the stage's identity whose record cannot be read is neither taken nor lost",
            cites: &["77", "93", "31"],
            run: a_resumed_agent_whose_record_cannot_be_read,
        },
        Scenario {
            name: "restart: an agent the terminal brings back bare and quiet in a talk's pane is left there, closed and sent nothing over three settles, its start observed exited from the first settle on and its room free",
            cites: &["S113", "31", "77", "70"],
            run: a_bare_agent_in_a_conversations_pane,
        },
        Scenario {
            name: "restart: an agent the terminal brings back bare and quiet in a code stage's pane is ended by the settle that reads code lost",
            cites: &["S116", "S41", "31", "77"],
            run: a_bare_agent_in_a_code_stages_pane,
        },
        Scenario {
            name: "restart: the caller's stop closes the agent the terminal brought back bare in a lost talk's pane",
            cites: &["51", "77"],
            run: a_stop_ends_the_agent_left,
        },
        Scenario {
            name: "restart: a start starting when flume host stopped, its agent gone when it comes back, closes never begun and frees its room at the host's start",
            cites: &["77", "70"],
            run: a_start_starting_when_its_host_stopped,
        },
        Scenario {
            name: "restart: after a reboot a starting code start whose pane came back bare closes never begun at the host's start, and its bare agent is ended once quiet",
            cites: &["31", "77"],
            run: a_reboot_while_code_starts,
        },
        Scenario {
            name: "restart: a bare agent in a never-begun code stage's pane is ended once quiet and never sent its prompt",
            cites: &["31", "77"],
            run: a_bare_agent_in_a_never_begun_code_stages_pane,
        },
        Scenario {
            name: "restart: a bare agent in a never-begun talk's pane is left for a person, a retry waits while it stands, and a stop ends it",
            cites: &["31", "49", "51", "77"],
            run: a_bare_agent_in_a_never_begun_talks_pane,
        },
        Scenario {
            name: "restart: an agent the terminal restores in a code stage's pane after its own restart is not the stage's, and a retry ends it before the next start",
            cites: &["31", "77"],
            run: an_agent_the_terminal_restores_after_its_own_restart,
        },
        Scenario {
            name: "restart: every retry of a talk beside the agent left in its pane waits while it stands, a second and one after a hold among them, never begun or lost",
            cites: &["31", "49", "77"],
            run: every_retry_beside_a_left_agent,
        },
        Scenario {
            name: "restart: under a terminal that holds no agent, an exited start leaves nothing in its pane, and an unforced retry opens the next start",
            cites: &["31", "49", "77"],
            run: a_retry_under_a_terminal_that_holds_no_agent,
        },
        Scenario {
            name: "restart: an end each recipient confirmed is recorded and noticed again to neither when the first settle after the restart cannot read the drive's store, the store of the place's drive holding it once and each recipient's position there at its number",
            cites: &["43", "77"],
            run: a_confirmed_end_across_a_restart_with_the_drive_unread,
        },
    ]
}

fn s12_the_host_restarts(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world.settle(&id);
    let code = World::identity("fix", "one", "code", 1);
    world.terminal.set_state(&code, AgentState::Working);
    world.settle(&id);
    let before = world.held(&id).ok_or("no place")?;
    world.restart();
    world.terminal.forget_all();
    let rebuilt = world.engine();
    let after = world.held(&id).ok_or("the place's held state was lost")?;
    ensure_eq!(after, before, "the held state after a restart");
    rebuilt.settle(None);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Lost),
        "the code stage"
    );
    let start = world
        .held(&id)
        .and_then(|held| held.stages[0].start.clone())
        .ok_or("code holds no start")?;
    ensure_eq!(
        start.observed.map(|observed| observed.observation),
        Some(Observation::Exited { exit: Exit::Gone }),
        "code's start, its watch armed after the restart"
    );
    ensure_eq!(world.queue_running(), 0, "the agents running");
    world.engine().settle(None);
    ensure_eq!(
        world.terminal.log.count("open"),
        1,
        "agents opened before a retry"
    );
    let answer = world.engine().retry(&id, Retry::Current, None, false);
    ensure!(
        answer.refusal().is_none(),
        "the retry was refused: {answer:?}"
    );
    ensure_eq!(
        world.terminal.log.count("open"),
        2,
        "agents opened after a retry"
    );
    Ok(())
}

fn a_resumed_agent_with_another_record(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world.settle(&id);
    let code = World::identity("fix", "one", "code", 1);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "the code stage"
    );
    // The host restarted while its terminal kept the agent running: its
    // start's watch, armed anew, hears it living.
    world.restart();
    world.engine().settle(None);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "an agent its terminal kept, with its own record"
    );
    world.restart();
    world.agent.set_record(&code, "a session begun afresh");
    world.engine().settle(None);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Lost),
        "an agent its terminal kept, with another record"
    );
    // An agent the terminal brought back once it lost every agent is
    // another run: the start's watch hears its own gone.
    let world = World::new();
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world.settle(&id);
    world.restart();
    world.terminal.forget_all();
    world.terminal.resume(&code);
    world.engine().settle(None);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Lost),
        "an agent the terminal brought back, its own record kept"
    );
    Ok(())
}

fn a_resumed_agent_whose_record_cannot_be_read(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world.settle(&id);
    let code = World::identity("fix", "one", "code", 1);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "the code stage"
    );
    world.restart();
    world.agent.received_unknown(&code);
    world.commit("fix/one", &["fix.rs"]);
    world.engine().settle(None);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "a resumed agent whose record cannot be read, its deliverable made"
    );
    ensure_eq!(world.terminal.log.count("close"), 0, "agents ended");
    let status = world.status(&id)?;
    ensure!(
        status
            .cannot_read
            .iter()
            .any(|unread| unread == "the agent's own record"),
        "status names not the agent's record among what it cannot read: {:?}",
        status.cannot_read
    );
    Ok(())
}

/// The research place `one`'s talk, its host restarted and its agent
/// brought back bare and quiet by the fake terminal, settled once.
fn brought_back_bare(world: &World) -> Result<PlaceId, String> {
    let id = talking(world)?;
    world.restart();
    world.terminal.forget_all();
    world.agent.bring_back_bare(&talk(1));
    world.engine().settle(None);
    ensure_eq!(
        world.stage_state(&id, "talk"),
        Some(StageState::Lost),
        "talk after the first settle"
    );
    Ok(id)
}

/// Whether talk's start 1 is live, as held state gives it.
fn talk_live(world: &World, id: &PlaceId) -> Result<bool, String> {
    world
        .held(id)
        .ok_or("no held state")?
        .stages
        .into_iter()
        .find(|stage| stage.name == "talk")
        .and_then(|stage| stage.start)
        .map(|start| !start.exited())
        .ok_or_else(|| "talk has no start".to_string())
}

fn a_bare_agent_in_a_conversations_pane(_: &()) -> Outcome {
    let world = World::new();
    let id = brought_back_bare(&world)?;
    ensure!(
        !talk_live(&world, &id)?,
        "talk's start is live after the first settle"
    );
    let sent = world.terminal.sent_to(&talk(1)).len();
    world.settle(&id);
    world.settle(&id);
    ensure_eq!(
        (
            world.terminal.log.of("close"),
            world.terminal.sent_to(&talk(1)).len(),
            talk_live(&world, &id)?,
            world.queue_running()
        ),
        (vec![], sent, false, 0),
        "the agents closed, what talk's agent was sent, whether its start is live and the agents running"
    );
    Ok(())
}

fn a_bare_agent_in_a_code_stages_pane(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world.settle(&id);
    let code = World::identity("fix", "one", "code", 1);
    world.restart();
    world.terminal.forget_all();
    world.agent.bring_back_bare(&code);
    world.engine().settle(None);
    ensure_eq!(
        (
            world.stage_state(&id, "code"),
            world.terminal.log.of("close")
        ),
        (Some(StageState::Lost), vec![format!("close {code}")]),
        "code and the agents closed"
    );
    let end = world
        .held(&id)
        .and_then(|held| held.stages[0].end.clone())
        .ok_or("code holds no end")?;
    ensure!(!end.left_in_pane, "code's end says an agent was left");
    Ok(())
}

fn a_stop_ends_the_agent_left(_: &()) -> Outcome {
    let world = World::new();
    let id = brought_back_bare(&world)?;
    let stopped = world.engine().stop(&id, false);
    ensure!(
        stopped.refusal().is_none(),
        "the stop was refused: {stopped:?}"
    );
    ensure_eq!(
        (
            world.terminal.log.of("close"),
            talk_live(&world, &id)?,
            world.stage_state(&id, "talk")
        ),
        (
            vec![format!("close {}", talk(1))],
            false,
            Some(StageState::Lost)
        ),
        "the agents closed, talk's start and talk once stopped"
    );
    Ok(())
}

/// A restart while the drive's store cannot be read: a fix for `ops` and
/// `boomdrive` delivers code, each is handed it by notice and confirms it;
/// flume host restarts, its first settle runs while flume's store of the
/// place's drive cannot be read, and two run once it reads again. The end
/// stays confirmed by both under its one key, the store of its drive
/// holding it once and each recipient's position at its number, recorded
/// once and noticed to neither again
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
fn a_confirmed_end_across_a_restart_with_the_drive_unread(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![Plan::Hold]);
    let recipients = ["ops", "boomdrive"];
    for recipient in recipients {
        world.terminal.add_session(recipient, AgentState::Waiting);
    }
    let mut fix = launch("fix", "one", Some("mend it"));
    fix.recipients = recipients.iter().map(|name| name.to_string()).collect();
    launched(&world.engine.launch(&fix))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    deliver_fix(&world, &id);
    world.settle(&id);
    let code = "stage/code/1/delivered";
    let key = world
        .delivery_key("fix--one", code)
        .ok_or("code's delivery was not recorded")?;
    for recipient in recipients {
        let handed = world
            .terminal
            .notices(recipient)
            .iter()
            .filter(|notice| notice.contains(&format!("[{code}]")))
            .count();
        ensure_eq!(handed, 1, "code's notices to {recipient}");
        world.confirm(recipient, "fix--one", &[code])?;
    }
    let notices = world.terminal.every_notice();
    let logged = |start: &str| -> Vec<String> {
        world
            .host
            .logged
            .calls()
            .into_iter()
            .filter(|line| line.starts_with(start))
            .collect()
    };
    let recorded = logged("recorded the delivery");

    world.restart();
    world.terminal.forget_all();
    world
        .drive
        .unreadable(Some("flume's store of the drive is shut"));
    world.engine().settle_every(30);
    world.drive.unreadable(None);
    for _ in 0..2 {
        world.host.advance(60);
        world.engine().settle_every(30);
    }

    let end = world
        .status(&id)?
        .ends
        .into_iter()
        .find(|end| end.key.to_string() == code)
        .ok_or("status gives no end of code")?;
    ensure_eq!(end.delivery, Some(key.clone()), "the key status names");
    ensure!(
        end.pending_for.is_empty()
            && end
                .confirmed
                .iter()
                .map(|by| by.recipient.as_str())
                .eq(recipients),
        "code's end, confirmed by both: {end:?}"
    );
    let deliveries = world.deliveries();
    let of_key = |event: &&weir_delivery::Event| match event {
        weir_delivery::Event::Delivery(delivery) => delivery.key().as_str() == key,
        _ => false,
    };
    let confirmations = |event: &&weir_delivery::Event| match event {
        weir_delivery::Event::Confirmation(confirmation) => confirmation.key.as_str() == key,
        _ => false,
    };
    ensure_eq!(
        deliveries.iter().filter(of_key).count(),
        1,
        "the deliveries of {key} the store holds"
    );
    ensure_eq!(
        deliveries.iter().filter(confirmations).count(),
        2,
        "the confirmations of {key} the store holds"
    );
    let owing = world.owing();
    let number = owing
        .deliveries
        .get(&key)
        .map(|delivery| delivery.number)
        .ok_or("no number of code's delivery")?;
    for recipient in recipients {
        ensure_eq!(
            owing
                .position(LOCAL_DRIVE, recipient)
                .map(|position| position.number),
            Some(number),
            "{recipient}'s position, at code's number"
        );
    }
    ensure_eq!(
        world.terminal.every_notice(),
        notices,
        "the notices after the restart"
    );
    ensure_eq!(
        logged("recorded the delivery"),
        recorded,
        "the deliveries recorded"
    );
    Ok(())
}

/// The start under `code` as flume host left it when it stopped while the
/// start was starting: its agent named, its prompt not yet sent, and no
/// word from its agent that it started.
fn starting_when_stopped(world: &World, id: &PlaceId, code: &Identity) {
    world.engine().update(id, |held| {
        let Some(stage) = held
            .stages
            .iter_mut()
            .find(|stage| stage.name == code.stage)
        else {
            return flume_core::Step::Keep(());
        };
        stage.state = StageState::Starting;
        if let Some(start) = stage.start.as_mut() {
            start.observed = None;
            start.prompt = Prompt {
                text: start.prompt.text.clone(),
                ..Prompt::default()
            };
            start.begun_at = None;
        }
        flume_core::Step::Write(())
    });
    world.agent.set_started(code, Reading::No);
}

/// The held-state spec's scenario "A start starting when its host
/// stopped": the rebuilt core's host start alone, with no settle, closes it
/// never begun, and the room it frees starts the fix waiting for it
/// (every-step-of-a-start-reads-whether-its-agent-lives-first).
fn a_start_starting_when_its_host_stopped(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_bound(Some(1));
    let one = fix_begun(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    starting_when_stopped(&world, &one, &code);
    launched(&world.engine().launch(&launch("fix", "two", Some("y"))))?;
    let two = World::id("fix", "two");
    ensure_eq!(
        world.stage_state(&two, "code"),
        Some(StageState::WaitingForRoom),
        "the second fix's code before the restart"
    );
    world.restart();
    world.terminal.forget_all();
    world.terminal.log.clear();
    world.engine().on_host_start();
    ensure_eq!(
        world.stage_state(&one, "code"),
        Some(StageState::NeverBegun),
        "the first fix's code after the host's start"
    );
    ensure!(
        world
            .held(&one)
            .and_then(|held| held.stages[0].start.clone())
            .is_some_and(|start| start.exited()),
        "the first fix's start holds no room"
    );
    ensure!(
        world
            .stage_state(&two, "code")
            .is_some_and(StageState::running),
        "the second fix's code after the host's start: {:?}",
        world.stage_state(&two, "code")
    );
    ensure_eq!(
        (world.terminal.log.count("close"), world.queue_running()),
        (0, 1),
        "the agents closed, and those running"
    );
    let waiting = world.status(&one)?.waiting_on;
    ensure_eq!(
        waiting
            .as_ref()
            .map(|waiting| (waiting.act, waiting.stage.as_deref())),
        Some((Act::Retry, Some("code"))),
        "what the first fix waits on its caller for"
    );
    Ok(())
}

/// The held-state spec's scenario "A reboot while code starts, its pane
/// brought back bare": the host's start closes code never begun, exited by
/// the reboot, and ends the agent the terminal brought back in its pane
/// once quiet, sending it nothing
/// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
fn a_reboot_while_code_starts(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    starting_when_stopped(&world, &id, &code);
    world.host.reboot();
    world.restart();
    world.terminal.forget_all();
    world.agent.bring_back_bare(&code);
    world.terminal.log.clear();
    let sent = world.terminal.sent_to(&code).len();
    world.engine().on_host_start();
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::NeverBegun),
        "code after the host's start"
    );
    ensure_eq!(
        world
            .held(&id)
            .and_then(|held| held.stages[0].start.clone())
            .and_then(|start| start.observed)
            .map(|observed| observed.observation),
        Some(Observation::Exited {
            exit: Exit::Rebooted
        }),
        "code's start"
    );
    ensure_eq!(
        (
            world.terminal.log.of("close"),
            world.terminal.sent_to(&code).len(),
            world.queue_running()
        ),
        (vec![format!("close {code}")], sent, 0),
        "the agents closed, what the bare agent was sent and the agents running"
    );
    Ok(())
}

/// The held-state spec's scenario "A bare agent in a never-begun code
/// stage's pane": the settle that closes code never begun leaves the bare
/// agent working in its pane, and the settle that reads it quiet ends it,
/// neither sending it anything
/// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages,
/// flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
fn a_bare_agent_in_a_never_begun_code_stages_pane(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    starting_when_stopped(&world, &id, &code);
    world.restart();
    world.terminal.forget_all();
    world.agent.bring_back_bare(&code);
    world.terminal.set_state(&code, AgentState::Working);
    world.terminal.log.clear();
    let sent = world.terminal.sent_to(&code).len();
    world.settle(&id);
    ensure_eq!(
        (
            world.stage_state(&id, "code"),
            world.terminal.log.of("close"),
            world.terminal.sent_to(&code).len()
        ),
        (Some(StageState::NeverBegun), vec![], sent),
        "code, the agents closed and what the bare agent was sent at the first settle"
    );
    world.terminal.set_state(&code, AgentState::Waiting);
    world.settle(&id);
    ensure_eq!(
        (
            world.terminal.log.of("close"),
            world.terminal.sent_to(&code).len()
        ),
        (vec![format!("close {code}")], sent),
        "the agents closed and what the bare agent was sent at the second settle"
    );
    Ok(())
}

/// The held-state spec's scenario "A bare agent in a never-begun talk's
/// pane": the settles leave it in talk's pane, sent nothing, and status
/// gives it; a retry waits while it stands, opening nothing; and the
/// caller's stop ends it
/// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
fn a_bare_agent_in_a_never_begun_talks_pane(_: &()) -> Outcome {
    let world = World::new();
    let id = talking(&world)?;
    starting_when_stopped(&world, &id, &talk(1));
    world.restart();
    world.terminal.forget_all();
    world.agent.bring_back_bare(&talk(1));
    world.terminal.log.clear();
    let sent = world.terminal.sent_to(&talk(1)).len();
    for _ in 0..3 {
        world.settle(&id);
    }
    ensure_eq!(
        (
            world.stage_state(&id, "talk"),
            world.terminal.log.of("close"),
            world.terminal.sent_to(&talk(1)).len()
        ),
        (Some(StageState::NeverBegun), vec![], sent),
        "talk, the agents closed and what the bare agent was sent over three settles"
    );
    let agent = world
        .status(&id)?
        .agent
        .ok_or("status gives no agent of talk's")?;
    ensure!(
        agent.left_in_pane && agent.identity == talk(1).to_string(),
        "status gives {agent:?}"
    );
    let status = retry_talk(&world, &id, None, false)?;
    let waiting = status
        .waits_on_session
        .ok_or("the retry's answer says talk waits on nothing")?;
    ensure!(
        waiting.stage == "talk"
            && waiting
                .unread
                .as_deref()
                .is_some_and(|words| words.contains("brought back")),
        "what the retry's answer says talk waits on: {waiting:?}"
    );
    world.settle(&id);
    ensure_eq!(
        (
            world.terminal.log.count("open"),
            world.stage_state(&id, "talk")
        ),
        (0, Some(StageState::WaitingForRoom)),
        "the agents opened and talk after the retry's settle"
    );
    taken(&world.engine().stop(&id, false))?;
    ensure_eq!(
        (
            world.terminal.log.of("close"),
            world.terminal.sent_to(&talk(1)).len()
        ),
        (vec![format!("close {}", talk(1))], sent),
        "the agents closed and what the bare agent was sent once stopped"
    );
    Ok(())
}

/// The held-state spec's scenario "A later retry beside a left agent":
/// each retry before talk's next start is made waits while the agent
/// stands, for a talk closed never begun and for a lost one, which still
/// waits to carry its conversation; the hold ends the first wait, and its
/// retry waits again. Once the agent exits, talk starts once
/// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
fn every_retry_beside_a_left_agent(_: &()) -> Outcome {
    for begun in [false, true] {
        let world = World::new();
        let id = if begun {
            brought_back_bare(&world)?
        } else {
            let id = talking(&world)?;
            starting_when_stopped(&world, &id, &talk(1));
            world.restart();
            world.terminal.forget_all();
            world.agent.bring_back_bare(&talk(1));
            world.settle(&id);
            id
        };
        world.terminal.log.clear();
        let waits = |after: &str| -> Outcome {
            world.settle(&id);
            ensure_eq!(
                (
                    world.terminal.log.count("open"),
                    world.terminal.log.count("close"),
                    world.stage_state(&id, "talk")
                ),
                (0, 0, Some(StageState::WaitingForRoom)),
                format!("the agents opened and closed, and talk, begun {begun}, after {after}")
            );
            Ok(())
        };
        for (words, after) in [(None, "a retry"), (Some("go on"), "a second retry")] {
            let status = retry_talk(&world, &id, words, false)?;
            ensure!(
                status.waits_on_session.is_some(),
                "begun {begun}, the answer of {after} says talk waits on nothing"
            );
            waits(after)?;
        }
        let carry = world
            .held(&id)
            .and_then(|held| held.stages[0].room.clone())
            .and_then(|room| room.carry)
            .map(|carry| (carry.start, carry.cause));
        ensure_eq!(
            carry,
            begun.then(|| (talk(1), CarryCause::Lost)),
            format!("what talk, begun {begun}, waits to carry after a second retry")
        );
        taken(&world.engine().hold(
            &id,
            HoldOn::Stage {
                stage: "talk".into(),
            },
            "not yet",
            None,
            None,
        ))?;
        retry_talk(&world, &id, None, false)?;
        waits("a hold's retry")?;
        world.terminal.kill(&talk(1));
        world.settle(&id);
        ensure_eq!(
            world.terminal.log.count("open"),
            1,
            format!("the agents opened for talk, begun {begun}, once the left agent exited")
        );
    }
    Ok(())
}

/// The held-state spec's scenario "A terminal that holds no agent": the
/// terminal reads every state unknown and refuses every close, as the
/// printed command does, and an exited start's watch says nothing stands
/// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
fn a_retry_under_a_terminal_that_holds_no_agent(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    world.terminal.holds_nothing();
    world.terminal.kill(&code);
    world.settle(&id);
    world.terminal.log.clear();
    let answer = world.engine().retry(&id, Retry::Current, None, false);
    ensure!(
        answer.refusal().is_none(),
        "code's retry was refused: {answer:?}"
    );
    ensure_eq!(
        (
            world.terminal.log.count("open"),
            world.terminal.log.count("close")
        ),
        (1, 0),
        "the agents code's retry opened and closed"
    );
    for begun in [false, true] {
        let world = World::new();
        let id = talking(&world)?;
        if !begun {
            starting_when_stopped(&world, &id, &talk(1));
        }
        world.terminal.holds_nothing();
        world.terminal.kill(&talk(1));
        for _ in 0..2 {
            world.settle(&id);
        }
        let state = if begun {
            StageState::Lost
        } else {
            StageState::NeverBegun
        };
        let left = world
            .held(&id)
            .and_then(|held| held.stages[0].end.clone())
            .map(|end| end.left_in_pane);
        ensure_eq!(
            (world.stage_state(&id, "talk"), left),
            (Some(state), Some(false)),
            "talk, and whether its end says an agent is left in its pane"
        );
        world.terminal.log.clear();
        retry_talk(&world, &id, None, false)?;
        ensure_eq!(
            (
                world.terminal.log.count("open"),
                world.terminal.log.count("close")
            ),
            (1, 0),
            format!("the agents opened and closed by the retry of talk, {state:?}")
        );
    }
    Ok(())
}

/// The held-state spec's scenario "A process the terminal restored after
/// its own restart": the terminal restarts while flume host runs on and
/// restores a session in code's pane, which is never code's agent. The
/// settle reads code lost, ending nothing that works; a retry ends what
/// stands there before code's next start, refused unforced while it works
/// and ending it forced
/// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages,
/// flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
fn an_agent_the_terminal_restores_after_its_own_restart(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    world.agent.bring_back_bare(&code);
    world.terminal.set_state(&code, AgentState::Working);
    world.terminal.log.clear();
    world.settle(&id);
    ensure_eq!(
        (
            world.stage_state(&id, "code"),
            world.terminal.log.of("close"),
            world.queue_running()
        ),
        (Some(StageState::Lost), vec![], 0),
        "code, the agents closed and the agents running after the settle"
    );
    let unforced = world.engine().retry(&id, Retry::Current, None, false);
    let words = unforced
        .refusal()
        .ok_or("the unforced retry was taken")?
        .to_string();
    ensure!(
        words.contains(&code.to_string()),
        "the unforced retry's refusal names the agent: {words}"
    );
    ensure_eq!(
        world.terminal.log.count("open"),
        0,
        "the agents the unforced retry opened"
    );
    let forced = world.engine().retry(&id, Retry::Current, None, true);
    ensure!(
        forced.refusal().is_none(),
        "the forced retry was refused: {forced:?}"
    );
    let log = world.terminal.log.calls();
    let next = World::identity("fix", "one", "code", 2);
    let closed = log.iter().position(|line| *line == format!("close {code}"));
    let opened = log
        .iter()
        .position(|line| line.starts_with(&format!("open {next} ")));
    ensure!(
        matches!((closed, opened), (Some(closed), Some(opened)) if closed < opened),
        "the forced retry's close of the restored agent before code's next open: {log:?}"
    );
    Ok(())
}
