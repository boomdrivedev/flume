//! A command that asks flume host to run it
//! (each-command-of-flume-asks-flume-host): refused before it does anything
//! where no flume host answers, and else run by flume host's own engine,
//! here served over the conformance world's fakes through weir-resident's
//! kit, its output and its exit those that the same command code gives
//! where it runs.

use crate::common::{resident, Scratch};
use flume::commands::{self, asked, asked::Caller, Build, Outcome};
use flume::host::repositories::Repositories;
use flume::resident::Opened;
use flume::served::{self, CoreReads};
use flume_conformance::engine::world::{launch, World};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use weir_resident::kit::{self, Kit, Setup};

/// flume host serving commands over cores of `build` on a socket in the
/// kit's state folder, which it gives.
fn serving(kit: &Kit, build: Build) -> PathBuf {
    let socket = kit.state().join("host.sock");
    let listener = served::bind(&socket).expect("the socket");
    let (changed, following) = tokio::sync::watch::channel(0);
    let (holder, _) = Repositories::over(kit.state());
    let (store_asks, _) = tokio::sync::mpsc::unbounded_channel();
    let tasks = kit.tasks().scope();
    let calls = flume::git::ChildCall::of(Arc::new(kit::Scripted::default()));
    let reads = Arc::new(
        CoreReads::with_store(
            build.clone(),
            tasks.clone(),
            store_asks,
            Arc::new(Opened::default()),
        )
        .commanding(build, calls),
    );
    let serving = tasks.clone();
    tasks.spawn(move |_| async move {
        let _changed = changed;
        let say: flume::resident::Say = Arc::new(|_| {});
        served::serve(listener, reads, Arc::new(holder), following, &serving, say).await;
    });
    socket
}

/// What the command `words` says, asked of the flume host on `socket` in the
/// environment `env`. The command builds no core of its own.
async fn asking(kit: &Kit, socket: &Path, env: &[(&str, &str)], words: &[&str]) -> Outcome {
    let socket = socket.to_path_buf();
    let owned = |words: &[&str]| -> Vec<String> { words.iter().map(|w| w.to_string()).collect() };
    let words = owned(words);
    let env: Vec<(String, String)> = env
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect();
    kit.tasks()
        .core(move |_| {
            let var = |name: &str| {
                env.iter()
                    .find(|(given, _)| given == name)
                    .map(|(_, value)| value.clone())
            };
            commands::run_asking(
                std::iter::once("flume".to_string()).chain(words),
                &Caller::at(&var, Ok("/".into())),
                &|| panic!("the command built a core"),
                &|ask| served::command_at(&socket, ask),
            )
        })
        .await
}

/// A world with a fix named one launched in it.
fn a_fix() -> (Arc<World>, String) {
    let world = Arc::new(World::new());
    let launched = world.engine.launch(&launch("fix", "one", Some("x")));
    assert!(launched.refusal().is_none(), "{launched:?}");
    (world, World::id("fix", "one").to_string())
}

/// each-command-of-flume-asks-flume-host's "No flume host", by flume's own
/// binary on a host of the test's own: each command that acts is refused,
/// exiting 1 and naming the socket, and writes nothing in flume's folders.
#[test]
fn a_command_with_no_flume_host_is_refused_and_writes_nothing() {
    let scratch = Scratch::new("asked-none");
    for folder in ["state/flume", "config", "data", "home", "user"] {
        std::fs::create_dir_all(scratch.path(folder)).expect("the host's folder");
    }
    let var = |name: &str| match name {
        "XDG_STATE_HOME" => Some(scratch.path("state").into_os_string()),
        resident::USER_SCRATCH => Some(scratch.path("user").into_os_string()),
        _ => None,
    };
    let socket = served::socket_from(var).expect("the socket's path");
    let place = scratch.path("fix--one").display().to_string();
    let every: [&[&str]; 8] = [
        &["drop", &place, "--force"],
        &["message", &place, "go on"],
        &["retry", &place],
        &["priority", &place, "3"],
        &["tidy"],
        &["settle"],
        &["inbox", "--recipient", "ops"],
        &["wake", "east/planner"],
    ];
    for words in every {
        let output = Command::new(env!("CARGO_BIN_EXE_flume"))
            .args(words)
            .current_dir(&scratch.root)
            .env_clear()
            .env("XDG_STATE_HOME", scratch.path("state"))
            .env("XDG_CONFIG_HOME", scratch.path("config"))
            .env("XDG_DATA_HOME", scratch.path("data"))
            .env("HOME", scratch.path("home"))
            .env(resident::USER_SCRATCH, scratch.path("user"))
            .output()
            .expect("flume runs");
        let text = String::from_utf8_lossy(&output.stdout);
        assert_eq!(output.status.code(), Some(1), "{words:?}: {text}");
        assert!(
            text.contains(&socket.display().to_string()),
            "{words:?} names no socket: {text}"
        );
        for folder in ["state/flume", "config", "data", "home", "user"] {
            let held: Vec<_> = std::fs::read_dir(scratch.path(folder))
                .expect("the host's folder")
                .flatten()
                .map(|entry| entry.path())
                .collect();
            assert!(held.is_empty(), "{words:?} wrote {held:?}");
        }
    }
}

