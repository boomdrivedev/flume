//! The host's facts and git's history, read for real: the system clock, a
//! sleep, a secret of 32 random bytes, a file's write time, a command of
//! flume's named by its process and that process's start, the bound and
//! the agents' settings the host's configuration states, the role runs,
//! streams, pools and labels it names, its values with their layers, the
//! sources of kinds it declares and its lock of kinds beside them, the
//! recipient the calling command's environment names, the host user's
//! login environment, a start's hold and its end, which [`hold`] makes,
//! the room lock at `$XDG_STATE_HOME/flume/room.lock`,
//! and the lock `flume kinds lock` holds while it writes a lock of kinds,
//! at `$XDG_STATE_HOME/flume/kinds-lock.lock`, and the host's own reading
//! of an account from the file its `usage` names, which [`usage`] reads
//! and nothing writes
//! (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).
//! Its attachments to the cloud are [`attach`]'s, and flume host's socket
//! to the cloud of each of them, which carries the host's capacity and the
//! repositories of each drive the attachment names, is [`socket`]'s. The
//! repositories that a client gives flume host for each drive are
//! [`repositories`]'s. The keeper of each drive's follows, which records
//! them as the drive's sources through the host's inbox on the host whose
//! configuration names the drive, is [`follows`]'s, and [`keep_follows`]
//! starts it with flume host. The host's one clone of a repository, under the
//! root of clones its configuration names, is [`clones`]'s. The main
//! checkout of each repository of each drive, and each drive's workspace
//! beside them, are [`checkouts`]'s, and [`keep_checkouts`] starts their
//! keeper with flume host, by what [`keeping_of_host`] reads at each keep
//! (flume-host-keeps-a-main-checkout-of-each-repository). The
//! operating system's notice of a process's exit is [`exit`]'s. No tool is
//! named here
//! (code-outside-a-profile-names-no-tool).

pub mod attach;
pub mod checkouts;
pub mod clones;
pub mod config;
pub mod exit;
pub mod follows;
pub mod history;
pub mod hold;
pub mod mark;
pub mod process;
pub mod repositories;
pub mod roles;
pub mod socket;
pub mod usage;

use crate::resident::Say;
use config::HostConfig;
use flume_seams::{
    HoldEnded, Host, HostConfiguration, HostRoles, HostSettings, HostSource, HostUsage, LabelHeld,
    PlaceId, Pool, PoolNamed, RepositoryName, RoomGuard, Seconds, Secret, SetVersions, StartHold,
    Stream, StreamDisplay, StreamHeld, TelemetryTable,
};
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use weir_resident::tasks::Tasks;

/// The system a profile is built for: macOS, or any other, so a profile
/// whose program differs between them holds both paths on any host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum System {
    MacOs,
    Other,
}

impl System {
    /// The system this host runs.
    pub fn of_host() -> System {
        if cfg!(target_os = "macos") {
            System::MacOs
        } else {
            System::Other
        }
    }
}

/// The host this command runs on.
#[derive(Clone, Debug)]
pub struct RealHost {
    state: PathBuf,
    config: HostConfig,
    recipient: Option<String>,
    login: Arc<OnceLock<BTreeMap<String, String>>>,
}

/// The variables of the host user's own a login shell starts from, all
/// else cleared, so nothing of the calling command's session reaches the
/// login environment. `XDG_RUNTIME_DIR`, the folder a login session gives
/// the user, among them, so an agent's environment reaches the user's
/// service manager as a login session's does
/// (an-agent-gets-only-its-prompts-settings-identity-and-place-in-its-login-environment).
const LOGIN_NAMES: [&str; 7] = [
    "HOME",
    "USER",
    "LOGNAME",
    "SHELL",
    "TMPDIR",
    "LANG",
    "XDG_RUNTIME_DIR",
];

/// The variable a caller names a launch's default recipient in
/// (a-launch-carries-its-callers-settings-holds-recipients-and-mark).
pub const RECIPIENT: &str = "FLUME_RECIPIENT";

impl RealHost {
    /// The host over flume's state directory `state`, its configuration
    /// `config`, and the recipient the command's environment names.
    pub fn new(
        state: impl Into<PathBuf>,
        config: HostConfig,
        recipient: Option<String>,
    ) -> RealHost {
        RealHost {
            state: state.into(),
            config,
            recipient,
            login: Arc::default(),
        }
    }

