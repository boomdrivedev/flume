//! flume host served for a test's scratch host through weir-resident's
//! kit (weir-residents-kit-makes-a-unit-test-the-easy-test,
//! a-tool-has-no-mode-that-only-its-tests-use): `flume host` started as
//! the host's service manager runs it, by the kit's children, in the
//! test's environment, and ended by the kit's own end of that child, a
//! SIGTERM to its group as a service manager stops it. The kit runs on a
//! thread of its own, so the test's own calls never run on the kit's
//! runtime, and ends at the helper's drop, ending all that it started
//! (a-leaked-child-fails-its-test).

use std::collections::HashMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, Weak};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt as _, BufReader};
use weir_resident::children::Call;
use weir_resident::kit::{self, Setup};

/// The watch's bound the tests' flume host keeps: long enough that it
/// settles only at once and at each change its merge queue's subscription
/// hears, so a test settles by its own commands.
pub const EVERY: &str = "1h";

/// What flume host says on its error stream once it serves on its socket.
const SERVES: &str = "serves status on";

/// flume host, served through a kit of its own until its drop.
pub struct FlumeHost {
    end: Option<tokio::sync::oneshot::Sender<()>>,
    thread: Option<std::thread::JoinHandle<()>>,
    folder: PathBuf,
}

impl FlumeHost {
    /// Serves flume host by `command`, `flume host --every 1h` in the
    /// test's environment, whose `FLUME_USER_SCRATCH` is `folder`, through
    /// a kit run on a thread of its own with the limit `limit`: its error
    /// stream read until it says it serves on its socket, the rest copied
    /// to `host.log` in `folder` by a task of the kit. Panics with what
    /// flume host said where it ended before it served, and, at the
    /// helper's drop, where its stop did not end it clean.
    pub fn serve(mut command: Command, folder: PathBuf, limit: Duration) -> FlumeHost {
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        let start = Call::new("flume host", command).with_limit(limit);
        let (ready, readied) = std::sync::mpsc::channel::<Result<(), String>>();
        let (end, ended) = tokio::sync::oneshot::channel::<()>();
        let log = folder.join("host.log");
        let thread = std::thread::Builder::new()
            .name("flume host's kit".into())
            .spawn(move || {
                let setup = Setup {
                    limit,
                    ..Setup::default()
                };
                kit::run(setup, |kit| async move {
                    let mut child = match kit.children().await.start(start).await {
                        Ok(child) => child,
                        Err(error) => {
                            let _ = ready.send(Err(format!("flume host did not start: {error}")));
                            return;
                        }
                    };
                    let mut errors = BufReader::new(child.stderr().expect("its error stream"));
                    let mut said = String::new();
                    loop {
                        let mut line = String::new();
                        match errors.read_line(&mut line).await {
                            Ok(0) | Err(_) => {
                                let _ = ready.send(Err(format!(
                                    "flume host ended before it served on its socket: {said}"
                                )));
                                return;
                            }
                            Ok(_) => {
                                said.push_str(&line);
                                if line.contains(SERVES) {
                                    break;
                                }
                            }
                        }
                    }
                    let mut file = std::fs::File::create(&log).expect("flume host's log");
                    let _ = file.write_all(said.as_bytes());
                    kit.tasks().spawn(move |_| async move {
                        let mut lines = errors.lines();
                        while let Ok(Some(line)) = lines.next_line().await {
                            let _ = writeln!(file, "{line}");
                        }
                    });
                    let _ = ready.send(Ok(()));
                    let _ = ended.await;
                    let exit = child.end().await.expect("flume host's end");
                    assert!(
                        exit.status.success(),
                        "flume host's stop ended it with {exit:?}: {}",
                        std::fs::read_to_string(&log).unwrap_or_default()
                    );
                })
            })
            .expect("flume host's kit starts");
        let host = FlumeHost {
            end: Some(end),
            thread: Some(thread),
            folder,
        };
        match readied.recv() {
            Ok(Ok(())) => host,
            Ok(Err(words)) => panic!("{words}"),
            Err(_) => panic!("flume host's kit ended before flume host served"),
        }
    }
}

impl Drop for FlumeHost {
    /// Ends the kit, which ends flume host and then what it started, and
    /// takes the folder of its socket away.
    fn drop(&mut self) {
        drop(self.end.take());
        if let Some(thread) = self.thread.take() {
            if let Err(panic) = thread.join() {
                if !std::thread::panicking() {
                    std::panic::resume_unwind(panic);
                }
            }
        }
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

/// The flume host of the scratch host whose flume state folder is
/// `state`, shared by each test of this process that shares that host:
/// the one served, else one `serve` serves. It ends once the last test
/// holding it lets it go.
pub fn shared(state: &Path, serve: impl FnOnce() -> FlumeHost) -> Arc<FlumeHost> {
    static SERVED: OnceLock<Mutex<HashMap<PathBuf, Weak<FlumeHost>>>> = OnceLock::new();
    let mut served = SERVED
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    if let Some(host) = served.get(state).and_then(Weak::upgrade) {
        return host;
    }
    let host = Arc::new(serve());
    served.insert(state.to_path_buf(), Arc::downgrade(&host));
    host
}
