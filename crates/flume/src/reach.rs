//! How a command reaches the host's flume host
//! (each-command-of-flume-asks-flume-host;
//! the-service-manager-starts-each-resident): it connects to flume host's
//! socket. Where nothing answers there, it reads `[host] managed` of the
//! host's settings alone. Where that is `true`, the host's service manager
//! keeps flume host, and the command starts nothing and is refused, naming
//! the socket and the service manager. On a bare install it takes
//! `host.start.lock` in flume's state folder, tries once more, and starts
//! its own executable's `flume host` in a session of its own, working
//! in `/`, reading nothing, its output in `host.log` there and the previous
//! start's kept as `host.log.1`, with the host's own environment and none
//! of the caller's place. It waits up to [`START_WAIT`] for flume host to
//! answer, and is otherwise refused naming the log. Two commands at once
//! take the start lock in turn: the first starts flume host, and the second
//! finds it answering. The merge queue's resident is reached by the same
//! design, a client that reads its host's settings and starts its resident
//! under a start lock, so the tools start their residents alike. A hook
//! starts nothing.

use std::ffi::OsString;
use std::fs::{File, OpenOptions};
use std::io::ErrorKind;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// How long a command waits for the flume host it started to answer:
/// flume host opens its store before it binds its socket.
pub const START_WAIT: Duration = Duration::from_secs(30);

/// The lock a command takes in flume's state folder to start flume host.
pub const START_LOCK: &str = "host.start.lock";

/// The log of a flume host that a command started, in flume's state folder.
pub const LOG: &str = "host.log";

/// The log of the start before, kept beside [`LOG`].
pub const LOG_BEFORE: &str = "host.log.1";

/// How often a command looks for the flume host it started.
const LOOK_EVERY: Duration = Duration::from_millis(20);

/// Whether a command that finds no flume host starts one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Starts {
    /// On a bare install, where the host's settings do not say that the
    /// service manager keeps flume host.
    OnABareInstall,
    /// Never: a hook, which goes on where none answers
    /// (each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up).
    Never,
}

/// The variables a flume host that a command starts keeps by their whole
/// name, beside the login names: the path its programs are found on, the
/// time zone, the agent that holds the user's keys, git's own settings,
/// and the folder its socket is in.
const NAMED: [&str; 6] = [
    "PATH",
    "TZ",
    "SSH_AUTH_SOCK",
    "GIT_CONFIG_GLOBAL",
    "GIT_CONFIG_NOSYSTEM",
    crate::served::USER_SCRATCH,
];

/// The variables it keeps by the start of their names: the XDG folders,
/// the locale and OpenTelemetry's.
const PREFIXED: [&str; 3] = ["XDG_", "LC_", "OTEL_"];

/// Of `vars`, the command's environment, what the flume host it starts
/// starts with, in their order: the host's own, and nothing that names the
/// caller's place, agent or terminal.
pub fn kept(vars: impl IntoIterator<Item = (OsString, OsString)>) -> Vec<(OsString, OsString)> {
    vars.into_iter()
        .filter(|(name, _)| name.to_str().is_some_and(keeps))
        .collect()
}

/// Whether a flume host that a command starts keeps `name` of the command's
/// environment.
fn keeps(name: &str) -> bool {
    crate::host::LOGIN_NAMES.contains(&name)
        || NAMED.contains(&name)
        || PREFIXED.iter().any(|prefix| name.starts_with(prefix))
}

/// Whether `error`, from a connection to a socket, says nothing listens
/// there.
fn absent(error: &std::io::Error) -> bool {
    matches!(
        error.kind(),
        ErrorKind::NotFound | ErrorKind::ConnectionRefused | ErrorKind::ConnectionReset
    )
}

/// A connection to this host's flume host: the one that answers now, or,
/// where none does and `starts` allows, one this command started on a bare
/// install; the words saying why none answers.
pub fn connect(starts: Starts) -> Result<UnixStream, String> {
    let program = std::env::current_exe()
        .map_err(|error| format!("this command's own executable is not known: {error}"));
    connect_in(
        &|name| std::env::var_os(name),
        std::env::vars_os,
        starts,
        program,
    )
}

