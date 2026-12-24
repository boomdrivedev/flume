//! `flume hook <event>` and `flume ack started|received`: what each of
//! the plugin's hooks does with the input Claude Code 2.1.322 hands it on
//! standard input, in an agent flume started, whose environment names its
//! start (`FLUME_AGENT`), the start's secret, its place and its stage.
//! SessionStart compares the agent's program, its environment and, for a
//! start that resumes a session, the session it runs with its start's
//! record before it acks. UserPromptSubmit, at the start's first prompt,
//! compares the mode its session runs in, which 2.1.322 gives no
//! SessionStart input, and blocks the prompt when it is another
//! (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
//! Both read that record from the file `FLUME_RECORD` names, and ask flume
//! host nothing where the agent matches.
//! The plugin's module runs `usage` with each report of the program's
//! usage windows, which it keeps beside the start's record and has the
//! core take as the account's reading ([`windows`];
//! an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).
//! StopFailure records the failed turn, which the next prompt's received
//! ack clears, and asks flume host to settle the place at once.
//! Outside such an agent every hook does nothing but SessionStart, which
//! runs `flume inbox` as the session the terminal names and gives the
//! agent what waits on it
//! (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
//! PreToolUse's guard acts only in a place's own session, whose start
//! names the place's branch (`FLUME_BRANCH`), never in a standing role's,
//! whose place has none; it is the early word, and sluice refuses whatever
//! passes it, a submit from a place's worktree that flume host did not
//! send (a-worktree-names-its-one-submitter).
//! In that session it refuses a call to a remote too, where the host's
//! fetcher names a refresh, whatever the place's binding names: the
//! host's fetcher alone calls the remote there. The refusal names the
//! place's merge queue's refresh and each copy's age where its merge queue
//! names a refresh, else the host's fetcher's. Where the host's fetcher is
//! flume's own, or no core with a host's fetcher is built, the call goes
//! (an-agent-in-a-place-calls-no-git-remote-where-sluice-runs,
//! flume-reads-whether-a-host-runs-sluice-from-one-fact).
//! A hook never fails and never holds up a start or a turn: what
//! it cannot do it leaves undone, and it always exits 0; it answers only
//! through the JSON Claude Code reads, a refused command's reason, a
//! blocked prompt's or a stop's.

use super::record::{self, Asking, Failure, Record, Started};
use super::{
    as_received, collapsed, digest, guard, mode, status_line, transcript, windows, wrapper, AGENT,
    BRANCH, PLACE, SECRET, STAGE,
};
use crate::commands::print::copies_lines;
use crate::host::process::{parent_executable, program_path};
use flume_core::{
    read_record, variable_digest, Answer, CopiesStatus, Engine, Refresh, RECORD_VARIABLE,
};
use flume_seams::{ModeBegan, PlaceId, Secret, StartRecord, Unsettled};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The variable Claude Code gives a hook naming the plugin's own
/// directory.
pub const PLUGIN_ROOT: &str = "CLAUDE_PLUGIN_ROOT";

/// The word `flume hook` takes from the deliver part of the plugin's hooks module, which
/// runs it at the session's start, at each turn's end and on an idle
/// clock: no event of Claude Code's, and it reads no input
/// (a-roles-deliveries-wait-at-its-address-and-reach-its-session-as-one-batch).
pub const DELIVER: &str = "deliver";

/// The hooks' events, by the word `flume hook` takes for each and the
/// event Claude Code names.
pub const EVENTS: [(&str, &str); 8] = [
    ("session-start", "SessionStart"),
    ("user-prompt-submit", "UserPromptSubmit"),
    ("pre-tool-use", "PreToolUse"),
    ("permission-request", "PermissionRequest"),
    ("post-tool-use", "PostToolUse"),
    ("stop", "Stop"),
    ("stop-failure", "StopFailure"),
    ("session-end", "SessionEnd"),
];

