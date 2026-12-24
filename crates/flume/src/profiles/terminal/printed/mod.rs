//! The terminal profile that prints the command. Open answers the
//! command, the prompt carried in it, for a person to run in the place,
//! and status gives it with the agent. Send and close are refused, so a
//! message is refused and a prompt not received is never begun
//! (a-message-reaches-a-waiting-agent-or-nothing-at-all). So is every send
//! to a recipient's session, which it holds none of, so every end stays
//! pending, read from status, a wait or the inbox. State is unknown from
//! the terminal, and it says it holds no agent, so nothing stands under an
//! exited start's identity
//! (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
//! Its agent's exit is heard from its lease alone: each line
//! it prints, a run's among them, leads with flume's own `ack leased --`,
//! which holds the start's lease in the place's own folder while the
//! command runs, renewed each twenty seconds for sixty and ended with the
//! command's exit code; the watch it arms reads that lease, gone for an
//! identity it never printed, no sender before the first renewal, the exit
//! with its code once the lease ends, lapsed once its time passes
//! unrenewed, and nothing otherwise, a thread of its own waking flume host
//! at the lease's end or its lapse
//! (an-agent-lives-until-its-machine-sends-its-exit). Screen is nothing. Tidy and show do nothing, as it
//! makes nothing and shows no clue. It settles nothing
//! (no-terminal-settles-a-place). It names no session, and attach
//! refuses, since it holds no session a person can be shown, and runs
//! answers it holds no part, in the same words. agents_in keeps the seam's
//! default, not read, since it holds no agent a name finds, so a standing
//! agent is never found under it and nothing is run. Relay refuses, since
//! it holds no part of a terminal a person can be shown, running nothing.
//! A command printed once for an identity is printed for it never again,
//! kept as a mark in the place's own folder. The command's environment is
//! kept beside the mark in a file the host's user alone may read, which
//! the line names, so no value of it, a secret's or a token's, is
//! printed. The place's own folder of each start is a record of the
//! computer's own store, so a watch armed after a restart finds the lease. A command stage's run is printed as an agent's command is, its
//! program and its script each quoted, for a person to run in the place,
//! and its state is unknown as an agent's is, so an unread run fails
//! nothing.

use crate::shell;
use flume_seams::{
    AgentCommand, AgentState, Attached, Closed, Clues, Exit, Heard, Identity, OpenIn, Opened,
    PlaceRef, Relay, Sent, SessionRuns, Shown, ShownAt, Terminal, TerminalRecords, TerminalTidy,
    ToSession, View, Wake, Watch,
};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// How often `flume ack leased` renews a printed start's lease while its
/// command runs, and how long past each renewal the lease lasts
/// (an-agent-lives-until-its-machine-sends-its-exit).
pub const RENEW_EVERY: Duration = Duration::from_secs(20);
pub const LEASE_FOR: u64 = 60;

/// The profile's name in the host's configuration, `[host] multiplexer`, and
/// the one bound where it names none.
pub const NAME: &str = "printed";

/// Why attach refuses and runs holds no part: its agents run in the
/// commands it printed.
const NO_SESSION: &str = "the printed command holds no session a person can be shown; its agents run in the commands it printed";

/// Why relay refuses: no part of the printed command's is a terminal a
/// person can be shown.
pub const NO_RELAY: &str = "the printed command holds no part of a terminal a person can be shown; its agents run in the commands it printed";

/// The clock a printed start's lease is read by, in seconds since the
/// epoch.
pub type Clock = Arc<dyn Fn() -> u64 + Send + Sync>;

/// The terminal that prints each agent's command for a person to run: led
/// by flume's binary `flume`'s `ack leased` where it names one, and keeping
/// the place's own folder of each start it printed in its `records`, or in
/// its memory where it is given none, so its watch finds the start's lease.
#[derive(Clone)]
pub struct Printed {
    flume: Option<PathBuf>,
    records: Option<Arc<dyn TerminalRecords>>,
    clock: Clock,
    printed: Arc<Mutex<BTreeMap<String, String>>>,
}

impl Default for Printed {
    fn default() -> Printed {
        Printed {
            flume: None,
            records: None,
            clock: Arc::new(now),
            printed: Arc::default(),
        }
    }
}