    /// The host with exactly `variables` for the host user's login
    /// environment.
    pub fn with_login(self, variables: &[(String, String)]) -> RealHost {
        let login = OnceLock::new();
        let _ = login.set(variables.iter().cloned().collect());
        RealHost {
            login: Arc::new(login),
            ..self
        }
    }

    /// The host user's login environment, read once.
    fn login_environment(&self) -> &BTreeMap<String, String> {
        self.login.get_or_init(login_environment)
    }

    /// The host as this command finds it: `$XDG_STATE_HOME/flume`, the
    /// configuration in `$XDG_CONFIG_HOME/flume/config.toml` and
    /// `config.local.toml` over it, and `$FLUME_RECIPIENT`.
    pub fn of_host() -> Result<RealHost, String> {
        Ok(RealHost::new(
            config::flume_state()?,
            HostConfig::of_host()?,
            recipient(),
        ))
    }

    /// The room lock's file.
    pub fn room_lock(&self) -> PathBuf {
        self.state.join("room.lock")
    }

    /// The file of the lock over `place`'s settle: `settles/<key>.lock`
    /// under flume's state directory, the key the first 16 hex digits of
    /// the SHA-256 of the place's id, so any id names a file. Each place's
    /// stays once made, as the room lock's does: a lock file removed while
    /// a settle holds it would let a second settle of the place take a new
    /// one.
    pub fn settle_lock_file(&self, place: &PlaceId) -> PathBuf {
        use sha2::{Digest, Sha256};
        let key: String = Sha256::digest(place.0.as_bytes())
            .iter()
            .take(8)
            .map(|byte| format!("{byte:02x}"))
            .collect();
        self.state.join("settles").join(format!("{key}.lock"))
    }
}

/// The file at `path` opened to be locked, made with its folder where it
/// is not; panics, naming `what` and the file, where it cannot be.
fn lock_file(path: &Path, what: &str) -> fs::File {
    path.parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| {
            OpenOptions::new()
                .create(true)
                .truncate(false)
                .write(true)
                .open(path)
        })
        .unwrap_or_else(|error| panic!("{what} {} cannot be opened: {error}", path.display()))
}

/// The file of the advisory lock `flume kinds lock` holds, under flume's
/// state directory.
pub const WRITING_KINDS_LOCK: &str = "kinds-lock.lock";

/// The advisory lock `flume kinds lock` holds while it reads and writes a
/// lock of kinds, the host's or a working copy's. So two writers on the
/// host never lose each other's entry. It lies under flume's state
/// directory, so nothing but the lock of kinds is written in a working
/// copy (flume-keeps-its-held-state-on-its-host-outside-every-repository).
/// It is held while the file lives.
pub fn writing_kinds_lock() -> Result<File, String> {
    let path = config::flume_state()?.join(WRITING_KINDS_LOCK);
    path.parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| {
            OpenOptions::new()
                .create(true)
                .truncate(false)
                .write(true)
                .open(&path)
        })
        .and_then(|file| file.lock().map(|()| file))
        .map_err(|error| format!("the lock {} cannot be taken: {error}", path.display()))
}

/// The host user's login environment: what their login shell sets,
/// started from their own variables alone; those variables alone where
/// the shell cannot be run
/// (an-agent-gets-only-its-prompts-settings-identity-and-place-in-its-login-environment).
/// Each read runs the shell again, so a caller keeps what it read.
pub fn login_environment() -> BTreeMap<String, String> {
    let own: BTreeMap<String, String> = LOGIN_NAMES
        .iter()
        .filter_map(|name| {
            std::env::var(name)
                .ok()
                .map(|value| (name.to_string(), value))
        })
        .collect();
    let shell = own
        .get("SHELL")
        .cloned()
        .unwrap_or_else(|| "/bin/sh".into());
    login_environment_of(own, &shell)
}

/// What the login shell `shell` sets, started from the variables `own`
/// alone; `own` alone where the shell cannot be run
/// (an-agent-gets-only-its-prompts-settings-identity-and-place-in-its-login-environment).
pub fn login_environment_of(
    own: BTreeMap<String, String>,
    shell: &str,
) -> BTreeMap<String, String> {
    let read = Command::new(shell)
        .args(["-l", "-c", "env -0"])
        .env_clear()
        .envs(&own)
        .output()
        .ok()
        .filter(|output| output.status.success());
    match read {
        Some(output) => output
            .stdout
            .split(|byte| *byte == 0)
            .filter_map(|pair| {
                let pair = String::from_utf8_lossy(pair);
                pair.split_once('=')
                    .map(|(name, value)| (name.to_string(), value.to_string()))
            })
            .collect(),
        None => own,
    }
}

