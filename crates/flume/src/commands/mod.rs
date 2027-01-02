//! flume's commands. Each asks the core one act, and prints its answer for
//! a person or as its JSON with `--json`, exiting 1 on a refusal. A command
//! that acts on a place, a launch, a message or the host's own records, or
//! that reads them, asks flume host, which runs the same command code over
//! its own engine ([`asked`], each-command-of-flume-asks-flume-host). A
//! hook and an ack leave what they say in the place's own folder
//! ([`crate::messages`]) and build no core. No command computes a
//! stage's end, a status, a submission or a tidy of its own
//! (each-surface-answers-from-one-core-in-one-form-that-only-gains-fields),
//! and none names a tool (code-outside-a-profile-names-no-tool).

mod amend;
pub mod asked;
pub mod launch;
pub mod mcp;
pub mod place;
pub(crate) mod print;
pub mod relay;

use crate::git::ChildCall;
use asked::{Caller, CommandAsk};
use clap::{Args, CommandFactory, Parser, Subcommand};
use flume_core::amendments::AmendmentAnswer;
use flume_core::{Answer, Answering, Engine, KindsLock, LockOf, MergeAsk, Retry, WaitFor};
use flume_seams::limits::Address;
use flume_seams::{
    read_span, AgentState, EndKey, Identity, Launch, PlaceId, Reading, Revision, Secret, StopKind,
};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};
use weir_bounded::Halt;

/// The priorities that flume's store holds: whole numbers up to 2^53 - 1,
/// above and below zero.
const PRIORITIES: std::ops::RangeInclusive<i64> = -9_007_199_254_740_991..=9_007_199_254_740_991;

/// The numbers that a request to merge can have: from 1, as large as flume's
/// store holds.
const REQUESTS: std::ops::RangeInclusive<i64> = 1..=9_007_199_254_740_991;

/// The commit that `text` names by its full id: 40 hexadecimal digits, or 64
/// of a repository of SHA-256.
fn full_commit(text: &str) -> Result<Revision, String> {
    let full = matches!(text.len(), 40 | 64) && text.bytes().all(|byte| byte.is_ascii_hexdigit());
    match full {
        true => Ok(Revision::new(text.to_ascii_lowercase())),
        false => Err("a commit's full id is 40 hexadecimal digits, or 64".into()),
    }
}

/// The variable an agent flume started is named in
/// (each-agent-carries-an-identity-that-no-other-live-agent-carries).
pub const AGENT: &str = "FLUME_AGENT";

/// The variable an agent's start's secret is in
/// (an-agent-stops-short-only-through-flume-with-its-starts-secret).
pub const SECRET: &str = "FLUME_SECRET";

/// The variable an agent flume started names its place in, by which a
/// command run in a role's run finds the role it serves
/// (a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares).
pub const PLACE: &str = "FLUME_PLACE";

#[derive(Debug, Parser)]
#[command(
    name = "flume",
    version = crate::version::LINE,
    about = "One launch carried into one worktree of its own and worked through its kind's stages."
)]
struct Cli {
    /// Print the answer as its JSON.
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
#[derive(Debug, Subcommand)]
enum HostCommand {
    /// Attach this host to an account of a cloud by the attach code that
    /// its page shows, and exit.
    ///
    /// The host and the code are checked first, so that a refusal spends
    /// no code. The code names the account it attaches the host to. An
    /// account that the host is attached to is sent the key kept for it,
    /// wherever its cloud has moved since, so the host stays the same host,
    /// and its `host.toml` is written with the address given. An account
    /// that the host is not attached to is sent a key of its own, kept once
    /// the cloud takes it, so the host stays attached to each account. A
    /// key the cloud refuses stays kept; `--new-key` replaces the account's
    /// key. Once the cloud attaches the host, that account's `host.toml` is
    /// written under `accounts/<account>/` beside flume's configuration,
    /// the one file the attach writes, and nothing is started.
    Attach {
        /// The cloud's address, as its page shows it.
        #[arg(long, value_name = "ADDRESS")]
        cloud: String,
        /// The attach code the cloud's page shows, which names its account.
        /// It lapses in minutes, and one attach spends it.
        code: String,
        /// Send a new key in place of the one kept for the code's account.
        /// Once the cloud takes it, the account holds a new host, and the
        /// key is kept in place of the earlier one.
        #[arg(long)]
        new_key: bool,
        /// The name this computer goes by, for the cloud and in what flume
        /// writes, in place of the operating system's. Two users of one
        /// computer are two computers, and each needs a name of its own. The
        /// first attach gives the name, and the computer keeps it.
        #[arg(long, value_name = "NAME")]
        name: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Make one place and start or queue its first stage.
    Launch(Box<LaunchArgs>),
    /// Every fact of a place, or of every place, and of the host.
    Status {
        /// A location, or `<kind>--<name>` in the repository.
        place: Option<String>,
        /// Each place's one line alone, reading only what a line holds.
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
    /// place's every fact. Needs no repository and settles nothing.
    List {
        /// Every place, those that landed or were dropped among them.
        #[arg(long)]
        all: bool,
    },
    /// The folder of the host's clone of the repository at the address
    /// `<owner>/<name>`, and when that clone was last fetched, read from
    /// the clone and the fetcher's record, with each remote's copy as
    /// status gives it. It fetches nothing. A repository the host keeps no
    /// clone of is answered with no folder, exiting 0. Needs no repository.
    Clone {
        /// The repository's address, `<owner>/<name>`.
        // Its id is not `repository`, which the global `--repository`
        // holds in every subcommand.
        #[arg(id = "address", value_name = "REPOSITORY")]
        repository: String,
    },
    /// The exact prompt a stage would be sent at its next start, and the
    /// standing prompt its agent would start with, apart from it. With
    /// `--start`, what the agent of an earlier start was given, as it was
    /// sent: both prompts, and each message that it got later.
    ///
    /// It is what Flume gave the agent, and no more: the agent program's own
    /// instructions and tools aren't in it. Each secret that is found in what
    /// an agent was given is shown as `<secret>`.
    Prompt {
        place: String,
        stage: String,
        /// The start of the stage by its number, from 1. Its sources are not
        /// asked again, so its texts stand as the agent got them.
        #[arg(long, value_name = "N", value_parser = clap::value_parser!(u32).range(1..))]
        start: Option<u32>,
    },
    /// The intent that a place serves: its name, its words as the place
    /// keeps them, and the claims accepted under it now. An agent that is
    /// unsure what its work is for runs it with no place. It changes
    /// nothing.
    Intent {
        /// The place; the one that `$FLUME_PLACE` names where none is
        /// given.
        place: Option<String>,
    },
    /// Message a place's agent or a role's address, `<stream>/<role>`: the
    /// words wait at the agent's address, whatever the agent does, a notice
    /// of one line tells it that something waits, and it reads them whole by
    /// `flume inbox` and confirms them by `flume confirm`. `flume status`
    /// gives each message with whether it waits, was noticed or is
    /// confirmed.
    #[command(alias = "tell")]
    Message {
        /// A role's address, `<stream>/<role>`; else a place, by its
        /// location or `<kind>--<name>` in the repository.
        target: String,
        words: String,
        /// The key of the stop-short the words answer, as the inbox and
        /// status give it, its agent kept open for its answer: taken only
        /// while the place waits on that stop-short and only once, and
        /// otherwise refused naming the answer it took or the move the
        /// place waits on now.
        #[arg(long, value_name = "KEY")]
        answers: Option<String>,
    },
    /// Answer the decision standing at a region of a statechart place:
    /// the answer is taken only while that decision stands and no answer
    /// given it is waiting to be applied, and the place's next settle
    /// applies it once; refused naming the region where no decision stands
    /// there, or naming the answer taken, who gave it and when. The answer
    /// is a retry of the entry the decision offers: each agent of the place
    /// is ended first, once quiet, as `flume stop` ends one, and the answer
    /// is refused, naming one that is not quiet, until `flume stop --force`
    /// ends it.
    Answer {
        place: String,
        /// The region whose state carries the decision, by its path, as
        /// status gives it.
        region: String,
        /// The answer, one the decision takes.
        answer: String,
    },
    /// End the place's agent and nothing else.
    Stop(Forced),
    /// End a conversation, or a stage that stopped short on a question and
    /// owes nothing more; either then counts as delivered. A stage whose
    /// deliverable does not exist is refused without `--owes-nothing`. Where
    /// the manual last stage of a kind that lands delivered, submit the
    /// place. Where a statechart's manual stage with another after it
    /// delivered, start the next stage.
    Finish {
        #[command(flatten)]
        forced: Forced,
        /// Say that this stage owes nothing: where its deliverable does not
        /// exist, it ends with none made, never as delivered, its end
        /// naming who said so, and the place goes on from the head as it
        /// stands. A file that git tracks with an uncommitted change still
        /// refuses the finish.
        #[arg(long)]
        owes_nothing: bool,
        /// Close the elaboration that the place runs, and say whether the
        /// stages after its talk run: `run`, or `skip` to end the place at
        /// once. Together with `--boom-entry`.
        #[arg(
            long,
            value_enum,
            value_name = "run|skip",
            conflicts_with = "owes_nothing"
        )]
        later_stages: Option<LaterStages>,
        /// The newest entry of Boom's log as the elaboration closed, or 0.
        /// Together with `--later-stages`.
        #[arg(long, value_name = "NUMBER", conflicts_with = "owes_nothing")]
        boom_entry: Option<u32>,
        /// Who closed the elaboration.
        #[arg(long, value_name = "NAME")]
        by: Option<String>,
    },
    /// Give up the place's work.
    Drop(Forced),
    /// Declare complete the work of a place whose kind does not land.
    Done(Forced),
    /// Hibernate the place's current stage, whose kind hibernates it: its
    /// agent ended once quiet, or working with `--force`, and its session
    /// kept, its room and its account freed.
    Hibernate(Forced),
    /// Resume the place's hibernating stage in its own session, with
    /// flume's words that it resumes; a message or its answer resumes it
    /// with theirs.
    Resume { place: String },
    /// The base place takes its base in through the merge queue, which
    /// merges the base into its branch with the base place's checks and no
    /// agent; only a conflict or a failure launches its fix. Refused for a
    /// place that is no base place, while its submission is open or its
    /// fix is live, and once its work is over; asked while a take is open,
    /// it answers that take.
    Take { place: String },
    /// Start a stage again, or submit the place again. A place runs the
    /// agents of one stage entry at a time: a retry ends each agent of the
    /// place first, as `flume stop` ends one, and one naming a session of
    /// an entry that is over is refused, naming the retry of the entry that
    /// works.
    Retry {
        place: String,
        /// The stage to start again, as `--stage` names it.
        #[arg(value_name = "STAGE", conflicts_with_all = ["stage", "submission"])]
        named: Option<String>,
        /// The stage to start again; the current one where none is named.
        #[arg(long, conflicts_with = "submission")]
        stage: Option<String>,
        /// Submit the place's head again.
        #[arg(long)]
        submission: bool,
        /// Words for the stage's agent, after the question it stopped on.
        #[arg(long)]
        words: Option<String>,
        /// End an agent of the place that is not quiet; never one whose
        /// stage started or began under it, which `flume stop` ends first.
        #[arg(long)]
        force: bool,
        /// The key of the stop-short the words answer, as the inbox and
        /// status give it: taken only while the place waits on that
        /// stop-short and only once, with words and naming its stage, and
        /// otherwise refused, before any agent is ended, naming the answer
        /// it took or the move the place waits on now. Or the question that
        /// the retry answers, by its key or its id in flume's store, a lost
        /// stage's among them, which needs no words: taken only while that
        /// question takes a retry, so a second retry that names it starts
        /// nothing.
        #[arg(long, value_name = "KEY")]
        answers: Option<String>,
        /// Ask back on the question that the stage's agent stopped short
        /// with, in place of an answer: `--words` says what. The question
        /// ends with no answer, and the agent goes on in its session, told
        /// that nothing is answered and how it asks the same questions again
        /// with a reply. What it made before still counts. Refused where no
        /// agent asked anything, as where flume ended the stage itself.
        #[arg(
            long,
            requires = "words",
            conflicts_with_all = ["submission", "force", "answers"]
        )]
        ask_back: bool,
        /// What you had picked in the set before you asked back, as the JSON
        /// of its answers (`flume answered --help` gives the form). It is
        /// kept beside what you asked, and is no answer.
        #[arg(long, value_name = "JSON", requires = "ask_back")]
        picked: Option<String>,
    },
    /// Remove what is over.
    Tidy { place: Option<String> },
    /// Move a place, or every place, on; with `--every`, the places where
    /// something is pending, as a caller's watch over the host.
    Settle {
        place: Option<String>,
        /// Read the place's agent until it is quiet, for up to 60 seconds,
        /// first, as its own quiet starts the settle: a conversation whose
        /// kind hibernates it has its quiet started again, since a turn
        /// ended.
        #[arg(long)]
        on_quiet: bool,
        /// Settle the places where something is pending as a watch over
        /// the host whose settles come within this bound, as `<n>`, `<n>s`,
        /// `<n>m` or `<n>h`: flume runs unattended while that settle runs
        /// and until twice the bound after it ended.
        #[arg(long)]
        every: Option<String>,
    },
    /// The host's resident, run by the host's service manager: keep watch
    /// over the host until stopped, settling the places where something
    /// is pending at once, at each change its subscription to the merge
    /// queue's resident hears, and every `--every` where it heard none.
    /// It holds a socket to the cloud of each account the host is attached
    /// to, which carries the host's capacity; a host attached to no
    /// account opens none. `flume host attach` attaches the host to a
    /// cloud instead.
    // The help cites nothing; the attach and the socket are
    // a-host-has-no-runner's, the socket
    // flume-host-holds-a-socket-for-each-attached-account-and-sends-each-change-of-its-capacity-once's.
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
    /// to the role `--to` names alone. A question whose answers can be
    /// picked, or that has more than one part, is asked with `--set`.
    #[command(after_long_help = SET_HELP)]
    Needs {
        /// The stage found work a stage before its own must do again.
        #[arg(long, conflicts_with = "set")]
        found: bool,
        /// The question as a set of parts, in place of the words: a file
        /// that holds its JSON, or `-` for standard input. Whoever answers
        /// picks an option, sets a number or writes their own words. A set
        /// that nobody could answer is refused, naming what to mend.
        #[arg(long, value_name = "FILE")]
        set: Option<PathBuf>,
        /// The role the words are for, one the stage's prompt lists: a
        /// role alone, `<role>`, is the place's own stream's, and an
        /// address, `<stream>/<role>`, any stream's. The end goes to that
        /// role alone, in place of the place's recipients; a name the
        /// prompt did not list is refused, naming those it did.
        #[arg(long, value_name = "ROLE OR ADDRESS")]
        to: Option<String>,
        #[arg(required_unless_present = "set", conflicts_with = "set")]
        words: Option<String>,
    },
    /// From an agent flume started, whose question is open: record what a
    /// person typed in its terminal as the answer. flume reads the words of
    /// each prompt named from the session itself, and the stage goes on. An
    /// accept, a send back, a drop, a plan's yes and a start are never
    /// taken here: each takes the person's own signature, on the page of the
    /// work.
    #[command(after_long_help = ANSWERS_HELP)]
    Answered {
        /// The question's key, as it came with the prompt.
        question: String,
        /// The key of a prompt that the answer is taken from, as it came
        /// with the prompt; named once for each.
        #[arg(long = "prompt", value_name = "KEY", required = true)]
        prompts: Vec<String>,
        /// For a question asked with `--set`: a file that holds the JSON of
        /// the answers, or `-` for standard input. Words given for a part
        /// must stand in the prompts named, as the person typed them.
        #[arg(long, value_name = "FILE")]
        answers: Option<PathBuf>,
    },
    /// Give a place's work an amendment: a claim that rests under its unit
    /// got a newer version, and the unit's words changed with it. The agent
    /// that works gets it as a message, and each agent that starts later in
    /// its prompt; the place is submitted only once an agent has it. With
    /// `--json` it prints the published answer alone. Exits 0 where the
    /// amendment is kept, and 1 otherwise.
    Amend(Box<amend::AmendArgs>),
    /// Set the place's priority.
    Priority {
        place: String,
        #[arg(allow_negative_numbers = true, value_parser = clap::value_parser!(i64).range(PRIORITIES))]
        priority: i64,
    },
    /// From an agent program's hook: what the hook for `event` does with
    /// the input on standard input, in an agent flume started; nothing
    /// elsewhere. `status-line` reads no input and prints the place's
    /// line, and `usage` keeps the usage windows on its input as its
    /// account's reading. It always exits 0.
    Hook {
        /// One of the plugin's hooks; any other does nothing.
        event: String,
    },
    /// From an agent flume started: it started, or it received a prompt.
    Ack {
        #[command(subcommand)]
        ack: Ack,
    },
    /// Wait on a place's stage or submission as a recipient: an end
    /// pending for it is answered and handed to it, one it confirmed is
    /// read, and otherwise the host's state is followed until one comes.
    /// A hand-over delivers nothing until its recipient confirms it, and a
    /// confirm delivers each delivery up to the key's: with
    /// `--confirm` the end is confirmed as it is answered, unless a
    /// delivery owed to the recipient before it was not given, and
    /// otherwise it stays pending until `flume confirm` names its key or a
    /// later one's. Exits 0 for a stage delivered or finished, a
    /// submission landed or a place that ended with nothing left to
    /// submit, 2 for any other end, 3 for still waiting at the timeout.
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
        /// delivered and pending no more, unless a delivery owed to the
        /// recipient before it was not given.
        #[arg(long)]
        confirm: bool,
    },
    /// Collect every end pending for a recipient, of every place on the
    /// host, and every message pending at it, each handed to it; an inbox
    /// naming a place collects that place's ends alone. A
    /// hand-over delivers nothing until its recipient confirms it: an end
    /// the inbox gives stays owed until its recipient confirms it or a
    /// later delivery, as a message does, and is given again by the next
    /// inbox, until `--confirm` confirms on receipt the deliveries it gave
    /// from the recipient's position or `flume confirm` names its
    /// delivery's key or a later one's. `--after` reads past a reader's
    /// own position in a drive's store, recording nothing, for a reader
    /// that keeps its own.
    Inbox {
        /// The place whose ends alone are collected, named as `flume
        /// status` names one: a location, or `<kind>--<name>` in the
        /// repository, or, once it was tidied, those kept for it, each as
        /// `<place>@<at>`, which names that one alone; every place on the
        /// host where none is named.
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
        /// Read past a reader's own position in a drive's store: every
        /// delivery of that store naming the recipient whose number lies
        /// past this one, each with its number, and the number of the
        /// store's last event read, for the reader to save with the drive
        /// as its position, recording nothing. For a reader that keeps its
        /// own position; refused beside a place or `--confirm`.
        #[arg(long, value_name = "NUMBER")]
        after: Option<u64>,
        /// The drive whose store `--after` reads; it may be left out on a
        /// host that serves one drive, and is refused naming each drive
        /// where the host serves more.
        #[arg(long, value_name = "DRIVE", requires = "after")]
        drive: Option<String>,
    },
    /// Read each launch and end past a reader's own position in a drive's
    /// store: every place's launch and end, of every host, whose number in
    /// the store's order lies past `--after`, in that order, each with its
    /// number, its place and its facts, and the number of the last one
    /// read, for the reader to save with the drive as its position. It
    /// records nothing. For a reader that keeps its own position.
    Launches {
        /// The reader's position: the number of the last event it read in
        /// the drive's store, 0 for its first read.
        #[arg(long, value_name = "NUMBER")]
        after: u64,
        /// The drive whose store is read; it may be left out on a host that
        /// serves one drive, and is refused naming each drive where the host
        /// serves more.
        #[arg(long, value_name = "DRIVE")]
        drive: Option<String>,
    },
    /// Ask for the merge of a base place's branch, or take the ask back, by
    /// the place's launch and a number of the caller's own. The same number
    /// asked again is the same request, so asking twice merges once; a new
    /// try takes the next number. flume submits the branch to its merge
    /// queue only while it stands at `--head` and no place on it is still
    /// working. It answers with the request and each status it has: queued,
    /// merged, blocked, head-changed, rejected, failed or canceled. It exits
    /// 0 once the drive's store holds the ask, whatever the status, and 1
    /// where the store did not take it.
    Merge {
        /// The id of the base place's launch, as its caller gave it.
        #[arg(value_name = "LAUNCH")]
        launch: String,
        /// The request's number, from 1, which the caller counts for the
        /// launch.
        #[arg(long, value_name = "NUMBER", value_parser = clap::value_parser!(i64).range(REQUESTS))]
        number: i64,
        /// The commit that the caller judged, by its full id: the branch is
        /// merged only while it stands there.
        #[arg(
            long,
            value_name = "COMMIT",
            required_unless_present = "cancel",
            conflicts_with = "cancel",
            value_parser = full_commit
        )]
        head: Option<Revision>,
        /// Take the request back: its submission is withdrawn from the merge
        /// queue where it has not landed.
        #[arg(long)]
        cancel: bool,
        /// The drive whose store holds the request; it may be left out on a
        /// host that serves one drive, and is refused naming each drive
        /// where the host serves more.
        #[arg(long, value_name = "DRIVE")]
        drive: Option<String>,
    },
    /// Confirm, as a recipient, each delivery key given: a notice, a wait,
    /// the inbox and a session's start hand an end or a message over, and
    /// a hand-over delivers nothing until its recipient confirms it by its
    /// key, which `flume inbox`, `flume wait`, `flume status` and the
    /// notice give as its delivery's, a message's beginning `message/`.
    /// A confirm delivers each delivery up to the key's, moving
    /// the recipient's position to it. A key at or before the position
    /// writes nothing and says where the position stands; a key no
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
    /// saying why.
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
    /// repository; each asking opens a window of its own.
    Open {
        /// A session's name: a stream's own, the one the stream's
        /// `session` names, else the stream's name, or one a stream names
        /// for a kind or a stage; the default stream's own where none is
        /// named.
        session: Option<String>,
    },
    /// Asks the host's `flume host` to read flume's store: the store's id
    /// and each place it holds, by its id in the store, which status gives
    /// each place as `store_id`. flume host brings the store into line
    /// before it reads it; this command builds no core and opens no store,
    /// and is refused where no flume host answers
    /// (reads-go-through-the-resident).
    Store,
    /// flume's status over MCP on standard input and output, one tool,
    /// `status`, settling nothing.
    Mcp,
    /// Relay the place's live agent's terminal for a program that carries
    /// a person's screen and keys, in JSON lines both ways.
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
    /// alt+ and shift+ in that order. {"given": {"stage": "<stage>",
    /// "start": <n>}} asks for what a start of the place was given, and is
    /// answered by one such line. {"size": {"columns": <n>, "rows":
    /// <n>}}, from 20 to 500 and from 5 to 300, asks the terminal to take
    /// that size, which it does only where nobody has it open at this
    /// computer; the next screen says the size that holds. An empty line
    /// is passed over. It
    /// ends when its input closes, or its output is no longer read, or
    /// once the agent's terminal goes; a place with no live agent, and a
    /// terminal that offers no relay, are refused. It settles, writes and
    /// keeps nothing.
    Relay {
        /// A location, or `<kind>--<name>` in the repository.
        place: String,
    },
    /// A repository's kinds checked, and the kinds a lock records, by which
    /// a kind from outside flume and the repository runs.
    Kinds {
        #[command(subcommand)]
        kinds: KindsCommand,
    },
}

