//! The commands against the built binary on scratch repositories bound to
//! `git-worktree` and no merge queue (section 9; design 16; command-line
//! spec). Each command runs in a process of its own, its state and the
//! host's configuration under the test's scratch directories, nothing of
//! the caller's session in its environment.
//!
//! The launches run through this test binary re-run as flume: the same
//! commands over the profiles built in, beside a stand-in agent program
//! bound by its name, which reads its start and its end from marks the
//! test writes in the place's folder, and stand-in merge queues for the
//! scenarios that need a kind that lands, one of them holding each
//! submission and recording each step for a caller's watch. Every answer read back is
//! read through flume's own binary where the scenario allows.

mod common;

use common::{git, Repository, Scratch};
use flume::commands;
use flume::host::config::{self, HostConfig};
use flume::profiles::kinds::weir::Weir;
use flume::profiles::place::git_worktree;
use flume::profiles::store::state_dir::StateDir;
use flume::profiles::{core_with, BuiltIn};
use flume_core::Answer;
use flume_seams::*;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

/// The stand-in agent program's name.
const STAND_IN: &str = "stand-in";

/// The recipient a launch's environment names, `$FLUME_RECIPIENT`, where
/// the test gives none of its own: a launch from no session that names
/// none and finds no role behind its stream is refused (7, 193).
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
/// the printed command gives a person to run reads until it runs (35).
const UNSTARTED: &str = "stand-in-unstarted";

/// The stand-in agent: it says it started, where it is `stand-in`, and
/// received its prompt at once, never asks or keeps own work, and reads
/// its session ended once the test writes the mark
/// `stand-in/<stage>-<start>` in the place's folder. It maps each mode to
/// its own word and reads none back, takes its program's own settings,
/// passing them nowhere (195), and takes every effort, passing it as
/// `--effort <word>` (197).
struct StandInAgent {
    says_started: bool,
}

fn ended_mark(folder: &str, agent: &Identity) -> PathBuf {
    Path::new(folder)
        .join(STAND_IN)
        .join(format!("{}-{}", agent.stage, agent.start))
}