/// The recipient the command's environment names in `$FLUME_RECIPIENT`,
/// none where it is unset or empty.
pub fn recipient() -> Option<String> {
    std::env::var(RECIPIENT)
        .ok()
        .filter(|recipient| !recipient.is_empty())
}

/// The machine's own name, from `gethostname` through nix, which telemetry
/// gives as `host.name` and an attach gives the cloud as the machine's
/// name; empty where the host gives none.
pub fn machine_name() -> String {
    nix::unistd::gethostname()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// A process's start, as the host gives it, which no other process with
/// its id has had while it lives; none where it is not running.
#[cfg(target_os = "macos")]
fn started(pid: u32) -> Option<String> {
    let mut info: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
    let size = std::mem::size_of::<libc::proc_bsdinfo>() as libc::c_int;
    // SAFETY: the buffer is a zeroed `proc_bsdinfo` of the size given, as
    // `PROC_PIDTBSDINFO` asks.
    let read = unsafe {
        libc::proc_pidinfo(
            pid as libc::c_int,
            libc::PROC_PIDTBSDINFO,
            0,
            (&mut info as *mut libc::proc_bsdinfo).cast(),
            size,
        )
    };
    (read == size).then(|| format!("{}.{:06}", info.pbi_start_tvsec, info.pbi_start_tvusec))
}

/// A process's start, as the host gives it: the clock ticks since boot
/// at which it started, from `/proc`; none where it is not running.
#[cfg(not(target_os = "macos"))]
fn started(pid: u32) -> Option<String> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    // The command's name, in parentheses, may hold spaces: the fields
    // count from its close.
    let after = &stat[stat.rfind(')')? + 1..];
    after.split_whitespace().nth(19).map(str::to_string)
}

/// The name of the command of flume's running as process `pid`: its id
/// and its process's start, none where no process runs as `pid`.
pub fn command_of(pid: u32) -> Option<String> {
    started(pid).map(|start| format!("{pid}@{start}"))
}

/// This command's name: its process id and its process's start.
fn this_command() -> &'static str {
    static COMMAND: OnceLock<String> = OnceLock::new();
    COMMAND.get_or_init(|| {
        let pid = std::process::id();
        command_of(pid).unwrap_or_else(|| format!("{pid}@"))
    })
}

/// A file's modification time by the host's clock.
fn modified(path: &Path) -> Option<Seconds> {
    let time = std::fs::metadata(path).ok()?.modified().ok()?;
    time.duration_since(UNIX_EPOCH)
        .ok()
        .map(|since| since.as_secs())
}