/// Whether the stages after the talk of a closed elaboration run.
#[derive(clap::ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
enum LaterStages {
    Run,
    Skip,
}

#[derive(Debug, Subcommand)]
enum KindsCommand {
    /// Read the kinds of the working copy the command runs in, or of
    /// `--repository`'s, from its files as they stand, and say each fault
    /// for which a launch would refuse to read them: a key or a tool that
    /// flume does not know, with the closest one, among them.
    ///
    /// It reads `.config/flume.toml` with its `[agents]`, and each package
    /// named. It needs no flume host, starts nothing and writes nothing, so
    /// the repository's own checks can run it. What a launch resolves on its
    /// host, such as a program or a base, it does not check. It exits 1
    /// where anything is refused.
    Check {
        /// A package's folder, `<name>@<version>`, or a folder of packages.
        #[arg(value_name = "FOLDER")]
        packages: Vec<PathBuf>,
    },
    /// Record each kind, named whole as `<source>/<name>@<version>`, at
    /// its content's hash: in `.config/flume.lock` of the working copy the
    /// command runs in, which its caller commits, or in the host's lock
    /// with `--host`. It fetches nothing and commits nothing.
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

#[derive(Debug, Subcommand)]
enum Ack {
    /// The agent started under the identity and secret its environment
    /// names, in a session with a transcript.
    Started {
        #[arg(long)]
        session: String,
        #[arg(long)]
        transcript: String,
        /// How the session began.
        #[arg(long, default_value = "startup")]
        source: String,
        /// The version the manifest of flume's plugin the agent loaded
        /// gives: the revision of the binary that wrote it.
        #[arg(long)]
        plugin_version: String,
    },
    /// The agent received a prompt, by the digest of its text, paste tags
    /// taken off and whitespace collapsed.
    Received {
        #[arg(long)]
        digest: String,
        /// The mode the session runs in, as its program names it,
        /// compared at the start's first prompt where its start recorded a
        /// mode.
        #[arg(long)]
        mode: Option<String>,
    },
    /// flume's launcher of a command stage's run, which its run script
    /// runs: it compares the start its environment names with that start's
    /// record, records its word in the run's folder, and, where they agree,
    /// becomes the command with `FLUME_AGENT` and `FLUME_SECRET` unset;
    /// otherwise it runs nothing and exits 125, its word naming each
    /// variable that differed by name alone.
    Launched {
        /// The command's program and then its arguments, after `--`.
        #[arg(last = true, required = true, value_name = "PROGRAM")]
        command: Vec<String>,
    },
    /// The variables of an account's settings file given to a start's
    /// program: `names`, read from `settings` as this process begins, each
    /// where its environment does not hold it, and in no file of flume's;
    /// this process then becomes the program.
    Given {
        /// The account's settings file.
        #[arg(long, value_name = "FILE")]
        settings: PathBuf,
        /// The names, joined by commas.
        #[arg(long, value_delimiter = ',', value_name = "NAMES")]
        names: Vec<String>,
        /// The program and then its arguments, after `--`.
        #[arg(last = true, required = true, value_name = "PROGRAM")]
        command: Vec<String>,
    },
    /// A printed start's lease, held while its command runs: refused,
    /// running nothing, where the secret is not its start's; else the lease
    /// written in the place's own folder, its command run as the one child,
    /// the lease renewed each twenty seconds for sixty, and at the child's
    /// exit ended with its code, flume host asked to settle the place, and
    /// that code its exit.
    Leased {
        /// The command's program and then its arguments, after `--`.
        #[arg(last = true, required = true, value_name = "PROGRAM")]
        command: Vec<String>,
    },
    /// A command stage's run's exit, which its run script tells once its
    /// command ended: left as a message in the place's own folder with the
    /// start's secret, then flume host is asked to settle the place, as an
    /// agent's quiet asks it.
    Exited {
        /// The command's exit status.
        #[arg(allow_hyphen_values = true)]
        code: i32,
    },
}

/// The exit of a launcher that runs nothing: its start differed from its
/// record, or could not be read
/// (a-commands-run-script-keeps-its-output-and-tells-its-exit).
pub const LAUNCH_REFUSED: u8 = 125;

#[derive(Debug, Args)]
struct Forced {
    place: String,
    /// Act on an agent that is not quiet.
    #[arg(long)]
    force: bool,
}

#[derive(Debug, Args)]
struct LaunchArgs {
    /// The kind, as the launch's declaration, the repository's or flume's
    /// own names it, `<name>` or `<name>@<version>`, or by its source,
    /// `<source>/<name>` or `<source>/<name>@<version>`; read whole by
    /// the core.
    #[arg(long)]
    kind: String,
    #[arg(long)]
    name: String,
    /// The branch the place is cut from; the default branch where none is
    /// named.
    #[arg(long)]
    base: Option<String>,
    /// The line that the work lands under, after the type that its kind
    /// lands as, for a reader of the release notes: one line of 1 to 200
    /// characters. The place's name in words where none is given. A title
    /// with a type of its own, such as `fix: `, keeps it. The title of a
    /// base place, one whose kind has no stages, lands after the type
    /// `chore(bolt)` instead; a base place with no title lands under the
    /// merge queue's own line.
    #[arg(long, value_name = "TITLE")]
    title: Option<String>,
    #[arg(long, conflicts_with = "brief_file")]
    brief: Option<String>,
    #[arg(long, value_name = "FILE")]
    brief_file: Option<PathBuf>,
    /// The goals, which each agent starts with whose stage lists `goals` in
    /// its `context`; the text of the file that `[context.goals]` of the
    /// repository's `.config/flume.toml` names, where none are given.
    #[arg(
        long,
        value_name = "TEXT",
        allow_hyphen_values = true,
        conflicts_with = "goals_file"
    )]
    goals: Option<String>,
    /// A file that holds the goals, read once, at the launch.
    #[arg(long, value_name = "FILE")]
    goals_file: Option<PathBuf>,
    /// A file of parameters the launch carries, read whole: flume keeps
    /// it in the place's own folder as `params`, and reads, rewrites and
    /// runs no word of it. A command stage's `{{params}}` is that file's
    /// path. A file that cannot be read, or is not UTF-8 text, refuses the
    /// launch before anything is made.
    #[arg(long, value_name = "FILE")]
    params_file: Option<PathBuf>,
    /// A declaration of kinds the launch carries.
    #[arg(long, value_name = "FILE")]
    kinds: Option<PathBuf>,
    /// A rule that the work must keep, `<name>@<version>`, once for each, in
    /// the order that a source gets them. flume hands their names to the
    /// command of each source that a stage's `context` asks,
    /// `[context.<name>]` of the repository's `.config/flume.toml` or of the
    /// host's settings, and puts what it prints in what the agent starts
    /// with. While a command fails, no agent of such a stage starts: the
    /// stage waits, `flume status` gives the command's words, and flume asks
    /// again each minute. flume takes no rule from the brief's words.
    #[arg(long, value_name = "NAME@VERSION")]
    rule: Vec<String>,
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
    /// answerer behind the place's stream too.
    #[arg(long, value_name = "SESSION OR ADDRESS")]
    recipient: Vec<String>,
    #[arg(long)]
    mark: Option<String>,
    #[arg(long, allow_negative_numbers = true, value_parser = clap::value_parser!(i64).range(PRIORITIES))]
    priority: Option<i64>,
    /// How long the place may wait on its caller before it is
    /// stalled, as `<n>`, `<n>s`, `<n>m` or `<n>h`; five
    /// minutes where none is given.
    #[arg(long, value_name = "TIME")]
    stall_after: Option<String>,
    /// One setting of every stage's agent, or of one stage's: the
    /// field one of program, model, effort, instructions, beside, session,
    /// mode, keep_open and hibernate_after, `effort` its program's own word
    /// for how hard its model works, `session` the terminal's session its
    /// agents open in, the mode one of plan, ask, edits and full, or
    /// `mode.<program>` for one program's entry of a mode, `keep_open` how
    /// long the agent is kept open for an answer once it stops short, and
    /// `hibernate_after` how long a conversation whose kind hibernates it
    /// may idle before it hibernates, each as `<n>`, `<n>s`, `<n>m` or
    /// `<n>h`, one time for every program, an hour where no layer gives
    /// one.
    #[arg(long, value_name = "[STAGE.]FIELD=VALUE")]
    agent: Vec<String>,
    /// The stream the place runs in, one the host's configuration
    /// declares; the one it names for the repository or the kind, else
    /// `default`, where none is named.
    #[arg(long)]
    stream: Option<String>,
    /// The intent the place serves, by its name; the repository and base
    /// where none is named.
    #[arg(long)]
    intent: Option<String>,
    /// The elaboration the place runs, by its id in Rollway's store, for a
    /// tool that starts elaborations; none where none is named.
    #[arg(long, value_name = "ID")]
    elaboration: Option<String>,
    /// The words of that intent, and its signals where you have them, which
    /// each agent starts with whose stage lists `intent` in its `context`; what the claims store that the
    /// repository binds holds for the intent's name where none are given.
    #[arg(
        long,
        value_name = "TEXT",
        allow_hyphen_values = true,
        conflicts_with = "intent_brief_file"
    )]
    intent_brief: Option<String>,
    /// A file that holds the words of the intent, read once, at the launch.
    #[arg(long, value_name = "FILE")]
    intent_brief_file: Option<PathBuf>,
    /// The drive whose store holds the place, by its id: the place takes
    /// it where an attachment of the host names it, and the host's own
    /// drive, `local`, otherwise.
    #[arg(long)]
    drive: Option<String>,
    /// Take up the branch that the launch's kind and name give, whoever made
    /// it, at this head: a commit's full id, the branch's head now, which a
    /// refusal of a launch over a branch that stands names. The place is a
    /// worktree on that branch at that head, and no branch is cut.
    #[arg(long, value_name = "HEAD")]
    take_up: Option<String>,
    /// An id of your own for this launch: 1 to 64 letters, digits, `_` and
    /// `-`. The launch starts once for its id. Asked again with the same
    /// id, flume starts nothing and answers with the place that the id has,
    /// how it ended among the rest. A new try takes a new id.
    #[arg(long, value_name = "ID")]
    id: Option<String>,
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
    /// held for a signal
    /// (flumes-telemetry-goes-only-where-the-hosts-managed-layer-says).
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
/// process's own for flume's binary.
pub type Env<'a> = dyn Fn(&str) -> Option<String> + 'a;