/// The source fragments of the pinned release the hooks rest on, each
/// named and as the release's program holds it: the input every hook is
/// built on, its session and its transcript; each event's input, with the
/// fields the hooks read and, for SessionStart, StopFailure and
/// SessionEnd, no mode; the answers the hooks give as the release reads
/// them, a SessionStart's context and a PreToolUse's refusal, a block
/// being [`mode`]'s; and the input of `ExitPlanMode`, which the asking
/// mark keeps, its plan and its plan's file
/// (the-agent-seam-answers-from-the-programs-own-record-or-says-unknown).
pub fn fragments() -> Vec<(&'static str, String)> {
    vec![
        (
            "the input every hook is built on, its session and its transcript",
            "return{session_id:e.id,transcript_path:q()?\"\":hm(e.id),cwd:V,".into(),
        ),
        (
            "SessionStart's input, its source and no mode",
            "{...Ip(Ee,by()),hook_event_name:\"SessionStart\",source:n,".into(),
        ),
        (
            "PreToolUse's input, its tool, the tool's input and its call",
            "{...Ip(s.session,by(),h,s),hook_event_name:\"PreToolUse\",tool_name:e,tool_input:r,tool_use_id:n,".into(),
        ),
        (
            "PermissionRequest's input, its tool and the tool's input",
            "{...Ip(s.session,by(),h,s),hook_event_name:\"PermissionRequest\",tool_name:e,tool_input:r,".into(),
        ),
        (
            "PostToolUse's input, its tool, the tool's input and its call",
            "{...Ip(h.session,by(),y,h),hook_event_name:\"PostToolUse\",tool_name:e,tool_input:r,tool_response:s,tool_use_id:n,".into(),
        ),
        (
            "Stop's input, whether a stop hook already blocked it",
            "{...Ae,hook_event_name:\"Stop\",stop_hook_active:s,last_assistant_message:Te,".into(),
        ),
        (
            "StopFailure's input, its error and its words, and no mode",
            "{...Ip(n.session,by(),void 0,n),hook_event_name:\"StopFailure\",error:h,error_details:e.errorDetails,last_assistant_message:s}".into(),
        ),
        (
            "SessionEnd's input, its reason and no mode",
            "{...Ip(e,by()),hook_event_name:\"SessionEnd\",reason:n}".into(),
        ),
        (
            "a SessionStart hook's context given the session",
            "case\"SessionStart\":if(Y.additionalContext=e.hookSpecificOutput.additionalContext,".into(),
        ),
        (
            "a PreToolUse hook's refusal, its reason the tool's error",
            "case\"deny\":Y.permissionBehavior=\"deny\",Y.blockingError={blockingError:e.hookSpecificOutput.permissionDecisionReason||e.reason||\"Blocked by hook\",command:n};break;".into(),
        ),
        (
            "ExitPlanMode's input, its plan and its plan's file",
            "plan:o().optional().describe(\"The plan content (injected by normalizeToolInput from disk)\"),planFilePath:o().optional().describe(\"The plan file path (injected by normalizeToolInput)\")".into(),
        ),
    ]
}

/// What the agent's environment says of its start, with the environment
/// itself and the program the hook's parent runs, which the started ack
/// compares with the start's record
/// (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
#[derive(Clone, Debug, Default)]
pub struct Start {
    pub agent: Option<String>,
    pub secret: Option<String>,
    pub place: Option<String>,
    pub stage: Option<String>,
    /// The place's branch, which the agent's command names only where the
    /// place has one: none in a standing role's session, which the guard
    /// leaves alone (a-worktree-names-its-one-submitter).
    pub branch: Option<String>,
    /// The file of the start's record; none in an agent an earlier flume
    /// started.
    pub record_file: Option<String>,
    /// The plugin's own directory, whose manifest names its version.
    pub plugin_root: Option<PathBuf>,
    /// Every variable of the hook's environment.
    pub env: BTreeMap<String, String>,
    /// The program the hook's parent runs; none where it cannot be read.
    pub ran: Option<PathBuf>,
    /// The socket the host's flume host answers on, as the environment
    /// names it; none where it names none.
    pub host: Option<PathBuf>,
}

impl Start {
    /// The start the environment `env` names, the hook's parent running
    /// `ran`.
    pub fn of(env: BTreeMap<String, String>, ran: Option<PathBuf>) -> Start {
        let variable = |name: &str| env.get(name).filter(|value| !value.is_empty()).cloned();
        Start {
            agent: variable(AGENT),
            secret: variable(SECRET),
            place: variable(PLACE),
            stage: variable(STAGE),
            branch: variable(BRANCH),
            record_file: variable(RECORD_VARIABLE),
            plugin_root: variable(PLUGIN_ROOT).map(PathBuf::from),
            host: crate::served::socket_from(|name| env.get(name).map(std::ffi::OsString::from))
                .ok(),
            env,
            ran,
        }
    }

    /// The start this process's environment names, under its parent.
    pub fn of_process() -> Start {
        Start::of(
            std::env::vars_os()
                .map(|(name, value)| {
                    (
                        name.to_string_lossy().into_owned(),
                        value.to_string_lossy().into_owned(),
                    )
                })
                .collect(),
            parent_executable(),
        )
    }

    /// The plugin's version, as its manifest gives it, the revision of the
    /// binary that wrote it; none where it cannot be read.
    pub fn plugin_version(&self) -> String {
        self.plugin_root
            .as_ref()
            .and_then(|root| std::fs::read_to_string(root.join(".claude-plugin/plugin.json")).ok())
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .and_then(|manifest| manifest["version"].as_str().map(str::to_string))
            .unwrap_or_default()
    }

    /// The start's record, the folder found through the core with the
    /// start's secret.
    fn record(&self, build: &dyn Fn() -> Result<Engine, String>) -> Result<Record, String> {
        self.record_in(&build()?)
    }

