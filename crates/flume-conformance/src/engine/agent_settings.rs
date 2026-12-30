//! An agent's settings, resolved at each start from six layers
//! (an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order):
//! the launch's, the host's for the repository and kind, the host's for
//! the kind, the repository's for a kind it does not declare, the kind's
//! declaration and flume's default, the host's two giving a model, a mode
//! and instructions alone; the environment its account's alone, each value
//! read against the login environment; the host's configuration read at
//! every start; the launch refused for settings flume cannot run; and how
//! long an agent is kept open for an answer, given by the launch's and the
//! host's layers alone, else flume's own hour, and how long a
//! conversation whose kind hibernates it may idle, given the same way.

use super::account_pools::{account, account_of, fix_in, pool};
use super::agent_modes::{in_mode, mode_from, passed, the_fakes_map};
use super::launching::{attached_to, naming};
use super::settling::write_change;
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::Retry;
use flume_seams::*;
use std::collections::BTreeMap;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "settings: the account's environment, the repository's model and the launch's instructions, each with its layer",
            cites: &["S44", "29", "32", "56", "144"],
            run: s44_settings_from_four_layers,
        },
        Scenario {
            name: "settings: the host gives each kind a model, and a repository's kind its own, from host-kind and host-repository",
            cites: &["32", "56"],
            run: a_model_for_each_kind,
        },
        Scenario {
            name: "settings: the host gives a repository's kind a mode and every repository's a model, a mode from host-repository beside a model from host-kind, and another repository's own mode from repository",
            cites: &["32", "162", "56"],
            run: a_mode_beside_a_model,
        },
        Scenario {
            name: "settings: the host gives every agent a model and a stream's agents theirs, from host-stream and host, its table for a kind before both and both before the repository's",
            cites: &["32", "143", "56"],
            run: a_model_for_a_stream_and_for_every_agent,
        },
        Scenario {
            name: "settings: the host gives every kind of a repository a model from host-repository, before its table for a kind, and a repository's [agents] gives its every kind theirs from repository",
            cites: &["32", "56"],
            run: a_model_for_every_kind_of_a_repository,
        },
        Scenario {
            name: "settings: an agent starts with its account's variables read against the host user's home and login environment, status naming each from the account and no other",
            cites: &["29", "32", "144", "56"],
            run: the_accounts_variables,
        },
        Scenario {
            name: "settings: the host's configuration changing an account's variable while a stage works leaves the agent's and gives the next start the new one",
            cites: &["S44", "8", "32", "144"],
            run: the_hosts_configuration_changes_while_a_stage_works,
        },
        Scenario {
            name: "settings: an account added to a stage's pool while its agent works leaves the agent and is taken by the next start, the place's own verify and another intent's code each starting on it as fill-first's first account",
            cites: &["32", "144", "145"],
            run: an_account_added_to_a_pool,
        },
        Scenario {
            name: "settings: a program no agent profile binds refuses the launch, naming the program, the stage and the layer",
            cites: &["4", "32"],
            run: an_unbound_program_refuses_the_launch,
        },
        Scenario {
            name: "settings: a later start whose account names a variable the login environment lacks is refused naming it and the account, until a retry",
            cites: &["27", "32", "8", "144"],
            run: a_later_start_refused_until_a_retry,
        },
        Scenario {
            name: "settings: settings naming a stage the kind does not hold refuse the launch, the host's ignored",
            cites: &["4", "32"],
            run: a_stage_the_kind_lacks,
        },
        Scenario {
            name: "settings: the repository's settings are kept as the launch read them",
            cites: &["8", "21", "32"],
            run: the_repositorys_settings_kept,
        },
        Scenario {
            name: "settings: the host gives a fix 10m kept open, and its code agent starts with 10m from host-kind",
            cites: &["32", "198"],
            run: keep_open_from_the_hosts_kind,
        },
        Scenario {
            name: "settings: the host gives a fix 10m kept open and the stream work 2h, and a fix in work starts with 10m from host-kind while a change in work starts with 2h from host-stream",
            cites: &["32", "143", "198"],
            run: keep_open_the_hosts_kind_over_its_stream,
        },
        Scenario {
            name: "settings: a launch giving code 0 kept open over the host's 10m starts code's agent with 0 from launch",
            cites: &["32", "198"],
            run: keep_open_the_launch_over_the_host,
        },
        Scenario {
            name: "settings: no layer giving keep_open starts the agent with flume's own 1h from default",
            cites: &["32", "198"],
            run: keep_open_from_no_layer,
        },
        Scenario {
            name: "settings: the host's keep_open for every agent changing from 1h to 15m while construct works leaves construct's agent 1h and starts code's with 15m",
            cites: &["8", "32", "198"],
            run: keep_open_changed_after_the_launch,
        },
        Scenario {
            name: "launching: From the host's kind: the host gives research 20m to hibernate after, and talk's agent starts with 20m from host-kind",
            cites: &["32", "212"],
            run: hibernate_after_from_the_hosts_kind,
        },
        Scenario {
            name: "launching: No layer gives one: no layer giving hibernate_after starts talk's agent with flume's own 1h from default",
            cites: &["32", "212"],
            run: hibernate_after_from_no_layer,
        },
        Scenario {
            name: "launching: Read at each start: the host's hibernate_after for every agent changing from 1h to 15m while talk hibernates, the resumed agent starts with 15m",
            cites: &["32", "213"],
            run: hibernate_after_read_at_each_start,
        },
        Scenario {
            name: "drive variables: From the host's kind: the host gives a fix TOOL_DRIVE, and its code agent starts with [\"TOOL_DRIVE\"] from host-kind",
            cites: &["32"],
            run: drive_variables_from_the_hosts_kind,
        },
        Scenario {
            name: "drive variables: A stage's own before its kind's: the host gives a change TOOL_DRIVE and its verify OTHER_DRIVE, and code starts with TOOL_DRIVE and verify with OTHER_DRIVE, each from host-kind",
            cites: &["32"],
            run: drive_variables_a_stages_own_before_its_kinds,
        },
        Scenario {
            name: "drive variables: The host's kind before its stream: the host gives a fix TOOL_DRIVE and the stream work OTHER_DRIVE, and a fix in work starts with TOOL_DRIVE from host-kind",
            cites: &["32", "143"],
            run: drive_variables_the_hosts_kind_before_its_stream,
        },
        Scenario {
            name: "drive variables: Read at each start: the host's drive variables for every agent changing from TOOL_DRIVE to OTHER_DRIVE while code works leaves code's TOOL_DRIVE and starts verify with OTHER_DRIVE alone",
            cites: &["8", "32"],
            run: drive_variables_read_at_each_start,
        },
        Scenario {
            name: "drive variables: A place of an attached drive: the host gives every agent TOOL_DRIVE and OTHER_DRIVE, and a fix naming drv-a opens its code agent with each drv-a beside its account's variables",
            cites: &["29", "32", "144"],
            run: drive_variables_of_an_attached_drive,
        },
        Scenario {
            name: "drive variables: A place of local: the host gives every agent TOOL_DRIVE, and a fix naming no drive opens its code agent with TOOL_DRIVE local",
            cites: &["29", "32"],
            run: drive_variables_of_local,
        },
        Scenario {
            name: "drive variables: Under no pool: the host names no pool and gives every agent TOOL_DRIVE, and a fix naming drv-a starts its code agent under no account with TOOL_DRIVE drv-a",
            cites: &["29", "32", "144"],
            run: drive_variables_under_no_pool,
        },
        Scenario {
            name: "drive variables: No layer gives one: a fix naming drv-a opens its code agent with its account's variables and flume's own alone, none of them drv-a, and status gives no drive_variables",
            cites: &["29", "32", "144"],
            run: drive_variables_from_no_layer,
        },
        Scenario {
            name: "drive variables: An empty list before a farther layer: the host gives every agent TOOL_DRIVE and the repository's every kind [], and a fix there starts with none from host-repository while one where another repository's is [] starts with TOOL_DRIVE from host",
            cites: &["29", "32"],
            run: drive_variables_an_empty_list,
        },
        Scenario {
            name: "drive variables: An account that gives the drive: an account giving TOOL_DRIVE refuses a fix's code at its start naming TOOL_DRIVE, the account, code and host, no agent opens, and a retry once the host gives no drive variables starts it",
            cites: &["8", "27", "32", "144"],
            run: drive_variables_an_account_gives,
        },
    ]
}

