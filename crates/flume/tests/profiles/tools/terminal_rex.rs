//! The terminal profile over Rex against the pinned Rex, on servers each
//! test starts under a state folder of its own, short enough that every
//! socket under it fits the 104 bytes a socket's path holds, and stops at
//! its end, Rex's runtime root under that folder too, so no Rex server or
//! runtime root of the host's, the Rex app's among them, is touched and no
//! `REX_*` of the caller's reaches one
//! (rex-is-flumes-second-terminal-bound-and-checked-as-herdr-is,
//! a-check-finds-room-in-its-places-scratch-or-fails-naming-what-lacked-it).

use flume::host::config::HostConfig;
use flume::host::process::listed;
use flume::host::RealHost;
use flume::profiles::agent::claude::trust_forms;
use flume::profiles::store::state_dir::StateDir;
use flume::profiles::terminal::common::{addressed, quoted, Addressed};
use flume::profiles::terminal::rex::{
    caller, pasted_text, rex_key, rex_name, Block, Rex, RexKey, NAME, PASTE_END, PASTE_START,
    PIECE, RUNTIME_ROOT, SEND_KEY_REFUSES,
};
use flume_conformance::engine::world::{kind, stage, World};
use flume_conformance::scenario::pass_all_side_by_side;
use flume_conformance::seams::terminal::{self, TerminalHarness};
use flume_core::{Answer, Engine};
use flume_fakes::FakeTerminalRecords;
use flume_seams::*;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// How many state folders this run has made, which names the next.
static FOLDERS: AtomicU32 = AtomicU32::new(0);

/// The pinned Rex, by its own path: the first `rex` on the test's `PATH`,
/// which the devenv shell leads with the release devenv.lock pins. A run
/// with none fails naming it, and never passes without it
/// (tools-at-their-pinned-versions,
/// a-check-finds-room-in-its-places-scratch-or-fails-naming-what-lacked-it).
fn rex_program() -> PathBuf {
    let path = std::env::var("PATH").unwrap_or_default();
    path.split(':')
        .filter(|dir| !dir.is_empty())
        .map(|dir| Path::new(dir).join("rex"))
        .find(|candidate| candidate.is_file())
        .and_then(|found| found.canonicalize().ok())
        .expect(
            "the pinned rex on PATH: the devenv shell gives it where Rex's flake packages Rex, \
             and these tests run nowhere else",
        )
}

/// The longest session name these tests give a Rex server, whose socket
/// is `terminal/rex/<name>.sock` under the state folder.
const LONGEST_SESSION: usize = 16;

/// The state folder `named`, made where every socket beneath it fits a
/// socket's path on this host: in the temporary folder, which a sandboxed
/// run may write and the merge queue keeps short, where it fits there,
/// else in `/tmp` where the run may write there; the test fails naming
/// what lacked room where neither holds it
/// (a-check-finds-room-in-its-places-scratch-or-fails-naming-what-lacked-it).
fn state_folder(named: &str) -> PathBuf {
    // SAFETY: an address of all zeros is a valid `sockaddr_un`.
    let address: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    let limit = address.sun_path.len() - 1;
    let socket = format!("terminal/rex/{}.sock", "s".repeat(LONGEST_SESSION));
    let temporary = std::env::temp_dir();
    let mut refused = vec![];
    for folder in [temporary.clone(), PathBuf::from("/tmp")] {
        let root = folder.join(named);
        let _ = fs::remove_dir_all(&root);
        if let Err(error) = fs::create_dir_all(root.join("terminal/rex")) {
            refused.push(format!("{} cannot be made: {error}", root.display()));
            continue;
        }
        let root = root.canonicalize().expect("the state folder's path");
        let longest = root.join(&socket);
        if longest.as_os_str().len() <= limit {
            return root;
        }
        refused.push(format!(
            "a socket would be {}, {} bytes, past the {limit} a socket's path holds on this host",
            longest.display(),
            longest.as_os_str().len()
        ));
        let _ = fs::remove_dir_all(&root);
    }
    panic!(
        "the Rex tests' state folder finds no room: {}",
        refused.join("; ")
    )
}

/// A state folder of the test's own, as flume's is, its Rex profile's
/// sockets under `terminal/rex`, and the records the profile keeps; every
/// Rex server listening under it stopped, and the folder removed, when it
/// is dropped.
struct RexState {
    root: PathBuf,
    records: Arc<FakeTerminalRecords>,
}

impl RexState {
    fn new() -> RexState {
        let root = state_folder(&format!(
            "x{}-{}",
            std::process::id(),
            FOLDERS.fetch_add(1, Ordering::Relaxed)
        ));
        let records = Arc::default();
        RexState { root, records }
    }

    /// Where the profile keeps its sessions' sockets.
    fn folder(&self) -> PathBuf {
        self.root.join("terminal/rex")
    }

    /// Rex's runtime root for every server under the folder.
    fn runtime(&self) -> PathBuf {
        self.root.join("run")
    }

    /// The socket of the session `name`, as the profile names it.
    fn socket(&self, name: &str) -> PathBuf {
        self.folder().join(format!("{name}.sock"))
    }

    /// The state folder of the session `name`'s server, beside its socket.
    fn server_state(&self, name: &str) -> PathBuf {
        self.folder().join(format!("{name}.state"))
    }

    /// Starts the session `name`'s server as the profile does, restoring
    /// nothing, and gives what Rex answered.
    fn start_server(&self, name: &str) -> Value {
        let state = self.server_state(name);
        rex(
            &self.socket(name),
            &[
                "server",
                "start",
                "--state-dir",
                &state.to_string_lossy(),
                "--restore=false",
                "--json",
            ],
        )
    }

    /// Every socket a Rex server may listen on under the folder.
    fn sockets(&self) -> Vec<PathBuf> {
        let mut sockets = vec![];
        let mut folders = vec![self.root.clone()];
        while let Some(folder) = folders.pop() {
            for entry in fs::read_dir(&folder).into_iter().flatten().flatten() {
                let path = entry.path();
                let Ok(kind) = entry.file_type() else {
                    continue;
                };
                if kind.is_dir() {
                    folders.push(path);
                } else if path.extension().is_some_and(|ext| ext == "sock") {
                    sockets.push(path);
                }
            }
        }
        sockets
    }
}

impl Drop for RexState {
    fn drop(&mut self) {
        for socket in self.sockets() {
            stop_server(&socket);
        }
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// The server at `socket` stopped through its socket, and its process
/// ended where it does not stop, a frozen one woken first.
fn stop_server(socket: &Path) {
    let kept = server_pid(socket);
    if let Some(pid) = kept {
        // SAFETY: a signal to a server this test's folder holds.
        unsafe { libc::kill(pid as libc::pid_t, libc::SIGCONT) };
    }
    let pid = try_rex(socket, &["api", "call", "server.status"])
        .ok()
        .and_then(|status| status["pid"].as_i64())
        .or(kept);
    if let Some(pid) = pid {
        // SAFETY: a signal to a server this test's folder holds.
        unsafe { libc::kill(pid as libc::pid_t, libc::SIGCONT) };
    }
    let _ = try_rex(socket, &["server", "stop"]);
    if let Some(pid) = pid {
        let deadline = Instant::now() + Duration::from_secs(10);
        // SAFETY: signal 0 asks only whether the process stands.
        while unsafe { libc::kill(pid as libc::pid_t, 0) } == 0 && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(100));
        }
        // SAFETY: a signal to a server this test's folder holds.
        unsafe { libc::kill(pid as libc::pid_t, libc::SIGKILL) };
    }
}

/// The process of the server listening at `socket`, by the pid a start
/// of the profile's or the test's answered, kept beside it.
fn server_pid(socket: &Path) -> Option<i64> {
    fs::read_to_string(socket.with_extension("pid"))
        .ok()?
        .trim()
        .parse()
        .ok()
}

/// Rex's runtime root for the server at `socket`, the state folder's
/// that holds it at `terminal/rex/<name>.sock`, as the profile's calls
/// are given it, so no call reaches the host user's.
fn runtime_root(socket: &Path) -> PathBuf {
    socket
        .ancestors()
        .nth(3)
        .expect("a socket under a state folder's terminal/rex")
        .join("run")
}

/// Rex's answer for `args` on the server at `socket`, the caller's
/// `REX_*` stripped, Rex's runtime root the state folder's and no server
/// started of Rex's choosing; or its words where it refuses or does not
/// answer within ten seconds.
fn try_rex(socket: &Path, args: &[&str]) -> Result<Value, String> {
    let mut command = Command::new(rex_program());
    command
        .arg("--autostart=false")
        .arg("-S")
        .arg(format!("unix://{}", socket.display()))
        .args(args)
        .env(RUNTIME_ROOT, runtime_root(socket))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("REX_") {
            command.env_remove(name);
        }
    }
    let child = command.spawn().map_err(|error| error.to_string())?;
    let pid = child.id();
    let (sent, got) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = sent.send(child.wait_with_output());
    });
    let output = match got.recv_timeout(Duration::from_secs(10)) {
        Ok(output) => output.map_err(|error| error.to_string())?,
        Err(_) => {
            // SAFETY: a signal to the call this test started.
            unsafe { libc::kill(pid as libc::pid_t, libc::SIGKILL) };
            return Err(format!("rex {} did not answer", args.join(" ")));
        }
    };
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    if !output.status.success() {
        return Err(format!(
            "{text}{}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    if text.trim().is_empty() {
        return Ok(Value::Null);
    }
    serde_json::from_str(text.trim()).or(Ok(Value::String(text)))
}

/// Rex's answer for `args` on the server at `socket`.
fn rex(socket: &Path, args: &[&str]) -> Value {
    try_rex(socket, args).unwrap_or_else(|words| panic!("rex {}: {words}", args.join(" ")))
}

#[test]
fn the_pinned_rex_runs_at_api_revision_twelve_or_later() {
    // The release the tree pins starts a server of the test's own on a
    // socket under its state folder, restoring nothing, and answers its
    // status at API revision 12 or later (tools-at-their-pinned-versions).
    let state = RexState::new();
    let socket = state.socket("flume");
    assert!(
        socket.as_os_str().len() <= 104,
        "the state folder leaves its socket {} bytes",
        socket.as_os_str().len()
    );
    let started = state.start_server("flume");
    fs::write(socket.with_extension("pid"), started["pid"].to_string())
        .expect("the server's pid kept");
    assert!(started["pid"].as_i64().is_some(), "start gave {started}");
    let status = rex(&socket, &["api", "call", "server.status"]);
    let revision = status["api_revision"].as_u64().unwrap_or_default();
    assert!(revision >= 12, "server.status gave {status}");
    assert_eq!(status["pid"], started["pid"], "another server answered");
    assert_eq!(status["session_count"], 0, "the server restored sessions");
}

/// The stand-in agent, run as `claude`: it keeps what it was started
/// with, the `REX_BLOCK` and `REX_SERVER` it ran under among it, and
/// every line it took under its log, by its block, and reports
/// its state to Rex by OSC 7501 as Claude Code does, `app=claude-code`:
/// `idle` once up, `working` from a line's first moment, `done` once the
/// line is taken, or after `STAND_IN_WORK` seconds of work. It sets its
/// terminal before it reports `idle`, and reads it `STAND_IN_SLOW`
/// seconds after, where its environment names them. It reads its
/// terminal a chunk at a time, unechoed, ctrl+c no signal and Enter no
/// line feed: a ctrl+c clears what it held typed, as Claude Code clears
/// its input, a line feed typed is kept in the line, and Enter ends it.
/// What it holds typed it shows on its last line, drawn again after each
/// chunk it reads as Claude Code draws its input, its controls left out,
/// and rubbed out before it takes a line, so a relay's typing shows on
/// its screen and a line it takes leaves the screen as it was. One `cat`
/// drains its terminal into a pipe it reads, so a loaded host slows it by
/// the chunk and not by the kilobyte.
/// Under `STAND_IN_PASTE` it turns bracketed paste on before it reports
/// `idle`, as Claude Code does, takes a paste's text as typed, its line
/// feeds kept, and keeps each paste it took in its log's `pastes`, each
/// ended by a NUL.
/// A line `report <state>` reports that state alone, `print <n>` prints
/// `n` numbered lines, `paint <n>` prints them each in a colour, and
/// `exit` exits. As its environment asks, it shows the folder-trust
/// question first, reports nothing, exits as it starts, or, under
/// `STAND_IN_CAT`, runs `cat` in raw mode into its log once the test
/// says go.
const STAND_IN: &str = r#"#!/bin/sh
LC_ALL=C
export LC_ALL
log="$STAND_IN_LOG/${REX_BLOCK#block:}"
mkdir -p "$log"
printf '%s' "$$" > "$log/pid"
printf '%s\0' "$@" > "$log/argv"
printf '%s\n' "$0" > "$log/program"
if [ -n "$A_SECRET" ]; then printf '%s' "$A_SECRET" > "$log/secret"; fi
if [ -n "$REX_BLOCK" ]; then printf '%s' "$REX_BLOCK" > "$log/block"; fi
if [ -n "$REX_SERVER" ]; then printf '%s' "$REX_SERVER" > "$log/server"; fi
report() { printf '\033]7501;state=%s:app=claude-code\033\\' "$1"; }
if [ -n "$STAND_IN_EXIT" ]; then echo "the stand-in exits"; exit 3; fi
if [ -n "$STAND_IN_TRUST" ]; then
  # Claude Code's folder-trust dialog: "No, exit" first and in focus, the
  # focus moved by the arrow keys and confirmed by enter, one key at a
  # time. STAND_IN_TRUST=after reports idle first and draws the dialog
  # only once open has returned.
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
    unknown) title='Choose the text style' yes='Dark mode' no='Light mode' ;;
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
    after) report idle; sleep 12; draw ;;
    *) draw ;;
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
if [ -n "$STAND_IN_SILENT" ]; then echo "the stand-in says nothing to Rex"; while :; do sleep 1; done; fi
: > "$log/started"
# Its prompt drawn, as Claude Code draws its own before it waits: the
# block shows nothing else, its program started under no login.
echo "the stand-in waits for a prompt"
# Its terminal set as it reads it before it reports idle, as Claude Code
# sets its own before it reports: a text typed once it reads idle reaches
# a terminal past its line discipline, which in its first mode drops
# what a line holds past its limit.
stty -icanon -isig -echo -icrnl min 1 time 0 2>/dev/null
if [ -n "$STAND_IN_PASTE" ]; then printf '\033[?2004h'; fi
report idle
if [ -n "$STAND_IN_SLOW" ]; then sleep "$STAND_IN_SLOW"; fi
if [ -n "$STAND_IN_EXIT_ON" ]; then
  # Exits with the code the test writes to its log's `exit`, once it does.
  while [ ! -e "$log/exit" ]; do sleep 0.1; done
  exit "$(cat "$log/exit")"
