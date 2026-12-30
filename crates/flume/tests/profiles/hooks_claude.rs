//! The plugin's hooks run by the built binary, the end-to-end tests of
//! the hooks' seam: a place launched by flume's own binary under the
//! printed command, and each hook run as Claude Code 2.1.322 runs it,
//! `flume hook <event>` with the hook's input on standard input and the
//! agent's environment. SessionStart's and
//! UserPromptSubmit's acks are taken through the binary, and the Stop
//! hook asks flume host to settle the place and leaves no process, or
//! lets the stop through where no flume host answers. Each hook's logic
//! is tested in-process over the fakes in `hooks.rs`.

#[path = "../end_to_end/left_messages.rs"]
mod left_messages;

use super::agent_claude::fixture;
use crate::common::*;
use flume::profiles::place::git_worktree;
use flume::profiles::store::state_dir::StateDir;
use flume_seams::{PlaceId, Store};
use serde_json::{json, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

/// A host's scratch and a repository bound to `git-worktree` alone.
struct Host {
    /// Ends first, before its state is taken away: flume host, served
    /// through weir-resident's kit before the host's first command.
    flume_host: std::cell::RefCell<Option<flume_host::FlumeHost>>,
    /// Whether the host's service manager runs flume host, as it does
    /// until a test ends it.
    serves: std::cell::Cell<bool>,
    /// The watch's bound flume host is served with.
    every: std::cell::Cell<&'static str>,
    repository: Repository,
    user: PathBuf,
}

/// One agent the printed command started, as its environment names it.
struct Agent {
    place: String,
    identity: String,
    secret: String,
    stage: String,
    /// The place's own address, which the agent's commands act as
    /// (`FLUME_RECIPIENT`).
    recipient: String,
    /// The correlation id of what the agent proposes (`BOOM_CORRELATION`).
    correlation: String,
    /// The file of the start's record (`FLUME_RECORD`).
    record_file: String,
    plugin: PathBuf,
    transcript: PathBuf,
    /// The prompt the command carries, its last word.
    prompt: String,
    /// The `PATH` Claude Code hands its hooks: a scratch folder first whose
    /// `claude` is the program the hook runs under, this test's own.
    path: String,
}

/// What a command printed and its exit status.
struct Ran {
    out: String,
    /// What it said on its error stream.
    err: String,
    code: i32,
}

impl Ran {
    fn json(&self) -> Value {
        serde_json::from_str(self.out.trim())
            .unwrap_or_else(|error| panic!("JSON ({error}): {}", self.out))
    }
}

/// A kind of two code stages that does not land, and a conversation.
const KINDS: &str = r#"[kinds.fix]
version = 1
branch = "fix"
starts_unready = true
lands = false

[[kinds.fix.stages]]
name = "code"
prompt = "prompts/work.md"
deliverables = ["commits"]
agents = [{}]

[[kinds.fix.stages]]
name = "review"
prompt = "prompts/work.md"
deliverables = ["commits"]
agents = [{}]

[kinds.talk]
version = 1
branch = "talk"
starts_unready = true
lands = false

[[kinds.talk.stages]]
name = "chat"
prompt = "prompts/work.md"
policy = "manual"
agents = [{}]
"#;

impl Host {
    fn new(label: &str) -> Host {
        let repository = Repository::new(label);
        repository.write(
            ".config/flume.toml",
            "[profiles]\nplace = \"git-worktree\"\n",
        );
        repository.commit("the binding");
        let host = Host {
            flume_host: std::cell::RefCell::new(None),
            serves: std::cell::Cell::new(true),
            every: std::cell::Cell::new(flume_host::EVERY),
            repository,
            user: resident::user_scratch(),
        };
        for dir in [
            "state",
            "config/flume",
            "data",
            "home",
            "kinds/prompts",
            "bin",
        ] {
            std::fs::create_dir_all(host.path(dir)).expect("the host's directory");
        }
        // The hook's parent is this test's process, so the program the
        // start's record names, `claude`, is found as this test's own.
        std::os::unix::fs::symlink(
            std::env::current_exe().expect("this test's program"),
            host.path("bin/claude"),
        )
        .expect("the stand-in program");
        std::fs::write(
            host.path("kinds/prompts/work.md"),
            "Do the work of {{name}}. To stop short: {{needs}}\n",
        )
        .expect("the prompt");
        std::fs::write(host.path("kinds/kinds.toml"), KINDS).expect("the kinds");
        host
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.repository.scratch.path(relative)
    }

    /// flume's binary in the repository, `env` over nothing of the
    /// caller's flume, terminal or Claude Code session.
    fn command(&self, env: &[(&str, &str)]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_flume"));
        command.current_dir(&self.repository.dir);
        for (name, _) in std::env::vars() {
            if ["FLUME_", "HERDR_", "REX_", "CLAUDE"]
                .iter()
                .any(|prefix| name.starts_with(prefix))
            {
                command.env_remove(name);
            }
        }
        command
            .env("XDG_STATE_HOME", self.path("state"))
            .env("XDG_CONFIG_HOME", self.path("config"))
            .env("XDG_DATA_HOME", self.path("data"))
            .env("HOME", self.path("home"))
            .env(resident::USER_SCRATCH, &self.user)
            .envs(env.iter().copied());
        command
    }

    /// The host's flume host, served where none is served yet.
    fn flume_host(&self) {
        if self.serves.get() && self.flume_host.borrow().is_none() {
            let mut command = self.command(&[]);
            command.args(["host", "--every", self.every.get()]);
            *self.flume_host.borrow_mut() = Some(flume_host::FlumeHost::serve(
                command,
                self.user.clone(),
                weir_resident::kit::LIMIT,
            ));
        }
    }

    /// flume host's process held still from now until the hold is dropped.
    fn hold_flume_host(&self) -> Held {
        let pid = self
            .flume_host
            .borrow()
            .as_ref()
            .expect("the host's flume host")
            .pid();
        Held::hold(pid)
    }

    /// The host's flume host ended, as where the host's service manager
    /// stops it.
    fn end_flume_host(&self) {
        self.serves.set(false);
        self.flume_host
            .borrow_mut()
            .take()
            .expect("the host's flume host");
    }

    /// flume's binary in the repository, `env` over nothing of the
    /// caller's flume, terminal or Claude Code session, `input` on its
    /// standard input.
    fn flume(&self, words: &[&str], env: &[(&str, &str)], input: &str) -> Ran {
        self.flume_host();
        let mut command = self.command(env);
        command
            .args(words)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = command.spawn().expect("flume runs");
        child
            .stdin
            .take()
            .expect("its input")
            .write_all(input.as_bytes())
            .expect("the input written");
        let output = child.wait_with_output().expect("flume ends");
        Ran {
            out: String::from_utf8_lossy(&output.stdout).into_owned(),
            err: String::from_utf8_lossy(&output.stderr).into_owned(),
            code: output.status.code().unwrap_or(-1),
        }
    }

    /// Launches `<kind>--one` and gives its agent, as the printed command
    /// names it.
    fn launch(&self, kind: &str) -> Agent {
        self.launch_with(kind, &[])
    }

    /// Launches `<kind>--one` with `more` words of the launch's own, and
    /// gives its agent.
    fn launch_with(&self, kind: &str, more: &[&str]) -> Agent {
        let kinds = self.path("kinds/kinds.toml");
        let kinds = kinds.to_string_lossy();
        let mut words = vec![
            "launch",
            "--kind",
            kind,
            "--name",
            "one",
            "--brief",
            "fix the parser",
            "--kinds",
            &kinds,
            "--recipient",
            "caller",
            "--json",
        ];
        words.extend(more);
        let ran = self.flume(&words, &[], "");
        assert_eq!(ran.code, 0, "the launch: {}", ran.out);
        let place = git_worktree::location(
            &self.repository.name(),
            &format!("{kind}--one"),
            Some(&self.path("data/flume")),
        )
        .expect("the place's location");
        self.agent(&place)
    }

    /// The place's current agent, from the command status prints.
    fn agent(&self, place: &str) -> Agent {
        let status = self.status(place);
        let agent = &status["places"][0]["agent"];
        let printed = agent["printed"].as_str().expect("a printed command");
        // The command's environment is in the file the line names, never
        // in the line.
        let env = printed
            .split(' ')
            .map(|word| word.trim_matches('\''))
            .find(|word| word.ends_with(".env"))
            .map(|file| std::fs::read_to_string(file).expect("the command's environment"))
            .unwrap_or_else(|| panic!("no environment file in {printed}"));
        let word = |name: &str| {
            env.lines()
                .find_map(|line| line.strip_prefix(&format!("{name}=")))
                .map(|value| value.trim_matches('\'').to_string())
                .unwrap_or_else(|| panic!("{name} in {env}"))
        };
        let plugin = printed
            .split(' ')
            .skip_while(|word| *word != "--plugin-dir")
            .nth(1)
            .expect("the plugin's directory")
            .trim_matches('\'')
            .to_string();
        let prompt = printed
            .rsplit_once(" '")
            .map(|(_, quoted)| quoted.trim_end_matches('\'').replace("'\\''", "'"))
            .expect("the prompt, quoted");
        let identity = word("FLUME_AGENT");
        let stage = word("FLUME_STAGE");
        let transcript = self.path(&format!("sessions/{stage}.jsonl"));
        std::fs::create_dir_all(transcript.parent().expect("a folder")).expect("sessions");
        std::fs::write(&transcript, fixture("session.jsonl")).expect("the transcript");
        Agent {
            place: word("FLUME_PLACE"),
            identity,
            secret: word("FLUME_SECRET"),
            stage,
            recipient: word("FLUME_RECIPIENT"),
            correlation: word("BOOM_CORRELATION"),
            record_file: word("FLUME_RECORD"),
            plugin: PathBuf::from(plugin),
            transcript,
            prompt,
            path: format!(
                "{}:{}",
                self.path("bin").display(),
                std::env::var("PATH").unwrap_or_default()
            ),
        }
    }

    fn status(&self, place: &str) -> Value {
        let ran = self.flume(&["status", place, "--json"], &[], "");
        assert_eq!(ran.code, 0, "status: {}", ran.out);
        ran.json()["status"].clone()
    }

    /// The place's agent as status gives it.
    fn agent_status(&self, place: &str) -> Value {
        self.status(place)["places"][0]["agent"].clone()
    }

    /// The hook for `event` run as Claude Code runs it in `agent`'s
    /// session, with `input` over the fields every hook's input carries.
    fn hook(&self, agent: &Agent, event: &str, input: Value) -> Ran {
        self.hook_in(agent, event, input, &agent.env())
    }

    fn hook_in(
        &self,
        agent: &Agent,
        event: &str,
        mut input: Value,
        env: &[(String, String)],
    ) -> Ran {
        let common = json!({
            "session_id": "4e3c05c8-51c4-4449-8577-4f7038e394bf",
            "transcript_path": agent.transcript,
            "cwd": agent.place,
            "hook_event_name": event_name(event),
        });
        for (key, value) in common.as_object().expect("an object") {
            input
                .as_object_mut()
                .expect("an object")
                .entry(key)
                .or_insert(value.clone());
        }
        let env: Vec<(&str, &str)> = env
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect();
        let ran = self.flume(&["hook", event], &env, &input.to_string());
        assert_eq!(ran.code, 0, "the hook {event} exits 0: {}", ran.out);
        ran
    }

    /// The hook for `event` run as [`Host::hook`] runs it, with one more
    /// descriptor, 3, the write end of a pipe that each process the hook
    /// starts inherits; and whether a process still held that end when the
    /// hook ended, which is a process that the hook left running
    /// (nothing-detached). It reads the pipe once, after the hook ended,
    /// and waits for nothing.
    fn hook_leaving(&self, agent: &Agent, event: &str, input: Value) -> (Ran, bool) {
        use command_fds::{CommandFdExt as _, FdMapping};
        let (reader, writer) = std::io::pipe().expect("the pipe");
        let mut command = self.command(&[]);
        command
            .envs(agent.env())
            .args(["hook", event])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .fd_mappings(vec![FdMapping {
                parent_fd: writer.into(),
                child_fd: 3,
            }])
            .expect("descriptor 3 given to the hook");
        let mut input = input;
        let common = json!({
            "session_id": "4e3c05c8-51c4-4449-8577-4f7038e394bf",
            "transcript_path": agent.transcript,
            "cwd": agent.place,
            "hook_event_name": event_name(event),
        });
        for (key, value) in common.as_object().expect("an object") {
            input
                .as_object_mut()
                .expect("an object")
                .entry(key)
                .or_insert(value.clone());
        }
        let mut child = command.spawn().expect("flume runs");
        // The write end is the child's alone once it started.
        drop(command);
        child
            .stdin
            .take()
            .expect("its input")
            .write_all(input.to_string().as_bytes())
            .expect("the input written");
        let output = child.wait_with_output().expect("flume ends");
        let mut reader = reader;
        nix::fcntl::fcntl(
            &reader,
            nix::fcntl::FcntlArg::F_SETFL(nix::fcntl::OFlag::O_NONBLOCK),
        )
        .expect("the pipe's read end made non-blocking");
        let left = match std::io::Read::read(&mut reader, &mut [0u8; 1]) {
            Ok(0) => false,
            Ok(_) => true,
            Err(error) => error.kind() == std::io::ErrorKind::WouldBlock,
        };
        let ran = Ran {
            out: String::from_utf8_lossy(&output.stdout).into_owned(),
            err: String::from_utf8_lossy(&output.stderr).into_owned(),
            code: output.status.code().unwrap_or(-1),
        };
        assert_eq!(ran.code, 0, "the hook {event} exits 0: {}", ran.out);
        (ran, left)
    }

    /// The start under `agent` run as its printed line runs it, under
    /// `flume ack leased`: its lease written renewed, as the holder writes
    /// it before its command starts, so its watch hears it living
    /// (an-agent-lives-until-its-machine-sends-its-exit).
    fn hold_lease(&self, agent: &Agent) {
        super::hooks::hold_lease(&self.lease(agent));
    }

    /// The start's command ended with 0 where its session ends, as
    /// `flume ack leased` writes its lease ended at its command's exit, so
    /// the watch flume host keeps on it hears it exited and wakes flume
    /// host.
    fn end_lease(&self, agent: &Agent) {
        super::hooks::end_lease(&self.lease(agent));
    }

    /// Where `flume ack leased` keeps the start's lease.
    fn lease(&self, agent: &Agent) -> PathBuf {
        super::hooks::lease_of(
            &self.path("state/flume"),
            crate::common::held::stores_of(&self.path("state"), &self.user),
            &agent.place,
            &agent.identity,
        )
    }
}

/// Every file under `dir` and its text.
fn files_under(dir: PathBuf) -> Vec<(PathBuf, Vec<u8>)> {
    let mut found = vec![];
    let mut todo = vec![dir];
    while let Some(dir) = todo.pop() {
        for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                todo.push(path);
            } else {
                let text = std::fs::read(&path).unwrap_or_default();
                found.push((path, text));
            }
        }
    }
    found.sort();
    found
}

