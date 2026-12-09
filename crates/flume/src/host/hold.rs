//! A start's hold on the real host: a systemd user scope of the start's
//! own where the host has one, which the start's program runs in from its
//! first instruction, and the end of every process that carries the
//! start's mark, its secret in `FLUME_SECRET`, at any depth and in any
//! session or group it made
//! (every-process-of-a-stages-agent-ends-with-the-agent). systemd is the
//! host's service manager, which no tree pins and no profile binds, since
//! whether a host has cgroups is the host's fact. A process is
//! chosen by the mark its environment holds alone, never by its name or a
//! list of process IDs kept before, and never this process, so flume ends
//! only what the agent started
//! (an-agent-ends-only-the-processes-it-started).

use super::process::{self, Bounded};
use flume_seams::{HoldEnded, Secret, StartHold};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// The variable every start carries its secret in, which every process it
/// starts inherits: the start's mark.
pub const MARK: &str = "FLUME_SECRET";

/// How long a marked process has to end on SIGTERM before SIGKILL. A
/// process tidies what it holds on SIGTERM, as git removes its
/// `index.lock`, so it is given this grace, the scope's too.
const GRACE: Duration = Duration::from_secs(5);

/// How long between two listings of the host's processes.
const BETWEEN: Duration = Duration::from_millis(100);

/// How many listings SIGKILL is sent at, after the grace, before what is
/// left is named.
const KILLS: usize = 10;

/// The file that exists where the host's cgroups are version 2.
const CGROUP_V2: &str = "/sys/fs/cgroup/cgroup.controllers";

/// How long the probe of the user's manager may take. It answers in a
/// fraction of a second where the manager runs; one that does not answer
/// within this is read as no scope.
const PROBE_BOUND: Duration = Duration::from_secs(10);

/// How long a scope's stop may take: the scope's own grace of five
/// seconds between SIGTERM and SIGKILL, and the manager's work around it.
const STOP_BOUND: Duration = Duration::from_secs(15);

/// `systemctl`'s exit where the unit is not loaded: nothing is left in it.
const NOT_LOADED: i32 = 5;

/// The programs of the user's manager that make a scope and stop it, by
/// their absolute paths.
#[derive(Debug)]
struct Scoping {
    run: PathBuf,
    ctl: PathBuf,
}

/// Whether this host has a scope, found once for the life of the process.
static SCOPING: OnceLock<Option<Scoping>> = OnceLock::new();

/// The host's scoping, found at its first ask under the login environment
/// `login`: on Linux with cgroup v2, where `systemd-run` and `systemctl`
/// are on the login environment's `PATH` and a scope run under that
/// environment alone exits 0 within the probe's bound. None elsewhere,
/// macOS always.
fn scoping(login: &BTreeMap<String, String>) -> Option<&'static Scoping> {
    SCOPING.get_or_init(|| find_scoping(login)).as_ref()
}

fn find_scoping(login: &BTreeMap<String, String>) -> Option<Scoping> {
    if !cfg!(target_os = "linux") || !Path::new(CGROUP_V2).exists() {
        return None;
    }
    let path = login.get("PATH")?;
    let run = process::program_path("systemd-run", path)?;
    let ctl = process::program_path("systemctl", path)?;
    let mut probe = Command::new(&run);
    probe
        .args(["--user", "--scope", "--quiet", "--collect", "--", "true"])
        .env_clear()
        .envs(login);
    match process::run_bounded(probe, PROBE_BOUND) {
        Ok(Bounded::Exited { success: true, .. }) => Some(Scoping { run, ctl }),
        _ => None,
    }
}

/// The scope of the start whose secret is `secret`, named for a digest of
/// it and never the secret, since a process's cgroup path is readable by
/// every user: `flume-agent-<the first 16 hex digits of its SHA-256>.scope`.
pub fn scope_of(secret: &Secret) -> String {
    let digest = Sha256::digest(secret.0.as_bytes());
    let hex: String = digest[..8]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    format!("flume-agent-{hex}.scope")
}

/// The hold of the start whose secret is `secret`, under the login
/// environment `login`: where the host has a scope, the words that run
/// the program in a transient user scope of its own, in the same process,
/// and the scope; none of either where it has none.
pub fn hold(secret: &Secret, login: &BTreeMap<String, String>) -> StartHold {
    let Some(scoping) = scoping(login) else {
        return StartHold::default();
    };
    let scope = scope_of(secret);
    StartHold {
        words: vec![
            scoping.run.to_string_lossy().into_owned(),
            "--user".into(),
            "--scope".into(),
            "--quiet".into(),
            "--collect".into(),
            "--property=TimeoutStopSec=5".into(),
            format!("--unit={scope}"),
            "--".into(),
        ],
        scope: Some(scope),
    }
}