/// Each variable of `command`'s environment beside the fake agent's own,
/// `AGENT_`, and the file of its start's record, which every agent is
/// given, with its value.
pub(super) fn beside_the_agents(command: &AgentCommand) -> BTreeMap<String, String> {
    command
        .env
        .iter()
        .filter(|(name, _)| !name.starts_with("AGENT_") && *name != flume_core::RECORD_VARIABLE)
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect()
}

/// `pairs` as an environment.
fn env_of(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect()
}

/// `pairs` with the address of the place `id`, as status gives it, in
/// `FLUME_RECIPIENT`, and its own id, as no elaboration started it, in
/// `BOOM_CORRELATION`: what every agent of the place is given beside its
/// program's own.
pub(super) fn env_in(
    world: &World,
    id: &PlaceId,
    pairs: &[(&str, &str)],
) -> Result<BTreeMap<String, String>, String> {
    let address = world.address(id)?;
    let recipient = (flume_core::RECIPIENT_VARIABLE, address.as_str());
    let own = world.status(id)?.store_id.ok_or("no store_id")?;
    let correlation = (flume_core::CORRELATION_VARIABLE, own.as_str());
    Ok(env_of(&[pairs, &[recipient, correlation]].concat()))
}

/// A fix named `name` naming the drive `drive`, launched and settled once.
fn fix_naming(world: &World, name: &str, drive: Option<&str>) -> Result<PlaceId, String> {
    launched(&world.engine.launch(&naming(name, drive)))?;
    let id = World::id("fix", name);
    world.settle(&id);
    Ok(id)
}

/// Settings naming `names` as the variables flume sets to the place's
/// drive (an-agents-settings-give-it-its-places-drive).
pub(super) fn drive_variables(names: &[&str]) -> Settings {
    Settings {
        drive_variables: Some(names.iter().map(|name| name.to_string()).collect()),
        ..Settings::default()
    }
}

/// `names` as status gives them from `layer`: their JSON text.
pub(super) fn names_gave(layer: Layer, names: &[&str]) -> Option<Given> {
    Some(Given {
        layer,
        value: serde_json::to_string(names).expect("names are written as JSON"),
        file: None,
    })
}

/// Where the place `id`'s current agent's `drive_variables` came from, as
/// status gives it, and the names its latest start keeps in its held
/// settings.
pub(super) fn drive_variables_of(
    world: &World,
    id: &PlaceId,
) -> Result<(Option<Given>, Option<Vec<String>>), String> {
    let from = world
        .status(id)?
        .agent
        .ok_or("no agent")?
        .settings
        .from
        .get("drive_variables")
        .cloned();
    let held = world.held(id).ok_or("no held state")?;
    let kept = held
        .stages
        .iter()
        .rev()
        .find_map(|stage| stage.start.as_ref())
        .ok_or("no start")?
        .settings
        .drive_variables
        .clone();
    Ok((from, kept))
}

/// `names` as a start keeps them.
fn kept(names: &[&str]) -> Option<Vec<String>> {
    Some(names.iter().map(|name| name.to_string()).collect())
}

/// Settings hibernating a conversation idle `hibernate_after`.
pub(super) fn hibernates_after(hibernate_after: &str) -> Settings {
    Settings {
        hibernate_after: Some(hibernate_after.into()),
        ..Settings::default()
    }
}

/// Where the place `id`'s agent's `hibernate_after` came from, as status
/// gives it, and the value its start keeps in its held settings.
pub(super) fn hibernate_after_of(
    world: &World,
    id: &PlaceId,
) -> Result<(Option<Given>, Option<String>), String> {
    let from = world
        .status(id)?
        .agent
        .ok_or("no agent")?
        .settings
        .from
        .get("hibernate_after")
        .cloned();
    let held = world.held(id).ok_or("no held state")?;
    let kept = held
        .stages
        .iter()
        .rev()
        .find_map(|stage| stage.start.as_ref())
        .ok_or("no start")?
        .settings
        .hibernate_after
        .clone();
    Ok((from, kept))
}