impl Agent {
    /// The environment Claude Code gives the agent's hooks: the four
    /// FLUME_* words, the plugin's root, its `PATH`, `FLUME_RECORD`,
    /// `FLUME_RECIPIENT` and `BOOM_CORRELATION`.
    fn env(&self) -> Vec<(String, String)> {
        vec![
            ("FLUME_AGENT".into(), self.identity.clone()),
            ("FLUME_SECRET".into(), self.secret.clone()),
            ("FLUME_PLACE".into(), self.place.clone()),
            ("FLUME_STAGE".into(), self.stage.clone()),
            (
                "CLAUDE_PLUGIN_ROOT".into(),
                self.plugin.to_string_lossy().into_owned(),
            ),
            ("PATH".into(), self.path.clone()),
            ("FLUME_RECORD".into(), self.record_file.clone()),
            ("FLUME_RECIPIENT".into(), self.recipient.clone()),
            ("BOOM_CORRELATION".into(), self.correlation.clone()),
        ]
    }
}

/// flume host's process stopped by a SIGSTOP: its socket stays open and
/// answers nothing. The drop lets it go on, so its stop at the test's end
/// still ends it clean, also where the test panics.
struct Held {
    pid: libc::pid_t,
}

impl Held {
    fn hold(pid: u32) -> Held {
        let pid = libc::pid_t::try_from(pid).expect("a process id");
        // SAFETY: kill sends a signal to the flume host this test serves
        // and touches no memory.
        let sent = unsafe { libc::kill(pid, libc::SIGSTOP) };
        assert_eq!(sent, 0, "flume host was not stopped");
        Held { pid }
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        // SAFETY: as in `hold`.
        unsafe { libc::kill(self.pid, libc::SIGCONT) };
    }
}

