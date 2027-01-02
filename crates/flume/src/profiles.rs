//! The profiles built into the binary, one module for each. The
//! repository's binding and the host's configuration bind them
//! (each-seam-is-bound-by-naming-one-profile-and-none-is-guessed). Each
//! seam has one marker line. A profile unit adds its module line below
//! that marker. The lists only grow, so the units that write the profiles
//! stay apart.

use crate::git::ChildCall;
use crate::host::config::{self, HostConfig};
use crate::host::history::GitHistory;
use crate::host::{self, RealHost};
use flume_core::{Defaults, Engine};
use flume_seams::{
    Agent, Answered, Binding, BranchRemoved, Change, Checkout, Fetcher, Host as _, Kinds,
    MakeOutcome, MergeQueue, Moved, Place, PlaceRead, PlaceRef, Readiness, ReadyStep, RecordsOf,
    Removed, Resolver, Revision, Settings, TakenUp, Terminal, Window,
};
use place::git_worktree::{self, GitWorktree, Login, PlaceData, Step};
use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use terminal::records::beside_flume_host;
use weir_bounded::Halt;

/// The variables that name the terminal session a command runs in.
pub fn session_variables() -> Vec<&'static str> {
    vec![
        "HERDR_PANE_ID",
        "HERDR_SOCKET_PATH",
        "REX_BLOCK",
        "REX_SERVER",
    ]
}

// ---- the place seam's profiles: a profile unit appends its module line below ----
pub mod place {
    pub mod git_worktree;
}

// ---- the kinds seam's profiles: a profile unit appends its module line below ----
pub mod kinds {
    pub mod weir;
}

// ---- the change seam's profiles: a profile unit appends its module line below ----
pub mod change {
    pub mod openspec;
}

// ---- the agent seam's profiles: a profile unit appends its module line below ----
pub mod agent {
    pub mod claude;
    pub mod common;
    pub mod programs;
}

// ---- the terminal seam's profiles: a profile unit appends its module line below ----
pub mod terminal {
    pub mod common;
    pub mod herdr;
    pub mod printed;
    pub mod records;
    pub mod rex;
    pub mod unanswered;
}

// ---- the merge queue seam's profiles: a profile unit appends its module line below ----
pub mod merge_queue {
    pub mod sluice;
}

// ---- the host's fetcher's profiles: a profile unit appends its module line below ----
pub mod fetcher {
    pub mod git;
    pub mod sluice;
}

// ---- the host's inbox's profiles: a profile unit appends its module line below ----
pub mod inbox {
    pub mod millpond;
}

// ---- the claim store's profiles: a profile unit appends its module line below ----
pub mod claims {
    pub mod boom;
}

// ---- the store seam's profiles: a profile unit appends its module line below ----
pub mod store {
    pub mod state_dir;
}

// ---- the drive store seam's profiles: a profile unit appends its module line below ----
pub mod drive {
    pub mod kept;
    pub mod livestore;
    pub mod queues;
}

// ---- the window seam's profiles: a profile unit appends its module line below ----
pub mod window {
    pub mod ghostty;
    pub mod printed;
    pub mod terminal;
}

/// The program that an agent runs where no layer of its settings names
/// one. The program is Claude Code
/// (an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order).
pub const DEFAULT_PROGRAM: &str = "claude";

/// How many times a kind sends a place back where the kind sets no number
/// (a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound).
pub const SEND_BACKS: u32 = 3;

/// The values that the engine is built with where the rules leave the
/// value to flume. The engine gets Claude Code with no model, instructions
/// or environment, and three send-backs
/// (an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order).
pub fn defaults() -> Defaults {
    Defaults {
        settings: Settings {
            program: Some(DEFAULT_PROGRAM.into()),
            ..Settings::default()
        },
        send_backs: SEND_BACKS,
    }
}

/// The resolver from the profile names of a binding to the profiles built
/// in (each-seam-is-bound-by-naming-one-profile-and-none-is-guessed). It
/// resolves each seam so:
///
/// - the kinds through weir's format
/// - the place through plain `git worktree`, bound with the merge queue's
///   data
/// - the change through OpenSpec
/// - the merge queue through sluice
/// - the agent by its program
/// - the terminal and the window by their names
///
/// A name that the resolver does not hold resolves to nothing, and the
/// core refuses that name. Each profile that runs git, the place and the
/// merge queue profiles, and git's history start each git process through
/// the resolver's child call
/// (each-process-a-tool-starts-goes-through-weir-residents-child-call).
#[derive(Clone)]
pub struct BuiltIn {
    /// The login environment that the steps of a place run in. Where none
    /// is given, the steps run in the host user's own.
    login: Option<Vec<(String, String)>>,
    /// The terminal profiles built for this command. The clones of the
    /// resolver share them.
    terminals: Arc<Terminals>,
    /// The child call of the process that builds the core.
    calls: ChildCall,
    /// That process's halt, which ends each wait of the core's on another
    /// tool's resident
    /// (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
    halt: Halt,
}

impl fmt::Debug for BuiltIn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BuiltIn")
            .field("login", &self.login)
            .field("terminals", &self.terminals)
            .finish_non_exhaustive()
    }
}

/// The terminal profiles that a command built, by name. The command builds
/// each profile at most once, so the host's own terminal is the same one
/// that the core is built with. The struct also holds flume's state
/// directory, where a terminal keeps the files that another program holds,
/// and the records that the terminals keep in the computer's own store. The
/// directory is unset until the core is built over the resolver
/// (each-stream-runs-its-agents-in-its-own-terminal-and-an-agent-stays-where-it-opened).
#[derive(Default)]
struct Terminals {
    state: OnceLock<PathBuf>,
    records: OnceLock<RecordsOf>,
    built: Mutex<BTreeMap<String, Arc<dyn Terminal>>>,
}

impl fmt::Debug for Terminals {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let built = self.built.lock().unwrap_or_else(PoisonError::into_inner);
        f.debug_struct("Terminals")
            .field("state", &self.state.get())
            .field("built", &built.keys().collect::<Vec<_>>())
            .finish()
    }
}

impl BuiltIn {
    /// The profiles built in, their git run through `calls`. The steps of
    /// a place run in the host user's login environment.
    pub fn new(calls: ChildCall) -> BuiltIn {
        BuiltIn {
            login: None,
            terminals: Arc::default(),
            calls,
            halt: Halt::default(),
        }
    }

    /// The profiles built in, their git run through `calls`. The steps of
    /// a place run in exactly `variables`.
    pub fn with_login(calls: ChildCall, variables: &[(&str, &str)]) -> BuiltIn {
        BuiltIn {
            login: Some(
                variables
                    .iter()
                    .map(|(name, value)| (name.to_string(), value.to_string()))
                    .collect(),
            ),
            terminals: Arc::default(),
            calls,
            halt: Halt::default(),
        }
    }

