//! flume's commands (the command-line spec): each asks
//! the host's flume host its one act on flume host's socket, which runs it
//! in the core it leads, and prints its answer for a person or as its JSON
//! with `--json`, exiting 1 on a refusal. `flume host` is that resident,
//! and `flume kinds lock`, which reads no place, runs in its own process.
//! No command computes a stage's end, a status, a submission or a tidy of
//! its own, and none names a tool.

pub mod launch;
pub mod mcp;
pub mod place;
pub(crate) mod print;
pub mod relay;

use clap::{Args, CommandFactory, Parser, Subcommand};
use flume_core::{Answer, Answering, Asked, Engine, KindsLock, LockOf, Request, Retry, WaitFor};
use flume_seams::{
    read_span, AgentState, DriveStore, EndKey, HoldOn, Launch, PlaceId, Reading, StopKind,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};

/// The variable an agent flume started is named in (33, C.4).
pub const AGENT: &str = "FLUME_AGENT";

/// The variable an agent's start's secret is in (41, C.4).
pub const SECRET: &str = "FLUME_SECRET";

/// The variable an agent flume started names its place in, by which a
/// command run in a role's run finds the role it serves (132, C.4).
pub const PLACE: &str = "FLUME_PLACE";

#[derive(Debug, Parser, Serialize, Deserialize)]
#[command(
    name = "flume",
    version = crate::VERSION,
    about = "One launch carried into one worktree of its own and worked through its kind's stages."
)]
struct Cli {
    /// Print the answer as its JSON (61).
    #[arg(long, global = true)]
    json: bool,
    /// The repository, where it is not the one the command runs in.
    #[arg(long, global = true, value_name = "DIR")]
    repository: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

/// What `flume host` does other than keep watch.
// Each doc comment below is the command's help, which cites nothing
// (flumes-pages-and-help-speak-to-any-hosts-operator); the attach is the
// one of a-host-has-no-runner, and its rules are in host/attach.rs.
#[derive(Debug, Subcommand, Serialize, Deserialize)]
enum HostCommand {
    /// Attach this host to an account of a cloud by the attach code that
    /// its page shows, and exit.
    ///
    /// The host is checked first, so that a refusal spends no code. An
    /// account that the host is attached to is sent the key kept for it,
    /// and another account is sent a key of its own, kept once the cloud
    /// takes it, so the host stays attached to each account. Once the
    /// cloud attaches the host, that account's `host.toml` is written
    /// under `accounts/<account>/` beside flume's configuration, the one
    /// file the attach writes, and nothing is started.
    Attach {
        /// The cloud's address, as its page shows it.
        #[arg(long, value_name = "ADDRESS")]
        cloud: String,
        /// The attach code the cloud's page shows. It lapses in minutes,
        /// and one attach spends it.
        code: String,
        /// Send a new key in place of the one kept for the code's account.
        /// Once the cloud takes it, the account holds a new host, and the
        /// key is kept in place of the earlier one.
        #[arg(long)]
        new_key: bool,
    },
}

#[derive(Debug, Subcommand, Serialize, Deserialize)]
enum Command {
    /// Make one place and start, hold or queue its first stage (2 to 8).
    Launch(Box<LaunchArgs>),
    /// Every fact of a place, or of every place, and of the host (56 to 58).
    Status {
        /// A location, or `<kind>--<name>` in the repository.
        place: Option<String>,
        /// Each place's one line alone, reading only what a line holds
        /// (57, 60).
        #[arg(long)]
        line: bool,
        /// Beside the places, the repository's binding as it holds its
        /// default branch, whether the merge queue it binds lands that
        /// branch, and each kind flume would run there with whether it
        /// lands: the repository the command runs in, or the one
        /// `--repository` names. Reads; fetches and launches nothing.
        #[arg(long, conflicts_with = "line")]
        binding: bool,
    },
    /// A line for each place on the host and each stream it declares,
    /// reading only what flume keeps, a place that landed or was dropped
    /// left out unless `--all` is given; `flume status <place>` gives a
    /// place's every fact. Needs no repository and settles nothing (57,
    /// 200).
    List {
        /// Every place, those that landed or were dropped among them.
        #[arg(long)]
        all: bool,
    },
    /// The exact prompt a stage would be sent at its next start (29).
    Prompt { place: String, stage: String },
    /// Message a place's agent or a role's address: a place's agent is
    /// handed the words as a prompt once it waits; a role's address,
    /// `<stream>/<role>`, keeps them as a delivery its session takes at its
    /// next wait (53 to 55, 214).
    #[command(alias = "tell")]
    Message {
        /// A role's address, `<stream>/<role>`; else a place, by its
        /// location or `<kind>--<name>` in the repository.
        target: String,
        words: String,
        /// How long to wait for a place's agent, as `<n>`, `<n>s`, `<n>m`
        /// or `<n>h`.
        #[arg(long)]
        within: Option<String>,
        /// The key of the stop-short the words answer, as the inbox and
        /// status give it, its agent kept open for its answer: taken only
        /// while the place waits on that stop-short and only once, and
        /// otherwise refused naming the answer it took or the move the
        /// place waits on now (42, 53, 198).
        #[arg(long, value_name = "KEY")]
        answers: Option<String>,
    },
    /// Answer the decision standing at a region of a statechart place:
    /// the answer is taken only while that decision stands and no answer
    /// given it is waiting to be applied, and the place's next settle
    /// applies it once; refused naming the region where no decision stands
    /// there, or naming the answer taken, who gave it and when (130, 176).
    Answer {
        place: String,
        /// The region whose state carries the decision, by its path, as
        /// status gives it.
        region: String,
        /// The answer, one the decision takes.
        answer: String,
    },
    /// End the place's agent and nothing else (51).
    Stop(Forced),
    /// End a conversation, which then counts as delivered (109).
    Finish(Forced),
    /// Give up the place's work (52).
    Drop(Forced),
    /// Declare complete the work of a place whose kind does not land (114).
    Done(Forced),
    /// Hibernate the place's current stage, whose kind hibernates it: its
    /// agent ended once quiet, or working with `--force`, and its session
    /// kept, its room and its account freed (31, 212).
    Hibernate(Forced),
    /// Resume the place's hibernating stage in its own session, with
    /// flume's words that it resumes; a message or its answer resumes it
    /// with theirs (213).
    Resume { place: String },
    /// Start a stage again, or submit the place again (49, 50).
    Retry {
        place: String,
        /// The stage to start again; the current one where none is named.
        #[arg(long, conflicts_with = "submission")]
        stage: Option<String>,
        /// Submit the place's head again.
        #[arg(long)]
        submission: bool,
        /// Words for the stage's agent, after the question it stopped on.
        #[arg(long)]
        words: Option<String>,
        /// End an agent that is not quiet; never one whose stage started
        /// or began under it, which `flume stop` ends first (35, 50).
        #[arg(long)]
        force: bool,
        /// The key of the stop-short the words answer, as the inbox and
        /// status give it: taken only while the place waits on that
        /// stop-short and only once, with words and naming its stage, and
        /// otherwise refused, before any agent is ended, naming the answer
        /// it took or the move the place waits on now (42, 49).
        #[arg(long, value_name = "KEY")]
        answers: Option<String>,
    },
    /// Put the place's next stage, or its submission, on hold with words
    /// saying what for, which only a retry naming it ends; or, with
    /// `--waiting`, hold the move the place waits on its caller for, with
    /// words saying who makes it and how, which a later hold on the move
    /// replaces and which ends once the place waits on another move or
    /// none (47, 49, 130).
    Hold {
        place: String,
        /// The stage held: one not started since the current stage began.
        #[arg(
            long,
            conflicts_with_all = ["submission", "waiting"],
            required_unless_present_any = ["submission", "waiting"]
        )]
        stage: Option<String>,
        /// Hold the place's submission, not yet made.
        #[arg(long, conflicts_with = "waiting")]
        submission: bool,
        /// Hold the move the place waits on its caller for: while the
        /// hold holds, the place is not stalled, so its stall reaches no
        /// one (130, 193).
        #[arg(long)]
        waiting: bool,
        /// How long a hold on the waiting move holds, as `<n>`, `<n>s`,
        /// `<n>m` or `<n>h`: once it passes, the hold lapses and the place
        /// stalls at once; with none, it holds until the move is made. A
        /// hold on a stage or the submission takes none (130).
        #[arg(long = "for", value_name = "TIME")]
        bound: Option<String>,
        /// What the hold waits for, or who makes the move and how, the
        /// caller's to make good.
        words: String,
    },
    /// Remove what is over (63 to 68).
    Tidy { place: Option<String> },
    /// Move a place, or every place, on (46, 119 to 121); with `--every`,
    /// the places where something is pending, as a caller's watch over the
    /// host (208, 225).
    Settle {
        place: Option<String>,
        /// Read the place's agent until it is quiet, for up to 60 seconds,
        /// first, as its own quiet starts the settle: a conversation whose
        /// kind hibernates it has its quiet started again, since a turn
        /// ended (121, 212).
        #[arg(long)]
        on_quiet: bool,
        /// Settle the places where something is pending as a watch over
        /// the host whose settles come within this bound, as `<n>`, `<n>s`,
        /// `<n>m` or `<n>h`: flume runs unattended while that settle runs
        /// and until twice the bound after it ended.
        #[arg(long)]
        every: Option<String>,
    },
    /// The host's resident, which alone opens flume's store and takes each
    /// command's act: run by the host's service manager where the host's
    /// settings say `[host] managed = true`, and otherwise started by the
    /// first command that finds none. It keeps watch over the host until
    /// stopped, settling the places where something is pending at once, at
    /// each change its subscription to the merge queue's resident hears,
    /// and every `--every` where it heard none. `flume host attach`
    /// attaches the host to a cloud instead.
    // The help cites nothing; the attach is a-host-has-no-runner's.
    #[command(args_conflicts_with_subcommands = true)]
    Host {
        /// The watch's bound, as `<n>`, `<n>s`, `<n>m` or `<n>h`: the
        /// longest it goes between settles.
        #[arg(long, default_value = "60s")]
        every: String,
        #[command(subcommand)]
        attach: Option<HostCommand>,
    },
    /// From an agent flume started: its stage cannot deliver without an
    /// answer, or found work, its end going to the place's recipients, or
    /// to the role `--to` names alone (41, 43, 132, C.4).
    Needs {
        /// The stage found work a stage before its own must do again.
        #[arg(long)]
        found: bool,
        /// The role the words are for, one the stage's prompt lists: a
        /// role alone, `<role>`, is the place's own stream's, and an
        /// address, `<stream>/<role>`, any stream's. The end goes to that
        /// role alone, in place of the place's recipients; a name the
        /// prompt did not list is refused, naming those it did (41, 132).
        #[arg(long, value_name = "ROLE OR ADDRESS")]
        to: Option<String>,
        words: String,
    },
    /// Set the place's priority (70).
    Priority {
        place: String,
        #[arg(allow_negative_numbers = true)]
        priority: i64,
    },
    /// From an agent program's hook: what the hook for `event` does with
    /// the input on standard input, in an agent flume started; nothing
    /// elsewhere. `status-line` reads no input and prints the place's
    /// line, `deliver` reads none and prints what the agent takes at its
    /// wait, and `usage` keeps the usage windows on its input as its
    /// account's reading. It always exits 0 (184, 211, 215, C.4).
    Hook {
        /// One of the plugin's hooks; any other does nothing.
        event: String,
    },
    /// From an agent flume started: it started, or it received a prompt
    /// (35, 89, 135).
    Ack {
        #[command(subcommand)]
        ack: Ack,
    },
    /// Wait on a place's stage or submission as a recipient: an end
    /// pending for it is answered and handed to it, one it confirmed is
    /// read, and otherwise the host's state is followed until one comes
    /// (43). A hand-over delivers nothing until its recipient confirms it:
    /// with `--confirm` the end is confirmed as it is answered, and
    /// otherwise it stays pending until `flume confirm` names its key.
    /// Exits 0 for a stage delivered or finished or a submission landed, 2
    /// for any other end, 3 for still waiting at the timeout.
    Wait {
        /// A location, or `<kind>--<name>` in the repository.
        place: String,
        /// The stage whose current start's end is waited on.
        #[arg(
            long,
            conflicts_with = "submission",
            required_unless_present = "submission"
        )]
        stage: Option<String>,
        /// The place's submission's outcome is waited on.
        #[arg(long)]
        submission: bool,
        /// The recipient waited as; `$FLUME_RECIPIENT`, a role's run's
        /// address, the address the standing agent whose pane it runs in
        /// holds, or the terminal's session, where none is named. In the
        /// pane of an agent standing for several addresses, name which.
        #[arg(long)]
        recipient: Option<String>,
        /// How long to follow the host's state, as `<n>`, `<n>s`, `<n>m`
        /// or `<n>h`; with none, until an end comes.
        #[arg(long)]
        timeout: Option<String>,
        /// Confirm the end answered as its recipient, on receipt, so it is
        /// delivered and pending no more.
        #[arg(long)]
        confirm: bool,
    },
    /// Collect every end pending for a recipient, of every place on the
    /// host, and every message pending at it, each handed to it; an inbox
    /// naming a place collects that place's ends alone (43, 62, 214). A
    /// hand-over delivers nothing until its recipient confirms it: an end
    /// the inbox gives stays pending, as a message does, and is given again
    /// by the next inbox, until `--confirm` confirms it on receipt or `flume
    /// confirm` names its delivery's key.
    Inbox {
        /// The place whose ends alone are collected, named as `flume
        /// status` names one: a location, or `<kind>--<name>` in the
        /// repository, its own document or, once it was tidied, those kept
        /// for it, a tidied document's `<place>@<at>` naming that one
        /// alone; every place on the host where none is named.
        place: Option<String>,
        /// The recipient collected for; `$FLUME_RECIPIENT`, a role's
        /// run's address, the address the standing agent whose pane it
        /// runs in holds, or the terminal's session, where none is named.
        /// In the pane of an agent standing for several addresses, name
        /// which.
        #[arg(long)]
        recipient: Option<String>,
        /// Confirm each end given as its recipient, on receipt, so it is
        /// delivered and given no more.
        #[arg(long)]
        confirm: bool,
    },
    /// Confirm, as a recipient, each delivery key given: a notice, a wait,
    /// the inbox and a session's start hand an end or a message over, and
    /// a hand-over delivers nothing until its recipient confirms it by its
    /// key, which `flume inbox`, `flume wait`, `flume status` and the
    /// notice give as its delivery's, a message's beginning `message/`
    /// (43, 214). A key confirmed before says when it first was; a key no
    /// delivery is under, or one that is another recipient's, is refused
    /// naming it, and the keys after it are not confirmed. Exits 1 on a
    /// refusal.
    Confirm {
        /// The delivery keys, `<kind>--<name>/<token>/<end key>`.
        #[arg(required = true, value_name = "KEY")]
        keys: Vec<String>,
        /// The recipient confirmed as; `$FLUME_RECIPIENT`, a role's run's
        /// address, the address the standing agent whose pane it runs in
        /// holds, or the terminal's session, where none is named. In the
        /// pane of an agent standing for several addresses, name which.
        #[arg(long)]
        recipient: Option<String>,
    },
    /// Wake a role's address, `<stream>/<role>`: a role a source of the
    /// host declares in its roles file, for a stream the host declares.
    /// Its run, as the source's entry gives it, is launched in the
    /// address's stream where none stands, and otherwise nothing is made,
    /// the answer saying the run is live or waits. An address its source
    /// gives a standing agent launches nothing, the answer saying where
    /// that agent lives, what was found of it and the ends pending for
    /// it. An address carried to another host, declared by no source or
    /// by two, or whose stream the host does not declare is refused,
    /// saying why (132, 143, 193).
    Wake {
        /// The role's address, `<stream>/<role>`.
        address: String,
    },
    /// Show a session of a stream's terminal in the stream's view, by the
    /// session's name, never a stream's: a window of the stream's
    /// terminal app running its multiplexer's attach for the session,
    /// titled as the stream declares, else the stream's name, for the
    /// stream's own session, and by the session's name for one the stream
    /// names for a kind or a stage; or the multiplexer's own app; or the
    /// line to run where no terminal app opens a window. Needs no
    /// repository; each asking opens a window of its own (186, 199).
    Open {
        /// A session's name: a stream's own, the one the stream's
        /// `session` names, else the stream's name, or one a stream names
        /// for a kind or a stage; the default stream's own where none is
        /// named.
        session: Option<String>,
    },
    /// flume's store, as the host's `flume host` leads it: the store's id,
    /// and each place it holds by its id in the store, which status gives
    /// each place as `store_id`, with the place's state and its events in
    /// the order they were committed. This command builds no core and opens
    /// no store; where no flume host answers, it starts one on a bare
    /// install, and is refused where the service manager keeps flume host.
    Store,
    /// flume's status over MCP on standard input and output, one tool,
    /// `status`, settling nothing (57, 60).
    Mcp,
    /// Relay the place's live agent's terminal for a program that carries
    /// a person's screen and keys, in JSON lines both ways (221, 222).
    ///
    /// It writes what the terminal shows of the agent to standard output
    /// as it changes, one JSON line each, {"screen": "<what it shows>"},
    /// with {"unread": "<why>"} where a read is not answered and
    /// {"untyped": "<why>"} for an input not typed, and last its answer,
    /// which `--json` gives as for any command. It reads standard input
    /// one JSON line at a time and types each as the person typed it,
    /// nothing cleared first: {"text": "<text>"}, or {"keys": ["<key>",
    /// …]} by flume's key names: enter, tab, esc, backspace, delete,
    /// insert, home, end, pageup, pagedown, up, down, left, right, space,
    /// f1 to f12 or one printable character, each led by any of ctrl+,
    /// alt+ and shift+ in that order. An empty line is passed over. It
    /// ends when its input closes, or its output is no longer read, or
    /// once the agent's terminal goes; a place with no live agent, and a
    /// terminal that offers no relay, are refused. It settles, writes and
    /// keeps nothing.
    Relay {
        /// A location, or `<kind>--<name>` in the repository.
        place: String,
    },
    /// The kinds a lock records, by which a kind from outside flume and
    /// the repository runs (155, C.2).
    Kinds {
        #[command(subcommand)]
        kinds: KindsCommand,
    },
}

