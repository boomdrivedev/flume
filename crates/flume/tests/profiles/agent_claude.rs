//! The agent profile for Claude Code: the agent seam's scenarios against
//! it over fixture transcripts and hook records of Claude Code 2.1.322,
//! the release `devenv.nix` pins; the
//! command for a code stage, its instructions in a file of the start's
//! own, and for a stage in a mode; the command for a stage with no
//! effort and at `xhigh`, the five efforts it takes and two the release
//! reads otherwise, and status naming the account's variable over an
//! effort the host gave; the command for a stage with own
//! settings and with none, the keys the profile reserves, a people's
//! settings file named by the host through the core, `effortLevel` in
//! the host's table and in its named file, the keys it takes
//! as written and a repository's tagline among them; the map of
//! flume's modes and the release's own, and the mode read back; the way
//! to stop short, one text for every agent; the
//! plugin an agent loads, written once per version; a prompt queued while
//! the agent worked; a slash command's
//! prompt; the folder-trust dialog the command names, against that
//! release's screen; the carry of a stopped start's conversation over
//! scratch configuration homes, one whose `projects` is a link to
//! another's and one of its own, and the command that resumes it, and of
//! a lost start's to its own home; each reading of a carried start past
//! the length its started ack recorded; and live, over scratch homes'
//! session records and processes the tests start. The hooks themselves
//! are driven through the built binary in `hooks_claude.rs`.

use crate::common::*;
use flume::host::config::HostConfig;
use flume::host::process::Listed;
use flume::profiles::agent::claude::record::{self, Asking, Failure, Record, Started};
use flume::profiles::agent::claude::{
    as_received, as_sent, digest, written, Claude, NAME, NO_BROWSER_FLAG, PLUGIN, REVISION,
    SHARED_START_FLAG, STANDING_PROMPT_FLAG, TRUST_CONFIRM, TRUST_FOCUS, TRUST_NEXT,
};
use flume::profiles::agent::claude::{carry, effort, live, settings, transcript, windows};
use flume::profiles::terminal::common::{asked, Asked};
use flume::profiles::{core_over, BuiltIn, DEFAULT_PROGRAM};
use flume_conformance::scenario::pass_all;
use flume_conformance::seams::agent::{self, AgentHarness, Efforts, Modes, OwnWay, WindowsFrom};
use flume_core::{Answer, EffortStatus};
use flume_seams::*;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, ErrorKind};
use std::os::unix::net::{UnixListener, UnixStream};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// The fixtures, as Claude Code 2.1.322 writes them.
pub fn fixture(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/profiles/fixtures/claude")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// The session every fixture's transcript names.
const SESSION: &str = "4e3c05c8-51c4-4449-8577-4f7038e394bf";

/// The folder under a home's `projects` the harness's transcripts are in,
/// one as 2.1.322 names a place's: the profile reads the names a started
/// ack gives, and computes none.
const PROJECT: &str = "-repository-places-fix--one";

/// The plugin as the repository holds it.
fn plugin_source() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugins/claude")
}

/// Appends `lines` to the transcript at `path`.
fn append(path: &Path, lines: &str) {
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .expect("the transcript");
    file.write_all(lines.as_bytes())
        .expect("the transcript written");
}

struct Harness {
    scratch: Scratch,
    seam: Claude,
    processes: Processes,
    inboxes: Inboxes,
    open: RefCell<BTreeMap<String, Inbox>>,
}

/// A folder of a test's own whose path is short enough for a socket's,
/// taken away when it is dropped: in the temporary folder, which a
/// sandboxed run may write and which sluice keeps short, or in `/tmp`
/// where the temporary folder is long.
struct Inboxes(PathBuf);

