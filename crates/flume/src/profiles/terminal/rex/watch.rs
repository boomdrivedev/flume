//! Rex's watch on an agent's exit
//! (rex-is-flumes-second-terminal-bound-and-checked-as-herdr-is,
//! an-agent-lives-until-its-machine-sends-its-exit): the block's `process`
//! read first, bounded, a block or a server gone heard gone and an exit
//! already recorded heard with its code at once; else one `rex wait` on the
//! block, led to its own server and its session, the caller's `REX_*`
//! stripped, in a process group of its own, whose one line of JSON is the
//! payload of its child's exit and whose status 3 is the block not found.
//! A wait that ends with no payload, as when its server disconnects, leaves
//! the watch's sender out of reach. Dropping the watch ends the wait and its
//! group. A block whose record names a server by no local socket is out of
//! reach, no Rex command run, so no exit crosses machines. It wakes flume
//! host and settles nothing (no-terminal-settles-a-place).

use super::super::common::WatchCell;
use super::{rex_variables, RUNTIME_ROOT};
use flume_seams::{Exit, Heard, Wake, Watch};
use serde_json::Value;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;

/// The words of a watch on a block whose record names its server by no
/// local socket.
pub(super) fn elsewhere(socket: &Path) -> String {
    format!(
        "the Rex server at {} is no socket of this machine's, and flume watches an agent only on its own machine",
        socket.display()
    )
}

/// Whether `socket` names a local socket: an absolute path, never an
/// address of another machine's server.
pub(super) fn local(socket: &Path) -> bool {
    socket.is_absolute() && !socket.to_string_lossy().contains("://")
}

/// The exit code a `rex wait --json` payload or the block's `last_exit`
/// gives, where it gives one.
pub(super) fn code_of(payload: &Value) -> Option<i32> {
    let code = |value: &Value| value.as_i64().and_then(|code| i32::try_from(code).ok());
    for key in ["code", "exit_code", "status"] {
        if let Some(found) = payload.get(key).and_then(code) {
            return Some(found);
        }
    }
    for nested in ["child_exited", "last_exit", "exit", "payload", "data"] {
        if let Some(found) = payload.get(nested).and_then(code_of) {
            return Some(found);
        }
    }
    None
}

/// One `rex wait` on a block, and what it heard.
pub(super) struct WaitWatch {
    cell: Arc<WatchCell>,
    group: Option<libc::pid_t>,
    stopped: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

/// What a `rex wait` that ended came to, from its status and its output.
fn ended(success: Option<i32>, stdout: &str, words: &str) -> Heard {
    let payload = stdout
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .and_then(|line| serde_json::from_str::<Value>(line).ok());
    match (payload, success) {
        (Some(payload), status) => Heard::Exited {
            exit: match code_of(&payload).or(status) {
                Some(code) => Exit::Code { code },
                None => Exit::Ended,
            },
        },
        (None, Some(3)) => Heard::Exited { exit: Exit::Gone },
        (None, _) => Heard::Lost {
            why: format!("rex wait ended with no exit of the block: {words}"),
        },
    }
}

impl WaitWatch {
    /// `rex wait` on `block` in `session` at `socket`, run as `program`
    /// with Rex's runtime root under `runtime_root` where one is named, its
    /// connection bounded at ten seconds, calling `wake` once it hears the
    /// block's exit or loses its sender.
    pub(super) fn start(
        program: &Path,
        socket: &Path,
        block: &str,
        session: Option<&str>,
        runtime_root: Option<&Path>,
        wake: Wake,
    ) -> Result<WaitWatch, String> {
        let mut command = Command::new(program);
        command
            .arg("--autostart=false")
            .arg("-S")
            .arg(format!("unix://{}", socket.display()))
            .args(["--timeout", "10s", "wait", block]);
        if let Some(session) = session {
            command.args(["-s", session]);
        }
        command
            .arg("--json")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        for name in rex_variables(std::env::vars_os().map(|(name, _)| name)) {
            command.env_remove(name);
        }
        if let Some(root) = runtime_root {
            command.env(RUNTIME_ROOT, root);
        }
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        let mut child = command
            .spawn()
            .map_err(|error| format!("rex wait could not be run: {error}"))?;
        let group = libc::pid_t::try_from(child.id()).ok();
        let cell = WatchCell::new(wake);
        let stopped = Arc::new(AtomicBool::new(false));
        let thread = {
            let (cell, stopped) = (cell.clone(), stopped.clone());
            std::thread::Builder::new()
                .name(format!("rex wait {block}"))
                .spawn(move || {
                    let mut stdout = String::new();
                    let mut stderr = String::new();
                    if let Some(mut pipe) = child.stdout.take() {
                        let _ = pipe.read_to_string(&mut stdout);
                    }
                    if let Some(mut pipe) = child.stderr.take() {
                        let _ = pipe.read_to_string(&mut stderr);
                    }
                    let status = child.wait().ok().and_then(|status| status.code());
                    if stopped.load(Ordering::SeqCst) {
                        return;
                    }
                    cell.hear(ended(status, &stdout, stderr.trim()));
                })
                .map_err(|error| format!("rex wait could not be read: {error}"))?
        };
        Ok(WaitWatch {
            cell,
            group,
            stopped,
            thread: Some(thread),
        })
    }
}

impl Watch for WaitWatch {
    fn heard(&self) -> Heard {
        self.cell.now()
    }
}

impl Drop for WaitWatch {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::SeqCst);
        if let Some(group) = self.group {
            // SAFETY: a signal to the process group this watch made for
            // its `rex wait`.
            unsafe {
                libc::kill(-group, libc::SIGKILL);
            }
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rex_waits_end_reads_its_payload_its_status_and_its_silence() {
        assert_eq!(
            ended(Some(7), "{\"code\":7}\n", ""),
            Heard::Exited {
                exit: Exit::Code { code: 7 }
            }
        );
        assert_eq!(
            ended(Some(2), "{\"type\":\"child_exited\"}\n", ""),
            Heard::Exited {
                exit: Exit::Code { code: 2 }
            },
            "a payload with no code read, its status the child's"
        );
        assert_eq!(
            ended(Some(3), "", "not found"),
            Heard::Exited { exit: Exit::Gone }
        );
        assert!(matches!(
            ended(Some(1), "", "disconnected"),
            Heard::Lost { .. }
        ));
        assert!(local(Path::new("/run/rex/flume.sock")));
        assert!(!local(Path::new("tcp://host:7777")));
    }
}