impl std::fmt::Debug for Printed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Printed")
            .field("flume", &self.flume)
            .finish_non_exhaustive()
    }
}

impl Printed {
    /// The profile whose lines lead with `flume ack leased --`, `flume`
    /// the host's launcher, keeping the folder of each start it printed in
    /// `records`.
    pub fn new(flume: impl Into<PathBuf>, records: Arc<dyn TerminalRecords>) -> Printed {
        Printed {
            flume: Some(flume.into()),
            records: Some(records),
            ..Printed::default()
        }
    }

    /// Its leases read by `clock`, in place of the system's; for tests.
    pub fn with_clock(self, clock: Clock) -> Printed {
        Printed { clock, ..self }
    }

    /// Keeps the place's own `folder` of the start under `identity`, or
    /// says why it is not kept.
    fn keep_folder(&self, identity: &Identity, folder: &str) -> Result<(), String> {
        if let Some(records) = &self.records {
            let record = serde_json::json!({ "identity": identity, "folder": folder });
            return super::common::write_record(&**records, &agent_key(identity), &record);
        }
        self.printed
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(identity.to_string(), folder.to_string());
        Ok(())
    }

    /// The place's own folder of the start under `identity`, where it
    /// printed it; none where it never did. Or why its record cannot be
    /// read.
    fn folder_of(&self, identity: &Identity) -> Result<Option<String>, String> {
        if let Some(records) = &self.records {
            let record = super::common::read_record(&**records, &agent_key(identity))?;
            let folder = record.as_ref().and_then(|record| record["folder"].as_str());
            return Ok(folder.map(str::to_string));
        }
        let printed = self
            .printed
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        Ok(printed.get(&identity.to_string()).cloned())
    }

    /// The watch on the lease of the start under `identity`.
    fn lease_watch(&self, identity: &Identity, wake: Wake) -> Box<dyn Watch> {
        let folder = match self.folder_of(identity) {
            Ok(Some(folder)) => folder,
            Ok(None) => {
                return Box::new(super::common::FixedWatch(Heard::Exited {
                    exit: Exit::Gone,
                }))
            }
            Err(why) => return Box::new(super::common::FixedWatch(Heard::Lost { why })),
        };
        if !mark(&folder, identity).exists() {
            return Box::new(super::common::FixedWatch(Heard::Exited {
                exit: Exit::Gone,
            }));
        }
        Box::new(LeaseWatch::arm(
            lease_path(&folder, identity),
            self.clock.clone(),
            wake,
        ))
    }
}

/// The key of the record of the start under `identity`.
fn agent_key(identity: &Identity) -> String {
    format!("agent/{}", super::common::digest(&identity.to_string()))
}

/// What a printed start's lease says by `now`: no sender before its first
/// renewal, its exit once ended, lapsed once its time passed unrenewed,
/// and nothing otherwise.
fn lease_read(path: &Path, now: u64) -> Heard {
    let Some(lease) = fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
    else {
        return Heard::NotYet;
    };
    if let Some(code) = lease
        .get("ended")
        .and_then(serde_json::Value::as_i64)
        .and_then(|code| i32::try_from(code).ok())
    {
        return Heard::Exited {
            exit: Exit::Code { code },
        };
    }
    match lease.get("until").and_then(serde_json::Value::as_u64) {
        Some(until) if now > until => Heard::Exited { exit: Exit::Lapsed },
        Some(_) => Heard::Nothing,
        None => Heard::NotYet,
    }
}

