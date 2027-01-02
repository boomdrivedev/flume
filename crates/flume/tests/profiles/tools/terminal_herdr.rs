//! The terminal profile over herdr against the pinned herdr, on a server
//! each test starts headless on a scratch socket with a scratch home and a
//! shell that reads no startup file of the host's, so no herdr session of
//! the host's is touched, no `HERDR_*` of the caller's reaches it, and no
//! agent program of the host's is on a pane's `PATH`. The agent is a
//! stand-in: a shell script named `claude`, which herdr's agent start runs
//! by that kind, which reports its own state to herdr, keeps what it
//! received, clears its input on ctrl+c as an agent does, and, as its
//! environment asks, shows the folder-trust question, a warning, or a
//! dialog a person answers, first.
//!
//! The terminal seam's scenarios run against the profile; then the
//! folder-trust question answered, the bypass warning held, a program that
//! never comes up, a pane found by name after a move, the environment from
//! the pane, the program the settings name or the one its nix wrapper runs
//! in its place, a name taken, the last place on a base, two bases, a
//! person's pane, titles that follow the stage, a conversation beside a
//! named pane, a launch from a herdr pane, herdr's readings, a prompt left
//! typed, a pane herdr could not bring back, long instructions to a shell
//! not yet at its prompt, a start the terminal cannot yet take, a shell
//! never at its prompt, a herdr call that never answers, a quiet pane not
//! ended, a finished turn nobody looked at, a launch and a retry each
//! sending its agent's prompt with no settle, a dialog that holds a start
//! waiting on a person, and an agent that began after its start was read
//! never begun, which a retry leaves be; a nix-wrapped Claude Code started
//! from the agent profile, instructions of many lines that herdr refuses as
//! an argument started from the agent profile by a file, a role run's pane
//! reached by its address after a move, and a recipient on another server
//! reached through its own socket; what flume's herdr plugin's startup
//! writes herdr's configuration lacks, given by status while its server
//! runs; the pane's row following its place's line at a settle; and flume
//! unattended by the host's watch alone, whatever the plugin's state, no
//! herdr command run to decide it. Under a scratch home of herdr's named
//! sessions: two streams' sessions, drives of any name, a session herdr refuses, a place
//! tidied in two sessions, and attach: a stream's session started for a
//! window's command, a client that command runs, the own session by its name or refused by its socket,
//! a session herdr refuses, and herdr's app refused; and runs: a session not
//! listed left so, a running session and the own session, a herdr that does
//! not answer within the bound, and an own server held by its socket; and
//! agents_in: a standing agent found by its name and reached, a session
//! that does not run, an agent with no name, the agent gone, and a herdr
//! that refuses or does not answer.

use crate::common::system_startup::{self, Stood};
use crate::common::*;
use flume::host::config::HostConfig;
use flume::host::RealHost;
use flume::profiles::agent::claude::trust_forms;
use flume::profiles::store::state_dir::StateDir;
use flume::profiles::terminal::common::{addressed, quoted, Addressed};
use flume::profiles::terminal::herdr::{
    caller, herdr_name, Herdr, Pane, Server, NAME, SESSION, SESSION_HOME, START_TIMEOUT,
};
use flume_conformance::engine::world::{kind, stage, World};
use flume_conformance::scenario::pass_all_side_by_side;
use flume_conformance::seams::terminal::{self, TerminalHarness};
use flume_core::{Answer, Engine, Retry};
use flume_fakes::{FakeChange, FakeTerminalRecords};
use flume_seams::*;
use serde_json::Value;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::Shutdown;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The stand-in agent, run as `claude`: herdr takes it for a Claude Code
/// agent by its kind, and it reports its state to herdr with the pane's
/// own `HERDR_*` left out, as herdr's reading of the screen would give
/// it, so herdr lists no agent once it exits.
/// Once up, it reads ctrl+c as a key, as Claude Code does, clearing what
/// the line held before it, never as a signal the shell would take while
/// it reads the line that follows.
const STAND_IN: &str = r#"#!/bin/sh
log="$STAND_IN_LOG/$HERDR_PANE_ID"
mkdir -p "$log"
printf '%s' "$$" > "$log/pid"
printf '%s\0' "$@" > "$log/argv"
printf '%s\n' "$0" > "$log/program"
printf '%s\n' "$PATH" > "$log/path"
if [ -n "$STAND_IN_VALUE" ]; then printf '%s\n' "$STAND_IN_VALUE" > "$log/env"; fi
pane="$HERDR_PANE_ID"
report() {
  env -u HERDR_PANE_ID -u HERDR_TAB_ID -u HERDR_WORKSPACE_ID -u HERDR_ENV \
    "$HERDR_BIN_PATH" pane report-agent "$pane" --source flume-test --agent claude --state "$1" >/dev/null 2>&1
}
trap 'echo cleared >> "$log/events"' INT
if [ -n "$STAND_IN_TRUST" ]; then
  # Claude Code's folder-trust dialog: "No, exit" first and in focus, the
  # focus moved by the arrow keys and confirmed by enter, one key at a
  # time. STAND_IN_TRUST=late tells herdr it is held at a question and
  # draws the choices only a while later; =ready tells herdr it is ready
  # and draws the dialog a while later, =after only once open has
  # returned; =unseen draws the dialog in a process herdr reads as no
  # agent, so it answers neither ready nor held; =silent draws the dialog and
  # tells herdr nothing, as a dialog herdr does not know.
  focus=no
  # STAND_IN_FORM names the form, the folder's of 2.1.322 where it is
  # unset; the others name STAND_IN_REPOSITORY and the folder it runs in, in
  # rows of 40 led by a bar, as 2.1.355 wraps a path. STAND_IN_NO is the
  # refusing choice's words.
  title='Accessing workspace:' yes='Yes, I trust this folder' no=${STAND_IN_NO:-No, exit}
  case $STAND_IN_FORM in
    repository) title='Trust this repository?' yes='Yes, I trust this repository' ;;
    home) title='Trust this repository and your home folder?' yes='Yes, I trust this repository and my home folder' ;;
    worktrees) title='Trust every worktree listed in this folder, now or later?' yes='Yes, trust every listed worktree' ;;
    unknown) title='May it start?' yes='Yes, go on' ;;
  esac
  mark=$(printf '\342\235\257') bar=$(printf '\342\224\202')
  draw() {
    printf '\033[2J\033[H %s\n\n' "$title"
    if [ -z "$STAND_IN_FORM" ]; then
      printf ' %s\n' "$PWD"
    else
      printf '%s\nOpened from %s\n' "$STAND_IN_REPOSITORY" "$PWD" | fold -w 40 | sed "s/^/ $bar /"
    fi
    printf '\n Files here can run code\n\n'
    if [ "$focus" = no ]; then
      printf ' %s %s\n   %s\n' "$mark" "$no" "$yes"
    else
      printf '   %s\n %s %s\n' "$no" "$mark" "$yes"
    fi
  }
  case $STAND_IN_TRUST in
    late) printf '\033[2J\033[H Accessing workspace:\n'; report blocked; sleep 1; draw ;;
    ready) report idle; sleep 1; draw ;;
    after) report idle; sleep 12; draw ;;
    silent) draw ;;
    unseen) draw; exec sleep 600 ;;
    *) draw; report blocked ;;
  esac
  stty -icanon -echo min 1 2>/dev/null
  esc=$(printf '\033')
  while :; do
    key=$(dd bs=1 count=1 2>/dev/null)
    case $key in
      "$esc")
        case $(dd bs=1 count=2 2>/dev/null) in
          '[B'|OB) focus=yes ;;
          '[A'|OA) focus=no ;;
        esac
        draw ;;
      '')
        if [ "$focus" = yes ]; then printf '\033[2J\033[H'; echo trusted >> "$log/events"; break; fi
        echo refused >> "$log/events"; exit 1 ;;
    esac
  done
  stty icanon echo 2>/dev/null
fi
if [ -n "$STAND_IN_WARNING" ]; then
  printf '%s\n' "$STAND_IN_WARNING"
  report blocked
  while :; do sleep 1; done
fi
if [ -n "$STAND_IN_DIALOG" ]; then
  # A dialog of the program's own before it starts, as Claude Code's for a
  # repository's MCP servers, which a person answers with enter. It tells
  # herdr it is held at a question, or, with STAND_IN_DIALOG_SEEN=no, that
  # it is ready, as a dialog herdr does not know.
  printf '\033[2J\033[H%s\n' "$STAND_IN_DIALOG"
  if [ "$STAND_IN_DIALOG_SEEN" = no ]; then report idle; else report blocked; fi
  stty -icanon -echo min 1 2>/dev/null
  while :; do
    key=$(dd bs=1 count=1 2>/dev/null)
    if [ -z "$key" ]; then printf '\033[2J\033[H'; echo answered >> "$log/events"; break; fi
  done
  stty icanon echo 2>/dev/null
fi
: > "$log/started"
report idle
if [ -n "$STAND_IN_CAT" ]; then
  # Once the test says go, after open has read the program, a pane
  # running `cat` in raw mode, so every key a relay types reaches it as
  # bytes, a ctrl+c or a ctrl+d among them, and none ends it.
  while [ ! -e "$log/go" ]; do sleep 0.1; done
  stty raw -echo 2>/dev/null
  exec cat > "$log/cat"
fi
ctrl_c=$(printf '\003')
stty -isig 2>/dev/null
while :; do
  IFS= read -r line
  case $? in
    0)
      while :; do
        case $line in
          *"$ctrl_c"*) echo cleared >> "$log/events"; line=${line#*"$ctrl_c"} ;;
          *) break ;;
        esac
      done
      printf '%s\n' "$line" >> "$log/got"
      if [ -n "$STAND_IN_WORKS" ]; then report working; fi ;;
    1) exit 0 ;;
  esac
done
"#;

/// The tight bound the tests give herdr's calls: herdr answers a local
/// call in milliseconds, and a frozen server is read within it.
const BOUND: Duration = Duration::from_secs(5);

/// herdr's shortest bound on an agent's start, for a program that never
/// comes up.
const SHORT_START: Duration = Duration::from_millis(3001);

/// The bound on an agent's start the seam's scenarios give herdr: room
/// for the stand-in on a loaded host, short for a program never up.
const HARNESS_START: Duration = Duration::from_secs(20);

/// How long the profile gives a still screen for the program to draw:
/// none, as the stand-in draws whatever it draws before it tells herdr
/// it is ready, and herdr answers a start only after its settle delay.
const STAND_IN_DRAW: Duration = Duration::ZERO;

/// How long the profile reads the screen for the folder-trust question
/// at most: room for the stand-in's question drawn a second after it
/// tells herdr it is held at it, on a loaded host.
const STAND_IN_SETTLE: Duration = Duration::from_secs(4);

/// How many short links this run has made, which names the next.
static LINKS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// A folder short enough for a link whose socket path fits a socket's
/// limit: the temporary folder, which a sandboxed run may write and which
/// sluice keeps short, or `/tmp` where the temporary folder is long.
fn short_folder() -> PathBuf {
    let temporary = std::env::temp_dir();
    if temporary.as_os_str().len() <= 80 {
        temporary
    } else {
        PathBuf::from("/tmp")
    }
}

/// A herdr server of the test's own, headless on a scratch socket.
struct TestServer {
    scratch: Scratch,
    socket: PathBuf,
    /// A short link to the scratch, where its path is too long for a
    /// socket's.
    link: Option<PathBuf>,
    child: Option<Child>,
    /// The system startup files of the test's own its server and panes
    /// run under, if any.
    stood: Option<Stood>,
    /// The server's `SHELL`.
    shell: PathBuf,
    /// The herdr configuration the server reads, where not its home's.
    config: Option<PathBuf>,
    /// What the profiles on the server keep, one store for them all.
    records: Arc<FakeTerminalRecords>,
    /// What the profiles over a session of the test's own keep.
    records_own: Arc<FakeTerminalRecords>,
}

/// What the set's herdr configuration holds of a pane's shell on every
/// host: herdr's login mode, in which a pane runs the program its own
/// `SHELL` names, flume's pane shell, and not the server's `SHELL`.
const SET_HERDR_CONFIG: &str = "[terminal]\nshell_mode = \"login\"\n";

/// herdr's non-login mode, its default on Linux: a pane runs the
/// server's own `SHELL`, and the pane's `SHELL` is only a variable.
const NON_LOGIN_HERDR_CONFIG: &str = "[terminal]\nshell_mode = \"non_login\"\n";

/// A server's login shell, and the text of the system startup files its
/// panes run under, given the server's scratch.
type SystemStartup<'a> = (&'a Path, &'a dyn Fn(&Scratch) -> String);