/// Settings keeping an agent open `keep_open` for an answer.
pub(super) fn kept_open(keep_open: &str) -> Settings {
    Settings {
        keep_open: Some(keep_open.into()),
        ..Settings::default()
    }
}

/// Where the place `id`'s agent's `keep_open` came from, as status gives
/// it, and the value its start keeps in its held settings.
fn keep_open_of(world: &World, id: &PlaceId) -> Result<(Option<Given>, Option<String>), String> {
    let from = world
        .status(id)?
        .agent
        .ok_or("no agent")?
        .settings
        .from
        .get("keep_open")
        .cloned();
    let held = world.held(id).ok_or("no held state")?;
    let kept = held
        .stages
        .iter()
        .rev()
        .find_map(|stage| stage.start.as_ref())
        .ok_or("no start")?
        .settings
        .keep_open
        .clone();
    Ok((from, kept))
}

fn model(model: &str) -> Settings {
    Settings {
        model: Some(model.into()),
        ..Settings::default()
    }
}

/// The host's own pool, `work`, of one account `work-1` giving
/// `variables`.
fn one_account(world: &World, variables: &[(&str, &str)]) {
    let mut work_1 = account("work-1", None);
    work_1.env = variables
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect();
    pool(world, "work", Strategy::FillFirst, vec![work_1]);
    world.host.set_host_pool(Some("work"));
}

pub(super) fn for_every_stage(settings: Settings) -> KindSettings {
    KindSettings {
        every_stage: settings,
        stages: BTreeMap::new(),
    }
}

pub(super) fn for_stage(stage: &str, settings: Settings) -> KindSettings {
    KindSettings {
        every_stage: Settings::default(),
        stages: BTreeMap::from([(stage.to_string(), settings)]),
    }
}

/// The command the start under `identity` was opened with.
pub(super) fn opened(world: &World, identity: &Identity) -> Result<AgentCommand, String> {
    world
        .terminal
        .opened(identity)
        .map(|(command, _)| command)
        .ok_or_else(|| format!("{identity} was not opened"))
}

/// Construct of the change `name` delivered and code begun.
pub(super) fn to_code(world: &World, id: &PlaceId, name: &str) -> Outcome {
    world.settle(id);
    write_change(world, name);
    world.settle(id);
    world.settle(id);
    ensure_eq!(
        world.stage_state(id, "code"),
        Some(StageState::Begun),
        "code"
    );
    Ok(())
}

/// Code of the change `name` delivered and verify begun.
pub(super) fn to_verify(world: &World, id: &PlaceId, name: &str) -> Outcome {
    world.tick(&format!("change/{name}"), name, 1, 1);
    world.settle(id);
    world.settle(id);
    ensure_eq!(
        world.stage_state(id, "verify"),
        Some(StageState::Begun),
        "verify"
    );
    Ok(())
}

fn s44_settings_from_four_layers(_: &()) -> Outcome {
    let world = World::new();
    one_account(&world, &[("AGENT_HOME", "~/.agent-work")]);
    world
        .kinds
        .set_settings(REPOSITORY, "change", for_stage("code", model("opus")));
    let mut change = launch("change", "plan", Some("plan it"));
    change.settings.insert(
        "verify".into(),
        Settings {
            instructions: Some("read every task".into()),
            ..Settings::default()
        },
    );
    let id = World::id("change", "plan");
    launched(&world.engine.launch(&change))?;
    let construct = opened(&world, &World::identity("change", "plan", "construct", 1))?;
    ensure_eq!(
        construct.env.get("AGENT_HOME").map(String::as_str),
        Some("/home/user/.agent-work"),
        "construct's variable, read against the home"
    );
    ensure!(
        !construct.args.contains(&"opus".to_string()),
        "construct took code's model"
    );
    to_code(&world, &id, "plan")?;
    let code = World::identity("change", "plan", "code", 1);
    let command = opened(&world, &code)?;
    ensure!(
        command
            .args
            .windows(2)
            .any(|pair| pair == ["--model", "opus"]),
        "code's model: {:?}",
        command.args
    );
    ensure_eq!(
        command.env.get("AGENT_HOME").map(String::as_str),
        Some("/home/user/.agent-work"),
        "code's variable"
    );
    let agent = world.status(&id)?.agent.ok_or("no agent")?;
    let from = &agent.settings.from;
    ensure_eq!(
        from.get("model"),
        Some(&Given {
            layer: Layer::Repository,
            value: "opus".into(),
            file: None,
        }),
        "the model's layer"
    );
    ensure_eq!(
        from.get("env.AGENT_HOME"),
        Some(&Given {
            layer: Layer::Account,
            value: SET.into(),
            file: None,
        }),
        "the variable's source, its value unsaid"
    );
    ensure_eq!(
        agent.settings.env.get("AGENT_HOME").map(String::as_str),
        Some(SET),
        "status names the variable and gives no value"
    );
    // No layer names the program and the agent has a pool, so its account
    // names it.
    ensure_eq!(
        from.get("program"),
        Some(&Given {
            layer: Layer::Account,
            value: "agent".into(),
            file: None,
        }),
        "the program's layer"
    );
    to_verify(&world, &id, "plan")?;
    let verify = opened(&world, &World::identity("change", "plan", "verify", 1))?;
    ensure!(
        verify
            .args
            .windows(2)
            .any(|pair| pair == ["--instructions", "read every task"]),
        "verify's instructions: {:?}",
        verify.args
    );
    let agent = world.status(&id)?.agent.ok_or("no agent")?;
    ensure_eq!(
        agent
            .settings
            .from
            .get("instructions")
            .map(|given| given.layer),
        Some(Layer::Launch),
        "the instructions' layer"
    );
    Ok(())
}