/// flume host acts with its own engine, and the command prints and exits as
/// the command code does where it runs: an act, reads of what waits, a wait
/// that ends at its bound, and refusals.
#[test]
fn a_commands_output_and_exit_are_those_of_its_code() {
    kit::run(Setup::default(), |kit| async move {
        let ((world, place), (twin, _)) = (a_fix(), a_fix());
        let hosted = world.clone();
        let socket = serving(&kit, Arc::new(move || Ok(hosted.engine())));
        let every: [&[&str]; 8] = [
            &["priority", &place, "7"],
            &["inbox", "--recipient", "ops"],
            &["inbox", "--recipient", "ops", "--json"],
            &[
                "wait",
                &place,
                "--submission",
                "--recipient",
                "ops",
                "--timeout",
                "0",
            ],
            &["settle", "--every", "0"],
            &["message", "/nowhere/fix--two", "go on"],
            &["retry", &place, "--answers", "no-key"],
            &["drop", &place, "--force"],
        ];
        for words in every {
            let here = commands::run(
                std::iter::once("flume").chain(words.iter().copied()),
                &|_| None,
                &|| Ok(twin.engine()),
                &|| Ok(()),
            );
            assert_eq!(asking(&kit, &socket, &[], words).await, here, "{words:?}");
        }
        assert_eq!(
            world.terminal.log.count("close"),
            twin.terminal.log.count("close"),
            "flume host's engine closed the agent"
        );
    });
}

/// Words that do not parse are the command's own to refuse, with no ask.
#[test]
fn words_that_do_not_parse_ask_nothing() {
    let outcome = commands::run_asking(
        ["flume", "drop"],
        &Caller::at(&|_| None, Ok("/".into())),
        &|| panic!("the command built a core"),
        &|_| panic!("flume host is asked"),
    );
    assert_eq!((outcome.code, outcome.usage), (2, true), "{}", outcome.text);
}

/// The variables that a command reads reach flume host's core as the
/// caller's own, and no other variable is sent.
#[test]
fn a_commands_variables_are_its_callers() {
    kit::run(Setup::default(), |kit| async move {
        let (world, place) = a_fix();
        let read = Arc::new(Mutex::new(vec![]));
        let reads = read.clone();
        let socket = serving(
            &kit,
            Arc::new(move || {
                reads.lock().unwrap().push((
                    asked::var("FLUME_RECIPIENT"),
                    asked::var("FLUME_AGENT"),
                    asked::var("FLUME_NOT_SENT"),
                ));
                Ok(world.engine())
            }),
        );
        let env = [
            ("FLUME_RECIPIENT", "ops"),
            ("FLUME_NOT_SENT", "a variable no command reads"),
        ];
        let outcome = asking(&kit, &socket, &env, &["priority", &place, "7"]).await;
        assert_eq!(outcome.code, 0, "{}", outcome.text);
        let read = read.lock().unwrap();
        assert!(!read.is_empty(), "no core was built");
        for variables in read.iter() {
            assert_eq!(*variables, (Some("ops".to_string()), None, None));
        }
    });
}