/// What a test's server runs its panes' shells under.
enum Under<'a> {
    /// The set's herdr configuration, herdr's login mode, in which a pane
    /// runs flume's pane shell on every host, the server's `SHELL` the
    /// scratch's shell that reads no startup file.
    Set,
    /// The system startup files of the test's own, and its login shell,
    /// in the set's herdr configuration.
    SystemStartup(SystemStartup<'a>),
    /// The herdr configuration `config`, none for herdr's default, the
    /// server's `SHELL` the scratch's `login`, a login shell that sets
    /// `PATH` again with another `claude` first and then runs the pane's
    /// own shell.
    LoginShell(Option<&'a str>),
    /// The herdr configuration `config`, the server's `SHELL` the
    /// scratch's `asking`: a shell that asks a question as it starts and
    /// takes one key, which it writes to the scratch's `took`, as zsh's
    /// new-user menu does for a member with no startup files, and then
    /// runs an interactive `/bin/sh`.
    Asking(&'a str),
}

/// The pinned herdr, by its own path, whose folder holds nothing else.
fn herdr_program() -> PathBuf {
    let path = std::env::var("PATH").unwrap_or_default();
    path.split(':')
        .map(|dir| Path::new(dir).join("herdr"))
        .find(|candidate| candidate.is_file())
        .and_then(|found| found.canonicalize().ok())
        .expect("the pinned herdr on PATH")
}

/// bash, by its own path, as a nix wrapper's script names it.
fn bash_program() -> PathBuf {
    let path = std::env::var("PATH").unwrap_or_default();
    path.split(':')
        .map(|dir| Path::new(dir).join("bash"))
        .find(|candidate| candidate.is_file())
        .and_then(|found| found.canonicalize().ok())
        .expect("bash on PATH")
}

impl TestServer {
    fn start(label: &str) -> TestServer {
        TestServer::made(label, Under::Set).expect("a server")
    }

    /// A server whose `SHELL` is a login shell that sets `PATH` again,
    /// with another `claude` first, and then runs the pane's own shell,
    /// under the herdr configuration `config`, none for herdr's default:
    /// in herdr's login mode a pane runs the program its own `SHELL`
    /// names, and outside it the server's `SHELL`, so in either a shell
    /// that sets `PATH` again may run before flume's pane shell.
    fn under_login_shell(label: &str, config: Option<&str>) -> TestServer {
        TestServer::made(label, Under::LoginShell(config)).expect("a server")
    }

    /// A server whose `SHELL` asks a question as it starts and takes one
    /// key, under the herdr configuration `config`.
    fn asking(label: &str, config: &str) -> TestServer {
        TestServer::made(label, Under::Asking(config)).expect("a server")
    }

    /// A server whose `SHELL` is the login shell `shell`, as a host's
    /// server started with the host user's environment has, under the
    /// herdr configuration the set writes on every host, its panes'
    /// shells started in herdr's login mode, so a pane runs the program
    /// its own `SHELL` names; it and its panes under system startup files
    /// of the test's own, the scratch's `startup`, whose text `startup`
    /// gives; none where this host cannot stand them.
    fn under_system_startup(
        label: &str,
        shell: &Path,
        startup: &dyn Fn(&Scratch) -> String,
    ) -> Option<TestServer> {
        TestServer::made(label, Under::SystemStartup((shell, startup)))
    }

    fn made(label: &str, under: Under<'_>) -> Option<TestServer> {
        let scratch = Scratch::new(label);
        for dir in ["home", "bin", "other", "zdot", "log", "state"] {
            fs::create_dir_all(scratch.path(dir)).expect("a scratch directory");
        }
        let executable = |path: PathBuf, text: &str| {
            fs::write(&path, text).expect("a script written");
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755))
                .expect("the script made executable");
        };
        executable(scratch.path("bin/claude"), STAND_IN);
        executable(scratch.path("other/claude"), STAND_IN);
        // A shell that reads no startup file of the host's, so the pane's
        // `PATH` is the one flume sets.
        executable(scratch.path("bin/shell"), "#!/bin/sh\nexec /bin/sh -i\n");
        // A login shell whose profile sets `PATH` again, another `claude`
        // first, and then runs the pane's own shell, or, for a pane of
        // the server's own, an interactive `/bin/sh`.
        let login = scratch.path("bin/login");
        executable(
            login.clone(),
            &format!(
                "#!/bin/sh\nPATH={}:/usr/bin:/bin\nexport PATH\n\
                 case $SHELL in ''|{}) exec /bin/sh -i ;; esac\nexec \"$SHELL\"\n",
                scratch.path("other").display(),
                quoted(&login.to_string_lossy())
            ),
        );
        // A shell that asks a question as it starts and takes one key by
        // its own `read`, so the pane's foreground holds the shell alone,
        // as zsh's new-user menu reads its key.
        executable(
            scratch.path("bin/asking"),
            &format!(
                "#!{}\nprintf 'This is a first start. Type one of the keys in parentheses: (q) quit, (0) write a startup file: '\n\
                 IFS= read -rsn1 key\nprintf '%s' \"$key\" > {}\nprintf '\\n'\nexec /bin/sh -i\n",
                bash_program().display(),
                quoted(&scratch.path("took").to_string_lossy())
            ),
        );
        // Startup files of each shell that put another `claude` first.
        let first = format!(
            "PATH={}:$PATH\nexport PATH\n",
            scratch.path("other").display()
        );
        executable(scratch.path("bin/rc"), &first);
        for file in [".zshenv", ".zshrc", ".zprofile", ".bashrc", ".profile"] {
            fs::write(scratch.path("zdot").join(file), &first).expect("a startup file");
        }
        // A program the settings name that runs another in its place.
        executable(
            scratch.path("bin/wrapper"),
            &format!(
                "#!/bin/sh\nexec {} \"$@\"\n",
                scratch.path("other/claude").display()
            ),
        );
        // A program the settings name that nix wrapped as nixpkgs'
        // claude-code is on Linux: makeWrapper's script, by bash, that
        // leads `PATH` and execs the program beside it under its own
        // name.
        fs::create_dir_all(scratch.path("wrapped")).expect("a scratch directory");
        executable(scratch.path("wrapped/.claude-wrapped"), STAND_IN);
        executable(
            scratch.path("wrapped/claude"),
            &format!(
                "#! {} -e\nexport DISABLE_AUTOUPDATER='1'\n\
                 PATH=${{PATH:+':'$PATH':'}}\nPATH=${{PATH/':''/usr/bin'':'/':'}}\n\
                 PATH='/usr/bin'$PATH\nPATH=${{PATH#':'}}\nPATH=${{PATH%':'}}\nexport PATH\n\
                 exec -a \"$0\" \"{}\"  \"$@\" \n",
                bash_program().display(),
                scratch.path("wrapped/.claude-wrapped").display()
            ),
        );
        let (socket, link) = if scratch.root.as_os_str().len() > 90 {
            let link = short_folder().join(format!(
                "h{}-{}",
                std::process::id(),
                LINKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            ));
            let _ = fs::remove_file(&link);
            std::os::unix::fs::symlink(&scratch.root, &link).unwrap_or_else(|error| {
                panic!(
                    "the server's socket needs a short link, its scratch {} being {} bytes, \
                     and {} cannot be made: {error}",
                    scratch.root.display(),
                    scratch.root.as_os_str().len(),
                    link.display()
                )
            });
            (link.join("s"), Some(link))
        } else {
            (scratch.path("s"), None)
        };
        let configured = |text: &str| {
            let config = scratch.path("herdr-config.toml");
            fs::write(&config, text).expect("herdr's configuration");
            config
        };
        let (stood, shell, config) = match under {
            Under::SystemStartup((shell, text)) => {
                let file = scratch.path("startup");
                fs::write(&file, text(&scratch)).expect("the system's startup file");
                let config = configured(SET_HERDR_CONFIG);
                (Some(Stood::new(&file)?), shell.to_path_buf(), Some(config))
            }
            Under::LoginShell(config) => (None, login, config.map(configured)),
            Under::Asking(config) => (None, scratch.path("bin/asking"), Some(configured(config))),
            Under::Set => (
                None,
                scratch.path("bin/shell"),
                Some(configured(SET_HERDR_CONFIG)),
            ),
        };
        let mut server = TestServer {
            scratch,
            socket,
            link,
            child: None,
            stood,
            shell,
            config,
            records: Arc::default(),
            records_own: Arc::default(),
        };
        server.run();
        // The operator's own workspace holds the focus, as on a host
        // where someone works, so no pane of flume's is looked at.
        server.herdr(&["workspace", "create", "--label", "home", "--focus"]);
        Some(server)
    }

    /// Starts the server, or starts it again on the same socket and home,
    /// with no folder on its `PATH` but herdr's own and the system's, under
    /// the test's system startup files where it has them.
    fn run(&mut self) {
        let program = herdr_program();
        let path = format!(
            "{}:/usr/bin:/bin",
            program.parent().expect("herdr's folder").display()
        );
        let mut command = match &self.stood {
            Some(stood) => stood.command(&program),
            None => Command::new(&program),
        };
        command.arg("server").env_clear();
        if let Some(config) = &self.config {
            command.env("HERDR_CONFIG_PATH", config);
        }
        // In a process group of its own, as the profile starts a session's
        // server, so a signal herdr sends its own group never reaches the
        // test.
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        let child = command
            .env("PATH", path)
            .env("HOME", self.scratch.path("home"))
            .env("SHELL", &self.shell)
            .env("TERM", "xterm-256color")
            // A shell that reads its input as UTF-8, as a host user's does.
            .env("LANG", "en_US.UTF-8")
            .env("HERDR_SOCKET_PATH", &self.socket)
            .current_dir(self.scratch.path("home"))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("herdr's server starts");
        self.child = Some(child);
        let deadline = Instant::now() + Duration::from_secs(20);
        while self.try_herdr(&["workspace", "list"]).is_err() {
            assert!(Instant::now() < deadline, "herdr's server did not answer");
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    /// Stops the server through its socket, its panes with it.
    fn stop(&mut self) {
        let _ = self.try_herdr(&["server", "stop"]);
        if let Some(mut child) = self.child.take() {
            let deadline = Instant::now() + Duration::from_secs(10);
            while child.try_wait().ok().flatten().is_none() && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(100));
            }
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    /// The server stops answering, as a server that hangs does.
    fn freeze(&self) {
        self.signal(libc::SIGSTOP);
    }

    fn thaw(&self) {
        self.signal(libc::SIGCONT);
    }

    fn signal(&self, signal: libc::c_int) {
        if let Some(child) = &self.child {
            // SAFETY: a signal to the server process this test started.
            unsafe { libc::kill(child.id() as libc::pid_t, signal) };
        }
    }

    /// herdr's result for a call of the test's own, or its words.
    fn try_herdr(&self, args: &[&str]) -> Result<Value, String> {
        self.try_herdr_on(&self.socket, args)
    }

    /// herdr's result for a call of the test's own on the server at
    /// `socket`, or its words.
    fn try_herdr_on(&self, socket: &Path, args: &[&str]) -> Result<Value, String> {
        let mut command = Command::new("herdr");
        command.args(args);
        for (name, _) in std::env::vars_os() {
            if name.to_string_lossy().starts_with("HERDR_") {
                command.env_remove(name);
            }
        }
        let output = command
            .env("HERDR_SOCKET_PATH", socket)
            .env("HOME", self.scratch.path("home"))
            .stdin(Stdio::null())
            .output()
            .map_err(|error| error.to_string())?;
        let text = String::from_utf8_lossy(&output.stdout).into_owned();
        match serde_json::from_str::<Value>(text.trim()) {
            Ok(answer) if answer.get("result").is_some() => Ok(answer["result"].clone()),
            _ if output.status.success() => Ok(Value::String(text)),
            _ => Err(format!("{text}{}", String::from_utf8_lossy(&output.stderr))),
        }
    }

    fn herdr(&self, args: &[&str]) -> Value {
        self.herdr_on(&self.socket, args)
    }

    fn herdr_on(&self, socket: &Path, args: &[&str]) -> Value {
        self.try_herdr_on(socket, args)
            .unwrap_or_else(|words| panic!("herdr {}: {words}", args.join(" ")))
    }

    /// The profile on this server, the host user's login environment a
    /// scratch home and `/bin/sh`.
    fn profile(&self) -> Herdr {
        self.profile_with_login(&[("SHELL", "/bin/sh")])
    }

    /// The profile on this server, the host user's login environment
    /// `variables` over a scratch home and a UTF-8 locale.
    fn profile_with_login(&self, variables: &[(&str, &str)]) -> Herdr {
        let mut login = vec![
            (
                "HOME".to_string(),
                self.scratch.path("home").to_string_lossy().into_owned(),
            ),
            ("LANG".to_string(), "en_US.UTF-8".to_string()),
        ];
        login.extend(
            variables
                .iter()
                .map(|(name, value)| (name.to_string(), value.to_string())),
        );
        Herdr::new(
            Server::Socket(self.socket.clone()),
            self.scratch.path("herdr"),
            self.records.clone(),
        )
        .with_bound(BOUND)
        .with_login(&login)
        .with_trust_reading(STAND_IN_DRAW, STAND_IN_SETTLE)
    }

    /// The pane that `session` names, its socket as the profile's records
    /// keep it.
    fn pane_shown(&self, session: &str) -> Pane {
        match addressed(&*self.records, "herdr", session) {
            Ok(Addressed::At { id, socket }) => Pane { id, socket },
            other => panic!("{session} names no pane: {other:?}"),
        }
    }

    /// The place `short` of the scratch repository on `base`.
    fn place_on(&self, short: &str, base: &str) -> PlaceRef {
        let location = self.scratch.path(&format!("repository/places/{short}"));
        fs::create_dir_all(&location).expect("the place's directory");
        PlaceRef {
            repository: self.scratch.path("repository").to_string_lossy().into(),
            location: location.to_string_lossy().into(),
            branch: format!("fix/{short}"),
            base: base.into(),
            drive: "local".into(),
        }
    }

    fn place(&self, short: &str) -> PlaceRef {
        self.place_on(short, "main")
    }

    fn folder(&self) -> String {
        self.scratch.path("state/fix--one").to_string_lossy().into()
    }

    /// The stand-in's command, with `env` over its own and a `PATH` that
    /// holds no agent program of the host's.
    fn command(&self, env: &[(&str, &str)]) -> AgentCommand {
        let mut variables: BTreeMap<String, String> = BTreeMap::from([
            (
                "STAND_IN_LOG".to_string(),
                self.scratch.path("log").to_string_lossy().into_owned(),
            ),
            ("PATH".to_string(), "/usr/bin:/bin".to_string()),
        ]);
        variables.extend(
            env.iter()
                .map(|(name, value)| (name.to_string(), value.to_string())),
        );
        AgentCommand {
            session: Default::default(),
            unwritten: None,
            program: self.scratch.path("bin/claude").to_string_lossy().into(),
            args: vec![],
            env: variables,
            prompt_args: vec![],
            folder_trust: Some(FolderTrust {
                forms: trust_forms(),
                folders: ["repository/places/fix--one", "repository"]
                    .map(|folder| self.scratch.path(folder).to_string_lossy().into_owned())
                    .to_vec(),
                focus: "\u{276f}".into(),
                next: "down".into(),
                confirm: "enter".into(),
            }),
            kind: Some("claude".into()),
            files: BTreeMap::new(),
            launcher: vec![],
            hold: vec![],
        }
    }

    /// What the stand-in that started in `pane` keeps under `name`, line
    /// by line.
    fn kept(&self, pane: &str, name: &str) -> Vec<String> {
        fs::read_to_string(self.scratch.path("log").join(pane).join(name))
            .map(|text| text.lines().map(str::to_string).collect())
            .unwrap_or_default()
    }

    /// What the stand-in that started in `pane` keeps under `name`, line
    /// by line: on this server's own, or on a session's, whose stand-ins
    /// keep their logs under its socket's digest, since two servers give
    /// panes the same ids.
    fn kept_at(&self, pane: &Pane, name: &str) -> Vec<String> {
        if pane.socket == self.socket {
            return self.kept(&pane.id, name);
        }
        let log = self.session_log(&pane.socket).join(&pane.id).join(name);
        fs::read_to_string(log)
            .map(|text| text.lines().map(str::to_string).collect())
            .unwrap_or_default()
    }

    /// Where the stand-ins on the session's server at `socket` keep their
    /// logs.
    fn session_log(&self, socket: &Path) -> PathBuf {
        self.scratch
            .path("log")
            .join(digest(&socket.to_string_lossy()))
    }

    /// Waits up to ten seconds for `condition`.
    fn within(&self, what: &str, condition: impl Fn() -> bool) {
        let deadline = Instant::now() + Duration::from_secs(10);
        while !condition() {
            assert!(Instant::now() < deadline, "{what}");
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    /// herdr's agent status for the pane.
    fn status(&self, pane: &Pane) -> Option<String> {
        self.herdr(&["pane", "get", &pane.id])["pane"]["agent_status"]
            .as_str()
            .map(str::to_string)
    }

    /// The stand-in reports `state` to herdr, as its hooks would.
    fn report(&self, pane: &Pane, state: &str) {
        self.herdr(&[
            "pane",
            "report-agent",
            &pane.id,
            "--source",
            "flume-test",
            "--agent",
            "claude",
            "--state",
            state,
        ]);
    }

    /// The labels of the workspaces herdr lists.
    fn workspaces(&self) -> Vec<String> {
        self.herdr(&["workspace", "list"])["workspaces"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|workspace| workspace["label"].as_str().map(str::to_string))
            .collect()
    }

    /// The labels of the tabs herdr lists.
    fn tabs(&self) -> Vec<String> {
        self.herdr(&["tab", "list"])["tabs"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|tab| tab["label"].as_str().map(str::to_string))
            .collect()
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        self.thaw();
        self.stop();
        if let Some(link) = &self.link {
            let _ = fs::remove_file(link);
        }
    }
}

fn identity(start: u32) -> Identity {
    identity_of("fix--one", start)
}

fn identity_of(place: &str, start: u32) -> Identity {
    Identity {
        repository: "0123456789ab".into(),
        place: place.into(),
        stage: "code".into(),
        start,
        resume: 0,
    }
}

/// An agent opened in `place` under `who` and waiting, and its pane.
fn opened_in(
    server: &TestServer,
    profile: &Herdr,
    place: &PlaceRef,
    who: &Identity,
    command: &AgentCommand,
) -> Pane {
    opened_at(server, profile, place, who, command, &OpenIn::Own)
}

/// An agent opened in `place` under `who` where `at` says, and waiting,
/// and its pane.
fn opened_at(
    server: &TestServer,
    profile: &Herdr,
    place: &PlaceRef,
    who: &Identity,
    command: &AgentCommand,
    at: &OpenIn,
) -> Pane {
    let opened = profile.open(place, &server.folder(), command, who, at, None);
    assert!(
        matches!(opened, Opened::Opened { .. }),
        "open gave {opened:?}"
    );
    let pane = profile.pane(who).expect("the pane recorded");
    server.within("the stand-in did not come up waiting", || {
        profile.state(who) == AgentState::Waiting
    });
    pane
}

/// An agent opened under `identity` in the place `fix--one`, waiting.
fn opened(server: &TestServer, profile: &Herdr, who: &Identity, command: &AgentCommand) -> Pane {
    opened_in(server, profile, &server.place("fix--one"), who, command)
}

struct Harness {
    server: TestServer,
    seam: Herdr,
    /// The seam with herdr's shortest bound on a start, for a program
    /// that never comes up.
    never_up_seam: Herdr,
    caller: Pane,
    /// The pane each moved agent started in, by identity.
    moved: RefCell<BTreeMap<String, String>>,
    /// The home of the sessions attach starts and the standing agents
    /// stand in, the test's own.
    home: SessionHome,
}

impl Harness {
    fn new() -> Harness {
        let server = TestServer::start("herdr");
        let home = SessionHome::new(&["w"]);
        let caller = Pane {
            id: "w9:p9".into(),
            socket: server.socket.clone(),
        };
        let seam = server
            .profile()
            .with_start_timeout(HARNESS_START)
            .with_caller(Some(caller.clone()))
            .with_session_home(home.path())
            .with_plugin(Some(server.scratch.path("plugin")));
        Harness {
            server,
            never_up_seam: seam.clone().with_start_timeout(SHORT_START),
            seam,
            caller,
            moved: RefCell::default(),
            home,
        }
    }
}

impl TerminalHarness for Harness {
    type Seam = Herdr;

    /// The stand-in in the agent's pane ended by its process id.
    fn end_program(&self, identity: &Identity) {
        let started = self.started_in(identity);
        let pid = self
            .server
            .kept(&started, "pid")
            .first()
            .cloned()
            .expect("the stand-in's process id");
        end_stand_in(&pid);
    }

    fn seam(&self) -> &Herdr {
        &self.seam
    }

    fn shared(&self) -> Arc<dyn Terminal> {
        Arc::new(self.seam.clone())
    }

    fn place(&self) -> PlaceRef {
        self.server.place("fix--one")
    }

    fn folder(&self) -> String {
        self.server.folder()
    }

    fn command(&self) -> AgentCommand {
        self.server.command(&[])
    }

    fn sends(&self) -> bool {
        true
    }

    fn closes(&self) -> bool {
        true
    }

    fn stubborn(&self, _identity: &Identity) {
        self.server.freeze();
    }

    fn session(&self) -> Option<String> {
        Some(self.caller.address())
    }

    fn shows(&self) -> bool {
        true
    }

    fn leave_typed(&self, identity: &Identity, text: &str) {
        self.server
            .within("the stand-in did not come up waiting", || {
                self.seam.state(identity) == AgentState::Waiting
            });
        let pane = self.seam.pane(identity).expect("the pane recorded");
        self.server.herdr(&["pane", "send-text", &pane.id, text]);
    }

    fn submitted(&self, identity: &Identity) -> Vec<String> {
        let started = self.started_in(identity);
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let got = self.server.kept(&started, "got");
            if !got.is_empty() || Instant::now() >= deadline {
                return got;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    fn held(&self) -> Option<AgentCommand> {
        Some(
            self.server
                .command(&[("STAND_IN_WARNING", "WARNING: Bypass Permissions mode")]),
        )
    }

    fn never_up(&self) -> Option<AgentCommand> {
        let mut command = self.server.command(&[]);
        command.program = self
            .server
            .scratch
            .path("bin/missing")
            .to_string_lossy()
            .into();
        Some(command)
    }

    fn never_up_seam(&self) -> &Herdr {
        &self.never_up_seam
    }

    fn makes(&self) -> bool {
        true
    }

    fn person_pane(&self, place: &PlaceRef) {
        let (workspace, _) = self.seam.workspace(place).expect("the base's workspace");
        self.server.herdr(&[
            "tab",
            "create",
            "--workspace",
            &workspace,
            "--label",
            "mine",
            "--no-focus",
        ]);
    }

    fn move_pane(&self, identity: &Identity) {
        let pane = self.seam.pane(identity).expect("the pane recorded");
        self.moved
            .borrow_mut()
            .insert(identity.to_string(), pane.id.clone());
        self.server.herdr(&[
            "pane",
            "move",
            &pane.id,
            "--new-workspace",
            "--label",
            "moved",
            "--no-focus",
        ]);
    }

    fn shows_clues(&self) -> bool {
        true
    }

    /// A stand-in opened in a place of its own, as a person's or a
    /// caller's agent stands in a pane, by its pane on the server.
    fn recipient(&self) -> Option<String> {
        let who = identity_of("ops--caller", 1);
        let pane = opened_in(
            &self.server,
            &self.seam,
            &self.server.place("ops--caller"),
            &who,
            &self.server.command(&[]),
        );
        Some(pane.shown())
    }

    fn received(&self, session: &str, awaited: usize) -> Vec<String> {
        let pane = self.server.pane_shown(session);
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let got = self.server.kept_at(&pane, "got");
            if got.len() >= awaited || Instant::now() >= deadline {
                return got;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    fn no_session(&self) -> String {
        Pane {
            id: "w9:p99".into(),
            socket: self.server.socket.clone(),
        }
        .shown()
    }

    /// A stand-in in a pane of its own that herdr reads working, as a
    /// session that began a turn does.
    fn working_recipient(&self) -> Option<String> {
        let who = identity_of("ops--busy", 1);
        let pane = opened_in(
            &self.server,
            &self.seam,
            &self.server.place("ops--busy"),
            &who,
            &self.server.command(&[]),
        );
        self.server.report(&pane, "working");
        Some(pane.shown())
    }

    /// herdr 0.9.5 has no app of its own, and attaches a window's client
    /// alone.
    fn views(&self) -> Vec<View> {
        vec![View::Terminal]
    }

    /// The stream's session, named by one letter as the sessions' tests
    /// name theirs; the profile's own server is held by its socket, whose
    /// part herdr attaches by no name.
    fn parts(&self) -> Vec<Option<String>> {
        vec![Some("w".into())]
    }

    fn refuse_attach(&self, _view: View) -> bool {
        false
    }

    /// The stream's session `w`, which no server of the scratch home runs,
    /// and the profile's own part, held by a socket no session of the home
    /// lists.
    fn runs_parts(&self) -> Vec<(Option<String>, SessionRuns)> {
        vec![
            (
                Some("w".into()),
                SessionRuns::NotRunning { name: "w".into() },
            ),
            (
                None,
                SessionRuns::Unread {
                    reason: format!(
                        "herdr session list --json lists no session at {}",
                        self.server.socket.display()
                    ),
                },
            ),
        ]
    }

    /// The plugin's watch on this server, its lease renewed now, having
    /// written that herdr's configuration binds no key to the popup.
    /// What the plugin's startup on the test's server writes it lacks,
    /// in setup.json with the server's socket, which is present
    /// (no-terminal-settles-a-place).
    fn setup(&self) -> Vec<String> {
        let words = "herdr's configuration, /h/config.toml, binds no key to flume's places";
        let server = self.server.scratch.path("plugin/servers/1");
        fs::create_dir_all(&server).expect("the plugin's server state");
        fs::write(
            server.join("setup.json"),
            serde_json::json!({ "socket": self.server.socket, "lacking": [words] }).to_string(),
        )
        .expect("setup.json");
        vec![words.to_string()]
    }

    /// A stand-in started in the session `session` of the harness's own
    /// home by `herdr agent start <name>`, as a host's standing agent
    /// stands in its session.
    fn named_agent(&self, session: &str, name: &str) -> bool {
        standing(&self.server, &self.home, session, Some(name));
        true
    }

    /// herdr relays a pane's screen and a person's keys
    /// (a-relay-carries-a-persons-screen-and-keys-and-keeps-nothing).
    fn relays(&self) -> bool {
        true
    }
}

impl Harness {
    /// The pane the agent's stand-in started in, which names its log.
    fn started_in(&self, identity: &Identity) -> String {
        self.moved
            .borrow()
            .get(&identity.to_string())
            .cloned()
            .unwrap_or_else(|| self.seam.pane(identity).expect("the pane recorded").id)
    }
}

/// Ends the stand-in whose process id `pid` names, as its own exit would,
/// returning once the process is gone.
fn end_stand_in(pid: &str) {
    let pid: i32 = pid.trim().parse().expect("the stand-in's process id");
    // SAFETY: a signal to a process the test started, by its id.
    unsafe {
        libc::kill(pid, libc::SIGTERM);
    }
    let deadline = Instant::now() + Duration::from_secs(10);
    // SAFETY: signal 0 asks only whether the process stands.
    while unsafe { libc::kill(pid, 0) } == 0 && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// How many of the seam's scenarios run side by side, each on a
/// herdr server and in a scratch of its own.
const SIDE_BY_SIDE: usize = 5;

/// A scratch launcher at `bin/launcher`, as flume's own runs in the
/// program's place: it writes its process id to `log/launcher.pid` and its
/// arguments to `log/launcher.argv`, then execs what follows its `--`; and
/// a stand-in at `bin/amp` that reports itself to herdr as amp, writing
/// its process id to `log/amp.pid` each time it runs.
fn through_a_launcher(server: &TestServer) -> AgentCommand {
    through_a_launcher_with(server, &[])
}

/// As [`through_a_launcher`], with `env` over the stand-in's environment.
fn through_a_launcher_with(server: &TestServer, env: &[(&str, &str)]) -> AgentCommand {
    let log = server.scratch.path("log");
    let executable = |path: PathBuf, text: &str| {
        fs::write(&path, text).expect("a script written");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755))
            .expect("the script made executable");
    };
    executable(
        server.scratch.path("bin/launcher"),
        &format!(
            "#!/bin/sh\necho $$ > '{log}/launcher.pid'\nprintf '%s\\0' \"$@\" > '{log}/launcher.argv'\nwhile [ \"$1\" != -- ]; do shift; done\nshift\nexec \"$@\"\n",
            log = log.display()
        ),
    );
    executable(
        server.scratch.path("bin/amp"),
        &STAND_IN
            .replacen(
                "#!/bin/sh\n",
                &format!("#!/bin/sh\necho $$ > '{}/amp.pid'\n", log.display()),
                1,
            )
            .replace("--agent claude", "--agent amp"),
    );
    AgentCommand {
        program: server.scratch.path("bin/amp").to_string_lossy().into(),
        args: vec!["x".into(), "y".into()],
        kind: Some("amp".into()),
        folder_trust: None,
        launcher: vec![
            server.scratch.path("bin/launcher").to_string_lossy().into(),
            "ack".into(),
            "launched".into(),
            "--".into(),
        ],
        ..server.command(env)
    }
}

/// The process id the scratch `name`, the launcher or amp, last wrote.
fn pid_of(server: &TestServer, name: &str) -> Option<u32> {
    fs::read_to_string(server.scratch.path(&format!("log/{name}.pid")))
        .ok()?
        .trim()
        .parse()
        .ok()
}

/// An agent opened through the scratch launcher under `who`, waiting, and
/// its pane.
fn opened_through_a_launcher(server: &TestServer, profile: &Herdr, who: &Identity) -> Pane {
    opened(server, profile, who, &through_a_launcher(server))
}

/// The terminal-profiles spec's scenario "A program started through the
/// launcher": the kind's name linked to the launcher, which is given the
/// program's absolute path and its arguments and becomes the program in
/// its own process.
#[test]
fn herdr_runs_the_launcher_in_the_programs_place() {
    let server = TestServer::start("herdr-launcher");
    let profile = server.profile();
    let who = identity(1);
    let command = through_a_launcher(&server);
    let opened = profile.open(
        &server.place("fix--one"),
        &server.folder(),
        &command,
        &who,
        &OpenIn::Own,
        None,
    );
    assert!(
        matches!(opened, Opened::Opened { .. }),
        "open through the launcher gave {opened:?}"
    );
    let link = Path::new(&server.folder())
        .join("herdr")
        .join(flume::profiles::terminal::common::digest(&who.to_string()))
        .join("bin/amp");
    assert_eq!(
        fs::read_link(&link).expect("the kind's link"),
        server.scratch.path("bin/launcher"),
        "the kind's link"
    );
    let argv = fs::read_to_string(server.scratch.path("log/launcher.argv"))
        .expect("the launcher's arguments");
    let amp = server
        .scratch
        .path("bin/amp")
        .to_string_lossy()
        .into_owned();
    assert_eq!(
        argv.split('\0')
            .filter(|arg| !arg.is_empty())
            .collect::<Vec<_>>(),
        vec!["ack", "launched", "--", amp.as_str(), "x", "y"],
        "the launcher's arguments"
    );
    let launcher = pid_of(&server, "launcher").expect("the launcher's process");
    server.within("amp did not run", || pid_of(&server, "amp").is_some());
    assert_eq!(
        pid_of(&server, "amp"),
        Some(launcher),
        "amp runs in another process than the launcher's"
    );
    let pane = profile.pane(&who).expect("the pane recorded");
    assert_eq!(
        server.kept(&pane.id, "argv").join(""),
        "x\0y\0",
        "amp's arguments"
    );
    assert_eq!(profile.close(&who), Closed::Closed);
}

/// The terminal-profiles spec's scenarios "A program started in its
/// hold" and "A held program's PATH": the kind's name the pane's shell
/// runs linked to a scratch hold, which is given `/usr/bin/env`, the
/// program's `PATH`, the start's own link and the arguments, and becomes
/// the program in its own process; the first of the kind's name on the
/// program's `PATH` is the program, as for a start with no hold, so the
/// SessionStart hook that finds it there finds the program the start's
/// record names
/// (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
#[test]
fn herdr_starts_a_program_in_its_hold() {
    let server = TestServer::start("herdr-hold");
    let profile = server.profile();
    let who = identity(1);
    let log = server.scratch.path("log");
    let hold = server.scratch.path("bin/hold");
    fs::write(
        &hold,
        format!(
            "#!/bin/sh\necho $$ > '{log}/hold.pid'\nprintf '%s\\0' \"$@\" > '{log}/hold.argv'\nwhile [ \"$1\" != -- ]; do shift; done\nshift\nexec \"$@\"\n",
            log = log.display()
        ),
    )
    .expect("the hold written");
    fs::set_permissions(&hold, fs::Permissions::from_mode(0o755))
        .expect("the hold made executable");
    let command = AgentCommand {
        launcher: vec![],
        hold: vec![hold.to_string_lossy().into(), "--".into()],
        ..through_a_launcher(&server)
    };
    let opened = profile.open(
        &server.place("fix--one"),
        &server.folder(),
        &command,
        &who,
        &OpenIn::Own,
        None,
    );
    assert!(
        matches!(opened, Opened::Opened { .. }),
        "open in its hold gave {opened:?}"
    );
    let amp = server.scratch.path("bin/amp");
    let pane = profile.pane(&who).expect("the pane recorded");
    server.within("amp kept no PATH", || {
        !server.kept(&pane.id, "path").is_empty()
    });
    let path = server.kept(&pane.id, "path").join("");
    let first = path
        .split(':')
        .map(|folder| Path::new(folder).join("amp"))
        .find(|candidate| candidate.is_file())
        .and_then(|found| found.canonicalize().ok());
    assert_eq!(
        first,
        amp.canonicalize().ok(),
        "the first amp on the program's PATH {path}"
    );
    let start = Path::new(&server.folder())
        .join("herdr")
        .join(flume::profiles::terminal::common::digest(&who.to_string()));
    assert_eq!(
        fs::read_link(start.join("hold/amp")).expect("the hold's link"),
        hold,
        "the kind's link the pane's shell runs"
    );
    assert_eq!(
        fs::read_link(start.join("bin/amp")).expect("the start's link"),
        amp,
        "the kind's link on the program's PATH"
    );
    let argv =
        fs::read_to_string(server.scratch.path("log/hold.argv")).expect("the hold's arguments");
    let bin = start.join("bin");
    let agents_path = format!("PATH={}:/usr/bin:/bin", bin.display());
    let link = bin.join("amp").to_string_lossy().into_owned();
    assert_eq!(
        argv.split('\0')
            .filter(|arg| !arg.is_empty())
            .collect::<Vec<_>>(),
        vec![
            "--",
            "/usr/bin/env",
            agents_path.as_str(),
            link.as_str(),
            "x",
            "y"
        ],
        "the hold's arguments"
    );
    assert_eq!(
        path,
        format!("{}:/usr/bin:/bin", bin.display()),
        "amp's PATH"
    );
    let held = pid_of(&server, "hold").expect("the hold's process");
    server.within("amp did not run", || pid_of(&server, "amp").is_some());
    assert_eq!(
        pid_of(&server, "amp"),
        Some(held),
        "amp runs in another process than the hold's"
    );
    assert_eq!(
        server.kept(&pane.id, "argv").join(""),
        "x\0y\0",
        "amp's arguments"
    );
    assert_eq!(profile.close(&who), Closed::Closed);
}

/// The terminal-profiles spec's scenario "A turn seen": a stand-in
/// reported to herdr as amp, opened through a scratch launcher, that tells
/// herdr it works as soon as it reads a line.
#[test]
fn herdrs_watched_send_sees_the_turn() {
    let server = TestServer::start("herdr-turn-seen");
    let profile = server.profile();
    let who = identity(1);
    let command = through_a_launcher_with(&server, &[("STAND_IN_WORKS", "1")]);
    let pane = opened(&server, &profile, &who, &command);
    assert_eq!(
        profile.send_watching(&who, "go", Duration::from_secs(60)),
        SentWatching::Began,
        "the watched send of `go`"
    );
    server.within("the stand-in did not read `go`", || {
        server.kept(&pane.id, "got") == ["go"]
    });
    assert_eq!(profile.close(&who), Closed::Closed);
}

/// The terminal-profiles spec's scenario "No turn seen": a stand-in
/// reported to herdr as amp, opened through a scratch launcher, that reads
/// a line and tells herdr nothing.
#[test]
fn herdrs_watched_send_reads_no_turn() {
    let server = TestServer::start("herdr-turn-unseen");
    let profile = server.profile();
    let who = identity(1);
    let pane = opened_through_a_launcher(&server, &profile, &who);
    for text in ["go", "again"] {
        match profile.send_watching(&who, text, Duration::from_secs(60)) {
            SentWatching::NotSeen { why } => assert!(
                why.contains("agent_prompt_stalled"),
                "the turn not seen of `{text}` names {why}"
            ),
            other => panic!("the watched send of `{text}` gave {other:?}"),
        }
    }
    server.within("the stand-in did not read both", || {
        server.kept(&pane.id, "got") == ["go", "again"]
    });
    assert_eq!(
        server.kept(&pane.id, "events"),
        ["cleared", "cleared"],
        "the held input cleared before each sending"
    );
    assert_eq!(profile.close(&who), Closed::Closed);
}

/// The terminal-profiles spec's scenarios "The launcher's process, then
/// one started by hand" and "A pane that is gone".
#[test]
fn herdr_reads_the_process_its_program_runs_in() {
    let server = TestServer::start("herdr-process");
    let profile = server.profile();
    let who = identity(1);
    let pane = opened_through_a_launcher(&server, &profile, &who);
    let launcher = pid_of(&server, "launcher").expect("the launcher's process");
    assert_eq!(
        profile.program_process(&who),
        ProgramProcess::Runs { pid: launcher },
        "the process the launcher became"
    );
    // amp ends, and a person runs it again by its path in the same pane.
    server.herdr(&["pane", "send-keys", &pane.id, "ctrl+d"]);
    server.within("amp did not end", || {
        profile.program_process(&who) == ProgramProcess::Nothing
    });
    let amp = server
        .scratch
        .path("bin/amp")
        .to_string_lossy()
        .into_owned();
    server.herdr(&["pane", "run", &pane.id, &amp]);
    server.within("amp was not run again by hand", || {
        pid_of(&server, "amp").is_some_and(|pid| pid != launcher)
    });
    let by_hand = pid_of(&server, "amp").expect("amp's process");
    server.within("the process run by hand was not read", || {
        profile.program_process(&who) == ProgramProcess::Runs { pid: by_hand }
    });
    assert_ne!(by_hand, launcher, "amp ran again in the launcher's process");

    // A pane that is gone reads nothing running the program.
    server.herdr(&["pane", "close", &pane.id]);
    assert_eq!(
        profile.program_process(&who),
        ProgramProcess::Nothing,
        "the process of a gone pane"
    );
}

/// The terminal-profiles spec's scenario "omp's integration not
/// installed, then installed": under a scratch home, given over a login
/// environment whose home is another, the pinned herdr reports omp's
/// integration not installed and the profile refuses omp naming the
/// install; once `herdr integration install omp` runs there, with the
/// home's `.omp/agent/extensions` made, it starts omp.
#[test]
fn herdr_starts_omp_once_its_integration_is_installed() {
    let scratch = Scratch::new("herdr-integration");
    let home = scratch.path("home");
    let other = scratch.path("other");
    for dir in [&home, &other] {
        fs::create_dir_all(dir).expect("a scratch home");
    }
    let herdr = herdr_program();
    let profile = Herdr::new(
        Server::Socket(scratch.path("h.sock")),
        scratch.path("herdr"),
        Arc::new(FakeTerminalRecords::default()),
    )
    .with_program(&herdr)
    .with_login(&[("HOME".into(), other.display().to_string())]);
    let env = BTreeMap::from([("HOME".to_string(), home.display().to_string())]);
    let refused = profile
        .starts("omp", &env)
        .expect_err("omp started with its integration not installed");
    assert!(
        refused.contains("herdr integration install omp"),
        "{refused}"
    );
    fs::create_dir_all(home.join(".omp/agent/extensions")).expect("omp's extensions folder");
    let installed = Command::new(&herdr)
        .args(["integration", "install", "omp"])
        .env_clear()
        .env("HOME", &home)
        .output()
        .expect("herdr integration install runs");
    assert!(
        installed.status.success(),
        "{}",
        String::from_utf8_lossy(&installed.stderr)
    );
    assert_eq!(profile.starts("omp", &env), Ok(()));
    assert!(
        profile.starts("omp", &BTreeMap::new()).is_err(),
        "the login environment's home holds no integration"
    );
}

#[test]
fn the_herdr_profile_passes_the_terminal_scenarios() {
    pass_all_side_by_side(
        "terminal",
        &terminal::scenarios(),
        SIDE_BY_SIDE,
        Harness::new,
    );
}

#[test]
fn s39_the_folder_trust_question_is_answered_and_the_agent_comes_up() {
    let server = TestServer::start("herdr-trust");
    let profile = server.profile();
    let who = identity(1);
    let pane = opened(
        &server,
        &profile,
        &who,
        &server.command(&[("STAND_IN_TRUST", "1")]),
    );
    assert_eq!(
        server.kept(&pane.id, "events"),
        vec!["trusted".to_string()],
        "the stand-in read an answer to its question"
    );
    assert!(
        fs::metadata(server.scratch.path("log").join(&pane.id).join("started")).is_ok(),
        "the stand-in did not start once trusted"
    );
}

/// The folder-trust question drawn a while after herdr was told the
/// program is held at a question: the choices are waited for, read off
/// the screen and answered yes, never "No, exit"
/// (flume-answers-for-an-agent-only-whether-it-may-work-in-the-place).
#[test]
fn s39_a_folder_trust_question_drawn_late_is_answered_from_the_screen() {
    let server = TestServer::start("herdr-trust-late");
    let profile = server.profile();
    let who = identity(1);
    let pane = opened(
        &server,
        &profile,
        &who,
        &server.command(&[("STAND_IN_TRUST", "late")]),
    );
    assert_eq!(
        server.kept(&pane.id, "events"),
        vec!["trusted".to_string()],
        "the stand-in read yes to its question"
    );
}

/// The folder-trust question drawn a while after herdr read the program
/// ready: the screen is read until the program draws, and the question
/// answered yes (flume-answers-for-an-agent-only-whether-it-may-work-in-the-place).
#[test]
fn s39_a_folder_trust_question_drawn_after_herdr_reads_ready_is_answered() {
    let server = TestServer::start("herdr-trust-ready");
    let profile = server.profile();
    let who = identity(1);
    let pane = opened(
        &server,
        &profile,
        &who,
        &server.command(&[("STAND_IN_TRUST", "ready")]),
    );
    assert_eq!(
        server.kept(&pane.id, "events"),
        vec!["trusted".to_string()],
        "the stand-in read yes to its question"
    );
}

/// The folder-trust question drawn only once open has returned: a settle
/// of the start, which its agent has not said it started, answers it from
/// the screen (flume-answers-for-an-agent-only-whether-it-may-work-in-the-place).
#[test]
fn s39_a_folder_trust_question_drawn_after_the_open_is_answered_at_a_settle() {
    let server = TestServer::start("herdr-trust-after");
    let profile = server.profile();
    let who = identity(1);
    let opened = profile.open(
        &server.place("fix--one"),
        &server.folder(),
        &server.command(&[("STAND_IN_TRUST", "after")]),
        &who,
        &OpenIn::Own,
        None,
    );
    assert!(
        matches!(opened, Opened::Opened { .. }),
        "open gave {opened:?}"
    );
    assert_eq!(
        profile.answer_trust(&who),
        TrustAnswer::NotAsked,
        "a question not yet asked"
    );
    let pane = profile.pane(&who).expect("the pane recorded");
    let deadline = Instant::now() + Duration::from_secs(20);
    while profile.answer_trust(&who) != TrustAnswer::Answered {
        assert!(Instant::now() < deadline, "the question was never answered");
        std::thread::sleep(Duration::from_millis(500));
    }
    assert_eq!(
        server.kept(&pane.id, "events"),
        vec!["trusted".to_string()],
        "the stand-in read yes to its question"
    );
}

/// The folder-trust question in a dialog herdr does not know, so its
/// agent start times out, or answers that the name no longer owns the
/// terminal where herdr's server dropped it first under load (the gate's
/// run of 272bc16): the question is read off the screen and answered yes,
/// and the agent comes up
/// (flume-answers-for-an-agent-only-whether-it-may-work-in-the-place).
#[test]
fn s39_a_folder_trust_question_herdr_does_not_see_is_answered_from_the_screen() {
    let server = TestServer::start("herdr-trust-silent");
    let profile = server.profile().with_start_timeout(SHORT_START);
    let who = identity(1);
    let pane = opened(
        &server,
        &profile,
        &who,
        &server.command(&[("STAND_IN_TRUST", "silent")]),
    );
    assert_eq!(
        server.kept(&pane.id, "events"),
        vec!["trusted".to_string()],
        "the stand-in read yes to its question"
    );
}

/// The repository's form of the question, naming the repository by a path
/// that goes through no link where flume holds it by one, is answered yes,
/// and so is one whose refusing choice reads otherwise
/// (flume-answers-for-an-agent-only-whether-it-may-work-in-the-place).
#[test]
fn s39_the_repositorys_form_of_the_question_is_answered() {
    let server = TestServer::start("herdr-trust-repository");
    let repository = server.scratch.path("repository");
    fs::create_dir_all(&repository).expect("the repository");
    let link = server.scratch.path("linked");
    std::os::unix::fs::symlink(&repository, &link).expect("a link");
    let mut command = server.command(&[
        ("STAND_IN_TRUST", "1"),
        ("STAND_IN_FORM", "repository"),
        ("STAND_IN_REPOSITORY", &repository.to_string_lossy()),
        ("STAND_IN_NO", "No, continue without its permissions"),
    ]);
    let trust = command.folder_trust.as_mut().expect("the question");
    trust.folders = vec![
        link.join("places/fix--one").to_string_lossy().into(),
        link.to_string_lossy().into(),
    ];
    let pane = opened(&server, &server.profile(), &identity(1), &command);
    assert_eq!(server.kept(&pane.id, "events"), vec!["trusted".to_string()]);
}

/// A form flume never confirms, and one it knows that names another
/// repository, are sent no key: the start is held with why and the screen
/// (flume-answers-for-an-agent-only-whether-it-may-work-in-the-place).
#[test]
fn s40_a_wider_question_or_another_path_is_sent_no_key() {
    let server = TestServer::start("herdr-trust-wider");
    let own = server.scratch.path("repository");
    let own = own.to_string_lossy();
    for (start, (form, repository, why)) in [
        ("home", &*own, "does not know this question"),
        ("worktrees", &*own, "does not know this question"),
        (
            "repository",
            "/another/repository",
            "it names /another/repository",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let profile = server.profile();
        let who = identity(start as u32 + 1);
        let answer = profile.open(
            &server.place("fix--one"),
            &server.folder(),
            &server.command(&[
                ("STAND_IN_TRUST", "1"),
                ("STAND_IN_FORM", form),
                ("STAND_IN_REPOSITORY", repository),
            ]),
            &who,
            &OpenIn::Own,
            None,
        );
        let Opened::Held { screen } = answer else {
            panic!("open at the form {form} gave {answer:?}");
        };
        assert!(
            screen.contains(why) && screen.contains("Opened from"),
            "{screen}"
        );
        assert!(
            matches!(profile.answer_trust(&who), TrustAnswer::Held { screen } if screen.contains(why)),
            "the settle's answer at the form {form}"
        );
        let pane = profile.pane(&who).expect("the pane recorded");
        assert!(
            server.kept(&pane.id, "events").is_empty()
                && profile
                    .screen(&who)
                    .is_some_and(|screen| screen.contains("\u{276f} No, exit")),
            "a key was sent at the form {form}"
        );
        // The next start's pane is as wide as this one's.
        assert_eq!(profile.close(&who), Closed::Closed);
    }
}

/// A question flume does not know, before a program herdr reads ready and
/// before one herdr reads as no agent, neither ready nor held: each is
/// named with its words within a minute, the start's own bound of two
/// notwithstanding.
#[test]
fn s40_an_unknown_first_question_is_named_within_a_minute() {
    let server = TestServer::start("herdr-unknown");
    let profile = server.profile().with_start_timeout(START_TIMEOUT);
    for (start, seen) in [(1, "ready"), (2, "unseen")] {
        let who = identity(start);
        let command = server.command(&[("STAND_IN_TRUST", seen), ("STAND_IN_FORM", "unknown")]);
        let place = server.place("fix--one");
        let began = Instant::now();
        let opened = profile.open(&place, &server.folder(), &command, &who, &OpenIn::Own, None);
        let screen = match (seen, opened) {
            ("unseen", Opened::Held { screen }) => screen,
            ("ready", Opened::Opened { .. }) => match profile.answer_trust(&who) {
                TrustAnswer::Held { screen } => screen,
                other => panic!("the settle's answer: {other:?}"),
            },
            (_, other) => panic!("open of a program {seen} gave {other:?}"),
        };
        let took = began.elapsed();
        assert!(took < Duration::from_secs(60), "{seen}: {took:?}");
        assert!(
            screen.contains("May it start?") && screen.contains("Yes, go on"),
            "the words of the question: {screen}"
        );
        let pane = profile.pane(&who).expect("the pane recorded");
        assert!(server.kept(&pane.id, "events").is_empty(), "a key was sent");
        assert_eq!(profile.close(&who), Closed::Closed);
    }
}

#[test]
fn s40_the_bypass_warning_holds_the_start_with_its_lines() {
    let server = TestServer::start("herdr-warning");
    let profile = server.profile();
    let who = identity(1);
    let warning = "WARNING: running in Bypass Permissions mode";
    let answer = profile.open(
        &server.place("fix--one"),
        &server.folder(),
        &server.command(&[("STAND_IN_WARNING", warning)]),
        &who,
        &OpenIn::Own,
        None,
    );
    let Opened::Held { screen } = answer else {
        panic!("open at the bypass warning gave {answer:?}");
    };
    assert!(screen.contains(warning), "the screen held: {screen}");
    let pane = profile.pane(&who).expect("the pane recorded");
    assert!(
        server.kept(&pane.id, "events").is_empty() && server.kept(&pane.id, "got").is_empty(),
        "something was typed into the warning"
    );
}

#[test]
fn s45_a_program_that_never_comes_up_is_not_come_up_with_the_screen() {
    let server = TestServer::start("herdr-timeout");
    let profile = server.profile().with_start_timeout(SHORT_START);
    let mut command = server.command(&[]);
    command.program = server.scratch.path("bin/missing").to_string_lossy().into();
    let answer = profile.open(
        &server.place("fix--one"),
        &server.folder(),
        &command,
        &identity(1),
        &OpenIn::Own,
        None,
    );
    assert!(
        matches!(&answer, Opened::NotComeUp { screen } if screen.contains("claude")),
        "open of a program not there gave {answer:?}"
    );
}

/// A role run's agent, opened under the role's address, moved into
/// another workspace: a notice to the address finds its pane by the
/// start's herdr name, records the new id and reaches it there.
#[test]
fn a_role_runs_pane_moved_to_another_workspace_is_reached_by_its_address() {
    let server = TestServer::start("herdr-role");
    let profile = server.profile();
    let who = identity(1);
    let opened = profile.open(
        &server.place("fix--one"),
        &server.folder(),
        &server.command(&[]),
        &who,
        &OpenIn::Own,
        Some("madswan/planner"),
    );
    assert!(
        matches!(opened, Opened::Opened { .. }),
        "open gave {opened:?}"
    );
    let pane = profile.pane(&who).expect("the pane recorded");
    server.within("the stand-in did not come up waiting", || {
        profile.session_state("madswan/planner") == Some(AgentState::Waiting)
    });
    server.herdr(&[
        "pane",
        "move",
        &pane.id,
        "--new-workspace",
        "--label",
        "moved",
        "--no-focus",
    ]);
    assert_eq!(
        profile.send_to("madswan/planner", "flume: fix--two code delivered"),
        ToSession::Sent,
        "the notice to the role's address"
    );
    let moved = profile.pane(&who).expect("the pane recorded");
    assert_ne!(
        moved.id, pane.id,
        "the moved pane's new id was not recorded"
    );
    server.within("the moved agent did not receive the notice", || {
        server.kept(&pane.id, "got") == vec!["flume: fix--two code delivered".to_string()]
    });
    assert_eq!(profile.close(&who), Closed::Closed);
    assert_eq!(profile.session_state("madswan/planner"), None);
    assert_eq!(
        profile.send_to("madswan/planner", "another"),
        ToSession::NotFound,
        "a notice to an address whose run has ended"
    );
}

/// A recipient on another herdr server than the one the profile opens
/// on: the notice goes through the recipient's own socket, and a
/// recipient asking takes nothing.
#[test]
fn a_recipient_on_another_server_is_sent_to_through_its_own_socket() {
    let server = TestServer::start("herdr-mine");
    let theirs = TestServer::start("herdr-theirs");
    let profile = server.profile();
    let other = theirs.profile();
    let who = identity_of("ops--caller", 1);
    let pane = opened_in(
        &theirs,
        &other,
        &theirs.place("ops--caller"),
        &who,
        &theirs.command(&[]),
    );
    let session = pane.shown();
    assert_eq!(
        profile.session_state(&session),
        Some(AgentState::Waiting),
        "the recipient's state read on its own server"
    );
    assert_eq!(
        profile.send_to(&session, "flume: fix--one code delivered"),
        ToSession::Sent
    );
    theirs.within("the recipient did not receive the notice", || {
        theirs.kept(&pane.id, "got") == vec!["flume: fix--one code delivered".to_string()]
    });
    theirs.report(&pane, "blocked");
    assert_eq!(
        profile.session_state(&session),
        Some(AgentState::Asking),
        "the recipient asking"
    );
    assert!(
        matches!(
            profile.send_to(&session, "another"),
            ToSession::Refused { .. }
        ),
        "a notice typed into a question"
    );
    assert_eq!(
        theirs.kept(&pane.id, "got"),
        vec!["flume: fix--one code delivered".to_string()],
        "what the asking recipient took"
    );
}

#[test]
fn a_recipient_at_work_is_typed_nothing() {
    // A recipient at work: a pane herdr reads working is refused naming
    // that the session works, and neither `agent send-keys` nor `agent
    // prompt` reaches it, so the stand-in clears nothing and takes nothing;
    // once it waits, a notice goes in
    // (a-message-reaches-a-waiting-agent-or-nothing-at-all).
    let server = TestServer::start("herdr-at-work");
    let profile = server.profile();
    let who = identity_of("ops--caller", 1);
    let pane = opened_in(
        &server,
        &profile,
        &server.place("ops--caller"),
        &who,
        &server.command(&[]),
    );
    server.report(&pane, "working");
    assert_eq!(
        profile.session_state(&pane.shown()),
        Some(AgentState::Working)
    );
    match profile.send_to(&pane.shown(), "flume: fix--one code delivered") {
        ToSession::Refused { reason } => assert!(reason.contains("works"), "{reason}"),
        other => panic!("a send to a session at work gave {other:?}"),
    }
    std::thread::sleep(Duration::from_millis(500));
    assert!(
        server.kept(&pane.id, "got").is_empty(),
        "words typed at work"
    );
    assert!(
        !server
            .kept(&pane.id, "events")
            .contains(&"cleared".to_string()),
        "ctrl+c pressed at work"
    );
    server.report(&pane, "idle");
    assert_eq!(
        profile.send_to(&pane.shown(), "flume: fix--one code delivered"),
        ToSession::Sent
    );
    server.within("the waiting recipient did not take the notice", || {
        server.kept(&pane.id, "got") == vec!["flume: fix--one code delivered".to_string()]
    });
}

#[test]
fn s46_a_pane_moved_to_another_workspace_is_found_by_its_agents_name() {
    let server = TestServer::start("herdr-moved");
    let profile = server.profile();
    let who = identity(1);
    let pane = opened(&server, &profile, &who, &server.command(&[]));
    server.herdr(&[
        "pane",
        "move",
        &pane.id,
        "--new-workspace",
        "--label",
        "moved",
        "--no-focus",
    ]);
    assert_eq!(profile.state(&who), AgentState::Waiting, "the moved agent");
    let moved = profile.pane(&who).expect("the pane recorded");
    assert_ne!(
        moved.id, pane.id,
        "the moved pane's new id was not recorded"
    );
    let agent = server.herdr(&["agent", "get", &herdr_name(&who)]);
    assert_eq!(
        agent["agent"]["pane_id"].as_str(),
        Some(moved.id.as_str()),
        "the pane herdr lists under the agent's name"
    );
    assert_eq!(profile.send(&who, "go on"), Sent::Sent, "the send");
    server.within("the moved agent did not receive the send", || {
        server.kept(&pane.id, "got") == vec!["go on".to_string()]
    });
}

#[test]
fn the_environment_is_set_on_the_pane_and_nothing_is_typed() {
    let server = TestServer::start("herdr-env");
    let who = identity(1);
    let value = "a value with spaces, 'quotes' and $dollars";
    let profile = server.profile_with_login(&[("SHELL", "/bin/sh"), ("STAND_IN_VALUE", "login")]);
    let from_login = identity(2);
    let pane = opened(&server, &profile, &from_login, &server.command(&[]));
    assert_eq!(
        server.kept(&pane.id, "env"),
        vec!["login".to_string()],
        "the login environment's variable the started program read"
    );
    assert_eq!(profile.close(&from_login), Closed::Closed);
    let pane = opened(
        &server,
        &profile,
        &who,
        &server.command(&[("STAND_IN_VALUE", value)]),
    );
    assert_eq!(
        server.kept(&pane.id, "env"),
        vec![value.to_string()],
        "the variable the started program read"
    );
    let screen = profile.screen(&who).expect("a screen");
    assert!(
        !screen.contains("STAND_IN_VALUE") && !screen.contains("export"),
        "the environment was typed: {screen}"
    );
}

/// A nix-wrapped Claude Code, `bin/claude` a wrapper that sets a variable
/// and runs `bin/.claude` in its place, as devenv pins it: the agent
/// profile names the wrapped program, which herdr starts under the kind's
/// name, with the wrapper's variable, and the foreground check takes it
/// (a-start-opens-only-where-the-terminal-runs-the-program-the-settings-name).
#[test]
fn a_nix_wrapped_claude_starts_under_herdr_from_the_agent_profile() {
    use flume::profiles::agent::claude::Claude;
    let server = TestServer::start("herdr-wrapped");
    let nix = server.scratch.path("nix/bin");
    fs::create_dir_all(&nix).expect("the wrapper's folder");
    let wrapped = nix.join(".claude");
    fs::write(&wrapped, STAND_IN).expect("the wrapped program");
    fs::set_permissions(&wrapped, fs::Permissions::from_mode(0o755)).expect("executable");
    let wrapper = nix.join("claude");
    fs::write(
        &wrapper,
        format!(
            "#! /bin/sh -e\nexport STAND_IN_VALUE='set by the wrapper'\nexec \"{}\"  \"$@\"\n",
            wrapped.display()
        ),
    )
    .expect("the wrapper");
    fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o755)).expect("executable");
    let claude = Claude::new(
        &server.scratch.path("data"),
        &server.scratch.path("bin/flume"),
    );
    let settings = Settings {
        program: Some(wrapper.to_string_lossy().into()),
        ..Settings::default()
    };
    let env = server.command(&[]).env;
    let place = server.place("fix--one");
    let who = identity(1);
    let command = claude.command(
        &server.folder(),
        &settings,
        None,
        None,
        &BTreeMap::new(),
        &flume_seams::Held::default(),
        None,
        &env,
        &place,
        &who,
        &Secret("s".into()),
        "go",
    );
    assert_eq!(
        Path::new(&command.program),
        wrapped.as_path(),
        "the program the agent profile names"
    );
    let profile = server.profile();
    let pane = opened(&server, &profile, &who, &command);
    assert_eq!(
        server.kept(&pane.id, "env"),
        vec!["set by the wrapper".to_string()],
        "the wrapper's variable the started program read"
    );
    let listed = server.herdr(&["pane", "get", &pane.id]);
    assert!(
        !listed["pane"]["agent"].is_null(),
        "herdr lists no agent in the pane: {listed}"
    );
}

/// Instructions of many lines, as a host's that holds a whole document
/// (deneb, 2026-11-05): as an argument herdr refuses them as
/// `invalid_agent_argument`, a newline or a tab being a control
/// character, and the refused start leaves no pane; from the agent
/// profile they go by a file of the start's own, which the agent starts
/// naming and which holds them whole
/// (claude-codes-standing-prompt-goes-by-a-file-of-the-starts-own).
#[test]
fn instructions_of_many_lines_start_under_herdr_by_the_agent_profiles_file() {
    use flume::profiles::agent::claude::{Claude, STANDING_PROMPT_FLAG};
    let server = TestServer::start("herdr-lines");
    let profile = server.profile();
    let instructions =
        "## Capture\n\n- **What counts.** A decision the person makes.\n\t- and its record\n";
    let refused = identity(1);
    let mut command = server.command(&[]);
    command.args = vec!["--append-system-prompt".into(), instructions.into()];
    let answer = profile.open(
        &server.place("fix--one"),
        &server.folder(),
        &command,
        &refused,
        &OpenIn::Own,
        None,
    );
    assert!(
        matches!(&answer, Opened::Refused { reason } if reason.contains("invalid_agent_argument")),
        "instructions of many lines as an argument gave {answer:?}"
    );
    assert_eq!(
        profile.pane(&refused),
        None,
        "the refused start's pane kept"
    );
    assert!(
        !server.tabs().contains(&"fix--one".to_string()),
        "the refused start's pane stands"
    );

    let claude = Claude::new(
        &server.scratch.path("data"),
        &server.scratch.path("bin/flume"),
    );
    let stand_in = server.command(&[]);
    let settings = Settings {
        program: Some(stand_in.program.clone()),
        instructions: Some(instructions.into()),
        ..Settings::default()
    };
    let who = identity(2);
    let command = claude.command(
        &server.folder(),
        &settings,
        Some(instructions),
        None,
        &BTreeMap::new(),
        &flume_seams::Held::default(),
        None,
        &stand_in.env,
        &server.place("fix--one"),
        &who,
        &Secret("s".into()),
        "go",
    );
    let pane = opened(&server, &profile, &who, &command);
    let argv = fs::read(server.scratch.path("log").join(&pane.id).join("argv"))
        .expect("the arguments the agent started with");
    let argv = String::from_utf8_lossy(&argv).into_owned();
    let words: Vec<&str> = argv.split_terminator('\0').collect();
    let file = words
        .iter()
        .position(|word| *word == STANDING_PROMPT_FLAG)
        .and_then(|at| words.get(at + 1))
        .unwrap_or_else(|| panic!("the agent started with no standing prompt's file: {words:?}"));
    assert_eq!(
        fs::read_to_string(file).expect("the standing prompt's file"),
        instructions,
        "the instructions the file holds"
    );
}

#[test]
fn startup_files_that_put_another_claude_first_leave_the_program_the_settings_name() {
    let server = TestServer::start("herdr-startup");
    let rc = server.scratch.path("bin/rc").to_string_lossy().into_owned();
    let zdot = server.scratch.path("zdot").to_string_lossy().into_owned();
    let home = zdot.clone();
    let other = server.scratch.path("other").to_string_lossy().into_owned();
    let shells: Vec<&str> = ["/bin/zsh", "/bin/bash", "/bin/sh"]
        .into_iter()
        .filter(|shell| Path::new(shell).is_file())
        .collect();
    for (n, shell) in shells.iter().enumerate() {
        // The login shell's every startup file, by `HOME`, `ZDOTDIR`,
        // `ENV` and `BASH_ENV`, would put `other/claude` first.
        let profile = server.profile_with_login(&[
            ("SHELL", shell),
            ("HOME", &home),
            ("ZDOTDIR", &zdot),
            ("ENV", &rc),
            ("BASH_ENV", &rc),
        ]);
        let who = identity(n as u32 + 1);
        let pane = opened(
            &server,
            &profile,
            &who,
            &server.command(&[("ENV", &rc), ("BASH_ENV", &rc)]),
        );
        let program = server.kept(&pane.id, "program");
        assert!(
            program.len() == 1 && !program[0].starts_with(&other),
            "under {shell} the pane ran {program:?}, not the program the settings name"
        );
        let closed = profile.close(&who);
        assert_eq!(closed, Closed::Closed, "under {shell}");
    }
}

#[test]
fn system_startup_files_that_set_the_environment_again_leave_the_program_the_account_names() {
    // an-agent-gets-only-its-prompts-settings-identity-and-place-in-its-login-environment,
    // a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word:
    // the system's startup files, zsh's global zshenv among them, which
    // zsh reads whatever its options, put another `claude` first on
    // `PATH` and set the account's variable again, as NixOS's
    // `/etc/zshenv` sets `PATH` again. herdr's server runs with the
    // login shell as its `SHELL`, as a host's server started with the
    // host user's environment does, under the herdr configuration the
    // set writes on every host, `shell_mode = "login"`, so a pane runs
    // flume's pane shell, the program its own `SHELL` names. It and its
    // panes run under those files. For each login shell, the agent
    // starts the program the account names, with the account's variable.
    let shells: Vec<PathBuf> = system_startup::shells("zsh")
        .into_iter()
        .chain(system_startup::shells("bash"))
        .chain([PathBuf::from("/bin/sh")])
        .collect();
    for (n, shell) in shells.iter().enumerate() {
        let Some(server) = TestServer::under_system_startup(
            &format!("herdr-system-startup-{n}"),
            shell,
            &|scratch| {
                format!(
                    "PATH={}:/usr/bin:/bin\nexport PATH\nSTAND_IN_VALUE=system\nexport STAND_IN_VALUE\n",
                    scratch.path("other").display()
                )
            },
        ) else {
            return;
        };
        let other = server.scratch.path("other").to_string_lossy().into_owned();
        let profile = server.profile_with_login(&[("SHELL", &shell.to_string_lossy())]);
        let who = identity(1);
        // The account layer's `PATH`, with the system's own programs the
        // stand-in runs where `/usr/bin` and `/bin` hold none, as on NixOS.
        let mut command = server.command(&[("STAND_IN_VALUE", "account")]);
        command.env.insert(
            "PATH".into(),
            "/usr/bin:/bin:/run/current-system/sw/bin".into(),
        );
        let answer = profile.open(
            &server.place("fix--one"),
            &server.folder(),
            &command,
            &who,
            &OpenIn::Own,
            None,
        );
        assert!(
            matches!(answer, Opened::Opened { .. }),
            "under {}, open gave {answer:?}",
            shell.display()
        );
        let pane = profile.pane(&who).expect("the pane recorded");
        server.within("the stand-in did not come up waiting", || {
            profile.state(&who) == AgentState::Waiting
        });
        let program = server.kept(&pane.id, "program");
        assert!(
            program.len() == 1 && !program[0].starts_with(&other),
            "under {} the pane ran {program:?}, not the program the account names",
            shell.display()
        );
        assert_eq!(
            server.kept(&pane.id, "env"),
            ["account"],
            "under {}, the account's variable the program read",
            shell.display()
        );
        assert_eq!(
            profile.close(&who),
            Closed::Closed,
            "under {}",
            shell.display()
        );
    }
}

#[test]
fn the_pane_keeps_flumes_path_under_herdrs_default_and_login_shell_modes() {
    // an-agent-gets-only-its-prompts-settings-identity-and-place-in-its-login-environment:
    // herdr's server runs with a login shell as its `SHELL` whose profile
    // sets `PATH` again, another `claude` first, and then runs the pane's
    // own shell, as a host's login zsh resets `PATH` before flume's pane
    // shell runs. In herdr's default shell mode, and in its login mode,
    // the program starts under flume's `PATH` for the place, the start's
    // own folder first, and it is the program the settings name.
    for (mode, config) in [("default", None), ("login", Some(SET_HERDR_CONFIG))] {
        let server = TestServer::under_login_shell(&format!("herdr-path-{mode}"), config);
        let profile = server.profile();
        let who = identity(1);
        let command = server.command(&[]);
        let answer = profile.open(
            &server.place("fix--one"),
            &server.folder(),
            &command,
            &who,
            &OpenIn::Own,
            None,
        );
        assert!(
            matches!(answer, Opened::Opened { .. }),
            "under herdr's {mode} shell mode, open gave {answer:?}"
        );
        let pane = profile.pane(&who).expect("the pane recorded");
        let start = Path::new(&server.folder())
            .join("herdr")
            .join(digest(&who.to_string()));
        assert_eq!(
            server.kept(&pane.id, "path"),
            [format!(
                "{}:{}",
                start.join("bin").display(),
                command.env["PATH"]
            )],
            "under herdr's {mode} shell mode, the PATH the program started under"
        );
        let program = server.kept(&pane.id, "program");
        assert_eq!(
            program
                .iter()
                .map(|program| fs::canonicalize(program).expect("the program that started"))
                .collect::<Vec<_>>(),
            [fs::canonicalize(&command.program).expect("the program the settings name")],
            "under herdr's {mode} shell mode, the program that started: {program:?}"
        );
        assert_eq!(
            profile.close(&who),
            Closed::Closed,
            "under herdr's {mode} shell mode"
        );
    }
}

#[test]
fn a_shell_herdr_chose_is_refused_with_nothing_typed() {
    // a-zsh-pane-shell-starts-as-sh-so-no-global-zshenv-sets-its-path,
    // flume-answers-for-an-agent-only-whether-it-may-work-in-the-place:
    // in herdr's non-login mode a pane runs the server's own `SHELL`,
    // here a shell that asks a question as it starts and takes one key,
    // as zsh's new-user menu does for a member with no startup files. The
    // open and the run are refused naming herdr's login mode, the shell
    // takes no key, and no pane of theirs stays. In herdr's login mode
    // the same server runs flume's pane shell, and the agent comes up
    // waiting.
    let took = |server: &TestServer| fs::read_to_string(server.scratch.path("took")).ok();
    let server = TestServer::asking("herdr-asking-non-login", NON_LOGIN_HERDR_CONFIG);
    let profile = server.profile().with_start_timeout(Duration::from_secs(10));
    let place = server.place("fix--one");
    let who = identity(1);
    let open = profile.open(
        &place,
        &server.folder(),
        &server.command(&[]),
        &who,
        &OpenIn::Own,
        None,
    );
    let run_by = identity(2);
    let run = AgentCommand {
        program: "/bin/sh".into(),
        args: vec!["-c".into(), "exit 0".into()],
        env: BTreeMap::from([("PATH".to_string(), "/usr/bin:/bin".to_string())]),
        ..AgentCommand::default()
    };
    let ran = profile.run(&place, &server.folder(), &run, &run_by, &OpenIn::Own, None);
    for (what, answer) in [("open", open), ("run", ran)] {
        assert!(
            matches!(&answer, Opened::Refused { reason }
                if reason.contains("shell_mode = \"login\"")
                    && reason.contains("herdr server reload-config")),
            "the {what} in a shell herdr chose gave {answer:?}"
        );
    }
    assert_eq!(took(&server), None, "the shell herdr chose took a key");
    assert_eq!(profile.pane(&who), None, "the refused open's pane kept");
    assert_eq!(profile.pane(&run_by), None, "the refused run's pane kept");
    drop(server);

    let server = TestServer::asking("herdr-asking-login", SET_HERDR_CONFIG);
    let profile = server.profile();
    let who = identity(1);
    opened(&server, &profile, &who, &server.command(&[]));
    assert_eq!(
        took(&server),
        None,
        "the server's own shell ran in the pane"
    );
    assert_eq!(profile.close(&who), Closed::Closed);
}

#[test]
fn a_program_that_runs_another_in_its_place_is_refused_naming_it() {
    let server = TestServer::start("herdr-program");
    let profile = server.profile();
    let who = identity(1);
    let mut command = server.command(&[]);
    command.program = server
        .scratch
        .path("bin/wrapper")
        .to_string_lossy()
        .into_owned();
    let answer = profile.open(
        &server.place("fix--one"),
        &server.folder(),
        &command,
        &who,
        &OpenIn::Own,
        None,
    );
    let other = server
        .scratch
        .path("other/claude")
        .to_string_lossy()
        .into_owned();
    assert!(
        matches!(&answer, Opened::Refused { reason } if reason.contains(&other)),
        "open where the program ran another gave {answer:?}"
    );
    assert_eq!(profile.pane(&who), None, "the refused start's pane kept");
    assert!(
        !server.tabs().contains(&"fix--one".to_string()),
        "the refused start's pane stands"
    );
}

#[test]
fn the_program_a_nix_wrapper_of_the_settings_program_runs_opens() {
    // The settings name makeWrapper's script, and the pane runs the
    // program it execs beside it under the settings' name: the agent opens
    // and comes up waiting
    // (a-start-opens-only-where-the-terminal-runs-the-program-the-settings-name).
    let server = TestServer::start("herdr-wrapped");
    let profile = server.profile();
    let who = identity(1);
    let mut command = server.command(&[]);
    command.program = server
        .scratch
        .path("wrapped/claude")
        .to_string_lossy()
        .into_owned();
    opened(&server, &profile, &who, &command);
    assert_eq!(profile.close(&who), Closed::Closed);
}

#[test]
fn a_herdr_name_taken_refuses_the_open() {
    let server = TestServer::start("herdr-taken");
    let profile = server.profile();
    let who = identity(1);
    opened(&server, &profile, &who, &server.command(&[]));
    server
        .records
        .remove(&agent_key(&who))
        .expect("the agent's record");
    let answer = profile.open(
        &server.place("fix--one"),
        &server.folder(),
        &server.command(&[]),
        &who,
        &OpenIn::Own,
        None,
    );
    assert!(
        matches!(&answer, Opened::Refused { reason } if reason.contains("agent_name_taken")),
        "an open under a name herdr holds gave {answer:?}"
    );
    let name = herdr_name(&who);
    assert!(
        name.len() <= 32
            && name.starts_with(|c: char| c.is_ascii_lowercase())
            && name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "_-".contains(c)),
        "a name herdr's rule refuses: {name}"
    );
    assert_ne!(
        herdr_name(&who),
        herdr_name(&Identity {
            repository: "ba9876543210".into(),
            ..who.clone()
        }),
        "two repositories' agents under one name"
    );
}

#[test]
fn s47_the_last_place_on_a_base_closes_its_tab_and_workspace() {
    let server = TestServer::start("herdr-last");
    let profile = server.profile();
    let (one, two) = (server.place("fix--one"), server.place("fix--two"));
    let (first, second) = (identity_of("fix--one", 1), identity_of("fix--two", 1));
    opened_in(&server, &profile, &one, &first, &server.command(&[]));
    opened_in(&server, &profile, &two, &second, &server.command(&[]));
    let label = format!("{} main", "repository");
    assert_eq!(
        server.workspaces().iter().filter(|w| **w == label).count(),
        1,
        "the base's workspaces: {:?}",
        server.workspaces()
    );
    let tabs = server.tabs();
    assert!(
        tabs.contains(&"fix--one".to_string()) && tabs.contains(&"fix--two".to_string()),
        "the places' tabs: {tabs:?}"
    );
    let tidy = profile.tidy(&one);
    assert_eq!(
        tidy.closed,
        vec!["the tab fix--one".to_string()],
        "{tidy:?}"
    );
    assert!(
        server.workspaces().contains(&label),
        "the workspace went early"
    );
    let tidy = profile.tidy(&two);
    assert!(tidy.kept.is_empty(), "kept: {tidy:?}");
    assert_eq!(
        tidy.closed.last().map(String::as_str),
        Some(format!("the workspace {label}").as_str()),
        "{tidy:?}"
    );
    assert!(
        !server.workspaces().contains(&label),
        "the workspace stands"
    );
    assert_eq!(profile.kept(), Vec::<String>::new(), "kept");
}

#[test]
fn places_on_two_bases_open_in_two_workspaces() {
    let server = TestServer::start("herdr-bases");
    let profile = server.profile();
    let main = server.place_on("fix--one", "main");
    let bolt = server.place_on("fix--two", "bolt/the-surfaces");
    opened_in(
        &server,
        &profile,
        &main,
        &identity_of("fix--one", 1),
        &server.command(&[]),
    );
    opened_in(
        &server,
        &profile,
        &bolt,
        &identity_of("fix--two", 1),
        &server.command(&[]),
    );
    let workspaces = server.workspaces();
    for label in ["repository main", "repository bolt/the-surfaces"] {
        assert!(
            workspaces.contains(&label.to_string()),
            "no workspace {label}: {workspaces:?}"
        );
    }
    let (main_workspace, _) = profile.workspace(&main).expect("main's workspace");
    let (bolt_workspace, _) = profile.workspace(&bolt).expect("the bolt's workspace");
    assert_ne!(
        main_workspace, bolt_workspace,
        "one workspace for both bases"
    );
}

#[test]
fn s48_a_persons_pane_keeps_the_workspace_named() {
    let server = TestServer::start("herdr-person");
    let profile = server.profile();
    let place = server.place("fix--one");
    let who = identity(1);
    opened_in(&server, &profile, &place, &who, &server.command(&[]));
    let (workspace, _) = profile.workspace(&place).expect("the workspace");
    let mine = server.herdr(&[
        "tab",
        "create",
        "--workspace",
        &workspace,
        "--label",
        "mine",
        "--no-focus",
    ]);
    let mine = mine["root_pane"]["pane_id"].as_str().unwrap().to_string();
    assert_eq!(profile.close(&who), Closed::Closed, "close");
    let tidy = profile.tidy(&place);
    assert!(
        tidy.kept.iter().any(|kept| kept.contains(&mine)),
        "the person's pane named: {tidy:?}"
    );
    assert!(
        server.workspaces().contains(&"repository main".to_string()),
        "the person's workspace was closed"
    );
    assert!(
        server.try_herdr(&["pane", "get", &mine]).is_ok(),
        "the person's pane was closed"
    );
    assert!(
        profile.kept().iter().any(|kept| kept.contains(&mine)),
        "kept: {:?}",
        profile.kept()
    );
}

/// The person's pane split into the place's own tab: the tab and its
/// workspace stand, and both are named.
#[test]
fn s48_a_persons_pane_in_the_places_tab_keeps_the_tab_named() {
    let server = TestServer::start("herdr-person-tab");
    let profile = server.profile();
    let place = server.place("fix--one");
    let who = identity(1);
    let pane = opened_in(&server, &profile, &place, &who, &server.command(&[]));
    let mine = server.herdr(&[
        "pane",
        "split",
        &pane.id,
        "--direction",
        "right",
        "--no-focus",
    ]);
    let mine = mine["pane"]["pane_id"].as_str().unwrap().to_string();
    let (tab, _) = profile.tab(&place).expect("the tab");
    assert_eq!(profile.close(&who), Closed::Closed, "close");
    let tidy = profile.tidy(&place);
    let named = |kept: &[String], what: &str| {
        kept.iter()
            .any(|kept| kept.starts_with(what) && kept.contains(&mine))
    };
    assert!(
        named(&tidy.kept, "the tab ") && named(&tidy.kept, "the workspace "),
        "the tidy's kept: {tidy:?}"
    );
    assert!(
        server.try_herdr(&["pane", "get", &mine]).is_ok(),
        "the person's pane was closed"
    );
    let kept = profile.kept();
    assert!(
        named(&kept, "the tab ") && kept.iter().any(|kept| kept.contains(&tab)),
        "kept names not the tab {tab}: {kept:?}"
    );
    assert!(named(&kept, "the workspace "), "kept: {kept:?}");
}

#[test]
fn s49_titles_follow_the_stage_and_a_clue_that_fails_fails_nothing() {
    let server = TestServer::start("herdr-clues");
    let place = server.place("fix--one");
    let who = identity(1);
    let pane = opened_in(
        &server,
        &server.profile(),
        &place,
        &who,
        &server.command(&[]),
    );
    let profile = server.profile().with_bound(Duration::from_secs(2));
    let clues = |state: &str| Clues {
        stage: "code".into(),
        state: state.into(),
        agent: Some(who.clone()),
        base: BaseCount {
            running: 1,
            ..BaseCount::default()
        },
        line: format!("code · run 1 · {state}"),
    };
    for state in ["starting", "waiting", "working", "asking"] {
        assert_eq!(profile.show(&place, &clues(state)), Shown::Shown, "{state}");
        let got = server.herdr(&["pane", "get", &pane.id]);
        assert_eq!(
            got["pane"]["title"].as_str(),
            Some(format!("code · {state}").as_str()),
            "the pane's title"
        );
        assert_eq!(got["pane"]["display_agent"].as_str(), Some("fix--one"));
        assert_eq!(
            got["pane"]["tokens"]["flume"].as_str(),
            Some(format!("code · run 1 · {state}").as_str()),
            "the pane's row, {got}"
        );
    }
    let (workspace, _) = profile.workspace(&place).expect("the workspace");
    let got = server.herdr(&["workspace", "get", &workspace]);
    assert_eq!(
        got["workspace"]["tokens"]["flume"].as_str(),
        Some("1 running · 0 asking · 0 waiting on caller · 0 stalled"),
        "the workspace's token"
    );
    server.freeze();
    let failed = profile.show(&place, &clues("working"));
    server.thaw();
    assert!(
        matches!(failed, Shown::Failed { .. }),
        "a clue to a server that does not answer gave {failed:?}"
    );
}

#[test]
fn a_conversation_opens_beside_a_named_pane() {
    let server = TestServer::start("herdr-beside");
    let profile = server.profile();
    let operator = server.herdr(&["workspace", "create", "--label", "operator", "--no-focus"]);
    let operator = operator["root_pane"]["pane_id"]
        .as_str()
        .unwrap()
        .to_string();
    server.herdr(&["pane", "rename", &operator, "operator"]);
    let beside = |start: u32, named: &str| {
        let who = identity(start);
        let answer = profile.open(
            &server.place("fix--one"),
            &server.folder(),
            &server.command(&[]),
            &who,
            &OpenIn::Beside {
                pane: named.to_string(),
            },
            None,
        );
        assert!(
            matches!(answer, Opened::Opened { .. }),
            "open gave {answer:?}"
        );
        let pane = profile.pane(&who).expect("the pane recorded");
        assert_ne!(pane.id, operator, "the agent took the operator's pane");
        assert_eq!(pane.socket, server.socket, "the pane's server");
        let tab_of = |id: &str| server.herdr(&["pane", "get", id])["pane"]["tab_id"].clone();
        assert_eq!(tab_of(&pane.id), tab_of(&operator), "the agent's tab");
        assert_eq!(profile.close(&who), Closed::Closed, "close");
    };
    beside(2, "operator");
    beside(
        3,
        &Pane {
            id: operator.clone(),
            socket: server.socket.clone(),
        }
        .shown(),
    );
    let refused = profile.open(
        &server.place("fix--one"),
        &server.folder(),
        &server.command(&[]),
        &identity(4),
        &OpenIn::Beside {
            pane: "nobody".into(),
        },
        None,
    );
    assert!(
        matches!(&refused, Opened::Refused { reason } if reason.contains("nobody")),
        "open beside a pane nobody named gave {refused:?}"
    );
    assert!(
        !server.tabs().contains(&"fix--one".to_string()),
        "a conversation's open made the place a tab"
    );
}

/// The session a command run in a herdr pane names, written where
/// `FLUME_HERDR_SESSION_OUT` says: the half of
/// `a_command_run_in_a_herdr_pane_names_its_pane` that runs in the pane.
#[test]
fn session_child() {
    let Some(out) = std::env::var_os("FLUME_HERDR_SESSION_OUT") else {
        return;
    };
    let folder = PathBuf::from(&out).with_extension("herdr");
    let records = Arc::new(FakeTerminalRecords::default());
    let session = Herdr::new(Server::Session(SESSION.into()), folder, records)
        .with_caller(caller())
        .session()
        .expect("its socket kept")
        .unwrap_or_default();
    fs::write(out, session).expect("the session written");
}

#[test]
fn a_command_run_in_a_herdr_pane_names_its_pane() {
    let server = TestServer::start("herdr-session");
    let made = server.herdr(&["workspace", "create", "--label", "caller", "--no-focus"]);
    let pane = made["root_pane"]["pane_id"].as_str().unwrap().to_string();
    let out = server.scratch.path("session");
    let line = format!(
        "FLUME_HERDR_SESSION_OUT={} XDG_STATE_HOME={} {} --exact terminal_herdr::session_child --nocapture",
        out.display(),
        server.scratch.path("state").display(),
        std::env::current_exe().unwrap().display()
    );
    server.herdr(&["pane", "run", &pane, &line]);
    let deadline = Instant::now() + Duration::from_secs(30);
    while !out.exists() {
        assert!(
            Instant::now() < deadline,
            "the command in the pane wrote nothing"
        );
        std::thread::sleep(Duration::from_millis(200));
    }
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(
        fs::read_to_string(&out).unwrap(),
        Pane {
            id: pane,
            socket: server.socket.clone(),
        }
        .address(),
        "the session a launch from the pane names as its recipient"
    );
}

#[test]
fn a_command_in_a_herdr_sessions_pane_is_named_as_its_agents_are_given() {
    // A command in a herdr session's pane: the standing agent `w-planner`
    // started in `w`, a workspace of the test's own made on `w`'s server,
    // and a command run in its pane names `herdr:<that pane>@<8 hex>`, the
    // socket the profile's `agents_in` of `w` gives `w-planner` at, so a
    // command in a standing agent's pane names that agent's session.
    let server = TestServer::start("herdr-caller-in-w");
    let home = SessionHome::new(&["w"]);
    let profile = server.profile().with_session_home(home.path());
    let planner = standing(&server, &home, "w", Some("w-planner"));
    let made = server.herdr_on(
        &planner.socket,
        &["workspace", "create", "--label", "caller", "--no-focus"],
    );
    let pane = made["root_pane"]["pane_id"]
        .as_str()
        .unwrap_or_else(|| panic!("herdr gave no pane in {made}"))
        .to_string();
    let out = server.scratch.path("session");
    let line = format!(
        "FLUME_HERDR_SESSION_OUT={} XDG_STATE_HOME={} {} --exact terminal_herdr::session_child --nocapture",
        out.display(),
        server.scratch.path("state").display(),
        std::env::current_exe().unwrap().display()
    );
    server.herdr_on(&planner.socket, &["pane", "run", &pane, &line]);
    let deadline = Instant::now() + Duration::from_secs(30);
    while !out.exists() {
        assert!(
            Instant::now() < deadline,
            "the command in the pane wrote nothing"
        );
        std::thread::sleep(Duration::from_millis(200));
    }
    std::thread::sleep(Duration::from_millis(200));
    let at = match profile.agents_in(Some("w")) {
        AgentsIn::Read { agents } => agents
            .into_iter()
            .find(|agent| agent.name == "w-planner")
            .map(|agent| agent.at)
            .expect("w-planner given"),
        unread => panic!("w's agents were not read: {unread:?}"),
    };
    let socket = planner.socket.clone();
    assert_eq!(at, planner.address(), "where w-planner is given");
    assert_eq!(
        fs::read_to_string(&out).unwrap(),
        Pane { id: pane, socket }.address(),
        "the session the command in w's pane names"
    );
}

#[test]
fn s43_a_prompt_left_typed_is_cleared_before_each_sending() {
    let server = TestServer::start("herdr-typed");
    let profile = server.profile();
    let who = identity(1);
    let pane = opened(&server, &profile, &who, &server.command(&[]));
    server.herdr(&["pane", "send-text", &pane.id, "left typed by a hand"]);
    assert_eq!(
        profile.send(&who, "the prompt"),
        Sent::Sent,
        "the first sending"
    );
    server.within("the first sending was not received", || {
        server.kept(&pane.id, "got").len() == 1
    });
    server.herdr(&["pane", "send-text", &pane.id, "the prompt, left typed"]);
    assert_eq!(
        profile.send(&who, "the prompt"),
        Sent::Sent,
        "the second sending"
    );
    server.within("the second sending was not received", || {
        server.kept(&pane.id, "got").len() == 2
    });
    assert_eq!(
        server.kept(&pane.id, "got"),
        vec!["the prompt".to_string(), "the prompt".to_string()],
        "what the agent received (S43)"
    );
    assert_eq!(
        server.kept(&pane.id, "events"),
        vec!["cleared".to_string(), "cleared".to_string()],
        "the input cleared before each sending"
    );
}

#[test]
fn a_pane_herdr_could_not_bring_back_reads_stopped() {
    let mut server = TestServer::start("herdr-restore");
    let profile = server.profile();
    let who = identity(1);
    let place = server.place("fix--one");
    let pane = opened_in(&server, &profile, &place, &who, &server.command(&[]));
    // The open kept the agent's process in its record, and a watch armed
    // while the agent runs reads it living.
    let (wake, _) = counted_wake();
    assert_eq!(profile.watch(&who, wake).heard(), Heard::Nothing);
    server.stop();
    fs::remove_dir_all(&place.location).expect("the place removed");
    server.run();
    let restored = server.herdr(&["pane", "get", &pane.id]);
    assert!(
        restored["pane"]["restore_error"].is_string(),
        "herdr restored the pane: {restored}"
    );
    assert_eq!(
        profile.state(&who),
        AgentState::Stopped,
        "the unrestored pane"
    );
    let (wake, _) = counted_wake();
    assert_eq!(
        profile.watch(&who, wake).heard(),
        Heard::Exited { exit: Exit::Gone },
        "the watch on the process it watched before the restart"
    );
}

/// A wake that counts its calls, and the count.
fn counted_wake() -> (Wake, Arc<std::sync::atomic::AtomicUsize>) {
    let count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let calls = count.clone();
    (
        Arc::new(move || {
            calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }),
        count,
    )
}

/// Waits up to `within` for `count` to reach one.
fn woken_within(count: &std::sync::atomic::AtomicUsize, within: Duration) -> bool {
    let deadline = Instant::now() + within;
    while count.load(std::sync::atomic::Ordering::SeqCst) == 0 {
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    true
}

/// The terminal-profiles spec's scenario "An agent's program exits": amp
/// watched by its process's exit notice, heard within a second of its end.
#[test]
fn herdrs_watch_hears_its_agents_exit() {
    let server = TestServer::start("herdr-watch");
    let profile = server.profile();
    let who = identity(1);
    opened_through_a_launcher(&server, &profile, &who);
    server.within("amp did not run", || pid_of(&server, "amp").is_some());
    let (wake, woken) = counted_wake();
    let watch = profile.watch(&who, wake);
    assert_eq!(watch.heard(), Heard::Nothing, "the watch while amp runs");
    let amp = pid_of(&server, "amp").expect("amp's process");
    // SAFETY: a signal to the stand-in the test started, by its id.
    unsafe {
        libc::kill(amp as libc::pid_t, libc::SIGTERM);
    }
    assert!(
        woken_within(&woken, Duration::from_secs(1)),
        "the wake within a second of amp's end"
    );
    assert_eq!(watch.heard(), Heard::Exited { exit: Exit::Ended });
    assert_eq!(woken.load(std::sync::atomic::Ordering::SeqCst), 1, "wakes");
}

/// The key the profile keeps the agent's record under.
fn agent_key(who: &Identity) -> String {
    format!("agent/{}", digest(&who.to_string()))
}

/// The agent's record as the profile keeps it.
fn record_of(server: &TestServer, who: &Identity) -> Value {
    let record = server.records.get(&agent_key(who)).expect("the records");
    serde_json::from_str(&record.expect("the agent's record")).expect("the record's JSON")
}

/// The terminal-profiles spec's scenario "The open keeps the agent's
/// process": before any watch is armed, the record holds the process amp
/// runs in, by its id and the time it started
/// (an-agent-lives-until-its-machine-sends-its-exit).
#[test]
fn herdrs_open_keeps_its_agents_process() {
    let server = TestServer::start("herdr-open-keeps");
    let profile = server.profile();
    let who = identity(1);
    opened_through_a_launcher(&server, &profile, &who);
    let launcher = pid_of(&server, "launcher").expect("the launcher's process");
    let record = record_of(&server, &who);
    assert_eq!(
        record["pid"].as_u64(),
        Some(u64::from(launcher)),
        "the process the open checked: {record}"
    );
    assert_eq!(
        record["started"].as_u64(),
        flume::host::process::started(launcher),
        "when it started: {record}"
    );
}

/// The terminal-profiles spec's scenario "A program run again in the
/// agent's pane": amp ended and run again by hand in its pane, before any
/// watch is armed, is never the agent's, whose process its open kept
/// (an-agent-lives-until-its-machine-sends-its-exit).
#[test]
fn herdrs_watch_never_takes_a_process_its_open_did_not_keep() {
    let server = TestServer::start("herdr-watch-kept");
    let profile = server.profile();
    let who = identity(1);
    let pane = opened_through_a_launcher(&server, &profile, &who);
    let launcher = pid_of(&server, "launcher").expect("the launcher's process");
    let kept = record_of(&server, &who);
    server.herdr(&["pane", "send-keys", &pane.id, "ctrl+d"]);
    server.within("amp did not end", || {
        profile.program_process(&who) == ProgramProcess::Nothing
    });
    let amp = server
        .scratch
        .path("bin/amp")
        .to_string_lossy()
        .into_owned();
    server.herdr(&["pane", "run", &pane.id, &amp]);
    server.within(
        "the process run by hand was not read",
        || matches!(profile.program_process(&who), ProgramProcess::Runs { pid } if pid != launcher),
    );
    let (wake, _) = counted_wake();
    assert_eq!(
        profile.watch(&who, wake).heard(),
        Heard::Exited { exit: Exit::Gone },
        "the watch armed once amp ran again"
    );
    let record = record_of(&server, &who);
    assert_eq!(
        (&record["pid"], &record["started"]),
        (&kept["pid"], &kept["started"]),
        "the record keeps the process its open kept"
    );
}

/// The terminal-profiles spec's scenarios "A pane closed" and "A pane
/// already gone": an agent whose record names no program
/// is watched by its pane's exit.
#[test]
fn herdrs_watch_hears_its_pane_where_it_reads_no_process() {
    let server = TestServer::start("herdr-pane-watch");
    let profile = server.profile();
    let who = identity(1);
    let pane = opened(&server, &profile, &who, &server.command(&[]));
    let mut written = record_of(&server, &who);
    for field in ["program", "pid", "started"] {
        written
            .as_object_mut()
            .expect("the record's fields")
            .remove(field);
    }
    server
        .records
        .put(&agent_key(&who), &written.to_string())
        .expect("the record without its program");
    let (wake, woken) = counted_wake();
    let watch = profile.watch(&who, wake);
    assert_eq!(
        watch.heard(),
        Heard::Nothing,
        "the watch while its pane stands"
    );
    server.herdr(&["pane", "close", &pane.id]);
    assert!(
        woken_within(&woken, Duration::from_secs(5)),
        "the wake once its pane closed"
    );
    assert_eq!(watch.heard(), Heard::Exited { exit: Exit::Ended });
    let (wake, _) = counted_wake();
    assert_eq!(
        profile.watch(&who, wake).heard(),
        Heard::Exited { exit: Exit::Gone },
        "a watch armed once its pane is gone"
    );
}

/// The host user's login shell as a loaded host runs it, slow to come to
/// its prompt, held at a gate until the test lets it go: named `bash`, so
/// the pane's shell runs it with `--noprofile --norc`, it says what it is
/// given, marks that it holds, and waits on the gate by the shell's own
/// `read`, so the pane's foreground holds nothing but the shell and its
/// terminal stays canonical, as it is until a line editor takes it; let
/// go, it becomes bash.
struct HeldShell {
    dir: PathBuf,
    /// The shell, as the host user's login environment names it.
    login: String,
}

impl HeldShell {
    fn new(server: &TestServer, says: &str) -> HeldShell {
        let dir = server.scratch.path("held");
        fs::create_dir_all(&dir).expect("the held shell's folder");
        let gate = dir.join("gate");
        let made = Command::new("mkfifo")
            .arg(&gate)
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "the gate made");
        let says = if says.is_empty() {
            String::new()
        } else {
            format!("printf '%s\\n' '{says}'\n")
        };
        let script = format!(
            "#!/bin/sh\n{says}: > '{}'\nread -r _ < '{}'\nexec bash \"$@\"\n",
            dir.join("holds").display(),
            gate.display()
        );
        let path = dir.join("bash");
        fs::write(&path, script).expect("the held shell written");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755))
            .expect("the held shell made executable");
        HeldShell {
            dir,
            login: path.to_string_lossy().into_owned(),
        }
    }

    /// Whether the shell holds at its gate.
    fn holds(&self) -> bool {
        self.dir.join("holds").exists()
    }

    /// Lets the shell go on to its prompt: the gate opened without
    /// blocking, so a shell that never reads it fails the test rather
    /// than hanging it.
    fn let_go(&self) {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            match fs::OpenOptions::new()
                .write(true)
                .custom_flags(libc::O_NONBLOCK)
                .open(self.dir.join("gate"))
            {
                Ok(mut gate) => {
                    gate.write_all(b"go\n").expect("the gate opened");
                    return;
                }
                Err(error) => {
                    assert!(
                        Instant::now() < deadline,
                        "no shell reads the gate: {error}"
                    );
                    std::thread::sleep(Duration::from_millis(100));
                }
            }
        }
    }
}

/// What open answered for the agent under `who`, opened in the place
/// `fix--one` in a pane whose shell `shell` holds: once open has made the
/// pane, the shell holds at its gate and the pane's screen `shows` as the
/// test asks, the shell is let go, open still under way.
fn opened_once_let_go(
    server: &TestServer,
    profile: &Herdr,
    shell: &HeldShell,
    who: &Identity,
    command: &AgentCommand,
    shows: impl Fn(&str) -> bool,
) -> Opened {
    let place = server.place("fix--one");
    let folder = server.folder();
    std::thread::scope(|scope| {
        let opening =
            scope.spawn(|| profile.open(&place, &folder, command, who, &OpenIn::Own, None));
        server.within(
            "open made no pane whose held shell shows what it says",
            || {
                opening.is_finished()
                    || (shell.holds() && profile.screen(who).is_some_and(|screen| shows(&screen)))
            },
        );
        if opening.is_finished() {
            let opened = opening.join().expect("open answers");
            panic!("open answered {opened:?} while the pane's shell held before its prompt");
        }
        shell.let_go();
        opening.join().expect("open answers")
    })
}

/// Instructions of 20,000 characters, opened in a pane whose shell has
/// not yet come to its prompt, its screen blank and its terminal taking
/// no line past its canonical limit, as under the gate's load on deneb
/// (2026-10-30): open waits for the prompt rather than starting the agent
/// into the shell, and the agent starts with them whole once the shell
/// comes to it.
#[test]
fn instructions_of_twenty_thousand_characters_reach_the_agent_whole() {
    let server = TestServer::start("herdr-long");
    let shell = HeldShell::new(&server, "");
    let profile = server.profile_with_login(&[("SHELL", shell.login.as_str())]);
    let who = identity(1);
    let instructions: String =
        "keep the lockfile exactly as it stands: 'quotes', $HOME, `ticks` and é; "
            .chars()
            .cycle()
            .take(20_000)
            .collect();
    let mut command = server.command(&[]);
    command.args = vec!["--append-system-prompt".into(), instructions.clone()];
    let opened = opened_once_let_go(&server, &profile, &shell, &who, &command, |screen| {
        screen.trim().is_empty()
    });
    assert!(
        matches!(opened, Opened::Opened { .. }),
        "open gave {opened:?}"
    );
    let pane = profile.pane(&who).expect("the pane recorded");
    server.within("the stand-in did not come up waiting", || {
        profile.state(&who) == AgentState::Waiting
    });
    let argv = fs::read(server.scratch.path("log").join(&pane.id).join("argv"))
        .expect("the arguments the agent started with");
    let mut given = b"--append-system-prompt\0".to_vec();
    given.extend(instructions.as_bytes());
    given.push(0);
    let differ = argv.iter().zip(&given).position(|(a, b)| a != b);
    assert!(
        argv == given,
        "the arguments the agent started with differ: {} bytes for {}, first at {differ:?}: {:?}",
        argv.len(),
        given.len(),
        differ.map(|at| String::from_utf8_lossy(
            &argv[at.saturating_sub(20)..(at + 20).min(argv.len())]
        )
        .into_owned())
    );
}

/// The words a shell says as it starts, before its line editor takes the
/// terminal, as macOS's bash says the default shell is now zsh.
const SAYS: &str = "The shell starts.";

/// Instructions past the terminal's canonical limit, 1024 bytes on macOS,
/// and within Linux's, where herdr checks no line.
fn past_the_canonical_limit() -> String {
    "keep the lockfile as it stands; ".repeat(100)
}

/// A shell that says something as it starts and is held before its line
/// editor takes the terminal: open's wait for its first output is over,
/// and herdr answers agent_start_input_failed, the terminal not yet
/// taking the line; open asks again and the agent starts once the shell
/// comes to its prompt.
#[test]
fn a_start_the_terminal_cannot_yet_take_is_asked_again_until_it_can() {
    let server = TestServer::start("herdr-not-yet");
    let shell = HeldShell::new(&server, SAYS);
    let profile = server.profile_with_login(&[("SHELL", shell.login.as_str())]);
    let who = identity(1);
    let mut command = server.command(&[]);
    let instructions = past_the_canonical_limit();
    command.args = vec!["--append-system-prompt".into(), instructions.clone()];
    let opened = opened_once_let_go(&server, &profile, &shell, &who, &command, |screen| {
        screen.contains(SAYS)
    });
    assert!(
        matches!(opened, Opened::Opened { .. }),
        "open gave {opened:?}"
    );
    let pane = profile.pane(&who).expect("the pane recorded");
    server.within("the stand-in did not come up waiting", || {
        profile.state(&who) == AgentState::Waiting
    });
    let argv = fs::read(server.scratch.path("log").join(&pane.id).join("argv"))
        .expect("the arguments the agent started with");
    assert_eq!(
        String::from_utf8_lossy(&argv),
        format!("--append-system-prompt\0{instructions}\0"),
        "the arguments the agent started with"
    );
}

/// A shell that never comes to its prompt within the start's bound: open
/// asks agent start again until the bound, and the start has not come up,
/// with the screen and, on macOS, where herdr checks the line, herdr's
/// words; it is never refused.
#[test]
fn a_shell_never_at_its_prompt_is_not_come_up_and_never_refused() {
    let server = TestServer::start("herdr-never-prompt");
    let shell = HeldShell::new(&server, SAYS);
    let profile = server
        .profile_with_login(&[("SHELL", shell.login.as_str())])
        .with_start_timeout(SHORT_START);
    let mut command = server.command(&[]);
    command.args = vec!["--append-system-prompt".into(), past_the_canonical_limit()];
    let began = Instant::now();
    let answer = profile.open(
        &server.place("fix--one"),
        &server.folder(),
        &command,
        &identity(1),
        &OpenIn::Own,
        None,
    );
    let took = began.elapsed();
    let Opened::NotComeUp { screen } = &answer else {
        panic!("open of a pane whose shell never came to its prompt gave {answer:?}");
    };
    assert!(screen.contains(SAYS), "the screen given: {screen:?}");
    if cfg!(target_os = "macos") {
        assert!(
            screen.contains("agent_start_input_failed"),
            "herdr's words not given: {screen:?}"
        );
        assert!(
            took >= SHORT_START - Duration::from_millis(500),
            "open asked again for only {took:?}"
        );
    }
    assert!(
        took < SHORT_START + Duration::from_secs(10),
        "open waited {took:?}"
    );
}

#[test]
fn a_herdr_call_that_never_answers_is_refused_within_its_bound() {
    let server = TestServer::start("herdr-silent");
    let who = identity(1);
    opened(&server, &server.profile(), &who, &server.command(&[]));
    let profile = server.profile().with_bound(Duration::from_secs(2));
    server.freeze();
    let began = Instant::now();
    let sent = profile.send(&who, "the prompt");
    let took = began.elapsed();
    server.thaw();
    assert!(
        matches!(&sent, Sent::Refused { reason } if reason.contains("within 2 seconds")),
        "a send to a server that does not answer gave {sent:?}"
    );
    assert!(
        took < Duration::from_secs(4),
        "the send waited {took:?} on herdr"
    );
    assert_eq!(START_TIMEOUT, Duration::from_secs(120), "the start's bound");
}

/// Listens at `at` and carries each connection to the server's socket and
/// back, freezing the server just before it hands on the first request
/// that names `method`.
fn freezing_at(server: &TestServer, method: &'static str, at: &Path) {
    let listener = UnixListener::bind(at).expect("the socket that freezes the server");
    let socket = server.socket.clone();
    let pid = server.child.as_ref().expect("the server runs").id() as libc::pid_t;
    let frozen = Arc::new(AtomicBool::new(false));
    std::thread::spawn(move || {
        for client in listener.incoming().map_while(Result::ok) {
            let Ok(server) = UnixStream::connect(&socket) else {
                continue;
            };
            let (Ok(mut answers), Ok(mut asker)) = (server.try_clone(), client.try_clone()) else {
                continue;
            };
            std::thread::spawn(move || {
                let _ = std::io::copy(&mut answers, &mut asker);
                let _ = asker.shutdown(Shutdown::Both);
            });
            let frozen = frozen.clone();
            std::thread::spawn(move || {
                let (mut server, mut requests) = (server, BufReader::new(client));
                let mut request = vec![];
                while requests
                    .read_until(b'\n', &mut request)
                    .is_ok_and(|read| read > 0)
                {
                    let names = String::from_utf8_lossy(&request).contains(method);
                    if names && !frozen.swap(true, SeqCst) {
                        // SAFETY: a signal to the server this test started.
                        unsafe { libc::kill(pid, libc::SIGSTOP) };
                    }
                    if server.write_all(&request).is_err() {
                        break;
                    }
                    request.clear();
                }
                let _ = server.shutdown(Shutdown::Both);
            });
        }
    });
}

/// The terminal-profiles spec's scenario "The pinned herdr answers late":
/// herdr's server frozen as it is asked for the workspace of an agent's
/// open, then let run again. herdr's own client asks its server for its
/// version first, so a server frozen before the open is asked to make
/// nothing; the open goes through a socket that freezes it once the ask to
/// make the workspace comes. The pane's shell is the system's `/bin/sh`, whose environment macOS hides,
/// so there the start is told by the mark that shell made.
#[test]
fn herdr_finds_what_an_unanswered_open_left() {
    let server = TestServer::start("herdr-late");
    let who = identity(1);
    let command = server.command(&[("FLUME_SECRET", "the-late-starts-secret")]);
    let asked = server.scratch.path("late.sock");
    freezing_at(&server, "workspace.create", &asked);
    let folder = server.scratch.path("herdr");
    let profile = Herdr::new(Server::Socket(asked), folder, server.records.clone())
        .with_bound(Duration::from_secs(2))
        .with_login(&[("SHELL".to_string(), "/bin/sh".to_string())]);
    let opened = profile.open(
        &server.place("fix--one"),
        &server.folder(),
        &command,
        &who,
        &OpenIn::Own,
        None,
    );
    server.thaw();
    assert!(
        matches!(&opened, Opened::Unanswered { why } if why.contains("workspace create did not answer within 2 seconds")),
        "an open whose herdr was frozen gave {opened:?}"
    );
    let heard = || profile.watch(&who, Arc::new(|| {})).heard();
    server.within("what the open left was not found", || {
        let heard = heard();
        assert!(
            !matches!(heard, Heard::Exited { .. }),
            "the start was heard {heard:?} while herdr lists {}, {}",
            server.herdr(&["workspace", "list"]),
            server.herdr(&["pane", "list"])
        );
        heard == Heard::Nothing
    });
    server.within("its pane's shell did not come to its prompt", || {
        profile.state(&who) == AgentState::Stopped
    });
    let pane = profile.pane(&who).expect("its pane recorded");
    let (workspace, _) = profile
        .workspace(&server.place("fix--one"))
        .expect("its workspace recorded");
    assert!(
        pane.id.starts_with(&format!("{workspace}:")),
        "{pane:?} is not in {workspace}"
    );
    assert_eq!(profile.close(&who), Closed::Closed);
    let left = server.herdr(&["pane", "list"]);
    let left: Vec<&str> = left["panes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|listed| listed["pane_id"].as_str())
        .collect();
    assert_eq!(left.len(), 1, "the operator's own pane alone: {left:?}");
    assert!(!left.contains(&pane.id.as_str()), "{left:?}");
    assert_eq!(heard(), Heard::Exited { exit: Exit::Gone });
}

/// The stand-in as the agent seam reads it: started once it wrote its
/// mark, a prompt received once it took the prompt's line; it asks
/// nothing and starts no own work.
struct StandIn {
    log: PathBuf,
    program: String,
    terminal: Herdr,
    /// Variables over the stand-in's own, as a test's dialog asks.
    env: BTreeMap<String, String>,
}

impl StandIn {
    fn kept(&self, agent: &Identity, name: &str) -> Option<String> {
        let pane = self.terminal.pane(agent)?;
        fs::read_to_string(self.log.join(pane.id).join(name)).ok()
    }
}

impl Agent for StandIn {
    fn command(
        &self,
        _folder: &str,
        _settings: &Settings,
        _standing: Option<&str>,
        _mode: Option<&str>,
        _own: &BTreeMap<String, serde_json::Value>,
        _holds: &flume_seams::Held,
        _resume: Option<&str>,
        _env: &BTreeMap<String, String>,
        _place: &PlaceRef,
        _identity: &Identity,
        _secret: &Secret,
        prompt: &str,
    ) -> AgentCommand {
        let mut env = BTreeMap::from([
            (
                "STAND_IN_LOG".to_string(),
                self.log.to_string_lossy().into_owned(),
            ),
            ("PATH".to_string(), "/usr/bin:/bin".to_string()),
        ]);
        env.extend(self.env.clone());
        AgentCommand {
            session: Default::default(),
            unwritten: None,
            program: self.program.clone(),
            args: vec![],
            env,
            prompt_args: vec![prompt.into()],
            folder_trust: None,
            kind: Some("claude".into()),
            files: BTreeMap::new(),
            launcher: vec![],
            hold: vec![],
        }
    }

    fn started(&self, _folder: &str, agent: &Identity) -> Reading {
        match self.kept(agent, "started") {
            Some(_) => Reading::Yes,
            None => Reading::No,
        }
    }

    fn received(&self, _folder: &str, agent: &Identity, text: &str) -> Received {
        let record = format!("/stand-in/{agent}");
        match self.kept(agent, "got") {
            Some(got) if got.lines().any(|line| line == text) => Received::Received { record },
            _ => Received::NotReceived { record },
        }
    }

    fn asking(&self, _folder: &str, _agent: &Identity) -> Reading {
        Reading::No
    }

    fn own_work(&self, _folder: &str, _agent: &Identity) -> Reading {
        Reading::No
    }

    fn last_words(&self, _folder: &str, _agent: &Identity) -> Option<String> {
        None
    }

    fn stop_short(&self, _agent: &Identity) -> String {
        "to stop short, run flume needs".into()
    }

    fn stop_short_to(&self) -> String {
        "name it by flume needs --to".into()
    }

    /// Started, received, asking, own work and last words, read
    /// from its own marks, as the commands' stand-in reads them, so the
    /// core reads none of them from its terminal; and none of the rest.
    fn parts(&self) -> Parts {
        Parts::of(&[
            Part::Started,
            Part::Received,
            Part::Asking,
            Part::OwnWork,
            Part::LastWords,
        ])
    }

    fn guard(&self, _folder: &str, _agent: &Identity) -> Guarded {
        Guarded::NotOffered
    }
}

/// A repository of the scratch's bound in `world`'s fakes, with `stages`
/// as the kind `two`, each run by the stand-in.
fn bound(server: &TestServer, world: &World, stages: Vec<Stage>) -> String {
    bound_with(server, world, stages, &[])
}

/// A repository of the scratch's bound in `world`'s fakes, with `stages`
/// as the kind `two`, each run by the stand-in with `env` over its own.
fn bound_with(
    server: &TestServer,
    world: &World,
    stages: Vec<Stage>,
    env: &[(&str, &str)],
) -> String {
    let repository = server
        .scratch
        .path("repository")
        .to_string_lossy()
        .into_owned();
    world.git.init(&repository, "main");
    world.kinds.set_binding(
        &repository,
        Binding {
            place: Some("trees".into()),
            change: Some("plans".into()),
            merge_queue: Some("queue".into()),
            claims: None,
        },
    );
    let stages = stages
        .into_iter()
        .map(|mut stage| {
            stage.agents = vec![Settings {
                program: Some("stand-in".into()),
                ..Settings::default()
            }];
            stage
        })
        .collect();
    world
        .kinds
        .set_kinds(&repository, vec![kind("two", false, stages)]);
    world.resolver.bind_agent(
        "stand-in",
        Arc::new(StandIn {
            log: server.scratch.path("log"),
            program: server.scratch.path("bin/claude").to_string_lossy().into(),
            terminal: server.profile(),
            env: env
                .iter()
                .map(|(name, value)| (name.to_string(), value.to_string()))
                .collect(),
        }),
    );
    world
        .place
        .locate_under(&server.scratch.path("data/flume").to_string_lossy());
    fs::create_dir_all(place_of(world, &repository).0).expect("the place's directory");
    repository
}

/// The place `two--one` of `repository`, where `world`'s fake place makes
/// it.
fn place_of(world: &World, repository: &str) -> PlaceId {
    PlaceId::new(
        world
            .place
            .location(repository, "two--one")
            .expect("the place's location"),
    )
}

/// An engine over `world`'s fakes with herdr for its terminal, the
/// host's multiplexer and the resolver's `herdr`, the store in the
/// scratch's state directory and the host's own clock.
fn engine(server: &TestServer, world: &World) -> Engine {
    let state = server.scratch.path("state/flume");
    let herdr: Arc<dyn Terminal> = Arc::new(server.profile());
    world.resolver.with_terminal(NAME, herdr.clone());
    let config = HostConfig {
        terminal: Some(NAME.into()),
        ..HostConfig::default()
    };
    Engine::new(
        world.resolver.clone(),
        herdr,
        Arc::new(StateDir::at(&state)),
        world.drives.clone(),
        world.history.clone(),
        // The command's environment names a recipient, so a launch from
        // no pane is taken
        // (a-launch-carries-its-callers-settings-holds-recipients-and-mark).
        Arc::new(RealHost::new(&state, config, Some("caller".into()))),
        world.defaults.clone(),
    )
    // One flume host runs the test's every step.
    .with_held_states(world.store.states())
    .with_fetcher(world.fetcher.clone())
}

fn stage_state(server: &TestServer, world: &World, place: &PlaceId, name: &str) -> StageState {
    match engine(server, world).status(Some(place)) {
        Answer::Status { places, .. } => places[0]
            .stages
            .iter()
            .find(|stage| stage.name == name)
            .map(|stage| stage.state)
            .expect("the stage"),
        other => panic!("status answered {other:?}"),
    }
}

/// The kind `two` launched as `two--one` in the scratch repository and
/// settled until its first stage has begun.
fn begun(server: &TestServer, world: &World, repository: &str) -> PlaceId {
    let answer = engine(server, world).launch(&Launch {
        repository: repository.into(),
        kind: "two".into(),
        name: "one".into(),
        base: "main".into(),
        brief: Some("fix the bug".into()),
        ..Launch::default()
    });
    assert!(answer.refusal().is_none(), "the launch: {answer:?}");
    let id = place_of(world, repository);
    let deadline = Instant::now() + Duration::from_secs(60);
    while stage_state(server, world, &id, "code") != StageState::Begun {
        assert!(
            Instant::now() < deadline,
            "the code stage did not begin: {:?}",
            stage_state(server, world, &id, "code")
        );
        engine(server, world).settle(Some(&id));
    }
    id
}

#[test]
fn the_row_follows_the_line() {
    // The row follows the line: a change's repeating code stage keeps working
    // while the change at its head goes from 2 tasks ticked of 5 to 3; the
    // settle then reports the pane's title and its row as the token `flume`,
    // the short form of the place's line, against the pinned herdr's server,
    // and the next settle, with nothing changed, reports nothing.
    const FIVE: &[(&str, &str, usize)] = &[("1", "One", 4), ("2", "Two", 1)];
    let server = TestServer::start("herdr-row");
    let world = World::new();
    let mut code = stage(
        "code",
        Some(Deliverable::TasksTicked),
        "{{brief}} {{needs}}",
    );
    code.repeats = true;
    let repository = bound(&server, &world, vec![code]);
    // Its change is written on its branch, then code is ended and started
    // again at the head that holds it, at its first group.
    let answer = engine(&server, &world).launch(&Launch {
        repository: repository.clone(),
        kind: "two".into(),
        name: "one".into(),
        base: "main".into(),
        brief: Some("build it".into()),
        ..Launch::default()
    });
    assert!(answer.refusal().is_none(), "the launch: {answer:?}");
    let id = place_of(&world, &repository);
    let at = world
        .git
        .commit(&repository, "two/one", &["plans/one/tasks.md"]);
    world
        .change
        .set(&repository, &at, "one", FakeChange::groups(FIVE, 2));
    let stopped = engine(&server, &world).stop(&id, true);
    assert!(stopped.refusal().is_none(), "the stop: {stopped:?}");
    let retried = engine(&server, &world).retry(&id, Retry::Stage("code".into()), None, false);
    assert!(retried.refusal().is_none(), "the retry: {retried:?}");
    let deadline = Instant::now() + Duration::from_secs(60);
    while stage_state(&server, &world, &id, "code") != StageState::Begun {
        assert!(
            Instant::now() < deadline,
            "the code stage did not begin: {:?}",
            stage_state(&server, &world, &id, "code")
        );
        engine(&server, &world).settle(Some(&id));
    }
    let who = Identity {
        repository: flume_core::repository_id(&format!("{repository}/.git")),
        place: "two--one".into(),
        stage: "code".into(),
        start: 2,
        resume: 0,
    };
    let pane = server.profile().pane(&who).expect("the pane recorded");
    server.report(&pane, "working");
    let calls = server.scratch.path("calls");
    let logging = server.scratch.path("logging-herdr");
    fs::write(
        &logging,
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nexec herdr \"$@\"\n",
            calls.display()
        ),
    )
    .expect("the logging herdr");
    fs::set_permissions(&logging, fs::Permissions::from_mode(0o755))
        .expect("the logging herdr made executable");
    let state = server.scratch.path("state/flume");
    let settle = || {
        let herdr: Arc<dyn Terminal> = Arc::new(server.profile().with_program(&logging));
        world.resolver.with_terminal(NAME, herdr.clone());
        Engine::new(
            world.resolver.clone(),
            herdr,
            Arc::new(StateDir::at(&state)),
            world.drives.clone(),
            world.history.clone(),
            Arc::new(RealHost::new(
                &state,
                HostConfig {
                    terminal: Some(NAME.into()),
                    ..HostConfig::default()
                },
                None,
            )),
            world.defaults.clone(),
        )
        .with_held_states(world.store.states())
        .with_fetcher(world.fetcher.clone())
        .settle(Some(&id));
        let reports: Vec<String> = fs::read_to_string(&calls)
            .unwrap_or_default()
            .lines()
            .filter(|call| call.contains("report-metadata"))
            .map(String::from)
            .collect();
        let _ = fs::remove_file(&calls);
        reports
    };
    settle();
    let head = world
        .git
        .commit(&repository, "two/one", &["plans/one/tasks.md"]);
    world
        .change
        .set(&repository, &head, "one", FakeChange::groups(FIVE, 3));
    let row = "code 1/2 · run 2 · tasks 3/5 · working";
    let reports = settle();
    assert!(
        reports.contains(&format!(
            "pane report-metadata {} --source flume --title code 1/2 · working --display-agent two--one --token flume={row}",
            pane.id
        )),
        "the settle's reports: {reports:?}"
    );
    assert_eq!(
        server.herdr(&["pane", "get", &pane.id])["pane"]["tokens"]["flume"].as_str(),
        Some(row),
        "the pane's row"
    );
    assert_eq!(
        settle(),
        Vec::<String>::new(),
        "the reports of a settle that changed nothing"
    );
}

#[test]
fn a_quiet_pane_with_nothing_delivered_is_not_ended() {
    let server = TestServer::start("herdr-quiet");
    let world = World::new();
    let repository = bound(
        &server,
        &world,
        vec![stage(
            "code",
            Some(Deliverable::Commits),
            "{{brief}} {{needs}}",
        )],
    );
    let id = begun(&server, &world, &repository);
    let code = Identity {
        repository: flume_core::repository_id(&format!("{repository}/.git")),
        place: "two--one".into(),
        stage: "code".into(),
        start: 1,
        resume: 0,
    };
    let pane = server.profile().pane(&code).expect("the pane recorded");
    for _ in 0..3 {
        engine(&server, &world).settle(Some(&id));
    }
    assert_eq!(
        stage_state(&server, &world, &id, "code"),
        StageState::Begun,
        "a quiet stage with nothing delivered (39, I1)"
    );
    assert!(
        server.try_herdr(&["pane", "get", &pane.id]).is_ok(),
        "the quiet agent's pane was closed"
    );
    assert_eq!(
        server.profile().state(&code),
        AgentState::Waiting,
        "the agent"
    );
}

#[test]
fn s42_a_finished_turn_nobody_looked_at_delivers_and_the_next_stage_starts() {
    let server = TestServer::start("herdr-done");
    let world = World::new();
    let repository = bound(
        &server,
        &world,
        vec![
            stage("code", Some(Deliverable::Commits), "{{brief}} {{needs}}"),
            stage("review", Some(Deliverable::Commits), "{{brief}} {{needs}}"),
        ],
    );
    let id = begun(&server, &world, &repository);
    let code = Identity {
        repository: flume_core::repository_id(&format!("{repository}/.git")),
        place: "two--one".into(),
        stage: "code".into(),
        start: 1,
        resume: 0,
    };
    let pane = server.profile().pane(&code).expect("the pane recorded");
    server.report(&pane, "working");
    world.git.commit(&repository, "two/one", &["fix.rs"]);
    server.report(&pane, "idle");
    server.within("herdr did not read the finished turn done", || {
        server.status(&pane).as_deref() == Some("done")
    });
    engine(&server, &world).settle(Some(&id));
    assert_eq!(
        stage_state(&server, &world, &id, "code"),
        StageState::Delivered,
        "the code stage"
    );
    assert!(
        server.try_herdr(&["pane", "get", &pane.id]).is_err(),
        "the code stage's agent was not ended"
    );
    assert!(
        matches!(
            stage_state(&server, &world, &id, "review"),
            StageState::Starting | StageState::Started | StageState::Begun
        ),
        "the review stage did not start"
    );
}

#[test]
fn a_launch_and_a_retry_each_send_their_agents_prompt_with_no_settle() {
    // On deneb a retry's agent came up ready in herdr and sat with no
    // prompt until a settle by hand: the watch's settle had sent it while
    // the retry still opened the agent, into a program not yet reading
    // its input. The command that opens an agent now sends its prompt
    // once its open answers, and nothing else sends while it opens, so
    // each agent here takes its prompt with no settle run
    // (flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt).
    let server = TestServer::start("herdr-sent");
    let world = World::new();
    let repository = bound(
        &server,
        &world,
        vec![stage(
            "code",
            Some(Deliverable::Commits),
            "{{brief}} {{needs}}",
        )],
    );
    let answer = engine(&server, &world).launch(&Launch {
        repository: repository.clone(),
        kind: "two".into(),
        name: "one".into(),
        base: "main".into(),
        brief: Some("fix the bug".into()),
        ..Launch::default()
    });
    assert!(answer.refusal().is_none(), "the launch: {answer:?}");
    let id = place_of(&world, &repository);
    let code = |start| Identity {
        repository: flume_core::repository_id(&format!("{repository}/.git")),
        place: "two--one".into(),
        stage: "code".into(),
        start,
        resume: 0,
    };
    let took = |pane: &Pane| {
        server
            .kept(&pane.id, "got")
            .iter()
            .any(|line| line.contains("fix the bug"))
    };
    let first = server.profile().pane(&code(1)).expect("the pane recorded");
    server.within("the launch's agent took no prompt", || took(&first));

    // The begun stage's agent is the caller's to end before a retry.
    let stopped = engine(&server, &world).stop(&id, false);
    assert!(stopped.refusal().is_none(), "the stop: {stopped:?}");
    let retried = engine(&server, &world).retry(&id, Retry::Stage("code".into()), None, false);
    assert!(retried.refusal().is_none(), "the retry: {retried:?}");
    let second = server.profile().pane(&code(2)).expect("the pane recorded");
    server.within("the retry's agent took no prompt", || took(&second));
    assert_eq!(
        server.kept(&second.id, "got").len(),
        1,
        "the retry's sendings"
    );
    engine(&server, &world).settle(Some(&id));
    assert_eq!(
        stage_state(&server, &world, &id, "code"),
        StageState::Begun,
        "the code stage at the first settle"
    );
}

/// A dialog as Claude Code draws one for a repository's MCP servers.
const MCP_DIALOG: &str = "New MCP server found in .mcp.json: docs";

/// The place's status, as the engine gives it.
fn place_status(server: &TestServer, world: &World, place: &PlaceId) -> flume_core::PlaceStatus {
    match engine(server, world).status(Some(place)) {
        Answer::Status { mut places, .. } => places.remove(0),
        other => panic!("status answered {other:?}"),
    }
}

/// The kind `two` launched as `two--one` in the scratch repository, its
/// place's id.
fn launched(server: &TestServer, world: &World, repository: &str) -> PlaceId {
    let answer = engine(server, world).launch(&Launch {
        repository: repository.into(),
        kind: "two".into(),
        name: "one".into(),
        base: "main".into(),
        brief: Some("fix the bug".into()),
        ..Launch::default()
    });
    assert!(answer.refusal().is_none(), "the launch: {answer:?}");
    place_of(world, repository)
}

#[test]
fn a_dialog_before_the_prompt_waits_on_a_person_with_its_words() {
    // On deneb a Claude Code agent stopped at its dialog approving a
    // repository's MCP server, before it took any prompt, and flume read
    // its stage never begun, saying nothing of the dialog. A dialog the
    // program shows a person before it takes its prompt now holds the
    // start, starting, the place waiting on a person with the dialog's
    // words for as long as it shows; once answered, the agent starts and
    // takes its prompt
    // (flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it).
    let server = TestServer::start("herdr-dialog");
    let world = World::new();
    let mut code = stage("code", Some(Deliverable::Commits), "{{brief}} {{needs}}");
    code.quiet_limit = Some(1);
    let repository = bound_with(
        &server,
        &world,
        vec![code],
        &[("STAND_IN_DIALOG", MCP_DIALOG)],
    );
    let id = launched(&server, &world, &repository);
    let who = Identity {
        repository: flume_core::repository_id(&format!("{repository}/.git")),
        place: "two--one".into(),
        stage: "code".into(),
        start: 1,
        resume: 0,
    };
    let pane = server.profile().pane(&who).expect("the pane recorded");
    std::thread::sleep(Duration::from_millis(1500));
    engine(&server, &world).settle(Some(&id));
    let status = place_status(&server, &world, &id);
    assert_eq!(
        status.stages[0].state,
        StageState::Starting,
        "the stage past its limit at the dialog: {status:?}"
    );
    let waiting = status
        .waiting_on
        .clone()
        .expect("the place waits on nobody");
    assert_eq!(
        (waiting.act, waiting.why, waiting.stage.as_deref()),
        (Act::Answer, Waits::Dialog, Some("code")),
        "what the place waits on"
    );
    assert!(
        waiting
            .words
            .as_deref()
            .is_some_and(|words| words.contains(MCP_DIALOG)),
        "the dialog's words: {waiting:?}"
    );
    let dialog = status.agent.and_then(|agent| agent.dialog);
    assert!(
        dialog
            .as_deref()
            .is_some_and(|words| words.contains(MCP_DIALOG)),
        "the agent's dialog: {dialog:?}"
    );
    assert!(
        server.kept(&pane.id, "got").is_empty() && server.kept(&pane.id, "events").is_empty(),
        "something was typed into the dialog"
    );

    // A person answers it in the pane.
    server.herdr(&["pane", "send-keys", &pane.id, "enter"]);
    server.within("the stand-in did not take the answer", || {
        server.kept(&pane.id, "events") == vec!["answered".to_string()]
    });
    let deadline = Instant::now() + Duration::from_secs(60);
    while stage_state(&server, &world, &id, "code") != StageState::Begun {
        assert!(
            Instant::now() < deadline,
            "the code stage did not begin: {:?}",
            stage_state(&server, &world, &id, "code")
        );
        engine(&server, &world).settle(Some(&id));
    }
    assert!(
        server
            .kept(&pane.id, "got")
            .iter()
            .any(|line| line.contains("fix the bug")),
        "the agent took no prompt"
    );
    let status = place_status(&server, &world, &id);
    assert_eq!(status.waiting_on, None, "what the place waits on");
}

#[test]
fn an_agent_that_began_after_its_start_read_never_begun_is_begun_and_a_retry_leaves_it() {
    // On deneb a conversation's agent stopped at a dialog herdr read
    // ready, and its start was read never begun; a person answered it and
    // the agent began, but flume still held the stage never begun, and the
    // operator's retry ended the working session. The stage is now begun
    // once its agent says it started, and a retry is refused, forced or
    // not, naming the agent and the stop that ends it first
    // (flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it).
    // Something at the dialog holds the agent at work from its open on:
    // flume ends the agent of a start closed never begun once it is quiet,
    // so only one that is not quiet is there for a person to answer
    // (a-start-holds-room-only-while-its-agent-lives,
    // flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
    let server = TestServer::start("herdr-began");
    let world = World::new();
    let mut talk = stage("talk", None, "{{brief}} {{needs}}");
    talk.quiet_limit = Some(1);
    let repository = bound_with(
        &server,
        &world,
        vec![talk],
        &[
            ("STAND_IN_DIALOG", MCP_DIALOG),
            ("STAND_IN_DIALOG_SEEN", "no"),
        ],
    );
    let id = launched(&server, &world, &repository);
    let who = Identity {
        repository: flume_core::repository_id(&format!("{repository}/.git")),
        place: "two--one".into(),
        stage: "talk".into(),
        start: 1,
        resume: 0,
    };
    let pane = server.profile().pane(&who).expect("the pane recorded");
    server.report(&pane, "working");
    std::thread::sleep(Duration::from_millis(1500));
    engine(&server, &world).settle(Some(&id));
    assert_eq!(
        stage_state(&server, &world, &id, "talk"),
        StageState::NeverBegun,
        "a start at a dialog herdr reads working, past its limit"
    );
    engine(&server, &world).settle(Some(&id));
    assert!(
        server.try_herdr(&["pane", "get", &pane.id]).is_ok(),
        "a settle ended the agent herdr reads working"
    );

    // A person answers the dialog, and the agent says it started.
    server.herdr(&["pane", "send-keys", &pane.id, "enter"]);
    server.within("the stand-in did not take the answer", || {
        server.kept(&pane.id, "events") == vec!["answered".to_string()]
    });
    let deadline = Instant::now() + Duration::from_secs(60);
    while stage_state(&server, &world, &id, "talk") != StageState::Begun {
        assert!(
            Instant::now() < deadline,
            "the talk stage did not begin: {:?}",
            stage_state(&server, &world, &id, "talk")
        );
        engine(&server, &world).settle(Some(&id));
    }
    assert!(
        server
            .kept(&pane.id, "got")
            .iter()
            .any(|line| line.contains("fix the bug")),
        "the agent took no prompt"
    );
    assert_eq!(
        place_status(&server, &world, &id).waiting_on,
        None,
        "what the place waits on"
    );

    for force in [false, true] {
        let retried = engine(&server, &world).retry(&id, Retry::Current, None, force);
        let reason = retried
            .refusal()
            .unwrap_or_else(|| panic!("the retry, forced {force}, was taken: {retried:?}"));
        assert!(
            reason.contains(&who.to_string()) && reason.contains("flume stop"),
            "the refusal names not the agent and its stop: {reason}"
        );
    }
    assert!(
        server.try_herdr(&["pane", "get", &pane.id]).is_ok(),
        "the retry ended the working session"
    );
    assert!(
        server
            .profile()
            .pane(&Identity {
                start: 2,
                ..who.clone()
            })
            .is_none(),
        "a second agent was opened"
    );
}

/// flume's binary under the scratch host.
fn flume_under(server: &TestServer, flume: &Path, user: &Path) -> Command {
    let mut command = Command::new(flume);
    for (name, _) in std::env::vars_os() {
        let name = name.to_string_lossy().into_owned();
        if name.starts_with("FLUME_") || name.starts_with("HERDR_") || name.starts_with("REX_") {
            command.env_remove(name);
        }
    }
    command
        .current_dir(server.scratch.path("home"))
        .env("HOME", server.scratch.path("home"))
        .env("XDG_STATE_HOME", server.scratch.path("state"))
        .env("XDG_CONFIG_HOME", server.scratch.path("config"))
        .env("XDG_DATA_HOME", server.scratch.path("data"))
        .env(crate::common::resident::USER_SCRATCH, user)
        .stdin(Stdio::null());
    command
}

/// The scratch host's flume host, `flume host` as a host's service
/// manager runs it under herdr's environment, served through
/// weir-resident's kit, which answers status.
fn resident_under(server: &TestServer, flume: &Path) -> crate::common::flume_host::FlumeHost {
    let user = crate::common::resident::user_scratch_of(&server.scratch.path("state"));
    let mut command = flume_under(server, flume, &user);
    command.args(["host", "--every", SETTLES_EVERY]);
    crate::common::flume_host::FlumeHost::serve(command, user, weir_resident::kit::LIMIT)
}

/// The watch's bound of the setup's flume host: a settle each second, so
/// a herdr server's stop, a change flume host does not see, reaches the
/// status it keeps at its next settle
/// (flume-host-answers-status-from-the-status-it-keeps).
const SETTLES_EVERY: &str = "1s";

/// `flume status --json` under the scratch host, the herdr terminal
/// bound, its terminal setup, as its resident answers it.
fn terminal_setup(server: &TestServer, flume: &Path) -> Value {
    let user = crate::common::resident::user_scratch_of(&server.scratch.path("state"));
    let output = flume_under(server, flume, &user)
        .args(["status", "--json"])
        .output()
        .expect("flume runs");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "flume status: {text}");
    let answer: Value = serde_json::from_str(text.trim()).expect("status's JSON");
    answer["status"]["host"]["terminal_setup"].clone()
}

#[test]
fn a_startups_setup_is_given_by_status_while_its_server_runs() {
    // The plugin's startup, run as herdr runs it at the pinned herdr's server's
    // start, reads a herdr configuration that binds no key to the popup and
    // names no row of flume's, writes what it lacks into setup.json with the
    // server's socket, and exits; `flume status --json` gives those words as
    // the host's terminal setup while the server runs, and none once it has
    // stopped and flume host has settled since: flume host does not see a
    // server stop, so the stop reaches the status it keeps at its next settle
    // (flume-host-answers-status-from-the-status-it-keeps).
    let mut server = TestServer::start("setup");
    let flume = Path::new(env!("CARGO_BIN_EXE_flume"));
    let _resident = resident_under(&server, flume);
    let plugin = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../plugins/herdr")
        .canonicalize()
        .expect("the herdr plugin");
    let plugin_state = server.scratch.path("state/herdr/plugins/agentplot.flume");
    fs::create_dir_all(server.scratch.path("config/flume")).expect("flume's configuration");
    fs::write(
        server.scratch.path("config/flume/config.toml"),
        "[host]\nmultiplexer = \"herdr\"\n",
    )
    .expect("flume's configuration");
    let herdr_config = server.scratch.path("herdr.toml");
    fs::write(
        &herdr_config,
        "[[keys.command]]\nkey = \"prefix+m\"\ntype = \"plugin_action\"\ncommand = \"agentplot.sluice.board\"\n",
    )
    .expect("herdr's configuration");
    let path = format!(
        "{}:{}",
        flume.parent().expect("flume's folder").display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let mut command = Command::new("sh");
    for (name, _) in std::env::vars_os() {
        let name = name.to_string_lossy().into_owned();
        if name.starts_with("FLUME_") || name.starts_with("HERDR_") || name.starts_with("REX_") {
            command.env_remove(name);
        }
    }
    let ran = command
        .arg(plugin.join("bin/startup.sh"))
        .current_dir(server.scratch.path("home"))
        .env("PATH", path)
        .env("HOME", server.scratch.path("home"))
        .env("XDG_STATE_HOME", server.scratch.path("state"))
        .env("XDG_CONFIG_HOME", server.scratch.path("config"))
        .env("XDG_DATA_HOME", server.scratch.path("data"))
        .env("HERDR_PLUGIN_ROOT", &plugin)
        .env("HERDR_PLUGIN_STATE_DIR", &plugin_state)
        .env("HERDR_SOCKET_PATH", &server.socket)
        .env("HERDR_BIN_PATH", herdr_program())
        .env("HERDR_CONFIG_PATH", &herdr_config)
        .stdin(Stdio::null())
        .output()
        .expect("the startup runs");
    assert!(
        ran.status.success(),
        "the startup: {}",
        String::from_utf8_lossy(&ran.stderr)
    );
    let written: Value = fs::read_dir(plugin_state.join("servers"))
        .expect("the plugin's servers")
        .filter_map(Result::ok)
        .find_map(|server| fs::read_to_string(server.path().join("setup.json")).ok())
        .and_then(|text| serde_json::from_str(&text).ok())
        .expect("setup.json");
    assert_eq!(
        written["socket"].as_str(),
        Some(server.socket.to_string_lossy().as_ref()),
        "the server's socket in setup.json"
    );
    let lacking = written["lacking"].clone();
    let file = herdr_config.display().to_string();
    let words: Vec<&str> = lacking
        .as_array()
        .expect("an array")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(words.len(), 2, "{lacking}");
    assert!(
        words[0].contains(&file) && words[0].contains("binds no key to flume's places"),
        "{}",
        words[0]
    );
    assert!(
        words[1].contains(&file) && words[1].contains("\"$flume\""),
        "{}",
        words[1]
    );
    assert_eq!(terminal_setup(&server, flume), lacking);
    server.stop();
    let limit = Instant::now() + weir_resident::kit::LIMIT;
    let mut setup = terminal_setup(&server, flume);
    while setup != Value::Array(vec![]) && Instant::now() < limit {
        std::thread::sleep(Duration::from_millis(200));
        setup = terminal_setup(&server, flume);
    }
    assert_eq!(
        setup,
        Value::Array(vec![]),
        "the setup once the server stopped and flume host settled"
    );
}

/// A lease an earlier release's watch kept on server `1` under `plugin`,
/// renewed `ago` seconds before now by this process, as that watch wrote
/// it; this release reads none.
fn lease_renewed(plugin: &Path, ago: u64) {
    let server = plugin.join("servers/1");
    fs::create_dir_all(&server).expect("the plugin's server state");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("the clock")
        .as_secs();
    fs::write(
        server.join("watch.lease"),
        format!("{} {}\n", std::process::id(), now - ago),
    )
    .expect("the lease");
}

/// The host's watch and when it lapsed, as status gives them.
fn watch_and_lapse(engine: &Engine) -> (HostWatch, Option<Seconds>) {
    match engine.status(None) {
        Answer::Status { host, .. } => (host.watch, host.watch_lapsed),
        other => panic!("status answered {other:?}"),
    }
}

#[test]
fn unattended_by_the_hosts_watch_alone() {
    // Unattended by the host's watch alone: the herdr profile bound against the
    // pinned herdr's server, the plugin's state holding an earlier release's
    // fresh lease beside it, every herdr command it runs logged; a caller
    // keeping watch with a bound of a minute keeps flume unattended, three
    // minutes with no such settle let it run attended, and no herdr command was
    // run to decide either.
    let server = TestServer::start("watch");
    let world = World::new();
    let plugin = server.scratch.path("plugin");
    lease_renewed(&plugin, 0);
    let calls = server.scratch.path("calls");
    let logging = server.scratch.path("logging-herdr");
    fs::write(
        &logging,
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nexec herdr \"$@\"\n",
            calls.display()
        ),
    )
    .expect("the logging herdr");
    fs::set_permissions(&logging, fs::Permissions::from_mode(0o755))
        .expect("the logging herdr made executable");
    let herdr = server
        .profile()
        .with_plugin(Some(plugin))
        .with_program(&logging);
    let terminal: Arc<dyn Terminal> = Arc::new(herdr);
    world.resolver.with_terminal(NAME, terminal.clone());
    let engine = Engine::new(
        world.resolver.clone(),
        terminal,
        Arc::new(StateDir::at(server.scratch.path("state/flume"))),
        world.drives.clone(),
        world.history.clone(),
        world.host.clone(),
        world.defaults.clone(),
    )
    .with_fetcher(world.fetcher.clone());
    assert_eq!(
        watch_and_lapse(&engine),
        (HostWatch::None, None),
        "no caller keeping watch beside a fresh lease: flume runs attended"
    );
    let settled = engine.settle_every(60);
    assert!(settled.refusal().is_none(), "{settled:?}");
    let began = world.host.now();
    assert_eq!(
        watch_and_lapse(&engine),
        (HostWatch::Bound { seconds: 60 }, None),
        "a caller keeping watch: flume runs unattended"
    );
    world.host.advance(180);
    assert_eq!(
        watch_and_lapse(&engine),
        (HostWatch::None, Some(began + 120)),
        "three minutes with no settle of the watch's: flume runs attended"
    );
    assert_eq!(
        fs::read_to_string(&calls).unwrap_or_default(),
        "",
        "herdr's calls"
    );
}

/// The longer of the two sockets the pinned herdr binds in a named
/// session's folder, `herdr/sessions/<name>` under the session home,
/// beside `herdr.sock`, whatever `HERDR_SOCKET_PATH` or
/// `HERDR_CLIENT_SOCKET_PATH` says.
const CLIENT_SOCKET: &str = "herdr-client.sock";

/// The longest path a socket's address holds on this host, its closing
/// nul left out.
fn socket_path_limit() -> usize {
    // SAFETY: an address of all zeros is a valid `sockaddr_un`.
    let address: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    address.sun_path.len() - 1
}

/// A test's own scratch home of herdr's named sessions, never the host's:
/// a short link in the run's own scratch (`short_folder`), `SLUICE_TMP`
/// under sluice, or in `/tmp` where the sessions' sockets would not fit
/// under that, to a folder of the test's, so two tests may each name a
/// session `work`. Its servers are stopped and its link removed when it
/// is dropped.
struct SessionHome {
    scratch: Scratch,
    link: PathBuf,
}

impl SessionHome {
    /// The home for a test that starts the sessions `names`: refused, with
    /// the bytes, where no folder the run may write leaves a session's
    /// socket room in a socket's address
    /// (a-check-finds-room-in-its-places-scratch-or-fails-naming-what-lacked-it).
    fn new(names: &[&str]) -> SessionHome {
        let scratch = Scratch::new("herdr-sessions");
        fs::create_dir_all(scratch.path("home")).expect("the session home");
        let limit = socket_path_limit();
        let named = format!(
            "c{}-{}",
            std::process::id(),
            LINKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        );
        let socket = |folder: &Path, name: &str| {
            folder
                .join(&named)
                .join(format!("herdr/sessions/{name}/{CLIENT_SOCKET}"))
        };
        let fits = |folder: &Path| {
            names
                .iter()
                .all(|name| socket(folder, name).as_os_str().len() <= limit)
        };
        let linked = |folder: &Path| {
            let link = folder.join(&named);
            let _ = fs::remove_file(&link);
            std::os::unix::fs::symlink(scratch.path("home"), &link).map(|()| link)
        };
        // The temporary folder where the sessions' sockets fit under it,
        // else `/tmp` where the run may write there, as a run whose
        // temporary folder is long needs.
        let short = short_folder();
        let link = [short.clone(), PathBuf::from("/tmp")]
            .iter()
            .filter(|folder| fits(folder))
            .find_map(|folder| linked(folder).ok())
            .unwrap_or_else(|| {
                let sockets = names
                    .iter()
                    .map(|name| {
                        let socket = socket(&short, name);
                        format!("{}, {} bytes", socket.display(), socket.as_os_str().len())
                    })
                    .collect::<Vec<_>>()
                    .join("; ");
                panic!(
                    "no folder this run may write, {} or /tmp, leaves herdr's sessions {} room \
                     within the {limit} bytes a socket's path holds on this host: {sockets}",
                    short.display(),
                    names.join(", ")
                )
            });
        SessionHome { scratch, link }
    }

    fn path(&self) -> &Path {
        &self.link
    }

    /// herdr's answer for `args`, run under this home, on the server at
    /// `socket` where one is named.
    fn herdr(&self, socket: Option<&Path>, args: &[&str]) -> Value {
        self.try_herdr(socket, args)
            .unwrap_or_else(|words| panic!("herdr {}: {words}", args.join(" ")))
    }

    /// herdr's answer for `args`, run under this home, on the server at
    /// `socket` where one is named, or its words.
    fn try_herdr(&self, socket: Option<&Path>, args: &[&str]) -> Result<Value, String> {
        let mut command = Command::new("herdr");
        command.args(args);
        for (name, _) in std::env::vars_os() {
            if name.to_string_lossy().starts_with("HERDR_") {
                command.env_remove(name);
            }
        }
        command
            .env(SESSION_HOME, &self.link)
            .env("HOME", self.scratch.path("home"));
        if let Some(socket) = socket {
            command.env("HERDR_SOCKET_PATH", socket);
        }
        let output = command
            .stdin(Stdio::null())
            .output()
            .map_err(|error| error.to_string())?;
        let text = String::from_utf8_lossy(&output.stdout).into_owned();
        match serde_json::from_str::<Value>(text.trim()) {
            Ok(answer) if answer.get("result").is_some() => Ok(answer["result"].clone()),
            Ok(answer) => Ok(answer),
            _ if output.status.success() => Ok(Value::String(text)),
            _ => Err(format!("{text}{}", String::from_utf8_lossy(&output.stderr))),
        }
    }

    /// The sessions herdr lists running under this home, by name, with
    /// their sockets.
    fn running(&self) -> BTreeMap<String, PathBuf> {
        self.try_herdr(None, &["session", "list", "--json"])
            .unwrap_or_default()["sessions"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|session| session["running"] == Value::Bool(true))
            .filter_map(|session| {
                Some((
                    session["name"].as_str()?.to_string(),
                    PathBuf::from(session["socket_path"].as_str()?),
                ))
            })
            .collect()
    }

    /// The socket of the session `name`'s server under this home, started
    /// headless where none runs, as a host's own session runs: with
    /// nothing on its `PATH` but herdr's own folder and the system's, the
    /// scratch's home and its shell that reads no startup file of the
    /// host's.
    fn start(&self, server: &TestServer, name: &str) -> PathBuf {
        if let Some(socket) = self.running().remove(name) {
            return socket;
        }
        let program = herdr_program();
        let path = format!(
            "{}:/usr/bin:/bin",
            program.parent().expect("herdr's folder").display()
        );
        let mut command = Command::new(&program);
        // In a process group of its own, as the profile starts it.
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        let child = command
            .args(["--session", name, "server"])
            .env_clear()
            .env("PATH", path)
            .env("HOME", server.scratch.path("home"))
            .env("SHELL", server.scratch.path("bin/shell"))
            .env("TERM", "xterm-256color")
            .env("LANG", "en_US.UTF-8")
            .env(SESSION_HOME, &self.link)
            .current_dir(server.scratch.path("home"))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("herdr's session server starts");
        // Stopped through its socket when the home is dropped.
        drop(child);
        let deadline = Instant::now() + Duration::from_secs(20);
        loop {
            if let Some(socket) = self.running().remove(name) {
                return socket;
            }
            assert!(
                Instant::now() < deadline,
                "herdr's session {name} did not run"
            );
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    /// The labels herdr lists of `what`, `workspace` or `tab`, on the
    /// server at `socket`.
    fn labels(&self, socket: &Path, what: &str) -> Vec<String> {
        self.herdr(Some(socket), &[what, "list"])[format!("{what}s")]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|listed| listed["label"].as_str().map(str::to_string))
            .collect()
    }
}

impl Drop for SessionHome {
    fn drop(&mut self) {
        for socket in self.running().values() {
            let _ = self.try_herdr(Some(socket), &["server", "stop"]);
        }
        let deadline = Instant::now() + Duration::from_secs(10);
        while !self.running().is_empty() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(100));
        }
        let _ = fs::remove_file(&self.link);
    }
}