fn a_model_for_each_kind(_: &()) -> Outcome {
    let world = World::new();
    world
        .host
        .set_settings(None, "change", for_every_stage(model("opus")));
    world
        .host
        .set_settings(None, "fix", for_every_stage(model("sonnet")));
    world
        .host
        .set_settings(Some("/elsewhere"), "fix", for_every_stage(model("haiku")));
    launched(
        &world
            .engine
            .launch(&launch("change", "plan", Some("plan it"))),
    )?;
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world
        .host
        .set_settings(Some(REPOSITORY), "fix", for_every_stage(model("haiku")));
    launched(&world.engine.launch(&launch("fix", "two", Some("x"))))?;
    let model_of = |kind: &str, name: &str| -> Result<Option<Given>, String> {
        Ok(world
            .status(&World::id(kind, name))?
            .agent
            .ok_or("no agent")?
            .settings
            .from
            .get("model")
            .cloned())
    };
    let given = |layer, value: &str| {
        Some(Given {
            layer,
            value: value.into(),
            file: None,
        })
    };
    ensure_eq!(
        model_of("change", "plan")?,
        given(Layer::HostKind, "opus"),
        "the change's model"
    );
    ensure_eq!(
        model_of("fix", "one")?,
        given(Layer::HostKind, "sonnet"),
        "the fix's model where the host names another repository's"
    );
    ensure_eq!(
        model_of("fix", "two")?,
        given(Layer::HostRepository, "haiku"),
        "the fix's model the host names for its repository"
    );
    Ok(())
}

/// Where the current agent of the place `kind--name` took its model.
fn model_from(world: &World, kind: &str, name: &str) -> Result<Option<Given>, String> {
    Ok(world
        .status(&World::id(kind, name))?
        .agent
        .ok_or("no agent")?
        .settings
        .from
        .get("model")
        .cloned())
}

fn layer_gave(layer: Layer, value: &str) -> Option<Given> {
    Some(Given {
        layer,
        value: value.into(),
        file: None,
    })
}

fn a_model_for_a_stream_and_for_every_agent(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_stream("work", Some(Stream::default()));
    world.host.set_every_agent(model("sonnet"));
    world.host.set_stream_settings("work", model("opus"));
    world
        .host
        .set_settings(None, "fix", for_every_stage(model("haiku")));
    world
        .kinds
        .set_settings(REPOSITORY, "change", for_every_stage(model("other")));
    let in_stream = |kind: &str, name: &str, stream: Option<&str>| Launch {
        stream: stream.map(str::to_string),
        ..launch(kind, name, Some("do it"))
    };
    for (kind, name, stream, layer, value) in [
        ("change", "work", Some("work"), Layer::HostStream, "opus"),
        ("change", "plain", None, Layer::Host, "sonnet"),
        ("fix", "work", Some("work"), Layer::HostKind, "haiku"),
        ("fix", "plain", None, Layer::HostKind, "haiku"),
    ] {
        launched(&world.engine.launch(&in_stream(kind, name, stream)))?;
        ensure_eq!(
            model_from(&world, kind, name)?,
            layer_gave(layer, value),
            format!("the {kind} in {}'s model", stream.unwrap_or("default"))
        );
    }
    Ok(())
}

fn a_model_for_every_kind_of_a_repository(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_every_kind("/elsewhere", model("opus"));
    world
        .host
        .set_settings(None, "fix", for_every_stage(model("haiku")));
    world.kinds.set_every_kind(REPOSITORY, model("sonnet"));
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    launched(&world.engine.launch(&launch("chore", "one", Some("x"))))?;
    ensure_eq!(
        model_from(&world, "fix", "one")?,
        layer_gave(Layer::HostKind, "haiku"),
        "a fix's model where the host names another repository"
    );
    ensure_eq!(
        model_from(&world, "chore", "one")?,
        layer_gave(Layer::Repository, "sonnet"),
        "a chore's model from the repository's [agents]"
    );
    world.host.set_every_kind(REPOSITORY, model("opus"));
    for kind in ["fix", "chore"] {
        launched(&world.engine.launch(&launch(kind, "two", Some("x"))))?;
        ensure_eq!(
            model_from(&world, kind, "two")?,
            layer_gave(Layer::HostRepository, "opus"),
            format!("a {kind}'s model the host names for every kind of its repository")
        );
    }
    Ok(())
}

fn a_mode_beside_a_model(_: &()) -> Outcome {
    let world = World::new();
    the_fakes_map(&world);
    world
        .host
        .set_settings(None, "fix", for_every_stage(model("sonnet")));
    world.host.set_settings(
        Some(REPOSITORY),
        "fix",
        for_every_stage(in_mode(Mode::Edits)),
    );
    world
        .kinds
        .set_settings(REPOSITORY, "fix", for_every_stage(in_mode(Mode::Ask)));
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world
        .host
        .set_settings(Some(REPOSITORY), "fix", KindSettings::default());
    world.host.set_settings(
        Some("/elsewhere"),
        "fix",
        for_every_stage(in_mode(Mode::Edits)),
    );
    launched(&world.engine.launch(&launch("fix", "two", Some("x"))))?;
    let given = |layer, value: &str| {
        Some(Given {
            layer,
            value: value.into(),
            file: None,
        })
    };
    for (name, mode, value) in [
        ("one", given(Layer::HostRepository, "edits"), "edit-files"),
        ("two", given(Layer::Repository, "ask"), "ask-each"),
    ] {
        let id = World::id("fix", name);
        ensure_eq!(
            passed(&world, &World::identity("fix", name, "code", 1))?,
            Some(value.to_string()),
            "the value passed in {name}"
        );
        ensure_eq!(mode_from(&world, &id)?, mode, "the mode of {name}");
        let agent = world.status(&id)?.agent.ok_or("no agent")?;
        ensure_eq!(
            agent.settings.from.get("model").cloned(),
            given(Layer::HostKind, "sonnet"),
            "the model of {name}"
        );
    }
    Ok(())
}