impl Host for RealHost {
    fn now(&self) -> Seconds {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_secs())
    }

    fn sleep(&self, seconds: Seconds) {
        std::thread::sleep(Duration::from_secs(seconds));
    }

    /// The host's last boot, read once in this process and kept: a boot
    /// does not move while a process runs
    /// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    fn booted_at(&self) -> Option<Seconds> {
        static BOOTED: OnceLock<Option<Seconds>> = OnceLock::new();
        *BOOTED.get_or_init(self::process::booted)
    }

    fn secret(&self) -> Secret {
        let mut bytes = [0u8; 32];
        File::open("/dev/urandom")
            .and_then(|mut random| random.read_exact(&mut bytes))
            .expect("the host gives random bytes from /dev/urandom");
        Secret(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
    }

    fn write_time(&self, path: &str) -> Option<Seconds> {
        modified(Path::new(path))
    }

    fn command(&self) -> String {
        this_command().to_string()
    }

    /// This executable, as the operating system names it, made absolute
    /// against the working folder where it is not. A command stage's run
    /// script runs it (a-commands-run-script-keeps-its-output-and-tells-its-exit).
    fn launcher(&self) -> String {
        let exe = std::env::current_exe()
            .or_else(|_| std::env::args_os().next().map(PathBuf::from).ok_or(()))
            .unwrap_or_else(|()| PathBuf::from("flume"));
        std::path::absolute(&exe)
            .unwrap_or(exe)
            .to_string_lossy()
            .into_owned()
    }

    fn alive(&self, command: &str) -> bool {
        let Some((pid, start)) = command.split_once('@') else {
            return false;
        };
        let Ok(pid) = pid.parse::<u32>() else {
            return false;
        };
        started(pid).is_some_and(|now| now == start)
    }

    fn machine(&self) -> String {
        machine_name()
    }

    fn bound(&self) -> Option<u32> {
        self.config.agents
    }

    fn ends_expire(&self) -> Seconds {
        self.config.ends_expire
    }

    fn readers_with_storage(&self) -> Vec<String> {
        self.config.readers_with_storage.clone()
    }

    fn telemetry(&self) -> Option<TelemetryTable> {
        self.config.telemetry.clone()
    }

    fn set_versions(&self) -> Option<SetVersions> {
        self.config.set.clone()
    }

    fn recipient(&self) -> Option<String> {
        self.recipient.clone()
    }

    /// The configuration's settings as this command read it. The engine
    /// is built for each command, so each start reads the host's
    /// configuration as it stands
    /// (an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order).
    /// Every repository-keyed table is read under the one key that
    /// [`HostConfig::table_for`] gives, the address's or the folder's,
    /// never the two merged.
    fn settings(&self, repository: &RepositoryName, kind: &str, stream: &str) -> HostSettings {
        let config = &self.config;
        let repository = config.table_for(repository);
        HostSettings {
            repository: config
                .repos
                .get(repository)
                .and_then(|kinds| kinds.get(kind))
                .cloned()
                .unwrap_or_default(),
            every_kind: config
                .repos_agents
                .get(repository)
                .cloned()
                .unwrap_or_default(),
            kind: config.kinds.get(kind).cloned().unwrap_or_default(),
            stream: config
                .streams_agents
                .get(stream)
                .cloned()
                .unwrap_or_default(),
            every_agent: config.every_agent.clone(),
        }
    }

    /// What the sources declare of roles, each source's roles file read
    /// at each call, so a file its tool renamed over the last is read as
    /// it stands (a-hosts-sources-declare-where-its-packages-lie-and-holding-one-runs-nothing).
    fn roles(&self) -> HostRoles {
        roles::read(&self.config.sources, &self.config.streams)
    }

    fn streams(&self) -> BTreeMap<String, Stream> {
        self.config.streams.clone()
    }

    fn stream_for(&self, repository: &RepositoryName, kind: &str) -> Option<StreamHeld> {
        self.config.stream_for(repository, kind)
    }

    fn label_for(&self, repository: &RepositoryName, kind: &str) -> Option<LabelHeld> {
        self.config.label_for(repository, kind)
    }

    /// The configuration as this command read it, its managed layer and
    /// its local one over it, every value with its layer
    /// (the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it).
    fn configuration(&self) -> HostConfiguration {
        self.config.configuration.clone()
    }

    fn pool_for(&self, stream: &str) -> Option<PoolNamed> {
        self.config.pool_for(stream)
    }

    fn display_for(&self, stream: &str) -> StreamDisplay {
        self.config.display_for(stream)
    }

    fn pool(&self, name: &str) -> Option<Pool> {
        self.config.pools.get(name).cloned()
    }

    fn login(&self, name: &str) -> Option<String> {
        self.login_environment().get(name).cloned()
    }

    /// The host's reading in the file at `path` as it stands now, read
    /// and never written
    /// (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).
    fn usage(&self, path: &str) -> Result<HostUsage, String> {
        usage::read(Path::new(path))
    }

    /// The sources as this command read the configuration: each command
    /// reads them as they stand
    /// (a-hosts-sources-declare-where-its-packages-lie-and-holding-one-runs-nothing).
    fn sources(&self) -> BTreeMap<String, HostSource> {
        self.config.sources.clone()
    }

    /// `sources/` beside `config.toml`.
    fn sources_dir(&self) -> Option<String> {
        let dir = self.config.dir.as_ref()?;
        Some(dir.join(config::SOURCES).to_string_lossy().into_owned())
    }

    /// `flume.lock` beside `config.toml`.
    fn kinds_lock(&self) -> Option<String> {
        let dir = self.config.dir.as_ref()?;
        Some(dir.join(config::KINDS_LOCK).to_string_lossy().into_owned())
    }

    /// Each drive that a `host.toml` of the accounts folder names, with
    /// the name the first file to name it gives, read as the files stand;
    /// none where the folder cannot be found or read
    /// (a-hosts-attachment-lies-in-flumes-configuration-folder).
    fn attached_drives(&self) -> Vec<flume_seams::AttachedDrive> {
        attach::accounts()
            .map(|accounts| attach::attached_drives(&accounts))
            .unwrap_or_default()
    }

    /// The folder of the host's one clone of `repository` under the root
    /// of clones that the configuration names, `[host] clones`, as this
    /// command read it: where a bare repository stands at
    /// `<root>/<owner>/<name>/<name>.git`; none with no root named
    /// (flume-hosts-clone-is-the-hosts-one-clone-of-a-repository).
    fn clone_of(&self, repository: &str) -> Option<String> {
        let root = self.config.clones.as_deref()?;
        clones::clone_of(Path::new(root), repository)
            .map(|folder| folder.to_string_lossy().into_owned())
    }

    /// A line appended to `$XDG_STATE_HOME/flume/flume.log` with the
    /// host's clock; a log that cannot be written loses the line and
    /// fails nothing.
    fn log(&self, line: &str) {
        let path = self.state.join("flume.log");
        let now = self.now();
        let _ = fs::create_dir_all(&self.state).and_then(|()| {
            OpenOptions::new()
                .create(true)
                .append(true)
                .open(&path)
                .and_then(|mut file| writeln!(file, "{now} {line}"))
        });
    }

    fn room(&self) -> RoomGuard {
        let path = self.room_lock();
        let file = path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| {
                OpenOptions::new()
                    .create(true)
                    .truncate(false)
                    .write(true)
                    .open(&path)
            })
            .and_then(|file| file.lock().map(|()| file))
            .unwrap_or_else(|error| {
                panic!("the room lock {} cannot be taken: {error}", path.display())
            });
        RoomGuard::new(file)
    }

    /// An advisory lock on the place's own file under `settles/`, so a
    /// settle in any command of flume's on the host waits for, or passes
    /// over, the one settle of that place that runs, and for no other.
    fn settle_lock(&self, place: &PlaceId, waits: bool) -> Option<RoomGuard> {
        let path = self.settle_lock_file(place);
        let file = lock_file(&path, "the lock of a place's settle");
        if waits {
            file.lock().unwrap_or_else(|error| {
                panic!(
                    "the lock of a place's settle {} cannot be taken: {error}",
                    path.display()
                )
            });
            return Some(RoomGuard::new(file));
        }
        match file.try_lock() {
            Ok(()) => Some(RoomGuard::new(file)),
            Err(fs::TryLockError::WouldBlock) => None,
            Err(fs::TryLockError::Error(error)) => panic!(
                "the lock of a place's settle {} cannot be taken: {error}",
                path.display()
            ),
        }
    }

    fn max_settles(&self) -> usize {
        self.config.max_settles
    }

    /// A transient user scope of the start's own where the host has one,
    /// found under the login environment
    /// (every-process-of-a-stages-agent-ends-with-the-agent).
    fn hold(&self, secret: &Secret) -> StartHold {
        hold::hold(secret, self.login_environment())
    }

    /// The start's scope stopped where the host has one, then every
    /// process that carries its mark ended
    /// (every-process-of-a-stages-agent-ends-with-the-agent).
    fn end_hold(&self, secret: &Secret) -> HoldEnded {
        hold::end(secret, self.login_environment())
    }
}