    /// The same profiles, their waits on another tool's resident ended once
    /// `halt` is set. Profiles given none wait under a halt that nothing
    /// sets (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
    pub fn with_halt(self, halt: Halt) -> BuiltIn {
        BuiltIn { halt, ..self }
    }

    /// The child call that the profiles start each git process through.
    pub fn calls(&self) -> &ChildCall {
        &self.calls
    }

    /// The same profiles, with the terminals' records those that `records`
    /// gives: flume host's own, which it alone writes, one for every core it
    /// builds. Profiles given none read flume host's over its socket
    /// ([`terminal::records`]).
    pub fn with_terminal_records(self, records: RecordsOf) -> BuiltIn {
        let _ = self.terminals.records.set(records);
        self
    }

    /// The same profiles over flume's state directory `state`, where the
    /// core built over them keeps its own. So a
    /// resolver that wraps these profiles gives terminals by name before
    /// [`core_with`] builds the core over it
    /// (each-stream-runs-its-agents-in-its-own-terminal-and-an-agent-stays-where-it-opened).
    pub fn over(self, state: &Path) -> BuiltIn {
        let _ = self.terminals.state.set(state.to_path_buf());
        self
    }

    /// The terminal profile that `name` names, or the printed command where
    /// `name` is none, over flume's state directory `state` and the
    /// terminals' records. The call gives the profile built before for this
    /// command, or builds one now and keeps it. Where no profile has the
    /// name, the call gives a refusal that names the profiles there are
    /// (each-seam-is-bound-by-naming-one-profile-and-none-is-guessed).
    fn terminal_named(
        &self,
        name: Option<&str>,
        state: &Path,
    ) -> Result<Arc<dyn Terminal>, String> {
        let name = name.unwrap_or(terminal::printed::NAME);
        let mut built = self
            .terminals
            .built
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(built) = built.get(name) {
            return Ok(built.clone());
        }
        let records = self
            .terminals
            .records
            .get_or_init(|| beside_flume_host(state));
        let profile = terminal(Some(name), state, records, self.login.as_deref())?;
        built.insert(name.into(), profile.clone());
        Ok(profile)
    }

    /// The `$XDG_DATA_HOME` of the login environment, else its
    /// `$HOME/.local/share`. None where the resolver was given no login
    /// environment.
    fn login_data(&self) -> Option<PathBuf> {
        let variables = self.login.as_ref()?;
        let given = |name: &str| {
            variables
                .iter()
                .find(|(variable, value)| variable == name && !value.is_empty())
                .map(|(_, value)| PathBuf::from(value))
        };
        Some(given("XDG_DATA_HOME").unwrap_or_else(|| {
            given("HOME")
                .unwrap_or_else(std::env::temp_dir)
                .join(".local/share")
        }))
    }
}

impl Resolver for BuiltIn {
    fn kinds(&self) -> Arc<dyn Kinds> {
        Arc::new(kinds::weir::Weir)
    }

    fn place_profiles(&self) -> Vec<String> {
        vec![git_worktree::NAME.into()]
    }

    fn place(&self, repository: &str, binding: &Binding) -> Option<Arc<dyn Place>> {
        match binding.place.as_deref() {
            None | Some(git_worktree::NAME) => Some(Arc::new(BoundPlace {
                repository: repository.into(),
                merge_queue: binding.merge_queue.clone(),
                login: self.login.clone(),
                own: self.login_data().map(|data| data.join("flume")),
                calls: self.calls.clone(),
            })),
            Some(_) => None,
        }
    }

    fn change(&self, profile: &str) -> Option<Arc<dyn Change>> {
        match profile {
            change::openspec::NAME => Some(Arc::new(change::openspec::OpenSpec::default())),
            _ => None,
        }
    }

    fn merge_queue(&self, profile: &str) -> Option<Arc<dyn MergeQueue>> {
        match profile {
            // The profile claims each place's worktree for the socket that
            // flume host serves under the core's state directory, its one
            // submitter (a-worktree-names-its-one-submitter); built before
            // the core, it claims for none.
            merge_queue::sluice::NAME => {
                let sluice = merge_queue::sluice::Sluice::new().with_halt(self.halt.clone());
                let socket = self
                    .terminals
                    .state
                    .get()
                    .and_then(|state| crate::served::socket_of(state).ok());
                Some(Arc::new(match socket {
                    Some(socket) => sluice.with_submitter_socket(&socket),
                    None => sluice,
                }))
            }
            _ => None,
        }
    }

    fn claims(&self, profile: &str) -> Option<Arc<dyn flume_seams::ClaimStore>> {
        match profile {
            claims::boom::NAME => Some(Arc::new(claims::boom::Boom::new())),
            _ => None,
        }
    }

    /// Claude Code's profile, with flume's plugin, for the program that
    /// [`DEFAULT_PROGRAM`] names, and the common profile over its entry
    /// for every other program an entry of [`agent::programs`] names, each
    /// by its name or by a path whose file name is its name. Any other
    /// program resolves to nothing, and flume refuses a launch that names
    /// it (each-seam-is-bound-by-naming-one-profile-and-none-is-guessed,
    /// flume-runs-every-program-its-terminal-can-start-under-a-profile).
    /// The plugin is written under the login environment's
    /// `$XDG_DATA_HOME`, else its `$HOME/.local/share`, where the resolver
    /// was given a login environment.
    fn agent(&self, program: &str) -> Option<Arc<dyn Agent>> {
        let entry = agent::programs::entry(program)?;
        if entry.name != agent::claude::NAME {
            return Some(Arc::new(agent::common::Common::of_host(entry)));
        }
        let claude = match self.login_data() {
            None => agent::claude::Claude::of_host(),
            Some(data) => {
                let binary = std::env::current_exe()
                    .and_then(std::fs::canonicalize)
                    .unwrap_or_else(|_| "flume".into());
                agent::claude::Claude::new(&data, &binary)
            }
        };
        Some(Arc::new(claude))
    }

    /// The terminal profile named `profile`, built at most once for the
    /// command. The host's own terminal is the same one that the core is
    /// built with. None for a name that the resolver does not hold. None
    /// also before the core is built over the resolver, while it names no
    /// state directory
    /// (each-stream-runs-its-agents-in-its-own-terminal-and-an-agent-stays-where-it-opened).
    fn terminal(&self, profile: &str) -> Option<Arc<dyn Terminal>> {
        if !terminal_profiles().iter().any(|name| name == profile) {
            return None;
        }
        let state = self.terminals.state.get()?;
        self.terminal_named(Some(profile), state).ok()
    }

    fn terminal_profiles(&self) -> Vec<String> {
        terminal_profiles()
    }

