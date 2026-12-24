//! flume host served for a test's scratch host through weir-resident's
//! kit (weir-residents-kit-makes-a-unit-test-the-easy-test,
//! a-tool-has-no-mode-that-only-its-tests-use): `flume host` started as
//! the host's service manager runs it, by the kit's children, in the
//! test's environment, and ended by the kit's own end of that child, a
//! SIGTERM to its group as a service manager stops it. The kit runs on a
//! thread of its own, so the test's own calls never run on the kit's
//! runtime, and ends at the helper's drop, ending all that it started
//! (a-leaked-child-fails-its-test). A guard beside the kit ends flume
//! host where the test's process ends with no drop run, as a merge
//! queue's limit or a hand kills it (nothing-detached).

use std::collections::HashMap;
use std::io::Write as _;
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, Weak};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt as _, BufReader};
use weir_resident::children::Call;
use weir_resident::kit::{self, Setup};

/// The watch's bound the tests' flume host keeps: long enough that it
/// settles only at once, at each change its merge queue's subscription
/// hears and at each agent's exit its watches hear, so a test settles by
/// its own commands and by the exits it makes.
pub const EVERY: &str = "1h";

/// What flume host says on its error stream once it serves on its socket.
const SERVES: &str = "serves status on";

/// What the guard of a test's flume host runs, under `sh`. It reads the
/// folder of the kit's records, the first line the test's process writes
/// it, then reads on until its input ends, which comes once that process
/// lets the input go or ends, however it ends. Then it kills, with no
/// grace, each group that a record in the folder still names, as the kit
/// kills its children's groups where its test panics. At the helper's
/// drop the kit has ended its children and taken the folder away, so the
/// guard kills nothing. Where the test's process was killed and ran no
/// drop, the folder's record names flume host's group, and the guard
/// ends it.
const GUARDS: &str = r#"trap '' HUP INT TERM
IFS= read -r records || exit 0
read -r _
[ -d "$records" ] || exit 0
for record in "$records"/*; do
  group=${record##*/}
  case $group in ''|*[!0-9]*) continue ;; esac
  kill -s KILL -- "-$group" 2>/dev/null
done
exit 0
"#;

/// The guard of one flume host: a `sh` running [`GUARDS`], and the end of
/// its input that the test's process alone holds. The pipe's ends are
/// closed on exec, so no other child holds that end. The guard leads a
/// group of its own and ignores a hang-up, an interrupt and a terminate,
/// so a signal to the test's group, or the test's terminal's, never ends
/// it before the test's process ends; its output is the test's.
struct Guard {
    input: Option<std::io::PipeWriter>,
    child: std::process::Child,
}

impl Guard {
    /// Starts a guard, which waits for the folder of the kit's records.
    fn start() -> Guard {
        let (output, input) = std::io::pipe().expect("the guard's pipe");
        let mut command = Command::new("/bin/sh");
        command.args(["-c", GUARDS]).stdin(output);
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        let child = command.spawn().expect("the guard starts");
        Guard {
            input: Some(input),
            child,
        }
    }

    /// Another handle on the guard's input, for the kit's thread to name
    /// the folder of the kit's records on.
    fn input(&self) -> std::io::PipeWriter {
        self.input
            .as_ref()
            .expect("the guard's input")
            .try_clone()
            .expect("the guard's input")
    }
}

impl Drop for Guard {
    /// Lets the guard's input go, and waits for the guard's end.
    fn drop(&mut self) {
        drop(self.input.take());
        let _ = self.child.wait();
    }
}

/// How a test ends its flume host: as a service manager stops it, by the
/// kit's own end of the child, a SIGTERM to its group, or with a SIGKILL
/// to its group, which leaves flume host no time to write a line.
enum Ending {
    Stop,
    Kill,
}

/// flume host, served through a kit of its own until its drop, its
/// process id, and its guard.
pub struct FlumeHost {
    end: Option<tokio::sync::oneshot::Sender<Ending>>,
    thread: Option<std::thread::JoinHandle<()>>,
    folder: PathBuf,
    pid: u32,
    guard: Option<Guard>,
}

