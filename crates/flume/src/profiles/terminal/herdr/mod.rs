//! The terminal profile over herdr, every command, state name, error code
//! and field it reads checked against the herdr the tree pins, 0.9.5.
//!
//! open makes a pane in the place with the agent's environment set on it,
//! the host user's login environment under it, and a shell of the start's
//! own that sets the pane's `PATH` itself, whatever shell herdr runs it
//! under, and reads no startup file, so nothing the host's shell files do
//! reorders that `PATH`: a split beside the pane the settings name, by its
//! label or id on flume's server or as `herdr:<pane>@<socket>`; otherwise,
//! in the herdr session the core names, or flume's own where it names the
//! terminal's own, the session's server found by `herdr session list` and
//! started headless where none runs, a name that herdr does not take given
//! as one made from it, and a session that herdr refuses to start refusing
//! the open in herdr's words, the place's tab `<kind>--<name>` in
//! that session's workspace of the place's repository and base, labelled
//! `<repository> <base>`, each made when first needed and recorded by id
//! and server
//! (an-agent-runs-in-its-streams-session-unless-its-settings-name-another-place).
//! The pane's `PATH` is led by a folder of the start's own linking the
//! program's kind to the program the settings name, since herdr's agent
//! start types the kind's name into the pane's shell; once the pane's
//! screen shows the shell's first output, its prompt, agent start runs it
//! with the command's arguments whole, under the agent's herdr name, and
//! nothing is typed. That output is a prompt only where the pane runs
//! flume's pane shell, which marks its start in the start's folder before
//! it runs anything: herdr runs it only in its login mode, and otherwise
//! a shell of its own choosing, which may ask a question of its own as it
//! starts. A pane that shows its first output with no mark is closed and
//! the start refused, nothing typed, naming what herdr shows running,
//! herdr's `[terminal] shell_mode = "login"` and `herdr server
//! reload-config`
//! (a-zsh-pane-shell-starts-as-sh-so-no-global-zshenv-sets-its-path,
//! flume-answers-for-an-agent-only-whether-it-may-work-in-the-place).
//! Until the shell's line editor takes the pane's
//! terminal, herdr refuses a line past the terminal's canonical limit,
//! `agent_start_input_failed`: that is the shell not yet at its prompt, and
//! agent start is asked again within the start's bound, a start still so
//! answered at the bound not come up with the screen, never refused.
//! Whatever agent start answers, the folder-trust question is read off the
//! pane's screen and answered yes with the keys the command names, the
//! focus moved to the yes choice and confirmed only there, read again until
//! it is gone, where it is one of the forms the command names and names the
//! place or its repository; a start held at any other question is held with
//! why and the screen, a question that stands still while herdr has not
//! answered agent start read within [`ASKED_AFTER`], and one herdr never
//! sees ready, with no question on its screen, is not come up with the
//! screen
//! (flume-answers-for-an-agent-only-whether-it-may-work-in-the-place). The
//! program in the pane's foreground must be the one the settings name, or
//! the start is closed and refused naming what ran
//! (a-start-opens-only-where-the-terminal-runs-the-program-the-settings-name).
//! A pane is held by its id and its server's socket, and found again by the
//! agent's herdr name where its id no longer answers, its new id recorded
//! before anything is sent
//! (the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound).
//!
//! run makes a command stage's run's pane as open makes an agent's, in the
//! place, with the run's environment and the pane shell that sets flume's
//! `PATH`. It refuses a pane with no mark of that shell as open does, and
//! once the pane's screen shows the shell's prompt it runs the run's line
//! there by `herdr pane run`, its program and its script each
//! single-quoted whole, so the shell reads none of a word. It never calls
//! `agent start` and checks no kind; the pane is recorded under the run's
//! identity as an agent's is, so state, screen, close and tidy reach it
//! alike. A run reads stopped once its pane is gone or its shell is
//! foreground again, and working while anything else is
//! (a-command-stage-runs-one-declared-command-in-place-of-an-agent).
//!
//! send clears what the agent holds typed with one ctrl+c, then hands the
//! text to herdr's agent prompt. Each of the two calls that herdr refuses
//! with `agent_not_ready`, which it answers before it types anything, is
//! no sending: while the agent still runs in its pane, the pane found
//! again first, the call is made again a second later, within the start's
//! bound from the hand-off's first call, the time a start gives its agent
//! to come up. Past that bound, or once the agent has ended, the hand-off
//! is refused in herdr's words, naming which. The ctrl+c is sent once in a
//! hand-off, never again after herdr took it, as a program may read a
//! second ctrl+c as its exit
//! (flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt).
//! A prompt herdr gave no answer to within its bound may have been typed,
//! as herdr holds what it was handed whether or not its answer comes in
//! time: send answers it unknown, naming the bound, and the core reads its
//! receipt as it reads a taken one's. A hand-off that ends before its
//! prompt, its pane not found or its clearing refused or not answered, is
//! refused, as nothing of it was typed
//! (the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound).
//! state reads herdr's working as working,
//! idle and done as waiting, blocked as asking, which the core takes as
//! asking only with the agent's mark, and herdr's unknown as unknown;
//! stopped only when the pane is gone, herdr lists it with a
//! `restore_error`, or herdr lists no agent in it and its foreground is the
//! shell. screen is the pane's visible lines; close ends the pane and reads
//! that it is gone. tidy closes a gone place's tab in every session it made
//! one in, and its base's workspace in each once no tab of a live place and
//! no pane flume did not open is in it, keeping and naming either where a
//! pane flume did not open stands
//! (when-a-place-goes-what-the-terminal-made-for-it-goes-and-nothing-a-person-put-there).
//! show titles the agent's pane with its stage and state, gives it the
//! short form of its place's line as the token `flume`, the row herdr's
//! sidebar shows, and gives each of the base's workspaces, in every
//! session, its count as the token `flume`; it says where it shows them,
//! the place's tab and its base's workspace on its live agent's server, its
//! agent's pane, and each of the base's workspaces, each as
//! `herdr:<id>@<socket>` from its records, for status. attach gives a
//! window `<herdr> session attach <name>`, the session's server found or
//! started headless first, `<herdr>` the full path of the herdr the
//! profile's calls run, and `XDG_CONFIG_HOME` where they run under one; it
//! refuses the app's view, herdr 0.9.5 having no app of its own, and its
//! own part on a server held by its socket alone, since herdr attaches a
//! client by a session's name
//! (a-person-opens-a-streams-session-by-its-name-and-the-window-is-the-persons).
//! runs reads one `herdr session list --json`, bounded at a second, and
//! finds the part by its name, the own session `flume`, or an own server
//! held by its socket alone by the session listed at that socket, and
//! starts no server, where attach starts one. The profile settles nothing,
//! keeps no watch over the host and decides nothing of whether flume runs
//! attended (no-terminal-settles-a-place). Its open keeps in the agent's
//! record the process it checked running the agent's program, by its id
//! and the time it started, before it answers opened. It arms one watch on
//! each agent's exit, [`watch`]'s: the operating system's exit notice on
//! that process alone, so neither a reused id nor the program run again
//! in the pane, herdr's restore after its own restart among them, is ever
//! watched as the agent; where the record keeps no process, as a
//! command stage's run's or one whose process's start did not read,
//! herdr's `pane.exited` and `pane.closed` for its pane, by one
//! subscription to each server's socket, reading and keeping no process;
//! gone at once for a pane or a server that is gone, and its sender out of
//! reach where the subscription does not answer within the profile's bound
//! or ends (an-agent-lives-until-its-machine-sends-its-exit). flume's herdr plugin keeps no watch and
//! no process of its own: at herdr's startup of a server it writes what
//! herdr's configuration lacks for it into that server's `setup.json`, with
//! the server's socket, and exits. setup is those words of each server
//! whose socket is still present, in order and once each, read from the
//! files alone, reading no lease and calling no herdr command. The session
//! a command runs in is `herdr:<pane>@<8 hex>`, its pane and the first eight
//! hex digits of its server's socket's SHA-256, the socket kept in the
//! records under that address before it is used.
//!
//! A recipient's session is reached by its name
//! (a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares):
//! `herdr:<pane>@<8 hex>` by that pane on that server, its id alone, since
//! a plain recipient's pane carries no name of flume's; and a name an open
//! gave an agent, a role run's address, by the pane its live start holds,
//! found again by that start's herdr name where the id no longer answers,
//! its new id recorded before anything is sent. A notice goes by herdr's
//! agent prompt into a session working or waiting, the held input cleared
//! first in one that waits, and is refused, nothing typed, for a session
//! asking or unread; a working session is not interrupted to clear it, its
//! program queuing the notice as its next turn.
//!
//! A standing agent is found by its name in its session at each ask:
//! agents_in reads one `herdr session list --json` and finds the part's
//! socket by its `name` listed `running`, the own session `flume`, or an
//! own server held by its socket alone at that socket; a part not listed
//! running holds no agent, and no server is started. Then `agent list` on
//! that socket gives each agent herdr lists with a string `name`, by its
//! `pane_id` and `agent_status`, the status read as state reads it, at
//! `herdr:<pane_id>@<8 hex>`, which send_to and session_state then reach
//! by the pane's id. An agent herdr lists with no name is not given, and
//! two of one name, which herdr never lists on one server, would both be. A
//! listing or a list refused or unanswered is not read, in herdr's words;
//! the socket of each address is alone kept.
//!
//! relay finds the agent's pane as every operation does, refused where
//! herdr holds none of the agent or answers unknown, in herdr's words; its
//! handle states 100 milliseconds, reads what a person's view of the pane
//! shows by `pane read <pane> --source visible --format ansi`, and its rows
//! once a second at most by `pane get <pane>`, herdr 0.9.5 giving neither a
//! pane's own columns nor its cursor, and types a
//! person's input as typed, text by `pane send-text <pane> <text>` and keys
//! by `pane send-keys <pane> <key>…`, each key herdr 0.9.5 types spelled as
//! flume spells it, clearing nothing and reading no receipt; herdr 0.9.5
//! names no `delete`, `insert`, `home`, `end`, `pageup` or `pagedown`, so
//! each of those, bare or led, is refused, named as a key herdr 0.9.5
//! cannot type, nothing sent for it, and the keys around it are typed, one
//! call for each run of them. A call herdr answers `pane_not_found` finds
//! the pane again by the agent's herdr name and reads or types there, herdr
//! refusing before it writes a byte; a pane not found again, or
//! `server_not_running`, reads gone. Each relay call is bounded at one
//! second, a read past it unread and an input past it refused, naming the
//! bound; the relay makes, keeps and closes nothing in herdr, and no words
//! of its repeat what was typed
//! (a-relay-carries-a-persons-screen-and-keys-and-keeps-nothing). A size
//! that a page asks for is given by a held control of the pane, whose
//! columns and rows the screens then have, and never while a client is
//! attached to the pane's server, as [`control`] says
//! (a-page-asks-for-a-terminals-size-and-its-computer-decides).
//!
//! send_watching finds the pane as send does, clears what the agent holds
//! typed with `agent send-keys <pane> ctrl+c`, then submits the text with
//! `agent prompt <pane> <text> --wait --until working --until blocked
//! --timeout <ms>` within the bound it is given and past it: an answer is
//! the turn seen; `agent_prompt_stalled`, which herdr answers where the
//! agent shows neither working nor blocked within 5000 milliseconds of the
//! submission, and `timeout` the turn not seen, in herdr's words, and a
//! prompt herdr gave no answer to within the bound the turn not seen,
//! naming the bound; an `agent_not_ready` made again as send makes it;
//! any other refusal, a pane gone, or a hand-off that ends before its
//! prompt a refusal in herdr's words
//! (flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt).
//!
//! starts starts every kind herdr 0.9.5 reads on its own with no call to
//! herdr; for a kind of [`INTEGRATED`], whose state herdr reads only
//! through its integration, it runs `herdr integration status` within
//! the profile's bound under the host user's login environment with the
//! given one over it, so herdr reads the home the pane will hold, and
//! reads the kind's line, `<kind>: <state> (<path>)`: `not installed`
//! refused naming `herdr integration install <kind>`, a status that does
//! not answer within the bound or names no line for the kind refused
//! naming what herdr gave, and any other state started
//! (flume-refuses-a-launch-that-asks-for-more-than-it-runs).
//!
//! An open or a run that herdr gives any call no answer is unanswered,
//! never refused, naming that call and its bound: herdr is asked nothing
//! after it, nothing is closed, and the record written before herdr was
//! asked to make anything stands, by which [`late`] finds what comes up.
//! A call that never ran before herdr was asked to make anything is a
//! refusal
//! (the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound).
//!
//! What it made is kept as records of the computer's own store: each agent
//! under `agent/`, each workspace under `workspace/`, each tab under `tab/`
//! and each session name an open gave under `session/`, by a digest of what
//! names it. Records that cannot be read are unknown or a refusal in the
//! store's words, never no record, and nothing is closed by them
//! (a-document-flume-cannot-read-is-never-taken-as-absent-or-written-over).
//! Two kinds of file stay, as another program holds each: the errors of a
//! session's server that flume started, which herdr's server writes, and
//! the plugin's `setup.json`.
//!
//! Every herdr call runs under a bound, ten seconds where the call states
//! none, and one that does not answer within it is unknown or a refusal
//! naming the bound; each runs with the caller's `HERDR_*` stripped and the
//! recorded server's socket passed
//! (the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound).

mod control;
mod late;
mod watch;

use super::common::{
    address_of, address_typed, addressed, asked, base_label, digest, every_record, held_at,
    kept_address, not_passed_on, program_process, quoted, read_json, read_record, write_record,
    Addressed, Asked, Records, Running,
};
use super::unanswered::{NoAnswer, Silence};
use crate::host::exit;
use crate::host::process::program_path;
pub use control::{Controls, Said};
use flume_seams::{
    AgentCommand, AgentState, AgentsIn, Attached, Closed, Clues, Exit, FolderTrust, Heard,
    Identity, Key, KeyName, NamedAgent, OpenIn, Opened, PlaceRef, ProgramProcess, Relay,
    RelayScreen, ScreenShown, Sent, SentWatching, SessionRuns, Shown, ShownAt, StatusAsk,
    StatusReading, Terminal, TerminalRecords, TerminalTidy, ToSession, TrustAnswer, Typed, View,
    ViewCommand, Wake, Watch,
};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Read;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

/// The profile's name in the host's configuration, `[host] multiplexer`.
pub const NAME: &str = "herdr";

/// The bound on a herdr call that states none.
pub const BOUND: Duration = Duration::from_secs(10);

/// The bound on runs' one session listing, which herdr answers in
/// milliseconds.
pub const RUNS_BOUND: Duration = Duration::from_secs(1);

/// The bound within which a relay gives a change of what the pane shows
/// again, the least time between two of its reads.
pub const RELAY_EVERY: Duration = Duration::from_millis(100);

/// The least time between two reads of the pane's rows by a relay, since a
/// pane changes its size far less often than what it shows.
const ROWS_EVERY: Duration = Duration::from_secs(1);

/// The bound on each call of a relay, which herdr answers in
/// milliseconds: a read that waits holds the person's screen.
pub const RELAY_BOUND: Duration = Duration::from_secs(1);

/// How long a start waits for the pane's shell to come to its prompt and
/// the program to be ready: room for a shell and SessionStart hooks slow
/// under load.
pub const START_TIMEOUT: Duration = Duration::from_secs(120);

/// herdr's shortest bound on an agent start: its settle delay, three
/// seconds, and a millisecond more.
const SHORTEST_START: Duration = Duration::from_millis(3001);

/// herdr's word that the pane's terminal cannot yet take the start's
/// line: on macOS, a line past the terminal's canonical limit while it is
/// canonical, as it is until the shell's line editor takes it at its
/// prompt; nothing is typed (herdr 0.9.5's `validate_pty_submission`).
const NOT_YET_TAKEN: &str = "agent_start_input_failed";

/// The file flume's pane shell makes in its start's folder before it
/// runs anything, so a pane that shows its first output with none runs a
/// shell herdr chose
/// (a-zsh-pane-shell-starts-as-sh-so-no-global-zshenv-sets-its-path).
const PANE_SHELL_RAN: &str = "shell.ran";

/// How long apart agent start is asked again while herdr answers that
/// the pane's terminal cannot yet take its line, and the pane's
/// foreground read again while herdr shows nothing in it.
const TAKEN_BEAT: Duration = Duration::from_millis(250);

/// Why a reading found the pane's foreground not running the program:
/// nothing in it yet, or another program or a call refused, each in the
/// words of the open's refusal.
enum Ran {
    Nothing(String),
    Other(String),
}

/// How long, once the folder-trust question is answered, herdr is waited
/// on for the agent to idle: herdr's own default for a start.
pub const TRUST_WAIT: Duration = Duration::from_secs(30);

/// How long apart the screen is read while the folder-trust question is
/// answered.
const TRUST_BEAT: Duration = Duration::from_millis(250);

/// How long the screen is read for the folder-trust question to be drawn
/// or the program's screen to hold still without it.
const TRUST_SETTLE: Duration = Duration::from_secs(10);

/// How long a program's screen holds still without the folder-trust
/// question before it is read as not asking.
const TRUST_STILL: Duration = Duration::from_secs(1);

/// How long a screen still as it was when herdr answered is given for the
/// program to draw before it is read as not asking.
const TRUST_DRAW: Duration = Duration::from_secs(3);

/// How long a key sent at the folder-trust question is given to show on
/// the screen before it is sent again, as one sent before the program
/// read its keys is lost.
const TRUST_REDRAW: Duration = Duration::from_secs(2);

/// How long herdr is given to answer agent start before the screen is read
/// for a question that keeps it from answering: past the six seconds herdr
/// 0.9.5 takes at a dialog it knows, and far within the minute a person is
/// to be told of one.
const ASKED_AFTER: Duration = Duration::from_secs(15);

/// How far past the timeout it passes a call that states one is bounded.
const PAST_TIMEOUT: Duration = Duration::from_secs(10);

/// What herdr 0.9.5's `agent prompt --wait` answers where the agent shows
/// neither working nor blocked within 5000 milliseconds of a submission
/// from a state not working: no turn seen.
const STALLED: &str = "agent_prompt_stalled";

/// What herdr 0.9.5 answers an agent call where it reads the agent not
/// ready for input, before it types anything.
const NOT_READY: &str = "agent_not_ready";

/// How long apart a hand-off's call that herdr answered not ready is made
/// again.
const READY_BEAT: Duration = Duration::from_secs(1);

/// The kinds herdr 0.9.5's agent start takes, each its program's
/// canonical name (`herdr agent`).
pub const KINDS: [&str; 24] = [
    "pi",
    "claude",
    "codex",
    "gemini",
    "cursor",
    "devin",
    "agy",
    "cline",
    "omp",
    "mastracode",
    "opencode",
    "copilot",
    "kimi",
    "kiro",
    "droid",
    "amp",
    "grok",
    "hermes",
    "kilo",
    "qodercli",
    "qwen",
    "letta",
    "maki",
    "muse",
];

/// The kinds whose state herdr 0.9.5 reads only through its integration,
/// which a pane of theirs needs installed under the home it runs in.
pub const INTEGRATED: [&str; 2] = ["omp", "mastracode"];

/// What `herdr integration status` gives a kind whose integration is not
/// installed.
const NOT_INSTALLED: &str = "not installed";

/// Whether `herdr integration status`'s answer `status` starts `kind`:
/// refused naming the install where its line reads `not installed`, and
/// naming what herdr gave where it holds no line for the kind; started in
/// any other state.
pub fn integration_read(status: &str, kind: &str) -> Result<(), String> {
    let prefix = format!("{kind}:");
    let Some(line) = status
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with(&prefix))
    else {
        return Err(format!(
            "herdr integration status names no integration for `{kind}`: {}",
            status.trim()
        ));
    };
    if line[prefix.len()..].trim_start().starts_with(NOT_INSTALLED) {
        return Err(format!(
            "herdr reports the integration for `{kind}` not installed, which it reads `{kind}` through: run `herdr integration install {kind}`"
        ));
    }
    Ok(())
}

/// The herdr session flume opens its places' panes in, where the settings
/// name no pane and the core names no session of its own.
pub const SESSION: &str = "flume";

/// The variable the pinned herdr, 0.9.5, reads its named sessions' home
/// from, `$XDG_CONFIG_HOME/herdr/sessions/<name>`, `~/.config` where it is
/// unset; a test's profile sets it to a scratch home.
pub const SESSION_HOME: &str = "XDG_CONFIG_HOME";

/// The longest name of a session, in bytes, that the pinned herdr, 0.9.5,
/// takes.
const SESSION_NAME_LIMIT: usize = 64;

/// The most characters of a session's name that a name made from it keeps.
const NAME_KEPT: usize = 16;

/// The socket with the longest path of those that herdr keeps in a session's
/// folder. Its path has to fit in a socket's address.
const LONGEST_SOCKET: &str = "herdr-client.sock";

/// What the pinned herdr says may stand in a session's name.
fn may_stand(letter: char) -> bool {
    letter.is_ascii_alphanumeric() || matches!(letter, '.' | '_' | '-')
}

/// Whether the pinned herdr takes `name` as a session's, wherever its
/// folder lies.
fn takes(name: &str) -> bool {
    !matches!(name, "" | "." | "..")
        && name.len() <= SESSION_NAME_LIMIT
        && name.chars().all(may_stand)
}

/// Why no session of herdr's can have the name `name`, with what may stand
/// in one; none for a name that herdr takes.
pub fn session_refused(name: &str) -> Option<String> {
    (!takes(name)).then(|| {
        format!(
            "herdr takes no session of this name: ASCII letters, numbers, ., _ and - may stand \
             in it, {SESSION_NAME_LIMIT} at most, and it is not empty, . or .."
        )
    })
}

/// A name that herdr takes, made from `name`: the first of its letters that
/// may stand there, with `-` for each run of others, as many as `room`
/// leaves for them, and the digest of the whole. It is the same each time
/// for one name, and the digest tells apart two names whose letters are
/// alike.
fn made_name(name: &str, room: usize) -> String {
    let whole = digest(name);
    let words: Vec<&str> = name
        .split(|letter| !may_stand(letter))
        .filter(|word| !word.is_empty())
        .collect();
    let most = NAME_KEPT.min(room.saturating_sub(whole.len() + 1));
    let kept: String = words.join("-").chars().take(most).collect();
    match kept.trim_matches(['.', '_', '-']) {
        "" => whole,
        kept => format!("{kept}-{whole}"),
    }
}

/// How often a reading of herdr is taken again while a server starts.
const POLL: Duration = Duration::from_millis(200);

/// The server open makes a place's pane on, where the settings name no
/// pane.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Server {
    /// The server at this socket.
    Socket(PathBuf),
    /// The named herdr session, its server started headless where none
    /// runs.
    Session(String),
}

/// A pane, by its id and its server's socket.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pane {
    pub id: String,
    pub socket: PathBuf,
}

impl Pane {
    /// The pane as flume names a session, `herdr:<pane>@<8 hex>`.
    pub fn address(&self) -> String {
        address_of(NAME, &self.id, &self.socket)
    }

    /// The pane as status shows it and a person types it,
    /// `herdr:<pane>@<socket>`.
    pub fn shown(&self) -> String {
        format!("{NAME}:{}@{}", self.id, self.socket.display())
    }
}

/// What a herdr call came to.
#[derive(Clone, Debug, PartialEq)]
pub enum Call {
    /// herdr answered: its `result`, or its text where it answers text.
    Answered(Value),
    /// herdr refused, with its code and its words.
    Refused { code: String, words: String },
    /// No answer within the bound, or herdr could not be run.
    Unanswered(String),
}

/// One call of herdr's: the program, its arguments, the server's socket
/// where one is named, the home its sessions are read under where the
/// profile names one, the bound it answers within, and the whole
/// environment it runs under where the call names one, the caller's
/// otherwise.
#[derive(Clone, Copy, Debug)]
pub struct HerdrCall<'a> {
    pub program: &'a Path,
    pub args: &'a [&'a str],
    pub socket: Option<&'a Path>,
    pub session_home: Option<&'a Path>,
    pub bound: Duration,
    pub env: Option<&'a BTreeMap<String, String>>,
}

/// How the profile runs a call of herdr's: as a process of its program
/// for flume's binary ([`Process`]), or as a test's recorded answers.
/// Whether it succeeded, and its output and its errors; or why it gave no
/// answer.
pub trait Runs: Send + Sync + std::fmt::Debug {
    fn run(&self, call: &HerdrCall<'_>) -> Result<(bool, String, String), NoAnswer>;

    /// `call`, a `terminal session control`, run and held until what it
    /// gives is dropped; or why it could not be run. The default holds none.
    fn control(&self, _call: &HerdrCall<'_>) -> Result<Box<dyn Controls>, String> {
        Err("no control of a pane is held here".into())
    }
}

/// herdr run as a process of its program, every `HERDR_*` of the
/// caller's stripped and the socket passed where one is named, ended once
/// its bound has passed.
#[derive(Clone, Copy, Debug, Default)]
pub struct Process;

/// The terminal over herdr.
#[derive(Clone, Debug)]
pub struct Herdr {
    program: PathBuf,
    runs: Arc<dyn Runs>,
    server: Server,
    /// The folder of the errors of the sessions' servers it started.
    folder: PathBuf,
    records: Records,
    bound: Duration,
    start_timeout: Duration,
    trust_draw: Duration,
    trust_settle: Duration,
    caller: Option<Pane>,
    login: Arc<OnceLock<BTreeMap<String, String>>>,
    plugin: Option<PathBuf>,
    session_home: Option<PathBuf>,
    /// The subscription to each server's pane events that the watches of
    /// agents whose process it reads none of share.
    subscriptions: Arc<watch::Subscriptions>,
    /// The hearing of one open's calls, on the profile that open asks
    /// alone; none on every other.
    silence: Option<Arc<Silence>>,
}

/// A workspace or a tab open made, as its record names it: its id and
/// its server's socket, the record whole, and the key it is kept under.
#[derive(Clone, Debug)]
struct Record {
    id: String,
    socket: PathBuf,
    value: Value,
    key: String,
}

impl Record {
    /// Its place among the records of its kind, in the order they were
    /// made.
    fn made(&self) -> u64 {
        self.value["made"].as_u64().unwrap_or_default()
    }