/// The first twelve hex digits of `text`'s SHA-256, as the profile names
/// its records.
fn digest(text: &str) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(text.as_bytes())
        .iter()
        .take(6)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[test]
fn the_pinned_herdr_keeps_its_named_sessions_under_the_session_home() {
    // The variable `with_session_home` sets is the one the pinned herdr
    // reads its named sessions' home from.
    let home = SessionHome::new(&[]);
    let listed = home.herdr(None, &["session", "list", "--json"]);
    let default = listed["sessions"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|session| session["default"] == Value::Bool(true))
        .unwrap_or_else(|| panic!("no default session in {listed}"));
    assert_eq!(
        default["session_dir"].as_str().map(PathBuf::from),
        Some(home.path().join("herdr")),
        "{listed}"
    );
}

#[test]
fn s82_two_streams_sessions_under_herdr() {
    // Each fix's agent in the session the core names, each session's
    // server started headless, its workspace of the base holding the fix's
    // tab and its agent's pane
    // (an-agent-runs-in-its-streams-session-unless-its-settings-name-another-place).
    let server = TestServer::start("herdr-streams");
    let home = SessionHome::new(&["work", "personal"]);
    let profile = server.profile().with_session_home(home.path());
    let mut panes = BTreeMap::new();
    for (session, short) in [("work", "fix--one"), ("personal", "fix--two")] {
        let who = identity_of(short, 1);
        let pane = opened_at(
            &server,
            &profile,
            &server.place(short),
            &who,
            &server.command(&[]),
            &OpenIn::Session {
                name: session.into(),
            },
        );
        panes.insert(session, (short, pane));
    }
    let running = home.running();
    for (session, (short, pane)) in &panes {
        let socket = running
            .get(*session)
            .unwrap_or_else(|| panic!("herdr lists no session {session} running: {running:?}"));
        assert_eq!(&pane.socket, socket, "{short}'s pane's server");
        assert_eq!(
            home.labels(socket, "workspace"),
            vec!["repository main".to_string()],
            "{session}'s workspaces"
        );
        assert_eq!(
            home.labels(socket, "tab"),
            vec![short.to_string()],
            "{session}'s tabs"
        );
        assert_eq!(
            home.herdr(Some(socket), &["pane", "get", &pane.id])["pane"]["pane_id"].as_str(),
            Some(pane.id.as_str()),
            "{short}'s agent's pane in {session}"
        );
    }
    assert!(
        !server.tabs().iter().any(|tab| tab.starts_with("fix--")),
        "a fix's tab in flume's own session: {:?}",
        server.tabs()
    );
}

