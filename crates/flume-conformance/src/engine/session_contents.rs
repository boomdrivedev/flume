//! What a session holds: the names of its kind's and its repository's
//! tables added together, each with its layer; what its agent's profile
//! finds of them before anything opens, kept in the start's record, and the
//! start that it refuses; and the person's own setup where the host says so
//! (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name,
//! agents-that-run-as-their-person-may-keep-that-persons-claude-setup).

use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::machine::materials;
use flume_core::Retry;
use flume_fakes::FakeAgent;
use flume_seams::*;
use serde_json::Value;
use std::collections::BTreeMap;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "session contents: A repository adds its own: a kind's code gives one and the repository's agents two and one, and the code agent is given one from kind and two from repository",
            cites: &["32"],
            run: a_repository_adds_its_own,
        },
        Scenario {
            name: "session contents: Another stage's names: a kind gives one to code and two to verify, and the code agent is given one and no two",
            cites: &["32"],
            run: another_stages_names,
        },
        Scenario {
            name: "session contents: Nothing named: no table gives any of the four, and the agent is given no skill, no sub-agent and the six tools that every stage has",
            cites: &["32"],
            run: nothing_named,
        },
        Scenario {
            name: "session contents: Two more tools: a stage gives search and fetch, and its agent is given the six, search and fetch",
            cites: &["32"],
            run: two_more_tools,
        },
        Scenario {
            name: "session contents: A skill the repository lacks: a stage names one, which nothing holds, and its agent starts without it, its start's record naming one as not found",
            cites: &["32"],
            run: a_skill_the_repository_lacks,
        },
        Scenario {
            name: "session contents: The person's setup: the host gives servers = account, and a stage that names a skill starts with no list of what it holds",
            cites: &["32"],
            run: the_persons_setup,
        },
        Scenario {
            name: "session contents: A start its profile refuses: no terminal opens, the stage stands refused in the profile's words, and a retry once it finds all starts it",
            cites: &["8", "32"],
            run: a_start_its_profile_refuses,
        },
        Scenario {
            name: "session contents: The bound merge queue: the repository binds a merge queue whose profile names the plugin queue, and a stage names queue:using, and its agent is given the plugin at the host's folder with the skill",
            cites: &["32"],
            run: the_bound_merge_queue,
        },
        Scenario {
            name: "session contents: A plugin named by the repository: its agents give plugins = claims, and its agent is given it from repository with no skill, beside the bound claims profile's own",
            cites: &["32"],
            run: a_plugin_named_by_the_repository,
        },
        Scenario {
            name: "session contents: Found nowhere: the plugin queue is in neither the host's plugins nor the account's, and the stage is refused naming queue and [plugins], with no terminal opened",
            cites: &["32"],
            run: found_nowhere,
        },
        Scenario {
            name: "session contents: In both: the host's plugins and the account each give a folder for queue, and the start uses the host's; the account's where the host gives none",
            cites: &["32"],
            run: in_both,
        },
        Scenario {
            name: "session contents: A name not found: status gives one from kind and two, named by the repository, as not found",
            cites: &["32"],
            run: a_name_not_found,
        },
        Scenario {
            name: "session contents: A server dropped: the repository gives a server of the name of flume's own, and status gives flume's and names the repository's as dropped",
            cites: &["32"],
            run: a_server_dropped,
        },
        Scenario {
            name: "session contents: A start of an older flume: a start that recorded nothing of what it holds gives no session_contents",
            cites: &["32"],
            run: a_start_of_an_older_flume,
        },
        Scenario {
            name: "session contents: A terminal's hook: a start is given the one its terminal answers, and where the terminal cannot give it the stage is refused in its words and no pane opens",
            cites: &["32"],
            run: a_terminals_hook,
        },
        Scenario {
            name: "session contents: One stage asks and one does not: the repository's rules name the plugin claims and its agents claims and other, code alone asks for rules, and code is given both and verify other alone",
            cites: &["32"],
            run: one_stage_asks_and_one_does_not,
        },
        Scenario {
            name: "session contents: A source of the host's: the host's rules name the plugin claims, and the agent of a stage that asks for them is given it from host",
            cites: &["32"],
            run: a_source_of_the_hosts,
        },
        Scenario {
            name: "session contents: A session resumed while the sources do not read: its stage asks the source of the plugin claims, and the resumed session is given the plugins that it began with",
            cites: &["32", "213"],
            run: a_session_resumed_while_the_sources_do_not_read,
        },
    ]
}