/// The process's environment, which flume's binary gives each command.
pub fn process_env(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

/// How a command builds the core, once it needs it: shared with the
/// resident's tasks, which build it afresh for each settle and each read.
pub type Build = std::sync::Arc<dyn Fn() -> Result<Engine, String> + Send + Sync>;

/// The binary's build of the core over a child call: flume host binds it
/// to its children, and every other command to its own `Direct`
/// (each-process-a-tool-starts-goes-through-weir-residents-child-call).
/// The core's waits on another tool's resident end at the halt beside it:
/// flume host gives the one that its stop sets, and every other command one
/// that nothing sets
/// (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
/// flume host gives the records of its terminals too, which it alone writes,
/// and every other command gives none: it reads those of flume host.
pub type BuildOver = std::sync::Arc<
    dyn Fn(ChildCall, Halt, Option<flume_seams::RecordsOf>) -> Result<Engine, String> + Send + Sync,
>;

/// How a command asks flume host to run it: what it said, or the words why
/// flume host gave none ([`crate::served::command_at`]).
pub type Asks<'a> = dyn Fn(&CommandAsk) -> Result<Outcome, String> + 'a;

/// How a command reaches its child call, once a read of a repository or a
/// build needs it: the same child call at each ask.
pub type Calls<'a> = dyn Fn() -> Result<ChildCall, String> + 'a;

/// A command's own child call: weir-resident's `Direct` on flume's state
/// folder, which `state` gives. The folder, where it does not stand, and
/// the `Direct` are made once, at the first ask, and each later ask gives
/// the same one, or the same refusal naming the folder
/// (each-process-a-tool-starts-goes-through-weir-residents-child-call).
pub(crate) struct OwnCalls<'a> {
    state: &'a dyn Fn() -> Result<PathBuf, String>,
    made: std::cell::OnceCell<Result<ChildCall, String>>,
}

impl<'a> OwnCalls<'a> {
    /// The command's child call on the state folder `state` gives, made at
    /// its first ask.
    pub(crate) fn over(state: &'a dyn Fn() -> Result<PathBuf, String>) -> OwnCalls<'a> {
        OwnCalls {
            state,
            made: std::cell::OnceCell::new(),
        }
    }

    /// The command's child call, made at the first ask.
    pub(crate) fn calls(&self) -> Result<ChildCall, String> {
        self.made
            .get_or_init(|| crate::profiles::direct(&(self.state)()?))
            .clone()
    }

    /// The build of the command's core: `over` given the command's child
    /// call, which the first build makes; refused, naming the folder, where
    /// it cannot be made.
    pub(crate) fn build<'b>(
        &'b self,
        over: &'b BuildOver,
    ) -> impl Fn() -> Result<Engine, String> + 'b {
        move || over(self.calls()?, Halt::default(), None)
    }
}

/// Runs the command `args` give in this process, the core built by `build`
/// once it is needed, each build after `reach` answers, `flume host`
/// building the profiles' own: the command code that flume host runs for an
/// ask, for a caller that brings a core of its own. Its reads of a
/// repository run their git through the command's own child call on flume's
/// state folder.
pub fn run<I, T>(
    args: I,
    env: &Env<'_>,
    build: &dyn Fn() -> Result<Engine, String>,
    reach: &dyn Fn() -> Result<(), String>,
) -> Outcome
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let own = OwnCalls::over(&crate::host::config::flume_state);
    run_with(args, env, build, &|| own.calls(), reach)
}

/// Runs the command `args` give as [`run`] runs it, its reads of a
/// repository through `calls`, the child call of the command that asks
/// it.
pub(crate) fn run_with<I, T>(
    args: I,
    env: &Env<'_>,
    build: &dyn Fn() -> Result<Engine, String>,
    calls: &Calls<'_>,
    reach: &dyn Fn() -> Result<(), String>,
) -> Outcome
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    run_in(
        words_of(args),
        &Caller::of_process(env),
        build,
        calls,
        None,
        reach,
        None,
    )
}

/// The command's words, its program's name first.
fn words_of<I, T>(args: I) -> Vec<OsString>
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    args.into_iter().map(Into::into).collect()
}

/// Runs the command `args` give, the binary's entry. A command that acts
/// asks the host's `flume host` on its socket to run it, builds no core and
/// opens no store, and is refused, naming the socket, where none answers.
/// Every other command but `flume host` reaches flume host before it builds
/// the core, once it needs it, and is refused where none answers; `flume
/// host` takes `build` as it is, since it is flume host
/// (each-command-of-flume-asks-flume-host). A command that builds a core
/// builds it over its own child call, a `Direct` on flume's state folder,
/// which its first build or read of a repository makes with the folder.
pub fn run_built<I, T>(args: I, env: &Env<'_>, build: &BuildOver) -> Outcome
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let own = OwnCalls::over(&crate::host::config::flume_state);
    let built = own.build(build);
    let args = words_of(args);
    if Cli::try_parse_from(&args).is_ok_and(|cli| cli.command.runs_by_settings()) {
        says_left_out();
    }
    run_in(
        args,
        &Caller::of_process(env),
        &built,
        &|| own.calls(),
        Some(build.clone()),
        &crate::served::reach,
        Some(&|ask: &CommandAsk| {
            // A command that is there to wait says so once.
            let (once, said) = (waits(&ask.args), std::cell::Cell::new(false));
            let shows = |words: &str| {
                if !(said.replace(true) && once) {
                    still_waits(words);
                }
            };
            crate::served::socket()
                .and_then(|socket| crate::served::command_at(&socket, ask, &shows))
        }),
    )
}

/// Says on the error stream that the host's local layer is not taken,
/// where it is not, with its file, line and key, so the output stays the
/// command's answer alone. A managed layer that refuses is the command's own
/// refusal to say.
pub(crate) fn says_left_out() {
    use std::io::Write as _;
    let Ok(config) = crate::host::config::HostConfig::of_host() else {
        return;
    };
    if let Some(left_out) = &config.configuration.left_out {
        let lines = print::left_out_lines(left_out).join("\n");
        let _ = writeln!(std::io::stderr(), "{lines}");
    }
}

/// Says on the error stream that the command still waits, in flume host's
/// `words`, so the command's output stays its answer alone. An error stream
/// that takes nothing ends no command.
fn still_waits(words: &str) {
    use std::io::Write as _;
    let _ = writeln!(std::io::stderr(), "{words}");
}

/// Runs the command `args` give for `caller` as [`run_built`] runs it: one
/// that acts asks through `ask`, and any other builds its core by `build`.
pub fn run_asking<I, T>(
    args: I,
    caller: &Caller<'_>,
    build: &dyn Fn() -> Result<Engine, String>,
    ask: &Asks<'_>,
) -> Outcome
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let own = OwnCalls::over(&crate::host::config::flume_state);
    run_in(
        words_of(args),
        caller,
        build,
        &|| own.calls(),
        None,
        &|| Ok(()),
        Some(ask),
    )
}

/// Runs the command `args`, the words after the program's name, that
/// `caller` asked flume host to run, over flume host's own `build` and
/// `calls`. Of a hook it gives what the hook needs of the core alone.
/// Refused where the words name a command that flume host runs for no other
/// process, such as an ack or `flume host` itself.
fn run_asked(
    args: &[String],
    caller: &Caller<'_>,
    build: &dyn Fn() -> Result<Engine, String>,
    calls: &Calls<'_>,
) -> Result<Outcome, String> {
    let words = std::iter::once("flume").chain(args.iter().map(String::as_str));
    let cli = match Cli::try_parse_from(words) {
        Ok(cli) => cli,
        Err(error) => return Ok(unparsed(&error)),
    };
    if let Command::Hook { event } = &cli.command {
        // What a hook needs of the core; the hook's own process read its
        // input.
        let input = caller.text(Path::new(HOOKS_INPUT)).unwrap_or_default();
        return crate::profiles::hook_answered(event, &input, build).map(|text| Outcome {
            text,
            usage: false,
            code: 0,
        });
    }
    if !cli.command.asks() {
        return Err("flume host runs no such command for another process".into());
    }
    Ok(outcome(&cli, caller, build, calls))
}

