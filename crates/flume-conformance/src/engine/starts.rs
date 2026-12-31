//! A start: it is starting until its agent says it started under its
//! start's identity, no prompt is sent before that word, a start that
//! never says it is reported never begun with what the terminal shows,
//! and what a terminal reads of an agent is taken only as far as the
//! agent's own record bears it out
//! (flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it).
//! A dialog its program shows a person before it takes its prompt
//! holds the start, the place waiting on a person with the dialog's
//! words, and a start read never begun whose agent says it started, or
//! received its prompt, after all goes on as begun.

use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Answer, Retry, QUIET_LIMIT};
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "start: the folder-trust question answered, then the prompt sent only once the agent said it started",
            cites: &["S39", "34", "35", "37", "38", "135"],
            run: s39_started_then_prompted,
        },
        Scenario {
            name: "start: held at a dialog its program shows a person, the place waits on a person with the dialog's words, never begun at no limit and stalled; once answered, the agent says it started and is sent its prompt",
            cites: &["S40", "34", "35", "37", "44", "56", "130", "136"],
            run: s40_held_at_a_dialog,
        },
        Scenario {
            name: "start: at a question flume does not answer that the terminal reads on the screen of an agent it reads waiting, the place waits on a person with its words at the first settle and never begun at no limit, nothing typed; once answered, the start goes on",
            cites: &["S40", "34", "35", "44", "130"],
            run: s40_a_question_read_off_a_waiting_agents_screen,
        },
        Scenario {
            name: "start: held at the bypass warning by a terminal that says so, starting and waiting on a person with the warning's words, never begun, no prompt sent",
            cites: &["S40", "34", "35", "43", "94"],
            run: s40_held_waits_on_a_person,
        },
        Scenario {
            name: "start: read never begun at the stage's limit, its agent then says it started: the stage is its start's after all, a retry refused naming the agent, and its prompt sent",
            cites: &["35", "37", "43", "49", "50"],
            run: never_begun_then_started,
        },
        Scenario {
            name: "prompt: read never begun after two sendings, its agent then says it received the prompt: the stage has begun, nothing sent again",
            cites: &["38", "35", "43"],
            run: never_begun_then_received,
        },
        Scenario {
            name: "start: a program that never comes up within the terminal's bound is never begun with the screen, no prompt sent",
            cites: &["S45", "35", "38", "43", "94"],
            run: s45_never_came_up,
        },
        Scenario {
            name: "start: a start the terminal refuses is never begun at once, its end the terminal's words, no prompt sent",
            cites: &["35", "94"],
            run: refused_at_open,
        },
        Scenario {
            name: "clues: the pane's title follows the stage's state at each settle that changes it, a failed clue logged, nothing read back",
            cites: &["S49", "139", "46", "56"],
            run: s49_clues_follow_the_stage,
        },
        Scenario {
            name: "clues: a change place's code stage working while its change's ticked tasks go from 2 of 5 to 3 is shown once more, its line's short form ending `tasks 3/5 · working`, and not again at a settle that changes nothing",
            cites: &["139", "142", "56", "57"],
            run: the_line_alone_changes,
        },
        Scenario {
            name: "clues: a base's count takes each other agent's last known state",
            cites: &["139", "46", "56"],
            run: a_count_of_last_known_states,
        },
        Scenario {
            name: "identity: an agent's identity names its repository by the id of its common git directory",
            cites: &["33", "29"],
            run: the_identity_names_the_repository_by_its_id,
        },
        Scenario {
            name: "start: an agent that stops before it says it started is never begun at once",
            cites: &["35", "43", "96"],
            run: stopped_before_it_started,
        },
        Scenario {
            name: "start: a caller's stop while the start is starting reports it never begun",
            cites: &["35", "51"],
            run: stopped_while_starting,
        },
        Scenario {
            name: "restart: a session brought back bare says it started nothing, reads lost with its last words and commits, and is ended once quiet",
            cites: &["S41", "31", "43", "45", "77", "135"],
            run: s41_brought_back_bare,
        },
        Scenario {
            name: "state: a finished turn nobody looked at reads waiting: the stage delivers, its agent is ended and the next starts",
            cites: &["S42", "40", "96"],
            run: s42_a_finished_turn,
        },
        Scenario {
            name: "prompt: left typed and never submitted, cleared before the second sending, which is received",
            cites: &["S43", "38", "95"],
            run: s43_a_prompt_left_typed,
        },
        Scenario {
            name: "state: a terminal's blocked with no asking mark reads unknown, and nothing is typed",
            cites: &["90", "37", "96"],
            run: blocked_without_a_mark,
        },
        Scenario {
            name: "start: no prompt is sent while another command still opens the agent, and a start whose opener is gone reads opened",
            cites: &["34", "35", "37", "75"],
            run: opened_by_another_command,
        },
        Scenario {
            name: "state: an agent the terminal cannot read reads lost once its program ends",
            cites: &["134", "96", "45"],
            run: ended_where_the_terminal_reads_nothing,
        },
        Scenario {
            name: "start: each file a command lists under its start's folder is written before the terminal opens the agent, readable by the host's user alone",
            cites: &["196", "16", "17", "88", "128"],
            run: a_file_written_before_the_open,
        },
        Scenario {
            name: "start: a command listing a file outside its start's folder is not opened, naming the file, and nothing is written",
            cites: &["196", "16", "88", "128"],
            run: a_file_outside_the_folder,
        },
    ]
}