/// [`connect`] in the environment whose variables `var` reads and `vars`
/// gives whole, starting `program` as flume host.
fn connect_in(
    var: &dyn Fn(&str) -> Option<OsString>,
    vars: impl FnOnce() -> std::env::VarsOs,
    starts: Starts,
    program: Result<PathBuf, String>,
) -> Result<UnixStream, String> {
    let found = crate::served::socket_from(var);
    let words = match &found {
        Ok(socket) => match UnixStream::connect(socket) {
            Ok(stream) => return Ok(stream),
            Err(error) if absent(&error) => crate::served::unanswered(socket, error),
            Err(error) => return Err(crate::served::unanswered(socket, error)),
        },
        Err(words) => words.clone(),
    };
    if starts == Starts::Never {
        return Err(words);
    }
    let settings = crate::host::config::config_file_in(var)?;
    if crate::host::config::managed(&settings) {
        return Err(format!(
            "{words}; the host's service manager runs flume host ([host] {} in {})",
            crate::host::config::MANAGED,
            settings.display()
        ));
    }
    let socket = start(var, vars, &program?)?;
    UnixStream::connect(&socket).map_err(|error| crate::served::unanswered(&socket, error))
}

/// The start lock in `state`, once whatever holds it lets go.
fn start_lock(state: &Path) -> Result<File, String> {
    let path = state.join(START_LOCK);
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&path)
        .map_err(|error| format!("opening {}: {error}", path.display()))?;
    file.lock()
        .map_err(|error| format!("locking {}: {error}", path.display()))?;
    Ok(file)
}

/// What `log` holds past its first `from` bytes, its lines joined, at most
/// its last kilobyte.
fn said_since(log: &Path, from: u64) -> String {
    let Ok(bytes) = std::fs::read(log) else {
        return String::new();
    };
    let from = usize::try_from(from).unwrap_or(0).min(bytes.len());
    let text = String::from_utf8_lossy(&bytes[from..]);
    let said = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    match said.char_indices().rev().nth(1023) {
        Some((at, _)) => format!("…{}", &said[at..]),
        None => said,
    }
}