fn the_accounts_variables(_: &()) -> Outcome {
    let world = World::new();
    one_account(
        &world,
        &[
            ("AGENT_HOME", "~/.agent-work-1"),
            ("TOOL_HOME", "$HOME/tool"),
        ],
    );
    launched(&world.engine.launch(&launch("fix", "one", Some("mend it"))))?;
    let command = opened(&world, &World::identity("fix", "one", "code", 1))?;
    ensure_eq!(
        command.env.get("AGENT_HOME").map(String::as_str),
        Some("/home/user/.agent-work-1"),
        "AGENT_HOME"
    );
    ensure_eq!(
        command.env.get("TOOL_HOME").map(String::as_str),
        Some("/home/user/tool"),
        "TOOL_HOME"
    );
    let agent = world
        .status(&World::id("fix", "one"))?
        .agent
        .ok_or("no agent")?;
    let variables: Vec<(&str, Layer)> = agent
        .settings
        .from
        .iter()
        .filter_map(|(key, given)| key.strip_prefix("env.").map(|name| (name, given.layer)))
        .collect();
    ensure_eq!(
        variables,
        vec![
            ("AGENT_HOME", Layer::Account),
            ("TOOL_HOME", Layer::Account)
        ],
        "the variables status names, each from the account"
    );
    ensure_eq!(
        agent.settings.env.keys().collect::<Vec<_>>(),
        vec!["AGENT_HOME", "TOOL_HOME"],
        "the variables of the agent's settings"
    );
    Ok(())
}

fn the_hosts_configuration_changes_while_a_stage_works(_: &()) -> Outcome {
    let world = World::new();
    one_account(&world, &[("AGENT_HOME", "~/.agent-work")]);
    let id = World::id("change", "plan");
    launched(
        &world
            .engine
            .launch(&launch("change", "plan", Some("plan it"))),
    )?;
    to_code(&world, &id, "plan")?;
    let closes = world.terminal.log.count("close");
    one_account(&world, &[("AGENT_HOME", "~/.other")]);
    world.settle(&id);
    let code = opened(&world, &World::identity("change", "plan", "code", 1))?;
    ensure_eq!(
        code.env.get("AGENT_HOME").map(String::as_str),
        Some("/home/user/.agent-work"),
        "code's agent keeps the value it started with"
    );
    ensure_eq!(
        (
            world.terminal.log.count("close"),
            world.stage_state(&id, "code")
        ),
        (closes, Some(StageState::Begun)),
        "agents ended and code's state after the configuration's change"
    );
    let held = world.held(&id).ok_or("no held state")?;
    let kept = held.stages[1].start.as_ref().ok_or("no start of code")?;
    ensure_eq!(
        kept.from
            .get("env.AGENT_HOME")
            .map(|given| given.value.as_str()),
        Some(SET),
        "code's start keeps the variable by its name alone"
    );
    to_verify(&world, &id, "plan")?;
    let verify = opened(&world, &World::identity("change", "plan", "verify", 1))?;
    ensure_eq!(
        verify.env.get("AGENT_HOME").map(String::as_str),
        Some("/home/user/.other"),
        "verify starts with the new value"
    );
    Ok(())
}

fn an_account_added_to_a_pool(_: &()) -> Outcome {
    let world = World::new();
    pool(
        &world,
        "work",
        Strategy::FillFirst,
        vec![account("work-1", None)],
    );
    world.host.set_host_pool(Some("work"));
    let id = World::id("change", "plan");
    launched(
        &world
            .engine
            .launch(&launch("change", "plan", Some("plan it"))),
    )?;
    to_code(&world, &id, "plan")?;
    let closes = world.terminal.log.count("close");
    pool(
        &world,
        "work",
        Strategy::FillFirst,
        vec![account("work-0", None), account("work-1", None)],
    );
    world.settle(&id);
    let account_of = |stage: usize| -> Result<Option<(String, AccountFrom)>, String> {
        Ok(world.held(&id).ok_or("no held state")?.stages[stage]
            .start
            .as_ref()
            .and_then(|start| start.account.as_ref())
            .map(|account| (account.name.clone(), account.from)))
    };
    ensure_eq!(
        account_of(1)?,
        Some(("work-1".to_string(), AccountFrom::Strategy)),
        "code's account"
    );
    ensure_eq!(world.terminal.log.count("close"), closes, "agents ended");
    to_verify(&world, &id, "plan")?;
    ensure_eq!(
        account_of(2)?,
        Some(("work-0".to_string(), AccountFrom::Strategy)),
        "verify's account, the strategy's pick of the account added first in order"
    );
    let other = fix_in(&world, None, "other")?;
    ensure_eq!(
        super::account_pools::account_of(&world, &other, "code"),
        Some(("work".to_string(), "work-0".to_string())),
        "another intent's start, on the account added first in order"
    );
    Ok(())
}

fn an_unbound_program_refuses_the_launch(_: &()) -> Outcome {
    let world = World::new();
    let mut change = launch("change", "plan", Some("plan it"));
    change.settings.insert(
        "code".into(),
        Settings {
            program: Some("nothing-here".into()),
            ..Settings::default()
        },
    );
    let reason = refused(&world.engine.launch(&change))?;
    ensure!(
        reason.contains("nothing-here") && reason.contains("code") && reason.contains("launch"),
        "the refusal: {reason}"
    );
    ensure_eq!(world.place.log.count("make"), 0, "places made");
    ensure!(
        world.held(&World::id("change", "plan")).is_none(),
        "held state written"
    );
    Ok(())
}

fn a_later_start_refused_until_a_retry(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("change", "plan");
    launched(
        &world
            .engine
            .launch(&launch("change", "plan", Some("plan it"))),
    )?;
    to_code(&world, &id, "plan")?;
    one_account(&world, &[("X", "$NOT_SET")]);
    world.terminal.log.clear();
    world.tick("change/plan", "plan", 1, 1);
    world.settle(&id);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "verify"),
        Some(StageState::Refused),
        "verify"
    );
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    let status = world.status(&id)?;
    let refusal = status.stages[2]
        .refused_setting
        .clone()
        .ok_or("no setting named")?;
    ensure!(
        refusal.contains("NOT_SET") && refusal.contains("work-1"),
        "the refusal: {refusal}"
    );
    let retried = refused(
        &world
            .engine()
            .retry(&id, Retry::Stage("verify".into()), None, false),
    );
    ensure!(retried.is_ok(), "a retry with nothing mended was taken");
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    world.host.set_login("NOT_SET", Some("set"));
    let answer = world
        .engine()
        .retry(&id, Retry::Stage("verify".into()), None, false);
    ensure!(answer.refusal().is_none(), "the retry: {answer:?}");
    let verify = opened(&world, &World::identity("change", "plan", "verify", 1))?;
    ensure_eq!(verify.env.get("X").map(String::as_str), Some("set"), "X");
    ensure_eq!(
        world.status(&id)?.stages[2].refused_setting,
        None,
        "the refusal after the start"
    );
    Ok(())
}

