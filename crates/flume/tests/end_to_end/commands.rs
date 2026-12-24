//! The commands against the built binary on scratch repositories bound to
//! `git-worktree` and no merge queue. Each command runs in a process of
//! its own, its state and the host's configuration under the test's
//! scratch directories, nothing of the caller's session in its
//! environment.
//!
//! The launches run through this test binary re-run as flume: the same
//! commands over the profiles built in, beside a stand-in agent program
//! bound by its name, which reads its start and its end from marks the
//! test writes in the place's folder, and stand-in merge queues for the
//! scenarios that need a kind that lands, one of them holding each
//! submission and recording each step for a caller's watch. Every answer
//! read back is read through flume's own binary where the scenario allows.

#[path = "amendments.rs"]
mod amendments;
#[path = "../profiles/long_names.rs"]
mod long_names;
#[path = "../profiles/session_addresses.rs"]
mod session_addresses;
#[path = "../profiles/silent_queue.rs"]
mod silent_queue;

#[path = "cut_off.rs"]
mod cut_off;
#[path = "../profiles/two_computers.rs"]
mod two_computers;

use crate::common::{self, git, Repository, Scratch};
use flume::commands;
use flume::host::config::{self, HostConfig};
use flume::profiles::kinds::weir::Weir;
use flume::profiles::place::git_worktree;
use flume::profiles::store::state_dir::StateDir;
use flume::profiles::{core_over, core_with, BuiltIn};
use flume_core::Answer;
use flume_seams::*;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

/// The stand-in agent program's name.
const STAND_IN: &str = "stand-in";

/// The recipient a launch's environment names, `$FLUME_RECIPIENT`, where
/// the test gives none of its own: a launch from no session that names
/// none and finds no role behind its stream is refused.
const CALLER: &str = "caller";

/// `env` for the command `words`: a launch's names `$FLUME_RECIPIENT` as
/// `CALLER` where `env` names none, and every other command's is `env`.
fn launch_env<'a>(words: &[&str], env: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
    let mut env = env.to_vec();
    if words.contains(&"launch") && !env.iter().any(|(name, _)| *name == "FLUME_RECIPIENT") {
        env.push(("FLUME_RECIPIENT", CALLER));
    }
    env
}

/// The stand-in merge queue's name.
const STAND_IN_QUEUE: &str = "stand-in-queue";

/// The holding stand-in merge queue's name.
const HOLDING_QUEUE: &str = "stand-in-holding-queue";

/// The variable naming the file the holding stand-in merge queue keeps
/// its record in, one line for each submit and each step, across the
/// commands' processes.
const QUEUE_LOG: &str = "FLUME_TEST_QUEUE_LOG";

/// The variable that makes this test binary run as flume, the command's
/// words in it as a JSON list.
const AS_FLUME: &str = "FLUME_TEST_AS_FLUME";

/// The stand-in agent's name that never says it started, as a program
/// the printed command gives a person to run reads until it runs
/// (flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it).
const UNSTARTED: &str = "stand-in-unstarted";

/// The stand-in agent: it says it started, where it is `stand-in`, and
/// received its prompt at once, and never asks or keeps own work; its exit
/// is its printed start's lease's, which the test writes ended. It maps
/// each mode to
/// its own word and reads none back, takes its program's own settings,
/// passing them nowhere, and takes every effort, passing it as
/// `--effort <word>`.
struct StandInAgent {
    says_started: bool,
    /// The kind of agent that a terminal starts it as, where it knows one.
    kind: Option<&'static str>,
}

impl Agent for StandInAgent {
    fn command(
        &self,
        _folder: &str,
        settings: &Settings,
        standing: Option<&str>,
        _mode: Option<&str>,
        _own: &BTreeMap<String, serde_json::Value>,
        _holds: &flume_seams::Held,
        _resume: Option<&str>,
        env: &BTreeMap<String, String>,
        _place: &PlaceRef,
        _identity: &Identity,
        _secret: &Secret,
        prompt: &str,
    ) -> AgentCommand {
        let mut args = vec![];
        if let Some(model) = settings.model.as_ref().and_then(PerProgram::one) {
            args.extend(["--model".to_string(), model.to_string()]);
        }
        if let Some(effort) = settings.effort.as_ref().and_then(PerProgram::one) {
            args.extend(["--effort".to_string(), effort.to_string()]);
        }
        if let Some(instructions) = standing {
            args.extend(["--instructions".to_string(), instructions.to_string()]);
        }
        AgentCommand {
            session: Default::default(),
            unwritten: None,
            program: settings.program.clone().unwrap_or_default(),
            args,
            env: env.clone(),
            prompt_args: vec![prompt.to_string()],
            folder_trust: None,
            kind: self.kind.map(str::to_string),
            files: BTreeMap::new(),
            launcher: vec![],
            hold: vec![],
        }
    }
    fn started(&self, _folder: &str, _agent: &Identity) -> Reading {
        if self.says_started {
            Reading::Yes
        } else {
            Reading::No
        }
    }
    /// Its record is a path of the place's own folder, since the event that
    /// tells of an agent's record takes an absolute path alone.
    fn received(&self, folder: &str, _agent: &Identity, _text: &str) -> Received {
        Received::Received {
            record: format!("{folder}/{STAND_IN}"),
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
        "flume needs \"<words>\"".into()
    }
    fn stop_short_to(&self) -> String {
        "flume needs --to <role>".into()
    }
    /// Each of flume's four as its word, and an own value as written.
    fn mode(&self, entry: &ModeEntry) -> Result<String, String> {
        Ok(entry.to_string())
    }
    fn own(&self, _given: &BTreeMap<String, serde_json::Value>) -> Result<(), String> {
        Ok(())
    }
    /// Every word, passed as written.
    fn effort(&self, _word: &str) -> Result<(), String> {
        Ok(())
    }
    /// Started, received, asking, own work and last words, read
    /// from its own marks, so the core reads none of them from its
    /// terminal; the instructions it passes and the own settings it takes;
    /// and none of the rest.
    fn parts(&self) -> Parts {
        Parts::of(&[
            Part::Started,
            Part::Received,
            Part::Asking,
            Part::OwnWork,
            Part::LastWords,
            Part::Instructions,
            Part::OwnSettings,
        ])
    }
    fn guard(&self, _folder: &str, _agent: &Identity) -> Guarded {
        Guarded::NotOffered
    }
}

/// The stand-in merge queue: the base where the repository holds it,
/// nothing submitted and nothing to collect, and its checks a command of
/// its own naming the place's base.
struct StandInQueue;

impl MergeQueue for StandInQueue {
    fn submit(
        &self,
        _place: &PlaceRef,
        _of: &SubmissionOf,
        _head: &SubmitHead,
        _priority: i64,
    ) -> Submitted {
        Submitted::Refused {
            reason: "the stand-in queue takes nothing".into(),
        }
    }
    fn inbox(&self, _place: &PlaceRef) -> Inbox {
        Inbox::Outcomes {
            outcomes: vec![],
            passed_over: vec![],
        }
    }
    fn confirm(&self, _place: &PlaceRef, _key: &str) -> Confirmed {
        Confirmed::Confirmed
    }
    fn read_submissions(&self, _repository: &str, branches: &[&str]) -> Vec<ReadAcross> {
        branches
            .iter()
            .map(|_| SubmissionRead::None.into())
            .collect()
    }
    fn step(&self, _repository: &str, _base: &str) -> Stepped {
        Stepped::MovesOnItsOwn
    }
    /// The base in the repository's own branch, where the stand-in lands
    /// it, read with no call.
    fn base_lives(&self, _repository: &str, _base: &str) -> BaseLives {
        BaseLives::Local
    }
    /// The base as the stand-in reads it at each ask: it keeps no copy
    /// apart from the repository.
    fn base_held(&self, repository: &str, base: &str) -> BaseRevision {
        match flume::git::Reader::at(repository).commit(base) {
            Ok(revision) => BaseRevision::At {
                revision: Revision::new(revision),
            },
            Err(reason) => BaseRevision::Refused { reason },
        }
    }
    /// No copy of a remote: the stand-in's branches live on none.
    fn copies(&self, _repository: &str) -> CopiesRead {
        CopiesRead::Read { copies: vec![] }
    }
    /// The branch made in the repository at its base. It runs in flume
    /// host's process, whose home stays, so it takes no helper of the tests'.
    fn open(&self, repository: &str, branch: &str, base: &str) -> BranchOpened {
        let _ = Command::new("git")
            .args(["-C", repository, "branch", branch, base])
            .status();
        match self.base_held(repository, branch) {
            BaseRevision::At { revision } => BranchOpened::Made { revision },
            other => BranchOpened::Refused {
                reason: format!("{other:?}"),
            },
        }
    }
    fn close(&self, _repository: &str, _branch: &str, _into: &str) -> BranchClosed {
        BranchClosed::Gone
    }
    fn forecast(&self, _repository: &str, _branch: &str, _base: &str) -> Forecast {
        Forecast::CouldNotRead {
            reason: "the stand-in queue forecasts nothing".into(),
        }
    }
    fn checks(&self, place: &PlaceRef) -> String {
        format!("stand-in-checks {}", place.base)
    }
}

/// The holding stand-in merge queue: each submission held open through
/// every round, each submit and each step a line of the file
/// `$FLUME_TEST_QUEUE_LOG`, `submit <branch>` and `step <base>`; a step
/// runs its round, deciding nothing. A submit is not answered while the file
/// [`HoldingQueue::gate`] stands.
struct HoldingQueue;

impl HoldingQueue {
    fn log() -> PathBuf {
        PathBuf::from(std::env::var(QUEUE_LOG).expect("the holding queue's record"))
    }

    /// The file beside the record `log` that keeps each submit unanswered.
    fn gate(log: &Path) -> PathBuf {
        log.with_extension("gate")
    }

    fn record(line: &str) {
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(Self::log())
            .expect("the holding queue's record");
        writeln!(file, "{line}").expect("the holding queue's record written");
    }

    fn submission(branch: &str) -> Submission {
        Submission {
            id: format!("held-{branch}"),
            branch: branch.into(),
            target: "main".into(),
            state: SubmissionState::Waiting,
            request: None,
            head: None,
            priority: None,
            branch_hold: None,
        }
    }
}

impl MergeQueue for HoldingQueue {
    fn submit(
        &self,
        place: &PlaceRef,
        _of: &SubmissionOf,
        _head: &SubmitHead,
        _priority: i64,
    ) -> Submitted {
        Self::record(&format!("submit {}", place.branch));
        while Self::gate(&Self::log()).exists() {
            std::thread::sleep(Duration::from_millis(20));
        }
        Submitted::Submitted {
            submission: Self::submission(&place.branch),
        }
    }
    fn inbox(&self, _place: &PlaceRef) -> Inbox {
        Inbox::Outcomes {
            outcomes: vec![],
            passed_over: vec![],
        }
    }
    fn confirm(&self, _place: &PlaceRef, _key: &str) -> Confirmed {
        Confirmed::Confirmed
    }
    fn read_submissions(&self, _repository: &str, branches: &[&str]) -> Vec<ReadAcross> {
        let record = std::fs::read_to_string(Self::log()).unwrap_or_default();
        branches
            .iter()
            .map(|branch| {
                if record
                    .lines()
                    .any(|line| line == format!("submit {branch}"))
                {
                    SubmissionRead::Found {
                        submission: Self::submission(branch),
                    }
                    .into()
                } else {
                    SubmissionRead::None.into()
                }
            })
            .collect()
    }
    fn step(&self, _repository: &str, base: &str) -> Stepped {
        Self::record(&format!("step {base}"));
        Stepped::Stepped
    }
    fn base_lives(&self, repository: &str, base: &str) -> BaseLives {
        StandInQueue.base_lives(repository, base)
    }
    fn base_held(&self, repository: &str, base: &str) -> BaseRevision {
        StandInQueue.base_held(repository, base)
    }
    fn copies(&self, repository: &str) -> CopiesRead {
        StandInQueue.copies(repository)
    }
    fn open(&self, repository: &str, branch: &str, base: &str) -> BranchOpened {
        StandInQueue.open(repository, branch, base)
    }
    fn close(&self, repository: &str, branch: &str, into: &str) -> BranchClosed {
        StandInQueue.close(repository, branch, into)
    }
    fn forecast(&self, _repository: &str, _branch: &str, _base: &str) -> Forecast {
        Forecast::CouldNotRead {
            reason: "the holding stand-in queue forecasts nothing".into(),
        }
    }
    fn checks(&self, place: &PlaceRef) -> String {
        StandInQueue.checks(place)
    }
}

/// The variable that has the stand-in flume make its places at
/// `<repository>/places/<kind>--<name>`, inside a clone's main worktree
/// or beside a bare repository's worktrees, as flume made them before it
/// made each place under its own data directory
/// (a-place-is-a-git-worktree-under-flumes-own-data-directory).
const PLACES_INSIDE: &str = "FLUME_TEST_PLACES_INSIDE";

/// The place profile built in, its places made in the repository's
/// directory.
struct Inside(Arc<dyn Place>);

impl Place for Inside {
    fn stands(&self, location: &str) -> bool {
        self.0.stands(location)
    }

    fn location(&self, repository: &str, place: &str) -> Result<String, String> {
        Ok(format!("{repository}/places/{place}"))
    }
    fn make(
        &self,
        repository: &str,
        revision: &Revision,
        branch: &str,
        location: &str,
    ) -> MakeOutcome {
        self.0.make(repository, revision, branch, location)
    }
    fn take_up(&self, repository: &str, branch: &str, head: &Revision, location: &str) -> TakenUp {
        self.0.take_up(repository, branch, head, location)
    }
    fn set_aside(&self, repository: &str, branch: &str, to: &str) -> Result<Revision, String> {
        self.0.set_aside(repository, branch, to)
    }
    fn ready(&self, place: &PlaceRef, revision: &Revision) -> Readiness {
        self.0.ready(place, revision)
    }
    fn answer(
        &self,
        place: &PlaceRef,
        words: &[String],
        input: &str,
        env: &BTreeMap<String, String>,
    ) -> Answered {
        self.0.answer(place, words, input, env)
    }
    fn read(&self, place: &PlaceRef) -> PlaceRead {
        self.0.read(place)
    }
    fn remove(&self, place: &PlaceRef) -> Removed {
        self.0.remove(place)
    }

    fn let_go(&self, place: &PlaceRef) -> Removed {
        self.0.let_go(place)
    }
    fn remove_branch(
        &self,
        repository: &str,
        branch: &str,
        base: &str,
        ended_at: Option<&Revision>,
    ) -> BranchRemoved {
        self.0.remove_branch(repository, branch, base, ended_at)
    }
    fn unmerged_head(&self, repository: &str, branch: &str, base: &str) -> Option<Revision> {
        self.0.unmerged_head(repository, branch, base)
    }
    fn make_checkouts(&self, location: &str, checkouts: &[Checkout]) -> MakeOutcome {
        self.0.make_checkouts(location, checkouts)
    }
    fn move_checkout(&self, checkout: &PlaceRef, revision: &Revision) -> Moved {
        self.0.move_checkout(checkout, revision)
    }
    fn remove_checkouts(&self, location: &str, checkouts: &[Checkout]) -> Removed {
        self.0.remove_checkouts(location, checkouts)
    }
}

/// The profiles built in, with the stand-ins beside them.
struct StandIn(BuiltIn);

impl Resolver for StandIn {
    fn kinds(&self) -> Arc<dyn Kinds> {
        self.0.kinds()
    }
    fn place_profiles(&self) -> Vec<String> {
        self.0.place_profiles()
    }
    fn place(&self, repository: &str, binding: &Binding) -> Option<Arc<dyn Place>> {
        let place = self.0.place(repository, binding)?;
        if std::env::var_os(PLACES_INSIDE).is_some() {
            return Some(Arc::new(Inside(place)));
        }
        Some(place)
    }
    fn change(&self, profile: &str) -> Option<Arc<dyn Change>> {
        self.0.change(profile)
    }
    fn merge_queue(&self, profile: &str) -> Option<Arc<dyn MergeQueue>> {
        match profile {
            STAND_IN_QUEUE => Some(Arc::new(StandInQueue)),
            HOLDING_QUEUE => Some(Arc::new(HoldingQueue)),
            _ => self.0.merge_queue(profile),
        }
    }

    fn claims(&self, profile: &str) -> Option<Arc<dyn flume_seams::ClaimStore>> {
        self.0.claims(profile)
    }
    fn agent(&self, program: &str) -> Option<Arc<dyn Agent>> {
        let says_started = match program {
            STAND_IN | session_addresses::OF_A_KIND => true,
            UNSTARTED => false,
            _ => return None,
        };
        let kind = (program == session_addresses::OF_A_KIND).then_some(session_addresses::KIND);
        Some(Arc::new(StandInAgent { says_started, kind }))
    }
    fn terminal(&self, profile: &str) -> Option<Arc<dyn Terminal>> {
        self.0.terminal(profile)
    }
    fn terminal_profiles(&self) -> Vec<String> {
        self.0.terminal_profiles()
    }
    fn window(&self, profile: &str) -> Option<Arc<dyn Window>> {
        self.0.window(profile)
    }
    fn window_profiles(&self) -> Vec<String> {
        self.0.window_profiles()
    }
}

/// This test binary as flume, where the test that re-runs it asks: the
/// commands over the profiles built in and the stand-ins, the core built
/// as flume's binary builds it, the login environment its `HOME` alone.
#[test]
fn stand_in_flume() {
    let Ok(words) = std::env::var(AS_FLUME) else {
        return;
    };
    let words: Vec<String> = serde_json::from_str(&words).expect("the command's words");
    let build: commands::BuildOver = std::sync::Arc::new(|calls, _, records| {
        let home = std::env::var("HOME").unwrap_or_default();
        let state = config::flume_state()?;
        let mut profiles = BuiltIn::with_login(calls.clone(), &[("HOME", &home)]);
        if let Some(records) = records {
            profiles = profiles.with_terminal_records(records);
        }
        core_with(
            &state,
            HostConfig::of_host()?,
            flume::host::recipient(),
            Arc::new(StandIn(profiles.over(&state))),
            calls,
            Some(vec![("HOME".into(), home)]),
        )
    });
    let outcome = commands::run_built(
        std::iter::once("flume".to_string()).chain(words),
        &commands::process_env,
        &build,
    );
    let mut out = std::io::stdout().lock();
    writeln!(out, "{}", outcome.text).expect("the answer written");
    out.flush().expect("the answer written");
    std::process::exit(i32::from(outcome.code));
}

/// The program a scratch host's service manager runs flume host by.
#[derive(Clone, Copy)]
enum Serves {
    /// None: the host has no flume host.
    Nothing,
    /// The stand-in flume, whose agent programs are the stand-ins alone.
    StandIn,
    /// flume's own binary over the profiles built in, which runs each agent
    /// program an entry names and is itself the launcher its lines name.
    Flume,
}

/// One host's scratch: flume's state, its configuration, a home, and
/// its flume host, served through weir-resident's kit before the host's
/// first command, where the host has one
/// (flume-host-serves-status-and-its-subscription-on-its-socket,
/// each-command-of-flume-asks-flume-host).
struct Host {
    /// Ends first, before its state is taken away.
    flume_host: std::cell::RefCell<Option<common::flume_host::FlumeHost>>,
    /// What the host's service manager runs flume host by.
    serves: Serves,
    /// The bound of flume host's own watch.
    every: &'static str,
    scratch: Scratch,
    user: PathBuf,
}

/// What a command printed and its exit status.
struct Ran {
    text: String,
    code: i32,
}

/// What `command` printed and its exit status, once it ran.
fn ran(mut command: Command) -> Ran {
    let output = command.output().expect("flume runs");
    Ran {
        text: String::from_utf8_lossy(&output.stdout).into_owned(),
        code: output.status.code().unwrap_or(-1),
    }
}

impl Ran {
    fn answer(&self) -> Answer {
        serde_json::from_str(self.text.trim())
            .unwrap_or_else(|error| panic!("an answer's JSON ({error}): {}", self.text))
    }
    fn json(&self) -> Value {
        serde_json::from_str(self.text.trim()).expect("the answer's JSON")
    }
}

impl Host {
    /// A host whose flume host, the stand-in flume, is served before its
    /// first command.
    fn new(label: &str) -> Host {
        Host::serving(label, Serves::StandIn, common::resident::user_scratch())
    }

    /// A host whose flume host is flume's own binary, for a scenario of a
    /// built-in agent program or of the launcher: flume host makes each
    /// start, so its profiles bind the program and its binary is the one
    /// the start's line runs (each-command-of-flume-asks-flume-host).
    fn of_flume(label: &str) -> Host {
        Host::serving(label, Serves::Flume, common::resident::user_scratch())
    }

    /// A host whose service manager runs no flume host, the folder of
    /// flume host's socket `user`: a kit's state folder, which goes at the
    /// kit's end.
    fn with_no_flume_host(label: &str, user: &Path) -> Host {
        Host::serving(label, Serves::Nothing, user.to_path_buf())
    }

    fn serving(label: &str, serves: Serves, user: PathBuf) -> Host {
        let scratch = Scratch::new(label);
        for dir in ["state", "config/flume", "home"] {
            std::fs::create_dir_all(scratch.path(dir)).expect("the host's directory");
        }
        Host {
            scratch,
            serves,
            every: common::flume_host::EVERY,
            user,
            flume_host: std::cell::RefCell::new(None),
        }
    }

    /// The host's flume host, served where the host has one and none is
    /// served yet, with `env` over the host's own.
    fn flume_host(&self, env: &[(&str, &str)]) {
        if self.flume_host.borrow().is_some() {
            return;
        }
        let words = ["host", "--every", self.every];
        let command = match self.serves {
            Serves::Nothing => return,
            Serves::StandIn => {
                let me = std::env::current_exe().expect("the test binary");
                let mut command = self.command(&me, &self.scratch.root, env);
                command
                    .env(AS_FLUME, serde_json::to_string(&words).expect("words"))
                    .args([
                        "--exact",
                        "commands::stand_in_flume",
                        "--nocapture",
                        "--test-threads=1",
                        "-q",
                    ]);
                command
            }
            Serves::Flume => {
                let flume = Path::new(env!("CARGO_BIN_EXE_flume"));
                let mut command = self.command(flume, &self.scratch.root, env);
                command.args(words);
                command
            }
        };
        *self.flume_host.borrow_mut() = Some(common::flume_host::FlumeHost::serve(
            command,
            self.user.clone(),
            weir_resident::kit::LIMIT,
        ));
    }

    fn state(&self) -> PathBuf {
        self.scratch.path("state/flume")
    }

    fn home(&self) -> PathBuf {
        self.scratch.path("home")
    }

    /// flume's own data on the host, under its home, where the stand-in
    /// flume's login environment, its `HOME` alone, puts it too.
    fn data(&self) -> PathBuf {
        self.home().join(".local/share/flume")
    }

    /// Where flume makes the place `<kind>--<name>` of `repository` on
    /// this host (a-place-is-a-git-worktree-under-flumes-own-data-directory).
    fn place_of(&self, repository: &Repository, place: &str) -> String {
        self.place_in(&repository.name(), place)
    }

    /// Where flume makes the place `<kind>--<name>` of the repository
    /// named by the directory `repository` on this host.
    fn place_in(&self, repository: &str, place: &str) -> String {
        git_worktree::location(repository, place, Some(&self.data())).expect("the place's location")
    }

    /// Writes the host's configuration.
    fn configure(&self, text: &str) {
        std::fs::write(self.scratch.path("config/flume/config.toml"), text)
            .expect("the configuration");
    }

    /// Writes the host's local layer, `config.local.toml`.
    fn configure_local(&self, text: &str) {
        std::fs::write(self.scratch.path("config/flume/config.local.toml"), text)
            .expect("the local layer");
    }

    /// The command's process, run in `dir` with `env` set over nothing of
    /// the caller's flume or terminal session.
    fn command(&self, program: &Path, dir: &Path, env: &[(&str, &str)]) -> Command {
        let mut command = Command::new(program);
        command.current_dir(dir);
        for (name, _) in std::env::vars() {
            if name.starts_with("FLUME_") || name.starts_with("HERDR_") || name.starts_with("REX_")
            {
                command.env_remove(name);
            }
        }
        command
            .env(common::resident::USER_SCRATCH, &self.user)
            .env("XDG_STATE_HOME", self.scratch.path("state"))
            .env("XDG_CONFIG_HOME", self.scratch.path("config"))
            .env("XDG_DATA_HOME", self.home().join(".local/share"))
            .env("HOME", self.home());
        for (name, value) in env {
            command.env(name, value);
        }
        command
    }

    /// flume's own binary.
    fn flume(&self, dir: &Path, words: &[&str], env: &[(&str, &str)]) -> Ran {
        self.flume_host(env);
        let env = launch_env(words, env);
        let mut command = self.command(Path::new(env!("CARGO_BIN_EXE_flume")), dir, &env);
        command.args(words);
        ran(command)
    }