    /// The workspace or tab as flume names it to a plugin,
    /// `herdr:<id>@<socket>`.
    fn named(&self) -> String {
        format!("herdr:{}@{}", self.id, self.socket.display())
    }

    /// Its label as recorded, else its id.
    fn label(&self) -> &str {
        self.value["label"].as_str().unwrap_or(&self.id)
    }

    /// What held it when a tidy kept it, none where no tidy did: a tab so
    /// recorded is a gone place's, and stands for no live one.
    fn kept(&self) -> Option<&str> {
        self.value["kept"].as_str()
    }
}

/// A pane as open recorded it for an agent: its id, its server, the
/// agent's herdr name and the place it was opened for.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Kept {
    pane: Pane,
    name: String,
    place: Option<String>,
    /// The folder-trust question the open was given, which a settle
    /// answers where the program asks it after the open.
    trust: Option<FolderTrust>,
    /// Whether the pane runs a command stage's run, which herdr lists as
    /// no agent: it reads working while its shell is not foreground.
    ran: bool,
    /// The program the open checked running in the pane, by its absolute
    /// path; none for a command stage's run.
    program: Option<PathBuf>,
    /// The process its open checked running the program, by its id, and
    /// when it started, in seconds since the epoch, which its watch takes
    /// and no other; none where the open could not read when it started,
    /// and for a command stage's run
    /// (an-agent-lives-until-its-machine-sends-its-exit).
    pid: Option<u32>,
    started: Option<u64>,
}

/// What the keys of each kind of record start with.
const AGENTS: &str = "agent/";
const WORKSPACES: &str = "workspace/";
const TABS: &str = "tab/";
const SESSIONS: &str = "session/";

/// The foreground processes `pane process-info` answered with.
fn foreground(info: &Value) -> Vec<Running> {
    info["process_info"]["foreground_processes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|process| {
            Some(Running {
                pid: u32::try_from(process["pid"].as_u64()?).ok()?,
                args: process["argv"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|arg| arg.as_str().map(str::to_string))
                    .collect(),
                cwd: process["cwd"].as_str().map(PathBuf::from),
                cmdline: process["cmdline"].as_str().map(str::to_string),
            })
        })
        .collect()
}

/// What [`Terminal::program_process`] answers for an agent whose record
/// names no program, as a command stage's run's does.
pub const NO_PROGRAM_KEPT: &str = "the agent's record names no program";

/// Where a pane was found: there, gone, or not readable now.
enum Found {
    At(Pane),
    Gone,
    Unknown(String),
}

/// What a session name an open gave an agent names: the agent.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Named {
    session: String,
    identity: Identity,
}

impl Herdr {
    /// herdr opening on `server`, keeping what it makes in `records` and the
    /// errors of each session's server it starts under `folder`; the calling
    /// command in no pane.
    pub fn new(
        server: Server,
        folder: impl Into<PathBuf>,
        records: Arc<dyn TerminalRecords>,
    ) -> Herdr {
        Herdr {
            program: "herdr".into(),
            runs: Arc::new(Process),
            server,
            folder: folder.into(),
            records: Records(records),
            bound: BOUND,
            start_timeout: START_TIMEOUT,
            trust_draw: TRUST_DRAW,
            trust_settle: TRUST_SETTLE,
            caller: None,
            login: Arc::default(),
            plugin: None,
            session_home: None,
            subscriptions: Arc::default(),
            silence: None,
        }
    }

    /// herdr's named sessions placed under `home` rather than the host
    /// user's: every herdr call, and every session's server the profile
    /// starts, run with `home` as [`SESSION_HOME`], which the pinned herdr
    /// reads its sessions from; for tests, which reach no session of the
    /// host's.
    pub fn with_session_home(mut self, home: impl Into<PathBuf>) -> Herdr {
        self.session_home = Some(home.into());
        self
    }

    /// The state directory of flume's herdr plugin, where each server's
    /// startup writes what herdr's configuration lacks; none, nothing
    /// lacking.
    pub fn with_plugin(mut self, plugin: Option<PathBuf>) -> Herdr {
        self.plugin = plugin;
        self
    }

    /// The state directory of each herdr server whose startup of flume's
    /// herdr plugin wrote its `setup.json` naming a socket still present,
    /// in the order of their names, with what it holds.
    fn running_servers(&self) -> Vec<(PathBuf, Value)> {
        let Some(plugin) = &self.plugin else {
            return vec![];
        };
        let mut servers: Vec<PathBuf> = fs::read_dir(plugin.join("servers"))
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .map(|server| server.path())
            .collect();
        servers.sort();
        servers
            .into_iter()
            .filter_map(|server| {
                let written = read_json(&server.join("setup.json"))?;
                let socket = written.get("socket")?.as_str()?;
                Path::new(socket).exists().then_some((server, written))
            })
            .collect()
    }

    /// Exactly `variables` for the host user's login environment, in
    /// place of what the user's login shell sets.
    pub fn with_login(self, variables: &[(String, String)]) -> Herdr {
        let login = OnceLock::new();
        let _ = login.set(variables.iter().cloned().collect());
        Herdr {
            login: Arc::new(login),
            ..self
        }
    }

    /// The host user's login environment, read once.
    fn login(&self) -> &BTreeMap<String, String> {
        self.login.get_or_init(crate::host::login_environment)
    }

    /// The bound on each call, in place of ten seconds.
    pub fn with_bound(mut self, bound: Duration) -> Herdr {
        self.bound = bound;
        self
    }

    /// herdr run as `program`, in place of the `herdr` on the `PATH`; for
    /// tests, which stand a herdr of their own in for it.
    pub fn with_program(mut self, program: impl Into<PathBuf>) -> Herdr {
        self.program = program.into();
        self
    }

    /// Its calls of herdr run by `runs`, in place of a process of its
    /// program.
    pub fn with_runs(mut self, runs: Arc<dyn Runs>) -> Herdr {
        self.runs = runs;
        self
    }

    /// How long a start waits for the pane's shell and the program, in
    /// place of 120 seconds; herdr's agent start takes 3001 milliseconds
    /// to 300 seconds.
    pub fn with_start_timeout(mut self, timeout: Duration) -> Herdr {
        self.start_timeout = timeout;
        self
    }

    /// How long a screen still as it was when herdr answered is given for
    /// the program to draw, in place of [`TRUST_DRAW`], and how long the
    /// screen is read for the folder-trust question at most, in place of
    /// [`TRUST_SETTLE`]: for a program known to draw at once, as the
    /// tests' stand-in does, which a start waits on no longer than it
    /// takes to draw.
    pub fn with_trust_reading(mut self, draw: Duration, settle: Duration) -> Herdr {
        self.trust_draw = draw;
        self.trust_settle = settle;
        self
    }

    /// The pane the calling command runs in, if any.
    pub fn with_caller(mut self, caller: Option<Pane>) -> Herdr {
        self.caller = caller;
        self
    }

    /// The pane the agent under `identity` runs in, as last recorded. This
    /// and the four after it are for tests: each gives nothing also where
    /// the records cannot be read, which every operation says in words.
    pub fn pane(&self, identity: &Identity) -> Option<Pane> {
        self.kept(identity).ok().flatten().map(|kept| kept.pane)
    }

    /// The workspace last recorded for the place's repository and base,
    /// on any server, by id and server.
    pub fn workspace(&self, place: &PlaceRef) -> Option<(String, PathBuf)> {
        self.workspaces(place).pop()
    }

    /// Each workspace recorded for the place's repository and base, one
    /// on each server, by id and server, the last made last.
    pub fn workspaces(&self, place: &PlaceRef) -> Vec<(String, PathBuf)> {
        self.base_records(place)
            .unwrap_or_default()
            .into_iter()
            .map(|record| (record.id, record.socket))
            .collect()
    }

    /// The place's tab last recorded, on any server, by id and server.
    pub fn tab(&self, place: &PlaceRef) -> Option<(String, PathBuf)> {
        self.tabs(place).pop()
    }

    /// Each of the place's tabs recorded, one on each server its agents
    /// opened on, by id and server, the last made last.
    pub fn tabs(&self, place: &PlaceRef) -> Vec<(String, PathBuf)> {
        self.tab_records(place)
            .unwrap_or_default()
            .into_iter()
            .map(|record| (record.id, record.socket))
            .collect()
    }

    /// herdr run with `args` on the server at `socket`, under `bound`:
    /// its JSON `result`, its refusal, or no answer.
    pub fn call(&self, socket: &Path, args: &[&str], bound: Duration) -> Call {
        self.reply(socket, args, bound)
            .unwrap_or_else(Call::Unanswered)
    }

    /// herdr's answer as `call` reads it; or, where herdr ran and gave no
    /// answer within `bound`, so that it may have done what it was asked,
    /// its words, apart from a call herdr could not be run for, which
    /// asked nothing of it.
    fn reply(&self, socket: &Path, args: &[&str], bound: Duration) -> Result<Call, String> {
        let (success, stdout, stderr) = match self.run(Some(socket), args, bound) {
            Ok(output) => output,
            Err(NoAnswer::Late(words)) => return Err(words),
            Err(NoAnswer::NotRun(words)) => return Ok(Call::Unanswered(words)),
        };
        for text in [&stdout, &stderr] {
            let Ok(answer) = serde_json::from_str::<Value>(text.trim()) else {
                continue;
            };
            if let Some(error) = answer.get("error") {
                return Ok(Call::Refused {
                    code: field(error, "code"),
                    words: field(error, "message"),
                });
            }
            if let Some(result) = answer.get("result") {
                return Ok(Call::Answered(result.clone()));
            }
        }
        Ok(if success {
            Call::Answered(Value::String(stdout))
        } else {
            Call::Refused {
                code: "failed".into(),
                words: format!("herdr {}: {}", unvalued(args), stderr.trim()),
            }
        })
    }

    /// herdr run with `args`, every `HERDR_*` of the caller's stripped and
    /// `socket` passed where one is named, ended once `bound` has passed:
    /// whether it succeeded, and its output and its errors.
    fn run(
        &self,
        socket: Option<&Path>,
        args: &[&str],
        bound: Duration,
    ) -> Result<(bool, String, String), NoAnswer> {
        self.runs.run(&HerdrCall {
            program: &self.program,
            args,
            socket,
            session_home: self.session_home.as_deref(),
            bound,
            env: None,
        })
    }

    /// herdr run with `args` on no server, under `env` alone, every
    /// `HERDR_*` of it stripped, ended once `bound` has passed.
    fn run_under(
        &self,
        env: &BTreeMap<String, String>,
        args: &[&str],
        bound: Duration,
    ) -> Result<(bool, String, String), NoAnswer> {
        self.runs.run(&HerdrCall {
            program: &self.program,
            args,
            socket: None,
            session_home: self.session_home.as_deref(),
            bound,
            env: Some(env),
        })
    }

    /// herdr's answer under the profile's bound.
    fn ask(&self, socket: &Path, args: &[&str]) -> Call {
        self.call(socket, args, self.bound)
    }

    /// The key of the record of the agent under `identity`.
    fn agent_key(&self, identity: &Identity) -> String {
        format!("{AGENTS}{}", digest(&identity.to_string()))
    }

    /// The record of the agent under `identity`; none where none stands.
    fn agent_record(&self, identity: &Identity) -> Result<Option<Value>, String> {
        read_record(&*self.records, &self.agent_key(identity))
    }

    /// The key of the workspace of the place's repository and base on the
    /// server at `socket`.
    fn workspace_key(&self, place: &PlaceRef, socket: &Path) -> String {
        let of = format!("{}\n{}\n{}", socket.display(), place.repository, place.base);
        format!("{WORKSPACES}{}", digest(&of))
    }

    /// The key of the place's tab on the server at `socket`.
    fn tab_key(&self, location: &str, socket: &Path) -> String {
        format!(
            "{TABS}{}",
            digest(&format!("{location}\n{}", socket.display()))
        )
    }

    /// Every record whose key starts with `kind`, its id under `id`, the
    /// first made first.
    fn records_of(&self, kind: &str, id: &str) -> Result<Vec<Record>, String> {
        let mut records: Vec<Record> = every_record(&*self.records, kind)?
            .into_iter()
            .filter_map(|(key, value)| {
                Some(Record {
                    id: value.get(id)?.as_str()?.into(),
                    socket: value.get("socket")?.as_str()?.into(),
                    value,
                    key,
                })
            })
            .collect();
        records.sort_by_key(Record::made);
        Ok(records)
    }

    /// Every workspace recorded, the first made first.
    fn every_workspace(&self) -> Result<Vec<Record>, String> {
        self.records_of(WORKSPACES, "workspace")
    }

    /// Every tab recorded, the first made first.
    fn every_tab(&self) -> Result<Vec<Record>, String> {
        self.records_of(TABS, "tab")
    }

    /// Each workspace recorded for the place's repository and base, one
    /// on each server, the first made first.
    fn base_records(&self, place: &PlaceRef) -> Result<Vec<Record>, String> {
        let mut records = self.every_workspace()?;
        records.retain(|record| of_base(record, place));
        Ok(records)
    }

    /// The workspace recorded for the place's repository and base on the
    /// server at `socket`.
    fn base_record_on(&self, place: &PlaceRef, socket: &Path) -> Result<Option<Record>, String> {
        let mut records = self.base_records(place)?.into_iter();
        Ok(records.find(|record| record.socket == socket))
    }

    /// Each of the place's tabs recorded, one on each server, the first
    /// made first.
    fn tab_records(&self, place: &PlaceRef) -> Result<Vec<Record>, String> {
        let mut records = self.every_tab()?;
        records.retain(|record| of_place(record, place));
        Ok(records)
    }

    /// The pane recorded for the agent under `identity`; none where no
    /// record names one.
    fn kept(&self, identity: &Identity) -> Result<Option<Kept>, String> {
        let record = self.agent_record(identity)?;
        Ok(record.and_then(|record| Self::kept_in(identity, &record)))
    }

    fn kept_in(identity: &Identity, record: &Value) -> Option<Kept> {
        Some(Kept {
            pane: Pane {
                id: record.get("pane")?.as_str()?.into(),
                socket: record.get("socket")?.as_str()?.into(),
            },
            name: record
                .get("name")
                .and_then(Value::as_str)
                .map_or_else(|| herdr_name(identity), str::to_string),
            place: record
                .get("place")
                .and_then(Value::as_str)
                .map(str::to_string),
            trust: record
                .get("trust")
                .and_then(|trust| serde_json::from_value(trust.clone()).ok()),
            ran: record.get("ran").and_then(Value::as_bool).unwrap_or(false),
            program: record
                .get("program")
                .and_then(Value::as_str)
                .map(PathBuf::from),
            pid: record
                .get("pid")
                .and_then(Value::as_u64)
                .and_then(|pid| u32::try_from(pid).ok()),
            started: record.get("started").and_then(Value::as_u64),
        })
    }

    fn keep(&self, identity: &Identity, kept: &Kept) -> Result<(), String> {
        // What the open recorded before herdr made its pane stays.
        let mut record = self
            .agent_record(identity)?
            .filter(Value::is_object)
            .unwrap_or_else(|| json!({ "identity": identity }));
        record["pane"] = json!(kept.pane.id);
        record["socket"] = json!(kept.pane.socket);
        record["name"] = json!(kept.name);
        record["place"] = json!(kept.place);
        record["trust"] = json!(kept.trust);
        record["ran"] = json!(kept.ran);
        record["program"] = json!(kept.program);
        if let (Some(pid), Some(started)) = (kept.pid, kept.started) {
            record["pid"] = json!(pid);
            record["started"] = json!(started);
        }
        write_record(&*self.records, &self.agent_key(identity), &record)
    }

    /// The watch on the agent's exit: the exit notice on the process its
    /// open kept in its record, and no other; where the record keeps no
    /// process, its pane's exit, reading and keeping no process, so the
    /// watch never takes a process the open did not keep, the program run
    /// again by herdr's restore after its own restart among them; gone
    /// where no record stands (an-agent-lives-until-its-machine-sends-its-exit).
    /// Out of reach where the host can arm no notice now.
    /// For a start whose open went unanswered, its pane's exit once what
    /// the open left is found; until then its sender is out of reach, in
    /// the look's words, and gone once nothing of it runs. Out of reach too
    /// where its record cannot be read.
    fn watch_of(&self, identity: &Identity, wake: Wake) -> Box<dyn Watch> {
        let gone =
            || -> Box<dyn Watch> { Box::new(watch::Fixed(Heard::Exited { exit: Exit::Gone })) };
        let lost = |why: String| -> Box<dyn Watch> { Box::new(watch::Fixed(Heard::Lost { why })) };
        match self.left(identity) {
            Ok(Some(record)) => {
                return match self.found_late(identity, record) {
                    Found::At(pane) => self.pane_watch(&pane, wake),
                    Found::Gone => gone(),
                    Found::Unknown(why) => lost(why),
                }
            }
            Ok(None) => {}
            Err(why) => return lost(why),
        }
        let kept = match self.kept(identity) {
            Ok(Some(kept)) => kept,
            Ok(None) => return gone(),
            Err(why) => return lost(why),
        };
        if let (Some(pid), Some(started)) = (kept.pid, kept.started) {
            return match watch::ProcessWatch::on(pid, started, wake) {
                Ok(watch) => Box::new(watch),
                Err(exit::Unarmed::Gone) => gone(),
                Err(exit::Unarmed::Lost(why)) => lost(why),
            };
        }
        self.pane_watch(&kept.pane, wake)
    }

    /// The watch on the pane's exit, by its server's subscription, the
    /// pane read standing once the subscription is made: gone for a pane
    /// or a server gone, and its sender out of reach for a subscription or
    /// a read that does not answer.
    fn pane_watch(&self, pane: &Pane, wake: Wake) -> Box<dyn Watch> {
        let subscription = match self.subscriptions.of(&pane.socket, self.bound) {
            Ok(subscription) => subscription,
            Err(watch::Unsubscribed::Gone) => {
                return Box::new(watch::Fixed(Heard::Exited { exit: Exit::Gone }))
            }
            Err(watch::Unsubscribed::Lost(why)) => {
                return Box::new(watch::Fixed(Heard::Lost { why }))
            }
        };
        let watch = watch::PaneWatch::on(subscription, &pane.id, wake);
        match self.ask(&pane.socket, &["pane", "get", &pane.id]) {
            Call::Answered(info) if info["pane"]["pane_id"].as_str() == Some(pane.id.as_str()) => {
                Box::new(watch)
            }
            Call::Answered(_) => Box::new(watch::Fixed(Heard::Exited { exit: Exit::Gone })),
            Call::Refused { code, .. }
                if code == "pane_not_found" || code == "server_not_running" =>
            {
                Box::new(watch::Fixed(Heard::Exited { exit: Exit::Gone }))
            }
            Call::Refused { code, words } => Box::new(watch::Fixed(Heard::Lost {
                why: format!("herdr refused ({code}): {words}"),
            })),
            Call::Unanswered(why) => Box::new(watch::Fixed(Heard::Lost { why })),
        }
    }

    /// Every pane flume opened, as its records name them, by server and
    /// id.
    fn opened_panes(&self) -> Result<BTreeSet<(PathBuf, String)>, String> {
        let records = every_record(&*self.records, AGENTS)?;
        Ok(records
            .into_iter()
            .filter_map(|(_, record)| {
                Some((
                    record.get("socket")?.as_str()?.into(),
                    record.get("pane")?.as_str()?.to_string(),
                ))
            })
            .collect())
    }

    /// Every tab flume made for a place still recorded, by server and id,
    /// but one a tidy kept, whose place is gone.
    fn place_tabs(&self) -> Result<BTreeSet<(PathBuf, String)>, String> {
        Ok(self
            .every_tab()?
            .into_iter()
            .filter(|record| record.value.get("place").is_some() && record.kept().is_none())
            .map(|record| (record.socket, record.id))
            .collect())
    }

    /// The agent's pane: by its recorded id while herdr lists it there,
    /// else found again by the agent's herdr name, taken only once herdr
    /// lists the pane under that name, its new id recorded before
    /// anything is sent. What an unanswered open left is looked for as
    /// [`late`] says.
    fn found(&self, identity: &Identity) -> Found {
        match self.left(identity) {
            Ok(Some(record)) => return self.found_late(identity, record),
            Ok(None) => {}
            Err(reason) => return Found::Unknown(reason),
        }
        let mut kept = match self.kept(identity) {
            Ok(Some(kept)) => kept,
            Ok(None) => return Found::Gone,
            Err(reason) => return Found::Unknown(reason),
        };
        let pane = &kept.pane;
        match self.ask(&pane.socket, &["pane", "get", &pane.id]) {
            Call::Answered(info) if info["pane"]["pane_id"].as_str() == Some(pane.id.as_str()) => {
                return Found::At(pane.clone())
            }
            Call::Answered(_) => {}
            Call::Refused { code, .. } if code == "pane_not_found" => {}
            Call::Refused { code, .. } if code == "server_not_running" => return Found::Gone,
            Call::Refused { code, words } => {
                return Found::Unknown(format!("herdr refused ({code}): {words}"))
            }
            Call::Unanswered(words) => return Found::Unknown(words),
        }
        match self.ask(&pane.socket, &["agent", "get", &kept.name]) {
            Call::Answered(answer) => {
                let agent = &answer["agent"];
                let (Some(name), Some(id)) = (agent["name"].as_str(), agent["pane_id"].as_str())
                else {
                    return Found::Gone;
                };
                if name != kept.name {
                    return Found::Gone;
                }
                kept.pane.id = id.into();
                match self.keep(identity, &kept) {
                    Ok(()) => Found::At(kept.pane),
                    Err(reason) => Found::Unknown(reason),
                }
            }
            Call::Refused { code, .. } if code == "agent_not_found" => Found::Gone,
            Call::Refused { code, words } => {
                Found::Unknown(format!("herdr refused ({code}): {words}"))
            }
            Call::Unanswered(words) => Found::Unknown(words),
        }
    }

    /// Keeps that the open under `identity` gave its agent the name
    /// `session`.
    fn keep_name(&self, session: &str, identity: &Identity) -> Result<(), String> {
        let named = Named {
            session: session.into(),
            identity: identity.clone(),
        };
        let value = serde_json::to_value(&named).map_err(|error| error.to_string())?;
        write_record(&*self.records, &session_key(session), &value)
    }

    /// The agent an open named `session`, as recorded.
    fn named(&self, session: &str) -> Result<Option<Identity>, String> {
        let record = read_record(&*self.records, &session_key(session))?;
        let named = record.and_then(|record| serde_json::from_value::<Named>(record).ok());
        Ok(named
            .filter(|named| named.session == session)
            .map(|named| named.identity))
    }

    /// `pane`'s address, its server's socket kept under it first.
    fn address_kept(&self, pane: &Pane) -> Result<String, String> {
        kept_address(&*self.records, NAME, &pane.id, &pane.socket)
    }

    /// The pane a session name reaches: its address by its id alone while
    /// herdr lists it on the server the address stands for, and a name an
    /// open gave an agent by the pane its live start holds, found again by
    /// its herdr name. An address whose server this computer does not know
    /// is gone.
    fn reach(&self, session: &str) -> Found {
        let addressed = match addressed(&*self.records, NAME, session) {
            Ok(addressed) => addressed,
            Err(reason) => return Found::Unknown(reason),
        };
        if addressed == Addressed::Gone {
            return Found::Gone;
        }
        if let Addressed::At { id, socket } = addressed {
            let pane = Pane { id, socket };
            return match self.ask(&pane.socket, &["pane", "get", &pane.id]) {
                Call::Answered(info)
                    if info["pane"]["pane_id"].as_str() == Some(pane.id.as_str()) =>
                {
                    Found::At(pane)
                }
                Call::Answered(_) => Found::Gone,
                Call::Refused { code, .. }
                    if code == "pane_not_found" || code == "server_not_running" =>
                {
                    Found::Gone
                }
                Call::Refused { code, words } => {
                    Found::Unknown(format!("herdr refused ({code}): {words}"))
                }
                Call::Unanswered(words) => Found::Unknown(words),
            };
        }
        match self.named(session) {
            Ok(Some(identity)) => self.found(&identity),
            Ok(None) => Found::Gone,
            Err(reason) => Found::Unknown(reason),
        }
    }