/// The fake taking own settings by a file, and the host giving every
/// agent one key.
pub(super) fn one_own_key(world: &World) {
    world.agent.take_own();
    world.host.set_every_agent(Settings {
        programs: std::collections::BTreeMap::from([(
            "agent".to_string(),
            ProgramSettings {
                file: None,
                settings: std::collections::BTreeMap::from([(
                    "line".to_string(),
                    serde_json::json!("a"),
                )]),
            },
        )]),
        ..Settings::default()
    });
}

fn a_file_written_before_the_open(_: &()) -> Outcome {
    let world = World::new();
    one_own_key(&world);
    let id = World::id("fix", "one");
    let code = World::identity("fix", "one", "code", 1);
    let file = flume_fakes::FakeAgent::own_file(&world.store.folder(&id), &code);
    let seen = std::sync::Arc::new(std::sync::Mutex::new(None));
    world.terminal.before_next_open({
        let (store, seen, file) = (world.store.clone(), seen.clone(), file.clone());
        move || *seen.lock().expect("seen") = store.file(&file)
    });
    launched(&world.engine.launch(&launch("fix", "one", Some("mend it"))))?;
    let command = world.terminal.opened(&code).ok_or("code was not opened")?.0;
    let text = command
        .files
        .get(&file)
        .ok_or_else(|| format!("the command lists no {file}: {:?}", command.files))?;
    ensure_eq!(
        seen.lock().expect("seen").clone(),
        Some((text.clone(), 0o600)),
        "the file and its mode when the terminal opened the agent"
    );
    Ok(())
}

fn a_file_outside_the_folder(_: &()) -> Outcome {
    let world = World::new();
    one_own_key(&world);
    let outside = "/host/elsewhere/own.json";
    world.agent.own_file_at(outside);
    let id = World::id("fix", "one");
    launched(&world.engine.launch(&launch("fix", "one", Some("mend it"))))?;
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::NeverBegun),
        "code"
    );
    ensure_eq!(world.store.log.count("write_file"), 0, "files written");
    ensure!(world.store.file(outside).is_none(), "the file written");
    let held = world.held(&id).ok_or("no held state")?;
    ensure!(
        held.failures
            .iter()
            .any(|failure| failure.contains(outside)),
        "the failures: {:?}",
        held.failures
    );
    Ok(())
}

fn agent_status(world: &World, place: &PlaceId) -> Result<flume_core::AgentStatus, String> {
    world
        .status(place)?
        .agent
        .ok_or("no agent in status".into())
}

