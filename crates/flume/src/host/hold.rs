//! A start's hold on the real host: the end of every process that carries
//! the start's mark, its secret in `FLUME_SECRET`, at any depth and in any
//! session or group it made
//! (every-process-of-a-stages-agent-ends-with-the-agent). A process is
//! chosen by the mark its environment holds alone, never by its name or a
//! list of process IDs kept before, and never this process, so flume ends
//! only what the agent started
//! (an-agent-ends-only-the-processes-it-started).

use super::process;
use flume_seams::{HoldEnded, Secret};
use std::collections::BTreeSet;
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