/// The time Claude Code gives a hook, as `plugins/claude/hooks/hooks.json`
/// sets it.
const HOOKS_TIME: Duration = Duration::from_secs(20);

/// The watch's bound of a flume host whose own look moves a start.
const LOOKS_EVERY: &str = "1s";

/// The event Claude Code names for the word `flume hook` takes.
fn event_name(word: &str) -> &'static str {
    flume::profiles::agent::claude::hook::EVENTS
        .iter()
        .find(|(given, _)| *given == word)
        .map(|(_, name)| *name)
        .unwrap_or("Unknown")
}

/// The hook's answer as Claude Code reads it.
fn decision(ran: &Ran) -> Option<Value> {
    (!ran.out.trim().is_empty()).then(|| ran.json())
}

/// Commits in the place, as its stage's agent would.
fn commit_in(place: &str, file: &str) {
    std::fs::write(Path::new(place).join(file), file).expect("the work");
    git(Path::new(place), &["add", file]);
    git(
        Path::new(place),
        &[
            "-c",
            "core.hooksPath=/dev/null",
            "commit",
            "--quiet",
            "-m",
            file,
        ],
    );
}

/// The place's status once `holds` holds, read again each quarter of a
/// second for at most `within`. Panics with the last status read where
/// `within` passes first, so a status that never holds fails the test in
/// seconds.
fn until_it_holds(
    host: &Host,
    place: &str,
    within: Duration,
    holds: impl Fn(&Value) -> bool,
) -> Value {
    let until = std::time::Instant::now() + within;
    loop {
        let status = host.status(place);
        if holds(&status) {
            return status;
        }
        assert!(
            std::time::Instant::now() < until,
            "the status did not hold within {within:?}: {status}"
        );
        std::thread::sleep(Duration::from_millis(250));
    }
}