fn s39_started_then_prompted(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    let code = World::identity("fix", "one", "code", 1);
    world.agent.set_started(&code, Reading::No);
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    let (command, _) = world.terminal.opened(&code).ok_or("not opened")?;
    ensure!(
        command.folder_trust.is_some(),
        "the command names no folder-trust question for the terminal to answer"
    );
    for _ in 0..3 {
        world.settle(&id);
        world.host.advance(60);
    }
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Starting),
        "the code stage before the agent said it started"
    );
    ensure_eq!(world.terminal.log.count("send"), 0, "prompts sent");
    let agent = agent_status(&world, &id)?;
    ensure_eq!(agent.started, Reading::No, "started, as status gives it");
    ensure!(
        agent.screen.is_some(),
        "status gives no screen while the start is starting"
    );
    world.agent.set_started(&code, Reading::Yes);
    world.settle(&id);
    ensure_eq!(world.terminal.log.count("send"), 1, "prompts sent");
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "the code stage"
    );
    ensure_eq!(
        agent_status(&world, &id)?.screen,
        None,
        "the screen once the stage has begun"
    );
    Ok(())
}

/// A dialog as an agent program draws one for a repository's MCP servers.
const MCP_DIALOG: &str = "New MCP server found in .mcp.json: docs\n\n\u{276f} 1. Use this and all future MCP servers in this project\n  2. Use this MCP server\n  3. Continue without using this MCP server";

/// The place's wait on a person to answer the dialog its agent shows in
/// `stage`, with `words`.
fn waits_on_a_dialog(status: &flume_core::PlaceStatus, stage: &str, words: &str) -> Outcome {
    let waiting = status
        .waiting_on
        .clone()
        .ok_or("the place waits on nobody")?;
    ensure_eq!(waiting.act, Act::Answer, "the move it waits on");
    ensure_eq!(waiting.why, Waits::Dialog, "why it waits");
    ensure_eq!(waiting.stage.as_deref(), Some(stage), "the stage");
    ensure_eq!(waiting.words.as_deref(), Some(words), "the dialog's words");
    let agent = status.agent.clone().ok_or("no agent in status")?;
    ensure_eq!(agent.dialog.as_deref(), Some(words), "the agent's dialog");
    Ok(())
}

fn s40_held_at_a_dialog(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    let code = World::identity("fix", "one", "code", 1);
    world.agent.set_started(&code, Reading::No);
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world.terminal.set_state(&code, AgentState::Asking);
    world.terminal.set_screen(&code, Some(MCP_DIALOG));
    world.settle(&id);
    let status = world.status(&id)?;
    ensure_eq!(
        status.agent.as_ref().map(|agent| agent.state),
        Some(AgentState::Unknown),
        "a dialog no mark names, as status reads the agent"
    );
    waits_on_a_dialog(&status, "code", MCP_DIALOG)?;
    world.host.advance(QUIET_LIMIT + 1);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Starting),
        "the start past the stage's limit"
    );
    let status = world.status(&id)?;
    waits_on_a_dialog(&status, "code", MCP_DIALOG)?;
    ensure!(
        status.stalled,
        "a dialog unanswered past the bound is not said stalled"
    );
    ensure!(
        status
            .ends
            .iter()
            .all(|end| !matches!(end.end.of, EndOf::Stage { .. })),
        "a stage's end was recorded: {:?}",
        status.ends
    );
    ensure!(
        world.terminal.sent_to(&code).is_empty(),
        "flume typed into the dialog"
    );
    world.terminal.set_state(&code, AgentState::Waiting);
    world.agent.set_started(&code, Reading::Yes);
    world.settle(&id);
    ensure_eq!(world.terminal.log.count("send"), 1, "prompts sent");
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "the stage once a person answered the dialog"
    );
    let status = world.status(&id)?;
    ensure_eq!(status.waiting_on, None, "what the place waits on");
    ensure_eq!(
        status.agent.and_then(|agent| agent.dialog),
        None,
        "the agent's dialog"
    );
    Ok(())
}