    /// This test binary as flume, with the stand-ins.
    fn stand_in(&self, dir: &Path, words: &[&str], env: &[(&str, &str)]) -> Ran {
        self.stand_in_reading(dir, words, env, Path::new("/dev/null"))
    }

    /// [`Host::stand_in`], its standard input the file `input`.
    fn stand_in_reading(
        &self,
        dir: &Path,
        words: &[&str],
        env: &[(&str, &str)],
        input: &Path,
    ) -> Ran {
        self.flume_host(env);
        let me = std::env::current_exe().expect("the test binary");
        let env = launch_env(words, env);
        let output = self
            .command(&me, dir, &env)
            .env(AS_FLUME, serde_json::to_string(words).expect("words"))
            .args([
                "--exact",
                "commands::stand_in_flume",
                "--nocapture",
                "--test-threads=1",
                "-q",
            ])
            .stdin(std::fs::File::open(input).expect("the standard input"))
            .output()
            .expect("the test binary runs");
        let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
        let text = stdout
            .split_once("running 1 test\n")
            .map_or(stdout.as_str(), |(_, after)| after)
            .to_string();
        Ran {
            text,
            code: output.status.code().unwrap_or(-1),
        }
    }

    /// flume's stores as a command of this host reaches them: through its
    /// flume host's socket.
    fn drives(&self) -> Arc<flume::served::SocketDrives> {
        let (state, user) = (self.scratch.path("state"), self.user.clone());
        let socket = flume::served::socket_from(|name| match name {
            "XDG_STATE_HOME" => Some(state.clone().into_os_string()),
            common::resident::USER_SCRATCH => Some(user.clone().into_os_string()),
            _ => None,
        });
        Arc::new(flume::served::SocketDrives::new(socket))
    }

    /// The place's own folder in the store.
    fn folder(&self, place: &str) -> String {
        StateDir::at(self.state()).folder(&PlaceId::new(place))
    }

    /// Ends the stand-in agent of the stage's start, as `flume ack
    /// leased` writes its printed start's lease ended once its program
    /// exits 0.
    fn end_agent(&self, place: &str, stage: &str, start: u32) {
        let held = held_of(self, place);
        let identity = held["stages"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|held| {
                serde_json::from_value::<flume_seams::Identity>(held["start"]["identity"].clone())
                    .ok()
            })
            .find(|identity| identity.stage == stage && identity.start == start)
            .unwrap_or_else(|| panic!("no start {start} of {stage} in {place}"));
        let lease = flume::profiles::terminal::printed::lease_path(&self.folder(place), &identity);
        std::fs::create_dir_all(lease.parent().expect("a folder")).expect("the lease's folder");
        std::fs::write(lease, "{\"ended\":0}\n").expect("the lease");
    }

    /// What the host's flume host has said so far.
    fn flume_host_said(&self) -> String {
        self.flume_host
            .borrow()
            .as_ref()
            .map(common::flume_host::FlumeHost::said)
            .unwrap_or_default()
    }

    /// How many times the host's flume host has said a settle of `place`,
    /// run in the place's own task, ended.
    fn flume_host_settles_of(&self, place: &str) -> usize {
        let line = format!("flume host: settled {place} in its own task");
        self.flume_host_said()
            .lines()
            .filter(|said| *said == line)
            .count()
    }

    /// Waits, at most `within`, until the host's flume host says a settle
    /// of `place` in the place's own task ended more than `after` times
    /// and `moved` reads the place's state moved on, as its own settle
    /// leaves it once the watch on an agent's exit wakes it
    /// (an-agent-lives-until-its-machine-sends-its-exit). That settle's
    /// steps of the place's base are then taken. It reads only what flume
    /// host says and what its settle leaves, at each read, and runs no
    /// command that settles the place, since flume host passes over a
    /// place whose settle another command runs. Panics with what flume
    /// host said where `within` passes first.
    fn until_flume_host_settled(
        &self,
        place: &str,
        after: usize,
        moved: impl Fn() -> bool,
        within: Duration,
    ) {
        let until = std::time::Instant::now() + within;
        while self.flume_host_settles_of(place) <= after || !moved() {
            assert!(
                std::time::Instant::now() < until,
                "flume host settled {place} no more within {within:?}: {}",
                self.flume_host_said()
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// Waits, at most `within`, until the host's flume host has said no
    /// settle of `place` ended for twice the time that it gathers changes
    /// in, so no pass that an earlier settle asked for is still to come.
    fn until_flume_host_rests(&self, place: &str, within: Duration) {
        let until = std::time::Instant::now() + within;
        let (mut settles, mut since) = (0, std::time::Instant::now());
        while since.elapsed() < flume::resident::GATHER * 2 {
            assert!(
                std::time::Instant::now() < until,
                "flume host settled {place} on past {within:?}: {}",
                self.flume_host_said()
            );
            std::thread::sleep(Duration::from_millis(50));
            let now = self.flume_host_settles_of(place);
            if now != settles {
                (settles, since) = (now, std::time::Instant::now());
            }
        }
    }
}

/// A scratch repository bound to `git-worktree` and the merge queue
/// `queue`, none where it is none.
fn repository(label: &str, queue: Option<&str>) -> Repository {
    let repository = Repository::new(label);
    let mut binding = "[profiles]\nplace = \"git-worktree\"\n".to_string();
    if let Some(queue) = queue {
        binding.push_str(&format!("merge_queue = \"{queue}\"\n"));
    }
    repository.write(".config/flume.toml", &binding);
    repository.commit("the binding");
    repository
}

/// A declaration the launch carries, beside its prompt: `change` with
/// construct, code and verify, and `fix` with code, each stage's agent
/// the stand-in and its deliverable commits; `fix` lands where `lands`.
fn kinds_file(host: &Host, lands: bool) -> String {
    let dir = host.scratch.path("kinds");
    std::fs::create_dir_all(dir.join("prompts")).expect("the kinds' folder");
    std::fs::write(
        dir.join("prompts/work.md"),
        "Do the work of the {{kind}} {{name}} in {{place}}. {{#words}}You are started again with these words: {{words}} {{/words}}To stop short: {{needs}}\n",
    )
    .expect("the prompt");
    let stage = |kind: &str, name: &str| {
        format!(
            "[[kinds.{kind}.stages]]\nname = \"{name}\"\nprompt = \"prompts/work.md\"\ndeliverables = [\"commits\"]\nagents = [{{ program = \"{STAND_IN}\" }}]\n\n"
        )
    };
    let text = format!(
        "[kinds.change]\nversion = 1\nbranch = \"change\"\nstarts_unready = false\nlands = false\n\n{}{}{}[kinds.fix]\nversion = 1\nbranch = \"fix\"\nstarts_unready = true\nlands = {lands}\n\n{}",
        stage("change", "construct"),
        stage("change", "code"),
        stage("change", "verify"),
        stage("fix", "code"),
    );
    let file = dir.join("kinds.toml");
    std::fs::write(&file, text).expect("the declaration");
    file.to_string_lossy().into_owned()
}

/// The one place a status or a launch answers.
fn the_place(answer: &Answer) -> &flume_core::PlaceStatus {
    match answer {
        Answer::Launched { place } => place,
        Answer::Status { places, .. } if places.len() == 1 => &places[0],
        other => panic!("one place's answer: {other:?}"),
    }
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

#[test]
fn the_same_answer_through_the_command_line_and_the_core() {
    // Status through flume's binary is the answer of the one core that
    // holds the place, flume host's, as its socket gives it to any surface.
    // A core of another process has no such answer: that an agent said it
    // started, and when the watch settled, are in flume host's memory alone
    // (each-surface-answers-from-one-core-in-one-form-that-only-gains-fields,
    // reads-go-through-the-resident).
    let host = Host::new("same-answer");
    let repository = repository("same-answer", None);
    let kinds = kinds_file(&host, false);
    let launched = host.stand_in(
        &repository.dir,
        &[
            "launch", "--kind", "fix", "--name", "one", "--kinds", &kinds, "--json",
        ],
        &[],
    );
    assert_eq!(launched.code, 0, "{}", launched.text);
    let place = host.place_of(&repository, "fix--one");
    let state = host.scratch.path("state");
    let socket = flume::served::socket_from(|name| match name {
        "XDG_STATE_HOME" => Some(state.clone().into_os_string()),
        common::resident::USER_SCRATCH => Some(host.user.clone().into_os_string()),
        _ => None,
    })
    .expect("flume host's socket");
    let asked = flume::served::Asked {
        place: Some(place.clone()),
        ..flume::served::Asked::default()
    };
    let core = || -> Answer {
        let document = flume::served::status_at(&socket, &asked).expect("flume host's answer");
        serde_json::from_str(&document).expect("an answer's JSON")
    };
    // The place can move on between two reads, so the command's answer is
    // read between two of the core's that are the same.
    let until = std::time::Instant::now() + Duration::from_secs(20);
    let (ran, own) = loop {
        let before = core();
        let ran = host.flume(&repository.dir, &["status", &place, "--json"], &[]);
        assert_eq!(ran.code, 0, "{}", ran.text);
        if core() == before {
            break (ran, before);
        }
        assert!(
            std::time::Instant::now() < until,
            "the place never stood still"
        );
    };
    assert_eq!(the_place(&own).place, PlaceId::new(&place));
    assert_eq!(ran.answer(), own);
    let person = host.flume(&repository.dir, &["status", &place], &[]);
    assert_eq!(person.code, 0);
    assert!(
        person.text.starts_with(&format!("{place}: fix@1")),
        "{}",
        person.text
    );
}

#[test]
fn a_watch_over_a_scratch_repository() {
    // Over a scratch repository, a caller's settle with a bound steps the
    // submitted place's base, and status gives the host's watch with its
    // bound, when its newest settle began and when it ended, and says the
    // places where something is pending settle
    // (a-settle-reads-only-the-places-where-something-is-pending). flume
    // host hears the code agent's exit and settles the place by itself,
    // submitting it and stepping the base, so the caller's settle begins
    // only once that settle ended, as flume host passes over a place whose
    // settle another command runs (settling's "flume host settles each
    // pending place in its own task"). flume host follows the submitted
    // place's repository, so it can settle again at any moment, before or
    // after the caller: the bound of its own watch is the caller's, the
    // steps are counted at least, and status is read once it rests. That
    // one settle steps each base once is the engine's scenario "one settle
    // of a caller's watch".
    let mut host = Host::new("settle-every");
    host.every = "2m";
    let repository = repository("settle-every", Some(HOLDING_QUEUE));
    let kinds = kinds_file(&host, true);
    let log = host.scratch.path("queue.log");
    let log = log.to_string_lossy();
    let env = [(QUEUE_LOG, log.as_ref())];
    let launched = host.stand_in(
        &repository.dir,
        &[
            "launch", "--kind", "fix", "--name", "one", "--kinds", &kinds, "--json",
        ],
        &env,
    );
    assert_eq!(launched.code, 0, "{}", launched.text);
    let place = host.place_of(&repository, "fix--one");
    commit_in(&place, "code.txt");
    let settles = host.flume_host_settles_of(&place);
    host.end_agent(&place, "code", 1);
    let record = || std::fs::read_to_string(host.scratch.path("queue.log")).unwrap_or_default();
    host.until_flume_host_settled(
        &place,
        settles,
        || record().lines().any(|line| line == "submit fix/one"),
        Duration::from_secs(30),
    );
    let steps = || {
        record()
            .lines()
            .filter(|line| line.starts_with("step "))
            .count()
    };
    let before = steps();
    let began = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("the clock")
        .as_secs();
    let watched = host.stand_in(
        &repository.dir,
        &["settle", "--every", "2m", "--json"],
        &env,
    );
    assert_eq!(watched.code, 0, "{}", watched.text);
    assert!(steps() > before, "the watch's steps: {}", record());
    assert!(record().ends_with("step main\n"), "{}", record());
    host.until_flume_host_rests(&place, Duration::from_secs(30));
    let status = host.stand_in(&repository.dir, &["status", "--json"], &env);
    assert_eq!(status.code, 0, "{}", status.text);
    let watch = &status.json()["status"]["host"];
    assert_eq!(
        watch["watch"],
        json!({"bound": {"seconds": 120}}),
        "{watch}"
    );
    let settled_at = watch["watch_settled"].as_u64().expect("watch_settled");
    assert!(
        (began..began + 60).contains(&settled_at),
        "the watch settled at {settled_at}, the settle began at {began}"
    );
    let ended_at = watch["watch_ended"].as_u64().expect("watch_ended");
    assert!(
        ended_at >= settled_at,
        "the watch's settle ended at {ended_at}, before it began at {settled_at}"
    );
    assert!(watch.get("watch_lapsed").is_none(), "{watch}");
    let person = host.stand_in(&repository.dir, &["status"], &env);
    assert!(
        person.text.contains(
            "a caller keeps watch: the places where something is pending settle every 2m, last at "
        ),
        "{}",
        person.text
    );
}

#[test]
fn a_launchs_stall_bound() {
    // A launch's stall bound kept on the place, and one in a wrong form
    // refused.
    let host = Host::new("stall-bound");
    let repository = repository("stall-bound", None);
    let kinds = kinds_file(&host, false);
    let launched = host.stand_in(
        &repository.dir,
        &[
            "launch",
            "--kind",
            "change",
            "--name",
            "one",
            "--kinds",
            &kinds,
            "--stall-after",
            "30m",
            "--json",
        ],
        &[],
    );
    assert_eq!(launched.code, 0, "{}", launched.text);
    let place = host.place_of(&repository, "change--one");
    assert_eq!(held_of(&host, &place)["stall_after"], 30 * 60);
    let no_time = host.stand_in(
        &repository.dir,
        &[
            "launch",
            "--kind",
            "change",
            "--name",
            "two",
            "--kinds",
            &kinds,
            "--stall-after",
            "soon",
            "--json",
        ],
        &[],
    );
    assert_eq!(no_time.code, 1, "{}", no_time.text);
    assert!(no_time.text.contains("soon is no time"), "{}", no_time.text);
}

/// Moves the place's current stage on: its agent commits and its session
/// ends, and a settle starts the next.
fn deliver(host: &Host, dir: &Path, place: &str, stage: &str) {
    commit_in(place, &format!("{stage}.txt"));
    host.end_agent(place, stage, 1);
    let settled = host.stand_in(dir, &["settle", place, "--json"], &[]);
    assert_eq!(settled.code, 0, "{}", settled.text);
}

/// Every file under `dir` and its bytes.
fn files_under(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut found = vec![];
    let mut todo = vec![dir.to_path_buf()];
    while let Some(dir) = todo.pop() {
        for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                todo.push(path);
            } else {
                found.push((path.clone(), std::fs::read(&path).unwrap_or_default()));
            }
        }
    }
    found.sort();
    found
}

/// Every file under `dir` and its bytes, once a running flume host is done
/// with the work it had: no file changed for a second. Panics, naming what
/// still changed, where that takes more than 30 seconds.
fn files_once_quiet(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let until = std::time::Instant::now() + Duration::from_secs(30);
    let mut found = files_under(dir);
    let mut since = std::time::Instant::now();
    while since.elapsed() < Duration::from_secs(1) {
        std::thread::sleep(Duration::from_millis(100));
        let now = files_under(dir);
        if now == found {
            continue;
        }
        let moved = now.iter().filter(|file| !found.contains(file));
        let moved: Vec<&PathBuf> = moved.map(|(path, _)| path).collect();
        assert!(
            std::time::Instant::now() < until,
            "flume host still writes after 30 seconds: {moved:?}"
        );
        found = now;
        since = std::time::Instant::now();
    }
    found
}

#[test]
fn status_over_mcp() {
    // A scripted MCP session initializes `flume mcp`, lists its tools and
    // calls `status`: the tool's result is the JSON `flume status --json`
    // gives over the same state, and nothing is written
    // (each-surface-answers-from-one-core-in-one-form-that-only-gains-fields).
    // The server and the test's flume host are each of no version, as a
    // build in a checkout is, so the release each call reads from flume
    // host's hello refuses none: the requirement "An MCP server not older
    // answers as before" (an-older-flume-mcp-server-refuses-each-call).
    let host = Host::new("mcp");
    let repository = repository("mcp", None);
    let kinds = kinds_file(&host, false);
    let launched = host.stand_in(
        &repository.dir,
        &[
            "launch", "--kind", "fix", "--name", "one", "--kinds", &kinds, "--json",
        ],
        &[],
    );
    assert_eq!(launched.code, 0, "{}", launched.text);
    let place = host.place_of(&repository, "fix--one");
    // flume host goes on with the launch's work for a moment after its answer.
    let before = files_once_quiet(&host.state());
    let status = host.flume(&repository.dir, &["status", &place, "--json"], &[]);
    let every = host.flume(&repository.dir, &["status", "--json"], &[]);

    let requests = [
        serde_json::json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "test", "version": "1"}}}),
        serde_json::json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
        serde_json::json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}),
        serde_json::json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": "status", "arguments": {"place": place}}}),
        serde_json::json!({"jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": {"name": "status", "arguments": {}}}),
        serde_json::json!({"jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": {"name": "status", "arguments": {"place": "/nowhere/places/fix--none"}}}),
        serde_json::json!({"jsonrpc": "2.0", "id": 6, "method": "settle"}),
    ];
    let input: String = requests
        .iter()
        .map(|request| format!("{request}\n"))
        .collect();
    let mut child = host
        .command(Path::new(env!("CARGO_BIN_EXE_flume")), &repository.dir, &[])
        .arg("mcp")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("flume mcp runs");
    child
        .stdin
        .take()
        .expect("its input")
        .write_all(input.as_bytes())
        .expect("the session written");
    let output = child.wait_with_output().expect("flume mcp ends");
    assert!(output.status.success());
    let replies: Vec<Value> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|line| serde_json::from_str(line).expect("a JSON-RPC reply"))
        .collect();
    assert_eq!(replies.len(), 6, "one reply a request: {replies:?}");
    assert_eq!(replies[0]["id"], 1);
    assert_eq!(replies[0]["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(replies[0]["result"]["serverInfo"]["name"], "flume");
    assert_eq!(
        replies[0]["result"]["serverInfo"]["version"], "",
        "the server's package names no version"
    );
    let tools = replies[1]["result"]["tools"].as_array().expect("the tools");
    assert_eq!(tools[0]["name"], "status");
    let text = |reply: &Value| {
        reply["result"]["content"][0]["text"]
            .as_str()
            .expect("the tool's text")
            .to_string()
    };
    assert_eq!(text(&replies[2]), status.text.trim());
    assert_eq!(replies[2]["result"]["isError"], false);
    assert_eq!(text(&replies[3]), every.text.trim());
    assert_eq!(replies[4]["result"]["isError"], true);
    assert_eq!(replies[5]["error"]["code"], -32601);
    assert_eq!(files_under(&host.state()), before, "status over MCP wrote");
}

#[test]
fn a_flume_reads_its_version_beside_its_executable() {
    // A copy of the built flume beside a `flume.version` of 9.8.7 answers
    // `initialize` naming 9.8.7, run directly and through a link in
    // another folder; a copy beside one of the prerelease 0.45.3-pre.2
    // names it, as weir-resident reads a version; a copy beside no
    // `flume.version`, and beside one of 9.8, names none
    // (a-tool-reads-its-version-from-the-package-that-installed-it).
    let host = Host::new("version");
    let served = |flume: &Path| -> Value {
        let mut child = host
            .command(flume, &host.scratch.root, &[])
            .arg("mcp")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .expect("flume mcp runs");
        let initialize = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "test", "version": "1"}}});
        child
            .stdin
            .take()
            .expect("its input")
            .write_all(format!("{initialize}\n").as_bytes())
            .expect("the session written");
        let output = child.wait_with_output().expect("flume mcp ends");
        assert!(output.status.success(), "{output:?}");
        let reply: Value = serde_json::from_slice(&output.stdout).expect("a JSON-RPC reply");
        reply["result"]["serverInfo"]["version"].clone()
    };
    let copy = |folder: &str| -> PathBuf {
        let package = host.scratch.path(folder);
        std::fs::create_dir_all(&package).expect("the package's folder");
        let flume = package.join("flume");
        std::fs::copy(env!("CARGO_BIN_EXE_flume"), &flume).expect("the binary copied");
        flume
    };

    let flume = copy("package");
    std::fs::write(flume.with_file_name("flume.version"), "9.8.7\n").expect("the version");
    assert_eq!(served(&flume), "9.8.7", "run directly");

    let bin = host.scratch.path("bin");
    std::fs::create_dir_all(&bin).expect("the link's folder");
    std::os::unix::fs::symlink(&flume, bin.join("flume")).expect("the link");
    assert_eq!(served(&bin.join("flume")), "9.8.7", "run through a link");

    let prerelease = copy("prerelease");
    std::fs::write(prerelease.with_file_name("flume.version"), "0.45.3-pre.2\n")
        .expect("the version");
    assert_eq!(served(&prerelease), "0.45.3-pre.2", "a prerelease");

    let bare = copy("bare");
    assert_eq!(served(&bare), "", "no flume.version");
    std::fs::write(bare.with_file_name("flume.version"), "9.8\n").expect("the version");
    assert_eq!(served(&bare), "", "a flume.version of 9.8");
}

/// A copy of the built flume in the folder `folder` of `host`'s scratch,
/// beside a `flume.version` that holds `version` and a line break, or
/// beside none.
fn flume_copy(host: &Host, folder: &str, version: Option<&str>) -> PathBuf {
    let package = host.scratch.path(folder);
    std::fs::create_dir_all(&package).expect("the package's folder");
    let flume = package.join("flume");
    std::fs::copy(env!("CARGO_BIN_EXE_flume"), &flume).expect("the binary copied");
    if let Some(version) = version {
        std::fs::write(package.join("flume.version"), format!("{version}\n")).expect("the version");
    }
    flume
}

/// `flume host --every 1h` of the program `flume` in `host`'s
/// environment.
fn flume_host_of(host: &Host, flume: &Path) -> Command {
    let mut command = host.command(flume, &host.scratch.root, &[]);
    command.args(["host", "--every", common::flume_host::EVERY]);
    command
}

/// flume host of the program `flume`, served through weir-resident's kit
/// in `host`'s environment until it is stopped, the folder of its socket
/// `user` made again, since each served flume host takes it away at its
/// end.
fn flume_host_served(host: &Host, user: &Path, flume: &Path) -> common::flume_host::FlumeHost {
    std::fs::create_dir_all(user).expect("the folder of flume host's socket");
    common::flume_host::FlumeHost::serve(
        flume_host_of(host, flume),
        user.to_path_buf(),
        weir_resident::kit::LIMIT,
    )
}

/// What a flume host that is to end by itself did, run to its end through
/// weir-resident's kit within the kit's limit, as a run that does not end
/// fails its test (a-leaked-child-fails-its-test): its exit code, what it
/// printed and what it said on its error stream, its log.
struct HostEnded {
    code: Option<i32>,
    text: String,
    log: String,
}

/// `command` run to its end through weir-resident's kit.
fn host_ended(command: Command) -> HostEnded {
    use weir_resident::children::{Call, Halt};
    use weir_resident::kit::{self, Setup};
    kit::run(Setup::default(), |kit| async move {
        let children = kit.children().await;
        let ended = children
            .output(
                Call::new("flume host", command, kit::LIMIT),
                &Halt::default(),
            )
            .await
            .expect("flume host runs");
        assert!(ended.stopped.is_none(), "flume host ran to its limit");
        HostEnded {
            code: ended.status.and_then(|status| status.code()),
            text: String::from_utf8_lossy(&ended.stdout).into_owned(),
            log: String::from_utf8_lossy(&ended.stderr).into_owned(),
        }
    })
}

/// The words of a line of a resident's run after its time, where the line
/// starts with that time in UTC to the second and a space, as
/// `2026-12-12T05:53:31Z ` (a-resident-writes-why-it-ends).
fn after_its_time(line: &str) -> Option<&str> {
    let (at, words) = line.split_once(' ')?;
    let form = "dddd-dd-ddTdd:dd:ddZ";
    (at.len() == form.len()
        && at.bytes().zip(form.bytes()).all(|(byte, of)| match of {
            b'd' => byte.is_ascii_digit(),
            of => byte == of,
        }))
    .then_some(words)
}

/// Whether anything answers on flume host's socket in `host`'s
/// environment, the folder of the socket `user`.
fn answers_on_its_socket(host: &Host, user: &Path) -> bool {
    let state = host.scratch.path("state").into_os_string();
    let user = user.as_os_str().to_os_string();
    let socket = flume::served::socket_from(|name| match name {
        "XDG_STATE_HOME" => Some(state.clone()),
        "FLUME_USER_SCRATCH" => Some(user.clone()),
        _ => None,
    })
    .expect("flume host's socket's path");
    std::os::unix::net::UnixStream::connect(socket).is_ok()
}