/// Starts the keeper of the main checkouts ([`checkouts::keeper`]) on
/// `tasks`, so it ends with them: one keep at its start and one each
/// minute, one at a time on the blocking pool, by what `read` gives at
/// each, each line said through `lines` after `flume host: `
/// (flume-host-keeps-a-main-checkout-of-each-repository,
/// residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop).
pub fn keep_checkouts(tasks: &Tasks, read: checkouts::ReadKeeping, lines: Say) {
    checkouts::keeper(tasks, read, lines);
}

/// What flume host keeps its main checkouts by at each keep: the host's
/// configuration read as it stands, both its layers, its `[host] clones`
/// and `[host] main_checkouts`, and the host's accounts' folder, each git
/// process started through `calls`, flume host's children
/// (each-process-a-tool-starts-goes-through-weir-residents-child-call).
pub fn keeping_of_host(calls: crate::git::ChildCall) -> checkouts::ReadKeeping {
    Arc::new(move || {
        let config = HostConfig::of_host()?;
        Ok(checkouts::Keeping {
            calls: calls.clone(),
            clones: config.clones.map(PathBuf::from),
            main_checkouts: config.main_checkouts.map(PathBuf::from),
            accounts: attach::accounts()?,
        })
    })
}

/// Starts the keeper of each drive's follows ([`follows::keep`]) on
/// `tasks`, so it ends with them, and gives the connections' end of it:
/// the host's configuration read as it stands at each recording, both its
/// layers, and the inbox that [`crate::profiles::inbox`] builds from its
/// `[host] inbox`, each line said through `say`
/// (a-drive-follows-releases-by-one-choice-and-one-yes,
/// a-hosts-configuration-names-the-drives-whose-sources-it-runs).
pub fn keep_follows(tasks: &Tasks, say: Say) -> follows::Follows {
    let (handed, heard) = follows::Follows::channel();
    let read: follows::ReadConfig = Arc::new(HostConfig::of_host);
    let bind: follows::BindInbox = Arc::new(crate::profiles::inbox);
    let on = tasks.clone();
    tasks.spawn(move |_| follows::keep(heard, read, bind, on, say));
    handed
}