/// A home for herdr's sessions so long that no session's sockets have room
/// in a socket's address, so herdr refuses to start any.
fn home_without_room(server: &TestServer) -> PathBuf {
    let home = server.scratch.path(&"h".repeat(socket_path_limit()));
    fs::create_dir_all(&home).expect("the home");
    home
}

#[test]
fn drives_of_any_name_open_each_in_a_session_of_its_own() {
    // Two drives whose names differ in one letter that herdr does not take,
    // then an emoji, signs alone and a very long name: each opens, runs and
    // is found again in one session, by the name that its person knows.
    let server = TestServer::start("herdr-any-name");
    let home = SessionHome::new(&["Test-bakery"]);
    let profile = server.profile().with_session_home(home.path());
    let long = "w".repeat(300);
    let names = ["Test bakery", "Test-bakery", "\u{1f950}", "!?", &long];
    let mut sockets = std::collections::BTreeSet::new();
    for (n, name) in names.into_iter().enumerate() {
        let short = format!("fix--n{n}");
        let pane = opened_at(
            &server,
            &profile,
            &server.place(&short),
            &identity_of(&short, 1),
            &server.command(&[]),
            &OpenIn::Session { name: name.into() },
        );
        let known = profile.session_name(name);
        assert_eq!(
            home.running().get(&known),
            Some(&pane.socket),
            "{name:?}'s session"
        );
        assert_eq!(
            profile.runs(&[Some(name)]),
            vec![SessionRuns::Runs {
                name: known.clone()
            }]
        );
        let command = command_of(profile.attach(Some(name), View::Terminal));
        assert_eq!(command.arguments, ["session", "attach", known.as_str()]);
        assert!(
            matches!(profile.agents_in(Some(name)), AgentsIn::Read { agents } if agents.len() == 1),
            "{name:?}'s agents"
        );
        assert!(
            sockets.insert(pane.socket),
            "{name:?} shares another's session"
        );
    }
    assert_eq!(profile.session_name("Test-bakery"), "Test-bakery");
    assert_eq!(home.running().len(), names.len(), "{:?}", home.running());
}