fn s40_a_question_read_off_a_waiting_agents_screen(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    let code = World::identity("fix", "one", "code", 1);
    world.agent.set_started(&code, Reading::No);
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world.terminal.set_state(&code, AgentState::Waiting);
    let words = "Trust another folder?\n\u{276f} No\n  Yes";
    world.terminal.hold_at_question(&code, Some(words));
    world.settle(&id);
    let since = world.host.now();
    waits_on_a_dialog(&world.status(&id)?, "code", words)?;
    world.host.advance(QUIET_LIMIT + 1);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Starting),
        "the start past the stage's limit"
    );
    let status = world.status(&id)?;
    waits_on_a_dialog(&status, "code", words)?;
    ensure_eq!(
        status.waiting_on.and_then(|on| on.since),
        Some(since),
        "since when the place waits"
    );
    ensure!(
        world.terminal.sent_to(&code).is_empty(),
        "flume typed into the question"
    );
    world.terminal.hold_at_question(&code, None);
    world.agent.set_started(&code, Reading::Yes);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "the stage once a person answered"
    );
    ensure_eq!(
        world.status(&id)?.waiting_on,
        None,
        "what the place waits on"
    );
    Ok(())
}

fn s40_held_waits_on_a_person(_: &()) -> Outcome {
    let world = World::new();
    let warning = "WARNING: the agent runs in Bypass Permissions mode";
    world.terminal.hold_opens(warning);
    let id = World::id("fix", "one");
    let code = World::identity("fix", "one", "code", 1);
    world.agent.set_started(&code, Reading::No);
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    for _ in 0..2 {
        ensure_eq!(
            world.stage_state(&id, "code"),
            Some(StageState::Starting),
            "the code stage held at the warning"
        );
        waits_on_a_dialog(&world.status(&id)?, "code", warning)?;
        world.settle(&id);
        world.host.advance(60);
    }
    ensure_eq!(world.terminal.log.count("send"), 0, "prompts sent");
    ensure_eq!(world.status(&id)?.stages[0].end, None, "the stage's end");
    Ok(())
}

fn never_begun_then_started(_: &()) -> Outcome {
    let world = World::new();
    world.engine.settle_every(30);
    let id = World::id("fix", "one");
    let code = World::identity("fix", "one", "code", 1);
    world.agent.set_started(&code, Reading::No);
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    // Something holds the agent at work, so it is not quiet and no settle
    // ends it once never begun
    // (flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
    world.terminal.set_state(&code, AgentState::Working);
    world.host.advance(QUIET_LIMIT);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::NeverBegun),
        "the start at the stage's limit"
    );
    ensure_eq!(
        world.status(&id)?.waiting_on.map(|waiting| waiting.why),
        Some(Waits::NeverBegun),
        "what the place waits on"
    );
    // A person answers what held the agent, and it says it started and
    // waits, with no settle since: the retry reads it so itself.
    world.agent.set_started(&code, Reading::Yes);
    world.terminal.set_state(&code, AgentState::Waiting);
    let reason = refused(&world.engine().retry(&id, Retry::Current, None, true))?;
    ensure!(
        reason.contains(&code.to_string()) && reason.contains("flume stop"),
        "the refusal names not the agent and its stop: {reason}"
    );
    ensure_eq!(world.terminal.log.count("close"), 0, "agents closed");
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    world.engine().settle(Some(&id));
    ensure_eq!(world.terminal.sent_to(&code).len(), 1, "prompts sent");
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "the stage once its agent said it started"
    );
    let status = world.status(&id)?;
    ensure_eq!(status.stages[0].end, None, "the stage's end");
    ensure_eq!(status.waiting_on, None, "what the place waits on");
    ensure!(
        status.ends.iter().any(|end| matches!(
            &end.end.of,
            EndOf::Stage {
                state: StageState::NeverBegun,
                ..
            }
        )),
        "the never-begun end read earlier is gone from the record"
    );
    Ok(())
}

fn never_begun_then_received(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    let code = World::identity("fix", "one", "code", 1);
    world.agent.receives_at(&code, None);
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    // The agent works once its prompt's second sending is typed, a minute
    // after the first, so it is not quiet and no settle ends it once never
    // begun (flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
    world
        .terminal
        .schedule(&code, world.host.now() + 61, AgentState::Working);
    for _ in 0..3 {
        world.host.advance(60);
        world.settle(&id);
    }
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::NeverBegun),
        "the prompt after two sendings not received"
    );
    world.agent.receives_at(&code, Some(1));
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "the stage once its agent said it received the prompt"
    );
    ensure_eq!(world.terminal.sent_to(&code).len(), 2, "prompts sent");
    Ok(())
}