    /// The window profile named `profile`, or none for a name that the
    /// resolver does not hold. Ghostty's profile starts in the login
    /// environment that the resolver was given, where it was given one
    /// (a-person-opens-a-streams-session-by-its-name-and-the-window-is-the-persons).
    fn window(&self, profile: &str) -> Option<Arc<dyn Window>> {
        window(profile, self.login.as_deref())
    }

    fn window_profiles(&self) -> Vec<String> {
        window_profiles()
    }
}

/// The place profile over plain `git worktree` for one repository. At each
/// call, the profile is bound with the data that its merge queue profile
/// declares for the place's base:
///
/// - the readiness, asked at the revision that the place's launch read
/// - the teardown, and what lets go of a place in its stead
/// - where the base lives
///
/// A ready call is given the launch's revision, so a retry readies the
/// place as the launch did. Where no merge queue is bound, the profile
/// gets none of this data
/// (a-place-is-made-ready-only-by-its-merge-queues-equipping). The
/// resolver hands the data of one profile to the other, and neither
/// profile calls the other
/// (a-profile-implements-its-seams-interface-and-nothing-of-the-core).
/// flume's own data directory holds every place
/// (a-place-is-a-git-worktree-under-flumes-own-data-directory). That
/// directory is the login environment's where the resolver was given a
/// login environment, as the plugin's is.
struct BoundPlace {
    repository: String,
    merge_queue: Option<String>,
    login: Option<Vec<(String, String)>>,
    own: Option<PathBuf>,
    calls: ChildCall,
}

/// The name of the step that fails where flume cannot read the merge
/// queue's policy for a place's data.
const POLICY_STEP: &str = "the merge queue's policy";

/// What the merge queue `merge_queue` declares for the places of
/// `repository` on `base`. The resolver binds the place profile with this
/// data:
///
/// - the readiness: the merge queue equips the place at `revision`, the
///   revision that the launch read, where one is given. Each equipping is
///   one step, and the merge queue profile reads what the step printed.
/// - the teardown, and what lets go of a place in its stead
/// - where the base lives
///
/// Where no merge queue is bound, the data is empty
/// (a-place-is-made-ready-only-by-its-merge-queues-equipping).
pub fn place_data(
    repository: &str,
    merge_queue: Option<&str>,
    base: &str,
    revision: Option<&Revision>,
) -> Result<PlaceData, String> {
    match merge_queue {
        Some(merge_queue::sluice::NAME) => {
            let declared = merge_queue::sluice::for_place(repository, base, revision)?;
            let readiness = declared
                .equip
                .iter()
                .map(|equip| {
                    Step::read(
                        merge_queue::sluice::EQUIP,
                        equip,
                        merge_queue::sluice::equipped,
                    )
                })
                .collect();
            Ok(PlaceData {
                readiness,
                teardown: vec![Step::run(&declared.teardown, &declared.teardown)],
                lets_go: vec![Step::run(&declared.lets_go, &declared.lets_go)],
                base_remote: declared.base_remote,
            })
        }
        _ => Ok(PlaceData::default()),
    }
}

impl BoundPlace {
    /// What the merge queue declares for the places on `base`. The
    /// readiness is asked at `revision`, where one is given.
    fn data(&self, base: &str, revision: Option<&Revision>) -> Result<PlaceData, String> {
        place_data(
            &self.repository,
            self.merge_queue.as_deref(),
            base,
            revision,
        )
    }

    /// The profile bound with `data`.
    fn bound(&self, data: PlaceData) -> GitWorktree {
        let profile = match &self.login {
            Some(variables) => {
                let variables: Vec<(&str, &str)> = variables
                    .iter()
                    .map(|(name, value)| (name.as_str(), value.as_str()))
                    .collect();
                GitWorktree::with_login(data, Login::given(&variables), &self.calls)
            }
            None => GitWorktree::new(data, &self.calls),
        };
        match &self.own {
            Some(own) => profile.with_own(own),
            None => profile,
        }
    }
}

impl Place for BoundPlace {
    fn stands(&self, location: &str) -> bool {
        self.bound(PlaceData::default()).stands(location)
    }

    fn cut_off(&self, place: &PlaceRef) -> Option<String> {
        // The merge queue names the base's remote, which only what was cut
        // off needs.
        self.bound(PlaceData::default()).cut_off(place)?;
        let data = self.data(&place.base, None).unwrap_or_default();
        self.bound(data).cut_off(place)
    }

    fn location(&self, repository: &str, place: &str) -> Result<String, String> {
        self.bound(PlaceData::default()).location(repository, place)
    }

    fn make(
        &self,
        repository: &str,
        revision: &Revision,
        branch: &str,
        location: &str,
    ) -> MakeOutcome {
        self.bound(PlaceData::default())
            .make(repository, revision, branch, location)
    }

    fn take_up(&self, repository: &str, branch: &str, head: &Revision, location: &str) -> TakenUp {
        self.bound(PlaceData::default())
            .take_up(repository, branch, head, location)
    }

    fn set_aside(&self, repository: &str, branch: &str, to: &str) -> Result<Revision, String> {
        self.bound(PlaceData::default())
            .set_aside(repository, branch, to)
    }

    fn ready(&self, place: &PlaceRef, revision: &Revision) -> Readiness {
        match self.data(&place.base, Some(revision)) {
            Ok(data) => self.bound(data).ready(place, revision),
            Err(words) => Readiness {
                steps: vec![ReadyStep {
                    step: POLICY_STEP.into(),
                    passed: false,
                    words,
                }],
            },
        }
    }

    fn answer(
        &self,
        place: &PlaceRef,
        words: &[String],
        input: &str,
        env: &BTreeMap<String, String>,
    ) -> Answered {
        self.bound(PlaceData::default())
            .answer(place, words, input, env)
    }

    fn read(&self, place: &PlaceRef) -> PlaceRead {
        self.bound(PlaceData::default()).read(place)
    }

    fn remove(&self, place: &PlaceRef) -> Removed {
        match self.data(&place.base, None) {
            Ok(data) => self.bound(data).remove(place),
            Err(words) => Removed::Refused {
                step: POLICY_STEP.into(),
                words,
            },
        }
    }

    fn let_go(&self, place: &PlaceRef) -> Removed {
        match self.data(&place.base, None) {
            Ok(data) => self.bound(data).let_go(place),
            Err(words) => Removed::Refused {
                step: POLICY_STEP.into(),
                words,
            },
        }
    }

    fn remove_branch(
        &self,
        repository: &str,
        branch: &str,
        base: &str,
        ended_at: Option<&Revision>,
    ) -> BranchRemoved {
        match self.data(base, None) {
            Ok(data) => self
                .bound(data)
                .remove_branch(repository, branch, base, ended_at),
            // Without the merge queue's data for the base, nothing judges
            // the branch, so the branch stays
            // (a-branch-goes-only-when-its-base-holds-each-change-of-it).
            Err(_) => BranchRemoved::Kept { commits: vec![] },
        }
    }