#[test]
fn the_started_and_received_acks() {
    // SessionStart's ack makes the start started; UserPromptSubmit's acks
    // the submitted prompt by its digest; both clear the asking mark
    // (flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it).
    let host = Host::new("acks");
    let agent = host.launch("fix");
    assert_eq!(host.agent_status(&agent.place)["started"], "no");

    let ran = host.hook(&agent, "session-start", json!({ "source": "startup" }));
    assert_eq!(decision(&ran), None);
    let status = host.agent_status(&agent.place);
    assert_eq!(status["started"], "yes", "{status}");
    assert_eq!(status["notes"], json!([]), "{status}");

    host.hook(
        &agent,
        "pre-tool-use",
        json!({ "tool_name": "AskUserQuestion", "tool_input": {}, "tool_use_id": "toolu_q" }),
    );
    assert_eq!(host.agent_status(&agent.place)["asking"], "yes");
    host.hook(
        &agent,
        "user-prompt-submit",
        json!({ "prompt": "go on  with\nthe parser" }),
    );
    assert_eq!(host.agent_status(&agent.place)["asking"], "no");
    let record = flume::profiles::agent::claude::record::Record::named(
        &host
            .path("state/flume/places")
            .join(agent.place.trim_start_matches('/').replace('/', "%"))
            .to_string_lossy(),
        &agent.identity,
    );
    let wanted = flume::profiles::agent::claude::digest("go on with the parser");
    assert_eq!(record.received(&wanted), Some(true), "the prompt's digest");

    // An ack without the start's secret is refused, and writes nothing. An ack
    // that is taken leaves a message in the place's own folder, which flume
    // host moves into the start's record. flume host writes files of its own
    // meanwhile, so these two alone are read, the message first.
    let messages = || -> Vec<PathBuf> {
        let folder = StateDir::at(host.path("state/flume")).folder(&PlaceId::new(&agent.place));
        let left = files_under(Path::new(&folder).join(flume::messages::MESSAGES));
        left.into_iter().map(|(path, _)| path).collect()
    };
    let mut wrong = agent.env();
    wrong[1].1 = "not-the-secret".into();
    let before = messages();
    host.hook_in(
        &agent,
        "user-prompt-submit",
        json!({ "prompt": "x" }),
        &wrong,
    );
    let mut left = messages();
    left.retain(|path| !before.contains(path));
    assert_eq!(left, Vec::<PathBuf>::new(), "the messages of a refused ack");
    let refused = flume::profiles::agent::claude::digest("x");
    assert_eq!(
        record.received(&refused),
        Some(false),
        "an ack without the secret was taken"
    );
    let refused = host.flume(&["ack", "received", "--digest", "abc"], &[], "");
    assert_eq!(refused.code, 1, "{}", refused.out);
}