    /// The start's record, the folder found through `core` with the
    /// start's secret.
    fn record_in(&self, core: &Engine) -> Result<Record, String> {
        let (Some(agent), Some(secret)) = (&self.agent, &self.secret) else {
            return Err(format!(
                "this agent was not started by flume: {AGENT} or {SECRET} is not set"
            ));
        };
        let folder = core.agent_folder(agent, secret)?;
        Ok(Record::named(&folder, agent))
    }
}

/// The place's own folder and the record of the start `agent`, whose
/// secret is `secret`, for the acks. They come from the file that the
/// environment names, which asks flume host nothing, so an agent that is
/// up says so also where flume host is slow or away. A file that cannot be
/// read, or that is not this start's, refuses the ack: a start whose place
/// was tidied is over. Only where the environment names no file is the
/// core built, which reaches flume host first
/// (flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it,
/// each-command-of-flume-asks-flume-host).
fn recorded(
    start: &Start,
    agent: &str,
    secret: &str,
    build: &dyn Fn() -> Result<Engine, String>,
) -> Result<(String, StartRecord), String> {
    match &start.record_file {
        Some(file) => read_record(file, agent, &Secret(secret.to_string())),
        None => build()?.start_record(agent, secret),
    }
}

/// How this process began otherwise than the start's record says its
/// agent runs: each variable the record names that `variable` finds
/// unset, each whose digest keyed by `secret` differs, by name alone,
/// whether `ran`, the program this process's parent runs, is none of the
/// files that count as the program the record names, found on `path` as
/// the command finds it: the file, the program its nix wrapper runs in its
/// place, which the start runs, and each file that one's nix wrappers run
/// in its place, every level ([`wrapper::counted`]); and whether
/// `session`, the session it runs, is another than the one the record
/// names it resumes. The program is compared only where both are read,
/// and the session only where the record names one
/// (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
pub fn compare(
    recorded: &StartRecord,
    secret: &Secret,
    variable: impl Fn(&str) -> Option<String>,
    ran: Option<&Path>,
    path: &str,
    session: &str,
) -> Unsettled {
    let mut unsettled = Unsettled::default();
    for (name, digest) in &recorded.env {
        match variable(name) {
            None => unsettled.missing.push(name.clone()),
            Some(value) if &variable_digest(secret, name, &value) != digest => {
                unsettled.different.push(name.clone());
            }
            Some(_) => {}
        }
    }
    let counted = program_path(&recorded.program, path).map(|file| wrapper::counted(&file));
    if let (Some(counted), Some(ran)) = (counted, ran) {
        let ran = ran.canonicalize().unwrap_or_else(|_| ran.to_path_buf());
        unsettled.program = !counted.contains(&ran);
    }
    unsettled.session = recorded
        .session
        .as_ref()
        .is_some_and(|resumed| resumed != session);
    unsettled
}

/// The mode asked and the mode begun, where the start's record names a
/// mode and `began`, the mode the session runs in as the program names it,
/// read through [`mode::began`], is another or none; none where they
/// match or the record names no mode
/// (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
pub fn compare_mode(recorded: &StartRecord, began: Option<&str>) -> Option<ModeBegan> {
    let asked = recorded.mode.as_ref()?;
    let began = began.map(mode::began);
    (began != Some(asked.as_str())).then(|| ModeBegan {
        asked: asked.clone(),
        began: began.map(str::to_string),
    })
}

/// The started ack: the start's session, its transcript, how it began, the
/// plugin's version and the transcript's length now, which an ack already
/// written keeps ([`Record::ack_started`]), taken only with the start's
/// secret and only where this process's parent runs the program the
/// start's record names, every variable the record names matches it and,
/// where the record names the session the start resumes, the session is
/// that one; it clears the asking mark.
/// The mode is compared at the start's first prompt ([`ack_received`]),
/// since 2.1.322 gives a SessionStart input none. Where anything differs
/// it is not taken: the agent's record says what differed, a variable by
/// name alone, and flume host is asked to settle the place, which ends
/// the agent once quiet and starts its stage afresh
/// (flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it).
pub fn ack_started(
    start: &Start,
    started: &Started,
    build: &dyn Fn() -> Result<Engine, String>,
) -> Result<String, String> {
    let (Some(agent), Some(secret)) = (&start.agent, &start.secret) else {
        return Err(format!(
            "this agent was not started by flume: {AGENT} or {SECRET} is not set"
        ));
    };
    let (folder, recorded) = recorded(start, agent, secret, build)?;
    let record = Record::named(&folder, agent);
    let unsettled = compare(
        &recorded,
        &Secret(secret.clone()),
        |name| start.env.get(name).cloned(),
        start.ran.as_deref(),
        start.env.get("PATH").map_or("", String::as_str),
        &started.session_id,
    );
    if unsettled != Unsettled::default() {
        return Err(began_otherwise(
            start,
            &record,
            unsettled,
            &started.session_id,
            &started.transcript_path,
        ));
    }
    let started = Started {
        from: transcript::length(Path::new(&started.transcript_path)),
        ..started.clone()
    };
    record
        .ack_started(&started)
        .and_then(|()| record.clear_asking())
        .map_err(|error| format!("{}: {error}", record.dir().display()))?;
    Ok(format!("{agent} started in session {}", started.session_id))
}

