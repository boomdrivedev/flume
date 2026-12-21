//! Rex's watch on an agent's exit
//! (rex-is-flumes-second-terminal-bound-and-checked-as-herdr-is,
//! an-agent-lives-until-its-machine-sends-its-exit): the block's `process`
//! read first, bounded, a block or a server gone heard gone and an exit
//! already recorded heard with its code at once; else one `rex wait` on the
//! block, led to its own server and its session, the caller's `REX_*`
//! stripped, in a process group of its own, whose one line of JSON is the
//! payload of its child's exit and whose status 3 is the block not found.
//! A wait that ends with no payload, as when its server disconnects, leaves
//! the watch's sender out of reach. Dropping the watch while its wait runs
//! ends the wait and its group; once the wait is reaped, its group id may be
//! another process's, and the drop signals nothing. A block whose record names a server by no local socket is out of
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
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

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
    /// Whether the reader reaped the `rex wait` child, set under its lock
    /// as it reaps, so the drop signals the group under the same lock only
    /// while the child's id, and so its group's, is still its own.
    reaped: Arc<Mutex<bool>>,
    stopped: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

/// How long the reader waits between its reads of whether a `rex wait`
/// whose output ended has exited.
const REAP: Duration = Duration::from_millis(20);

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
        let reaped = Arc::new(Mutex::new(false));
        let thread = {
            let (cell, stopped, reaped) = (cell.clone(), stopped.clone(), reaped.clone());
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
                    // The child is reaped under the lock the drop signals
                    // its group under, so no signal goes to a group id
                    // freed by the reap.
                    let status = loop {
                        let mut held = reaped.lock().unwrap_or_else(PoisonError::into_inner);
                        match child.try_wait() {
                            Ok(Some(status)) => {
                                *held = true;
                                break status.code();
                            }
                            Ok(None) => {}
                            Err(_) => {
                                *held = true;
                                break None;
                            }
                        }
                        drop(held);
                        std::thread::sleep(REAP);
                    };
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
            reaped,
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
            let reaped = self.reaped.lock().unwrap_or_else(PoisonError::into_inner);
            if !*reaped {
                // SAFETY: a signal to the process group this watch made for
                // its `rex wait`, whose leader is unreaped while the lock
                // is held, so the group id is still its own.
                unsafe {
                    libc::kill(-group, libc::SIGKILL);
                }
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

    /// A `rex wait` stand-in at `program` in `folder` that runs `body`.
    fn stand_in(folder: &Path, body: &str) -> std::path::PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let program = folder.join("rex");
        std::fs::write(&program, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        program
    }

    /// Whether a process of `group` is still signalled.
    fn group_runs(group: libc::pid_t) -> bool {
        // SAFETY: signal 0 sends nothing and reads whether the group runs.
        unsafe { libc::kill(-group, 0) == 0 }
    }

    #[test]
    fn a_rex_watch_signals_its_waits_group_only_while_its_wait_is_unreaped() {
        let folder = tempfile::tempdir().unwrap();
        let socket = folder.path().join("rex.sock");
        let wake: Wake = Arc::new(|| {});
        // A wait that ends: once its reader reaped it, the drop signals
        // nothing, its group id no longer its own.
        let ended = stand_in(folder.path(), "echo '{\"code\":4}'");
        let watch = WaitWatch::start(&ended, &socket, "b1", None, None, wake.clone()).unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while watch.heard() == Heard::Nothing && std::time::Instant::now() < deadline {
            std::thread::sleep(REAP);
        }
        assert_eq!(
            watch.heard(),
            Heard::Exited {
                exit: Exit::Code { code: 4 }
            }
        );
        assert!(
            *watch.reaped.lock().unwrap(),
            "reaped before its exit is heard"
        );
        drop(watch);
        // A wait that runs: the drop ends it and its group.
        let runs = stand_in(folder.path(), "exec sleep 30");
        let watch = WaitWatch::start(&runs, &socket, "b1", None, None, wake).unwrap();
        let group = watch.group.expect("its group");
        assert!(group_runs(group));
        assert!(!*watch.reaped.lock().unwrap());
        drop(watch);
        assert!(
            !group_runs(group),
            "the drop ended the running wait's group"
        );
    }
}