#[derive(Debug, Subcommand, Serialize, Deserialize)]
enum KindsCommand {
    /// Record each kind, named whole as `<source>/<name>@<version>`, at
    /// its content's hash: in `.config/flume.lock` of the working copy the
    /// command runs in, which its caller commits, or in the host's lock
    /// with `--host`. It fetches nothing and commits nothing (155, C.2).
    Lock {
        /// Write the host's lock, beside its configuration.
        #[arg(long)]
        host: bool,
        /// Take each kind's entry out, reading no package.
        #[arg(long, conflicts_with = "hash")]
        remove: bool,
        /// Record the one kind named only where its content hashes so,
        /// and otherwise refuse, the lock left as it was.
        #[arg(long)]
        hash: Option<String>,
        /// Each kind, `<source>/<name>@<version>`.
        #[arg(required = true, value_name = "IDENTITY")]
        kinds: Vec<String>,
    },
}

#[derive(Debug, Subcommand, Serialize, Deserialize)]
enum Ack {
    /// The agent started under the identity and secret its environment
    /// names, in a session with a transcript (135).
    Started {
        #[arg(long)]
        session: String,
        #[arg(long)]
        transcript: String,
        /// How the session began.
        #[arg(long, default_value = "startup")]
        source: String,
        /// The version of flume's plugin the agent loaded.
        #[arg(long)]
        plugin_version: String,
    },
    /// The agent received a prompt, by the digest of its text, paste tags
    /// taken off and whitespace collapsed (89).
    Received {
        #[arg(long)]
        digest: String,
        /// The mode the session runs in, as its program names it,
        /// compared at the start's first prompt where its start recorded a
        /// mode (161, 162).
        #[arg(long)]
        mode: Option<String>,
    },
}