#[test]
fn the_stop_asks_flume_host_and_leaves_no_process() {
    // The Stop hook lets an agent with its deliverable made stop. It asks
    // flume host to settle the place and starts no process: when the hook
    // ends, no process that it started runs (nothing-detached;
    // a-session-in-a-herdr-pane-is-herdrs-child-and-flume-owns-its-place).
    // Once its session ended, and the lease its printed line holds with
    // it, flume host hears the exit and settles the place, and the next
    // stage starts with no settle of the test's
    // (an-agent-lives-until-its-machine-sends-its-exit).
    let host = Host::new("stop-host");
    let agent = host.launch("fix");
    host.hold_lease(&agent);
    host.hook(&agent, "session-start", json!({ "source": "startup" }));
    host.hook(
        &agent,
        "user-prompt-submit",
        json!({ "prompt": agent.prompt }),
    );
    commit_in(&agent.place, "parser.rs");
    let (ran, left) = host.hook_leaving(&agent, "stop", json!({ "stop_hook_active": false }));
    assert_eq!(decision(&ran), None, "a stop with the deliverable made");
    assert!(!left, "the Stop hook left a process running");
    host.hook(
        &agent,
        "session-end",
        json!({ "reason": "prompt_input_exit" }),
    );
    host.end_lease(&agent);
    let status = until_it_holds(&host, &agent.place, Duration::from_secs(30), |status| {
        status["places"][0]["current"] == "review"
    });
    assert_eq!(
        status["places"][0]["stages"][0]["state"], "delivered",
        "{status}"
    );
}