/// Why a received ack was not taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unacked {
    /// The start's first prompt came in another mode than its start
    /// asked: the agent is not its stage's, and the prompt is held back
    /// with these words.
    Mode(String),
    /// The ack could not be taken: no start, no secret, or no record.
    Failed(String),
}

impl Unacked {
    pub fn words(self) -> String {
        match self {
            Unacked::Mode(words) | Unacked::Failed(words) => words,
        }
    }
}

/// The received ack: the submitted prompt's digest, its paste tags taken
/// off ([`as_received`]), taken only with the start's secret; it clears
/// the asking mark, and the failure of the turn before, so the record's
/// failure is the agent's latest turn's alone
/// (a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another).
/// At the start's first prompt, where its record
/// names a mode and nothing yet was received or read begun otherwise,
/// `began`, the mode the session runs in as the program names it, is
/// compared first ([`compare_mode`]): where it is another or none, the ack
/// is not taken, the agent's record names the mode asked and the mode
/// begun with `session` and `transcript`, the started ack's where it
/// stands, and flume host is asked to settle the place, which ends the
/// agent once quiet and starts its stage afresh
/// (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
/// A later prompt compares no mode, since a started session's mode is its
/// own.
pub fn ack_received(
    start: &Start,
    digest: &str,
    began: Option<&str>,
    session: &str,
    transcript: &str,
    build: &dyn Fn() -> Result<Engine, String>,
) -> Result<String, Unacked> {
    let (Some(agent), Some(secret)) = (&start.agent, &start.secret) else {
        return Err(Unacked::Failed(format!(
            "this agent was not started by flume: {AGENT} or {SECRET} is not set"
        )));
    };
    let (folder, recorded) = recorded(start, agent, secret, build).map_err(Unacked::Failed)?;
    let record = Record::named(&folder, agent);
    let first = !record.received_any() && record.unsettled().is_none();
    if let Some(mode) = first.then(|| compare_mode(&recorded, began)).flatten() {
        let started = record.started();
        let (session, transcript) = started.as_ref().map_or((session, transcript), |started| {
            (
                started.session_id.as_str(),
                started.transcript_path.as_str(),
            )
        });
        let unsettled = Unsettled {
            mode: Some(mode),
            ..Unsettled::default()
        };
        return Err(Unacked::Mode(began_otherwise(
            start, &record, unsettled, session, transcript,
        )));
    }
    record
        .ack_received(digest)
        .and_then(|()| record.clear_asking())
        .and_then(|()| record.clear_failure())
        .map_err(|error| Unacked::Failed(format!("{}: {error}", record.dir().display())))?;
    Ok(format!("{agent} received the prompt {digest}"))
}

/// How long in all an ack waits on flume host to take the settle of an
/// agent that began otherwise. The hook's answer, which holds back a first
/// prompt in another mode, comes only after it, and Claude Code ends the
/// hook at 20 seconds
/// (each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up).
const SETTLE_WITHIN: Duration = Duration::from_secs(5);

/// The agent's record told that it began as `unsettled` says, in
/// `session` with `transcript` and the transcript's length now, and flume
/// host asked to settle the place, for at most [`SETTLE_WITHIN`]: flume
/// reads what was written at its next look where it does not take the ask.
/// It gives the words saying so, or why the record could not be written.
fn began_otherwise(
    start: &Start,
    record: &Record,
    unsettled: Unsettled,
    session: &str,
    transcript: &str,
) -> String {
    let agent = start.agent.as_deref().unwrap_or_default();
    let written = record.set_unsettled(&record::Unsettled {
        unsettled: unsettled.clone(),
        session_id: session.to_string(),
        transcript_path: transcript.to_string(),
        from: transcript::length(Path::new(transcript)),
    });
    if let Err(error) = written {
        return format!("{}: {error}", record.dir().display());
    }
    if let (Some(place), Some(socket)) = (&start.place, &start.host) {
        let _ = crate::served::settle_within(
            socket,
            &crate::served::Settling {
                place: place.clone(),
                on_quiet: false,
            },
            SETTLE_WITHIN,
        );
    }
    format!(
        "{agent} began {}, not as its start recorded, so it is not its stage's agent",
        unsettled.words()
    )
}