    /// The state of a command stage's run in `pane`: stopped once the
    /// pane is gone or its shell is foreground again, working while
    /// anything else is, and unknown where herdr does not say.
    fn run_state(&self, pane: &Pane) -> AgentState {
        let processes = match self.ask(&pane.socket, &["pane", "process-info", "--pane", &pane.id])
        {
            Call::Answered(processes) => processes,
            Call::Refused { code, .. }
                if code == "pane_not_found" || code == "server_not_running" =>
            {
                return AgentState::Stopped
            }
            Call::Refused { .. } | Call::Unanswered(_) => return AgentState::Unknown,
        };
        let processes = processes.get("process_info").cloned().unwrap_or_default();
        let shell = processes.get("shell_pid").and_then(Value::as_u64);
        let foreground = processes
            .get("foreground_process_group_id")
            .and_then(Value::as_u64);
        match (shell, foreground) {
            (Some(shell), Some(foreground)) if shell == foreground => AgentState::Stopped,
            (Some(_), Some(_)) => AgentState::Working,
            _ => AgentState::Unknown,
        }
    }

    /// The state of the agent in `pane`, as herdr reads it.
    fn pane_state(&self, pane: &Pane) -> AgentState {
        let info = match self.ask(&pane.socket, &["pane", "get", &pane.id]) {
            Call::Answered(info) => info,
            Call::Refused { code, .. }
                if code == "pane_not_found" || code == "server_not_running" =>
            {
                return AgentState::Stopped
            }
            Call::Refused { .. } | Call::Unanswered(_) => return AgentState::Unknown,
        };
        let info = info.get("pane").cloned().unwrap_or_default();
        if info
            .get("restore_error")
            .is_some_and(|error| !error.is_null())
        {
            return AgentState::Stopped;
        }
        if info.get("agent").is_some_and(|agent| !agent.is_null()) {
            return status_state(info.get("agent_status").and_then(Value::as_str));
        }
        let Call::Answered(processes) =
            self.ask(&pane.socket, &["pane", "process-info", "--pane", &pane.id])
        else {
            return AgentState::Unknown;
        };
        let processes = processes.get("process_info").cloned().unwrap_or_default();
        let shell = processes.get("shell_pid").and_then(Value::as_u64);
        let foreground = processes
            .get("foreground_process_group_id")
            .and_then(Value::as_u64);
        if shell.is_some() && shell == foreground {
            AgentState::Stopped
        } else {
            AgentState::Unknown
        }
    }

    /// The herdr the profile's calls run, by its full path: its program
    /// where that is absolute, else the first executable of its name on
    /// the `PATH` this command runs under, as a call finds it; none where
    /// there is none.
    fn program_found(&self) -> Option<PathBuf> {
        if self.program.is_absolute() {
            return Some(self.program.clone());
        }
        let path = std::env::var("PATH").unwrap_or_default();
        path.split(':')
            .filter(|dir| !dir.is_empty())
            .map(|dir| Path::new(dir).join(&self.program))
            .find(|candidate| {
                fs::metadata(candidate)
                    .is_ok_and(|found| found.is_file() && found.permissions().mode() & 0o111 != 0)
            })
            .map(|found| {
                if found.is_absolute() {
                    found
                } else {
                    std::env::current_dir()
                        .map(|dir| dir.join(&found))
                        .unwrap_or(found)
                }
            })
    }

    /// The name that herdr knows the session `name` by: `name` itself where
    /// herdr takes it, else one made from it ([`made_name`]). A stream's
    /// session has the stream's name, and a person gives a drive's stream
    /// any name. herdr also takes no name that leaves a session's sockets
    /// no room in a socket's address, so a long one is made shorter there
    /// (an-agent-runs-in-its-streams-session-unless-its-settings-name-another-place).
    fn herdr_session(&self, name: &str) -> String {
        let room = self.sessions_home().map_or(SESSION_NAME_LIMIT, |home| {
            let around = home.join("herdr/sessions").join(LONGEST_SOCKET);
            socket_path_limit().saturating_sub(around.as_os_str().len() + 1)
        });
        if takes(name) && name.len() <= room {
            return name.to_string();
        }
        // A byte is left for the nul that some programs end a path with.
        let made = made_name(name, room.saturating_sub(1));
        if takes(name) && name.len() <= made.len() {
            return name.to_string();
        }
        made
    }

    /// The home that herdr keeps its named sessions under, as its calls
    /// find it: the profile's own, else the environment's.
    fn sessions_home(&self) -> Option<PathBuf> {
        let named = |variable: &str| {
            std::env::var_os(variable)
                .filter(|home| !home.is_empty())
                .map(PathBuf::from)
        };
        self.session_home
            .clone()
            .or_else(|| named(SESSION_HOME))
            .or_else(|| named("HOME").map(|home| home.join(".config")))
    }

    /// The socket of `server`: a session's, as `herdr session list`
    /// lists it running, its server started headless where none runs.
    fn socket_of(&self, server: &Server) -> Result<PathBuf, String> {
        match server {
            Server::Socket(socket) => Ok(socket.clone()),
            Server::Session(name) => {
                let name = self.herdr_session(name);
                match self.running(&name)? {
                    Some(socket) => Ok(socket),
                    None => self.start_session(&name),
                }
            }
        }
    }

    /// The socket of the session `name` where `herdr session list` lists
    /// it running; none where it lists it stopped or not at all.
    fn running(&self, name: &str) -> Result<Option<PathBuf>, String> {
        let (_, listing, _) = self.run(None, &["session", "list", "--json"], self.bound)?;
        let sessions: Value = serde_json::from_str(listing.trim())
            .map_err(|error| format!("herdr session list --json: {error}"))?;
        Ok(sessions
            .get("sessions")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .find(|session| {
                session.get("name").and_then(Value::as_str) == Some(name)
                    && session.get("running") == Some(&Value::Bool(true))
            })
            .and_then(|session| session.get("socket_path")?.as_str())
            .map(PathBuf::from))
    }

    /// Starts the named session's server headless, apart from this
    /// command, and gives its socket once it answers; a server that ends
    /// before herdr lists it running refuses in herdr's words, its
    /// errors kept in a file under `servers` of the profile's folder, which
    /// that server writes.
    fn start_session(&self, name: &str) -> Result<PathBuf, String> {
        let errors = self
            .folder
            .join("servers")
            .join(format!("{}.log", digest(name)));
        let kept = errors
            .parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| fs::File::create(&errors))
            .map_err(|error| format!("{}: {error}", errors.display()))?;
        let mut command = Command::new(&self.program);
        command
            .args(["--session", name, "server"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(kept);
        for (variable, _) in std::env::vars_os() {
            if not_passed_on("HERDR_", &variable) {
                command.env_remove(variable);
            }
        }
        if let Some(home) = &self.session_home {
            command.env(SESSION_HOME, home);
        }
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        let mut child = command
            .spawn()
            .map_err(|error| format!("herdr's session {name} could not be started: {error}"))?;
        let deadline = Instant::now() + self.bound;
        loop {
            if let Some(socket) = self.running(name)? {
                return Ok(socket);
            }
            if let Ok(Some(_)) = child.try_wait() {
                // Another command's server may have come up meanwhile.
                if let Some(socket) = self.running(name)? {
                    return Ok(socket);
                }
                let words = fs::read_to_string(&errors).unwrap_or_default();
                let words = words
                    .lines()
                    .map(str::trim)
                    .filter(|line| !line.is_empty())
                    .collect::<Vec<_>>()
                    .join("; ");
                return Err(format!("herdr refused the session {name}: {words}"));
            }
            if Instant::now() >= deadline {
                return Err(format!(
                    "herdr's session {name} did not start within {} seconds",
                    self.bound.as_secs()
                ));
            }
            std::thread::sleep(POLL);
        }
    }

    /// The pane the settings name, by its address, or by its label or id on
    /// flume's server.
    fn named_pane(&self, beside: &str) -> Result<Pane, String> {
        if let Addressed::At { id, socket } = addressed(&*self.records, NAME, beside)? {
            return Ok(Pane { id, socket });
        }
        let socket = self.socket_of(&self.server)?;
        let panes = self.answered(&socket, &["pane", "list"])?;
        panes
            .get("panes")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .find(|pane| {
                pane.get("pane_id").and_then(Value::as_str) == Some(beside)
                    || pane.get("label").and_then(Value::as_str) == Some(beside)
            })
            .and_then(|pane| pane.get("pane_id").and_then(Value::as_str))
            .map(|id| Pane {
                id: id.into(),
                socket: socket.clone(),
            })
            .ok_or_else(|| format!("no herdr pane is named {beside}"))
    }

    /// herdr's result, or its refusal or silence in its words.
    fn answered(&self, socket: &Path, args: &[&str]) -> Result<Value, String> {
        match self.ask(socket, args) {
            Call::Answered(result) => Ok(result),
            Call::Refused { code, words } => Err(format!("herdr refused ({code}): {words}")),
            Call::Unanswered(words) => Err(words),
        }
    }

    /// A hand-off's call to `agent`, its words `args` gives for the pane's
    /// id, under `bound`: herdr's answer, made again while herdr answers
    /// that the agent is not ready and the agent still runs in its pane,
    /// found again first, until `deadline`. Past it, or once the agent has
    /// ended, herdr's refusal with what ended it. Where herdr gave the
    /// call no answer within `bound`, so that it may have done it, its
    /// words. `pane` is the pane found last.
    fn when_ready(
        &self,
        agent: &Identity,
        pane: &mut Pane,
        deadline: Instant,
        bound: Duration,
        args: impl Fn(&str) -> Vec<String>,
    ) -> Result<Call, String> {
        loop {
            let words = args(&pane.id);
            let words: Vec<&str> = words.iter().map(String::as_str).collect();
            let (code, words) = match self.reply(&pane.socket, &words, bound)? {
                Call::Refused { code, words } if code == NOT_READY => (code, words),
                answer => return Ok(answer),
            };
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(Call::Refused {
                    words: format!(
                        "{words}; handed off again for {:?}, the time a start gives its agent to come up",
                        self.start_timeout
                    ),
                    code,
                });
            }
            std::thread::sleep(READY_BEAT.min(left));
            match self.found(agent) {
                Found::At(found) if self.pane_state(&found) != AgentState::Stopped => *pane = found,
                Found::At(_) | Found::Gone => {
                    return Ok(Call::Refused {
                        words: format!("{words}; the agent has since ended"),
                        code,
                    })
                }
                Found::Unknown(reason) => return Ok(Call::Unanswered(reason)),
            }
        }
    }

    /// The agent's pane with its held input cleared, made again while herdr
    /// reads the agent not ready, within the start's bound from now, which
    /// the hand-off's prompt is then made within; or herdr's refusal in its
    /// words, nothing typed.
    fn cleared(&self, agent: &Identity) -> Result<(Pane, Instant), String> {
        let mut pane = match self.found(agent) {
            Found::At(pane) => pane,
            Found::Gone => return Err(format!("no agent runs under {agent}")),
            Found::Unknown(reason) => return Err(reason),
        };
        let deadline = Instant::now() + self.start_timeout;
        let cleared = self.when_ready(agent, &mut pane, deadline, self.bound, |id| {
            ["agent", "send-keys", id, "ctrl+c"]
                .map(String::from)
                .into()
        });
        // A clearing herdr gave no answer to hands off no prompt, so the
        // send it began is refused.
        match cleared {
            Ok(Call::Answered(_)) => Ok((pane, deadline)),
            Ok(Call::Refused { code, words }) => Err(format!("herdr refused ({code}): {words}")),
            Ok(Call::Unanswered(words)) | Err(words) => Err(words),
        }
    }

    /// The `--cwd` and `--env` arguments of a pane made for the agent in
    /// `start`, the start's own folder: the place, and the host user's
    /// login environment with the agent's environment over it, `PATH`
    /// the agent's ([`agents_path`]), led by `start`'s `hold` where the
    /// start is `held`, linking the kind to the hold's program, and
    /// `SHELL` the start's `shell`, which herdr runs as the pane's shell,
    /// which sets that `PATH` itself, whatever shell herdr runs it under,
    /// and reads no startup file, so nothing reorders it
    /// (the-pane-shell-sets-flumes-path-itself-whatever-shell-runs-it).
    fn made(
        &self,
        place: &PlaceRef,
        command: &AgentCommand,
        start: &Path,
        held: bool,
    ) -> Result<Vec<String>, String> {
        let login = self.login();
        let agents = agents_path(start, command);
        let path = if held {
            format!("{}:{agents}", start.join(HOLD).display())
        } else {
            agents
        };
        let shell = write_pane_shell(
            start,
            login.get("SHELL").map_or("/bin/sh", String::as_str),
            &path,
        )?;
        let mut env: BTreeMap<String, String> = login
            .iter()
            .filter(|(name, _)| !UNSET.contains(&name.as_str()) && !name.starts_with("HERDR_"))
            .map(|(name, value)| (name.clone(), value.clone()))
            .collect();
        env.extend(command.env.clone());
        env.insert("SHELL".into(), shell.display().to_string());
        env.insert("PATH".into(), path);
        let mut args = vec!["--cwd".to_string(), place.location.clone()];
        for (name, value) in env {
            args.extend(["--env".to_string(), format!("{name}={value}")]);
        }
        Ok(args)
    }

    /// A new pane for the agent in the place, made with `made`'s cwd and
    /// environment: a split beside the pane named, or, on the server of
    /// the session `at` names or of flume's own, in the place's tab of the
    /// workspace of its repository and base, each made and recorded with
    /// its server when first needed; the open's record, by `asked`, written
    /// before herdr is asked to make any of them
    /// (an-agent-runs-in-its-streams-session-unless-its-settings-name-another-place).
    fn new_pane(
        &self,
        place: &PlaceRef,
        at: &OpenIn,
        made: &[String],
        asked: &late::Asked<'_>,
    ) -> Result<Pane, String> {
        let short = asked.identity.place.as_str();
        let split = |pane: &Pane| -> Result<Pane, String> {
            let mut args: Vec<&str> = vec!["pane", "split", &pane.id, "--direction", "right"];
            args.extend(made.iter().map(String::as_str));
            args.push("--no-focus");
            let split = self.answered(&pane.socket, &args)?;
            pane_id(&split, "pane").map(|id| Pane {
                id,
                socket: pane.socket.clone(),
            })
        };
        let socket = match at {
            OpenIn::Beside { pane } => {
                let beside = self.named_pane(pane)?;
                self.record_asked(place, &beside.socket, asked)?;
                return split(&beside);
            }
            OpenIn::Own => self.socket_of(&self.server)?,
            OpenIn::Session { name } => self.socket_of(&Server::Session(name.clone()))?,
        };
        self.record_asked(place, &socket, asked)?;
        let workspace = self.standing_workspace(place, &socket)?;
        let Some(workspace) = workspace else {
            let label = base_label(place);
            let mut args: Vec<&str> = vec!["workspace", "create"];
            args.extend(made.iter().map(String::as_str));
            args.extend(["--label", &label, "--no-focus"]);
            let created = self.answered(&socket, &args)?;
            let workspace = created["workspace"]["workspace_id"]
                .as_str()
                .ok_or_else(|| format!("herdr gave no workspace in {created}"))?;
            self.keep_workspace(place, workspace, &socket)?;
            let tab = created["tab"]["tab_id"]
                .as_str()
                .ok_or_else(|| format!("herdr gave no tab in {created}"))?;
            self.answered(&socket, &["tab", "rename", tab, short])?;
            self.keep_tab(place, tab, workspace, &socket, short)?;
            return pane_id(&created, "root_pane").map(|id| Pane { id, socket });
        };
        if let Some(tab) = self
            .tab_records(place)?
            .into_iter()
            .find(|tab| tab.socket == socket)
        {
            let panes = self.answered(&socket, &["pane", "list", "--workspace", &workspace])?;
            let in_tab = panes["panes"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|pane| pane["tab_id"].as_str() == Some(tab.id.as_str()))
                .and_then(|pane| pane["pane_id"].as_str());
            if let Some(id) = in_tab {
                // A tab a tidy kept is the place's own again.
                self.mark_kept(&tab, None);
                return split(&Pane {
                    id: id.into(),
                    socket: socket.clone(),
                });
            }
        }
        let mut args: Vec<&str> = vec!["tab", "create", "--workspace", &workspace];
        args.extend(made.iter().map(String::as_str));
        args.extend(["--label", short, "--no-focus"]);
        let created = self.answered(&socket, &args)?;
        let tab = created["tab"]["tab_id"]
            .as_str()
            .ok_or_else(|| format!("herdr gave no tab in {created}"))?;
        self.keep_tab(place, tab, &workspace, &socket, short)?;
        pane_id(&created, "root_pane").map(|id| Pane { id, socket })
    }

    fn keep_workspace(
        &self,
        place: &PlaceRef,
        workspace: &str,
        socket: &Path,
    ) -> Result<(), String> {
        let made = 1 + self.every_workspace()?.last().map_or(0, Record::made);
        write_record(
            &*self.records,
            &self.workspace_key(place, socket),
            &json!({
                "made": made,
                "workspace": workspace,
                "socket": socket,
                "repository": place.repository,
                "base": place.base,
                "label": base_label(place),
            }),
        )
    }

    fn keep_tab(
        &self,
        place: &PlaceRef,
        tab: &str,
        workspace: &str,
        socket: &Path,
        short: &str,
    ) -> Result<(), String> {
        let made = 1 + self.every_tab()?.last().map_or(0, Record::made);
        write_record(
            &*self.records,
            &self.tab_key(&place.location, socket),
            &json!({
                "made": made,
                "tab": tab,
                "workspace": workspace,
                "socket": socket,
                "label": short,
                "place": place.location,
            }),
        )
    }

    /// The workspace recorded for the place's repository and base on
    /// `socket` where herdr still lists it there; its record dropped
    /// otherwise.
    fn standing_workspace(
        &self,
        place: &PlaceRef,
        socket: &Path,
    ) -> Result<Option<String>, String> {
        let Some(record) = self.base_record_on(place, socket)? else {
            return Ok(None);
        };
        let listing = self.answered(socket, &["workspace", "list"])?;
        let listed = listing["workspaces"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|listed| listed["workspace_id"].as_str() == Some(record.id.as_str()));
        if listed {
            return Ok(Some(record.id));
        }
        self.forget_workspace(&record);
        Ok(None)
    }

    /// Waits until `deadline` for the pane's shell to come to its prompt:
    /// for its screen to show the shell's first output, which, the shell
    /// reading no startup file, is its prompt or what the shell says as
    /// it starts; herdr's answer, `timeout` where the screen shows
    /// nothing by then.
    fn prompt(&self, pane: &Pane, deadline: Instant) -> Call {
        let wait = deadline.saturating_duration_since(Instant::now());
        let timeout = wait.as_millis().to_string();
        self.call(
            &pane.socket,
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
            wait + PAST_TIMEOUT,
        )
    }

    /// The pane's visible lines once they show the folder-trust question
    /// flume answers, or once the program has drawn and its screen holds
    /// still without it, so neither a dialog half drawn nor one not yet
    /// drawn is taken for what the screen shows; for up to [`TRUST_SETTLE`] or the
    /// settle the profile was given. herdr may call the program ready
    /// before it draws anything, so a screen still as it was at the first
    /// read is settled only after [`TRUST_DRAW`] or the draw the profile
    /// was given; where herdr said the program is held at a question,
    /// `blocked`, a question is waited for until the bound, as it may be
    /// drawn late.
    fn settled(&self, pane: &Pane, trust: &FolderTrust, blocked: bool) -> String {
        let began = Instant::now();
        let deadline = began + self.trust_settle;
        let first = self.visible(pane);
        let mut last = first.clone();
        let mut still = Instant::now();
        while !matches!(asked(&last, trust), Asked::Trust { .. })
            && Instant::now() < deadline
            && !self.silent()
        {
            std::thread::sleep(TRUST_BEAT);
            let screen = self.visible(pane);
            if screen != last {
                still = Instant::now();
            } else if (!blocked || asked(&last, trust) != Asked::Nothing)
                && still.elapsed() >= TRUST_STILL
                && (screen != first || began.elapsed() >= self.trust_draw)
            {
                break;
            }
            last = screen;
        }
        last
    }

    /// Answers the folder-trust question in `pane` from its screen, within
    /// [`TRUST_WAIT`]: the next key while another choice has the focus,
    /// the confirming key only while the yes choice has it, each key sent
    /// once the screen shows what the last did, and read again until the
    /// question is gone. Nothing is ever confirmed on another choice, so
    /// "No, exit" is never answered. Where the question is not on the
    /// screen once it holds still, or by [`TRUST_SETTLE`] where herdr said
    /// the program is `blocked`, it was not asked, and any other question
    /// there is sent no key
    /// (flume-answers-for-an-agent-only-whether-it-may-work-in-the-place).
    fn trust(&self, pane: &Pane, trust: &FolderTrust, blocked: bool) -> Trusted {
        let deadline = Instant::now() + TRUST_WAIT;
        let mut screen = self.settled(pane, trust, blocked);
        match asked(&screen, trust) {
            Asked::Trust { .. } => {}
            Asked::Other { why } => return Trusted::Other(held_at(&why, &screen)),
            Asked::Nothing => return Trusted::NotAsked(screen),
        }
        // The screen a key was last sent at, and when.
        let mut sent: Option<(String, Instant)> = None;
        loop {
            let Asked::Trust { focused } = asked(&screen, trust) else {
                return Trusted::Answered;
            };
            if Instant::now() >= deadline || self.silent() {
                return Trusted::Unanswered(screen);
            }
            let waiting = sent
                .as_ref()
                .is_some_and(|(at, when)| *at == screen && when.elapsed() < TRUST_REDRAW);
            if !waiting {
                let key = if focused { &trust.confirm } else { &trust.next };
                // By the pane, which herdr answers whether or not it
                // lists an agent in it.
                let mut keys = vec!["pane", "send-keys", pane.id.as_str()];
                keys.extend(key.split_whitespace());
                if let Err(reason) = self.answered(&pane.socket, &keys) {
                    return Trusted::Unanswered(format!("{screen}\n{reason}"));
                }
                sent = Some((screen.clone(), Instant::now()));
            }
            std::thread::sleep(TRUST_BEAT);
            screen = self.visible(pane);
        }
    }

    /// herdr's answer to agent start, `args`, within `bound`; or, where a
    /// question stands still on the pane's screen [`ASKED_AFTER`] on with
    /// no answer, as before a dialog herdr does not know, its own
    /// `timeout`, read then rather than at the bound. The call is left to
    /// end by itself, since herdr only waits in it.
    fn agent_start(
        &self,
        pane: &Pane,
        args: &[&str],
        bound: Duration,
        trust: Option<&FolderTrust>,
    ) -> Call {
        let Some(trust) = trust else {
            return self.call(&pane.socket, args, bound);
        };
        let (answers, answer) = std::sync::mpsc::channel();
        let (herdr, socket) = (self.clone(), pane.socket.clone());
        let args: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
        std::thread::spawn(move || {
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            let _ = answers.send(herdr.call(&socket, &args, bound));
        });
        let mut wait = ASKED_AFTER;
        let mut last = None;
        loop {
            match answer.recv_timeout(wait) {
                Ok(answer) => return answer,
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                    return Call::Unanswered("the call of agent start ended with no answer".into())
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            }
            wait = TRUST_STILL;
            if self.silent() {
                continue;
            }
            let screen = self.visible(pane);
            let asks = asked(&screen, trust) != Asked::Nothing;
            if asks && last.as_ref() == Some(&screen) {
                return Call::Refused {
                    code: "timeout".into(),
                    words: "a question stands on the pane's screen".into(),
                };
            }
            last = Some(screen);
        }
    }

    /// The pane's visible lines, or herdr's words where it gave none.
    fn visible(&self, pane: &Pane) -> String {
        match self.ask(
            &pane.socket,
            &[
                "pane", "read", &pane.id, "--source", "visible", "--format", "text",
            ],
        ) {
            Call::Answered(Value::String(text)) => text,
            Call::Answered(other) => other.to_string(),
            Call::Refused { code, words } => format!("herdr refused ({code}): {words}"),
            Call::Unanswered(words) => words,
        }
    }

    /// The pane closed, its agent's record and the start's folder with it;
    /// each left as it stands where herdr gave a call of the open's no
    /// answer, the close's among them.
    fn abandon(&self, identity: &Identity, pane: &Pane, bin: &Path) {
        let _ = self.ask(&pane.socket, &["pane", "close", &pane.id]);
        if self.silent() {
            return;
        }
        self.forget_agent(identity);
        if let Some(start) = bin.parent() {
            let _ = fs::remove_dir_all(start);
        }
    }

    /// Whether the program in the pane's foreground is `program`, by its
    /// path or, for a program a script starts, the script's path among its
    /// arguments; or what ran in its place
    /// (a-start-opens-only-where-the-terminal-runs-the-program-the-settings-name).
    /// While herdr shows nothing in the foreground, as when a loaded host's
    /// shell has not yet run the line herdr answered for, the pane is read
    /// again until `deadline`, the start's own bound. It answers the id of
    /// the process it read running the program, which the open keeps.
    fn runs(&self, pane: &Pane, program: &Path, deadline: Instant) -> Result<u32, String> {
        loop {
            match self.runs_now(pane, program) {
                Err(Ran::Nothing(_)) if Instant::now() + TAKEN_BEAT < deadline => {
                    std::thread::sleep(TAKEN_BEAT);
                }
                Err(Ran::Nothing(reason) | Ran::Other(reason)) => return Err(reason),
                Ok(pid) => return Ok(pid),
            }
        }
    }