/// Ends the hold of the start whose secret is `secret`, under the login
/// environment `login`: its scope stopped where the host has one, then
/// every process that carries its mark ended. It answers ended where both
/// left nothing, else what each left.
pub fn end(secret: &Secret, login: &BTreeMap<String, String>) -> HoldEnded {
    let stopped = scoping(login).map(|scoping| stop(scoping, secret, login));
    match (stopped, end_marked(secret)) {
        (None | Some(HoldEnded::Ended), marked) => marked,
        (Some(left), HoldEnded::Ended) => left,
        (Some(HoldEnded::Left { words: scope }), HoldEnded::Left { words: marked }) => {
            HoldEnded::Left {
                words: format!("{scope}; {marked}"),
            }
        }
    }
}

/// The scope of `secret` stopped: ended once every process of it ended,
/// or where it is not loaded, and left otherwise, in `systemctl`'s words.
fn stop(scoping: &Scoping, secret: &Secret, login: &BTreeMap<String, String>) -> HoldEnded {
    let scope = scope_of(secret);
    let mut command = Command::new(&scoping.ctl);
    command
        .args(["--user", "stop", &scope])
        .env_clear()
        .envs(login);
    let words = match process::run_bounded(command, STOP_BOUND) {
        Ok(Bounded::Exited {
            code: Some(0 | NOT_LOADED),
            ..
        }) => return HoldEnded::Ended,
        Ok(Bounded::Exited { errors, .. }) if !errors.is_empty() => errors,
        Ok(Bounded::Exited { code, .. }) => {
            format!("the stop of the scope {scope} exited {code:?}")
        }
        Ok(Bounded::Unanswered) => format!("the scope {scope} did not stop within its bound"),
        Err(why) => format!("the scope {scope} could not be stopped: {why}"),
    };
    HoldEnded::Left { words }
}

/// Ends every process of the host's user whose environment holds the mark
/// of `secret`: SIGTERM to each, a listing each tenth of a second for up
/// to the grace sending SIGTERM to each new one, then SIGKILL at each
/// listing until one finds none, at most `KILLS`. Each process's
/// environment is read again just before each signal, so a process ID the
/// system gave another process is never signalled. It answers ended at
/// the first listing that finds none, or the processes left, each by its
/// ID and its program, or why the host's processes could not be read.
pub fn end_marked(secret: &Secret) -> HoldEnded {
    let mark = format!("{MARK}={}", secret.0);
    let left = |words: String| HoldEnded::Left { words };
    let deadline = Instant::now() + GRACE;
    let mut termed: BTreeSet<u32> = BTreeSet::new();
    loop {
        let found = match marked(&mark) {
            Ok(found) => found,
            Err(words) => return left(words),
        };
        if found.is_empty() {
            return HoldEnded::Ended;
        }
        if Instant::now() >= deadline {
            break;
        }
        for (pid, _) in found {
            if termed.insert(pid) {
                signal(pid, &mark, libc::SIGTERM);
            }
        }
        std::thread::sleep(BETWEEN);
    }
    for _ in 0..KILLS {
        let found = match marked(&mark) {
            Ok(found) => found,
            Err(words) => return left(words),
        };
        if found.is_empty() {
            return HoldEnded::Ended;
        }
        for (pid, _) in found {
            signal(pid, &mark, libc::SIGKILL);
        }
        std::thread::sleep(BETWEEN);
    }
    match marked(&mark) {
        Ok(found) if found.is_empty() => HoldEnded::Ended,
        Ok(found) => left(
            found
                .iter()
                .map(|(pid, program)| format!("{pid} {program}"))
                .collect::<Vec<_>>()
                .join(", "),
        ),
        Err(words) => left(words),
    }
}

/// Each process of the host, this one aside, whose environment holds
/// `mark`, by its ID and its program; or why the host's processes could
/// not be read.
fn marked(mark: &str) -> Result<Vec<(u32, String)>, String> {
    let own = std::process::id();
    let listed =
        process::listed().ok_or_else(|| "the host's processes could not be read".to_string())?;
    Ok(listed
        .into_iter()
        .filter(|listed| listed.pid != own && carries(listed.pid, mark))
        .map(|listed| {
            let program = listed
                .args
                .first()
                .map(|first| first.rsplit('/').next().unwrap_or(first).to_string())
                .unwrap_or_default();
            (listed.pid, program)
        })
        .collect())
}

/// Whether the environment the process `pid` started with holds `mark`.
fn carries(pid: u32, mark: &str) -> bool {
    process::environment(pid).is_some_and(|environment| environment.iter().any(|word| word == mark))
}

/// `signal` sent to `pid` where its environment, read again now, still
/// holds `mark`, and it is not this process.
fn signal(pid: u32, mark: &str, signal: libc::c_int) {
    if pid == std::process::id() || !carries(pid, mark) {
        return;
    }
    let Ok(pid) = libc::pid_t::try_from(pid) else {
        return;
    };
    // SAFETY: a signal sent to one process, whose environment was just
    // read to hold the start's mark.
    unsafe { libc::kill(pid, signal) };
}