/// The kind of these scenarios, a repository's own.
const PAIR: &str = "pair";

/// `names` as a table gives them.
fn listed_names(names: &[&str]) -> Option<Vec<String>> {
    Some(names.iter().map(|name| name.to_string()).collect())
}

/// Settings naming `skills` alone.
fn skills(names: &[&str]) -> Settings {
    Settings {
        skills: listed_names(names),
        ..Settings::default()
    }
}

/// `names` of `held`, each with its layer.
fn from(held: &[Named]) -> Vec<(&str, Layer)> {
    held.iter()
        .map(|named| (named.name.as_str(), named.from))
        .collect()
}

/// The repository declares `pair`, whose stage `code` gives `code` and whose
/// stage `verify` gives `verify`.
fn declares(world: &World, code: Settings, verify: Settings) {
    let mut coding = stage(
        "code",
        Some(Deliverable::Commits),
        "Code {{name}}. {{brief}}",
    );
    coding.agents = vec![code];
    let mut verifying = stage("verify", None, "Verify {{name}}.");
    verifying.agents = vec![verify];
    world
        .kinds
        .set_kinds(REPOSITORY, vec![kind(PAIR, false, vec![coding, verifying])]);
}

/// A `pair` launched and settled once, with its code agent.
fn paired(world: &World) -> Result<(PlaceId, Identity), String> {
    launched(&world.engine.launch(&launch(PAIR, "one", Some("x"))))?;
    let id = World::id(PAIR, "one");
    world.settle(&id);
    Ok((id, World::identity(PAIR, "one", "code", 1)))
}

/// What the code agent of a `pair` was given that its session holds, which
/// its start's record keeps.
fn given(world: &World) -> Result<Held, String> {
    let (id, code) = paired(world)?;
    ensure!(
        world.terminal.opened(&code).is_some(),
        "the code agent opened"
    );
    let given = world.agent.given(&code).ok_or("code got no command")?;
    ensure_eq!(
        recorded(world, &id)?,
        Some(given.clone()),
        "the start's record of what its session holds"
    );
    Ok(given)
}

/// What the latest start of the place `id` recorded that it holds.
fn recorded(world: &World, id: &PlaceId) -> Result<Option<Held>, String> {
    let held = world.held(id).ok_or("no held state")?;
    Ok(held
        .stages
        .iter()
        .rev()
        .find_map(|stage| stage.start.as_ref())
        .ok_or("no start")?
        .holds
        .clone())
}

/// The six tools of every stage, each from flume's own layer.
fn every_stage() -> Vec<(&'static str, Layer)> {
    ["shell", "wait", "skill", "read", "edit", "write"]
        .map(|word| (word, Layer::Default))
        .to_vec()
}

fn a_repository_adds_its_own(_: &()) -> Outcome {
    let world = World::new();
    declares(&world, skills(&["one"]), Settings::default());
    world
        .kinds
        .set_every_kind(REPOSITORY, skills(&["two", "one"]));
    let held = given(&world)?;
    ensure_eq!(
        from(&held.skills),
        vec![("one", Layer::Kind), ("two", Layer::Repository)],
        "the skills of code"
    );
    Ok(())
}