    /// One reading of whether the pane's foreground runs `program`, and
    /// the id of the process that runs it where one does.
    fn runs_now(&self, pane: &Pane, program: &Path) -> Result<u32, Ran> {
        let info = self
            .answered(&pane.socket, &["pane", "process-info", "--pane", &pane.id])
            .map_err(Ran::Other)?;
        match program_process(&foreground(&info), program) {
            Ok(pid) => Ok(pid),
            Err(ran) if ran.is_empty() => Err(Ran::Nothing(format!(
                "herdr shows nothing running in the pane {}, not {}",
                pane.id,
                program.display()
            ))),
            Err(ran) => Err(Ran::Other(format!(
                "the pane {} ran {} rather than {}, the program the settings name",
                pane.id,
                ran.join(", "),
                program.display()
            ))),
        }
    }

    /// Whether the pane runs flume's pane shell for the start in `start`,
    /// read once the pane shows its first output: that shell marks its
    /// start before it runs anything. Otherwise herdr ran a shell of its
    /// own choosing, which may ask a question of its own as it starts:
    /// why nothing is typed there, naming what herdr shows running, its
    /// login mode and the reload that a running server takes it by
    /// (a-zsh-pane-shell-starts-as-sh-so-no-global-zshenv-sets-its-path,
    /// flume-answers-for-an-agent-only-whether-it-may-work-in-the-place).
    fn pane_shell_ran(&self, pane: &Pane, start: &Path) -> Result<(), String> {
        if start.join(PANE_SHELL_RAN).exists() {
            return Ok(());
        }
        let shown = match self.ask(&pane.socket, &["pane", "process-info", "--pane", &pane.id]) {
            Call::Answered(info) => foreground(&info)
                .into_iter()
                .map(|process| process.cmdline.unwrap_or_else(|| process.args.join(" ")))
                .filter(|ran| !ran.is_empty())
                .collect::<Vec<_>>()
                .join(", "),
            Call::Refused { .. } | Call::Unanswered(_) => String::new(),
        };
        let ran = if shown.is_empty() {
            String::new()
        } else {
            format!(", {shown},")
        };
        Err(format!(
            "herdr ran its own shell{ran} in the pane {}, not flume's pane shell, so flume typed \
             nothing: set [terminal] shell_mode = \"login\" in herdr's configuration and run \
             herdr server reload-config \
             (a-zsh-pane-shell-starts-as-sh-so-no-global-zshenv-sets-its-path)",
            pane.id
        ))
    }

    /// The panes on `socket` that `within` takes, flume opened none of,
    /// by id.
    fn foreign_panes(
        &self,
        socket: &Path,
        workspace: &str,
        opened: &BTreeSet<(PathBuf, String)>,
        within: impl Fn(&Value) -> bool,
    ) -> Result<Vec<String>, String> {
        let panes = match self.ask(socket, &["pane", "list", "--workspace", workspace]) {
            Call::Answered(panes) => panes,
            // A workspace herdr closed holds no pane.
            Call::Refused { code, .. } if code == "workspace_not_found" => return Ok(vec![]),
            Call::Refused { code, words } => {
                return Err(format!("herdr refused ({code}): {words}"))
            }
            Call::Unanswered(words) => return Err(words),
        };
        Ok(panes["panes"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|pane| within(pane))
            .filter_map(|pane| pane["pane_id"].as_str())
            .filter(|id| !opened.contains(&(socket.to_path_buf(), (*id).to_string())))
            .map(str::to_string)
            .collect())
    }

    /// The records of the gone place's agents dropped, their panes gone
    /// with its tab; or why any stands on.
    fn forget_place(&self, place: &PlaceRef) -> Result<(), String> {
        for (key, record) in every_record(&*self.records, AGENTS)? {
            if record["place"].as_str() == Some(place.location.as_str()) {
                self.records.remove(&key)?;
            }
        }
        Ok(())
    }

    /// The record of the agent under `identity` dropped, whose pane is
    /// gone. One that could not be dropped names a pane that is gone, so
    /// the next look for it finds it gone again.
    fn forget_agent(&self, identity: &Identity) {
        let _ = self.records.remove(&self.agent_key(identity));
    }

    /// The base's workspace `record` names closed once it holds no tab of
    /// a live place and no pane flume did not open: what was closed, none
    /// where it stands for a live place or is gone, or what was kept and
    /// what holds it
    /// (when-a-place-goes-what-the-terminal-made-for-it-goes-and-nothing-a-person-put-there).
    /// A workspace kept is recorded with what holds it, as `kept`, which
    /// status's `kept` reads, asking herdr nothing; one that holds a live
    /// place's tab keeps no such words. The record of a tab a tidy kept in
    /// it goes once herdr no longer lists that tab
    /// (an-agent-lives-until-its-machine-sends-its-exit).
    fn tidy_workspace(
        &self,
        place: &PlaceRef,
        record: &Record,
        opened: &BTreeSet<(PathBuf, String)>,
    ) -> Result<Option<String>, String> {
        let (workspace, socket) = (&record.id, &record.socket);
        let label = base_label(place);
        let Some(listed) = self.listed_tabs(workspace, socket)? else {
            // herdr closes a workspace with its last tab.
            self.forget_workspace(record);
            return Ok(Some(format!("the workspace {label}")));
        };
        self.forget_kept_tabs(workspace, socket, &listed);
        let places = self.place_tabs()?;
        if listed
            .iter()
            .any(|tab| places.contains(&(socket.clone(), tab.clone())))
        {
            self.mark_kept(record, None);
            return Ok(None);
        }
        // Panes herdr could not be read for may be a person's, so the
        // workspace is left as it stands.
        let foreign = self
            .foreign_panes(socket, workspace, opened, |_| true)
            .map_err(|reason| {
                format!(
                    "the workspace {} ({workspace}), which herdr could not be read for: {reason}",
                    record.label()
                )
            })?;
        if !foreign.is_empty() {
            let kept = format!(
                "the workspace {} ({workspace}), held by the pane {} flume did not open",
                record.label(),
                foreign.join(", ")
            );
            self.mark_kept(record, Some(&kept));
            return Err(kept);
        }
        match self.ask(socket, &["workspace", "close", workspace]) {
            Call::Answered(_) => {
                self.forget_workspace(record);
                Ok(Some(format!("the workspace {label}")))
            }
            Call::Refused { code, .. } if code == "workspace_not_found" => {
                self.forget_workspace(record);
                Ok(None)
            }
            Call::Refused { code, words } => Err(format!(
                "the workspace {label} ({workspace}): herdr refused ({code}): {words}"
            )),
            Call::Unanswered(words) => Err(format!("the workspace {label} ({workspace}): {words}")),
        }
    }

    /// The tabs herdr lists in the workspace, by id; none where herdr no
    /// longer has the workspace.
    fn listed_tabs(
        &self,
        workspace: &str,
        socket: &Path,
    ) -> Result<Option<BTreeSet<String>>, String> {
        match self.ask(socket, &["tab", "list", "--workspace", workspace]) {
            Call::Answered(tabs) => Ok(Some(
                tabs["tabs"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|tab| tab["tab_id"].as_str())
                    .map(str::to_string)
                    .collect(),
            )),
            Call::Refused { code, .. } if code == "workspace_not_found" => Ok(None),
            Call::Refused { code, words } => Err(format!("herdr refused ({code}): {words}")),
            Call::Unanswered(words) => Err(words),
        }
    }

    /// The record of a workspace herdr no longer has dropped, and that of
    /// each tab a tidy kept in it, so nothing names or asks about either
    /// again. A record that could not be dropped is asked about once more,
    /// and dropped then.
    fn forget_workspace(&self, record: &Record) {
        let _ = self.records.remove(&record.key);
        self.forget_kept_tabs(&record.id, &record.socket, &BTreeSet::new());
    }

    /// The record of each tab a tidy kept in the workspace dropped, but of
    /// those in `listed`.
    fn forget_kept_tabs(&self, workspace: &str, socket: &Path, listed: &BTreeSet<String>) {
        for tab in self.every_tab().unwrap_or_default() {
            if tab.kept().is_some()
                && tab.socket == socket
                && tab.value["workspace"].as_str() == Some(workspace)
                && !listed.contains(&tab.id)
            {
                let _ = self.records.remove(&tab.key);
            }
        }
    }

    /// Where the place's clues show, as `shown_at` gives it, from the
    /// records of every workspace and every tab, and of the agent. Or why
    /// the agent's cannot be read.
    fn shown_among(
        &self,
        workspaces: &[Record],
        tabs: &[Record],
        place: &PlaceRef,
        agent: Option<&Identity>,
    ) -> Result<ShownAt, String> {
        let kept = agent.map(|agent| self.kept(agent)).transpose()?;
        let pane = kept.flatten().map(|kept| kept.pane);
        // A tab a tidy kept is no longer the place's.
        let tabs: Vec<&Record> = tabs
            .iter()
            .filter(|tab| of_place(tab, place) && tab.kept().is_none())
            .collect();
        let tab = pane
            .as_ref()
            .and_then(|pane| tabs.iter().find(|tab| tab.socket == pane.socket))
            .or(tabs.last());
        let bases = workspaces.iter().filter(|base| of_base(base, place));
        let bases: Vec<&Record> = bases.collect();
        let base = match tab {
            Some(tab) => bases.iter().find(|base| base.socket == tab.socket),
            None => bases.last(),
        };
        Ok(ShownAt {
            place: tab.map(|tab| tab.named()),
            agent: pane.map(|pane| pane.shown()),
            base: base.map(|base| base.named()),
            bases: bases.iter().map(|base| base.named()).collect(),
        })
    }

    /// `record` written again with `kept`, the words of what holds its
    /// workspace or tab, or with none, its place in the order as it was;
    /// nothing written where it holds them already. Where it cannot be
    /// written, the next tidy of the base says what holds it again.
    fn mark_kept(&self, record: &Record, kept: Option<&str>) {
        let mut value = record.value.clone();
        match (kept, value.as_object_mut()) {
            (Some(words), Some(map)) => {
                map.insert("kept".into(), json!(words));
            }
            (None, Some(map)) => {
                map.remove("kept");
            }
            (_, None) => return,
        }
        if value != record.value {
            let _ = write_record(&*self.records, &record.key, &value);
        }
    }
}

/// The longest path that a socket's address holds on this host.
fn socket_path_limit() -> usize {
    // SAFETY: an address of all zeros is a valid `sockaddr_un`.
    let address: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    address.sun_path.len()
}

/// The key of the record of the agent an open named `session`.
fn session_key(session: &str) -> String {
    format!("{SESSIONS}{}", digest(session))
}

/// Whether a workspace's record is one of the place's repository and base.
fn of_base(record: &Record, place: &PlaceRef) -> bool {
    record.value["repository"].as_str() == Some(place.repository.as_str())
        && record.value["base"].as_str() == Some(place.base.as_str())
}

/// Whether a tab's record is one of the place's.
fn of_place(record: &Record, place: &PlaceRef) -> bool {
    record.value["place"].as_str() == Some(place.location.as_str())
}

/// Each tab of `tabs` and workspace of `workspaces` that a tidy kept, in
/// that tidy's words, but a workspace in which a live place's tab is
/// recorded on its server.
fn kept_among(workspaces: &[Record], tabs: &[Record]) -> Vec<String> {
    let standing = workspaces.iter().filter(|record| {
        !tabs.iter().any(|tab| {
            tab.kept().is_none()
                && tab.socket == record.socket
                && tab.value["workspace"].as_str() == Some(record.id.as_str())
        })
    });
    tabs.iter()
        .chain(standing)
        .filter_map(|record| record.kept().map(str::to_string))
        .collect()
}

/// Why nothing is read of what flume made in herdr.
fn unread_records(reason: &str) -> String {
    format!("what flume made in herdr, whose records could not be read: {reason}")
}

/// The pane the calling command runs in, as herdr's environment names it.
pub fn caller() -> Option<Pane> {
    caller_of(
        crate::commands::asked::var("HERDR_PANE_ID").as_deref(),
        crate::commands::asked::var("HERDR_SOCKET_PATH").as_deref(),
    )
}

/// The pane `HERDR_PANE_ID` names on the server `HERDR_SOCKET_PATH`, both
/// set; none otherwise.
fn caller_of(id: Option<&str>, socket: Option<&str>) -> Option<Pane> {
    let (id, socket) = (id?, socket?);
    (!id.is_empty() && !socket.is_empty()).then(|| Pane {
        id: id.into(),
        socket: socket.into(),
    })
}

/// The state directory herdr gives flume's herdr plugin, beside flume's
/// own state directory `flume_state`: `$XDG_STATE_HOME/herdr/plugins/
/// agentplot.flume` where flume's is `$XDG_STATE_HOME/flume`.
pub fn plugin_state(flume_state: &Path) -> Option<PathBuf> {
    flume_state
        .parent()
        .map(|state| state.join("herdr/plugins").join(PLUGIN))
}

/// flume's herdr plugin's id (`plugins/herdr/herdr-plugin.toml`).
pub const PLUGIN: &str = "agentplot.flume";

/// The agent's herdr name, made from the identity: at most 32 of the
/// characters herdr's rule `[a-z][a-z0-9_-]{0,31}` allows, its start's
/// number followed by `r<resume>` for a resume, ending in a digest of the
/// whole identity, its resume among it, so it is unique on the server and
/// a resume's differs from its start's
/// (each-agent-carries-an-identity-that-no-other-live-agent-carries).
pub fn herdr_name(identity: &Identity) -> String {
    let words: String = format!(
        "f-{}-{}-{}",
        identity.place,
        identity.stage,
        start_word(identity)
    )
    .to_lowercase()
    .chars()
    .map(|c| {
        if c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-' {
            c
        } else {
            '-'
        }
    })
    .take(23)
    .collect();
    format!("{words}-{}", &digest(&identity.to_string())[..8])
}

/// The start's number in an agent's name, `<start>` for a start and
/// `<start>r<resume>` for a resume of it, within the names' characters.
fn start_word(identity: &Identity) -> String {
    match identity.resume {
        0 => identity.start.to_string(),
        resume => format!("{}r{resume}", identity.start),
    }
}

/// The line a run's pane's shell is given by `pane run`: the words of the
/// run's hold, then the command's program and its arguments, each
/// single-quoted whole, a `'` in it written `'\''`, so the shell reads
/// none of a word and the run starts in its hold
/// (every-process-of-a-stages-agent-ends-with-the-agent).
pub fn run_line(command: &AgentCommand) -> String {
    command
        .hold
        .iter()
        .chain(std::iter::once(&command.program))
        .chain(&command.args)
        .map(|word| format!("'{}'", word.replace('\'', "'\\''")))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The variables of the login environment a pane is not given: the
/// shell's own of the shell that read it, and those the pane's own
/// shell and flume set.
const UNSET: [&str; 6] = ["PATH", "SHELL", "PWD", "OLDPWD", "SHLVL", "_"];

/// The folder of a held start's own, beside its `bin`, that links the
/// kind's name to the hold's program, which the pane's shell runs.
const HOLD: &str = "hold";

/// The program a held start's hold runs, which sets the agent's `PATH`
/// and runs the start's own link: the one every host flume runs on keeps
/// at this path, as Rex's start script runs it.
const ENV: &str = "/usr/bin/env";

/// The `PATH` an agent started in `start`, the start's own folder, runs
/// under, held or not: `start`'s `bin`, linking the kind's name to the
/// program, then the command's `PATH`, else flume's own, else
/// `/usr/bin:/bin`; so the first of the kind's name on it names the
/// program, as the SessionStart hook reads it
/// (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
fn agents_path(start: &Path, command: &AgentCommand) -> String {
    format!(
        "{}:{}",
        start.join("bin").display(),
        command
            .env
            .get("PATH")
            .cloned()
            .or_else(|| std::env::var("PATH").ok())
            .unwrap_or_else(|| "/usr/bin:/bin".into())
    )
}

/// `link` made a link to `to`, its folder made and any file there before
/// it removed.
fn linked(link: &Path, to: &Path) -> std::io::Result<()> {
    if let Some(folder) = link.parent() {
        fs::create_dir_all(folder)?;
    }
    match fs::remove_file(link) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    std::os::unix::fs::symlink(to, link)
}

/// The pane's shell for a host user whose login shell is `login`, written
/// in the start's folder `start` as `shell`, whose path it gives. The
/// shell first makes its mark, `shell.ran` in `start`, which this removes
/// where one is left from before, so flume reads that the shell runs in
/// the pane before it types there; the mark names the shell's process, so
/// flume tells the pane of an unanswered open where the system hides the
/// shell's environment
/// (a-zsh-pane-shell-starts-as-sh-so-no-global-zshenv-sets-its-path).
/// Then it sets `PATH` to `path`, flume's for the place, before anything
/// starts, since herdr may run this shell under another, a login shell
/// that sets `PATH` again; then zsh started as sh, bash with `--noprofile
/// --norc`, any other `/bin/sh`, each reading no startup file of the
/// host's, `ENV` and `BASH_ENV` unset, and `SHELL` the user's own again
/// for what runs in it
/// (the-pane-shell-sets-flumes-path-itself-whatever-shell-runs-it). zsh
/// reads its global zshenv, `/etc/zshenv` where it was built so, before
/// any option it is given takes effect, `-f` among them, and a host's
/// global zshenv may set `PATH` again, as NixOS's does; zsh started as sh
/// reads none of its own startup files, and reads as `ENV` only `start`'s
/// `shell.env`, which turns it back to zsh's own emulation and unsets
/// `ENV` (a-zsh-pane-shell-starts-as-sh-so-no-global-zshenv-sets-its-path).
/// So the `PATH` flume set is the pane's, whatever shell herdr wraps it in.
pub fn write_pane_shell(start: &Path, login: &str, path: &str) -> Result<PathBuf, String> {
    let shell = start.join("shell");
    let ran = start.join(PANE_SHELL_RAN);
    match fs::remove_file(&ran) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
            return Err(format!("{}: {error}", ran.display()))
        }
        _ => {}
    }
    let name = Path::new(login)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let (env, exec) = match name.as_str() {
        "zsh" => {
            let env = start.join("shell.env");
            fs::write(&env, PANE_ZSH_ENV).map_err(|error| format!("{}: {error}", env.display()))?;
            (
                format!(
                    "# zsh started as sh reads no global zshenv, which -f does not skip.\nENV={}\nexport ENV\n",
                    quoted(&env.display().to_string())
                ),
                format!("{} --emulate sh -i", quoted(login)),
            )
        }
        "bash" => (
            String::new(),
            format!("{} --noprofile --norc", quoted(login)),
        ),
        _ => (String::new(), "/bin/sh -i".to_string()),
    };
    let script = format!(
        "#!/bin/sh\n# flume's pane shell: PATH is flume's, whatever shell ran this one, and no startup file of the host's is read, so PATH stays as flume set it.\n# Its mark, its process, which flume reads before it types into the pane.\necho \"$$\" > {}\nunset ENV BASH_ENV\nPATH={}\nexport PATH\nSHELL={}\nexport SHELL\n{env}exec {exec}\n",
        quoted(&ran.display().to_string()),
        quoted(path),
        quoted(login)
    );
    fs::write(&shell, script)
        .and_then(|()| fs::set_permissions(&shell, fs::Permissions::from_mode(0o755)))
        .map_err(|error| format!("{}: {error}", shell.display()))?;
    Ok(shell)
}

/// What a zsh pane shell, started as sh, reads as `ENV`: zsh's own
/// emulation again, as for the user's zsh, and `ENV` unset, so no shell
/// started in the pane reads it.
const PANE_ZSH_ENV: &str = "# flume's pane shell: zsh, started as sh, in its own emulation again.\nunset ENV\nemulate zsh\n";

fn field(value: &Value, name: &str) -> String {
    value
        .get(name)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

/// `args` as words a refusal may carry: each `--env NAME=value` given as
/// `NAME=<set>`, since a value may be a secret, and the text a relay
/// types by `pane send-text` as `<typed>`, so no words of flume's repeat
/// what a person typed
/// (a-relay-carries-a-persons-screen-and-keys-and-keeps-nothing).
fn unvalued(args: &[&str]) -> String {
    let mut words = Vec::with_capacity(args.len());
    let mut env = false;
    let typed = matches!(args, ["pane", "send-text", _, _]);
    for (at, arg) in args.iter().enumerate() {
        if env {
            let name = arg.split_once('=').map_or(*arg, |(name, _)| name);
            words.push(format!("{name}={}", flume_seams::SET));
        } else if typed && at == 3 {
            words.push("<typed>".to_string());
        } else {
            words.push((*arg).to_string());
        }
        env = *arg == "--env";
    }
    words.join(" ")
}

/// A key as herdr 0.9.5's `pane send-keys` takes it, which spells every
/// key it types as flume spells it: its `ctrl+`, `alt+` and `shift+` as
/// flume leads it, then its own name; or, for a key herdr 0.9.5 names
/// none of, bare or led, why it cannot be typed, naming it.
pub fn herdr_key(key: &Key) -> Result<String, String> {
    if CANNOT_TYPE.contains(&key.name) {
        return Err(format!("{key} is a key herdr 0.9.5 cannot type"));
    }
    Ok(key.to_string())
}

/// flume's key names herdr 0.9.5's `pane send-keys` names none of, bare
/// or led, which the tools layer reads from the pinned herdr.
pub const CANNOT_TYPE: [KeyName; 6] = [
    KeyName::Delete,
    KeyName::Insert,
    KeyName::Home,
    KeyName::End,
    KeyName::PageUp,
    KeyName::PageDown,
];

/// The relay of one agent's pane: its pane as found at the ask, found
/// again by the agent's herdr name where it moved, each call under the
/// profile's environment and socket and bounded at one second; and, once it
/// asked for a size, the control that the pane's relays share
/// (a-relay-carries-a-persons-screen-and-keys-and-keeps-nothing).
struct HerdrRelay {
    herdr: Herdr,
    identity: Identity,
    pane: Pane,
    /// The pane's rows as last read, and when.
    rows: Option<(Option<u32>, Instant)>,
    control: Option<Arc<control::Shared>>,
}

impl HerdrRelay {
    /// The pane found again by the agent's herdr name, where a call
    /// answered that its id holds none: there, gone, or unread in
    /// herdr's words.
    fn found_again(&mut self) -> Found {
        let found = self.herdr.found(&self.identity);
        if let Found::At(pane) = &found {
            self.pane = pane.clone();
        }
        found
    }

    /// `args` with the pane's id after their first two words, asked of
    /// the pane's server within the relay's bound.
    fn on_pane(&self, verb: &[&str], rest: &[&str]) -> Call {
        let mut args: Vec<&str> = verb.to_vec();
        args.push(&self.pane.id);
        args.extend_from_slice(rest);
        self.herdr.call(&self.pane.socket, &args, RELAY_BOUND)
    }

    /// The pane's rows, by `pane get <pane>`'s `scroll.viewport_rows`, read
    /// again once [`ROWS_EVERY`] passed; none where herdr gives none. herdr
    /// gives a pane's width only with its border, in the layout of whoever
    /// last drew it, so no columns are given.
    fn rows(&mut self) -> Option<u32> {
        if let Some((rows, _)) = self.rows.filter(|(_, at)| at.elapsed() < ROWS_EVERY) {
            return rows;
        }
        let rows = match self.on_pane(&["pane", "get"], &[]) {
            Call::Answered(got) => got["pane"]["scroll"]["viewport_rows"]
                .as_u64()
                .and_then(|rows| u32::try_from(rows).ok()),
            _ => None,
        };
        self.rows = Some((rows, Instant::now()));
        rows
    }

    /// What the pane shows as `screen`, with the columns and the rows that
    /// a control of a relay of this process holds, or else its rows.
    fn shown(&mut self, screen: String) -> RelayScreen {
        let control = self.control.clone().or_else(|| control::asked(&self.pane));
        let held = control.and_then(|control| control.holds(&self.herdr, &self.pane));
        let (columns, rows) = match held {
            Some((columns, rows)) => {
                self.rows = None;
                (Some(columns), Some(rows))
            }
            None => (None, self.rows()),
        };
        RelayScreen::Shows(ScreenShown {
            columns,
            rows,
            ..ScreenShown::from(screen)
        })
    }
}

impl Relay for HerdrRelay {
    fn every(&self) -> Duration {
        RELAY_EVERY
    }

    /// `pane read <pane> --source visible --format ansi`; gone where the
    /// server does not run or the pane is not found again.
    fn screen(&mut self) -> RelayScreen {
        let read = ["--source", "visible", "--format", "ansi"];
        for again in [false, true] {
            match self.on_pane(&["pane", "read"], &read) {
                Call::Answered(Value::String(screen)) => return self.shown(screen),
                Call::Answered(other) => return self.shown(other.to_string()),
                Call::Refused { code, .. } if code == "server_not_running" => {
                    return RelayScreen::Gone
                }
                Call::Refused { code, .. } if code == "pane_not_found" && !again => {
                    match self.found_again() {
                        Found::At(_) => continue,
                        Found::Gone => return RelayScreen::Gone,
                        Found::Unknown(reason) => return RelayScreen::Unread { reason },
                    }
                }
                Call::Refused { code, .. } if code == "pane_not_found" => return RelayScreen::Gone,
                Call::Refused { code, words } => {
                    return RelayScreen::Unread {
                        reason: format!("herdr refused ({code}): {words}"),
                    }
                }
                Call::Unanswered(reason) => return RelayScreen::Unread { reason },
            }
        }
        RelayScreen::Gone
    }

    /// Text by `pane send-text <pane> <text>`; keys by `pane send-keys
    /// <pane> <key>…`, a key herdr 0.9.5 cannot type refused, named,
    /// nothing sent for it, and each run of keys around it typed in order,
    /// one call each, the input then refused naming each key not typed.
    fn typed(&mut self, input: &Typed) -> Result<(), String> {
        let keys = match input {
            Typed::Text(text) => return self.on_pane_again(&["pane", "send-text"], &[text]),
            Typed::Keys(keys) => keys,
        };
        let mut runs: Vec<Vec<String>> = vec![vec![]];
        let mut untyped = vec![];
        for key in keys {
            match herdr_key(key) {
                Ok(name) => runs.last_mut().expect("a run").push(name),
                Err(why) => {
                    untyped.push(why);
                    runs.push(vec![]);
                }
            }
        }
        for run in runs.iter().filter(|run| !run.is_empty()) {
            let run: Vec<&str> = run.iter().map(String::as_str).collect();
            self.on_pane_again(&["pane", "send-keys"], &run)?;
        }
        if untyped.is_empty() {
            Ok(())
        } else {
            let (them, were) = if untyped.len() == 1 {
                ("it", "it")
            } else {
                ("them", "them")
            };
            Err(format!(
                "{}; nothing was sent for {them}, and the keys around {were} were typed",
                untyped.join("; ")
            ))
        }
    }

    /// By a control of the pane, where no client is attached to its server,
    /// which this process's relays of the pane share and the last of them
    /// ends, as [`control`] says.
    fn size(&mut self, columns: u32, rows: u32) -> Result<(), String> {
        let control = match &self.control {
            Some(control) => control.clone(),
            None => self.control.insert(control::shared(&self.pane)).clone(),
        };
        self.rows = None;
        control.size(&self.herdr, &self.pane, columns, rows)
    }
}

impl HerdrRelay {
    /// `verb` with the pane's id and `rest`, found again once and asked
    /// there where herdr finds no pane by its id, which it answers before
    /// it writes a byte; a refusal in herdr's words.
    fn on_pane_again(&mut self, verb: &[&str], rest: &[&str]) -> Result<(), String> {
        for again in [false, true] {
            match self.on_pane(verb, rest) {
                Call::Answered(_) => return Ok(()),
                Call::Refused { code, .. } if code == "pane_not_found" && !again => {
                    match self.found_again() {
                        Found::At(_) => continue,
                        Found::Gone => break,
                        Found::Unknown(reason) => return Err(reason),
                    }
                }
                Call::Refused { code, words } => {
                    return Err(format!("herdr refused ({code}): {words}"))
                }
                Call::Unanswered(reason) => return Err(reason),
            }
        }
        Err(format!(
            "herdr holds no pane of the agent {}",
            self.identity
        ))
    }
}

/// What came of the folder-trust question at a start.
enum Trusted {
    /// The screen held still without the question.
    NotAsked(String),
    /// The screen shows a question flume does not answer: why, and the
    /// screen.
    Other(String),
    /// The question was answered yes and is gone from the screen.
    Answered,
    /// The question still stands, with the screen.
    Unanswered(String),
}

/// The pane id under `key` of a herdr result.
/// An agent's state as herdr's `agent_status` gives it: working as
/// working, idle and done as waiting, blocked as asking, and anything
/// else, herdr's unknown among it, as unknown.
fn status_state(status: Option<&str>) -> AgentState {
    match status {
        Some("working") => AgentState::Working,
        Some("idle" | "done") => AgentState::Waiting,
        Some("blocked") => AgentState::Asking,
        _ => AgentState::Unknown,
    }
}

fn pane_id(result: &Value, key: &str) -> Result<String, String> {
    result
        .get(key)
        .and_then(|pane| pane.get("pane_id"))
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| format!("herdr gave no {key} in {result}"))
}

