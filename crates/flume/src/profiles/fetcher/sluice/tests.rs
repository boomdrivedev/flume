//! The sluice fetcher against a stand-in sluice host on a scratch socket,
//! which says its hello, logs each ask and answers it as the test
//! scripts; the profile's `sluice` is no program, and each call of it is
//! logged, so a test sees that none ran.

use super::*;
use crate::profiles::merge_queue::sluice::{subscription, SluiceCall, SluiceRuns};
use serde_json::json;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// How the stand-in answers its `n`th ask, counted from 0.
type Answer = Arc<dyn Fn(usize, &Value) -> Vec<Value> + Send + Sync>;

/// The calls of the profile's `sluice` that ran, none where the fetcher
/// starts no program.
#[derive(Debug, Default)]
struct Ran(Mutex<Vec<Vec<String>>>);

impl SluiceRuns for Ran {
    fn run(&self, call: &SluiceCall<'_>) -> Result<(Option<i32>, String, String), String> {
        self.0
            .lock()
            .expect("the calls")
            .push(call.args.iter().map(|arg| arg.to_string()).collect());
        Err("no sluice program runs in this test".into())
    }
}

/// A scratch folder for one test, its stand-in's socket under it, and a
/// repository in it with `origin` and one with none.
struct World {
    dir: PathBuf,
    asks: Arc<Mutex<Vec<Value>>>,
    ran: Arc<Ran>,
    fetcher: SluiceFetcher,
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// git run by the test in `dir`, fenced to the remotes the tests make.
fn git(dir: &Path, args: &[&str]) {
    let output = crate::git_fence::fenced(&mut std::process::Command::new("git"))
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .expect("git runs");
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

impl World {
    /// A world whose sluice host, where `version` is given, names it in
    /// its hello and answers each ask by `answer`; with no version, no
    /// sluice host answers.
    fn new(version: Option<&str>, answer: Answer) -> World {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "fsf-{}-{}",
            NEXT.fetch_add(1, Ordering::Relaxed),
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let state = dir.join("state");
        std::fs::create_dir_all(state.join("sluice")).expect("sluice's state folder");
        for (repository, origin) in [("repository", true), ("alone", false)] {
            let at = dir.join(repository);
            std::fs::create_dir_all(&at).expect("the repository's folder");
            git(&at, &["init", "--quiet", "--initial-branch=main"]);
            if origin {
                git(&at, &["remote", "add", "origin", "/nowhere/remote.git"]);
            }
        }
        let asks = Arc::new(Mutex::new(vec![]));
        if let Some(version) = version {
            let socket = subscription::socket_from(|name| match name {
                "XDG_STATE_HOME" => Some(state.clone().into()),
                subscription::USER_SCRATCH => Some(dir.clone().into()),
                _ => None,
            })
            .expect("the stand-in's socket");
            let listener = std::os::unix::net::UnixListener::bind(&socket)
                .unwrap_or_else(|error| panic!("no room for {}: {error}", socket.display()));
            let hello = json!({ "version": version, "pid": 1, "since": "now" });
            let logged = asks.clone();
            std::thread::spawn(move || {
                let mut kept = vec![];
                for (n, stream) in listener.incoming().enumerate() {
                    let Ok(stream) = stream else { return };
                    let mut writer = stream.try_clone().expect("the connection");
                    let mut lines = BufReader::new(stream).lines();
                    let _hello = lines.next();
                    let _ = writeln!(writer, "{hello}");
                    let Some(Ok(line)) = lines.next() else {
                        continue;
                    };
                    let ask: Value = serde_json::from_str(&line).expect("an ask");
                    logged.lock().expect("the asks").push(ask.clone());
                    for line in answer(n, &ask) {
                        // A null line is none: the stand-in keeps the
                        // connection and says nothing more on it.
                        if line.is_null() {
                            kept.push(writer);
                            break;
                        }
                        let _ = writeln!(writer, "{line}");
                    }
                }
            });
        }
        let ran = Arc::new(Ran::default());
        let fetcher = SluiceFetcher::over(
            Sluice::new()
                .with_runs(ran.clone())
                .with_env("XDG_STATE_HOME", Some(&state.to_string_lossy()))
                .with_env(subscription::USER_SCRATCH, Some(&dir.to_string_lossy())),
        );
        World {
            dir,
            asks,
            ran,
            fetcher,
        }
    }

    fn repository(&self) -> String {
        self.dir.join("repository").to_string_lossy().into_owned()
    }

    fn alone(&self) -> String {
        self.dir.join("alone").to_string_lossy().into_owned()
    }

    fn asks(&self) -> Vec<Value> {
        self.asks.lock().expect("the asks").clone()
    }

    fn ran(&self) -> Vec<Vec<String>> {
        self.ran.0.lock().expect("the calls").clone()
    }
}

/// A refresh's `output`, exiting `code`, its document at `revision` begun
/// at `began` with the refusal `refused`.
fn output(code: i32, revision: &str, began: Option<&str>, refused: Option<&str>) -> Value {
    let document = json!({
        "branch": "main",
        "remote": "origin",
        "revision": revision,
        "began": began,
        "ended": began,
        "refused": refused,
    });
    json!({ "output": { "code": code, "stdout": document.to_string(), "stderr": [] } })
}

/// fetcher-profile's "Each exit of the refresh", "A refresh that takes
/// its time" and "A remote the copy lacks".
#[test]
fn the_head_is_asked_of_sluice_host_as_a_refresh() {
    let answers: Answer = Arc::new(|n, _| match n {
        0 => vec![output(0, "R2", Some("2026-12-12T10:00:00Z"), None)],
        1 => vec![output(1, "", Some("2026-12-12T10:00:00Z"), None)],
        2 => vec![output(2, "", None, None)],
        3 => vec![output(
            3,
            "R1",
            Some("2026-12-12T10:00:00Z"),
            Some("could not read from remote"),
        )],
        _ => vec![
            json!({ "stderr": "waiting: sluice host is fetching for the refresh" }),
            json!({ "stderr": "waiting: sluice host is fetching for the refresh" }),
            output(0, "R3", Some("2026-12-12T10:00:10Z"), None),
        ],
    });
    let world = World::new(Some("0.129.0"), answers);
    let repository = world.repository();
    let head = |act| world.fetcher.head(&repository, "origin", "main", act);
    assert_eq!(
        head(HeadFor::Launch),
        RemoteHead::At {
            revision: Revision::new("R2")
        }
    );
    assert_eq!(head(HeadFor::Move), RemoteHead::Lacks);
    assert_eq!(head(HeadFor::Submit), RemoteHead::NoRemote);
    let RemoteHead::Refused { reason } = head(HeadFor::Take) else {
        panic!("a refresh exiting 3 gave a head");
    };
    assert!(
        reason.contains("could not read from remote")
            && reason.contains("as fetched at 2026-12-12T10:00:00Z"),
        "the remote's words and the copy's age: {reason}"
    );
    assert_eq!(
        head(HeadFor::Launch),
        RemoteHead::At {
            revision: Revision::new("R3")
        },
        "a refresh that sends lines while it fetches"
    );
    let folder = folder_of(&repository);
    let asked = json!({
        "ask": "refresh",
        "folder": folder,
        "remote": "origin",
        "branch": "main",
        "json": true,
    });
    assert_eq!(
        world.asks(),
        vec![asked; 5],
        "one refresh ask for each head"
    );
    assert_eq!(
        world
            .fetcher
            .head(&repository, "upstream", "main", HeadFor::Launch),
        RemoteHead::NoRemote,
        "a remote the copy lacks"
    );
    assert_eq!(world.asks().len(), 5, "no ask for a remote the copy lacks");
    assert_eq!(world.ran(), Vec::<Vec<String>>::new(), "no program ran");
}

/// fetcher-profile's "A sluice host too old for the head ask": a release
/// before 0.129.0, and a prerelease of 0.129.0, which SemVer precedence
/// puts before it.
#[test]
fn a_sluice_host_before_0_129_0_is_asked_no_head() {
    for version in ["0.126.0", "0.129.0-pre.1"] {
        let world = World::new(
            Some(version),
            Arc::new(|_, _| vec![output(0, "R2", None, None)]),
        );
        let RemoteHead::Refused { reason } =
            world
                .fetcher
                .head(&world.repository(), "origin", "main", HeadFor::Launch)
        else {
            panic!("a sluice host of {version} was asked a head");
        };
        assert!(
            reason.contains(version) && reason.contains("0.129.0"),
            "the version named and the one flume needs: {reason}"
        );
        let refused = world
            .fetcher
            .record_default_branch(&world.repository())
            .expect_err("a sluice host too old was asked a record");
        assert!(refused.contains("0.129.0"), "{refused}");
        assert_eq!(world.asks(), Vec::<Value>::new(), "{version}: no ask");
    }
}

/// fetcher-profile's "A prerelease past the head ask": SemVer precedence
/// puts a prerelease of 0.130.0 past 0.129.0, so its sluice host is asked
/// the head, and the head is its answer's revision.
#[test]
fn a_sluice_host_of_a_prerelease_past_0_129_0_is_asked_the_head() {
    let world = World::new(
        Some("0.130.0-pre.1"),
        Arc::new(|_, _| vec![output(0, "R2", None, None)]),
    );
    let repository = world.repository();
    assert_eq!(
        world
            .fetcher
            .head(&repository, "origin", "main", HeadFor::Launch),
        RemoteHead::At {
            revision: Revision::new("R2")
        }
    );
    assert_eq!(
        world.asks(),
        vec![json!({
            "ask": "refresh",
            "folder": folder_of(&repository),
            "remote": "origin",
            "branch": "main",
            "json": true,
        })],
        "one refresh ask"
    );
    assert_eq!(world.ran(), Vec::<Vec<String>>::new(), "no program ran");
}

/// fetcher-profile's "No sluice host answers".
#[test]
fn no_sluice_host_refuses_the_head() {
    let world = World::new(None, Arc::new(|_, _| vec![]));
    let RemoteHead::Refused { reason } =
        world
            .fetcher
            .head(&world.repository(), "origin", "main", HeadFor::Launch)
    else {
        panic!("a head with no sluice host was given");
    };
    assert!(reason.contains("socket"), "the socket's words: {reason}");
    assert_eq!(world.ran(), Vec::<Vec<String>>::new(), "no program ran");
}

/// fetcher-profile's "A record of the default branch" and "A repository
/// with no origin".
#[test]
fn the_default_branch_is_recorded_by_a_refresh_of_origin() {
    let answers: Answer = Arc::new(|n, _| match n {
        0 => vec![output(0, "", Some("2026-12-12T10:00:00Z"), None)],
        _ => vec![output(
            3,
            "",
            Some("2026-12-12T10:00:00Z"),
            Some("could not read from remote"),
        )],
    });
    let world = World::new(Some("0.129.0"), answers);
    let repository = world.repository();
    assert_eq!(world.fetcher.record_default_branch(&repository), Ok(()));
    let refused = world
        .fetcher
        .record_default_branch(&repository)
        .expect_err("a refresh exiting 3 recorded the default branch");
    assert!(
        refused.contains("could not read from remote"),
        "the remote's words: {refused}"
    );
    let asked = json!({
        "ask": "refresh",
        "folder": folder_of(&repository),
        "remote": "origin",
        "json": true,
    });
    assert_eq!(
        world.asks(),
        vec![asked.clone(), asked],
        "one refresh of origin for each, naming no branch"
    );
    assert_eq!(world.fetcher.record_default_branch(&world.alone()), Ok(()));
    assert_eq!(
        world.asks().len(),
        2,
        "no ask for a repository with no origin"
    );
    assert_eq!(world.ran(), Vec::<Vec<String>>::new(), "no program ran");
}

/// fetcher-profile's "Copies of a silent sluice host".
#[test]
fn the_sluice_fetchers_copies_end_at_their_bound() {
    let overview = json!({
        "branches": [],
        "copies": [{ "remote": "origin", "began": "2026-12-12T10:00:00Z" }],
    });
    let world = World::new(
        Some("0.129.0"),
        Arc::new(move |n, _| match n {
            0 => vec![json!({ "output": { "stdout": overview.to_string(), "code": 0 } })],
            _ => vec![Value::Null],
        }),
    );
    let repository = world.repository();
    let epoch = || {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("the clock")
            .as_secs()
    };
    let began = epoch();
    let first = world
        .fetcher
        .read_copies(&repository, Instant::now() + Duration::from_secs(10));
    let ended = epoch();
    assert_eq!(first.last_read, None);
    assert!(
        matches!(&first.copies, CopiesRead::Read { copies } if copies.len() == 1),
        "{first:?}"
    );

    let asked = Instant::now();
    let second = world
        .fetcher
        .read_copies(&repository, Instant::now() + Duration::from_millis(300));
    let took = asked.elapsed();
    assert!(took < Duration::from_secs(1), "the read took {took:?}");
    assert_eq!(second.copies, first.copies, "the first read's copies");
    let last = second.last_read.expect("given as last read");
    assert!((began..=ended).contains(&last.at), "its time: {last:?}");
    assert!(
        last.words.contains("sluice host did not give its answer"),
        "why: {last:?}"
    );
}

/// fetcher-profile's "A refresh halted".
#[test]
fn a_halt_ends_a_refresh() {
    let world = World::new(
        Some("0.129.0"),
        Arc::new(|_, _| {
            vec![
                json!({ "stderr": "waiting: sluice host is fetching for the refresh" }),
                Value::Null,
            ]
        }),
    );
    let halt = Halt::default();
    let fetcher = world.fetcher.clone().with_halt(halt.clone());
    let repository = world.repository();
    let head =
        std::thread::spawn(move || fetcher.head(&repository, "origin", "main", HeadFor::Launch));
    while world.asks().is_empty() {
        std::thread::sleep(Duration::from_millis(5));
    }
    halt.halt();
    let set = Instant::now();
    let payload = head.join().expect_err("a halted refresh gave a head");
    let took = set.elapsed();
    assert!(took < Duration::from_secs(1), "it ended after {took:?}");
    let halted = payload
        .downcast::<flume_seams::Halted>()
        .expect("a halted call's payload");
    assert!(halted.words.contains("sluice host"), "{}", halted.words);
}