/// `flume hook deliver`: the words the core's take answers for the
/// agent `FLUME_AGENT` names, under the secret `FLUME_SECRET` gives, in
/// the place `FLUME_PLACE` names, which the deliver part submits as the
/// user's; nothing where it answers none, is refused, or the environment
/// names no start
/// (a-roles-deliveries-wait-at-its-address-and-reach-its-session-as-one-batch).
fn deliver(start: &Start, build: &dyn Fn() -> Result<Engine, String>) -> String {
    let (Some(agent), Some(secret), Some(place)) = (&start.agent, &start.secret, &start.place)
    else {
        return String::new();
    };
    match build().map(|core| core.take(&PlaceId::new(place.clone()), agent, secret)) {
        Ok(Answer::Taken { words: Some(words) }) => words,
        _ => String::new(),
    }
}

/// The words a refused command is answered with
/// (an-agent-never-submits-merges-or-pushes-and-flume-refuses-each-try).
fn guard_reason(act: &str) -> String {
    format!(
        "flume submits this place once its last stage delivers, so an agent flume started never runs `{act}`. Commit your work on the place's branch; flume does the rest."
    )
}

/// The words a refused call to a remote is answered with: the act, that
/// the host's fetcher alone calls the remote and only when an act needs
/// it, each copy of the repository as `flume status` prints it, and the
/// refresh to run
/// (an-agent-in-a-place-calls-no-git-remote-where-sluice-runs,
/// flume-reads-whether-a-host-runs-sluice-from-one-fact).
fn remote_reason(act: &str, command: &str, copies: &CopiesStatus) -> String {
    let mut lines = vec![format!(
        "This host's fetcher alone calls the repository's remote, and only when an act needs it, so an agent flume started never runs `{act}` in a place. The host's copy of the repository:"
    )];
    let copies = copies_lines(Some(copies), "  ");
    if copies.is_empty() {
        lines.push("  no copy of a remote is kept".into());
    }
    lines.extend(copies);
    lines.push(format!("To bring the copy up, run `{command}`."));
    lines.join("\n")
}

/// The words refusing `line`, which runs the call to a remote `act`, and
/// the refusal recorded, where the core answers that the host's fetcher
/// names a refresh, whatever the place's binding names; none where the
/// host's fetcher names none, the core was built with no host's fetcher,
/// or no core is built, and nothing recorded then
/// (an-agent-in-a-place-calls-no-git-remote-where-sluice-runs,
/// flume-reads-whether-a-host-runs-sluice-from-one-fact).
fn remote_refused(
    start: &Start,
    build: &dyn Fn() -> Result<Engine, String>,
    line: &str,
    act: &str,
) -> Option<String> {
    let place = start.place.as_ref()?;
    let core = build().ok()?;
    let Refresh::Kept { command, copies } = core.refresh(&PlaceId::new(place.clone())) else {
        return None;
    };
    if let Ok(record) = start.record_in(&core) {
        let _ = record.refuse(&format!("{act}: {}", collapsed(line)));
    }
    Some(remote_reason(act, &command, &copies))
}

/// A PreToolUse refusal with `reason`, as Claude Code reads it.
fn denied(reason: &str) -> String {
    json!({
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "deny",
            "permissionDecisionReason": reason,
        }
    })
    .to_string()
}