fn another_stages_names(_: &()) -> Outcome {
    let world = World::new();
    declares(&world, skills(&["one"]), skills(&["two"]));
    let held = given(&world)?;
    ensure_eq!(
        from(&held.skills),
        vec![("one", Layer::Kind)],
        "the skills of code"
    );
    Ok(())
}

fn nothing_named(_: &()) -> Outcome {
    let world = World::new();
    declares(&world, Settings::default(), Settings::default());
    let held = given(&world)?;
    ensure_eq!(from(&held.skills), vec![], "the skills of code");
    ensure_eq!(from(&held.subagents), vec![], "the sub-agents of code");
    ensure_eq!(from(&held.tools), every_stage(), "the tools of code");
    Ok(())
}

fn two_more_tools(_: &()) -> Outcome {
    let world = World::new();
    let more = [("search", Layer::Kind), ("fetch", Layer::Kind)];
    let tools = Settings {
        tools: listed_names(&more.map(|(tool, _)| tool)),
        ..Settings::default()
    };
    declares(&world, tools, Settings::default());
    let mut expected = every_stage();
    expected.extend(more);
    let held = given(&world)?;
    ensure_eq!(from(&held.tools), expected, "the tools of code");
    Ok(())
}

fn a_skill_the_repository_lacks(_: &()) -> Outcome {
    let world = World::new();
    declares(&world, skills(&["one", "two"]), Settings::default());
    world.agent.lacks("one");
    let held = given(&world)?;
    ensure_eq!(
        from(&held.skills),
        vec![("two", Layer::Kind)],
        "the skills of code"
    );
    ensure_eq!(
        held.missing,
        vec![Missing {
            what: What::Skill,
            named: Named::new("one", Layer::Kind),
            why: Why::NotFound {
                looked_in: vec!["the repository".into()]
            },
        }],
        "what was not found"
    );
    Ok(())
}

fn the_persons_setup(_: &()) -> Outcome {
    let world = World::new();
    declares(&world, skills(&["one"]), Settings::default());
    world.host.set_servers(Servers::Account);
    ensure_eq!(
        given(&world)?,
        Held {
            from: Servers::Account,
            memories: Some(MemoriesWay::Switched),
            ..Held::default()
        },
        "what code was given"
    );
    Ok(())
}

fn a_start_its_profile_refuses(_: &()) -> Outcome {
    let world = World::new();
    declares(&world, Settings::default(), Settings::default());
    world.agent.refuse_starts(Some("its guard is not there"));
    let (id, code) = paired(&world)?;
    ensure!(
        world.terminal.opened(&code).is_none(),
        "a refused start opened a terminal"
    );
    let words = refusal(&world, &id)?;
    ensure!(
        words.contains("`code`") && words.contains("its guard is not there"),
        "{words}"
    );
    world.settle(&id);
    ensure!(
        world.terminal.opened(&code).is_none(),
        "a settle started a refused stage"
    );
    world.agent.refuse_starts(None);
    let answer = world
        .engine()
        .retry(&id, Retry::Stage("code".into()), None, false);
    ensure!(answer.refusal().is_none(), "the retry: {answer:?}");
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code once its guard is there"
    );
    Ok(())
}

/// Each plugin of `held` with its layer and its folder.
fn plugins(held: &Held) -> Vec<(&str, Layer, &str)> {
    held.plugins
        .iter()
        .map(|plugin| {
            (
                plugin.named.name.as_str(),
                plugin.named.from,
                plugin.folder.as_str(),
            )
        })
        .collect()
}

fn the_bound_merge_queue(_: &()) -> Outcome {
    let world = World::new();
    declares(&world, skills(&["queue:using"]), Settings::default());
    world.queue.names_plugin("queue");
    world.host.set_plugin("queue", Some("/opt/queue"));
    let held = given(&world)?;
    ensure_eq!(
        plugins(&held),
        vec![("queue", Layer::Repository, "/opt/queue")],
        "the plugins of code"
    );
    ensure_eq!(
        from(&held.skills),
        vec![("queue:using", Layer::Kind)],
        "the skills of code"
    );
    Ok(())
}