/// The file that an ask of a hook gives its input under.
const HOOKS_INPUT: &str = "/dev/stdin";

/// The file that `flume needs --set` or `flume answered --answers` names,
/// `-` its standard input.
fn set_file(named: &Path) -> &Path {
    match named == Path::new("-") {
        true => Path::new("/dev/stdin"),
        false => named,
    }
}

/// The form of a set of questions, for the agent that asks one
/// (a-question-has-one-form-in-each-store-and-on-each-page).
const SET_HELP: &str = r#"A set of questions (--set) is a JSON object, its parts answered at once:

  {
    "questions": [
      {
        "id": "who", "text": "Who may give a refund over £500?", "answer": "one",
        "options": [
          { "id": "second", "label": "A second person", "detail": "Anyone else on support says yes first." },
          { "id": "lead", "label": "The team's lead", "detail": "The lead of support says yes first." }
        ],
        "advice": { "option": "second", "why": "A second person is there on each shift." }
      },
      {
        "id": "days", "text": "Within how many days?", "answer": "number",
        "least": 1, "most": 90, "unit": "days", "only_if": { "question": "who", "option": "second" }
      }
    ]
  }

Each question has a `text`, and what of these it needs:
  id           its name, words in lower case joined by hyphens; each question has one, or none has
  answer       `one` or `several` of its options, a `number`, or `words`, as where it is left out
  optional     true where it can stay empty
  only_if      the option of another question that must be picked before this one is asked
  one, several `options`, each with an `id`, a `label`, a `detail`, and `writes`; `advice`, an `option` and `why`
  several      `least` and `most`, how many to pick
  number       `least`, `most`, `unit`, `start`, and `writes`
  words        `takes` (`email`, `link` or `date`), `long`, `draft`, and `suggestions`, each a `text` and where it is `from`

`writes` lists what the design book then holds: a `claim`, its `paragraph` and the `words`, and the `context` of a new claim.
Beside `questions`, `view` names an artifact of the work that shows them, such as mockups.

Where a person asked back in place of an answer, ask the same questions again, with two fields beside them:
  replies      what you say to each thing that they asked: a list, each with `asked`, their words, and `words`, yours
  follows      the id of the question that they asked back on, which came with their words
Both stand or neither, and `follows` names a question of this place that was asked back on.

A person can always answer in their own words."#;

/// The form of the answers to a set of questions, for the agent that
/// records what a person typed
/// (words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them).
const ANSWERS_HELP: &str = r#"Where the question was asked in words, give no --answers: the prompts named are the answer, whole.

Where it was asked with a set (--set), the answers (--answers) are a JSON object, one entry for each part answered, by the `id` of the part, or by its number, from 1, where the parts have no `id`:

  {
    "who": { "options": ["second"], "words": "A second person, but not on a weekend." },
    "days": { "number": 14 }
  }

An entry holds at least one of these:
  options      the `id` of each option that the person picked
  number       the number that they gave
  words        their own words for the part, as they typed them, never yours

Leave out a part that they did not answer. An answer that does not fit the set is refused, and the question stays open."#;

/// What the hook of the words `args` with `input` needs of the core, as
/// flume host answers it through `asks`, or why it did not.
fn hook_asked(
    args: &[OsString],
    caller: &Caller<'_>,
    input: &str,
    asks: &Asks<'_>,
) -> Result<String, String> {
    let mut ask = CommandAsk::of(args, caller, &[])?;
    ask.files.insert(HOOKS_INPUT.into(), input.to_string());
    let said = asks(&ask)?;
    match said.usage || said.code != 0 {
        true => Err(said.text),
        false => Ok(said.text),
    }
}

/// What a command prints whose words do not parse, or ask for the help or
/// the version.
fn unparsed(error: &clap::Error) -> Outcome {
    let code = u8::try_from(error.exit_code()).unwrap_or(2);
    Outcome {
        text: error.render().to_string(),
        usage: code != 0,
        code,
    }
}

/// Whether the command of `args`, the words after the program's name, waits
/// for an end and so goes on for as long as its caller does.
pub(crate) fn waits(args: &[String]) -> bool {
    let words = std::iter::once("flume").chain(args.iter().map(String::as_str));
    Cli::try_parse_from(words).is_ok_and(|cli| matches!(cli.command, Command::Wait { .. }))
}

/// Whether the command of `args`, the words after the program's name, is
/// the list, which changes nothing and sends no signal.
pub(crate) fn lists(args: &[String]) -> bool {
    let words = std::iter::once("flume").chain(args.iter().map(String::as_str));
    Cli::try_parse_from(words).is_ok_and(|cli| matches!(cli.command, Command::List { .. }))
}

impl Command {
    /// Whether flume host runs the command: each that writes a place, a
    /// launch, a message or the host's own records, and each that reads
    /// them, since flume host's memory alone holds what no event says
    /// (each-command-of-flume-asks-flume-host). `flume status` asks flume
    /// host for the document it keeps, by an ask of its own; a hook's command
    /// leaves its message by itself; `flume host` is flume host; `flume
    /// store` asks flume host for each store's sync by itself; `flume kinds
    /// check` reads a working copy's files alone; and `flume mcp`,
    /// `flume relay` and `flume open` serve the process they run in, its
    /// streams or the person's windows, each act of an MCP tool being a
    /// command that asks.
    fn asks(&self) -> bool {
        match self {
            Command::Launch(_)
            | Command::Message { .. }
            | Command::Answer { .. }
            | Command::Stop(_)
            | Command::Finish { .. }
            | Command::Drop(_)
            | Command::Done(_)
            | Command::Hibernate(_)
            | Command::Resume { .. }
            | Command::Take { .. }
            | Command::Retry { .. }
            | Command::Tidy { .. }
            | Command::Settle { .. }
            | Command::Needs { .. }
            | Command::Answered { .. }
            | Command::Priority { .. }
            | Command::Amend(_)
            | Command::Wait { .. }
            | Command::Inbox { .. }
            | Command::Confirm { .. }
            | Command::Wake { .. }
            | Command::Kinds {
                kinds: KindsCommand::Lock { .. },
            }
            | Command::List { .. }
            | Command::Clone { .. }
            | Command::Prompt { .. }
            | Command::Intent { .. }
            | Command::Launches { .. }
            | Command::Merge { .. } => true,
            Command::Status { .. }
            | Command::Store
            | Command::Kinds {
                kinds: KindsCommand::Check { .. },
            }
            | Command::Open { .. }
            | Command::Relay { .. }
            | Command::Mcp
            | Command::Hook { .. }
            | Command::Ack { .. }
            | Command::Host { .. } => false,
        }
    }

    /// Whether the host's settings can change what the command does: each
    /// that starts an agent, or that lets a stage that waits start one. The
    /// rest read or write records alone, and `flume status` says of the
    /// settings itself.
    fn runs_by_settings(&self) -> bool {
        match self {
            Command::Launch(_)
            | Command::Message { .. }
            | Command::Answer { .. }
            | Command::Stop(_)
            | Command::Finish { .. }
            | Command::Drop(_)
            | Command::Done(_)
            | Command::Hibernate(_)
            | Command::Resume { .. }
            | Command::Take { .. }
            | Command::Retry { .. }
            | Command::Tidy { .. }
            | Command::Settle { .. }
            | Command::Priority { .. }
            | Command::Amend(_)
            | Command::Wake { .. }
            | Command::Open { .. } => true,
            Command::Needs { .. }
            | Command::Answered { .. }
            | Command::Wait { .. }
            | Command::Inbox { .. }
            | Command::Confirm { .. }
            | Command::Kinds { .. }
            | Command::List { .. }
            | Command::Clone { .. }
            | Command::Prompt { .. }
            | Command::Intent { .. }
            | Command::Launches { .. }
            | Command::Merge { .. }
            | Command::Status { .. }
            | Command::Store
            | Command::Relay { .. }
            | Command::Mcp
            | Command::Hook { .. }
            | Command::Ack { .. }
            | Command::Host { .. } => false,
        }
    }

    /// The files that the command reads as text, each with what it is as a
    /// refusal names it.
    fn texts(&self) -> Vec<(&'static str, &Path)> {
        let args = match self {
            Command::Launch(args) => args,
            Command::Needs { set, .. } => {
                let set = set.as_deref().map(set_file);
                return set
                    .map(|file| ("the set of questions", file))
                    .into_iter()
                    .collect();
            }
            Command::Answered { answers, .. } => {
                let answers = answers.as_deref().map(set_file);
                return answers
                    .map(|file| ("the answers", file))
                    .into_iter()
                    .collect();
            }
            _ => return vec![],
        };
        // A brief given as words is taken in place of its file.
        let brief = args.brief_file.as_deref().filter(|_| args.brief.is_none());
        [
            ("the brief", brief),
            ("the goals", args.goals_file.as_deref()),
            ("the intent's words", args.intent_brief_file.as_deref()),
            ("the parameters", args.params_file.as_deref()),
        ]
        .into_iter()
        .filter_map(|(what, file)| Some((what, file?)))
        .collect()
    }
}