/// What the hook for `event` does with `input`, in the start `start`
/// names: the JSON Claude Code reads, or nothing. Outside an agent flume
/// started it does nothing, but SessionStart, which gives the session
/// what waits on it ([`caller_session_start`]); it never fails.
pub fn hook(
    event: &str,
    input: &str,
    start: &Start,
    build: &dyn Fn() -> Result<Engine, String>,
) -> String {
    if event == status_line::EVENT {
        return status_line::line(start.place.as_deref(), start.agent.as_deref(), build);
    }
    if event == DELIVER {
        return deliver(start, build);
    }
    if event == windows::EVENT {
        if let (Some(agent), Some(secret)) = (&start.agent, &start.secret) {
            windows::hook(input, agent, secret, now(), build);
        }
        return String::new();
    }
    if start.agent.is_none() || start.secret.is_none() {
        return match event {
            "session-start" => caller_session_start(input, build),
            _ => String::new(),
        };
    }
    let input: Value = serde_json::from_str(input).unwrap_or(Value::Null);
    // A subagent's input carries its id; the acks skip it, and the guard
    // refuses its command as its agent's.
    let subagent = input["agent_id"].is_string();
    let text = |key: &str| input[key].as_str().unwrap_or_default().to_string();
    match event {
        "session-start" if !subagent => {
            let started = Started {
                session_id: text("session_id"),
                transcript_path: text("transcript_path"),
                source: text("source"),
                plugin_version: start.plugin_version(),
                from: 0,
            };
            let _ = ack_started(start, &started, build);
            String::new()
        }
        "user-prompt-submit" if !subagent => {
            let acked = ack_received(
                start,
                &digest(&as_received(&text("prompt"))),
                input[mode::FIELD].as_str(),
                &text("session_id"),
                &text("transcript_path"),
                build,
            );
            match acked {
                // The prompt is held back, so the agent takes no turn in
                // a mode its start did not ask.
                Err(Unacked::Mode(words)) => {
                    json!({ "decision": "block", "reason": words }).to_string()
                }
                _ => String::new(),
            }
        }
        "pre-tool-use" => match input["tool_name"].as_str() {
            Some("Bash") => {
                // The guard acts only in a place's own session, whose start
                // names its branch; a standing role's session, whose place
                // has none, submits and pushes as its person does, and the
                // merge queue refuses whatever passes the guard from a
                // place's worktree (a-worktree-names-its-one-submitter).
                let line = input["tool_input"]["command"].as_str().unwrap_or_default();
                if start.branch.is_none() {
                    return String::new();
                }
                if let Some(act) = guard::refused(line) {
                    if let Ok(record) = start.record(build) {
                        let _ = record.refuse(&format!("{act}: {}", collapsed(line)));
                    }
                    return denied(&guard_reason(&act));
                }
                // A call to a remote is refused only where the host's
                // fetcher names a refresh, which the core reads, so the
                // core is built only for a line that calls one
                // (flume-reads-whether-a-host-runs-sluice-from-one-fact).
                guard::remote_call(line)
                    .and_then(|act| remote_refused(start, build, line, &act))
                    .map(|reason| denied(&reason))
                    .unwrap_or_default()
            }
            Some(tool @ ("AskUserQuestion" | "ExitPlanMode")) => {
                mark(start, build, &input, tool, true);
                String::new()
            }
            _ => String::new(),
        },
        "permission-request" => {
            let tool = text("tool_name");
            mark(start, build, &input, &tool, false);
            String::new()
        }
        "post-tool-use" => {
            if let Ok(record) = start.record(build) {
                if let Some(mark) = record.asking() {
                    let answers = match &mark.tool_use_id {
                        Some(id) => input["tool_use_id"] == id.as_str(),
                        None => {
                            input["tool_name"] == mark.tool_name.as_str()
                                && input["tool_input"] == mark.tool_input
                        }
                    };
                    if answers {
                        let _ = record.clear_asking();
                    }
                }
            }
            String::new()
        }
        "stop" => stop(start, build),
        "stop-failure" => {
            if let Ok(record) = start.record(build) {
                let error = text("error");
                let said = [text("last_assistant_message"), text("error_details")]
                    .into_iter()
                    .find(|words| !words.trim().is_empty());
                let _ = record.set_failure(&Failure {
                    error: error.clone(),
                    words: said.clone().unwrap_or_default(),
                    at: now(),
                });
                let words = match (said, error.is_empty()) {
                    (Some(said), false) => format!("{said} ({error})"),
                    (Some(said), true) => said,
                    (None, false) => format!("the turn failed: {error}"),
                    (None, true) => "the turn failed".to_string(),
                };
                let _ = record.set_last_words(&words);
            }
            failed(start);
            String::new()
        }
        "session-end" => {
            if let Ok(record) = start.record(build) {
                let _ = record.mark_ended(&text("reason"));
            }
            String::new()
        }
        _ => String::new(),
    }
}

/// SessionStart in a session flume did not start: `flume inbox` run as
/// the session the terminal names, never as the environment's recipient or
/// a role's address, so a person's session never takes a role's ends,
/// confirming on receipt each end it is handed, since the agent is given
/// the inbox's words whole, and what it gives handed to the
/// agent as the session's added context, each
/// end and each waiting place with its key and the ways on; nothing where
/// it gives nothing, no terminal names the session, as under the printed
/// command, or flume cannot be reached
/// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
/// It holds up no start past the hook's own timeout, and fails nothing.
fn caller_session_start(input: &str, build: &dyn Fn() -> Result<Engine, String>) -> String {
    let input: Value = serde_json::from_str(input).unwrap_or(Value::Null);
    if input["agent_id"].is_string() {
        return String::new();
    }
    let Ok(core) = build() else {
        return String::new();
    };
    let Some(words) = core
        .session_inbox()
        .as_ref()
        .and_then(flume_core::session_words)
    else {
        return String::new();
    };
    json!({
        "hookSpecificOutput": {
            "hookEventName": "SessionStart",
            "additionalContext": words,
        }
    })
    .to_string()
}

/// The host's clock, in seconds.
fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// Leaves the asking mark on the call `input` names: by its id where
/// `by_id`, else by its tool and input.
fn mark(
    start: &Start,
    build: &dyn Fn() -> Result<Engine, String>,
    input: &Value,
    tool: &str,
    by_id: bool,
) {
    if let Ok(record) = start.record(build) {
        let _ = record.mark_asking(&Asking {
            tool_use_id: by_id
                .then(|| input["tool_use_id"].as_str().map(str::to_string))
                .flatten(),
            tool_name: tool.to_string(),
            tool_input: input["tool_input"].clone(),
        });
    }
}