fn a_plugin_named_by_the_repository(_: &()) -> Outcome {
    let world = World::new();
    declares(&world, Settings::default(), Settings::default());
    world.kinds.set_every_kind(
        REPOSITORY,
        Settings {
            plugins: listed_names(&["claims"]),
            ..Settings::default()
        },
    );
    world.bind_claims();
    world.claim_store.names_plugin("store");
    world.host.set_plugin("claims", Some("/opt/claims"));
    world.host.set_plugin("store", Some("/opt/store"));
    let held = given(&world)?;
    ensure_eq!(
        plugins(&held),
        vec![
            ("store", Layer::Repository, "/opt/store"),
            ("claims", Layer::Repository, "/opt/claims")
        ],
        "the plugins of code"
    );
    ensure_eq!(from(&held.skills), vec![], "the skills of code");
    Ok(())
}

/// The plugins of the code agent of a `pair` whose repository names the
/// plugin `claims` for its source `store` and for every agent, beside `other`, its
/// code stage as `asks` changes it.
fn plugins_where(asks: impl Fn(&mut Stage)) -> Result<Vec<String>, String> {
    let world = World::new();
    let mut coding = stage("code", Some(Deliverable::Commits), "Code {{name}}.");
    asks(&mut coding);
    world
        .kinds
        .set_kinds(REPOSITORY, vec![kind(PAIR, false, vec![coding])]);
    world.kinds.set_every_kind(
        REPOSITORY,
        Settings {
            plugins: listed_names(&["claims", "other"]),
            ..Settings::default()
        },
    );
    let run = vec!["rules".into(), "print-all".into()];
    world.kinds.set_source(
        REPOSITORY,
        "store",
        ContextGives::Command { run },
        Some("claims"),
    );
    world.place.set_answer("print-all", "Every rule.");
    world.host.set_plugin("claims", Some("/opt/claims"));
    world.host.set_plugin("other", Some("/opt/other"));
    let held = given(&world)?;
    Ok(held
        .plugins
        .iter()
        .map(|plugin| plugin.named.name.clone())
        .collect())
}

fn one_stage_asks_and_one_does_not(_: &()) -> Outcome {
    let both = vec!["claims".to_string(), "other".to_string()];
    let asks = BTreeMap::from([(CONTEXT_FROM.to_string(), "store".into())]);
    for entry in [ContextEntry::Asks(asks), ContextEntry::Name("store".into())] {
        ensure_eq!(
            plugins_where(|stage| stage.context = Some(vec![entry.clone()]))?,
            both,
            format!("the plugins of a stage that lists {entry}")
        );
    }
    ensure_eq!(
        plugins_where(|_| ())?,
        vec!["other".to_string()],
        "the plugins of a stage with no list"
    );
    ensure_eq!(
        plugins_where(|stage| stage.context = Some(vec![]))?,
        vec!["other".to_string()],
        "the plugins of a stage with an empty list"
    );
    Ok(())
}

/// The repository declares `pair`, whose stage `code` asks the source
/// `store`.
fn asks_the_store(world: &World) {
    let mut coding = stage("code", Some(Deliverable::Commits), "Code {{name}}.");
    coding.context = Some(vec![ContextEntry::Name("store".into())]);
    world
        .kinds
        .set_kinds(REPOSITORY, vec![kind(PAIR, false, vec![coding])]);
    world.place.set_answer("print-all", "Every rule.");
    world.host.set_plugin("claims", Some("/opt/claims"));
}

/// The command of the source `store`.
fn the_store() -> ContextGives {
    ContextGives::Command {
        run: vec!["rules".into(), "print-all".into()],
    }
}