/// A watch on a printed start's lease, read at each answer, and a thread
/// that wakes flume host once the lease ends or lapses.
struct LeaseWatch {
    path: PathBuf,
    clock: Clock,
    stopped: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

/// How often the lease's thread reads it for its end or its lapse.
const LEASE_READ: Duration = Duration::from_millis(250);

impl LeaseWatch {
    fn arm(path: PathBuf, clock: Clock, wake: Wake) -> LeaseWatch {
        let stopped = Arc::new(AtomicBool::new(false));
        let thread = {
            let (path, clock, stopped) = (path.clone(), clock.clone(), stopped.clone());
            std::thread::Builder::new()
                .name("printed lease".into())
                .spawn(move || {
                    while !stopped.load(Ordering::SeqCst) {
                        if let Heard::Exited { .. } = lease_read(&path, clock()) {
                            wake();
                            return;
                        }
                        std::thread::sleep(LEASE_READ);
                    }
                })
                .ok()
        };
        LeaseWatch {
            path,
            clock,
            stopped,
            thread,
        }
    }
}

impl Watch for LeaseWatch {
    fn heard(&self) -> Heard {
        lease_read(&self.path, (self.clock)())
    }
}

impl Drop for LeaseWatch {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Where the command printed for `identity` is marked in the place's
/// folder.
fn mark(folder: &str, identity: &Identity) -> PathBuf {
    Path::new(folder)
        .join("printed")
        .join(identity.to_string().replace('/', "%"))
}

/// Where the lease of the start under `identity` is kept in the place's
/// own `folder`, beside its mark, which `flume ack leased` holds while the
/// printed command's program runs
/// (a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it).
pub fn lease_path(folder: &str, identity: &Identity) -> PathBuf {
    let mut path = mark(folder, identity).into_os_string();
    path.push(".lease");
    PathBuf::from(path)
}

/// The seconds since the epoch by the system's clock.
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// Writes `lease` at `path` by a write beside it renamed over it, so a
/// reader never reads half of one.
fn write_lease(path: &Path, lease: &serde_json::Value) -> std::io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut beside = path.as_os_str().to_owned();
    beside.push(".tmp");
    let beside = PathBuf::from(beside);
    fs::write(&beside, format!("{lease}\n"))?;
    fs::rename(&beside, path)
}

/// The end a lease holds for a command that could not be run, a shell's
/// code for a command not found.
const NOT_RUN: i32 = 127;

/// A handler that drops the signal it catches.
extern "C" fn dropped(_: libc::c_int) {}

/// The holder's SIGINT and SIGQUIT while its child runs: a Ctrl-C or a
/// Ctrl-\\ in the agent's terminal goes to its whole foreground group, the
/// holder and the agent alike, to interrupt the agent's turn, so the holder
/// catches each and drops it, and the lease is held as long as the agent
/// lives. Each is caught, never ignored, so the child's exec gives it back
/// its default; one the holder was started ignoring stays ignored, as the
/// child would have taken it. Each is given back as it was once dropped.
struct Interrupts {
    kept: Vec<(libc::c_int, libc::sigaction)>,
}

impl Interrupts {
    fn caught() -> Interrupts {
        let mut kept = vec![];
        for signal in [libc::SIGINT, libc::SIGQUIT] {
            // SAFETY: sigaction reads and sets this process's action for
            // one signal, from structures zeroed then filled here, and the
            // handler set does nothing.
            unsafe {
                let mut was: libc::sigaction = std::mem::zeroed();
                if libc::sigaction(signal, std::ptr::null(), &mut was) != 0
                    || was.sa_sigaction == libc::SIG_IGN
                {
                    continue;
                }
                let mut catch: libc::sigaction = std::mem::zeroed();
                catch.sa_sigaction = dropped as extern "C" fn(libc::c_int) as libc::sighandler_t;
                catch.sa_flags = libc::SA_RESTART;
                libc::sigemptyset(&mut catch.sa_mask);
                if libc::sigaction(signal, &catch, &mut was) == 0 {
                    kept.push((signal, was));
                }
            }
        }
        Interrupts { kept }
    }
}

impl Drop for Interrupts {
    fn drop(&mut self) {
        for (signal, was) in &self.kept {
            // SAFETY: the action this process had for the signal before
            // `caught`, given back.
            unsafe {
                libc::sigaction(*signal, was, std::ptr::null_mut());
            }
        }
    }
}

/// Holds the lease at `path` while `command` runs as the one child:
/// written renewed before it starts and again each `every`, lasting
/// `lasts` seconds past each renewal, and counting its renewals; at the
/// child's exit, its end with the child's code, 128 and the signal for a
/// child a signal ended, and 127 for a command that could not run. The
/// child's code, or why it could not run. An
/// interrupt to the agent's terminal's foreground group ends no holder
/// ([`Interrupts`]). A holder that is itself killed writes no end, and the
/// lease lapses on its own (an-agent-lives-until-its-machine-sends-its-exit).
pub fn hold_lease(
    path: &Path,
    command: &mut Command,
    every: Duration,
    lasts: u64,
) -> Result<i32, String> {
    let renew = |renewals: u64| {
        let at = now();
        write_lease(
            path,
            &serde_json::json!({ "renewed": at, "until": at + lasts, "renewals": renewals }),
        )
        .map_err(|error| format!("the lease {} was not written: {error}", path.display()))
    };
    renew(0)?;
    let _interrupts = Interrupts::caught();
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            // A command that could not run ended at once, as a shell's 127
            // gives, so its start is heard exited rather than lapsing.
            let _ = write_lease(path, &serde_json::json!({ "ended": NOT_RUN }));
            return Err(format!("the command could not be run: {error}"));
        }
    };
    let mut renewals = 0;
    let mut next = Instant::now() + every;
    let pause = (every / 5).clamp(Duration::from_millis(5), Duration::from_millis(200));
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {}
            Err(error) => return Err(format!("the command could not be waited on: {error}")),
        }
        if Instant::now() >= next {
            renewals += 1;
            // A renewal that fails leaves the lease to lapse, never the
            // command ended.
            let _ = renew(renewals);
            next += every;
        }
        std::thread::sleep(pause);
    };
    let code = match (
        status.code(),
        std::os::unix::process::ExitStatusExt::signal(&status),
    ) {
        (Some(code), _) => code,
        (None, Some(signal)) => 128 + signal,
        (None, None) => 1,
    };
    write_lease(path, &serde_json::json!({ "ended": code }))
        .map_err(|error| format!("the lease {} was not ended: {error}", path.display()))?;
    Ok(code)
}