impl Terminal for Herdr {
    fn open(
        &self,
        place: &PlaceRef,
        folder: &str,
        command: &AgentCommand,
        identity: &Identity,
        at: &OpenIn,
        session: Option<&str>,
    ) -> Opened {
        let beside = matches!(at, OpenIn::Beside { .. });
        if self.silence.is_none() {
            if let Err(reason) = self.agent_record(identity) {
                return Opened::Refused { reason };
            }
            if self.state(identity) != AgentState::Stopped {
                return Opened::Refused {
                    reason: format!("an agent is live under {identity}"),
                };
            }
            if let Some(name) = session {
                let holder = match self.named(name) {
                    Ok(holder) => holder,
                    Err(reason) => return Opened::Refused { reason },
                };
                if let Some(holder) = holder {
                    if holder != *identity && self.state(&holder) != AgentState::Stopped {
                        return Opened::Refused {
                            reason: format!(
                                "the live agent {holder} carries the session name {name}"
                            ),
                        };
                    }
                }
            }
            return self.listened(identity, |herdr| {
                herdr.open(place, folder, command, identity, at, session)
            });
        }
        let Some(kind) = command.kind.as_deref() else {
            return Opened::Refused {
                reason: format!(
                    "herdr starts a known agent program by its kind, and {} names none",
                    command.program
                ),
            };
        };
        if !KINDS.contains(&kind) {
            return Opened::Refused {
                reason: format!(
                    "herdr knows no kind {kind}, so {} cannot run under herdr; its kinds are {}",
                    command.program,
                    KINDS.join(", ")
                ),
            };
        }
        let path = command
            .env
            .get("PATH")
            .cloned()
            .or_else(|| std::env::var("PATH").ok())
            .unwrap_or_default();
        let Some(program) = program_path(&command.program, &path) else {
            return Opened::Refused {
                reason: format!("the program {} is on no folder of PATH", command.program),
            };
        };
        // The start's own folder links the kind's name to the program, or
        // to flume's launcher where the command carries its words, which is
        // given the rest of them, then the program's absolute path, and
        // becomes the program in that process
        // (flume-runs-every-program-its-terminal-can-start-under-a-profile).
        let (linked_to, launcher_args) = match command.launcher.split_first() {
            None => (program.clone(), &[][..]),
            Some((launcher, args)) => match program_path(launcher, &path) {
                Some(launcher) => (launcher, args),
                None => {
                    return Opened::Refused {
                        reason: format!("flume's launcher {launcher} is on no folder of PATH"),
                    }
                }
            },
        };
        // Where the command carries its hold's words, a folder of the
        // start's own links the kind's name to the hold's program and leads
        // the pane's `PATH`, so the shell runs the hold, given the rest of
        // them; the hold runs `/usr/bin/env`, which gives the agent the
        // `PATH` of a start with no hold and runs the start's own link, so
        // the program runs in its hold and the first of the kind's name on
        // its `PATH` names it, as the SessionStart hook reads it
        // (every-process-of-a-stages-agent-ends-with-the-agent,
        // a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
        let held = match command.hold.split_first() {
            None => None,
            Some((hold, args)) => match program_path(hold, &path) {
                Some(hold) => Some((hold, args)),
                None => {
                    return Opened::Refused {
                        reason: format!(
                            "the start's hold's program {hold} is on no folder of PATH"
                        ),
                    }
                }
            },
        };
        // A folder named by the identity's digest, since an identity's
        // `:` would split `PATH`.
        let start = Path::new(folder)
            .join("herdr")
            .join(digest(&identity.to_string()));
        let bin = start.join("bin");
        let link = bin.join(kind);
        let links = std::iter::once((link.clone(), linked_to)).chain(
            held.as_ref()
                .map(|(hold, _)| (start.join(HOLD).join(kind), hold.clone())),
        );
        for (link, linked_to) in links {
            if let Err(error) = linked(&link, &linked_to) {
                return Opened::Refused {
                    reason: format!("{}: {error}", link.display()),
                };
            }
        }
        let made = match self.made(place, command, &start, held.is_some()) {
            Ok(made) => made,
            Err(reason) => return Opened::Refused { reason },
        };
        let asked = late::Asked {
            identity,
            command,
            start: &start,
            ran: false,
            beside,
        };
        let pane = match self.new_pane(place, at, &made, &asked) {
            Ok(pane) => pane,
            Err(reason) => return self.unmade(identity, reason),
        };
        let kept = Kept {
            pane: pane.clone(),
            name: herdr_name(identity),
            place: (!beside).then(|| place.location.clone()),
            trust: command
                .folder_trust
                .clone()
                .filter(|trust| !trust.forms.is_empty()),
            ran: false,
            program: Some(program.clone()),
            pid: None,
            started: None,
        };
        if let Err(reason) = self.keep(identity, &kept) {
            self.abandon(identity, &pane, &bin);
            return Opened::Refused { reason };
        }
        // herdr types the start into the pane's shell, which must be at
        // its prompt: until its line editor takes the terminal, a line
        // past the terminal's canonical limit is refused, and under load a
        // new pane's shell comes to its prompt after herdr is first asked.
        let deadline = Instant::now() + self.start_timeout;
        match self.prompt(&pane, deadline) {
            Call::Answered(_) => {}
            Call::Refused { code, words } if code == "timeout" => {
                return Opened::NotComeUp {
                    screen: format!(
                        "{}\nthe pane's shell showed no prompt: herdr refused ({code}): {words}",
                        self.visible(&pane)
                    ),
                }
            }
            Call::Refused { code, words } => {
                self.abandon(identity, &pane, &bin);
                return Opened::Refused {
                    reason: format!("herdr refused ({code}): {words}"),
                };
            }
            Call::Unanswered(words) => {
                self.abandon(identity, &pane, &bin);
                return Opened::Refused { reason: words };
            }
        }
        if let Err(reason) = self.pane_shell_ran(&pane, &start) {
            self.abandon(identity, &pane, &bin);
            return Opened::Refused { reason };
        }
        // Asked again, with what is left of the start's bound and at least
        // herdr's shortest, while herdr answers that the terminal cannot
        // yet take the line, as the shell may draw its prompt, or say
        // something as it starts, before its line editor takes the
        // terminal; nothing was typed.
        let program_word = program.to_string_lossy().into_owned();
        let agents_path = format!("PATH={}", agents_path(&start, command));
        let link_word = link.to_string_lossy().into_owned();
        let mut words: Vec<&str> = vec![];
        if let Some((_, hold_args)) = &held {
            words.extend(hold_args.iter().map(String::as_str));
            words.extend([ENV, agents_path.as_str(), link_word.as_str()]);
        }
        if !command.launcher.is_empty() {
            words.extend(launcher_args.iter().map(String::as_str));
            words.push(&program_word);
        }
        words.extend(command.args.iter().map(String::as_str));
        let trust = command
            .folder_trust
            .as_ref()
            .filter(|trust| !trust.forms.is_empty());
        let started = loop {
            let left = deadline
                .saturating_duration_since(Instant::now())
                .max(SHORTEST_START);
            let timeout = left.as_millis().to_string();
            let mut args: Vec<&str> = vec![
                "agent",
                "start",
                &kept.name,
                "--kind",
                kind,
                "--pane",
                &pane.id,
                "--timeout",
                &timeout,
                "--",
            ];
            args.extend(&words);
            match self.agent_start(&pane, &args, left + PAST_TIMEOUT, trust) {
                Call::Refused { code, .. }
                    if code == NOT_YET_TAKEN && Instant::now() + TAKEN_BEAT < deadline =>
                {
                    std::thread::sleep(TAKEN_BEAT)
                }
                answer => break answer,
            }
        };
        // herdr's answer is one signal and the screen another: the trust
        // question is read off the screen and answered whatever herdr
        // answered, since herdr may read the dialog ready, blocked or
        // neither, and may answer before it is drawn. Any other question
        // on the screen of a program herdr reads ready is the first settle's
        // to name, so a screen that only looks like one never costs an
        // opened agent its record.
        match started {
            Call::Answered(_) => {
                if let Some(trust) = trust {
                    if let Trusted::Unanswered(screen) = self.trust(&pane, trust, false) {
                        return Opened::Held { screen };
                    }
                }
            }
            Call::Refused { code, .. } if code == NOT_READY => {
                let Some(trust) = trust else {
                    return Opened::Held {
                        screen: self.visible(&pane),
                    };
                };
                match self.trust(&pane, trust, true) {
                    Trusted::Answered => {}
                    Trusted::NotAsked(screen)
                    | Trusted::Other(screen)
                    | Trusted::Unanswered(screen) => return Opened::Held { screen },
                }
                let wait = TRUST_WAIT.as_millis().to_string();
                let waited = self.call(
                    &pane.socket,
                    &[
                        "agent",
                        "wait",
                        &kept.name,
                        "--until",
                        "idle",
                        "--timeout",
                        &wait,
                    ],
                    TRUST_WAIT + PAST_TIMEOUT,
                );
                if !matches!(waited, Call::Answered(_)) {
                    return Opened::Held {
                        screen: self.visible(&pane),
                    };
                }
            }
            // herdr's server drops a pending name at the start's deadline,
            // a moment before its command's own deadline, so a command
            // that polls in between answers that the name no longer owns
            // the terminal where it means the start timed out: both are
            // read off the screen alike.
            Call::Refused { code, .. } if code == "timeout" || code == "agent_name_not_found" => {
                let answered = trust.map(|trust| self.trust(&pane, trust, false));
                match answered {
                    Some(Trusted::Answered) => {}
                    Some(Trusted::Other(screen) | Trusted::Unanswered(screen)) => {
                        return Opened::Held { screen }
                    }
                    Some(Trusted::NotAsked(_)) | None => {
                        return Opened::NotComeUp {
                            screen: self.visible(&pane),
                        }
                    }
                }
            }
            // The terminal took no line within the start's bound: the
            // shell never came to its prompt, and nothing was typed.
            Call::Refused { code, words } if code == NOT_YET_TAKEN => {
                return Opened::NotComeUp {
                    screen: format!("{}\nherdr refused ({code}): {words}", self.visible(&pane)),
                }
            }
            Call::Refused { code, words } => {
                self.abandon(identity, &pane, &bin);
                let reason = if code == "agent_name_taken" {
                    format!("an agent is live under {identity}: herdr refused ({code}): {words}")
                } else {
                    format!("herdr refused ({code}): {words}")
                };
                return Opened::Refused { reason };
            }
            Call::Unanswered(words) => {
                self.abandon(identity, &pane, &bin);
                return Opened::Refused { reason: words };
            }
        }
        let pid = match self.runs(&pane, &program, deadline) {
            Ok(pid) => pid,
            Err(reason) => {
                self.abandon(identity, &pane, &bin);
                return Opened::Refused { reason };
            }
        };
        // The open keeps the process it checked running the program, by
        // its id and the time it started, before it answers opened, so the
        // agent's watch takes that process and no other; where its start
        // does not read, it keeps neither, and the watch is its pane's
        // (an-agent-lives-until-its-machine-sends-its-exit).
        if let Some(started) = crate::host::process::started(pid) {
            let kept = Kept {
                pid: Some(pid),
                started: Some(started),
                ..kept
            };
            if let Err(reason) = self.keep(identity, &kept) {
                self.abandon(identity, &pane, &bin);
                return Opened::Refused { reason };
            }
        }
        if let Some(name) = session {
            if let Err(reason) = self.keep_name(name, identity) {
                self.abandon(identity, &pane, &bin);
                return Opened::Refused { reason };
            }
        }
        Opened::Opened {
            carried: false,
            printed: None,
        }
    }

    /// A command stage's run: its pane made as an agent's is, in the place
    /// with the run's environment and the pane shell that sets flume's
    /// `PATH`; once the shell shows its prompt, its line run there by
    /// `pane run`, each word quoted so the shell reads none of it. No
    /// agent is started and no kind is checked; the pane is recorded under
    /// the run's identity, as an agent's is
    /// (a-command-stage-runs-one-declared-command-in-place-of-an-agent).
    fn run(
        &self,
        place: &PlaceRef,
        folder: &str,
        command: &AgentCommand,
        identity: &Identity,
        at: &OpenIn,
        session: Option<&str>,
    ) -> Opened {
        let beside = matches!(at, OpenIn::Beside { .. });
        if self.silence.is_none() {
            if let Err(reason) = self.agent_record(identity) {
                return Opened::Refused { reason };
            }
            if self.state(identity) != AgentState::Stopped {
                return Opened::Refused {
                    reason: format!("a run or an agent is live under {identity}"),
                };
            }
            return self.listened(identity, |herdr| {
                Terminal::run(herdr, place, folder, command, identity, at, session)
            });
        }
        let start = Path::new(folder)
            .join("herdr")
            .join(digest(&identity.to_string()));
        let bin = start.join("bin");
        if let Err(error) = fs::create_dir_all(&bin) {
            return Opened::Refused {
                reason: format!("{}: {error}", bin.display()),
            };
        }
        let made = match self.made(place, command, &start, false) {
            Ok(made) => made,
            Err(reason) => return Opened::Refused { reason },
        };
        let asked = late::Asked {
            identity,
            command,
            start: &start,
            ran: true,
            beside,
        };
        let pane = match self.new_pane(place, at, &made, &asked) {
            Ok(pane) => pane,
            Err(reason) => return self.unmade(identity, reason),
        };
        let kept = Kept {
            pane: pane.clone(),
            name: herdr_name(identity),
            place: (!beside).then(|| place.location.clone()),
            trust: None,
            ran: true,
            program: None,
            pid: None,
            started: None,
        };
        if let Err(reason) = self.keep(identity, &kept) {
            self.abandon(identity, &pane, &bin);
            return Opened::Refused { reason };
        }
        let deadline = Instant::now() + self.start_timeout;
        match self.prompt(&pane, deadline) {
            Call::Answered(_) => {}
            Call::Refused { code, words } if code == "timeout" => {
                return Opened::NotComeUp {
                    screen: format!(
                        "{}\nthe pane's shell showed no prompt: herdr refused ({code}): {words}",
                        self.visible(&pane)
                    ),
                }
            }
            Call::Refused { code, words } => {
                self.abandon(identity, &pane, &bin);
                return Opened::Refused {
                    reason: format!("herdr refused ({code}): {words}"),
                };
            }
            Call::Unanswered(words) => {
                self.abandon(identity, &pane, &bin);
                return Opened::Refused { reason: words };
            }
        }
        if let Err(reason) = self.pane_shell_ran(&pane, &start) {
            self.abandon(identity, &pane, &bin);
            return Opened::Refused { reason };
        }
        let line = run_line(command);
        match self.ask(&pane.socket, &["pane", "run", &pane.id, &line]) {
            Call::Answered(_) => {}
            Call::Refused { code, words } => {
                self.abandon(identity, &pane, &bin);
                return Opened::Refused {
                    reason: format!("herdr refused ({code}): {words}"),
                };
            }
            Call::Unanswered(words) => {
                self.abandon(identity, &pane, &bin);
                return Opened::Refused { reason: words };
            }
        }
        if let Some(name) = session {
            if let Err(reason) = self.keep_name(name, identity) {
                self.abandon(identity, &pane, &bin);
                return Opened::Refused { reason };
            }
        }
        Opened::Opened {
            carried: false,
            printed: None,
        }
    }

    /// As the module's doc says: the turn seen on herdr's answer, not seen
    /// on `agent_prompt_stalled` or `timeout` or on no answer within its
    /// bound, made again on `agent_not_ready`, and refused otherwise.
    fn send_watching(&self, agent: &Identity, text: &str, within: Duration) -> SentWatching {
        let (mut pane, deadline) = match self.cleared(agent) {
            Ok(cleared) => cleared,
            Err(reason) => return SentWatching::Refused { reason },
        };
        let timeout = within.as_millis().to_string();
        let prompted = self.when_ready(agent, &mut pane, deadline, within + PAST_TIMEOUT, |id| {
            [
                "agent",
                "prompt",
                id,
                text,
                "--wait",
                "--until",
                "working",
                "--until",
                "blocked",
                "--timeout",
                &timeout,
            ]
            .map(String::from)
            .into()
        });
        match prompted {
            Ok(Call::Answered(_)) => SentWatching::Began,
            Ok(Call::Refused { code, words }) if code == STALLED || code == "timeout" => {
                SentWatching::NotSeen {
                    why: format!("herdr answered ({code}): {words}"),
                }
            }
            Ok(Call::Refused { code, words }) => SentWatching::Refused {
                reason: format!("herdr refused ({code}): {words}"),
            },
            Ok(Call::Unanswered(reason)) => SentWatching::Refused { reason },
            Err(why) => SentWatching::NotSeen { why },
        }
    }

    fn send(&self, agent: &Identity, text: &str) -> Sent {
        let (mut pane, deadline) = match self.cleared(agent) {
            Ok(cleared) => cleared,
            Err(reason) => return Sent::Refused { reason },
        };
        let prompted = self.when_ready(agent, &mut pane, deadline, self.bound, |id| {
            ["agent", "prompt", id, text].map(String::from).into()
        });
        match prompted {
            Ok(Call::Answered(_)) => Sent::Sent,
            Ok(Call::Refused { code, words }) => Sent::Refused {
                reason: format!("herdr refused ({code}): {words}"),
            },
            Ok(Call::Unanswered(reason)) => Sent::Refused { reason },
            Err(why) => Sent::Unknown { why },
        }
    }

    /// herdr types into a running agent's pane by `agent prompt`, so an
    /// agent is kept open for an answer under it
    /// (an-agent-that-needs-an-answer-is-kept-open-for-a-time).
    fn sends(&self) -> bool {
        true
    }

    fn state(&self, agent: &Identity) -> AgentState {
        match self.found(agent) {
            Found::At(pane) => match self.kept(agent) {
                Ok(Some(kept)) if kept.ran => self.run_state(&pane),
                Ok(_) => self.pane_state(&pane),
                Err(_) => AgentState::Unknown,
            },
            Found::Gone => AgentState::Stopped,
            Found::Unknown(_) => AgentState::Unknown,
        }
    }

    fn send_to(&self, session: &str, text: &str) -> ToSession {
        let pane = match self.reach(session) {
            Found::At(pane) => pane,
            Found::Gone => return ToSession::NotFound,
            Found::Unknown(reason) => return ToSession::Refused { reason },
        };
        // Only a pane that waits is typed into, its held input cleared
        // first; one at work is refused with nothing typed, so a notice or
        // a message never lands in a turn under way
        // (a-roles-deliveries-wait-at-its-address-and-reach-its-session-as-one-batch).
        match self.pane_state(&pane) {
            AgentState::Waiting => {}
            AgentState::Working => {
                return ToSession::Refused {
                    reason: format!("the session {session} works, so nothing was typed into it"),
                }
            }
            AgentState::Stopped => return ToSession::NotFound,
            state => {
                return ToSession::Refused {
                    reason: format!(
                        "the session {session} reads {state:?}, so nothing was typed into it"
                    ),
                }
            }
        }
        let clear = ["agent", "send-keys", pane.id.as_str(), "ctrl+c"];
        if let Err(reason) = self.answered(&pane.socket, &clear) {
            return ToSession::Refused { reason };
        }
        // A prompt herdr gave no answer to within its bound may have been
        // typed, so it is unknown, as `send` reads one.
        let prompt = ["agent", "prompt", pane.id.as_str(), text];
        match self.reply(&pane.socket, &prompt, self.bound) {
            Ok(Call::Answered(_)) => ToSession::Sent,
            Ok(Call::Refused { code, words }) => ToSession::Refused {
                reason: format!("herdr refused ({code}): {words}"),
            },
            Ok(Call::Unanswered(reason)) => ToSession::Refused { reason },
            Err(why) => ToSession::Unknown { why },
        }
    }

    fn session_state(&self, session: &str) -> Option<AgentState> {
        match self.reach(session) {
            Found::At(pane) => match self.pane_state(&pane) {
                AgentState::Stopped => None,
                state => Some(state),
            },
            Found::Gone => None,
            Found::Unknown(_) => Some(AgentState::Unknown),
        }
    }

    fn screen(&self, agent: &Identity) -> Option<String> {
        let Found::At(pane) = self.found(agent) else {
            return None;
        };
        match self.ask(
            &pane.socket,
            &[
                "pane", "read", &pane.id, "--source", "visible", "--format", "text",
            ],
        ) {
            Call::Answered(Value::String(text)) => Some(text),
            _ => None,
        }
    }

    /// The folder-trust question the open was given, answered from the
    /// pane's screen as open answers it, where the screen shows it now, or
    /// any other question the screen holds still at
    /// (flume-answers-for-an-agent-only-whether-it-may-work-in-the-place).
    /// A record that cannot be read tells nothing of the question, so
    /// nothing is answered, and the next settle reads it again.
    fn answer_trust(&self, agent: &Identity) -> TrustAnswer {
        let kept = self.kept(agent).unwrap_or_default();
        let Some(trust) = kept.and_then(|kept| kept.trust) else {
            return TrustAnswer::NotAsked;
        };
        let Found::At(pane) = self.found(agent) else {
            return TrustAnswer::NotAsked;
        };
        let screen = self.visible(&pane);
        match asked(&screen, &trust) {
            Asked::Nothing => return TrustAnswer::NotAsked,
            // A dialog still being drawn is read at the next settle.
            Asked::Other { why } => {
                std::thread::sleep(TRUST_STILL);
                return match self.visible(&pane) == screen {
                    true => TrustAnswer::Held {
                        screen: held_at(&why, &screen),
                    },
                    false => TrustAnswer::NotAsked,
                };
            }
            Asked::Trust { .. } => {}
        }
        match self.trust(&pane, &trust, false) {
            Trusted::Answered => TrustAnswer::Answered,
            Trusted::NotAsked(_) => TrustAnswer::NotAsked,
            Trusted::Other(screen) | Trusted::Unanswered(screen) => TrustAnswer::Held { screen },
        }
    }