fn stopped_before_it_started(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    let code = World::identity("fix", "one", "code", 1);
    world.agent.set_started(&code, Reading::No);
    world.agent.set_last_words(&code, "Invalid API key");
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world
        .terminal
        .set_screen(&code, Some("Invalid API key · Please run /login"));
    world.terminal.kill(&code);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::NeverBegun),
        "the start whose program ended with no word"
    );
    let end = world.status(&id)?.stages[0].end.clone().ok_or("no end")?;
    ensure_eq!(
        end.last_words.as_deref(),
        Some("Invalid API key"),
        "the last words the end carries"
    );
    ensure!(end.screen.is_some(), "the end carries no screen");
    ensure_eq!(world.terminal.log.count("send"), 0, "prompts sent");
    Ok(())
}

fn stopped_while_starting(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    let code = World::identity("fix", "one", "code", 1);
    world.agent.set_started(&code, Reading::No);
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    let answer = world.engine().stop(&id, false);
    ensure!(
        answer.refusal().is_none(),
        "the stop was refused: {answer:?}"
    );
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::NeverBegun),
        "the start a caller stopped while it was starting"
    );
    let end = world.status(&id)?.stages[0].end.clone().ok_or("no end")?;
    ensure!(end.screen.is_some(), "the end carries no screen");
    Ok(())
}

fn s41_brought_back_bare(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("build", Some(Deliverable::TasksTicked), "one")?;
    let code = World::identity("build", "one", "work", 1);
    let commit = world.tick("build/one", "one", 2, 5);
    world.terminal.set_state(&code, AgentState::Working);
    world.settle(&id);
    world.restart();
    world.terminal.forget_all();
    world.terminal.resume(&code);
    world.terminal.set_state(&code, AgentState::Working);
    world.agent.set_started(&code, Reading::No);
    world.agent.set_last_words(&code, "Halfway through the fix");
    world.engine().settle(None);
    ensure_eq!(
        world.stage_state(&id, "work"),
        Some(StageState::Lost),
        "a stage whose agent came back saying nothing of its start"
    );
    let end = world.status(&id)?.stages[0].end.clone().ok_or("no end")?;
    ensure_eq!(
        end.last_words.as_deref(),
        Some("Halfway through the fix"),
        "the last words the end carries"
    );
    ensure_eq!(end.commits, vec![commit], "the commits the end carries");
    ensure_eq!(
        world.terminal.log.count("close"),
        0,
        "agents ended while working"
    );
    world.terminal.set_state(&code, AgentState::Waiting);
    world.engine().settle(None);
    ensure_eq!(
        world.terminal.log.count("close"),
        1,
        "the resumed agent, ended once quiet"
    );
    ensure!(
        world.held(&id).is_some_and(|held| held
            .stages
            .iter()
            .all(|stage| stage.start.as_ref().is_none_or(|start| start.exited()))),
        "a start stays live after its agent was ended"
    );
    Ok(())
}

fn s42_a_finished_turn(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(
        REPOSITORY,
        vec![kind(
            "two",
            false,
            vec![
                stage("code", Some(Deliverable::Commits), "{{brief}}"),
                stage("review", Some(Deliverable::Commits), "{{brief}}"),
            ],
        )],
    );
    let id = World::id("two", "one");
    let code = World::identity("two", "one", "code", 1);
    launched(&world.engine.launch(&launch("two", "one", Some("x"))))?;
    world.settle(&id);
    world.terminal.set_state(&code, AgentState::Working);
    world.commit("two/one", &["fix.rs"]);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "a working agent's stage"
    );
    world.terminal.set_state(&code, AgentState::Waiting);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Delivered),
        "the code stage"
    );
    ensure_eq!(world.terminal.log.count("close"), 1, "agents ended");
    ensure!(
        matches!(
            world.stage_state(&id, "review"),
            Some(StageState::Starting | StageState::Started | StageState::Begun)
        ),
        "the review stage did not start: {:?}",
        world.stage_state(&id, "review")
    );
    Ok(())
}