#[test]
fn an_older_flume_starts_no_flume_host() {
    // flume host keeps the record of the newest version that has run as
    // it, `resident/newest` in flume's state folder, through
    // weir-resident's run: a flume host of no version writes none, and
    // each of a version raises it, a prerelease below its release
    // (the versioning spec's "A newer version, then a prerelease of it").
    // Then a flume older than the record, of a version, a prerelease or
    // none, starts no flume host: it says why in one line naming the
    // record's version and file, binds no socket and exits non-zero
    // ("An older version, a prerelease and no version"); and so does one
    // whose record does not read ("A record that does not read")
    // (an-older-client-never-ends-a-newer-resident,
    // a-tool-reads-its-version-from-the-package-that-installed-it).
    let user = common::resident::user_scratch();
    let host = Host::with_no_flume_host("older", &user);
    let record = host.state().join("resident").join("newest");
    let newest = || std::fs::read_to_string(&record).ok();
    let none = flume_copy(&host, "none", None);
    let prerelease = flume_copy(&host, "prerelease", Some("2.0.0-pre.1"));
    let two = flume_copy(&host, "two", Some("2.0.0"));
    let one = flume_copy(&host, "one", Some("1.0.0"));

    flume_host_served(&host, &user, &none).stop();
    assert_eq!(
        newest(),
        None,
        "a flume host of no version writes no record"
    );
    flume_host_served(&host, &user, &prerelease).stop();
    let raised = newest().expect("the record of 2.0.0-pre.1");
    assert!(
        raised.starts_with("format: weir-newest/1\n")
            && raised.contains("\nversion: 2.0.0-pre.1\n"),
        "{raised}"
    );
    flume_host_served(&host, &user, &two).stop();
    let raised = newest().expect("the record of 2.0.0");
    assert!(raised.contains("\nversion: 2.0.0\n"), "{raised}");

    for (flume, own) in [
        (&one, "1.0.0"),
        (&prerelease, "2.0.0-pre.1"),
        (&none, "no version"),
    ] {
        let ended = host_ended(flume_host_of(&host, flume));
        assert_eq!(ended.code, Some(1), "{own}: {}{}", ended.text, ended.log);
        assert_eq!(ended.text, "", "{own}: the log alone says why");
        let line = ended.log.lines().last().unwrap_or_default();
        let words = after_its_time(line).unwrap_or_else(|| panic!("{own}: {line}"));
        assert!(
            words.starts_with("flume host: starts no resident: ")
                && words.contains("older than 2.0.0")
                && words.contains(&record.display().to_string()),
            "{own}: {line}"
        );
        assert!(
            !answers_on_its_socket(&host, &user),
            "{own}: its socket answers"
        );
        assert_eq!(
            newest().as_deref(),
            Some(raised.as_str()),
            "{own}: the record is as it was"
        );
    }

    std::fs::write(&record, "version: 2.0.0\n").expect("a record of no format line");
    let ended = host_ended(flume_host_of(&host, &two));
    assert_eq!(ended.code, Some(1), "{}{}", ended.text, ended.log);
    let line = ended.log.lines().last().unwrap_or_default();
    assert!(
        line.contains("starts no resident: ")
            && line.contains(&format!("the record {} does not read", record.display())),
        "{line}"
    );
    assert!(!answers_on_its_socket(&host, &user), "its socket answers");
}

#[test]
fn flume_host_stops_while_its_merge_queue_is_silent() {
    // settling's flume host stopped while its merge queue is silent: a
    // status ask of a repository whose merge queue's host is silent, one
    // that answers its hello alone, and a SIGTERM ends flume host within
    // launchd's 20 seconds, its log saying why
    // (no-wait-on-another-tool-holds-a-resident-past-its-bounds,
    // a-resident-writes-why-it-ends).
    let user = common::resident::user_scratch();
    let host = Host::with_no_flume_host("silent", &user);
    let repository = repository("silent", Some(silent_queue::PROFILE));
    let state = host.scratch.path("state");
    let of_the_test = |name: &str| match name {
        "XDG_STATE_HOME" => Some(state.clone().into_os_string()),
        common::resident::USER_SCRATCH => Some(user.clone().into_os_string()),
        _ => None,
    };
    std::fs::create_dir_all(&user).expect("the folder of the sockets");
    let held = silent_queue::serve(&state, &user);
    let mut command = flume_host_of(&host, Path::new(env!("CARGO_BIN_EXE_flume")));
    command.env(silent_queue::USER_SCRATCH, &user);
    let served =
        common::flume_host::FlumeHost::serve(command, user.clone(), weir_resident::kit::LIMIT);

    let socket = flume::served::socket_from(of_the_test).expect("flume host's socket");
    let asked = flume::served::Asked {
        repositories: vec![repository.dir.to_string_lossy().into_owned()],
        ..flume::served::Asked::default()
    };
    let asking = std::thread::spawn(move || flume::served::status_at(&socket, &asked));
    let ask = held
        .recv_timeout(Duration::from_secs(30))
        .expect("flume host asks its merge queue's host");
    assert_eq!(ask["ask"], "overview", "the ask that it holds");
    let sent = std::time::Instant::now();
    let log = served.stop();
    let took = sent.elapsed();
    assert!(
        took < Duration::from_secs(10),
        "it ended after {took:?}: {log}"
    );
    let last = log.lines().last().unwrap_or_default();
    assert_eq!(
        after_its_time(last),
        Some("flume host: ends: signal SIGTERM"),
        "{log}"
    );
    let _ = asking
        .join()
        .expect("the client's ask ends with flume host");
}

