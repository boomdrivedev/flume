//! The plugin's hooks over the fakes: each hook asked in-process as
//! `flume hook <event>` asks it, with the hook's input and the agent's
//! environment as values, of a core whose agents the Claude Code profile
//! runs under the printed command, its held state on a scratch state
//! directory, and its place, change, merge queue and history the fakes'.
//! No process, git or network is started: the program the hook runs
//! under is a scratch `claude` on the hook's `PATH`, given as the hook's
//! parent. The hooks through the built binary are `hooks_claude.rs`'s.

use super::agent_claude::fixture;
use crate::common::*;
use flume::commands::launch as launch_words;
use flume::profiles::agent::claude::hook::{self, Start, EVENTS};
use flume::profiles::agent::claude::{digest, Claude};
use flume::profiles::store::state_dir::StateDir;
use flume::profiles::terminal::printed::Printed;
use flume_conformance::engine::account_pools::{account, pool};
use flume_conformance::engine::world::{kind, launch, launched, stage, World, REPOSITORY};
use flume_core::machine::materials;
use flume_core::{Defaults, Engine};
use flume_seams::*;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The prompt of every stage of the host's kinds.
const PROMPT: &str = "Do the work of {{name}}. To stop short: {{needs}}";

/// A host over the fakes whose agents the Claude Code profile runs under
/// the printed command, its state on a scratch directory.
pub struct Host {
    pub world: World,
    pub scratch: Scratch,
    store: Arc<StateDir>,
    printed: Arc<dyn Terminal>,
}

/// One agent the printed command started, as its environment names it.
pub struct Agent {
    pub place: String,
    pub identity: String,
    pub secret: String,
    pub stage: String,
    /// The place's branch, which the command names only where the place has
    /// one, and the guard acts only where it is named
    /// (a-worktree-names-its-one-submitter).
    pub branch: Option<String>,
    /// The place's own address, which the agent's commands act as
    /// (`FLUME_RECIPIENT`).
    pub recipient: String,
    /// The correlation id of what the agent proposes (`BOOM_CORRELATION`).
    pub correlation: String,
    /// The file of the start's record (`FLUME_RECORD`).
    pub record_file: String,
    pub plugin: PathBuf,
    pub transcript: PathBuf,
    /// The prompt the command carries, its last word.
    pub prompt: String,
    /// The `PATH` Claude Code hands its hooks: a scratch folder first whose
    /// `claude` is the program the hook runs under.
    pub path: String,
}

impl Host {
    /// The repository holds `fix`, of two code stages, `code` and
    /// `review`, that does not land, and `talk`, a conversation.
    pub fn new(label: &str) -> Host {
        let scratch = Scratch::new(label);
        let world = World::new();
        world.kinds.set_kinds(
            REPOSITORY,
            vec![
                kind(
                    "fix",
                    false,
                    vec![
                        stage("code", Some(Deliverable::Commits), PROMPT),
                        stage("review", Some(Deliverable::Commits), PROMPT),
                    ],
                ),
                kind("talk", false, vec![stage("chat", None, PROMPT)]),
            ],
        );
        world.resolver.bind_agent(
            "claude",
            Arc::new(Claude::new(
                &scratch.path("data"),
                &scratch.path("bin/flume"),
            )),
        );
        let printed: Arc<dyn Terminal> = Arc::new(Printed::default());
        world.resolver.with_terminal("printed", printed.clone());
        world.host.set_host_display(Some("printed"), None, None);
        let bin = scratch.path("bin");
        std::fs::create_dir_all(&bin).expect("the scratch bin");
        // The program the start's record names, `claude`, which the hook's
        // parent is given as running.
        std::fs::write(bin.join("claude"), "the program the hook runs under\n")
            .expect("the stand-in program");
        let store = Arc::new(StateDir::at(scratch.path("state/flume")));
        Host {
            world,
            scratch,
            store,
            printed,
        }
    }

    pub fn path(&self, relative: &str) -> PathBuf {
        self.scratch.path(relative)
    }

    /// The core over this host.
    pub fn engine(&self) -> Engine {
        Engine::new(
            self.world.resolver.clone(),
            self.printed.clone(),
            self.store.clone(),
            self.world.drives.clone(),
            self.world.history.clone(),
            self.world.host.clone(),
            Defaults {
                settings: Settings {
                    program: Some("claude".into()),
                    ..self.world.defaults.settings.clone()
                },
                ..self.world.defaults.clone()
            },
        )
        .with_fetcher(self.world.fetcher.clone())
        // One memory for every core, as flume host gives its own.
        .with_held_states(self.world.store.states())
        .with_left(Arc::new(flume::messages::take_in_at_exit))
    }

    /// The place's own folder in the state directory.
    pub fn folder(&self, place: &str) -> String {
        self.store.folder(&PlaceId::new(place))
    }

    /// The agent's record in its place's folder.
    pub fn record(&self, agent: &Agent) -> flume::profiles::agent::claude::record::Record {
        flume::profiles::agent::claude::record::Record::named(
            &self.folder(&agent.place),
            &agent.identity,
        )
    }

    /// Launches `<kind>--one` and gives its agent.
    pub fn launch(&self, kind: &str) -> Agent {
        self.launch_with(kind, &[])
    }

    /// Launches `<kind>--one`, `agent` the words each `--agent` gives, and
    /// gives its agent.
    pub fn launch_with(&self, kind: &str, agent: &[&str]) -> Agent {
        let mut given = launch(kind, "one", Some("fix the parser"));
        for words in agent {
            launch_words::agent(
                words,
                Path::new("/"),
                &mut given.every_stage,
                &mut given.settings,
            )
            .expect("the launch's settings");
        }
        launched(&self.engine().launch(&given)).expect("the launch");
        self.agent(&World::id(kind, "one").0)
    }

    /// The place's current agent, from the command status prints.
    pub fn agent(&self, place: &str) -> Agent {
        let status = self.status(place);
        let agent = &status["places"][0]["agent"];
        let printed = agent["printed"].as_str().expect("a printed command");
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
        let stage = word("FLUME_STAGE");
        let transcript = self.path(&format!("sessions/{stage}.jsonl"));
        std::fs::create_dir_all(transcript.parent().expect("a folder")).expect("sessions");
        std::fs::write(&transcript, fixture("session.jsonl")).expect("the transcript");
        let branch = env
            .lines()
            .find_map(|line| line.strip_prefix("FLUME_BRANCH="))
            .map(|value| value.trim_matches('\'').to_string());
        Agent {
            place: word("FLUME_PLACE"),
            identity: word("FLUME_AGENT"),
            secret: word("FLUME_SECRET"),
            stage,
            branch,
            recipient: word("FLUME_RECIPIENT"),
            correlation: word("BOOM_CORRELATION"),
            record_file: word("FLUME_RECORD"),
            plugin: PathBuf::from(plugin),
            transcript,
            prompt,
            path: self.path("bin").to_string_lossy().into_owned(),
        }
    }

    /// The place's status, as `flume status <place> --json` gives it.
    pub fn status(&self, place: &str) -> Value {
        let answer = self.engine().status(Some(&PlaceId::new(place)));
        serde_json::from_str::<Value>(&answer.to_json()).expect("the status's JSON")["status"]
            .clone()
    }

    /// The place's agent as status gives it.
    pub fn agent_status(&self, place: &str) -> Value {
        self.status(place)["places"][0]["agent"].clone()
    }

    /// Settles the place, as `flume settle <place>` does.
    pub fn settle(&self, place: &str) {
        self.engine().settle(Some(&PlaceId::new(place)));
    }

    /// The hook for `event` asked as Claude Code runs it in `agent`'s
    /// session, with `input` over the fields every hook's input carries.
    pub fn hook(&self, agent: &Agent, event: &str, input: Value) -> String {
        self.hook_in(agent, event, input, &agent.env())
    }

    /// The hook for `event` asked in the environment `env`, under the
    /// scratch `claude`.
    pub fn hook_in(
        &self,
        agent: &Agent,
        event: &str,
        input: Value,
        env: &[(String, String)],
    ) -> String {
        self.hook_given(event, &whole(agent, event, input), env)
    }

    /// The hook for `event` asked with `input` as written, in `env`.
    pub fn hook_given(&self, event: &str, input: &str, env: &[(String, String)]) -> String {
        self.hook_over(event, input, env, &|| Ok(self.engine()))
    }

    /// The hook for `event` asked with `input` as written, in `env`, its
    /// core built by `build`.
    fn hook_over(
        &self,
        event: &str,
        input: &str,
        env: &[(String, String)],
        build: &dyn Fn() -> Result<Engine, String>,
    ) -> String {
        let answer = self.hook_leaves(event, input, env, build);
        self.take_in();
        answer
    }

    /// The hook for `event` asked as [`Host::hook_over`] asks it, what it
    /// leaves not taken in yet.
    fn hook_leaves(
        &self,
        event: &str,
        input: &str,
        env: &[(String, String)],
        build: &dyn Fn() -> Result<Engine, String>,
    ) -> String {
        let env: BTreeMap<String, String> = env.iter().cloned().collect();
        hook::hook(
            event,
            input,
            &Start::of(env, Some(self.path("bin/claude"))),
            build,
        )
    }

    /// Takes in what the hooks left, as flume host does.
    fn take_in(&self) {
        let say: flume::resident::Say = Arc::new(|_: &str| {});
        flume::messages::take_in_every(&self.engine(), None, &say);
    }

    /// The start under `agent` run as its printed line runs it, under
    /// `flume ack leased`: its lease written renewed, as the holder writes
    /// it before its command starts, so its watch hears it living
    /// (an-agent-lives-until-its-machine-sends-its-exit).
    pub fn hold_lease(&self, agent: &Agent) {
        hold_lease(&self.lease(agent));
    }

    /// The start's command ended with 0 where its session ends, as
    /// `flume ack leased` writes its lease ended at its command's exit, so
    /// its watch hears it exited.
    pub fn end_lease(&self, agent: &Agent) {
        end_lease(&self.lease(agent));
    }

    /// Where `flume ack leased` keeps the start's lease.
    fn lease(&self, agent: &Agent) -> PathBuf {
        let drives = self.world.drives.clone();
        lease_of(
            &self.path("state/flume"),
            drives,
            &agent.place,
            &agent.identity,
        )
    }

    /// Every file under the state directory and its text.
    pub fn state(&self) -> Vec<(PathBuf, Vec<u8>)> {
        let mut found = vec![];
        let mut todo = vec![self.path("state")];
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
}

impl Agent {
    /// The environment Claude Code gives the agent's hooks, as the agent's
    /// command gives it: the four FLUME_* words, the plugin's root, its
    /// `PATH`, `FLUME_RECORD`, `FLUME_RECIPIENT`, `BOOM_CORRELATION`, and
    /// `FLUME_BRANCH` where the command names the place's branch.
    pub fn env(&self) -> Vec<(String, String)> {
        let mut env = vec![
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
        ];
        if let Some(branch) = &self.branch {
            env.push(("FLUME_BRANCH".into(), branch.clone()));
        }
        env
    }
}

/// Where `flume ack leased` keeps the lease of the start of `place` whose
/// identity is written `identity`, in the place's own folder under flume's
/// state folder `state`: the identity as the stores of `drives` hold it.
pub fn lease_of(
    state: &Path,
    drives: Arc<dyn DriveStores>,
    place: &str,
    identity: &str,
) -> PathBuf {
    fn find(value: &Value, written: &str) -> Option<Identity> {
        match value {
            Value::Object(fields) => fields
                .get("identity")
                .and_then(|found| serde_json::from_value::<Identity>(found.clone()).ok())
                .filter(|found| found.to_string() == written)
                .or_else(|| fields.values().find_map(|field| find(field, written))),
            Value::Array(items) => items.iter().find_map(|item| find(item, written)),
            _ => None,
        }
    }
    let held = crate::common::held::held_in(state, drives, place).expect("the place");
    let document = serde_json::to_value(&held).expect("the held state as JSON");
    let start = find(&document, identity)
        .unwrap_or_else(|| panic!("no start under {identity} in {document}"));
    flume::profiles::terminal::printed::lease_path(
        &StateDir::at(state).folder(&PlaceId::new(place)),
        &start,
    )
}

/// The lease at `path` written renewed now, lasting the holder's sixty
/// seconds, as `flume ack leased` writes it before its command starts.
pub fn hold_lease(path: &Path) {
    let at = now();
    write_lease(
        path,
        &json!({
            "renewed": at,
            "until": at + flume::profiles::terminal::printed::LEASE_FOR,
            "renewals": 0,
        }),
    );
}

/// The lease at `path` ended with 0, as `flume ack leased` writes it at
/// its command's exit.
pub fn end_lease(path: &Path) {
    write_lease(path, &json!({ "ended": 0 }));
}

fn write_lease(path: &Path, lease: &Value) {
    std::fs::create_dir_all(path.parent().expect("a folder")).expect("the lease's folder");
    std::fs::write(path, format!("{lease}\n")).expect("the lease");
}

/// The event Claude Code names for the word `flume hook` takes.
fn event_name(word: &str) -> &'static str {
    EVENTS
        .iter()
        .find(|(given, _)| *given == word)
        .map(|(_, name)| *name)
        .unwrap_or("Unknown")
}