#[test]
fn with_no_flume_host_the_stop_leaves_no_process() {
    // Where nothing answers on flume host's socket, the Stop hook lets the
    // stop through, acts on nothing, says the refusal once on its error
    // stream and exits 0, and starts no process (nothing-detached;
    // each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up).
    let host = Host::new("stop-no-host");
    let agent = host.launch("fix");
    host.hook(&agent, "session-start", json!({ "source": "startup" }));
    host.hook(
        &agent,
        "user-prompt-submit",
        json!({ "prompt": agent.prompt }),
    );
    commit_in(&agent.place, "parser.rs");
    host.end_flume_host();
    // No store of this host syncs, so each lies in the data folder
    // (a-history-that-only-its-host-holds-lives-in-the-data-folder).
    let stores = || -> Vec<(PathBuf, Vec<u8>)> { files_under(host.path("data/flume/stores")) };
    let before = stores();
    assert!(!before.is_empty(), "no store lies in the data folder");
    let (ran, left) = host.hook_leaving(&agent, "stop", json!({ "stop_hook_active": false }));
    assert_eq!(ran.code, 0, "{}", ran.err);
    assert_eq!(decision(&ran), None, "the stop let through");
    assert!(!left, "the Stop hook left a process running");
    let said: Vec<&str> = ran.err.lines().collect();
    assert!(
        said.len() == 1 && said[0].contains(".sock") && said[0].contains("service manager"),
        "the refusal said once: {}",
        ran.err
    );
    assert!(stores() == before, "the hook wrote a store");
}

/// The record in the place's own folder that the hooks of `agent` write.
fn record_of(host: &Host, agent: &Agent) -> flume::profiles::agent::claude::record::Record {
    let store = StateDir::at(host.path("state/flume"));
    flume::profiles::agent::claude::record::Record::named(
        &store.folder(&PlaceId::new(&agent.place)),
        &agent.identity,
    )
}

/// What a hook says where flume host's socket takes its connection and
/// answers nothing: what did not come, and the bound of its wait.
const SILENT: &str = "flume host did not give its hello within 5s";

/// What a hook says where no flume host answers: the socket that it tried.
const AWAY: &str = ".sock";

/// The hook for `event` run as [`Host::hook`] runs it, which ends within
/// the time Claude Code gives it, and says once on its error stream that
/// flume host did not answer, in the words `why`.
fn hook_in_time(host: &Host, agent: &Agent, event: &str, input: Value, why: &str) -> Ran {
    let began = std::time::Instant::now();
    let ran = host.hook(agent, event, input);
    let took = began.elapsed();
    assert!(took < HOOKS_TIME, "the hook {event} ended after {took:?}");
    assert!(
        ran.err.lines().count() == 1 && ran.err.contains(why),
        "the hook {event}'s error stream: {}",
        ran.err
    );
    ran
}