/// flume host started as `program host` under the start lock, unless one
/// answers once the lock is this command's, and waited for until it
/// answers: the socket it answers on, or the words naming its log where it
/// ended at its start or never answered.
fn start(
    var: &dyn Fn(&str) -> Option<OsString>,
    vars: impl FnOnce() -> std::env::VarsOs,
    program: &Path,
) -> Result<PathBuf, String> {
    let state = crate::host::config::flume_state_in(var)?;
    std::fs::create_dir_all(&state)
        .map_err(|error| format!("making flume's state folder {}: {error}", state.display()))?;
    let socket = crate::served::socket_from(var)?;
    let _lock = start_lock(&state)?;
    if UnixStream::connect(&socket).is_ok() {
        return Ok(socket);
    }
    let log = state.join(LOG);
    if log.exists() {
        std::fs::rename(&log, state.join(LOG_BEFORE))
            .map_err(|error| format!("keeping {} aside: {error}", log.display()))?;
    }
    let out = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log)
        .map_err(|error| format!("opening {}: {error}", log.display()))?;
    let err = out
        .try_clone()
        .map_err(|error| format!("opening {}: {error}", log.display()))?;
    let mut command = Command::new(program);
    command
        .arg("host")
        .current_dir("/")
        .stdin(Stdio::null())
        .stdout(out)
        .stderr(err)
        .env_clear()
        .envs(kept(vars()));
    // A session of its own, as the merge queue's resident is started, so
    // no signal to this command's terminal, session or group reaches it: it
    // is the host's resident, as the service manager's is.
    // SAFETY: setsid is async-signal-safe, and the child calls nothing else
    // between the fork and the exec.
    unsafe {
        std::os::unix::process::CommandExt::pre_exec(&mut command, || {
            if libc::setsid() == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut child = command.spawn().map_err(|error| {
        format!(
            "flume host could not be started from {}: {error}; see {}",
            program.display(),
            log.display()
        )
    })?;
    let until = Instant::now() + START_WAIT;
    loop {
        if UnixStream::connect(&socket).is_ok() {
            // Reaped once it ends, so it never waits on this command.
            std::thread::spawn(move || child.wait());
            return Ok(socket);
        }
        if let Ok(Some(ended)) = child.try_wait() {
            if UnixStream::connect(&socket).is_ok() {
                return Ok(socket);
            }
            let said = said_since(&log, 0);
            return Err(format!(
                "flume host ended at its start ({ended}){}; see {}",
                if said.is_empty() {
                    String::new()
                } else {
                    format!(": {said}")
                },
                log.display()
            ));
        }
        if Instant::now() >= until {
            std::thread::spawn(move || child.wait());
            return Err(format!(
                "flume host did not answer within {} seconds of its start; see {}",
                START_WAIT.as_secs(),
                log.display()
            ));
        }
        std::thread::sleep(LOOK_EVERY);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(vars: &[(&str, &str)]) -> Vec<String> {
        kept(
            vars.iter()
                .map(|(name, value)| (OsString::from(name), OsString::from(value))),
        )
        .into_iter()
        .map(|(name, _)| name.into_string().unwrap())
        .collect()
    }

    #[test]
    fn a_started_flume_host_keeps_the_hosts_environment_and_none_of_the_callers_place() {
        let kept = of(&[
            ("HOME", "/home/a"),
            ("PATH", "/bin"),
            ("LANG", "C.UTF-8"),
            ("LC_ALL", "C.UTF-8"),
            ("XDG_STATE_HOME", "/home/a/.local/state"),
            ("FLUME_USER_SCRATCH", "/tmp/fr"),
            ("SSH_AUTH_SOCK", "/tmp/agent"),
            ("OTEL_SDK_DISABLED", "true"),
            ("FLUME_PLACE", "fix--one"),
            ("FLUME_AGENT", "agent-1"),
            ("FLUME_SECRET", "s"),
            ("FLUME_RECIPIENT", "caller"),
            ("GIT_DIR", "/work/repo/.git"),
            ("PWD", "/work/repo"),
            ("TMUX", "/tmp/tmux-501/default,1,0"),
        ]);
        assert_eq!(
            kept,
            [
                "HOME",
                "PATH",
                "LANG",
                "LC_ALL",
                "XDG_STATE_HOME",
                "FLUME_USER_SCRATCH",
                "SSH_AUTH_SOCK",
                "OTEL_SDK_DISABLED",
            ]
        );
    }

    #[test]
    fn a_managed_refusal_names_the_socket_where_flumes_state_folder_is_not_there() {
        // The command-line delta's "A command refuses where the service
        // manager keeps flume host": the refusal names the socket and the
        // service manager, flume's state folder never made.
        let dir = std::env::temp_dir().join(format!("flume-reach-managed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("config/flume")).unwrap();
        std::fs::write(
            dir.join("config/flume/config.toml"),
            "[host]\nmanaged = true\n",
        )
        .unwrap();
        let var = |name: &str| match name {
            "XDG_STATE_HOME" => Some(dir.join("state").into_os_string()),
            "XDG_CONFIG_HOME" => Some(dir.join("config").into_os_string()),
            "HOME" => Some(dir.clone().into_os_string()),
            crate::served::USER_SCRATCH => Some(dir.join("scratch").into_os_string()),
            _ => None,
        };
        let words = connect_in(
            &var,
            std::env::vars_os,
            Starts::OnABareInstall,
            Err("no program is started".into()),
        )
        .unwrap_err();
        assert!(
            words.contains("host-") && words.contains(".sock"),
            "{words}"
        );
        assert!(words.contains("service manager"), "{words}");
        assert!(words.contains("managed"), "{words}");
        assert!(!dir.join("state").exists(), "flume's state folder was made");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn said_since_gives_the_last_kilobyte_of_what_came_after() {
        let dir = std::env::temp_dir().join(format!("flume-reach-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the test's scratch");
        let log = dir.join(LOG);
        std::fs::write(&log, "before\nflume host: one\n\nflume host: two\n").expect("the log");
        assert_eq!(
            said_since(&log, "before\n".len() as u64),
            "flume host: one flume host: two"
        );
        std::fs::write(&log, "x".repeat(4096)).expect("the log");
        assert_eq!(said_since(&log, 0).chars().count(), 1025);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