/// Where the environment of the command printed for `identity` is kept,
/// beside its mark: the line names the file and never a value, since a
/// value may be a secret.
fn environment(folder: &str, identity: &Identity) -> PathBuf {
    let mut path = mark(folder, identity).into_os_string();
    path.push(".env");
    PathBuf::from(path)
}

/// The environment file's text: one `NAME=value` line a POSIX shell
/// reads per variable, each value quoted, none that goes into no file.
fn environment_text(command: &AgentCommand) -> String {
    let env = match &command.unwritten {
        Some(unwritten) => unwritten.written(&command.env),
        None => command.env.clone(),
    };
    env.iter()
        .map(|(name, value)| format!("{name}={}\n", shell::quote(value)))
        .collect()
}

/// The line a person runs: into the place, then a POSIX shell that reads
/// the command's environment from `env` over theirs and runs the program
/// with its arguments and the prompt, the command's launcher words before
/// the program, by its name as the settings give it, where it carries
/// them, so a person who runs it starts the program through flume's
/// launcher as a terminal would
/// (flume-runs-every-program-its-terminal-can-start-under-a-profile). The
/// words of the start's hold come first, before the launcher's, so a
/// person who runs it runs the program in the start's hold
/// (every-process-of-a-stages-agent-ends-with-the-agent). No
/// value of the environment is in it, only the file's path; the person's
/// own shell is left as it was.
pub fn line(place: &PlaceRef, command: &AgentCommand, env: &Path) -> String {
    line_leased(place, command, env, None)
}

/// [`line`], led by `flume`'s `ack leased --` where it names flume's
/// binary, before the hold's and the launcher's words, so a person who runs
/// it runs the program under its start's lease
/// (an-agent-lives-until-its-machine-sends-its-exit).
pub fn line_leased(
    place: &PlaceRef,
    command: &AgentCommand,
    env: &Path,
    flume: Option<&Path>,
) -> String {
    let mut words: Vec<String> = vec!["cd".into(), shell::quote(&place.location), "&&".into()];
    if !command.env.is_empty() {
        words.push(shell::words([
            "sh",
            "-c",
            "set -a && . \"$0\" && set +a && exec \"$@\"",
            &env.to_string_lossy(),
        ]));
    }
    let leased: Vec<String> = flume
        .map(|flume| {
            vec![
                flume.to_string_lossy().into_owned(),
                "ack".into(),
                "leased".into(),
                "--".into(),
            ]
        })
        .unwrap_or_default();
    words.push(shell::words(
        leased
            .iter()
            .chain(&command.hold)
            .chain(&command.launcher)
            .chain(command.unwritten.iter().flat_map(|kept| &kept.giver))
            .map(String::as_str)
            .chain(std::iter::once(command.program.as_str()))
            .chain(command.args.iter().map(String::as_str))
            .chain(command.prompt_args.iter().map(String::as_str)),
    ));
    words.join(" ")
}