/// Runs the command `args` give for `caller`: one that acts through `asks`
/// where it is given; `flume host` over `hosted`, else the profiles' core;
/// and every other command over `build`, `reach` run before each build, and
/// its reads of a repository through `calls`.
fn run_in(
    args: Vec<OsString>,
    caller: &Caller<'_>,
    build: &dyn Fn() -> Result<Engine, String>,
    calls: &Calls<'_>,
    hosted: Option<BuildOver>,
    reach: &dyn Fn() -> Result<(), String>,
    asks: Option<&Asks<'_>>,
) -> Outcome {
    let reached = || -> Result<Engine, String> {
        reach()?;
        build()
    };
    let build: &dyn Fn() -> Result<Engine, String> = &reached;
    let cli = match Cli::try_parse_from(&args) {
        Ok(cli) => cli,
        Err(error) => return unparsed(&error),
    };
    if let Some(asks) = asks.filter(|_| cli.command.asks()) {
        let ask = || {
            // An amendment is held to its form before flume host is asked,
            // so its file is read here, and once.
            let amended = match &cli.command {
                Command::Amend(amend) => {
                    let text = amend.text(caller)?;
                    amend.amendment(text.as_deref())?;
                    amend.file().zip(text)
                }
                _ => None,
            };
            let mut ask = CommandAsk::of(&args, caller, &cli.command.texts())?;
            if let Some((file, text)) = amended {
                ask.files.insert(file.to_string_lossy().into_owned(), text);
            }
            Ok(ask)
        };
        return ask()
            .and_then(|ask| asks(&ask))
            .unwrap_or_else(|words| answered(&Answer::refused(words), cli.json));
    }
    if let Command::Host {
        attach:
            Some(HostCommand::Attach {
                cloud,
                code,
                new_key,
                name,
            }),
        ..
    } = &cli.command
    {
        // "host attach takes the cloud's address and a code": `--new-key`,
        // `--name` and `--json` are its only options, so the global `--repository`,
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
        return answered(
            &attach_host(cloud, code, *new_key, name.as_deref()),
            cli.json,
        );
    }
    if let Command::Host { every, .. } = &cli.command {
        crate::telemetry::forget_callers_exporter();
        let hosted = read_span(every)
            .and_then(|bound| match bound {
                0 => Err(format!(
                    "--every {every} is no bound: a watch's bound is a positive duration"
                )),
                bound => Ok(bound),
            })
            .map_err(crate::resident::Refused::Words)
            .and_then(|bound| {
                crate::resident::host(
                    hosted.unwrap_or_else(|| std::sync::Arc::new(crate::profiles::core)),
                    crate::profiles::merge_queue_subscription(),
                    bound,
                )
            });
        // A start that weir-resident refused has said why in flume host's
        // log, once, so its outcome carries no text
        // (an-older-client-never-ends-a-newer-resident).
        return match hosted {
            Ok(()) => Outcome {
                text: String::new(),
                usage: false,
                code: 0,
            },
            Err(crate::resident::Refused::StartsNoResident) => Outcome {
                text: String::new(),
                usage: false,
                code: 1,
            },
            Err(crate::resident::Refused::Words(reason)) => Outcome {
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
            let (text, unanswered) = crate::profiles::hook(event, &input, &|input| match asks {
                Some(asks) => hook_asked(&args, caller, input, asks),
                None => crate::profiles::hook_answered(event, input, build),
            });
            // A hook that flume host did not answer says so once. What it
            // had to say stands in the place's folder, and it still exits 0
            // (each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up).
            if let Some(why) = unanswered {
                eprintln!("flume hook {event}: {why}");
            }
            return Outcome {
                text,
                usage: false,
                code: 0,
            };
        }
        Command::Ack { ack } => {
            let (acked, unanswered) = match ack {
                Ack::Started {
                    session,
                    transcript,
                    source,
                    plugin_version,
                } => crate::profiles::ack_started(session, transcript, source, plugin_version),
                Ack::Received { digest, mode } => {
                    crate::profiles::ack_received(digest, mode.as_deref())
                }
                Ack::Launched { command } => return launch_command(command),
                Ack::Leased { command } => return ack_leased(command),
                Ack::Given {
                    settings,
                    names,
                    command,
                } => return ack_given(settings, names, command),
                Ack::Exited { code } => return ack_exited(*code),
            };
            if let Some(why) = unanswered {
                eprintln!("flume ack: {why}");
            }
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
        Command::Kinds {
            kinds: KindsCommand::Check { packages },
        } => {
            let checked = check_kinds(packages, cli.repository.as_deref(), caller);
            let answer = checked.unwrap_or_else(Answer::refused);
            return answered(&answer, cli.json);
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
                Err(reason) => {
                    let answer = Answer::refused(reason);
                    Outcome {
                        text: if cli.json {
                            answer.to_json()
                        } else {
                            print::person(&answer)
                        },
                        usage: false,
                        code: answer.exit(),
                    }
                }
            };
        }
        Command::Mcp => {
            let stdin = std::io::stdin();
            let stdout = std::io::stdout();
            // `build` reaches flume host before each build, so an act that
            // builds a core here reaches it once.
            let acts = |words: Vec<String>| {
                run_in(
                    words_of(words),
                    caller,
                    build,
                    calls,
                    None,
                    &|| Ok(()),
                    asks,
                )
            };
            mcp::serve_through(
                stdin.lock(),
                stdout.lock(),
                build,
                &acts,
                cli.repository.as_deref(),
                crate::version::own(),
                &crate::served::version,
            );
            return Outcome {
                text: String::new(),
                usage: false,
                code: 0,
            };
        }
        _ => {}
    }
    outcome(&cli, caller, build, calls)
}

/// The kinds that the working copy at `given`, or the one the command runs
/// in, declares, with those of `packages`, each found from the caller's
/// folder. It builds no core, so it asks no flume host
/// (each-command-of-flume-asks-flume-host).
fn check_kinds(
    packages: &[PathBuf],
    given: Option<&Path>,
    caller: &Caller<'_>,
) -> Result<Answer, String> {
    let top = place::top_of(given, &caller.folder)?;
    let packages = packages
        .iter()
        .map(|folder| caller.absolute(folder))
        .collect::<Result<Vec<_>, _>>()?;
    let kinds = crate::profiles::kinds_checked(Path::new(&top), &packages)?;
    Ok(Answer::Checked { kinds })
}

/// What the command prints and its exit, the core built by `build`.
fn outcome(
    cli: &Cli,
    caller: &Caller<'_>,
    build: &dyn Fn() -> Result<Engine, String>,
    calls: &Calls<'_>,
) -> Outcome {
    if let Command::Amend(amend) = &cli.command {
        // Its answer is the published form, and none of flume's own.
        return amended(cli, amend, caller, build)
            .unwrap_or_else(|words| amend::refused(words, cli.json));
    }
    let answer = act(cli, caller, build, calls).unwrap_or_else(Answer::refused);
    answered(&answer, cli.json)
}

/// Keeps the amendment that `amend` gives with its place.
fn amended(
    cli: &Cli,
    amend: &amend::AmendArgs,
    caller: &Caller<'_>,
    build: &dyn Fn() -> Result<Engine, String>,
) -> Result<Outcome, String> {
    let given = cli.repository.as_deref();
    let place = place::place(&amend.place, given, &caller.folder, &held_by(build))?;
    let text = amend.text(caller)?;
    let core = build()?;
    let (told, outcome) = amend.keep(&core, &place, text.as_deref(), cli.json)?;
    if matches!(told.answer, AmendmentAnswer::Kept { .. }) {
        host_settles_place(&core, caller.env, &place);
    }
    Ok(outcome)
}

/// How many characters wide the terminal is that standard output goes to;
/// none where it goes to none, or to one that gives no width.
fn terminal_width() -> Option<usize> {
    let mut size = libc::winsize {
        ws_row: 0,
        ws_col: 0,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    // SAFETY: TIOCGWINSZ writes one winsize where it is given one, and
    // `size` outlives the call.
    let read = unsafe { libc::ioctl(libc::STDOUT_FILENO, libc::TIOCGWINSZ, &mut size) };
    (read == 0 && size.ws_col > 0).then_some(usize::from(size.ws_col))
}

/// The answer printed for a person, or as its JSON with `--json`, and its
/// exit.
fn answered(answer: &Answer, json: bool) -> Outcome {
    let text = if json {
        answer.to_json()
    } else {
        print::person_in(answer, terminal_width())
    };
    Outcome {
        text,
        usage: false,
        code: answer.exit(),
    }
}

/// `flume host attach`: the host attached to an account of the cloud at
/// `cloud` by `code`, each key in the host's credential store and each
/// account's attachment under flume's configuration folder, under the name
/// `given`, else the one the computer goes by; no core is built and no place
/// read.
fn attach_host(cloud: &str, code: &str, new_key: bool, given: Option<&str>) -> Answer {
    use crate::host::attach;
    let accounts = match attach::accounts() {
        Ok(accounts) => accounts,
        Err(reason) => return Answer::refused(reason),
    };
    // The credential store's program runs as a child of this command, so
    // the command has weir-resident's runtime and tasks until it answers.
    let runtime = match weir_resident::tasks::runtime(1) {
        Ok(runtime) => runtime,
        Err(error) => {
            return Answer::refused(format!(
                "no runtime could be built for the attach, and nothing was sent: {error}"
            ))
        }
    };
    let state = match crate::host::config::flume_state() {
        Ok(state) => state,
        Err(reason) => return Answer::refused(reason),
    };
    runtime.block_on(async {
        let tasks = weir_resident::tasks::Tasks::new();
        let children = std::fs::create_dir_all(&state);
        let children = match children {
            Ok(()) => weir_resident::children::Children::own(&state, &tasks, 1).await,
            Err(error) => Err(error),
        };
        let answer = match children {
            Ok(children) => {
                let halt = Halt::default();
                let store = weir_attach::credential_store(std::sync::Arc::new(children), &halt);
                let store = store.await;
                let system = crate::host::system_name();
                let names = attach::Names {
                    given,
                    system: &system,
                };
                let store = store.as_deref().map_err(Clone::clone);
                attach::attach(
                    cloud,
                    code,
                    new_key,
                    &accounts,
                    names,
                    &attach::TheCloud,
                    store,
                )
                .await
            }
            Err(error) => Answer::refused(format!(
                "the attach could own no child in {}, and nothing was sent: {error}",
                state.display()
            )),
        };
        crate::resident::end(&tasks).await;
        answer
    })
}

/// The core's answer to the command, or the refusal naming what kept it
/// from being asked.
fn act(
    cli: &Cli,
    caller: &Caller<'_>,
    build: &dyn Fn() -> Result<Engine, String>,
    calls: &Calls<'_>,
) -> Result<Answer, String> {
    let env = caller.env;
    let given = cli.repository.as_deref();
    let holds = held_by(build);
    let named = |place: &str| place::place(place, given, &caller.folder, &holds);
    let maybe = |place: &Option<String>| place.as_deref().map(named).transpose();
    Ok(match &cli.command {
        Command::Needs {
            found,
            set,
            to,
            words,
        } => {
            let identity = from_agent(env, AGENT)?;
            let secret = from_agent(env, SECRET)?;
            if let Some(file) = set {
                let set = caller
                    .text(set_file(file))
                    .map_err(|error| format!("the set of questions {}: {error}", file.display()))?;
                return Ok(build()?.needs_set(&identity, &secret, &set, to.as_deref()));
            }
            let words = words.as_deref().unwrap_or_default();
            let kind = if *found {
                StopKind::FoundWork
            } else {
                StopKind::NeedsAnswer
            };
            build()?.needs_to(&identity, &secret, words, kind, to.as_deref())
        }
        Command::Answered {
            question,
            prompts,
            answers,
        } => {
            let identity = from_agent(env, AGENT)?;
            let secret = from_agent(env, SECRET)?;
            let answers = answers.as_deref().map(|file| {
                caller
                    .text(set_file(file))
                    .map_err(|error| format!("the answers {}: {error}", file.display()))
            });
            let answers = answers.transpose()?;
            build()?.answered(&identity, &secret, question, prompts, answers.as_deref())
        }
        Command::Launch(args) => {
            let launch = launch_of(args, caller, given, &calls()?)?;
            build()?.launch(&launch)
        }
        Command::Status {
            place,
            line,
            binding,
        } => {
            let place = maybe(place)?;
            let repositories = if *binding {
                vec![place::repository_in(given, &caller.folder)?]
            } else {
                vec![]
            };
            crate::served::status(&crate::served::Asked {
                place: place.map(|place| place.0),
                line: *line,
                repositories,
            })
        }
        Command::List { all } => build()?.list(*all),
        Command::Clone { repository } => build()?.clone_of(repository),
        Command::Prompt {
            place,
            stage,
            start,
        } => {
            let place = named(place)?;
            match start {
                Some(start) => build()?.start_given(&place, stage, *start),
                None => build()?.prompt(&place, stage),
            }
        }
        Command::Intent { place } => {
            let place = match place {
                Some(place) => named(place)?,
                None => here(env).ok_or(
                    "no place is named, and FLUME_PLACE is not set: name the place whose intent to give",
                )?,
            };
            build()?.intent(&place)
        }
        Command::Message {
            target,
            words,
            answers,
        } => {
            let key = key_of(answers)?;
            let (core, answer) = if flume_core::message::names_an_address(target) {
                let core = build()?;
                let answering = answering(&core, env, key);
                let answer = core.message_address(target, words, &answering);
                (core, answer)
            } else if flume_seams::place_of(target).is_some() {
                let core = build()?;
                let answering = answering(&core, env, key);
                let answer = core.message_agent(target, words, &answering);
                (core, answer)
            } else {
                let place = named(target)?;
                let core = build()?;
                let answering = answering(&core, env, key);
                let answer = core.message_answering(&place, words, &answering);
                (core, answer)
            };
            host_settles(&core, env, &answer);
            answer
        }
        Command::Answer {
            place,
            region,
            answer,
        } => {
            let place = named(place)?;
            let core = build()?;
            let by = answering(&core, env, None)
                .by
                .unwrap_or_else(|| flume_seams::UNNAMED.into());
            core.answer_decision(&place, region, answer, &by)
        }
        Command::Stop(forced) => {
            let place = named(&forced.place)?;
            let core = build()?;
            core.stop_by(&place, forced.force, core.giver(here(env).as_ref()))
        }
        Command::Finish {
            forced,
            later_stages,
            boom_entry,
            by,
            ..
        } if later_stages.is_some() || boom_entry.is_some() => {
            let place = named(&forced.place)?;
            let later = later_stages.map(|later| matches!(later, LaterStages::Run));
            let entry = boom_entry.map(i64::from);
            build()?.finish_closing(&place, forced.force, later, entry, by.clone())
        }
        Command::Finish {
            forced,
            owes_nothing,
            ..
        } => {
            let act = match owes_nothing {
                true => Engine::finish_owing_nothing,
                false => Engine::finish,
            };
            build_for(forced, &named, build, act)?
        }
        Command::Drop(forced) => build_for(forced, &named, build, Engine::drop_place)?,
        Command::Done(forced) => build_for(forced, &named, build, Engine::done)?,
        Command::Hibernate(forced) => build_for(forced, &named, build, Engine::hibernate)?,
        Command::Resume { place } => {
            let place = named(place)?;
            build()?.resume(&place)
        }
        Command::Take { place } => {
            let place = named(place)?;
            build()?.take_base(&place)
        }
        Command::Retry {
            place,
            named: by_place,
            stage,
            submission,
            words,
            force,
            answers,
            ask_back,
            picked,
        } => {
            let place = named(place)?;
            let stage = stage.as_ref().or(by_place.as_ref());
            if *ask_back {
                let picked = picked.as_deref().map(picked_of).transpose()?;
                let words = words.as_deref().unwrap_or_default();
                let core = build()?;
                let by = answering(&core, env, None);
                let stage = stage.map(String::as_str);
                return Ok(core.ask_back(&place, stage, words, picked.as_ref(), &by));
            }
            let target = match (stage, submission) {
                (Some(stage), _) => Retry::Stage(stage.clone()),
                (None, true) => Retry::Submission,
                (None, false) => Retry::Current,
            };
            let question = answers.as_deref().filter(|named| names_a_question(named));
            let key = match question {
                Some(_) => None,
                None => key_of(answers)?,
            };
            let core = build()?;
            let answering = Answering {
                question: question.map(str::to_string),
                ..answering(&core, env, key)
            };
            core.retry_answering(&place, target, words.clone(), *force, &answering)
        }
        Command::Tidy { place } => {
            let place = maybe(place)?;
            build()?.tidy(place.as_ref())
        }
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
        Command::Priority { place, priority } => {
            let place = named(place)?;
            build()?.priority(&place, *priority)
        }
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
            wait(caller, timeout, |timeout| {
                core.wait(&place, &of, &recipient, timeout, *confirm)
            })?
        }
        Command::Inbox {
            place,
            recipient,
            confirm,
            after,
            drive,
        } => {
            if let Some(after) = after {
                if let Some(place) = place {
                    return Err(format!(
                        "--after {after} reads past a position, which covers every place, and \
                         names no place: {place} was named beside it; nothing was handed over"
                    ));
                }
                if *confirm {
                    return Err(format!(
                        "--after {after} reads past a reader's own position and confirms \
                         nothing, so it takes no --confirm; nothing was handed over"
                    ));
                }
                let core = build()?;
                let recipient = recipient_of(&core, env, recipient)?;
                return Ok(core.read_after(&recipient, drive.as_deref(), *after));
            }
            let place = maybe(place)?;
            let core = build()?;
            let recipient = recipient_of(&core, env, recipient)?;
            core.inbox(&recipient, place.as_ref(), *confirm)
        }
        Command::Launches { after, drive } => build()?.launches(drive.as_deref(), *after),
        Command::Merge {
            launch,
            number,
            head,
            cancel: _,
            drive,
        } => {
            // The parser takes exactly one of `--head` and `--cancel`.
            let ask = head.clone().map_or(MergeAsk::Cancel, MergeAsk::At);
            build()?.merge(launch, *number, &ask, drive.as_deref())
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
                    dir: place::working_copy(given, &caller.folder)?,
                }
            };
            // Held until the lock is written, so two writers on the host
            // never lose each other's entry.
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
        | Command::Kinds {
            kinds: KindsCommand::Check { .. },
        }
        | Command::Amend(_)
        | Command::Ack { .. }
        | Command::Mcp
        | Command::Store
        | Command::Relay { .. }
        | Command::Host { .. } => {
            unreachable!("answered before the core's acts")
        }
    })
}