#[test]
fn a_session_herdr_refuses_refuses_the_open_in_its_words() {
    // The session is herdr's to refuse, and nothing of flume's is left open.
    let server = TestServer::start("herdr-bad-session");
    let profile = server
        .profile()
        .with_session_home(home_without_room(&server));
    let place = server.place("fix--one");
    let who = identity(1);
    let opened = profile.open(
        &place,
        &server.folder(),
        &server.command(&[]),
        &who,
        &OpenIn::Session { name: "w".into() },
        None,
    );
    let Opened::Refused { reason } = opened else {
        panic!("open gave {opened:?}");
    };
    assert!(
        reason.contains("herdr refused the session w: ") && reason.contains("sun_path"),
        "the refusal is not herdr's: {reason}"
    );
    assert_eq!(profile.pane(&who), None, "the agent's pane recorded");
    assert_eq!(profile.tabs(&place), vec![], "a tab recorded");
    assert_eq!(profile.workspaces(&place), vec![], "a workspace recorded");
    assert!(
        !server.tabs().contains(&"fix--one".to_string()),
        "a tab made in flume's own session"
    );
}

#[test]
fn a_place_tidied_in_two_sessions_closes_its_tab_and_workspace_in_each() {
    // A place whose first agent opened in flume's own session and its next
    // in its stream's, `work`
    // (when-a-place-goes-what-the-terminal-made-for-it-goes-and-nothing-a-person-put-there).
    let server = TestServer::start("herdr-two-tidy");
    let home = SessionHome::new(&["work"]);
    let profile = server.profile().with_session_home(home.path());
    let place = server.place("fix--one");
    opened_in(
        &server,
        &profile,
        &place,
        &identity(1),
        &server.command(&[]),
    );
    let pane = opened_at(
        &server,
        &profile,
        &place,
        &identity(2),
        &server.command(&[]),
        &OpenIn::Session {
            name: "work".into(),
        },
    );
    assert_eq!(profile.tabs(&place).len(), 2, "the place's tabs");
    assert_eq!(profile.workspaces(&place).len(), 2, "the base's workspaces");
    let tidy = profile.tidy(&place);
    assert!(tidy.kept.is_empty(), "kept: {tidy:?}");
    let mut closed = tidy.closed.clone();
    closed.sort();
    assert_eq!(
        closed,
        vec![
            "the tab fix--one".to_string(),
            "the tab fix--one".to_string(),
            "the workspace repository main".to_string(),
            "the workspace repository main".to_string(),
        ],
        "{tidy:?}"
    );
    assert!(
        !server.workspaces().contains(&"repository main".to_string())
            && !server.tabs().contains(&"fix--one".to_string()),
        "flume's own session keeps the place: {:?} {:?}",
        server.workspaces(),
        server.tabs()
    );
    assert!(
        home.labels(&pane.socket, "workspace").is_empty(),
        "work keeps the place's workspace"
    );
    assert_eq!(profile.tabs(&place), vec![], "the tabs' records");
    assert_eq!(
        profile.workspaces(&place),
        vec![],
        "the workspaces' records"
    );
    assert_eq!(profile.kept(), Vec::<String>::new(), "kept");
}