/// What the hooks of `agent` left that flume host did not take in, by the
/// word of each.
fn left_words(host: &Host, agent: &Agent) -> Vec<Value> {
    let store = StateDir::at(host.path("state/flume"));
    flume::messages::left_by(&store.folder(&PlaceId::new(&agent.place)), &agent.identity)
}

#[test]
fn a_start_goes_on_by_itself_after_flume_host_was_silent() {
    // flume host answers nothing for longer than Claude Code gives a hook.
    // Both acks are left meanwhile, and once flume host runs again its
    // own look moves the start on, with no act asked of it
    // (flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it,
    // flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    let host = Host::new("silent-host");
    host.every.set(LOOKS_EVERY);
    let agent = host.launch("fix");
    host.hold_lease(&agent);
    let held = host.hold_flume_host();
    let began = std::time::Instant::now();
    hook_in_time(
        &host,
        &agent,
        "session-start",
        json!({ "source": "startup" }),
        SILENT,
    );
    let ran = hook_in_time(
        &host,
        &agent,
        "user-prompt-submit",
        json!({ "prompt": agent.prompt }),
        SILENT,
    );
    assert_eq!(decision(&ran), None, "the first prompt let through");
    let left = left_words(&host, &agent);
    assert!(
        left.len() == 2 && left[0]["word"] == "started" && left[1]["word"] == "received",
        "{left:?}"
    );
    let silent = HOOKS_TIME + Duration::from_secs(1);
    std::thread::sleep(silent.saturating_sub(began.elapsed()));
    drop(held);
    until_it_holds(&host, &agent.place, Duration::from_secs(30), |status| {
        status["places"][0]["stages"][0]["state"] == "begun"
    });
}

#[test]
fn a_start_goes_on_by_itself_after_flume_host_was_away() {
    // The SessionStart hook runs while no flume host answers. Its ack is
    // left, and a flume host served later over the same state takes it in
    // at its start, once
    // (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    let host = Host::new("away-host");
    host.every.set(LOOKS_EVERY);
    let agent = host.launch("fix");
    host.hold_lease(&agent);
    host.end_flume_host();
    hook_in_time(
        &host,
        &agent,
        "session-start",
        json!({ "source": "startup" }),
        AWAY,
    );
    assert_eq!(left_words(&host, &agent).len(), 1, "no started ack");
    host.serves.set(true);
    let status = until_it_holds(&host, &agent.place, Duration::from_secs(30), |status| {
        status["places"][0]["stages"][0]["state"] != "starting"
    });
    assert_eq!(
        status["places"][0]["stages"][0]["state"], "started",
        "{status}"
    );
    assert!(left_words(&host, &agent).is_empty(), "a message stands");
    assert!(
        record_of(&host, &agent).started().is_some(),
        "no started ack"
    );
}

