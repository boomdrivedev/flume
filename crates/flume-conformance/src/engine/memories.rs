//! What an agent's session remembers of earlier ones: `memories`, one more
//! setting of an agent, resolved whole by itself through the eight layers,
//! off by default, for a place's agent and a standing role's talk alike; and
//! what each program does with it, in the start's record and in status
//! (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name,
//! an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order).

use super::account_pools::fix_in;
use super::agent_settings::{for_every_stage, for_stage, to_code, to_verify};
use super::standing_roles::ops_woken;
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_fakes::FakeAgent;
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "memories: Memories with a list: the host gives memories = program and no servers, and a fix's agent starts with its list and with memories on",
            cites: &["32"],
            run: with_a_list,
        },
        Scenario {
            name: "memories: The person's setup without memories: the host gives servers = account alone, and a fix's agent starts with its person's setup and with memories off, from default",
            cites: &["32"],
            run: the_persons_setup_without,
        },
        Scenario {
            name: "memories: A place's agent and a standing role's: no layer gives it, and a fix's agent and a role's talk each start with memories off, from default",
            cites: &["32"],
            run: a_places_agent_and_a_standing_roles,
        },
        Scenario {
            name: "memories: A standing role that remembers: the host gives the kind desk memories = program, and its talk starts and resumes with them on, from host-kind, a fix's agent with them off",
            cites: &["32"],
            run: a_standing_role_that_remembers,
        },
        Scenario {
            name: "memories: The host before a repository: the host gives off and the repository program, and an agent there starts with them off, from host",
            cites: &["32"],
            run: the_host_before_a_repository,
        },
        Scenario {
            name: "memories: A repository where the host says nothing: the repository gives program, and an agent there starts with them on, from repository",
            cites: &["32"],
            run: a_repository_where_the_host_says_nothing,
        },
        Scenario {
            name: "memories: A kind and a stream of the host's: a change in the stream work starts with them on, from host-stream, and a fix with them off, from host-kind",
            cites: &["32"],
            run: a_kind_and_a_stream,
        },
        Scenario {
            name: "memories: A stage with settings of its own: verify's table gives an effort alone, and verify starts with memories on, from host",
            cites: &["32"],
            run: a_stage_with_settings_of_its_own,
        },
        Scenario {
            name: "memories: A program with no such notes: memories is program and the program saves none, and the agent starts, its start and status saying so",
            cites: &["32"],
            run: a_program_with_no_such_notes,
        },
        Scenario {
            name: "memories: A program that flume knows no way for: memories is off and the profile knows no way, and the agent starts, its start and status saying that it was not passed",
            cites: &["32"],
            run: a_program_flume_knows_no_way_for,
        },
    ]
}

/// Settings giving `memories` alone.
fn memories(memories: Memories) -> Settings {
    Settings {
        memories: Some(memories),
        ..Settings::default()
    }
}

/// The agent `agent` of the place `id` was started with `expected`, which
/// status gives from `layer`.
fn started_with(
    world: &World,
    id: &PlaceId,
    agent: &Identity,
    expected: Memories,
    layer: Layer,
) -> Outcome {
    ensure!(
        world.terminal.opened(agent).is_some(),
        "{agent} was not opened"
    );
    ensure_eq!(
        world.agent.remembers(agent),
        Some(expected),
        format!("what {agent} was started with")
    );
    let status = world.status(id)?.agent.ok_or("no agent")?;
    ensure_eq!(
        status.settings.from.get("memories"),
        Some(&Given {
            layer,
            value: expected.word().into(),
            file: None,
        }),
        format!("what status gives of {agent}")
    );
    ensure_eq!(
        status.settings.settings.memories,
        Some(expected),
        format!("the settings of {agent}")
    );
    Ok(())
}

/// The first code agent of the fix `name`.
fn code_of(name: &str) -> Identity {
    World::identity("fix", name, "code", 1)
}

/// What the profile answered of its program's notes, as status gives it.
fn way(world: &World, id: &PlaceId) -> Result<Option<MemoriesWay>, String> {
    Ok(world
        .status(id)?
        .agent
        .ok_or("no agent")?
        .session_contents
        .ok_or("no session_contents")?
        .memories)
}

fn with_a_list(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_every_agent(memories(Memories::Program));
    let id = fix_in(&world, None, "one")?;
    let held = world.agent.given(&code_of("one")).ok_or("no command")?;
    ensure_eq!(held.from, Servers::Listed, "whose setup code holds");
    ensure!(!held.tools.is_empty(), "code was given no list of tools");
    started_with(&world, &id, &code_of("one"), Memories::Program, Layer::Host)
}

fn the_persons_setup_without(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_servers(Servers::Account);
    let id = fix_in(&world, None, "one")?;
    let held = world.agent.given(&code_of("one")).ok_or("no command")?;
    ensure_eq!(held.from, Servers::Account, "whose setup code holds");
    started_with(&world, &id, &code_of("one"), Memories::Off, Layer::Default)
}