    fn unmerged_head(&self, repository: &str, branch: &str, base: &str) -> Option<Revision> {
        match self.data(base, None) {
            Ok(data) => self.bound(data).unmerged_head(repository, branch, base),
            // Nothing judges the branch, so it is kept.
            Err(_) => git_worktree::branch_head(repository, branch),
        }
    }

    /// The checkouts of a standing role take no readiness and no teardown.
    /// So the profile reads nothing of the merge queue's for them
    /// (a-place-is-made-ready-only-by-its-merge-queues-equipping).
    fn make_checkouts(&self, location: &str, checkouts: &[Checkout]) -> MakeOutcome {
        self.bound(PlaceData::default())
            .make_checkouts(location, checkouts)
    }

    fn move_checkout(&self, checkout: &PlaceRef, revision: &Revision) -> Moved {
        self.bound(PlaceData::default())
            .move_checkout(checkout, revision)
    }

    fn remove_checkouts(&self, location: &str, checkouts: &[Checkout]) -> Removed {
        self.bound(PlaceData::default())
            .remove_checkouts(location, checkouts)
    }
}

/// flume's own binary by its absolute path, as the host names its launcher:
/// the printed command's lines lead with its `ack leased`.
fn flume_binary() -> PathBuf {
    let exe = std::env::current_exe()
        .or_else(|_| std::env::args_os().next().map(PathBuf::from).ok_or(()))
        .unwrap_or_else(|()| PathBuf::from("flume"));
    std::path::absolute(&exe).unwrap_or(exe)
}

/// The names of the terminal profiles built in, as `[host] multiplexer`
/// gives them. Where `[host] multiplexer` names none, the terminal is the
/// printed command
/// (each-seam-is-bound-by-naming-one-profile-and-none-is-guessed).
pub fn terminal_profiles() -> Vec<String> {
    vec![
        terminal::printed::NAME.into(),
        terminal::herdr::NAME.into(),
        terminal::rex::NAME.into(),
    ]
}

/// Why the terminal profile `terminal` can give no session the name
/// `session`, with what may stand in one; none for a name that its terminal
/// takes, and for a terminal that no profile here checks a name for.
pub fn session_refused(terminal: &str, session: &str) -> Option<String> {
    match terminal {
        terminal::herdr::NAME => terminal::herdr::session_refused(session),
        _ => None,
    }
}

/// The terminal profile that `name` binds for the host, or a refusal that
/// names the profiles there are. The profile keeps what it makes in the
/// records that `records` gives by its name, and the files that another
/// program holds, a server's socket among them, under flume's state
/// directory `state`. Where `login` is given, the profile's
/// panes get exactly `login` as the host user's login environment
/// (each-seam-is-bound-by-naming-one-profile-and-none-is-guessed).
pub fn terminal(
    name: Option<&str>,
    state: &Path,
    records: &RecordsOf,
    login: Option<&[(String, String)]>,
) -> Result<Arc<dyn Terminal>, String> {
    match name {
        None | Some(terminal::printed::NAME) => Ok(Arc::new(terminal::printed::Printed::new(
            flume_binary(),
            records(terminal::printed::NAME),
        ))),
        Some(terminal::herdr::NAME) => {
            let mut herdr = terminal::herdr::Herdr::new(
                terminal::herdr::Server::Session(terminal::herdr::SESSION.into()),
                state.join("terminal/herdr"),
                records(terminal::herdr::NAME),
            )
            .with_caller(terminal::herdr::caller())
            .with_plugin(terminal::herdr::plugin_state(state));
            if let Some(login) = login {
                herdr = herdr.with_login(login);
            }
            Ok(Arc::new(herdr))
        }
        Some(terminal::rex::NAME) => {
            let records = records(terminal::rex::NAME);
            let mut rex = terminal::rex::Rex::new(state.join("terminal/rex"), records)
                .with_caller(terminal::rex::caller());
            if let Some(login) = login {
                rex = rex.with_login(login);
            }
            Ok(Arc::new(rex))
        }
        Some(other) => Err(format!(
            "the host's configuration names the terminal {other}, and no terminal profile is named {other}; the terminal profiles there are: {}",
            terminal_profiles().join(", ")
        )),
    }
}

/// The names of the window profiles built in, as `terminal_app` gives
/// them. Where no `terminal_app` names one, the window is the printed
/// window
/// (a-person-opens-a-streams-session-by-its-name-and-the-window-is-the-persons).
pub fn window_profiles() -> Vec<String> {
    vec![
        window::ghostty::NAME.into(),
        window::terminal::NAME.into(),
        window::printed::NAME.into(),
    ]
}

/// The window profile that `name` names, for the host's own system, or
/// none for a name that no profile holds. Where `login` is given, Ghostty
/// starts in exactly `login` as the host user's login environment
/// (a-person-opens-a-streams-session-by-its-name-and-the-window-is-the-persons).
pub fn window(name: &str, login: Option<&[(String, String)]>) -> Option<Arc<dyn Window>> {
    match name {
        window::printed::NAME => Some(Arc::new(window::printed::PrintedWindow)),
        window::ghostty::NAME => {
            let ghostty = window::ghostty::Ghostty::new();
            Some(Arc::new(match login {
                Some(login) => {
                    let login: Vec<(&str, &str)> = login
                        .iter()
                        .map(|(name, value)| (name.as_str(), value.as_str()))
                        .collect();
                    ghostty.with_login(&login)
                }
                None => ghostty,
            }))
        }
        window::terminal::NAME => Some(Arc::new(window::terminal::TerminalApp::new())),
        _ => None,
    }
}

/// The core over the profiles built in, for one command on this host, each
/// of its git processes started through `calls`, the child call of the
/// process that builds it.
///
/// - flume's state is in `$XDG_STATE_HOME/flume`.
/// - The host's configuration is `$XDG_CONFIG_HOME/flume/config.toml`,
///   with `config.local.toml` read over it.
/// - The recipient is the one that `$FLUME_RECIPIENT` names.
///
/// The call refuses a configuration that it cannot read, and names the
/// fault (the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it).
/// The core hands its signals to the process's telemetry, which sends as the
/// managed layer's `[telemetry]` says at each build
/// (flumes-telemetry-goes-only-where-the-hosts-managed-layer-says).
/// Each wait of the core's on another tool's resident ends once `halt` is
/// set, the halt of the process that builds it
/// (no-wait-on-another-tool-holds-a-resident-past-its-bounds). Its terminals
/// keep their records in `records`, flume host's own, where it is given, and
/// otherwise read those of the host's flume host.
pub fn core(calls: ChildCall, halt: Halt, records: Option<RecordsOf>) -> Result<Engine, String> {
    let config = HostConfig::of_host()?;
    let telemetry = crate::telemetry::held(config.telemetry.as_ref());
    let mut profiles = BuiltIn::new(calls).with_halt(halt);
    if let Some(records) = records {
        profiles = profiles.with_terminal_records(records);
    }
    Ok(
        core_over(&config::flume_state()?, config, host::recipient(), profiles)?
            .with_telemetry(telemetry),
    )
}