    fn close(&self, agent: &Identity) -> Closed {
        let pane = match self.found(agent) {
            Found::At(pane) => pane,
            Found::Gone => {
                self.forget_agent(agent);
                return Closed::Closed;
            }
            Found::Unknown(reason) => return Closed::Refused { reason },
        };
        match self.ask(&pane.socket, &["pane", "close", &pane.id]) {
            Call::Answered(_) => {}
            Call::Refused { code, .. } if code == "pane_not_found" => {}
            Call::Refused { code, words } => {
                return Closed::Refused {
                    reason: format!("herdr refused ({code}): {words}"),
                }
            }
            Call::Unanswered(words) => return Closed::Refused { reason: words },
        }
        match self.ask(&pane.socket, &["pane", "get", &pane.id]) {
            Call::Refused { code, .. } if code == "pane_not_found" => {
                self.forget_agent(agent);
                Closed::Closed
            }
            Call::Unanswered(words) => Closed::Refused { reason: words },
            _ => Closed::Refused {
                reason: format!("herdr's pane {} still stands", pane.id),
            },
        }
    }

    /// The place's tab closed on every server a record names, then the
    /// base's workspace on each of those servers, or on every server where
    /// the place had no tab, each once it holds no tab of a live place and
    /// no pane flume did not open
    /// (when-a-place-goes-what-the-terminal-made-for-it-goes-and-nothing-a-person-put-there).
    /// Where the records cannot be read, nothing is closed and what they say
    /// is kept in their words.
    fn tidy(&self, place: &PlaceRef) -> TerminalTidy {
        let mut tidy = TerminalTidy::default();
        let read = self.opened_panes().and_then(|opened| {
            let (tabs, bases) = (self.tab_records(place)?, self.base_records(place)?);
            Ok((opened, tabs, bases))
        });
        let (opened, tabs, bases) = match read {
            Ok(read) => read,
            Err(reason) => {
                tidy.kept.push(unread_records(&reason));
                return tidy;
            }
        };
        let servers: BTreeSet<PathBuf> = tabs.iter().map(|tab| tab.socket.clone()).collect();
        for record in &tabs {
            let (tab, socket) = (&record.id, &record.socket);
            let label = record.label().to_string();
            let workspace = record.value["workspace"]
                .as_str()
                .unwrap_or_default()
                .to_string();
            match self.foreign_panes(socket, &workspace, &opened, |pane| {
                pane["tab_id"].as_str() == Some(tab.as_str())
            }) {
                Err(reason) => tidy.kept.push(format!(
                    "the tab {label} ({tab}), which herdr could not be read for: {reason}"
                )),
                Ok(foreign) if !foreign.is_empty() => {
                    // The tab kept is recorded with what holds it, which
                    // status's `kept` reads, and stands for no live place
                    // (an-agent-lives-until-its-machine-sends-its-exit).
                    let kept = format!(
                        "the tab {label} ({tab}), held by the pane {} flume did not open",
                        foreign.join(", ")
                    );
                    self.mark_kept(record, Some(&kept));
                    tidy.kept.push(kept);
                }
                Ok(_) => match self.ask(socket, &["tab", "close", tab]) {
                    Call::Answered(_) => {
                        tidy.closed.push(format!("the tab {label}"));
                        if let Err(reason) = self.records.remove(&record.key) {
                            tidy.kept
                                .push(format!("the record of the tab {label}: {reason}"));
                        }
                    }
                    Call::Refused { code, .. } if code == "tab_not_found" => {
                        if let Err(reason) = self.records.remove(&record.key) {
                            tidy.kept
                                .push(format!("the record of the tab {label}: {reason}"));
                        }
                    }
                    Call::Refused { code, words } => tidy.kept.push(format!(
                        "the tab {label} ({tab}): herdr refused ({code}): {words}"
                    )),
                    Call::Unanswered(words) => {
                        tidy.kept.push(format!("the tab {label} ({tab}): {words}"))
                    }
                },
            }
        }
        if let Err(reason) = self.forget_place(place) {
            tidy.kept
                .push(format!("the records of the place's agents: {reason}"));
        }
        for record in bases
            .iter()
            .filter(|record| servers.is_empty() || servers.contains(&record.socket))
        {
            match self.tidy_workspace(place, record, &opened) {
                Ok(Some(closed)) => tidy.closed.push(closed),
                Ok(None) => {}
                Err(kept) => tidy.kept.push(kept),
            }
        }
        tidy
    }

    /// Each tab and workspace a tidy kept, with what held it then, from
    /// the records alone, but a workspace in which a live place's tab is
    /// recorded on its server: it asks herdr nothing
    /// (an-agent-lives-until-its-machine-sends-its-exit).
    /// Records that cannot be read are said among them.
    fn kept(&self) -> Vec<String> {
        let read = self
            .every_workspace()
            .and_then(|workspaces| Ok(kept_among(&workspaces, &self.every_tab()?)));
        read.unwrap_or_else(|reason| vec![unread_records(&reason)])
    }

    /// The records of workspaces and of tabs read once for all that is
    /// asked: herdr is asked nothing of what it keeps. Records that cannot
    /// be read are said among what it kept, whatever is asked, and what they
    /// would show is shown nowhere.
    fn read_for_status(&self, ask: &StatusAsk) -> StatusReading {
        let read = self
            .every_workspace()
            .and_then(|workspaces| Ok((workspaces, self.every_tab()?)));
        let (workspaces, tabs) = match read {
            Ok(read) => read,
            Err(reason) => {
                return StatusReading {
                    kept: vec![unread_records(&reason)],
                    shown: ask.shown.iter().map(|_| ShownAt::default()).collect(),
                }
            }
        };
        let mut kept = match ask.kept {
            true => kept_among(&workspaces, &tabs),
            false => vec![],
        };
        let mut shown = vec![];
        for of in &ask.shown {
            let at = self.shown_among(&workspaces, &tabs, &of.place, of.agent.as_ref());
            shown.push(at.unwrap_or_else(|reason| {
                let words = unread_records(&reason);
                if !kept.contains(&words) {
                    kept.push(words);
                }
                ShownAt::default()
            }));
        }
        StatusReading { kept, shown }
    }

    fn show(&self, place: &PlaceRef, clues: &Clues) -> Shown {
        let mut failures = vec![];
        let mut shown = false;
        if let Some(agent) = &clues.agent {
            if let Found::At(pane) = self.found(agent) {
                let title = format!("{} · {}", clues.stage, clues.state);
                let row = format!("flume={}", clues.line);
                match self.answered(
                    &pane.socket,
                    &[
                        "pane",
                        "report-metadata",
                        &pane.id,
                        "--source",
                        "flume",
                        "--title",
                        &title,
                        "--display-agent",
                        &agent.place,
                        "--token",
                        &row,
                    ],
                ) {
                    Ok(_) => shown = true,
                    Err(reason) => failures.push(format!("the pane {}: {reason}", pane.id)),
                }
            }
        }
        let token = format!("flume={}", clues.base);
        let bases = self.base_records(place).unwrap_or_else(|reason| {
            failures.push(unread_records(&reason));
            vec![]
        });
        for record in bases {
            let (workspace, socket) = (&record.id, &record.socket);
            match self.ask(
                socket,
                &[
                    "workspace",
                    "report-metadata",
                    workspace,
                    "--source",
                    "flume",
                    "--token",
                    &token,
                ],
            ) {
                Call::Answered(_) => shown = true,
                // A workspace herdr no longer has is no failure: its record
                // goes, so nothing asks about it again
                // (an-agent-lives-until-its-machine-sends-its-exit).
                Call::Refused { code, .. } if code == "workspace_not_found" => {
                    self.forget_workspace(&record);
                }
                Call::Refused { code, words } => failures.push(format!(
                    "the workspace {workspace}: herdr refused ({code}): {words}"
                )),
                Call::Unanswered(words) => {
                    failures.push(format!("the workspace {workspace}: {words}"));
                }
            }
        }
        if !failures.is_empty() {
            Shown::Failed {
                reason: failures.join("; "),
            }
        } else if shown {
            Shown::Shown
        } else {
            Shown::ShowsNone
        }
    }

    /// The place's tab on the live agent's server, else its newest; the
    /// agent's pane; the base's workspace on that tab's server, or its
    /// newest where the place has no tab; and each of the base's
    /// workspaces, on every server; each from the records alone. Nowhere
    /// where they cannot be read, which the kept say.
    fn shown_at(&self, place: &PlaceRef, agent: Option<&Identity>) -> ShownAt {
        let shown = self.every_workspace().and_then(|workspaces| {
            let tabs = self.every_tab()?;
            self.shown_among(&workspaces, &tabs, place, agent)
        });
        shown.unwrap_or_default()
    }

    fn setup(&self) -> Vec<String> {
        let mut setup: Vec<String> = Vec::new();
        for (_, written) in self.running_servers() {
            let Some(Value::Array(lacking)) = written.get("lacking") else {
                continue;
            };
            for words in lacking.iter().filter_map(Value::as_str) {
                if !words.trim().is_empty() && !setup.iter().any(|said| said == words) {
                    setup.push(words.to_string());
                }
            }
        }
        setup
    }

    fn session(&self) -> Result<Option<String>, String> {
        let caller = self.caller.as_ref();
        caller.map(|at| self.address_kept(at)).transpose()
    }

    fn address(&self, named: &str) -> Result<Option<String>, String> {
        address_typed(&*self.records, NAME, named)
    }

    fn session_name(&self, session: &str) -> String {
        self.herdr_session(session)
    }

    /// For a window, `<herdr> session attach <name>`, the session's
    /// server found or started first as open does, `<herdr>` the full path
    /// of the herdr the profile's calls run and `XDG_CONFIG_HOME` the
    /// sessions' home they run under where they run under one; the
    /// profile's own session where none is named, refused where its own
    /// server is held by its socket alone. herdr 0.9.5 has no app of its
    /// own, so the app's view is refused before anything is run
    /// (a-person-opens-a-streams-session-by-its-name-and-the-window-is-the-persons).
    fn attach(&self, session: Option<&str>, view: View) -> Attached {
        let refused = |reason: String| Attached::Refused { reason };
        if view == View::App {
            return refused(
                "herdr 0.9.5 has no app of its own; the Herdr app runs on herdr-core, a backend \
                 apart with sessions of its own"
                    .into(),
            );
        }
        let name = match (session, &self.server) {
            (Some(name), _) => self.herdr_session(name),
            (None, Server::Session(own)) => own.clone(),
            (None, Server::Socket(socket)) => {
                return refused(format!(
                    "herdr attaches a client by a session's name, and this profile's own \
                     server is held by its socket alone, {}",
                    socket.display()
                ))
            }
        };
        let Some(program) = self.program_found() else {
            return refused(format!(
                "no {} is on the PATH this command runs under",
                self.program.display()
            ));
        };
        if let Err(reason) = self.socket_of(&Server::Session(name.clone())) {
            return refused(reason);
        }
        let home = self
            .session_home
            .clone()
            .or_else(|| std::env::var_os(SESSION_HOME).map(PathBuf::from));
        Attached::Command {
            command: ViewCommand {
                program: program.to_string_lossy().into_owned(),
                arguments: vec!["session".into(), "attach".into(), name],
                environment: home
                    .map(|home| {
                        BTreeMap::from([(
                            SESSION_HOME.to_string(),
                            home.to_string_lossy().into_owned(),
                        )])
                    })
                    .unwrap_or_default(),
            },
        }
    }

    /// From one `herdr session list --json` for every part asked, bounded
    /// at a second: each session by its name, the profile's own where none
    /// is named, running where herdr lists it running and not running
    /// where it lists it otherwise or not at all; an own server held by its
    /// socket alone by the session listed at that socket, unread where none
    /// is. A listing not read within the bound, refused or not parsed is
    /// unread in herdr's words for every part. Nothing is started.
    fn runs(&self, sessions: &[Option<&str>]) -> Vec<SessionRuns> {
        let unread = |reason: String| {
            sessions
                .iter()
                .map(|_| SessionRuns::Unread {
                    reason: reason.clone(),
                })
                .collect()
        };
        let listed = match self.sessions_listed(RUNS_BOUND) {
            Ok(listed) => listed,
            Err(words) => return unread(words),
        };
        sessions
            .iter()
            .map(|session| self.listed_runs(&listed, *session))
            .collect()
    }

    /// The agents the part `session` holds that carry a name: the part's
    /// socket found by one `herdr session list --json` under the profile's
    /// bound, by its `name` listed `running`, the profile's own session
    /// where none is named, or an own server held by its socket alone at
    /// that socket; a part not listed running, or whose server has stopped
    /// since, holds none, and nothing is started. Then `agent list` on that
    /// socket, each agent with a string `name` by its `pane_id` and
    /// `agent_status`, the status read as state reads it, at
    /// its address. A listing or a list refused, unanswered within the bound
    /// or not parsed is not read, in herdr's words. Every call runs with the
    /// caller's `HERDR_*` stripped, and the socket each address stands for
    /// is alone kept.
    fn agents_in(&self, session: Option<&str>) -> AgentsIn {
        let unread = |reason: String| AgentsIn::Unread { reason };
        let listed_at = |name: &str| -> Result<Option<PathBuf>, String> {
            Ok(self
                .sessions_listed(self.bound)?
                .iter()
                .find(|listed| {
                    listed.get("name").and_then(Value::as_str) == Some(name)
                        && listed.get("running") == Some(&Value::Bool(true))
                })
                .and_then(|listed| listed.get("socket_path")?.as_str())
                .map(PathBuf::from))
        };
        let found = match (session, &self.server) {
            (Some(name), _) => listed_at(&self.herdr_session(name)),
            (None, Server::Session(own)) => listed_at(own),
            (None, Server::Socket(socket)) => Ok(Some(socket.clone())),
        };
        let socket = match found {
            Ok(Some(socket)) => socket,
            Ok(None) => return AgentsIn::Read { agents: vec![] },
            Err(words) => return unread(words),
        };
        let listed = match self.ask(&socket, &["agent", "list"]) {
            Call::Answered(listed) => listed,
            Call::Refused { code, .. } if code == "server_not_running" => {
                return AgentsIn::Read { agents: vec![] }
            }
            Call::Refused { code, words } => {
                return unread(format!("herdr refused ({code}): {words}"))
            }
            Call::Unanswered(words) => return unread(words),
        };
        let Some(agents) = listed.get("agents").and_then(Value::as_array) else {
            return unread(format!("herdr agent list gave no agents: {listed}"));
        };
        let named = agents.iter().filter_map(|agent| {
            let name = agent.get("name")?.as_str()?;
            let id = agent.get("pane_id")?.as_str()?;
            let at = self.address_kept(&Pane {
                id: id.into(),
                socket: socket.clone(),
            });
            Some(at.map(|at| NamedAgent {
                name: name.into(),
                at,
                state: status_state(agent.get("agent_status").and_then(Value::as_str)),
            }))
        });
        match named.collect() {
            Ok(agents) => AgentsIn::Read { agents },
            Err(reason) => unread(reason),
        }
    }

    /// The process in the agent's pane's foreground that runs the program
    /// its open checked, by its id, as the open's check reads it, by
    /// `pane process-info` within the profile's bound: nothing where none
    /// runs it or the pane is gone; unknown in herdr's words where herdr
    /// does not answer, and where the agent's record names no program
    /// (the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound).
    fn program_process(&self, agent: &Identity) -> ProgramProcess {
        let program = match self.kept(agent) {
            Ok(kept) => kept.and_then(|kept| kept.program),
            Err(why) => return ProgramProcess::Unknown { why },
        };
        let pane = match self.found(agent) {
            Found::At(pane) => pane,
            Found::Gone => return ProgramProcess::Nothing,
            Found::Unknown(why) => return ProgramProcess::Unknown { why },
        };
        let Some(program) = program else {
            return ProgramProcess::Unknown {
                why: NO_PROGRAM_KEPT.into(),
            };
        };
        match self.ask(&pane.socket, &["pane", "process-info", "--pane", &pane.id]) {
            Call::Answered(info) => match program_process(&foreground(&info), &program) {
                Ok(pid) => ProgramProcess::Runs { pid },
                Err(_) => ProgramProcess::Nothing,
            },
            Call::Refused { code, .. }
                if code == "pane_not_found" || code == "server_not_running" =>
            {
                ProgramProcess::Nothing
            }
            Call::Refused { code, words } => ProgramProcess::Unknown {
                why: format!("herdr refused ({code}): {words}"),
            },
            Call::Unanswered(why) => ProgramProcess::Unknown { why },
        }
    }

    /// One watch on the agent's exit, [`watch`]'s.
    fn watch(&self, agent: &Identity, wake: Wake) -> Box<dyn Watch> {
        self.watch_of(agent, wake)
    }

    /// A relay of the agent's pane, found as every operation finds it,
    /// refused where herdr holds none of the agent or answers unknown, in
    /// herdr's words; its handle's calls bounded at one second
    /// (a-relay-carries-a-persons-screen-and-keys-and-keeps-nothing).
    fn relay(&self, agent: &Identity) -> Result<Box<dyn Relay + '_>, String> {
        let herdr = self.clone().with_bound(RELAY_BOUND);
        match herdr.found(agent) {
            Found::At(pane) => Ok(Box::new(HerdrRelay {
                herdr,
                identity: agent.clone(),
                pane,
                rows: None,
                control: None,
            })),
            Found::Gone => Err(format!("herdr holds no pane of the agent {agent}")),
            Found::Unknown(reason) => Err(reason),
        }
    }

    /// Every kind herdr reads on its own, with no call; a kind of
    /// [`INTEGRATED`] only while `herdr integration status`, run within the
    /// profile's bound under the login environment with `env` over it,
    /// reports its integration in a state other than not installed.
    fn starts(&self, kind: &str, env: &BTreeMap<String, String>) -> Result<(), String> {
        if !INTEGRATED.contains(&kind) {
            return Ok(());
        }
        let mut under = self.login().clone();
        under.extend(env.clone());
        let (success, stdout, stderr) =
            self.run_under(&under, &["integration", "status"], self.bound)?;
        if !success {
            return Err(format!(
                "herdr integration status failed: {}",
                stderr.trim()
            ));
        }
        integration_read(&stdout, kind)
    }

    /// The hook that herdr's integration for Claude Code writes under its
    /// configuration home, run with `session`; none for every other kind.
    fn session_hook(
        &self,
        kind: &str,
        env: &BTreeMap<String, String>,
    ) -> Result<Option<String>, String> {
        if kind != "claude" {
            return Ok(None);
        }
        let of = |name: &str| {
            env.get(name)
                .or_else(|| self.login().get(name))
                .filter(|value| !value.is_empty())
        };
        let home = of("CLAUDE_CONFIG_DIR")
            .map(PathBuf::from)
            .or_else(|| of("HOME").map(|home| Path::new(home).join(".claude")))
            .ok_or("herdr's hook for `claude` is looked for under its configuration home, and neither CLAUDE_CONFIG_DIR nor HOME is set")?;
        let hook = home.join("hooks/herdr-agent-state.sh");
        if !hook.is_file() {
            return Err(format!(
                "herdr's hook for `claude`, {}, is not there, so herdr would not learn the agent's state: run `herdr integration install claude` under that configuration home",
                hook.display()
            ));
        }
        Ok(Some(format!(
            "bash {} session",
            crate::shell::quote(&hook.to_string_lossy())
        )))
    }
}

impl Herdr {
    /// The sessions one `herdr session list --json` lists, under `bound`
    /// and with the caller's `HERDR_*` stripped; a listing refused,
    /// unanswered within the bound or not parsed in herdr's words.
    fn sessions_listed(&self, bound: Duration) -> Result<Vec<Value>, String> {
        let listing = match self.run(None, &["session", "list", "--json"], bound)? {
            (true, listing, _) => listing,
            (false, _, errors) => {
                return Err(format!("herdr session list --json: {}", errors.trim()))
            }
        };
        let listed: Value = serde_json::from_str(listing.trim())
            .map_err(|error| format!("herdr session list --json: {error}"))?;
        Ok(listed
            .get("sessions")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default())
    }

    /// Whether the part `session`, the profile's own where none, runs, as
    /// the listing `sessions` gives it.
    fn listed_runs(&self, sessions: &[Value], session: Option<&str>) -> SessionRuns {
        let by_name = |name: &str| {
            let found = sessions
                .iter()
                .find(|listed| listed.get("name").and_then(Value::as_str) == Some(name));
            (name.to_string(), found)
        };
        let found = match (session, &self.server) {
            (Some(name), _) => by_name(&self.herdr_session(name)),
            (None, Server::Session(own)) => by_name(own),
            (None, Server::Socket(socket)) => {
                let found = sessions.iter().find(|listed| {
                    listed
                        .get("socket_path")
                        .and_then(Value::as_str)
                        .is_some_and(|listed| Path::new(listed) == socket)
                });
                let Some(name) = found.and_then(|found| found.get("name")?.as_str()) else {
                    return SessionRuns::Unread {
                        reason: format!(
                            "herdr session list --json lists no session at {}",
                            socket.display()
                        ),
                    };
                };
                (name.to_string(), found)
            }
        };
        match found {
            (name, Some(listed)) if listed.get("running") == Some(&Value::Bool(true)) => {
                SessionRuns::Runs { name }
            }
            (name, _) => SessionRuns::NotRunning { name },
        }
    }
}

impl Process {
    /// `call`'s command, its arguments and its environment.
    fn command(call: &HerdrCall<'_>) -> Command {
        let mut command = Command::new(call.program);
        command.args(call.args);
        if let Some(env) = call.env {
            command
                .env_clear()
                .envs(env.iter().filter(|(name, _)| !name.starts_with("HERDR_")));
        }
        for (name, _) in std::env::vars_os() {
            if not_passed_on("HERDR_", &name) {
                command.env_remove(name);
            }
        }
        if let Some(home) = call.session_home {
            command.env(SESSION_HOME, home);
        }
        if let Some(socket) = call.socket {
            command.env("HERDR_SOCKET_PATH", socket);
        }
        command
    }
}

impl Runs for Process {
    fn control(&self, call: &HerdrCall<'_>) -> Result<Box<dyn Controls>, String> {
        Process::controlling(call)
    }