impl FlumeHost {
    /// Serves flume host by `command`, `flume host --every 1h` in the
    /// test's environment, whose `FLUME_USER_SCRATCH` is `folder`, through
    /// a kit run on a thread of its own with the limit `limit`: its error
    /// stream read until it says it serves on its socket, the rest copied
    /// to `host.log` in `folder` by a task of the kit. Its guard is told
    /// the folder of the kit's records before flume host starts, so flume
    /// host's group ends with the test's process from its start. Panics
    /// with what flume host said where it ended before it served, and, at
    /// the helper's drop, where its stop did not end it clean.
    pub fn serve(mut command: Command, folder: PathBuf, limit: Duration) -> FlumeHost {
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        let start = Call::new("flume host", command).with_limit(limit);
        let (ready, readied) = std::sync::mpsc::channel::<Result<u32, String>>();
        let (end, ended) = tokio::sync::oneshot::channel::<Ending>();
        let log = folder.join("host.log");
        let guard = Guard::start();
        let mut guarded = guard.input();
        let thread = std::thread::Builder::new()
            .name("flume host's kit".into())
            .spawn(move || {
                let setup = Setup {
                    limit,
                    ..Setup::default()
                };
                kit::run(setup, |kit| async move {
                    let children = kit.children().await;
                    let mut records = children.folder().as_os_str().as_bytes().to_vec();
                    records.push(b'\n');
                    if let Err(error) = guarded.write_all(&records) {
                        let _ = ready.send(Err(format!(
                            "flume host's guard was not told the kit's records: {error}"
                        )));
                        return;
                    }
                    drop(guarded);
                    let mut child = match children.start(start).await {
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
                    let _ = ready.send(Ok(child.pid()));
                    if let Ok(Ending::Kill) = ended.await {
                        // SAFETY: killpg sends a signal to the group that
                        // flume host leads, which the kit's child holds.
                        unsafe { libc::killpg(child.pid() as libc::pid_t, libc::SIGKILL) };
                        let exit = child.wait().await.expect("flume host's end");
                        assert_eq!(
                            std::os::unix::process::ExitStatusExt::signal(&exit.status),
                            Some(libc::SIGKILL),
                            "flume host's kill ended it with {exit:?}"
                        );
                        return;
                    }
                    let exit = child.end().await.expect("flume host's end");
                    assert!(
                        exit.status.success(),
                        "flume host's stop ended it with {exit:?}: {}",
                        std::fs::read_to_string(&log).unwrap_or_default()
                    );
                })
            })
            .expect("flume host's kit starts");
        let mut host = FlumeHost {
            end: Some(end),
            thread: Some(thread),
            folder,
            pid: 0,
            guard: Some(guard),
        };
        match readied.recv() {
            Ok(Ok(pid)) => {
                host.pid = pid;
                host
            }
            Ok(Err(words)) => panic!("{words}"),
            Err(_) => panic!("flume host's kit ended before flume host served"),
        }
    }

    /// What flume host has said on its error stream so far, its lines as
    /// `host.log` holds them.
    pub fn said(&self) -> String {
        std::fs::read_to_string(self.folder.join("host.log")).unwrap_or_default()
    }

    /// flume host's process id, the leader of its group.
    pub fn pid(&self) -> u32 {
        self.pid
    }

    /// Ends flume host as its drop does, a SIGTERM to its group, and gives
    /// all that it said on its error stream, before its folder goes.
    pub fn stop(mut self) -> String {
        self.ended(Ending::Stop)
    }

    /// Kills flume host's group with a SIGKILL, as a service manager's
    /// last resort does, and gives all that it said on its error stream,
    /// before its folder goes.
    pub fn kill(mut self) -> String {
        self.ended(Ending::Kill)
    }

    /// Ends flume host by `ending`, waits for its kit's end, and reads its
    /// log; the drop then takes its folder away.
    fn ended(&mut self, ending: Ending) -> String {
        if let Some(end) = self.end.take() {
            let _ = end.send(ending);
        }
        if let Some(Err(panic)) = self.thread.take().map(std::thread::JoinHandle::join) {
            std::panic::resume_unwind(panic);
        }
        std::fs::read_to_string(self.folder.join("host.log")).unwrap_or_default()
    }
}

impl Drop for FlumeHost {
    /// Ends the kit, which ends flume host and then what it started, takes
    /// the folder of its socket away, and then ends the guard, which finds
    /// no record left.
    fn drop(&mut self) {
        drop(self.end.take());
        let ended = self.thread.take().map(std::thread::JoinHandle::join);
        let _ = std::fs::remove_dir_all(&self.folder);
        drop(self.guard.take());
        if let Some(Err(panic)) = ended {
            if !std::thread::panicking() {
                std::panic::resume_unwind(panic);
            }
        }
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