/// The child call of a process with no runtime: weir-resident's `Direct`
/// on flume's state folder `state`, which is made where it does not
/// stand; refused with words that name the folder where it cannot be made
/// (each-process-a-tool-starts-goes-through-weir-residents-child-call).
pub fn direct(state: &Path) -> Result<ChildCall, String> {
    std::fs::create_dir_all(state)
        .and_then(|()| weir_resident::children::Direct::new(state))
        .map(|direct| ChildCall::of(Arc::new(direct)))
        .map_err(|error| {
            format!(
                "flume's child call on its state folder {} could not be made: {error}",
                state.display()
            )
        })
}

/// The core over `resolver`, with flume's [`defaults`]. The core gets:
///
/// - the terminal that `config` binds, built through `resolver`, so the
///   terminal that `resolver` gives by that name is the core's own
///   (each-stream-runs-its-agents-in-its-own-terminal-and-an-agent-stays-where-it-opened)
/// - the store in flume's state directory `state`
/// - git's history, its git run through the child call of `resolver`
/// - the host with `config` and `recipient`, and the login environment
///   that `resolver` was given, where it was given one
pub fn core_over(
    state: &Path,
    config: HostConfig,
    recipient: Option<String>,
    resolver: BuiltIn,
) -> Result<Engine, String> {
    let login = resolver.login.clone();
    let calls = resolver.calls.clone();
    let halt = resolver.halt.clone();
    let resolver = resolver.over(state);
    let terminal = resolver.terminal_named(config.terminal.as_deref(), state)?;
    core_built(
        state,
        config,
        recipient,
        Arc::new(resolver),
        calls,
        halt,
        login,
        terminal,
    )
}

/// The core over any resolver, as [`core_over`] builds it over the
/// profiles built in. The core gets:
///
/// - the terminal that `config` binds: the one that `resolver` gives by
///   that name, where it gives one, so a start in the host's own terminal
///   reaches the core's own
///   (each-stream-runs-its-agents-in-its-own-terminal-and-an-agent-stays-where-it-opened)
/// - the store in `state`
/// - git's history, which starts no git
/// - the host's fetcher that `config` names, [`fetcher`], its git run
///   through `calls` and its floor read on the host's clock
/// - the host with `config` and `recipient`, and exactly `login` as the
///   host user's login environment, where `login` is given
///
/// Its fetcher waits under a halt that nothing sets.
///
/// A test binds a stand-in agent program through this call.
pub fn core_with(
    state: &Path,
    config: HostConfig,
    recipient: Option<String>,
    resolver: Arc<dyn Resolver>,
    calls: ChildCall,
    login: Option<Vec<(String, String)>>,
) -> Result<Engine, String> {
    let named = config.terminal.as_deref();
    let own = match resolver.terminal(named.unwrap_or(terminal::printed::NAME)) {
        Some(own) => own,
        None => terminal(named, state, &beside_flume_host(state), login.as_deref())?,
    };
    let halt = Halt::default();
    core_built(state, config, recipient, resolver, calls, halt, login, own)
}

/// The core over `resolver` and the host's own `terminal`, as
/// [`core_with`] builds it, the waits of the host's fetcher on another
/// tool's resident ended by `halt`.
#[allow(clippy::too_many_arguments)]
fn core_built(
    state: &Path,
    config: HostConfig,
    recipient: Option<String>,
    resolver: Arc<dyn Resolver>,
    calls: ChildCall,
    halt: Halt,
    login: Option<Vec<(String, String)>>,
    terminal: Arc<dyn Terminal>,
) -> Result<Engine, String> {
    let named = config.fetcher.clone();
    let mut host = RealHost::new(state, config, recipient);
    if let Some(login) = &login {
        host = host.with_login(login);
    }
    let host = Arc::new(host);
    let clock = clock_of(host.clone());
    let fetcher = fetcher(state, named.as_deref(), calls, clock, halt)?;
    Ok(Engine::new(
        resolver,
        terminal,
        Arc::new(store::state_dir::StateDir::at(state)),
        // Every process reaches flume's store through flume host's socket.
        // flume host gives the cores of its own process the store that it
        // holds open (reads-go-through-the-resident).
        Arc::new(crate::served::SocketDrives::new(crate::served::socket_of(
            state,
        ))),
        Arc::new(GitHistory::new()),
        host,
        defaults(),
    )
    // Each act reads its base through the host's fetcher, which the host's
    // configuration names
    // (flume-reads-whether-a-host-runs-sluice-from-one-fact).
    .with_fetcher(fetcher)
    // Every process reaches the claims of the hand-overs in flight through
    // flume host's socket, and flume host gives its own cores the claims it
    // holds (flume-host-holds-the-claims-of-hand-overs-in-flight).
    .with_claims(Arc::new(crate::served::SocketClaims::new(
        crate::served::socket_of(state),
    )))
    // Every process asks flume host for each claim of a place's worktree,
    // each submit, each take and each release, and flume host's own cores
    // make them themselves (a-worktree-names-its-one-submitter).
    .with_submitter(Arc::new(crate::served::SocketSubmitter::new(
        crate::served::socket_of(state),
    ))))
}

/// The host's fetcher that `named`, `[host] fetcher` of the managed
/// layer, names: [`fetcher::sluice`] for `sluice`, which asks sluice host,
/// each wait of its asks ended once `halt` is set;
/// [`fetcher::git`] for `git` or where it names none, flume's own fetch at
/// a launch alone, its records in flume's state folder `state`, its git run
/// through `calls`, its floor read on `clock`, the host's. Any other word
/// is refused naming `host.fetcher` and the two profiles
/// (flume-reads-whether-a-host-runs-sluice-from-one-fact,
/// each-seam-is-bound-by-naming-one-profile-and-none-is-guessed).
pub fn fetcher(
    state: &Path,
    named: Option<&str>,
    calls: ChildCall,
    clock: fetcher::git::Clock,
    halt: Halt,
) -> Result<Arc<dyn Fetcher>, String> {
    Ok(match fetcher_profile(named)? {
        fetcher::sluice::NAME => Arc::new(fetcher::sluice::SluiceFetcher::new().with_halt(halt)),
        _ => Arc::new(fetcher::git::GitFetcher::new(state, calls, clock)),
    })
}