fn s43_a_prompt_left_typed(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    let code = World::identity("fix", "one", "code", 1);
    world.agent.receives_at(&code, Some(2));
    world.terminal.comes_up(AgentState::Unknown);
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world.terminal.set_state(&code, AgentState::Waiting);
    world.terminal.leaves_next_typed(&code);
    world.settle(&id);
    let prompt = world.prompt(&id, &code).ok_or("no prompt")?;
    ensure_eq!(
        world.terminal.sent_to(&code),
        vec![prompt.clone(), prompt],
        "the sendings"
    );
    ensure_eq!(
        world.terminal.typed(&code),
        Some((String::new(), 1)),
        "what is left typed, and how often a send cleared it"
    );
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "the code stage"
    );
    Ok(())
}

fn blocked_without_a_mark(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    let code = World::identity("fix", "one", "code", 1);
    world.terminal.comes_up(AgentState::Asking);
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world.settle(&id);
    ensure_eq!(world.terminal.log.count("send"), 0, "prompts sent");
    let agent = agent_status(&world, &id)?;
    ensure_eq!(agent.state, AgentState::Unknown, "the agent's state");
    ensure_eq!(agent.asking, Reading::No, "the agent's mark");
    let key = world.message(&id, "ops", "go on")?;
    world.settle(&id);
    ensure_eq!(world.handovers(&key), vec![], "the message's hand-overs");
    ensure!(
        world.terminal.sent_to(&code).is_empty(),
        "flume typed into a dialog it cannot name"
    );
    world.agent.set_asking(&code, Reading::Yes);
    ensure_eq!(
        agent_status(&world, &id)?.state,
        AgentState::Asking,
        "the agent's state, with the mark"
    );
    Ok(())
}

fn opened_by_another_command(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    let code = World::identity("fix", "one", "code", 1);
    world.terminal.comes_up(AgentState::Unknown);
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    let mut held = world.held(&id).ok_or("no place")?;
    let start = held.stages[0].start.as_mut().ok_or("no start")?;
    ensure_eq!(
        start.opening,
        None,
        "the opener, once the launch's open answered"
    );
    // As a retry's start stands while its command's open still brings
    // the program up: the agent said it started and the terminal reads
    // it waiting before it has drawn.
    let opener = world.host.another_command();
    start.opening = Some(opener.clone());
    world.seed(&id, held);
    world.terminal.set_state(&code, AgentState::Waiting);
    world.settle(&id);
    ensure_eq!(
        world.terminal.log.count("send"),
        0,
        "prompts sent while another command opens the agent"
    );
    world.host.end_command(&opener);
    world.settle(&id);
    ensure_eq!(
        world.terminal.log.count("send"),
        1,
        "prompts sent once its opener is gone"
    );
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "the code stage"
    );
    Ok(())
}

fn ended_where_the_terminal_reads_nothing(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    let code = World::identity("fix", "one", "code", 1);
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world.settle(&id);
    world.terminal.set_state(&code, AgentState::Unknown);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "a stage whose agent the terminal cannot read"
    );
    world.terminal.kill(&code);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Lost),
        "a stage whose agent's program ended"
    );
    match world.engine.status(Some(&id)) {
        Answer::Status { places, .. } => ensure!(
            places[0].agent.is_none(),
            "a lost stage's agent still reads live"
        ),
        other => return Err(format!("status answered {other:?}")),
    }
    Ok(())
}

/// A start the terminal reads never come up: never begun at once, with
/// the screen it gave, no prompt sent, then or at a later settle.
fn never_begun_at_open(world: &World, screen: &str) -> Outcome {
    let id = World::id("fix", "one");
    let code = World::identity("fix", "one", "code", 1);
    world.agent.set_started(&code, Reading::No);
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::NeverBegun),
        "the code stage once the terminal answered"
    );
    for _ in 0..2 {
        world.settle(&id);
        world.host.advance(60);
    }
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::NeverBegun),
        "the code stage after two settles"
    );
    ensure_eq!(world.terminal.log.count("send"), 0, "prompts sent");
    let status = world.status(&id)?;
    let end = status.stages[0].end.clone().ok_or("no end in status")?;
    ensure_eq!(end.screen.as_deref(), Some(screen), "the end's screen");
    Ok(())
}