/// Writes `text` to a new file at `path` that the host's user alone may
/// read, refusing one that stands.
fn write_new(path: &Path, text: &str, private: bool) -> std::io::Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    if private {
        options.mode(0o600);
    }
    options.open(path)?.write_all(text.as_bytes())
}

impl Printed {
    /// The line printed for `command` under `identity`, marked once in the
    /// place's own folder with its environment beside the mark; `carried`
    /// says the line carries a prompt, as an agent's does and a run's
    /// does not.
    fn print(
        &self,
        place: &PlaceRef,
        folder: &str,
        command: &AgentCommand,
        identity: &Identity,
        carried: bool,
    ) -> Opened {
        let env = environment(folder, identity);
        let printed = line_leased(place, command, &env, self.flume.as_deref());
        let mark = mark(folder, identity);
        // Kept before the mark, so a start that is marked is one whose
        // lease a watch finds.
        if let Err(reason) = self.keep_folder(identity, folder) {
            return Opened::Refused { reason };
        }
        let made = mark
            .parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| write_new(&mark, &printed, false))
            .and_then(|()| match fs::remove_file(&env) {
                Err(error) if error.kind() != ErrorKind::NotFound => Err(error),
                _ => Ok(()),
            })
            .and_then(|()| write_new(&env, &environment_text(command), true));
        match made {
            Ok(()) => Opened::Opened {
                carried,
                printed: Some(printed),
            },
            Err(error) if error.kind() == ErrorKind::AlreadyExists => Opened::Refused {
                reason: format!("a command was printed for {identity} already"),
            },
            Err(error) => Opened::Refused {
                reason: format!("{}: {error}", mark.display()),
            },
        }
    }
}

impl Terminal for Printed {
    fn open(
        &self,
        place: &PlaceRef,
        folder: &str,
        command: &AgentCommand,
        identity: &Identity,
        _at: &OpenIn,
        _session: Option<&str>,
    ) -> Opened {
        self.print(place, folder, command, identity, true)
    }

    /// A command stage's run, printed as an agent's command is, with no
    /// prompt: a person runs its program and its script in the place,
    /// each word quoted, its environment read from its file.
    fn run(
        &self,
        place: &PlaceRef,
        folder: &str,
        command: &AgentCommand,
        identity: &Identity,
        _at: &OpenIn,
        _session: Option<&str>,
    ) -> Opened {
        self.print(place, folder, command, identity, false)
    }

    fn send(&self, _agent: &Identity, _text: &str) -> Sent {
        Sent::Refused {
            reason: "the printed command sends nothing to a running agent; nothing was typed"
                .into(),
        }
    }

    /// The printed command types into no running agent, so it keeps none
    /// open for an answer.
    fn sends(&self) -> bool {
        false
    }

    fn state(&self, _agent: &Identity) -> AgentState {
        AgentState::Unknown
    }

    /// Its agents run in the commands a person ran, so nothing stands
    /// under a start's identity once its lease ended or lapsed.
    fn holds_agents(&self) -> bool {
        false
    }

    fn send_to(&self, session: &str, _text: &str) -> ToSession {
        ToSession::Refused {
            reason: format!(
                "the printed command sends nothing to a session, {session} among them; nothing was typed"
            ),
        }
    }

    /// The printed command holds no session to read.
    fn session_state(&self, _session: &str) -> Option<AgentState> {
        None
    }

    fn screen(&self, _agent: &Identity) -> Option<String> {
        None
    }

    fn close(&self, agent: &Identity) -> Closed {
        Closed::Refused {
            reason: format!(
                "the printed command ends no agent: {agent} ends where a person ran it"
            ),
        }
    }

    /// The printed command makes nothing to hold an agent, so it tidies
    /// nothing.
    fn tidy(&self, _place: &PlaceRef) -> TerminalTidy {
        TerminalTidy::default()
    }

    fn kept(&self) -> Vec<String> {
        vec![]
    }