/// The Stop hook: the stop blocked with the core's stop-check words where
/// it answers some, never a conversation's agent; else flume host asked
/// to settle the place once its agent is quiet, so the place moves on the
/// moment its agent is quiet. It starts no process: a terminal closing
/// the agent's pane, as herdr 0.9.5 does once the settle ends the agent,
/// ends only this client and never the settle, which is flume host's.
/// When no flume host takes the ask, the next settle of the resident or
/// a caller moves the place (nothing-detached;
/// a-session-in-a-herdr-pane-is-herdrs-child-and-flume-owns-its-place).
fn stop(start: &Start, build: &dyn Fn() -> Result<Engine, String>) -> String {
    let agent = start.agent.as_deref().unwrap_or_default();
    let words = match build().map(|core| core.stop_check(agent)) {
        Ok(Answer::StopCheck { words }) => words,
        _ => None,
    };
    if let Some(words) = words {
        return json!({ "decision": "block", "reason": words }).to_string();
    }
    if let (Some(place), Some(socket)) = (&start.place, &start.host) {
        let _ = crate::served::settle_at(
            socket,
            &crate::served::Settling {
                place: place.clone(),
                on_quiet: true,
            },
        );
    }
    String::new()
}

/// A failed turn's settle: flume host is asked to settle the place at
/// once, waiting on no quiet, so a stage whose agent stopped at its usage
/// limit moves with no caller's act
/// (a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another).
/// Where flume host does not take the ask, the next settle reads it.
fn failed(start: &Start) {
    if let (Some(place), Some(socket)) = (&start.place, &start.host) {
        let _ = crate::served::settle_at(
            socket,
            &crate::served::Settling {
                place: place.clone(),
                on_quiet: false,
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::process::{children, executable, parent};
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};
    use std::time::Instant;

    /// agent-profile's "A standing role's push and submit" and "A standing
    /// role's fetch": a start of flume's whose environment names no branch,
    /// a standing role's, is let push, submit, fetch and pull, and no
    /// refusal is recorded, since no core is built for it; the same start
    /// naming a branch, a place's own, is refused each push and submit
    /// (a-worktree-names-its-one-submitter,
    /// an-agent-in-a-place-calls-no-git-remote-where-sluice-runs).
    #[test]
    fn a_start_with_no_branch_is_not_guarded() {
        let env = |branch: Option<&str>| {
            let mut env: BTreeMap<String, String> = [
                (AGENT, "0123456789ab/desk--east-ops/talk/1"),
                (SECRET, "s3cret"),
                (PLACE, "/r/places/desk--east-ops"),
                (STAGE, "talk"),
            ]
            .into_iter()
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect();
            if let Some(branch) = branch {
                env.insert(BRANCH.into(), branch.into());
            }
            env
        };
        let built = std::sync::atomic::AtomicUsize::new(0);
        let build = || -> Result<Engine, String> {
            built.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            Err("no core in this test".into())
        };
        let lines = ["git push origin HEAD", "sluice submit main --no-wait"];
        let standing = Start::of(env(None), None);
        assert_eq!(standing.branch, None);
        // A fetch and a pull as text the hook reads, never an argument
        // list, which the fence of git's calls to a remote reads as a call
        // (a-host-fetches-only-for-an-act-even-under-load).
        let calls = "git fetch origin\ngit pull";
        for line in lines.into_iter().chain(calls.lines()) {
            let input = json!({"tool_name": "Bash", "tool_input": {"command": line}});
            assert_eq!(
                hook("pre-tool-use", &input.to_string(), &standing, &build),
                "",
                "{line} refused in a standing role's session"
            );
        }
        assert_eq!(
            built.load(std::sync::atomic::Ordering::Relaxed),
            0,
            "a refusal was recorded"
        );
        let place = Start::of(env(Some("fix/one")), None);
        for line in lines {
            let input = json!({"tool_name": "Bash", "tool_input": {"command": line}});
            let answer: Value =
                serde_json::from_str(&hook("pre-tool-use", &input.to_string(), &place, &build))
                    .expect("a refusal");
            assert_eq!(
                answer["hookSpecificOutput"]["permissionDecision"], "deny",
                "{line} let through in a place's own session"
            );
        }
    }

    #[test]
    fn the_program_a_wrapper_runs_in_its_place_is_the_hooks_parents_on_linux() {
        // The started ack takes the program as a Linux host runs nixpkgs'
        // claude-code: its `bin/claude` is a makeWrapper script that leads
        // `PATH` with bubblewrap's and socat's folders, which no reading of
        // a wrapper's variables takes, so the start runs the script as PATH
        // finds it, and the terminal's folder first on PATH links `claude`
        // to it. The script execs the
        // native `bin/.claude-wrapped` beside it, and the hook runs as the
        // direct child of that process: that is the program, the
        // terminal's file and the record's alike. A `claude` of another
        // folder first on PATH, a plain script that runs the program from
        // another folder, and a process that runs another file are still
        // another program
        // (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
        let scratch =
            std::env::temp_dir().join(format!("flume-hook-program-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&scratch);
        for dir in ["terminal/bin", "package/bin", "account/bin", "other"] {
            std::fs::create_dir_all(scratch.join(dir)).expect("a folder");
        }
        let path = std::env::var("PATH").unwrap_or_default();
        let bash = program_path("bash", &path)
            .and_then(|bash| bash.canonicalize().ok())
            .unwrap_or_else(|| PathBuf::from("/bin/bash"));
        let (package, native) = (
            scratch.join("package/bin/claude"),
            scratch.join("package/bin/.claude-wrapped"),
        );
        std::fs::copy(&bash, &native).expect("the native program");
        let script = |at: &Path, words: String| {
            std::fs::write(at, words).expect("a script");
            std::fs::set_permissions(at, std::fs::Permissions::from_mode(0o755))
                .expect("made executable");
        };
        script(
            &package,
            format!(
                "#! {} -e\nexport DISABLE_AUTOUPDATER='1'\n\
                 export DISABLE_NON_ESSENTIAL_MODEL_CALLS=${{DISABLE_NON_ESSENTIAL_MODEL_CALLS-'1'}}\n\
                 export DISABLE_INSTALLATION_CHECKS='1'\n\
                 PATH=${{PATH:+':'$PATH':'}}\n\
                 PATH=${{PATH/':''/nix/store/x-bubblewrap/bin:/nix/store/x-socat/bin'':'/':'}}\n\
                 PATH='/nix/store/x-bubblewrap/bin:/nix/store/x-socat/bin'$PATH\n\
                 PATH=${{PATH#':'}}\nPATH=${{PATH%':'}}\nexport PATH\n\
                 exec -a \"claude\" \"{}\"  \"$@\" \n",
                bash.display(),
                native.display()
            ),
        );
        let packaged = format!("{}:{path}", scratch.join("package/bin").display());
        assert_eq!(
            wrapper::located("claude", &packaged).and_then(|file| wrapper::unwrapped(&file)),
            None,
            "the start reads no variables of the Linux wrapper"
        );
        let link = scratch.join("terminal/bin/claude");
        std::os::unix::fs::symlink(&package, &link).expect("the terminal's link");
        let hooks = format!("{}:{packaged}", scratch.join("terminal/bin").display());

        let mut agent = Command::new(&link);
        agent
            .arg0("claude")
            .args(["-c", "sleep 600 & wait"])
            .stdin(Stdio::null())
            .process_group(0);
        let mut agent = agent.spawn().expect("the agent");
        let pid = agent.id();
        let native = native.canonicalize().expect("the native program");
        let deadline = Instant::now() + Duration::from_secs(20);
        let hook = loop {
            let hook = children(pid).into_iter().next();
            let file = executable(pid).and_then(|file| file.canonicalize().ok());
            match hook {
                Some(hook) if file.as_ref() == Some(&native) => break Some(hook),
                _ if Instant::now() > deadline => break None,
                _ => std::thread::sleep(Duration::from_millis(20)),
            }
        };
        // What the hook reads as its parent's program.
        let ran = hook
            .as_ref()
            .and_then(|hook| parent(hook.pid))
            .and_then(executable);
        let group = libc::pid_t::try_from(pid).expect("a process id");
        // SAFETY: kill sends a signal to the group this test started and
        // touches no memory.
        unsafe { libc::kill(-group, libc::SIGKILL) };
        let _ = agent.wait();

        let recorded = StartRecord {
            program: "claude".into(),
            ..StartRecord::default()
        };
        let secret = Secret("a secret".into());
        let compared = |ran: &Path, path: &str| {
            compare(&recorded, &secret, |_| None, Some(ran), path, "a session")
        };
        let found = ran.map(|ran| (ran.canonicalize().ok(), compared(&ran, &hooks)));
        std::fs::write(scratch.join("other/claude"), "#!/bin/sh\nexit 0\n")
            .expect("another program");
        let first_another = compared(
            &native,
            &format!("{}:{hooks}", scratch.join("other").display()),
        );
        script(
            &scratch.join("account/bin/claude"),
            format!(
                "#!/bin/sh\nset -e\nexport ACCOUNT=one\nexec {} --settings x \"$@\"\n",
                package.display()
            ),
        );
        let a_plain_script = compared(
            &native,
            &format!("{}:{packaged}", scratch.join("account/bin").display()),
        );
        let runs_another = compared(&bash, &hooks);
        let _ = std::fs::remove_dir_all(&scratch);

        let (file, unsettled) = found.expect("the hook's parent's program");
        assert_eq!(file, Some(native), "the hook's parent runs .claude-wrapped");
        assert_eq!(unsettled, Unsettled::default());
        assert!(first_another.program, "a claude of another folder first");
        assert!(a_plain_script.program, "a plain script of another folder");
        assert!(runs_another.program, "a process that runs another file");
    }
}