#[cfg(test)]
mod tests {
    use flume_seams::Host;

    /// The real host names its own executable by its absolute path.
    #[test]
    fn the_real_host_names_its_own_executable() {
        let state = std::env::temp_dir().join("flume-launcher-test");
        let host = super::RealHost::new(&state, super::HostConfig::default(), None);
        let launcher = std::path::PathBuf::from(host.launcher());
        assert!(launcher.is_absolute(), "{}", launcher.display());
        let running = std::env::current_exe().expect("the running executable");
        assert_eq!(
            std::fs::canonicalize(&launcher).expect("the launcher is a file"),
            std::fs::canonicalize(&running).expect("the running executable is a file"),
        );
    }

    /// The seam-contracts spec's scenario "The real host's boot": a time
    /// before this process started, and before now.
    #[test]
    fn the_real_host_booted_before_this_process_started() {
        let state = std::env::temp_dir().join("flume-boot-test");
        let host = super::RealHost::new(&state, super::HostConfig::default(), None);
        let booted = host.booted_at().expect("the host's boot reads");
        let started =
            super::process::started(std::process::id()).expect("this process's start reads");
        assert!(booted < started, "booted at {booted}, started at {started}");
        assert!(booted < host.now(), "booted at {booted}");
        assert_eq!(host.booted_at(), Some(booted), "kept");
    }

    /// The agent-processes spec's scenario "The runtime folder kept".
    #[test]
    fn the_login_shell_starts_with_the_runtime_folder() {
        use std::os::unix::fs::PermissionsExt;
        let folder = std::env::temp_dir().join(format!("flume-login-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("the scratch folder");
        // A login shell that sets nothing of its own: it prints what it
        // was started with.
        let shell = folder.join("shell");
        std::fs::write(&shell, "#!/bin/sh\nexec /usr/bin/env -0\n").expect("the shell");
        std::fs::set_permissions(&shell, std::fs::Permissions::from_mode(0o755))
            .expect("the shell runs");
        let own = std::collections::BTreeMap::from([
            ("HOME".to_string(), folder.to_string_lossy().into_owned()),
            ("XDG_RUNTIME_DIR".to_string(), "/run/user/1000".to_string()),
        ]);
        let read = super::login_environment_of(own, &shell.to_string_lossy());
        let _ = std::fs::remove_dir_all(&folder);
        assert_eq!(
            read.get("XDG_RUNTIME_DIR").map(String::as_str),
            Some("/run/user/1000"),
            "{read:?}"
        );
        assert!(super::LOGIN_NAMES.contains(&"XDG_RUNTIME_DIR"));
    }

    #[test]
    fn the_machine_name_is_the_hosts_name() {
        // The name `hostname` prints, whole, however long.
        let printed = std::process::Command::new("hostname")
            .output()
            .expect("hostname runs");
        let name = String::from_utf8_lossy(&printed.stdout).trim().to_string();
        assert!(!name.is_empty());
        assert_eq!(super::machine_name(), name);
    }
}