fn s45_never_came_up(_: &()) -> Outcome {
    let world = World::new();
    let screen = "zsh: command not found: agent";
    world.terminal.opens_never_come_up(screen);
    never_begun_at_open(&world, screen)
}

/// A start whose open the terminal refuses: never begun at once, its end
/// the terminal's words as status gives it, and no prompt sent.
fn refused_at_open(_: &()) -> Outcome {
    let world = World::new();
    let words = "the terminal ran a shell of its own in the pane, so flume typed nothing";
    world.terminal.refuse_opens(words);
    let id = World::id("fix", "one");
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::NeverBegun),
        "the code stage once the terminal refused it"
    );
    ensure_eq!(world.terminal.log.count("send"), 0, "prompts sent");
    let status = world.status(&id)?;
    let end = status.stages[0].end.clone().ok_or("no end in status")?;
    ensure!(
        end.words
            .as_deref()
            .is_some_and(|said| said.contains(words)),
        "the end's words: {:?}",
        end.words
    );
    Ok(())
}

/// Three fixes on main, the first's agent asking and the others' at work,
/// each settled, the first last.
fn three_on_main(world: &World) -> Result<[PlaceId; 3], String> {
    world.keep_watch();
    for name in ["one", "two", "three"] {
        launched(&world.engine.launch(&launch("fix", name, Some("x"))))?;
        world.settle(&World::id("fix", name));
        let code = World::identity("fix", name, "code", 1);
        world.terminal.set_state(&code, AgentState::Working);
    }
    let asks = World::identity("fix", "one", "code", 1);
    world.agent.set_asking(&asks, Reading::Yes);
    world.terminal.set_state(&asks, AgentState::Asking);
    let places = ["one", "two", "three"].map(|name| World::id("fix", name));
    for place in places.iter().rev() {
        world.settle(place);
    }
    Ok(places)
}

/// The base's count that the last show of `place` gave.
fn count_shown(world: &World, place: &PlaceId) -> Result<BaseCount, String> {
    let shown = world.terminal.shown();
    let of = shown.into_iter().rev().find(|(at, _)| *at == place.0);
    Ok(of.ok_or("nothing was shown of the place")?.1.base)
}

/// stage-runs' "Three places on one base" and "After a restart and after an
/// exit".
fn a_count_of_last_known_states(_: &()) -> Outcome {
    let world = World::new();
    let [_, two, _] = three_on_main(&world)?;
    world.terminal.log.clear();
    world.settle(&two);
    let count = count_shown(&world, &two)?;
    ensure_eq!((count.asking, count.running), (1, 2), "asking and running");
    let own = World::identity("fix", "two", "code", 1);
    ensure_eq!(
        world.terminal.log.of("state"),
        vec![format!("state {own}")],
        "the agents whose state was asked"
    );

    let memory = std::sync::Arc::new(flume_core::Watches::default());
    world.engine().with_watches(memory).settle(Some(&two));
    let count = count_shown(&world, &two)?;
    ensure_eq!(
        (count.asking, count.running),
        (0, 3),
        "asking and running with nothing known of the others"
    );

    let world = World::new();
    let [one, two, _] = three_on_main(&world)?;
    world.settle(&two);
    let count = count_shown(&world, &two)?;
    ensure_eq!(count.asking, 1, "asking before the exit");
    world
        .terminal
        .kill(&World::identity("fix", "one", "code", 1));
    world.settle(&one);
    world.settle(&two);
    let count = count_shown(&world, &two)?;
    ensure_eq!(
        (count.asking, count.running),
        (0, 2),
        "asking and running once the asking agent exited"
    );
    Ok(())
}