#[derive(Debug, Args, Serialize, Deserialize)]
struct Forced {
    place: String,
    /// Act on an agent that is not quiet.
    #[arg(long)]
    force: bool,
}

#[derive(Debug, Args, Serialize, Deserialize)]
struct LaunchArgs {
    /// The kind, as the launch's declaration, the repository's or flume's
    /// own names it, `<name>` or `<name>@<version>`, or by its source,
    /// `<source>/<name>` or `<source>/<name>@<version>`; read whole by
    /// the core (19, 154).
    #[arg(long)]
    kind: String,
    #[arg(long)]
    name: String,
    /// The branch the place is cut from; the default branch where none is
    /// named.
    #[arg(long)]
    base: Option<String>,
    #[arg(long, conflicts_with = "brief_file")]
    brief: Option<String>,
    #[arg(long, value_name = "FILE")]
    brief_file: Option<PathBuf>,
    /// A declaration of kinds the launch carries (19).
    #[arg(long, value_name = "FILE")]
    kinds: Option<PathBuf>,
    /// A stage on hold, with its words (47, 130).
    #[arg(long, value_name = "STAGE=WORDS")]
    hold: Vec<String>,
    #[arg(long)]
    hold_submission: bool,
    /// A recipient of the place's ends: a terminal's session by its name,
    /// or a role's address, `<stream>/<role>`, of any stream, whose run is
    /// woken for them. A name no pane holds is sent no notice: its ends,
    /// a drop's or a done's among them, wait for it, the place's record
    /// kept once it is tidied, until it collects them by `flume inbox` or
    /// `flume wait` as that name. Where none is named, `$FLUME_RECIPIENT`,
    /// else the address the standing agent whose pane it runs in holds,
    /// else the terminal's session, else the answerer behind the place's
    /// stream, the role a source of the host declares to stand behind it;
    /// a launch none of them gives, or one in the pane of an agent
    /// standing for several addresses, is refused. Every stall reaches the
    /// answerer behind the place's stream too (7, 43, 62, 130, 132, 193).
    #[arg(long, value_name = "SESSION OR ADDRESS")]
    recipient: Vec<String>,
    #[arg(long)]
    mark: Option<String>,
    #[arg(long, allow_negative_numbers = true)]
    priority: Option<i64>,
    /// How long the place may wait on its caller under no hold's words
    /// before it is stalled, as `<n>`, `<n>s`, `<n>m` or `<n>h`; five
    /// minutes where none is given (130).
    #[arg(long, value_name = "TIME")]
    stall_after: Option<String>,
    /// One setting of every stage's agent, or of one stage's (32): the
    /// field one of program, model, effort, instructions, beside, session,
    /// mode, keep_open and hibernate_after, `effort` its program's own word
    /// for how hard its model works, `session` the terminal's session its
    /// agents open in, the mode one of plan, ask, edits and full, or
    /// `mode.<program>` for one program's entry of a mode, `keep_open` how
    /// long the agent is kept open for an answer once it stops short, and
    /// `hibernate_after` how long a conversation whose kind hibernates it
    /// may idle before it hibernates, each as `<n>`, `<n>s`, `<n>m` or
    /// `<n>h`, one time for every program, an hour where no layer gives
    /// one (107, 162, 169, 197, 198, 212).
    #[arg(long, value_name = "[STAGE.]FIELD=VALUE")]
    agent: Vec<String>,
    /// The stream the place runs in, one the host's configuration
    /// declares; the one it names for the repository or the kind, else
    /// `default`, where none is named (143).
    #[arg(long)]
    stream: Option<String>,
    /// The intent the place serves, by its name; the repository and base
    /// where none is named (147).
    #[arg(long)]
    intent: Option<String>,
}

/// What a command prints, where, and its exit status.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub text: String,
    /// The words are about the command's own words, for its error stream.
    pub usage: bool,
    pub code: u8,
}

impl Outcome {
    /// Prints the words, then sends what the command's telemetry holds,
    /// within its bound, and gives the exit status: the answer is never
    /// held for a signal (216; core.13).
    pub fn exit(self) -> ExitCode {
        use std::io::Write;
        if self.usage {
            eprintln!("{}", self.text.trim_end());
        } else if !self.text.is_empty() {
            println!("{}", self.text);
        }
        let _ = std::io::stdout().flush();
        let _ = std::io::stderr().flush();
        crate::telemetry::finish();
        ExitCode::from(self.code)
    }
}