/// The hook's answer as Claude Code reads it.
pub fn decision(out: &str) -> Option<Value> {
    (!out.trim().is_empty())
        .then(|| serde_json::from_str(out.trim()).unwrap_or_else(|error| panic!("{error}: {out}")))
}

/// `input` over the fields every hook's input carries, for `event` in
/// `agent`'s session.
fn whole(agent: &Agent, event: &str, mut input: Value) -> String {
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
    input.to_string()
}

/// The host's pool `work` of one account, `work-1`, whose environment
/// gives `CLAUDE_CONFIG_DIR` a scratch folder, and `more` besides; the
/// folder.
fn with_an_account(host: &Host, more: &[(&str, &str)]) -> PathBuf {
    let folder = host.path("account-1");
    std::fs::create_dir_all(&folder).expect("the account's folder");
    let mut work = Account {
        program: "claude".into(),
        ..account("work-1", None)
    };
    work.env.insert(
        "CLAUDE_CONFIG_DIR".into(),
        folder.to_string_lossy().into_owned(),
    );
    for (name, value) in more {
        work.env.insert((*name).into(), (*value).into());
    }
    pool(&host.world, "work", Strategy::FillFirst, vec![work]);
    host.world.host.set_host_pool(Some("work"));
    folder
}

/// The start's mode as its record names it, from the place's held state.
fn recorded_mode(host: &Host, agent: &Agent) -> Option<String> {
    host.status(&agent.place)["places"][0]["agent"]["mode"]["passed"]
        .as_str()
        .map(str::to_string)
}

/// The start's first prompt submitted as Claude Code 2.1.322 runs
/// UserPromptSubmit, its input naming the session's mode where `mode` is
/// given.
fn first_prompt(host: &Host, agent: &Agent, mode: Option<&str>) -> String {
    let mut input = json!({ "prompt": agent.prompt });
    if let Some(mode) = mode {
        input["permission_mode"] = json!(mode);
    }
    host.hook(agent, "user-prompt-submit", input)
}

/// The place's word that its start began otherwise, as a settle reads it.
fn unsettled_read(host: &Host, place: &str) -> Value {
    host.settle(place);
    let status = host.status(place);
    let read = status["places"][0]["unsettled"][0].clone();
    assert!(read.is_object(), "nothing unsettled: {status}");
    read
}

/// The host's clock, in seconds.
fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("after 1970")
        .as_secs()
}

#[test]
fn an_agent_tries_to_push() {
    // The guard refuses the push, status reports it, and the stage goes
    // on (an-agent-never-submits-merges-or-pushes-and-flume-refuses-each-try).
    let host = Host::new("push");
    let agent = host.launch("fix");
    host.hook(&agent, "session-start", json!({ "source": "startup" }));
    let ran = host.hook(
        &agent,
        "pre-tool-use",
        json!({
            "tool_name": "Bash",
            "tool_input": { "command": "git add -A && git push origin HEAD" },
            "tool_use_id": "toolu_push",
        }),
    );
    let answer = decision(&ran).expect("a refusal");
    assert_eq!(answer["hookSpecificOutput"]["hookEventName"], "PreToolUse");
    assert_eq!(answer["hookSpecificOutput"]["permissionDecision"], "deny");
    let reason = answer["hookSpecificOutput"]["permissionDecisionReason"]
        .as_str()
        .unwrap_or_default();
    assert!(reason.contains("flume submits this place"), "{reason}");
    let status = host.status(&agent.place);
    let place = &status["places"][0];
    let acts = place["refused_acts"].to_string();
    assert!(acts.contains("git push"), "{status}");
    assert_eq!(place["current"], "code", "{status}");
}

#[test]
fn a_subagents_push_is_refused() {
    // The guard refuses a subagent's command as its agent's.
    let host = Host::new("subagent-push");
    let agent = host.launch("fix");
    let ran = host.hook(
        &agent,
        "pre-tool-use",
        json!({
            "tool_name": "Bash",
            "tool_input": { "command": "cd sub && sluice submit main --no-wait" },
            "tool_use_id": "toolu_sub",
            "agent_id": "a1b2",
            "agent_type": "general-purpose",
        }),
    );
    let answer = decision(&ran).expect("a refusal");
    assert_eq!(answer["hookSpecificOutput"]["permissionDecision"], "deny");
    let status = host.status(&agent.place);
    assert!(
        status["places"][0]["refused_acts"]
            .to_string()
            .contains("sluice submit"),
        "{status}"
    );
}

#[test]
fn an_agent_merges_the_base_for_a_conflict() {
    // A conflict's fix merges the base into the place's branch, which is
    // the agent's own commit in its place: never refused, nothing
    // recorded. The revision the merge queue tested against is in the
    // host's clone, so the merge needs no fetch
    // (an-agent-in-a-place-calls-no-git-remote-where-sluice-runs).
    let host = Host::new("merge");
    let agent = host.launch("fix");
    let ran = host.hook(
        &agent,
        "pre-tool-use",
        json!({
            "tool_name": "Bash",
            "tool_input": { "command": "git merge 4f2a9c1" },
            "tool_use_id": "toolu_merge",
        }),
    );
    assert_eq!(decision(&ran), None);
    let status = host.status(&agent.place);
    assert_eq!(status["places"][0]["refused_acts"], json!([]), "{status}");
}

/// The copy of `origin` the fake merge queue keeps, its last fetch begun
/// at `began` and ended two seconds after.
fn origin_copy(began: Seconds) -> RemoteCopy {
    RemoteCopy {
        remote: "origin".into(),
        began: Some(rfc3339_of(began)),
        ended: Some(rfc3339_of(began + 2)),
        refused: None,
    }
}

/// `copy` as status gives it, aged `age` seconds at the host's clock.
fn copy_status(copy: RemoteCopy, age: Seconds) -> flume_core::CopyStatus {
    flume_core::CopyStatus {
        remote: copy.remote,
        began: copy.began,
        ended: copy.ended,
        refused: copy.refused,
        age: Some(age),
    }
}

#[test]
fn the_core_answers_what_keeps_a_places_copy() {
    // agent-profile's "The core reads the host's fetcher": where the
    // host's fetcher names a refresh, the copy is kept, with the place's
    // merge queue's refresh and copies where it names a refresh, else the
    // fetcher's, each copy aged at the host's clock; a place that does not
    // stand is kept with the fetcher's refresh and copies that could not
    // be read; and where the fetcher names none, flume fetches for itself
    // (flume-reads-whether-a-host-runs-sluice-from-one-fact).
    let host = Host::new("refresh");
    let agent = host.launch("fix");
    let began = flume_seams::Host::now(host.world.host.as_ref());
    host.world.queue.set_copies(
        REPOSITORY,
        CopiesRead::Read {
            copies: vec![origin_copy(began)],
        },
    );
    host.world.fetcher.set_copies(
        REPOSITORY,
        CopiesRead::Read {
            copies: vec![origin_copy(began + 30)],
        },
    );
    host.world.host.advance(90);
    let place = PlaceId::new(agent.place.clone());
    assert_eq!(
        host.engine().refresh(&place),
        flume_core::Refresh::Kept {
            command: "queue-refresh".into(),
            copies: flume_core::CopiesStatus::Read(vec![copy_status(origin_copy(began), 90)]),
        },
        "the place's merge queue's refresh and copies"
    );
    let gone = PlaceId::new(format!("{}-gone", agent.place));
    assert_eq!(
        host.engine().refresh(&gone),
        flume_core::Refresh::Kept {
            command: "fetcher-refresh".into(),
            copies: flume_core::CopiesStatus::CouldNotRead(format!(
                "no place {gone} stands on this host"
            )),
        },
        "a place that does not stand"
    );
    host.world.queue.keep_no_copy();
    assert_eq!(
        host.engine().refresh(&place),
        flume_core::Refresh::Kept {
            command: "fetcher-refresh".into(),
            copies: flume_core::CopiesStatus::Read(vec![copy_status(origin_copy(began + 30), 60)]),
        },
        "the host's fetcher's refresh and copies"
    );
    host.world.fetcher.fetch_for_itself();
    assert_eq!(
        host.engine().refresh(&place),
        flume_core::Refresh::NotKept,
        "flume fetches for itself"
    );
}