/// Whether the core that `build` gives holds a place, by its location: what
/// [`place::place`] asks of a place's other folder.
pub(crate) fn held_by<'a>(
    build: &'a dyn Fn() -> Result<Engine, String>,
) -> impl Fn(&PlaceId) -> bool + 'a {
    move |place| build().is_ok_and(|core| core.held(place).is_some())
}

/// How long one part of a wait that flume host runs goes, in seconds,
/// before it looks whether anyone still waits.
const WAIT_PART: flume_seams::Seconds = 10;

/// A wait of up to `timeout`, each `waited` one wait of the core's of up to
/// the time it is given. In the command's own process it is one wait. In
/// flume host it goes in parts of [`WAIT_PART`], so a wait whose client
/// left, or that flume host's stop finds, ends at the next part with a
/// refusal that says so. An end that comes in the part in which the client
/// left is handed over, and is the answer of a later ask of the same id.
fn wait(
    caller: &Caller<'_>,
    timeout: Option<flume_seams::Seconds>,
    waited: impl Fn(Option<flume_seams::Seconds>) -> Answer,
) -> Result<Answer, String> {
    let began = Instant::now();
    let mut left = timeout;
    loop {
        match caller.unattended() {
            None => return Ok(waited(timeout)),
            Some(true) => {
                return Err(
                    "flume host stopped waiting before an end came: its client left, or flume host stops. Nothing was handed over; wait again"
                        .into(),
                )
            }
            Some(false) => {}
        }
        let part = left.map_or(WAIT_PART, |left| left.min(WAIT_PART));
        let answer = waited(Some(part));
        // The parts' own time counts too, so the wait ends at its bound.
        left = timeout.map(|timeout| {
            let gone = began.elapsed().as_secs();
            left.unwrap_or(timeout)
                .saturating_sub(part)
                .min(timeout.saturating_sub(gone))
        });
        if left == Some(0) || !matches!(answer, Answer::Waited { end: None, .. }) {
            return Ok(answer);
        }
    }
}

/// The place that the command runs in, as `$FLUME_PLACE` names it.
fn here(env: &Env<'_>) -> Option<PlaceId> {
    env(PLACE)
        .filter(|place| !place.is_empty())
        .map(PlaceId::new)
}

/// The recipient named, else the one the core reads for a command that
/// names none: `$FLUME_RECIPIENT`, the address of the role's run
/// `$FLUME_PLACE` names, the address the standing agent the command runs
/// in holds, or the terminal's session; the core's refusal, where the
/// agent stands for several addresses, is the command's
/// (a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares).
fn recipient_of(core: &Engine, env: &Env<'_>, named: &Option<String>) -> Result<String, String> {
    if let Some(named) = named {
        let named = Address::asked("--recipient", &core.addressed(named)?)?;
        return Ok(named.to_string());
    }
    core.recipient(here(env).as_ref())?.ok_or_else(|| {
        format!("no recipient is named: name one with --recipient or ${}, or run in a terminal's session, a role's run or a standing agent's pane", crate::host::RECIPIENT)
    })
}

/// What a retry's or a message's answer names beside its words: the key of
/// the stop-short it answers, where `--answers` gives one, and who gives
/// it, the recipient the command acts as where it names none, recorded on
/// the stop-short it answers, by a name that its event can hold; none where
/// no recipient is read or the reading is refused, so a retry or a message
/// is never refused for its giver ([`Engine::giver`]).
fn answering(core: &Engine, env: &Env<'_>, key: Option<EndKey>) -> Answering {
    Answering {
        key,
        by: core.giver(here(env).as_ref()),
        made: None,
        answers: None,
        asks_back: false,
        question: None,
    }
}

/// What `--picked` gives, refused where it is not the JSON of a set's
/// answers before the core is asked anything.
fn picked_of(json: &str) -> Result<flume_seams::Answers, String> {
    serde_json::from_str(json).map_err(|why| {
        format!("--picked takes the JSON of a set's answers, as `flume answered --help` shows it: {why}")
    })
}

/// The key `--answers` gives, read from its token alone, refused naming
/// the forms a key takes before the core is asked anything.
fn key_of(answers: &Option<String>) -> Result<Option<EndKey>, String> {
    answers.as_deref().map(str::parse::<EndKey>).transpose()
}

/// Whether `named`, which a retry's `--answers` gives, is a question's own
/// name and no end's key: the key of a wait's question, or a question's id.
fn names_a_question(named: &str) -> bool {
    named.starts_with("wait/") || uuid::Uuid::parse_str(named).is_ok()
}

/// A forced act on the place `forced` names.
fn build_for(
    forced: &Forced,
    named: &dyn Fn(&str) -> Result<PlaceId, String>,
    build: &dyn Fn() -> Result<Engine, String>,
    act: fn(&Engine, &PlaceId, bool) -> Answer,
) -> Result<Answer, String> {
    let place = named(&forced.place)?;
    Ok(act(&build()?, &place, forced.force))
}

/// The program `program` names, found as a command finds it: a path as
/// given, made canonical; a name, the first file of that name on `path`'s
/// folders whose canonical path is not `own`'s, the launcher's own
/// binary, so a link of the program's name to the launcher itself is
/// passed over; none where none is found
/// (a-start-opens-only-where-the-terminal-runs-the-program-the-settings-name).
pub fn found_past(program: &str, path: &str, own: &Path) -> Option<PathBuf> {
    let canonical = |file: &Path| file.canonicalize().unwrap_or_else(|_| file.to_path_buf());
    if program.contains('/') {
        let file = Path::new(program);
        return file.is_file().then(|| canonical(file));
    }
    let own = canonical(own);
    path.split(':')
        .filter(|dir| !dir.is_empty())
        .map(|dir| Path::new(dir).join(program))
        .filter(|candidate| candidate.is_file())
        .map(|candidate| canonical(&candidate))
        .find(|candidate| *candidate != own)
}

/// The start that this process's environment names, for `flume ack <what>`:
/// its identity, its secret and the file of its record, by which alone the
/// place's own folder is found.
fn own_start(what: &str, only: &str) -> Result<(String, String, String), String> {
    let (Ok(identity), Ok(secret)) = (std::env::var(AGENT), std::env::var(SECRET)) else {
        return Err(format!(
            "flume ack {what} runs only in {only}, and {AGENT} or {SECRET} is not set"
        ));
    };
    let file = std::env::var(flume_core::RECORD_VARIABLE).map_err(|_| {
        format!(
            "flume ack {what} runs only in {only}, and {} is not set",
            flume_core::RECORD_VARIABLE
        )
    })?;
    Ok((identity, secret, file))
}

/// Asks flume host to settle the place that this process's environment
/// names, which takes in the messages of its folder first.
fn settle_own() -> Result<(), String> {
    let place = std::env::var(PLACE).map_err(|_| format!("{PLACE} is not set"))?;
    crate::served::settle(&crate::served::Settling {
        place,
        on_quiet: false,
    })
}

/// flume's launcher: the start `FLUME_AGENT` and `FLUME_SECRET` name, a
/// command's run or an agent's, compared with this process's environment
/// through the record's file that `FLUME_RECORD` names, which asks flume
/// host nothing, and the program the command names, found past the
/// launcher itself on `PATH`, beside the one the start's record names,
/// found the same way; its word, naming this process, written once. Where the start matched, this process
/// becomes the program, its arguments whole: for a command, `FLUME_AGENT`,
/// `FLUME_SECRET` and `FLUME_RECORD` unset, so no process of flume's runs
/// it and it cannot speak as its start
/// (a-commands-run-script-keeps-its-output-and-tells-its-exit), and
/// `FLUME_PLACE_ID`, its place's id in flume's store, kept with
/// `FLUME_PLACE` and `FLUME_STAGE`, and with `FLUME_CONFLICT_REVISION`
/// where the run is given one, so the command and each process it
/// starts read them (a-place-is-named-in-flumes-store-by-its-trace); for an
/// agent, both kept, so it stops short through flume
/// (an-agent-stops-short-only-through-flume-with-its-starts-secret).
/// Otherwise nothing runs, an agent's place is settled through flume host,
/// since no `ack exited` follows, and the launcher exits
/// [`LAUNCH_REFUSED`] with its words
/// (flume-runs-every-program-its-terminal-can-start-under-a-profile).
fn launch_command(command: &[String]) -> Outcome {
    let refused = |reason: String| Outcome {
        text: format!("refused: {reason}"),
        usage: false,
        code: LAUNCH_REFUSED,
    };
    let (identity, secret, file) = match own_start("launched", "a start flume made") {
        Ok(own) => own,
        Err(reason) => return refused(reason),
    };
    let Some((program, args)) = command.split_first() else {
        return refused("flume ack launched names no program".into());
    };
    let own = std::env::current_exe()
        .and_then(std::fs::canonicalize)
        .unwrap_or_else(|_| PathBuf::from("flume"));
    let path = std::env::var("PATH").unwrap_or_default();
    let find = |name: &str| {
        found_past(name, &path, &own).map(|found| found.to_string_lossy().into_owned())
    };
    let becomes = find(program).unwrap_or_else(|| program.clone());
    let env: BTreeMap<String, String> = std::env::vars().collect();
    let launched = flume_core::command::launched_here(
        &file,
        &identity,
        &secret,
        &env,
        &becomes,
        &find,
        std::process::id(),
    );
    let (word, agent) = match launched {
        Ok(launched) => launched,
        Err(reason) => return refused(reason),
    };
    if let Some(unsettled) = flume_core::command::unsettled_of(&word) {
        let mut reason = format!("{identity} began {}, so nothing was run", unsettled.words());
        if agent {
            if let Err(why) = settle_own() {
                reason.push_str(&format!("; its place was not settled: {why}"));
            }
        }
        return refused(reason);
    }
    use std::os::unix::process::CommandExt;
    let mut run = std::process::Command::new(&becomes);
    run.args(args);
    if !agent {
        run.env_remove(AGENT)
            .env_remove(SECRET)
            .env_remove(flume_core::RECORD_VARIABLE);
    }
    let error = run.exec();
    let why = match &word.missing {
        Some(missing) => format!("{missing}, so nothing was run"),
        None => format!("{program} could not be run: {error}"),
    };
    Outcome {
        text: format!("refused: {why}"),
        usage: false,
        code: 127,
    }
}

/// This process become `command`'s program with each of `names` that the
/// account's settings file `settings` gives and this environment does not
/// hold, since a value of that file goes into no file of flume's
/// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
fn ack_given(settings: &Path, names: &[String], command: &[String]) -> Outcome {
    use std::os::unix::process::CommandExt;
    let refused = |reason: String, code: u8| Outcome {
        text: format!("refused: {reason}"),
        usage: false,
        code,
    };
    let Some((program, args)) = command.split_first() else {
        return refused("flume ack given names no program".into(), LAUNCH_REFUSED);
    };
    let given = match crate::profiles::account_variables(settings) {
        Ok(given) => given,
        Err(reason) => return refused(reason, LAUNCH_REFUSED),
    };
    let error = std::process::Command::new(program)
        .args(args)
        .envs(given.iter().filter(|(name, _)| names.contains(name)))
        .exec();
    refused(format!("{program} could not be run: {error}"), 127)
}

/// A printed start's lease held while `command` runs, the start's record's
/// file, which only its identity and secret open, read before anything
/// runs; the place settled at the
/// command's exit, whose code is the lease's exit
/// (an-agent-lives-until-its-machine-sends-its-exit).
fn ack_leased(command: &[String]) -> Outcome {
    let refused = |reason: String| Outcome {
        text: format!("refused: {reason}"),
        usage: false,
        code: 1,
    };
    let (identity, secret, file) = match own_start("leased", "a start flume printed") {
        Ok(own) => own,
        Err(reason) => return refused(reason),
    };
    let Some((program, args)) = command.split_first() else {
        return refused("flume ack leased names no program".into());
    };
    let folder = match flume_core::read_record(&file, &identity, &Secret(secret)) {
        Ok((folder, _)) => folder,
        Err(reason) => return refused(reason),
    };
    let Some(named) = Identity::read(&identity) else {
        return refused(format!("{identity} is no identity that flume gives"));
    };
    let path = crate::profiles::terminal::printed::lease_path(&folder, &named);
    let mut run = std::process::Command::new(program);
    run.args(args);
    let code = match crate::profiles::terminal::printed::hold_lease(
        &path,
        &mut run,
        crate::profiles::terminal::printed::RENEW_EVERY,
        crate::profiles::terminal::printed::LEASE_FOR,
    ) {
        Ok(code) => code,
        Err(reason) => return refused(reason),
    };
    let text = match settle_own() {
        Ok(()) => String::new(),
        Err(why) => format!("{identity} exited with {code}; its place was not settled: {why}"),
    };
    Outcome {
        text,
        usage: false,
        code: u8::try_from(code.rem_euclid(256)).unwrap_or(1),
    }
}

/// A command's run's exit, left as a message in the place's own folder
/// whether or not flume host answers, then flume host asked to settle the
/// place it is of, which takes the message in first
/// (no-terminal-settles-a-place). The process exits with `code`, as the
/// command did, and says on its error stream where flume host did not take
/// the ask.
fn ack_exited(code: i32) -> Outcome {
    let left = own_start("exited", "a command's run flume started").and_then(
        |(identity, secret, file)| {
            let (folder, _) = flume_core::read_record(&file, &identity, &Secret(secret))?;
            let message = crate::messages::Message {
                agent: identity.clone(),
                said: crate::messages::Said::Exited(code),
            };
            crate::messages::leave(&folder, &message)?;
            Ok(identity)
        },
    );
    let identity = match left {
        Ok(identity) => identity,
        Err(reason) => {
            return Outcome {
                text: format!("refused: {reason}"),
                usage: false,
                code: 1,
            }
        }
    };
    if let Err(why) = settle_own() {
        eprintln!("flume ack exited: {why}");
    }
    Outcome {
        text: format!("{identity} exited with {code}"),
        usage: false,
        code: u8::try_from(code.rem_euclid(256)).unwrap_or(1),
    }
}