/// The name of the profile of the host's fetcher that `named` binds:
/// `sluice` or `git`, `git` where it names none; any other word refused
/// naming `host.fetcher` and the two profiles.
pub fn fetcher_profile(named: Option<&str>) -> Result<&'static str, String> {
    match named {
        None | Some(fetcher::git::NAME) => Ok(fetcher::git::NAME),
        Some(fetcher::sluice::NAME) => Ok(fetcher::sluice::NAME),
        Some(other) => Err(format!(
            "host.fetcher names {other}, which is no fetcher's profile: it is {} or {}",
            fetcher::sluice::NAME,
            fetcher::git::NAME
        )),
    }
}

/// The host's inbox that `named`, `[host] inbox` of the managed layer,
/// names: [`inbox::millpond`] for `millpond`, which runs millpond from
/// `PATH`; none where it names none, and then the host keeps no drive's
/// follows; any other word refused naming `host.inbox` and the profiles
/// (each-seam-is-bound-by-naming-one-profile-and-none-is-guessed,
/// a-drive-follows-releases-by-one-choice-and-one-yes).
pub fn inbox(named: Option<&str>) -> Result<Option<Arc<dyn flume_seams::inbox::Inbox>>, String> {
    let Some(named) = named else {
        return Ok(None);
    };
    Ok(match inbox_profile(named)? {
        inbox::millpond::NAME => Some(Arc::new(inbox::millpond::MillpondInbox::new())),
        other => {
            return Err(format!(
                "host.inbox names {other}, which no inbox's profile builds"
            ))
        }
    })
}

/// The profiles of the host's inbox, by name, as `[host] inbox` binds
/// them.
pub fn inbox_profiles() -> Vec<&'static str> {
    vec![inbox::millpond::NAME]
}

/// The name of the profile of the host's inbox that `named`, `[host]
/// inbox` of the managed layer, binds; any other word refused naming
/// `host.inbox` and the profiles
/// (each-seam-is-bound-by-naming-one-profile-and-none-is-guessed).
pub fn inbox_profile(named: &str) -> Result<&'static str, String> {
    inbox_profiles()
        .into_iter()
        .find(|profile| *profile == named)
        .ok_or_else(|| {
            format!(
                "host.inbox names {named}, which is no inbox's profile: it is {}",
                inbox_profiles().join(" or ")
            )
        })
}

/// The clock of `host`, as the git fetcher reads its floor on it.
fn clock_of(host: Arc<RealHost>) -> fetcher::git::Clock {
    Arc::new(move || host.now())
}

/// The host's fetcher of this host, as [`fetcher`] builds it from the
/// host's configuration and flume's state folder, for a command that
/// records a default branch before it builds its core: a launch naming no
/// base (flume-reads-whether-a-host-runs-sluice-from-one-fact).
pub fn host_fetcher(calls: ChildCall) -> Result<Arc<dyn Fetcher>, String> {
    let state = config::flume_state()?;
    let config = HostConfig::of_host()?;
    let named = config.fetcher.clone();
    let host = Arc::new(RealHost::new(&state, config, None));
    fetcher(
        &state,
        named.as_deref(),
        calls,
        clock_of(host),
        Halt::default(),
    )
}

/// The words that `flume hook` takes. Each hook of the agent program's
/// plugin has one word. The status line that the plugin's module pins has
/// one, and so do the usage windows that the module passes
/// (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).
pub fn hook_events() -> Vec<&'static str> {
    agent::claude::hook::EVENTS
        .iter()
        .map(|(word, _)| *word)
        .chain([
            agent::claude::status_line::EVENT,
            agent::claude::windows::EVENT,
        ])
        .collect()
}

/// The subscription that `flume host` holds to the merge queue's resident.
/// The subscription is to sluice host, since sluice is the one merge queue
/// whose resident serves a subscription
/// (flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription,
/// code-outside-a-profile-names-no-tool).
pub fn merge_queue_subscription() -> merge_queue::sluice::subscription::Subscription {
    merge_queue::sluice::subscription::Subscription::of_host()
}

/// The folder, in flume's data folder and in its state folder, that holds
/// flume's stores, with one folder for each store by its id. weir-resident
/// keeps a tool's stores there
/// (a-tool-opens-its-store-for-a-drive-through-weir-resident,
/// a-history-that-only-its-host-holds-lives-in-the-data-folder). The watch
/// of flume's state folder passes over this folder.
pub const DRIVE_STORES: &str = weir_resident::store::STORES;

/// Opens flume's store of the drive `drive`, `flume_<drive>`, through
/// weir-resident in flume's data folder or state folder of `folders`, on
/// the current runtime: where it lies, and else in the data folder for a
/// store with no backend and in the state folder for a copy the cloud
/// gives back (a-history-that-only-its-host-holds-lives-in-the-data-folder).
/// The store's tables name this binary's build, [`crate::version::LINE`]
/// (a-copy-names-its-build-by-the-default-of-an-empty-build-table).
/// The store is LiveStore's, the one profile of the drive store seam.
/// `attached` is the `host.toml` that attaches the drive, with the source
/// of its sync tokens, or none. The store's task runs on the tracker of
/// `tasks` and ends under a child of their token. The store opens as the
/// cloud speaks it, so its commit refuses an event that the cloud would
/// refuse (a-refused-push-waits-on-its-copy-and-is-shown). Where the store
/// cannot be opened, the call gives why and names the folder. weir-resident
/// gives the store its backend from `attached`, and the profile chooses none
/// (each-seam-is-bound-by-naming-one-profile-and-none-is-guessed,
/// a-tool-opens-its-store-for-a-drive-through-weir-resident,
/// a-store-syncs-with-its-object-while-host-toml-names-its-drive).
pub async fn drive_store(
    folders: &weir_resident::store::Folders,
    drive: &str,
    attached: Option<weir_resident::sync::Attached>,
    tasks: &weir_resident::tasks::Tasks,
    live: Arc<flume_core::machine::words::LiveSecrets>,
) -> Result<drive::livestore::LiveStoreDrive, String> {
    opened(
        folders,
        drive,
        drive::livestore::DRIVE,
        attached,
        tasks,
        live,
    )
    .await
}

/// The computer's own store, `flume_host`, which holds the events of
/// `flume-host-store` and the deliveries to the roles of this computer. No
/// `host.toml` attaches it, so it has no backend and never syncs
/// (a-hosts-own-bookkeeping-stays-apart-from-every-drive).
pub async fn host_store(
    folders: &weir_resident::store::Folders,
    tasks: &weir_resident::tasks::Tasks,
    live: Arc<flume_core::machine::words::LiveSecrets>,
) -> Result<drive::livestore::LiveStoreDrive, String> {
    opened(
        folders,
        flume_seams::HOST_STORE,
        drive::livestore::HOST,
        None,
        tasks,
        live,
    )
    .await
}