fn a_stage_the_kind_lacks(_: &()) -> Outcome {
    let world = World::new();
    world
        .host
        .set_settings(None, "fix", for_stage("review", model("ignored")));
    let mut fix = launch("fix", "one", Some("mend it"));
    fix.settings.insert("review".into(), model("large"));
    let reason = refused(&world.engine.launch(&fix))?;
    ensure!(
        reason.contains("review") && reason.contains("launch"),
        "the refusal: {reason}"
    );
    world
        .kinds
        .set_settings(REPOSITORY, "fix", for_stage("review", model("large")));
    let reason = refused(&world.engine.launch(&launch("fix", "two", Some("x"))))?;
    ensure!(
        reason.contains("review") && reason.contains("repository"),
        "the refusal: {reason}"
    );
    ensure_eq!(world.place.log.count("make"), 0, "places made");
    world
        .kinds
        .set_settings(REPOSITORY, "fix", KindSettings::default());
    launched(&world.engine.launch(&launch("fix", "three", Some("x"))))?;
    Ok(())
}

fn the_repositorys_settings_kept(_: &()) -> Outcome {
    let world = World::new();
    let base = world.git.branch_head(REPOSITORY, "main").ok_or("no base")?;
    world
        .kinds
        .set_settings_at(REPOSITORY, &base, "change", for_every_stage(model("opus")));
    let id = World::id("change", "plan");
    launched(
        &world
            .engine
            .launch(&launch("change", "plan", Some("plan it"))),
    )?;
    let next = world.git.commit(REPOSITORY, "main", &["next.rs"]);
    world.kinds.set_settings_at(
        REPOSITORY,
        &next,
        "change",
        for_every_stage(model("sonnet")),
    );
    to_code(&world, &id, "plan")?;
    let command = opened(&world, &World::identity("change", "plan", "code", 1))?;
    ensure!(
        command
            .args
            .windows(2)
            .any(|pair| pair == ["--model", "opus"]),
        "code's model: {:?}",
        command.args
    );
    Ok(())
}

fn keep_open_from_the_hosts_kind(_: &()) -> Outcome {
    let world = World::new();
    world
        .host
        .set_settings(None, "fix", for_every_stage(kept_open("10m")));
    let id = fix_in(&world, None, "one")?;
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code"
    );
    ensure_eq!(
        keep_open_of(&world, &id)?,
        (layer_gave(Layer::HostKind, "10m"), Some("10m".into())),
        "code's keep_open from the host's kind"
    );
    Ok(())
}

fn keep_open_the_hosts_kind_over_its_stream(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_stream("work", Some(Stream::default()));
    world.host.set_stream_settings("work", kept_open("2h"));
    world
        .host
        .set_settings(None, "fix", for_every_stage(kept_open("10m")));
    let fix = fix_in(&world, Some("work"), "one")?;
    ensure_eq!(
        keep_open_of(&world, &fix)?,
        (layer_gave(Layer::HostKind, "10m"), Some("10m".into())),
        "a fix in work keeps the host's kind's"
    );
    launched(&world.engine.launch(&Launch {
        stream: Some("work".into()),
        ..launch("change", "one", Some("plan it"))
    }))?;
    let change = World::id("change", "one");
    world.settle(&change);
    ensure_eq!(
        keep_open_of(&world, &change)?,
        (layer_gave(Layer::HostStream, "2h"), Some("2h".into())),
        "a change in work keeps the stream's"
    );
    Ok(())
}

fn keep_open_the_launch_over_the_host(_: &()) -> Outcome {
    let world = World::new();
    world
        .host
        .set_settings(None, "fix", for_every_stage(kept_open("10m")));
    let mut fix = launch("fix", "one", Some("x"));
    fix.settings.insert("code".into(), kept_open("0"));
    launched(&world.engine.launch(&fix))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    ensure_eq!(
        keep_open_of(&world, &id)?,
        (layer_gave(Layer::Launch, "0"), Some("0".into())),
        "code's keep_open from the launch"
    );
    Ok(())
}

fn keep_open_from_no_layer(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_in(&world, None, "one")?;
    ensure_eq!(
        keep_open_of(&world, &id)?,
        (layer_gave(Layer::Default, "1h"), Some("1h".into())),
        "code's keep_open where no layer gives one"
    );
    ensure_eq!(flume_core::KEEP_OPEN, 60 * 60, "flume's own time kept open");
    Ok(())
}

fn hibernate_after_from_the_hosts_kind(_: &()) -> Outcome {
    let world = World::new();
    world
        .host
        .set_settings(None, "research", for_every_stage(hibernates_after("20m")));
    let id = world.researching(launch("research", "one", Some("weigh it")))?;
    ensure_eq!(
        hibernate_after_of(&world, &id)?,
        (layer_gave(Layer::HostKind, "20m"), Some("20m".into())),
        "talk's hibernate_after from the host's kind"
    );
    Ok(())
}

fn hibernate_after_from_no_layer(_: &()) -> Outcome {
    let world = World::new();
    let id = world.researching(launch("research", "one", Some("weigh it")))?;
    ensure_eq!(
        hibernate_after_of(&world, &id)?,
        (layer_gave(Layer::Default, "1h"), Some("1h".into())),
        "talk's hibernate_after where no layer gives one"
    );
    ensure_eq!(
        flume_core::HIBERNATE_AFTER,
        60 * 60,
        "flume's own hibernate time"
    );
    Ok(())
}