/// The environment a command reads, a variable's value by its name: the
/// process's own for flume's binary (7, 41, 132).
pub type Env<'a> = dyn Fn(&str) -> Option<String> + 'a;

/// The process's environment, which flume's binary gives each command.
pub fn process_env(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

/// How flume host builds its core over flume's store, which it alone leads,
/// afresh for each act, settle and read, so each reads the host's
/// configuration as it stands.
pub type Build =
    std::sync::Arc<dyn Fn(std::sync::Arc<dyn DriveStore>) -> Result<Engine, String> + Send + Sync>;

/// The act the command `args` give sends flume host, as [`asking`] sends
/// it, and whether it answers in JSON; or the outcome of words flume does
/// not take, or of an act it cannot send.
pub fn acting<I, T>(args: I, env: &Env<'_>) -> Result<(crate::served::Acting, bool), Outcome>
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let cli = parsed(args)?;
    let hook = a_hook(&cli.command);
    acting_of(&cli, env, hook)
        .map(|acting| (acting, cli.json))
        .map_err(|unanswered| printed(&Answer::refused(unanswered.words()), cli.json))
}

/// Runs the command `args` give as flume's binary runs it: `flume host`
/// leading flume's store with the core `build` gives over it, `flume kinds
/// lock` in this process, and every other command asked of the host's flume
/// host on its socket.
pub fn run_built<I, T>(args: I, env: &Env<'_>, build: &Build) -> Outcome
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let cli = match parsed(args) {
        Ok(cli) => cli,
        Err(outcome) => return outcome,
    };
    match &cli.command {
        Command::Host { .. } => {
            let unled = || build(crate::profiles::unled());
            outcome_of(cli, env, &unled, &request_id(), Some(build))
        }
        Command::Kinds { .. } | Command::Status { .. } | Command::Store => {
            let unled = || build(crate::profiles::unled());
            outcome_of(cli, env, &unled, &request_id(), None)
        }
        _ => asking(cli, env),
    }
}

/// The command's words parsed, or the outcome their fault gives.
fn parsed<I, T>(args: I) -> Result<Cli, Outcome>
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    Cli::try_parse_from(args).map_err(|error| {
        let code = u8::try_from(error.exit_code()).unwrap_or(2);
        Outcome {
            text: error.render().to_string(),
            usage: code != 0,
            code,
        }
    })
}