/// settling's "A real flume host that is stopped": the stop of the program
/// itself writes the end, so the next run reads it in the store.
#[test]
fn a_stopped_flume_host_leaves_the_end_of_its_watch() {
    let user = common::resident::user_scratch();
    let host = Host::with_no_flume_host("watch-end", &user);
    let flume = Path::new(env!("CARGO_BIN_EXE_flume"));
    let now = || {
        let since = std::time::SystemTime::UNIX_EPOCH.elapsed();
        since.expect("the host's clock").as_secs()
    };
    // What the watches of flume host say, in order, once it holds `count`.
    let watches = |count: usize| {
        let until = std::time::Instant::now() + Duration::from_secs(30);
        loop {
            let read = host.drives().host_records().own_records(0);
            let read = read.expect("the records of the host's store");
            let of_watches: Vec<(String, Value)> = read
                .iter()
                .map(|(_, event)| (event.name().to_string(), event.args()))
                .filter(|(name, _)| name.contains("Watch"))
                .collect();
            if of_watches.len() >= count {
                return of_watches;
            }
            assert!(
                std::time::Instant::now() < until,
                "{count} records of a watch did not come: {of_watches:?}"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    };
    let names = |of: &[(String, Value)]| -> Vec<String> {
        of.iter().map(|(name, _)| name.clone()).collect()
    };

    let first = flume_host_served(&host, &user, flume);
    let begun = watches(1);
    assert_eq!(names(&begun), ["v1.WatchStarted"]);
    assert!(begun[0].1["by"].is_null(), "flume's own: {begun:?}");
    let before = now();
    first.stop();
    let after = now();

    // The next run's first look begins a watch after that end. A run that is
    // killed writes none, so the run after it begins one with no end before.
    let second = flume_host_served(&host, &user, flume);
    let read = watches(3);
    let ended = ["v1.WatchStarted", "v1.WatchFinished", "v1.WatchStarted"];
    assert_eq!(names(&read), ended);
    let at = read[1].1["at"].as_str().and_then(rfc3339_read);
    let at = at.unwrap_or_else(|| panic!("the time of the end: {read:?}"));
    assert!((before..=after).contains(&at), "{before} {at} {after}");
    second.kill();
    let third = flume_host_served(&host, &user, flume);
    let read = watches(4);
    assert_eq!(names(&read[3..]), ["v1.WatchStarted"]);
    third.stop();
}

#[test]
fn flume_host_writes_why_it_ends() {
    // flume host ends its run through weir-resident's: its log's last line
    // is its time in UTC and why it ends, the signal or the error, and its
    // mark `resident/run` goes, with no `stopped` line (the command-line
    // spec's "Ended by its service manager" and "Ended by an error"); a
    // run killed with no line leaves its mark, and the next start says so
    // first ("A run killed with no line") (a-resident-writes-why-it-ends).
    let user = common::resident::user_scratch();
    let host = Host::with_no_flume_host("ends", &user);
    let flume = Path::new(env!("CARGO_BIN_EXE_flume"));
    let mark = host.state().join("resident").join("run");

    let log = flume_host_served(&host, &user, flume).stop();
    let last = log.lines().last().unwrap_or_default();
    assert_eq!(
        after_its_time(last),
        Some("flume host: ends: signal SIGTERM"),
        "{log}"
    );
    assert!(
        !log.lines()
            .any(|line| line.trim_end().ends_with("flume host: stopped")),
        "{log}"
    );
    assert!(!mark.exists(), "the mark stays after a SIGTERM");

    let killed = flume_host_served(&host, &user, flume);
    let pid = killed.pid();
    let log = killed.kill();
    assert!(!log.contains(": ends: "), "a killed run wrote why: {log}");
    assert!(mark.exists(), "a killed run's mark goes");
    let again = flume_host_served(&host, &user, flume);
    let log = again.stop();
    let last_run = log
        .lines()
        .position(|line| {
            line.contains(&format!("the last run, of no version, pid {pid}, "))
                && line.contains("ended with no line")
        })
        .unwrap_or_else(|| panic!("no line for the last run: {log}"));
    let serves = log
        .lines()
        .position(|line| line.contains("serves status on"))
        .unwrap_or_else(|| panic!("no line that serves: {log}"));
    assert!(last_run < serves, "{log}");
    assert!(!mark.exists(), "the mark stays after a SIGTERM");

    let data = host.data();
    let _ = std::fs::remove_dir_all(&data);
    std::fs::create_dir_all(data.parent().expect("the data folder's parent"))
        .expect("the data folder's parent");
    std::fs::write(&data, "").expect("a data folder that is a file");
    let ended = host_ended(flume_host_of(&host, flume));
    assert_eq!(ended.code, Some(1), "{}{}", ended.text, ended.log);
    let last = ended.log.lines().last().unwrap_or_default();
    let words = after_its_time(last).unwrap_or_else(|| panic!("{}", ended.log));
    assert!(
        words.starts_with("flume host: ends: error: ") && words.contains("flume_host"),
        "{}",
        ended.log
    );
    assert!(ended.text.starts_with("refused: "), "{}", ended.text);
    assert!(!mark.exists(), "the mark stays after an error");
}

/// A host holding the fix named one, launched under the printed command
/// over a scratch repository, its code agent not yet said started; the
/// repository and the place's location.
fn one_unstarted_fix(label: &str) -> (Host, Repository, String) {
    let host = Host::new(label);
    let repository = repository(label, None);
    let kinds = kinds_file(&host, false);
    let program = format!("program={UNSTARTED}");
    let launched = host.stand_in(
        &repository.dir,
        &[
            "launch", "--kind", "fix", "--name", "one", "--kinds", &kinds, "--agent", &program,
            "--json",
        ],
        &[],
    );
    assert_eq!(launched.code, 0, "{}", launched.text);
    let place = host.place_of(&repository, "fix--one");
    (host, repository, place)
}

#[test]
fn the_list_through_the_command_line_and_the_core() {
    // `flume list --json` is the core's own list over the same state
    // (each-surface-answers-from-one-core-in-one-form-that-only-gains-fields).
    let (host, repository, _) = one_unstarted_fix("list-same");
    let ran = host.flume(&repository.dir, &["list", "--json"], &[]);
    assert_eq!(ran.code, 0, "{}", ran.text);
    let core = core_over(
        &host.state(),
        HostConfig::default(),
        None,
        BuiltIn::with_login(
            common::direct(&host.state()),
            &[("HOME", &host.home().to_string_lossy())],
        ),
    )
    .expect("the core over the same state")
    .with_drives(host.drives());
    assert_eq!(ran.answer(), core.list(false));
    let ran = host.flume(&repository.dir, &["list", "--all", "--json"], &[]);
    assert_eq!(ran.code, 0, "{}", ran.text);
    assert_eq!(ran.answer(), core.list(true));
}

#[test]
fn the_clone_through_the_command_line_and_the_core() {
    // The command-line spec's "The clone through the command line and the
    // core" and "A repository the host keeps no clone of": `flume clone
    // acme/atlas --json`, run outside any repository on a host whose
    // managed layer names a scratch root of clones holding a bare clone of
    // acme/atlas, is the core's own read of it over the same state and
    // configuration, its folder `<root>/acme/atlas`; acme/gone, which the
    // host keeps no clone of, is an answer with every field written as
    // null; each exits 0
    // (each-surface-answers-from-one-core-in-one-form-that-only-gains-fields,
    // flume-hosts-clone-is-the-hosts-one-clone-of-a-repository).
    let host = Host::new("clone-read");
    let root = host.scratch.path("clones");
    let remote = Repository::new("clone-read-remote");
    remote.write("README.md", "atlas\n");
    remote.commit("the first commit");
    let bare = root.join("acme/atlas/atlas.git");
    git(
        &host.scratch.root,
        &[
            "clone",
            "--quiet",
            "--bare",
            &remote.dir.to_string_lossy(),
            &bare.to_string_lossy(),
        ],
    );
    host.configure(&format!("[host]\nclones = \"{}\"\n", root.display()));
    let ran = host.flume(&host.scratch.root, &["clone", "acme/atlas", "--json"], &[]);
    assert_eq!(ran.code, 0, "{}", ran.text);
    let configuration = HostConfig::read(&host.scratch.path("config/flume/config.toml"))
        .expect("the host's configuration");
    let core = core_over(
        &host.state(),
        configuration,
        None,
        BuiltIn::with_login(
            common::direct(&host.state()),
            &[("HOME", &host.home().to_string_lossy())],
        ),
    )
    .expect("the core over the same state");
    let answer = ran.answer();
    assert_eq!(answer, core.clone_of("acme/atlas"));
    let Answer::CloneRead(clone) = &answer else {
        panic!("the clone of acme/atlas: {answer:?}");
    };
    assert_eq!(
        clone.folder.as_deref(),
        Some(&*root.join("acme/atlas").to_string_lossy()),
        "{}",
        ran.text
    );
    let ran = host.flume(&host.scratch.root, &["clone", "acme/gone", "--json"], &[]);
    assert_eq!(ran.code, 0, "{}", ran.text);
    assert_eq!(
        ran.json(),
        json!({"clone": {"repository": "acme/gone", "folder": null, "fetched": null, "copies": null}})
    );
}

/// The place's state as flume's stores hold it, as JSON.
fn held_of(host: &Host, place: &str) -> Value {
    let held = common::held::held_in(&host.state(), host.drives(), place);
    serde_json::to_value(held.expect("the place")).expect("the state as JSON")
}

/// A wait's or an inbox's answer, its exit and its JSON as one value.
fn answered(ran: &Ran, code: i32) -> Value {
    assert_eq!(ran.code, code, "{}", ran.text);
    ran.json()
}

#[test]
fn a_wait_exits_by_its_outcome() {
    // A wait exits 3 while still waiting, 0 once delivered and read
    // again, 2 when ended short, and 1 when refused.
    let host = Host::new("wait-exits");
    let repository = repository("wait-exits", None);
    let kinds = kinds_file(&host, false);
    let launched = host.stand_in(
        &repository.dir,
        &[
            "launch",
            "--kind",
            "change",
            "--name",
            "one",
            "--kinds",
            &kinds,
            "--recipient",
            "ops",
            "--json",
        ],
        &[],
    );
    assert_eq!(launched.code, 0, "{}", launched.text);
    let place = host.place_of(&repository, "change--one");
    let wait = |stage: &str, confirm: bool| {
        let mut args = vec![
            "wait",
            "change--one",
            "--stage",
            stage,
            "--recipient",
            "ops",
            "--timeout",
            "1s",
            "--json",
        ];
        if confirm {
            args.push("--confirm");
        }
        host.stand_in(&repository.dir, &args, &[])
    };
    let waiting = answered(&wait("construct", false), 3);
    assert!(waiting["waited"]["end"].is_null(), "{waiting}");
    assert_eq!(waiting["waited"]["recipient"], "ops");

    deliver(&host, &repository.dir, &place, "construct");
    // The wait hands the end over to ops with its delivery key and, confirming
    // on receipt, moves ops's position past it, so the next wait reads it
    // (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it,
    // a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
    let delivered = answered(&wait("construct", true), 0);
    let end = &delivered["waited"]["end"];
    assert_eq!(delivered["waited"]["delivered"], true, "{delivered}");
    assert_eq!(end["state"], "delivered", "{delivered}");
    assert!(
        end["delivery"]
            .as_str()
            .is_some_and(|key| key.starts_with("change--one/")
                && key.ends_with("/stage/construct/1/delivered")),
        "the end's delivery key: {delivered}"
    );
    assert_eq!(end["deliveries"][0]["recipient"], "ops", "{delivered}");
    assert_eq!(end["deliveries"][0]["by"], "wait", "{delivered}");
    assert!(
        end["confirmed"]
            .as_array()
            .is_some_and(|confirmed| confirmed
                .iter()
                .any(|confirmed| confirmed["recipient"] == "ops")),
        "the end not confirmed by ops: {delivered}"
    );
    assert!(
        delivered["waited"].get("left_owed").is_none(),
        "{delivered}"
    );
    let read = answered(&wait("construct", false), 0);
    assert_eq!(read["waited"]["delivered"], false, "{read}");
    assert_eq!(read["waited"]["end"]["delivery"], end["delivery"], "{read}");
    let person = host.stand_in(
        &repository.dir,
        &[
            "wait",
            "change--one",
            "--stage",
            "construct",
            "--recipient",
            "ops",
        ],
        &[],
    );
    assert_eq!(person.code, 0, "{}", person.text);
    assert!(
        person.text.contains("construct delivered for ops"),
        "{}",
        person.text
    );

    let held = held_of(&host, &place);
    let start: StartHeld =
        serde_json::from_value(held["stages"][1]["start"].clone()).expect("code's start");
    let needs = host.stand_in(
        &repository.dir,
        &["needs", "which design?", "--json"],
        &[
            ("FLUME_AGENT", &start.identity.to_string()),
            ("FLUME_SECRET", &start.secret.0),
        ],
    );
    assert_eq!(needs.code, 0, "{}", needs.text);
    let short = answered(&wait("code", false), 2);
    assert_eq!(short["waited"]["end"]["state"], "ended_short", "{short}");
    assert_eq!(short["waited"]["end"]["end"]["words"], "which design?");

    let none = answered(
        &host.stand_in(
            &repository.dir,
            &[
                "wait",
                "change--none",
                "--submission",
                "--recipient",
                "ops",
                "--json",
            ],
            &[],
        ),
        1,
    );
    assert!(none["refused"].is_object(), "{none}");
    let unlanded = answered(
        &host.stand_in(
            &repository.dir,
            &[
                "wait",
                "change--one",
                "--submission",
                "--recipient",
                "ops",
                "--json",
            ],
            &[],
        ),
        1,
    );
    assert!(
        unlanded["refused"]["refusal"]["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("does not land")),
        "{unlanded}"
    );
    let unnamed = host.stand_in(&repository.dir, &["wait", "change--one"], &[]);
    assert_eq!(unnamed.code, 2, "{}", unnamed.text);
}

#[test]
fn a_wake_of_a_roles_address() {
    // The host's source acme declares the planner's run in its roles file, of
    // its own kind `planner`, locked; `flume wake` launches it once in its
    // address's stream, named `<stream>-<role>`, answers the run that stands
    // after, refuses an address no source declares and a name that is no
    // address, each saying why, and the run's inbox collects for its address.
    let host = Host::new("wake");
    let repository = Repository::new("wake");
    repository.write(
        ".config/flume.toml",
        "[profiles]\nplace = \"git-worktree\"\n",
    );
    repository.commit("the binding");
    let acme = kinds_dir_of(&host, "acme");
    write_package(&acme, "planner", 1, false, "Read what is pending for you");
    let roles = host.scratch.path("state/acme/roles.toml");
    std::fs::create_dir_all(roles.parent().unwrap()).expect("the roles file's directory");
    std::fs::write(
        &roles,
        format!(
            "[roles.\"east/planner\"]\nrepository = \"{}\"\nkind = \"planner\"\npriority = 5\n",
            repository.name()
        ),
    )
    .expect("the roles file");
    std::fs::create_dir_all(sources_of(&host)).expect("the sources directory");
    std::fs::write(
        sources_of(&host).join("acme.toml"),
        format!(
            "kinds_dir = \"{}\"\nroles = \"{}\"\n",
            acme.display(),
            roles.display()
        ),
    )
    .expect("the source's file");
    host.configure("[streams.east]\n");
    answered(
        &host.flume(
            &repository.dir,
            &["kinds", "lock", "--host", "acme/planner@1", "--json"],
            &[],
        ),
        0,
    );

    let woke = answered(
        &host.stand_in(&repository.dir, &["wake", "east/planner", "--json"], &[]),
        0,
    );
    assert_eq!(woke["woken"]["woke"], "launched", "{woke}");
    assert_eq!(woke["woken"]["address"], "east/planner", "{woke}");
    let run = &woke["woken"]["place"];
    assert_eq!(run["role"], "east/planner", "{woke}");
    assert_eq!(run["kind"], "planner");
    assert_eq!(run["identity"], "acme/planner@1", "{woke}");
    assert_eq!(run["stream"]["name"], "east", "{woke}");
    assert_eq!(run["name"], "east-planner", "{woke}");
    assert_eq!(run["base"], "main", "the repository's default branch");
    assert_eq!(run["priority"], 5);
    assert_eq!(run["recipients"], serde_json::json!([]));
    let place = host.place_of(&repository, "planner--east-planner");
    assert_eq!(run["place"], place.as_str());

    let again = answered(
        &host.stand_in(&repository.dir, &["wake", "east/planner", "--json"], &[]),
        0,
    );
    assert_ne!(again["woken"]["woke"], "launched", "{again}");
    assert_eq!(again["woken"]["place"]["place"], place.as_str(), "{again}");
    let person = host.stand_in(&repository.dir, &["wake", "east/planner"], &[]);
    assert_eq!(person.code, 0, "{}", person.text);
    assert!(
        person.text.starts_with("east/planner's run"),
        "{}",
        person.text
    );

    let unnamed = answered(
        &host.stand_in(&repository.dir, &["wake", "east/ops", "--json"], &[]),
        1,
    );
    assert!(
        unnamed["refused"]["refusal"]["reason"]
            .as_str()
            .is_some_and(|reason| reason
                == "east/ops wakes nothing: no source of the host declares east/ops"),
        "{unnamed}"
    );
    let no_address = answered(
        &host.stand_in(&repository.dir, &["wake", "planner", "--json"], &[]),
        1,
    );
    assert!(
        no_address["refused"]["refusal"]["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("<stream>/<role>")),
        "{no_address}"
    );

    let inbox = answered(
        &host.stand_in(
            &repository.dir,
            &["inbox", "--json"],
            &[("FLUME_PLACE", &place)],
        ),
        0,
    );
    assert_eq!(inbox["inbox"]["recipient"], "east/planner", "{inbox}");
}

/// The directory the host's source `source` holds its packages in, a
/// scratch directory of the host's own.
fn kinds_dir_of(host: &Host, source: &str) -> PathBuf {
    host.scratch.path(&format!("packages/{source}"))
}

/// The host's sources directory, beside its configuration.
fn sources_of(host: &Host) -> PathBuf {
    host.scratch.path("config/flume/sources")
}

/// The host's lock of kinds, beside its configuration.
fn host_lock(host: &Host) -> PathBuf {
    host.scratch.path("config/flume/flume.lock")
}

/// Declares the host's source `source` by its file, `kinds_dir` its
/// directory.
fn declare_source(host: &Host, source: &str, kinds_dir: &Path) {
    std::fs::create_dir_all(sources_of(host)).expect("the sources directory");
    std::fs::write(
        sources_of(host).join(format!("{source}.toml")),
        format!("kinds_dir = \"{}\"\n", kinds_dir.display()),
    )
    .expect("the source's file");
}

/// Writes the package `<name>@<version>` in `kinds_dir`: a one-stage
/// kind whose agent is the stand-in and whose deliverable commits, its
/// prompt saying `says`; it lands where `lands`.
fn write_package(kinds_dir: &Path, name: &str, version: u32, lands: bool, says: &str) {
    let dir = kinds_dir.join(format!("{name}@{version}"));
    std::fs::create_dir_all(dir.join("prompts")).expect("the package's directory");
    std::fs::write(
        dir.join("kind.toml"),
        format!(
            "[kinds.{name}]\nversion = {version}\nbranch = \"{name}\"\nstarts_unready = false\nlands = {lands}\n\n\
             [[kinds.{name}.stages]]\nname = \"code\"\nprompt = \"prompts/code.md\"\n\
             deliverables = [\"commits\"]\nagents = [{{ program = \"{STAND_IN}\" }}]\n"
        ),
    )
    .expect("the package's declaration");
    std::fs::write(
        dir.join("prompts/code.md"),
        format!("{says} {{{{name}}}} in {{{{place}}}}. To stop short: {{{{needs}}}}\n"),
    )
    .expect("the package's prompt");
}

/// The hash of the package `<name>@<version>` of `source` in `kinds_dir`,
/// as the kinds profile reads it.
fn hash_of(source: &str, kinds_dir: &Path, name: &str, version: u32) -> String {
    match Weir.read_package(source, &kinds_dir.to_string_lossy(), name, version) {
        PackageRead::Read { package } => package.hash,
        PackageRead::CouldNotRead { reason } => panic!("{name}@{version} not read: {reason}"),
    }
}

/// Each entry of the lock at `path`, `(identity, hash)`, as the kinds
/// profile reads it; none where there is no lock.
fn lock_at(path: &Path) -> Vec<(String, String)> {
    match Weir.read_lock_file(&path.to_string_lossy()) {
        LockRead::None => vec![],
        LockRead::Read { entries } => entries
            .into_iter()
            .map(|entry| (entry.kind.spelled, entry.hash))
            .collect(),
        LockRead::CouldNotRead { reason } => panic!("{} not read: {reason}", path.display()),
    }
}

/// The lock's bytes, none where there is no lock.
fn bytes_of(path: &Path) -> Option<Vec<u8>> {
    std::fs::read(path).ok()
}

/// A host whose source acme holds `review@1` and `lint@1`, with the
/// repository it runs in.
fn acme_host(label: &str) -> (Host, PathBuf) {
    let host = Host::new(label);
    let acme = kinds_dir_of(&host, "acme");
    write_package(&acme, "review", 1, false, "Review");
    write_package(&acme, "lint", 1, false, "Lint");
    declare_source(&host, "acme", &acme);
    (host, acme)
}

/// command-line's "No flume host" of `flume kinds check`: it reads the
/// working copy with no flume host, exits 1 naming the key and the closest
/// one, and 0 with each kind once the key is right, and leaves nothing.
#[test]
fn kinds_check_reads_a_working_copy_with_no_flume_host() {
    let (host, _) = acme_host("kinds-check");
    let repository = repository("kinds-check", None);
    let folder = repository.dir.join("kinds/tidy@1");
    std::fs::create_dir_all(folder.join("prompts")).expect("the package's folder");
    std::fs::write(folder.join("prompts/code.md"), "{{brief}}").expect("its prompt");
    let written = |key: &str| {
        std::fs::write(
            folder.join("kind.toml"),
            format!(
                "[kinds.tidy]\nversion = 1\nbranch = \"tidy\"\n\n[[kinds.tidy.stages]]\nname = \"code\"\nprompt = \"prompts/code.md\"\ndeliverables = [\"commits\"]\nagents = [{{ {key} = \"opus\" }}]\n"
            ),
        )
        .expect("its declaration");
    };
    let check = || host.flume(&repository.dir, &["kinds", "check", "kinds", "--json"], &[]);
    written("modle");
    let refused = check();
    assert_eq!(refused.code, 1, "{}", refused.text);
    assert!(
        refused.text.contains("agents[0].modle") && refused.text.contains("the closest is model"),
        "{}",
        refused.text
    );
    written("model");
    let read = answered(&check(), 0);
    let kinds = read["checked"]["kinds"].as_array().expect("the kinds");
    assert!(kinds.contains(&"repo/tidy@1".into()), "{read}");
    assert!(!host_lock(&host).exists(), "it wrote a lock");
}

#[test]
fn kinds_lock_two_writers_at_once_and_a_removal() {
    // Two `flume kinds lock --host` run at once as two processes, each
    // recording one kind, and both are recorded; then `--remove` twice
    // leaves acme/review@1 alone, the second changing nothing
    // (every-act-of-flume-is-safe-to-repeat).
    let (host, acme) = acme_host("lock-writers");
    let repository = repository("lock-writers", None);
    let flume = Path::new(env!("CARGO_BIN_EXE_flume"));
    host.flume_host(&[]);
    for round in 0..4 {
        let _ = std::fs::remove_file(host_lock(&host));
        let writers: Vec<_> = ["acme/review@1", "acme/lint@1"]
            .into_iter()
            .map(|kind| {
                host.command(flume, &repository.dir, &[])
                    .args(["kinds", "lock", "--host", kind, "--json"])
                    .stdout(std::process::Stdio::null())
                    .spawn()
                    .expect("a writer runs")
            })
            .collect();
        for mut writer in writers {
            assert!(
                writer.wait().expect("a writer's end").success(),
                "round {round}"
            );
        }
        let mut read = lock_at(&host_lock(&host));
        read.sort();
        assert_eq!(
            read,
            vec![
                ("acme/lint@1".to_string(), hash_of("acme", &acme, "lint", 1)),
                (
                    "acme/review@1".to_string(),
                    hash_of("acme", &acme, "review", 1)
                ),
            ],
            "both recorded, round {round}"
        );
    }
    let removed = answered(
        &host.flume(
            &repository.dir,
            &[
                "kinds",
                "lock",
                "--host",
                "--remove",
                "acme/lint@1",
                "--json",
            ],
            &[],
        ),
        0,
    );
    assert_eq!(
        removed["locked"]["removed"],
        serde_json::json!(["acme/lint@1"])
    );
    let after = bytes_of(&host_lock(&host));
    assert_eq!(
        lock_at(&host_lock(&host)),
        vec![(
            "acme/review@1".to_string(),
            hash_of("acme", &acme, "review", 1)
        )]
    );
    std::fs::remove_dir_all(acme.join("lint@1")).expect("lint@1's directory removed");
    let again = host.flume(
        &repository.dir,
        &["kinds", "lock", "--host", "--remove", "acme/lint@1"],
        &[],
    );
    assert_eq!(again.code, 0, "{}", again.text);
    assert_eq!(
        again.text.trim(),
        format!("{} is as it was", host_lock(&host).display())
    );
    assert_eq!(
        bytes_of(&host_lock(&host)),
        after,
        "the second removal changes nothing"
    );
}

#[test]
fn flume_writes_neither_configuration_file() {
    // A launch, its settles, status and its tidy leave both layers' files
    // as they were, their content and their write time
    // (the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it).
    let host = Host::new("neither-file");
    host.configure("[streams.work]\nmax_agents = 4\n");
    host.configure_local("[streams.work]\npriority = 30\n");
    let files = [
        host.scratch.path("config/flume/config.toml"),
        host.scratch.path("config/flume/config.local.toml"),
    ];
    let read = || {
        files
            .iter()
            .map(|file| {
                (
                    std::fs::read(file).expect("the file"),
                    std::fs::metadata(file)
                        .and_then(|meta| meta.modified())
                        .expect("its write time"),
                )
            })
            .collect::<Vec<_>>()
    };
    let before = read();
    let repository = repository("neither-file", None);
    let dir = &repository.dir;
    let kinds = kinds_file(&host, false);
    let launched = host.stand_in(
        dir,
        &[
            "launch", "--kind", "fix", "--name", "one", "--kinds", &kinds, "--stream", "work",
            "--json",
        ],
        &[],
    );
    assert_eq!(launched.code, 0, "{}", launched.text);
    let place = host.place_of(&repository, "fix--one");
    let settled = host.stand_in(dir, &["settle", &place, "--json"], &[]);
    assert_eq!(settled.code, 0, "{}", settled.text);
    let status = host.flume(dir, &["status", "--json"], &[]);
    assert_eq!(status.code, 0, "{}", status.text);
    host.end_agent(&place, "code", 1);
    let dropped = host.stand_in(dir, &["drop", "fix--one", "--json"], &[]);
    assert_eq!(dropped.code, 0, "{}", dropped.text);
    let tidied = host.stand_in(dir, &["tidy", "--json"], &[]);
    assert_eq!(tidied.code, 0, "{}", tidied.text);
    assert!(!Path::new(&place).exists(), "{}", tidied.text);
    assert_eq!(read(), before, "a layer's file was written");
}

/// A local layer that is not taken is said at the top of status until the
/// file is right, and by a command that runs by the settings on its error
/// stream, once, its output its answer alone
/// (the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it).
#[test]
fn a_local_layer_left_out_is_said_until_it_is_right() {
    let host = Host::new("left-out");
    host.configure("[streams.work]\nmax_agents = 4\n");
    host.configure_local("[streams.work]\npriority = 30\nagnets = 3\n");
    let file = host.scratch.path("config/flume/config.local.toml");
    let said = format!(
        "The host's local layer is not taken: flume runs by the managed layer alone until {} is right\n  Line 3, streams.work.agnets: ",
        file.display()
    );
    let dir = host.scratch.root.clone();
    let status = || host.flume(&dir, &["status"], &[]).text;
    let wrong = status();
    assert!(wrong.starts_with(&said), "{wrong}");
    let mut settle = host.command(Path::new(env!("CARGO_BIN_EXE_flume")), &dir, &[]);
    let output = settle
        .args(["settle", "--json"])
        .output()
        .expect("flume runs");
    let errors = String::from_utf8_lossy(&output.stderr);
    assert_eq!(errors.matches(&said).count(), 1, "{errors}");
    let answer = String::from_utf8_lossy(&output.stdout);
    assert!(
        serde_json::from_str::<Value>(answer.trim()).is_ok(),
        "{answer}"
    );
    host.configure_local("[streams.work]\npriority = 30\nmax_agents = 3\n");
    let right = status();
    assert!(!right.contains("not taken"), "{right}");
    assert!(right.contains("streams.work.max_agents = 3"), "{right}");
}

/// `flume launch --kind fix --name <name>` with `agents` over
/// `repository` under the printed command, flume's own binary and its
/// profiles built in, the fix landing nowhere: what the launch answered.
fn launched_with(host: &Host, repository: &Repository, name: &str, agents: &[&str]) -> Ran {
    let kinds = kinds_file(host, false);
    let mut words = vec!["launch", "--kind", "fix", "--name", name, "--kinds", &kinds];
    for agent in agents {
        words.extend(["--agent", agent]);
    }
    words.push("--json");
    host.flume(&repository.dir, &words, &[])
}

/// Nothing made for the refused launch of `fix--<name>` on `host`: no
/// place stands on disk, and none of that name is listed
/// (a-launch-makes-one-place-whole-or-leaves-nothing).
fn nothing_made_of(host: &Host, repository: &Repository, name: &str) {
    let place = host.place_of(repository, &format!("fix--{name}"));
    assert!(!Path::new(&place).exists(), "{place} was made");
    let listed = host.flume(&repository.dir, &["list", "--all", "--json"], &[]);
    assert!(
        !listed.text.contains(&format!("fix--{name}")),
        "the refused place is listed: {}",
        listed.text
    );
}

/// The refusal a launch answered.
fn refusal_of(ran: &Ran) -> String {
    ran.answer()
        .refusal()
        .map(str::to_string)
        .unwrap_or_else(|| panic!("a refusal: {}", ran.text))
}

/// The ref `origin/HEAD` names in the repository git runs in at `dir`,
/// empty where it is not set.
fn origin_head_at(dir: &Path) -> String {
    git(
        dir,
        &[
            "for-each-ref",
            "--format=%(symref)",
            "refs/remotes/origin/HEAD",
        ],
    )
}

/// A repository made by `git init` and bound to `git-worktree`, its `main`
/// pushed to a new bare remote it names as `origin`: no `origin/HEAD`, as
/// a push leaves it. The repository and its remote.
fn pushed(label: &str) -> (Repository, PathBuf) {
    let repository = repository(label, None);
    let remote = repository.scratch.path("pushed.git");
    git(
        &repository.scratch.root,
        &[
            "init",
            "--quiet",
            "--bare",
            "--initial-branch=main",
            &remote.to_string_lossy(),
        ],
    );
    repository.git(&["remote", "add", "origin", &remote.to_string_lossy()]);
    repository.git(&["push", "--quiet", "origin", "main"]);
    assert_eq!(
        origin_head_at(&repository.dir),
        "",
        "origin/HEAD set by the push"
    );
    (repository, remote)
}

#[test]
fn a_launch_naming_no_base_records_the_default_branch() {
    // The command-line spec's "A bare repository's HEAD on a branch never
    // made", "A repository made by git init and a push" and "A default
    // branch that cannot be recorded": a launch naming no base records the
    // default branch the copy lacks, and is refused naming the command
    // that records it where it cannot
    // (a-host-fetches-only-for-an-act-even-under-load).
    let host = Host::new("default-base");
    let kinds = kinds_file(&host, false);
    let program = format!("program={UNSTARTED}");
    let launch = |dir: &Path, name: &str| {
        host.stand_in(
            dir,
            &[
                "launch", "--kind", "fix", "--name", name, "--kinds", &kinds, "--agent", &program,
                "--json",
            ],
            &[],
        )
    };

    let origin = repository("default-bare", None);
    let remote = origin.bare_remote();
    let origins = git(&remote, &["rev-parse", "main"]);
    let container = common::Container::of(&remote, Scratch::new("default-bare"));
    for name in ["one", "two"] {
        let ran = launch(&container.dir, name);
        assert_eq!(ran.code, 0, "{}", ran.text);
        let answer = ran.answer();
        let place = the_place(&answer);
        assert_eq!(place.base, "main", "the place {name}'s base");
        assert_eq!(
            container.git(&["rev-parse", &format!("refs/heads/{}", place.branch)]),
            origins,
            "the place {name}'s branch, cut from origin's main"
        );
    }

    let (made, remote) = pushed("default-pushed");
    let ran = launch(&made.dir, "one");
    assert_eq!(ran.code, 0, "{}", ran.text);
    let answer = ran.answer();
    let place = the_place(&answer);
    assert_eq!(place.base, "main", "the place's base");
    assert_eq!(
        made.git(&["rev-parse", &format!("refs/heads/{}", place.branch)]),
        git(&remote, &["rev-parse", "main"]),
        "the place's branch, cut from origin's main"
    );
    assert_eq!(
        origin_head_at(&made.dir),
        "refs/remotes/origin/main",
        "origin/HEAD as the launch recorded it"
    );

    let (unreached, _) = pushed("default-unreached");
    let nothing = unreached.scratch.path("nothing");
    std::fs::create_dir_all(&nothing).expect("the unreachable origin");
    unreached.git(&["remote", "set-url", "origin", &nothing.to_string_lossy()]);
    let ran = launch(&unreached.dir, "unrecorded");
    assert_eq!(ran.code, 1, "{}", ran.text);
    let reason = refusal_of(&ran);
    let common = unreached
        .dir
        .join(".git")
        .canonicalize()
        .expect("the git directory");
    assert!(
        reason.contains(&format!(
            "git -C {} remote set-head origin <branch>",
            common.display()
        )),
        "the refusal names no command that records it: {reason}"
    );
    assert!(
        reason.contains("fatal"),
        "the refusal gives no git words: {reason}"
    );
    assert_eq!(origin_head_at(&unreached.dir), "", "origin/HEAD set");
    nothing_made_of(&host, &unreached, "unrecorded");
}

#[test]
fn a_launch_naming_amp_is_taken_and_refused_a_model() {
    // The agent-programs spec's "A program the common profile binds,
    // given nothing": the launch is taken, the place stands and its
    // stage's program is amp from the launch. Then "The same program given
    // a model": refused naming amp, the stage, the launch and that its
    // entry names no way to give a model, and nothing is made.
    let host = Host::of_flume("amp-taken");
    let repository = repository("amp-taken", None);
    let ran = launched_with(&host, &repository, "one", &["program=amp"]);
    assert_eq!(ran.code, 0, "{}", ran.text);
    let place = host.place_of(&repository, "fix--one");
    assert!(Path::new(&place).exists(), "{place} does not stand");
    let launched = ran.json();
    let agent = &launched["launched"]["place"]["agent"];
    assert_eq!(agent["program"], "amp", "{launched}");
    assert_eq!(
        agent["settings"]["from"]["program"],
        json!({"layer": "launch", "value": "amp"}),
        "{launched}"
    );

    let ran = launched_with(&host, &repository, "two", &["program=amp", "model=opus"]);
    assert_eq!(ran.code, 1, "{}", ran.text);
    let reason = refusal_of(&ran);
    for named in [
        "`amp`",
        "`code`",
        "`launch`",
        "`opus`",
        "names no way to give it a model",
    ] {
        assert!(reason.contains(named), "{named}: {reason}");
    }
    nothing_made_of(&host, &repository, "two");
}

#[test]
fn a_launch_naming_a_program_with_no_entry_is_refused() {
    // The agent-programs spec's "A program with no entry": the launch is
    // refused naming nonesuch, the stage and the launch, and nothing is
    // made.
    let host = Host::new("no-entry");
    let repository = repository("no-entry", None);
    let ran = launched_with(&host, &repository, "one", &["program=nonesuch"]);
    assert_eq!(ran.code, 1, "{}", ran.text);
    let reason = refusal_of(&ran);
    for named in ["nonesuch", "code", "launch"] {
        assert!(reason.contains(named), "{named}: {reason}");
    }
    nothing_made_of(&host, &repository, "one");
}

#[test]
fn open_under_the_printed_command() {
    // The printed command holds no session a person can be shown, refused
    // in its JSON, needing no repository.
    let host = Host::new("open-printed");
    host.configure("[streams.work]\nmax_agents = 1\n");
    let ran = host.flume(&host.home(), &["open", "work", "--json"], &[]);
    assert_ne!(ran.code, 0, "{}", ran.text);
    let reason = ran
        .answer()
        .refusal()
        .map(str::to_string)
        .unwrap_or_else(|| panic!("open answered {}", ran.text));
    assert!(
        reason.contains("the printed command holds no session a person can be shown"),
        "{reason}"
    );
}

#[test]
fn a_readers_place_collected_through_the_binary() {
    // command-line's "A reader's place collected": a fix launched for
    // `boomdrive` and `ops`, dropped; an inbox naming it as `boomdrive` gives
    // its ends, `over/dropped` among them, each handed to `boomdrive` by the
    // inbox and owed to it; a second, with `--confirm`, gives them again and
    // moves `boomdrive`'s position to the last one's number; a third gives
    // nothing
    // (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
    let host = Host::new("reader-place");
    let repository = repository("reader-place", None);
    let dir = &repository.dir;
    let kinds = kinds_file(&host, false);
    let launched = host.stand_in(
        dir,
        &[
            "launch",
            "--kind",
            "fix",
            "--name",
            "one",
            "--kinds",
            &kinds,
            "--recipient",
            "boomdrive",
            "--recipient",
            "ops",
            "--json",
        ],
        &[],
    );
    assert_eq!(launched.code, 0, "{}", launched.text);
    let status = answered(
        &host.stand_in(dir, &["status", "fix--one", "--json"], &[]),
        0,
    );
    assert_eq!(
        status["status"]["places"][0]["recipients"],
        json!(["boomdrive", "ops"]),
        "{status}"
    );
    let place = host.place_of(&repository, "fix--one");
    host.end_agent(&place, "code", 1);
    let dropped = host.stand_in(dir, &["drop", "fix--one", "--json"], &[]);
    assert_eq!(dropped.code, 0, "{}", dropped.text);
    let inbox = |confirm: bool| {
        let mut args = vec!["inbox", "fix--one", "--recipient", "boomdrive", "--json"];
        if confirm {
            args.push("--confirm");
        }
        answered(&host.stand_in(dir, &args, &[]), 0)
    };
    let first = inbox(false);
    let ends = first["inbox"]["ends"].as_array().expect("ends").clone();
    assert!(
        ends.iter().any(|end| end["end"]["over"] == "dropped"),
        "no over/dropped: {first}"
    );
    for end in &ends {
        assert!(
            end["end"]["deliveries"]
                .as_array()
                .is_some_and(|handed| handed
                    .iter()
                    .any(|handed| handed["recipient"] == "boomdrive" && handed["by"] == "inbox")),
            "an end not handed to boomdrive by the inbox: {first}"
        );
        assert!(
            end["end"]["pending_for"]
                .as_array()
                .is_some_and(|pending| pending.contains(&json!("boomdrive"))),
            "an end not owed to boomdrive: {first}"
        );
    }
    let second = inbox(true);
    let again = second["inbox"]["ends"].as_array().expect("ends");
    assert_eq!(
        again
            .iter()
            .map(|end| end["end"]["delivery"].clone())
            .collect::<Vec<_>>(),
        ends.iter()
            .map(|end| end["end"]["delivery"].clone())
            .collect::<Vec<_>>(),
        "the second gives them again: {second}"
    );
    assert!(
        second["inbox"]["left_owed"].is_null(),
        "left owed: {second}"
    );
    let last = again
        .iter()
        .filter_map(|end| end["end"]["number"].as_u64())
        .max()
        .unwrap_or_else(|| panic!("no number: {second}"));
    for end in again {
        assert_eq!(end["confirmed"], true, "{second}");
        assert!(
            end["end"]["confirmed"]
                .as_array()
                .is_some_and(|confirmed| confirmed
                    .iter()
                    .any(|confirmed| confirmed["recipient"] == "boomdrive")),
            "an end boomdrive's position did not pass: {second}"
        );
    }
    // A key at the position, confirmed again, writes nothing and answers
    // where the position stands.
    let read = answered(
        &host.stand_in(
            dir,
            &["confirm", "--recipient", "boomdrive", "--json"]
                .iter()
                .copied()
                .chain(
                    again
                        .iter()
                        .filter_map(|end| end["end"]["delivery"].as_str())
                        .take(1),
                )
                .collect::<Vec<_>>(),
            &[],
        ),
        0,
    );
    assert_eq!(
        read["confirmed"]["position"]["number"].as_u64(),
        Some(last),
        "boomdrive's position at the last one's number: {read}"
    );
    let third = inbox(false);
    assert_eq!(third["inbox"]["ends"], json!([]), "{third}");
}

#[test]
fn a_read_after_a_position_through_the_binary() {
    // command-line's "A read after a position through the binary": the
    // managed layer naming `runner` a reader with storage of its own, a fix
    // launched for `runner` dropped, and `flume inbox --recipient runner
    // --after 0 --json` run twice on a host that serves `local` alone, each
    // giving the end `over/dropped` with its number in `local`'s store, the
    // drive `local` and the last number read and exiting 0, and status giving
    // no hand-over to `runner`
    // (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position,
    // a-reader-keeps-its-own-position).
    let host = Host::new("read-after");
    host.configure("[host]\nreaders_with_storage = [\"runner\"]\n");
    let repository = repository("read-after", None);
    let dir = &repository.dir;
    let kinds = kinds_file(&host, false);
    let launched = host.stand_in(
        dir,
        &[
            "launch",
            "--kind",
            "fix",
            "--name",
            "one",
            "--kinds",
            &kinds,
            "--recipient",
            "runner",
            "--json",
        ],
        &[],
    );
    assert_eq!(launched.code, 0, "{}", launched.text);
    let place = host.place_of(&repository, "fix--one");
    host.end_agent(&place, "code", 1);
    let dropped = host.stand_in(dir, &["drop", "fix--one", "--json"], &[]);
    assert_eq!(dropped.code, 0, "{}", dropped.text);
    let read = || {
        answered(
            &host.stand_in(
                dir,
                &["inbox", "--recipient", "runner", "--after", "0", "--json"],
                &[],
            ),
            0,
        )
    };
    let first = read();
    let deliveries = first["read_after"]["deliveries"]
        .as_array()
        .unwrap_or_else(|| panic!("no deliveries: {first}"));
    let dropped_end = deliveries
        .iter()
        .find(|delivery| {
            delivery["key"]
                .as_str()
                .is_some_and(|key| key.starts_with("fix--one/") && key.ends_with("/over/dropped"))
        })
        .unwrap_or_else(|| panic!("no over/dropped: {first}"));
    let number = dropped_end["number"]
        .as_u64()
        .unwrap_or_else(|| panic!("no number: {first}"));
    let last = first["read_after"]["last"]
        .as_u64()
        .unwrap_or_else(|| panic!("no last number: {first}"));
    assert!(number >= 1 && number <= last, "{first}");
    assert_eq!(first["read_after"]["recipient"], "runner", "{first}");
    assert_eq!(first["read_after"]["drive"], "local", "{first}");
    assert_eq!(dropped_end["drive"], "local", "{first}");
    let second = read();
    assert_eq!(second, first, "the second read");
    // `runner` keeps its own position, so the dropped place is owed to no
    // one and is tidied; status gives no end with a hand-over to `runner`,
    // since the reads hand nothing over (a-reader-keeps-its-own-position).
    let status = answered(&host.stand_in(dir, &["status", "--json"], &[]), 0);
    let places = status["status"]["places"]
        .as_array()
        .unwrap_or_else(|| panic!("no places in status: {status}"));
    assert!(
        places
            .iter()
            .filter_map(|place| place["ends"].as_array())
            .flatten()
            .filter_map(|end| end["deliveries"].as_array())
            .flatten()
            .all(|handover| handover["recipient"] != "runner"),
        "a hand-over to runner: {status}"
    );
    assert!(
        !host.state().join("deliveries.json").exists(),
        "a document of deliveries in the state directory"
    );
}

#[test]
fn a_read_of_launches_and_ends_through_the_binary() {
    // command-line's "A read of launches and ends through the binary": a fix
    // launched over a scratch repository and dropped, and `flume launches
    // --after 0 --json` run twice on a host that serves `local` alone, each
    // giving the drive `local`, the fix's launch with its kind, branch and
    // base, then its end `dropped` with no commit, each with its number in
    // `local`'s store, the end's number as `last`, and exiting 0; the second
    // answer the first's (a-reader-keeps-its-own-position).
    let host = Host::new("launches");
    let repository = repository("launches", None);
    let dir = &repository.dir;
    let kinds = kinds_file(&host, false);
    let launched = host.stand_in(
        dir,
        &[
            "launch", "--kind", "fix", "--name", "one", "--kinds", &kinds, "--json",
        ],
        &[],
    );
    assert_eq!(launched.code, 0, "{}", launched.text);
    let place = host.place_of(&repository, "fix--one");
    host.end_agent(&place, "code", 1);
    let dropped = host.stand_in(dir, &["drop", "fix--one", "--json"], &[]);
    assert_eq!(dropped.code, 0, "{}", dropped.text);
    let store = host.drives().store(LOCAL_DRIVE);
    let held = store.launches(0).expect("the store's launches and ends");
    let numbers: Vec<u64> = held.iter().map(|numbered| numbered.number).collect();
    assert_eq!(numbers.len(), 2, "the store's launches and ends: {held:?}");
    let facts = store
        .places()
        .expect("the store's places")
        .into_iter()
        .find(|facts| facts.launch.name == "one")
        .expect("the fix's place in the store");
    let read = || {
        answered(
            &host.stand_in(dir, &["launches", "--after", "0", "--json"], &[]),
            0,
        )
    };
    let first = read();
    let answer = &first["launches"];
    assert_eq!(answer["drive"], "local", "{first}");
    assert_eq!(answer["after"], 0, "{first}");
    assert_eq!(
        answer["launches"],
        json!([
            {
                "number": numbers[0],
                "place": facts.id,
                "launch": serde_json::to_value(&facts.launch).expect("the launch's JSON"),
            },
            {
                "number": numbers[1],
                "place": facts.id,
                "end": {
                    "outcome": "dropped",
                    "commit": null,
                    "ended_at": facts.ended.as_ref().expect("the fix's end").ended_at,
                    "reason": "its caller dropped it",
                },
            },
        ]),
        "{first}"
    );
    assert!(
        facts.launch.kind.contains("fix") && facts.launch.branch.ends_with("one"),
        "{facts:?}"
    );
    assert!(!facts.launch.base.is_empty(), "{facts:?}");
    assert_eq!(answer["last"], numbers[1], "{first}");
    assert_eq!(read(), first, "the second read");
}

#[test]
fn launches_help_names_after_and_drive() {
    // command-line's "The help, and no --after": `flume launches --help`
    // names `--after` and `--drive` and says that the read records nothing;
    // `flume launches` with no `--after` is refused naming `--after`,
    // exiting non-zero and reading nothing.
    let host = Host::new("launches-help");
    let repository = repository("launches-help", None);
    let dir = &repository.dir;
    let help = host.stand_in(dir, &["launches", "--help"], &[]);
    assert_eq!(help.code, 0, "{}", help.text);
    let words = help.text.split_whitespace().collect::<Vec<_>>().join(" ");
    for said in [
        "--after <NUMBER>",
        "--drive <DRIVE>",
        "past a reader's own position in a drive's store",
        "It records nothing",
    ] {
        assert!(words.contains(said), "the help says no {said}: {words}");
    }
    let refused = host.stand_in(dir, &["launches", "--json"], &[]);
    assert_ne!(refused.code, 0, "{}", refused.text);
    assert!(refused.text.contains("--after"), "{}", refused.text);
    assert!(
        !refused.text.contains("\"launches\""),
        "a read answered: {}",
        refused.text
    );
}

#[test]
fn after_is_refused_beside_a_place_or_confirm() {
    // `--after` beside a place or beside `--confirm` is refused naming
    // `--after`, exiting non-zero.
    let host = Host::new("after-refused");
    let repository = repository("after-refused", None);
    let dir = &repository.dir;
    for args in [
        &["inbox", "fix--one", "--after", "0", "--json"][..],
        &["inbox", "--after", "0", "--confirm", "--json"][..],
    ] {
        let ran = host.stand_in(dir, args, &[]);
        assert_ne!(ran.code, 0, "{args:?}: {}", ran.text);
        assert!(ran.text.contains("--after"), "{args:?}: {}", ran.text);
    }
    assert!(
        !host.state().join("deliveries.json").exists(),
        "the host's deliveries written by a refusal"
    );
}

#[test]
fn a_key_confirmed_through_the_binary() {
    // command-line's "A key confirmed through the binary" and deliveries' "An
    // end confirmed through the binary": the keys the inbox gives of a
    // dropped fix, `over/dropped`'s among them, confirmed twice as
    // `boomdrive`, each moving its position with when, then each at the
    // position, writing nothing, with the position and when it moved there;
    // the state directory holds no document of deliveries, and the next
    // inbox gives nothing
    // (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it,
    // a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
    let host = Host::new("confirm-key");
    let repository = repository("confirm-key", None);
    let dir = &repository.dir;
    let kinds = kinds_file(&host, false);
    let launched = host.stand_in(
        dir,
        &[
            "launch",
            "--kind",
            "fix",
            "--name",
            "one",
            "--kinds",
            &kinds,
            "--recipient",
            "boomdrive",
            "--json",
        ],
        &[],
    );
    assert_eq!(launched.code, 0, "{}", launched.text);
    let place = host.place_of(&repository, "fix--one");
    host.end_agent(&place, "code", 1);
    let dropped = host.stand_in(dir, &["drop", "fix--one", "--json"], &[]);
    assert_eq!(dropped.code, 0, "{}", dropped.text);
    let inbox = || {
        answered(
            &host.stand_in(
                dir,
                &["inbox", "fix--one", "--recipient", "boomdrive", "--json"],
                &[],
            ),
            0,
        )
    };
    let collected = inbox();
    // The keys in the order of the numbers that the inbox gives their
    // deliveries. No order of its ends is promised, and a confirm of a key
    // delivers each delivery up to that key's number.
    let mut numbered: Vec<(u64, String)> = collected["inbox"]["ends"]
        .as_array()
        .expect("ends")
        .iter()
        .map(|end| {
            let number = end["end"]["number"]
                .as_u64()
                .unwrap_or_else(|| panic!("an end with no delivery number: {collected}"));
            let key = end["end"]["delivery"]
                .as_str()
                .unwrap_or_else(|| panic!("an end with no delivery key: {collected}"));
            (number, key.to_string())
        })
        .collect();
    numbered.sort();
    let keys: Vec<String> = numbered.into_iter().map(|(_, key)| key).collect();
    assert!(
        keys.iter()
            .any(|key| key.starts_with("fix--one/") && key.ends_with("/over/dropped")),
        "{collected}"
    );
    let confirm = || {
        let mut args = vec!["confirm"];
        args.extend(keys.iter().map(String::as_str));
        args.extend(["--recipient", "boomdrive", "--json"]);
        answered(&host.stand_in(dir, &args, &[]), 0)
    };
    let first = confirm();
    assert_eq!(first["confirmed"]["recipient"], "boomdrive", "{first}");
    let confirmed = first["confirmed"]["confirmed"].as_array().expect("keys");
    assert_eq!(confirmed.len(), keys.len(), "{first}");
    for (key, answer) in keys.iter().zip(confirmed) {
        assert_eq!(answer["key"], key.as_str(), "{first}");
        assert_eq!(answer["moved"], true, "{first}");
        assert_eq!(answer["before"], false, "{first}");
        assert!(answer["at"].as_u64().is_some(), "{first}");
    }
    let position = &first["confirmed"]["position"];
    assert_eq!(
        position["key"],
        keys.last().expect("a key").as_str(),
        "boomdrive's position at the last key: {first}"
    );
    assert!(position["number"].as_u64().is_some(), "{first}");
    assert_eq!(
        position["at"],
        confirmed.last().expect("a key")["at"],
        "when the position moved: {first}"
    );
    let second = confirm();
    for (first, again) in confirmed
        .iter()
        .zip(second["confirmed"]["confirmed"].as_array().expect("keys"))
    {
        assert_eq!(again["moved"], false, "{second}");
        assert_eq!(again["before"], true, "{second}");
        assert_eq!(again["key"], first["key"], "{second}");
    }
    assert_eq!(
        second["confirmed"]["position"], *position,
        "the position and when it moved there: {second}"
    );
    assert!(
        !host.state().join("deliveries.json").exists(),
        "a document of deliveries in the state directory"
    );
    let next = inbox();
    assert_eq!(next["inbox"]["ends"], json!([]), "{next}");
    let everywhere = answered(
        &host.stand_in(dir, &["inbox", "--recipient", "boomdrive", "--json"], &[]),
        0,
    );
    assert_eq!(everywhere["inbox"]["ends"], json!([]), "{everywhere}");
    assert_eq!(everywhere["inbox"]["messages"], json!([]), "{everywhere}");
}
#[test]
fn an_inbox_reads_no_document_an_earlier_release_left() {
    // deliveries' "A document an earlier release left": the scratch state
    // directory holds a `deliveries.json` that owes an end to `ops`, and
    // `flume inbox --recipient ops` gives nothing owed, the file as it was,
    // since a breaking release starts with no state and converts none.
    let host = Host::new("inbox-earlier");
    let repository = repository("inbox-earlier", None);
    let dir = &repository.dir;
    let earlier = json!({
        "version": 3,
        "document": {
            "of": "deliveries",
            "records": [{
                "format": "weir-delivery/2",
                "key": "fix--one/0a1b2c3d/stage/code/1/delivered",
                "number": 1,
                "readers": ["ops"],
                "message": "flume: fix--one code delivered",
                "recorded_at": "2026-11-08T15:02:00Z",
                "expires_at": "2026-11-15T15:02:00Z",
            }],
        },
    })
    .to_string();
    let file = host.state().join("deliveries.json");
    std::fs::create_dir_all(host.state()).expect("the state directory");
    std::fs::write(&file, &earlier).expect("the earlier document");
    let read = answered(
        &host.stand_in(dir, &["inbox", "--recipient", "ops", "--json"], &[]),
        0,
    );
    assert_eq!(read["inbox"]["ends"], json!([]), "{read}");
    assert_eq!(read["inbox"]["messages"], json!([]), "{read}");
    assert_eq!(
        std::fs::read_to_string(&file).expect("the document"),
        earlier,
        "the document an earlier release left, as it was"
    );
}

#[test]
fn an_answer_naming_no_decision() {
    // A statechart kind launched over a scratch repository: `flume
    // answer` naming a region whose state carries no decision exits
    // non-zero naming it, and status of the place gives no answer.
    let host = Host::new("answer");
    let repository = repository("answer", None);
    let dir = host.scratch.path("statechart");
    std::fs::create_dir_all(dir.join("prompts")).expect("the kinds' folder");
    std::fs::write(
        dir.join("prompts/work.md"),
        "Do the work of {{name}} in {{place}}. To stop short: {{needs}}\n",
    )
    .expect("the prompt");
    let declaration = dir.join("kinds.toml");
    std::fs::write(
        &declaration,
        format!(
            r#"[kinds.one]
title = "One stage"

[kinds.one.regions.main]
initial = "work"

[kinds.one.regions.main.states.work]
machine = "stage"
params = {{ agents = [{{ program = "{STAND_IN}" }}], deliverables = ["commits"], prompt = "prompts/work.md" }}
transitions = [{{ when = {{ final = "passed" }}, to = "done" }}]

[kinds.one.regions.main.states.done]
final = true
"#
        ),
    )
    .expect("the declaration");
    let kinds = declaration.to_string_lossy().into_owned();
    let launched = host.stand_in(
        &repository.dir,
        &[
            "launch", "--kind", "one", "--name", "a", "--kinds", &kinds, "--json",
        ],
        &[],
    );
    assert_eq!(launched.code, 0, "{}", launched.text);
    let place = host.place_of(&repository, "one--a");
    let ran = host.flume(&repository.dir, &["answer", &place, "main", "retry"], &[]);
    assert_ne!(ran.code, 0, "{}", ran.text);
    assert!(
        ran.text.contains("main") && ran.text.contains("no decision"),
        "the refusal names not the region: {}",
        ran.text
    );
    let status = host.flume(&repository.dir, &["status", &place, "--json"], &[]);
    assert_eq!(status.code, 0, "{}", status.text);
    let answer = status.answer();
    let chart = the_place(&answer)
        .statechart
        .as_ref()
        .expect("status gives the place's statechart");
    assert!(chart.answers.is_empty(), "{:?}", chart.answers);
}

#[test]
fn a_callers_acts_reach_the_core_through_the_binary() {
    // A caller's priority, and a done refused, each a command of its own
    // process, the stand-in flume whose core runs the stand-in's agents, over
    // a change it launched: the priority acted in its JSON, exiting 0, and the
    // done refused naming the place, exiting 1, as the printed command ends no
    // agent a person runs. What each act does is its scenarios' and its words
    // command_line's.
    let host = Host::new("acts");
    let repository = repository("acts", None);
    let kinds = kinds_file(&host, false);
    let launched = host.stand_in(
        &repository.dir,
        &[
            "launch", "--kind", "change", "--name", "one", "--kinds", &kinds, "--json",
        ],
        &[],
    );
    assert_eq!(launched.code, 0, "{}", launched.text);
    let place = host.place_of(&repository, "change--one");
    let raised = answered(
        &host.stand_in(
            &repository.dir,
            &["priority", "change--one", "5", "--json"],
            &[],
        ),
        0,
    );
    assert_eq!(raised["acted"]["act"], "priority", "{raised}");
    assert_eq!(raised["acted"]["place"], place.as_str(), "{raised}");
    let refused = answered(
        &host.stand_in(
            &repository.dir,
            &["done", "change--one", "--force", "--json"],
            &[],
        ),
        1,
    );
    let reason = refused["refused"]["refusal"]["reason"]
        .as_str()
        .unwrap_or_default();
    assert!(reason.contains("ends where a person ran it"), "{refused}");
}

#[test]
fn host_attach_refuses_a_host_toml_a_person_wrote() {
    // "Each account's host.toml lies in flume's configuration folder":
    // the binary finds each account's host.toml under
    // $XDG_CONFIG_HOME/flume/accounts, refuses one a person wrote, naming
    // it, and sends nothing, so the listener at the cloud's port takes no
    // connection and the file is left as it is.
    let host = Host::new("attach-person");
    let file = host.scratch.path("config/flume/accounts/acct-1/host.toml");
    std::fs::create_dir_all(file.parent().expect("the account's folder"))
        .expect("the account's folder");
    let written = "# the host's own notes\nhost_id = \"mine\"\n";
    std::fs::write(&file, written).expect("a person's host.toml");
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a port on the loopback");
    listener
        .set_nonblocking(true)
        .expect("the listener does not block");
    let port = listener.local_addr().expect("the listener's port").port();
    let cloud = format!("http://127.0.0.1:{port}");
    let ran = host.flume(
        &host.scratch.root,
        &[
            "host",
            "attach",
            "--cloud",
            &cloud,
            "bda1.acct-1.code-7f3a.c2VjcmV0",
            "--json",
        ],
        &[],
    );
    assert_eq!(ran.code, 1, "{}", ran.text);
    let reason = ran
        .answer()
        .refusal()
        .map(str::to_string)
        .unwrap_or_else(|| panic!("a refusal: {}", ran.text));
    assert!(
        reason.contains(&file.display().to_string()),
        "{reason} names {}",
        file.display()
    );
    assert!(
        matches!(listener.accept(), Err(error) if error.kind() == std::io::ErrorKind::WouldBlock),
        "the listener took a connection"
    );
    assert_eq!(std::fs::read_to_string(&file).expect("host.toml"), written);
}

/// The store of the drive `local` in the document `flume store --json`
/// prints, which holds every store of the host, each with its drive.
fn local_store(document: &Value) -> Value {
    let store = document["stores"]
        .as_array()
        .and_then(|stores| stores.iter().find(|store| store["drive"] == "local"))
        .unwrap_or_else(|| panic!("no store of the drive local in {document}"))
        .clone();
    assert_eq!(store["store"], json!("flume_local"), "{document}");
    store
}

#[test]
fn store_asks_flume_host() {
    // Asked through the resident, a place launched on a scratch host whose
    // flume host runs is in flume's store `flume_local` under the store_id
    // status gives it, the store brought into line before the answer
    // (each-tool-keeps-its-own-store-for-each-drive). The store has no
    // backend, so its sync is none
    // (flume-store-gives-each-open-stores-sync-read-at-the-ask). The
    // document gives flume's store of the host apart, under `host`, with
    // no backend, and never among the stores of the drives
    // (a-hosts-own-bookkeeping-stays-apart-from-every-drive).
    let host = Host::new("store-asked");
    let repository = repository("store-asked", None);
    let kinds = kinds_file(&host, false);
    let launched = host.stand_in(
        &repository.dir,
        &[
            "launch", "--kind", "fix", "--name", "one", "--kinds", &kinds, "--json",
        ],
        &[],
    );
    assert_eq!(launched.code, 0, "{}", launched.text);
    let place = host.place_of(&repository, "fix--one");
    let status = host.flume(&repository.dir, &["status", &place, "--json"], &[]);
    assert_eq!(status.code, 0, "{}", status.text);
    let store_id = status.json()["status"]["places"][0]["store_id"]
        .as_str()
        .expect("status gives the place's store_id")
        .to_string();
    let store = host.flume(&repository.dir, &["store", "--json"], &[]);
    assert_eq!(store.code, 0, "{}", store.text);
    let stores = store.json();
    assert_eq!(
        stores["stores"].as_array().map(Vec::len),
        Some(1),
        "a host that is not attached serves local alone: {stores}"
    );
    assert_eq!(
        stores["host"],
        json!({"store": "flume_host", "sync": {"backend": "none"}}),
        "{stores}"
    );
    let document = local_store(&stores);
    assert_eq!(document["store"], json!("flume_local"), "{document}");
    assert_eq!(document["sync"], json!({"backend": "none"}), "{document}");
    let places = document["places"].as_array().expect("the store's places");
    assert_eq!(places.len(), 1, "{document}");
    assert_eq!(places[0]["id"], json!(store_id), "{document}");
    let launch = &places[0]["launch"];
    assert_eq!(
        (
            &launch["name"],
            &launch["kind"],
            &launch["branch"],
            &launch["base"]
        ),
        (
            &json!("one"),
            &json!("launch/fix@1"),
            &json!("fix/one"),
            &json!("main")
        ),
        "{document}"
    );
    assert_eq!(places[0]["ended"], Value::Null, "{document}");
    assert!(
        launch["launched_at"].is_string() && launch.get("at").is_none(),
        "{document}"
    );
    // Without --json, the same document.
    let person = host.flume(&repository.dir, &["store"], &[]);
    assert_eq!(person.code, 0, "{}", person.text);
    assert_eq!(person.json(), stores);
    // A store that only the host holds lies in flume's data folder
    // (a-history-that-only-its-host-holds-lives-in-the-data-folder).
    assert!(
        host.data().join("stores/flume_local").is_dir(),
        "flume host keeps no store's folder"
    );
    assert!(
        host.data().join("stores/flume_host").is_dir(),
        "flume host keeps no folder of its store of the host"
    );
}

/// The store of the drive `drive` in the document `flume store --json`
/// prints.
fn store_of_drive(document: &Value, drive: &str) -> Value {
    document["stores"]
        .as_array()
        .and_then(|stores| stores.iter().find(|store| store["drive"] == drive))
        .unwrap_or_else(|| panic!("no store of the drive {drive} in {document}"))
        .clone()
}

/// The ids of the places a store of `flume store --json` holds.
fn place_ids(store: &Value) -> Vec<String> {
    store["places"]
        .as_array()
        .unwrap_or_else(|| panic!("no places in {store}"))
        .iter()
        .map(|place| place["id"].as_str().expect("a place's id").to_string())
        .collect()
}

#[test]
fn two_drives_places_go_to_their_own_stores() {
    // Two drives end to end: on a scratch host whose one account's host.toml
    // names drv-a, at an origin where nothing answers, the binary launches one
    // place with --drive drv-a and one with no drive. flume host serves each
    // store, and `flume store --json` and `flume status --json` give each
    // place in the store of its own drive. The store of drv-a asks its sync's
    // token of the key kept under the scratch file's path, which no store
    // keeps, so nothing leaves the host
    // (a-places-drive-is-the-one-its-launch-names,
    // flume-host-serves-each-drive-an-attachment-or-a-held-place-names).
    let host = Host::new("two-drives");
    let file = host.scratch.path("config/flume/accounts/acct-1/host.toml");
    std::fs::create_dir_all(file.parent().expect("the account's folder"))
        .expect("the account's folder");
    weir_attach::write_attachment(
        &file,
        &weir_attach::Attachment {
            host_id: "hst-0123456789abcdef0123456789abcdef".into(),
            account_id: "acct-1".into(),
            cloud_origin: weir_attach::Origin::of_address("http://127.0.0.1:9")
                .expect("the cloud's origin"),
            drives: vec![weir_attach::Drive {
                id: "drv-a".into(),
                name: None,
                stores: vec!["flume".into()],
            }],
            tools: toml::Table::new(),
        },
    )
    .expect("the account's host.toml");
    let repository = repository("two-drives", None);
    let dir = &repository.dir;
    let kinds = kinds_file(&host, false);
    for (name, drive) in [("one", Some("drv-a")), ("two", None)] {
        let mut words = vec![
            "launch", "--kind", "fix", "--name", name, "--kinds", &kinds, "--json",
        ];
        if let Some(drive) = drive {
            words.extend(["--drive", drive]);
        }
        let launched = host.stand_in(dir, &words, &[]);
        assert_eq!(launched.code, 0, "{}", launched.text);
    }
    let status_of = |name: &str| {
        let place = host.place_of(&repository, &format!("fix--{name}"));
        let status = host.flume(dir, &["status", &place, "--json"], &[]);
        assert_eq!(status.code, 0, "{}", status.text);
        status.json()["status"]["places"][0].clone()
    };
    let (one, two) = (status_of("one"), status_of("two"));
    assert_eq!(
        (&one["drive"], &two["drive"]),
        (&json!("drv-a"), &json!("local")),
        "each place's drive in status: {one} {two}"
    );
    let id = |place: &Value| place["store_id"].as_str().expect("a store_id").to_string();
    let stored = host.flume(dir, &["store", "--json"], &[]);
    assert_eq!(stored.code, 0, "{}", stored.text);
    let document = stored.json();
    let attached = store_of_drive(&document, "drv-a");
    assert_eq!(attached["store"], json!("flume_drv-a"), "{document}");
    assert_eq!(place_ids(&attached), vec![id(&one)], "{document}");
    let local = store_of_drive(&document, "local");
    assert_eq!(place_ids(&local), vec![id(&two)], "{document}");
    assert_eq!(document["closed"], json!([]), "{document}");
}

#[test]
fn a_place_launches_and_ends_from_its_own_events() {
    // A launch and a drop through flume host: the place's launch, its end, its
    // code stage's run and the run's end are flume's store's, committed
    // through flume host, and no file of the place's state is written
    // (each-event-of-a-place-holds-its-own-facts,
    // each-command-of-flume-asks-flume-host,
    // a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone).
    let host = Host::new("own-events");
    let repository = repository("own-events", None);
    let dir = &repository.dir;
    let kinds = kinds_file(&host, false);
    let launched = host.stand_in(
        dir,
        &[
            "launch", "--kind", "fix", "--name", "one", "--kinds", &kinds, "--json",
        ],
        &[],
    );
    assert_eq!(launched.code, 0, "{}", launched.text);
    let place = host.place_of(&repository, "fix--one");
    let files = || -> Vec<PathBuf> {
        std::fs::read_dir(StateDir::at(host.state()).places())
            .expect("the places' folder")
            .map(|entry| entry.expect("an entry").path())
            .filter(|path| !path.is_dir())
            .collect()
    };
    assert_eq!(files(), Vec::<PathBuf>::new(), "a file of a place's state");
    // The code stage started: its run 1 under an id of version 7.
    let stored = host.flume(dir, &["store", "--json"], &[]);
    assert_eq!(stored.code, 0, "{}", stored.text);
    let stored = local_store(&stored.json());
    let code = &stored["places"][0]["stages"][0];
    assert_eq!(
        (&code["name"], &code["runs"][0]["run"]),
        (&json!("code"), &json!(1)),
        "{stored}"
    );
    let run_id = code["runs"][0]["run_id"].as_str().expect("the run's id");
    assert!(
        run_id.len() == 36 && run_id.as_bytes()[14] == b'7',
        "the run's id {run_id}"
    );
    // Its agent ends, and a settle reads the end: the run's one end, with
    // the outcome status gives the stage.
    host.end_agent(&place, "code", 1);
    let settled = host.stand_in(dir, &["settle", &place, "--json"], &[]);
    assert_eq!(settled.code, 0, "{}", settled.text);
    let status = host.flume(dir, &["status", &place, "--json"], &[]);
    assert_eq!(status.code, 0, "{}", status.text);
    let state = status.json()["status"]["places"][0]["stages"][0]["state"]
        .as_str()
        .expect("code's state")
        .replace('_', "-");
    let stored = local_store(&host.flume(dir, &["store", "--json"], &[]).json());
    let ends = &stored["places"][0]["stages"][0]["runs"][0]["ends"];
    assert_eq!(
        (&ends[0]["end"], &ends[0]["outcome"], &ends[1]),
        (&json!(1), &json!(state), &Value::Null),
        "{stored}"
    );
    assert_eq!(files(), Vec::<PathBuf>::new(), "a file of a place's state");
    let dropped = host.stand_in(dir, &["drop", "fix--one", "--json"], &[]);
    assert_eq!(dropped.code, 0, "{}", dropped.text);
    let store = host.flume(dir, &["store", "--json"], &[]);
    assert_eq!(store.code, 0, "{}", store.text);
    let document = local_store(&store.json());
    let places = document["places"].as_array().expect("the store's places");
    assert_eq!(places.len(), 1, "{document}");
    let launch = &places[0]["launch"];
    assert_eq!(
        (
            &launch["name"],
            &launch["kind"],
            &launch["branch"],
            &launch["base"]
        ),
        (
            &json!("one"),
            &json!("launch/fix@1"),
            &json!("fix/one"),
            &json!("main")
        ),
        "{document}"
    );
    assert_eq!(
        places[0]["ended"]["outcome"],
        json!("dropped"),
        "{document}"
    );
    assert_eq!(places[0]["ended"]["commit"], Value::Null, "{document}");
}

#[test]
fn store_with_no_flume_host_is_refused() {
    // With no flume host, `flume store` is refused, its words naming the
    // socket and the host's service manager, and no store's folder is
    // made (reads-go-through-the-resident). The folder of flume host's
    // socket is the kit's state folder, which goes at the kit's end, and
    // the command runs on the kit's blocking pool.
    weir_resident::kit::run(weir_resident::kit::Setup::default(), |kit| async move {
        let user = kit.state().to_path_buf();
        kit.tasks()
            .core(move |_| {
                let host = Host::with_no_flume_host("store-alone", &user);
                std::fs::create_dir_all(host.state()).expect("flume's state folder");
                let output = host
                    .command(
                        Path::new(env!("CARGO_BIN_EXE_flume")),
                        &host.scratch.root,
                        &[],
                    )
                    .args(["store", "--json"])
                    .output()
                    .expect("flume runs");
                let text = String::from_utf8_lossy(&output.stdout);
                assert_ne!(output.status.code(), Some(0), "{text}");
                let answer: Answer = serde_json::from_str(text.trim()).expect("the refusal's JSON");
                let reason = answer.refusal().expect("a refusal").to_string();
                assert!(
                    reason.contains(".sock") && reason.contains("service manager"),
                    "{reason}"
                );
                assert!(
                    !host.state().join("stores").exists() && !host.data().join("stores").exists(),
                    "a store's folder was made"
                );
            })
            .await;
    });
}

#[test]
fn a_launch_with_no_flume_host_is_refused_before_it_acts() {
    // A command that builds the core reaches flume host first, so where
    // nothing answers on its socket the launch is refused, naming the socket
    // and the host's service manager, and makes no place, worktree or branch
    // (each-command-of-flume-asks-flume-host). The folder of flume host's
    // socket is the kit's state folder, which goes at the kit's end, and the
    // commands run on the kit's blocking pool.
    weir_resident::kit::run(weir_resident::kit::Setup::default(), |kit| async move {
        let user = kit.state().to_path_buf();
        kit.tasks()
            .core(move |_| {
                let host = Host::with_no_flume_host("launch-alone", &user);
                std::fs::create_dir_all(host.state()).expect("flume's state folder");
                let repository = repository("launch-alone", None);
                let kinds = kinds_file(&host, false);
                let launched = host.flume(
                    &repository.dir,
                    &[
                        "launch", "--kind", "fix", "--name", "one", "--kinds", &kinds, "--json",
                    ],
                    &[],
                );
                assert_ne!(launched.code, 0, "{}", launched.text);
                let reason = launched.answer().refusal().expect("a refusal").to_string();
                assert!(
                    reason.contains(".sock") && reason.contains("service manager"),
                    "{reason}"
                );
                let place = host.place_of(&repository, "fix--one");
                assert!(!Path::new(&place).exists(), "the place was made");
                assert!(
                    !Path::new(&host.folder(&place)).exists(),
                    "the place's held state was written"
                );
                let worktrees = repository.git(&["worktree", "list", "--porcelain"]);
                assert_eq!(
                    worktrees
                        .lines()
                        .filter(|line| line.starts_with("worktree "))
                        .count(),
                    1,
                    "a worktree was made: {worktrees}"
                );
                assert_eq!(
                    repository.git(&["branch", "--list", "fix/one"]),
                    "",
                    "the place's branch was made"
                );
            })
            .await;
    });
}

/// A fix `one` launched under flume host, whose code stopped short with a
/// question and whose agent ended: its place, the store as `flume store`
/// gives it, and the question of the stop-short in it.
fn a_fix_asking(host: &Host, repository: &Repository) -> (String, Value, Value) {
    let needs = ["needs", "Which base does this fix land on?", "--json"];
    a_fix_asking_by(host, repository, &needs, Path::new("/dev/null"))
}

/// [`a_fix_asking`], its agent's stop-short the words `needs`, whose standard
/// input is the file `input`.
fn a_fix_asking_by(
    host: &Host,
    repository: &Repository,
    needs: &[&str],
    input: &Path,
) -> (String, Value, Value) {
    let dir = &repository.dir;
    let kinds = kinds_file(host, false);
    let launched = host.stand_in(
        dir,
        &[
            "launch", "--kind", "fix", "--name", "one", "--kinds", &kinds, "--json",
        ],
        &[],
    );
    assert_eq!(launched.code, 0, "{}", launched.text);
    let place = host.place_of(repository, "fix--one");
    let held = held_of(host, &place);
    let start: StartHeld =
        serde_json::from_value(held["stages"][0]["start"].clone()).expect("code's start");
    let needs = host.stand_in_reading(
        dir,
        needs,
        &[
            ("FLUME_AGENT", &start.identity.to_string()),
            ("FLUME_SECRET", &start.secret.0),
        ],
        input,
    );
    assert_eq!(needs.code, 0, "{}", needs.text);
    // Its agent ends once it stopped short, so a retry ends no working
    // session.
    host.end_agent(&place, "code", 1);
    // The store's question of the stop-short, which takes an answer.
    let key = "stage/code/1/ended-short";
    let stored = host.flume(dir, &["store", "--json"], &[]);
    assert_eq!(stored.code, 0, "{}", stored.text);
    let stored = local_store(&stored.json());
    let questions = stored["places"][0]["questions"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let question = questions
        .iter()
        .find(|question| question["key"] == key)
        .unwrap_or_else(|| panic!("the store holds no question {key}: {stored}"));
    let question = question.clone();
    (place, stored, question)
}

#[test]
fn a_members_answer_moves_a_stop_short_through_flume_host() {
    // End to end, a member's answer that flume's store holds reaches the
    // stop-short it answers through flume host alone, with no command of
    // flume's asked
    // (flume-host-does-a-members-move-once-while-its-question-takes-it,
    // a-members-move-on-a-places-question-is-an-event-in-flumes-store).
    let host = Host::new("member-moves");
    let repository = repository("member-moves", None);
    let dir = &repository.dir;
    let (place, stored, question) = a_fix_asking(&host, &repository);
    let key = "stage/code/1/ended-short";
    assert!(
        question["moves"]
            .as_array()
            .is_some_and(|moves| moves.contains(&json!("answer"))),
        "{question}"
    );
    // A member's answer, committed through flume host's commit ask as the
    // store's sync would bring it.
    let made = Event::read(
        "v1.MoveMade",
        json!({
            "id": "019ad3b0-1a00-7b11-8c22-3d44e55f6071",
            "place": stored["places"][0]["id"],
            "lease": null,
            "question": question["id"],
            "move": "answer",
            "words": "main, as the brief names it.",
            "by": "member-7f3a",
            "made_at": "2026-11-30T09:30:00Z",
        }),
    )
    .expect("a member's move");
    host.drives()
        .store("local")
        .commit(&[made])
        .expect("flume host takes the move");
    // flume host does it of itself. The commit moves flume host's changes,
    // and its lead does the moves in the run that change calls for before
    // it answers the read that follows, whose own run does no move; the
    // resident's unit proves the wake on the moves that a sync brings.
    let answered = local_store(&host.flume(dir, &["store", "--json"], &[]).json());
    assert!(
        !answered["places"][0]["moves"][0]["answer"].is_null(),
        "flume host answered no move: {answered}"
    );
    let answer = &answered["places"][0]["moves"][0]["answer"];
    assert_eq!(
        (&answer["done"], &answer["words"]),
        (&json!(true), &Value::Null),
        "{answered}"
    );
    // The question holds its answer, beside the moves that it took as it
    // was asked.
    let question = answered["places"][0]["questions"]
        .as_array()
        .and_then(|questions| questions.iter().find(|question| question["key"] == key))
        .cloned()
        .expect("the question");
    assert_eq!(
        (
            &question["answer"]["words"],
            &question["answer"]["by"],
            &question["moves"]
        ),
        (
            &json!("main, as the brief names it."),
            &json!("member-7f3a"),
            &json!(["answer", "retry", "drop", "ask"])
        ),
        "{question}"
    );
    let status = host.flume(dir, &["status", &place, "--json"], &[]);
    assert_eq!(status.code, 0, "{}", status.text);
    let waiting = &status.json()["status"]["places"][0]["waiting_on"];
    assert!(
        waiting.is_null() || waiting["why"] != "answer",
        "the place still waits on an answer: {waiting}"
    );
}

#[test]
fn a_set_asked_from_a_file_or_standard_input_takes_picks() {
    // An agent asks a set of questions from a file or from its standard
    // input, flume shows its parts in plain words, and a member's picks
    // reach it through flume host
    // (a-question-has-one-form-in-each-store-and-on-each-page).
    let set = json!({ "questions": [{
        "id": "base", "text": "Which base does this fix land on?", "answer": "one",
        "options": [
            { "id": "main", "label": "The main branch", "detail": "It ships with the next build." },
            { "id": "next", "label": "The next branch", "detail": "It waits for the release." }
        ]
    }] });
    for (name, from) in [("set-file", "asked.json"), ("set-input", "-")] {
        let host = Host::new(name);
        let repository = repository(name, None);
        let dir = &repository.dir;
        let asked = host.scratch.path("asked.json");
        std::fs::write(&asked, set.to_string()).expect("the set written");
        let file = asked.to_string_lossy().into_owned();
        let from = if from == "-" { from } else { file.as_str() };
        let needs = ["needs", "--set", from, "--json"];
        let (place, stored, question) =
            a_fix_asking_by(&host, &repository, &needs, Path::new(&asked));
        assert_eq!(question["set"], set, "{question}");
        let status = host.flume(dir, &["status", &place], &[]);
        for shown in [
            "Which base does this fix land on? (pick one)",
            "- The main branch: It ships with the next build.",
        ] {
            assert!(status.text.contains(shown), "{}", status.text);
        }
        let answers = json!({ "base": { "options": ["main"], "words": "As the brief says." } });
        let made = Event::read(
            "v1.MoveMade",
            json!({
                "id": "019ad3b0-1a00-7b11-8c22-3d44e55f6073",
                "place": stored["places"][0]["id"],
                "lease": null,
                "question": question["id"],
                "move": "answer",
                "words": null,
                "answers": answers,
                "by": "member-7f3a",
                "made_at": "2026-12-28T09:30:00Z",
            }),
        )
        .expect("a member's move");
        let commit = host.drives().store("local").commit(&[made]);
        commit.expect("flume host takes the move");
        let answered = local_store(&host.flume(dir, &["store", "--json"], &[]).json());
        let place = &answered["places"][0];
        assert_eq!(place["moves"][0]["answer"]["done"], true, "{answered}");
        let questions = place["questions"].as_array().expect("the questions");
        let of = questions.iter().find(|of| of["id"] == question["id"]);
        let answer = &of.expect("the question")["answer"];
        assert_eq!(
            (&answer["words"], &answer["answers"]),
            (
                &json!("Which base does this fix land on? The main branch. As the brief says."),
                &answers
            ),
            "{answered}"
        );
    }
}

#[test]
fn a_members_hold_is_answered_not_done() {
    // Work has no hold, so no question offers the move, and a member's
    // `hold` in flume's store is answered not done by flume host, with words
    // that say so, the question as it was (each-wait-names-whom-or-what-it-waits-on).
    let host = Host::new("member-holds");
    let repository = repository("member-holds", None);
    let dir = &repository.dir;
    let (place, stored, question) = a_fix_asking(&host, &repository);
    assert_eq!(question["moves"], json!(["answer", "retry", "drop", "ask"]));
    let made = Event::read(
        "v1.MoveMade",
        json!({
            "id": "019ad3b0-1a00-7b11-8c22-3d44e55f6072",
            "place": stored["places"][0]["id"],
            "lease": null,
            "question": question["id"],
            "move": "hold",
            "words": "It is on the person's desk.",
            "by": "member-7f3a",
            "made_at": "2026-11-30T09:30:00Z",
        }),
    )
    .expect("a member's move");
    host.drives()
        .store("local")
        .commit(&[made])
        .expect("flume host takes the move");
    let answered = local_store(&host.flume(dir, &["store", "--json"], &[]).json());
    let place_now = &answered["places"][0];
    let answer = &place_now["moves"][0]["answer"];
    assert_eq!(answer["done"], json!(false), "{answered}");
    assert!(
        answer["words"]
            .as_str()
            .is_some_and(|words| words.contains("work has no hold")),
        "{answered}"
    );
    let now = place_now["questions"]
        .as_array()
        .and_then(|questions| questions.iter().find(|now| now["id"] == question["id"]))
        .cloned()
        .expect("the question");
    assert_eq!(now, question, "the question once the hold was answered");
    let status = host.flume(dir, &["status", &place, "--json"], &[]);
    assert_eq!(status.code, 0, "{}", status.text);
    assert_eq!(
        status.json()["status"]["places"][0]["waiting_on"]["why"],
        "answer",
        "{}",
        status.text
    );
}

#[test]
fn a_live_control_reprioritises_a_place_through_flume_host() {
    // End to end, a live control that flume's store holds reaches the place
    // it names through flume host alone, with no command of flume's asked
    // (flume-host-does-each-live-control-and-each-host-answers-it,
    // a-live-control-is-the-clouds-on-every-host).
    let host = Host::new("live-controls");
    let repository = repository("live-controls", None);
    let dir = &repository.dir;
    let kinds = kinds_file(&host, false);
    let launched = host.stand_in(
        dir,
        &[
            "launch", "--kind", "fix", "--name", "one", "--kinds", &kinds, "--json",
        ],
        &[],
    );
    assert_eq!(launched.code, 0, "{}", launched.text);
    let place = host.place_of(&repository, "fix--one");
    let stored = host.flume(dir, &["store", "--json"], &[]);
    assert_eq!(stored.code, 0, "{}", stored.text);
    let stored = local_store(&stored.json());
    assert_eq!(stored["controls"], json!([]), "{stored}");
    // A member's reprioritise, committed through flume host's commit ask as
    // the store's sync would bring it.
    let asked = Event::read(
        "v1.LiveControlAsked",
        json!({
            "id": "ctl-0001",
            "control": {"act": "reprioritise", "place": stored["places"][0]["id"], "priority": 5},
            "at": "2026-12-11T09:00:00Z",
        }),
    )
    .expect("a live control");
    host.drives()
        .store("local")
        .commit(&[asked])
        .expect("flume host takes the control");
    // flume host does it of itself. The commit moves flume host's changes,
    // and its lead does the controls in the run that change calls for
    // before it answers the read that follows, whose own run does no
    // control; the resident's unit proves the wake on the controls that a
    // sync brings.
    let answered = local_store(&host.flume(dir, &["store", "--json"], &[]).json());
    let control = &answered["controls"][0];
    assert_eq!(control["id"], json!("ctl-0001"), "{answered}");
    let answer = &control["answers"][0];
    assert_eq!(
        (&answer["done"], &answer["host"]),
        (&json!(true), &Value::Null),
        "{answered}"
    );
    let status = host.flume(dir, &["status", &place, "--json"], &[]);
    assert_eq!(status.code, 0, "{}", status.text);
    assert_eq!(
        status.json()["status"]["places"][0]["priority"],
        json!(5),
        "{}",
        status.text
    );
}

#[test]
fn a_merge_is_asked_for_and_taken_back_through_flume_host() {
    // command-line's "merge asks for a base place's merge and takes the ask
    // back", end to end over flume host, which serves `local` alone
    // (a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live,
    // every-act-of-flume-is-safe-to-repeat).
    const HEAD: &str = "056c3fe5cfcbc85096f914c1e68d74ea88856225";
    let host = Host::new("merge");
    let repository = repository("merge", None);
    let dir = &repository.dir;
    let merge = |words: &[&str]| {
        let mut asked = vec!["merge", "lch-none"];
        asked.extend_from_slice(words);
        host.flume(dir, &asked, &[])
    };
    for _ in 0..2 {
        let canceled = merge(&["--number", "1", "--cancel", "--json"]);
        assert_eq!(canceled.code, 0, "{}", canceled.text);
        let answer = canceled.json()["merge"].clone();
        assert_eq!(answer["drive"], json!("local"), "{answer}");
        let request = &answer["request"];
        assert_eq!(
            (
                &request["launch"],
                &request["request_number"],
                &request["canceled"]
            ),
            (&json!("lch-none"), &json!(1), &json!(true)),
            "{answer}"
        );
        assert_eq!(
            request["statuses"].as_array().map(Vec::len),
            Some(1),
            "{answer}"
        );
        let status = &request["statuses"][0];
        assert_eq!(status["status"], json!("canceled"), "{answer}");
        assert_eq!(
            status["reason"],
            json!("Flume took no request 1 of the launch lch-none."),
            "{answer}"
        );
    }
    let asked = merge(&["--number", "2", "--head", HEAD, "--json"]);
    assert_eq!(asked.code, 0, "{}", asked.text);
    let request = asked.json()["merge"]["request"].clone();
    assert_eq!(request["head"], json!(HEAD), "{request}");
    assert_eq!(
        request["statuses"].as_array().map(Vec::len),
        Some(1),
        "{request}"
    );
    let status = &request["statuses"][0];
    assert_eq!(status["status"], json!("rejected"), "{request}");
    let reason = status["reason"].as_str().unwrap_or_default();
    assert!(reason.contains("lch-none"), "{request}");
    // For a person, one line: the launch, the number, the newest status and
    // its reason.
    let person = merge(&["--number", "2", "--head", HEAD]);
    assert_eq!(person.code, 0, "{}", person.text);
    assert_eq!(
        person.text.trim(),
        format!("lch-none 2 rejected: {reason}"),
        "the person's form"
    );
    // Words that do not parse are refused naming the option.
    for (words, named) in [
        (vec!["--number", "3"], "--head"),
        (
            vec!["--number", "3", "--head", HEAD, "--cancel"],
            "--cancel",
        ),
        (vec!["--number", "0", "--cancel"], "--number"),
        (vec!["--number", "3", "--head", "056c3fe5"], "--head"),
    ] {
        // The stand-in prints the usage where the binary's is standard error.
        let asked: Vec<&str> = ["merge", "lch-none"]
            .into_iter()
            .chain(words.clone())
            .collect();
        let refused = host.stand_in(dir, &asked, &[]);
        assert_ne!(refused.code, 0, "{words:?}: {}", refused.text);
        assert!(refused.text.contains(named), "{words:?}: {}", refused.text);
    }
    let stored = local_store(&host.flume(dir, &["store", "--json"], &[]).json());
    let numbers: Vec<_> = stored["merge_requests"]
        .as_array()
        .expect("the store's requests")
        .iter()
        .map(|request| request["request_number"].clone())
        .collect();
    assert_eq!(numbers, vec![json!(1), json!(2)], "{stored}");
}

#[test]
fn a_live_control_moves_a_place_through_flume_host() {
    // End to end, a live control's move that flume's store holds gives the
    // place it names the stream asked through flume host alone, with no
    // command of flume's asked; the store gives the place's stream now, and
    // its launch keeps the stream it was launched in
    // (a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents,
    // flume-host-does-each-live-control-and-each-host-answers-it).
    let host = Host::new("live-moves");
    host.configure("[streams.work]\n[streams.personal]\n");
    let repository = repository("live-moves", None);
    let dir = &repository.dir;
    let kinds = kinds_file(&host, false);
    let launched = host.stand_in(
        dir,
        &[
            "launch", "--kind", "fix", "--name", "one", "--stream", "work", "--kinds", &kinds,
            "--json",
        ],
        &[],
    );
    assert_eq!(launched.code, 0, "{}", launched.text);
    let place = host.place_of(&repository, "fix--one");
    let stored = local_store(&host.flume(dir, &["store", "--json"], &[]).json());
    assert_eq!(stored["controls"], json!([]), "{stored}");
    // A member's move, committed through flume host's commit ask as the
    // store's sync would bring it.
    let asked = Event::read(
        "v1.LiveControlAsked",
        json!({
            "id": "ctl-0001",
            "control": {"act": "move", "place": stored["places"][0]["id"], "stream": "personal"},
            "at": "2026-12-11T09:00:00Z",
        }),
    )
    .expect("a live control");
    host.drives()
        .store("local")
        .commit(&[asked])
        .expect("flume host takes the control");
    let answered = local_store(&host.flume(dir, &["store", "--json"], &[]).json());
    let control = &answered["controls"][0];
    assert_eq!(control["id"], json!("ctl-0001"), "{answered}");
    assert_eq!(control["answers"][0]["done"], json!(true), "{answered}");
    let moved = &answered["places"][0];
    assert_eq!(
        (&moved["stream"], &moved["launch"]["stream"]),
        (&json!("personal"), &json!("work")),
        "{answered}"
    );
    let status = host.flume(dir, &["status", &place, "--json"], &[]);
    assert_eq!(status.code, 0, "{}", status.text);
    assert_eq!(
        status.json()["status"]["places"][0]["stream"],
        json!({"name": "personal", "from": "move", "control": "ctl-0001"}),
        "{}",
        status.text
    );
}

/// A declaration the launch carries of update@1, beside its program
/// `bin/move` holding `script` and the fix's prompt: its move runs
/// `bin/move {{params}}` by the command template, on to `done` once it
/// passes and to its fix once it fails, its fix a stage of the stand-in;
/// it lands nowhere.
fn update_kinds(host: &Host, script: &str) -> String {
    let dir = host.scratch.path("update");
    std::fs::create_dir_all(dir.join("prompts")).expect("the kinds' folder");
    std::fs::create_dir_all(dir.join("bin")).expect("the programs' folder");
    std::fs::write(
        dir.join("prompts/fix.md"),
        "Fix the move of {{name}} in {{place}}. To stop short: {{needs}}\n",
    )
    .expect("the prompt");
    let program = dir.join("bin/move");
    std::fs::write(&program, script).expect("the program");
    std::fs::set_permissions(
        &program,
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("the program made executable");
    let declaration = dir.join("kinds.toml");
    std::fs::write(
        &declaration,
        format!(
            r#"[kinds.update]
title = "An update's move"

[kinds.update.regions.main]
initial = "move"

[kinds.update.regions.main.states.move]
machine = "command"
params = {{ command = ["bin/move", "{{{{params}}}}"] }}
transitions = [
  {{ when = {{ final = "passed" }}, to = "done" }},
  {{ when = {{ final = "failed" }}, to = "fix" }},
]

[kinds.update.regions.main.states.fix]
machine = "stage"
params = {{ agents = [{{ program = "{STAND_IN}" }}], deliverables = ["commits"], prompt = "prompts/fix.md" }}
transitions = [{{ when = {{ final = "passed" }}, to = "done" }}]

[kinds.update.regions.main.states.done]
final = true
"#
        ),
    )
    .expect("the declaration");
    declaration.to_string_lossy().into_owned()
}

/// command-line's "From an agent's own shell": `flume intent` in a place's
/// own shell gives the intent's name and the words that the place's launch
/// gave, and one with no place to read is refused naming `FLUME_PLACE`
/// (an-agent-that-works-for-an-intent-starts-from-it-and-asks-for-it-again).
#[test]
fn an_agent_reads_its_intent_again() {
    let host = Host::new("intent-again");
    let repository = repository("intent-again", None);
    let kinds = update_kinds(&host, "#!/bin/sh\nexit 0\n");
    let words = "Checkout takes under a minute.\n\nA signal: its time.";
    let params = host.scratch.path("params.json");
    std::fs::write(&params, "{}").expect("the parameters");
    let launched = host.stand_in(
        &repository.dir,
        &[
            "launch",
            "--kind",
            "update",
            "--name",
            "a",
            "--kinds",
            &kinds,
            "--params-file",
            &params.to_string_lossy(),
            "--intent",
            "ship",
            "--intent-brief",
            words,
            "--json",
        ],
        &[],
    );
    assert_eq!(launched.code, 0, "{}", launched.text);
    let place = host.place_of(&repository, "update--a").to_string();
    let read = host.stand_in(&repository.dir, &["intent"], &[("FLUME_PLACE", &place)]);
    assert_eq!(read.code, 0, "{}", read.text);
    assert!(
        read.text.contains("the intent ship") && read.text.contains(words),
        "{}",
        read.text
    );
    let named = host.stand_in(&repository.dir, &["intent", "update--a", "--json"], &[]);
    assert_eq!(named.code, 0, "{}", named.text);
    let answer: serde_json::Value = serde_json::from_str(&named.text).expect("JSON");
    assert_eq!(answer["intent"]["words"]["text"], words);
    assert_eq!(answer["intent"]["words"]["from"], "launch");
    let refused = host.stand_in(&repository.dir, &["intent"], &[("FLUME_PLACE", "")]);
    assert_ne!(refused.code, 0, "{}", refused.text);
    assert!(refused.text.contains("FLUME_PLACE"), "{}", refused.text);
}

#[test]
fn a_launch_keeps_its_params_file_whole() {
    // A parameters file is kept whole: update@1 launched with a file of
    // JSON with a trailing line keeps its bytes in the place's own
    // `params`, and a launch naming a file that does not exist is refused
    // naming it, no place, worktree or branch made.
    let host = Host::new("params-file");
    let repository = repository("params-file", None);
    let kinds = update_kinds(&host, "#!/bin/sh\nexit 0\n");
    let params = host.scratch.path("params.json");
    let bytes = b"{\"level\": \"patch\", \"pins\": [\"weir\"]}\n";
    std::fs::write(&params, bytes).expect("the parameters");
    let launched = host.stand_in(
        &repository.dir,
        &[
            "launch",
            "--kind",
            "update",
            "--name",
            "a",
            "--kinds",
            &kinds,
            "--params-file",
            &params.to_string_lossy(),
            "--json",
        ],
        &[],
    );
    assert_eq!(launched.code, 0, "{}", launched.text);
    let place = host.place_of(&repository, "update--a");
    let kept = Path::new(&host.folder(&place)).join("params");
    assert_eq!(
        std::fs::read(&kept).expect("the place's params"),
        bytes.to_vec()
    );

    let missing = host.scratch.path("missing.json");
    let refused = host.stand_in(
        &repository.dir,
        &[
            "launch",
            "--kind",
            "update",
            "--name",
            "b",
            "--kinds",
            &kinds,
            "--params-file",
            &missing.to_string_lossy(),
            "--json",
        ],
        &[],
    );
    assert_ne!(refused.code, 0, "{}", refused.text);
    assert!(
        refused.text.contains(&*missing.to_string_lossy()),
        "the refusal names not the file: {}",
        refused.text
    );
    let other = host.place_of(&repository, "update--b");
    assert!(
        common::held::held_in(&host.state(), host.drives(), &other).is_none(),
        "a place was held"
    );
    assert!(!Path::new(&other).exists(), "a worktree was made");
    let branches = std::process::Command::new("git")
        .args(["branch", "--list", "update/b"])
        .current_dir(&repository.dir)
        .output()
        .expect("git lists the branches");
    assert!(
        String::from_utf8_lossy(&branches.stdout).trim().is_empty(),
        "a branch was made"
    );
}

/// A declaration the launch carries of `moving`, beside its program
/// `bin/move` holding `script`: its one state `move` runs `bin/move
/// {{params}}` by the command template, on to `done` once it passes; it
/// takes no failure and lands nowhere, its stage manual, so its place stands at
/// its end for its caller's word.
fn moving_kinds(host: &Host, script: &str) -> String {
    let dir = host.scratch.path("moving");
    std::fs::create_dir_all(dir.join("bin")).expect("the programs' folder");
    let program = dir.join("bin/move");
    std::fs::write(&program, script).expect("the program");
    std::fs::set_permissions(
        &program,
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("the program made executable");
    let declaration = dir.join("kinds.toml");
    std::fs::write(
        &declaration,
        r#"[kinds.moving]
title = "A move"

[kinds.moving.regions.main]
initial = "move"

[kinds.moving.regions.main.states.move]
machine = "command"
params = { command = ["bin/move", "{{params}}"], policy = "manual" }
transitions = [{ when = { final = "passed" }, to = "done" }]

[kinds.moving.regions.main.states.done]
final = true
"#,
    )
    .expect("the declaration");
    declaration.to_string_lossy().into_owned()
}

/// The line the printed command gave the start of `session` in the place
/// `place`, as its held state keeps it.
fn printed_line(host: &Host, place: &str, session: &str) -> String {
    let held = held_of(host, place);
    held["stages"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|stage| stage["name"] == session)
        .and_then(|stage| stage["start"]["printed"].as_str())
        .unwrap_or_else(|| panic!("no line printed for {session}: {held}"))
        .to_string()
}

/// The identity of the start of the first stage of the place `place`,
/// waited for at most `within`: a launch answers with its stage waiting
/// where its start was not made at once. The start is made once its record
/// stands too: its identity is held from its claim, before the record is
/// written. Panics with the place's whole state and what flume host said
/// where `within` passes first.
fn made_start(host: &Host, place: &str, within: Duration) -> Identity {
    let until = std::time::Instant::now() + within;
    loop {
        let held = held_of(host, place);
        let identity = &held["stages"][0]["start"]["identity"];
        if !identity.is_null() {
            let identity: Identity =
                serde_json::from_value(identity.clone()).expect("the start's identity");
            if Path::new(&flume_core::record_path(&host.folder(place), &identity)).exists() {
                return identity;
            }
        }
        assert!(
            std::time::Instant::now() < until,
            "no start of {place} was made, its record written, within {within:?}: {held}\nflume host said: {}",
            host.flume_host_said()
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The run's folder of the start `start` of `session` in the place
/// `place`, under its own folder.
fn run_folder_of(
    host: &Host,
    repository: &Repository,
    place: &str,
    session: &str,
    start: u32,
) -> PathBuf {
    let identity = Identity {
        repository: flume_core::repository_id(
            &std::fs::canonicalize(repository.dir.join(".git"))
                .expect("the repository's git folder")
                .to_string_lossy(),
        ),
        place: Path::new(place)
            .file_name()
            .expect("the place's name")
            .to_string_lossy()
            .into_owned(),
        stage: session.into(),
        start,
        resume: 0,
    };
    PathBuf::from(flume_core::command::run_folder(
        &host.folder(place),
        &identity,
    ))
}

/// Runs `line` as a person would, in a shell of the host's environment.
fn run_as_a_person(host: &Host, dir: &Path, line: &str) -> Ran {
    let mut command = host.command(Path::new("/bin/sh"), dir, &[]);
    command.arg("-c").arg(line);
    ran(command)
}

#[test]
fn the_launcher_becomes_the_command_once_its_start_matches() {
    // The launcher becomes the command once its start matches, and a
    // start that differs runs no program
    // (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
    let host = Host::of_flume("launcher");
    let repository = repository("launcher", None);
    let seen = host.scratch.path("seen");
    std::fs::create_dir_all(&seen).expect("the seen folder");
    let kinds = moving_kinds(
        &host,
        &format!(
            "#!/bin/sh\nenv > '{seen}/env'\necho \"$$ $PPID\" > '{seen}/ids.part' && mv '{seen}/ids.part' '{seen}/ids'\nwaited=0\nwhile [ ! -e '{seen}/read' ] && [ \"$waited\" -lt 200 ]; do sleep 0.1; waited=$((waited + 1)); done\necho the move ran\nexit 3\n",
            seen = seen.display()
        ),
    );
    let params = host.scratch.path("params.json");
    std::fs::write(&params, "{\"level\": \"patch\"}\n").expect("the parameters");
    let params = params.to_string_lossy().into_owned();
    let launch = |name: &str| {
        let launched = host.flume(
            &repository.dir,
            &[
                "launch",
                "--kind",
                "moving",
                "--name",
                name,
                "--kinds",
                &kinds,
                "--params-file",
                &params,
                "--json",
            ],
            &[],
        );
        assert_eq!(launched.code, 0, "{}", launched.text);
        host.place_of(&repository, &format!("moving--{name}"))
    };
    let store_id = |place: &str| {
        let status = host.flume(&repository.dir, &["status", place, "--json"], &[]);
        assert_eq!(status.code, 0, "{}", status.text);
        status.json()["status"]["places"][0]["store_id"]
            .as_str()
            .expect("status gives the place's store_id")
            .to_string()
    };
    // The run's environment file of `place`, its line of `variable` given
    // `value`.
    let change_variable = |place: &str, variable: &str, value: &str| {
        let env_file = Path::new(&host.folder(place))
            .join("printed")
            .read_dir()
            .expect("the printed marks")
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .find(|path| path.to_string_lossy().ends_with(".env"))
            .expect("the run's environment file");
        let text = std::fs::read_to_string(&env_file).expect("the environment");
        let prefix = format!("{variable}=");
        assert!(
            text.lines().any(|line| line.starts_with(&prefix)),
            "the run's environment gives no {variable}: {text}"
        );
        let changed: String = text
            .lines()
            .map(|line| {
                if line.starts_with(&prefix) {
                    format!("{variable}='{value}'")
                } else {
                    line.to_string()
                }
            })
            .map(|line| format!("{line}\n"))
            .collect();
        std::fs::write(&env_file, changed).expect("the environment changed");
    };

    // The start matched: the program runs as the launcher's own process,
    // its parent the run script's shell, with no FLUME_AGENT and no
    // FLUME_SECRET, its FLUME_PLACE_ID the place's store_id as status
    // gives it (command-stages' "The command's environment"), and exits 3. The program writes its process id and its
    // parent's and waits, so the test reads its parent's file from the
    // process table while it lives, as flume reads a process, and runs no
    // `ps`, which a sandbox that refuses a setuid program refuses.
    let place = launch("a");
    let line = printed_line(&host, &place, "main.move#1/1");
    let mut person = host.command(Path::new("/bin/sh"), &repository.dir, &[]);
    person
        .arg("-c")
        .arg(&line)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    let mut running = person.spawn().expect("the printed line runs");
    let ids = seen.join("ids");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while !ids.exists() {
        assert!(
            std::time::Instant::now() < deadline,
            "the program wrote no process id"
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let ids = std::fs::read_to_string(&ids).expect("the program's process ids");
    let parent: u32 = ids
        .split_whitespace()
        .nth(1)
        .and_then(|id| id.parse().ok())
        .unwrap_or_else(|| panic!("the program's parent's id: {ids}"));
    let parent_runs = flume::host::process::executable(parent);
    std::fs::write(seen.join("read"), "").expect("the program let go");
    running.wait().expect("the printed line ended");
    let ran_in = run_folder_of(&host, &repository, &place, "main.move#1/1", 1);
    let word: Value = serde_json::from_str(
        &std::fs::read_to_string(ran_in.join("launched.json")).expect("the launcher's word"),
    )
    .expect("the word's JSON");
    assert_eq!(word["matched"], json!(true), "{word}");
    let env = std::fs::read_to_string(seen.join("env")).expect("the program's environment");
    assert!(
        !env.lines()
            .any(|line| line.starts_with("FLUME_AGENT=") || line.starts_with("FLUME_SECRET=")),
        "the program saw its start's identity or secret: {env}"
    );
    let matched_id = store_id(&place);
    assert!(
        env.lines()
            .any(|line| line == format!("FLUME_PLACE_ID={matched_id}")),
        "the program read not its place's id {matched_id}: {env}"
    );
    let parent_runs = parent_runs.expect("the file the program's parent runs");
    assert!(
        parent_runs
            .file_name()
            .is_some_and(|name| name.to_string_lossy().ends_with("sh")),
        "the program's parent is no shell of its script: {}",
        parent_runs.display()
    );
    assert_eq!(
        std::fs::read_to_string(ran_in.join("code")).expect("the code kept"),
        "3\n"
    );
    assert!(
        std::fs::read_to_string(ran_in.join("output.log"))
            .expect("the output kept")
            .contains("the move ran"),
        "the output was not kept"
    );

    // A start that differs: a variable of its record changed in its
    // environment, no program runs, the launcher exits non-zero, and its
    // word names the variable and holds none of its value.
    std::fs::remove_dir_all(&seen).expect("the seen folder cleared");
    std::fs::create_dir_all(&seen).expect("the seen folder");
    let place = launch("b");
    let line = printed_line(&host, &place, "main.move#1/1");
    change_variable(&place, "FLUME_STAGE", "another-stage");
    run_as_a_person(&host, &repository.dir, &line);
    assert!(!seen.join("env").exists(), "the program ran");
    let ran_in = run_folder_of(&host, &repository, &place, "main.move#1/1", 1);
    let code = std::fs::read_to_string(ran_in.join("code")).expect("the code kept");
    assert_ne!(code.trim(), "0", "the launcher exited 0");
    let word_text =
        std::fs::read_to_string(ran_in.join("launched.json")).expect("the launcher's word");
    let word: Value = serde_json::from_str(&word_text).expect("the word's JSON");
    assert_eq!(word["matched"], json!(false), "{word}");
    assert_eq!(word["differed"], json!(["FLUME_STAGE"]), "{word}");
    assert!(!word_text.contains("another-stage"), "{word_text}");

    // Another place's id: the run's FLUME_PLACE_ID changed to the matched
    // place's, no program runs, the launcher exits non-zero, and its word
    // names FLUME_PLACE_ID and holds neither id (command-stages' "Another
    // place's id").
    let place = launch("c");
    let own_id = store_id(&place);
    assert_ne!(own_id, matched_id, "two places share an id");
    let line = printed_line(&host, &place, "main.move#1/1");
    change_variable(&place, "FLUME_PLACE_ID", &matched_id);
    run_as_a_person(&host, &repository.dir, &line);
    assert!(!seen.join("env").exists(), "the program ran");
    let ran_in = run_folder_of(&host, &repository, &place, "main.move#1/1", 1);
    let code = std::fs::read_to_string(ran_in.join("code")).expect("the code kept");
    assert_ne!(code.trim(), "0", "the launcher exited 0");
    let word_text =
        std::fs::read_to_string(ran_in.join("launched.json")).expect("the launcher's word");
    let word: Value = serde_json::from_str(&word_text).expect("the word's JSON");
    assert_eq!(word["matched"], json!(false), "{word}");
    assert_eq!(word["differed"], json!(["FLUME_PLACE_ID"]), "{word}");
    assert!(
        !word_text.contains(&own_id) && !word_text.contains(&matched_id),
        "{word_text}"
    );
}

/// command-stages' "A program that is missing", under the launcher itself.
#[test]
fn a_command_whose_program_is_missing_ends_with_its_name_and_where_it_was_looked_for() {
    let host = Host::of_flume("missing-program");
    let repository = repository("missing-program", None);
    let kinds = moving_kinds(&host, "#!/bin/sh\n");
    let declared = std::fs::read_to_string(&kinds).expect("the declaration");
    let named = declared.replace("\"bin/move\", \"{{params}}\"", "\"no-such-mover\"");
    assert_ne!(named, declared, "the command was not replaced");
    std::fs::write(&kinds, named).expect("the declaration");
    let launched = host.flume(
        &repository.dir,
        &[
            "launch", "--kind", "moving", "--name", "a", "--kinds", &kinds, "--json",
        ],
        &[],
    );
    assert_eq!(launched.code, 0, "{}", launched.text);
    let place = host.place_of(&repository, "moving--a");
    let line = printed_line(&host, &place, "main.move#1/1");
    run_as_a_person(&host, &repository.dir, &line);
    let ran_in = run_folder_of(&host, &repository, &place, "main.move#1/1", 1);
    let read = |file: &str| std::fs::read_to_string(ran_in.join(file)).expect("a file of the run");
    let word: Value = serde_json::from_str(&read("launched.json")).expect("the word's JSON");
    assert_eq!(word["missing"]["program"], json!("no-such-mover"), "{word}");
    let looked_in = word["missing"]["looked_in"].as_str().expect("the folders");
    assert!(looked_in.split(':').any(|dir| dir == "/usr/bin"), "{word}");
    assert_eq!(read("code"), "127\n");
    let said = format!("its program no-such-mover is in no folder of its PATH, {looked_in}");
    assert!(read("output.log").contains(&said), "{}", read("output.log"));
    let settled = host.flume(&repository.dir, &["settle", &place], &[]);
    assert_eq!(settled.code, 0, "{}", settled.text);
    let status = host.flume(&repository.dir, &["status", &place], &[]);
    assert!(status.text.contains(&said), "{}", status.text);
    // The folders of the PATH can hold any word, so they are left out.
    let rest = status.text.replace(looked_in, "");
    assert!(!rest.contains("equip"), "{rest}");
}

/// A scratch `amp` in `bin` that writes its arguments, its environment
/// and, last, its process id into `seen`, then exits.
fn scratch_amp(bin: &Path, seen: &Path) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(bin).expect("a folder of programs");
    std::fs::create_dir_all(seen).expect("the seen folder");
    let amp = bin.join("amp");
    std::fs::write(
        &amp,
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$@\" > '{seen}/args'\nenv > '{seen}/env'\necho \"$$\" > '{seen}/pid.part' && mv '{seen}/pid.part' '{seen}/pid'\n",
            seen = seen.display()
        ),
    )
    .expect("the scratch amp");
    std::fs::set_permissions(&amp, std::fs::Permissions::from_mode(0o755)).expect("its mode");
}

/// Runs `line` as a person would, in a shell of the host's environment
/// with `bin` first on `PATH`: what it printed, both streams, and its
/// exit status.
fn run_with_bin(host: &Host, dir: &Path, bin: &Path, line: &str) -> Ran {
    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let mut command = host.command(Path::new("/bin/sh"), dir, &[("PATH", &path)]);
    command.arg("-c").arg(line);
    let output = command.output().expect("the line runs");
    Ran {
        text: format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ),
        code: output.status.code().unwrap_or(-1),
    }
}

/// The launcher's word of the place `place`'s first code start, none
/// before one stands.
fn launchers_word(host: &Host, repository: &Repository, place: &str) -> Option<Value> {
    let ran_in = run_folder_of(host, repository, place, "code", 1);
    std::fs::read_to_string(ran_in.join("launched.json"))
        .ok()
        .map(|text| serde_json::from_str(&text).expect("the word's JSON"))
}

#[test]
fn amp_runs_in_the_launchers_process() {
    // The agent-launcher spec's "amp becomes the start's": the printed
    // line of a fix on amp runs amp, `x y` after it, in the launcher's own
    // process, which sees its start's FLUME_AGENT and FLUME_SECRET, and the
    // start's word names that process with nothing differing. Then "A
    // second launcher under one start": the line run again runs nothing,
    // exits non-zero naming the process the first became, and the word is
    // still the first's.
    let host = Host::of_flume("amp-launched");
    let repository = repository("amp-launched", None);
    let (bin, seen) = (host.scratch.path("bin"), host.scratch.path("seen"));
    scratch_amp(&bin, &seen);
    let ran = launched_with(&host, &repository, "one", &["program=amp"]);
    assert_eq!(ran.code, 0, "{}", ran.text);
    let place = host.place_of(&repository, "fix--one");
    let line = printed_line(&host, &place, "code");
    assert!(line.contains(" ack launched -- amp"), "{line}");
    let first = run_with_bin(&host, &repository.dir, &bin, &format!("{line} x y"));
    assert_eq!(first.code, 0, "{}", first.text);
    let pid: u64 = std::fs::read_to_string(seen.join("pid"))
        .expect("amp wrote its process id")
        .trim()
        .parse()
        .expect("a process id");
    assert_eq!(
        std::fs::read_to_string(seen.join("args")).expect("amp's arguments"),
        "x\ny\n"
    );
    let env = std::fs::read_to_string(seen.join("env")).expect("amp's environment");
    for name in ["FLUME_AGENT=", "FLUME_SECRET="] {
        assert!(
            env.lines().any(|line| line.starts_with(name)),
            "amp saw no {name}: {env}"
        );
    }
    let word = launchers_word(&host, &repository, &place).expect("the launcher's word");
    assert_eq!(word["matched"], json!(true), "{word}");
    assert_eq!(word["pid"], json!(pid), "{word}");

    std::fs::remove_file(seen.join("pid")).expect("amp's process id cleared");
    let second = run_with_bin(&host, &repository.dir, &bin, &format!("{line} x y"));
    assert_ne!(second.code, 0, "{}", second.text);
    assert!(
        second.text.contains(&format!("the process {pid}")),
        "{}",
        second.text
    );
    assert!(!seen.join("pid").exists(), "amp ran a second time");
    assert_eq!(
        launchers_word(&host, &repository, &place),
        Some(word),
        "the first word stands"
    );
}

#[test]
fn a_launcher_that_finds_its_start_otherwise_runs_nothing() {
    // The agent-launcher spec's "A variable with another value", "Another
    // program" and "No start under its identity and secret", each over a
    // fix on amp under an account that gives AMP_HOME.
    let host = Host::of_flume("amp-otherwise");
    let repository = repository("amp-otherwise", None);
    let (bin, seen) = (host.scratch.path("bin"), host.scratch.path("seen"));
    scratch_amp(&bin, &seen);
    let home = host.scratch.path("amp-1");
    host.configure(&format!(
        "[host]\npool = \"work\"\n[pools.work]\nstrategy = \"fill-first\"\naccounts = [{{ name = \"amp-1\", program = \"amp\", env = {{ AMP_HOME = \"{}\" }} }}]\n",
        home.display()
    ));

    // A variable with another value: amp does not run, the word names
    // AMP_HOME and no value, the launcher says so, and status reads the
    // start begun otherwise.
    let ran = launched_with(&host, &repository, "one", &["program=amp"]);
    assert_eq!(ran.code, 0, "{}", ran.text);
    let one = host.place_of(&repository, "fix--one");
    let line = printed_line(&host, &one, "code");
    let env_file = Path::new(&host.folder(&one))
        .join("printed")
        .read_dir()
        .expect("the printed marks")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .find(|path| path.to_string_lossy().ends_with(".env"))
        .expect("the start's environment file");
    let text = std::fs::read_to_string(&env_file).expect("the environment");
    let changed: String = text
        .lines()
        .map(|line| {
            if line.starts_with("AMP_HOME=") {
                "AMP_HOME='/scratch/another-home'".to_string()
            } else {
                line.to_string()
            }
        })
        .map(|line| format!("{line}\n"))
        .collect();
    std::fs::write(&env_file, changed).expect("the environment changed");
    let refused = run_with_bin(&host, &repository.dir, &bin, &line);
    assert_ne!(refused.code, 0, "{}", refused.text);
    assert!(
        refused.text.contains("with another AMP_HOME"),
        "{}",
        refused.text
    );
    assert!(!seen.join("pid").exists(), "amp ran");
    let word = launchers_word(&host, &repository, &one).expect("the launcher's word");
    assert_eq!(word["matched"], json!(false), "{word}");
    assert_eq!(word["differed"], json!(["AMP_HOME"]), "{word}");
    assert!(
        !word.to_string().contains("another-home") && !word.to_string().contains("amp-1"),
        "{word}"
    );
    let settled = host.flume(&repository.dir, &["settle", &one, "--json"], &[]);
    assert_eq!(settled.code, 0, "{}", settled.text);
    let status = host.flume(&repository.dir, &["status", &one, "--json"], &[]);
    let json = status.json();
    let unsettled = &json["status"]["places"][0]["unsettled"];
    assert!(
        unsettled.as_array().is_some_and(|read| read
            .iter()
            .any(|read| read["start"] == json!(1) && read["different"] == json!(["AMP_HOME"]))),
        "status reads no start begun otherwise: {json}"
    );

    // Another program: the launcher given another amp than the one the
    // record names, found first on PATH past the launcher; neither runs,
    // and the word says the program differed.
    let ran = launched_with(&host, &repository, "two", &["program=amp"]);
    assert_eq!(ran.code, 0, "{}", ran.text);
    let two = host.place_of(&repository, "fix--two");
    let other = host.scratch.path("other");
    let other_seen = host.scratch.path("other-seen");
    scratch_amp(&other, &other_seen);
    let line = printed_line(&host, &two, "code").replace(
        " ack launched -- amp",
        &format!(" ack launched -- {}", other.join("amp").display()),
    );
    let refused = run_with_bin(&host, &repository.dir, &bin, &line);
    assert_ne!(refused.code, 0, "{}", refused.text);
    assert!(!seen.join("pid").exists(), "the record's amp ran");
    assert!(!other_seen.join("pid").exists(), "the other amp ran");
    let word = launchers_word(&host, &repository, &two).expect("the launcher's word");
    assert_eq!(word["program"], json!(true), "{word}");

    // No start under its identity and secret: nothing written, nothing
    // run.
    let ran = launched_with(&host, &repository, "three", &["program=amp"]);
    assert_eq!(ran.code, 0, "{}", ran.text);
    let three = host.place_of(&repository, "fix--three");
    let identity = made_start(&host, &three, Duration::from_secs(20));
    let refused = run_with_bin(
        &host,
        &repository.dir,
        &bin,
        &format!(
            "FLUME_AGENT='{identity}' FLUME_SECRET=not-its-secret FLUME_RECORD='{}' {} ack launched -- amp",
            flume_core::record_path(&host.folder(&three), &identity),
            env!("CARGO_BIN_EXE_flume")
        ),
    );
    assert_ne!(refused.code, 0, "{}", refused.text);
    assert!(
        refused.text.contains("the secret is not"),
        "{}",
        refused.text
    );
    assert!(!seen.join("pid").exists(), "amp ran");
    assert_eq!(
        launchers_word(&host, &repository, &three),
        None,
        "a word written"
    );
}

#[test]
fn launched_outside_a_start_runs_nothing() {
    // The command-line spec's "launched from outside a start": refused
    // naming FLUME_AGENT, nothing prints hello, and the exit is non-zero.
    let host = Host::new("launched-outside");
    let repository = repository("launched-outside", None);
    let ran = host.flume(
        &repository.dir,
        &["ack", "launched", "--", "/bin/echo", "hello"],
        &[],
    );
    assert_ne!(ran.code, 0, "{}", ran.text);
    assert!(ran.text.contains("FLUME_AGENT"), "{}", ran.text);
    assert!(!ran.text.contains("hello\n"), "{}", ran.text);
}

/// A listener in front of the host's flume host, on the socket that every
/// client of it reaches, flume host itself among them: every connection
/// carried whole to flume host and back, each line a client writes kept.
struct Relay {
    asks: Arc<std::sync::Mutex<Vec<Value>>>,
}

impl Relay {
    fn before(host: &Host) -> Relay {
        let state = host.scratch.path("state");
        let socket = flume::served::socket_from(|name| match name {
            "XDG_STATE_HOME" => Some(state.clone().into_os_string()),
            common::resident::USER_SCRATCH => Some(host.user.clone().into_os_string()),
            _ => None,
        })
        .expect("flume host's socket");
        // A socket is reached by the file it is bound to, whatever its name
        // is now.
        let served = host.user.join("served.sock");
        std::fs::rename(&socket, &served).expect("flume host's socket moved");
        let listener =
            std::os::unix::net::UnixListener::bind(&socket).expect("the listener's socket");
        let asks = Arc::new(std::sync::Mutex::new(vec![]));
        let logged = asks.clone();
        std::thread::spawn(move || {
            for asker in listener.incoming().map_while(Result::ok) {
                let Ok(flume_host) = std::os::unix::net::UnixStream::connect(&served) else {
                    continue;
                };
                let (Ok(answers), Ok(answered)) = (flume_host.try_clone(), asker.try_clone())
                else {
                    continue;
                };
                std::thread::spawn(move || {
                    let (mut answers, mut answered) = (answers, answered);
                    let _ = std::io::copy(&mut answers, &mut answered);
                    let _ = answered.shutdown(std::net::Shutdown::Write);
                });
                let logged = logged.clone();
                std::thread::spawn(move || {
                    let mut flume_host = flume_host;
                    for line in BufReader::new(asker).lines().map_while(Result::ok) {
                        if let Ok(ask) = serde_json::from_str(&line) {
                            logged.lock().expect("the asks").push(ask);
                        }
                        if writeln!(flume_host, "{line}").is_err() {
                            return;
                        }
                    }
                    let _ = flume_host.shutdown(std::net::Shutdown::Write);
                });
            }
        });
        Relay { asks }
    }

    /// The asks to settle a place that flume host was sent, in order.
    fn settles(&self) -> Vec<Value> {
        let asks = self.asks.lock().expect("the asks");
        asks.iter()
            .filter(|ask| ask["ask"] == "settle")
            .cloned()
            .collect()
    }
}

/// The message-delivery spec's scenario "flume host asked".
#[test]
fn a_message_asks_flume_host_to_settle_its_place() {
    // flume host keeps a watch over the host, so a message to a place
    // settles nothing itself: recorded, it waits, and flume host, which runs
    // the command, is asked once to settle the place
    // (each-command-of-flume-asks-flume-host,
    // a-place-moves-on-as-soon-as-a-settle-reads-that-it-may).
    let host = Host::new("message-settles");
    let repository = repository("message-settles", None);
    let kinds = kinds_file(&host, false);
    let launched = host.stand_in(
        &repository.dir,
        &[
            "launch", "--kind", "fix", "--name", "one", "--kinds", &kinds, "--json",
        ],
        &[],
    );
    assert_eq!(launched.code, 0, "{}", launched.text);
    let place = host.place_of(&repository, "fix--one");
    // The watch is flume host's own, once it settled the host.
    let until = std::time::Instant::now() + Duration::from_secs(20);
    while host
        .stand_in(&repository.dir, &["status", "--json"], &[])
        .json()["status"]["host"]["watch_settled"]
        .is_null()
    {
        assert!(std::time::Instant::now() < until, "no watch over the host");
        std::thread::sleep(Duration::from_millis(100));
    }
    let relay = Relay::before(&host);
    let messaged = host.stand_in(
        &repository.dir,
        &["message", &place, "look at the nightly job", "--json"],
        &[],
    );
    assert_eq!(messaged.code, 0, "{}", messaged.text);
    let answer = messaged.json();
    let message = &answer["acted"]["status"]["messages"][0];
    assert!(message["key"].is_string(), "{answer}");
    assert_eq!(answer["acted"]["key"], message["key"], "{answer}");
    assert_eq!(message["state"], "waiting", "{answer}");
    assert_eq!(
        relay.settles(),
        [json!({"ask": "settle", "place": place})],
        "the asks to settle"
    );
}

#[test]
fn an_exit_is_recorded_and_the_place_settled() {
    // An exit recorded: the printed line of a command's run whose program
    // commits on the place's branch and exits 0 keeps its output whole and
    // records its exit, and flume host, asked to settle the place, reads
    // the run delivered; an exit told with another secret is refused and
    // writes nothing.
    let host = Host::of_flume("exited");
    let repository = repository("exited", None);
    let kinds = moving_kinds(
        &host,
        "#!/bin/sh\necho moved > moved.txt\ngit add moved.txt\ngit -c user.name=move -c user.email=move@example.com -c core.hooksPath=/dev/null commit --quiet -m moved\necho the move committed\nexit 0\n",
    );
    let params = host.scratch.path("params.json");
    std::fs::write(&params, "{\"level\": \"patch\"}\n").expect("the parameters");
    let launched = host.flume(
        &repository.dir,
        &[
            "launch",
            "--kind",
            "moving",
            "--name",
            "a",
            "--kinds",
            &kinds,
            "--params-file",
            &params.to_string_lossy(),
            "--json",
        ],
        &[],
    );
    assert_eq!(launched.code, 0, "{}", launched.text);
    let place = host.place_of(&repository, "moving--a");
    let line = printed_line(&host, &place, "main.move#1/1");
    let ran_line = run_as_a_person(&host, &repository.dir, &line);
    assert_eq!(ran_line.code, 0, "{}", ran_line.text);
    let ran_in = run_folder_of(&host, &repository, &place, "main.move#1/1", 1);
    assert!(
        std::fs::read_to_string(ran_in.join("output.log"))
            .expect("the output kept")
            .contains("the move committed"),
        "the output was not kept whole"
    );
    // The exit is a message, which flume host takes in before it settles.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while !ran_in.join("exit.json").exists() {
        assert!(
            std::time::Instant::now() < deadline,
            "the exit was not taken in"
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let exit = std::fs::read_to_string(ran_in.join("exit.json")).expect("the exit recorded");
    assert_eq!(
        serde_json::from_str::<Value>(&exit).expect("the exit's JSON"),
        json!({"exit": 0})
    );

    // flume host settled the place once asked: its status reads the run
    // delivered.
    let delivered = || {
        let status = host.flume(&repository.dir, &["status", &place, "--json"], &[]);
        let answer = status.json();
        answer["status"]["places"][0]["stages"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|stage| stage["name"] == "main.move#1/1" && stage["state"] == "delivered")
    };
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while !delivered() {
        assert!(
            std::time::Instant::now() < deadline,
            "the run was not read delivered: {}",
            host.flume(&repository.dir, &["status", &place, "--json"], &[])
                .text
        );
        std::thread::sleep(std::time::Duration::from_millis(250));
    }

    // An exit told with another secret is refused and writes nothing.
    let env_file = Path::new(&host.folder(&place))
        .join("printed")
        .read_dir()
        .expect("the printed marks")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .find(|path| path.to_string_lossy().ends_with(".env"))
        .expect("the run's environment file");
    let text = std::fs::read_to_string(&env_file).expect("the environment");
    let agent = text
        .lines()
        .find_map(|line| line.strip_prefix("FLUME_AGENT="))
        .expect("the run's identity")
        .trim_matches('\'')
        .to_string();
    let refused = host.flume(
        &repository.dir,
        &["ack", "exited", "2"],
        &[("FLUME_AGENT", &agent), ("FLUME_SECRET", "another secret")],
    );
    assert_ne!(refused.code, 0, "{}", refused.text);
    assert_eq!(
        std::fs::read_to_string(ran_in.join("exit.json")).expect("the exit recorded"),
        exit,
        "the refused ack wrote"
    );
}

/// The identity, the secret and the environment file of the agent's start
/// the printed command printed for the place's first stage.
fn printed_start(host: &Host, place: &str) -> (String, String, PathBuf) {
    let env_file = Path::new(&host.folder(place))
        .join("printed")
        .read_dir()
        .expect("the printed marks")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .find(|path| path.to_string_lossy().ends_with(".env"))
        .expect("the start's environment file");
    let text = std::fs::read_to_string(&env_file).expect("the environment");
    let value = |name: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(&format!("{name}=")))
            .unwrap_or_else(|| panic!("no {name} in the start's environment"))
            .trim_matches('\'')
            .to_string()
    };
    (value("FLUME_AGENT"), value("FLUME_SECRET"), env_file)
}

/// The variables beside its identity and secret that a printed start's
/// environment file gives and `flume ack leased` reads: its record's file
/// and its place.
fn start_variables(env_file: &Path) -> Vec<(&'static str, String)> {
    let text = std::fs::read_to_string(env_file).expect("the environment");
    ["FLUME_RECORD", "FLUME_PLACE"]
        .into_iter()
        .map(|name| {
            let value = text
                .lines()
                .find_map(|line| line.strip_prefix(&format!("{name}=")))
                .unwrap_or_else(|| panic!("no {name} in the start's environment"));
            (name, value.trim_matches('\'').to_string())
        })
        .collect()
}

/// The lease beside the printed start's environment file.
fn lease_beside(env_file: &Path) -> PathBuf {
    let text = env_file.to_string_lossy();
    PathBuf::from(format!(
        "{}.lease",
        text.strip_suffix(".env").expect("an environment file")
    ))
}

#[test]
fn a_leased_command_holds_and_ends_its_lease() {
    // The command-line spec's "A lease held and ended": the command, run in
    // a printed start's environment, copies the start's lease and exits 4;
    // the copy holds the lease renewed with sixty seconds to run, the lease
    // then holds its end with code 4, flume host settled the place, and
    // `ack leased` exits 4.
    let host = Host::of_flume("leased");
    let repository = repository("leased", None);
    let launched = launched_with(&host, &repository, "one", &["program=amp"]);
    assert_eq!(launched.code, 0, "{}", launched.text);
    let place = host.place_of(&repository, "fix--one");
    let (agent, secret, env_file) = printed_start(&host, &place);
    let lease = lease_beside(&env_file);
    let copy = host.scratch.path("lease-copy");
    let script = format!("cp '{}' '{}'; exit 4", lease.display(), copy.display());
    let more = start_variables(&env_file);
    let mut env = vec![
        ("FLUME_AGENT", agent.as_str()),
        ("FLUME_SECRET", secret.as_str()),
    ];
    env.extend(more.iter().map(|(name, value)| (*name, value.as_str())));
    let ran = host.flume(
        &repository.dir,
        &["ack", "leased", "--", "/bin/sh", "-c", &script],
        &env,
    );
    assert_eq!(ran.code, 4, "{}", ran.text);
    assert!(!ran.text.contains("not settled"), "{}", ran.text);
    let copied: Value =
        serde_json::from_str(&std::fs::read_to_string(&copy).expect("the lease copied"))
            .expect("the copy's JSON");
    assert_eq!(
        copied["until"].as_u64(),
        copied["renewed"].as_u64().map(|renewed| renewed + 60),
        "the lease while its command ran: {copied}"
    );
    let ended: Value = serde_json::from_str(&std::fs::read_to_string(&lease).expect("the lease"))
        .expect("the lease's JSON");
    assert_eq!(ended, json!({"ended": 4}));
}

#[test]
fn a_leased_command_holds_its_lease_through_an_interrupt() {
    // A Ctrl-C and a Ctrl-\ to the agent's turn go to the whole foreground
    // group of the printed line: the agent, which catches each, hears them,
    // and `ack leased` holds the lease on until the agent exits, then ends
    // it with the agent's code (an-agent-lives-until-its-machine-sends-its-exit).
    use std::os::unix::process::CommandExt;
    let host = Host::of_flume("leased-interrupt");
    let repository = repository("leased-interrupt", None);
    let launched = launched_with(&host, &repository, "one", &["program=amp"]);
    assert_eq!(launched.code, 0, "{}", launched.text);
    let place = host.place_of(&repository, "fix--one");
    let (agent, secret, env_file) = printed_start(&host, &place);
    let lease = lease_beside(&env_file);
    let (heard, go) = (host.scratch.path("heard"), host.scratch.path("go"));
    let script = format!(
        "trap 'echo int >> {heard}' INT; trap 'echo quit >> {heard}' QUIT; : > {heard}; \
         while [ ! -e {go} ]; do sleep 0.05; done; exit 5",
        heard = heard.display(),
        go = go.display(),
    );
    let words = ["ack", "leased", "--", "/bin/sh", "-c", &script];
    let more = start_variables(&env_file);
    let mut env = vec![
        ("FLUME_AGENT", agent.as_str()),
        ("FLUME_SECRET", secret.as_str()),
    ];
    env.extend(more.iter().map(|(name, value)| (*name, value.as_str())));
    let env = launch_env(&words, &env);
    let mut command = host.command(
        Path::new(env!("CARGO_BIN_EXE_flume")),
        &repository.dir,
        &env,
    );
    command.args(words).process_group(0);
    let mut holder = command.spawn().expect("flume ack leased runs");
    let group = libc::pid_t::try_from(holder.id()).expect("its group");
    let deadline = std::time::Instant::now() + Duration::from_secs(30);
    let wait_for = |done: &dyn Fn() -> bool, what: &str| {
        while !done() {
            assert!(std::time::Instant::now() < deadline, "{what}");
            std::thread::sleep(Duration::from_millis(20));
        }
    };
    wait_for(&|| heard.exists(), "the agent did not start");
    for signal in [libc::SIGINT, libc::SIGQUIT] {
        // SAFETY: a signal to the group of the holder this test started,
        // as a terminal sends a Ctrl-C or a Ctrl-\ to its foreground group.
        assert_eq!(unsafe { libc::kill(-group, signal) }, 0);
        std::thread::sleep(Duration::from_millis(200));
    }
    let read = || std::fs::read_to_string(&heard).unwrap_or_default();
    wait_for(
        &|| read().lines().count() == 2,
        "the agent did not hear both",
    );
    assert_eq!(read(), "int\nquit\n");
    assert!(
        holder.try_wait().expect("the holder").is_none(),
        "the interrupts ended the holder"
    );
    let held: Value = serde_json::from_str(&std::fs::read_to_string(&lease).expect("the lease"))
        .expect("the lease's JSON");
    assert!(held.get("until").is_some(), "the lease held: {held}");
    std::fs::write(&go, "").expect("the go");
    let status = holder.wait().expect("the holder ends");
    assert_eq!(status.code(), Some(5), "{status:?}");
    let ended: Value = serde_json::from_str(&std::fs::read_to_string(&lease).expect("the lease"))
        .expect("the lease's JSON");
    assert_eq!(ended, json!({"ended": 5}));
}

#[test]
fn a_leased_command_with_another_secret_runs_nothing() {
    // The command-line spec's "Another start's secret": refused, naming the
    // secret, no lease written and `ran` not made.
    let host = Host::of_flume("leased-refused");
    let repository = repository("leased-refused", None);
    let launched = launched_with(&host, &repository, "one", &["program=amp"]);
    assert_eq!(launched.code, 0, "{}", launched.text);
    let place = host.place_of(&repository, "fix--one");
    let (agent, _, env_file) = printed_start(&host, &place);
    let made = host.scratch.path("ran");
    let more = start_variables(&env_file);
    let mut env = vec![
        ("FLUME_AGENT", agent.as_str()),
        ("FLUME_SECRET", "another secret"),
    ];
    env.extend(more.iter().map(|(name, value)| (*name, value.as_str())));
    let ran = host.flume(
        &repository.dir,
        &["ack", "leased", "--", "touch", &made.to_string_lossy()],
        &env,
    );
    assert_ne!(ran.code, 0, "{}", ran.text);
    assert!(ran.text.contains("secret"), "{}", ran.text);
    assert!(!lease_beside(&env_file).exists(), "a lease was written");
    assert!(!made.exists(), "the command ran");
}

/// caller-acts' "A refused retry's exit": a fix's submission, which
/// its merge queue refused, retried over a merge queue that refuses each
/// submit
/// (flume-confirms-an-outcome-only-once-it-acted-on-it).
#[test]
fn a_refused_retry_of_a_submission_exits_as_a_refusal() {
    let host = Host::new("retry-refused");
    let repository = repository("retry-refused", Some(STAND_IN_QUEUE));
    let kinds = kinds_file(&host, true);
    let launched = host.stand_in(
        &repository.dir,
        &[
            "launch", "--kind", "fix", "--name", "one", "--kinds", &kinds, "--json",
        ],
        &[],
    );
    assert_eq!(launched.code, 0, "{}", launched.text);
    let place = host.place_of(&repository, "fix--one");
    commit_in(&place, "code.txt");
    let settles = host.flume_host_settles_of(&place);
    host.end_agent(&place, "code", 1);
    host.until_flume_host_settled(
        &place,
        settles,
        || !held_of(&host, &place)["submission"]["waiting"].is_null(),
        Duration::from_secs(30),
    );
    let retried = host.stand_in(&repository.dir, &["retry", &place, "--submission"], &[]);
    assert_eq!(retried.code, 1, "{}", retried.text);
    assert!(
        retried.text.contains("the stand-in queue takes nothing"),
        "{}",
        retried.text
    );
}

/// A launch from a terminal's pane that names no recipient goes through the store
/// that flume host opens, and its end reaches that pane, after flume host
/// started anew too. The pane's address holds no path of the computer, which
/// no event takes, and flume host's own store says which server it is on.
#[test]
fn a_launch_from_a_pane_reports_to_that_pane() {
    use crate::profiles::pane_stand_in;
    let host = Host::new("from-a-pane");
    // The pane's terminal stands behind one stream; the place's own is
    // printed.
    host.configure(pane_stand_in::STREAM);
    let (bin, calls) = (host.scratch.path("bin"), host.scratch.path("terminal.log"));
    std::fs::create_dir_all(&bin).expect("a folder");
    pane_stand_in::stand_in(&bin, &calls);
    let path = std::env::var("PATH").expect("a path");
    let path = format!("{}:{path}", bin.display());
    let own = [("PATH", path.as_str())];
    host.flume_host(&own);

    let repository = repository("from-a-pane", None);
    let kinds = kinds_file(&host, false);
    let socket = host.home().join(pane_stand_in::SOCKET);
    let socket = socket.to_str().expect("a path");
    let [id, server] = pane_stand_in::variables(socket);
    let pane = [("PATH", path.as_str()), ("FLUME_RECIPIENT", ""), id, server];
    // The third names the pane by its server's socket, as a person types it.
    let typed = format!("{}{socket}", pane_stand_in::ADDRESS);
    let mut addresses = std::collections::BTreeSet::new();
    for name in ["one", "two", "three"] {
        let mut launch = vec![
            "launch", "--kind", "fix", "--name", name, "--kinds", &kinds, "--json",
        ];
        if name == "three" {
            launch.extend(["--recipient", &typed]);
        }
        let env = if name == "three" { &own[..] } else { &pane[..] };
        let launched = host.stand_in(&repository.dir, &launch, env);
        assert_eq!(launched.code, 0, "{}", launched.text);
        let place = host.place_of(&repository, &format!("fix--{name}"));
        let recipients = held_of(&host, &place)["place"]["recipients"].clone();
        let recipient = recipients[0].as_str().expect("a recipient").to_string();
        assert!(
            recipient.starts_with(pane_stand_in::ADDRESS),
            "{recipients}"
        );
        assert!(!recipient.contains('/'), "{recipients}");
        addresses.insert(recipient);
        if name == "two" {
            *host.flume_host.borrow_mut() = None;
            host.flume_host(&own);
        }
        // Its agent stops short, an end that a notice carries.
        let held = held_of(&host, &place);
        let start: StartHeld =
            serde_json::from_value(held["stages"][0]["start"].clone()).expect("code's start");
        let agent = start.identity.to_string();
        let needs = ["needs", "Which base does this fix land on?", "--json"];
        let of_agent = [
            ("PATH", path.as_str()),
            ("FLUME_AGENT", agent.as_str()),
            ("FLUME_SECRET", start.secret.0.as_str()),
        ];
        let short = host.stand_in(&repository.dir, &needs, &of_agent);
        assert_eq!(short.code, 0, "{}", short.text);
        host.end_agent(&place, "code", 1);
        let told = format!("{socket} {}", pane_stand_in::PROMPTS);
        let until = std::time::Instant::now() + Duration::from_secs(20);
        loop {
            let calls = std::fs::read_to_string(&calls).unwrap_or_default();
            let mut lines = calls.lines();
            if lines.any(|line| line.starts_with(&told) && line.contains(&format!("fix--{name}"))) {
                break;
            }
            assert!(
                std::time::Instant::now() < until,
                "the pane never heard of fix--{name}: {calls}\n{}",
                host.flume_host_said()
            );
            std::thread::sleep(Duration::from_millis(100));
        }
        // Read, so that the next end is told by a notice of its own.
        let inbox = ["inbox", "--recipient", &typed, "--json"];
        let read = host.stand_in(&repository.dir, &inbox, &own);
        assert_eq!(read.code, 0, "{}", read.text);
        assert!(read.text.contains(&format!("fix--{name}")), "{}", read.text);
    }
    assert_eq!(addresses.len(), 1, "one pane by several: {addresses:?}");
}

/// caller-acts' "A client that goes away", of a retry against flume host: its
/// client is killed while the merge queue holds the submit, and flume host
/// makes the act to its end and records it
/// (each-command-of-flume-asks-flume-host).
#[test]
fn a_retry_whose_client_left_runs_to_its_end() {
    let host = Host::new("retry-left");
    let log = host.scratch.path("queue.log");
    let env = [(QUEUE_LOG, log.to_str().expect("the record's path"))];
    let repository = repository("retry-left", Some(HOLDING_QUEUE));
    let kinds = kinds_file(&host, true);
    let launch = [
        "launch", "--kind", "fix", "--name", "one", "--kinds", &kinds, "--json",
    ];
    let launched = host.stand_in(&repository.dir, &launch, &env);
    assert_eq!(launched.code, 0, "{}", launched.text);
    let place = host.place_of(&repository, "fix--one");
    let submits = || held_of(&host, &place)["submission"]["submits"].as_u64();
    let until = |what: &str, holds: &dyn Fn() -> bool| {
        let until = std::time::Instant::now() + Duration::from_secs(30);
        while !holds() {
            assert!(
                std::time::Instant::now() < until,
                "{what} never came: {}",
                host.flume_host_said()
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    };
    commit_in(&place, "code.txt");
    host.end_agent(&place, "code", 1);
    until("the first submit", &|| submits() == Some(1));

    let gate = HoldingQueue::gate(&log);
    std::fs::write(&gate, "").expect("the gate");
    let flume = Path::new(env!("CARGO_BIN_EXE_flume"));
    let mut client = host
        .command(flume, &repository.dir, &env)
        .args(["retry", &place, "--submission"])
        .stdout(std::process::Stdio::null())
        .spawn()
        .expect("the client");
    let asked = || {
        let record = std::fs::read_to_string(&log).unwrap_or_default();
        record
            .lines()
            .filter(|line| line.starts_with("submit "))
            .count()
    };
    until("the retry's submit", &|| asked() == 2);
    client.kill().expect("the client killed");
    client.wait().expect("the client's end");
    assert_eq!(submits(), Some(1), "the merge queue has not answered");
    std::fs::remove_file(&gate).expect("the gate opened");
    until("the retry's end", &|| submits() == Some(2));
    assert_eq!(asked(), 2, "the submit was made once");
}