fn hibernate_after_read_at_each_start(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_every_agent(hibernates_after("1h"));
    let (id, _) = super::hibernation::hibernated_talk(&world, "one")?;
    world.host.set_every_agent(hibernates_after("15m"));
    if let Some(reason) = world.engine().resume(&id).refusal() {
        return Err(format!("the resume was refused: {reason}"));
    }
    let resumed = super::hibernation::talk_resumed("one", 1, 1);
    let start = super::hibernation::start_now(&world, &id, "talk")?;
    ensure_eq!(
        (start.identity, start.settings.hibernate_after),
        (resumed, Some("15m".into())),
        "talk's resume and its hibernate_after"
    );
    ensure_eq!(
        hibernate_after_of(&world, &id)?.0,
        layer_gave(Layer::Host, "15m"),
        "talk's resume's hibernate_after from the host as it stands at its start"
    );
    Ok(())
}

fn keep_open_changed_after_the_launch(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_every_agent(kept_open("1h"));
    let id = World::id("change", "plan");
    launched(
        &world
            .engine
            .launch(&launch("change", "plan", Some("plan it"))),
    )?;
    world.settle(&id);
    ensure_eq!(
        keep_open_of(&world, &id)?,
        (layer_gave(Layer::Host, "1h"), Some("1h".into())),
        "construct's keep_open as it started"
    );
    world.host.set_every_agent(kept_open("15m"));
    to_code(&world, &id, "plan")?;
    let held = world.held(&id).ok_or("no held state")?;
    let kept = |stage: usize| {
        held.stages[stage]
            .start
            .as_ref()
            .and_then(|start| start.settings.keep_open.clone())
    };
    ensure_eq!(
        (kept(0), kept(1)),
        (Some("1h".into()), Some("15m".into())),
        "construct's start keeps 1h and code's starts with 15m"
    );
    ensure_eq!(
        keep_open_of(&world, &id)?.0,
        layer_gave(Layer::Host, "15m"),
        "code's keep_open from the host as it stands at its start"
    );
    Ok(())
}

/// drive-variables' "From the host's kind".
fn drive_variables_from_the_hosts_kind(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_settings(
        None,
        "fix",
        for_every_stage(drive_variables(&["TOOL_DRIVE"])),
    );
    let id = fix_in(&world, None, "one")?;
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code"
    );
    ensure_eq!(
        drive_variables_of(&world, &id)?,
        (
            names_gave(Layer::HostKind, &["TOOL_DRIVE"]),
            kept(&["TOOL_DRIVE"])
        ),
        "code's drive variables from the host's kind"
    );
    Ok(())
}

/// drive-variables' "A stage's own before its kind's".
fn drive_variables_a_stages_own_before_its_kinds(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_settings(
        None,
        "change",
        KindSettings {
            every_stage: drive_variables(&["TOOL_DRIVE"]),
            stages: BTreeMap::from([("verify".into(), drive_variables(&["OTHER_DRIVE"]))]),
        },
    );
    let id = World::id("change", "plan");
    launched(
        &world
            .engine
            .launch(&launch("change", "plan", Some("plan it"))),
    )?;
    to_code(&world, &id, "plan")?;
    ensure_eq!(
        drive_variables_of(&world, &id)?,
        (
            names_gave(Layer::HostKind, &["TOOL_DRIVE"]),
            kept(&["TOOL_DRIVE"])
        ),
        "code's drive variables, the kind's for every stage"
    );
    to_verify(&world, &id, "plan")?;
    ensure_eq!(
        drive_variables_of(&world, &id)?,
        (
            names_gave(Layer::HostKind, &["OTHER_DRIVE"]),
            kept(&["OTHER_DRIVE"])
        ),
        "verify's drive variables, its own"
    );
    Ok(())
}

/// drive-variables' "The host's kind before its stream".
fn drive_variables_the_hosts_kind_before_its_stream(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_stream("work", Some(Stream::default()));
    world
        .host
        .set_stream_settings("work", drive_variables(&["OTHER_DRIVE"]));
    world.host.set_settings(
        None,
        "fix",
        for_every_stage(drive_variables(&["TOOL_DRIVE"])),
    );
    let id = fix_in(&world, Some("work"), "one")?;
    ensure_eq!(
        drive_variables_of(&world, &id)?,
        (
            names_gave(Layer::HostKind, &["TOOL_DRIVE"]),
            kept(&["TOOL_DRIVE"])
        ),
        "a fix in work takes the host's kind's"
    );
    Ok(())
}

/// drive-variables' "Read at each start".
fn drive_variables_read_at_each_start(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_every_agent(drive_variables(&["TOOL_DRIVE"]));
    let id = World::id("change", "plan");
    launched(
        &world
            .engine
            .launch(&launch("change", "plan", Some("plan it"))),
    )?;
    to_code(&world, &id, "plan")?;
    world
        .host
        .set_every_agent(drive_variables(&["OTHER_DRIVE"]));
    to_verify(&world, &id, "plan")?;
    let held = world.held(&id).ok_or("no held state")?;
    let kept_by = |stage: &str| {
        held.stages
            .iter()
            .filter(|held| held.name == stage)
            .find_map(|held| held.start.as_ref())
            .and_then(|start| start.settings.drive_variables.clone())
    };
    ensure_eq!(
        (kept_by("code"), kept_by("verify")),
        (kept(&["TOOL_DRIVE"]), kept(&["OTHER_DRIVE"])),
        "code's start keeps TOOL_DRIVE and verify's starts with OTHER_DRIVE"
    );
    ensure_eq!(
        drive_variables_of(&world, &id)?.0,
        names_gave(Layer::Host, &["OTHER_DRIVE"]),
        "verify's drive variables from the host as it stands at its start"
    );
    let code = opened(&world, &World::identity("change", "plan", "code", 1))?;
    let verify = opened(&world, &World::identity("change", "plan", "verify", 1))?;
    ensure_eq!(
        (beside_the_agents(&code), beside_the_agents(&verify)),
        (
            env_in(&world, &id, &[("TOOL_DRIVE", "local")])?,
            env_in(&world, &id, &[("OTHER_DRIVE", "local")])?
        ),
        "code's agent keeps TOOL_DRIVE and verify's opens with OTHER_DRIVE alone"
    );
    Ok(())
}