/// The folders of this computer that flume knows as it opens a store, none of
/// which an event may hold but in a field for a path: its user's home, and
/// flume's data folder and state folder.
fn known_folders(folders: &weir_resident::store::Folders) -> Vec<String> {
    [&folders.data, &folders.state]
        .into_iter()
        .map(|folder| folder.to_string_lossy().into_owned())
        .chain(std::env::var("HOME"))
        .collect()
}

/// Opens the store of `drive`, which holds what `holds` says. Its commit
/// refuses an event that holds a secret, or a path of this computer in a
/// field that is for none
/// (each-event-of-a-place-holds-its-own-facts).
async fn opened(
    folders: &weir_resident::store::Folders,
    drive: &str,
    holds: drive::livestore::Holds,
    attached: Option<weir_resident::sync::Attached>,
    tasks: &weir_resident::tasks::Tasks,
    live: Arc<flume_core::machine::words::LiveSecrets>,
) -> Result<drive::livestore::LiveStoreDrive, String> {
    let mut opening = weir_resident::store::Opening::new(
        folders,
        flume_core::drive::STORE,
        drive,
        (holds.schema)(),
        holds.spoken,
        weir_resident::store::Build::new(crate::version::REVISION, crate::version::BUILD),
    );
    opening.attached = attached;
    opening.fields = (holds.fields)();
    opening.fields.folders = known_folders(folders);
    opening.fields.own = Some(Arc::new(drive::livestore::LiveStarts(live)));
    let open = weir_resident::store::open(opening, tasks.tracker(), tasks.token().child_token())
        .await
        .map_err(|error| error.to_string())?;
    Ok(drive::livestore::LiveStoreDrive::new(
        open,
        tokio::runtime::Handle::current(),
        holds.versions,
    ))
}

/// flume's store of a drive, as the drive store's profile opens it. This
/// type gives the wait on the store's moves with no answer
/// (code-outside-a-profile-names-no-tool).
pub type OpenDrive = drive::livestore::LiveStoreDrive;

/// The queues that give each place its turns.
pub use drive::queues::PlaceQueues;

/// weir-resident's wait on the moves with no answer in flume's store, as
/// the drive store's profile gives it from `LiveStoreDrive::follow_moves`.
/// So flume host's lead names no item of LiveStore
/// (code-outside-a-profile-names-no-tool,
/// a-wait-follows-one-things-rows-and-wakes-on-its-commits-and-each-minute).
pub use drive::livestore::MovesWait;

/// weir-resident's wait on a store's shut alone, as the drive store's profile
/// gives it from `LiveStoreDrive::follow_shut`. So flume host's lead names no
/// item of LiveStore (code-outside-a-profile-names-no-tool).
pub use drive::livestore::ShutWait;

/// weir-resident's wait on the live controls that the host has not answered
/// in flume's store, as the drive store's profile gives it from
/// `LiveStoreDrive::follow_controls`. So flume host's lead names no item of
/// LiveStore (code-outside-a-profile-names-no-tool,
/// a-wait-follows-one-things-rows-and-wakes-on-its-commits-and-each-minute).
pub use drive::livestore::ControlsWait;

/// weir-resident's wait on the open requests to merge in flume's store, as
/// the drive store's profile gives it from
/// `LiveStoreDrive::follow_merge_requests`. So flume host's lead names no item
/// of LiveStore (code-outside-a-profile-names-no-tool,
/// a-wait-follows-one-things-rows-and-wakes-on-its-commits-and-each-minute).
pub use drive::livestore::MergeRequestsWait;

/// weir-resident's wait on the offers, takes and declines of flume's
/// store, as the drive store's profile gives it from
/// `LiveStoreDrive::follow_offers`. So flume host's lead names no item of
/// LiveStore (code-outside-a-profile-names-no-tool).
pub use drive::livestore::OffersWait;

/// Why no agents table can name the tool `name`, where the list of the agent
/// program's profile has no such word. Claude Code's profile alone gives its
/// program a list, so its list is the one that every table is held to, also
/// where the table names another program
/// (code-outside-a-profile-names-no-tool).
pub fn tool_listed(name: &str) -> Result<(), String> {
    agent::claude::listed::tool_listed(name)
}

/// What the working copy at `top` and each folder of `packages` declare, by
/// the identity of each kind, read as a launch reads them; or every fault
/// ([`kinds::weir::check`]).
pub fn kinds_checked(top: &Path, packages: &[PathBuf]) -> Result<Vec<String>, String> {
    kinds::weir::check(top, packages)
}

/// Whether the hook for `event` reads its input on standard input. Every
/// hook of the agent program reads its input, and so does the report of
/// the usage windows. The status line reads none.
pub fn hook_reads_input(event: &str) -> bool {
    event != agent::claude::status_line::EVENT
}

/// What the agent program's hook for `event` answers to `input`, in the
/// agent that this process's environment names, and why flume host did not
/// answer the hook, where it did not. What the hook has to say it leaves as
/// a message in the place's own folder ([`crate::messages`]). What it needs
/// of the core `asks` gives, as [`hook_answered`] does, for the input that
/// it is handed: a submitted prompt's key, never its words. Outside an agent
/// that flume started, only SessionStart's hook answers, with what waits on
/// the session that the terminal names.
pub fn hook(
    event: &str,
    input: &str,
    asks: &dyn Fn(&str) -> Result<String, String>,
) -> (String, Option<String>) {
    let start = agent::claude::hook::Start::of_process();
    let text = agent::claude::hook::hook_asking(event, input, &start, asks);
    (text, start.why_unanswered())
}

/// What the hook for `event` with `input` needs of the core that `build`
/// gives, for the caller whose command runs on this thread
/// ([`crate::commands::asked::var`]). Only a submitted prompt's hook writes,
/// where a question of its agent is open ([`Engine::prompt_typed`]).
pub fn hook_answered(
    event: &str,
    input: &str,
    build: &dyn Fn() -> Result<Engine, String>,
) -> Result<String, String> {
    let env = crate::commands::asked::names()
        .into_iter()
        .filter_map(|name| Some((name.to_string(), crate::commands::asked::var(name)?)))
        .collect();
    agent::claude::hook::answered(
        event,
        input,
        &agent::claude::hook::Start::of(env, None),
        build,
    )
}

/// Writes what a hook of the start `agent` said in the message `id` to the
/// record in the place's own `folder`, as its program's profile keeps it.
/// What the core is to look at in the record now.
pub fn take_said(
    folder: &str,
    agent: &str,
    id: &str,
    said: &serde_json::Value,
) -> Result<crate::messages::Took, crate::messages::Untaken> {
    agent::claude::hook::take(folder, agent, id, said)
}