    fn run(&self, call: &HerdrCall<'_>) -> Result<(bool, String, String), NoAnswer> {
        let mut child = Process::command(call)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| NoAnswer::NotRun(format!("herdr could not be run: {error}")))?;
        let read = |pipe: Option<Box<dyn Read + Send>>| {
            std::thread::spawn(move || {
                let mut text = String::new();
                if let Some(mut pipe) = pipe {
                    let _ = pipe.read_to_string(&mut text);
                }
                text
            })
        };
        let stdout = read(child.stdout.take().map(|pipe| Box::new(pipe) as _));
        let stderr = read(child.stderr.take().map(|pipe| Box::new(pipe) as _));
        let deadline = Instant::now() + call.bound;
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(10))
                }
                Ok(None) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(NoAnswer::Late(format!(
                        "herdr {} did not answer within {} seconds",
                        call.args.first().copied().unwrap_or_default(),
                        call.bound.as_secs_f32()
                    )));
                }
                Err(error) => {
                    return Err(NoAnswer::Late(format!(
                        "herdr could not be waited on: {error}"
                    )))
                }
            }
        };
        Ok((
            status.success(),
            stdout.join().unwrap_or_default(),
            stderr.join().unwrap_or_default(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flume_fakes::FakeTerminalRecords;

    mod hand_off;
    mod status_reading;
    mod unanswered;

    #[test]
    fn the_callers_pane_is_named_by_herdrs_environment() {
        // A command run in a herdr pane takes its session as
        // `herdr:<pane>@<8 hex>`, both variables set and neither empty;
        // a session flume did not start collects as that name, which reads
        // back as that pane.
        let pane = caller_of(Some("w1-p2"), Some("/tmp/herdr.sock")).expect("the pane");
        assert_eq!(
            pane.address(),
            format!("herdr:w1-p2@{}", &digest("/tmp/herdr.sock")[..8])
        );
        let (herdr, records) = over_records("caller");
        assert_eq!(herdr.session(), Ok(None));
        let herdr = herdr.with_caller(Some(pane.clone()));
        assert_eq!(herdr.session(), Ok(Some(pane.address())));
        assert_eq!(herdr.address(&pane.shown()), Ok(Some(pane.address())));
        assert_eq!(herdr.named_pane(&pane.address()), Ok(pane));
        let _ = fs::remove_dir_all(records);
        for (id, socket) in [
            (None, Some("/tmp/herdr.sock")),
            (Some("w1-p2"), None),
            (Some(""), Some("/tmp/herdr.sock")),
            (Some("w1-p2"), Some("")),
        ] {
            assert!(caller_of(id, socket).is_none(), "{id:?} {socket:?}");
        }
    }

    /// The terminal-profiles spec's scenario "herdr's status lines read".
    #[test]
    fn herdrs_integration_lines_are_read() {
        let path = "/home/u/.omp/agent/extensions/herdr-omp-agent-state.ts";
        let refused = integration_read(&format!("omp: not installed ({path})\n"), "omp")
            .expect_err("not installed");
        assert!(
            refused.contains("herdr integration install omp"),
            "{refused}"
        );
        for state in ["current (v10)", "outdated (v8 < v10)"] {
            let status = format!("pi: current (v3) (/p)\nomp: {state} ({path})\n");
            assert_eq!(integration_read(&status, "omp"), Ok(()), "{state}");
        }
        let only = "mastracode: not installed (/home/u/.mastracode/x.ts)\n";
        let refused = integration_read(only, "omp").expect_err("no line for omp");
        assert!(
            refused.contains("`omp`") && refused.contains(only.trim()),
            "{refused}"
        );
    }

    /// The terminal-profiles spec's scenario "A kind herdr reads on its
    /// own": no herdr is asked, so none need run.
    #[test]
    fn herdr_starts_a_kind_it_reads_on_its_own_unasked() {
        let (herdr, _) = over_records("integration-own");
        let herdr = herdr
            .with_program("/nonexistent/no-herdr-here")
            .with_login(&[("PATH".into(), "/nonexistent".into())]);
        for kind in ["amp", "claude"] {
            assert_eq!(herdr.starts(kind, &BTreeMap::new()), Ok(()), "{kind}");
        }
        let refused = herdr
            .starts("omp", &BTreeMap::new())
            .expect_err("omp asked of a herdr that cannot run");
        assert!(refused.contains("herdr"), "{refused}");
    }

    /// The profile over records of its own, in a scratch directory of its
    /// own.
    fn over_records(name: &str) -> (Herdr, PathBuf) {
        let folder =
            std::env::temp_dir().join(format!("flume-herdr-records-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        (herdr_at("/run/h.sock".into(), &folder), folder)
    }

    /// The profile on the server at `socket`, over records in memory and
    /// the folder `folder`.
    fn herdr_at(socket: PathBuf, folder: &Path) -> Herdr {
        let records = Arc::new(FakeTerminalRecords::default());
        Herdr::new(Server::Socket(socket), folder, records)
    }

    /// Keeps `value` as a record of the profile's under `key`.
    fn record(herdr: &Herdr, key: &str, value: Value) {
        write_record(&*herdr.records, key, &value).expect("a record");
    }

    #[test]
    fn a_name_that_herdr_takes_stays_and_every_other_gives_one_of_its_own() {
        let home = PathBuf::from("/h");
        let (herdr, folder) = over_records("session-names");
        let herdr = herdr.with_session_home(&home);
        for name in ["work", "Test-bakery", "v1.0_b", "-", "--", "W", "7"] {
            assert_eq!(herdr.session_name(name), name);
            assert_eq!(session_refused(name), None);
        }
        assert_eq!(herdr.session_name(&"w".repeat(60)), "w".repeat(60));
        let (long, longer) = ("w".repeat(65), "w".repeat(300));
        let others = [
            "Test bakery",
            "Test  bakery",
            "test bakery",
            "Test_bakery ",
            "Test/bakery",
            "",
            " ",
            "!?",
            "?!",
            ".",
            "..",
            "\u{1f950}",
            "\u{1f35e}",
            "B\u{e4}ckerei",
            "a\0b",
            "a\nb",
            &long,
            &longer,
        ];
        let mut made = BTreeSet::new();
        for name in others {
            let given = herdr.session_name(name);
            assert!(takes(&given), "{name:?} gave {given:?}");
            assert!(given.len() <= NAME_KEPT + 13, "{given:?} is long");
            assert_eq!(herdr.session_name(name), given, "the same each time");
            assert_eq!(herdr.session_name(&given), given, "a made name stays");
            assert!(session_refused(name).is_some(), "{name:?}");
            assert!(made.insert(given), "{name:?} shares another's session");
        }
        assert!(
            herdr
                .session_name("Test bakery")
                .starts_with("Test-bakery-"),
            "a person can tell whose it is"
        );
        let _ = fs::remove_dir_all(folder);
    }

    #[test]
    fn a_name_whose_sockets_find_no_room_under_its_home_gives_a_shorter_one() {
        // herdr takes 60 letters, and its client's socket has no room under
        // a longer home.
        let (herdr, folder) = over_records("session-room");
        let herdr = herdr.with_session_home("/h".repeat(20));
        let name = "w".repeat(60);
        let given = herdr.session_name(&name);
        assert!(takes(&given) && given.len() < name.len(), "{given}");
        assert_eq!(herdr.session_name("work"), "work");
        // Under a longer one still, fewer of its letters stay.
        let herdr = herdr.with_session_home(format!("/{}", "h".repeat(socket_path_limit() - 51)));
        let given = herdr.session_name("Test bakery");
        assert_eq!(given, format!("Te-{}", digest("Test bakery")));
        assert_eq!(herdr.session_name("Test-bakery"), "Test-bakery");
        let _ = fs::remove_dir_all(folder);
    }

    /// A run's line quotes each word, so the shell reads none of it.
    /// The terminal-profiles spec's scenario "A run's line led by its
    /// hold".
    #[test]
    fn a_runs_line_leads_with_its_holds_words() {
        let command = AgentCommand {
            program: "/bin/sh".into(),
            args: vec!["/r/places/update--one/.flume/ran/r1/run".into()],
            hold: ["/usr/bin/systemd-run", "--user", "--scope", "--"]
                .map(String::from)
                .to_vec(),
            ..AgentCommand::default()
        };
        assert_eq!(
            run_line(&command),
            "'/usr/bin/systemd-run' '--user' '--scope' '--' '/bin/sh' \
             '/r/places/update--one/.flume/ran/r1/run'"
        );
    }

    #[test]
    fn a_runs_line_quotes_each_word() {
        let words = [
            "/bin/sh",
            "/r/places/update--one/.flume/ran/a b/run",
            "it's",
            "$HOME",
            "`date`",
            "a; rm -rf /",
            "",
        ];
        let command = AgentCommand {
            program: words[0].into(),
            args: words[1..].iter().map(|word| word.to_string()).collect(),
            ..AgentCommand::default()
        };
        let line = run_line(&command);
        for word in words {
            assert!(
                line.contains(&format!("'{}'", word.replace('\'', "'\\''"))),
                "{word:?} is quoted whole in {line}"
            );
        }
        // A POSIX shell reading the line as a command's words gives each
        // back as given, one to a line, and runs none of them.
        let read = std::process::Command::new("/bin/sh")
            .arg("-c")
            .arg(format!("set -- {line}; printf '%s\\n' \"$@\""))
            .env("HOME", "/nowhere")
            .output()
            .expect("sh runs");
        assert!(read.status.success(), "{read:?}");
        let given: Vec<String> = String::from_utf8_lossy(&read.stdout)
            .lines()
            .map(str::to_string)
            .collect();
        assert_eq!(given, words);
    }

    #[test]
    fn a_refusals_words_name_each_variable_and_hold_no_value() {
        let words = unvalued(&[
            "pane",
            "split",
            "w1:p1",
            "--env",
            "CLAUDE_CODE_OAUTH_TOKEN=sk-ant-oat01-secret",
            "--env",
            "PATH=/bin",
            "--no-focus",
        ]);
        assert_eq!(
            words,
            "pane split w1:p1 --env CLAUDE_CODE_OAUTH_TOKEN=<set> --env PATH=<set> --no-focus"
        );
    }

    fn place() -> PlaceRef {
        PlaceRef {
            repository: "/r".into(),
            location: "/r/places/fix--one".into(),
            branch: "fix/one".into(),
            base: "main".into(),
            drive: "local".into(),
        }
    }

    fn identity() -> Identity {
        Identity {
            repository: "r1".into(),
            place: "fix--one".into(),
            stage: "code".into(),
            start: 1,
            resume: 0,
        }
    }

    /// The terminal-profiles spec's scenario "herdr's calls": each call
    /// the profile makes of an agent, its watch's subscription among them,
    /// names no other machine and names the recorded server's socket; a
    /// watch on a server that does not run hears its agent gone
    /// (an-agent-lives-until-its-machine-sends-its-exit).
    #[test]
    fn no_herdr_call_names_another_machine() {
        let (herdr, answers, _scratch) = over_answers("machines", |call| match &call.args[..2] {
            ["pane", "get"] => pane_got(call),
            _ => printed(json!({ "result": {} })),
        });
        let agent = identity();
        let _ = herdr.state(&agent);
        let _ = herdr.screen(&agent);
        let _ = herdr.send(&agent, "go on");
        let _ = Terminal::program_process(&herdr, &agent);
        let watch = herdr.watch(&agent, Arc::new(|| {}));
        assert_eq!(
            watch.heard(),
            Heard::Exited { exit: Exit::Gone },
            "a watch on a server that does not run"
        );
        let calls = answers.log.lock().expect("the log").clone();
        assert!(!calls.is_empty(), "no call made");
        for call in &calls {
            assert!(
                !call.contains("--remote") && !call.contains("--machine"),
                "{call}"
            );
            assert!(call.ends_with("HERDR_SOCKET_PATH=/run/h.sock"), "{call}");
        }
        assert_eq!(
            herdr.subscriptions.made(),
            vec![PathBuf::from("/run/h.sock")],
            "the sockets subscribed to"
        );
        let request = watch::subscription_request();
        assert!(
            !request.contains("--remote") && !request.contains("--machine"),
            "{request}"
        );
        assert!(
            request.contains("\"pane.exited\"") && request.contains("\"pane.closed\""),
            "{request}"
        );
    }

    /// What a test's herdr answers a call: success, output and errors, or
    /// why no answer came.
    type Answer = Result<(bool, String, String), NoAnswer>;

    /// herdr's recorded answers to the profile's calls, each call logged
    /// first as its words and the socket it was passed.
    struct Answers {
        log: std::sync::Mutex<Vec<String>>,
        answer: Box<dyn Fn(&HerdrCall<'_>) -> Answer + Send + Sync>,
    }

    impl std::fmt::Debug for Answers {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("Answers").finish_non_exhaustive()
        }
    }

    impl Runs for Answers {
        fn run(&self, call: &HerdrCall<'_>) -> Answer {
            self.log.lock().expect("the log").push(format!(
                "{} HERDR_SOCKET_PATH={}",
                call.args.join(" "),
                call.socket
                    .map(|socket| socket.display().to_string())
                    .unwrap_or_default()
            ));
            (self.answer)(call)
        }
    }

    impl Answers {
        /// Each call logged but its `pane get`s and `agent get`s, which
        /// find the pane.
        fn relay_calls(&self) -> Vec<String> {
            self.log
                .lock()
                .expect("the log")
                .iter()
                .filter(|line| !line.starts_with("pane get") && !line.starts_with("agent get"))
                .cloned()
                .collect()
        }
    }

    /// herdr's printing of `value` as its answer.
    fn printed(value: Value) -> Answer {
        Ok((true, format!("{value}\n"), String::new()))
    }

    /// herdr's answer to `pane get <id>`: the pane, by the id asked.
    fn pane_got(call: &HerdrCall<'_>) -> Answer {
        printed(json!({ "result": { "pane": {
            "pane_id": call.args[2],
            "scroll": { "viewport_rows": 41 },
        } } }))
    }

    /// The profile over records of its own and a scratch directory, its
    /// calls of herdr answered by `answer`; the agent `identity()` recorded
    /// in the pane `w1:p2` at `/run/h.sock`. The profile, its answers and
    /// the scratch.
    fn over_answers(
        name: &str,
        answer: impl Fn(&HerdrCall<'_>) -> Answer + Send + Sync + 'static,
    ) -> (Herdr, Arc<Answers>, PathBuf) {
        let scratch =
            std::env::temp_dir().join(format!("flume-herdr-relay-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&scratch);
        fs::create_dir_all(&scratch).expect("a scratch folder");
        let answers = Arc::new(Answers {
            log: std::sync::Mutex::default(),
            answer: Box::new(answer),
        });
        let herdr =
            herdr_at("/run/h.sock".into(), &scratch.join("herdr")).with_runs(answers.clone());
        keep_pane(&herdr, "w1:p2", "/run/h.sock");
        (herdr, answers, scratch)
    }

    #[test]
    fn relay_reads_the_pane_as_ansi_and_types_by_send_text_and_send_keys() {
        // The relay reads and types over a stand-in herdr.
        let (herdr, answers, scratch) = over_answers("reads", |call| match &call.args[..2] {
            ["pane", "get"] => pane_got(call),
            ["pane", "read"] => Ok((
                true,
                format!("the screen of {}", call.args[2]),
                String::new(),
            )),
            _ => printed(json!({ "result": {} })),
        });
        let mut relay = herdr.relay(&identity()).expect("the pane is found");
        assert_eq!(relay.every(), Duration::from_millis(100));
        for _ in 0..2 {
            assert_eq!(
                relay.screen(),
                RelayScreen::Shows(ScreenShown {
                    rows: Some(41),
                    ..ScreenShown::from("the screen of w1:p2")
                }),
                "its rows as herdr gives them, and neither its columns nor its cursor"
            );
        }
        assert_eq!(relay.typed(&Typed::Text("yes".into())), Ok(()));
        let keys = Typed::Keys(vec!["ctrl+c".parse().unwrap(), "enter".parse().unwrap()]);
        assert_eq!(relay.typed(&keys), Ok(()));
        let read = "pane read w1:p2 --source visible --format ansi HERDR_SOCKET_PATH=/run/h.sock";
        assert_eq!(
            answers.relay_calls(),
            vec![
                read.to_string(),
                read.to_string(),
                "pane send-text w1:p2 yes HERDR_SOCKET_PATH=/run/h.sock".into(),
                "pane send-keys w1:p2 ctrl+c enter HERDR_SOCKET_PATH=/run/h.sock".into(),
            ]
        );
        drop(relay);
        assert!(
            answers.relay_calls().len() == 4,
            "dropping the relay called herdr: {:?}",
            answers.relay_calls()
        );
        let _ = fs::remove_dir_all(scratch);
    }

    /// A control that says each size it is asked at once, and logs its end.
    #[derive(Debug)]
    struct Sizes {
        said: Said,
        log: Arc<std::sync::Mutex<Vec<String>>>,
    }

    impl Controls for Sizes {
        fn resize(&mut self, columns: u32, rows: u32) -> Result<(), String> {
            self.log
                .lock()
                .unwrap()
                .push(format!("resize {columns} {rows}"));
            self.said = Said::Size(columns, rows);
            Ok(())
        }

        fn said(&self) -> Said {
            self.said.clone()
        }
    }

    impl Drop for Sizes {
        fn drop(&mut self) {
            self.log.lock().unwrap().push("ended".into());
        }
    }

    /// A herdr whose server has a client attached where `attached`, and
    /// whose control of a pane is refused with `refuses` where that is set.
    #[derive(Debug, Default)]
    struct Sizing {
        attached: std::sync::atomic::AtomicBool,
        refuses: Option<String>,
        log: Arc<std::sync::Mutex<Vec<String>>>,
    }

    impl Runs for Sizing {
        fn run(&self, call: &HerdrCall<'_>) -> Answer {
            match &call.args[..2] {
                ["pane", "get"] => pane_got(call),
                ["terminal", "title"] => {
                    let attached = self.attached.load(std::sync::atomic::Ordering::SeqCst);
                    let reason = if attached {
                        "cleared"
                    } else {
                        "no_foreground_client"
                    };
                    printed(json!({ "result": { "changed": attached, "reason": reason } }))
                }
                _ => Ok((true, "x".into(), String::new())),
            }
        }

        fn control(&self, call: &HerdrCall<'_>) -> Result<Box<dyn Controls>, String> {
            self.log.lock().unwrap().push(call.args.join(" "));
            let said = match &self.refuses {
                Some(why) => Said::Closed(why.clone()),
                None => Said::Size(call.args[5].parse().unwrap(), call.args[7].parse().unwrap()),
            };
            Ok(Box::new(Sizes {
                said,
                log: self.log.clone(),
            }))
        }
    }

    /// The profile over `sizing`, its agent in a pane of the socket
    /// `/run/<name>.sock`, since the controls are the process's.
    fn over_sizing(name: &str, sizing: &Arc<Sizing>) -> (Herdr, PathBuf) {
        let (herdr, _, scratch) = over_answers(name, pane_got);
        keep_pane(&herdr, "w1:p2", &format!("/run/{name}.sock"));
        (herdr.with_runs(sizing.clone()), scratch)
    }

    /// The columns and the rows of what `relay` shows.
    fn size_of(relay: &mut dyn Relay) -> (Option<u32>, Option<u32>) {
        match relay.screen() {
            RelayScreen::Shows(shown) => (shown.columns, shown.rows),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn two_relays_of_a_pane_share_one_control_and_the_last_to_ask_sizes_it() {
        let sizing = Arc::new(Sizing::default());
        let (herdr, scratch) = over_sizing("two-sizes", &sizing);
        let log = || sizing.log.lock().unwrap().clone();
        let mut first = herdr.relay(&identity()).expect("the pane is found");
        let mut second = herdr.relay(&identity()).expect("the pane is found");
        assert_eq!(size_of(first.as_mut()), (None, Some(41)));
        assert!(log().is_empty(), "a relay that asked for no size held one");
        assert_eq!(first.size(120, 40), Ok(()));
        assert_eq!(size_of(second.as_mut()), (Some(120), Some(40)));
        assert_eq!(second.size(60, 30), Ok(()));
        assert_eq!(size_of(first.as_mut()), (Some(60), Some(30)));
        drop(first);
        assert_eq!(size_of(second.as_mut()), (Some(60), Some(30)));
        drop(second);
        assert_eq!(
            log(),
            [
                "terminal session control w1:p2 --cols 120 --rows 40",
                "resize 60 30",
                "ended"
            ]
        );
        let _ = fs::remove_dir_all(scratch);
    }

    #[test]
    fn a_pane_is_never_sized_under_a_client_at_the_computer() {
        let sizing = Arc::new(Sizing::default());
        let attach = |now: bool| {
            sizing
                .attached
                .store(now, std::sync::atomic::Ordering::SeqCst)
        };
        let (herdr, scratch) = over_sizing("attended", &sizing);
        let log = || sizing.log.lock().unwrap().clone();
        let mut relay = herdr.relay(&identity()).expect("the pane is found");
        attach(true);
        assert!(relay.size(120, 40).is_err());
        assert!(log().is_empty(), "{:?}", log());
        assert_eq!(size_of(relay.as_mut()), (None, Some(41)));
        attach(false);
        assert_eq!(relay.size(120, 40), Ok(()));
        // One attaches while the size is held.
        attach(true);
        std::thread::sleep(Duration::from_millis(1100));
        assert_eq!(size_of(relay.as_mut()), (None, Some(41)));
        assert_eq!(log().last().map(String::as_str), Some("ended"));
        let _ = fs::remove_dir_all(scratch);
    }

    #[test]
    fn a_pane_that_another_program_controls_keeps_its_size() {
        let why = "terminal attach failed: terminal t1 already has an attached client";
        let sizing = Arc::new(Sizing {
            refuses: Some(why.into()),
            ..Sizing::default()
        });
        let (herdr, scratch) = over_sizing("controlled", &sizing);
        let mut relay = herdr.relay(&identity()).expect("the pane is found");
        assert_eq!(relay.size(120, 40), Err(why.to_string()));
        assert_eq!(size_of(relay.as_mut()), (None, Some(41)));
        let _ = fs::remove_dir_all(scratch);
    }

    #[test]
    fn relay_finds_a_moved_pane_again_and_reads_a_gone_one_gone() {
        // A pane moved is found again, then a pane gone and a server not
        // running each read gone.
        use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
        let not_found =
            || printed(json!({ "error": { "code": "pane_not_found", "message": "no such pane" } }));
        let moved = AtomicBool::new(false);
        let read_once = AtomicBool::new(false);
        let (herdr, answers, scratch) = over_answers("moved", move |call| match call.args {
            ["pane", "get", "w1:p2"] if !moved.load(SeqCst) => pane_got(call),
            ["pane", "get", ..] => not_found(),
            ["pane", "read", "w1:p2", ..] => {
                moved.store(true, SeqCst);
                not_found()
            }
            ["pane", "read", "w3:p1", ..] if !read_once.swap(true, SeqCst) => {
                Ok((true, "moved".into(), String::new()))
            }
            ["pane", "read", ..] => not_found(),
            ["agent", "get", name, ..] if !read_once.load(SeqCst) => {
                printed(json!({ "result": { "agent": { "name": name, "pane_id": "w3:p1" } } }))
            }
            ["agent", "get", ..] => {
                printed(json!({ "error": { "code": "agent_not_found", "message": "none" } }))
            }
            _ => printed(json!({ "result": {} })),
        });
        let mut relay = herdr
            .relay(&identity())
            .expect("the pane is found at the ask");
        assert_eq!(relay.screen(), RelayScreen::shows("moved"), "{answers:?}");
        assert_eq!(
            herdr.pane(&identity()).map(|pane| pane.id),
            Some("w3:p1".to_string()),
            "the new id recorded"
        );
        assert_eq!(relay.screen(), RelayScreen::Gone);
        let _ = fs::remove_dir_all(scratch);
        let (herdr, _, scratch) = over_answers("server", |call| match &call.args[..2] {
            ["pane", "get"] => pane_got(call),
            _ => printed(
                json!({ "error": { "code": "server_not_running", "message": "no server" } }),
            ),
        });
        let mut relay = herdr
            .relay(&identity())
            .expect("the pane is found at the ask");
        assert_eq!(relay.screen(), RelayScreen::Gone);
        let _ = fs::remove_dir_all(scratch);
    }

    #[test]
    fn a_relay_read_that_does_not_answer_is_unread_naming_one_second() {
        // A read past one second is unread, and an input past it refused,
        // each naming the bound.
        // herdr answers no read or input within the profile's bound, as
        // Process words a call it ended at its bound.
        let (herdr, _, scratch) = over_answers("slow", |call| match &call.args[..2] {
            ["pane", "get"] => pane_got(call),
            _ => Err(NoAnswer::Late(format!(
                "herdr {} did not answer within {} seconds",
                call.args[0],
                call.bound.as_secs_f32()
            ))),
        });
        let mut relay = herdr.relay(&identity()).expect("the pane is found");
        match relay.screen() {
            RelayScreen::Unread { reason } => {
                assert!(reason.contains("within 1 second"), "{reason}")
            }
            other => panic!("a read past its bound gave {other:?}"),
        }
        match relay.typed(&Typed::Text("secret-typed".into())) {
            Err(reason) => {
                assert!(reason.contains("within 1 second"), "{reason}");
                assert!(!reason.contains("secret-typed"), "{reason}");
            }
            Ok(()) => panic!("an input past its bound was typed"),
        }
        let _ = fs::remove_dir_all(scratch);
    }

    #[test]
    fn relay_refuses_a_key_herdr_cannot_type_and_types_the_keys_after_it() {
        // A key herdr cannot type among keys it can is refused, and the
        // keys after it are typed.
        let (herdr, answers, scratch) = over_answers("cannot", |call| match &call.args[..2] {
            ["pane", "get"] => pane_got(call),
            _ => printed(json!({ "result": {} })),
        });
        let mut relay = herdr.relay(&identity()).expect("the pane is found");
        let keys =
            |names: &[&str]| Typed::Keys(names.iter().map(|name| name.parse().unwrap()).collect());
        let refused = relay
            .typed(&keys(&["ctrl+c", "home", "enter"]))
            .expect_err("home is refused");
        assert_eq!(
            refused,
            "home is a key herdr 0.9.5 cannot type; nothing was sent for it, and the keys around it were typed"
        );
        assert_eq!(
            answers.relay_calls(),
            vec![
                "pane send-keys w1:p2 ctrl+c HERDR_SOCKET_PATH=/run/h.sock".to_string(),
                "pane send-keys w1:p2 enter HERDR_SOCKET_PATH=/run/h.sock".to_string(),
            ]
        );
        let six = [
            "delete",
            "ctrl+insert",
            "alt+home",
            "shift+end",
            "ctrl+alt+pageup",
            "pagedown",
        ];
        let refused = relay.typed(&keys(&six)).expect_err("each of the six");
        for name in six {
            assert!(
                refused.contains(&format!("{name} is a key herdr 0.9.5 cannot type")),
                "{refused}"
            );
        }
        assert!(refused.ends_with("nothing was sent for them, and the keys around them were typed"));
        assert_eq!(answers.relay_calls().len(), 2, "a herdr call for the six");
        for name in ["delete", "insert", "home", "end", "pageup", "pagedown"] {
            assert!(herdr_key(&name.parse().unwrap()).is_err(), "{name}");
        }
        for name in [
            "enter",
            "esc",
            "backspace",
            "f12",
            "ctrl+c",
            "shift+tab",
            "é",
        ] {
            assert_eq!(herdr_key(&name.parse().unwrap()), Ok(name.to_string()));
        }
        let _ = fs::remove_dir_all(scratch);
    }

    #[test]
    fn a_refusal_of_typed_text_holds_no_word_of_it() {
        // 221: the text a relay types never stands in a refusal's words.
        assert_eq!(
            unvalued(&["pane", "send-text", "w1:p2", "secret-typed"]),
            "pane send-text w1:p2 <typed>"
        );
        assert_eq!(
            unvalued(&["pane", "send-keys", "w1:p2", "ctrl+c"]),
            "pane send-keys w1:p2 ctrl+c"
        );
    }

    #[test]
    fn a_resumes_herdr_name_differs_from_its_starts() {
        // A resume's name carries its resume after its start's number and
        // its own digest, within herdr's rule.
        let start = identity();
        let resumed = Identity {
            resume: 2,
            ..identity()
        };
        let (start_name, resumed_name) = (herdr_name(&start), herdr_name(&resumed));
        assert_ne!(start_name, resumed_name);
        assert!(start_name.starts_with("f-fix--one-code-1-"), "{start_name}");
        assert!(
            resumed_name.starts_with("f-fix--one-code-1r2-"),
            "{resumed_name}"
        );
        for name in [&start_name, &resumed_name] {
            assert!(name.len() <= 32, "{name}");
            assert!(name.starts_with(|c: char| c.is_ascii_lowercase()));
            assert!(name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-'));
        }
        let long = |resume| Identity {
            place: format!("change--{}", "x".repeat(40)),
            resume,
            ..identity()
        };
        let (long_start, long_resumed) = (herdr_name(&long(0)), herdr_name(&long(1)));
        assert_ne!(long_start, long_resumed, "the digest tells them apart");
        assert_eq!((long_start.len(), long_resumed.len()), (32, 32));
    }

    #[test]
    fn where_the_clues_show_is_read_from_the_records_alone() {
        // The place's tab, its agent's pane and its base's workspace, each
        // as `herdr:<id>@<socket>` from what open recorded, asking herdr
        // nothing (the socket answers no server).
        let (herdr, records) = over_records("shown");
        let place = place();
        let socket = Path::new("/run/h.sock");
        write_record(
            &*herdr.records,
            &herdr.tab_key(&place.location, socket),
            &json!({"tab": "w1:t2", "socket": socket, "place": place.location}),
        )
        .unwrap();
        write_record(
            &*herdr.records,
            &herdr.workspace_key(&place, socket),
            &json!({"workspace": "w1", "socket": socket, "repository": "/r", "base": "main"}),
        )
        .unwrap();
        keep_pane(&herdr, "w1:p3", "/run/h.sock");
        assert_eq!(
            herdr.shown_at(&place, Some(&identity())),
            ShownAt {
                place: Some("herdr:w1:t2@/run/h.sock".into()),
                agent: Some("herdr:w1:p3@/run/h.sock".into()),
                base: Some("herdr:w1@/run/h.sock".into()),
                bases: vec!["herdr:w1@/run/h.sock".into()],
            }
        );
        let _ = fs::remove_dir_all(records);
    }

    /// The agent `identity()` recorded in the pane `id` on `socket`.
    fn keep_pane(herdr: &Herdr, id: &str, socket: &str) {
        herdr
            .keep(
                &identity(),
                &Kept {
                    pane: Pane {
                        id: id.into(),
                        socket: socket.into(),
                    },
                    name: herdr_name(&identity()),
                    place: Some(place().location),
                    trust: None,
                    ran: false,
                    program: None,
                    pid: None,
                    started: None,
                },
            )
            .unwrap();
    }

    #[test]
    fn a_place_in_two_sessions_shows_on_its_live_agents_server_and_its_base_on_each() {
        // The tab and the base's workspace on the live agent's server, and
        // each of the base's workspaces in bases.
        let (herdr, records) = over_records("two");
        let place = place();
        for (socket, workspace, tab) in [
            ("/run/flume.sock", "w1", "w1:t2"),
            ("/run/work.sock", "w4", "w4:t1"),
        ] {
            let socket = Path::new(socket);
            write_record(
                &*herdr.records,
                &herdr.tab_key(&place.location, socket),
                &json!({"tab": tab, "socket": socket, "place": place.location}),
            )
            .unwrap();
            write_record(
                &*herdr.records,
                &herdr.workspace_key(&place, socket),
                &json!({"workspace": workspace, "socket": socket, "repository": "/r", "base": "main"}),
            )
            .unwrap();
        }
        keep_pane(&herdr, "w1:p3", "/run/flume.sock");
        let shown = herdr.shown_at(&place, Some(&identity()));
        assert_eq!(
            (shown.place.as_deref(), shown.base.as_deref()),
            (
                Some("herdr:w1:t2@/run/flume.sock"),
                Some("herdr:w1@/run/flume.sock")
            )
        );
        let mut bases = shown.bases;
        bases.sort();
        assert_eq!(
            bases,
            vec![
                "herdr:w1@/run/flume.sock".to_string(),
                "herdr:w4@/run/work.sock".to_string()
            ]
        );
        assert_eq!(herdr.tabs(&place).len(), 2);
        let _ = fs::remove_dir_all(records);
    }

    /// Records that cannot be read are never read as none: nothing is
    /// opened, closed or heard gone by them, and what reads them says why.
    #[test]
    fn records_that_cannot_be_read_are_said_and_never_none() {
        let (herdr, answers, scratch) =
            over_answers("unreadable", |_| printed(json!({ "result": {} })));
        let records = Arc::new(FakeTerminalRecords::default());
        let herdr = Herdr {
            records: Records(records.clone()),
            ..herdr
        };
        keep_pane(&herdr, "w1:p2", "/run/h.sock");
        herdr
            .keep_tab(
                &place(),
                "w1:t2",
                "w1",
                Path::new("/run/h.sock"),
                "fix--one",
            )
            .expect("the tab's record");
        let why = "the store is shut";
        records.unreadable(Some(why));
        let (agent, folder) = (identity(), scratch.join("state"));
        let folder = folder.to_string_lossy();
        let command = AgentCommand {
            program: "/bin/sh".into(),
            kind: Some("claude".into()),
            ..AgentCommand::default()
        };
        for opened in [
            herdr.open(&place(), &folder, &command, &agent, &OpenIn::Own, None),
            Terminal::run(
                &herdr,
                &place(),
                &folder,
                &command,
                &agent,
                &OpenIn::Own,
                None,
            ),
        ] {
            assert!(
                matches!(&opened, Opened::Refused { reason } if reason == why),
                "{opened:?}"
            );
        }
        assert_eq!(herdr.state(&agent), AgentState::Unknown);
        let closed = herdr.close(&agent);
        assert!(
            matches!(&closed, Closed::Refused { reason } if reason == why),
            "{closed:?}"
        );
        assert_eq!(
            herdr.watch(&agent, Arc::new(|| {})).heard(),
            Heard::Lost { why: why.into() }
        );
        let sent = herdr.send_to("east/ops", "a notice");
        assert!(
            matches!(&sent, ToSession::Refused { reason } if reason == why),
            "{sent:?}"
        );
        assert_eq!(herdr.relay(&agent).err(), Some(why.to_string()));
        let tidied = herdr.tidy(&place());
        assert_eq!(tidied.closed, Vec::<String>::new());
        for kept in [tidied.kept, Terminal::kept(&herdr)] {
            assert!(kept.len() == 1 && kept[0].contains(why), "{kept:?}");
        }
        assert!(
            answers.log.lock().expect("the log").is_empty(),
            "herdr was asked with no record read"
        );
        records.unreadable(None);
        assert_eq!(herdr.tab(&place()).map(|(id, _)| id), Some("w1:t2".into()));
        let _ = fs::remove_dir_all(scratch);
    }

    /// The terminal-profiles spec's scenario "kept asks herdr nothing":
    /// one workspace a tidy kept for a person's pane, one recorded with no
    /// tidy's words, and one a tidy kept in which a live place's tab is
    /// now recorded.
    #[test]
    fn herdrs_kept_reads_its_records_and_asks_herdr_nothing() {
        let (herdr, answers, scratch) = over_answers("kept", |_| printed(json!({ "result": {} })));
        let person = "the workspace main (w1), held by the pane w1:p9 flume did not open";
        let workspace = |name: &str, value: Value| {
            record(&herdr, &format!("{WORKSPACES}{name}"), value);
        };
        workspace(
            "kept",
            json!({"workspace": "w1", "socket": "/run/h.sock", "kept": person}),
        );
        workspace("bare", json!({"workspace": "w2", "socket": "/run/h.sock"}));
        workspace(
            "taken",
            json!({
                "workspace": "w3",
                "socket": "/run/h.sock",
                "kept": "the workspace other (w3), held by the pane w3:p1 flume did not open",
            }),
        );
        record(
            &herdr,
            &format!("{TABS}live"),
            json!({"tab": "w3:t2", "socket": "/run/h.sock", "workspace": "w3", "place": "/r/places/fix--two"}),
        );
        assert_eq!(Terminal::kept(&herdr), vec![person.to_string()]);
        assert!(
            answers.log.lock().expect("the log").is_empty(),
            "kept called herdr: {:?}",
            answers.log.lock().expect("the log")
        );
        let _ = fs::remove_dir_all(scratch);
    }

    /// The terminal-profiles spec's scenario "A tab a person's pane
    /// holds": a tidy keeps the place's tab for the person's pane `w1:p9`
    /// in it, and once herdr lists that tab no more, a tidy of another
    /// place on the base drops its record.
    #[test]
    fn a_tab_a_persons_pane_holds_is_named_until_herdr_lists_it_no_more() {
        let gone = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let closed = gone.clone();
        let (herdr, answers, scratch) = over_answers("kept-tab", move |call| {
            let closed = closed.load(std::sync::atomic::Ordering::SeqCst);
            match call.args {
                ["pane", "list", ..] if closed => printed(json!({ "result": { "panes": [
                    { "pane_id": "w1:p8", "tab_id": "w1:t8" }
                ] } })),
                ["pane", "list", ..] => printed(json!({ "result": { "panes": [
                    { "pane_id": "w1:p9", "tab_id": "w1:t2" }
                ] } })),
                ["tab", "list", ..] if closed => {
                    printed(json!({ "result": { "tabs": [{ "tab_id": "w1:t8" }] } }))
                }
                ["tab", "list", ..] => {
                    printed(json!({ "result": { "tabs": [{ "tab_id": "w1:t2" }] } }))
                }
                _ => printed(json!({ "result": {} })),
            }
        });
        let socket = Path::new("/run/h.sock");
        let place = place();
        write_record(
            &*herdr.records,
            &herdr.workspace_key(&place, socket),
            &json!({
                "workspace": "w1",
                "socket": socket,
                "repository": place.repository,
                "base": place.base,
                "label": "r main",
            }),
        )
        .unwrap();
        herdr
            .keep_tab(&place, "w1:t2", "w1", socket, "fix--one")
            .unwrap();
        let tab = "the tab fix--one (w1:t2), held by the pane w1:p9 flume did not open";
        let workspace = "the workspace r main (w1), held by the pane w1:p9 flume did not open";
        let both = vec![tab.to_string(), workspace.to_string()];
        let tidied = herdr.tidy(&place);
        assert_eq!((tidied.closed, tidied.kept), (vec![], both.clone()));
        let asked = answers.log.lock().expect("the log").len();
        assert_eq!(Terminal::kept(&herdr), both);
        assert_eq!(
            answers.log.lock().expect("the log").len(),
            asked,
            "kept called herdr"
        );
        assert_eq!(herdr.shown_at(&place, None).place, None);

        gone.store(true, std::sync::atomic::Ordering::SeqCst);
        let other = PlaceRef {
            location: "/r/places/fix--two".into(),
            branch: "fix/two".into(),
            ..place
        };
        let _ = herdr.tidy(&other);
        assert_eq!(
            Terminal::kept(&herdr),
            vec![
                "the workspace r main (w1), held by the pane w1:p8 flume did not open".to_string()
            ]
        );
        let _ = fs::remove_dir_all(scratch);
    }

    /// A tidy that herdr gives no panes of the workspace closes nothing in
    /// it: a person's pane may stand there.
    #[test]
    fn a_workspace_whose_panes_are_unread_is_not_closed() {
        let (herdr, answers, scratch) = over_answers("unread-panes", |call| match call.args {
            ["pane", "list", ..] => printed(json!({
                "error": { "code": "busy", "message": "not now" }
            })),
            ["tab", "list", ..] => {
                printed(json!({ "result": { "tabs": [{ "tab_id": "w1:t8" }] } }))
            }
            _ => printed(json!({ "result": {} })),
        });
        let place = place();
        write_record(
            &*herdr.records,
            &herdr.workspace_key(&place, Path::new("/run/h.sock")),
            &json!({
                "workspace": "w1",
                "socket": "/run/h.sock",
                "repository": place.repository,
                "base": place.base,
            }),
        )
        .unwrap();
        let tidied = herdr.tidy(&place);
        assert!(
            tidied.kept.iter().any(|kept| kept.contains("not now")),
            "{tidied:?}"
        );
        let log = answers.log.lock().expect("the log").clone();
        assert!(
            !log.iter().any(|call| call.contains("workspace close")),
            "{log:?}"
        );
        let _ = fs::remove_dir_all(scratch);
    }

    /// The terminal-profiles spec's scenario "A workspace herdr no longer
    /// has": of the base's two recorded workspaces, herdr answers
    /// `workspace_not_found` for `w9`.
    #[test]
    fn a_show_that_herdr_answers_a_workspace_gone_drops_its_record() {
        let (herdr, answers, scratch) = over_answers("workspace-gone", |call| match call.args {
            ["workspace", "report-metadata", "w9", ..] => printed(json!({
                "error": { "code": "workspace_not_found", "message": "no such workspace" }
            })),
            _ => printed(json!({ "result": {} })),
        });
        for (name, workspace, socket) in
            [("here", "w1", "/run/h.sock"), ("gone", "w9", "/run/g.sock")]
        {
            record(
                &herdr,
                &format!("{WORKSPACES}{name}"),
                json!({"workspace": workspace, "socket": socket, "repository": "/r", "base": "main"}),
            );
        }
        let clues = |line: &str| Clues {
            stage: "code".into(),
            state: "working".into(),
            agent: None,
            base: flume_seams::BaseCount {
                running: 1,
                ..flume_seams::BaseCount::default()
            },
            line: line.into(),
        };
        assert_eq!(herdr.show(&place(), &clues("code · working")), Shown::Shown);
        assert_eq!(
            herdr.workspaces(&place()),
            vec![("w1".to_string(), PathBuf::from("/run/h.sock"))],
            "the gone workspace's record is kept, or the other's dropped"
        );
        let asked = answers.log.lock().expect("the log").len();
        assert_eq!(herdr.show(&place(), &clues("code · waiting")), Shown::Shown);
        let _ = Terminal::kept(&herdr);
        let other = PlaceRef {
            location: "/r/places/fix--two".into(),
            branch: "fix/two".into(),
            ..place()
        };
        let _ = herdr.tidy(&other);
        let later: Vec<String> = answers.log.lock().expect("the log")[asked..].to_vec();
        assert!(
            !later.is_empty() && later.iter().all(|call| !call.contains("w9")),
            "a later call names the gone workspace: {later:?}"
        );
        let _ = fs::remove_dir_all(scratch);
    }

    #[test]
    fn a_place_open_never_made_shows_nowhere() {
        let (herdr, _) = over_records("none");
        assert_eq!(
            herdr.shown_at(&place(), Some(&identity())),
            ShownAt::default()
        );
    }

    /// The profile over a scratch state directory of flume's herdr
    /// plugin, its calls of herdr logged and answered with nothing, its
    /// program one that is not there; and the plugin's directory and the
    /// log.
    fn over_plugin(name: &str) -> (Herdr, PathBuf, Arc<Answers>) {
        let scratch =
            std::env::temp_dir().join(format!("flume-herdr-plugin-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&scratch);
        fs::create_dir_all(&scratch).unwrap();
        let answers = Arc::new(Answers {
            log: std::sync::Mutex::default(),
            answer: Box::new(|_| printed(json!({ "result": {} }))),
        });
        let plugin = scratch.join("plugin");
        let herdr = herdr_at("/run/h.sock".into(), &scratch.join("herdr"))
            .with_plugin(Some(plugin.clone()))
            .with_program(scratch.join("no-herdr"))
            .with_runs(answers.clone());
        (herdr, plugin, answers)
    }

    /// A server of the plugin's whose startup wrote `lacking` into its
    /// setup.json, naming the socket `socket` under the plugin's scratch,
    /// present where `running`.
    fn server(plugin: &Path, name: &str, running: bool, lacking: &[&str]) {
        let server = plugin.join("servers").join(name);
        fs::create_dir_all(&server).unwrap();
        let socket = plugin.join(format!("{name}.sock"));
        if running {
            fs::write(&socket, "").unwrap();
        }
        let setup = json!({ "socket": socket, "lacking": lacking });
        fs::write(server.join("setup.json"), setup.to_string()).unwrap();
    }

    #[test]
    fn herdr_hands_a_running_agent_words() {
        // The profile says it types into a running agent, asking herdr
        // nothing to say so.
        let (herdr, _, ran) = over_plugin("sends");
        assert!(herdr.sends());
        assert!(
            ran.log.lock().expect("the log").is_empty(),
            "a herdr command was run"
        );
    }

    const KEY: &str = "herdr's configuration, /h/config.toml, binds no key to flume's places";
    const ROWS: &str =
        "herdr's configuration, /h/config.toml, shows no row of flume's in the sidebar";

    #[test]
    fn setup_is_a_running_servers_words_alone() {
        // A running server and a gone one: one server's setup.json names
        // its present socket and the popup's missing key; another's names a
        // socket now gone and the missing rows. The profile gives the
        // first's words alone and runs no herdr command, an earlier
        // release's fresh lease beside the gone one read as nothing.
        let (herdr, plugin, ran) = over_plugin("running-gone");
        server(&plugin, "1111", true, &[KEY]);
        server(&plugin, "2222", false, &[ROWS]);
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        fs::write(
            plugin.join("servers/2222/watch.lease"),
            format!("4242 {now}\n/plugin\n0.0.0\n77\n"),
        )
        .unwrap();
        assert_eq!(herdr.setup(), vec![KEY.to_string()]);
        assert!(
            ran.log.lock().expect("the log").is_empty(),
            "a herdr command was run"
        );
    }

    #[test]
    fn setup_gives_each_servers_words_in_order_and_once() {
        // Two servers read one configuration file, and a third another;
        // each of their words is given once, in the order of their
        // servers.
        let (herdr, plugin, ran) = over_plugin("in-order");
        server(&plugin, "1111", true, &[KEY, ROWS]);
        server(&plugin, "2222", true, &[KEY, ROWS]);
        server(
            &plugin,
            "3333",
            true,
            &["herdr's configuration, /other.toml, binds no key"],
        );
        assert_eq!(
            herdr.setup(),
            vec![
                KEY.to_string(),
                ROWS.to_string(),
                "herdr's configuration, /other.toml, binds no key".to_string(),
            ]
        );
        assert!(
            ran.log.lock().expect("the log").is_empty(),
            "a herdr command was run"
        );
    }

    #[test]
    fn setup_is_none_for_nothing_lacking_or_nothing_written() {
        // No plugin's state, a running server's setup.json naming nothing
        // lacking, one with no setup.json, and an earlier release's array,
        // which names no socket, each give none.
        let (herdr, plugin, ran) = over_plugin("none");
        assert_eq!(herdr.setup(), Vec::<String>::new());
        server(&plugin, "1111", true, &[]);
        server(&plugin, "2222", true, &[KEY]);
        fs::remove_file(plugin.join("servers/2222/setup.json")).unwrap();
        let earlier = plugin.join("servers/3333");
        fs::create_dir_all(&earlier).unwrap();
        fs::write(earlier.join("setup.json"), json!([KEY]).to_string()).unwrap();
        assert_eq!(herdr.setup(), Vec::<String>::new());
        assert!(
            ran.log.lock().expect("the log").is_empty(),
            "a herdr command was run"
        );
    }

    /// The profile over records of its own and a scratch directory, the
    /// agent `identity()` kept in the pane `pane`, its calls of herdr
    /// answered in order from the recording `text`, which the pinned
    /// herdr gave the tools test that recorded it: each answer given once,
    /// to a call of the same words.
    fn over_recording(name: &str, pane: &str, text: &'static str) -> (Herdr, PathBuf) {
        let recorded: Vec<(Vec<String>, Answer)> = text
            .lines()
            .map(|line| {
                let line: Value = serde_json::from_str(line).expect("a recorded call");
                let args = serde_json::from_value(line["args"].clone()).expect("its words");
                let answer: Result<_, String> =
                    serde_json::from_value(line["answer"].clone()).expect("its answer");
                (args, answer.map_err(NoAnswer::Late))
            })
            .collect();
        let left = std::sync::Mutex::new(recorded);
        let (herdr, _, scratch) = over_answers(name, move |call| {
            let mut left = left.lock().expect("the recording");
            let at = left
                .iter()
                .position(|(args, _)| args == call.args)
                .unwrap_or_else(|| {
                    panic!("the recording answers no herdr {}", call.args.join(" "))
                });
            left.remove(at).1
        });
        keep_pane(&herdr, pane, "/run/h.sock");
        (herdr, scratch)
    }

    #[test]
    fn herdrs_readings_as_the_profile_reads_them() {
        // The pinned herdr's own answers, recorded from it when this test
        // was a tools test of terminal_herdr.rs, its profile's calls run
        // through a recorder of Process's answers, and recorded again when
        // the pinned herdr moves: a prompt sent once herdr reads the agent
        // waiting; then `working` read working, `done`, a finished turn
        // nobody looked at, waiting, `blocked` asking and `unknown` herdr's
        // unknown; and once the agent's program ended, its pane listing no
        // agent and its shell alone running, stopped.
        let (herdr, scratch) = over_recording(
            "readings",
            "w2:p1",
            include_str!("../../../../tests/profiles/fixtures/herdr/readings.jsonl"),
        );
        let who = identity();
        assert_eq!(herdr.send(&who, "do the work"), Sent::Sent, "the prompt");
        for state in [
            AgentState::Working,
            AgentState::Waiting,
            AgentState::Asking,
            AgentState::Unknown,
        ] {
            assert_eq!(herdr.state(&who), state);
        }
        while herdr.state(&who) != AgentState::Stopped {}
        let _ = fs::remove_dir_all(scratch);
    }

    #[test]
    fn a_pane_herdr_ran_its_own_shell_in_is_refused() {
        // herdr answers every call but runs no shell of flume's, as its
        // non-login mode runs its server's own `SHELL`: the open and the
        // run are refused naming what ran and herdr's login mode, nothing
        // is typed, and each pane is closed
        // (a-zsh-pane-shell-starts-as-sh-so-no-global-zshenv-sets-its-path,
        // flume-answers-for-an-agent-only-whether-it-may-work-in-the-place).
        let scratch =
            std::env::temp_dir().join(format!("flume-herdr-own-shell-{}", std::process::id()));
        let _ = fs::remove_dir_all(&scratch);
        fs::create_dir_all(&scratch).expect("a scratch folder");
        let answers = Arc::new(Answers {
            log: std::sync::Mutex::default(),
            answer: Box::new(|call| match call.args {
                ["workspace", "list", ..] => printed(json!({ "result": { "workspaces": [] } })),
                ["workspace", "create", ..] => printed(json!({ "result": {
                    "workspace": { "workspace_id": "w1" },
                    "tab": { "tab_id": "w1:t1" },
                    "root_pane": { "pane_id": "w1:p1" },
                } })),
                ["pane", "process-info", ..] => printed(json!({ "result": { "process_info": {
                    "pane_id": "w1:p1",
                    "shell_pid": 7,
                    "foreground_processes": [{ "pid": 7, "name": "zsh", "argv": ["/bin/zsh"] }],
                } } })),
                _ => printed(json!({ "result": {} })),
            }),
        });
        let herdr = herdr_at("/run/h.sock".into(), &scratch.join("herdr"))
            .with_runs(answers.clone())
            .with_login(&[("SHELL".into(), "/bin/zsh".into())]);
        let command = AgentCommand {
            program: "/bin/sh".into(),
            kind: Some("claude".into()),
            ..AgentCommand::default()
        };
        let folder = scratch.join("state").to_string_lossy().into_owned();
        let run_by = Identity {
            start: 2,
            ..identity()
        };
        let opened = herdr.open(&place(), &folder, &command, &identity(), &OpenIn::Own, None);
        let ran = Terminal::run(
            &herdr,
            &place(),
            &folder,
            &command,
            &run_by,
            &OpenIn::Own,
            None,
        );
        for answer in [opened, ran] {
            let Opened::Refused { reason } = answer else {
                panic!("a pane herdr ran its own shell in gave {answer:?}");
            };
            assert!(
                reason.contains("/bin/zsh")
                    && reason.contains("shell_mode = \"login\"")
                    && reason.contains("herdr server reload-config"),
                "the refusal names not what ran, herdr's login mode and its reload: {reason}"
            );
        }
        let log = answers.log.lock().expect("the log").clone();
        assert!(
            !log.iter().any(|line| line.starts_with("agent start")
                || line.starts_with("pane run")
                || line.starts_with("pane send")),
            "something was typed into the pane: {log:#?}"
        );
        assert_eq!(
            log.iter()
                .filter(|line| line.starts_with("pane close w1:p1 "))
                .count(),
            2,
            "each pane closed: {log:#?}"
        );
        assert_eq!(herdr.pane(&identity()), None, "the open's pane kept");
        assert_eq!(herdr.pane(&run_by), None, "the run's pane kept");
        let _ = fs::remove_dir_all(scratch);
    }
}