/// flume host asked to settle the place a message was recorded for, where
/// a watch keeps the host, so its agent's notice waits for no later settle;
/// where none does, the act settled the place itself. The answer stands
/// whether or not flume host takes the ask
/// (a-place-moves-on-as-soon-as-a-settle-reads-that-it-may).
fn host_settles(core: &Engine, env: &Env<'_>, answer: &Answer) {
    let Answer::Acted { place, .. } = answer else {
        return;
    };
    host_settles_place(core, env, place);
}

/// flume host asked to settle `place`, as [`host_settles`] asks it.
fn host_settles_place(core: &Engine, env: &Env<'_>, place: &PlaceId) {
    if core.attended() {
        return;
    }
    let _ = crate::served::socket_from(|name| env(name).map(Into::into)).and_then(|socket| {
        crate::served::settle_at(
            &socket,
            &crate::served::Settling {
                place: place.to_string(),
                on_quiet: false,
            },
        )
    });
}

/// What an agent's environment gives in `name`, or the refusal saying the
/// command runs only in an agent flume started
/// (an-agent-stops-short-only-through-flume-with-its-starts-secret).
fn from_agent(env: &Env<'_>, name: &str) -> Result<String, String> {
    env(name)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| format!("this runs only in an agent flume started, and {name} is not set"))
}

/// The launch the words give, in the repository the command runs in.
fn launch_of(
    args: &LaunchArgs,
    caller: &Caller<'_>,
    given: Option<&Path>,
    calls: &ChildCall,
) -> Result<Launch, String> {
    let repository = place::repository_in(given, &caller.folder)?;
    let base = match &args.base {
        Some(base) => base.clone(),
        None => place::default_base(
            &repository,
            crate::profiles::host_fetcher(calls.clone())?.as_ref(),
        )?,
    };
    launch_at(args, caller, repository, base)
}

/// The launch the words give, of `repository` on `base`. The drive it
/// names is passed to the core as given: the binary chooses none
/// (a-places-drive-is-the-one-its-launch-names).
fn launch_at(
    args: &LaunchArgs,
    caller: &Caller<'_>,
    repository: String,
    base: String,
) -> Result<Launch, String> {
    let text = |what: &str, text: &Option<String>, file: &Option<PathBuf>| match (text, file) {
        (Some(text), _) => Ok(Some(text.clone())),
        (None, Some(file)) => caller
            .text(file)
            .map(Some)
            .map_err(|error| format!("{what} {}: {error}", file.display())),
        (None, None) => Ok(None),
    };
    let brief = text("the brief", &args.brief, &args.brief_file)?;
    let goals = text("the goals", &args.goals, &args.goals_file)?;
    let intent_brief = text(
        "the intent's words",
        &args.intent_brief,
        &args.intent_brief_file,
    )?;
    let params = args
        .params_file
        .as_ref()
        .map(|file| {
            let bytes = caller
                .read(file)
                .map_err(|error| format!("the parameters {}: {error}", file.display()))?;
            String::from_utf8(bytes).map_err(|_| {
                format!(
                    "the parameters {} are not UTF-8 text, which a launch carries",
                    file.display()
                )
            })
        })
        .transpose()?;
    let declaration = args
        .kinds
        .as_ref()
        .map(|file| {
            caller
                .absolute(file)
                .map(|file| file.to_string_lossy().into_owned())
                .map_err(|error| format!("the declaration {}: {error}", file.display()))
        })
        .transpose()?;
    let mut every_stage = Default::default();
    let mut settings = BTreeMap::new();
    let working = caller.folder.clone()?;
    for given in &args.agent {
        launch::agent(given, &working, &mut every_stage, &mut settings)?;
    }
    Ok(Launch {
        params,
        repository,
        kind: args.kind.clone(),
        name: args.name.clone(),
        base,
        brief,
        declaration,
        settings,
        every_stage,
        mark: args.mark.clone(),
        priority: args.priority.unwrap_or(0),
        recipients: args.recipient.clone(),
        stall_after: args.stall_after.as_deref().map(read_span).transpose()?,
        stream: args.stream.clone(),
        intent: args.intent.clone(),
        from_place: (caller.env)(PLACE)
            .filter(|place| !place.is_empty())
            .map(PlaceId::new),
        drive: args.drive.clone(),
        take_up: args.take_up.clone().map(Revision::new),
        title: args.title.clone(),
        goals,
        intent_brief,
        rules: args.rule.clone(),
        priority_from: flume_seams::PriorityFrom::Launch,
        elaboration: args.elaboration.clone(),
        id: args.id.clone(),
    })
}

/// Reads the place's current agent, as status gives it, until it is
/// quiet or `within` has passed: neither working nor asking, nor waiting
/// on own work. A place with no agent is read once.
fn until_quiet(core: &Engine, place: &PlaceId, within: Duration) {
    let began = Instant::now();
    while !quiet(core, place) && began.elapsed() < within {
        std::thread::sleep(Duration::from_secs(1));
    }
}