fn a_source_of_the_hosts(_: &()) -> Outcome {
    let world = World::new();
    asks_the_store(&world);
    world.host.set_context_source(
        "store",
        ContextSource {
            gives: the_store(),
            plugin: Some("claims".into()),
            set_in: Some("/host/config.toml".into()),
        },
    );
    let held = given(&world)?;
    ensure_eq!(
        plugins(&held),
        vec![("claims", Layer::Host, "/opt/claims")],
        "the plugins of code"
    );
    Ok(())
}

fn a_session_resumed_while_the_sources_do_not_read(_: &()) -> Outcome {
    let world = World::new();
    let mut research = research_that_hibernates();
    research.stages[0].context = Some(vec![ContextEntry::Name("store".into())]);
    research.stages[0].prompt = "Talk {{name}} over.\n\n{{needs}}".into();
    world.kinds.set_kinds(REPOSITORY, vec![research]);
    world
        .kinds
        .set_source(REPOSITORY, "store", the_store(), Some("claims"));
    world.place.set_answer("print-all", "Every rule.");
    world.host.set_plugin("claims", Some("/opt/claims"));
    let talk = World::identity("research", "one", "talk", 1);
    world.agent.set_session(&talk, "s-1");
    let session = "s-1".to_string();
    world
        .agent
        .carry_to(FakeAgent::LOGIN, Carry::Yes { session });
    launched(
        &world
            .engine
            .launch(&launch("research", "one", Some("talk"))),
    )?;
    let id = World::id("research", "one");
    world.settle(&id);
    let first = world.agent.given(&talk).ok_or("the talk got no command")?;
    ensure_eq!(
        plugins(&first),
        vec![("claims", Layer::Repository, "/opt/claims")],
        "the plugins that the session began with"
    );
    let answer = world.engine().hibernate(&id, false);
    ensure!(answer.refusal().is_none(), "the hibernation: {answer:?}");
    world
        .kinds
        .unreadable_context(REPOSITORY, "context.store.run: is no list");
    let answer = world.engine().resume(&id);
    ensure!(answer.refusal().is_none(), "the resume: {answer:?}");
    world.settle(&id);
    let resumed = Identity { resume: 1, ..talk };
    let held = world.agent.given(&resumed).ok_or("no resumed session")?;
    ensure_eq!(
        plugins(&held),
        plugins(&first),
        "the plugins of the resumed session"
    );
    Ok(())
}

/// Why the code of the place `id` is refused, as status gives it.
fn refusal(world: &World, id: &PlaceId) -> Result<String, String> {
    ensure_eq!(
        world.stage_state(id, "code"),
        Some(StageState::Refused),
        "code"
    );
    Ok(world.status(id)?.stages[0]
        .refused_setting
        .clone()
        .ok_or("status says not why code is refused")?)
}

fn found_nowhere(_: &()) -> Outcome {
    let world = World::new();
    declares(&world, Settings::default(), Settings::default());
    world.queue.names_plugin("queue");
    let (id, code) = paired(&world)?;
    let words = refusal(&world, &id)?;
    ensure!(
        words.contains("`queue`") && words.contains("[plugins]"),
        "{words}"
    );
    ensure!(
        world.terminal.opened(&code).is_none(),
        "a refused start opened a terminal"
    );
    Ok(())
}

fn in_both(_: &()) -> Outcome {
    for (host, folder) in [
        (Some("/opt/queue"), "/opt/queue"),
        (None, "/home/user/queue"),
    ] {
        let world = World::new();
        declares(&world, Settings::default(), Settings::default());
        world.queue.names_plugin("queue");
        world.host.set_plugin("queue", host);
        world
            .agent
            .account_gives_plugin("queue", "/home/user/queue");
        let held = given(&world)?;
        ensure_eq!(
            plugins(&held),
            vec![("queue", Layer::Repository, folder)],
            "the plugins of code"
        );
    }
    Ok(())
}

/// What status gives of what the code agent's session was started with.
fn status_gives(world: &World, id: &PlaceId) -> Result<Option<Held>, String> {
    Ok(world.status(id)?.agent.ok_or("no agent")?.session_contents)
}