fn s49_clues_follow_the_stage(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    let code = World::identity("fix", "one", "code", 1);
    world.agent.set_started(&code, Reading::No);
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world.settle(&id);
    world.agent.set_started(&code, Reading::Yes);
    world.terminal.set_state(&code, AgentState::Waiting);
    world.settle(&id);
    world.terminal.set_state(&code, AgentState::Working);
    world.settle(&id);
    world.settle(&id);
    world.agent.set_asking(&code, Reading::Yes);
    world.terminal.set_state(&code, AgentState::Asking);
    world.settle(&id);
    let titles: Vec<String> = world
        .terminal
        .shown()
        .into_iter()
        .map(|(_, clues)| format!("{} · {}", clues.stage, clues.state))
        .collect();
    ensure_eq!(
        titles,
        vec![
            "code · starting".to_string(),
            "code · waiting".to_string(),
            "code · working".to_string(),
            "code · asking".to_string(),
        ],
        "the titles shown, once per change"
    );
    let (_, last) = world.terminal.shown().pop().ok_or("nothing shown")?;
    ensure_eq!(
        last.agent,
        Some(code.clone()),
        "the agent the clues are beside"
    );
    ensure_eq!(
        last.base.to_string(),
        "0 running · 1 asking · 0 waiting on caller · 0 stalled",
        "the base's count"
    );
    world.terminal.shows_fail(true);
    world.terminal.set_state(&code, AgentState::Working);
    world.agent.set_asking(&code, Reading::No);
    world.settle(&id);
    ensure_eq!(
        world.host.logged.count("the"),
        1,
        "the failed clue logged once"
    );
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "the stage after a clue failed"
    );
    Ok(())
}

/// The line alone changes: a change place's code stage keeps working
/// while the change at its head goes from 2 tasks ticked of 5 to 3, a
/// settle at each. The terminal's show is called once more, its title the
/// same and its line's short form ending `tasks 3/5 · working`, and not
/// again at a settle that changes nothing, since a settle shows the clues
/// only when it changes one of them.
fn the_line_alone_changes(_: &()) -> Outcome {
    const FIVE: &[(&str, &str, usize)] = &[("1", "One", 4), ("2", "Two", 1)];
    let world = World::new();
    let id = super::place_line::code_of_change(&world, "parser", FIVE)?;
    let code = World::identity("change", "parser", "code", 1);
    world.terminal.set_state(&code, AgentState::Working);
    world.tick_groups("change/parser", "parser", FIVE, 2);
    world.settle(&id);
    let (_, two) = world.terminal.shown().pop().ok_or("nothing shown")?;
    ensure_eq!(
        (two.stage.as_str(), two.state.as_str(), two.line.as_str()),
        (
            "code 1/2",
            "working",
            "code 1/2 · run 1 · tasks 2/5 · working"
        ),
        "the clues at 2 of 5"
    );
    let shown = world.terminal.shown().len();
    world.tick_groups("change/parser", "parser", FIVE, 3);
    world.settle(&id);
    ensure_eq!(
        world.terminal.shown().len(),
        shown + 1,
        "shows once the line changed"
    );
    let (_, three) = world.terminal.shown().pop().ok_or("nothing shown")?;
    ensure_eq!(
        (
            three.stage.as_str(),
            three.state.as_str(),
            three.line.as_str()
        ),
        (
            "code 1/2",
            "working",
            "code 1/2 · run 1 · tasks 3/5 · working"
        ),
        "the clues at 3 of 5"
    );
    world.settle(&id);
    ensure_eq!(
        world.terminal.shown().len(),
        shown + 1,
        "shows after a settle that changed nothing"
    );
    Ok(())
}

fn the_identity_names_the_repository_by_its_id(_: &()) -> Outcome {
    let world = World::new();
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    let (command, _) = world
        .terminal
        .opened(&World::identity("fix", "one", "code", 1))
        .ok_or("not opened under the identity named by the repository's id")?;
    let identity = command
        .env
        .get("AGENT_IDENTITY")
        .ok_or("no identity in the command")?;
    let id = flume_core::repository_id("/repository/.git");
    ensure_eq!(
        identity.split(':').nth(1),
        Some(id.as_str()),
        "the repository's part of the identity"
    );
    ensure_eq!(
        identity.split(':').nth(1).map(str::len),
        Some(12),
        "the id's length"
    );
    ensure!(
        !identity.contains(REPOSITORY),
        "the identity names the path"
    );
    Ok(())
}