#[test]
fn a_hook_leaves_its_message_with_no_flume_host() {
    // The command-line spec's "Each message with no flume host" and "Another
    // start's file", and the place-decisions spec's messages taken in at
    // flume host's start: each hook with something to say, and the wrapper
    // of a command's run, leaves one message that the host's user alone
    // reads, the hooks exiting 0 and the wrapper with its command's exit.
    use std::os::unix::fs::PermissionsExt;
    let host = Host::new("messages-no-host");
    let agent = host.launch("fix");
    host.hold_lease(&agent);
    host.end_flume_host();
    let messages =
        PathBuf::from(StateDir::at(host.path("state/flume")).folder(&PlaceId::new(&agent.place)))
            .join(flume::messages::MESSAGES);
    let standing = || -> Vec<PathBuf> {
        std::fs::read_dir(&messages)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .collect()
    };
    let env = agent.env();
    let env: Vec<(&str, &str)> = env
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect();
    let ask = json!({ "tool_name": "AskUserQuestion", "tool_input": {}, "tool_use_id": "toolu_q" });
    let said = [
        ("session-start", json!({ "source": "startup" })),
        ("user-prompt-submit", json!({ "prompt": agent.prompt })),
        ("pre-tool-use", ask.clone()),
        ("post-tool-use", ask),
        ("stop-failure", json!({ "error": "rate_limit" })),
        ("session-end", json!({ "reason": "other" })),
    ];
    for (n, (event, input)) in said.into_iter().enumerate() {
        let ran = host.hook(&agent, event, input);
        assert_eq!(ran.code, 0, "{event}: {}", ran.err);
        assert!(ran.err.contains(".sock"), "{event}: {}", ran.err);
        assert_eq!(standing().len(), n + 1, "the messages after {event}");
    }
    let report = json!({ "rateLimits": [{ "kind": "five_hour", "percentUsed": 7 }] });
    let ran = host.flume(&["hook", "usage"], &env, &report.to_string());
    assert_eq!((ran.code, standing().len()), (0, 7), "{}", ran.err);
    let ran = host.flume(&["ack", "exited", "3"], &env, "");
    assert_eq!((ran.code, standing().len()), (3, 8), "{}", ran.err);
    for path in standing() {
        let mode = std::fs::metadata(&path).expect("a message").permissions();
        assert_eq!(mode.mode() & 0o777, 0o600, "{}", path.display());
        let text = std::fs::read_to_string(&path).expect("its text");
        assert!(!text.contains(&agent.secret), "{text}");
    }
    let mut wrong = agent.env();
    wrong[1].1 = "not-the-secret".into();
    let start = json!({ "source": "startup" });
    let ran = host.hook_in(&agent, "session-start", start, &wrong);
    assert_eq!((ran.code, standing().len()), (0, 8), "{}", ran.err);

    let damaged = messages.join("notes.txt");
    std::fs::write(&damaged, "no message").expect("a file that is no message");
    host.serves.set(true);
    host.status(&agent.place);
    assert_eq!(standing(), [damaged], "what stands once flume host serves");
    let record = record_of(&host, &agent);
    assert!(record.started().is_some() && record.received_any());
    assert!(record.asking().is_none(), "the answered call reads asked");
    assert_eq!(
        record.failure().map(|failed| failed.error),
        Some("rate_limit".into())
    );
}

#[test]
fn a_prompt_in_another_mode_is_blocked_while_flume_host_is_silent() {
    // The hook asks a silent flume host for the settle for a bound of its
    // own, so its block of the prompt reaches Claude Code in time
    // (each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up).
    // The person's own settings hold their consent to the mode, without which
    // a start in it is refused
    // (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
    let host = Host::new("silent-mode");
    std::fs::create_dir_all(host.path("home/.claude")).expect("the person's Claude Code folder");
    std::fs::write(
        host.path("home/.claude/settings.json"),
        json!({ "skipDangerousModePermissionPrompt": true }).to_string(),
    )
    .expect("the person's settings");
    let agent = host.launch_with("fix", &["--agent", "mode=full"]);
    let _held = host.hold_flume_host();
    let ran = hook_in_time(
        &host,
        &agent,
        "user-prompt-submit",
        json!({ "prompt": agent.prompt, "permission_mode": "default" }),
        SILENT,
    );
    let blocked = decision(&ran).expect("the prompt blocked");
    assert_eq!(blocked["decision"], "block", "{blocked}");
    let reason = blocked["reason"].as_str().unwrap_or_default();
    assert!(
        reason.contains("`manual`") && reason.contains("`bypassPermissions`"),
        "{blocked}"
    );
    let left = left_words(&host, &agent);
    assert_eq!(left.len(), 1, "{left:?}");
    assert_eq!(left[0]["word"], "otherwise", "{left:?}");
    let mode = &left[0]["otherwise"]["mode"];
    assert_eq!(
        (&mode["asked"], &mode["began"]),
        (&json!("bypassPermissions"), &json!("manual")),
        "{left:?}"
    );
}

/// The plugin's own script passes over the built binary: each hook as
/// Claude Code runs it, on the inputs that Claude Code handed it.
#[test]
fn the_plugins_hooks_pass_their_script() {
    isolate();
    let script = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../plugins/claude/tests/hooks.sh"
    );
    let ran = Command::new("bash")
        .args([script, env!("CARGO_BIN_EXE_flume")])
        .output()
        .expect("the plugin's script runs");
    assert!(
        ran.status.success(),
        "{}{}",
        String::from_utf8_lossy(&ran.stdout),
        String::from_utf8_lossy(&ran.stderr)
    );
}