/// The pinned herdr's full path, as attach is to give it, the links on
/// the way read.
fn pinned_herdr(command: &ViewCommand) -> (PathBuf, PathBuf) {
    (
        Path::new(&command.program)
            .canonicalize()
            .unwrap_or_else(|error| panic!("{}: {error}", command.program)),
        herdr_program(),
    )
}

/// The command attach answered, or a panic naming the answer.
fn command_of(attached: Attached) -> ViewCommand {
    match attached {
        Attached::Command { command } => command,
        other => panic!("attach gave {other:?}"),
    }
}

#[test]
fn a_streams_session_not_yet_running_is_started_for_attach() {
    // The session's server started headless, and the command the pinned
    // herdr's full path with `session attach w` and the scratch home.
    let server = TestServer::start("herdr-attach");
    let home = SessionHome::new(&["w"]);
    let profile = server.profile().with_session_home(home.path());
    assert_eq!(home.running().get("w"), None, "w runs before attach");
    let command = command_of(profile.attach(Some("w"), View::Terminal));
    assert!(
        home.running().contains_key("w"),
        "herdr lists no w running: {:?}",
        home.running()
    );
    let (given, pinned) = pinned_herdr(&command);
    assert_eq!(given, pinned, "the herdr attach names");
    assert!(Path::new(&command.program).is_absolute(), "{command:?}");
    assert_eq!(command.arguments, ["session", "attach", "w"]);
    assert_eq!(
        command.environment,
        BTreeMap::from([(
            SESSION_HOME.to_string(),
            home.path().to_string_lossy().into_owned()
        )])
    );
    assert!(
        !command
            .environment
            .keys()
            .any(|name| name.starts_with("HERDR_")),
        "{command:?}"
    );
}