/// drive-variables' "A place of an attached drive".
fn drive_variables_of_an_attached_drive(_: &()) -> Outcome {
    let world = attached_to(&["drv-a"]);
    one_account(&world, &[("ACCOUNT_HOME", "~/.account")]);
    world
        .host
        .set_every_agent(drive_variables(&["TOOL_DRIVE", "OTHER_DRIVE"]));
    let id = fix_naming(&world, "one", Some("drv-a"))?;
    ensure_eq!(
        account_of(&world, &id, "code"),
        Some(("work".to_string(), "work-1".to_string())),
        "code's account"
    );
    let command = opened(&world, &World::identity("fix", "one", "code", 1))?;
    ensure_eq!(
        beside_the_agents(&command),
        env_in(
            &world,
            &id,
            &[
                ("ACCOUNT_HOME", "/home/user/.account"),
                ("OTHER_DRIVE", "drv-a"),
                ("TOOL_DRIVE", "drv-a"),
            ]
        )?,
        "code's environment, each drive variable the place's drive beside the account's"
    );
    Ok(())
}

/// drive-variables' "A place of local".
fn drive_variables_of_local(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_every_agent(drive_variables(&["TOOL_DRIVE"]));
    let id = fix_naming(&world, "one", None)?;
    let command = opened(&world, &World::identity("fix", "one", "code", 1))?;
    ensure_eq!(
        beside_the_agents(&command),
        env_in(&world, &id, &[("TOOL_DRIVE", "local")])?,
        "code's environment for a place of local"
    );
    Ok(())
}

/// drive-variables' "Under no pool".
fn drive_variables_under_no_pool(_: &()) -> Outcome {
    let world = attached_to(&["drv-a"]);
    world.host.set_every_agent(drive_variables(&["TOOL_DRIVE"]));
    let id = fix_naming(&world, "one", Some("drv-a"))?;
    ensure_eq!(account_of(&world, &id, "code"), None, "code's account");
    let command = opened(&world, &World::identity("fix", "one", "code", 1))?;
    ensure_eq!(
        beside_the_agents(&command),
        env_in(&world, &id, &[("TOOL_DRIVE", "drv-a")])?,
        "code's environment under no pool"
    );
    Ok(())
}

/// drive-variables' "No layer gives one".
fn drive_variables_from_no_layer(_: &()) -> Outcome {
    let world = attached_to(&["drv-a"]);
    one_account(&world, &[("ACCOUNT_HOME", "~/.account")]);
    let id = fix_naming(&world, "one", Some("drv-a"))?;
    let command = opened(&world, &World::identity("fix", "one", "code", 1))?;
    ensure_eq!(
        beside_the_agents(&command),
        env_in(&world, &id, &[("ACCOUNT_HOME", "/home/user/.account")])?,
        "code's environment beside the fake agent's own, its account's alone"
    );
    ensure!(
        command.env.values().all(|value| value != "drv-a"),
        "a variable holds the place's drive: {:?}",
        command.env
    );
    ensure_eq!(
        drive_variables_of(&world, &id)?,
        (None, None),
        "code's drive variables where no layer gives one"
    );
    Ok(())
}

/// drive-variables' "An empty list before a farther layer".
fn drive_variables_an_empty_list(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_every_agent(drive_variables(&["TOOL_DRIVE"]));
    world.host.set_every_kind(REPOSITORY, drive_variables(&[]));
    let one = fix_naming(&world, "one", None)?;
    ensure_eq!(
        drive_variables_of(&world, &one)?,
        (names_gave(Layer::HostRepository, &[]), kept(&[])),
        "a fix's drive variables where its repository's are []"
    );
    let command = opened(&world, &World::identity("fix", "one", "code", 1))?;
    ensure_eq!(
        beside_the_agents(&command),
        env_in(&world, &one, &[])?,
        "code's environment where its repository's drive variables are []"
    );
    world.host.set_every_kind(REPOSITORY, Settings::default());
    world
        .host
        .set_every_kind("/elsewhere", drive_variables(&[]));
    let two = fix_naming(&world, "two", None)?;
    ensure_eq!(
        drive_variables_of(&world, &two)?,
        (
            names_gave(Layer::Host, &["TOOL_DRIVE"]),
            kept(&["TOOL_DRIVE"])
        ),
        "a fix's drive variables where another repository's are []"
    );
    let command = opened(&world, &World::identity("fix", "two", "code", 1))?;
    ensure_eq!(
        beside_the_agents(&command),
        env_in(&world, &two, &[("TOOL_DRIVE", "local")])?,
        "code's environment where another repository's drive variables are []"
    );
    Ok(())
}

/// drive-variables' "An account that gives the drive".
fn drive_variables_an_account_gives(_: &()) -> Outcome {
    let world = World::new();
    one_account(&world, &[("TOOL_DRIVE", "drv-b")]);
    world.host.set_every_agent(drive_variables(&["TOOL_DRIVE"]));
    world.terminal.log.clear();
    let id = fix_naming(&world, "one", None)?;
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Refused),
        "code"
    );
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    let refusal = world
        .status(&id)?
        .stages
        .iter()
        .find(|stage| stage.name == "code")
        .and_then(|stage| stage.refused_setting.clone())
        .ok_or("no setting named")?;
    ensure!(
        refusal.contains("TOOL_DRIVE")
            && refusal.contains("work-1")
            && refusal.contains("code")
            && refusal.contains("the layer host"),
        "the refusal: {refusal}"
    );
    let retried = refused(
        &world
            .engine()
            .retry(&id, Retry::Stage("code".into()), None, false),
    );
    ensure!(retried.is_ok(), "a retry with nothing mended was taken");
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    world.host.set_every_agent(Settings::default());
    let answer = world
        .engine()
        .retry(&id, Retry::Stage("code".into()), None, false);
    ensure!(answer.refusal().is_none(), "the retry: {answer:?}");
    let code = opened(&world, &World::identity("fix", "one", "code", 1))?;
    ensure_eq!(
        beside_the_agents(&code),
        env_in(&world, &id, &[("TOOL_DRIVE", "drv-b")])?,
        "code's environment, the account's alone"
    );
    Ok(())
}