/// Whether the place's current agent, as status gives it, is quiet:
/// neither working nor asking, nor waiting on own work; a place with no
/// agent, or one status does not give, is quiet.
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
    use crate::git::tests::{cloned, records, waits_on, while_it_waits, Release, Scratch};

    /// A priority that flume's store does not hold is refused at the command.
    #[test]
    fn a_priority_past_the_stores_bound_is_refused() {
        let most = PRIORITIES.end();
        for (priority, taken) in [
            (*most, true),
            (-most, true),
            (most + 1, false),
            (-most - 1, false),
        ] {
            let said = priority.to_string();
            let read = Cli::try_parse_from(["flume", "priority", "fix--one", &said]);
            assert_eq!(read.is_ok(), taken, "{said}");
        }
    }

    /// The agent-launcher spec's scenario "A program found past the
    /// launcher itself": a link of `amp` to the launcher's own binary first
    /// on `PATH` is passed over for the next `amp`, and the launcher alone
    /// on `PATH` finds none; a path is taken as given.
    #[test]
    fn the_launcher_finds_the_program_past_itself() {
        use std::os::unix::fs::{symlink, PermissionsExt};
        let dir = std::env::temp_dir().join(format!(
            "flume-found-past-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |since| since.as_nanos())
        ));
        let (start, bin) = (dir.join("start"), dir.join("bin"));
        std::fs::create_dir_all(&start).expect("the start's folder");
        std::fs::create_dir_all(&bin).expect("a folder of programs");
        let executable = |file: &Path| {
            std::fs::write(file, "#!/bin/sh\n").expect("a program");
            std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o755))
                .expect("its mode");
        };
        let launcher = dir.join("flume");
        executable(&launcher);
        symlink(&launcher, start.join("amp")).expect("the kind's link to the launcher");
        executable(&bin.join("amp"));
        let path = format!("{}:{}", start.display(), bin.display());
        let found = found_past("amp", &path, &launcher).expect("amp found");
        assert_eq!(found, bin.join("amp").canonicalize().unwrap());
        assert_ne!(
            found,
            launcher.canonicalize().unwrap(),
            "the launcher itself"
        );
        assert_eq!(
            found_past("amp", &start.display().to_string(), &launcher),
            None,
            "the launcher alone on PATH"
        );
        let given = bin.join("amp").display().to_string();
        assert_eq!(found_past(&given, "", &launcher), Some(found));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// caller-acts' "The option on the command line": a finish says that its
    /// stage owes nothing only where it is told so.
    #[test]
    fn finish_reads_that_a_stage_owes_nothing() {
        use clap::Parser;
        let read = |words: &[&str]| {
            let cli = Cli::try_parse_from(words).expect("the words parse");
            let Command::Finish {
                forced,
                owes_nothing,
                ..
            } = cli.command
            else {
                panic!("not a finish: {words:?}");
            };
            (forced.place, forced.force, owes_nothing)
        };
        assert_eq!(
            read(&["flume", "finish", "fix--one", "--owes-nothing"]),
            ("fix--one".to_string(), false, true)
        );
        assert_eq!(
            read(&["flume", "finish", "fix--one", "--force"]),
            ("fix--one".to_string(), true, false)
        );
    }

    /// command-line's "A drive named on the command line": the launch the
    /// core is given names the drive `--drive` gives, and none with no
    /// `--drive`.
    #[test]
    fn launch_passes_its_drive_to_the_core() {
        use clap::Parser;
        let launched = |words: &[&str]| {
            let cli = Cli::try_parse_from(words).expect("the words parse");
            let Command::Launch(args) = &cli.command else {
                panic!("not a launch: {words:?}");
            };
            launch_at(
                args,
                &Caller::of_process(&|_| None),
                "/r".into(),
                "main".into(),
            )
            .expect("a launch")
        };
        let named = launched(&[
            "flume", "launch", "--kind", "fix", "--name", "one", "--drive", "drv-a",
        ]);
        assert_eq!(named.drive.as_deref(), Some("drv-a"));
        assert_eq!((named.kind.as_str(), named.name.as_str()), ("fix", "one"));
        let none = launched(&["flume", "launch", "--kind", "fix", "--name", "one"]);
        assert_eq!(none.drive, None);
    }

    /// command-line's "A head named on the command line": the launch the
    /// core is given names the head `--take-up` gives, whole, and none with
    /// no `--take-up` (one-live-place-for-each-repository-kind-and-name).
    #[test]
    fn launch_passes_its_head_to_take_up_to_the_core() {
        use clap::Parser;
        let launched = |words: &[&str]| {
            let cli = Cli::try_parse_from(words).expect("the words parse");
            let Command::Launch(args) = &cli.command else {
                panic!("not a launch: {words:?}");
            };
            launch_at(
                args,
                &Caller::of_process(&|_| None),
                "/r".into(),
                "main".into(),
            )
            .expect("a launch")
        };
        let head = "5598233e9f0c2b3a5598233e9f0c2b3a5598233e";
        let named = launched(&[
            "flume",
            "launch",
            "--kind",
            "fix",
            "--name",
            "one",
            "--take-up",
            head,
        ]);
        assert_eq!(named.take_up, Some(Revision::new(head)));
        let none = launched(&["flume", "launch", "--kind", "fix", "--name", "one"]);
        assert_eq!(none.take_up, None);
    }

    /// command-line's "Rules on the command line": the launch the core is
    /// given names each `--rule`, as given and in the order given, and none
    /// with no `--rule`
    /// (a-plan-and-a-brief-name-each-rule-that-their-work-must-keep).
    #[test]
    fn launch_passes_its_rules_to_the_core() {
        use clap::Parser;
        let launched = |more: &[&str]| {
            let words = ["flume", "launch", "--kind", "fix", "--name", "one"];
            let cli = Cli::try_parse_from(words.iter().chain(more)).expect("the words parse");
            let Command::Launch(args) = &cli.command else {
                panic!("not a launch: {more:?}");
            };
            launch_at(
                args,
                &Caller::of_process(&|_| None),
                "/r".into(),
                "main".into(),
            )
            .expect("a launch")
        };
        assert_eq!(
            launched(&["--rule", "b-rule@2", "--rule", "a-rule@1"]).rules,
            ["b-rule@2", "a-rule@1"]
        );
        assert_eq!(launched(&[]).rules, Vec::<String>::new());
    }

    /// command-line's "A title on the command line": the launch the core is
    /// given has the title that `--title` gives, as given, and none with no
    /// `--title` (flume-lands-a-place-under-its-title-and-its-kinds-type).
    #[test]
    fn launch_passes_its_title_to_the_core() {
        use clap::Parser;
        let launched = |more: &[&str]| {
            let words = ["flume", "launch", "--kind", "fix", "--name", "one"];
            let cli = Cli::try_parse_from(words.iter().chain(more)).expect("the words parse");
            let Command::Launch(args) = &cli.command else {
                panic!("not a launch: {more:?}");
            };
            launch_at(
                args,
                &Caller::of_process(&|_| None),
                "/r".into(),
                "main".into(),
            )
            .expect("a launch")
        };
        let title = "A settle reads each place once";
        assert_eq!(launched(&["--title", title]).title.as_deref(), Some(title));
        assert_eq!(launched(&[]).title, None);
    }

    /// command-line's "What the help says of a base place": the help of
    /// `--title` and the description of the `launch` tool's `title`
    /// (flume-lands-a-place-under-its-title-and-its-kinds-type).
    #[test]
    fn a_titles_help_says_what_a_base_place_lands_under() {
        use clap::CommandFactory;
        let cli = Cli::command();
        let help = cli
            .find_subcommand("launch")
            .and_then(|launch| launch.get_arguments().find(|of| of.get_id() == "title"))
            .and_then(|title| title.get_long_help().or(title.get_help()))
            .expect("the help of --title")
            .to_string();
        let tools = mcp::tools();
        let described = tools
            .as_array()
            .expect("the tools")
            .iter()
            .find(|tool| tool["name"] == "launch")
            .and_then(|launch| launch["inputSchema"]["properties"]["title"]["description"].as_str())
            .expect("the description of title");
        for said in [help.as_str(), described] {
            let said = said.split_whitespace().collect::<Vec<_>>().join(" ");
            for words in [
                "lands after the type `chore(bolt)`",
                "a base place with no title lands under the merge queue's own line",
            ] {
                assert!(said.contains(words), "{words:?} is not in: {said}");
            }
        }
    }

    /// command-line's "The start's number and the help".
    #[test]
    fn prompt_takes_a_starts_number_and_its_help_says_what_it_is_not() {
        use clap::{CommandFactory, Parser};
        let start = |args: &[&str]| {
            let given = ["flume", "prompt", "fix--one", "code"];
            match Cli::try_parse_from(given.iter().chain(args)).map(|cli| cli.command) {
                Ok(Command::Prompt { start, .. }) => Some(start),
                _ => None,
            }
        };
        assert_eq!(start(&[]), Some(None));
        assert_eq!(start(&["--start", "2"]), Some(Some(2)));
        assert_eq!(start(&["--start", "0"]), None, "starts count from 1");
        let cli = Cli::command();
        let prompt = cli.find_subcommand("prompt").expect("flume prompt");
        let help = prompt.get_long_about().expect("its help").to_string();
        let help = help.split_whitespace().collect::<Vec<_>>().join(" ");
        let not = "the agent program's own instructions and tools aren't in it";
        assert!(help.contains(not), "{not:?} is not in: {help}");
    }

    /// command-line's "What the help says of a rule": the help of `--rule`
    /// and the description of the `launch` tool's `rule`
    /// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
    #[test]
    fn a_rules_help_says_who_gets_its_name() {
        use clap::CommandFactory;
        let cli = Cli::command();
        let help = cli
            .find_subcommand("launch")
            .and_then(|launch| launch.get_arguments().find(|of| of.get_id() == "rule"))
            .and_then(|rule| rule.get_long_help().or(rule.get_help()))
            .expect("the help of --rule")
            .to_string();
        let tools = mcp::tools();
        let described = tools
            .as_array()
            .expect("the tools")
            .iter()
            .find(|tool| tool["name"] == "launch")
            .and_then(|launch| launch["inputSchema"]["properties"]["rule"]["description"].as_str())
            .expect("the description of rule");
        for said in [help.as_str(), described] {
            let said = said.split_whitespace().collect::<Vec<_>>().join(" ");
            for words in [
                "hands their names to the command of each source that a stage's `context` asks",
                "While a command fails, no agent of such a stage starts: the stage waits",
            ] {
                assert!(said.contains(words), "{words:?} is not in: {said}");
            }
        }
    }

    /// command-line's "An id on the command line": the launch the core is
    /// given has the id that `--id` gives, and none with no `--id`.
    #[test]
    fn launch_passes_its_id_to_the_core() {
        use clap::Parser;
        let launched = |more: &[&str]| {
            let words = ["flume", "launch", "--kind", "fix", "--name", "one"];
            let cli = Cli::try_parse_from(words.iter().chain(more)).expect("the words parse");
            let Command::Launch(args) = &cli.command else {
                panic!("not a launch: {more:?}");
            };
            launch_at(
                args,
                &Caller::of_process(&|_| None),
                "/r".into(),
                "main".into(),
            )
            .expect("a launch")
        };
        assert_eq!(launched(&["--id", "try-1"]).id.as_deref(), Some("try-1"));
        assert_eq!(launched(&[]).id, None);
    }

    /// command-line's "Goals and words on the command line" and "A file that
    /// cannot be read"
    /// (the-goals-and-briefs-are-the-callers-or-the-repositorys-and-never-a-kinds).
    #[test]
    fn launch_passes_its_goals_and_its_intents_words() {
        let asked = |more: &[&str]| {
            let words = ["flume", "launch", "--kind", "fix", "--name", "one"];
            let cli = Cli::try_parse_from(words.iter().chain(more))?;
            let Command::Launch(args) = &cli.command else {
                panic!("not a launch: {more:?}");
            };
            let caller = Caller::of_process(&|_| None);
            Ok::<_, clap::Error>(launch_at(args, &caller, "/r".into(), "main".into()))
        };
        let given = |more: &[&str]| {
            let launch = asked(more).expect("words flume takes").expect("a launch");
            (launch.goals, launch.intent_brief)
        };
        let scratch = Scratch::new("launch-texts");
        let file = |name: &str, text: &str| {
            let path = scratch.path(name);
            std::fs::write(&path, text).expect("a file of the launch's");
            path.to_string_lossy().into_owned()
        };
        let (goals, words) = ("- Each page is quick.\n", "Checkout is quick.\n\nSignals.");
        let texts = (Some(goals.to_string()), Some(words.to_string()));
        assert_eq!(
            given(&[
                "--intent",
                "ship",
                "--goals",
                goals,
                "--intent-brief",
                words
            ]),
            texts
        );
        let (goals_file, words_file) = (file("goals.md", goals), file("intent.md", words));
        assert_eq!(
            given(&[
                "--intent",
                "ship",
                "--goals-file",
                &goals_file,
                "--intent-brief-file",
                &words_file,
            ]),
            texts
        );
        assert_eq!(given(&[]), (None, None));
        for beside in [
            ["--goals", goals, "--goals-file", &goals_file],
            ["--intent-brief", words, "--intent-brief-file", &words_file],
        ] {
            assert!(asked(&beside).is_err(), "{beside:?}");
        }
        let none = scratch.path("none.md").to_string_lossy().into_owned();
        for (flag, what) in [
            ("--goals-file", "the goals"),
            ("--intent-brief-file", "the intent's words"),
        ] {
            let refused = asked(&[flag, &none])
                .expect("words flume takes")
                .expect_err("a file that is not there");
            assert!(
                refused.contains(what) && refused.contains(&none),
                "{refused}"
            );
        }
    }

    /// command-line's "A command's git": a command's core, built with a
    /// scratch state folder that does not stand, runs its git through the
    /// command's own child call, which the build makes with the folder:
    /// one record naming the test's process while the git fetcher's head
    /// for a launch waits on the remote, and none once it is let go.
    #[test]
    fn a_commands_core_runs_git_through_its_child_call() {
        use flume_seams::{Fetcher as _, HeadFor};
        let scratch = Scratch::new("command");
        let release = Release(scratch.path("go"));
        let (clone, head) = cloned(&scratch, &waits_on(&release));
        let state = scratch.path("state");
        let given = std::sync::Arc::new(std::sync::Mutex::new(None::<ChildCall>));
        let over: BuildOver = {
            let (given, state) = (given.clone(), state.clone());
            std::sync::Arc::new(move |calls: ChildCall, _: Halt, _| {
                *given.lock().expect("the child call given") = Some(calls.clone());
                crate::profiles::core_over(
                    &state,
                    crate::host::config::HostConfig::default(),
                    None,
                    crate::profiles::BuiltIn::new(calls),
                )
            })
        };
        let state_of = {
            let state = state.clone();
            move || Ok(state.clone())
        };
        let own = OwnCalls::over(&state_of);
        assert!(!state.exists(), "the state folder stands before the build");
        own.build(&over)().expect("the command's core");
        assert!(state.is_dir(), "the state folder made by the build");
        let calls = given
            .lock()
            .expect("the child call given")
            .clone()
            .expect("the build was given a child call");
        let fetcher = crate::profiles::fetcher::git::GitFetcher::new(
            &state,
            calls,
            std::sync::Arc::new(|| 1_000),
        );
        let read = {
            let clone = clone.clone();
            std::thread::spawn(move || fetcher.head(&clone, "origin", "main", HeadFor::Launch))
        };
        let folder = state.join("children");
        let waiting = while_it_waits(&folder, || read.is_finished());
        assert_eq!(waiting.len(), 1, "the records while it waits: {waiting:?}");
        assert!(
            waiting[0]
                .1
                .contains(&format!("owner: {}\n", std::process::id())),
            "the record names the test's process: {waiting:?}"
        );
        release.go();
        assert_eq!(
            read.join().expect("the read ran to its end"),
            flume_seams::RemoteHead::At {
                revision: flume_seams::Revision::new(head),
            }
        );
        assert_eq!(records(&folder), vec![], "the records once it is let go");
    }

    #[test]
    fn words_that_are_no_command_are_for_the_error_stream() {
        let outcome = run(
            ["flume", "launch"],
            &|_| None,
            &|| Err("not built".into()),
            &|| panic!("flume host is reached"),
        );
        assert!(outcome.usage);
        assert_eq!(outcome.code, 2);
    }

    #[test]
    fn a_watch_beside_a_place_or_with_no_bound_builds_nothing() {
        // A watch beside a place, and a watch whose bound is 0 or no time,
        // are refused before the core is built, so nothing is settled and
        // no watch is recorded.
        for words in [
            ["flume", "settle", "fix--one", "--every", "2m"].as_slice(),
            ["flume", "settle", "--every", "0"].as_slice(),
            ["flume", "settle", "--every", "soon"].as_slice(),
        ] {
            let outcome = run(
                words.iter().copied(),
                &|_| None,
                &|| panic!("the core is built"),
                &|| panic!("flume host is reached"),
            );
            assert_eq!(outcome.code, 1, "{words:?}: {}", outcome.text);
            assert!(!outcome.usage, "{words:?}");
            assert!(outcome.text.starts_with("refused: "), "{}", outcome.text);
        }
    }

    #[test]
    fn a_resident_with_no_bound_runs_nothing() {
        // A bound of 0, or one that is no time, is refused before the
        // resident takes its lock or builds the core.
        for words in [
            ["flume", "host", "--every", "0"].as_slice(),
            ["flume", "host", "--every", "soon"].as_slice(),
        ] {
            let outcome = run(
                words.iter().copied(),
                &|_| None,
                &|| panic!("the core is built"),
                &|| panic!("flume host is reached"),
            );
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
            &|| panic!("flume host is reached"),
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
            let outcome = run(
                words.iter().copied(),
                &|_| None,
                &|| panic!("the core is built"),
                &|| panic!("flume host is reached"),
            );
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
            let outcome = run(
                words.iter().copied(),
                &|_| None,
                &|| panic!("the core is built"),
                &|| panic!("flume host is reached"),
            );
            assert_eq!(outcome.code, 2, "{words:?}: {}", outcome.text);
            assert!(outcome.usage, "{words:?}: {}", outcome.text);
            assert!(outcome.text.contains("--repository"), "{}", outcome.text);
        }
    }

    #[test]
    fn a_set_is_asked_in_place_of_words() {
        // The words, a set, and one of the two alone; a set asks, so it is no
        // found.
        let read = |words: &[&str]| {
            Cli::try_parse_from(["flume", "needs"].iter().chain(words)).map(|cli| cli.command)
        };
        for words in [
            ["--set", "asked.json"].as_slice(),
            ["--set", "-", "--to", "ops"].as_slice(),
        ] {
            let command = read(words).unwrap_or_else(|why| panic!("{words:?}: {why}"));
            assert!(
                matches!(command, Command::Needs { words: None, .. }),
                "{words:?}"
            );
        }
        for words in [
            [].as_slice(),
            ["--set", "asked.json", "which design?"].as_slice(),
            ["--found", "--set", "asked.json"].as_slice(),
        ] {
            assert!(read(words).is_err(), "{words:?} was taken");
        }
        // Only the command's own process can read its standard input.
        let command = read(&["--set", "-"]).unwrap_or_else(|why| panic!("{why}"));
        let named: Vec<&Path> = command.texts().into_iter().map(|(_, file)| file).collect();
        assert_eq!(named, [Path::new("/dev/stdin")]);
    }

    #[test]
    fn needs_help_gives_a_set_that_flume_takes() {
        // The set that the help shows is one that an agent can ask as it is.
        let shown = SET_HELP
            .split_once("\n\n")
            .and_then(|(_, rest)| rest.split_once("\n\n"));
        let (set, _) = shown.expect("a set in the help");
        flume_seams::QuestionSet::read(set).unwrap_or_else(|why| panic!("{why}"));
    }

    #[test]
    fn a_typed_answer_names_its_prompts() {
        // One prompt, and several with the answers to a set; and an answer
        // taken from no prompt, which is none that a person typed.
        let read = |words: &[&str]| {
            let named = ["flume", "answered", "stage/code/1/ended-short"];
            Cli::try_parse_from(named.iter().chain(words)).map(|cli| cli.command)
        };
        let two = ["--prompt", "aa", "--prompt", "bb", "--answers", "-"];
        for (words, count) in [(["--prompt", "aa"].as_slice(), 1), (two.as_slice(), 2)] {
            let command = read(words).unwrap_or_else(|why| panic!("{words:?}: {why}"));
            assert!(
                matches!(&command, Command::Answered { prompts, .. } if prompts.len() == count),
                "{words:?}"
            );
        }
        assert!(read(&[]).is_err(), "an answer from no prompt was taken");
        let command = read(&two).unwrap_or_else(|why| panic!("{why}"));
        let named: Vec<&Path> = command.texts().into_iter().map(|(_, file)| file).collect();
        assert_eq!(named, [Path::new("/dev/stdin")]);
    }

    #[test]
    fn answered_help_gives_answers_that_flume_takes() {
        // The answers that the help shows fit the set that the help of
        // `flume needs` shows.
        let json = |help: &'static str| {
            let from = help.find("\n  {").expect("JSON in the help");
            let rest = &help[from..];
            &rest[..rest.find("\n  }").expect("its end") + 4]
        };
        let set = flume_seams::QuestionSet::read(json(SET_HELP));
        let answers: flume_seams::Answers =
            serde_json::from_str(json(ANSWERS_HELP)).expect("the answers");
        let taken = set.and_then(|set| set.takes(&answers));
        assert_eq!(taken, Ok(()));
    }

    #[test]
    fn answered_outside_an_agent_builds_nothing() {
        let words = [
            "flume",
            "answered",
            "stage/code/1/ended-short",
            "--prompt",
            "aa",
        ];
        let outcome = run(words, &|_| None, &|| panic!("the core is built"), &|| {
            panic!("flume host is reached")
        });
        assert_eq!(outcome.code, 1, "{}", outcome.text);
        assert!(outcome.text.contains(AGENT), "{}", outcome.text);
    }

    #[test]
    fn needs_outside_an_agent_builds_nothing() {
        // With no FLUME_AGENT, or FLUME_AGENT and no FLUME_SECRET, needs is
        // refused naming the variable, and nothing is asked of the core
        // (an-agent-stops-short-only-through-flume-with-its-starts-secret).
        for (env, named) in [(None, AGENT), (Some("flume:x:fix--one:code:1"), SECRET)] {
            let outcome = run(
                ["flume", "needs", "--found", "more work", "--json"],
                &|name| (name == AGENT).then(|| env.map(str::to_string)).flatten(),
                &|| panic!("the core is built"),
                &|| panic!("flume host is reached"),
            );
            assert_eq!(outcome.code, 1, "{}", outcome.text);
            assert!(outcome.text.contains(named), "{}", outcome.text);
        }
    }
}