/// `command` run under a pseudo-terminal of 80 by 24 of the test's own,
/// its own session's leader with the terminal as its controlling one,
/// every `HERDR_*` of the caller's stripped and its environment set; what
/// it writes is kept, for a failure's words.
fn under_a_terminal(command: &ViewCommand) -> (Child, Arc<std::sync::Mutex<Vec<u8>>>) {
    use std::os::fd::{FromRawFd, OwnedFd};
    use std::os::unix::process::CommandExt;
    // SAFETY: the pseudo-terminal's calls each take the descriptor the
    // one before gave, checked; the child's hook calls only setsid and
    // ioctl, which are async-signal-safe.
    unsafe {
        let master = libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY);
        assert!(master >= 0, "a pseudo-terminal");
        assert_eq!(libc::grantpt(master), 0, "grantpt");
        assert_eq!(libc::unlockpt(master), 0, "unlockpt");
        let name = std::ffi::CStr::from_ptr(libc::ptsname(master))
            .to_string_lossy()
            .into_owned();
        let master = OwnedFd::from_raw_fd(master);
        let terminal = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&name)
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        let size = libc::winsize {
            ws_row: 24,
            ws_col: 80,
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        assert_eq!(
            libc::ioctl(
                std::os::fd::AsRawFd::as_raw_fd(&terminal),
                libc::TIOCSWINSZ,
                &size
            ),
            0,
            "the terminal's size set"
        );
        let mut run = Command::new(&command.program);
        run.args(&command.arguments)
            .envs(&command.environment)
            .env("TERM", "xterm-256color")
            .stdin(terminal.try_clone().expect("the terminal"))
            .stdout(terminal.try_clone().expect("the terminal"))
            .stderr(terminal);
        for (variable, _) in std::env::vars_os() {
            if variable.to_string_lossy().starts_with("HERDR_") {
                run.env_remove(variable);
            }
        }
        run.pre_exec(|| {
            libc::setsid();
            libc::ioctl(0, libc::TIOCSCTTY as _, 0);
            Ok(())
        });
        let child = run.spawn().expect("the command attach gave runs");
        let written = Arc::new(std::sync::Mutex::new(vec![]));
        let kept = written.clone();
        std::thread::spawn(move || {
            use std::io::Read;
            let mut master = fs::File::from(master);
            let mut buffer = [0u8; 4096];
            while let Ok(read @ 1..) = master.read(&mut buffer) {
                if let Ok(mut kept) = kept.lock() {
                    kept.extend_from_slice(&buffer[..read]);
                }
            }
        });
        (child, written)
    }
}