/// The started ack of the agent that this process's environment names, and
/// why flume host did not hear of it, where it did not. The ack carries the
/// agent's session, transcript, source and plugin version, and measures the
/// transcript's length. It is left for flume host only where the start's
/// record matches it. Where the start resumes a session, the match includes
/// that session
/// (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
pub fn ack_started(
    session: &str,
    transcript: &str,
    source: &str,
    plugin_version: &str,
) -> (Result<String, String>, Option<String>) {
    let start = agent::claude::hook::Start::of_process();
    let acked = agent::claude::hook::ack_started(
        &start,
        &agent::claude::record::Started {
            session_id: session.into(),
            transcript_path: transcript.into(),
            source: source.into(),
            plugin_version: plugin_version.into(),
            from: 0,
        },
    );
    (acked, start.why_unanswered())
}

/// The received ack of the agent that this process's environment names,
/// with the digest of the submitted prompt, and why flume host did not hear
/// of it, where it did not
/// (flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt).
/// At the start's first prompt, the ack is refused where the session's
/// mode, in its program's word, differs from the start's recorded mode
/// (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word,
/// an-agents-mode-is-one-of-flumes-four-or-its-programs-own-mapped-exactly).
pub fn ack_received(digest: &str, mode: Option<&str>) -> (Result<String, String>, Option<String>) {
    let start = agent::claude::hook::Start::of_process();
    let acked = agent::claude::hook::ack_received(&start, digest, mode, "", "")
        .map_err(agent::claude::hook::Unacked::words);
    (acked, start.why_unanswered())
}

/// The variables that the account's settings file `settings` gives a start
/// beneath this process's environment, or why the file does not read, as the
/// agent program's profile reads it
/// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
pub fn account_variables(settings: &Path) -> Result<BTreeMap<String, String>, String> {
    let account = agent::claude::account::Account::read(settings.into())?;
    Ok(account.variables(&std::env::vars().collect()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use flume_seams::{ConfigLayer, LocalLayer};

    /// The profile `config`'s fetcher is, or why it is refused; each
    /// built as the core builds it.
    fn named(config: &HostConfig) -> Result<&'static str, String> {
        let state =
            std::env::temp_dir().join(format!("flume-fetcher-named-{}", std::process::id()));
        let built = fetcher(
            &state,
            config.fetcher.as_deref(),
            crate::git::direct(&state),
            Arc::new(|| 0),
            Halt::default(),
        )
        .map(drop);
        let _ = std::fs::remove_dir_all(&state);
        built.and_then(|()| fetcher_profile(config.fetcher.as_deref()))
    }

    /// host-configuration's "The sluice fetcher named", "No fetcher named",
    /// "A fetcher refused" and "A fetcher in the local layer" (C.7;
    /// flume-reads-whether-a-host-runs-sluice-from-one-fact).
    #[test]
    fn the_hosts_fetcher_is_the_managed_layers() {
        let config = HostConfig::layers("[host]\nfetcher = \"sluice\"\n", None).unwrap();
        assert_eq!(named(&config), Ok(fetcher::sluice::NAME));
        let value = config
            .configuration
            .values
            .iter()
            .find(|value| value.key == "host.fetcher")
            .map(|value| (value.value.clone(), value.layer));
        assert_eq!(
            value,
            Some(("\"sluice\"".to_string(), ConfigLayer::Managed)),
            "status gives host.fetcher from the managed layer"
        );

        let none = HostConfig::layers("[host]\nmax_agents = 3\n", None).unwrap();
        assert_eq!(none.fetcher, None);
        assert_eq!(named(&none), Ok(fetcher::git::NAME));
        let git = HostConfig::layers("[host]\nfetcher = \"git\"\n", None).unwrap();
        assert_eq!(named(&git), Ok(fetcher::git::NAME));

        let rsync = HostConfig::layers("[host]\nfetcher = \"rsync\"\n", None).unwrap();
        let refused = named(&rsync).unwrap_err();
        for word in ["host.fetcher", "sluice", "git"] {
            assert!(refused.contains(word), "{word} in: {refused}");
        }
        let refused = HostConfig::layers("[host]\nfetcher = 3\n", None).unwrap_err();
        assert!(refused.contains("host.fetcher"), "{refused}");

        let local = HostConfig::layers(
            "[host]\nmax_agents = 3\n",
            Some("[host]\nfetcher = \"sluice\"\n"),
        )
        .unwrap();
        assert_eq!(
            local.configuration.local,
            LocalLayer::NotTaken {
                keys: vec!["host.fetcher".into()],
                fault: None,
            }
        );
        assert_eq!(local.fetcher, None);
        assert_eq!(named(&local), Ok(fetcher::git::NAME));
    }

    /// The refresh of the fetcher that `config` binds, built as the core
    /// builds it.
    fn refresh_of(config: &HostConfig) -> Option<String> {
        let state =
            std::env::temp_dir().join(format!("flume-fetcher-refresh-{}", std::process::id()));
        let built = fetcher(
            &state,
            config.fetcher.as_deref(),
            crate::git::direct(&state),
            Arc::new(|| 0),
            Halt::default(),
        )
        .expect("the fetcher is bound");
        let refresh = built.refresh();
        let _ = std::fs::remove_dir_all(&state);
        refresh
    }

    /// fetcher-profile's "The refresh of each fetcher bound": the sluice
    /// fetcher gives the sluice merge queue profile's own refresh, and the
    /// git fetcher none, each bound from `[host] fetcher` as every
    /// command's core binds it
    /// (flume-reads-whether-a-host-runs-sluice-from-one-fact).
    #[test]
    fn each_fetcher_says_whether_flume_fetches_for_itself() {
        let sluice = HostConfig::layers("[host]\nfetcher = \"sluice\"\n", None).unwrap();
        let place = PlaceRef {
            repository: "/r".into(),
            location: "/r/places/fix--one".into(),
            branch: "fix/one".into(),
            base: "main".into(),
            drive: "local".into(),
        };
        let queue = merge_queue::sluice::Sluice::new().refresh(&place);
        assert_eq!(refresh_of(&sluice), Some("sluice refresh".to_string()));
        assert_eq!(
            refresh_of(&sluice),
            queue,
            "the sluice merge queue profile's refresh"
        );
        let git = HostConfig::layers("[host]\nfetcher = \"git\"\n", None).unwrap();
        assert_eq!(refresh_of(&git), None, "flume's own git fetcher");
        let none = HostConfig::layers("[host]\nmax_agents = 3\n", None).unwrap();
        assert_eq!(refresh_of(&none), None, "no fetcher named");
    }
}