fn a_name_not_found(_: &()) -> Outcome {
    let world = World::new();
    declares(&world, skills(&["one"]), Settings::default());
    world.kinds.set_every_kind(REPOSITORY, skills(&["two"]));
    world.agent.lacks("two");
    let (id, _) = paired(&world)?;
    let held = status_gives(&world, &id)?.ok_or("no session_contents")?;
    ensure_eq!(
        from(&held.skills),
        vec![("one", Layer::Kind)],
        "the skills in status"
    );
    ensure!(
        matches!(
            held.missing.as_slice(),
            [Missing { what: What::Skill, named, why: Why::NotFound { .. } }]
                if *named == Named::new("two", Layer::Repository)
        ),
        "what status gives as not found: {:?}",
        held.missing
    );
    Ok(())
}

fn a_server_dropped(_: &()) -> Outcome {
    let world = World::new();
    declares(&world, Settings::default(), Settings::default());
    world.agent.drops_the_repositorys_server();
    let (id, _) = paired(&world)?;
    let held = status_gives(&world, &id)?.ok_or("no session_contents")?;
    ensure_eq!(
        from(&held.servers),
        vec![("own", Layer::Default)],
        "the servers in status"
    );
    ensure_eq!(
        held.missing,
        vec![Missing {
            what: What::Server,
            named: Named::new("own", Layer::Repository),
            why: Why::Dropped,
        }],
        "what status gives as dropped"
    );
    Ok(())
}

fn a_start_of_an_older_flume(_: &()) -> Outcome {
    let world = World::new();
    declares(&world, Settings::default(), Settings::default());
    let (id, _) = paired(&world)?;
    let place = PlaceId::new(&id.0);
    let mut older = None;
    for event in world.drive.events() {
        let args = event.args();
        let Some(file) = args["start_file"].as_str() else {
            continue;
        };
        let of = PlaceId::new(args["place_id"].as_str().unwrap_or(&place.0));
        let text = materials::read(&*world.store, &of, file)?.ok_or("no file stands")?;
        let mut start: Value = serde_json::from_str(&text).map_err(|why| why.to_string())?;
        ensure!(start["holds"].is_object(), "the start's file holds {start}");
        start
            .as_object_mut()
            .ok_or("the start's file is no object")?
            .remove("holds");
        let written = materials::write(&*world.store, &of, &start.to_string())?;
        older = Some((file.to_string(), written));
    }
    let (file, written) = older.ok_or("no start in the store")?;
    world.drive.write_as_earlier(|event| {
        let mut args = event.args();
        if args["start_file"] != file.as_str() {
            return event.clone();
        }
        args["start_file"] = written.as_str().into();
        Event::read(event.name(), args).expect("the event with another file")
    });
    world.restart();
    let agent = world.status(&id)?.agent.ok_or("no agent")?;
    let json = serde_json::to_value(&agent).map_err(|error| error.to_string())?;
    ensure!(
        json.get("session_contents").is_none(),
        "status gives {}",
        json["session_contents"]
    );
    Ok(())
}

fn a_terminals_hook(_: &()) -> Outcome {
    let world = World::new();
    declares(&world, Settings::default(), Settings::default());
    world.terminal.hook_is(Ok("tell the terminal"));
    let held = given(&world)?;
    ensure_eq!(
        held.session_hook.as_deref(),
        Some("tell the terminal"),
        "the hook of the start"
    );

    let world = World::new();
    declares(&world, Settings::default(), Settings::default());
    world.terminal.hook_is(Err("its hook is not there"));
    let (id, code) = paired(&world)?;
    let words = refusal(&world, &id)?;
    ensure!(
        words.contains("`code`") && words.contains("its hook is not there"),
        "{words}"
    );
    ensure!(
        world.terminal.opened(&code).is_none(),
        "a refused start opened a pane"
    );
    Ok(())
}