fi
if [ -n "$STAND_IN_CAT" ]; then
  # Once the test says go, after open has read the program, a block
  # running `cat` in raw mode, so every key and character a relay types
  # reaches it as bytes, a ctrl+c or a ctrl+d among them, and none ends it;
  # with no extended input, which macOS's raw mode leaves on, so the
  # terminal takes no ctrl+o or ctrl+v for itself.
  while [ ! -e "$log/go" ]; do sleep 0.1; done
  stty raw -echo -iexten 2>/dev/null
  exec cat > "$log/cat"
fi
ctrl_c=$(printf '\003')
cr=$(printf '\r')
esc=$(printf '\033')
paste_on="$esc[200~"
paste_off="$esc[201~"
ifs=$IFS
pending=
# What it holds typed, on the cursor's line, its controls left out.
draw() { printf '\r\033[K%s' "$(printf '%s' "$pending" | tr -d '\000-\037\177')"; }
# One cat drains its terminal into a pipe, which the loop reads up to
# 64 KiB at a time: a terminal hands a reader about a kilobyte a read,
# and a loop slowed by a loaded host reads what gathered meanwhile.
keys="$log/keys"
mkfifo "$keys"
cat <&0 > "$keys" &
drains=$!
trap 'kill "$drains" 2>/dev/null' EXIT
exec < "$keys"
while :; do
  chunk=$(dd bs=65536 count=1 2>/dev/null; printf x)
  chunk=${chunk%x}
  [ -z "$chunk" ] && exit 0
  pending=$pending$chunk
  while :; do
    case $pending in
      *"$paste_on"*"$paste_off"*)
        # A paste whole: its text taken as typed, and kept as one paste. A
        # paste holds no escape, so its text is the field after its start,
        # split at the escapes at once: `#` and `%%` cost the shell a long
        # text's square.
        set -f
        IFS=$esc
        set -- ${pending}x
        before=$1
        shift
        while :; do
          case $1 in "[200~"*) break ;; esac
          before=$before$esc$1
          shift
        done
        paste=${1#"[200~"}
        shift
        after="$*"
        IFS=$ifs
        set +f
        after=${after#"[201~"}
        pending=$before$paste${after%x}
        printf '%s\0' "$paste" >> "$log/pastes" ;;
      # A paste begun and not yet ended waits for its end.
      *"$paste_on"*) break ;;
      *"$cr"*)
        # The line before its first Enter and what follows, split at the
        # Enters at once: `#` and `%%` cost the shell a long text's square.
        set -f
        IFS=$cr
        set -- ${pending}x
        line=$1
        shift
        pending="$*"
        IFS=$ifs
        set +f
        pending=${pending%x}
        printf '\r\033[K'
        case $line in
          *"$ctrl_c"*) echo cleared >> "$log/events"; line=${line##*"$ctrl_c"} ;;
        esac
        case $line in
          "report "*) report "${line#report }"; continue ;;
          "print "*) i=0; while [ "$i" -lt "${line#print }" ]; do i=$((i + 1)); echo "row $i"; done; continue ;;
          "paint "*) i=0; while [ "$i" -lt "${line#paint }" ]; do i=$((i + 1)); printf '\033[3%dmrow %d\033[0m\n' $((i % 7 + 1)) "$i"; done; continue ;;
          exit) exit 0 ;;
        esac
        report working
        printf '%s\n' "$line" >> "$log/got"
        if [ -n "$STAND_IN_WORK" ]; then sleep "$STAND_IN_WORK"; fi
        report done ;;
      *"$ctrl_c"*) echo cleared >> "$log/events"; pending=${pending##*"$ctrl_c"} ;;
      *) break ;;
    esac
  done
  draw
done
"#;

/// The tight bound the tests give Rex's calls: Rex answers a local call
/// in milliseconds, and a frozen server is read within it.
const BOUND: Duration = Duration::from_secs(3);

/// The bound on an agent's start the tests give the profile: room for
/// the stand-in on a loaded host, short for a program that never reports.
const START: Duration = Duration::from_secs(20);

/// The bound on the start of a program that never reports, which no
/// bound sees begin.
const NEVER_UP_START: Duration = Duration::from_secs(4);

