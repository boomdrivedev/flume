//! The merge queue's resident for a test's scratch host
//! (a-tool-has-no-mode-that-only-its-tests-use), run as a host's service
//! manager runs it beside flume host, which the tests serve through
//! weir-resident's kit (`flume_host`); and the short folder of flume
//! host's socket under the system's temporary directory, which every
//! command of the test names by `FLUME_USER_SCRATCH`. A resident ends at
//! its drop, and a test whose resident would not end fails
//! (a-leaked-child-fails-its-test).

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

static COUNT: AtomicUsize = AtomicUsize::new(0);

/// The variable flume's commands find their resident's socket by.
pub const USER_SCRATCH: &str = "FLUME_USER_SCRATCH";

/// A short folder for a scratch host's resident's socket, made now.
pub fn user_scratch() -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "fr-{}-{}",
        std::process::id(),
        COUNT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the resident's folder");
    dir.canonicalize().expect("the resident's folder's path")
}

/// A running resident: the merge queue's resident a host's service
/// manager runs beside flume host.
pub struct Resident {
    child: std::sync::Mutex<Child>,
    program: String,
    log: PathBuf,
    keeps: PathBuf,
}

impl Resident {
    /// Starts `command`, its errors logged to `log`, and waits until
    /// `ready`. `keeps` is the folder it keeps its own `log` in, and its
    /// `version`, the record of its version and its program.
    pub fn until(
        mut command: Command,
        log: PathBuf,
        keeps: PathBuf,
        ready: impl Fn() -> bool,
    ) -> Resident {
        let program = command.get_program().to_string_lossy().into_owned();
        let child = command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(std::fs::File::create(&log).expect("the resident's log"))
            .spawn()
            .expect("the resident starts");
        let resident = Resident {
            child: std::sync::Mutex::new(child),
            program,
            log: log.clone(),
            keeps,
        };
        let dir = log.parent().unwrap_or(Path::new("/")).to_path_buf();
        let until = Instant::now() + Duration::from_secs(60);
        loop {
            if ready() {
                return resident;
            }
            if let Ok(Some(status)) = resident.child().try_wait() {
                panic!(
                    "the resident ended ({status}) before it answered: {}",
                    std::fs::read_to_string(&log).unwrap_or_default()
                );
            }
            if Instant::now() > until {
                panic!(
                    "the resident gave no socket in {} within a minute: {}",
                    dir.display(),
                    std::fs::read_to_string(&log).unwrap_or_default()
                );
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn child(&self) -> std::sync::MutexGuard<'_, Child> {
        self.child
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Its process id.
    pub fn pid(&self) -> u32 {
        self.child().id()
    }

    /// Ends it at once, as a crash would, and waits for its end.
    pub fn kill(&self) {
        let mut child = self.child();
        let _ = child.kill();
        let _ = child.wait();
    }

    /// What it said on its errors so far.
    pub fn said(&self) -> String {
        std::fs::read_to_string(&self.log).unwrap_or_default()
    }
}

/// The last 40 lines of the file at `path`, or why it could not be read.
fn end_of(path: &Path) -> String {
    match std::fs::read(path) {
        Ok(bytes) => {
            let text = String::from_utf8_lossy(&bytes);
            let lines: Vec<&str> = text.lines().collect();
            let end = lines[lines.len().saturating_sub(40)..].join("\n");
            format!("{} ends:\n{end}", path.display())
        }
        Err(error) => format!("{} could not be read: {error}", path.display()),
    }
}

impl Drop for Resident {
    fn drop(&mut self) {
        let child = self
            .child
            .get_mut()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Ok(Some(_)) = child.try_wait() {
            return;
        }
        // SAFETY: a signal to the child this guard started and still holds.
        unsafe {
            libc::kill(child.id() as libc::pid_t, libc::SIGTERM);
        }
        // The merge queue's resident ends its runs before it ends.
        let until = Instant::now() + Duration::from_secs(60);
        let ended = loop {
            match child.try_wait() {
                Ok(Some(_)) => break true,
                Ok(None) if Instant::now() < until => std::thread::sleep(Duration::from_millis(20)),
                _ => break false,
            }
        };
        if ended {
            return;
        }
        let _ = child.kill();
        let _ = child.wait();
        let why = format!(
            "the resident `{}`, pid {}, did not end within a minute of its SIGTERM\n\
             its record of its version and program, {}\n\
             its log, {}\n\
             its errors, {}",
            self.program,
            child.id(),
            end_of(&self.keeps.join("version")),
            end_of(&self.keeps.join("log")),
            end_of(&self.log),
        );
        if std::thread::panicking() {
            eprintln!("{why}");
        } else {
            panic!("{why}");
        }
    }
}

/// The short folder of the resident of the host whose flume state folder
/// is under `state_home`, the same for each test that shares that host:
/// the first 12 hex digits of the SHA-1 of the state folder's resolved
/// path, made now.
pub fn user_scratch_of(state_home: &Path) -> PathBuf {
    use sha1::{Digest, Sha1};
    use std::os::unix::ffi::OsStrExt as _;
    let state = state_home.join("flume");
    std::fs::create_dir_all(&state).expect("flume's state folder");
    let state = state.canonicalize().expect("flume's state folder's path");
    let key: String = Sha1::digest(state.as_os_str().as_bytes())
        .iter()
        .take(6)
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let dir = std::env::temp_dir().join(format!("fr-{key}"));
    std::fs::create_dir_all(&dir).expect("the resident's folder");
    dir.canonicalize().expect("the resident's folder's path")
}

/// The merge queue's resident keyed by `key`, shared by each test of this
/// process that shares its host: the one running, else one started by
/// `command` and ready once a connection to `socket` is taken, its log
/// beside `key` and its own files in `keeps`, as [`Resident::until`]
/// takes them. It ends once the last test holding it lets it go.
pub fn shared_until(
    key: &Path,
    command: impl FnOnce() -> Command,
    keeps: PathBuf,
    socket: &Path,
) -> std::sync::Arc<Resident> {
    let dir = key;
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex, OnceLock, Weak};
    static RUNNING: OnceLock<Mutex<HashMap<PathBuf, Weak<Resident>>>> = OnceLock::new();
    let mut running = RUNNING
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(resident) = running.get(dir).and_then(Weak::upgrade) {
        return resident;
    }
    let socket = socket.to_path_buf();
    let log = PathBuf::from(format!("{}.log", dir.display()));
    let resident = Arc::new(Resident::until(command(), log, keeps, move || {
        std::os::unix::net::UnixStream::connect(&socket).is_ok()
    }));
    running.insert(dir.to_path_buf(), Arc::downgrade(&resident));
    resident
}