/// A request's id: 32 hexadecimal digits from the system's random source.
pub fn request_id() -> String {
    let mut bytes = [0u8; 16];
    let _ = getrandom::fill(&mut bytes);
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The answer printed for a person, or as its JSON with `--json`, and
/// its exit.
fn printed(answer: &Answer, json: bool) -> Outcome {
    Outcome {
        text: if json {
            answer.to_json()
        } else {
            print::person(answer)
        },
        usage: false,
        code: answer.exit(),
    }
}

/// Whether the command is a hook of flume's plugins, which goes on where no
/// flume host answers.
fn a_hook(command: &Command) -> bool {
    matches!(
        command,
        Command::Hook { .. } | Command::Ack { .. } | Command::Settle { on_quiet: true, .. }
    )
}

/// The command asked of the host's flume host, started on a bare install
/// where none answers (the-service-manager-starts-each-resident): its act
/// sent with the request's id, the folder it runs in and the variables it
/// reads, and the answer printed; a refusal where none answers and the
/// host's settings say the service manager keeps flume host, naming the
/// socket and the service manager, and a hook, which starts none, going on
/// where none answers, saying so on its error stream.
fn asking(cli: Cli, env: &Env<'_>) -> Outcome {
    let hook = a_hook(&cli.command);
    let ask = || -> Result<Outcome, crate::served::Unanswered> {
        if let Command::Mcp = &cli.command {
            let repository = cli.repository.clone();
            let stdin = std::io::stdin();
            let stdout = std::io::stdout();
            mcp::serve(
                stdin.lock(),
                stdout.lock(),
                &|argv| match parsed(argv) {
                    Ok(cli) => asking(cli, env),
                    Err(outcome) => outcome,
                },
                repository.as_deref(),
            );
            return Ok(Outcome {
                text: String::new(),
                usage: false,
                code: 0,
            });
        }
        if let Command::Settle {
            place: Some(place),
            on_quiet: true,
            every: None,
        } = &cli.command
        {
            // flume host chooses between the places the name may name, by
            // its store.
            let (place, or) = place::candidates(place, cli.repository.as_deref())
                .map_err(crate::served::Unanswered::Refused)?;
            crate::served::settle(&crate::served::Settling {
                place: place.0,
                on_quiet: true,
                or: or.map(|or| or.0),
            })
            .map_err(crate::served::Unanswered::NoHost)?;
            return Ok(Outcome {
                text: String::new(),
                usage: false,
                code: 0,
            });
        }
        let acting = acting_of(&cli, env, hook)?;
        if let Command::Relay { .. } = &cli.command {
            return Ok(Outcome {
                text: String::new(),
                usage: false,
                code: relay::ask(&acting).map_err(crate::served::Unanswered::NoHost)?,
            });
        }
        let starts = if hook {
            crate::reach::Starts::Never
        } else {
            crate::reach::Starts::OnABareInstall
        };
        let line = crate::served::act(&acting, hook.then_some(crate::served::HOOK_WITHIN), starts)?;
        Ok(answered(&line, cli.json))
    };
    match ask() {
        Ok(outcome) => outcome,
        Err(unanswered) if hook => {
            eprintln!("flume: {}", unanswered.words());
            Outcome {
                text: String::new(),
                usage: false,
                code: 0,
            }
        }
        Err(unanswered) => printed(&Answer::refused(unanswered.words()), cli.json),
    }
}

/// The act the command sends flume host: the command as parsed, the
/// request's id, the folder it runs in, the variables it reads, its whole
/// environment and the program its parent runs where it is a hook, and what
/// a hook reads on its standard input.
fn acting_of(
    cli: &Cli,
    env: &Env<'_>,
    hook: bool,
) -> Result<crate::served::Acting, crate::served::Unanswered> {
    let folder = std::env::current_dir().map_err(|error| {
        crate::served::Unanswered::Refused(format!("the working directory cannot be read: {error}"))
    })?;
    let mut variables: BTreeMap<String, String> = crate::host::caller_variables()
        .into_iter()
        .filter_map(|name| env(name).map(|value| (name.to_string(), value)))
        .collect();
    let mut ran = None;
    let mut input = None;
    if hook {
        let start = crate::profiles::hook_start_of_process();
        variables.extend(start.env.clone());
        ran = start.ran.clone();
        if let Command::Hook { event } = &cli.command {
            if crate::profiles::hook_reads_input(event) {
                let mut read = String::new();
                let _ = std::io::Read::read_to_string(&mut std::io::stdin(), &mut read);
                input = Some(read);
            }
        }
    }
    Ok(crate::served::Acting {
        request: request_id(),
        folder,
        env: variables,
        act: serde_json::to_value(cli).map_err(|error| {
            crate::served::Unanswered::Refused(format!("the command could not be sent: {error}"))
        })?,
        input,
        ran,
    })
}

/// What flume host's answer line prints: an act's answer for a person or
/// as its JSON, or a hook's own words.
pub fn answered(line: &Value, json: bool) -> Outcome {
    if let Some(text) = line.get("printed") {
        return Outcome {
            text: text.as_str().unwrap_or_default().to_string(),
            usage: false,
            code: line
                .get("code")
                .and_then(Value::as_u64)
                .and_then(|code| u8::try_from(code).ok())
                .unwrap_or(0),
        };
    }
    let answer = line
        .get("document")
        .cloned()
        .ok_or_else(|| format!("flume host gave no document: {line}"))
        .and_then(|document| {
            serde_json::from_value::<Answer>(document.clone()).map_err(|error| {
                format!("flume host's answer, {document}, is not flume's: {error}")
            })
        })
        .unwrap_or_else(Answer::refused);
    printed(&answer, json)
}

/// The place an act of `acting` is of, by its location, in which flume
/// host's task for that place runs it: none for an act of no one place,
/// which runs beside every place's.
pub fn lane_of(acting: &crate::served::Acting, held: &dyn Fn(&PlaceId) -> bool) -> Option<String> {
    let cli: Cli = serde_json::from_value(acting.act.clone()).ok()?;
    let caller = caller_of(acting);
    crate::host::as_caller(caller, || {
        let given = cli.repository.as_deref();
        let named = |place: &str| place::place(place, given, held).ok();
        let agents = || {
            acting
                .env
                .get(PLACE)
                .filter(|place| !place.is_empty())
                .map(PlaceId::new)
        };
        let place = match &cli.command {
            Command::Launch(args) => {
                let kind = args.kind.rsplit('/').next().unwrap_or(&args.kind);
                let kind = kind.split('@').next().unwrap_or(kind);
                named(&format!("{kind}--{}", args.name))
            }
            Command::Retry { place, .. }
            | Command::Hold { place, .. }
            | Command::Resume { place }
            | Command::Priority { place, .. }
            | Command::Answer { place, .. } => named(place),
            Command::Stop(forced)
            | Command::Finish(forced)
            | Command::Drop(forced)
            | Command::Done(forced)
            | Command::Hibernate(forced) => named(&forced.place),
            Command::Message { target, .. } if !flume_core::message::names_an_address(target) => {
                named(target)
            }
            Command::Tidy { place: Some(place) }
            | Command::Settle {
                place: Some(place),
                every: None,
                ..
            } => named(place),
            Command::Needs { .. } | Command::Hook { .. } | Command::Ack { .. } => agents(),
            _ => None,
        };
        place.map(|place| place.0)
    })
}

/// Whether the act of `acting` is a read, a wait on a place, or an agent's
/// ack or hook that reads or writes its record alone, that flume host runs
/// beside every place's task, so no ack or hook waits behind the place's
/// work (`each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up`).
pub fn reads_alone(acting: &crate::served::Acting) -> bool {
    serde_json::from_value::<Cli>(acting.act.clone()).is_ok_and(|cli| match &cli.command {
        Command::List { .. }
        | Command::Prompt { .. }
        | Command::Wait { .. }
        | Command::Ack { .. } => true,
        Command::Hook { event } => !crate::profiles::hook_in_task(event),
        _ => false,
    })
}

/// The round of settles over the host the act of `acting` asks, where it
/// asks one: a caller's watch with its bound, `Some(Some(bound))`, or a
/// settle of every place, `Some(None)`; none for any other act, or for a
/// settle whose words its act refuses.
pub fn round_of(acting: &crate::served::Acting) -> Option<Option<flume_seams::Seconds>> {
    let cli = serde_json::from_value::<Cli>(acting.act.clone()).ok()?;
    match &cli.command {
        Command::Settle {
            place: None,
            every: None,
            on_quiet: false,
        } => Some(None),
        Command::Settle {
            place: None,
            every: Some(every),
            ..
        } => read_span(every).ok().filter(|bound| *bound > 0).map(Some),
        _ => None,
    }
}

/// Whether the act of `acting` is a tidy of every place, which flume host
/// runs as a round: each place's tidy in that place's task.
pub fn tidies_every_place(acting: &crate::served::Acting) -> bool {
    serde_json::from_value::<Cli>(acting.act.clone())
        .is_ok_and(|cli| matches!(cli.command, Command::Tidy { place: None }))
}

/// Whether the act of `acting`, which answered `answer`, changed what its
/// place's settle reads, so its place's task reads the agent again: an ack,
/// its start acknowledged or its words received, and a hook that says so.
pub fn wakes_its_place(acting: &crate::served::Acting, answer: &Value) -> bool {
    serde_json::from_value::<Cli>(acting.act.clone()).is_ok_and(|cli| match cli.command {
        Command::Ack { .. } => true,
        Command::Hook { .. } => answer.get("wakes").and_then(Value::as_bool) == Some(true),
        _ => false,
    })
}

/// The caller `acting` names: the folder its command ran in and the
/// variables it read.
fn caller_of(acting: &crate::served::Acting) -> crate::host::Caller {
    crate::host::Caller {
        folder: acting.folder.clone(),
        env: acting
            .env
            .iter()
            .filter(|(name, _)| crate::host::caller_variables().contains(&name.as_str()))
            .map(|(name, value)| (name.clone(), value.clone()))
            .collect(),
    }
}

/// flume host's run of the act `acting` sent, in the core `build` gives:
/// the command's act where the command ran, with the variables it sent,
/// answered as one line, `{"document": <answer>}`, or a hook's own words as
/// `{"printed": <words>, "code": <exit>}`.
pub fn act_sent(
    acting: &crate::served::Acting,
    build: &dyn Fn() -> Result<Engine, String>,
) -> Value {
    let cli: Cli = match serde_json::from_value(acting.act.clone()) {
        Ok(cli) => cli,
        Err(error) => {
            return document(&Answer::refused(format!(
                "flume host cannot read the command sent: {error}"
            )))
        }
    };
    let table = crate::host::config::HostConfig::of_host()
        .ok()
        .and_then(|config| config.telemetry);
    crate::telemetry::for_act(&acting.request, table.as_ref(), || {
        act_as_caller(acting, &cli, build)
    })
}

/// [`act_sent`]'s act, run as its caller's.
fn act_as_caller(
    acting: &crate::served::Acting,
    cli: &Cli,
    build: &dyn Fn() -> Result<Engine, String>,
) -> Value {
    crate::host::as_caller(caller_of(acting), || {
        let env = |name: &str| acting.env.get(name).cloned();
        let start = || crate::profiles::hook_start(acting.env.clone(), acting.ran.clone());
        match &cli.command {
            Command::Hook { event } => {
                let hooked = crate::profiles::hook_as(
                    event,
                    acting.input.as_deref().unwrap_or_default(),
                    &start(),
                    build,
                );
                json!({
                    "printed": hooked.printed,
                    "code": 0,
                    "wakes": hooked.wakes,
                    "again": hooked.again,
                })
            }
            Command::Ack { ack } => {
                let acked = match ack {
                    Ack::Started {
                        session,
                        transcript,
                        source,
                        plugin_version,
                    } => crate::profiles::ack_started_as(
                        &start(),
                        session,
                        transcript,
                        source,
                        plugin_version,
                        build,
                    ),
                    Ack::Received { digest, mode } => {
                        crate::profiles::ack_received_as(&start(), digest, mode.as_deref(), build)
                            .map(Some)
                    }
                };
                match acked {
                    Ok(Some(text)) => json!({ "printed": text, "code": 0 }),
                    // Asked again at the place's next commit; refused where
                    // flume host asks it no more.
                    Ok(None) => json!({
                        "printed": format!("refused: {}", NOT_CONCLUDED),
                        "code": 1,
                        "again": true,
                    }),
                    Err(reason) => json!({ "printed": format!("refused: {reason}"), "code": 1 }),
                }
            }
            _ => document(&act(cli, &env, build, &acting.request).unwrap_or_else(Answer::refused)),
        }
    })
}

/// Why a started ack is not taken while its start's outcome is not yet
/// concluded.
const NOT_CONCLUDED: &str =
    "the agent's start has not ended, so its record names no variable to compare";

/// Whether the act `acting` is a relay's, which holds its connection.
pub fn relays(acting: &crate::served::Acting) -> bool {
    serde_json::from_value::<Cli>(acting.act.clone())
        .is_ok_and(|cli| matches!(cli.command, Command::Relay { .. }))
}

/// flume host's run of a relay's act `acting`, in the core `build` gives,
/// where the command ran: each line of `input` the person's input, each
/// line the relay gives sent to `output`, and the answer's line given back.
pub fn relay_sent(
    acting: &crate::served::Acting,
    build: &dyn Fn() -> Result<Engine, String>,
    input: std::sync::mpsc::Receiver<String>,
    output: tokio::sync::mpsc::UnboundedSender<Value>,
) -> Value {
    let Ok(Cli {
        repository,
        command: Command::Relay { place },
        ..
    }) = serde_json::from_value::<Cli>(acting.act.clone())
    else {
        return document(&Answer::refused("flume host was sent no relay"));
    };
    crate::host::as_caller(caller_of(acting), || {
        let give = |line: &flume_core::RelayLine| {
            serde_json::to_value(line).is_ok_and(|line| output.send(line).is_ok())
        };
        document(&relay::relayed(
            &place,
            repository.as_deref(),
            build,
            input,
            give,
        ))
    })
}

/// The answer line `{"document": <answer>}`.
fn document(answer: &Answer) -> Value {
    json!({
        "document": serde_json::from_str::<Value>(&answer.to_json()).unwrap_or(Value::Null),
    })
}

/// The command's outcome in this process: `flume host` run with `hosted`
/// where given, else with the profiles' own core; each other command's
/// act asked of the core `build` gives under the request's id `request`.
fn outcome_of(
    cli: Cli,
    env: &Env<'_>,
    build: &dyn Fn() -> Result<Engine, String>,
    request: &str,
    hosted: Option<&Build>,
) -> Outcome {
    if let Command::Host {
        attach:
            Some(HostCommand::Attach {
                cloud,
                code,
                new_key,
            }),
        ..
    } = &cli.command
    {
        // "host attach takes the cloud's address and a code": `--new-key`
        // and `--json` are its only options, so the global `--repository`,
        // which an attach reads nothing by, is a usage error that sends
        // nothing (flume-host-attach-takes-json-and-exits-0-1-or-2).
        if cli.repository.is_some() {
            let error = Cli::command().error(
                clap::error::ErrorKind::ArgumentConflict,
                "the argument '--repository <DIR>' cannot be used with 'flume host attach'",
            );
            return Outcome {
                text: error.render().to_string(),
                usage: true,
                code: u8::try_from(error.exit_code()).unwrap_or(2),
            };
        }
        return printed(&attach_host(cloud, code, *new_key), cli.json);
    }
    if let Command::Host { every, .. } = &cli.command {
        let hosted = read_span(every)
            .and_then(|bound| match bound {
                0 => Err(format!(
                    "--every {every} is no bound: a watch's bound is a positive duration"
                )),
                bound => Ok(bound),
            })
            .and_then(|bound| {
                crate::resident::host(
                    hosted
                        .cloned()
                        .unwrap_or_else(|| std::sync::Arc::new(crate::profiles::core)),
                    crate::profiles::merge_queue_subscription(),
                    bound,
                )
            });
        return match hosted {
            Ok(()) => Outcome {
                text: String::new(),
                usage: false,
                code: 0,
            },
            Err(reason) => Outcome {
                text: format!("refused: {reason}"),
                usage: false,
                code: 1,
            },
        };
    }
    match &cli.command {
        Command::Hook { event } => {
            let mut input = String::new();
            if crate::profiles::hook_reads_input(event) {
                let _ = std::io::Read::read_to_string(&mut std::io::stdin(), &mut input);
            }
            return Outcome {
                text: crate::profiles::hook(event, &input, build),
                usage: false,
                code: 0,
            };
        }
        Command::Ack { ack } => {
            let acked = match ack {
                Ack::Started {
                    session,
                    transcript,
                    source,
                    plugin_version,
                } => {
                    crate::profiles::ack_started(session, transcript, source, plugin_version, build)
                        .and_then(|acked| acked.ok_or_else(|| NOT_CONCLUDED.to_string()))
                }
                Ack::Received { digest, mode } => {
                    crate::profiles::ack_received(digest, mode.as_deref(), build)
                }
            };
            return match acked {
                Ok(text) => Outcome {
                    text,
                    usage: false,
                    code: 0,
                },
                Err(reason) => Outcome {
                    text: format!("refused: {reason}"),
                    usage: false,
                    code: 1,
                },
            };
        }
        Command::Relay { place } => {
            let code = relay::serve(
                place,
                std::io::stdin(),
                std::io::stdout().lock(),
                build,
                cli.repository.as_deref(),
            );
            return Outcome {
                text: String::new(),
                usage: false,
                code,
            };
        }
        Command::Store => {
            let answered = crate::served::store().and_then(|document| {
                if cli.json {
                    return Ok(document);
                }
                serde_json::from_str::<serde_json::Value>(&document)
                    .and_then(|value| serde_json::to_string_pretty(&value))
                    .map_err(|error| format!("flume host's document is not JSON: {error}"))
            });
            return match answered {
                Ok(text) => Outcome {
                    text,
                    usage: false,
                    code: 0,
                },
                Err(reason) => printed(&Answer::refused(reason), cli.json),
            };
        }
        _ => {}
    }
    let answer = act(&cli, env, build, request).unwrap_or_else(Answer::refused);
    printed(&answer, cli.json)
}

/// `flume host attach`: the host attached to an account of the cloud at
/// `cloud` by `code`, each key in the host's credential store and each
/// account's attachment under flume's configuration folder, for the
/// machine's own name; no core is built and no place read.
fn attach_host(cloud: &str, code: &str, new_key: bool) -> Answer {
    use crate::host::attach;
    let accounts = match attach::accounts() {
        Ok(accounts) => accounts,
        Err(reason) => return Answer::refused(reason),
    };
    let store = weir_attach::credential_store();
    attach::attach(
        cloud,
        code,
        new_key,
        &accounts,
        &crate::host::machine_name(),
        &attach::TheCloud,
        store.as_deref().map_err(Clone::clone),
    )
}

/// The core's answer to the command, or the refusal naming what kept it
/// from being asked.
fn act(
    cli: &Cli,
    env: &Env<'_>,
    build: &dyn Fn() -> Result<Engine, String>,
    request: &str,
) -> Result<Answer, String> {
    let given = cli.repository.as_deref();
    let held = |place: &PlaceId| build().is_ok_and(|core| core.held(place).is_some());
    let named = |place: &str| place::place(place, given, &held);
    let ask = |request_of: Request| -> Result<Answer, String> {
        Ok(build()?.ask(&Asked {
            id: request.to_string(),
            request: request_of,
        }))
    };
    let maybe = |place: &Option<String>| place.as_deref().map(named).transpose();
    Ok(match &cli.command {
        Command::Needs { found, to, words } => {
            let identity = from_agent(env, AGENT)?;
            let secret = from_agent(env, SECRET)?;
            let kind = if *found {
                StopKind::FoundWork
            } else {
                StopKind::NeedsAnswer
            };
            ask(Request::Needs {
                identity,
                secret,
                words: words.clone(),
                kind,
                to: to.clone(),
            })?
        }
        Command::Launch(args) => {
            let launch = launch_of(args, env, given)?;
            ask(Request::Launch(Box::new(launch)))?
        }
        Command::Status {
            place,
            line,
            binding,
        } => {
            // flume host chooses between the places the name may name, by
            // its store, so a status reads no store here.
            let (place, or) = match place {
                Some(place) => {
                    let (place, or) = place::candidates(place, given)?;
                    (Some(place.0), or.map(|or| or.0))
                }
                None => (None, None),
            };
            let repositories = if *binding {
                vec![place::repository(given)?]
            } else {
                vec![]
            };
            crate::served::status(&crate::served::Asked {
                place,
                or,
                line: *line,
                repositories,
            })
        }
        Command::List { all } => build()?.list(*all),
        Command::Prompt { place, stage } => {
            let place = named(place)?;
            build()?.prompt(&place, stage)
        }
        Command::Message {
            target,
            words,
            within,
            answers,
        } => {
            let within = within.as_deref().map(read_span).transpose()?;
            let key = key_of(answers)?;
            if flume_core::message::names_an_address(target) {
                let core = build()?;
                let answering = answering(&core, env, key);
                core.message_address(target, words, within, &answering)
            } else {
                let place = named(target)?;
                let answering = answering(&build()?, env, key);
                ask(Request::Message {
                    place,
                    words: words.clone(),
                    bound: within,
                    answering,
                })?
            }
        }
        Command::Answer {
            place,
            region,
            answer,
        } => {
            let place = named(place)?;
            let by = recipient_of(&build()?, env, &None)
                .unwrap_or_else(|_| "a caller that named no recipient".into());
            ask(Request::Answer {
                place,
                region: region.clone(),
                answer: answer.clone(),
                by,
            })?
        }
        Command::Stop(forced) => ask(Request::Stop {
            place: named(&forced.place)?,
            force: forced.force,
        })?,
        Command::Finish(forced) => ask(Request::Finish {
            place: named(&forced.place)?,
            force: forced.force,
        })?,
        Command::Drop(forced) => ask(Request::Drop {
            place: named(&forced.place)?,
            force: forced.force,
        })?,
        Command::Done(forced) => ask(Request::Done {
            place: named(&forced.place)?,
            force: forced.force,
        })?,
        Command::Hibernate(forced) => ask(Request::Hibernate {
            place: named(&forced.place)?,
            force: forced.force,
        })?,
        Command::Resume { place } => ask(Request::Resume {
            place: named(place)?,
        })?,
        Command::Retry {
            place,
            stage,
            submission,
            words,
            force,
            answers,
        } => {
            let place = named(place)?;
            let target = match (stage, submission) {
                (Some(stage), _) => Retry::Stage(stage.clone()),
                (None, true) => Retry::Submission,
                (None, false) => Retry::Current,
            };
            let key = key_of(answers)?;
            let answering = answering(&build()?, env, key);
            ask(Request::Retry {
                place,
                target,
                words: words.clone(),
                force: *force,
                answering,
            })?
        }
        Command::Hold {
            place,
            stage,
            submission: _,
            waiting,
            bound,
            words,
        } => {
            let place = named(place)?;
            let on = match (stage, waiting) {
                (Some(stage), _) => HoldOn::Stage {
                    stage: stage.clone(),
                },
                (None, true) => HoldOn::Waiting,
                (None, false) => HoldOn::Submission,
            };
            let bound = bound.as_deref().map(read_span).transpose()?;
            ask(Request::Hold {
                place,
                on,
                words: words.clone(),
                bound,
            })?
        }
        Command::Tidy { place } => ask(Request::Tidy {
            place: maybe(place)?,
        })?,
        Command::Settle {
            place: Some(given_place),
            every: Some(_),
            ..
        } => {
            return Err(format!(
                "--every settles the places where something is pending as a caller's watch over the host, and takes no place: {given_place} was named"
            ));
        }
        Command::Settle {
            every: Some(every), ..
        } => {
            let bound = read_span(every)?;
            if bound == 0 {
                return Err(format!(
                    "--every {every} is no bound: a watch's bound is a positive duration"
                ));
            }
            build()?.settle_every(bound)
        }
        Command::Settle {
            place, on_quiet, ..
        } => {
            let place = maybe(place)?;
            let core = build()?;
            match (&place, *on_quiet) {
                (Some(place), true) => {
                    until_quiet(&core, place, crate::served::ON_QUIET_WITHIN);
                    core.settle_on_quiet(place)
                }
                _ => core.settle(place.as_ref()),
            }
        }
        Command::Priority { place, priority } => ask(Request::Priority {
            place: named(place)?,
            priority: *priority,
        })?,
        Command::Wait {
            place,
            stage,
            submission: _,
            recipient,
            timeout,
            confirm,
        } => {
            let place = named(place)?;
            let of = match stage {
                Some(stage) => WaitFor::Stage(stage.clone()),
                None => WaitFor::Submission,
            };
            let timeout = timeout.as_deref().map(read_span).transpose()?;
            let core = build()?;
            let recipient = recipient_of(&core, env, recipient)?;
            core.wait(&place, &of, &recipient, timeout, *confirm)
        }
        Command::Inbox {
            place,
            recipient,
            confirm,
        } => {
            let place = maybe(place)?;
            let core = build()?;
            let recipient = recipient_of(&core, env, recipient)?;
            core.inbox(&recipient, place.as_ref(), *confirm)
        }
        Command::Confirm { keys, recipient } => {
            let core = build()?;
            let recipient = recipient_of(&core, env, recipient)?;
            core.confirm(&recipient, keys)
        }
        Command::Wake { address } => build()?.wake(address),
        Command::Kinds {
            kinds:
                KindsCommand::Lock {
                    host,
                    remove,
                    hash,
                    kinds,
                },
        } => {
            let of = if *host {
                LockOf::Host
            } else {
                LockOf::WorkingCopy {
                    dir: place::working_copy(given)?,
                }
            };
            // Held until the lock is written, so two writers on the host
            // never lose each other's entry (74, 155; design 6).
            let _writing = crate::host::writing_kinds_lock()?;
            build()?.lock_kinds(&KindsLock {
                of,
                kinds: kinds.clone(),
                remove: *remove,
                hash: hash.clone(),
            })
        }
        Command::Open { session } => build()?.open_session(session.as_deref()),
        Command::Hook { .. }
        | Command::Ack { .. }
        | Command::Mcp
        | Command::Store
        | Command::Relay { .. }
        | Command::Host { .. } => {
            unreachable!("answered before the core's acts")
        }
    })
}

/// The recipient named, else the one the core reads for a command that
/// names none: `$FLUME_RECIPIENT`, the address of the role's run
/// `$FLUME_PLACE` names, the address the standing agent the command runs
/// in holds, or the terminal's session; the core's refusal, where the
/// agent stands for several addresses, is the command's (7, 132;
/// core.28).
fn recipient_of(core: &Engine, env: &Env<'_>, named: &Option<String>) -> Result<String, String> {
    if let Some(named) = named {
        return Ok(named.clone());
    }
    let here = env(PLACE)
        .filter(|place| !place.is_empty())
        .map(PlaceId::new);
    core.recipient(here.as_ref())?.ok_or_else(|| {
        format!("no recipient is named: name one with --recipient or ${}, or run in a terminal's session, a role's run or a standing agent's pane", crate::host::RECIPIENT)
    })
}

/// What a retry's or a message's answer names beside its words: the key of
/// the stop-short it answers, where `--answers` gives one, and who gives
/// it, the recipient the command acts as where it names none, recorded on
/// the stop-short it answers; none where no recipient is read or the
/// reading is refused, so a retry or a message is never refused for its
/// giver (42, 49, 132).
fn answering(core: &Engine, env: &Env<'_>, key: Option<EndKey>) -> Answering {
    Answering {
        key,
        by: recipient_of(core, env, &None).ok(),
    }
}

/// The key `--answers` gives, read from its token alone, refused naming
/// the forms a key takes before the core is asked anything (42, 49).
fn key_of(answers: &Option<String>) -> Result<Option<EndKey>, String> {
    answers.as_deref().map(str::parse::<EndKey>).transpose()
}

/// What an agent's environment gives in `name`, or the refusal saying the
/// command runs only in an agent flume started (41).
fn from_agent(env: &Env<'_>, name: &str) -> Result<String, String> {
    env(name).filter(|value| !value.is_empty()).ok_or_else(|| {
        format!("flume needs runs only in an agent flume started, and {name} is not set")
    })
}

/// The launch the words give, in the repository the command runs in.
fn launch_of(args: &LaunchArgs, env: &Env<'_>, given: Option<&Path>) -> Result<Launch, String> {
    let repository = place::repository(given)?;
    let base = match &args.base {
        Some(base) => base.clone(),
        None => place::default_base(&repository)?,
    };
    let brief = match (&args.brief, &args.brief_file) {
        (Some(brief), _) => Some(brief.clone()),
        (None, Some(file)) => Some(
            std::fs::read_to_string(in_caller(file)?)
                .map_err(|error| format!("the brief {}: {error}", file.display()))?,
        ),
        (None, None) => None,
    };
    let declaration = args
        .kinds
        .as_ref()
        .map(|file| in_caller(file).map(|file| file.to_string_lossy().into_owned()))
        .transpose()?;
    let mut every_stage = Default::default();
    let mut settings = BTreeMap::new();
    let working = crate::host::caller_folder()
        .map_err(|error| format!("the working directory could not be read: {error}"))?;
    for given in &args.agent {
        launch::agent(given, &working, &mut every_stage, &mut settings)?;
    }
    let mut hold = vec![];
    let mut hold_words = BTreeMap::new();
    for given in &args.hold {
        let (stage, words) = launch::hold(given)?;
        if let Some(words) = words {
            hold_words.insert(stage.clone(), words);
        }
        hold.push(stage);
    }
    Ok(Launch {
        repository,
        kind: args.kind.clone(),
        name: args.name.clone(),
        base,
        brief,
        declaration,
        settings,
        every_stage,
        hold,
        hold_submission: args.hold_submission,
        mark: args.mark.clone(),
        hold_words,
        priority: args.priority.unwrap_or(0),
        recipients: args.recipient.clone(),
        stall_after: args.stall_after.as_deref().map(read_span).transpose()?,
        stream: args.stream.clone(),
        intent: args.intent.clone(),
        from_place: env(PLACE)
            .filter(|place| !place.is_empty())
            .map(PlaceId::new),
    })
}

/// `path` from the folder the caller runs in, where it is relative.
fn in_caller(path: &Path) -> Result<PathBuf, String> {
    if path.is_absolute() {
        return Ok(path.to_path_buf());
    }
    crate::host::caller_folder()
        .map(|folder| folder.join(path))
        .map_err(|error| format!("the working directory could not be read: {error}"))
}

/// Reads the place's current agent, as status gives it, until it is
/// quiet or `within` has passed: neither working nor asking, nor waiting
/// on own work (121). A place with no agent is read once.
fn until_quiet(core: &Engine, place: &PlaceId, within: Duration) {
    let began = Instant::now();
    while !quiet(core, place) && began.elapsed() < within {
        std::thread::sleep(Duration::from_secs(1));
    }
}

/// Whether the place's current agent, as status gives it, is quiet:
/// neither working nor asking, nor waiting on own work; a place with no
/// agent, or one status does not give, is quiet (121).
pub fn quiet(core: &Engine, place: &PlaceId) -> bool {
    match core.status(Some(place)) {
        Answer::Status { places, .. } => places
            .first()
            .and_then(|status| status.agent.as_ref())
            .is_none_or(|agent| {
                matches!(agent.state, AgentState::Waiting | AgentState::Stopped)
                    && agent.asking == Reading::No
                    && agent.own_work == Reading::No
            }),
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The outcome of `words` in the environment `env` as flume's binary
    /// gives it: `flume host` run in this process, and every other
    /// command's act run as flume host runs the act the command sends it,
    /// over the core `build` gives.
    fn run<I, T>(words: I, env: &Env<'_>, build: &dyn Fn() -> Result<Engine, String>) -> Outcome
    where
        I: IntoIterator<Item = T>,
        T: Into<OsString> + Clone,
    {
        let cli = match parsed(words) {
            Ok(cli) => cli,
            Err(outcome) => return outcome,
        };
        if let Command::Host { .. } = &cli.command {
            return outcome_of(cli, env, build, &request_id(), None);
        }
        match acting_of(&cli, env, a_hook(&cli.command)) {
            Ok(acting) => answered(&act_sent(&acting, build), cli.json),
            Err(unanswered) => printed(&Answer::refused(unanswered.words()), cli.json),
        }
    }

    #[test]
    fn words_that_are_no_command_are_for_the_error_stream() {
        let outcome = run(["flume", "launch"], &|_| None, &|| Err("not built".into()));
        assert!(outcome.usage);
        assert_eq!(outcome.code, 2);
    }

    #[test]
    fn a_watch_beside_a_place_or_with_no_bound_builds_nothing() {
        // 208: refused before the core is built, so nothing is settled
        // and no watch is recorded.
        for words in [
            ["flume", "settle", "fix--one", "--every", "2m"].as_slice(),
            ["flume", "settle", "--every", "0"].as_slice(),
            ["flume", "settle", "--every", "soon"].as_slice(),
        ] {
            let outcome = run(words.iter().copied(), &|_| None, &|| {
                panic!("the core is built")
            });
            assert_eq!(outcome.code, 1, "{words:?}: {}", outcome.text);
            assert!(!outcome.usage, "{words:?}");
            assert!(outcome.text.starts_with("refused: "), "{}", outcome.text);
        }
    }

    #[test]
    fn a_resident_with_no_bound_runs_nothing() {
        // Record 0082: refused before the resident takes its lock or
        // builds the core.
        for words in [
            ["flume", "host", "--every", "0"].as_slice(),
            ["flume", "host", "--every", "soon"].as_slice(),
        ] {
            let outcome = run(words.iter().copied(), &|_| None, &|| {
                panic!("the core is built")
            });
            assert_eq!(outcome.code, 1, "{words:?}: {}", outcome.text);
            assert!(!outcome.usage, "{words:?}");
            assert!(outcome.text.starts_with("refused: "), "{}", outcome.text);
        }
    }

    #[test]
    fn host_help_cites_nothing() {
        // The help is output for any host's operator: no clause's or
        // record's number, and no claim's name.
        use clap::CommandFactory;
        let mut cli = Cli::command();
        let host = cli.find_subcommand_mut("host").expect("flume host");
        let mut helps = vec![host.render_long_help().to_string()];
        let attach = host
            .find_subcommand_mut("attach")
            .expect("flume host attach");
        helps.push(attach.render_long_help().to_string());
        for help in helps {
            for (at, _) in help.match_indices('(') {
                let next = help[at + 1..].chars().next();
                assert!(
                    !next.is_some_and(|next| next.is_ascii_digit()),
                    "a number at {at}: {help}"
                );
            }
            assert!(!help.contains("record"), "{help}");
            for word in help.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')) {
                assert!(
                    word.trim_start_matches('-').matches('-').count() < 3,
                    "a claim's name {word}: {help}"
                );
            }
        }
    }

    #[test]
    fn host_attach_with_no_code() {
        // "host attach takes the cloud's address and a code": a usage
        // error, before any check or call.
        let outcome = run(
            ["flume", "host", "attach", "--cloud", "http://127.0.0.1:9"],
            &|_| None,
            &|| panic!("the core is built"),
        );
        assert_eq!(outcome.code, 2, "{}", outcome.text);
        assert!(outcome.usage, "{}", outcome.text);
    }

    #[test]
    fn host_attach_with_every() {
        // A watch's bound given to the attach is a usage error, on either
        // side of the subcommand.
        for words in [
            [
                "flume",
                "host",
                "attach",
                "--every",
                "5s",
                "--cloud",
                "http://127.0.0.1:9",
                "ac-1",
            ]
            .as_slice(),
            [
                "flume",
                "host",
                "--every",
                "5s",
                "attach",
                "--cloud",
                "http://127.0.0.1:9",
                "ac-1",
            ]
            .as_slice(),
        ] {
            let outcome = run(words.iter().copied(), &|_| None, &|| {
                panic!("the core is built")
            });
            assert_eq!(outcome.code, 2, "{words:?}: {}", outcome.text);
            assert!(outcome.usage, "{words:?}: {}", outcome.text);
        }
    }

    #[test]
    fn host_attach_with_a_repository() {
        // `--new-key` and `--json` are the attach's only options: the
        // global `--repository`, on either side of the subcommand, is a
        // usage error, before the address is checked or the cloud called.
        for words in [
            [
                "flume",
                "--repository",
                "/nonexistent",
                "host",
                "attach",
                "--cloud",
                "not-an-origin",
                "ac-1",
                "--json",
            ]
            .as_slice(),
            [
                "flume",
                "host",
                "attach",
                "--repository",
                "/nonexistent",
                "--cloud",
                "http://127.0.0.1:9",
                "ac-1",
            ]
            .as_slice(),
        ] {
            let outcome = run(words.iter().copied(), &|_| None, &|| {
                panic!("the core is built")
            });
            assert_eq!(outcome.code, 2, "{words:?}: {}", outcome.text);
            assert!(outcome.usage, "{words:?}: {}", outcome.text);
            assert!(outcome.text.contains("--repository"), "{}", outcome.text);
        }
    }

    #[test]
    fn needs_outside_an_agent_builds_nothing() {
        // 41, C.4: with no FLUME_AGENT, or FLUME_AGENT and no FLUME_SECRET,
        // needs is refused naming the variable, and nothing is asked of
        // the core.
        for (env, named) in [(None, AGENT), (Some("flume:x:fix--one:code:1"), SECRET)] {
            let outcome = run(
                ["flume", "needs", "--found", "more work", "--json"],
                &|name| (name == AGENT).then(|| env.map(str::to_string)).flatten(),
                &|| panic!("the core is built"),
            );
            assert_eq!(outcome.code, 1, "{}", outcome.text);
            assert!(outcome.text.contains(named), "{}", outcome.text);
        }
    }
}