#[test]
fn a_client_the_command_runs_attaches_to_its_session() {
    // The command, run under a terminal, is a client still running two
    // seconds on, and herdr lists `w` at the socket attach started, no
    // other server of `w` started.
    let server = TestServer::start("herdr-client");
    let home = SessionHome::new(&["w"]);
    let profile = server.profile().with_session_home(home.path());
    let command = command_of(profile.attach(Some("w"), View::Terminal));
    let started = home.running().get("w").cloned().expect("w running");
    let (mut client, written) = under_a_terminal(&command);
    std::thread::sleep(Duration::from_secs(2));
    let running = client.try_wait().expect("the client read");
    let _ = client.kill();
    let _ = client.wait();
    let written = String::from_utf8_lossy(&written.lock().expect("the output")).into_owned();
    assert_eq!(
        running, None,
        "the client ended within two seconds, writing {written:?}"
    );
    assert_eq!(
        home.running().get("w"),
        Some(&started),
        "w's server after the client"
    );
    assert_eq!(home.running().len(), 1, "{:?}", home.running());
}

#[test]
fn the_own_session_is_attached_by_its_name_or_refused_by_its_socket() {
    // A profile whose own server is the session `flume` attaches it by
    // that name; one whose own server is held by its socket alone refuses,
    // herdr attaching by a session's name.
    let server = TestServer::start("herdr-own");
    let home = SessionHome::new(&[SESSION]);
    let own = Herdr::new(
        Server::Session(SESSION.into()),
        server.scratch.path("herdr-own"),
        server.records_own.clone(),
    )
    .with_bound(BOUND)
    .with_session_home(home.path());
    let command = command_of(own.attach(None, View::Terminal));
    assert_eq!(command.arguments, ["session", "attach", SESSION]);
    assert!(home.running().contains_key(SESSION), "{:?}", home.running());
    let Attached::Refused { reason } = server.profile().attach(None, View::Terminal) else {
        panic!("a socket's own part attached");
    };
    assert!(
        reason.contains("attaches a client by a session's name"),
        "{reason}"
    );
}

#[test]
fn a_session_herdr_refuses_refuses_attach_in_its_words() {
    // As open is refused for it.
    let server = TestServer::start("herdr-attach-bad");
    let profile = server
        .profile()
        .with_session_home(home_without_room(&server));
    let Attached::Refused { reason } = profile.attach(Some("w"), View::Terminal) else {
        panic!("a session herdr refuses attached");
    };
    assert!(
        reason.contains("herdr refused the session w: ") && reason.contains("sun_path"),
        "the refusal is not herdr's: {reason}"
    );
}

#[test]
fn herdrs_app_is_refused_and_starts_no_server() {
    // herdr 0.9.5 has no app of its own.
    let server = TestServer::start("herdr-app");
    let home = SessionHome::new(&["w"]);
    let profile = server.profile().with_session_home(home.path());
    let Attached::Refused { reason } = profile.attach(Some("w"), View::App) else {
        panic!("herdr's app shown");
    };
    assert!(
        reason.contains("herdr 0.9.5 has no app of its own") && reason.contains("herdr-core"),
        "{reason}"
    );
    assert!(home.running().is_empty(), "{:?}", home.running());
}

/// A profile whose own server is the session `flume`, under `home`, the
/// host user's login environment `server`'s scratch home and `/bin/sh`.
fn own_session(server: &TestServer, home: &SessionHome) -> Herdr {
    Herdr::new(
        Server::Session(SESSION.into()),
        server.scratch.path("herdr-own"),
        server.records_own.clone(),
    )
    .with_bound(BOUND)
    .with_login(&[
        (
            "HOME".to_string(),
            server.scratch.path("home").to_string_lossy().into_owned(),
        ),
        ("LANG".to_string(), "en_US.UTF-8".to_string()),
        ("SHELL".to_string(), "/bin/sh".to_string()),
    ])
    .with_session_home(home.path())
    .with_trust_reading(STAND_IN_DRAW, STAND_IN_SETTLE)
}

/// Whether herdr's listing under `home` names a session `name`, running
/// or not.
fn listed(home: &SessionHome, name: &str) -> bool {
    home.herdr(None, &["session", "list", "--json"])["sessions"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|session| session["name"].as_str() == Some(name))
}

#[test]
fn runs_of_a_session_not_listed_reads_not_running_and_leaves_it_so() {
    // runs starts no server, as attach would.
    let server = TestServer::start("herdr-runs-none");
    let home = SessionHome::new(&["w"]);
    let profile = server.profile().with_session_home(home.path());
    assert!(!listed(&home, "w"), "w listed before runs");
    assert_eq!(
        profile.runs(&[Some("w")]),
        vec![SessionRuns::NotRunning { name: "w".into() }]
    );
    assert!(!listed(&home, "w"), "w listed after runs");
    assert!(home.running().is_empty(), "{:?}", home.running());
}

#[test]
fn runs_reads_a_running_session_and_the_own_session_by_its_name() {
    // `w` and the own session `flume`, each started by an agent's open in
    // it, read running, the own by its name.
    let server = TestServer::start("herdr-runs");
    let home = SessionHome::new(&[SESSION, "w"]);
    let profile = own_session(&server, &home);
    opened_in(
        &server,
        &profile,
        &server.place("fix--one"),
        &identity_of("fix--one", 1),
        &server.command(&[]),
    );
    opened_at(
        &server,
        &profile,
        &server.place("fix--two"),
        &identity_of("fix--two", 1),
        &server.command(&[]),
        &OpenIn::Session { name: "w".into() },
    );
    assert_eq!(
        profile.runs(&[Some("w")]),
        vec![SessionRuns::Runs { name: "w".into() }]
    );
    assert_eq!(
        profile.runs(&[None]),
        vec![SessionRuns::Runs {
            name: SESSION.into()
        }]
    );
}

#[test]
fn runs_of_several_sessions_reads_them_in_one_listing() {
    // `w`, `x`, which no listing names, and the own session
    // asked in one call, through a herdr of the test's own that logs each
    // call and runs the pinned herdr, answer from one `session list`.
    let server = TestServer::start("herdr-runs-several");
    let home = SessionHome::new(&[SESSION, "w"]);
    let profile = own_session(&server, &home);
    opened_in(
        &server,
        &profile,
        &server.place("fix--one"),
        &identity_of("fix--one", 1),
        &server.command(&[]),
    );
    opened_at(
        &server,
        &profile,
        &server.place("fix--two"),
        &identity_of("fix--two", 1),
        &server.command(&[]),
        &OpenIn::Session { name: "w".into() },
    );
    let calls = server.scratch.path("calls");
    let logging = server.scratch.path("logging-herdr");
    fs::write(
        &logging,
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nexec herdr \"$@\"\n",
            calls.display()
        ),
    )
    .expect("the logging herdr");
    fs::set_permissions(&logging, fs::Permissions::from_mode(0o755))
        .expect("the logging herdr made executable");
    let logged = own_session(&server, &home).with_program(&logging);
    assert_eq!(
        logged.runs(&[Some("w"), Some("x"), None]),
        vec![
            SessionRuns::Runs { name: "w".into() },
            SessionRuns::NotRunning { name: "x".into() },
            SessionRuns::Runs {
                name: SESSION.into()
            },
        ]
    );
    assert_eq!(
        fs::read_to_string(&calls).expect("the logged calls"),
        "session list --json\n",
        "herdr's calls"
    );
    assert!(!listed(&home, "x"), "x listed after runs");
}

#[test]
fn runs_of_a_herdr_that_does_not_answer_is_unread_within_two_seconds() {
    // A herdr of the test's own that answers only after ten seconds, its
    // listing bounded at one.
    let scratch = Scratch::new("herdr-runs-silent");
    let silent = scratch.path("herdr");
    fs::write(&silent, "#!/bin/sh\nsleep 10\necho '{\"sessions\":[]}'\n")
        .expect("the stand-in herdr");
    fs::set_permissions(&silent, fs::Permissions::from_mode(0o755))
        .expect("the stand-in herdr made executable");
    let folder = scratch.path("herdr");
    let records = Arc::new(FakeTerminalRecords::default());
    let profile = Herdr::new(Server::Session(SESSION.into()), folder, records)
        .with_program(&silent)
        .with_session_home(scratch.path("home"));
    let began = Instant::now();
    let runs = profile.runs(&[Some("w")]);
    let took = began.elapsed();
    assert!(
        matches!(&runs[..], [SessionRuns::Unread { reason }] if reason.contains("did not answer within 1 seconds")),
        "runs of a herdr that does not answer gave {runs:?}"
    );
    assert!(
        took < Duration::from_secs(2),
        "runs waited {took:?} on herdr"
    );
}

#[test]
fn runs_of_an_own_server_held_by_its_socket_reads_the_session_listed_there() {
    // The own part of a profile held by `w`'s socket runs as `w`; of one
    // held by a socket no session lists, unread naming the socket.
    let server = TestServer::start("herdr-runs-socket");
    let home = SessionHome::new(&["w"]);
    command_of(
        server
            .profile()
            .with_session_home(home.path())
            .attach(Some("w"), View::Terminal),
    );
    let socket = home.running().get("w").cloned().expect("w running");
    let folder = server.scratch.path("herdr-w");
    let records = Arc::new(FakeTerminalRecords::default());
    let held = Herdr::new(Server::Socket(socket), folder, records)
        .with_bound(BOUND)
        .with_session_home(home.path());
    assert_eq!(
        held.runs(&[None]),
        vec![SessionRuns::Runs { name: "w".into() }]
    );
    let unlisted = server.scratch.path("none.sock");
    let none = Herdr::new(
        Server::Socket(unlisted.clone()),
        server.scratch.path("herdr-none"),
        Arc::new(FakeTerminalRecords::default()),
    )
    .with_bound(BOUND)
    .with_session_home(home.path());
    match &none.runs(&[None])[..] {
        [SessionRuns::Unread { reason }] => assert!(
            reason.contains(&unlisted.display().to_string()),
            "the words name no socket: {reason}"
        ),
        other => panic!("runs of a socket no session lists gave {other:?}"),
    }
}

/// A stand-in in a workspace of its own on the server of the session
/// `session` under `home`, that server started first where none runs, as
/// a standing agent stands in a host's session: under the herdr name
/// `name` by herdr's agent start, or, where none is given, run by its
/// kind typed into the pane's shell, as a person starts an agent herdr
/// lists with no name; its pane once herdr lists its agent there and it
/// came up. Its log is kept under its server's socket.
fn standing(server: &TestServer, home: &SessionHome, session: &str, name: Option<&str>) -> Pane {
    let socket = home.start(server, session);
    let made = server.herdr_on(
        &socket,
        &[
            "workspace",
            "create",
            "--cwd",
            &server.scratch.path("home").to_string_lossy(),
            "--env",
            &format!(
                "PATH={}:/usr/bin:/bin",
                server.scratch.path("bin").display()
            ),
            "--env",
            &format!("SHELL={}", server.scratch.path("bin/shell").display()),
            "--env",
            &format!("STAND_IN_LOG={}", server.session_log(&socket).display()),
            "--label",
            name.unwrap_or("unnamed"),
            "--no-focus",
        ],
    );
    let pane = Pane {
        id: made["root_pane"]["pane_id"]
            .as_str()
            .unwrap_or_else(|| panic!("herdr gave no pane in {made}"))
            .to_string(),
        socket: socket.clone(),
    };
    // The pane's shell at its prompt first, as the profile's own start
    // waits for it.
    let timeout = HARNESS_START.as_millis().to_string();
    server.herdr_on(
        &socket,
        &[
            "pane",
            "wait-output",
            &pane.id,
            "--source",
            "visible",
            "--regex",
            r"\S",
            "--timeout",
            &timeout,
        ],
    );
    match name {
        Some(name) => {
            let deadline = Instant::now() + HARNESS_START;
            loop {
                match server.try_herdr_on(
                    &socket,
                    &[
                        "agent",
                        "start",
                        name,
                        "--kind",
                        "claude",
                        "--pane",
                        &pane.id,
                        "--timeout",
                        &timeout,
                    ],
                ) {
                    Ok(_) => break,
                    // The pane's shell not yet at its prompt, as the
                    // profile's own start reads it.
                    Err(words)
                        if words.contains("agent_start_input_failed")
                            && Instant::now() < deadline =>
                    {
                        std::thread::sleep(Duration::from_millis(250))
                    }
                    Err(words) => panic!("herdr agent start {name}: {words}"),
                }
            }
        }
        None => {
            server.herdr_on(&socket, &["pane", "send-text", &pane.id, "claude"]);
            server.herdr_on(&socket, &["pane", "send-keys", &pane.id, "enter"]);
        }
    }
    server.within("herdr lists no agent in the standing pane", || {
        server.herdr_on(&socket, &["agent", "list"])["agents"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|agent| agent["pane_id"].as_str() == Some(pane.id.as_str()))
    });
    server.within("the standing stand-in did not come up", || {
        server
            .session_log(&socket)
            .join(&pane.id)
            .join("started")
            .exists()
    });
    pane
}

#[test]
fn a_standing_agent_is_found_by_its_name_and_reached() {
    // A standing agent found and reached: a stand-in started in `w` by
    // `herdr agent start w-planner`, given by that name, waiting, at its
    // pane on `w`'s server, and a notice sent there taken.
    let server = TestServer::start("herdr-standing");
    let home = SessionHome::new(&["w"]);
    let profile = server.profile().with_session_home(home.path());
    let pane = standing(&server, &home, "w", Some("w-planner"));
    assert_eq!(
        profile.agents_in(Some("w")),
        AgentsIn::Read {
            agents: vec![NamedAgent {
                name: "w-planner".into(),
                at: pane.address(),
                state: AgentState::Waiting,
            }]
        }
    );
    assert_eq!(
        profile.send_to(&pane.address(), "flume: fix--one code delivered"),
        ToSession::Sent,
        "the notice to the standing agent"
    );
    server.within("the standing agent did not take the notice", || {
        server.kept_at(&pane, "got") == vec!["flume: fix--one code delivered".to_string()]
    });
}

#[test]
fn a_session_that_does_not_run_holds_no_agent_and_is_not_started() {
    // A session that does not run: `x`, which the listing does not name
    // running, beside `w`, which runs a standing agent.
    let server = TestServer::start("herdr-standing-none");
    let home = SessionHome::new(&["w", "x"]);
    let profile = server.profile().with_session_home(home.path());
    standing(&server, &home, "w", Some("w-planner"));
    assert_eq!(
        profile.agents_in(Some("x")),
        AgentsIn::Read { agents: vec![] }
    );
    assert!(
        !home.running().contains_key("x"),
        "x runs once its agents were asked: {:?}",
        home.running()
    );
    assert!(!listed(&home, "x"), "x listed once its agents were asked");
}

#[test]
fn an_agent_herdr_lists_with_no_name_is_not_given() {
    // An agent with no name: beside `w-planner`, a stand-in run by its
    // kind typed into a pane of `w`, which herdr lists with no name.
    let server = TestServer::start("herdr-standing-unnamed");
    let home = SessionHome::new(&["w"]);
    let profile = server.profile().with_session_home(home.path());
    let named = standing(&server, &home, "w", Some("w-planner"));
    let unnamed = standing(&server, &home, "w", None);
    let listed = server.herdr_on(&unnamed.socket, &["agent", "list"]);
    let nameless = listed["agents"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|agent| agent["pane_id"].as_str() == Some(unnamed.id.as_str()))
        .unwrap_or_else(|| panic!("herdr lists no agent in the unnamed pane: {listed}"));
    assert!(
        nameless.get("name").is_none_or(Value::is_null),
        "herdr lists a name for the agent started with none: {nameless}"
    );
    assert_eq!(
        profile.agents_in(Some("w")),
        AgentsIn::Read {
            agents: vec![NamedAgent {
                name: "w-planner".into(),
                at: named.address(),
                state: AgentState::Waiting,
            }]
        }
    );
}

#[test]
fn a_standing_agent_gone_is_not_given() {
    // The agent gone: the stand-in's pane closed, the session running
    // still with another workspace.
    let server = TestServer::start("herdr-standing-gone");
    let home = SessionHome::new(&["w"]);
    let profile = server.profile().with_session_home(home.path());
    let pane = standing(&server, &home, "w", Some("w-planner"));
    server.herdr_on(
        &pane.socket,
        &["workspace", "create", "--label", "kept", "--no-focus"],
    );
    let named = |agents: &AgentsIn| match agents {
        AgentsIn::Read { agents } => Some(
            agents
                .iter()
                .filter(|agent| agent.name == "w-planner")
                .count(),
        ),
        AgentsIn::Unread { .. } => None,
    };
    assert_eq!(named(&profile.agents_in(Some("w"))), Some(1), "before");
    server.herdr_on(&pane.socket, &["pane", "close", &pane.id]);
    server.within("w-planner is given once its pane closed", || {
        named(&profile.agents_in(Some("w"))) == Some(0)
    });
    assert!(home.running().contains_key("w"), "w stopped");
}

#[test]
fn agents_in_of_a_herdr_that_refuses_or_does_not_answer_is_unread_in_its_words() {
    // A herdr of the test's own that lists `w` and `slow` running,
    // refuses `agent list` on `w`'s socket and answers it on `slow`'s only
    // after ten seconds; and one whose listing answers only after ten
    // seconds; each call bounded at one
    // (the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound).
    let scratch = Scratch::new("herdr-agents-unread");
    let scripted = scratch.path("herdr");
    fs::write(
        &scripted,
        r#"#!/bin/sh
case "$1 $2" in
  "session list")
    [ -n "$SLOW_LISTING" ] && sleep 10
    echo '{"sessions":[{"name":"w","running":true,"socket_path":"/nowhere/w.sock"},{"name":"slow","running":true,"socket_path":"/nowhere/slow.sock"}]}' ;;
  "agent list")
    case "$HERDR_SOCKET_PATH" in */slow.sock) sleep 10 ;; esac
    echo '{"error":{"code":"internal_error","message":"the server broke"}}'
    exit 1 ;;
esac
"#,
    )
    .expect("the stand-in herdr");
    fs::set_permissions(&scripted, fs::Permissions::from_mode(0o755))
        .expect("the stand-in herdr made executable");
    let folder = scratch.path("herdr");
    let records = Arc::new(FakeTerminalRecords::default());
    let profile = Herdr::new(Server::Session(SESSION.into()), folder, records)
        .with_program(&scripted)
        .with_bound(Duration::from_secs(1))
        .with_session_home(scratch.path("home"));
    assert_eq!(
        profile.agents_in(Some("w")),
        AgentsIn::Unread {
            reason: "herdr refused (internal_error): the server broke".into()
        }
    );
    let slow = profile.agents_in(Some("slow"));
    assert!(
        matches!(&slow, AgentsIn::Unread { reason } if reason.contains("did not answer within 1 seconds")),
        "the agents of a server that does not answer gave {slow:?}"
    );
    let silent = scratch.path("silent-herdr");
    fs::write(
        &silent,
        format!(
            "#!/bin/sh\nSLOW_LISTING=1 exec {} \"$@\"\n",
            scripted.display()
        ),
    )
    .expect("the silent herdr");
    fs::set_permissions(&silent, fs::Permissions::from_mode(0o755))
        .expect("the silent herdr made executable");
    let listing = profile.clone().with_program(&silent).agents_in(Some("w"));
    assert!(
        matches!(&listing, AgentsIn::Unread { reason } if reason.contains("did not answer within 1 seconds")),
        "the agents of a part whose listing does not answer gave {listing:?}"
    );
}

#[test]
fn relay_types_each_of_flumes_key_names_into_a_pane() {
    // Each of flume's key names, bare and led by ctrl+, alt+ and shift+,
    // typed by the relay into a pane of the pinned herdr running `cat`,
    // herdr taking every name but delete, insert, home, end, pageup and
    // pagedown, which the relay refuses, named, and which the pinned herdr
    // itself still refuses; and of `a`, `home` and `b` together, `cat`
    // reads `a` and `b`
    // (a-relay-carries-a-persons-screen-and-keys-and-keeps-nothing).
    let server = TestServer::start("herdr-keys");
    let profile = server.profile();
    let who = identity(1);
    let pane = opened(
        &server,
        &profile,
        &who,
        &server.command(&[("STAND_IN_CAT", "1")]),
    );
    let log = server.scratch.path("log").join(&pane.id);
    fs::write(log.join("go"), "").expect("the stand-in told to run cat");
    server.within("the pane's cat did not run", || log.join("cat").exists());
    let mut relay = profile.relay(&who).expect("the pane is relayed");
    let six = ["delete", "insert", "home", "end", "pageup", "pagedown"];
    let mut bare: Vec<String> = KeyName::named().iter().map(ToString::to_string).collect();
    bare.extend(["a", "Z", "1", "+", "/", "é"].map(str::to_string));
    let mut names = vec![];
    for name in &bare {
        for lead in ["", "ctrl+", "alt+", "shift+"] {
            names.push(format!("{lead}{name}"));
        }
    }
    names.extend(["ctrl+alt+x", "ctrl+shift+tab", "ctrl+alt+shift+delete"].map(str::to_string));
    let mut refused = vec![];
    for name in &names {
        let key: Key = name.parse().unwrap_or_else(|refused| panic!("{refused}"));
        let cannot = six.iter().any(|one| name.ends_with(one));
        match relay.typed(&Typed::Keys(vec![key])) {
            Ok(()) => assert!(!cannot, "{name} was typed"),
            Err(words) if cannot => assert!(
                words.starts_with(&format!("{name} is a key herdr 0.9.5 cannot type")),
                "{name}: {words}"
            ),
            Err(words) => refused.push((name.clone(), words)),
        }
    }
    assert!(refused.is_empty(), "herdr refused {refused:#?}");
    for name in six {
        let words = server
            .try_herdr(&["pane", "send-keys", &pane.id, name])
            .expect_err(name);
        assert!(
            words.contains("invalid_key") || words.contains("unsupported key"),
            "the pinned herdr's refusal of {name}: {words}"
        );
    }
    let cat = log.join("cat");
    let before = fs::read(&cat).expect("what cat read").len();
    let around = Typed::Keys(
        ["a", "home", "b"]
            .map(|name| name.parse().unwrap())
            .to_vec(),
    );
    let words = relay.typed(&around).expect_err("home is refused");
    assert!(
        words.starts_with("home is a key herdr 0.9.5 cannot type"),
        "{words}"
    );
    server.within("cat did not read a and b", || {
        fs::read(&cat).is_ok_and(|read| read.len() >= before + 2)
    });
    assert_eq!(&fs::read(&cat).expect("what cat read")[before..], b"ab");
    assert!(
        matches!(relay.screen(), RelayScreen::Shows(_)),
        "the pane reads gone once every key was typed"
    );
}

/// A command in a pane: a run's script that prints a line, waits, and
/// exits 3 runs in a pane of the place, read working while it waits and
/// stopped once it ended, the pane showing its line, and herdr started no
/// agent (a-command-stage-runs-one-declared-command-in-place-of-an-agent).
#[test]
fn a_command_runs_in_a_herdr_pane() {
    let server = TestServer::start("herdr-run");
    let profile = server.profile().with_start_timeout(HARNESS_START);
    let place = server.place("update--one");
    let who = Identity {
        stage: "main.move#1/1".into(),
        ..identity_of("update--one", 1)
    };
    let release = server.scratch.path("release");
    let script = server.scratch.path("run.sh");
    fs::write(
        &script,
        format!(
            "printf 'the move ran in %s\\n' \"$PWD\"\nwhile [ ! -e {release} ]; do sleep 0.1; done\nexit 3\n",
            release = quoted(&release.to_string_lossy())
        ),
    )
    .expect("the script");
    let command = AgentCommand {
        program: "/bin/sh".into(),
        args: vec![script.to_string_lossy().into()],
        env: BTreeMap::from([
            ("PATH".to_string(), "/usr/bin:/bin".to_string()),
            ("FLUME_AGENT".to_string(), who.to_string()),
        ]),
        ..AgentCommand::default()
    };
    let ran = profile.run(&place, &server.folder(), &command, &who, &OpenIn::Own, None);
    assert!(matches!(ran, Opened::Opened { .. }), "run gave {ran:?}");
    let pane = profile.pane(&who).expect("the pane recorded");
    // The pane wraps a long line at its width.
    let shown = format!("the move ran in {}", place.location);
    server.within("the script's line was not shown", || {
        profile
            .screen(&who)
            .is_some_and(|screen| screen.replace('\n', "").contains(&shown))
    });
    assert_eq!(profile.state(&who), AgentState::Working, "while it waits");
    let again = profile.run(&place, &server.folder(), &command, &who, &OpenIn::Own, None);
    assert!(
        matches!(&again, Opened::Refused { reason } if reason.contains(&who.to_string())),
        "a second run while the first is live gave {again:?}"
    );
    fs::write(&release, "").expect("the release");
    server.within("the run was not read stopped once it ended", || {
        profile.state(&who) == AgentState::Stopped
    });
    let pane_got = server.herdr(&["pane", "get", &pane.id]);
    assert!(pane_got["pane"]["agent"].is_null(), "{pane_got}");
    let listed = server.herdr(&["agent", "list"]);
    assert_eq!(
        listed["agents"].as_array().map(Vec::len),
        Some(0),
        "herdr started an agent: {listed}"
    );
    assert_eq!(profile.close(&who), Closed::Closed);
}