fn a_places_agent_and_a_standing_roles(_: &()) -> Outcome {
    let world = World::new();
    let fix = fix_in(&world, None, "two")?;
    started_with(&world, &fix, &code_of("two"), Memories::Off, Layer::Default)?;
    let desk = ops_woken(&world)?;
    let talk = World::identity("desk", "east-ops", "talk", 1);
    started_with(&world, &desk, &talk, Memories::Off, Layer::Default)
}

fn a_standing_role_that_remembers(_: &()) -> Outcome {
    let world = World::new();
    world
        .host
        .set_settings(None, "desk", for_every_stage(memories(Memories::Program)));
    world
        .agent
        .set_session(&World::identity("desk", "east-ops", "talk", 1), "s-1");
    world.agent.carry_to(
        FakeAgent::LOGIN,
        Carry::Yes {
            session: "s-1".into(),
        },
    );
    let desk = ops_woken(&world)?;
    let talk = |start| World::identity("desk", "east-ops", "talk", start);
    started_with(&world, &desk, &talk(1), Memories::Program, Layer::HostKind)?;
    let fix = fix_in(&world, None, "two")?;
    started_with(&world, &fix, &code_of("two"), Memories::Off, Layer::Default)?;
    let answer = world.engine().hibernate(&desk, false);
    ensure!(answer.refusal().is_none(), "the hibernation: {answer:?}");
    let answer = world.engine().resume(&desk);
    ensure!(answer.refusal().is_none(), "the resume: {answer:?}");
    let resumed = world
        .held(&desk)
        .and_then(|held| held.stages[0].start.clone())
        .ok_or("no start")?;
    ensure_eq!(resumed.identity.resume, 1, "the talk's resume");
    started_with(
        &world,
        &desk,
        &resumed.identity,
        Memories::Program,
        Layer::HostKind,
    )
}

fn the_host_before_a_repository(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_every_agent(memories(Memories::Off));
    world
        .kinds
        .set_every_kind(REPOSITORY, memories(Memories::Program));
    let id = fix_in(&world, None, "one")?;
    started_with(&world, &id, &code_of("one"), Memories::Off, Layer::Host)
}

fn a_repository_where_the_host_says_nothing(_: &()) -> Outcome {
    let world = World::new();
    world
        .kinds
        .set_every_kind(REPOSITORY, memories(Memories::Program));
    let id = fix_in(&world, None, "one")?;
    started_with(
        &world,
        &id,
        &code_of("one"),
        Memories::Program,
        Layer::Repository,
    )
}

fn a_kind_and_a_stream(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_stream("work", Some(Stream::default()));
    world.host.set_every_agent(memories(Memories::Off));
    world
        .host
        .set_stream_settings("work", memories(Memories::Program));
    world
        .host
        .set_settings(None, "fix", for_every_stage(memories(Memories::Off)));
    let fix = fix_in(&world, Some("work"), "one")?;
    started_with(
        &world,
        &fix,
        &code_of("one"),
        Memories::Off,
        Layer::HostKind,
    )?;
    launched(&world.engine.launch(&Launch {
        stream: Some("work".into()),
        ..launch("change", "plan", Some("plan it"))
    }))?;
    let change = World::id("change", "plan");
    to_code(&world, &change, "plan")?;
    started_with(
        &world,
        &change,
        &World::identity("change", "plan", "code", 1),
        Memories::Program,
        Layer::HostStream,
    )
}

fn a_stage_with_settings_of_its_own(_: &()) -> Outcome {
    let world = World::new();
    world.agent.take_efforts(&["high"]);
    world.host.set_every_agent(memories(Memories::Program));
    world.host.set_settings(
        None,
        "change",
        for_stage(
            "verify",
            Settings {
                effort: Some(PerProgram::One("high".into())),
                ..Settings::default()
            },
        ),
    );
    launched(
        &world
            .engine
            .launch(&launch("change", "plan", Some("plan it"))),
    )?;
    let id = World::id("change", "plan");
    to_code(&world, &id, "plan")?;
    to_verify(&world, &id, "plan")?;
    started_with(
        &world,
        &id,
        &World::identity("change", "plan", "verify", 1),
        Memories::Program,
        Layer::Host,
    )
}

fn a_program_with_no_such_notes(_: &()) -> Outcome {
    let world = World::new();
    world.agent.memories_are(MemoriesWay::SavesNone);
    world.host.set_every_agent(memories(Memories::Program));
    let id = fix_in(&world, None, "one")?;
    started_with(&world, &id, &code_of("one"), Memories::Program, Layer::Host)?;
    ensure_eq!(
        way(&world, &id)?,
        Some(MemoriesWay::SavesNone),
        "what the program does with its notes"
    );
    Ok(())
}

fn a_program_flume_knows_no_way_for(_: &()) -> Outcome {
    let world = World::new();
    world.agent.memories_are(MemoriesWay::NotPassed);
    let id = fix_in(&world, None, "one")?;
    started_with(&world, &id, &code_of("one"), Memories::Off, Layer::Default)?;
    ensure_eq!(
        way(&world, &id)?,
        Some(MemoriesWay::NotPassed),
        "what flume knows of the program's notes"
    );
    Ok(())
}