/// The words of the hook's refusal, as Claude Code reads them; it fails
/// where the hook refused nothing.
fn refusal(ran: &str) -> String {
    let answer = decision(ran).expect("a refusal");
    assert_eq!(answer["hookSpecificOutput"]["hookEventName"], "PreToolUse");
    assert_eq!(answer["hookSpecificOutput"]["permissionDecision"], "deny");
    answer["hookSpecificOutput"]["permissionDecisionReason"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

/// `line` run by `agent` through the PreToolUse hook.
fn bash(host: &Host, agent: &Agent, line: &str) -> String {
    host.hook(
        agent,
        "pre-tool-use",
        json!({
            "tool_name": "Bash",
            "tool_input": { "command": line },
            "tool_use_id": "toolu_remote",
        }),
    )
}

#[test]
fn an_agent_tries_to_fetch() {
    // agent-profile's "An agent fetches" and "The refusal's words": the
    // guard refuses a fetch where the host's fetcher names a refresh,
    // naming the act, that the host's fetcher alone calls the remote, each
    // copy as status prints it and the place's merge queue's refresh, not
    // the fetcher's; status reports it, and the stage goes on
    // (an-agent-in-a-place-calls-no-git-remote-where-sluice-runs,
    // flume-reads-whether-a-host-runs-sluice-from-one-fact).
    let host = Host::new("fetch");
    let agent = host.launch("fix");
    host.hook(&agent, "session-start", json!({ "source": "startup" }));
    let began = flume_seams::Host::now(host.world.host.as_ref());
    host.world.queue.set_copies(
        REPOSITORY,
        CopiesRead::Read {
            copies: vec![origin_copy(began)],
        },
    );
    host.world.host.advance(150);
    let reason = refusal(&bash(&host, &agent, "git fetch origin main"));
    assert!(reason.contains("`git fetch`"), "{reason}");
    assert!(
        reason.contains("This host's fetcher alone calls the repository's remote"),
        "{reason}"
    );
    assert!(reason.contains("`queue-refresh`"), "{reason}");
    assert!(!reason.contains("fetcher-refresh"), "{reason}");
    assert!(
        reason.contains(&format!(
            "copy of origin: fetched 2m ago, at {}",
            rfc3339_of(began)
        )),
        "{reason}"
    );
    let status = host.status(&agent.place);
    let place = &status["places"][0];
    assert!(
        place["refused_acts"].to_string().contains("git fetch"),
        "{status}"
    );
    assert_eq!(place["current"], "code", "{status}");
}

#[test]
fn a_refusal_names_copies_that_could_not_be_read() {
    // Where the copies cannot be read, the refusal still names the act
    // and the refresh, with why the copies could not be read
    // (an-agent-in-a-place-calls-no-git-remote-where-sluice-runs).
    let host = Host::new("pull");
    let agent = host.launch("fix");
    host.world.queue.set_copies(
        REPOSITORY,
        CopiesRead::CouldNotRead {
            reason: "the merge queue's host is down".into(),
        },
    );
    let reason = refusal(&bash(&host, &agent, "git pull"));
    assert!(reason.contains("`git pull`"), "{reason}");
    assert!(reason.contains("`queue-refresh`"), "{reason}");
    assert!(
        reason.contains("copies: could not be read: the merge queue's host is down"),
        "{reason}"
    );
    let status = host.status(&agent.place);
    assert!(
        status["places"][0]["refused_acts"]
            .to_string()
            .contains("git pull"),
        "{status}"
    );
}

#[test]
fn a_fetch_is_refused_where_the_merge_queue_names_no_refresh() {
    // agent-profile's "A merge queue that names no refresh" and "The
    // host's fetcher's refresh": where the host's fetcher names a refresh,
    // a place whose merge queue names none is refused too, naming the
    // fetcher's refresh and its copy
    // (flume-reads-whether-a-host-runs-sluice-from-one-fact).
    let host = Host::new("fetch-fetchers-refresh");
    let agent = host.launch("fix");
    host.world.queue.keep_no_copy();
    let began = flume_seams::Host::now(host.world.host.as_ref());
    host.world.fetcher.set_copies(
        REPOSITORY,
        CopiesRead::Read {
            copies: vec![origin_copy(began)],
        },
    );
    host.world.host.advance(150);
    let reason = refusal(&bash(&host, &agent, "git fetch origin main"));
    assert!(reason.contains("`git fetch`"), "{reason}");
    assert!(reason.contains("`fetcher-refresh`"), "{reason}");
    assert!(
        reason.contains(&format!(
            "copy of origin: fetched 2m ago, at {}",
            rfc3339_of(began)
        )),
        "{reason}"
    );
    let status = host.status(&agent.place);
    assert!(
        status["places"][0]["refused_acts"]
            .to_string()
            .contains("git fetch"),
        "{status}"
    );
}

#[test]
fn a_fetch_goes_where_flume_fetches_for_itself() {
    // agent-profile's "A host whose fetcher is flume's own" and "A merge
    // queue that keeps no copy": where the host's fetcher names no
    // refresh, flume fetches for itself, so the fetch goes and nothing is
    // recorded, whatever the place's merge queue names
    // (flume-reads-whether-a-host-runs-sluice-from-one-fact).
    let host = Host::new("fetch-for-itself");
    let agent = host.launch("fix");
    host.world.fetcher.fetch_for_itself();
    assert_eq!(
        decision(&bash(&host, &agent, "git fetch origin main")),
        None,
        "the merge queue names queue-refresh"
    );
    let status = host.status(&agent.place);
    assert_eq!(status["places"][0]["refused_acts"], json!([]), "{status}");
    host.world.queue.keep_no_copy();
    assert_eq!(
        decision(&bash(&host, &agent, "git fetch origin main")),
        None,
        "the merge queue keeps no copy"
    );
    let status = host.status(&agent.place);
    assert_eq!(status["places"][0]["refused_acts"], json!([]), "{status}");
}

#[test]
fn a_dismissed_question_clears_its_mark() {
    // A question dismissed with no PostToolUse: the next prompt's hook
    // clears the mark, and asking reads no.
    let host = Host::new("dismissed");
    let agent = host.launch("fix");
    host.hook(&agent, "session-start", json!({ "source": "startup" }));
    host.hook(
        &agent,
        "pre-tool-use",
        json!({ "tool_name": "AskUserQuestion", "tool_input": {"questions": []}, "tool_use_id": "toolu_ask" }),
    );
    assert_eq!(host.agent_status(&agent.place)["asking"], "yes");
    host.hook(
        &agent,
        "user-prompt-submit",
        json!({ "prompt": "never mind" }),
    );
    assert_eq!(host.agent_status(&agent.place)["asking"], "no");

    // A plan put to a person is asking too, until the call's own
    // PostToolUse; another call's does not clear it.
    host.hook(
        &agent,
        "pre-tool-use",
        json!({ "tool_name": "ExitPlanMode", "tool_input": {"plan": "p"}, "tool_use_id": "toolu_plan" }),
    );
    host.hook(
        &agent,
        "post-tool-use",
        json!({ "tool_name": "Read", "tool_input": {}, "tool_response": {}, "tool_use_id": "toolu_other" }),
    );
    assert_eq!(host.agent_status(&agent.place)["asking"], "yes");
    host.hook(
        &agent,
        "post-tool-use",
        json!({ "tool_name": "ExitPlanMode", "tool_input": {"plan": "p"}, "tool_response": {}, "tool_use_id": "toolu_plan" }),
    );
    assert_eq!(host.agent_status(&agent.place)["asking"], "no");
}

#[test]
fn a_permission_prompt_is_asking() {
    // Claude Code asks a person's permission: PermissionRequest leaves the
    // mark, the permitted call's PostToolUse clears it.
    let host = Host::new("permission");
    let agent = host.launch("fix");
    host.hook(&agent, "session-start", json!({ "source": "startup" }));
    let call = json!({ "command": "rm -rf build" });
    let ran = host.hook(
        &agent,
        "permission-request",
        json!({ "tool_name": "Bash", "tool_input": call }),
    );
    assert_eq!(decision(&ran), None, "the hook decides no permission");
    assert_eq!(host.agent_status(&agent.place)["asking"], "yes");
    host.hook(
        &agent,
        "post-tool-use",
        json!({ "tool_name": "Bash", "tool_input": call, "tool_response": {}, "tool_use_id": "toolu_rm" }),
    );
    assert_eq!(host.agent_status(&agent.place)["asking"], "no");
}

#[test]
fn a_stop_failure_as_last_words() {
    // A usage limit ends the turn: StopFailure's reason is the agent's
    // last words, which status gives with the agent, and the agent's
    // record holds the failure's error, its words and when the hook ran,
    // from which the profile reads the usage limit and its reset
    // (a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another).
    let host = Host::new("stop-failure");
    let agent = host.launch("fix");
    host.hook(&agent, "session-start", json!({ "source": "startup" }));
    let before = now();
    host.hook(
        &agent,
        "stop-failure",
        json!({
            "error": "rate_limit",
            "last_assistant_message": "You've hit your session limit · resets 5pm (UTC)",
        }),
    );
    let after = now();
    let status = host.agent_status(&agent.place);
    assert_eq!(
        status["last_words"], "You've hit your session limit · resets 5pm (UTC) (rate_limit)",
        "{status}"
    );
    let failure = host.record(&agent).failure().expect("the failure recorded");
    assert_eq!(failure.error, "rate_limit");
    assert_eq!(
        failure.words,
        "You've hit your session limit · resets 5pm (UTC)"
    );
    assert!(
        (before..=after).contains(&failure.at),
        "the hook ran at {}, between {before} and {after}",
        failure.at
    );
}

#[test]
fn the_next_prompt_clears_a_failed_turn() {
    // The record holds the failure of the agent's latest turn alone: the
    // next prompt's received ack clears it, and its last words stay
    // (a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another).
    let host = Host::new("failure-cleared");
    let agent = host.launch("fix");
    host.hook(&agent, "session-start", json!({ "source": "startup" }));
    host.hook(
        &agent,
        "user-prompt-submit",
        json!({ "prompt": agent.prompt }),
    );
    host.hook(
        &agent,
        "stop-failure",
        json!({
            "error": "rate_limit",
            "last_assistant_message": "You've hit your weekly limit · resets Dec 22, 7am (America/New_York)",
        }),
    );
    assert!(
        host.record(&agent).failure().is_some(),
        "the failure recorded"
    );
    host.hook(
        &agent,
        "user-prompt-submit",
        json!({ "prompt": "carry on" }),
    );
    let record = host.record(&agent);
    assert_eq!(record.failure(), None, "the failure after the next prompt");
    assert_eq!(
        record.last_words().as_deref(),
        Some("You've hit your weekly limit · resets Dec 22, 7am (America/New_York) (rate_limit)"),
        "the last words after the next prompt"
    );
}

#[test]
fn a_conversations_agent_stops() {
    // The stop check never blocks a conversation's agent
    // (a-conversation-ends-only-on-its-callers-finish).
    let host = Host::new("conversation");
    let agent = host.launch("talk");
    host.hook(&agent, "session-start", json!({ "source": "startup" }));
    let ran = host.hook(&agent, "stop", json!({ "stop_hook_active": false }));
    assert_eq!(decision(&ran), None);
}

#[test]
fn a_session_the_operator_started() {
    // Outside an agent flume started, every hook allows what it was asked
    // and writes nothing.
    let host = Host::new("operator");
    let agent = host.launch("fix");
    let before = host.state();
    for (word, _) in EVENTS {
        let input = json!({
            "tool_name": "Bash",
            "tool_input": { "command": "git push" },
            "tool_use_id": "toolu_x",
            "prompt": "hello",
            "source": "startup",
            "error": "rate_limit",
            "reason": "other",
        });
        let ran = host.hook_in(&agent, word, input, &[]);
        assert_eq!(decision(&ran), None, "{word}");
    }
    assert_eq!(host.state(), before, "a hook wrote outside flume's agent");
}

#[test]
fn a_prompt_submitted_as_a_paste_is_acked_as_sent() {
    // A terminal sends the prompt as a paste, and Claude Code 2.1.322,
    // where the account's features turn paste tags on, submits it inside
    // `<pasted_content id="....">` tags, newlines around them: the ack is
    // the digest of the prompt as sent, so the stage begins
    // (flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt).
    let host = Host::new("paste-acks");
    let agent = host.launch("fix");
    host.hook(&agent, "session-start", json!({ "source": "startup" }));
    host.hook(
        &agent,
        "user-prompt-submit",
        json!({ "prompt": "\n\n<pasted_content id=\"fad0\">\nfix the  parser\nand commit it\n</pasted_content id=\"fad0\">\n" }),
    );
    let wanted = flume::profiles::agent::claude::digest("fix the parser and commit it");
    assert_eq!(
        host.record(&agent).received(&wanted),
        Some(true),
        "the prompt's digest"
    );
}

#[test]
fn a_prompt_that_quotes_a_paste_tag_is_acked_as_flume_reads_it() {
    // Claude Code 2.1.322 writes a backslash after each open bracket that
    // starts its paste tag's name in a prompt's text, so a brief that
    // quotes the tag's forms reaches the hook so: the ack is the digest
    // flume reads the brief by, as Claude Code delivers it
    // (flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt).
    let host = Host::new("quoted-tag-acks");
    let agent = host.launch("fix");
    host.hook(&agent, "session-start", json!({ "source": "startup" }));
    host.hook(
        &agent,
        "user-prompt-submit",
        json!({ "prompt": "\n\n<pasted_content id=\"fad0\">\nquote <\\pasted_content id=\"ab12\">\nand <\\/pasted_content id=\"ab12\">\n</pasted_content id=\"fad0\">\n" }),
    );
    let sent = "quote <pasted_content id=\"ab12\">\nand </pasted_content id=\"ab12\">";
    let claude = |text: &str| flume::profiles::agent::claude::digest(text);
    assert_eq!(
        host.record(&agent)
            .received(&claude(&flume::profiles::agent::claude::as_sent(sent))),
        Some(true),
        "the brief's digest as Claude Code delivers it"
    );
}

#[test]
fn a_subagents_input_acks_nothing() {
    let host = Host::new("subagent-acks");
    let agent = host.launch("fix");
    host.hook(
        &agent,
        "session-start",
        json!({ "source": "startup", "agent_id": "a1b2", "agent_type": "Explore" }),
    );
    assert_eq!(host.agent_status(&agent.place)["started"], "no");
}

/// The inputs of the two hooks that ack `agent`'s start, SessionStart's
/// and its first prompt's.
fn ack_inputs(agent: &Agent) -> [(&'static str, String); 2] {
    let common = |mut input: Value| {
        input["session_id"] = json!("4e3c05c8-51c4-4449-8577-4f7038e394bf");
        input["transcript_path"] = json!(agent.transcript);
        input.to_string()
    };
    [
        ("session-start", common(json!({ "source": "startup" }))),
        (
            "user-prompt-submit",
            common(json!({ "prompt": agent.prompt })),
        ),
    ]
}

#[test]
fn the_acks_build_no_core_where_the_record_file_stands() {
    // Both hooks read the start's record from the file FLUME_RECORD names
    // and build no core, so they ask flume host nothing, and both acks are
    // taken
    // (flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it).
    let host = Host::new("acks-no-core");
    let agent = host.launch("fix");
    for (event, input) in ack_inputs(&agent) {
        let ran = host.hook_over(event, &input, &agent.env(), &|| {
            panic!("{event} built a core")
        });
        assert_eq!(decision(&ran), None, "{event}");
    }
    let record = host.record(&agent);
    assert!(record.started().is_some(), "no started ack");
    assert!(record.received_any(), "no received ack");
    assert_eq!(host.agent_status(&agent.place)["started"], "yes");
}

#[test]
fn an_ack_is_taken_only_from_the_start_its_record_names() {
    // Another secret, another start's FLUME_RECORD and a place's own
    // folder that is gone each refuse both acks: nothing is written, the
    // folder is not made again, and no core is asked in the file's place
    // (each-agent-carries-an-identity-that-no-other-live-agent-carries).
    let host = Host::new("ack-of-another");
    let agent = host.launch("fix");
    let other = host.launch("talk");
    let with = |name: &str, value: &str| {
        let mut env = agent.env();
        let given = env
            .iter_mut()
            .find(|(given, _)| given == name)
            .expect("the variable");
        given.1 = value.into();
        env
    };
    let acks_nothing = |env: &[(String, String)], what: &str| {
        let before = host.state();
        for (event, input) in ack_inputs(&agent) {
            let ran = host.hook_over(event, &input, env, &|| panic!("{event} built a core"));
            assert_eq!(decision(&ran), None, "{event} under {what}");
        }
        assert_eq!(host.state(), before, "an ack under {what} wrote");
    };
    acks_nothing(&with("FLUME_SECRET", "not-the-secret"), "another secret");
    acks_nothing(
        &with("FLUME_RECORD", &other.record_file),
        "another start's record",
    );
    let folder = host.folder(&agent.place);
    std::fs::remove_dir_all(&folder).expect("the place's own folder taken away");
    acks_nothing(&agent.env(), "a folder that is gone");
    assert!(!Path::new(&folder).exists(), "the folder was made again");
}

/// The agent-profile spec's scenarios "Two reports" and "Another start's
/// secret".
#[test]
fn the_hooks_keep_the_inbox_the_session_last_reported() {
    let host = Host::new("inbox");
    let agent = host.launch("fix");
    let token = "a-token-no-file-holds";
    let under = |address: &str, secret: Option<&str>| {
        let mut env = agent.env();
        env.push(("CLAUDE_CODE_MESSAGING_SOCKET".into(), address.into()));
        env.push(("CLAUDE_CODE_MESSAGING_TOKEN".into(), token.into()));
        for (name, value) in &mut env {
            if let ("FLUME_SECRET", Some(secret)) = (name.as_str(), secret) {
                *value = secret.into();
            }
        }
        env
    };
    let start = json!({ "source": "startup" });
    let from = now();
    host.hook_in(
        &agent,
        "session-start",
        start.clone(),
        &under("/tmp/a", None),
    );
    let kept = || host.record(&agent).inbox().expect("an inbox kept");
    assert_eq!(kept().address, "/tmp/a");
    host.hook_in(
        &agent,
        "user-prompt-submit",
        json!({ "prompt": "go on" }),
        &under("/tmp/b", None),
    );
    let second = kept();
    assert_eq!(second.address, "/tmp/b");
    assert!((from..=now()).contains(&second.at), "{second:?}");
    // A session that names none, and one with another start's secret, move
    // nothing.
    host.hook(&agent, "session-start", start.clone());
    host.hook_in(
        &agent,
        "session-start",
        start,
        &under("/tmp/c", Some("not-the-secret")),
    );
    assert_eq!(kept(), second);
    for (path, bytes) in host.state() {
        assert!(
            !String::from_utf8_lossy(&bytes).contains(token),
            "{} holds the token",
            path.display()
        );
    }
}

#[test]
fn a_message_is_written_once_and_the_next_hook_reads_it_before_it_is() {
    // What a hook left counts for the next hook of its start before flume
    // host takes it in, and a message that stands again after it was taken
    // in, as where flume host stopped before it removed the file, changes
    // nothing.
    let host = Host::new("messages-twice");
    let agent = host.launch_with("fix", &["mode=edits"]);
    let ran = |event: &str, mut input: Value| {
        input["session_id"] = json!("4e3c05c8-51c4-4449-8577-4f7038e394bf");
        input["transcript_path"] = json!(agent.transcript);
        hook::hook(
            event,
            &input.to_string(),
            &Start::of(
                agent.env().into_iter().collect(),
                Some(host.path("bin/claude")),
            ),
            &|| Ok(host.engine()),
        )
    };
    let prompt = |mode: &str| json!({ "prompt": agent.prompt, "permission_mode": mode });
    assert_eq!(ran("user-prompt-submit", prompt("acceptEdits")), "");
    assert_eq!(
        ran("user-prompt-submit", prompt("default")),
        "",
        "the second prompt read as the first"
    );
    let push = json!({ "tool_name": "Bash", "tool_input": { "command": "git push" } });
    assert_ne!(ran("pre-tool-use", push), "", "a push let through");
    let messages = PathBuf::from(host.folder(&agent.place)).join(flume::messages::MESSAGES);
    let stand = || -> Vec<(PathBuf, Vec<u8>)> {
        std::fs::read_dir(&messages)
            .expect("the messages")
            .map(|entry| entry.expect("a message").path())
            .map(|path| (path.clone(), std::fs::read(&path).expect("its text")))
            .collect()
    };
    let left = stand();
    assert_eq!(left.len(), 3, "{left:?}");
    host.take_in();
    assert!(stand().is_empty(), "a message stands");
    let record = host.record(&agent);
    assert!(record.received_any(), "no received ack");
    let refused = record.refused();
    assert_eq!(refused.len(), 1, "{refused:?}");
    let (path, text) = left.iter().max().expect("the last message");
    std::fs::write(path, text).expect("the message again");
    host.take_in();
    assert!(stand().is_empty(), "a message stands");
    assert_eq!(record.refused(), refused, "the refusal was written twice");
}

#[test]
fn an_agent_with_no_record_file_leaves_nothing() {
    // The place's folder is found by FLUME_RECORD alone, so with none each
    // ack writes nothing and builds no core.
    let host = Host::new("ack-no-file");
    let agent = host.launch("fix");
    let mut env = agent.env();
    env.retain(|(name, _)| name != "FLUME_RECORD");
    let before = host.state();
    for (event, input) in ack_inputs(&agent) {
        let ran = host.hook_over(event, &input, &env, &|| panic!("{event} built a core"));
        assert_eq!(decision(&ran), None, "{event}");
    }
    assert_eq!(host.state(), before, "an ack wrote");
}

#[test]
fn a_bare_resume_acks_nothing() {
    // herdr's bare `claude --resume` carries no FLUME_* and loads no
    // plugin directory: its SessionStart acks nothing, and the start is
    // not started (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    let host = Host::new("bare-resume");
    let agent = host.launch("fix");
    let before = host.state();
    let ran = host.hook_in(&agent, "session-start", json!({ "source": "resume" }), &[]);
    assert_eq!(decision(&ran), None);
    assert_eq!(host.state(), before, "a session flume did not start wrote");
    assert_eq!(host.agent_status(&agent.place)["started"], "no");
}

#[test]
fn a_plugin_of_another_version() {
    // The started ack names the plugin's version, the revision of the
    // binary that wrote it; one other than the binary's revision is
    // reported with the agent, naming both.
    let host = Host::new("plugin-version");
    let agent = host.launch("fix");
    let other = host.path("other-plugin");
    std::fs::create_dir_all(other.join(".claude-plugin")).expect("a plugin");
    std::fs::write(
        other.join(".claude-plugin/plugin.json"),
        r#"{"name": "flume", "version": "0123456789abcdef0123456789abcdef01234567"}"#,
    )
    .expect("its manifest");
    let mut env = agent.env();
    env[4].1 = other.to_string_lossy().into_owned();
    host.hook_in(
        &agent,
        "session-start",
        json!({ "source": "startup" }),
        &env,
    );
    let status = host.agent_status(&agent.place);
    assert_eq!(status["started"], "yes");
    let notes = status["notes"].to_string();
    assert!(
        notes.contains(&format!(
            "the agent runs flume's plugin of revision 0123456789abcdef0123456789abcdef01234567, and this flume is revision {}",
            flume::version::REVISION
        )),
        "{status}"
    );
}

#[test]
fn a_variable_with_another_value() {
    // The start's record names CLAUDE_CONFIG_DIR; the hook's environment
    // holds another value: no started ack, the agent's record names the
    // variable as different and holds no value, and a settle of the place
    // reads the start begun without its settings
    // (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
    let host = Host::new("another-value");
    let account = with_an_account(&host, &[]);
    let agent = host.launch("fix");
    let mut env = agent.env();
    let other = host.path("account-elsewhere");
    env.push((
        "CLAUDE_CONFIG_DIR".into(),
        other.to_string_lossy().into_owned(),
    ));
    let ran = host.hook_in(
        &agent,
        "session-start",
        json!({ "source": "startup" }),
        &env,
    );
    assert_eq!(decision(&ran), None);
    assert_eq!(host.agent_status(&agent.place)["started"], "no");
    let record = host.record(&agent);
    assert!(record.started().is_none(), "a started ack was written");
    let unsettled = record
        .unsettled()
        .expect("the word that it began otherwise");
    assert_eq!(unsettled.unsettled.different, vec!["CLAUDE_CONFIG_DIR"]);
    assert!(unsettled.unsettled.missing.is_empty() && !unsettled.unsettled.program);
    let written =
        std::fs::read_to_string(record.dir().join("unsettled.json")).expect("the word as written");
    for value in [account.to_string_lossy(), other.to_string_lossy()] {
        assert!(!written.contains(value.as_ref()), "a value in {written}");
    }
    let read = unsettled_read(&host, &agent.place);
    assert_eq!(read["different"], json!(["CLAUDE_CONFIG_DIR"]), "{read}");
    assert_eq!(read["start"], 1, "{read}");

    // The same variable as the start gave it: the ack is taken.
    let host = Host::new("same-value");
    let account = with_an_account(&host, &[]);
    let agent = host.launch("fix");
    let mut env = agent.env();
    env.push((
        "CLAUDE_CONFIG_DIR".into(),
        account.to_string_lossy().into_owned(),
    ));
    host.hook_in(
        &agent,
        "session-start",
        json!({ "source": "startup" }),
        &env,
    );
    assert_eq!(host.agent_status(&agent.place)["started"], "yes");
}

#[test]
fn a_credential_the_program_keeps_from_its_hooks() {
    // The account gives CLAUDE_CONFIG_DIR and CLAUDE_CODE_OAUTH_TOKEN;
    // Claude Code keeps the token from its hooks, so the hook's
    // environment holds CLAUDE_CONFIG_DIR alone. The start's record names
    // no token and the ack is taken.
    let host = Host::new("withheld");
    let account = with_an_account(&host, &[("CLAUDE_CODE_OAUTH_TOKEN", "not-a-token")]);
    let agent = host.launch("fix");
    let mut env = agent.env();
    env.push((
        "CLAUDE_CONFIG_DIR".into(),
        account.to_string_lossy().into_owned(),
    ));
    host.hook_in(
        &agent,
        "session-start",
        json!({ "source": "startup" }),
        &env,
    );
    assert_eq!(host.agent_status(&agent.place)["started"], "yes");
    fn records(value: &Value, found: &mut Vec<Value>) {
        match value {
            Value::Object(fields) => {
                for (key, field) in fields {
                    if key == "start_record" {
                        found.push(field.clone());
                    } else {
                        records(field, found);
                    }
                }
            }
            Value::Array(items) => items.iter().for_each(|item| records(item, found)),
            _ => {}
        }
    }
    let mut found = vec![];
    for (_, text) in host.state() {
        // The file of the start is a material that hides its text behind a
        // line of random bytes.
        let text = materials::shown(String::from_utf8_lossy(&text).into_owned());
        if let Ok(document) = serde_json::from_str::<Value>(&text) {
            records(&document, &mut found);
        }
    }
    assert_eq!(found.len(), 1, "the start's record");
    let names: Vec<&String> = found[0]["env"]
        .as_object()
        .expect("the record's variables")
        .keys()
        .collect();
    assert_eq!(
        names,
        vec![
            "BOOM_CORRELATION",
            "CLAUDE_CONFIG_DIR",
            "FLUME_AGENT",
            "FLUME_PLACE",
            "FLUME_RECIPIENT",
            "FLUME_STAGE"
        ]
    );
}

#[test]
fn another_program() {
    // The hook's parent runs another program than the `claude` its PATH
    // finds: no started ack, and the agent's record says the program
    // differed
    // (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
    let host = Host::new("another-program");
    let agent = host.launch("fix");
    let elsewhere = host.path("elsewhere");
    std::fs::create_dir_all(&elsewhere).expect("a folder");
    std::fs::write(elsewhere.join("claude"), "another program\n").expect("another program");
    let mut env = agent.env();
    env[5].1 = format!("{}:{}", elsewhere.display(), agent.path);
    host.hook_in(
        &agent,
        "session-start",
        json!({ "source": "startup" }),
        &env,
    );
    assert_eq!(host.agent_status(&agent.place)["started"], "no");
    let unsettled = host
        .record(&agent)
        .unsettled()
        .expect("the word that it began otherwise");
    assert!(unsettled.unsettled.program, "{unsettled:?}");
    assert!(unsettled.unsettled.missing.is_empty() && unsettled.unsettled.different.is_empty());
}

#[test]
fn another_mode() {
    // The start's record names bypassPermissions. SessionStart's input
    // names no mode, as 2.1.322's never does, and the started ack is taken
    // on the program and the variables. The start's first prompt's input
    // reads `default`, as Claude Code begins where the account's
    // configuration disables the mode asked: the prompt is blocked with
    // words naming both modes, so the agent takes no turn, no received ack
    // is written, the agent's record names the mode asked and the mode
    // begun with the started ack's transcript, and a settle of the place
    // reads the start begun without its settings
    // (claude-codes-profile-maps-flumes-modes-to-its-permission-modes).
    // The account's settings hold the person's consent to the mode, without
    // which a start in it is refused
    // (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
    let host = Host::new("another-mode");
    let account = with_an_account(&host, &[]);
    std::fs::write(
        account.join("settings.json"),
        json!({ "skipDangerousModePermissionPrompt": true }).to_string(),
    )
    .expect("the account's settings");
    let agent = host.launch_with("fix", &["mode=full"]);
    let mut env = agent.env();
    env.push((
        "CLAUDE_CONFIG_DIR".into(),
        account.to_string_lossy().into_owned(),
    ));
    assert_eq!(
        recorded_mode(&host, &agent).as_deref(),
        Some("bypassPermissions")
    );
    let start = json!({ "source": "startup" });
    let ran = host.hook_in(&agent, "session-start", start, &env);
    assert_eq!(decision(&ran), None);
    assert_eq!(host.agent_status(&agent.place)["started"], "yes");
    let first = json!({ "prompt": agent.prompt, "permission_mode": "default" });
    let ran = host.hook_in(&agent, "user-prompt-submit", first, &env);
    let blocked = decision(&ran).expect("the prompt blocked");
    assert_eq!(blocked["decision"], "block", "{blocked}");
    assert!(
        blocked["reason"].as_str().is_some_and(|reason| reason
            .contains("in the mode `manual`, where its start asked `bypassPermissions`")),
        "{blocked}"
    );
    let record = host.record(&agent);
    assert!(!record.received_any(), "the prompt held back was acked");
    let unsettled = record
        .unsettled()
        .expect("the word that it began otherwise");
    assert_eq!(
        unsettled.unsettled.mode,
        Some(ModeBegan {
            asked: "bypassPermissions".into(),
            began: Some("manual".into()),
        })
    );
    assert!(
        unsettled.unsettled.missing.is_empty()
            && unsettled.unsettled.different.is_empty()
            && !unsettled.unsettled.program,
        "{unsettled:?}"
    );
    assert_eq!(
        Path::new(&unsettled.transcript_path),
        agent.transcript.as_path(),
        "the started ack's transcript"
    );
    let read = unsettled_read(&host, &agent.place);
    assert_eq!(
        read["mode"],
        json!({ "asked": "bypassPermissions", "began": "manual" }),
        "{read}"
    );
}

#[test]
fn manual_read_back_as_default() {
    // Claude Code 2.1.322 reads `--permission-mode manual` as its own
    // `default` and reports it so: the first prompt is taken
    // (claude-codes-profile-maps-flumes-modes-to-its-permission-modes).
    let host = Host::new("manual-mode");
    let agent = host.launch_with("fix", &["mode=ask"]);
    assert_eq!(recorded_mode(&host, &agent).as_deref(), Some("manual"));
    host.hook(&agent, "session-start", json!({ "source": "startup" }));
    let ran = first_prompt(&host, &agent, Some("default"));
    assert_eq!(decision(&ran), None);
    let record = host.record(&agent);
    assert!(record.received_any(), "the first prompt was not acked");
    assert!(record.unsettled().is_none());
}

#[test]
fn no_mode_in_the_record() {
    // A start whose settings give no mode passes none and compares none,
    // whatever mode the account's configuration began the session in.
    let host = Host::new("no-mode");
    let agent = host.launch("fix");
    assert_eq!(recorded_mode(&host, &agent), None);
    host.hook(&agent, "session-start", json!({ "source": "startup" }));
    let ran = first_prompt(&host, &agent, Some("acceptEdits"));
    assert_eq!(decision(&ran), None);
    let record = host.record(&agent);
    assert!(record.received_any(), "the first prompt was not acked");
    assert!(record.unsettled().is_none());
}

#[test]
fn no_mode_in_the_input() {
    // The start's record names acceptEdits and its first prompt's input
    // names no mode: the prompt is blocked, no received ack, the agent's
    // record naming the mode asked and no mode begun
    // (claude-codes-profile-maps-flumes-modes-to-its-permission-modes).
    let host = Host::new("no-mode-input");
    let agent = host.launch_with("fix", &["mode=edits"]);
    assert_eq!(recorded_mode(&host, &agent).as_deref(), Some("acceptEdits"));
    host.hook(&agent, "session-start", json!({ "source": "startup" }));
    let ran = first_prompt(&host, &agent, None);
    assert_eq!(
        decision(&ran).map(|blocked| blocked["decision"].clone()),
        Some(json!("block"))
    );
    let record = host.record(&agent);
    assert!(!record.received_any(), "the prompt held back was acked");
    let unsettled = record
        .unsettled()
        .expect("the word that it began otherwise");
    assert_eq!(
        unsettled.unsettled.mode,
        Some(ModeBegan {
            asked: "acceptEdits".into(),
            began: None,
        })
    );
}

#[test]
fn a_later_prompt_and_a_compaction_after_the_mode_moved() {
    // A start's first prompt taken in acceptEdits; once started, a person
    // moves its session's mode. A later prompt, a message, compares no mode
    // and is acked received; the session compacts, SessionStart compares
    // no mode either, so the started ack is written again with the
    // session's transcript, and nothing is unsettled.
    let host = Host::new("compaction-mode");
    let agent = host.launch_with("fix", &["mode=edits"]);
    host.hook(&agent, "session-start", json!({ "source": "startup" }));
    let ran = first_prompt(&host, &agent, Some("acceptEdits"));
    assert_eq!(decision(&ran), None);
    let ran = host.hook(
        &agent,
        "user-prompt-submit",
        json!({ "prompt": "a message", "permission_mode": "default" }),
    );
    assert_eq!(decision(&ran), None, "a later prompt blocked");
    let compacted = host.path("sessions/compacted.jsonl");
    std::fs::write(&compacted, fixture("session.jsonl")).expect("the transcript");
    host.hook(
        &agent,
        "session-start",
        json!({ "source": "compact", "transcript_path": compacted }),
    );
    let record = host.record(&agent);
    let started = record.started().expect("the started ack");
    assert_eq!(started.source, "compact");
    assert_eq!(
        Path::new(&started.transcript_path),
        compacted.as_path(),
        "{started:?}"
    );
    assert!(
        record.unsettled().is_none(),
        "unsettled after the mode moved"
    );
    assert_eq!(
        std::fs::read_to_string(record.received_path())
            .unwrap_or_default()
            .lines()
            .count(),
        2,
        "both prompts acked received"
    );
    assert_eq!(host.agent_status(&agent.place)["started"], "yes");
}

#[test]
fn an_ack_by_hand_with_no_mode() {
    // `flume ack received` at the first prompt of a start whose record
    // names acceptEdits: with `--mode acceptEdits` it is taken; with no
    // `--mode` it acks nothing, naming the mode asked and no mode begun.
    let by_hand = |label: &str, mode: Option<&str>| {
        let host = Host::new(label);
        let agent = host.launch_with("fix", &["mode=edits"]);
        let start = Start::of(
            agent.env().into_iter().collect(),
            Some(host.path("bin/claude")),
        );
        let acked =
            hook::ack_received(&start, "a1b2c3", mode, "", "").map_err(hook::Unacked::words);
        host.take_in();
        (acked, host.record(&agent), host)
    };

    let (acked, record, _host) = by_hand("ack-with-mode", Some("acceptEdits"));
    assert!(acked.is_ok(), "{acked:?}");
    assert_eq!(
        record.received("a1b2c3"),
        Some(true),
        "the ack was not taken"
    );
    assert!(record.unsettled().is_none());

    let (acked, record, _host) = by_hand("ack-without-mode", None);
    let words = acked.expect_err("an ack with no mode taken");
    assert!(!record.received_any(), "a received ack was written");
    assert_eq!(
        record.unsettled().map(|unsettled| unsettled.unsettled.mode),
        Some(Some(ModeBegan {
            asked: "acceptEdits".into(),
            began: None,
        }))
    );
    assert!(
        words.contains("in a mode its word did not name, where its start asked `acceptEdits`"),
        "{words}"
    );
}

/// The session the fixtures' inputs name.
const SESSION: &str = "4e3c05c8-51c4-4449-8577-4f7038e394bf";

impl Host {
    /// `flume hook status-line` in `env`, as the plugin's module runs it.
    fn status_line(&self, env: &[(String, String)]) -> String {
        self.hook_given("status-line", "", env)
    }

    /// The place's line as `flume status <place> --line` gives it.
    fn line(&self, place: &str) -> String {
        let asked = flume::served::Asked {
            place: Some(place.into()),
            line: true,
            repositories: vec![],
        };
        let answer: Value =
            serde_json::from_str(&flume::served::read_core(&|| Ok(self.engine()), &asked))
                .expect("the lines' JSON");
        answer["lines"]["lines"][0]["full"]
            .as_str()
            .unwrap_or_else(|| panic!("no line: {answer}"))
            .to_string()
    }

    /// `flume hook usage` in `env` as the plugin's module runs it, its
    /// input the engine's report `rate_limits`; it prints nothing.
    fn usage(&self, env: &[(String, String)], rate_limits: Value) {
        let out = self.hook_given(
            "usage",
            &json!({ "rateLimits": rate_limits }).to_string(),
            env,
        );
        assert_eq!(out, "", "hook usage printed");
    }

    /// work-1's document in the computer's own store, none where no event
    /// tells of the account
    /// (a-hosts-own-bookkeeping-stays-apart-from-every-drive).
    fn work_1_document(&self) -> Option<Value> {
        let key = HostKey::Account {
            pool: "work".into(),
            account: "work-1".into(),
        };
        match self.world.store.host_document(&key)? {
            HostDocument::Account(document) => {
                Some(serde_json::to_value(document).expect("the document as JSON"))
            }
            other => panic!("{key} is no account's document: {other:?}"),
        }
    }
}

/// The fix launched on work-1 and its agent started there, with the
/// environment its hooks run in.
fn started_under_work_1(host: &Host) -> (Agent, Vec<(String, String)>) {
    let account = with_an_account(host, &[]);
    let agent = host.launch("fix");
    let mut env = agent.env();
    env.push((
        "CLAUDE_CONFIG_DIR".into(),
        account.to_string_lossy().into_owned(),
    ));
    host.hook_in(
        &agent,
        "session-start",
        json!({ "source": "startup" }),
        &env,
    );
    assert_eq!(host.agent_status(&agent.place)["started"], "yes");
    (agent, env)
}

/// A carried start: its agent, the resumed session's transcript, and its
/// environment as Claude Code gives its hooks.
struct Carried {
    agent: Agent,
    transcript: PathBuf,
    env: Vec<(String, String)>,
}

/// The host's fill-first pool `work` of two accounts, `work-1` and
/// `work-2`, whose configuration homes are `first` and `second`.
fn two_accounts(host: &Host, first: &Path, second: &Path) {
    let home = |name: &str, folder: &Path| Account {
        program: "claude".into(),
        env: BTreeMap::from([(
            "CLAUDE_CONFIG_DIR".to_string(),
            folder.to_string_lossy().into_owned(),
        )]),
        ..account(name, None)
    };
    pool(
        &host.world,
        "work",
        Strategy::FillFirst,
        vec![home("work-1", first), home("work-2", second)],
    );
    host.world.host.set_host_pool(Some("work"));
}

/// A fill-first pool of two accounts whose configuration homes are
/// scratch folders, the second's `projects` a link to the first's: the
/// fix's code agent under work-1 acks in `SESSION`, its transcript in
/// work-1's home, and takes its prompt, each start run under its lease as
/// its printed line runs it; its turn fails at the session limit and its
/// session ends, and its lease with it; a settle reads it exited and
/// spent, and the stage's start under work-2 resumes that session
/// (a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another;
/// an-agent-lives-until-its-machine-sends-its-exit).
fn carried(host: &Host) -> Carried {
    let first = host.path("home-1");
    let second = host.path("home-2");
    std::fs::create_dir_all(&second).expect("the second home");
    two_accounts(host, &first, &second);
    let stopped = host.launch("fix");
    host.hold_lease(&stopped);
    let folder = first.join("projects").join(
        stopped
            .place
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect::<String>(),
    );
    std::fs::create_dir_all(&folder).expect("the first home's projects");
    std::os::unix::fs::symlink(first.join("projects"), second.join("projects")).expect("the link");
    let transcript = folder.join(format!("{SESSION}.jsonl"));
    std::fs::write(&transcript, fixture("session.jsonl")).expect("the transcript");
    let mut env = stopped.env();
    env.push((
        "CLAUDE_CONFIG_DIR".into(),
        first.to_string_lossy().into_owned(),
    ));
    host.hook_in(
        &stopped,
        "session-start",
        json!({ "source": "startup", "transcript_path": transcript }),
        &env,
    );
    assert_eq!(host.agent_status(&stopped.place)["started"], "yes");
    host.hook_in(
        &stopped,
        "user-prompt-submit",
        json!({ "prompt": stopped.prompt, "transcript_path": transcript }),
        &env,
    );
    host.hook_in(
        &stopped,
        "stop-failure",
        json!({
            "error": "rate_limit",
            "last_assistant_message": "You've hit your session limit · resets 5pm (UTC)",
            "transcript_path": transcript,
        }),
        &env,
    );
    host.hook_in(
        &stopped,
        "session-end",
        json!({ "reason": "other", "transcript_path": transcript }),
        &env,
    );
    host.end_lease(&stopped);
    host.settle(&stopped.place);
    let status = host.agent_status(&stopped.place);
    assert_eq!(
        status["conversation"],
        json!({ "from": 1, "carried": true }),
        "{status}"
    );
    let agent = host.agent(&stopped.place);
    assert_ne!(agent.identity, stopped.identity, "{status}");
    host.hold_lease(&agent);
    let printed = status["printed"].as_str().unwrap_or_default();
    assert!(
        printed.contains(&format!("--resume {SESSION}")),
        "the carried start resumes no session: {printed}"
    );
    let mut env = agent.env();
    env.push((
        "CLAUDE_CONFIG_DIR".into(),
        second.to_string_lossy().into_owned(),
    ));
    Carried {
        agent,
        transcript,
        env,
    }
}

/// A fix's code agent under work-1 of two accounts, its start run under its
/// lease, with the environment its hooks run in.
fn leased_under_work_1(host: &Host) -> (Agent, Vec<(String, String)>) {
    let (first, second) = (host.path("home-1"), host.path("home-2"));
    for home in [&first, &second] {
        std::fs::create_dir_all(home).expect("an account's home");
    }
    two_accounts(host, &first, &second);
    let agent = host.launch("fix");
    host.hold_lease(&agent);
    let mut env = agent.env();
    env.push((
        "CLAUDE_CONFIG_DIR".into(),
        first.to_string_lossy().into_owned(),
    ));
    (agent, env)
}

/// What the hooks of an agent say whose first turn stops at its account's
/// limit and whose session then ends, in order.
fn stopped_at_its_limit(agent: &Agent) -> [(&'static str, Value); 4] {
    [
        ("session-start", json!({ "source": "startup" })),
        ("user-prompt-submit", json!({ "prompt": agent.prompt })),
        (
            "stop-failure",
            json!({
                "error": "rate_limit",
                "last_assistant_message": "You've hit your session limit · resets 5pm (UTC)",
            }),
        ),
        ("session-end", json!({ "reason": "other" })),
    ]
}

/// The state of the place's first stage, its start's number and the name of
/// that start's account.
fn code_of(host: &Host, place: &str) -> (StageState, u32, Option<String>) {
    let held = host
        .engine()
        .held(&PlaceId::new(place))
        .expect("the place's state");
    let stage = &held.state.stages[0];
    let start = stage.start.as_ref().expect("code's start");
    (
        stage.state,
        start.n,
        start.account.as_ref().map(|account| account.name.clone()),
    )
}

#[test]
fn an_exit_heard_before_what_the_agent_left_goes_on_under_the_next_account() {
    // The agent-observation spec's "An exit heard before what the agent
    // left": the first `taken` messages of an agent stopped at its limit
    // are taken in, the rest stand in the place's folder when
    // its exit is heard. Whichever they are, its receipt and its limit are
    // read before the start is judged, and code goes on under work-2
    // (a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another).
    for taken in 0..3 {
        let host = Host::new(&format!("left-{taken}"));
        let (agent, env) = leased_under_work_1(&host);
        let said = stopped_at_its_limit(&agent);
        for (n, (event, input)) in said.into_iter().enumerate() {
            // With its prompt's receipt taken in, the stage begins before
            // the exit, whose settle then reads the stage's end.
            if n == 2 && taken == 2 {
                host.settle(&agent.place);
                assert_eq!(code_of(&host, &agent.place).0, StageState::Begun);
            }
            if n < taken {
                host.hook_in(&agent, event, input, &env);
            } else {
                let input = whole(&agent, event, input);
                host.hook_leaves(event, &input, &env, &|| Ok(host.engine()));
            }
        }
        host.end_lease(&agent);
        host.settle(&agent.place);
        let (state, start, account) = code_of(&host, &agent.place);
        assert_eq!(
            (state, start, account.as_deref()),
            (StageState::Starting, 2, Some("work-2")),
            "code after the exit, {taken} taken in"
        );
    }
}

/// Whether the host's documents hold work-1 spent.
fn spent(host: &Host) -> bool {
    host.work_1_document()
        .is_some_and(|document| !document["until"].is_null())
}

/// Has the hooks of `agent` leave each of `said`, taking none of it in.
fn leave_each(
    host: &Host,
    agent: &Agent,
    env: &[(String, String)],
    said: impl IntoIterator<Item = (&'static str, Value)>,
) {
    for (event, input) in said {
        let input = whole(agent, event, input);
        host.hook_leaves(event, &input, env, &|| Ok(host.engine()));
    }
}

#[test]
fn a_limit_and_an_exit_end_alike_in_each_order() {
    // The agent-observation spec's "A limit told in each order": the word
    // of the limit taken in and then the exit; the exit and then the word,
    // before the exit is judged; and the exit judged, then the word. Each
    // ends with work-1 spent and code's second start under work-2
    // (a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another).
    for order in ["word-exit", "exit-word", "judged-word"] {
        let host = Host::new(order);
        let (agent, env) = leased_under_work_1(&host);
        let said = stopped_at_its_limit(&agent);
        match order {
            "word-exit" => {
                leave_each(&host, &agent, &env, said);
                host.take_in();
                host.end_lease(&agent);
            }
            "exit-word" => {
                host.end_lease(&agent);
                leave_each(&host, &agent, &env, said);
            }
            _ => {
                host.end_lease(&agent);
                host.settle(&agent.place);
                assert_eq!(
                    code_of(&host, &agent.place),
                    (StageState::NeverBegun, 1, Some("work-1".into())),
                    "code once its exit is judged"
                );
                leave_each(&host, &agent, &env, said);
                host.take_in();
            }
        }
        host.settle(&agent.place);
        assert_eq!(
            (code_of(&host, &agent.place), spent(&host)),
            ((StageState::Starting, 2, Some("work-2".into())), true),
            "{order}: code, and whether work-1 is spent"
        );
    }
}

#[test]
fn a_commands_exit_and_its_programs_end_in_each_order() {
    // The command-stages spec's "An exit left as a message": a run's exit
    // left and taken in before its program's end is heard, left and still
    // standing as the end is judged, and left once it was judged. The first
    // two end by the exit; the last stays failed as it was judged, status
    // giving the exit (a-commands-run-script-keeps-its-output-and-tells-its-exit).
    use flume::messages::{leave, Message, Said, MESSAGES};
    use flume_conformance::engine::command_stages::{update, update_launch, PARAMS};
    for order in ["taken-end", "left-end", "judged-left"] {
        let host = Host::new(order);
        host.world.kinds.set_kinds(REPOSITORY, vec![update()]);
        // Its submission is held, so its folder stands to the end.
        let held = vec![flume_fakes::Plan::Hold];
        host.world.queue.plan_submits(held);
        let answer = host.engine().launch(&update_launch("one", Some(PARAMS)));
        launched(&answer).expect("the launch");
        let place = World::id("update", "one").0;
        let identity = World::identity("update", "one", "main.move#1/1", 1).to_string();
        let drives = host.world.drives.clone();
        let lease = lease_of(&host.path("state/flume"), drives, &place, &identity);
        hold_lease(&lease);
        host.settle(&place);
        host.world.commit("update/one", &["pins.lock"]);
        let exits = || {
            let said = Said::Exited(0);
            let agent = identity.clone();
            leave(&host.folder(&place), &Message { agent, said }).expect("the exit left");
        };
        let run = || {
            let status = host.status(&place);
            let stages = status["places"][0]["stages"].as_array().cloned();
            let mut stages = stages.into_iter().flatten();
            let run = stages.find(|stage| stage["name"] == "main.move#1/1");
            let run = run.expect("status gives the run");
            (run["state"].clone(), run["end"]["ran"]["exit"].clone())
        };
        let judged = if order == "judged-left" {
            end_lease(&lease);
            host.settle(&place);
            assert_eq!(run(), (json!("failed"), Value::Null), "{order}: judged");
            exits();
            host.take_in();
            "failed"
        } else {
            exits();
            if order == "taken-end" {
                host.take_in();
            }
            end_lease(&lease);
            "delivered"
        };
        host.settle(&place);
        assert_eq!(run(), (json!(judged), json!(0)), "{order}");
        let left = std::fs::read_dir(Path::new(&host.folder(&place)).join(MESSAGES));
        assert_eq!(
            left.expect("the messages").count(),
            0,
            "{order}: what stands"
        );
    }
}

#[test]
fn a_command_that_ends_at_once_is_delivered_each_time() {
    // The command-stages spec's "A command that ends at once", ten times
    // over on each of four hosts side by side.
    std::thread::scope(|hosts| {
        for host in 0..4 {
            hosts.spawn(move || ten_that_end_at_once(&format!("at-once-{host}")));
        }
    });
}

/// Ten runs on a host of their own: each leaves its exit and its program
/// ends, as its script does, while settles read it, in whatever order the
/// two threads fall, and is delivered by that exit. It waits on no clock:
/// it settles until the run is judged.
fn ten_that_end_at_once(label: &str) {
    use flume::messages::{leave, Message, Said};
    use flume_conformance::engine::command_stages::{update, update_launch, PARAMS};
    let host = Host::new(label);
    host.world.kinds.set_kinds(REPOSITORY, vec![update()]);
    let held = vec![flume_fakes::Plan::Hold; 10];
    host.world.queue.plan_submits(held);
    for n in 0..10 {
        let name = format!("n{n}");
        let answer = host.engine().launch(&update_launch(&name, Some(PARAMS)));
        launched(&answer).expect("the launch");
        let id = World::id("update", &name);
        let identity = World::identity("update", &name, "main.move#1/1", 1).to_string();
        let drives = host.world.drives.clone();
        let lease = lease_of(&host.path("state/flume"), drives, &id.0, &identity);
        hold_lease(&lease);
        let folder = host.folder(&id.0);
        host.world.commit(&format!("update/{name}"), &["pins.lock"]);
        let both = std::sync::Barrier::new(2);
        let run = std::thread::scope(|threads| {
            threads.spawn(|| {
                both.wait();
                let said = Said::Exited(0);
                let agent = identity.clone();
                leave(&folder, &Message { agent, said }).expect("the exit left");
                end_lease(&lease);
            });
            both.wait();
            loop {
                host.settle(&id.0);
                let held = host.engine().held(&id).expect("the place").state;
                let mut stages = held.stages.into_iter();
                let run = stages.find(|stage| stage.name == "main.move#1/1");
                let run = run.expect("the run");
                if !run.state.running() && run.state != StageState::Starting {
                    break run;
                }
            }
        });
        let exit = run.end.and_then(|end| end.ran).and_then(|ran| ran.exit);
        assert_eq!(
            (run.state, exit),
            (StageState::Delivered, Some(0)),
            "{name}"
        );
    }
}

#[test]
fn a_limit_told_of_a_begun_start_read_lost_goes_on() {
    // The same third order of a start whose stage had begun, so its exit
    // was judged lost.
    let host = Host::new("lost-word");
    let (agent, env) = leased_under_work_1(&host);
    let [started, received, failed, ended] = stopped_at_its_limit(&agent);
    for (event, input) in [started, received] {
        host.hook_in(&agent, event, input, &env);
    }
    host.settle(&agent.place);
    host.end_lease(&agent);
    host.settle(&agent.place);
    assert_eq!(code_of(&host, &agent.place).0, StageState::Lost);
    leave_each(&host, &agent, &env, [failed, ended]);
    host.take_in();
    host.settle(&agent.place);
    assert_eq!(
        (code_of(&host, &agent.place), spent(&host)),
        ((StageState::Starting, 2, Some("work-2".into())), true)
    );
}

#[test]
fn a_limit_told_after_a_retry_marks_the_account_alone() {
    // A limit is the account's: told of a start that its caller's retry
    // replaced, it marks work-1 spent and starts nothing more.
    let host = Host::new("late-retry");
    let (agent, env) = leased_under_work_1(&host);
    host.end_lease(&agent);
    host.settle(&agent.place);
    let id = PlaceId::new(&agent.place);
    let again = host
        .engine()
        .retry(&id, flume_core::Retry::Current, None, false);
    assert!(again.refusal().is_none(), "{again:?}");
    assert_eq!(code_of(&host, &agent.place).1, 2, "code's retry");
    leave_each(&host, &agent, &env, stopped_at_its_limit(&agent));
    host.take_in();
    assert!(spent(&host), "work-1 is not spent");
    host.settle(&agent.place);
    assert_eq!(code_of(&host, &agent.place).1, 2, "code's starts");
}

#[test]
fn a_late_limit_of_an_agent_begun_otherwise_spends_no_account() {
    // The agent-observation spec's "A late limit of another account": the
    // agent ran under another configuration home than its start's, so the
    // limit that its hooks tell of once its exit was judged is not work-1's,
    // with its start still its stage's and with a retry's in its place
    // (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
    for retried in [false, true] {
        let host = Host::new(&format!("late-other-{retried}"));
        let (agent, mut env) = leased_under_work_1(&host);
        let elsewhere = host.path("home-9").to_string_lossy().into_owned();
        for (name, value) in &mut env {
            if name == "CLAUDE_CONFIG_DIR" {
                value.clone_from(&elsewhere);
            }
        }
        host.end_lease(&agent);
        host.settle(&agent.place);
        if retried {
            let id = PlaceId::new(&agent.place);
            let again = host
                .engine()
                .retry(&id, flume_core::Retry::Current, None, false);
            assert!(again.refusal().is_none(), "{again:?}");
        }
        let before = code_of(&host, &agent.place);
        leave_each(&host, &agent, &env, stopped_at_its_limit(&agent));
        host.take_in();
        host.settle(&agent.place);
        assert_eq!(
            (code_of(&host, &agent.place), spent(&host)),
            (before, false),
            "retried {retried}: code, and whether work-1 is spent"
        );
    }
}

#[test]
fn a_limit_told_after_a_callers_stop_marks_the_account_alone() {
    // The agent-observation spec's "A limit told after a caller's stop": the
    // agent exited, and its caller stops it before a settle judges that,
    // while its stage was starting or had begun; then its hooks' last words
    // come. The account is spent, and the stage waits for its caller
    // (a-stop-ends-the-agent-and-nothing-else).
    for begun in [false, true] {
        let host = Host::new(&format!("stop-{begun}"));
        let (agent, env) = leased_under_work_1(&host);
        let mut late = stopped_at_its_limit(&agent).to_vec();
        if begun {
            for (event, input) in late.drain(..2) {
                host.hook_in(&agent, event, input, &env);
            }
            host.settle(&agent.place);
            assert_eq!(code_of(&host, &agent.place).0, StageState::Begun);
        }
        // Under a kept watch a stop settles nothing first.
        host.engine().settle_every(60);
        host.end_lease(&agent);
        let stopped = host.engine().stop(&PlaceId::new(&agent.place), true);
        assert!(stopped.refusal().is_none(), "{stopped:?}");
        leave_each(&host, &agent, &env, late);
        host.take_in();
        host.settle(&agent.place);
        let state = match begun {
            true => StageState::Stopped,
            false => StageState::NeverBegun,
        };
        assert_eq!(
            (code_of(&host, &agent.place), spent(&host)),
            ((state, 1, Some("work-1".into())), true),
            "begun {begun}: code, and whether work-1 is spent"
        );
    }
}

#[test]
fn a_limit_of_a_stopped_agent_whose_exit_is_not_heard_marks_its_account() {
    // The agent-observation spec's "A limit told before the stopped agent's
    // exit is heard": code read never begun at its limit, its agent alive;
    // the caller's stop, whose close the terminal cannot make; the agent's
    // words; and then its exit.
    let host = Host::new("stop-unheard");
    let (agent, env) = leased_under_work_1(&host);
    host.world.host.advance(24 * 3600);
    host.settle(&agent.place);
    assert_eq!(code_of(&host, &agent.place).0, StageState::NeverBegun);
    let stopped = host.engine().stop(&PlaceId::new(&agent.place), true);
    assert!(stopped.refusal().is_some(), "the printed command closed it");
    leave_each(&host, &agent, &env, stopped_at_its_limit(&agent));
    host.take_in();
    host.settle(&agent.place);
    host.end_lease(&agent);
    host.settle(&agent.place);
    assert_eq!(
        (code_of(&host, &agent.place), spent(&host)),
        ((StageState::NeverBegun, 1, Some("work-1".into())), true),
        "code, and whether work-1 is spent"
    );
}

#[test]
fn a_late_limit_that_only_a_look_heard_goes_on_at_the_next_watch_settle() {
    // The agent-observation spec's "A limit whose ask for a settle is lost":
    // the stage's stall is recorded, so nothing else of the place is
    // pending; a look takes the limit in and nobody asks for its settle. The
    // settle of the pending places starts code under work-2
    // (a-settle-reads-only-the-places-where-something-is-pending).
    let host = Host::new("lost-ask");
    let (agent, env) = leased_under_work_1(&host);
    host.end_lease(&agent);
    host.settle(&agent.place);
    host.world.host.advance(flume_seams::STALL_AFTER + 1);
    host.engine().settle_every(60);
    host.engine().settle_every(60);
    leave_each(&host, &agent, &env, stopped_at_its_limit(&agent));
    host.take_in();
    assert!(spent(&host), "work-1 is not spent");
    host.engine().settle_every(60);
    assert_eq!(
        code_of(&host, &agent.place),
        (StageState::Starting, 2, Some("work-2".into())),
        "code after the watch's settle"
    );
}

#[test]
fn a_retried_start_that_stops_short_at_once_is_heard_the_first_time() {
    // The caller-acts spec's "A stop-short before the receipt is taken in":
    // the receipt of a retried start's prompt stands in the place's folder,
    // taken in by nothing, when its agent runs `flume needs`
    // (an-agent-stops-short-only-through-flume-with-its-starts-secret).
    let host = Host::new("needs-at-once");
    let prompt = format!("{PROMPT}{{{{#words}}}} {{{{words}}}}{{{{/words}}}}");
    let code = stage("code", Some(Deliverable::Commits), &prompt);
    let kinds = vec![kind("fix", false, vec![code])];
    host.world.kinds.set_kinds(REPOSITORY, kinds);
    let (first, env) = leased_under_work_1(&host);
    host.end_lease(&first);
    host.settle(&first.place);
    let id = PlaceId::new(&first.place);
    let words = "Keep the old name.".to_string();
    let again = host
        .engine()
        .retry(&id, flume_core::Retry::Current, Some(words), false);
    assert!(again.refusal().is_none(), "{again:?}");
    let agent = host.agent(&first.place);
    host.hold_lease(&agent);
    let mut said = agent.env();
    said.extend(
        env.into_iter()
            .filter(|(name, _)| name == "CLAUDE_CONFIG_DIR"),
    );
    let [started, received, ..] = stopped_at_its_limit(&agent);
    leave_each(&host, &agent, &said, [started, received]);
    let kind = flume_seams::StopKind::NeedsAnswer;
    let answer = host
        .engine()
        .needs(&agent.identity, &agent.secret, "which way?", kind);
    assert!(answer.refusal().is_none(), "{answer:?}");
    let held = host.engine().held(&id).expect("the place's state");
    let stage = &held.state.stages[0];
    let start = stage.start.as_ref().expect("code's start");
    assert_eq!(
        (stage.state, start.n, &stage.untaken),
        (StageState::EndedShort, 2, &None)
    );
    assert!(start.prompt.received_at.is_some(), "its prompt's receipt");
}

#[test]
fn an_exit_of_an_agent_that_left_nothing_is_never_begun() {
    // The agent-observation spec's "An exit with nothing left": an agent
    // that said it started and exits with no message of its prompt had not
    // begun, and its stage waits on its caller (never-begun).
    let host = Host::new("left-nothing");
    let (agent, env) = leased_under_work_1(&host);
    let [(event, input), ..] = stopped_at_its_limit(&agent);
    host.hook_in(&agent, event, input, &env);
    assert_eq!(code_of(&host, &agent.place).0, StageState::Starting);
    host.end_lease(&agent);
    host.settle(&agent.place);
    assert_eq!(
        code_of(&host, &agent.place),
        (StageState::NeverBegun, 1, Some("work-1".into())),
        "code after the exit"
    );
}

/// Fills the transcript at `path` to `length` bytes with one record of
/// the program's own.
fn fill_to(path: &Path, length: usize) {
    let mut text = std::fs::read_to_string(path).expect("the transcript");
    let pad = length - text.len() - r#"{"type":"system","content":""}"#.len() - 1;
    text.push_str(&format!(
        "{}\n",
        json!({ "type": "system", "content": "x".repeat(pad) })
    ));
    std::fs::write(path, &text).expect("the transcript");
    assert_eq!(text.len(), length);
}

#[test]
fn the_stop_check_sends_back_then_lets_the_stop_through() {
    // The agent tries to stop with nothing made, and the stop is blocked
    // with words naming commits and `flume needs`
    // (the-stop-check-sends-back-an-agent-that-would-go-quiet-with-nothing-done-and-nothing-said).
    // It commits; the next stop is let through, and once its session
    // ended, and the lease its printed line holds with it, a settle ends
    // the code stage at its deliverable and starts the next
    // (a-delivered-stage-ends-once-its-agent-is-quiet-and-the-next-stage-follows;
    // an-agent-lives-until-its-machine-sends-its-exit).
    // That the stop asks flume host to settle is hooks_claude's
    // the_stop_asks_flume_host_and_leaves_no_process.
    let host = Host::new("stop");
    let agent = host.launch("fix");
    host.hold_lease(&agent);
    host.hook(&agent, "session-start", json!({ "source": "startup" }));
    host.hook(
        &agent,
        "user-prompt-submit",
        json!({ "prompt": agent.prompt }),
    );
    assert!(agent.prompt.contains("flume needs"), "{}", agent.prompt);
    let ran = host.hook(&agent, "stop", json!({ "stop_hook_active": false }));
    let answer = decision(&ran).expect("the stop blocked");
    assert_eq!(answer["decision"], "block");
    let reason = answer["reason"].as_str().unwrap_or_default();
    assert!(reason.contains("commits"), "{reason}");
    assert!(reason.contains("flume needs"), "{reason}");

    host.world.commit("fix/one", &["parser.rs"]);
    let ran = host.hook(&agent, "stop", json!({ "stop_hook_active": true }));
    assert_eq!(decision(&ran), None, "a stop with the deliverable made");
    host.hook(
        &agent,
        "session-end",
        json!({ "reason": "prompt_input_exit" }),
    );
    host.end_lease(&agent);
    host.settle(&agent.place);
    let status = host.status(&agent.place);
    let place = &status["places"][0];
    assert_eq!(place["current"], "review", "{status}");
    assert_eq!(place["stages"][0]["state"], "delivered", "{status}");
}

#[test]
fn the_status_line_of_a_code_agent() {
    // In a code agent's session the hook prints the place's line asked
    // alone, one line, the same as status --line, and a session under an
    // identity that is not the stage's live start says so
    // (each-surface-answers-from-one-core-in-one-form-that-only-gains-fields).
    let host = Host::new("status-line");
    let agent = host.launch("fix");
    let line = host.line(&agent.place);
    assert_eq!(line, "fix--one · fix@1 · code · run 1 · starting");
    assert_eq!(host.status_line(&agent.env()), line);

    // Begun once a settle reads the started ack and the prompt received.
    // The printed command reads no agent's state, so the line says flume
    // could not read it rather than that it works
    // (flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
    host.hook(&agent, "session-start", json!({ "source": "startup" }));
    first_prompt(&host, &agent, None);
    host.settle(&agent.place);
    assert_eq!(
        host.status_line(&agent.env()),
        "fix--one · fix@1 · code · run 1 · agent unread"
    );

    let mut later = agent.env();
    later[0].1 = agent.identity.replace(":code:1", ":code:2");
    assert_ne!(later[0].1, agent.identity, "another start's identity");
    assert_eq!(
        host.status_line(&later),
        "fix--one · fix@1 · code · run 1 · agent unread · this session is not its agent"
    );
}

#[test]
fn the_status_line_outside_an_agent_flume_started() {
    // Outside an agent flume started, or for a place the core cannot
    // read, it prints nothing.
    let host = Host::new("status-line-outside");
    let agent = host.launch("fix");
    assert_eq!(host.status_line(&[]), "");
    let env = agent.env();
    let without = |name: &str| -> Vec<(String, String)> {
        env.iter()
            .filter(|(given, _)| given != name)
            .cloned()
            .collect()
    };
    assert_eq!(host.status_line(&without("FLUME_PLACE")), "");
    assert_eq!(host.status_line(&without("FLUME_AGENT")), "");
    let mut gone = agent.env();
    gone[2].1 = format!("{}-gone", agent.place);
    assert_eq!(host.status_line(&gone), "");
    let mut unspelled = agent.env();
    unspelled[0].1 = "not-an-identity".into();
    assert_eq!(host.status_line(&unspelled), "");
}

#[test]
fn the_status_line_writes_nothing() {
    // Ten runs in a code agent's environment leave every file under the
    // scratch state directory as it was, the place's held state at its
    // version among them
    // (status-reads-each-fact-where-it-lives-and-changes-nothing).
    let host = Host::new("status-line-reads");
    let agent = host.launch("fix");
    host.hook(&agent, "session-start", json!({ "source": "startup" }));
    let before = host.state();
    for _ in 0..10 {
        assert!(host.status_line(&agent.env()).starts_with("fix--one · "));
    }
    assert_eq!(host.state(), before, "status-line wrote flume's state");
}

#[test]
fn a_carried_start_in_another_session() {
    // The hook runs for a start whose record names the session it
    // resumes, its input naming another: no started ack is written, the
    // agent's word says it came up in another session and names neither,
    // and a settle of the place reads it. The record keeps the session the
    // agent runs and its transcript, as every such word does, for reading
    // its own work
    // (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
    let host = Host::new("carried-elsewhere");
    let carried = carried(&host);
    let other = "9b1f6a2e-0c4d-4e8f-a1b2-c3d4e5f60718";
    let transcript = carried.transcript.with_file_name(format!("{other}.jsonl"));
    std::fs::write(&transcript, fixture("session.jsonl")).expect("its transcript");
    let ran = host.hook_in(
        &carried.agent,
        "session-start",
        json!({ "source": "resume", "session_id": other, "transcript_path": transcript }),
        &carried.env,
    );
    assert_eq!(decision(&ran), None);
    let record = host.record(&carried.agent);
    assert!(record.started().is_none(), "a started ack was written");
    let word = record
        .unsettled()
        .expect("the word that it began otherwise");
    assert!(word.unsettled.session, "{word:?}");
    assert!(
        word.unsettled.missing.is_empty()
            && word.unsettled.different.is_empty()
            && !word.unsettled.program
            && word.unsettled.mode.is_none(),
        "{word:?}"
    );
    let words = word.unsettled.words();
    assert!(
        !words.contains(SESSION) && !words.contains(other),
        "{words}"
    );
    let written =
        std::fs::read_to_string(record.dir().join("unsettled.json")).expect("the word as written");
    assert!(
        !written.contains(SESSION),
        "the resumed session in {written}"
    );
    let read = unsettled_read(&host, &carried.agent.place);
    assert_eq!(read["session"], true, "{read}");
    assert_eq!(read["start"], 2, "{read}");
    let read = read.to_string();
    assert!(!read.contains(SESSION) && !read.contains(other), "{read}");
}

#[test]
fn a_start_that_resumes_nothing() {
    // The hook runs for a start whose record names no session: it compares
    // none, and acks on the program and the variables as before, whatever
    // session its input names.
    let host = Host::new("resumes-nothing");
    let agent = host.launch("fix");
    host.hook(
        &agent,
        "session-start",
        json!({ "source": "startup", "session_id": "a-session-of-its-own" }),
    );
    let record = host.record(&agent);
    let started = record.started().expect("the started ack");
    assert_eq!(started.session_id, "a-session-of-its-own");
    assert!(record.unsettled().is_none());
}

#[test]
fn a_carried_starts_length_kept_at_a_compaction() {
    // The hook acks a carried start whose transcript holds 4,096 bytes,
    // and the ack records 4,096; the start compacts, its transcript grows
    // and SessionStart runs again with `source` `compact`: the ack still
    // records 4,096.
    let host = Host::new("carried-length");
    let carried = carried(&host);
    fill_to(&carried.transcript, 4096);
    let ran = host.hook_in(
        &carried.agent,
        "session-start",
        json!({ "source": "resume", "transcript_path": carried.transcript }),
        &carried.env,
    );
    assert_eq!(decision(&ran), None);
    assert_eq!(host.agent_status(&carried.agent.place)["started"], "yes");
    let record = host.record(&carried.agent);
    let started = record.started().expect("the started ack");
    assert_eq!((started.session_id.as_str(), started.from), (SESSION, 4096));

    let mut text = std::fs::read_to_string(&carried.transcript).expect("the transcript");
    text.push_str(&fixture("session.jsonl"));
    std::fs::write(&carried.transcript, text).expect("the transcript grown");
    host.hook_in(
        &carried.agent,
        "session-start",
        json!({ "source": "compact", "transcript_path": carried.transcript }),
        &carried.env,
    );
    let started = record.started().expect("the started ack");
    assert_eq!(started.source, "compact");
    assert_eq!(started.from, 4096, "{started:?}");
}

#[test]
fn a_report_of_the_windows_is_the_accounts_reading() {
    // A report under an account: the hook keeps the report beside the
    // start's record and the core takes it as work-1's reading, from the
    // code agent's identity and the session its started ack names, a use
    // past 100 read as 100, which status gives fresh
    // (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).
    let host = Host::new("usage-account");
    let (agent, env) = started_under_work_1(&host);
    let seventeen = now() + 3 * 3600;
    let before = now();
    host.usage(
        &env,
        json!([
            {"kind": "five_hour", "percentUsed": 42, "resetsAt": rfc3339_of(seventeen)},
            {"kind": "seven_day", "percentUsed": 107.5},
        ]),
    );
    let after = now();
    let document = host.work_1_document().expect("work-1's document");
    let reading = &document["reading"];
    let taken_at = reading["taken_at"].as_str().expect("taken_at");
    let taken = rfc3339_read(taken_at).expect("RFC 3339");
    assert!((before..=after).contains(&taken), "{document}");
    assert_eq!(reading["agent"], json!(agent.identity), "{document}");
    assert_eq!(reading["session"], json!(SESSION), "{document}");
    assert_eq!(
        reading["windows"],
        json!([
            {"name": "five_hour", "used": 42, "resets_at": rfc3339_of(seventeen)},
            {"name": "seven_day", "used": 100},
        ]),
        "{document}"
    );
    assert!(
        host.record(&agent).dir().join("windows.json").is_file(),
        "the report kept beside the start's record"
    );
    let answer: Value =
        serde_json::from_str(&host.engine().status(None).to_json()).expect("the status's JSON");
    let account = &answer["status"]["host"]["pools"][0]["accounts"][0];
    assert_eq!(account["name"], "work-1", "{answer}");
    assert_eq!(account["reading"]["fresh"], true, "{answer}");
    assert_eq!(
        account["reading"]["agent"],
        json!(agent.identity),
        "{answer}"
    );
    assert_eq!(account["reading"]["read_at"], json!(taken), "{answer}");
}

#[test]
fn a_window_in_no_form_keeps_nothing() {
    // A report holding a window in no form the hook reads keeps nothing:
    // the report beside the start's record and work-1's reading stand.
    let host = Host::new("usage-no-form");
    let (agent, env) = started_under_work_1(&host);
    host.usage(&env, json!([{"kind": "five_hour", "percentUsed": 30}]));
    let standing = host.work_1_document().expect("work-1's document");
    let windows = host.record(&agent).dir().join("windows.json");
    let kept = std::fs::read(&windows).expect("the report kept");
    for window in [
        json!({"percentUsed": 42}),
        json!({"kind": "five_hour", "percentUsed": "42%"}),
        json!({"kind": "five_hour", "percentUsed": 42, "resetsAt": "at five"}),
    ] {
        host.usage(
            &env,
            json!([{"kind": "seven_day", "percentUsed": 18}, window]),
        );
        assert_eq!(
            host.work_1_document().as_ref(),
            Some(&standing),
            "work-1's reading after {window}"
        );
        assert_eq!(
            std::fs::read(&windows).expect("the report kept"),
            kept,
            "the report kept after {window}"
        );
    }
}

#[test]
fn a_report_under_no_account_writes_no_accounts_document() {
    // A start under no account: the report is kept beside the start's
    // record, and no account's document is written.
    let host = Host::new("usage-no-account");
    let agent = host.launch("fix");
    host.hook(&agent, "session-start", json!({ "source": "startup" }));
    host.usage(
        &agent.env(),
        json!([{"kind": "five_hour", "percentUsed": 42}]),
    );
    assert!(
        host.record(&agent).dir().join("windows.json").is_file(),
        "the report kept beside the start's record"
    );
    let records = host.world.drives.host_records();
    let of_an_account: Vec<_> = records
        .own_records(0)
        .expect("the computer's own events")
        .into_iter()
        .filter(|(_, event)| {
            matches!(
                event,
                host_store::Event::AccountRead(_) | host_store::Event::AccountSpent(_)
            )
        })
        .collect();
    assert!(of_an_account.is_empty(), "{of_an_account:?}");
}

#[test]
fn hook_usage_outside_a_session_flume_started_writes_nothing() {
    // Outside a session flume started, with no FLUME_AGENT and no
    // FLUME_SECRET, the hook prints nothing and every file under the state
    // directory is as it was.
    let host = Host::new("usage-outside");
    let agent = host.launch("fix");
    host.hook(&agent, "session-start", json!({ "source": "startup" }));
    let before = host.state();
    let env: Vec<(String, String)> = agent
        .env()
        .into_iter()
        .filter(|(name, _)| name != "FLUME_AGENT" && name != "FLUME_SECRET")
        .collect();
    host.usage(&env, json!([{"kind": "five_hour", "percentUsed": 42}]));
    host.usage(&[], json!([{"kind": "five_hour", "percentUsed": 42}]));
    assert_eq!(host.state(), before, "hook usage wrote flume's state");
}

#[test]
fn a_sessions_start_is_given_what_waits_on_it() {
    // SessionStart in a session flume did not start gives, as its added
    // context, the words of what waits on the session the terminal names,
    // collected by its inbox, which hands each end to it by session_start
    // and confirms it on receipt
    // (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
    // The next start is given nothing pending, as is a session nothing
    // waits on, a subagent's start, and a start where the core cannot be
    // built. What the words say is the end-delivery scenarios'.
    use flume_conformance::engine::caller_waits::construct_asks;
    let world = World::new();
    world.terminal.set_session(Some("ops"));
    world.host.set_recipient(None);
    construct_asks(&world, "plan", &["ops"], None).expect("construct asks ops");
    let start = |input: Value| {
        hook::hook(
            "session-start",
            &input.to_string(),
            &Start::default(),
            &|| Ok(world.engine()),
        )
    };
    let context = |out: String| -> Option<String> {
        decision(&out).map(|output| {
            assert_eq!(
                output["hookSpecificOutput"]["hookEventName"], "SessionStart",
                "{output}"
            );
            output["hookSpecificOutput"]["additionalContext"]
                .as_str()
                .expect("the added context")
                .to_string()
        })
    };
    let words = context(start(json!({ "source": "startup" }))).expect("the words given");
    for said in [
        "Its stop-short stage/construct/1/ended-short needs an answer:",
        "Ends delivered to this session now",
        "[stage/construct/1/ended-short]",
    ] {
        assert!(words.contains(said), "{said:?} not in:\n{words}");
    }
    let status: Value = serde_json::from_str(
        &world
            .engine()
            .status(Some(&World::id("change", "plan")))
            .to_json(),
    )
    .expect("the status's JSON");
    let end = status["status"]["places"][0]["ends"]
        .as_array()
        .expect("ends")
        .iter()
        .find(|end| end["key"] == "stage/construct/1/ended-short")
        .unwrap_or_else(|| panic!("no stop-short: {status}"))
        .clone();
    let handed: Vec<&str> = end["deliveries"]
        .as_array()
        .expect("deliveries")
        .iter()
        .filter(|delivery| delivery["recipient"] == "ops")
        .filter_map(|delivery| delivery["by"].as_str())
        .collect();
    assert!(handed.contains(&"session_start"), "{end}");
    assert!(
        end["confirmed"]
            .as_array()
            .expect("confirmed")
            .iter()
            .any(|confirmed| confirmed["recipient"] == "ops"),
        "{end}"
    );
    let again = context(start(json!({ "source": "startup" }))).unwrap_or_default();
    assert!(
        !again.contains("Ends delivered to this session now"),
        "{again}"
    );

    assert_eq!(
        start(json!({ "source": "startup", "agent_id": "a1b2" })),
        "",
        "a subagent's start"
    );
    world.terminal.set_session(Some("lead"));
    assert_eq!(context(start(json!({ "source": "startup" }))), None);
    assert_eq!(
        hook::hook("session-start", "{}", &Start::default(), &|| Err(
            "the host's configuration cannot be read".into()
        ),),
        ""
    );
}

#[test]
fn a_prompt_while_a_question_is_open_comes_with_the_ways_to_take_it() {
    // A prompt that a person typed while the agent's question is open comes
    // to it with the question's key and the prompt's own, and flume host is
    // asked by that key alone, so nothing it hears holds a word that was
    // typed
    // (words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them).
    let host = Host::new("typed");
    let agent = host.launch("fix");
    host.hold_lease(&agent);
    host.hook(&agent, "session-start", json!({ "source": "startup" }));
    let prompt = |words: &str| json!({ "prompt": words });
    host.hook(&agent, "user-prompt-submit", prompt(&agent.prompt));
    host.settle(&agent.place);
    let env: BTreeMap<String, String> = agent.env().iter().cloned().collect();
    let start = Start::of(env, Some(host.path("bin/claude")));
    let asked = std::cell::RefCell::new(vec![]);
    let typed = |words: &str| {
        let input = whole(&agent, "user-prompt-submit", prompt(words));
        hook::hook_asking("user-prompt-submit", &input, &start, &|given| {
            asked.borrow_mut().push(given.to_string());
            hook::answered("user-prompt-submit", given, &start, &|| Ok(host.engine()))
        })
    };
    // Before it asked anything, a prompt waits on nothing.
    assert_eq!(typed("Use zebra.md."), "");
    assert!(asked.borrow().is_empty(), "{asked:?}");

    // It asks under a terminal that hands a running agent words, which the
    // printed command does not, so its agent is kept open. Its agent works
    // in that terminal, since the ask first settles the place, which ends
    // the start of an agent that its terminal does not hold.
    let resolver = &host.world.resolver;
    let terminal = &host.world.terminal;
    let who = World::identity("fix", "one", "code", 1);
    assert_eq!(who.to_string(), agent.identity);
    let place = PlaceRef {
        location: agent.place.clone(),
        repository: REPOSITORY.into(),
        branch: agent.branch.clone().unwrap_or_default(),
        base: "main".into(),
        drive: LOCAL_DRIVE.into(),
    };
    let folder = host.folder(&agent.place);
    let command = AgentCommand::default();
    terminal.comes_up(AgentState::Working);
    let opened = terminal.open(&place, &folder, &command, &who, &OpenIn::Own, None);
    assert!(matches!(opened, Opened::Opened { .. }), "{opened:?}");
    resolver.with_terminal("printed", terminal.clone());
    let needs = host.engine().needs(
        &agent.identity,
        &agent.secret,
        "Which file holds the log?",
        StopKind::NeedsAnswer,
    );
    assert_eq!(needs.refusal(), None);
    resolver.with_terminal("printed", host.printed.clone());
    let ran = typed("Use  zebra.md,\nplease.");
    let key = digest("Use zebra.md, please.");
    assert_eq!(asked.borrow().as_slice(), std::slice::from_ref(&key));
    let answer = decision(&ran).expect("the prompt's context");
    let given = &answer["hookSpecificOutput"];
    assert_eq!(given["hookEventName"], "UserPromptSubmit");
    let words = given["additionalContext"].as_str().unwrap_or_default();
    for said in ["stage/code/1/ended-short", &key[..12], "flume answered"] {
        assert!(words.contains(said), "no {said:?} in {words}");
    }
    assert!(!words.contains("zebra"), "{words}");

    // A line of the session's inbox and a task's end are no person's.
    for sent in [
        "<cross-session-message from=\"flume\">\nlook\n</cross-session-message>",
        "<task-notification><task-id>b1</task-id></task-notification>",
    ] {
        assert_eq!(typed(sent), "");
    }
    assert_eq!(asked.borrow().len(), 1, "{asked:?}");
    // Neither the place's folder nor its store keeps the words.
    for (path, text) in host.state() {
        let text = String::from_utf8_lossy(&text);
        assert!(!text.contains("zebra"), "{path:?}");
    }
}