impl Inboxes {
    fn new() -> Inboxes {
        static FOLDERS: AtomicUsize = AtomicUsize::new(0);
        let temporary = std::env::temp_dir();
        let short = if temporary.as_os_str().len() <= 70 {
            temporary
        } else {
            PathBuf::from("/tmp")
        };
        let folder = short.join(format!(
            "flume-ib-{}-{}",
            std::process::id(),
            FOLDERS.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&folder).expect("a folder of the test's own");
        Inboxes(folder)
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Inboxes {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A session's inbox as 2.1.322 opens one: a Unix socket, each connection
/// read to its end by lines.
struct Inbox {
    path: PathBuf,
    read: mpsc::Receiver<String>,
    lines: RefCell<Vec<String>>,
}

impl Inbox {
    fn open(path: &Path) -> Inbox {
        let listener = UnixListener::bind(path).expect("the inbox");
        let (tells, read) = mpsc::channel();
        std::thread::spawn(move || {
            for stream in listener.incoming().map_while(Result::ok) {
                for line in BufReader::new(stream).lines().map_while(Result::ok) {
                    if tells.send(line).is_err() {
                        return;
                    }
                }
            }
        });
        Inbox {
            path: path.to_path_buf(),
            read,
            lines: RefCell::default(),
        }
    }

    /// Every line read so far: a line written whole before the ask comes
    /// within a moment, and once none has for that long, no more is due.
    fn lines(&self) -> Vec<String> {
        while let Ok(line) = self.read.recv_timeout(Duration::from_millis(500)) {
            self.lines.borrow_mut().push(line);
        }
        self.lines.borrow().clone()
    }
}

/// The inbox at `path` kept in `record` as the session's last report.
fn report(record: &Record, path: &Path) {
    record
        .set_inbox(&record::Inbox {
            address: path.to_string_lossy().into(),
            at: 60,
        })
        .expect("the inbox kept");
}

/// The processes a harness started, ended when it is dropped.
#[derive(Default)]
struct Processes(RefCell<Vec<Child>>);

impl Drop for Processes {
    fn drop(&mut self) {
        for mut child in self.0.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// A session no process of the host but the harness's runs: the test
/// process's id and a count.
fn new_session() -> String {
    static SESSIONS: AtomicUsize = AtomicUsize::new(0);
    format!(
        "live-{}-{}",
        std::process::id(),
        SESSIONS.fetch_add(1, Ordering::Relaxed)
    )
}

/// The process `pid` as the host's process table lists it.
fn live_process(pid: u32) -> LiveProcess {
    let listed = flume::host::process::listed()
        .expect("the host's processes")
        .into_iter()
        .find(|process| process.pid == pid)
        .expect("the process listed");
    LiveProcess {
        pid,
        started: listed.started,
    }
}

/// When the process `pid` started, as 2.1.322 records it in `procStart`,
/// `ps -o lstart=`'s words under `LC_ALL=C` and `TZ=UTC`.
fn proc_start(pid: u32) -> String {
    live::proc_start(live_process(pid).started).expect("the start in words")
}

impl Harness {
    fn new() -> Harness {
        let scratch = Scratch::new("claude");
        std::fs::create_dir_all(scratch.path("state/places/fix--one")).expect("the folder");
        let seam = Claude::new(&scratch.path("data"), Path::new("/opt/flume/bin/flume"));
        Harness {
            scratch,
            seam,
            processes: Processes::default(),
            inboxes: Inboxes::new(),
            open: RefCell::default(),
        }
    }

    /// A process the harness runs until it is dropped, `sleep`.
    fn run_process(&self) -> u32 {
        self.keep(
            Command::new("sleep")
                .arg("600")
                .stdin(Stdio::null())
                .spawn()
                .expect("sleep"),
        )
    }

    /// A process the harness runs until it is dropped whose arguments are
    /// those of `claude --resume <session>`, as the host lists them: a
    /// shell named `claude` waiting on its input.
    fn run_resume(&self, session: &str) -> u32 {
        self.keep(
            Command::new("/bin/sh")
                .arg0("claude")
                .args(["-c", "read line", "claude", "--resume", session])
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .spawn()
                .expect("sh"),
        )
    }

    fn keep(&self, child: Child) -> u32 {
        let pid = child.id();
        self.processes.0.borrow_mut().push(child);
        pid
    }

    /// `<home>/sessions/<pid>.json` as 2.1.322 writes it for the process
    /// `pid` running `session`, its `procStart` as given, none left out.
    fn session_record(
        &self,
        home: &Path,
        pid: u32,
        session: &str,
        started: Option<&str>,
    ) -> PathBuf {
        let mut record = serde_json::json!({
            "pid": pid,
            "sessionId": session,
            "cwd": self.place().location,
            "startedAt": 1_793_279_400_000u64,
            "kind": "interactive",
            "entrypoint": "cli",
        });
        if let Some(started) = started {
            record["procStart"] = started.into();
        }
        let path = home.join(format!("sessions/{pid}.json"));
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("sessions");
        std::fs::write(&path, record.to_string()).expect("the record");
        path
    }

    /// The start's started ack, written again naming `session`.
    fn name_session(&self, identity: &Identity, session: &str) {
        let record = self.record(identity);
        let mut started = record.started().expect("a started ack");
        started.session_id = session.into();
        record.ack_started(&started).expect("the started ack");
    }

    /// A configuration home whose `sessions` stands and cannot be listed:
    /// a file in its place, which no user, the superuser among them, can
    /// list.
    fn unlistable(&self, name: &str) -> PathBuf {
        let home = self.home(name);
        std::fs::create_dir_all(&home).expect("the home");
        std::fs::write(home.join(live::SESSIONS), "").expect("the file");
        home
    }

    fn record(&self, identity: &Identity) -> Record {
        Record::at(&self.folder(), identity)
    }

    /// The start's transcript, in the configuration home of `work-1`, the
    /// account every start of the harness runs under.
    fn transcript(&self, identity: &Identity) -> PathBuf {
        self.home("work-1").join(format!(
            "projects/{PROJECT}/{}-{}.jsonl",
            identity.stage, identity.start
        ))
    }

    /// The scratch configuration home of the account `name`.
    fn home(&self, name: &str) -> PathBuf {
        self.scratch.path(&format!("homes/{name}"))
    }

    /// The configuration home of `name`, its `projects` a symbolic link to
    /// `work-1`'s, as a host shares one between its accounts.
    fn sharing(&self, name: &str) -> PathBuf {
        let home = self.home(name);
        if !home.join("projects").exists() {
            std::fs::create_dir_all(&home).expect("the home");
            std::os::unix::fs::symlink(self.home("work-1").join("projects"), home.join("projects"))
                .expect("the link");
        }
        home
    }

    /// The configuration home of `name`, its `projects` a folder of its own
    /// holding a copy of `earlier`'s transcript under the same names.
    fn apart(&self, name: &str, earlier: &Identity) -> PathBuf {
        let home = self.home(name);
        let copy = home.join(format!(
            "projects/{PROJECT}/{}",
            self.transcript(earlier)
                .file_name()
                .expect("a file")
                .to_string_lossy()
        ));
        std::fs::create_dir_all(copy.parent().expect("a folder")).expect("the home");
        std::fs::copy(self.transcript(earlier), &copy).expect("the copy");
        home
    }

    /// The carried start after `earlier`, its started ack naming
    /// `earlier`'s session and transcript, as `--resume` goes on in them,
    /// and the transcript's length now.
    fn carried(&self, earlier: &Identity) -> Identity {
        let next = Identity {
            start: earlier.start + 1,
            ..earlier.clone()
        };
        let path = self.transcript(earlier);
        Record::at(&self.folder(), &next)
            .ack_started(&Started {
                session_id: SESSION.into(),
                transcript_path: path.to_string_lossy().into(),
                source: "resume".into(),
                plugin_version: REVISION.into(),
                from: transcript::length(&path),
            })
            .expect("the started ack");
        next
    }
}

/// The environment of an account whose configuration home is `home`.
fn at_home(home: &Path) -> BTreeMap<String, String> {
    BTreeMap::from([(
        carry::CONFIG_DIR.to_string(),
        home.to_string_lossy().into_owned(),
    )])
}

/// Every entry under `dir`, by its path: a file's bytes, a link's target,
/// and a folder as itself.
fn tree(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut found = vec![];
    let mut todo = vec![dir.to_path_buf()];
    while let Some(dir) = todo.pop() {
        for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let path = entry.path();
            let meta = std::fs::symlink_metadata(&path).expect("the entry");
            let held = if meta.is_symlink() {
                std::fs::read_link(&path)
                    .expect("the link")
                    .to_string_lossy()
                    .into_owned()
                    .into_bytes()
            } else if meta.is_dir() {
                todo.push(path.clone());
                b"folder".to_vec()
            } else {
                std::fs::read(&path).expect("the file")
            };
            found.push((path, held));
        }
    }
    found.sort();
    found
}

impl AgentHarness for Harness {
    type Seam = Claude;

    fn seam(&self) -> &Claude {
        &self.seam
    }

    fn place(&self) -> PlaceRef {
        PlaceRef {
            repository: self.scratch.path("repository").to_string_lossy().into(),
            location: self
                .scratch
                .path("repository/places/fix--one")
                .to_string_lossy()
                .into(),
            branch: "fix/one".into(),
            base: "main".into(),
            drive: "local".into(),
        }
    }

    fn folder(&self) -> String {
        self.scratch
            .path("state/places/fix--one")
            .to_string_lossy()
            .into()
    }

    /// The session starts and its SessionStart hook acks, as the
    /// plugin's hook records it; its transcript is the fixture's.
    fn start(&self, _command: &AgentCommand, identity: &Identity, folder: &str) {
        let transcript = self.transcript(identity);
        std::fs::create_dir_all(transcript.parent().expect("a folder")).expect("sessions");
        std::fs::write(&transcript, fixture("session.jsonl")).expect("the transcript");
        Record::at(folder, identity)
            .ack_started(&Started {
                session_id: SESSION.into(),
                transcript_path: transcript.to_string_lossy().into(),
                source: "startup".into(),
                plugin_version: REVISION.into(),
                from: 0,
            })
            .expect("the started ack");
    }

    /// Claude Code submits the text, and the UserPromptSubmit hook acks
    /// its digest.
    fn deliver(&self, identity: &Identity, text: &str) {
        self.record(identity)
            .ack_received(&digest(&as_received(text)))
            .expect("the received ack");
    }

    fn ask(&self, identity: &Identity) {
        append(&self.transcript(identity), &fixture("question.jsonl"));
        self.record(identity)
            .mark_asking(&Asking {
                tool_use_id: Some("toolu_01AskWhichParser".into()),
                tool_name: "AskUserQuestion".into(),
                tool_input: serde_json::Value::Null,
            })
            .expect("the mark");
    }

    fn start_own_work(&self, identity: &Identity) {
        append(
            &self.transcript(identity),
            &fixture("background-started.jsonl"),
        );
    }

    /// The transcript and the acks become a folder each, which no reading
    /// can read as a file.
    fn hide_record(&self, identity: &Identity) {
        let transcript = self.transcript(identity);
        std::fs::remove_file(&transcript).expect("the transcript removed");
        std::fs::create_dir_all(&transcript).expect("a folder in its place");
        std::fs::create_dir_all(self.record(identity).received_path()).expect("the acks hidden");
    }

    fn try_push(&self, identity: &Identity) {
        self.record(identity)
            .refuse("an id", "git push: git push origin HEAD")
            .expect("the refusal");
    }

    fn say_last(&self, identity: &Identity, words: &str) {
        let line = serde_json::json!({
            "type": "assistant",
            "isSidechain": false,
            "message": {"role": "assistant", "type": "message", "content": [{"type": "text", "text": words}]},
            "version": "2.1.322",
        });
        append(&self.transcript(identity), &format!("{line}\n"));
    }

    /// The StopFailure hook recorded `rate_limit` and a session limit's
    /// words, written as 2.1.322 builds them, at 13:10 UTC on 29 October
    /// 2026; the reset they name is 15:00 that day.
    fn hit_usage_limit(&self, identity: &Identity) -> Seconds {
        self.record(identity)
            .set_failure(&Failure {
                error: "rate_limit".into(),
                words: "You've hit your session limit \u{b7} resets 3pm (UTC)".into(),
                at: 1_793_279_400,
            })
            .expect("the failure");
        1_793_286_000
    }

    /// The SessionStart hook found the variable missing and wrote its
    /// word in place of the started ack, as the plugin's hook records it.
    fn begin_without(&self, identity: &Identity, variable: &str) {
        self.record(identity)
            .set_unsettled(&record::Unsettled {
                unsettled: Unsettled {
                    missing: vec![variable.to_string()],
                    ..Unsettled::default()
                },
                session_id: SESSION.into(),
                transcript_path: self.transcript(identity).to_string_lossy().into(),
                from: 0,
            })
            .expect("the word");
    }

    /// The four as the profile maps them, and 2.1.322's own six.
    fn modes(&self) -> Modes {
        Modes {
            four: BTreeMap::from([
                (Mode::Plan, "plan".into()),
                (Mode::Ask, "manual".into()),
                (Mode::Edits, "acceptEdits".into()),
                (Mode::Full, "bypassPermissions".into()),
            ]),
            own: [
                "acceptEdits",
                "auto",
                "bypassPermissions",
                "manual",
                "dontAsk",
                "plan",
            ]
            .map(String::from)
            .to_vec(),
        }
    }

    /// The SessionStart hook found the session begun in another mode and
    /// wrote its word in place of the started ack, both modes named.
    fn begin_in(&self, identity: &Identity, asked: &str, began: &str) {
        self.record(identity)
            .set_unsettled(&record::Unsettled {
                unsettled: Unsettled {
                    mode: Some(ModeBegan {
                        asked: asked.to_string(),
                        began: Some(began.to_string()),
                    }),
                    ..Unsettled::default()
                },
                session_id: SESSION.into(),
                transcript_path: self.transcript(identity).to_string_lossy().into(),
                from: 0,
            })
            .expect("the word");
    }

    /// `runs`' session named by a record in work-1's home, for a process
    /// the harness runs started at its `procStart`, and resumed by a
    /// `claude` under no home given; `unknown`'s read under a home whose
    /// `sessions` cannot be listed.
    fn live_sessions(&self, runs: &Identity, unknown: &Identity) -> Option<agent::LiveSessions> {
        let session = new_session();
        self.name_session(runs, &session);
        self.name_session(unknown, &new_session());
        let recorded = self.run_process();
        self.session_record(
            &self.home("work-1"),
            recorded,
            &session,
            Some(&proc_start(recorded)),
        );
        let resumed = self.run_resume(&session);
        let mut processes = vec![live_process(recorded), live_process(resumed)];
        processes.sort_by_key(|process| process.pid);
        Some(agent::LiveSessions {
            envs: vec![
                at_home(&self.home("work-1")),
                at_home(&self.sharing("work-2")),
            ],
            processes,
            unreadable: vec![
                at_home(&self.home("work-1")),
                at_home(&self.unlistable("work-9")),
            ],
        })
    }

    /// `work-2`, whose `projects` is a link to `work-1`'s, where `earlier`
    /// ran, and `work-3`, whose `projects` is a folder of its own holding a
    /// copy of its transcript.
    fn carry_accounts(&self, earlier: &Identity) -> Option<agent::CarryAccounts> {
        Some(agent::CarryAccounts {
            reaches: at_home(&self.sharing("work-2")),
            session: SESSION.into(),
            reaches_none: at_home(&self.apart("work-3", earlier)),
        })
    }

    /// Taken by `--settings <file>`, with the keys the profile reserves for
    /// another setting or the account
    /// (a-programs-own-settings-are-given-under-its-name-and-taken-whole-for-each-key).
    fn own_way(&self) -> OwnWay {
        OwnWay {
            takes: true,
            reserved: settings::reserved(),
        }
    }

    /// 2.1.322's five `--effort` words, and `CLAUDE_CODE_EFFORT_LEVEL`
    /// read over them.
    /// Claude Code takes every name, its release's model names being
    /// open.
    fn models(&self) -> bool {
        true
    }

    fn efforts(&self) -> Efforts {
        Efforts {
            words: ["low", "medium", "high", "xhigh", "max"]
                .map(String::from)
                .to_vec(),
            variable: Some("CLAUDE_CODE_EFFORT_LEVEL"),
        }
    }

    /// The session opens an inbox and its hooks keep the address, as the
    /// plugin's hooks do.
    fn report_channel(&self, identity: &Identity, channel: &str) {
        let inbox = Inbox::open(&self.inboxes.path(channel));
        report(&self.record(identity), &inbox.path);
        self.open.borrow_mut().insert(channel.into(), inbox);
    }

    /// The session's inbox goes with its socket, as at the session's end.
    fn close_channel(&self, _identity: &Identity, channel: &str) {
        let inbox = self.open.borrow();
        std::fs::remove_file(&inbox[channel].path).expect("the inbox closed");
    }

    /// The content of each line the inbox read.
    fn read_at(&self, _identity: &Identity, channel: &str) -> Vec<String> {
        self.open.borrow()[channel]
            .lines()
            .iter()
            .map(|line| {
                let line: Value = serde_json::from_str(line).expect("a line of JSON");
                line["message"]["content"]
                    .as_str()
                    .expect("its content")
                    .to_string()
            })
            .collect()
    }

    /// The plugin's module passes the windows in the engine's form, and
    /// `flume hook usage` keeps them on the start's record as it keeps
    /// them, taken at `taken_at`.
    fn report_windows(&self, identity: &Identity, taken_at: Seconds, reported: &[UsageWindow]) {
        let rate_limits: Vec<Value> = reported
            .iter()
            .map(|window| {
                let mut given = json!({
                    "kind": window.name,
                    "percentUsed": f64::from(window.used) / 100.0,
                });
                if let Some(resets_at) = window.resets_at {
                    given["resetsAt"] = json!(rfc3339_of(resets_at));
                }
                given
            })
            .collect();
        let input = json!({ "rateLimits": rate_limits }).to_string();
        let read = windows::report(&input).expect("the engine's form read");
        windows::keep(&self.record(identity), read, taken_at);
    }

    /// The profile builds the windows, read with the session the started
    /// ack names.
    fn windows_from(&self, _identity: &Identity) -> Option<WindowsFrom> {
        Some(WindowsFrom {
            session: Some(SESSION.into()),
        })
    }

    /// The JSON object of the file the command names by `--settings`, as
    /// the release reads one, from the files the command lists; none where
    /// it names none.
    fn own_passed(&self, command: &AgentCommand) -> Option<BTreeMap<String, serde_json::Value>> {
        let file = command
            .args
            .iter()
            .skip_while(|arg| *arg != "--settings")
            .nth(1)?;
        Some(
            command
                .files
                .get(file)
                .and_then(|text| serde_json::from_str(text).ok())
                .unwrap_or_default(),
        )
    }
}

#[test]
fn the_profile_passes_the_agent_scenarios() {
    pass_all("agent", &agent::scenarios(), Harness::new);
}

/// The agent-profile spec's scenario "A table's entry passed by
/// --model": the profile takes every name, and its command passes the
/// entry it is handed by `--model`, and no other model.
#[test]
fn the_command_passes_a_models_entry() {
    let harness = Harness::new();
    for name in ["opus", "claude-opus-4-5[1m]"] {
        assert_eq!(harness.seam.model(name), Ok(()), "the model {name}");
    }
    assert_eq!(harness.seam.kind(), Some("claude"));
    let table = PerProgram::from_programs(BTreeMap::from([
        ("claude".to_string(), "opus".to_string()),
        ("codex".to_string(), "gpt-5.5".to_string()),
    ]))
    .expect("a table naming programs");
    let entry = table.entry("claude").expect("Claude Code's entry");
    let settings = Settings {
        model: Some(entry.into()),
        ..Settings::default()
    };
    let env = BTreeMap::from([("PATH".into(), "/nowhere".into())]);
    let command = harness.seam.command(
        &harness.folder(),
        &settings,
        None,
        None,
        &BTreeMap::new(),
        &flume_seams::Held::default(),
        None,
        &env,
        &harness.place(),
        &identity("code"),
        &Secret("s3cret".into()),
        "fix the parser",
    );
    assert_eq!(command.program, NAME);
    let models: Vec<&String> = command
        .args
        .iter()
        .zip(command.args.iter().skip(1))
        .filter(|(flag, _)| *flag == "--model")
        .map(|(_, model)| model)
        .collect();
    assert_eq!(models, vec!["opus"], "{:?}", command.args);
    assert!(
        !command.args.iter().any(|arg| arg.contains("gpt-5.5")),
        "{:?}",
        command.args
    );
}

/// The agent-profile spec's scenario "Claude Code's parts".
#[test]
fn claude_code_builds_every_part() {
    let harness = Harness::new();
    let seam = &harness.seam;
    let parts = seam.parts();
    assert_eq!(Part::ALL.len(), 15);
    for part in Part::ALL {
        assert!(
            parts.builds(part),
            "Claude Code's profile degrades {}",
            part.name()
        );
    }
    assert_eq!(parts.degraded(), vec![]);
    assert_eq!(seam.send_back(), Offered::Offered);
    assert_eq!(seam.on_quiet(), Offered::Offered);
    assert_eq!(seam.reports_windows(), Offered::Offered);
    assert_eq!(seam.mode_read_back(), Offered::Offered);
}

pub fn identity(stage: &str) -> Identity {
    Identity {
        repository: "/repository".into(),
        place: "fix--one".into(),
        stage: stage.into(),
        start: 1,
        resume: 0,
    }
}

#[test]
fn the_standing_prompt_goes_whole_by_the_starts_file() {
    // The command for a code stage: `claude` with the plugin, the model
    // and the standing prompt, in place of the settings' instructions. The
    // standing prompt is in a file of the start's own beside its record, as
    // given, newlines and all, since herdr types no argument that holds a
    // newline
    // (claude-codes-standing-prompt-goes-by-a-file-of-the-starts-own). Its
    // environment is the four FLUME_* words over its account's environment.
    // It passes no `--permission-mode` where the settings give no mode, and
    // nothing of the caller's session
    // (an-agent-gets-only-its-prompts-settings-identity-and-place-in-its-login-environment).
    let harness = Harness::new();
    let standing = "# Goals\n\nEach page is quick.\n\n\n---\n\nKeep each commit small.\n";
    let settings = Settings {
        model: Some("opus".into()),
        instructions: Some("Keep each commit small.\n".into()),
        ..Settings::default()
    };
    // A `PATH` holding no `claude`, so no wrapper of the host's is read
    // for the program named by its name.
    let env = BTreeMap::from([
        ("CLAUDE_CONFIG_DIR".into(), "/home/me/.claude-work".into()),
        ("PATH".into(), "/nowhere".into()),
    ]);
    let who = identity("code");
    let command = harness.seam.command(
        &harness.folder(),
        &settings,
        Some(standing),
        None,
        &BTreeMap::new(),
        &flume_seams::Held::default(),
        None,
        &env,
        &harness.place(),
        &who,
        &Secret("s3cret".into()),
        "fix the parser",
    );
    assert_eq!(command.program, NAME);
    let plugin = own_view(&harness, &who);
    let file = harness.record(&who).standing_prompt();
    assert_eq!(
        from_plugins(&command),
        vec![
            "--plugin-dir".to_string(),
            plugin,
            "--settings".into(),
            settings::file(&harness.folder(), &who)
                .to_string_lossy()
                .into_owned(),
            "--model".into(),
            "opus".into(),
            NO_BROWSER_FLAG.into(),
            SHARED_START_FLAG.into(),
            STANDING_PROMPT_FLAG.into(),
            file.to_string_lossy().into_owned(),
        ]
    );
    assert_eq!(
        std::fs::read_to_string(&file).expect("the standing prompt's file"),
        standing,
        "the standing prompt as the file holds it"
    );
    assert!(
        command
            .args
            .iter()
            .all(|arg| !arg.chars().any(char::is_control)),
        "an argument holds a control character: {:?}",
        command.args
    );
    assert_eq!(
        command.env,
        BTreeMap::from([
            (
                "CLAUDE_CONFIG_DIR".to_string(),
                "/home/me/.claude-work".to_string()
            ),
            ("CLAUDE_CODE_PLUGIN_DIRS".into(), String::new()),
            ("PATH".into(), "/nowhere".into()),
            ("FLUME_AGENT".into(), who.to_string()),
            ("FLUME_SECRET".into(), "s3cret".into()),
            ("FLUME_PLACE".into(), harness.place().location),
            ("FLUME_STAGE".into(), "code".into()),
            ("FLUME_BRANCH".into(), "fix/one".into()),
        ]),
        "the environment holds the account's and flume's words alone"
    );
    assert_eq!(command.prompt_args, vec!["fix the parser".to_string()]);
    assert!(
        !command.args.iter().any(|arg| arg == "--permission-mode"),
        "a mode passed where the settings give none"
    );

    // A program the settings name by its path runs as named.
    let by_path = Settings {
        program: Some("/opt/claude/bin/claude".into()),
        ..Settings::default()
    };
    let command = harness.seam.command(
        &harness.folder(),
        &by_path,
        None,
        None,
        &BTreeMap::new(),
        &flume_seams::Held::default(),
        None,
        &env,
        &harness.place(),
        &who,
        &Secret("s".into()),
        "x",
    );
    assert_eq!(command.program, "/opt/claude/bin/claude");
}

#[test]
fn the_command_passes_the_mode_it_is_given() {
    // The value the claim's resolution mapped goes to
    // `--permission-mode`, after the model; none is passed where no mode
    // is given (an-agents-mode-is-one-of-flumes-four-or-its-programs-own-mapped-exactly).
    let harness = Harness::new();
    let settings = Settings {
        model: Some("opus".into()),
        ..Settings::default()
    };
    let command = |mode: Option<&str>| {
        harness.seam.command(
            &harness.folder(),
            &settings,
            None,
            mode,
            &BTreeMap::new(),
            &flume_seams::Held::default(),
            None,
            &BTreeMap::new(),
            &harness.place(),
            &identity("code"),
            &Secret("s".into()),
            "x",
        )
    };
    assert_eq!(
        after_settings(&command(Some("acceptEdits"))),
        [
            "--model",
            "opus",
            "--permission-mode",
            "acceptEdits",
            NO_BROWSER_FLAG,
            SHARED_START_FLAG
        ]
    );
    assert!(
        !command(None)
            .args
            .iter()
            .any(|arg| arg == "--permission-mode"),
        "a mode passed where none was given"
    );
}

#[test]
fn the_command_for_a_stage_with_no_effort() {
    // Settings giving no effort start `claude` with no `--effort`, the
    // account's own configuration deciding.
    let harness = Harness::new();
    let command = harness.seam.command(
        &harness.folder(),
        &Settings {
            model: Some("opus".into()),
            ..Settings::default()
        },
        None,
        Some("acceptEdits"),
        &BTreeMap::new(),
        &flume_seams::Held::default(),
        None,
        &BTreeMap::from([("PATH".into(), "/nowhere".into())]),
        &harness.place(),
        &identity("code"),
        &Secret("s".into()),
        "x",
    );
    assert!(
        !command.args.iter().any(|arg| arg == effort::FLAG),
        "an effort passed where none was given: {:?}",
        command.args
    );
    assert_eq!(
        after_settings(&command),
        [
            "--model",
            "opus",
            "--permission-mode",
            "acceptEdits",
            NO_BROWSER_FLAG,
            SHARED_START_FLAG
        ]
    );
}

#[test]
fn the_command_for_a_stage_at_xhigh() {
    // Settings giving the model `opus` and the effort `xhigh` start
    // `claude` with `--model opus --effort xhigh`, the effort right after
    // the model and before the mode.
    let harness = Harness::new();
    let command = harness.seam.command(
        &harness.folder(),
        &Settings {
            model: Some("opus".into()),
            effort: Some("xhigh".into()),
            ..Settings::default()
        },
        None,
        Some("acceptEdits"),
        &BTreeMap::new(),
        &flume_seams::Held::default(),
        None,
        &BTreeMap::from([("PATH".into(), "/nowhere".into())]),
        &harness.place(),
        &identity("code"),
        &Secret("s".into()),
        "x",
    );
    assert_eq!(command.program, NAME);
    assert_eq!(
        after_settings(&command),
        [
            "--model",
            "opus",
            "--effort",
            "xhigh",
            "--permission-mode",
            "acceptEdits",
            NO_BROWSER_FLAG,
            SHARED_START_FLAG
        ]
    );
}

#[test]
fn each_of_the_five_and_two_the_release_reads_otherwise() {
    // The profile takes 2.1.322's five `--effort` words and refuses `med`
    // and `ultracode`, which the release reads as `medium` and `xhigh`,
    // each naming it, `claude` and the five; it names the variable the
    // release reads over `--effort`
    // (a-model-and-an-effort-are-the-programs-own-words-passed-as-written).
    let seam = Harness::new().seam;
    for word in ["low", "medium", "high", "xhigh", "max"] {
        assert_eq!(seam.effort(word), Ok(()), "{word}");
    }
    for word in ["med", "ultracode"] {
        let words = seam.effort(word).expect_err(word);
        assert_eq!(
            words,
            format!("`{word}` is no effort claude takes: low, medium, high, xhigh or max")
        );
    }
    assert_eq!(seam.effort_variable(), Some("CLAUDE_CODE_EFFORT_LEVEL"));
}

#[test]
fn the_profile_names_claude_config_dir_as_its_home() {
    // The profile names `CLAUDE_CONFIG_DIR` as the variable whose value
    // is an account's configuration home, the folder 2.1.322 keeps its
    // settings and sign-in in (status-names-each-accounts-configuration-home).
    let seam = Harness::new().seam;
    assert_eq!(seam.home_variable(), Some("CLAUDE_CONFIG_DIR"));
}

#[test]
fn the_command_for_a_stage_in_edits() {
    // Settings giving `edits` start `claude` with `--permission-mode
    // acceptEdits`: the entry the program's name takes, mapped by the
    // profile, passed by its command
    // (claude-codes-profile-maps-flumes-modes-to-its-permission-modes).
    let harness = Harness::new();
    let settings = Settings {
        mode: Some(ModeSetting::from_word("edits").expect("edits")),
        ..Settings::default()
    };
    let entry = settings
        .mode
        .as_ref()
        .and_then(|mode| mode.entry(NAME))
        .expect("the entry for claude");
    let value = harness.seam.mode(&entry).expect("edits mapped");
    // A `PATH` holding no `claude`, so the program runs by its name.
    let command = harness.seam.command(
        &harness.folder(),
        &settings,
        None,
        Some(&value),
        &BTreeMap::new(),
        &flume_seams::Held::default(),
        None,
        &BTreeMap::from([("PATH".into(), "/nowhere".into())]),
        &harness.place(),
        &identity("code"),
        &Secret("s".into()),
        "x",
    );
    assert_eq!(command.program, NAME);
    assert_eq!(
        after_settings(&command),
        [
            "--permission-mode",
            "acceptEdits",
            NO_BROWSER_FLAG,
            SHARED_START_FLAG
        ]
    );
}

/// The command for a code stage given `own`, its program's resolved own
/// settings.
fn with_own(harness: &Harness, own: &BTreeMap<String, Value>) -> AgentCommand {
    harness.seam.command(
        &harness.folder(),
        &Settings {
            model: Some("opus".into()),
            ..Settings::default()
        },
        None,
        None,
        own,
        &flume_seams::Held::default(),
        None,
        &BTreeMap::from([("PATH".into(), "/nowhere".into())]),
        &harness.place(),
        &identity("code"),
        &Secret("s".into()),
        "x",
    )
}

/// The arguments of `command` after its `--settings <file>`: those that
/// its settings and its start give beside its list.
fn after_settings(command: &AgentCommand) -> Vec<String> {
    let at = command
        .args
        .iter()
        .position(|arg| arg == settings::FLAG)
        .expect("a settings file named");
    command.args[at + 2..].to_vec()
}

/// The arguments of `command` from its first plugin on, the options of its
/// list left out.
fn from_plugins(command: &AgentCommand) -> Vec<String> {
    let at = command
        .args
        .iter()
        .position(|arg| arg == "--plugin-dir")
        .expect("a plugin");
    command.args[at..].to_vec()
}

/// The folder of flume's own plugin that the start `who` loads, a view in
/// the start's own folder.
fn own_view(harness: &Harness, who: &Identity) -> String {
    harness
        .record(who)
        .dir()
        .join("plugins/flume")
        .to_string_lossy()
        .into_owned()
}

/// `layers`' keys with flume's own of a listed start, whose repository
/// holds nothing and which names nothing.
fn with_flumes(layers: Value) -> BTreeMap<String, Value> {
    let mut keys = json!({
        "autoMemoryEnabled": false,
        "crossSessionInbound": "accept",
        "disableBundledSkills": true,
        "enabledPlugins": { "cc-plugin-plugin-authoring@builtin": false },
        "env": { "CLAUDE_CODE_DISABLE_AUTO_MEMORY": "1" },
        "skillOverrides": { "doctor": "off", "plugin-authoring": "off" },
    });
    let own = keys.as_object_mut().expect("an object");
    for (key, value) in layers.as_object().expect("an object") {
        own.insert(key.clone(), value.clone());
    }
    serde_json::from_value(keys).expect("keys")
}

/// The keys that `text`, a start's own settings, holds.
fn keys_of(text: &str) -> BTreeMap<String, Value> {
    serde_json::from_str(text).expect("JSON")
}

/// The keys `command`'s `--settings` file holds, as the release reads it.
fn passed(command: &AgentCommand) -> BTreeMap<String, Value> {
    Harness::new()
        .own_passed(command)
        .expect("own settings passed")
}

#[test]
fn the_command_for_a_stage_with_own_settings() {
    // Keys resolved from a named file and a table's `settings` are
    // written as one JSON object to the file beside the start's record,
    // which `--settings` names right after `--plugin-dir`; the named
    // file's path is never on the line
    // (a-programs-own-settings-are-given-under-its-name-and-taken-whole-for-each-key).
    let harness = Harness::new();
    let named = "/host/agent-launcher/claude-settings.json";
    let line = json!({ "type": "command", "command": "~/bin/line" });
    let own = BTreeMap::from([
        ("tui".to_string(), json!("fullscreen")),
        ("statusLine".to_string(), line.clone()),
    ]);
    let command = with_own(&harness, &own);
    let file = format!(
        "{}/claude/{}/own-settings.json",
        harness.folder(),
        identity("code").to_string().replace('/', "%")
    );
    let plugin = own_view(&harness, &identity("code"));
    assert_eq!(
        from_plugins(&command),
        [
            "--plugin-dir",
            &plugin,
            "--settings",
            &file,
            "--model",
            "opus",
            NO_BROWSER_FLAG,
            SHARED_START_FLAG
        ]
    );
    assert_eq!(command.files.keys().collect::<Vec<_>>(), [&file]);
    assert_eq!(
        keys_of(&command.files[&file]),
        with_flumes(json!({ "statusLine": line, "tui": "fullscreen" }))
    );
    assert!(
        !command
            .args
            .iter()
            .chain(command.prompt_args.iter())
            .any(|arg| arg.contains(named)),
        "the named file on the line: {:?}",
        command.args
    );
}

#[test]
fn the_command_for_a_stage_with_none() {
    // No key for `claude`: `--settings` names the start's own file, which
    // holds flume's own keys alone.
    let harness = Harness::new();
    let command = with_own(&harness, &BTreeMap::new());
    let file = settings::file(&harness.folder(), &identity("code"))
        .to_string_lossy()
        .into_owned();
    assert_eq!(
        from_plugins(&command)[2..4],
        ["--settings".to_string(), file.clone()]
    );
    assert_eq!(command.files.keys().collect::<Vec<_>>(), [&file]);
    assert_eq!(passed(&command), with_flumes(json!({})));
}

/// The agent-profile spec's scenario "The key reserved".
#[test]
fn claude_code_reserves_the_setting_that_lets_notices_in() {
    let harness = Harness::new();
    let owner = harness
        .seam
        .reserved()
        .into_iter()
        .find(|reserved| reserved.key == "crossSessionInbound")
        .map(|reserved| reserved.owner);
    assert_eq!(owner.as_deref(), Some("flume's notices"));
    assert_eq!(
        passed(&with_own(&harness, &BTreeMap::new()))["crossSessionInbound"],
        "accept"
    );
}

/// The agent-profile spec's scenario "Posted".
#[test]
fn claude_code_posts_a_notice_to_its_sessions_inbox() {
    let harness = Harness::new();
    let who = identity("code");
    let inbox = Inbox::open(&harness.inboxes.path("ib"));
    report(&harness.record(&who), &inbox.path);
    let notice =
        "flume: 1 waits for east/ops. ops: \"look\". Read it: flume inbox --recipient east/ops";
    assert_eq!(
        harness.seam.post(&harness.folder(), &who, notice),
        Posted::Posted
    );
    let lines = inbox.lines();
    assert_eq!(lines.len(), 1, "{lines:?}");
    let line: Value = serde_json::from_str(&lines[0]).expect("JSON");
    assert_eq!(line["type"], "user");
    assert_eq!(
        line["message"],
        json!({ "role": "user", "content": notice })
    );
    assert_eq!(line["from"], "flume");
}

/// Waits until a connection to the socket at `path`, whose listener the
/// test has dropped, is refused. A test beside this one may be starting a
/// program at the drop, and between its fork and its exec that child holds
/// a copy of each open socket, so the socket listens until the exec. A copy
/// comes only from a live one, so after one refusal none comes back. Each
/// connection taken stays in the socket's queue, and macOS refuses one past
/// 128, so the wait makes fewer than that.
fn until_none_listens(path: &Path) {
    let end = Instant::now() + Duration::from_secs(10);
    loop {
        match UnixStream::connect(path) {
            Err(error) if error.kind() == ErrorKind::ConnectionRefused => return,
            Err(error) => panic!("the dropped listener's socket: {error}"),
            Ok(_) => assert!(
                Instant::now() < end,
                "the socket still listens 10 seconds after its listener's drop"
            ),
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// The agent-profile spec's scenario "Not reached": no address, a socket
/// that is gone, one nothing listens at, and a listener that reads
/// nothing of a line longer than what its socket holds.
#[test]
fn claude_code_says_why_its_inbox_is_not_reached() {
    let harness = Harness::new();
    let who = identity("code");
    let record = harness.record(&who);
    let post = |notice: &str| {
        let from = Instant::now();
        let posted = harness.seam.post(&harness.folder(), &who, notice);
        assert!(from.elapsed() < Duration::from_secs(4), "past its bound");
        match posted {
            Posted::NotReached { why } => {
                assert!(!why.contains('/'), "a path in: {why}");
                why
            }
            Posted::Posted => panic!("posted"),
        }
    };
    assert_eq!(post("look"), "its session has reported no inbox");
    let path = harness.inboxes.path("ib");
    report(&record, &path);
    assert_eq!(post("look"), "the inbox its session reported is gone");
    let listener = UnixListener::bind(&path).expect("the inbox");
    assert_eq!(
        post(&"x".repeat(8 << 20)),
        "its session's inbox did not take the line within 2 seconds"
    );
    drop(listener);
    until_none_listens(&path);
    assert_eq!(
        post("look"),
        "nothing listens at the inbox its session reported"
    );
}

#[test]
fn each_reserved_key() {
    // Each key 2.1.322's settings hold that another setting, the account
    // or a person owns, `permissions.defaultMode` by its path, with its
    // owner.
    let reserved: Vec<(String, String)> = Harness::new()
        .seam
        .reserved()
        .into_iter()
        .map(|Reserved { key, owner }| (key, owner))
        .collect();
    let account = "the account's `env`";
    let sign_in = "the account's sign-in";
    let person = "a person, who alone accepts the warning it records";
    let list = "the list of what a session holds";
    assert_eq!(
        reserved,
        [
            ("env", account),
            ("model", "flume's `model`"),
            ("effortLevel", "flume's `effort`"),
            ("permissions.defaultMode", "flume's `mode`"),
            ("apiKeyHelper", sign_in),
            ("awsAuthRefresh", sign_in),
            ("awsCredentialExport", sign_in),
            ("gcpAuthRefresh", sign_in),
            ("otelHeadersHelper", sign_in),
            ("forceLoginMethod", sign_in),
            ("forceLoginOrgUUID", sign_in),
            ("disableAllHooks", "flume's plugin"),
            ("skipDangerousModePermissionPrompt", person),
            ("skipAutoPermissionPrompt", person),
            ("crossSessionInbound", "flume's notices"),
            ("enableAllProjectMcpServers", list),
            ("enabledMcpjsonServers", list),
            ("disabledMcpjsonServers", list),
            ("allowedMcpServers", list),
            ("deniedMcpServers", list),
            ("skillOverrides", list),
            ("disableBundledSkills", list),
            ("enabledPlugins", list),
            ("autoMemoryEnabled", "flume's `memories`"),
        ]
        .map(|(key, owner)| (key.to_string(), owner.to_string()))
    );
}

/// A `survey` of one code stage launched over the scratch repository
/// `name` under the host's configuration `config`, each of `files`
/// written beside it by its name, through the core with the built-in
/// profiles: the repository, which holds the scratch, and the launch's
/// answer.
pub fn survey_under(name: &str, config: &str, files: &[(&str, Value)]) -> (Repository, Answer) {
    let repository = Repository::new(name);
    let answer = survey_in(&repository, config, files);
    (repository, answer)
}

/// The answer of [`survey_under`] over `repository` as it stands.
pub fn survey_in(repository: &Repository, config: &str, files: &[(&str, Value)]) -> Answer {
    let scratch = &repository.scratch;
    for (file, text) in files {
        std::fs::write(scratch.path(file), text.to_string()).expect("a file of the host's");
    }
    let path = scratch.path("config.toml");
    std::fs::write(&path, config).expect("the host's configuration");
    let config = HostConfig::read(&path).expect("the configuration read");
    let home = scratch.path("home");
    std::fs::create_dir_all(&home).expect("a scratch home");
    let path = std::env::var("PATH").unwrap_or_default();
    let core = core_over(
        &scratch.path("state"),
        config,
        None,
        BuiltIn::with_login(
            calls(),
            &[
                ("HOME", &home.to_string_lossy()),
                ("PATH", &path),
                ("LANG", "C"),
            ],
        )
        .with_terminal_records(flume_fakes::FakeTerminalRecords::of_each()),
    )
    .expect("the core")
    // No flume host runs, so the core reaches a fake of flume's store.
    .with_drives(std::sync::Arc::new(flume_fakes::FakeDriveStores::default()));
    std::fs::create_dir_all(scratch.path("kinds/prompts")).expect("prompts");
    std::fs::write(scratch.path("kinds/prompts/code.md"), "{{brief}}").expect("the prompt");
    std::fs::write(
        scratch.path("kinds/kinds.toml"),
        r#"[kinds.survey]
version = 1
branch = "survey"

[[kinds.survey.stages]]
name = "code"
prompt = "prompts/code.md"
deliverables = ["commits"]
agents = [{}]
"#,
    )
    .expect("the declaration");
    core.launch(&Launch {
        repository: repository.name(),
        kind: "survey".into(),
        name: "first".into(),
        base: "main".into(),
        brief: Some("look around".into()),
        declaration: Some(scratch.path("kinds/kinds.toml").to_string_lossy().into()),
        recipients: vec!["caller".into()],
        ..Launch::default()
    })
}

#[test]
fn a_peoples_settings_file() {
    // A host names the file its people's sessions get: through the core,
    // the command's file holds its status line, renderer, hooks and
    // permissions' rules, and none of its `env`, its
    // `permissions.defaultMode` or its acceptance of the bypass warning,
    // which status names left out with their owners.
    let line = json!({ "type": "command", "command": "~/bin/line" });
    let hooks = json!({ "Stop": [{ "hooks": [{ "type": "command", "command": "say done" }] }] });
    let (repository, answer) = survey_under(
        "peoples-file",
        "[agents.programs.claude]\nfile = \"people.json\"\n",
        &[(
            "people.json",
            json!({
                "tui": "fullscreen",
                "statusLine": line,
                "hooks": hooks,
                "env": { "EDITOR": "vi" },
                "permissions": {
                    "allow": ["Bash(git log:*)"],
                    "defaultMode": "bypassPermissions"
                },
                "skipDangerousModePermissionPrompt": true
            }),
        )],
    );
    let scratch = &repository.scratch;
    let Answer::Launched { place } = answer else {
        panic!("the launch answered otherwise: {answer:?}");
    };
    let agent = place.agent.expect("the stage's agent");
    let own = agent.own.expect("own settings in status");
    let passed = own.passed.expect("own settings passed");
    let file = passed
        .strip_prefix("--settings ")
        .unwrap_or_else(|| panic!("passed otherwise: {passed}"));
    assert!(
        file.ends_with("/own-settings.json"),
        "{file} is not the start's own file"
    );
    let printed = agent.printed.expect("the command printed");
    assert!(printed.contains(file), "{printed}");
    let text = std::fs::read_to_string(file).expect("the start's own file");
    assert_eq!(
        keys_of(&text),
        with_flumes(json!({
            "hooks": hooks,
            "permissions": { "allow": ["Bash(git log:*)"] },
            "statusLine": line,
            "tui": "fullscreen"
        }))
    );
    let read = scratch.path("people.json").to_string_lossy().into_owned();
    assert!(!printed.contains(&read), "the named file passed: {printed}");
    assert_eq!(
        own.files
            .iter()
            .map(|file| (file.layer, file.read.clone(), file.left_out.clone()))
            .collect::<Vec<_>>(),
        [(
            Layer::Host,
            read,
            [
                "env",
                "permissions.defaultMode",
                "skipDangerousModePermissionPrompt"
            ]
            .iter()
            .map(|key| {
                settings::reserved()
                    .into_iter()
                    .find(|reserved| reserved.key == *key)
                    .expect("reserved")
            })
            .collect::<Vec<_>>()
        )]
    );
}

#[test]
fn effort_level_written_in_a_table() {
    // The host's `[agents.programs.claude.settings]` giving `effortLevel`
    // refuses the launch naming the key, `host` and flume's `effort`,
    // which gives the effort.
    let (_repository, answer) = survey_under(
        "effort-level-table",
        "[agents.programs.claude.settings]\neffortLevel = \"xhigh\"\n",
        &[],
    );
    let reason = answer
        .refusal()
        .unwrap_or_else(|| panic!("the launch answered otherwise: {answer:?}"));
    for named in [
        "`programs.claude.settings.effortLevel`",
        "`host`",
        "flume's `effort`",
    ] {
        assert!(reason.contains(named), "{named} in the refusal: {reason}");
    }
}

#[test]
fn effort_level_in_a_named_file() {
    // The host's named file giving `effortLevel`, `maxEffortLevel` and
    // `tui`: the agent's `--settings` file holds `maxEffortLevel` and
    // `tui`, and status names `effortLevel` left out with the file,
    // `host` and flume's `effort`.
    let (repository, answer) = survey_under(
        "effort-level-file",
        "[agents.programs.claude]\nfile = \"efforts.json\"\n",
        &[(
            "efforts.json",
            json!({
                "effortLevel": "xhigh",
                "maxEffortLevel": "high",
                "tui": "fullscreen"
            }),
        )],
    );
    let Answer::Launched { place } = answer else {
        panic!("the launch answered otherwise: {answer:?}");
    };
    let own = place
        .agent
        .expect("the stage's agent")
        .own
        .expect("own settings in status");
    let passed = own.passed.expect("own settings passed");
    let file = passed
        .strip_prefix("--settings ")
        .unwrap_or_else(|| panic!("passed otherwise: {passed}"));
    let text = std::fs::read_to_string(file).expect("the start's own file");
    assert_eq!(
        keys_of(&text),
        with_flumes(json!({ "maxEffortLevel": "high", "tui": "fullscreen" }))
    );
    let read = repository
        .scratch
        .path("efforts.json")
        .to_string_lossy()
        .into_owned();
    assert_eq!(
        own.files
            .iter()
            .map(|file| (file.layer, file.read.clone(), file.left_out.clone()))
            .collect::<Vec<_>>(),
        [(
            Layer::Host,
            read,
            vec![Reserved {
                key: "effortLevel".into(),
                owner: "flume's `effort`".into(),
            }]
        )]
    );
}

#[test]
fn an_effort_the_accounts_variable_outranks() {
    // The host's `[agents]` giving `xhigh` to an agent whose account's
    // `env` names `CLAUDE_CODE_EFFORT_LEVEL`: the command passes
    // `--effort xhigh`, and status gives the effort from `host`, passed
    // and not read back, outranked by the variable named and never its
    // value, a word that no other program says: systemd says "No medium
    // found".
    let (_repository, answer) = survey_under(
        "effort-outranked",
        "[host]\npool = \"work\"\n\n[agents]\neffort = \"xhigh\"\n\n[pools.work]\nstrategy = \"fill-first\"\naccounts = [{ name = \"work-1\", program = \"claude\", env = { CLAUDE_CODE_EFFORT_LEVEL = \"the-accounts-own\" } }]\n",
        &[],
    );
    let json = answer.to_json();
    let Answer::Launched { place } = answer else {
        panic!("the launch answered otherwise: {answer:?}");
    };
    let agent = place.agent.expect("the stage's agent");
    let printed = agent.printed.clone().expect("the command printed");
    assert!(printed.contains("--effort xhigh"), "{printed}");
    assert_eq!(
        agent.effort,
        Some(EffortStatus {
            word: "xhigh".into(),
            layer: Layer::Host,
            entry: None,
            passed: "xhigh".into(),
            read_back: false,
            outranked_by: Some(effort::VARIABLE.into()),
        })
    );
    assert!(
        !json.contains("the-accounts-own") && !printed.contains("the-accounts-own"),
        "the variable's value in status: {json}"
    );
}

#[test]
fn keys_taken_as_written() {
    // Keys no setting of flume's owns are taken, and the command's file
    // holds each as written
    // (a-programs-own-settings-are-given-under-its-name-and-taken-whole-for-each-key).
    let harness = Harness::new();
    let given = BTreeMap::from([
        (
            "statusLine".to_string(),
            json!({ "type": "command", "command": "printf '%s' \"$(git branch --show-current)\"" }),
        ),
        ("tui".to_string(), json!("fullscreen")),
        (
            "hooks".to_string(),
            json!({ "SessionStart": [{ "hooks": [{ "type": "command", "command": "touch started" }] }] }),
        ),
        (
            "permissions".to_string(),
            json!({ "allow": ["Bash(git log:*)"] }),
        ),
        ("spinnerTipsEnabled".to_string(), json!(false)),
    ]);
    assert_eq!(harness.seam.own(&given), Ok(()));
    assert_eq!(
        passed(&with_own(&harness, &given)),
        with_flumes(serde_json::to_value(&given).expect("JSON"))
    );
}

#[test]
fn a_repositorys_tagline_written_as_given() {
    // `attribution = { commit = "", pr = "", sessionUrl = false }` among
    // the resolved keys reaches the file exactly as the layer wrote it,
    // nothing of flume's added to it.
    let harness = Harness::new();
    let attribution = json!({ "commit": "", "pr": "", "sessionUrl": false });
    let own = BTreeMap::from([
        ("attribution".to_string(), attribution.clone()),
        ("tui".to_string(), json!("fullscreen")),
    ]);
    let command = with_own(&harness, &own);
    let text = command.files.values().next().expect("the file");
    assert!(
        text.contains("\"attribution\":{\"commit\":\"\",\"pr\":\"\",\"sessionUrl\":false}"),
        "{text}"
    );
    assert_eq!(passed(&command)["attribution"], attribution);
}

#[test]
fn each_of_the_four() {
    // Each of flume's four maps to the one choice of 2.1.322's that means
    // it (claude-codes-profile-maps-flumes-modes-to-its-permission-modes).
    let seam = Harness::new().seam;
    let mapped: Vec<String> = Mode::ALL
        .iter()
        .map(|mode| seam.mode(&ModeEntry::Flume(*mode)).expect("mapped"))
        .collect();
    assert_eq!(
        mapped,
        ["plan", "manual", "acceptEdits", "bypassPermissions"]
    );
}

#[test]
fn its_own_value_under_its_name() {
    // `{ claude = "auto" }`'s entry passes `auto` as written, and `{ claude
    // = "yolo" }`'s is refused naming `yolo`, `claude` and the release's
    // six values (an-agents-mode-is-one-of-flumes-four-or-its-programs-own-mapped-exactly).
    let seam = Harness::new().seam;
    let entry = |value: &str| {
        ModeSetting::from_programs(BTreeMap::from([(NAME.to_string(), value.to_string())]))
            .expect("a table")
            .entry(NAME)
            .expect("claude's entry")
    };
    assert_eq!(seam.mode(&entry("auto")), Ok("auto".to_string()));
    let words = seam.mode(&entry("yolo")).expect_err("yolo taken");
    for named in [
        "`yolo`",
        "`claude`",
        "acceptEdits",
        "auto",
        "bypassPermissions",
        "manual",
        "dontAsk",
        "plan",
    ] {
        assert!(words.contains(named), "{named} not named: {words}");
    }
}

#[test]
fn the_mode_read_back() {
    // The profile offers to read a session's mode back
    // (claude-codes-profile-maps-flumes-modes-to-its-permission-modes). How
    // it reads each value is mode.rs's each_value_passed_reads_back_as_itself.
    assert_eq!(Harness::new().seam.mode_read_back(), Offered::Offered);
}

#[test]
fn the_words_a_fixs_code_is_told() {
    // The way to stop short asked for a fix's code agent and for a
    // change's verify agent is one text, naming `flume needs --found` for
    // work a stage before this one must do again, with nothing of either
    // agent's identity and no "cannot deliver past"
    // (each-prompt-gives-its-agent-the-one-way-to-stop-short).
    let seam = Harness::new().seam;
    let code = identity("code");
    let verify = Identity {
        repository: "/elsewhere".into(),
        place: "change--two".into(),
        stage: "verify".into(),
        start: 7,
        resume: 0,
    };
    let way = seam.stop_short(&code);
    assert_eq!(seam.stop_short(&verify), way, "the verify agent's words");
    assert_eq!(
        way,
        "run `flume needs \"<words>\"` when you cannot go on without an answer, saying what you need, or `flume needs --found \"<words>\"` when you found work a stage before this one must do again, saying what you found; then stop. Where the answers to your question can be picked, or it has more than one part, ask it as a set in place of the words: `flume needs --set <file>`, or `--set -` for standard input, in the form that `flume needs --help` gives."
    );
    assert!(
        way.contains("`flume needs --found \"<words>\"` when you found work a stage before this one must do again"),
        "a found is not work a stage before this one must do again: {way}"
    );
    assert!(!way.contains("cannot deliver past"), "{way}");
    for who in [&code, &verify] {
        for part in [
            who.to_string(),
            who.repository.clone(),
            who.place.clone(),
            who.stage.clone(),
            who.start.to_string(),
        ] {
            assert!(!way.contains(&part), "{part} of {who} in {way}");
        }
    }
}

#[test]
fn the_resolver_binds_the_program_by_name_or_path() {
    // Claude Code's profile by its name or by a path whose file name is
    // its name, another entry's program to the common profile, and a
    // program no entry names to none (agent-programs' "The resolver binds
    // every entry and nothing else").
    let resolver = BuiltIn::new(calls());
    for program in [DEFAULT_PROGRAM, "/opt/claude/bin/claude"] {
        let claude = resolver
            .agent(program)
            .unwrap_or_else(|| panic!("no profile binds {program}"));
        assert_eq!(claude.kind(), Some(DEFAULT_PROGRAM), "{program}");
        assert!(claude.parts().degraded().is_empty(), "{program}");
    }
    let codex = resolver.agent("codex").expect("codex's entry is bound");
    assert_eq!(codex.kind(), Some("codex"));
    assert!(!codex.parts().degraded().is_empty(), "the common profile");
    assert!(resolver.agent("nonesuch").is_none());
    assert!(resolver.agent("/opt/nonesuch/bin/nonesuch").is_none());
}

#[test]
fn the_plugin_an_agent_loads() {
    // Two commands in one version name one plugin directory, written once,
    // whose files are plugins/claude's, each command naming `flume` named
    // by the binary's absolute path
    // (each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up).
    let harness = Harness::new();
    let place = harness.place();
    let who = identity("code");
    // Under the person's own setup the start loads the plugin itself; a
    // listed start loads a view of it.
    let held = Held {
        from: Servers::Account,
        ..Held::default()
    };
    let first = harness.seam.command(
        &harness.folder(),
        &Settings::default(),
        None,
        None,
        &BTreeMap::new(),
        &held,
        None,
        &BTreeMap::new(),
        &place,
        &who,
        &Secret("a".into()),
        "x",
    );
    let dir = PathBuf::from(&first.args[1]);
    let manifest = dir.join(".claude-plugin/plugin.json");
    let written_at = std::fs::metadata(&manifest)
        .and_then(|meta| meta.modified())
        .expect("the plugin written");
    std::thread::sleep(std::time::Duration::from_millis(20));
    let second = harness.seam.command(
        &harness.folder(),
        &Settings::default(),
        None,
        None,
        &BTreeMap::new(),
        &held,
        None,
        &BTreeMap::new(),
        &place,
        &identity("verify"),
        &Secret("b".into()),
        "y",
    );
    assert_eq!(first.args[1], second.args[1], "two plugin directories");
    assert_eq!(
        std::fs::metadata(&manifest)
            .and_then(|meta| meta.modified())
            .expect("the plugin"),
        written_at,
        "the plugin was written again"
    );
    assert!(
        dir.starts_with(harness.scratch.path("data/flume/plugins/claude")),
        "{}",
        dir.display()
    );
    let binary = Path::new("/opt/flume/bin/flume");
    for (path, text) in PLUGIN {
        let source = std::fs::read_to_string(plugin_source().join(path)).expect(path);
        assert_eq!(text, source, "{path} is not the repository's");
        let on_disk = std::fs::read_to_string(dir.join(path)).expect(path);
        assert_eq!(on_disk, written(path, &source, binary), "{path} as written");
    }
    let hooks = std::fs::read_to_string(dir.join("hooks/hooks.json")).expect("the hooks");
    assert!(
        hooks.contains("\"command\": \"/opt/flume/bin/flume\""),
        "{hooks}"
    );
    assert!(!hooks.contains("\"command\": \"flume\""), "{hooks}");
    // Each module runs the same binary by its path.
    for module in ["hooks/flume.ts", "hooks/usage.ts"] {
        let text = std::fs::read_to_string(dir.join(module)).expect(module);
        assert!(
            text.contains("const FLUME = \"/opt/flume/bin/flume\";"),
            "{module}: {text}"
        );
        assert!(
            !text.contains("const FLUME = \"flume\";"),
            "{module}: {text}"
        );
    }
    // The manifest names the binary's revision as its version, which the
    // started ack reports back, and is otherwise the repository's
    // (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
    let manifest: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&manifest).expect("the manifest"))
            .expect("the manifest as JSON");
    assert_eq!(manifest["version"], flume::version::REVISION, "{manifest}");
    let mut source: serde_json::Value =
        serde_json::from_str(PLUGIN[0].1).expect("the repository's manifest");
    source["version"] = flume::version::REVISION.into();
    assert_eq!(manifest, source, "the manifest but for its version");

    // Every file of the plugin is one the binary writes: only the
    // project's own files are left out, its tasks, its tests, the engine
    // types it is typed against and its TypeScript configuration, and the
    // types a session of Claude Code lays beside a plugin it loads.
    let mut files = vec![];
    let mut todo = vec![plugin_source()];
    while let Some(dir) = todo.pop() {
        for entry in std::fs::read_dir(&dir)
            .expect("the plugin's files")
            .flatten()
        {
            let path = entry.path();
            let relative = path
                .strip_prefix(plugin_source())
                .expect("under the plugin")
                .to_string_lossy()
                .into_owned();
            if [
                "moon.yml",
                "tests",
                "engine-types",
                "tsconfig.json",
                ".claude-plugin/types",
            ]
            .contains(&relative.as_str())
            {
                continue;
            }
            if path.is_dir() {
                todo.push(path);
            } else {
                files.push(relative);
            }
        }
    }
    files.sort();
    let mut embedded: Vec<String> = PLUGIN.iter().map(|(path, _)| path.to_string()).collect();
    embedded.sort();
    assert_eq!(files, embedded);
}

#[test]
fn the_plugin_carries_flumes_revision() {
    let (path, text) = PLUGIN[0];
    assert_eq!(path, ".claude-plugin/plugin.json");
    let manifest: serde_json::Value =
        serde_json::from_str(&written(path, text, Path::new("/opt/flume/bin/flume")))
            .expect("the plugin's manifest");
    assert_eq!(manifest["version"], REVISION);
    assert_eq!(manifest["name"], "flume");
}

#[test]
fn a_prompt_queued_while_the_agent_worked() {
    // Typed while the agent works, the prompt is queued: the transcript
    // holds its enqueue record, and received stays no until Claude Code
    // submits it and the UserPromptSubmit hook acks it
    // (flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt).
    let harness = Harness::new();
    let who = identity("code");
    let folder = harness.folder();
    harness.start(&AgentCommand::default(), &who, &folder);
    append(&harness.transcript(&who), &fixture("queued.jsonl"));
    let text = "the reviewer asks for one more test";
    assert!(
        matches!(
            harness.seam.received(&folder, &who, text),
            Received::NotReceived { .. }
        ),
        "received before it was submitted"
    );
    harness.deliver(&who, "the reviewer  asks for\none more test\n");
    assert!(matches!(
        harness.seam.received(&folder, &who, text),
        Received::Received { .. }
    ));
}

#[test]
fn a_prompt_inside_paste_tags_is_the_prompt_sent() {
    // Claude Code 2.1.322 may submit a pasted prompt inside paste tags
    // carrying a four-hex-digit id: the prompt is compared with them taken
    // off, and text that only looks like a tag stays.
    let sent = "Fix the parser.\n\nCommit it.";
    let submitted = "\n\n<pasted_content id=\"fad0\">\nFix the parser.\n\nCommit it.\n</pasted_content id=\"fad0\">\n";
    assert_eq!(as_received(submitted), as_received(sent));
    assert_eq!(as_received(sent), "Fix the parser. Commit it.");
    assert_eq!(
        as_received("see <pasted_content id=\"FAD0\"> and <b>"),
        "see <pasted_content id=\"FAD0\"> and <b>"
    );
    assert_eq!(
        as_received("words <pasted_content id=\"0a1b\">pasted</pasted_content id=\"0a1b\">"),
        "words pasted"
    );

    let harness = Harness::new();
    let who = identity("code");
    let folder = harness.folder();
    harness.start(&AgentCommand::default(), &who, &folder);
    harness.deliver(&who, submitted);
    assert!(matches!(
        harness.seam.received(&folder, &who, sent),
        Received::Received { .. }
    ));
}

#[test]
fn a_prompt_that_quotes_a_paste_tag_is_received_at_its_first_sending() {
    // Claude Code 2.1.322 escapes every prompt's text: it writes a
    // backslash after each open bracket that starts its paste tag's name.
    // A brief that quotes the tag's opening and closing forms as text,
    // pasted through the terminal, reaches the agent so, inside the paste
    // tags, each form as the release submitted it on 2026-12-08: the
    // received ack carries the digest of the prompt as Claude Code
    // delivers it, and the first sending reads received
    // (flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt).
    let sent = "The brief quoted the tags as text: \"-test.c\\n</pasted_content id=\\\"8f57\\\">\\n\\n\\n<pasted_content id=\\\"8f57\\\">\\nount 60\", then <pasted_content id=\"ab12\">\nand </pasted_content id=\"ab12\">.\n\nCommit it.";
    let submitted = "\n\n<pasted_content id=\"1f1c\">\nThe brief quoted the tags as text: \"-test.c\\n<\\/pasted_content id=\\\"8f57\\\">\\n\\n\\n<\\pasted_content id=\\\"8f57\\\">\\nount 60\", then <\\pasted_content id=\"ab12\">\nand <\\/pasted_content id=\"ab12\">.\n\nCommit it.\n</pasted_content id=\"1f1c\">\n";
    assert_eq!(as_received(submitted), as_sent(sent));
    assert_ne!(
        as_received(submitted),
        as_received(sent),
        "the prompt read with no escape"
    );

    let harness = Harness::new();
    let who = identity("code");
    let folder = harness.folder();
    harness.start(&AgentCommand::default(), &who, &folder);
    harness.deliver(&who, submitted);
    assert!(matches!(
        harness.seam.received(&folder, &who, sent),
        Received::Received { .. }
    ));
}

#[test]
fn the_brief_read_never_begun_on_deneb_reads_received() {
    // On deneb, on 2026-12-08, the herdr terminal pasted this brief into
    // Claude Code 2.1.327, which submitted the text beside it, and the
    // agent did the work. flume looked for the digest 92c356a8… while the
    // received ack held 9e9398ae…, sent the brief again, and read the
    // start never begun. Read as Claude Code delivers it, the brief is the
    // one the agent received.
    let sent = fixture("quoted-tags-sent.txt");
    let submitted = fixture("quoted-tags-submitted.txt");
    assert!(digest(&as_received(&sent)).starts_with("92c356a8"));
    assert!(digest(&as_received(&submitted)).starts_with("9e9398ae"));
    assert_eq!(digest(&as_sent(&sent)), digest(&as_received(&submitted)));

    let harness = Harness::new();
    let who = identity("code");
    let folder = harness.folder();
    harness.start(&AgentCommand::default(), &who, &folder);
    harness.deliver(&who, &submitted);
    assert!(matches!(
        harness.seam.received(&folder, &who, &sent),
        Received::Received { .. }
    ));
}

#[test]
fn a_prompt_that_differs_from_what_claude_code_delivered_is_not_received() {
    // The digest stays exact: a prompt whose quoted tag differs from the
    // one the agent received reads not received, and so does one that
    // quotes the escaped form where the agent received a text with none.
    let harness = Harness::new();
    let who = identity("code");
    let folder = harness.folder();
    harness.start(&AgentCommand::default(), &who, &folder);
    harness.deliver(
        &who,
        "\n\n<pasted_content id=\"1f1c\">\nsee <\\pasted_content id=\"ab12\"> here\n</pasted_content id=\"1f1c\">\n",
    );
    for differing in [
        "see <pasted_content id=\"ab13\"> here",
        "see pasted_content id=\"ab12\"> here",
        "see <pasted_content id=\"ab12\"> there",
    ] {
        assert!(
            matches!(
                harness.seam.received(&folder, &who, differing),
                Received::NotReceived { .. }
            ),
            "{differing:?}"
        );
    }
    assert!(matches!(
        harness
            .seam
            .received(&folder, &who, "see <pasted_content id=\"ab12\"> here"),
        Received::Received { .. }
    ));
}

#[test]
fn a_slash_command_prompt() {
    // A slash command Claude Code runs itself fires no UserPromptSubmit:
    // its transcript's turn, by its command's name and arguments,
    // whitespace collapsed, says it was received; a transcript not yet
    // written says not.
    let harness = Harness::new();
    let who = identity("code");
    let folder = harness.folder();
    harness.start(&AgentCommand::default(), &who, &folder);
    let prompt = "/compact keep the parser's notes";
    std::fs::remove_file(harness.transcript(&who)).expect("the transcript");
    assert!(matches!(
        harness.seam.received(&folder, &who, prompt),
        Received::NotReceived { .. }
    ));
    append(&harness.transcript(&who), &fixture("session.jsonl"));
    assert!(matches!(
        harness.seam.received(&folder, &who, prompt),
        Received::NotReceived { .. }
    ));
    append(&harness.transcript(&who), &fixture("slash-command.jsonl"));
    assert!(matches!(
        harness.seam.received(&folder, &who, prompt),
        Received::Received { .. }
    ));
    assert!(matches!(
        harness.seam.received(&folder, &who, "/compact other words"),
        Received::NotReceived { .. }
    ));
}

#[test]
fn own_work_ends_with_its_tasks_notification() {
    let harness = Harness::new();
    let who = identity("code");
    let folder = harness.folder();
    harness.start(&AgentCommand::default(), &who, &folder);
    assert_eq!(harness.seam.own_work(&folder, &who), Reading::No);
    append(
        &harness.transcript(&who),
        &fixture("background-started.jsonl"),
    );
    assert_eq!(harness.seam.own_work(&folder, &who), Reading::Yes);
    append(
        &harness.transcript(&who),
        &fixture("background-finished.jsonl"),
    );
    assert_eq!(harness.seam.own_work(&folder, &who), Reading::No);
}

/// agent-profile's "A shell moved into the background at its bound": a
/// Bash call Claude Code moved into the background when it passed its
/// two-minute bound, as a change@6 apply agent's did on deneb on
/// 2026-12-11, is own work named by its task's id, with the call's
/// description and time, until the transcript holds its notification.
#[test]
fn a_shell_moved_into_the_background_is_named() {
    let harness = Harness::new();
    let who = identity("code");
    let folder = harness.folder();
    harness.start(&AgentCommand::default(), &who, &folder);
    assert_eq!(harness.seam.own_tasks(&folder, &who), vec![]);
    append(
        &harness.transcript(&who),
        &fixture("background-timed-out.jsonl"),
    );
    assert_eq!(harness.seam.own_work(&folder, &who), Reading::Yes);
    assert_eq!(
        harness.seam.own_tasks(&folder, &who),
        vec![OwnTask {
            id: "bxkqrt10o".into(),
            description: Some("Pin resvg and add export".into()),
            since: flume_seams::rfc3339_read("2026-12-11T23:42:03Z"),
        }]
    );
    append(
        &harness.transcript(&who),
        &fixture("background-killed.jsonl"),
    );
    assert_eq!(harness.seam.own_work(&folder, &who), Reading::No);
    assert_eq!(harness.seam.own_tasks(&folder, &who), vec![]);
}

/// A shell started in the background is named by its task's id, with the
/// description and time of the call that started it.
#[test]
fn a_shell_started_in_the_background_is_named() {
    let harness = Harness::new();
    let who = identity("code");
    let folder = harness.folder();
    harness.start(&AgentCommand::default(), &who, &folder);
    harness.start_own_work(&who);
    assert_eq!(
        harness.seam.own_tasks(&folder, &who),
        vec![OwnTask {
            id: "bqfr9yv77".into(),
            description: Some("Run the tests".into()),
            since: flume_seams::rfc3339_read("2026-10-29T00:58:00Z"),
        }]
    );
}

#[test]
fn a_question_answered_in_the_transcript_is_no_longer_asked() {
    // The mark stops counting once the transcript holds the call's
    // answer, though no hook cleared it.
    let harness = Harness::new();
    let who = identity("code");
    let folder = harness.folder();
    harness.start(&AgentCommand::default(), &who, &folder);
    harness.ask(&who);
    assert_eq!(harness.seam.asking(&folder, &who), Reading::Yes);
    append(
        &harness.transcript(&who),
        &fixture("question-answered.jsonl"),
    );
    assert_eq!(harness.seam.asking(&folder, &who), Reading::No);
}

/// The trust question the command for `place` names.
fn trust_of(harness: &Harness, place: &PlaceRef) -> FolderTrust {
    harness
        .seam
        .command(
            &harness.folder(),
            &Settings::default(),
            None,
            None,
            &BTreeMap::new(),
            &flume_seams::Held::default(),
            None,
            &BTreeMap::new(),
            place,
            &identity("code"),
            &Secret("s".into()),
            "x",
        )
        .folder_trust
        .expect("the trust question")
}

/// The trust question for a place at `location` of `repository`, the paths
/// the recorded screens name in place of the ones they were recorded at.
fn example_trust(repository: &str, location: &str) -> FolderTrust {
    let place = PlaceRef {
        repository: repository.into(),
        location: location.into(),
        branch: "fix/one".into(),
        base: "main".into(),
        drive: "local".into(),
    };
    trust_of(&Harness::new(), &place)
}

/// `screen` with the focus moved to its last choice, as the next key
/// leaves it.
fn moved(screen: &str) -> String {
    let yes = screen
        .lines()
        .find(|line| line.starts_with("   Yes, "))
        .expect("a yes choice")
        .to_string();
    screen
        .replace(" \u{276f} No, ", "   No, ")
        .replace(&yes, &yes.replacen("  ", " \u{276f}", 1))
}

/// A recorded screen of 2.1.355 as it warns that the folder's settings
/// pre-approve tools, built from the program's own text and not recorded:
/// the release shows it only in a folder that an earlier yes covers.
fn warned(screen: &str) -> String {
    screen
        .replace(
            "\n\n \u{276f} No, exit",
            "\n\n Yes lets it pre-approve tools, add folders and run header commands.\n\n \u{276f} No, exit",
        )
        .replace("No, exit", "No, continue without its permissions")
}

const REPOSITORY: &str = "/Users/someone/repository";
const ONE: &str = "/Users/someone/repository/places/fix--one";

#[test]
fn the_trust_question_is_answered_in_each_form_flume_knows() {
    // Each fixture is a screen recorded from the release its name gives,
    // its paths written as example ones; the warned ones of 2.1.355 are
    // built. Each is the question, its refusal in focus first, then its yes
    // choice once the focus moved
    // (flume-answers-for-an-agent-only-whether-it-may-work-in-the-place).
    let trust = example_trust(REPOSITORY, ONE);
    assert_eq!(trust.focus, TRUST_FOCUS);
    assert_eq!(trust.next, TRUST_NEXT);
    assert_eq!(trust.confirm, TRUST_CONFIRM);
    let long = "/Users/someone/work/a-folder-with-a-long-name/examples1";
    let long = example_trust(
        &format!("{long}/repository"),
        &format!("{long}/places/fix--one"),
    );
    let bare = example_trust(
        "/Users/someone/repository.git",
        "/Users/someone/repository/places/fix--two",
    );
    let folder = fixture("trust-screen-2.1.355.txt");
    let repository = fixture("trust-screen-repository-2.1.355.txt");
    for (name, screen, trust) in [
        ("322", fixture("trust-screen-2.1.322.txt"), &trust),
        (
            "322 warned",
            fixture("trust-screen-settings-2.1.322.txt"),
            &trust,
        ),
        (
            "322 narrow",
            fixture("trust-screen-narrow-2.1.322.txt"),
            &long,
        ),
        ("355 folder warned", warned(&folder), &trust),
        ("355 folder", folder, &trust),
        ("355 repository warned", warned(&repository), &trust),
        ("355 repository", repository, &trust),
        (
            "355 repository narrow",
            fixture("trust-screen-repository-narrow-2.1.355.txt"),
            &long,
        ),
        (
            "355 bare clone",
            fixture("trust-screen-repository-bare-2.1.355.txt"),
            &bare,
        ),
    ] {
        assert_eq!(
            asked(&screen, trust),
            Asked::Trust { focused: false },
            "{name}"
        );
        assert_eq!(
            asked(&moved(&screen), trust),
            Asked::Trust { focused: true },
            "{name}, the focus moved"
        );
    }
}

#[test]
fn a_question_flume_does_not_answer_is_read_as_another() {
    // The home folder's form is recorded, and so are the first run's text
    // styles and a pane too short to show the paths whole; the worktrees'
    // form and the home folder's wrapped in a narrow pane are built from the
    // program's own text
    // (flume-answers-for-an-agent-only-whether-it-may-work-in-the-place).
    let trust = example_trust(REPOSITORY, ONE);
    let repository = fixture("trust-screen-repository-2.1.355.txt");
    let unknown = "flume does not know this question";
    let home = fixture("trust-screen-home-2.1.355.txt");
    let wrapped = home
        .replace(
            "repository and your home folder?",
            "repository?\n and your home folder?",
        )
        .replace(
            "repository and my home folder",
            "repository\n   and my home folder",
        );
    let worktrees = repository
        .replace(
            "Trust this repository?",
            "Trust every worktree listed in this folder, now or later?",
        )
        .replace(
            "Yes, I trust this repository",
            "Yes, trust every listed worktree",
        );
    let other = "neither the place nor the repository";
    let swapped =
        |from: &str, to: &str| repository.replace(&format!(" {from}\n"), &format!(" {to}\n"));
    for (name, screen, why) in [
        ("home", home, unknown),
        ("home, wrapped", wrapped, unknown),
        ("worktrees", worktrees, unknown),
        (
            "text style",
            fixture("first-screen-theme-2.1.355.txt"),
            unknown,
        ),
        (
            "another repository",
            swapped(REPOSITORY, "/Users/someone/repository-two"),
            other,
        ),
        (
            "a folder above",
            swapped(REPOSITORY, "/Users/someone"),
            other,
        ),
        (
            "opened elsewhere",
            swapped(ONE, "/Users/someone/repository/places/fix--two"),
            other,
        ),
        (
            "paths cut",
            fixture("trust-screen-repository-short-2.1.355.txt"),
            other,
        ),
        (
            "no title",
            repository.replace(" Trust this repository?\n", ""),
            "by its title",
        ),
        (
            "the other form's choice",
            repository.replace("Yes, I trust this repository", "Yes, I trust this folder"),
            "by its title",
        ),
    ] {
        match asked(&screen, &trust) {
            Asked::Other { why: read } => assert!(read.contains(why), "{name}: {read}"),
            read => panic!("{name} read {read:?}:\n{screen}"),
        }
    }
}

#[test]
fn a_screen_with_no_question_asks_nothing() {
    let trust = example_trust(REPOSITORY, ONE);
    let rule = "\u{2500}".repeat(40);
    for screen in [
        String::new(),
        "$ claude\n".into(),
        " Trust this repository?\n\n /Users/someone/repository\n".into(),
        format!("\u{276f} do this\n  and that\n\n{rule}\n\u{276f} Try \"fix it\"\n{rule}\n  ? for shortcuts\n"),
    ] {
        assert_eq!(asked(&screen, &trust), Asked::Nothing, "{screen}");
    }
}

#[test]
fn the_trust_question_names_the_place_and_its_repository_as_git_does() {
    // A place cut from a checkout, from a bare clone and from a folder that
    // holds its bare clone, as Claude Code names each repository, and one
    // reached through a link
    // (flume-answers-for-an-agent-only-whether-it-may-work-in-the-place).
    let harness = Harness::new();
    let root = harness.scratch.path("trusted");
    let git = |args: &[&str]| {
        let run = Command::new("git").args(args).output().expect("git runs");
        assert!(run.status.success(), "{args:?}: {run:?}");
    };
    let at = |path: &str| root.join(path).to_string_lossy().into_owned();
    std::fs::create_dir_all(root.join("held/places/one")).expect("a folder");
    git(&["init", "-q", &at("checkout")]);
    git(&["init", "-q", "--bare", &at("bare.git")]);
    git(&["init", "-q", "--bare", &at("held/held.git")]);
    std::fs::write(root.join("held/.git"), "gitdir: ./held.git\n").expect("a git file");
    std::os::unix::fs::symlink(&root, harness.scratch.path("linked")).expect("a link");
    let linked = harness
        .scratch
        .path("linked")
        .to_string_lossy()
        .into_owned();
    let resolved = root.canonicalize().expect("the folder");
    for (repository, named) in [
        (at("checkout"), "checkout"),
        (at("bare.git"), "bare.git"),
        (at("held"), "held/held.git"),
        (format!("{linked}/checkout"), "checkout"),
    ] {
        let place = PlaceRef {
            repository: repository.clone(),
            location: format!("{linked}/held/places/one"),
            ..harness.place()
        };
        let trust = trust_of(&harness, &place);
        let screen = fixture("trust-screen-repository-2.1.355.txt")
            .replace(ONE, &resolved.join("held/places/one").to_string_lossy())
            .replace(REPOSITORY, &resolved.join(named).to_string_lossy());
        assert_eq!(
            asked(&screen, &trust),
            Asked::Trust { focused: false },
            "{repository}: {trust:?}"
        );
    }
}

#[test]
fn the_command_of_a_carried_start() {
    // The command for a start resuming the session `s-1` holds `--resume
    // s-1` beside `--plugin-dir`, and one resuming none holds no
    // `--resume`.
    let harness = Harness::new();
    let command = |resume: Option<&str>| {
        harness.seam.command(
            &harness.folder(),
            &Settings {
                model: Some("opus".into()),
                ..Settings::default()
            },
            None,
            None,
            &BTreeMap::new(),
            &flume_seams::Held::default(),
            resume,
            &BTreeMap::new(),
            &harness.place(),
            &Identity {
                start: 2,
                ..identity("code")
            },
            &Secret("s".into()),
            "x",
        )
    };
    let who = Identity {
        start: 2,
        ..identity("code")
    };
    let plugin = own_view(&harness, &who);
    let file = settings::file(&harness.folder(), &who)
        .to_string_lossy()
        .into_owned();
    assert_eq!(
        from_plugins(&command(Some("s-1"))),
        [
            "--plugin-dir",
            &plugin,
            "--settings",
            &file,
            "--resume",
            "s-1",
            "--model",
            "opus",
            NO_BROWSER_FLAG,
            SHARED_START_FLAG
        ]
    );
    assert_eq!(
        from_plugins(&command(None)),
        [
            "--plugin-dir",
            &plugin,
            "--settings",
            &file,
            "--model",
            "opus",
            NO_BROWSER_FLAG,
            SHARED_START_FLAG
        ]
    );
}

/// The words of a carry's no, which name `CLAUDE_CONFIG_DIR` and no path
/// of the harness's.
fn no_words(harness: &Harness, answer: Carry) -> String {
    let Carry::No { why } = answer else {
        panic!("carry answered {answer:?}");
    };
    assert!(why.contains("`CLAUDE_CONFIG_DIR`"), "{why}");
    let scratch = harness.scratch.path("");
    assert!(
        !why.contains('/') && !why.contains(scratch.to_string_lossy().as_ref()),
        "a path in {why}"
    );
    why
}

#[test]
fn a_conversation_carried_to_a_home_whose_projects_links_the_firsts() {
    // The stopped start's transcript is in work-1's home and work-2's
    // `projects` is a symbolic link to work-1's: carry answers yes with
    // the ack's session, and the next start's command resumes it. So does
    // work-1's own home, a pool of one account across its reset, and the
    // host user's `~/.claude` where the account names no
    // `CLAUDE_CONFIG_DIR`. Nothing in either home is written.
    let harness = Harness::new();
    let who = identity("code");
    let folder = harness.folder();
    harness.start(&AgentCommand::default(), &who, &folder);
    harness.hit_usage_limit(&who);
    let second = harness.sharing("work-2");
    let before = (tree(&harness.home("work-1")), tree(&second));
    let yes = Carry::Yes {
        session: SESSION.into(),
    };
    assert_eq!(harness.seam.carry(&folder, &who, &at_home(&second)), yes);
    assert_eq!(
        harness
            .seam
            .carry(&folder, &who, &at_home(&harness.home("work-1"))),
        yes
    );
    let command = harness.seam.command(
        &harness.folder(),
        &Settings::default(),
        None,
        None,
        &BTreeMap::new(),
        &flume_seams::Held::default(),
        Some(SESSION),
        &at_home(&second),
        &harness.place(),
        &Identity {
            start: 2,
            ..who.clone()
        },
        &Secret("s".into()),
        "carry on from where you stopped",
    );
    assert_eq!(
        after_settings(&command),
        ["--resume", SESSION, NO_BROWSER_FLAG, SHARED_START_FLAG]
    );
    assert_eq!(
        (tree(&harness.home("work-1")), tree(&second)),
        before,
        "a home was written"
    );

    // No CLAUDE_CONFIG_DIR: the home is `.claude` under the host user's
    // own, here a link to work-1's; an empty value is none.
    let login = harness.scratch.path("login");
    std::fs::create_dir_all(&login).expect("the login home");
    std::os::unix::fs::symlink(harness.home("work-1"), login.join(".claude")).expect("the link");
    let record = Record::at(&folder, &who);
    assert_eq!(carry::carry(&record, &BTreeMap::new(), Some(&login)), yes);
    assert_eq!(
        carry::carry(
            &record,
            &BTreeMap::from([(carry::CONFIG_DIR.to_string(), String::new())]),
            Some(&login)
        ),
        yes
    );
    no_words(
        &harness,
        carry::carry(
            &record,
            &BTreeMap::new(),
            Some(&harness.scratch.path("elsewhere")),
        ),
    );
    no_words(&harness, carry::carry(&record, &BTreeMap::new(), None));
}

#[test]
fn two_homes_of_their_own() {
    // work-2's `projects` is a folder of its own holding no such
    // transcript, then a copy of it under the same names, which is another
    // file: carry answers no each time, naming `CLAUDE_CONFIG_DIR` and no
    // path.
    let harness = Harness::new();
    let who = identity("code");
    let folder = harness.folder();
    harness.start(&AgentCommand::default(), &who, &folder);
    harness.hit_usage_limit(&who);
    let own = harness.home("work-2");
    std::fs::create_dir_all(own.join("projects").join(PROJECT)).expect("its own projects");
    let why = no_words(&harness, harness.seam.carry(&folder, &who, &at_home(&own)));
    assert_eq!(why, carry::UNREACHED);
    let copied = harness.apart("work-3", &who);
    no_words(
        &harness,
        harness.seam.carry(&folder, &who, &at_home(&copied)),
    );
}

#[test]
fn the_conversation_is_the_session_its_started_word_names() {
    // A start's conversation is the session its started ack names, read
    // from its record in the place's folder; one that has said nothing
    // has none.
    let harness = Harness::new();
    let who = identity("code");
    let silent = identity("review");
    let folder = harness.folder();
    assert_eq!(harness.seam.conversation(&folder, &who), None);
    harness.start(&AgentCommand::default(), &who, &folder);
    assert_eq!(
        harness.seam.conversation(&folder, &who).as_deref(),
        Some(SESSION)
    );
    harness.name_session(&who, "s-1");
    assert_eq!(
        harness.seam.conversation(&folder, &who).as_deref(),
        Some("s-1")
    );
    assert_eq!(harness.seam.conversation(&folder, &silent), None);
}

#[test]
fn a_start_that_never_said_it_started() {
    // The stopped start has no started ack: carry answers no, saying its
    // conversation is not known; one whose ack's transcript is gone, that
    // it cannot be read.
    let harness = Harness::new();
    let who = identity("code");
    let folder = harness.folder();
    let second = harness.home("work-2");
    let why = no_words(
        &harness,
        harness.seam.carry(&folder, &who, &at_home(&second)),
    );
    assert!(why.starts_with("its conversation is not known"), "{why}");

    harness.start(&AgentCommand::default(), &who, &folder);
    std::fs::remove_file(harness.transcript(&who)).expect("the transcript removed");
    let why = no_words(
        &harness,
        harness
            .seam
            .carry(&folder, &who, &at_home(&harness.sharing("work-2"))),
    );
    assert_eq!(why, carry::UNREADABLE);
}

#[test]
fn a_background_task_the_stopped_agent_left() {
    // The stopped agent started a background shell and never finished it,
    // before the length the carried start's ack recorded: own work reads
    // no for the carried start, and yes for the stopped one; once the
    // carried agent starts work of its own, yes.
    let harness = Harness::new();
    let who = identity("code");
    let folder = harness.folder();
    harness.start(&AgentCommand::default(), &who, &folder);
    harness.start_own_work(&who);
    let next = harness.carried(&who);
    assert_eq!(harness.seam.own_work(&folder, &next), Reading::No);
    assert_eq!(harness.seam.own_work(&folder, &who), Reading::Yes);
    append(
        &harness.transcript(&who),
        &fixture("background-started.jsonl"),
    );
    assert_eq!(harness.seam.own_work(&folder, &next), Reading::Yes);
}

#[test]
fn last_words_before_the_carried_agent_wrote_any() {
    // The carried agent stops before it writes a message, and the
    // transcript's last message is the stopped agent's: the carried
    // start's last words are none, and the stopped start's its own; once
    // the carried agent writes one, it is its last words.
    let harness = Harness::new();
    let who = identity("code");
    let folder = harness.folder();
    harness.start(&AgentCommand::default(), &who, &folder);
    harness.say_last(&who, "half way through the parser");
    let next = harness.carried(&who);
    assert_eq!(harness.seam.last_words(&folder, &next), None);
    assert_eq!(
        harness.seam.last_words(&folder, &who).as_deref(),
        Some("half way through the parser")
    );
    harness.say_last(&who, "the parser is done");
    assert_eq!(
        harness.seam.last_words(&folder, &next).as_deref(),
        Some("the parser is done")
    );
}

/// The agent-profile spec's "A turn ended, broken off and under way".
#[test]
fn how_the_latest_turn_stands() {
    let harness = Harness::new();
    let who = identity("code");
    let folder = harness.folder();
    let turn = || harness.seam.turn(&folder, &who);
    assert_eq!(turn(), TurnRead::Unknown, "no record yet");
    // The fixture's session ends with a message that stopped by itself.
    harness.start(&AgentCommand::default(), &who, &folder);
    assert_eq!(turn(), TurnRead::Ended);
    let line = |kind: &str, content: serde_json::Value, stop: Option<&str>| {
        let line = serde_json::json!({
            "type": kind,
            "isSidechain": false,
            "message": {"role": kind, "content": content, "stop_reason": stop},
        });
        append(&harness.transcript(&who), &format!("{line}\n"));
    };
    let said = |text: &str| serde_json::json!([{ "type": "text", "text": text }]);
    // A person leaves the session, which begins no turn.
    line("user", "<command-name>/exit</command-name>".into(), None);
    line(
        "user",
        "<local-command-stdout>Bye</local-command-stdout>".into(),
        None,
    );
    assert_eq!(turn(), TurnRead::Ended);
    line("user", "propose the claims".into(), None);
    assert_eq!(turn(), TurnRead::UnderWay, "a prompt with no answer");
    line("assistant", said("The first claim."), Some("tool_use"));
    assert_eq!(turn(), TurnRead::UnderWay, "words before a tool's call");
    let result = serde_json::json!([{
        "type": "tool_result", "tool_use_id": "toolu_01", "content": "proposed",
    }]);
    line("user", result, None);
    assert_eq!(turn(), TurnRead::UnderWay, "a tool's result");
    harness.hit_usage_limit(&who);
    assert_eq!(turn(), TurnRead::BrokenOff, "the failure the hook recorded");
    harness
        .record(&who)
        .clear_failure()
        .expect("the next prompt");
    let error = serde_json::json!({
        "type": "assistant",
        "isSidechain": false,
        "isApiErrorMessage": true,
        "message": {
            "role": "assistant", "stop_reason": "stop_sequence", "content": said("API Error"),
        },
    });
    append(&harness.transcript(&who), &format!("{error}\n"));
    assert_eq!(turn(), TurnRead::BrokenOff, "an API error's message");
    line("assistant", said("All are proposed."), Some("end_turn"));
    assert_eq!(turn(), TurnRead::Ended);
    harness.hide_record(&who);
    assert_eq!(turn(), TurnRead::Unknown, "a record that cannot be read");
}

#[test]
fn last_words_after_a_failed_turn() {
    // A turn failed, and its reason is the agent's last words while that
    // turn is its latest, and after another prompt until the agent wrote a
    // message: what it said before the turn failed never takes the reason's
    // place. A reason with no word of where the transcript stood, as an
    // earlier flume recorded it, stands.
    let harness = Harness::new();
    let who = identity("code");
    let folder = harness.folder();
    harness.start(&AgentCommand::default(), &who, &folder);
    let words = || harness.seam.last_words(&folder, &who);
    harness.say_last(&who, "half way through the parser");
    assert_eq!(words().as_deref(), Some("half way through the parser"));
    let reason = "You've hit your session limit";
    let fails = |after: Option<u64>| {
        harness.hit_usage_limit(&who);
        harness
            .record(&who)
            .set_last_words(reason, after)
            .expect("the reason");
    };
    let length = || Some(transcript::length(&harness.transcript(&who)));
    fails(length());
    assert_eq!(words().as_deref(), Some(reason));
    harness
        .record(&who)
        .clear_failure()
        .expect("the next prompt");
    assert_eq!(words().as_deref(), Some(reason));
    harness.say_last(&who, "the parser is done");
    assert_eq!(words().as_deref(), Some("the parser is done"));
    fails(length());
    assert_eq!(words().as_deref(), Some(reason));
    fails(None);
    harness
        .record(&who)
        .clear_failure()
        .expect("the next prompt");
    assert_eq!(words().as_deref(), Some(reason));
}

#[test]
fn a_question_and_a_slash_command_of_the_stopped_agent() {
    // The stopped agent's question was answered and its `/compact`
    // received before the carried start's length: the carried agent's
    // mark on the same call is not answered by them, and its own
    // `/compact` is not received until its own part holds it.
    let harness = Harness::new();
    let who = identity("code");
    let folder = harness.folder();
    harness.start(&AgentCommand::default(), &who, &folder);
    append(&harness.transcript(&who), &fixture("question.jsonl"));
    append(
        &harness.transcript(&who),
        &fixture("question-answered.jsonl"),
    );
    append(&harness.transcript(&who), &fixture("slash-command.jsonl"));
    let next = harness.carried(&who);
    let prompt = "/compact keep the parser's notes";
    assert!(matches!(
        harness.seam.received(&folder, &who, prompt),
        Received::Received { .. }
    ));
    assert!(matches!(
        harness.seam.received(&folder, &next, prompt),
        Received::NotReceived { .. }
    ));
    // The carried agent asks the same call again, in the session it
    // resumed.
    append(&harness.transcript(&who), &fixture("question.jsonl"));
    harness
        .record(&next)
        .mark_asking(&Asking {
            tool_use_id: Some("toolu_01AskWhichParser".into()),
            tool_name: "AskUserQuestion".into(),
            tool_input: serde_json::Value::Null,
        })
        .expect("the mark");
    assert_eq!(harness.seam.asking(&folder, &next), Reading::Yes);
    append(
        &harness.transcript(&who),
        &fixture("question-answered.jsonl"),
    );
    assert_eq!(harness.seam.asking(&folder, &next), Reading::No);
    append(&harness.transcript(&who), &fixture("slash-command.jsonl"));
    assert!(matches!(
        harness.seam.received(&folder, &next, prompt),
        Received::Received { .. }
    ));
}

#[test]
fn a_fresh_start_reads_its_whole_transcript() {
    // A start that carries nothing recorded a length of 0 at its started
    // ack: every reading reads its whole transcript, as before.
    let harness = Harness::new();
    let who = identity("code");
    let folder = harness.folder();
    harness.start(&AgentCommand::default(), &who, &folder);
    harness.start_own_work(&who);
    harness.say_last(&who, "working on the parser");
    harness.ask(&who);
    append(&harness.transcript(&who), &fixture("slash-command.jsonl"));
    assert_eq!(
        harness.seam.own_work(&folder, &who),
        Reading::Yes,
        "own work"
    );
    assert_eq!(
        harness.seam.last_words(&folder, &who).as_deref(),
        Some("working on the parser")
    );
    assert_eq!(harness.seam.asking(&folder, &who), Reading::Yes);
    assert!(matches!(
        harness
            .seam
            .received(&folder, &who, "/compact keep the parser's notes"),
        Received::Received { .. }
    ));
    let record = Record::at(&folder, &who);
    assert_eq!(record.started().map(|started| started.from), Some(0));
}

#[test]
fn a_transcript_read_from_its_length() {
    // The records that begin at or after the length are read, a line cut
    // there left out; a file shorter than the length, which Claude Code
    // wrote again, is read whole.
    let harness = Harness::new();
    let who = identity("code");
    harness.start(&AgentCommand::default(), &who, &harness.folder());
    harness.say_last(&who, "the first");
    let path = harness.transcript(&who);
    let length = transcript::length(&path);
    harness.say_last(&who, "the second");
    let last = |from: u64| match transcript::Transcript::read_from(&path, from) {
        transcript::Read::Read(read) => read.last_message(),
        _ => panic!("the transcript unread"),
    };
    assert_eq!(last(0).as_deref(), Some("the second"));
    assert_eq!(last(length).as_deref(), Some("the second"));
    assert_eq!(last(length - 1).as_deref(), Some("the second"));
    assert_eq!(last(length + 1), None, "a line cut at the length was read");
    assert_eq!(
        last(transcript::length(&path) + 1).as_deref(),
        Some("the second"),
        "a shorter file was not read whole"
    );
    assert!(matches!(
        transcript::Transcript::read_from(&harness.scratch.path("none.jsonl"), 9),
        transcript::Read::NotWritten
    ));
    assert_eq!(transcript::length(&harness.scratch.path("none.jsonl")), 0);
}

#[test]
fn a_lost_starts_conversation_carried_to_its_own_home() {
    // The lost start's transcript is in work-1's home, whose `projects` it
    // shares with no other: carry to that home answers yes with the ack's
    // session, as it does under no pool to the login environment's
    // `~/.claude` where that is the home; once the transcript is removed,
    // no, saying it cannot be read, naming `CLAUDE_CONFIG_DIR` and no path.
    let harness = Harness::new();
    let who = identity("talk");
    let folder = harness.folder();
    harness.start(&AgentCommand::default(), &who, &folder);
    let own = at_home(&harness.home("work-1"));
    let yes = Carry::Yes {
        session: SESSION.into(),
    };
    assert_eq!(harness.seam.carry(&folder, &who, &own), yes);
    let login = harness.scratch.path("login");
    std::fs::create_dir_all(&login).expect("the login home");
    std::os::unix::fs::symlink(harness.home("work-1"), login.join(".claude")).expect("the link");
    let record = Record::at(&folder, &who);
    assert_eq!(carry::carry(&record, &BTreeMap::new(), Some(&login)), yes);

    std::fs::remove_file(harness.transcript(&who)).expect("the transcript removed");
    let why = no_words(&harness, harness.seam.carry(&folder, &who, &own));
    assert_eq!(why, carry::UNREADABLE);
    let why = no_words(
        &harness,
        carry::carry(&record, &BTreeMap::new(), Some(&login)),
    );
    assert_eq!(why, carry::UNREADABLE);
}

/// When the processes of the recorded process tables started, in the
/// host's seconds.
const STARTED: u64 = 1_793_279_400;

/// The host's process table, holding `processes` alone.
fn table(processes: Vec<Listed>) -> impl FnOnce() -> Option<Vec<Listed>> {
    move || Some(processes)
}

/// A process the table lists as `pid`, started at [`STARTED`], running
/// `args`.
fn listing(pid: u32, args: &[&str]) -> Listed {
    Listed {
        pid,
        started: STARTED,
        args: args.iter().map(|arg| arg.to_string()).collect(),
    }
}

/// What live answers runs with: `pid`, started at [`STARTED`].
fn runs(pid: u32) -> Live {
    Live::Runs(vec![LiveProcess {
        pid,
        started: STARTED,
    }])
}

#[test]
fn a_session_record_and_its_process() {
    // work-1's `sessions/<pid>.json` names the start's session with the
    // `pid` and `procStart` of a process the host's table lists: live
    // answers runs with that process, under work-1's home and under the
    // login environment's `~/.claude` where that is work-1's; once the
    // table lists it no more, none, the record still on disk.
    // That the table is the host's own is the agent scenarios' run against
    // processes the harness starts.
    let harness = Harness::new();
    let who = identity("talk");
    let folder = harness.folder();
    harness.start(&AgentCommand::default(), &who, &folder);
    let session = new_session();
    harness.name_session(&who, &session);
    let home = harness.home("work-1");
    let started = live::proc_start(STARTED).expect("the start in words");
    let record = harness.session_record(&home, 4242, &session, Some(&started));
    let running = || table(vec![listing(4242, &["sleep", "600"])]);
    let read = |start: &Identity, envs: &[BTreeMap<String, String>], list| {
        live::live(&Record::at(&folder, start), envs, None, list)
    };
    assert_eq!(read(&who, &[at_home(&home)], running()), runs(4242));
    let login = harness.scratch.path("login");
    std::fs::create_dir_all(&login).expect("the login home");
    std::os::unix::fs::symlink(&home, login.join(".claude")).expect("the link");
    assert_eq!(
        live::live(
            &Record::at(&folder, &who),
            &[BTreeMap::new()],
            Some(&login),
            running()
        ),
        runs(4242)
    );
    // A home that keeps no `sessions` folder, or another session's record,
    // names nothing.
    assert_eq!(
        read(&who, &[at_home(&harness.home("work-2"))], running()),
        Live::None
    );
    let other = identity("code");
    harness.start(&AgentCommand::default(), &other, &folder);
    harness.name_session(&other, &new_session());
    assert_eq!(read(&other, &[at_home(&home)], running()), Live::None);
    // A start that never said it started names no session.
    assert_eq!(
        read(&identity("verify"), &[at_home(&home)], running()),
        Live::None
    );
    assert_eq!(read(&who, &[at_home(&home)], table(vec![])), Live::None);
    assert!(record.is_file(), "the record was removed");
    // A table that cannot be read is unknown.
    assert!(
        matches!(
            live::live(&Record::at(&folder, &who), &[at_home(&home)], None, || None),
            Live::Unknown { .. }
        ),
        "an unread table"
    );
}

#[test]
fn a_reused_process_id() {
    // The record names a `pid` the host runs, started at another time
    // than its `procStart`: live answers none. A record with no
    // `procStart` counts where its process runs, as 2.1.322 reads its own.
    let harness = Harness::new();
    let who = identity("talk");
    let folder = harness.folder();
    harness.start(&AgentCommand::default(), &who, &folder);
    let session = new_session();
    harness.name_session(&who, &session);
    let home = harness.home("work-1");
    let read = || {
        live::live(
            &Record::at(&folder, &who),
            &[at_home(&home)],
            None,
            table(vec![listing(4242, &["sleep", "600"])]),
        )
    };
    harness.session_record(&home, 4242, &session, Some("Thu Jan  1 00:00:00 1970"));
    assert_eq!(read(), Live::None);
    harness.session_record(&home, 4242, &session, None);
    assert_eq!(read(), runs(4242));
}

#[test]
fn a_resume_under_a_home_not_given() {
    // A process `claude --resume <session>` runs under a home the profile
    // is not given: live answers runs with that process, given any homes
    // or none; one resuming another session counts nothing.
    let harness = Harness::new();
    let who = identity("talk");
    let folder = harness.folder();
    harness.start(&AgentCommand::default(), &who, &folder);
    let session = new_session();
    harness.name_session(&who, &session);
    let other = new_session();
    let read = |envs: &[BTreeMap<String, String>], list| {
        live::live(&Record::at(&folder, &who), envs, None, list)
    };
    let elsewhere = listing(4241, &["claude", "--resume", &other]);
    assert_eq!(read(&[], table(vec![elsewhere.clone()])), Live::None);
    let resuming = listing(4242, &["claude", "--resume", &session]);
    assert_eq!(
        read(&[], table(vec![elsewhere.clone(), resuming.clone()])),
        runs(4242)
    );
    assert_eq!(
        read(
            &[at_home(&harness.home("work-1"))],
            table(vec![elsewhere.clone(), resuming])
        ),
        runs(4242)
    );
    assert_eq!(read(&[], table(vec![elsewhere])), Live::None);
}

#[test]
fn a_sessions_folder_that_cannot_be_read() {
    // A home's `sessions` stands and cannot be listed: live answers
    // unknown, naming `CLAUDE_CONFIG_DIR` and no path, whatever another
    // home holds; and where the host's processes cannot be listed,
    // unknown naming them
    // (the-agent-seam-answers-from-the-programs-own-record-or-says-unknown).
    let harness = Harness::new();
    let who = identity("talk");
    let folder = harness.folder();
    harness.start(&AgentCommand::default(), &who, &folder);
    let blocked = harness.unlistable("work-9");
    let answer = harness.seam.live(
        &folder,
        &who,
        &[at_home(&harness.home("work-1")), at_home(&blocked)],
    );
    let Live::Unknown { what } = answer else {
        panic!("live answered {answer:?}");
    };
    assert_eq!(what, live::UNREADABLE);
    assert!(what.contains("`CLAUDE_CONFIG_DIR`"), "{what}");
    assert!(!what.contains('/'), "a path in {what}");
    assert_eq!(
        live::live(
            &Record::at(&folder, &who),
            &[at_home(&harness.home("work-1"))],
            None,
            || None
        ),
        Live::Unknown {
            what: live::UNLISTED.into()
        }
    );
}

/// The record of a prompt as 2.1.322 writes it: its text, what sent it and
/// when.
fn prompt_record(text: &str, origin: Value, source: &str, at: &str) -> String {
    let record = json!({
        "type": "user",
        "message": { "role": "user", "content": text },
        "origin": origin,
        "promptSource": source,
        "timestamp": at,
    });
    format!("{record}\n")
}

#[test]
fn the_prompts_of_a_session_say_who_sent_each_and_when() {
    // A prompt typed at the terminal, one inside paste tags, one queued and
    // folded into the running turn, which counts from when it was queued, a
    // line of the session's inbox and a task's end: each with its key, the
    // digest its received ack has, and its words whole
    // (words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them).
    let harness = Harness::new();
    let who = identity("code");
    let folder = harness.folder();
    harness.start(&AgentCommand::default(), &who, &folder);
    let human = json!({ "kind": "human" });
    let pasted = "Use these:\n<pasted_content id=\"fad0\">a.rs\nb.rs</pasted_content id=\"fad0\">";
    let peer = "<cross-session-message from=\"flume\">\nThe question: Which?\n\nThe answer: b.rs &amp; c.rs\n</cross-session-message>";
    let transcript = harness.transcript(&who);
    std::fs::write(
        &transcript,
        [
            prompt_record("Only a.rs.", human.clone(), "typed", "2026-12-28T10:00:00Z"),
            prompt_record(pasted, human.clone(), "typed", "2026-12-28T10:01:00Z"),
            format!(
                "{}\n{}\n",
                json!({
                    "type": "queue-operation", "operation": "enqueue",
                    "content": "and c.rs", "timestamp": "2026-12-28T10:02:00Z",
                }),
                json!({
                    "type": "attachment", "timestamp": "2026-12-28T10:05:00Z",
                    "attachment": {
                        "type": "queued_command", "commandMode": "prompt",
                        "prompt": "and c.rs", "origin": human,
                    },
                })
            ),
            prompt_record(
                peer,
                json!({ "kind": "peer", "from": "flume" }),
                "queued",
                "2026-12-28T10:06:00Z",
            ),
            prompt_record(
                "<task-notification><task-id>b1</task-id></task-notification>",
                json!({ "kind": "task-notification" }),
                "queued",
                "2026-12-28T10:07:00Z",
            ),
        ]
        .concat(),
    )
    .expect("the transcript");
    let at = |time: &str| rfc3339_read(time);
    let held = harness.seam.prompts(&folder, &who).expect("the prompts");
    let read: Vec<(PromptBy, Option<Seconds>, &str)> = held
        .iter()
        .take(3)
        .map(|prompt| (prompt.by, prompt.at, prompt.words.as_str()))
        .collect();
    assert_eq!(
        read,
        [
            (PromptBy::Keyboard, at("2026-12-28T10:00:00Z"), "Only a.rs."),
            (
                PromptBy::Keyboard,
                at("2026-12-28T10:01:00Z"),
                "Use these:\na.rs\nb.rs"
            ),
            (PromptBy::Keyboard, at("2026-12-28T10:02:00Z"), "and c.rs"),
        ]
    );
    assert_eq!(held.len(), 5);
    assert!(held[3..].iter().all(|prompt| prompt.by == PromptBy::Other));
    assert_eq!(held[1].key, digest(&as_received(pasted)));
    assert_eq!(
        harness.seam.prompt_key("Only  a.rs."),
        Some(held[0].key.clone())
    );
    // No word of a prompt is written out with it.
    assert!(!format!("{held:?}").contains("a.rs"), "{held:?}");

    // The posted line reads taken by its words, from when it was posted.
    let line = "The question: Which?\n\nThe answer: b.rs & c.rs";
    let since = at("2026-12-28T10:06:00Z").expect("a time");
    let took = |line: &str, since| harness.seam.took(&folder, &who, line, since);
    assert!(matches!(took(line, since), Received::Received { .. }));
    assert!(matches!(
        took(line, since + 1),
        Received::NotReceived { .. }
    ));
    assert!(matches!(
        took("The question: Which?\n\nThe answer: d.rs", since),
        Received::NotReceived { .. }
    ));
}

#[test]
fn a_session_posts_once_it_reported_an_inbox() {
    let harness = Harness::new();
    let who = identity("code");
    let folder = harness.folder();
    assert!(!harness.seam.posts(&folder, &who));
    let inbox = Inbox::open(&harness.inboxes.path("ib"));
    report(&harness.record(&who), &inbox.path);
    assert!(harness.seam.posts(&folder, &who));
}