/// Ends the stand-in whose process id `pid` names, as its own exit would,
/// returning once the process is gone.
fn end_stand_in(pid: &str) {
    let pid: i32 = pid.trim().parse().expect("the stand-in's process id");
    // The stand-in waits on a `dd` of its keys with an EXIT trap set, so
    // its shell takes a SIGTERM only once that `dd` ends: the signal goes
    // to the group the stand-in leads in its block, its `dd` and `cat`
    // with it, and to the stand-in alone where it leads none.
    // SAFETY: asks only which group a process the test started is in.
    let leads = unsafe { libc::getpgid(pid) } == pid;
    let target = if leads { -pid } else { pid };
    // SAFETY: a signal to a process the test started, by its id, or to
    // the group it leads.
    unsafe {
        libc::kill(target, libc::SIGTERM);
    }
    // SAFETY: signal 0 asks only whether the process stands.
    let stands = || unsafe { libc::kill(pid, 0) } == 0;
    let deadline = Instant::now() + Duration::from_secs(10);
    while stands() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    if stands() {
        // SAFETY: as above.
        unsafe {
            libc::kill(target, libc::SIGKILL);
        }
        let deadline = Instant::now() + Duration::from_secs(5);
        while stands() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

/// A test's own folder for the Rex profile: its state, the stand-in and
/// the programs beside it, the stand-ins' logs, a scratch repository and
/// its places' folders.
struct Fixture {
    state: RexState,
}

impl Fixture {
    fn new() -> Fixture {
        let state = RexState::new();
        for dir in ["home", "bin", "other", "log", "repository", "folders"] {
            fs::create_dir_all(state.root.join(dir)).expect("a scratch folder");
        }
        let fixture = Fixture { state };
        fixture.executable("bin/claude", STAND_IN);
        fixture.executable("other/claude", STAND_IN);
        fixture.executable(
            "bin/wrapper",
            &format!(
                "#!/bin/sh\nexec {} \"$@\"\n",
                fixture.path("other/claude").display()
            ),
        );
        fixture
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.state.root.join(relative)
    }

    fn executable(&self, relative: &str, text: &str) {
        let path = self.path(relative);
        fs::write(&path, text).expect("a script written");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755))
            .expect("the script made executable");
    }

    /// The profile over the fixture's state, Rex's runtime root the
    /// state's, the host user's login environment a scratch home, a UTF-8
    /// locale and `/bin/sh`.
    fn profile(&self) -> Rex {
        Rex::new(self.state.folder(), self.state.records.clone())
            .with_program(rex_program())
            .with_runtime_root(self.state.runtime())
            .with_bound(BOUND)
            .with_start_timeout(START)
            .with_login(&[
                (
                    "HOME".to_string(),
                    self.path("home").to_string_lossy().into_owned(),
                ),
                ("LANG".to_string(), "en_US.UTF-8".to_string()),
                ("SHELL".to_string(), "/bin/sh".to_string()),
            ])
    }

    /// The place `short` of the scratch repository on `base`.
    fn place_on(&self, short: &str, base: &str) -> PlaceRef {
        let location = self.path(&format!("repository/places/{short}"));
        fs::create_dir_all(&location).expect("the place's folder");
        PlaceRef {
            repository: self.path("repository").to_string_lossy().into(),
            location: location.to_string_lossy().into(),
            branch: format!("fix/{short}"),
            base: base.into(),
            drive: "local".into(),
        }
    }

    fn place(&self, short: &str) -> PlaceRef {
        self.place_on(short, "main")
    }

    /// The place's own folder, where the profile keeps its starts.
    fn folder(&self, short: &str) -> String {
        self.path(&format!("folders/{short}"))
            .to_string_lossy()
            .into()
    }

    /// The stand-in's command, with `env` over its own and a `PATH` that
    /// holds no agent program of the host's.
    fn command(&self, env: &[(&str, &str)]) -> AgentCommand {
        let mut variables = BTreeMap::from([
            (
                "STAND_IN_LOG".to_string(),
                self.path("log").to_string_lossy().into_owned(),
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
            program: self.path("bin/claude").to_string_lossy().into(),
            args: vec![],
            env: variables,
            prompt_args: vec![],
            folder_trust: Some(FolderTrust {
                forms: trust_forms(),
                folders: ["repository/places/fix--one", "repository"]
                    .map(|folder| self.path(folder).to_string_lossy().into_owned())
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

    /// What the stand-in that started in `block` keeps under `name`.
    fn kept_text(&self, block: &str, name: &str) -> Option<String> {
        let id = block.strip_prefix("block:").unwrap_or(block);
        fs::read_to_string(self.path("log").join(id).join(name)).ok()
    }

    /// What the stand-in that started in `block` keeps under `name`,
    /// line by line.
    fn kept(&self, block: &str, name: &str) -> Vec<String> {
        self.kept_text(block, name)
            .map(|text| text.lines().map(str::to_string).collect())
            .unwrap_or_default()
    }

    /// What the stand-in in `block` took, once it took anything, waiting
    /// up to ten seconds.
    fn got(&self, block: &str) -> Vec<String> {
        self.got_at_least(block, 1)
    }

    /// What the stand-in in `block` took, once it took `awaited` inputs
    /// or within ten seconds where it takes fewer; at once where none is
    /// awaited.
    fn got_at_least(&self, block: &str, awaited: usize) -> Vec<String> {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let got = self.kept(block, "got");
            if got.len() >= awaited || Instant::now() >= deadline {
                return got;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    /// Rex's answer for `args` on the session `name`'s server.
    fn rex(&self, name: &str, args: &[&str]) -> Value {
        rex(&self.state.socket(name), args)
    }

    /// The pid of the session `name`'s server, kept beside its socket so
    /// the state's guard can wake it.
    fn server_pid(&self, name: &str) -> i32 {
        let socket = self.state.socket(name);
        let pid = self.rex(name, &["api", "call", "server.status"])["pid"]
            .as_i64()
            .expect("the server's pid");
        fs::write(socket.with_extension("pid"), pid.to_string()).expect("the pid kept");
        pid as i32
    }

    /// The session `name`'s server stops answering, as a server that
    /// hangs does; and its pid, to wake it.
    fn freeze(&self, name: &str) -> i32 {
        let pid = self.server_pid(name);
        // SAFETY: a signal to a server this test started under its state.
        unsafe { libc::kill(pid, libc::SIGSTOP) };
        pid
    }

    fn thaw(&self, pid: i32) {
        // SAFETY: a signal to a server this test started under its state.
        unsafe { libc::kill(pid, libc::SIGCONT) };
    }

    /// Starts the session `name`'s server where none runs.
    fn server(&self, name: &str) {
        if try_rex(&self.state.socket(name), &["api", "call", "server.status"]).is_err() {
            self.state.start_server(name);
        }
        self.server_pid(name);
    }

    /// A block the test opens in a Rex session of its own, labelled
    /// `label`, on the session `name`'s server, running `command` with no
    /// shell and not as a login, since a sandboxed run cannot start the
    /// `/usr/bin/login` Rex runs a command under otherwise, and its Rex
    /// session.
    fn own_block(&self, name: &str, label: &str, command: &[&str]) -> (Block, String) {
        self.server(name);
        let layout = json!({
            "block": {
                "flavor": "com.superlogical.terminal.shell",
                "label": label,
                "options": {
                    "shell": "none",
                    "login": false,
                    "cwd": self.path("home"),
                    "exit": {"on_completion": false},
                    "command": command,
                },
            }
        });
        let created = self.rex(
            name,
            &[
                "api",
                "call",
                "session.create",
                &json!({"label": format!("the test's {label}"), "initial_windows": [{"window_label": label, "layout": layout}]}).to_string(),
            ],
        );
        let block = created["initial_windows"][0]["block_ids"][0]
            .as_str()
            .expect("the block")
            .to_string();
        (
            Block {
                id: block,
                socket: self.state.socket(name),
            },
            created["session_id"].as_str().expect("the session").into(),
        )
    }

    /// The stand-in opened by the test in a block of its own on the session
    /// `name`'s server, labelled `label`, with `env` over its own, and
    /// waiting once it reported.
    fn stand_in_block(&self, name: &str, label: &str, env: &[(&str, &str)]) -> Block {
        let script = self.path(&format!("folders/{label}-start"));
        let mut text = format!(
            "#!/bin/sh\nexec /usr/bin/env STAND_IN_LOG={} PATH=/usr/bin:/bin",
            self.path("log").display()
        );
        for (variable, value) in env {
            text.push_str(&format!(" {variable}={value}"));
        }
        text.push_str(&format!(" {}\n", self.path("bin/claude").display()));
        fs::create_dir_all(script.parent().expect("a folder")).expect("the folder");
        fs::write(&script, text).expect("the start");
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).expect("executable");
        let (block, _) = self.own_block(name, label, &[&script.to_string_lossy()]);
        let profile = self.profile();
        within("the test's stand-in did not come up waiting", || {
            profile.session_state(&block.shown()) == Some(AgentState::Waiting)
        });
        block
    }

    /// The labels of the Rex sessions the session `name`'s server lists.
    fn sessions(&self, name: &str) -> Vec<String> {
        self.rex(name, &["api", "call", "session.list"])["sessions"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|session| session["label"].as_str().map(str::to_string))
            .collect()
    }

    /// Each window of the Rex session `session` on the session `name`'s
    /// server, by its label, with its blocks' ids.
    fn windows(&self, name: &str, session: &str) -> Vec<(String, Vec<String>)> {
        self.rex(name, &["api", "call", "-s", session, "session.view"])["windows"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|window| {
                (
                    window["label"].as_str().unwrap_or_default().to_string(),
                    window["layers"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .flat_map(|layer| layer["blocks"].as_array().into_iter().flatten())
                        .filter_map(|block| block["block_id"].as_str().map(str::to_string))
                        .collect(),
                )
            })
            .collect()
    }
}

/// Waits up to ten seconds for `condition`.
fn within(what: &str, condition: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !condition() {
        assert!(Instant::now() < deadline, "{what}");
        std::thread::sleep(Duration::from_millis(100));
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

/// An agent opened under `who` in `place` where `at` says, carrying
/// `session` where given, waiting; and its block.
fn opened_at(
    fixture: &Fixture,
    profile: &Rex,
    place: &PlaceRef,
    who: &Identity,
    command: &AgentCommand,
    at: &OpenIn,
    session: Option<&str>,
) -> Block {
    let short = Path::new(&place.location)
        .file_name()
        .expect("the place's name")
        .to_string_lossy()
        .into_owned();
    let opened = profile.open(place, &fixture.folder(&short), command, who, at, session);
    assert!(
        matches!(opened, Opened::Opened { .. }),
        "open gave {opened:?}"
    );
    let block = profile.block(who).expect("the block recorded");
    within("the stand-in did not come up waiting", || {
        profile.state(who) == AgentState::Waiting
    });
    block
}

/// An agent opened under `who` in the place `fix--one`, in flume's own
/// session, waiting; and its block.
fn opened(fixture: &Fixture, profile: &Rex, who: &Identity, command: &AgentCommand) -> Block {
    opened_at(
        fixture,
        profile,
        &fixture.place("fix--one"),
        who,
        command,
        &OpenIn::Own,
        None,
    )
}

#[test]
fn a_rex_call_that_never_answers_is_refused_within_its_bound() {
    // An agent's server stopped so it answers nothing: the send is refused
    // naming the bound and the state reads unknown, each within its bound,
    // and nothing waits on Rex
    // (rex-is-flumes-second-terminal-bound-and-checked-as-herdr-is).
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let who = identity(1);
    opened(&fixture, &profile, &who, &fixture.command(&[]));
    let pid = fixture.freeze("flume");
    let began = Instant::now();
    let sent = profile.send(&who, "the prompt");
    let sending = began.elapsed();
    let began = Instant::now();
    let state = profile.state(&who);
    let reading = began.elapsed();
    fixture.thaw(pid);
    assert!(
        matches!(&sent, Sent::Refused { reason } if reason.contains("within 3 seconds")),
        "a send to a server that does not answer gave {sent:?}"
    );
    assert!(sending < BOUND * 2, "the send waited {sending:?} on Rex");
    assert_eq!(state, AgentState::Unknown);
    assert!(reading < BOUND * 2, "the state waited {reading:?} on Rex");
    assert_eq!(
        flume::profiles::terminal::rex::BOUND,
        Duration::from_secs(10)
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

/// What `watch` heard once it heard an exit or lost its sender, waiting up
/// to `within`.
fn heard_within(watch: &dyn Watch, within: Duration) -> Heard {
    let deadline = Instant::now() + within;
    loop {
        let heard = watch.heard();
        if matches!(heard, Heard::Exited { .. } | Heard::Lost { .. }) || Instant::now() >= deadline
        {
            return heard;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// An agent opened to exit with the code the test writes once it says so,
/// and its block.
fn opened_to_exit(fixture: &Fixture, profile: &Rex, who: &Identity) -> Block {
    opened(
        fixture,
        profile,
        who,
        &fixture.command(&[("STAND_IN_EXIT_ON", "1")]),
    )
}

/// The stand-in in `block` exits with `code`.
fn exit_with(fixture: &Fixture, block: &Block, code: i32) {
    let id = block.id.strip_prefix("block:").unwrap_or(&block.id);
    fs::write(fixture.path("log").join(id).join("exit"), code.to_string())
        .expect("the stand-in's exit written");
}

/// The terminal-profiles spec's scenario "A block's exit code": `rex
/// wait`'s payload gives the code its program exited with.
#[test]
fn rexs_watch_hears_its_blocks_exit_code() {
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let who = identity(1);
    let block = opened_to_exit(&fixture, &profile, &who);
    let (wake, woken) = counted_wake();
    let watch = profile.watch(&who, wake);
    assert_eq!(watch.heard(), Heard::Nothing, "the watch while it runs");
    exit_with(&fixture, &block, 7);
    assert_eq!(
        heard_within(watch.as_ref(), Duration::from_secs(10)),
        Heard::Exited {
            exit: Exit::Code { code: 7 }
        }
    );
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(
        woken.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "the wake at its exit"
    );
}

/// The terminal-profiles spec's scenario "A block that exited before its
/// watch": its code at the first answer, read from its process.
#[test]
fn rexs_watch_on_an_exited_block_hears_its_code_at_once() {
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let who = identity(1);
    let block = opened_to_exit(&fixture, &profile, &who);
    exit_with(&fixture, &block, 2);
    let deadline = Instant::now() + Duration::from_secs(10);
    while profile.state(&who) != AgentState::Stopped {
        assert!(Instant::now() < deadline, "the stand-in did not exit");
        std::thread::sleep(Duration::from_millis(50));
    }
    let (wake, woken) = counted_wake();
    let watch = profile.watch(&who, wake);
    assert_eq!(
        watch.heard(),
        Heard::Exited {
            exit: Exit::Code { code: 2 }
        },
        "the first answer"
    );
    assert_eq!(
        woken.load(std::sync::atomic::Ordering::SeqCst),
        0,
        "no wait ran to wake"
    );
    // `rex wait` on a block that closed is not found, status 3.
    let closed = profile.close(&who);
    assert_eq!(closed, Closed::Closed);
    let waited = Command::new(rex_program())
        .args([
            "--autostart=false",
            "-S",
            &format!("unix://{}", block.socket.display()),
            "wait",
            &block.id,
            "--json",
        ])
        .env_remove("REX_SERVER")
        .output()
        .expect("rex wait runs");
    assert_eq!(waited.status.code(), Some(3), "{waited:?}");
    assert!(waited.stdout.is_empty(), "{waited:?}");
}

/// The terminal-profiles spec's scenario "A server that does not answer":
/// within its bound the watch's sender is out of reach, naming the bound.
#[test]
fn rexs_watch_is_out_of_reach_while_its_server_does_not_answer() {
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let who = identity(1);
    opened(&fixture, &profile, &who, &fixture.command(&[]));
    let pid = fixture.freeze("flume");
    let began = Instant::now();
    let (wake, _) = counted_wake();
    let heard = profile.watch(&who, wake).heard();
    let arming = began.elapsed();
    fixture.thaw(pid);
    assert!(
        matches!(&heard, Heard::Lost { why } if why.contains("within 3 seconds")),
        "a watch on a server that does not answer heard {heard:?}"
    );
    assert!(arming < BOUND * 2, "the watch waited {arming:?} on Rex");
    // A wait whose server goes ends with no payload: its sender is lost.
    let (wake, woken) = counted_wake();
    let watch = profile.watch(&who, wake);
    assert_eq!(
        watch.heard(),
        Heard::Nothing,
        "the watch once its server answers"
    );
    // SAFETY: a signal to the server this test started under its state.
    unsafe { libc::kill(pid, libc::SIGKILL) };
    assert!(
        matches!(
            heard_within(watch.as_ref(), Duration::from_secs(10)),
            Heard::Lost { .. }
        ),
        "a wait whose server went heard {:?}",
        watch.heard()
    );
    assert_eq!(
        woken.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "the wake at the loss"
    );
}

#[test]
fn a_call_from_inside_another_servers_block_reaches_its_own_server_alone() {
    // Read from a process whose REX_SERVER, REX_SESSION and REX_BLOCK name
    // a block of another server, the profile's calls reach the agent's
    // server alone, and the other's block takes nothing
    // (rex-is-flumes-second-terminal-bound-and-checked-as-herdr-is).
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let who = identity(1);
    let block = opened(&fixture, &profile, &who, &fixture.command(&[]));
    let other = fixture.stand_in_block("other", "theirs", &[]);
    let sessions = fixture.sessions("other");
    let server = format!("unix://{}", other.socket.display());
    // SAFETY: the variables a block gives its programs, set for this
    // test's reading and taken out after; the profile's calls strip them.
    std::env::set_var("REX_SERVER", &server);
    std::env::set_var("REX_BLOCK", &other.id);
    std::env::set_var("REX_SESSION", "session:theirs");
    let state = profile.state(&who);
    let sent = profile.send(&who, "for the agent");
    let screen = profile.screen(&who);
    std::env::remove_var("REX_SERVER");
    std::env::remove_var("REX_BLOCK");
    std::env::remove_var("REX_SESSION");
    assert_eq!(state, AgentState::Waiting);
    assert_eq!(sent, Sent::Sent);
    assert!(screen.is_some(), "the agent's screen was not read");
    assert_eq!(fixture.got(&block.id), vec!["for the agent".to_string()]);
    assert!(
        fixture.kept(&other.id, "got").is_empty(),
        "the other server's block took {:?}",
        fixture.kept(&other.id, "got")
    );
    assert_eq!(
        fixture.sessions("other"),
        sessions,
        "the other server changed"
    );
}

#[test]
fn a_sessions_server_is_started_where_none_answers() {
    // An agent opened in the session `work`, no server running at its
    // socket: a server runs at <state>/terminal/rex/work.sock, started
    // restoring nothing, and the agent's block is in it.
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let socket = fixture.state.socket("work");
    assert!(try_rex(&socket, &["api", "call", "server.status"]).is_err());
    let who = identity(1);
    let block = opened_at(
        &fixture,
        &profile,
        &fixture.place("fix--one"),
        &who,
        &fixture.command(&[]),
        &OpenIn::Session {
            name: "work".into(),
        },
        None,
    );
    fixture.server_pid("work");
    assert_eq!(block.socket, socket);
    let (session, at) = profile
        .base_session(&fixture.place("fix--one"))
        .expect("the base's Rex session");
    assert_eq!(at, socket);
    let windows = fixture.windows("work", &session);
    assert!(
        windows.iter().any(|(_, blocks)| blocks.contains(&block.id)),
        "the block is not in the work server's Rex session: {windows:?}"
    );
    assert!(
        try_rex(
            &fixture.state.socket("flume"),
            &["api", "call", "server.status"]
        )
        .is_err(),
        "flume's own server was started"
    );
}

#[test]
fn a_server_started_again_restores_nothing() {
    // A session's server holding an agent stopped, then another agent
    // opened in that session: the server is started again with none of
    // the sessions it saved, the first agent reads stopped, and the second
    // opens in a new Rex session of its base.
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let work = OpenIn::Session {
        name: "work".into(),
    };
    let place = fixture.place("fix--one");
    let first = identity(1);
    opened_at(
        &fixture,
        &profile,
        &place,
        &first,
        &fixture.command(&[]),
        &work,
        None,
    );
    let (before, _) = profile
        .base_session(&place)
        .expect("the base's Rex session");
    fixture.server_pid("work");
    fixture.rex("work", &["server", "stop"]);
    within("the work server did not stop", || {
        try_rex(
            &fixture.state.socket("work"),
            &["api", "call", "server.status"],
        )
        .is_err()
    });
    assert_eq!(profile.state(&first), AgentState::Stopped);
    let second = identity(2);
    opened_at(
        &fixture,
        &profile,
        &place,
        &second,
        &fixture.command(&[]),
        &work,
        None,
    );
    fixture.server_pid("work");
    let (after, _) = profile
        .base_session(&place)
        .expect("the base's Rex session");
    assert_ne!(
        after, before,
        "the second agent opened in the Rex session saved"
    );
    let listed = fixture.rex("work", &["api", "call", "session.list"]);
    let ids: Vec<&str> = listed["sessions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|session| session["session_id"].as_str())
        .collect();
    assert_eq!(ids, vec![after.as_str()], "the server restored {listed}");
    assert_eq!(profile.state(&first), AgentState::Stopped);
}

#[test]
fn two_opens_of_one_identity_leave_one_block() {
    // An identity's agent live, another open under it refused naming it,
    // and two opens at once leave one block of its Rex name; the record
    // holds no variable's value
    // (the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound).
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let who = identity(1);
    let command = fixture.command(&[("A_SECRET", "a-value-no-record-holds")]);
    opened(&fixture, &profile, &who, &command);
    let again = profile.open(
        &fixture.place("fix--one"),
        &fixture.folder("fix--one"),
        &command,
        &who,
        &OpenIn::Own,
        None,
    );
    assert!(
        matches!(&again, Opened::Refused { reason } if reason.contains(&who.to_string())),
        "a second open gave {again:?}"
    );
    let racing = identity(2);
    let answers: Vec<Opened> = std::thread::scope(|scope| {
        let opens: Vec<_> = (0..2)
            .map(|_| {
                scope.spawn(|| {
                    profile.open(
                        &fixture.place("fix--one"),
                        &fixture.folder("fix--one"),
                        &command,
                        &racing,
                        &OpenIn::Own,
                        None,
                    )
                })
            })
            .collect();
        opens
            .into_iter()
            .map(|open| open.join().expect("an open"))
            .collect()
    });
    assert_eq!(
        answers
            .iter()
            .filter(|answer| matches!(answer, Opened::Opened { .. }))
            .count(),
        1,
        "two opens at once gave {answers:?}"
    );
    let (session, _) = profile
        .base_session(&fixture.place("fix--one"))
        .expect("the Rex session");
    let view = fixture.rex("flume", &["api", "call", "-s", &session, "session.view"]);
    for named in [&who, &racing] {
        let label = rex_name(named);
        let count = view["windows"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|window| window["layers"].as_array().into_iter().flatten())
            .flat_map(|layer| layer["blocks"].as_array().into_iter().flatten())
            .filter(|block| block["label"].as_str() == Some(label.as_str()))
            .count();
        assert_eq!(count, 1, "blocks labelled {label}: {view}");
    }
    let kept = fixture.state.records.every("agent/").expect("the records");
    assert!(!kept.is_empty(), "no agent's record");
    for (_, text) in kept {
        assert!(!text.contains("a-value-no-record-holds"), "{text}");
    }
}

#[test]
fn places_on_two_bases_open_in_two_rex_sessions() {
    // Places on main and bolt/the-surfaces of one repository, each opened
    // in flume's own session: its server holds the Rex sessions
    // `<repository> main` and `<repository> bolt/the-surfaces`, each with
    // its place's window and its agent's block.
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let main = fixture.place_on("fix--one", "main");
    let bolt = fixture.place_on("fix--two", "bolt/the-surfaces");
    let one = opened_at(
        &fixture,
        &profile,
        &main,
        &identity_of("fix--one", 1),
        &fixture.command(&[]),
        &OpenIn::Own,
        None,
    );
    let two = opened_at(
        &fixture,
        &profile,
        &bolt,
        &identity_of("fix--two", 1),
        &fixture.command(&[]),
        &OpenIn::Own,
        None,
    );
    let mut labels = fixture.sessions("flume");
    labels.sort();
    assert_eq!(
        labels,
        vec![
            "repository bolt/the-surfaces".to_string(),
            "repository main".to_string()
        ]
    );
    for (place, block, label) in [(&main, &one, "fix--one"), (&bolt, &two, "fix--two")] {
        let (session, _) = profile.base_session(place).expect("the base's Rex session");
        assert_eq!(
            fixture.windows("flume", &session),
            vec![(label.to_string(), vec![block.id.clone()])]
        );
    }
}

#[test]
fn a_second_agent_of_a_place_splits_its_window() {
    // A second agent of a place, opened while its first runs, a split of
    // the place's window, no second window made.
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let place = fixture.place("fix--one");
    let first = opened_at(
        &fixture,
        &profile,
        &place,
        &identity(1),
        &fixture.command(&[]),
        &OpenIn::Own,
        None,
    );
    let second_who = Identity {
        stage: "review".into(),
        ..identity(1)
    };
    let second = opened_at(
        &fixture,
        &profile,
        &place,
        &second_who,
        &fixture.command(&[]),
        &OpenIn::Own,
        None,
    );
    let (session, _) = profile
        .base_session(&place)
        .expect("the base's Rex session");
    assert_eq!(
        fixture.windows("flume", &session),
        vec![("fix--one".to_string(), vec![first.id, second.id])]
    );
}

#[test]
fn an_agent_opens_beside_a_named_block() {
    // A stage's settings naming the block rex:<block>@<socket>: the agent
    // opens in a split beside it, in its Rex session, and no window is
    // recorded; a block named in herdr's form refuses the open naming it
    // (an-agent-runs-in-its-streams-session-unless-its-settings-name-another-place).
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let (named, session) = fixture.own_block("w", "mine", &["/bin/sleep", "600"]);
    let place = fixture.place("fix--one");
    let block = opened_at(
        &fixture,
        &profile,
        &place,
        &identity(1),
        &fixture.command(&[]),
        &OpenIn::Beside {
            pane: named.shown(),
        },
        None,
    );
    assert_eq!(block.socket, named.socket);
    assert_eq!(
        fixture.windows("w", &session),
        vec![("mine".to_string(), vec![named.id.clone(), block.id.clone()])]
    );
    assert_eq!(profile.window(&place), None, "a window was recorded");
    let refused = profile.open(
        &place,
        &fixture.folder("fix--one"),
        &fixture.command(&[]),
        &identity(2),
        &OpenIn::Beside {
            pane: "herdr:w1-p2@/tmp/s".into(),
        },
        None,
    );
    assert!(
        matches!(&refused, Opened::Refused { reason } if reason.contains("herdr:w1-p2@/tmp/s")),
        "{refused:?}"
    );
}

#[test]
fn no_variable_of_the_agent_stands_in_any_processs_arguments() {
    // An agent given A_SECRET sees it and Rex's REX_BLOCK; no process of
    // the host holds its value among its arguments, the block's and the
    // server's among them, and the start's script is gone
    // (an-agent-gets-only-its-prompts-settings-identity-and-place-in-its-login-environment).
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let who = identity(1);
    let secret = format!("a-secret-{}", std::process::id());
    let block = opened(
        &fixture,
        &profile,
        &who,
        &fixture.command(&[("A_SECRET", &secret)]),
    );
    assert_eq!(fixture.kept_text(&block.id, "secret"), Some(secret.clone()));
    assert_eq!(
        fixture.kept_text(&block.id, "block"),
        Some(block.id.clone())
    );
    let processes = listed().expect("the host's process table");
    let holding: Vec<_> = processes
        .iter()
        .filter(|process| process.args.iter().any(|arg| arg.contains(&secret)))
        .collect();
    assert!(holding.is_empty(), "processes hold the value: {holding:?}");
    let starts = Path::new(&fixture.folder("fix--one")).join("rex");
    let scripts: Vec<PathBuf> = fs::read_dir(&starts)
        .expect("the starts")
        .flatten()
        .map(|start| start.path().join("start"))
        .filter(|script| script.exists())
        .collect();
    assert!(scripts.is_empty(), "the start's script stands: {scripts:?}");
}

#[test]
fn a_program_that_never_reports_is_never_begun_with_the_screen() {
    // A program that writes no Program Status report within the start's
    // bound: the start never begun with the block's screen, the block
    // closed and nothing of the start left
    // (flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it).
    let fixture = Fixture::new();
    let profile = fixture.profile().with_start_timeout(Duration::from_secs(4));
    let who = identity(1);
    let opened = profile.open(
        &fixture.place("fix--one"),
        &fixture.folder("fix--one"),
        &fixture.command(&[("STAND_IN_SILENT", "1")]),
        &who,
        &OpenIn::Own,
        None,
    );
    let Opened::NotComeUp { screen } = opened else {
        panic!("open of a program that never reports gave {opened:?}");
    };
    assert!(
        screen.contains("the stand-in says nothing to Rex"),
        "{screen}"
    );
    assert_eq!(profile.block(&who), None, "the record stands");
    assert_eq!(profile.state(&who), AgentState::Stopped);
    let (session, _) = profile
        .base_session(&fixture.place("fix--one"))
        .expect("the Rex session");
    let blocks: usize = fixture
        .windows("flume", &session)
        .iter()
        .map(|(_, blocks)| blocks.len())
        .sum();
    assert_eq!(blocks, 0, "the block was left open");
}

#[test]
fn a_program_that_exits_as_it_starts_is_never_begun_at_once() {
    // A program that exits before it reports: never begun with the screen
    // at once, not at the bound.
    let fixture = Fixture::new();
    let profile = fixture
        .profile()
        .with_start_timeout(Duration::from_secs(60));
    let began = Instant::now();
    let opened = profile.open(
        &fixture.place("fix--one"),
        &fixture.folder("fix--one"),
        &fixture.command(&[("STAND_IN_EXIT", "1")]),
        &identity(1),
        &OpenIn::Own,
        None,
    );
    let took = began.elapsed();
    let Opened::NotComeUp { screen } = opened else {
        panic!("open of a program that exits gave {opened:?}");
    };
    assert!(screen.contains("the stand-in exits"), "{screen}");
    assert!(took < Duration::from_secs(30), "the open waited {took:?}");
    assert_eq!(profile.state(&identity(1)), AgentState::Stopped);
}

#[test]
fn a_program_that_runs_another_in_its_place_is_refused_naming_it() {
    // The program the settings name execs another that reports Program
    // Status: the block closed and the open refused naming what ran
    // (a-start-opens-only-where-the-terminal-runs-the-program-the-settings-name).
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let who = identity(1);
    let mut command = fixture.command(&[]);
    command.program = fixture.path("bin/wrapper").to_string_lossy().into();
    let opened = profile.open(
        &fixture.place("fix--one"),
        &fixture.folder("fix--one"),
        &command,
        &who,
        &OpenIn::Own,
        None,
    );
    let Opened::Refused { reason } = opened else {
        panic!("open of a wrapper gave {opened:?}");
    };
    let other = fixture.path("other/claude");
    assert!(
        reason.contains(&other.to_string_lossy().into_owned()) && reason.contains("wrapper"),
        "{reason}"
    );
    assert_eq!(profile.state(&who), AgentState::Stopped);
    let (session, _) = profile
        .base_session(&fixture.place("fix--one"))
        .expect("the Rex session");
    let blocks: usize = fixture
        .windows("flume", &session)
        .iter()
        .map(|(_, blocks)| blocks.len())
        .sum();
    assert_eq!(blocks, 0, "the block was left open");
}

#[test]
fn s39_the_folder_trust_question_is_answered_and_the_agent_comes_up_under_rex() {
    // The question on the screen before the program reports is answered
    // yes from the screen, never "No, exit", and the agent comes up
    // (flume-answers-for-an-agent-only-whether-it-may-work-in-the-place).
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let block = opened(
        &fixture,
        &profile,
        &identity(1),
        &fixture.command(&[("STAND_IN_TRUST", "1")]),
    );
    assert_eq!(
        fixture.kept(&block.id, "events"),
        vec!["trusted".to_string()]
    );
    assert!(fixture.kept_text(&block.id, "started").is_some());
}

#[test]
fn s39_a_folder_trust_question_drawn_after_the_open_is_answered_at_a_settle_under_rex() {
    // The question drawn only once open has returned, its agent not yet
    // started: answer_trust answers it yes from the screen
    // (flume-answers-for-an-agent-only-whether-it-may-work-in-the-place).
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let who = identity(1);
    let opened = profile.open(
        &fixture.place("fix--one"),
        &fixture.folder("fix--one"),
        &fixture.command(&[("STAND_IN_TRUST", "after")]),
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
    let block = profile.block(&who).expect("the block recorded");
    let deadline = Instant::now() + Duration::from_secs(30);
    while profile.answer_trust(&who) != TrustAnswer::Answered {
        assert!(Instant::now() < deadline, "the question was never answered");
        std::thread::sleep(Duration::from_millis(500));
    }
    assert_eq!(
        fixture.kept(&block.id, "events"),
        vec!["trusted".to_string()]
    );
}

#[test]
fn s39_the_repositorys_form_of_the_question_is_answered_under_rex() {
    // (flume-answers-for-an-agent-only-whether-it-may-work-in-the-place)
    let fixture = Fixture::new();
    let command = fixture.command(&[
        ("STAND_IN_TRUST", "1"),
        ("STAND_IN_FORM", "repository"),
        (
            "STAND_IN_REPOSITORY",
            &fixture.path("repository").to_string_lossy(),
        ),
    ]);
    let block = opened(&fixture, &fixture.profile(), &identity(1), &command);
    assert_eq!(
        fixture.kept(&block.id, "events"),
        vec!["trusted".to_string()]
    );
}

#[test]
fn s40_a_question_flume_does_not_answer_holds_the_start_under_rex() {
    // Each form that asks for more, a known form that names another
    // repository and a question flume does not know: the start is held with
    // why and the words within a minute, no key sent and the block kept for
    // a person (flume-answers-for-an-agent-only-whether-it-may-work-in-the-place).
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let own = fixture.path("repository");
    let own = own.to_string_lossy();
    for (start, (form, repository, why)) in [
        ("home", &*own, "and your home folder?"),
        ("worktrees", &*own, "Trust every worktree"),
        (
            "repository",
            "/another/repository",
            "it names /another/repository",
        ),
        ("unknown", &*own, "Choose the text style"),
    ]
    .into_iter()
    .enumerate()
    {
        let who = identity(start as u32 + 1);
        let began = Instant::now();
        let answer = profile.open(
            &fixture.place("fix--one"),
            &fixture.folder("fix--one"),
            &fixture.command(&[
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
        assert!(began.elapsed() < Duration::from_secs(60), "{form}");
        assert!(screen.contains(why), "{form}: {screen}");
        assert!(
            matches!(profile.answer_trust(&who), TrustAnswer::Held { screen } if screen.contains(why)),
            "the settle's answer at the form {form}"
        );
        let block = profile.block(&who).expect("the block kept");
        assert!(
            fixture.kept(&block.id, "events").is_empty(),
            "a key was sent at the form {form}"
        );
    }
}

#[test]
fn s43_a_prompt_left_typed_is_cleared_before_each_sending_under_rex() {
    // Text left typed in a waiting agent's block, then a prompt sent: the
    // agent takes the prompt alone, what was typed cleared first
    // (flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt).
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let who = identity(1);
    let block = opened(&fixture, &profile, &who, &fixture.command(&[]));
    fixture.rex("flume", &["send", "-b", &block.id, "--", "left typed "]);
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(profile.send(&who, "the prompt"), Sent::Sent);
    assert_eq!(fixture.got(&block.id), vec!["the prompt".to_string()]);
    assert_eq!(
        fixture.kept(&block.id, "events"),
        vec!["cleared".to_string()]
    );
    within("the agent did not wait again", || {
        profile.state(&who) == AgentState::Waiting
    });
    fixture.rex("flume", &["send", "-b", &block.id, "--", "again typed "]);
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(profile.send(&who, "the next"), Sent::Sent);
    within("the agent did not take the next", || {
        fixture.kept(&block.id, "got").len() == 2
    });
    assert_eq!(
        fixture.kept(&block.id, "got"),
        vec!["the prompt".to_string(), "the next".to_string()]
    );
}

#[test]
fn a_working_agent_is_sent_a_tell_with_no_ctrl_c() {
    // A tell sent to an agent that reads working: no ctrl+c pressed, and
    // the agent takes the tell as its next input.
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let who = identity(1);
    let block = opened(
        &fixture,
        &profile,
        &who,
        &fixture.command(&[("STAND_IN_WORK", "4")]),
    );
    assert_eq!(profile.send(&who, "the prompt"), Sent::Sent);
    within("the agent did not work", || {
        profile.state(&who) == AgentState::Working
    });
    assert_eq!(profile.send(&who, "a tell"), Sent::Sent);
    let deadline = Instant::now() + Duration::from_secs(20);
    while fixture.kept(&block.id, "got").len() < 2 {
        assert!(Instant::now() < deadline, "the tell was never taken");
        std::thread::sleep(Duration::from_millis(200));
    }
    assert_eq!(
        fixture.kept(&block.id, "got"),
        vec!["the prompt".to_string(), "a tell".to_string()]
    );
    assert_eq!(
        fixture.kept(&block.id, "events"),
        vec!["cleared".to_string()],
        "a ctrl+c was pressed while the agent worked"
    );
}

#[test]
fn a_text_past_sixty_thousand_bytes_arrives_whole() {
    // A prompt of 150,000 bytes, non-ASCII and line feeds among them,
    // taken whole and in order as one prompt, though typed before the
    // agent reads its terminal.
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let who = identity(1);
    // The stand-in reads its terminal three seconds after it reports
    // idle, as a loaded host may run it: what is typed meanwhile waits for
    // it in its terminal.
    let block = opened(
        &fixture,
        &profile,
        &who,
        &fixture.command(&[("STAND_IN_SLOW", "3")]),
    );
    let mut text = String::new();
    let mut row = 0;
    while text.len() < 150_000 {
        row += 1;
        text.push_str(&format!(
            "row {row} caf\u{e9} \u{1f600} of the long prompt\n"
        ));
    }
    text.push_str("the end");
    assert!(text.len() > 2 * PIECE);
    assert_eq!(profile.send(&who, &text), Sent::Sent);
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let got = fixture.kept_text(&block.id, "got").unwrap_or_default();
        if got.ends_with("the end\n") {
            assert_eq!(got, format!("{text}\n"), "the prompt as taken");
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the prompt never arrived whole: {} bytes",
            got.len()
        );
        std::thread::sleep(Duration::from_millis(250));
    }
}

#[test]
fn a_prompt_past_one_read_reaches_an_agent_that_takes_pastes_as_one_paste() {
    // A prompt of about 4,000 bytes, longer than the kilobyte a terminal
    // hands its program a read, sent to an agent that turned bracketed
    // paste on, as Claude Code does: the agent takes it as one paste,
    // whole, and as one prompt, never as a paste for each read cut
    // mid-word (a-terminal-hands-an-agent-its-prompt-as-one-paste).
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let who = identity(1);
    let block = opened(
        &fixture,
        &profile,
        &who,
        &fixture.command(&[("STAND_IN_PASTE", "1")]),
    );
    let mut prompt = String::new();
    let mut row = 0;
    while prompt.len() < 4_000 {
        row += 1;
        prompt.push_str(&format!("row {row}: run flume-test.c and count 60\n"));
    }
    prompt.push_str("the end");
    assert_eq!(profile.send(&who, &prompt), Sent::Sent);
    within("the agent did not take the prompt", || {
        fixture
            .kept_text(&block.id, "got")
            .is_some_and(|got| got.ends_with("the end\n"))
    });
    assert_eq!(
        fixture.kept_text(&block.id, "got"),
        Some(format!("{prompt}\n")),
        "the prompt as taken"
    );
    let pastes = fixture.kept_text(&block.id, "pastes").unwrap_or_default();
    assert_eq!(
        pastes.split_terminator('\0').collect::<Vec<_>>(),
        vec![prompt.as_str()],
        "the pastes the agent took"
    );
}

#[test]
fn a_prompt_past_sixty_thousand_bytes_reaches_an_agent_that_takes_pastes_as_one_paste() {
    // A prompt of 150,000 bytes, more than one Rex request holds, tags,
    // ampersands, quotes, non-ASCII and line feeds among them, sent to an
    // agent that turned bracketed paste on: the agent takes it as one
    // paste, whole and in order, and as one prompt
    // (a-terminal-hands-an-agent-its-prompt-as-one-paste).
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let who = identity(1);
    let block = opened(
        &fixture,
        &profile,
        &who,
        &fixture.command(&[("STAND_IN_PASTE", "1")]),
    );
    let mut prompt = String::new();
    let mut row = 0;
    while prompt.len() < 150_000 {
        row += 1;
        prompt.push_str(&format!(
            "row {row}: <pasted_content> \"caf\u{e9}\" & \u{1f600} of the long prompt\n"
        ));
    }
    prompt.push_str("the end");
    assert!(prompt.len() > 2 * PIECE);
    assert_eq!(profile.send(&who, &prompt), Sent::Sent);
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let got = fixture.kept_text(&block.id, "got").unwrap_or_default();
        if got.ends_with("the end\n") {
            assert_eq!(got, format!("{prompt}\n"), "the prompt as taken");
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the prompt never arrived whole: {} bytes",
            got.len()
        );
        std::thread::sleep(Duration::from_millis(250));
    }
    let pastes = fixture.kept_text(&block.id, "pastes").unwrap_or_default();
    let pastes: Vec<&str> = pastes.split_terminator('\0').collect();
    assert_eq!(pastes.len(), 1, "the agent took {} pastes", pastes.len());
    assert_eq!(pastes[0], prompt, "the paste the agent took");
}

#[test]
fn flumes_paste_writes_each_control_as_rexs_own_paste_writes_it() {
    // Every control, pasted by Rex's own paste into a program that turned
    // bracketed paste on, reaches the program as flume's paste writes it:
    // between the paste's brackets, a space for each control flume's
    // paste writes as a space, and every other character as it is
    // (a-terminal-hands-an-agent-its-prompt-as-one-paste).
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let who = identity(1);
    let block = opened(
        &fixture,
        &profile,
        &who,
        &fixture.command(&[("STAND_IN_PASTE", "1"), ("STAND_IN_CAT", "1")]),
    );
    let log = fixture
        .path("log")
        .join(block.id.strip_prefix("block:").unwrap_or(&block.id));
    fs::write(log.join("go"), "").expect("the stand-in told to run cat");
    let cat = log.join("cat");
    within("the block's cat did not run", || cat.exists());
    let controls: String = ('\0'..='\u{1f}').chain(['\u{7f}']).collect();
    let text = format!("a{controls}b caf\u{e9}");
    let event = json!({
        "session_id": session_holding(&block),
        "block_id": block.id,
        "event": {"type": "paste", "payload": {"text": text}},
    });
    rex(
        &block.socket,
        &["api", "call", "block.event", &event.to_string()],
    );
    let written = format!("{PASTE_START}{}{PASTE_END}", pasted_text(&text));
    within("Rex's paste did not reach the program", || {
        fs::read(&cat).is_ok_and(|bytes| bytes.len() >= written.len())
    });
    assert_eq!(
        fs::read(&cat).expect("what cat read"),
        written.as_bytes(),
        "Rex's paste as the program read it"
    );
}

/// The Rex session whose view holds `block`.
fn session_holding(block: &Block) -> String {
    rex(&block.socket, &["api", "call", "session.list"])["sessions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|session| session["session_id"].as_str())
        .find(|session| {
            rex(
                &block.socket,
                &["api", "call", "-s", session, "session.view"],
            )
            .to_string()
            .contains(&block.id)
        })
        .expect("the Rex session that holds the block")
        .to_string()
}

/// `line` typed into the block and Enter pressed, as a person types it.
fn typed(block: &Block, line: &str) {
    rex(&block.socket, &["send", "-b", &block.id, "--", line]);
    rex(&block.socket, &["send-key", "-b", &block.id, "enter"]);
}

#[test]
fn rexs_readings_as_the_profile_reads_them() {
    // An agent reporting idle, working, blocked, done and error, then
    // exiting, read waiting, working, asking, waiting, waiting, then
    // stopped.
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let who = identity(1);
    let block = opened(&fixture, &profile, &who, &fixture.command(&[]));
    assert_eq!(profile.state(&who), AgentState::Waiting);
    for (state, read) in [
        ("working", AgentState::Working),
        ("blocked", AgentState::Asking),
        ("done", AgentState::Waiting),
        ("error", AgentState::Waiting),
        ("idle", AgentState::Waiting),
    ] {
        typed(&block, &format!("report {state}"));
        within(&format!("{state} was not read {read:?}"), || {
            profile.state(&who) == read
        });
    }
    typed(&block, "exit");
    within("an exited agent was not read stopped", || {
        profile.state(&who) == AgentState::Stopped
    });
}

#[test]
fn the_screen_is_the_blocks_last_rows() {
    // A block that printed more lines than it has rows: the screen is its
    // last lines, as many as its rows.
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let who = identity(1);
    let block = opened(&fixture, &profile, &who, &fixture.command(&[]));
    typed(&block, "print 200");
    let rows = fixture.rex("flume", &["block", "call", "-b", &block.id, "size"])["rows"]
        .as_u64()
        .expect("the block's rows") as usize;
    within("the block did not print its rows", || {
        profile
            .screen(&who)
            .is_some_and(|screen| screen.lines().last() == Some("row 200"))
    });
    let screen = profile.screen(&who).expect("the screen");
    let lines: Vec<&str> = screen.lines().collect();
    assert_eq!(lines.len(), rows, "{screen}");
    assert_eq!(lines[0], format!("row {}", 200 - rows + 1));
}

#[test]
fn relay_gives_the_blocks_screen_and_not_its_scrollback() {
    // A block's screen and not its scrollback, against the pinned Rex: a
    // block of 24 rows that printed 60 numbered lines, each in colour: a
    // relay read holds line 60, no more lines than the block's rows and not
    // line 1, and each line it holds keeps its colour
    // (a-relay-carries-a-persons-screen-and-keys-and-keeps-nothing).
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let who = identity(1);
    let block = opened(&fixture, &profile, &who, &fixture.command(&[]));
    let rows = fixture.rex("flume", &["block", "call", "-b", &block.id, "size"])["rows"]
        .as_u64()
        .expect("the block's rows") as usize;
    assert_eq!(rows, 24, "the block's rows");
    typed(&block, "paint 60");
    let mut relay = profile.relay(&who).expect("the block is relayed");
    let deadline = Instant::now() + Duration::from_secs(10);
    let screen = loop {
        match relay.screen() {
            RelayScreen::Shows(shown) if shown.screen.contains("row 60\x1b[") => {
                break shown.screen
            }
            read => assert!(
                Instant::now() < deadline,
                "no read showed line 60: {read:?}"
            ),
        }
        std::thread::sleep(relay.every());
    };
    let lines: Vec<&str> = screen.lines().collect();
    assert!(lines.len() <= rows, "{} lines: {screen:?}", lines.len());
    assert!(!screen.contains("row 1\x1b["), "line 1 read: {screen:?}");
    let numbered: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|line| line.contains("row "))
        .collect();
    assert!(numbered.len() >= rows - 2, "{screen:?}");
    for line in numbered {
        let colour = line.find("\x1b[3").expect("a colour");
        assert!(
            colour < line.find("row ").expect("its number"),
            "a line without its colour: {line:?}"
        );
    }
}

/// The text typed after each step of a test that reads keys one at a
/// time, so `cat` reads what each step typed between two of them.
const APART: &str = "#@#";

/// What `cat` read, cut at each [`APART`], once it has read `steps` of
/// them, waiting up to ten seconds: what each step typed, in order.
fn read_apart(cat: &Path, steps: usize) -> Vec<Vec<u8>> {
    let cut = |read: &[u8]| -> Vec<Vec<u8>> {
        let mut parts = vec![];
        let mut rest = read;
        while let Some(at) = rest
            .windows(APART.len())
            .position(|at| at == APART.as_bytes())
        {
            parts.push(rest[..at].to_vec());
            rest = &rest[at + APART.len()..];
        }
        parts
    };
    within(&format!("cat did not read {steps} steps"), || {
        cut(&fs::read(cat).unwrap_or_default()).len() >= steps
    });
    cut(&fs::read(cat).unwrap_or_default())
}

/// How a step of the key reading came out: the relay's typing of a key,
/// or the pinned Rex's own `send-key` of it.
#[derive(Clone, Debug)]
enum Step {
    Relay(Result<(), String>),
    Own(Result<Value, String>),
}

/// `name` with each lead of `leads` taken off it that it holds, by
/// flume's spelling.
fn without(name: &str, leads: &[&str]) -> String {
    let key: Key = name.parse().expect("a key");
    Key {
        ctrl: key.ctrl && !leads.contains(&"ctrl+"),
        alt: key.alt && !leads.contains(&"alt+"),
        shift: key.shift && !leads.contains(&"shift+"),
        name: key.name,
    }
    .to_string()
}

/// How many blocks running `cat` the key names are typed into side by
/// side, each taking its share of them.
const KEY_BLOCKS: usize = 4;

#[test]
fn relay_types_each_of_flumes_key_names_into_a_block() {
    // Every key name against the pinned Rex: each of flume's named keys,
    // f1 to f12, every printable character of ASCII and é, bare and under
    // each of ctrl+, alt+ and shift+ and their pairs and all three, typed
    // alone by the relay into blocks of the pinned Rex running `cat`, each
    // block its share of them: each key the relay hands `send-key` types
    // something, a bare character types itself, `alt+` types ESC before
    // what the key without it types, and `shift+` and a small letter its
    // capital; each key the relay refuses is named and types nothing. The
    // pinned Rex's own `send-key` still refuses the nineteen and é, types
    // each capital as its small letter, and types each other key the relay
    // refuses as nothing or as that key with a lead dropped. And `cat` reads
    // `a?b` of `a`, `?` and `b`, `ab` of `a`, `ctrl+?` and `b`, and `Ab`
    // of `A`, `ctrl+shift+a` and `b`, each refused key named
    // (a-relay-carries-a-persons-screen-and-keys-and-keeps-nothing,
    // rex-is-flumes-second-terminal-bound-and-checked-as-herdr-is).
    let fixture = Fixture::new();
    // What a key types is read here, not how fast: each call of the relay
    // waits as long as the product's other calls of Rex, so that a busy host
    // refuses no key.
    let profile = fixture
        .profile()
        .with_relay_bound(flume::profiles::terminal::rex::BOUND);
    let handed = |full: &str| {
        full.parse::<Key>()
            .is_ok_and(|key| matches!(rex_key(&key), RexKey::Key(_)))
    };
    let leads = [
        "",
        "ctrl+",
        "alt+",
        "shift+",
        "ctrl+alt+",
        "ctrl+shift+",
        "alt+shift+",
        "ctrl+alt+shift+",
    ];
    let mut bare: Vec<String> = KeyName::named().iter().map(ToString::to_string).collect();
    bare.extend((0x21u8..0x7f).map(|byte| char::from(byte).to_string()));
    bare.push("\u{e9}".into());
    let names: Vec<String> = bare
        .iter()
        .flat_map(|name| leads.iter().map(move |lead| format!("{lead}{name}")))
        .collect();
    // The keys are typed into KEY_BLOCKS blocks side by side, each its
    // own `cat`, as each step is read by what its block's `cat` read.
    let share = names.len().div_ceil(KEY_BLOCKS);
    let blocks: Vec<(Identity, Block)> = names
        .chunks(share)
        .enumerate()
        .map(|(index, _)| {
            let place = format!("fix--keys{index}");
            let who = identity_of(&place, 1);
            let block = opened_at(
                &fixture,
                &profile,
                &fixture.place(&place),
                &who,
                &fixture.command(&[("STAND_IN_CAT", "1")]),
                &OpenIn::Own,
                None,
            );
            (who, block)
        })
        .collect();
    let typed_in = |who: &Identity, block: &Block, names: &[String], around: bool| {
        let log = fixture
            .path("log")
            .join(block.id.strip_prefix("block:").unwrap_or(&block.id));
        fs::write(log.join("go"), "").expect("the stand-in told to run cat");
        let cat = log.join("cat");
        within("the block's cat did not run", || cat.exists());
        let mut relay = profile.relay(who).expect("the block is relayed");
        let apart = || {
            rex(&block.socket, &["send", "-b", &block.id, "--", APART]);
        };
        let mut steps: Vec<(String, Step)> = vec![];
        for full in names {
            let key: Key = full.parse().unwrap_or_else(|words| panic!("{words}"));
            steps.push((
                full.clone(),
                Step::Relay(relay.typed(&Typed::Keys(vec![key]))),
            ));
            apart();
        }
        for full in names.iter().filter(|full| !handed(full)) {
            let own = try_rex(&block.socket, &["send-key", "-b", &block.id, full]);
            steps.push((full.clone(), Step::Own(own)));
            apart();
        }
        if around {
            let keys = |names: &[&str]| {
                Typed::Keys(names.iter().map(|name| name.parse().unwrap()).collect())
            };
            for around in [
                ["a", "?", "b"],
                ["a", "ctrl+?", "b"],
                ["A", "ctrl+shift+a", "b"],
            ] {
                steps.push((around.join(" "), Step::Relay(relay.typed(&keys(&around)))));
                apart();
            }
        }
        let typed = read_apart(&cat, steps.len());
        assert!(
            matches!(relay.screen(), RelayScreen::Shows(_)),
            "the block reads gone once every key was typed"
        );
        (steps, typed)
    };
    let (steps, typed): (Vec<(String, Step)>, Vec<Vec<u8>>) = std::thread::scope(|scope| {
        let typing: Vec<_> = blocks
            .iter()
            .zip(names.chunks(share))
            .enumerate()
            .map(|(index, ((who, block), names))| {
                let typed_in = &typed_in;
                scope.spawn(move || typed_in(who, block, names, index == 0))
            })
            .collect();
        typing
            .into_iter()
            .map(|one| {
                one.join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            })
            .fold((vec![], vec![]), |(mut steps, mut typed), (more, read)| {
                steps.extend(more);
                typed.extend(read);
                (steps, typed)
            })
    });
    let cannot = |full: &str| format!("{full} is a key Rex 1.0.1 cannot type");
    let mut unread = vec![];
    let mut by_send_key: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for ((full, step), bytes) in steps.iter().zip(&typed) {
        if let (Step::Relay(Ok(())), true) = (step, handed(full)) {
            by_send_key.insert(full.clone(), bytes.clone());
        }
        if let Step::Own(Ok(_)) = step {
            by_send_key.insert(full.clone(), bytes.clone());
        }
    }
    let own_of = |full: &str| by_send_key.get(full).cloned();
    for ((full, step), bytes) in steps.iter().zip(&typed) {
        let key: Option<Key> = full.parse().ok();
        let base = key.as_ref().map(|key| key.name);
        let led = key
            .as_ref()
            .is_some_and(|key| key.ctrl || key.alt || key.shift);
        match step {
            Step::Relay(Ok(())) if key.is_some() => {
                if bytes.is_empty() {
                    unread.push(format!("{full} typed nothing"));
                }
                if let (Some(KeyName::Char(one)), false) = (base, led) {
                    assert_eq!(bytes, one.to_string().as_bytes(), "{full}");
                }
                if let (Some(KeyName::Char(_) | KeyName::Space), true) =
                    (base, key.as_ref().is_some_and(|key| key.alt))
                {
                    if let Some(rest) = own_of(&without(full, &["alt+"])) {
                        let mut expected = vec![0x1b];
                        expected.extend(rest);
                        assert_eq!(bytes, &expected, "{full} is ESC before what its alt+ leads");
                    }
                }
                if let Some(KeyName::Char(one @ 'a'..='z')) = base {
                    if full == &format!("shift+{one}") {
                        assert_eq!(bytes, one.to_ascii_uppercase().to_string().as_bytes());
                    }
                }
            }
            Step::Relay(Err(words)) if key.is_some() => {
                assert!(
                    words.starts_with(&cannot(full)) && !handed(full),
                    "{full}: {words}"
                );
                assert!(bytes.is_empty(), "{full} refused typed {bytes:?}");
            }
            Step::Relay(result) => {
                let expected: &[u8] = match full.as_str() {
                    "a ? b" => b"a?b",
                    "a ctrl+? b" => b"ab",
                    _ => b"Ab",
                };
                assert_eq!(bytes, expected, "{full}");
                match (full.as_str(), result) {
                    ("a ? b", Ok(())) => {}
                    ("a ctrl+? b", Err(words)) => assert_eq!(
                        words,
                        &format!(
                            "{}; nothing was sent for it, and the keys around it were typed",
                            cannot("ctrl+?")
                        )
                    ),
                    ("A ctrl+shift+a b", Err(words)) => {
                        assert!(words.starts_with(&cannot("ctrl+shift+a")), "{words}")
                    }
                    other => panic!("{other:?}"),
                }
            }
            Step::Own(own) => match base {
                Some(KeyName::Char(one)) if !one.is_ascii() || SEND_KEY_REFUSES.contains(&one) => {
                    let words = own.as_ref().expect_err(full);
                    assert!(words.contains("unknown key"), "{full}: {words}");
                }
                Some(KeyName::Char(one)) if one.is_ascii_uppercase() => {
                    assert!(own.is_ok(), "{full}: {own:?}");
                    let small = full.replace(one, &one.to_ascii_lowercase().to_string());
                    assert_eq!(
                        Some(bytes.clone()),
                        own_of(&small),
                        "the pinned Rex's send-key types {full} as {small}"
                    );
                }
                _ => {
                    assert!(own.is_ok(), "{full}: {own:?}");
                    let dropped = ["ctrl+", "alt+", "shift+"]
                        .iter()
                        .flat_map(|one| {
                            [
                                vec![*one],
                                vec!["ctrl+", "alt+", "shift+"]
                                    .into_iter()
                                    .filter(|other| other != one)
                                    .collect(),
                            ]
                        })
                        .any(|leads| {
                            let fewer = without(full, &leads);
                            fewer != *full && own_of(&fewer).as_ref() == Some(bytes)
                        });
                    assert!(
                        bytes.is_empty() || dropped,
                        "the pinned Rex's send-key types {full} as {bytes:?}, as the person typed it"
                    );
                }
            },
        }
    }
    assert!(unread.is_empty(), "{unread:#?}");
}

#[test]
fn a_close_rex_cannot_make_is_refused() {
    // An agent's server stopped so its block cannot be closed, and the
    // agent closed: the close refused, and not reported.
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let who = identity(1);
    opened(&fixture, &profile, &who, &fixture.command(&[]));
    let pid = fixture.freeze("flume");
    let closed = profile.close(&who);
    let state = profile.state(&who);
    fixture.thaw(pid);
    assert!(matches!(closed, Closed::Refused { .. }), "{closed:?}");
    assert_ne!(state, AgentState::Stopped);
    assert!(profile.block(&who).is_some(), "the record was dropped");
    assert_eq!(profile.close(&who), Closed::Closed);
    assert_eq!(profile.state(&who), AgentState::Stopped);
}

#[test]
fn s47_the_last_place_on_a_base_closes_its_window_and_rex_session() {
    // The last place on a base tidied: its window and its base's Rex
    // session closed, and the server still runs
    // (when-a-place-goes-what-the-terminal-made-for-it-goes-and-nothing-a-person-put-there).
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let who = identity(1);
    let place = fixture.place("fix--one");
    opened(&fixture, &profile, &who, &fixture.command(&[]));
    assert_eq!(profile.close(&who), Closed::Closed);
    let tidy = profile.tidy(&place);
    assert_eq!(
        tidy,
        TerminalTidy {
            closed: vec![
                "the window fix--one".to_string(),
                "the Rex session repository main".to_string()
            ],
            kept: vec![],
        }
    );
    assert!(
        fixture.sessions("flume").is_empty(),
        "{:?}",
        fixture.sessions("flume")
    );
    assert!(profile.kept().is_empty());
    assert_eq!(profile.tidy(&place), TerminalTidy::default());
}

#[test]
fn s48_a_persons_block_keeps_the_rex_session_named() {
    // A person's block opened in a base's Rex session, and the base's last
    // place tidied: the place's window closed, the Rex session kept, and
    // kept naming it with the person's block
    // (when-a-place-goes-what-the-terminal-made-for-it-goes-and-nothing-a-person-put-there).
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let who = identity(1);
    let place = fixture.place("fix--one");
    opened(&fixture, &profile, &who, &fixture.command(&[]));
    let (session, _) = profile
        .base_session(&place)
        .expect("the base's Rex session");
    let mine = fixture.rex(
        "flume",
        &[
            "api",
            "call",
            "-s",
            &session,
            "session.new_window",
            &json!({"window_label": "mine", "focus": false, "layout": {"block": {"flavor": "com.superlogical.terminal.shell", "options": {"shell": "none", "login": false, "command": ["/bin/sleep", "600"], "exit": {"on_completion": false}}}}}).to_string(),
        ],
    )["block_ids"][0]
        .as_str()
        .expect("the person's block")
        .to_string();
    assert_eq!(profile.close(&who), Closed::Closed);
    let tidy = profile.tidy(&place);
    assert_eq!(tidy.closed, vec!["the window fix--one".to_string()]);
    assert_eq!(tidy.kept.len(), 1, "{tidy:?}");
    assert!(
        tidy.kept[0].contains("repository main") && tidy.kept[0].contains(&mine),
        "{tidy:?}"
    );
    let kept = profile.kept();
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert!(kept[0].contains(&mine), "{kept:?}");
    assert_eq!(
        fixture.sessions("flume"),
        vec!["repository main".to_string()]
    );
}

#[test]
fn a_recipient_block_is_sent_to_and_read_by_its_name() {
    // A block the test opened, no agent of flume's, sent to and read by
    // rex:<block>@<socket>: waiting, it takes a notice, its held input
    // cleared; working, it is refused with nothing typed, and takes the
    // notice once it waits again; asking, it is refused with nothing typed;
    // gone, it is not found
    // (a-roles-deliveries-wait-at-its-address-and-reach-its-session-as-one-batch).
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let block = fixture.stand_in_block("w", "recipient", &[("STAND_IN_WORK", "3")]);
    let name = block.shown();
    assert_eq!(profile.session_state(&name), Some(AgentState::Waiting));
    rex(&block.socket, &["send", "-b", &block.id, "--", "held "]);
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(profile.send_to(&name, "a notice"), ToSession::Sent);
    assert_eq!(fixture.got(&block.id), vec!["a notice".to_string()]);
    within("the recipient did not work", || {
        profile.session_state(&name) == Some(AgentState::Working)
    });
    assert!(matches!(
        profile.send_to(&name, "a second"),
        ToSession::Refused { reason } if reason.contains("works")
    ));
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(
        (
            fixture.kept(&block.id, "got").len(),
            fixture.kept(&block.id, "events")
        ),
        (1, vec!["cleared".to_string()]),
        "something was typed at work"
    );
    within("the recipient did not wait again", || {
        profile.session_state(&name) == Some(AgentState::Waiting)
    });
    assert_eq!(profile.send_to(&name, "a second"), ToSession::Sent);
    let deadline = Instant::now() + Duration::from_secs(20);
    while fixture.kept(&block.id, "got").len() < 2 {
        assert!(
            Instant::now() < deadline,
            "the second notice was never taken"
        );
        std::thread::sleep(Duration::from_millis(200));
    }
    within("the recipient did not wait again", || {
        profile.session_state(&name) == Some(AgentState::Waiting)
    });
    typed(&block, "report blocked");
    within("the recipient did not ask", || {
        profile.session_state(&name) == Some(AgentState::Asking)
    });
    assert!(matches!(
        profile.send_to(&name, "into a question"),
        ToSession::Refused { .. }
    ));
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(
        fixture.kept(&block.id, "got").len(),
        2,
        "something was typed"
    );
    rex(&block.socket, &["block", "close", &block.id]);
    assert_eq!(profile.session_state(&name), None);
    assert_eq!(profile.send_to(&name, "to nobody"), ToSession::NotFound);
}

#[test]
fn a_recipient_block_at_work_is_typed_nothing() {
    // A recipient's block at work: a block the test opened that reports
    // working is refused, naming that the session works, and nothing is
    // typed into it, no ctrl+c among it
    // (a-roles-deliveries-wait-at-its-address-and-reach-its-session-as-one-batch).
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let block = fixture.stand_in_block("w", "recipient", &[("STAND_IN_WORK", "30")]);
    let name = block.shown();
    assert_eq!(profile.send_to(&name, "begin"), ToSession::Sent);
    within("the recipient did not work", || {
        profile.session_state(&name) == Some(AgentState::Working)
    });
    let events = fixture.kept(&block.id, "events");
    match profile.send_to(&name, "a notice") {
        ToSession::Refused { reason } => assert!(reason.contains("works"), "{reason}"),
        other => panic!("a send to a block at work gave {other:?}"),
    }
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(fixture.kept(&block.id, "got"), vec!["begin".to_string()]);
    assert_eq!(
        fixture.kept(&block.id, "events"),
        events,
        "a ctrl+c at work"
    );
}

#[test]
fn a_role_runs_address_reaches_its_block() {
    // A role run opened under the address east/ops: a notice to east/ops
    // reaches its block, and no second open carries east/ops while it
    // lives
    // (a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares).
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let who = identity(1);
    let block = opened_at(
        &fixture,
        &profile,
        &fixture.place("fix--one"),
        &who,
        &fixture.command(&[]),
        &OpenIn::Own,
        Some("east/ops"),
    );
    assert_eq!(profile.session_state("east/ops"), Some(AgentState::Waiting));
    assert_eq!(profile.send_to("east/ops", "a notice"), ToSession::Sent);
    assert_eq!(fixture.got(&block.id), vec!["a notice".to_string()]);
    let second = profile.open(
        &fixture.place("ops--two"),
        &fixture.folder("ops--two"),
        &fixture.command(&[]),
        &identity_of("ops--two", 1),
        &OpenIn::Own,
        Some("east/ops"),
    );
    assert!(
        matches!(&second, Opened::Refused { reason } if reason.contains("east/ops")),
        "{second:?}"
    );
    assert_eq!(profile.close(&who), Closed::Closed);
    assert_eq!(profile.session_state("east/ops"), None);
}

#[test]
fn a_standing_agent_is_given_by_its_label() {
    // A block labelled ops runs a program that reports idle in the server
    // of the session east: the agents of east give ops waiting at
    // rex:<block>@<8 hex>, which send_to reaches; a part whose server
    // does not run gives none and starts nothing.
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let block = fixture.stand_in_block("east", "ops", &[]);
    let AgentsIn::Read { agents } = profile.agents_in(Some("east")) else {
        panic!("the agents of east were not read");
    };
    assert_eq!(
        agents,
        vec![NamedAgent {
            name: "ops".into(),
            at: block.address(),
            state: AgentState::Waiting,
        }]
    );
    assert_eq!(profile.send_to(&agents[0].at, "a notice"), ToSession::Sent);
    assert_eq!(fixture.got(&block.id), vec!["a notice".to_string()]);
    assert_eq!(
        profile.agents_in(Some("desk")),
        AgentsIn::Read { agents: vec![] }
    );
    assert!(
        !fixture.state.socket("desk").exists(),
        "a server was started for desk"
    );
}

/// The session a command run under the `REX_BLOCK` and `REX_SERVER`
/// this process is given names, by a profile built with the caller those
/// variables give, written where `FLUME_REX_SESSION_OUT` says: the half
/// of `a_command_in_a_labelled_block_is_named_as_its_agent_is_given` that
/// runs as a command in the block does.
#[test]
fn rex_session_child() {
    let Some(out) = std::env::var_os("FLUME_REX_SESSION_OUT") else {
        return;
    };
    let folder = PathBuf::from(&out).with_extension("rex");
    let session = Rex::new(folder, Arc::new(FakeTerminalRecords::default()))
        .with_caller(caller())
        .session()
        .expect("its socket kept")
        .unwrap_or_default();
    fs::write(out, session).expect("the session written");
}

#[test]
fn a_command_in_a_labelled_block_is_named_as_its_agent_is_given() {
    // A command in a labelled Rex block: a stand-in block labelled ops in
    // east, and a profile built with the REX_BLOCK and REX_SERVER that
    // block's program ran under names the session the profile's agents_in
    // of east gives ops at, so a command in a standing agent's block names
    // that agent's session.
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let block = fixture.stand_in_block("east", "ops", &[]);
    let ran_under = |name: &str| {
        fixture
            .kept_text(&block.id, name)
            .unwrap_or_else(|| panic!("the stand-in kept no {name}"))
    };
    let (rex_block, rex_server) = (ran_under("block"), ran_under("server"));
    let out = fixture.path("caller-session");
    let child = Command::new(std::env::current_exe().expect("the test binary"))
        .args(["--exact", "terminal_rex::rex_session_child", "--nocapture"])
        .env("FLUME_REX_SESSION_OUT", &out)
        .env("REX_BLOCK", &rex_block)
        .env("REX_SERVER", &rex_server)
        .env_remove("REX_SESSION")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("the child runs");
    assert!(child.success(), "the child failed");
    let AgentsIn::Read { agents } = profile.agents_in(Some("east")) else {
        panic!("the agents of east were not read");
    };
    let at = agents
        .into_iter()
        .find(|agent| agent.name == "ops")
        .map(|agent| agent.at)
        .expect("ops given");
    assert_eq!(
        fs::read_to_string(&out).expect("the child's session"),
        at,
        "the session a command in ops's block names, run under {rex_block} on {rex_server}"
    );
}

#[test]
fn runs_reads_three_parts_at_once_and_starts_none() {
    // Work's server runs, desk's does not, and the terminal's own is
    // stopped so it answers nothing: runs gives work running, desk not
    // running and flume not read within about a second, and no server is
    // started at desk's socket.
    let fixture = Fixture::new();
    let profile = fixture.profile();
    fixture.server("work");
    fixture.server("flume");
    let pid = fixture.freeze("flume");
    let began = Instant::now();
    let runs = profile.runs(&[Some("work"), Some("desk"), None]);
    let took = began.elapsed();
    fixture.thaw(pid);
    assert_eq!(
        runs[0],
        SessionRuns::Runs {
            name: "work".into()
        }
    );
    assert_eq!(
        runs[1],
        SessionRuns::NotRunning {
            name: "desk".into()
        }
    );
    assert!(
        matches!(&runs[2], SessionRuns::Unread { reason } if reason.contains("within 1 seconds")),
        "{runs:?}"
    );
    assert!(took < Duration::from_millis(2500), "runs took {took:?}");
    assert!(
        !fixture.state.socket("desk").exists(),
        "desk's server was started"
    );
    assert!(matches!(
        &profile.runs(&[Some("../x")])[0],
        SessionRuns::Unread { reason } if reason.contains("../x")
    ));
}

/// The clues of the place `fix--one` with `line`, its agent `who` and one
/// place running on its base.
fn clues(who: &Identity, line: &str) -> Clues {
    Clues {
        stage: "code".into(),
        state: "working".into(),
        agent: Some(who.clone()),
        base: BaseCount {
            running: 1,
            ..BaseCount::default()
        },
        line: line.into(),
    }
}

/// Each record the profile keeps of its agents, its bases' Rex sessions
/// and its places' windows, with what it holds.
fn records(fixture: &Fixture) -> Vec<(String, String)> {
    fixture.state.records.every("").expect("the records")
}

/// The label of each block of the Rex session `session` on the session
/// `name`'s server, by its id.
fn block_labels(fixture: &Fixture, name: &str, session: &str) -> BTreeMap<String, String> {
    fixture.rex(name, &["api", "call", "-s", session, "session.view"])["windows"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|window| window["layers"].as_array().into_iter().flatten())
        .flat_map(|layer| layer["blocks"].as_array().into_iter().flatten())
        .filter_map(|block| {
            Some((
                block["block_id"].as_str()?.to_string(),
                block["label"].as_str()?.to_string(),
            ))
        })
        .collect()
}

/// The base's count as the seam gives it for one place running.
const ONE_RUNNING: &str = "1 running · 0 asking · 0 waiting on caller · 0 stalled";

#[test]
fn show_labels_the_places_window_and_its_bases_rex_session() {
    // The place's window labelled `fix--one · <line>` and its base's Rex
    // session `<repository> main · <count>`, read back by session.view and
    // session.list; its block keeps its Rex name, no record is written, and
    // a label past 128 characters is set as its first 128.
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let who = identity(1);
    let place = fixture.place("fix--one");
    let block = opened(&fixture, &profile, &who, &fixture.command(&[]));
    let (session, _) = profile
        .base_session(&place)
        .expect("the base's Rex session");
    let before = records(&fixture);
    assert_eq!(
        profile.show(&place, &clues(&who, "code · run 1 · working")),
        Shown::Shown
    );
    assert_eq!(
        fixture.windows("flume", &session),
        vec![(
            "fix--one · code · run 1 · working".to_string(),
            vec![block.id.clone()]
        )]
    );
    assert_eq!(
        fixture.sessions("flume"),
        vec![format!("repository main · {ONE_RUNNING}")]
    );
    assert_eq!(
        block_labels(&fixture, "flume", &session),
        BTreeMap::from([(block.id.clone(), rex_name(&who))]),
        "a block was relabelled"
    );
    let line = format!("code · {}", "\u{e9}".repeat(200));
    assert_eq!(profile.show(&place, &clues(&who, &line)), Shown::Shown);
    let first: String = format!("fix--one · {line}").chars().take(128).collect();
    assert_eq!(
        fixture.windows("flume", &session),
        vec![(first, vec![block.id.clone()])]
    );
    assert_eq!(records(&fixture), before, "show wrote a record");
}

#[test]
fn show_passes_over_a_window_rex_closed_and_fails_naming_a_server_that_does_not_answer() {
    // The place's agent closed, so Rex closes its window with its last
    // block: show passes over the window, drops its record and labels the
    // base's Rex session. The place's next agent opened in a window of its
    // own, and the server stopped so it answers nothing: show fails within
    // its bound, naming that window and the Rex session
    // (rex-is-flumes-second-terminal-bound-and-checked-as-herdr-is).
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let who = identity(1);
    let place = fixture.place("fix--one");
    opened(&fixture, &profile, &who, &fixture.command(&[]));
    let (session, _) = profile
        .base_session(&place)
        .expect("the base's Rex session");
    assert_eq!(profile.close(&who), Closed::Closed);
    assert!(
        fixture.windows("flume", &session).is_empty(),
        "Rex kept the window: {:?}",
        fixture.windows("flume", &session)
    );
    assert_eq!(
        profile.show(&place, &clues(&who, "code · run 1 · waiting")),
        Shown::Shown
    );
    assert_eq!(
        fixture.sessions("flume"),
        vec![format!("repository main · {ONE_RUNNING}")]
    );
    assert_eq!(
        profile.window(&place),
        None,
        "show kept the record of a window Rex closed"
    );
    let next = identity(2);
    opened(&fixture, &profile, &next, &fixture.command(&[]));
    let (window, _) = profile.window(&place).expect("the next agent's window");
    let pid = fixture.freeze("flume");
    let began = Instant::now();
    let shown = profile.show(&place, &clues(&next, "code · run 2 · working"));
    let took = began.elapsed();
    fixture.thaw(pid);
    let Shown::Failed { reason } = shown else {
        panic!("show gave {shown:?}");
    };
    assert!(
        reason.contains(&window)
            && reason.contains(&session)
            && reason.contains(&format!("within {} seconds", BOUND.as_secs())),
        "{reason}"
    );
    assert!(
        took < BOUND * 2 + Duration::from_secs(2),
        "show took {took:?}"
    );
}

#[test]
fn attach_for_the_app_names_the_socket_to_add_where_no_app_is_a_client() {
    // No server at w's socket and no app a client of it: attach for the
    // app starts w's server and refuses, naming its socket and the Rex
    // app's Remote Hosts; client.list there gives each of the command
    // line's clients by client_id and info.kind, none app.
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let socket = fixture.state.socket("w");
    assert!(
        try_rex(&socket, &["api", "call", "server.status"]).is_err(),
        "w's server ran before"
    );
    let attached = profile.attach(Some("w"), View::App);
    fixture.server_pid("w");
    let Attached::Refused { reason } = attached else {
        panic!("attach gave {attached:?}");
    };
    assert!(
        reason.contains(&socket.display().to_string()) && reason.contains("Remote Hosts"),
        "{reason}"
    );
    let listed = fixture.rex("w", &["api", "call", "client.list"]);
    let clients = listed["clients"].as_array().cloned().unwrap_or_default();
    assert!(
        clients.iter().any(|client| client["info"]["kind"] == "cli"),
        "{listed}"
    );
    for client in &clients {
        assert!(
            client["client_id"]
                .as_str()
                .is_some_and(|id| id.starts_with("client:")),
            "{client}"
        );
        assert!(client["info"]["kind"].is_string(), "{client}");
        assert_ne!(client["info"]["kind"], "app", "{client}");
    }
}

/// The stand-in as the agent seam reads it: started once it wrote its
/// mark, a prompt received once it took the prompt's line; it asks
/// nothing and starts no own work.
struct StandIn {
    fixture_log: PathBuf,
    program: String,
    terminal: Rex,
}

impl StandIn {
    fn kept(&self, agent: &Identity, name: &str) -> Option<String> {
        let block = self.terminal.block(agent)?;
        let id = block
            .id
            .strip_prefix("block:")
            .unwrap_or(&block.id)
            .to_string();
        fs::read_to_string(self.fixture_log.join(id).join(name)).ok()
    }
}

impl Agent for StandIn {
    fn command(
        &self,
        _folder: &str,
        _settings: &Settings,
        _standing: Option<&str>,
        _mode: Option<&str>,
        _own: &BTreeMap<String, Value>,
        _holds: &flume_seams::Held,
        _resume: Option<&str>,
        _env: &BTreeMap<String, String>,
        _place: &PlaceRef,
        _identity: &Identity,
        _secret: &Secret,
        prompt: &str,
    ) -> AgentCommand {
        AgentCommand {
            session: Default::default(),
            unwritten: None,
            program: self.program.clone(),
            args: vec![],
            env: BTreeMap::from([
                (
                    "STAND_IN_LOG".to_string(),
                    self.fixture_log.to_string_lossy().into_owned(),
                ),
                ("PATH".to_string(), "/usr/bin:/bin".to_string()),
            ]),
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

/// An engine over `world`'s fakes with the Rex profile for its terminal,
/// the host's multiplexer and the resolver's `rex`, the store in the
/// fixture's state and the host's own clock
/// (each-stream-runs-its-agents-in-its-own-terminal-and-an-agent-stays-where-it-opened).
fn engine(fixture: &Fixture, world: &World) -> Engine {
    let state = fixture.path("flume");
    let rex: Arc<dyn Terminal> = Arc::new(fixture.profile());
    world.resolver.with_terminal(NAME, rex.clone());
    let config = HostConfig {
        terminal: Some(NAME.into()),
        ..HostConfig::default()
    };
    Engine::new(
        world.resolver.clone(),
        rex,
        Arc::new(StateDir::at(&state)),
        world.drives.clone(),
        world.history.clone(),
        Arc::new(RealHost::new(&state, config, Some("caller".into()))),
        world.defaults.clone(),
    )
    // One flume host runs the test's every step.
    .with_held_states(world.store.states())
    .with_fetcher(world.fetcher.clone())
}

fn stage_state(fixture: &Fixture, world: &World, place: &PlaceId, name: &str) -> StageState {
    match engine(fixture, world).status(Some(place)) {
        Answer::Status { places, .. } => places[0]
            .stages
            .iter()
            .find(|stage| stage.name == name)
            .map(|stage| stage.state)
            .expect("the stage"),
        other => panic!("status answered {other:?}"),
    }
}

#[test]
fn a_done_agent_with_nothing_delivered_waits_and_no_settle_ends_it() {
    // A quiet block with nothing delivered: a stage's agent under Rex
    // reports done with no deliverable and no stop-short; its state reads
    // waiting, and no settle ends the stage or its agent
    // (a-stage-ends-only-when-its-deliverable-exists-or-its-agent-stops-short).
    let fixture = Fixture::new();
    let world = World::new();
    let repository = fixture.path("repository").to_string_lossy().into_owned();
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
    let mut code = stage("code", Some(Deliverable::Commits), "{{brief}} {{needs}}");
    code.agents = vec![Settings {
        program: Some("stand-in".into()),
        ..Settings::default()
    }];
    world
        .kinds
        .set_kinds(&repository, vec![kind("two", false, vec![code])]);
    world.resolver.bind_agent(
        "stand-in",
        Arc::new(StandIn {
            fixture_log: fixture.path("log"),
            program: fixture.path("bin/claude").to_string_lossy().into(),
            terminal: fixture.profile(),
        }),
    );
    world
        .place
        .locate_under(&fixture.path("data").to_string_lossy());
    let id = PlaceId::new(
        world
            .place
            .location(&repository, "two--one")
            .expect("the place's location"),
    );
    fs::create_dir_all(&id.0).expect("the place's folder");
    let answer = engine(&fixture, &world).launch(&Launch {
        repository: repository.clone(),
        kind: "two".into(),
        name: "one".into(),
        base: "main".into(),
        brief: Some("fix the bug".into()),
        ..Launch::default()
    });
    assert!(answer.refusal().is_none(), "the launch: {answer:?}");
    let deadline = Instant::now() + Duration::from_secs(60);
    while stage_state(&fixture, &world, &id, "code") != StageState::Begun {
        assert!(
            Instant::now() < deadline,
            "the code stage did not begin: {:?}",
            stage_state(&fixture, &world, &id, "code")
        );
        engine(&fixture, &world).settle(Some(&id));
    }
    let code = Identity {
        repository: flume_core::repository_id(&format!("{repository}/.git")),
        place: "two--one".into(),
        stage: "code".into(),
        start: 1,
        resume: 0,
    };
    let profile = fixture.profile();
    let block = profile.block(&code).expect("the block recorded");
    within("the agent did not finish its turn", || {
        profile.state(&code) == AgentState::Waiting && !fixture.kept(&block.id, "got").is_empty()
    });
    for _ in 0..3 {
        engine(&fixture, &world).settle(Some(&id));
    }
    assert_eq!(
        stage_state(&fixture, &world, &id, "code"),
        StageState::Begun,
        "a quiet stage with nothing delivered (39, I1)"
    );
    assert!(
        try_rex(
            &block.socket,
            &["block", "call", "-b", &block.id, "process"]
        )
        .is_ok(),
        "the quiet agent's block was closed"
    );
    assert_eq!(profile.state(&code), AgentState::Waiting, "the agent");
}

/// The terminal seam's scenarios against the profile, over a fixture of
/// their own: the caller a block of its own server's, a stubborn agent held
/// from ending by stopping its server's process, no view offered and no
/// start held, a block moved beside a person's in another window as the
/// pinned Rex's `move` moves one, a person's block and a recipient's block
/// opened by the test, and runs' parts started or not.
struct Harness {
    fixture: Fixture,
    seam: Rex,
    /// The seam with a start bound of [`NEVER_UP_START`], for a program
    /// that never reports.
    never_up_seam: Rex,
    caller: Block,
    /// Each server the harness stopped, to wake once it is dropped.
    frozen: std::cell::RefCell<Vec<i32>>,
}

impl Harness {
    fn new() -> Harness {
        let fixture = Fixture::new();
        let caller = Block {
            id: "block:01a1d7f4-0000-7000-8000-00000000ca11".into(),
            socket: fixture.state.socket("w"),
        };
        let seam = fixture
            .profile()
            .with_start_timeout(Duration::from_secs(8))
            .with_caller(Some(caller.clone()));
        Harness {
            fixture,
            never_up_seam: seam.clone().with_start_timeout(NEVER_UP_START),
            seam,
            caller,
            frozen: std::cell::RefCell::default(),
        }
    }
}

impl Drop for Harness {
    fn drop(&mut self) {
        for pid in self.frozen.borrow().iter() {
            self.fixture.thaw(*pid);
        }
    }
}

impl TerminalHarness for Harness {
    type Seam = Rex;

    fn seam(&self) -> &Rex {
        &self.seam
    }

    fn shared(&self) -> Arc<dyn Terminal> {
        Arc::new(self.seam.clone())
    }

    fn place(&self) -> PlaceRef {
        self.fixture.place("fix--one")
    }

    fn folder(&self) -> String {
        self.fixture.folder("fix--one")
    }

    fn command(&self) -> AgentCommand {
        self.fixture.command(&[])
    }

    fn sends(&self) -> bool {
        true
    }

    fn closes(&self) -> bool {
        true
    }

    fn stubborn(&self, identity: &Identity) {
        let block = self.seam.block(identity).expect("the block recorded");
        let name = block
            .socket
            .file_stem()
            .expect("the socket's name")
            .to_string_lossy()
            .into_owned();
        let pid = self.fixture.freeze(&name);
        self.frozen.borrow_mut().push(pid);
    }

    fn session(&self) -> Option<String> {
        Some(self.caller.address())
    }

    fn shows(&self) -> bool {
        true
    }

    fn leave_typed(&self, identity: &Identity, text: &str) {
        within("the stand-in did not come up waiting", || {
            self.seam.state(identity) == AgentState::Waiting
        });
        let block = self.seam.block(identity).expect("the block recorded");
        rex(&block.socket, &["send", "-b", &block.id, "--", text]);
        std::thread::sleep(Duration::from_millis(300));
    }

    fn submitted(&self, identity: &Identity) -> Vec<String> {
        let block = self.seam.block(identity).expect("the block recorded");
        self.fixture.got(&block.id)
    }

    /// The stand-in in the agent's block ended by its process id.
    fn end_program(&self, identity: &Identity) {
        let block = self.seam.block(identity).expect("the block recorded");
        let pid = self
            .fixture
            .kept_text(&block.id, "pid")
            .expect("the stand-in's process id");
        end_stand_in(&pid);
    }

    /// Rex holds no start at a question it can read.
    fn held(&self) -> Option<AgentCommand> {
        None
    }

    fn never_up(&self) -> Option<AgentCommand> {
        Some(self.fixture.command(&[("STAND_IN_SILENT", "1")]))
    }

    fn never_up_seam(&self) -> &Rex {
        &self.never_up_seam
    }

    fn makes(&self) -> bool {
        true
    }

    fn person_pane(&self, place: &PlaceRef) {
        let (session, socket) = self
            .seam
            .base_session(place)
            .expect("the base's Rex session");
        rex(
            &socket,
            &[
                "api",
                "call",
                "-s",
                &session,
                "session.new_window",
                &json!({
                    "window_label": "mine",
                    "focus": false,
                    "layout": {"block": {
                        "flavor": "com.superlogical.terminal.shell",
                        "options": {
                            "shell": "none",
                            "login": false,
                            "command": ["/bin/sleep", "600"],
                            "exit": {"on_completion": false},
                        },
                    }},
                })
                .to_string(),
            ],
        );
    }

    /// The agent's block moved beside a person's block in another window
    /// of its Rex session, by the pinned Rex's `move`, which keeps a
    /// block's id.
    fn move_pane(&self, identity: &Identity) {
        let place = self.place();
        self.person_pane(&place);
        let (session, socket) = self
            .seam
            .base_session(&place)
            .expect("the base's Rex session");
        let block = self.seam.block(identity).expect("the block recorded");
        let view = rex(&socket, &["api", "call", "-s", &session, "session.view"]);
        let mine = view["windows"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|window| window["label"] == "mine")
            .and_then(|window| window["layers"][0]["blocks"][0]["block_id"].as_str())
            .expect("the person's block")
            .to_string();
        rex(
            &socket,
            &["move", "-s", &session, &block.id, "right", &mine],
        );
    }

    /// The profile labels the place's window and its base's Rex session.
    fn shows_clues(&self) -> bool {
        true
    }

    fn recipient(&self) -> Option<String> {
        Some(self.fixture.stand_in_block("w", "recipient", &[]).shown())
    }

    /// A stand-in block given a first input, at which it works for a
    /// minute, as a session that began a turn does.
    fn working_recipient(&self) -> Option<String> {
        let block = self
            .fixture
            .stand_in_block("w", "busy", &[("STAND_IN_WORK", "60")]);
        let name = block.shown();
        let profile = self.fixture.profile();
        assert_eq!(profile.send_to(&name, "begin"), ToSession::Sent);
        within("the busy recipient did not work", || {
            profile.session_state(&name) == Some(AgentState::Working)
        });
        Some(name)
    }

    fn received(&self, session: &str, awaited: usize) -> Vec<String> {
        let read = addressed(&*self.fixture.state.records, "rex", session);
        let Ok(Addressed::At { id, socket }) = read else {
            panic!("{session} names no block: {read:?}");
        };
        let block = Block { id, socket };
        self.fixture.got_at_least(&block.id, awaited)
    }

    fn no_session(&self) -> String {
        Block {
            id: "block:01a1d7f4-0000-7000-8000-000000000000".into(),
            socket: self.fixture.state.socket("flume"),
        }
        .shown()
    }

    /// The pinned Rex has no terminal client, and no app runs on a gate's
    /// host, so attach for the app refuses there, naming the socket to add
    /// under the Rex app's Remote Hosts.
    fn views(&self) -> Vec<View> {
        vec![]
    }

    fn parts(&self) -> Vec<Option<String>> {
        vec![None, Some("w".into())]
    }

    fn refuse_attach(&self, _view: View) -> bool {
        false
    }

    /// The session `w`, whose server does not run, and the terminal's own,
    /// whose server the harness starts.
    fn runs_parts(&self) -> Vec<(Option<String>, SessionRuns)> {
        self.fixture.server("flume");
        vec![
            (
                Some("w".into()),
                SessionRuns::NotRunning { name: "w".into() },
            ),
            (
                None,
                SessionRuns::Runs {
                    name: "flume".into(),
                },
            ),
        ]
    }

    fn named_agent(&self, session: &str, name: &str) -> bool {
        self.fixture.stand_in_block(session, name, &[]);
        true
    }

    /// Rex relays a block's screen and a person's keys
    /// (a-relay-carries-a-persons-screen-and-keys-and-keeps-nothing).
    fn relays(&self) -> bool {
        true
    }
}

/// How many of the seam's scenarios run side by side, each on a
/// Rex server and in a scratch of its own.
const SIDE_BY_SIDE: usize = 5;

#[test]
fn the_rex_profile_passes_the_terminal_scenarios() {
    pass_all_side_by_side(
        "terminal",
        &terminal::scenarios(),
        SIDE_BY_SIDE,
        Harness::new,
    );
}

#[test]
fn the_stand_in_reports_its_state_to_rex() {
    // The stand-in for Claude Code opened under the profile reports to Rex
    // by OSC 7501 as Claude Code does: read waiting once up, working from a
    // prompt's first moment while its turn holds, then waiting once the
    // turn is done.
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let who = identity(1);
    let held = fixture.path("held");
    let script = fixture.path("script.json");
    fs::write(
        &script,
        json!([[{"wait_for": held.to_string_lossy()}], []]).to_string(),
    )
    .expect("the stand-in's script");
    let mut command = fixture.command(&[
        ("STAND_IN_SCRIPT", &script.to_string_lossy()),
        (
            "STAND_IN_LOG",
            &fixture.path("stand-in.log").to_string_lossy(),
        ),
        (
            "CLAUDE_CONFIG_DIR",
            &fixture.path("home/.claude").to_string_lossy(),
        ),
    ]);
    command.program = env!("CARGO_BIN_EXE_flume-stand-in").into();
    command.folder_trust = None;
    opened(&fixture, &profile, &who, &command);
    assert_eq!(profile.state(&who), AgentState::Waiting);
    assert_eq!(profile.send(&who, "the prompt"), Sent::Sent);
    within("the stand-in did not read working", || {
        profile.state(&who) == AgentState::Working
    });
    fs::write(&held, "").expect("the turn let go");
    within("the stand-in did not read waiting once done", || {
        profile.state(&who) == AgentState::Waiting
    });
    let log = fs::read_to_string(fixture.path("stand-in.log")).unwrap_or_default();
    assert!(log.contains("took the prompt: \"the prompt\""), "{log}");
}

/// A command in a block: a run's script that prints a line, waits, and
/// exits 3 runs in a block of the place under the run's environment, read
/// working while it waits and stopped once it ended, and Rex was asked for
/// no agent: no kind was linked, and the block reports no Program Status
/// (a-command-stage-runs-one-declared-command-in-place-of-an-agent).
#[test]
fn a_command_runs_in_a_rex_block() {
    let fixture = Fixture::new();
    let profile = fixture.profile();
    let place = fixture.place("update--one");
    let folder = fixture.folder("update--one");
    let who = Identity {
        stage: "main.move#1/1".into(),
        ..identity_of("update--one", 1)
    };
    let release = fixture.path("release");
    let seen = fixture.path("seen");
    fixture.executable(
        "run.sh",
        &format!(
            "printf 'the move ran in %s as %s\\n' \"$PWD\" \"$FLUME_AGENT\" > {seen}\nwhile [ ! -e {release} ]; do sleep 0.1; done\nexit 3\n",
            seen = quoted(&seen.to_string_lossy()),
            release = quoted(&release.to_string_lossy())
        ),
    );
    let command = AgentCommand {
        program: "/bin/sh".into(),
        args: vec![fixture.path("run.sh").to_string_lossy().into()],
        env: BTreeMap::from([
            ("PATH".to_string(), "/usr/bin:/bin".to_string()),
            ("FLUME_AGENT".to_string(), who.to_string()),
        ]),
        ..AgentCommand::default()
    };
    let ran = profile.run(&place, &folder, &command, &who, &OpenIn::Own, None);
    assert!(matches!(ran, Opened::Opened { .. }), "run gave {ran:?}");
    let block = profile.block(&who).expect("the block recorded");
    within("the script did not run", || seen.exists());
    within("the run was not read working while it waits", || {
        profile.state(&who) == AgentState::Working
    });
    assert_eq!(
        fs::read_to_string(&seen).expect("what the script saw"),
        format!("the move ran in {} as {who}\n", place.location)
    );
    let again = profile.run(&place, &folder, &command, &who, &OpenIn::Own, None);
    assert!(
        matches!(&again, Opened::Refused { reason } if reason.contains(&who.to_string())),
        "a second run while the first is live gave {again:?}"
    );
    let status = rex(
        &block.socket,
        &["block", "call", "-b", &block.id, "program_status"],
    );
    assert_eq!(
        status["records"].as_array().map(Vec::len).unwrap_or(0),
        0,
        "the block reports Program Status: {status}"
    );
    fs::write(&release, "").expect("the release");
    within("the run was not read stopped once it ended", || {
        profile.state(&who) == AgentState::Stopped
    });
    assert_eq!(profile.close(&who), Closed::Closed);
}