    /// Nothing beside a person's own terminal shows a clue.
    fn show(&self, _place: &PlaceRef, _clues: &Clues) -> Shown {
        Shown::ShowsNone
    }

    /// Nothing shows a clue, so nothing is shown anywhere.
    fn shown_at(&self, _place: &PlaceRef, _agent: Option<&Identity>) -> ShownAt {
        ShownAt::default()
    }

    fn session(&self) -> Result<Option<String>, String> {
        Ok(None)
    }

    /// Its agents run in the commands it printed, so it holds no session
    /// a person can be shown in either view.
    fn attach(&self, _session: Option<&str>, _view: View) -> Attached {
        Attached::Refused {
            reason: NO_SESSION.into(),
        }
    }

    /// It holds no part, for every part asked, in attach's words, and runs
    /// nothing.
    fn runs(&self, sessions: &[Option<&str>]) -> Vec<SessionRuns> {
        sessions
            .iter()
            .map(|_| SessionRuns::NoPart {
                reason: NO_SESSION.into(),
            })
            .collect()
    }

    /// Refused: it holds no part of a terminal a person can be shown,
    /// and runs nothing.
    fn relay(&self, _agent: &Identity) -> Result<Box<dyn Relay + '_>, String> {
        Err(NO_RELAY.into())
    }

    /// The watch on the start's lease, which `flume ack leased` holds while
    /// the printed command runs.
    fn watch(&self, agent: &Identity, wake: Wake) -> Box<dyn Watch> {
        self.lease_watch(agent, wake)
    }
}

#[cfg(test)]
mod lease_tests {
    use super::*;

    /// The command-line spec's scenario "A lease renewed while its command
    /// runs": renewed each fifty milliseconds while its command sleeps for
    /// five of them, its renewals moving at each and its end following the
    /// last.
    #[test]
    fn a_lease_is_renewed_while_its_command_runs() {
        let folder = std::env::temp_dir().join(format!("flume-lease-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let path = folder.join("printed/start.lease");
        let reading = {
            let path = path.clone();
            std::thread::spawn(move || {
                let mut seen: Vec<serde_json::Value> = vec![];
                let deadline = Instant::now() + Duration::from_secs(10);
                while Instant::now() < deadline {
                    if let Some(lease) = fs::read_to_string(&path)
                        .ok()
                        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
                    {
                        let ended = lease.get("ended").is_some();
                        if seen.last() != Some(&lease) {
                            seen.push(lease);
                        }
                        if ended {
                            break;
                        }
                    }
                    std::thread::sleep(Duration::from_millis(5));
                }
                seen
            })
        };
        let code = hold_lease(
            &path,
            Command::new("/bin/sleep").arg("0.25"),
            Duration::from_millis(50),
            60,
        )
        .expect("the lease held");
        assert_eq!(code, 0);
        let seen = reading.join().expect("the leases read");
        let renewals: Vec<u64> = seen
            .iter()
            .filter_map(|lease| lease.get("renewals").and_then(serde_json::Value::as_u64))
            .collect();
        assert!(renewals.len() >= 4, "the renewals read: {seen:?}");
        assert!(
            renewals.windows(2).all(|pair| pair[0] < pair[1]),
            "each renewal moves: {renewals:?}"
        );
        assert!(
            seen.iter()
                .filter(|lease| lease.get("until").is_some())
                .all(|lease| lease["until"].as_u64() == lease["renewed"].as_u64().map(|at| at + 60)),
            "each lasting sixty seconds: {seen:?}"
        );
        assert_eq!(
            seen.last(),
            Some(&serde_json::json!({"ended": 0})),
            "its end after the last renewal"
        );
        let _ = fs::remove_dir_all(folder);
    }

    #[test]
    fn a_lease_whose_command_cannot_run_ends_at_once() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("printed/start.lease");
        let held = hold_lease(
            &path,
            &mut Command::new(folder.path().join("no such program")),
            Duration::from_millis(50),
            60,
        );
        assert!(held.is_err(), "{held:?}");
        assert_eq!(
            lease_read(&path, now()),
            Heard::Exited {
                exit: Exit::Code { code: 127 }
            },
            "ended with a shell's 127, not left to lapse"
        );
    }
}