impl Agent for StandInAgent {
    fn command(
        &self,
        _folder: &str,
        settings: &Settings,
        _mode: Option<&str>,
        _own: &BTreeMap<String, serde_json::Value>,
        _resume: Option<&str>,
        env: &BTreeMap<String, String>,
        _place: &PlaceRef,
        _identity: &Identity,
        _secret: &Secret,
        prompt: &str,
    ) -> AgentCommand {
        let mut args = vec![];
        if let Some(model) = &settings.model {
            args.extend(["--model".to_string(), model.clone()]);
        }
        if let Some(effort) = &settings.effort {
            args.extend(["--effort".to_string(), effort.clone()]);
        }
        if let Some(instructions) = &settings.instructions {
            args.extend(["--instructions".to_string(), instructions.clone()]);
        }
        AgentCommand {
            program: settings.program.clone().unwrap_or_default(),
            args,
            env: env.clone(),
            prompt_args: vec![prompt.to_string()],
            folder_trust: None,
            kind: None,
            files: BTreeMap::new(),
        }
    }
    fn started(&self, _folder: &str, _agent: &Identity) -> Reading {
        if self.says_started {
            Reading::Yes
        } else {
            Reading::No
        }
    }
    fn received(&self, _folder: &str, _agent: &Identity, _text: &str) -> Received {
        Received::Received {
            record: STAND_IN.into(),
        }
    }
    fn asking(&self, _folder: &str, _agent: &Identity) -> Reading {
        Reading::No
    }
    fn own_work(&self, _folder: &str, _agent: &Identity) -> Reading {
        Reading::No
    }
    fn ended(&self, folder: &str, agent: &Identity) -> Reading {
        if ended_mark(folder, agent).exists() {
            Reading::Yes
        } else {
            Reading::No
        }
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
    fn send_back(&self) -> Offered {
        Offered::NotOffered
    }
    fn guard(&self, _folder: &str, _agent: &Identity) -> Guarded {
        Guarded::NotOffered
    }
    fn on_quiet(&self) -> Offered {
        Offered::NotOffered
    }
}

/// The stand-in merge queue: the base where the repository holds it,
/// nothing submitted and nothing to collect.
struct StandInQueue;

impl MergeQueue for StandInQueue {
    fn submit(&self, _place: &PlaceRef, _head: &SubmitHead) -> Submitted {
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
    fn base_revision(&self, repository: &str, base: &str) -> BaseRevision {
        match flume::git::Git::at(repository).commit(base) {
            Ok(revision) => BaseRevision::At {
                revision: Revision::new(revision),
            },
            Err(reason) => BaseRevision::Refused { reason },
        }
    }
    fn open(&self, _repository: &str, _branch: &str, _base: &str) -> BranchOpened {
        BranchOpened::Refused {
            reason: "the stand-in queue opens nothing".into(),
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
}

/// The holding stand-in merge queue: each submission held open through
/// every round, each submit and each step a line of the file
/// `$FLUME_TEST_QUEUE_LOG`, `submit <branch>` and `step <base>`; a step
/// runs its round, deciding nothing.
struct HoldingQueue;

impl HoldingQueue {
    fn log() -> PathBuf {
        PathBuf::from(std::env::var(QUEUE_LOG).expect("the holding queue's record"))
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
        }
    }
}

impl MergeQueue for HoldingQueue {
    fn submit(&self, place: &PlaceRef, _head: &SubmitHead) -> Submitted {
        Self::record(&format!("submit {}", place.branch));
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
    fn base_revision(&self, repository: &str, base: &str) -> BaseRevision {
        StandInQueue.base_revision(repository, base)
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
}

/// The variable that has the stand-in flume make its places at
/// `<repository>/places/<kind>--<name>`, inside a clone's main worktree
/// or beside a bare repository's worktrees, as flume made them before
/// record 0027.
const PLACES_INSIDE: &str = "FLUME_TEST_PLACES_INSIDE";

/// The place profile built in, its places made in the repository's
/// directory.
struct Inside(Arc<dyn Place>);

impl Place for Inside {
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
    fn ready(&self, place: &PlaceRef, revision: &Revision) -> Readiness {
        self.0.ready(place, revision)
    }
    fn read(&self, place: &PlaceRef) -> PlaceRead {
        self.0.read(place)
    }
    fn remove(&self, place: &PlaceRef) -> Removed {
        self.0.remove(place)
    }
    fn remove_branch(&self, repository: &str, branch: &str, base: &str) -> BranchRemoved {
        self.0.remove_branch(repository, branch, base)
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
    fn agent(&self, program: &str) -> Option<Arc<dyn Agent>> {
        let says_started = match program {
            STAND_IN => true,
            UNSTARTED => false,
            _ => return None,
        };
        Some(Arc::new(StandInAgent { says_started }))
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
    let build: commands::Build = std::sync::Arc::new(|drive| {
        let home = std::env::var("HOME").unwrap_or_default();
        let state = config::flume_state()?;
        core_with(
            &state,
            HostConfig::of_host()?,
            flume::host::recipient(),
            Arc::new(StandIn(
                BuiltIn::with_login(&[("HOME", &home)]).over(&state),
            )),
            Some(vec![("HOME".into(), home)]),
            drive,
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

/// The managed layer each scratch host starts with: its flume host is the
/// test's, run as a host's service manager runs it, so a command that finds
/// none starts none (the-service-manager-starts-each-resident).
const MANAGED: &str = "[host]\nmanaged = true\n";

/// One host's scratch: flume's state, its configuration, a home, and
/// its resident once a command asks status, run as the stand-in flume
/// (flume-host-serves-status-and-its-subscription-on-its-socket).
struct Host {
    /// Ends first, before its state is taken away.
    resident: std::cell::RefCell<Option<common::resident::Resident>>,
    scratch: Scratch,
    user: PathBuf,
}

/// What a command printed and its exit status.
struct Ran {
    text: String,
    code: i32,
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
    fn new(label: &str) -> Host {
        let scratch = Scratch::new(label);
        for dir in ["state", "config/flume", "home"] {
            std::fs::create_dir_all(scratch.path(dir)).expect("the host's directory");
        }
        std::fs::write(scratch.path("config/flume/config.toml"), MANAGED)
            .expect("the configuration");
        Host {
            scratch,
            user: common::resident::user_scratch(),
            resident: std::cell::RefCell::new(None),
        }
    }

    /// A scratch host on a bare install: its settings say nothing of
    /// `managed`, so the first command that finds no flume host starts one.
    fn bare(label: &str) -> Host {
        let host = Host::new(label);
        std::fs::remove_file(host.scratch.path("config/flume/config.toml"))
            .expect("the configuration taken away");
        host
    }

    /// flume's own binary run with `words` in the scratch's root, starting
    /// no resident of the test's first.
    fn alone(&self, words: &[&str]) -> Ran {
        let output = self
            .command(
                Path::new(env!("CARGO_BIN_EXE_flume")),
                &self.scratch.root,
                &[],
            )
            .args(words)
            .output()
            .expect("flume runs");
        Ran {
            text: String::from_utf8_lossy(&output.stdout).into_owned(),
            code: output.status.code().unwrap_or(-1),
        }
    }

    /// The socket flume host answers on for this host, where one is there.
    fn socket(&self) -> Option<PathBuf> {
        std::fs::read_dir(&self.user)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .find(|path| path.extension().is_some_and(|ext| ext == "sock"))
    }

    /// The host's resident, started where none runs yet, with `env` over
    /// the host's own.
    fn resident(&self, env: &[(&str, &str)]) {
        if self.resident.borrow().is_some() {
            return;
        }
        let me = std::env::current_exe().expect("the test binary");
        let words = ["host", "--every", common::resident::EVERY];
        let mut command = self.command(&me, &self.scratch.root, env);
        command
            .env(AS_FLUME, serde_json::to_string(&words).expect("words"))
            .args([
                "--exact",
                "stand_in_flume",
                "--nocapture",
                "--test-threads=1",
                "-q",
            ]);
        *self.resident.borrow_mut() = Some(common::resident::Resident::start(command, &self.user));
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
    /// this host (C.1; record 0027).
    fn place_of(&self, repository: &Repository, place: &str) -> String {
        self.place_in(&repository.name(), place)
    }

    /// Where flume makes the place `<kind>--<name>` of the repository
    /// named by the directory `repository` on this host.
    fn place_in(&self, repository: &str, place: &str) -> String {
        git_worktree::location(repository, place, Some(&self.data())).expect("the place's location")
    }

    /// Writes the host's configuration, its flume host the test's.
    fn configure(&self, text: &str) {
        std::fs::write(
            self.scratch.path("config/flume/config.toml"),
            format!("{MANAGED}\n{text}"),
        )
        .expect("the configuration");
    }

    /// Writes the host's local layer, `config.local.toml` (C.7).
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
            if name.starts_with("FLUME_")
                || flume::profiles::caller_variables().any(|variable| variable == name)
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
        if common::resident::asks_status(words) {
            self.resident(env);
        }
        let env = launch_env(words, env);
        let output = self
            .command(Path::new(env!("CARGO_BIN_EXE_flume")), dir, &env)
            .args(words)
            .output()
            .expect("flume runs");
        Ran {
            text: String::from_utf8_lossy(&output.stdout).into_owned(),
            code: output.status.code().unwrap_or(-1),
        }
    }

    /// This test binary as flume, with the stand-ins.
    fn stand_in(&self, dir: &Path, words: &[&str], env: &[(&str, &str)]) -> Ran {
        if common::resident::asks_status(words) {
            self.resident(env);
        }
        let me = std::env::current_exe().expect("the test binary");
        let env = launch_env(words, env);
        let output = self
            .command(&me, dir, &env)
            .env(AS_FLUME, serde_json::to_string(words).expect("words"))
            .args([
                "--exact",
                "stand_in_flume",
                "--nocapture",
                "--test-threads=1",
                "-q",
            ])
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

    /// The place's own folder in the store, by its id in flume's store
    /// as status gives it.
    fn folder(&self, place: &str) -> String {
        let ran = self.flume(Path::new("/"), &["status", place, "--json"], &[]);
        let id = ran.json()["status"]["places"][0]["store_id"]
            .as_str()
            .unwrap_or_else(|| panic!("no store id for {place}: {}", ran.text))
            .to_string();
        StateDir::at(self.state()).folder(&id)
    }

    /// `over` asked of the core over this host's state, its configuration
    /// and flume's store, as its flume host builds it with the stand-ins, once that flume
    /// host has stopped, so the test leads the store meanwhile.
    fn with_core<T: Send>(&self, over: impl FnOnce(&flume_core::Engine) -> T + Send) -> T {
        self.resident.borrow_mut().take();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .start_paused(true)
            .build()
            .expect("a runtime for the store");
        let tasks = tokio_util::task::TaskTracker::new();
        let stop = tokio_util::sync::CancellationToken::new();
        let store_id = flume_core::drive::store_id_of(flume_core::drive::LOCAL_DRIVE);
        let (drive, _changes) = runtime
            .block_on(flume::profiles::drive_store(
                &self.state(),
                &store_id,
                &tasks,
                stop.child_token(),
            ))
            .expect("flume's store opens");
        let home = self.home().to_string_lossy().into_owned();
        let config = HostConfig::read_layers(
            &self.scratch.path("config/flume/config.toml"),
            &self.scratch.path("config/flume/config.local.toml"),
        )
        .expect("the host's configuration");
        let core = core_with(
            &self.state(),
            config,
            flume::host::recipient(),
            Arc::new(StandIn(
                BuiltIn::with_login(&[("HOME", &home)]).over(&self.state()),
            )),
            Some(vec![("HOME".into(), home.clone())]),
            drive,
        )
        .expect("the core over the same state");
        // The core's work on its own thread, while this one drives the
        // runtime the store's tasks run on.
        let answer = std::thread::scope(|scope| {
            let (done, answered) = tokio::sync::oneshot::channel();
            scope.spawn(move || {
                let _ = done.send(over(&core));
            });
            runtime.block_on(answered).expect("the core's work answers")
        });
        stop.cancel();
        tasks.close();
        runtime.block_on(tasks.wait());
        answer
    }

    /// Writes the stand-in agent's mark that its session ended.
    fn end_agent(&self, place: &str, stage: &str, start: u32) {
        let identity = Identity {
            repository: String::new(),
            place: String::new(),
            stage: stage.into(),
            start,
            resume: 0,
        };
        let mark = ended_mark(&self.folder(place), &identity);
        std::fs::create_dir_all(mark.parent().expect("a folder")).expect("the mark's folder");
        std::fs::write(mark, "").expect("the mark");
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
        "Do the work of the {{kind}} {{name}} in {{place}}. To stop short: {{needs}}\n",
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
    // S14, 60: status through flume's binary is the core's own answer.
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
    let ran = host.flume(&repository.dir, &["status", &place, "--json"], &[]);
    assert_eq!(ran.code, 0, "{}", ran.text);
    let person = host.flume(&repository.dir, &["status", &place], &[]);
    // The host's resident answers status, over the profiles the stand-in
    // flume builds its core with.
    let status = host.with_core(|core| core.status(Some(&PlaceId::new(&place))));
    assert_eq!(ran.answer(), status);
    assert_eq!(person.code, 0);
    assert!(
        person.text.starts_with(&format!("{place}: fix@1")),
        "{}",
        person.text
    );
}

#[test]
fn a_watch_over_a_scratch_repository() {
    // The command-line spec's "A watch over a scratch repository": a
    // caller's settle with a bound steps the submitted place's base once,
    // and status gives the host's watch with its bound, when that settle
    // began and when it ended, and says the places where something is
    // pending settle (56, 208, 225).
    let host = Host::new("settle-every");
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
    host.end_agent(&place, "code", 1);
    let settled = host.stand_in(&repository.dir, &["settle", &place, "--json"], &env);
    assert_eq!(settled.code, 0, "{}", settled.text);
    let record = || std::fs::read_to_string(host.scratch.path("queue.log")).unwrap_or_default();
    assert!(
        record().lines().any(|line| line == "submit fix/one"),
        "the place was not submitted: {}",
        record()
    );
    let steps = || {
        record()
            .lines()
            .filter(|line| line.starts_with("step "))
            .count()
    };
    host.resident(&env);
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
    assert_eq!(steps(), before + 1, "the watch's steps: {}", record());
    assert!(record().ends_with("step main\n"), "{}", record());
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
fn a_hold_after_the_launch_and_a_stall_bound() {
    // 7, 47, 130: `flume hold` with its words, refused naming why; a
    // launch's stall bound kept on the place.
    let host = Host::new("hold");
    let repository = repository("hold", None);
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
    assert_eq!(held_of(&host, &place).stall_after, 30 * 60);
    let held = answered(
        &host.flume(
            &repository.dir,
            &[
                "hold",
                "change--one",
                "--stage",
                "code",
                "waiting on the schema card",
                "--json",
            ],
            &[],
        ),
        0,
    );
    let hold = &held["acted"]["status"]["holds"][0];
    assert_eq!(held["acted"]["act"], "hold", "{held}");
    assert_eq!(hold["on"], "stage", "{held}");
    assert_eq!(hold["stage"], "code", "{held}");
    assert_eq!(hold["words"], "waiting on the schema card", "{held}");
    let running = answered(
        &host.flume(
            &repository.dir,
            &["hold", "change--one", "--stage", "construct", "x", "--json"],
            &[],
        ),
        1,
    );
    let reason = running["refused"]["refusal"]["reason"].to_string();
    assert!(reason.contains("construct"), "{reason}");
    let submission = answered(
        &host.flume(
            &repository.dir,
            &["hold", "change--one", "--submission", "x", "--json"],
            &[],
        ),
        1,
    );
    let reason = submission["refused"]["refusal"]["reason"].to_string();
    assert!(reason.contains("does not land"), "{reason}");
    let neither = host.flume(&repository.dir, &["hold", "change--one", "x"], &[]);
    assert_eq!(neither.code, 2, "{}", neither.text);
    let person = host.flume(&repository.dir, &["status", "change--one"], &[]);
    assert!(
        person.text.contains("code on hold since ")
            && person.text.contains(": waiting on the schema card"),
        "{}",
        person.text
    );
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

#[test]
fn status_over_mcp() {
    // A scripted MCP session initializes `flume mcp`, lists its tools and
    // calls `status`: the tool's result is the JSON `flume status --json`
    // gives over the same state, and nothing is written (57, 60).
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
    let status = host.flume(&repository.dir, &["status", &place, "--json"], &[]);
    let every = host.flume(&repository.dir, &["status", "--json"], &[]);
    let before = files_under(&host.state());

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
    // 60, 200: `flume list --json` is the core's own list over the same
    // state.
    let (host, repository, _) = one_unstarted_fix("list-same");
    let ran = host.flume(&repository.dir, &["list", "--json"], &[]);
    assert_eq!(ran.code, 0, "{}", ran.text);
    let every = host.flume(&repository.dir, &["list", "--all", "--json"], &[]);
    assert_eq!(every.code, 0, "{}", every.text);
    let (list, all) = host.with_core(|core| (core.list(false), core.list(true)));
    assert_eq!(ran.answer(), list);
    assert_eq!(every.answer(), all);
}

/// The place's state as flume's store holds it, through `flume store`.
fn held_of(host: &Host, place: &str) -> HeldState {
    let ran = host.flume(Path::new("/"), &["store", "--json"], &[]);
    assert_eq!(ran.code, 0, "{}", ran.text);
    let digest = flume_core::location_digest(&PlaceId::new(place));
    let mut held = ran.json()["places"]
        .as_array()
        .expect("the store's places")
        .iter()
        .map(|place| {
            serde_json::from_value::<HeldState>(place["state"].clone()).expect("a place's state")
        })
        .find(|held| held.place.location_digest == digest)
        .unwrap_or_else(|| panic!("no place at {place}: {}", ran.text));
    // Its materials, a start's secret among them, read from the place's
    // own folder by their digests, as the core reads them.
    let dir = StateDir::at(host.state());
    let id = held.store_id().expect("the place's id").to_string();
    held.each_material(&mut |slot| {
        if !slot.slot_read() {
            if let Some(bytes) = dir.material(&id, slot.slot_digest()) {
                slot.slot_fill(&bytes).expect("the material");
            }
        }
    });
    held
}

/// A wait's or an inbox's answer, its exit and its JSON as one value.
fn answered(ran: &Ran, code: i32) -> Value {
    assert_eq!(ran.code, code, "{}", ran.text);
    ran.json()
}

#[test]
fn a_wait_exits_by_its_outcome() {
    // 43, design 9: 3 still waiting, 0 delivered and read again, 2 ended
    // short, 1 refused.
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
    // Confirmed on receipt, so the next wait reads it (43; weir 103).
    let delivered = answered(&wait("construct", true), 0);
    assert_eq!(delivered["waited"]["delivered"], true, "{delivered}");
    assert_eq!(delivered["waited"]["end"]["state"], "delivered");
    assert_eq!(
        delivered["waited"]["end"]["deliveries"][0]["by"], "wait",
        "{delivered}"
    );
    let read = answered(&wait("construct", false), 0);
    assert_eq!(read["waited"]["delivered"], false, "{read}");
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
    let start = held.stages[1].start.clone().expect("code's start");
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
    // 132, 193, C.7: the host's source acme declares the planner's run in
    // its roles file, of its own kind `planner`, locked; `flume wake`
    // launches it once in its address's stream, named `<stream>-<role>`,
    // answers the run that stands after, refuses an address no source
    // declares and a name that is no address, each saying why, and the
    // run's inbox collects for its address.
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

/// The host's sources directory, beside its configuration (191, C.7).
fn sources_of(host: &Host) -> PathBuf {
    host.scratch.path("config/flume/sources")
}

/// The host's lock of kinds, beside its configuration (155, C.7).
fn host_lock(host: &Host) -> PathBuf {
    host.scratch.path("config/flume/flume.lock")
}

/// Declares the host's source `source` by its file, `kinds_dir` its
/// directory (191, C.7).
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
/// prompt saying `says`; it lands where `lands` (157, 159).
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
/// as the kinds profile reads it (156).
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

#[test]
fn kinds_lock_two_writers_at_once_and_a_removal() {
    // 74, 155: two `flume kinds lock --host` run at once as two
    // processes, each recording one kind, and both are recorded; then
    // `--remove` twice leaves acme/review@1 alone, the second changing
    // nothing.
    let (host, acme) = acme_host("lock-writers");
    let repository = repository("lock-writers", None);
    let flume = Path::new(env!("CARGO_BIN_EXE_flume"));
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
    // C.7, core.16, core.45: a launch, its settles, status and its tidy
    // leave both layers' files as they were, their content and their
    // write time.
    let host = Host::new("neither-file");
    host.configure("[streams.work]\nagents = 4\n");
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

#[test]
fn open_under_the_printed_command() {
    // 187: the printed command holds no session a person can be shown,
    // refused in its JSON, needing no repository.
    let host = Host::new("open-printed");
    host.configure("[streams.work]\nagents = 1\n");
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
fn a_key_confirmed_through_the_binary() {
    // 43; weir 102: the command-line spec's "A key confirmed through the
    // binary": the drop's end's delivery key the inbox gives, confirmed
    // twice as `boomdrive`, is confirmed with when, then confirmed before
    // with the first time, and the next inbox gives nothing.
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
    let keys: Vec<String> = collected["inbox"]["ends"]
        .as_array()
        .expect("ends")
        .iter()
        .map(|end| {
            end["end"]["delivery"]
                .as_str()
                .unwrap_or_else(|| panic!("an end with no delivery key: {collected}"))
                .to_string()
        })
        .collect();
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
        assert_eq!(answer["before"], false, "{first}");
        assert!(answer["at"].as_u64().is_some(), "{first}");
    }
    let second = confirm();
    for (first, again) in confirmed
        .iter()
        .zip(second["confirmed"]["confirmed"].as_array().expect("keys"))
    {
        assert_eq!(again["before"], true, "{second}");
        assert_eq!(again["at"], first["at"], "{second}");
    }
    let next = inbox();
    assert_eq!(next["inbox"]["ends"], json!([]), "{next}");
}

#[test]
fn an_answer_naming_no_decision() {
    // 176, section 9: a statechart kind launched over a scratch
    // repository, `flume answer` naming a region whose state carries no
    // decision exits non-zero naming it, and status of the place gives no
    // answer: the command-line spec's "An answer over a scratch
    // repository".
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
    // 7, 52, 61, 63: a caller's priority, and a done refused, each a
    // command of its own process, the stand-in flume whose core runs the
    // stand-in's agents, over a change it launched: the priority acted in
    // its JSON, exiting 0, and the done refused naming the place, exiting
    // 1, as the printed command ends no agent a person runs. What each act
    // does is its scenarios' and its words command_line's.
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
            "ac-7f3a9c41d2e8b605",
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

#[test]
fn store_asks_flume_host() {
    // The command-line spec's "Asked through the resident": a place
    // launched on a scratch host whose flume host runs is in flume's store
    // `flume_local` under the store_id status gives it, the store brought
    // with its state and its events in the order committed, the first its
    // launch's request (each-tool-keeps-its-own-store-for-each-drive).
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
    let document = store.json();
    assert_eq!(document["store"], json!("flume_local"), "{document}");
    let places = document["places"].as_array().expect("the store's places");
    assert_eq!(places.len(), 1, "{document}");
    assert_eq!(places[0]["id"], json!(store_id), "{document}");
    assert_eq!(
        places[0]["state"]["place"]["kind"]["name"],
        json!("fix"),
        "{document}"
    );
    let events = places[0]["events"].as_array().expect("the place's events");
    assert_eq!(events[0]["name"], json!("v1.LaunchAsked"), "{document}");
    assert_eq!(events[0]["event"]["place"], json!(store_id), "{document}");
    // Without --json, the same document.
    let person = host.flume(&repository.dir, &["store"], &[]);
    assert_eq!(person.code, 0, "{}", person.text);
    assert_eq!(person.json(), document);
    assert!(
        host.state().join("stores/flume_local").is_dir(),
        "flume host keeps no store's folder"
    );
}

#[test]
fn store_with_no_flume_host_is_refused() {
    // The command-line spec's "No flume host": refused, its words naming
    // the socket and the host's service manager, and no store's folder
    // made (reads-go-through-the-resident).
    let host = Host::new("store-alone");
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
        !host.state().join("stores").exists(),
        "a store's folder was made"
    );
}

#[test]
fn flume_host_refuses_a_store_another_holds() {
    // The command-line spec's "A store that is not open": flume host
    // starts while another process holds its store's folder, so it is
    // refused naming the folder, and serves no socket.
    use std::os::fd::AsRawFd as _;
    let host = Host::new("store-held");
    let folder = host.state().join("stores/flume_local");
    std::fs::create_dir_all(&folder).expect("the store's folder");
    let lock = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(folder.join("leader.lock"))
        .expect("the store's lock");
    // SAFETY: flock on a descriptor this test holds open.
    assert_eq!(
        unsafe { libc_flock(lock.as_raw_fd()) },
        0,
        "the test takes the store's lock"
    );
    let output = host
        .command(
            Path::new(env!("CARGO_BIN_EXE_flume")),
            &host.scratch.root,
            &[],
        )
        .args(["host", "--every", "1h"])
        .output()
        .expect("flume host runs");
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_ne!(output.status.code(), Some(0), "{said}");
    assert!(said.contains(&folder.display().to_string()), "{said}");
    let sockets: Vec<_> = std::fs::read_dir(&host.user)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().ends_with(".sock"))
        .map(|entry| entry.path())
        .collect();
    assert!(sockets.is_empty(), "flume host left a socket: {sockets:?}");
    drop(lock);
}

#[test]
fn a_retry_through_flume_host() {
    // The command-line spec's "A retry through the socket": the retry
    // asked of flume host, its answer the core's, printed by the command,
    // and its request in flume's store.
    let host = Host::new("retry-asked");
    let repository = repository("retry-asked", None);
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
    // The construct stage's agent ends with nothing delivered: its stage
    // is lost once flume host settles it.
    host.end_agent(&place, "construct", 1);
    let settled = host.flume(&repository.dir, &["settle", "change--one", "--json"], &[]);
    assert_eq!(settled.code, 0, "{}", settled.text);
    let lost = held_of(&host, &place);
    assert_eq!(
        lost.stages[0].state,
        StageState::Lost,
        "construct before the retry"
    );
    let retried = answered(
        &host.flume(
            &repository.dir,
            &["retry", "change--one", "--stage", "construct", "--json"],
            &[],
        ),
        0,
    );
    assert_eq!(retried["acted"]["act"], "retry", "{retried}");
    assert_eq!(retried["acted"]["place"], place.as_str(), "{retried}");
    let person = host.flume(&repository.dir, &["status", "change--one"], &[]);
    assert_eq!(person.code, 0, "{}", person.text);
    assert!(person.text.contains("change--one"), "{}", person.text);
    let store = host.flume(&repository.dir, &["store", "--json"], &[]);
    let names: Vec<String> = store.json()["places"][0]["events"]
        .as_array()
        .expect("the place's events")
        .iter()
        .map(|event| event["name"].as_str().unwrap_or_default().to_string())
        .collect();
    assert_eq!(
        names.iter().filter(|name| *name == "v1.RetryAsked").count(),
        1,
        "{names:?}"
    );
    // flume host's answer is the core's: the retry's answer as the place
    // stands, read by a core over the same state.
    let core = host.with_core(|core| {
        core.answer_of(&flume_core::Request::Retry {
            place: PlaceId::new(&place),
            target: flume_core::Retry::Stage("construct".into()),
            words: None,
            force: false,
            answering: Default::default(),
        })
        .to_value()
    });
    assert_eq!(
        retried["acted"]["status"]["stages"], core["acted"]["status"]["stages"],
        "flume host's answer and the core's"
    );
}

#[test]
fn a_launch_with_no_flume_host_is_refused() {
    // The command-line spec's "A launch where the service manager keeps
    // flume host": the host's settings say `[host] managed = true`, so it
    // is refused naming the socket and the service manager, with the exit
    // status gives for the same refusal, no worktree, branch or store's
    // folder made, and no flume host started.
    let host = Host::new("launch-alone");
    std::fs::create_dir_all(host.state()).expect("flume's state folder");
    let repository = repository("launch-alone", None);
    let kinds = kinds_file(&host, false);
    let alone = |words: &[&str]| {
        let output = host
            .command(Path::new(env!("CARGO_BIN_EXE_flume")), &repository.dir, &[])
            .env("FLUME_RECIPIENT", CALLER)
            .args(words)
            .output()
            .expect("flume runs");
        Ran {
            text: String::from_utf8_lossy(&output.stdout).into_owned(),
            code: output.status.code().unwrap_or(-1),
        }
    };
    let launch = alone(&[
        "launch", "--kind", "fix", "--name", "one", "--kinds", &kinds, "--json",
    ]);
    let reason = launch.answer().refusal().expect("a refusal").to_string();
    assert!(
        reason.contains(".sock") && reason.contains("service manager"),
        "{reason}"
    );
    let status = alone(&["status", "--json"]);
    assert!(status.answer().refusal().is_some(), "{}", status.text);
    assert_eq!(launch.code, status.code, "the exit status gives");
    assert_ne!(launch.code, 0);
    assert!(
        !Path::new(&host.place_of(&repository, "fix--one")).exists(),
        "a worktree was made"
    );
    let branches = git(&repository.dir, &["branch", "--list", "fix/*"]);
    assert!(branches.trim().is_empty(), "a branch was made: {branches}");
    assert!(
        !host.state().join("stores").exists(),
        "a store's folder was made"
    );
    assert!(
        !host.state().join("host.log").exists() && host.socket().is_none(),
        "a flume host was started"
    );
}

/// The flume host a command started on a scratch host, by the pid its
/// hello names, ended with a SIGTERM at its drop and waited for, so the
/// test leaks no process (nothing-detached).
struct Started(i32);

impl Started {
    /// The flume host answering on `host`'s socket.
    fn of(host: &Host) -> Started {
        Started(Started::pid(host))
    }

    /// The pid that the flume host answering on `host`'s socket names in
    /// its hello.
    fn pid(host: &Host) -> i32 {
        use std::io::BufRead;
        let socket = host.socket().expect("flume host's socket");
        let mut stream =
            std::os::unix::net::UnixStream::connect(&socket).expect("flume host answers");
        writeln!(stream, "{}", json!({ "hello": "test/0" })).expect("the hello");
        let mut line = String::new();
        std::io::BufReader::new(&stream)
            .read_line(&mut line)
            .expect("flume host's hello");
        let hello: Value = serde_json::from_str(&line).expect("the hello's JSON");
        i32::try_from(hello["pid"].as_u64().expect("the hello's pid")).expect("a pid")
    }

    /// Whether its process still runs.
    fn runs(&self) -> bool {
        // SAFETY: a signal of 0 to a pid only asks whether it runs.
        unsafe { nix::libc::kill(self.0, 0) == 0 }
    }
}

impl Drop for Started {
    fn drop(&mut self) {
        // SAFETY: a signal to the flume host the test's command started.
        unsafe {
            nix::libc::kill(self.0, nix::libc::SIGTERM);
        }
        let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while self.runs() && std::time::Instant::now() < until {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        if self.runs() {
            // SAFETY: as above.
            unsafe {
                nix::libc::kill(self.0, nix::libc::SIGKILL);
            }
            if !std::thread::panicking() {
                panic!(
                    "the flume host a command started did not end within a minute of its SIGTERM"
                );
            }
        }
    }
}

#[test]
fn the_first_command_on_a_bare_install_starts_flume_host() {
    // The command-line spec's "The first command on a bare install": the
    // host's settings say nothing of `managed`, so `flume status` starts
    // flume host and is answered by it, and the next command by the same
    // flume host (the-service-manager-starts-each-resident).
    let host = Host::bare("bare-first");
    let first = host.alone(&["status", "--json"]);
    let started = host.socket().map(|_| Started::of(&host));
    assert_eq!(first.code, 0, "{}", first.text);
    assert!(first.answer().refusal().is_none(), "{}", first.text);
    let started = started.expect("flume host answers");
    assert!(
        host.state().join("host.log").is_file(),
        "flume host's log is not in flume's state folder"
    );
    let second = host.alone(&["status", "--json"]);
    assert_eq!(second.code, 0, "{}", second.text);
    assert_eq!(
        Started::pid(&host),
        started.0,
        "another flume host answered the next command"
    );
    assert!(
        !host.state().join("host.log.1").exists(),
        "a second flume host was started"
    );
}

#[test]
fn two_commands_at_once_on_a_bare_install_start_one_flume_host() {
    // The command-line spec's "Two commands at once on a bare install":
    // they take the start lock in turn, so the second finds the first's
    // flume host answering and starts none.
    let host = Host::bare("bare-two");
    let asked = || {
        host.command(
            Path::new(env!("CARGO_BIN_EXE_flume")),
            &host.scratch.root,
            &[],
        )
        .args(["status", "--json"])
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("flume runs")
    };
    let (one, two) = (asked(), asked());
    let one = one.wait_with_output().expect("the first command ends");
    let two = two.wait_with_output().expect("the second command ends");
    let started = host.socket().map(|_| Started::of(&host));
    for output in [&one, &two] {
        assert_eq!(
            output.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&output.stdout)
        );
    }
    assert!(started.is_some(), "no flume host answers");
    assert!(
        !host.state().join("host.log.1").exists(),
        "two flume hosts were started"
    );
}

#[test]
fn a_flume_host_that_ends_at_its_start_refuses_its_command() {
    // The command-line spec's "A flume host that ends at its start":
    // another process holds the store's folder, so the flume host a
    // command starts on a bare install ends at its start, and the command
    // is refused naming flume host's log and what it said.
    use std::os::fd::AsRawFd as _;
    let host = Host::bare("bare-ends");
    let folder = host.state().join("stores/flume_local");
    std::fs::create_dir_all(&folder).expect("the store's folder");
    let lock = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(folder.join("leader.lock"))
        .expect("the store's lock");
    // SAFETY: flock on a descriptor this test holds open.
    assert_eq!(
        unsafe { libc_flock(lock.as_raw_fd()) },
        0,
        "the test takes the store's lock"
    );
    let ran = host.alone(&["status", "--json"]);
    let reason = ran.answer().refusal().expect("a refusal").to_string();
    let log = host.state().join("host.log");
    assert!(
        reason.contains(&log.display().to_string())
            && reason.contains("ended at its start")
            && reason.contains(&folder.display().to_string()),
        "{reason}"
    );
    assert_ne!(ran.code, 0);
    assert!(host.socket().is_none(), "flume host left a socket");
    drop(lock);
}

#[test]
fn managed_is_read_alone_beside_a_table_flume_refuses() {
    // The host-configuration spec's "Managed beside a table flume
    // refuses": the managed layer says `[host] managed = true` beside a
    // `[roles]` table, so a command that finds no flume host reads that
    // the service manager keeps it, is refused naming it, and starts none.
    let host = Host::new("managed-alone");
    host.configure("[roles]\nplanner = \"x\"\n");
    std::fs::create_dir_all(host.state()).expect("flume's state folder");
    let ran = host.alone(&["status", "--json"]);
    let reason = ran.answer().refusal().expect("a refusal").to_string();
    assert!(
        reason.contains(".sock")
            && reason.contains("service manager")
            && reason.contains("[host] managed"),
        "{reason}"
    );
    assert!(
        !host.state().join("host.log").exists() && host.socket().is_none(),
        "a flume host was started"
    );
}

/// Takes an exclusive lock on the open file `fd` without waiting.
unsafe fn libc_flock(fd: i32) -> i32 {
    nix::libc::flock(fd, nix::libc::LOCK_EX | nix::libc::LOCK_NB)
}
