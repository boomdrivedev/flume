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
use flume::served::{self, CoreReads, SocketDrives};
use flume_conformance::engine::world::{launch, World};
use flume_core::drive::LOCAL_DRIVE;
use flume_seams::{DriveStore, DriveStores, HostRecords};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use weir_resident::kit::{self, Kit, Setup};

/// flume host serving commands over cores of `build` on a socket in the
/// kit's state folder, which it gives.
fn serving(kit: &Kit, build: Build) -> PathBuf {
    serving_over(kit, build, Arc::new(Opened::default()))
}

/// flume host as [`serving`] serves it, over the stores that `opened` holds.
fn serving_over(kit: &Kit, build: Build, opened: Arc<Opened>) -> PathBuf {
    serving_beside(kit, build.clone(), build, opened)
}

/// flume host as [`serving_over`] serves it, whose commands run on cores of
/// `commands`, and whose status, which it keeps with no caller, on cores of
/// `build`.
fn serving_beside(kit: &Kit, build: Build, commands: Build, opened: Arc<Opened>) -> PathBuf {
    let socket = kit.state().join("host.sock");
    let listener = served::bind(&socket).expect("the socket");
    let (holder, _) = Repositories::over(opened.host_records());
    let (store_asks, _) = tokio::sync::mpsc::unbounded_channel();
    let tasks = kit.tasks().scope();
    let changes = opened.changes().clone();
    let calls = flume::git::ChildCall::of(Arc::new(kit::Scripted::default()));
    let reads = Arc::new(
        CoreReads::with_store(build, tasks.clone(), store_asks, opened).commanding(commands, calls),
    );
    let serving = tasks.clone();
    tasks.spawn(move |_| async move {
        let say: flume::resident::Say = Arc::new(|_| {});
        served::serve(listener, reads, Arc::new(holder), changes, &serving, say).await;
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
                &|ask| served::command_at(&socket, ask, &|_| {}),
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

/// The folders of a host of a test's own.
const FOLDERS: [&str; 5] = ["state/flume", "config", "data", "home", "user"];

/// A host of the test's own that no flume host serves, and where the socket
/// of its flume host would be.
fn a_host(label: &str) -> (Scratch, PathBuf) {
    let scratch = Scratch::new(label);
    for folder in FOLDERS {
        std::fs::create_dir_all(scratch.path(folder)).expect("the host's folder");
    }
    let socket = served::socket_from(|name: &str| match name {
        "XDG_STATE_HOME" => Some(scratch.path("state").into_os_string()),
        resident::USER_SCRATCH => Some(scratch.path("user").into_os_string()),
        _ => None,
    });
    (scratch, socket.expect("the socket's path"))
}

/// flume's own binary with the words `words` on the host of `scratch`.
fn flume_on(scratch: &Scratch, words: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_flume"))
        .args(words)
        .current_dir(&scratch.root)
        .env_clear()
        .env("XDG_STATE_HOME", scratch.path("state"))
        .env("XDG_CONFIG_HOME", scratch.path("config"))
        .env("XDG_DATA_HOME", scratch.path("data"))
        .env("HOME", scratch.path("home"))
        .env(resident::USER_SCRATCH, scratch.path("user"))
        .output()
        .expect("flume runs")
}

/// What `words` prints on its two streams and exits with, where flume host
/// says two times that it still runs the command, and then `answers`.
fn waited(label: &str, words: &[&str], answers: &'static [&'static str]) -> (String, String, i32) {
    use std::io::{BufRead as _, Write as _};
    let (scratch, socket) = a_host(label);
    std::fs::create_dir_all(socket.parent().expect("the socket's folder")).expect("its folder");
    let listener = std::os::unix::net::UnixListener::bind(&socket).expect("the socket");
    let host = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("a connection");
        let mut lines = std::io::BufReader::new(stream.try_clone().expect("the stream")).lines();
        lines.next();
        let hello = serde_json::json!({
            "version": "", "protocol": served::PROTOCOL, "pid": 1, "since": "t"
        });
        writeln!(stream, "{hello}").expect("the hello");
        lines.next();
        let waits = [r#"{"waiting":"10s"}"#, r#"{"waiting":"20s"}"#];
        for line in waits.iter().chain(answers) {
            writeln!(stream, "{line}").expect("a line");
        }
    });
    let output = flume_on(&scratch, words);
    // A command that asked nothing leaves the stand-in no client to wait for.
    drop(std::os::unix::net::UnixStream::connect(&socket));
    host.join().expect("the stand-in");
    let said = |stream: &[u8]| String::from_utf8_lossy(stream).trim_end().to_string();
    let code = output.status.code().expect("an exit");
    (said(&output.stdout), said(&output.stderr), code)
}

/// A command that flume host still runs says so on its error stream, and its
/// output is its answer alone. `flume wait` says so once.
#[test]
fn a_command_that_waits_says_so_beside_its_answer() {
    let done = &[r#"{"out":"{}"}"#, r#"{"exit":0}"#];
    let settled = waited("waits-1", &["settle", "--json"], done);
    assert_eq!(settled, ("{}".into(), "10s\n20s".into(), 0));
    let wait = [
        "wait",
        "/p/fix--one",
        "--submission",
        "--recipient",
        "ops",
        "--json",
    ];
    let ended = waited("waits-2", &wait, done);
    assert_eq!(ended, ("{}".into(), "10s".into(), 0));
}

/// A command that waited and then failed exits as its failure does. Words
/// for the error stream follow the lines there, and a refusal that is the
/// command's answer is its output, as it is where nothing waited.
#[test]
fn a_command_that_waits_and_fails_says_both() {
    let failed = &[r#"{"err":"error: no such stage"}"#, r#"{"exit":2}"#];
    let (out, err, code) = waited("waits-3", &["settle"], failed);
    assert_eq!(
        (out.as_str(), err.as_str(), code),
        ("", "10s\n20s\nerror: no such stage", 2)
    );
    let refused = &[r#"{"error":"it runs no command"}"#];
    let (out, err, code) = waited("waits-4", &["settle", "--json"], refused);
    let answer: serde_json::Value = serde_json::from_str(&out).expect("one JSON");
    let reason = answer["refused"]["refusal"]["reason"].as_str();
    assert!(
        reason.is_some_and(|reason| reason.contains("it runs no command")),
        "{answer}"
    );
    assert_eq!((err.as_str(), code), ("10s\n20s", 1));
}

/// each-command-of-flume-asks-flume-host's "No flume host", by flume's own
/// binary on a host of the test's own: each command that acts on a place or
/// reads the places, and the two that serve a person's own screen, `relay`
/// and `open`, is refused, exiting 1 and naming the socket, and writes
/// nothing in flume's folders.
#[test]
fn a_command_with_no_flume_host_is_refused_and_writes_nothing() {
    let (scratch, socket) = a_host("asked-none");
    let place = scratch.path("fix--one").display().to_string();
    let every: [&[&str]; 14] = [
        &["relay", &place],
        &["open"],
        &["list"],
        &["prompt", &place, "code"],
        &["launches", "--after", "0"],
        &["merge", "lch-1", "--number", "1", "--cancel"],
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
        let output = flume_on(&scratch, words);
        let text = String::from_utf8_lossy(&output.stdout);
        assert_eq!(output.status.code(), Some(1), "{words:?}: {text}");
        assert!(
            text.contains(&socket.display().to_string()),
            "{words:?} names no socket: {text}"
        );
        for folder in FOLDERS {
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
/// caller's own, and no other variable is sent. The status that flume host
/// keeps is no caller's, so its cores are apart
/// (flume-host-answers-status-from-the-status-it-keeps).
#[test]
fn a_commands_variables_are_its_callers() {
    kit::run(Setup::default(), |kit| async move {
        let (world, place) = a_fix();
        let read = Arc::new(Mutex::new(vec![]));
        let reads = read.clone();
        let kept = world.clone();
        let socket = serving_beside(
            &kit,
            Arc::new(move || Ok(kept.engine())),
            Arc::new(move || {
                reads.lock().unwrap().push((
                    asked::var("FLUME_RECIPIENT"),
                    asked::var("FLUME_AGENT"),
                    asked::var("FLUME_NOT_SENT"),
                ));
                Ok(world.engine())
            }),
            Arc::new(Opened::default()),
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

/// Another process reads the host's own store through flume host: the places
/// that it registers, one place's events there and in its drive's store, as
/// the open stores give them. It records nothing there, and where no flume
/// host answers each read is refused with the socket's name, never empty.
#[test]
fn the_hosts_records_are_read_through_flume_host_alone() {
    kit::run(Setup::default(), |kit| async move {
        let (world, _) = a_fix();
        let opened = Arc::new(Opened::default());
        opened.fill_host(world.drives.host());
        opened.fill(LOCAL_DRIVE, Ok(world.drives.store(LOCAL_DRIVE)));
        let hosted = world.clone();
        let build: Build = Arc::new(move || Ok(hosted.engine()));
        let socket = serving_over(&kit, build, opened);
        let nowhere = kit.state().join("nowhere.sock");
        kit.tasks()
            .core(move |_| {
                let (host, drive) = (world.drives.host(), world.drives.store(LOCAL_DRIVE));
                let read = SocketDrives::new(Ok(socket));
                let records = read.host_records();
                let ids = records.registered().expect("the places");
                assert_eq!(ids.len(), 1, "{ids:?}");
                assert_eq!(Ok(&ids), host.registered().as_ref());
                let events = |of: Vec<flume_events::host::Event>| -> Vec<_> {
                    of.iter().map(|one| (one.name(), one.args())).collect()
                };
                let held = events(records.records_of(&ids[0]).expect("the place's records"));
                assert!(!held.is_empty(), "no record of the place");
                assert_eq!(held, events(host.records_of(&ids[0]).expect("its records")));
                let of_drive = |store: Arc<dyn DriveStore>| -> Vec<_> {
                    let events = store.events_of(&ids[0]).expect("the place's events");
                    events.iter().map(|one| (one.name(), one.args())).collect()
                };
                let told = of_drive(read.store(LOCAL_DRIVE));
                assert!(!told.is_empty(), "no event of the place");
                assert_eq!(told, of_drive(drive));
                assert!(records.record(&[]).is_err(), "a record was taken");

                let away = SocketDrives::new(Ok(nowhere.clone()));
                let named = |why: String| {
                    assert!(why.contains(&nowhere.display().to_string()), "{why}");
                };
                named(away.host_records().registered().expect_err("the places"));
                named(
                    away.host_records()
                        .records_of(&ids[0])
                        .expect_err("records"),
                );
                named(
                    away.store(LOCAL_DRIVE)
                        .events_of(&ids[0])
                        .expect_err("events"),
                );
            })
            .await;
    });
}
