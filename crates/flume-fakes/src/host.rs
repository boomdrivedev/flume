use crate::{lock, Log};
use flume_seams::{
    AttachedDrive, ConfigLayer, ConfigValue, ContextSource, HoldEnded, Host, HostConfiguration,
    HostSettings, HostSource, HostSourceRead, HostUsage, KindSessions, KindSettings, KindsTaken,
    LabelFrom, LabelHeld, NamedBy, PlaceId, Pool, PoolFrom, PoolNamed, ProfileHeld, RepositoryName,
    RoleEntry, RoleRefused, RoleRun, RolesUnread, RoomGuard, Seconds, Secret, SelectorMatch,
    SetVersions, Settings, Share, StandingAgent, StartHold, Stream, StreamDisplay, StreamFrom,
    StreamHeld, TelemetryTable, View, ViewHeld, DEFAULT_STREAM,
};
use flume_seams::{CarriedRole, HostRoles};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};

/// The host: a clock that moves only when a test advances it or a command
/// sleeps on it, its boot once a test reboots it, numbered secrets, files' write times, the commands of
/// flume's that live, the name its machine gives it, the bound on agents and the agents' settings its
/// configuration states, its streams with their sessions, their kinds'
/// and stages' sessions, labels' shares, titles and displays, the host's
/// own display, its pools of accounts, its selectors, each giving a
/// stream, a label or both, its configuration's values with their layers, the sources of
/// its kinds with where their files and its lock lie, what its sources
/// declare for roles' addresses, a run, a standing agent or a carrying,
/// each entry that declares nothing with why, and each roles file not
/// read, the recipient the calling command's environment names, the
/// host user's login environment, an exclusive room lock, an exclusive
/// lock over each place's settle, the most places flume host settles at
/// once, and what
/// another process does while a command sleeps, whether it has a scope
/// to hold a start's processes in, or why it could make none, what an end
/// of a hold leaves, and what
/// another process does while a hold ends, and the host's own reading of
/// an account by the path it is read at. It reads no configuration file
/// and no reading's file
/// (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).
pub struct FakeHost {
    state: Mutex<HostState>,
    room: Arc<Room>,
    settles: Arc<Settles>,
    /// What runs at the next sleep, once, as another process acts while a
    /// command of flume's sleeps on the clock.
    asleep: Mutex<Vec<Asleep>>,
    /// What runs during the next end of a hold, once, as what stands
    /// while a hold ends.
    ending: Mutex<Vec<Asleep>>,
    pub log: Log,
    /// The lines written to the host's log.
    pub logged: Log,
}

/// What another process does while a command sleeps.
type Asleep = Box<dyn FnOnce() + Send>;

/// A multiplexer, a view and a terminal app, each named or not.
#[derive(Clone, Default)]
struct Display {
    multiplexer: Option<String>,
    view: Option<View>,
    terminal_app: Option<String>,
}

/// The room lock: taken while held, waited on by every other taker.
#[derive(Default)]
struct Room {
    taken: Mutex<bool>,
    freed: Condvar,
}

/// Holding the room until dropped.
struct Held(Arc<Room>);

impl Drop for Held {
    fn drop(&mut self) {
        *lock(&self.0.taken) = false;
        self.0.freed.notify_one();
    }
}

/// The locks over the places' settles: each place whose settle holds its
/// lock, with the thread that holds it and how many times, waited on by
/// every settle of that place on another thread alone. A scenario's other
/// process that acts while a command sleeps runs on that command's own
/// thread, so it takes a lock that command holds, as it could not wait.
#[derive(Default)]
struct Settles {
    held: Mutex<BTreeMap<PlaceId, (std::thread::ThreadId, usize)>>,
    freed: Condvar,
    /// How many settles wait for another's lock now.
    waiting: AtomicUsize,
}

thread_local! {
    /// Whether the clock of each host made on this thread moves by itself.
    static MOVES: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Each line logged on this thread of a change that no event says, and
    /// each of an ended place that leaves something of its own open.
    static UNSAID: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(vec![]) };
}

/// Runs `then` with a clock that moves one second at each reading, on every
/// host that it makes on this thread.
pub fn with_a_clock_that_moves<T>(then: impl FnOnce() -> T) -> T {
    struct Still;
    impl Drop for Still {
        fn drop(&mut self) {
            MOVES.set(false);
        }
    }
    MOVES.set(true);
    let _still = Still;
    then()
}

/// Each line that hosts logged on this thread, since this was last asked, of
/// a change that no event says; and each of a drive's log that leaves
/// something of an ended place open.
pub fn unsaid_changes() -> Vec<String> {
    UNSAID.take()
}

/// Adds `line` to what [`unsaid_changes`] gives.
pub(crate) fn unsaid(line: String) {
    UNSAID.with_borrow_mut(|lines| lines.push(line));
}

/// Holding one place's settle until dropped.
struct Settling(Arc<Settles>, PlaceId);

impl Drop for Settling {
    fn drop(&mut self) {
        let mut held = lock(&self.0.held);
        if let Some((_, times)) = held.get_mut(&self.1) {
            *times -= 1;
            if *times == 0 {
                held.remove(&self.1);
            }
        }
        drop(held);
        self.0.freed.notify_all();
    }
}

struct HostState {
    now: Seconds,
    /// Whether each reading moves the clock by a second.
    moves: bool,
    /// How long the computer slept, in all.
    slept: Seconds,
    /// When the host last booted, none until a test reboots it.
    booted_at: Option<Seconds>,
    /// When its user last signed in, none until a test signs them in again.
    signed_in_at: Option<Seconds>,
    /// Each shutdown and each sign-out of its user that it recorded.
    stops: Vec<Seconds>,
    secrets: u64,
    files: BTreeMap<String, Seconds>,
    command: u64,
    alive: BTreeSet<String>,
    /// The name the host's machine gives it, `fake-host` until set.
    machine: String,
    bound: Option<u32>,
    /// The host's span for an end pending for a recipient.
    ends_expire: Seconds,
    /// The most places flume host settles at one time, flume's own count
    /// until set (workers-within-their-tools-limit).
    max_settles: usize,
    /// The host's readers with storage of their own, none until set
    /// (a-reader-with-storage-of-its-own-is-named-by-the-hosts-configuration).
    readers_with_storage: Vec<String>,
    /// The managed layer's `[telemetry]`, none until set.
    telemetry: Option<TelemetryTable>,
    /// The managed layer's `[set]`, none until set.
    set_versions: Option<SetVersions>,
    /// The drives the host's attachments name, by id with their names,
    /// none until set.
    attached_drives: BTreeMap<String, Option<String>>,
    /// The folder of the host's clone of each repository, by its
    /// `owner/name`, none until set.
    clones: BTreeMap<String, String>,
    recipient: Option<String>,
    /// The agents' settings by kind, for every repository.
    kinds: BTreeMap<String, KindSettings>,
    /// The agents' settings by repository and kind.
    repos: BTreeMap<(String, String), KindSettings>,
    /// The agents' settings for every kind, by repository.
    repos_agents: BTreeMap<String, Settings>,
    /// The agents' settings for every agent in a stream, by the stream.
    streams_agents: BTreeMap<String, Settings>,
    /// The settings for every agent on the host.
    every_agent: Settings,
    servers: flume_seams::Servers,
    context: BTreeMap<String, ContextSource>,
    plugins: BTreeMap<String, String>,
    login: BTreeMap<String, String>,
    /// The file that each program's name finds.
    programs_found: BTreeMap<String, String>,
    /// What the sources declare of roles: each address's entry, each
    /// entry that declares nothing, and each roles file not read.
    roles: HostRoles,
    /// The streams the configuration declares, by name.
    streams: BTreeMap<String, Stream>,
    /// The selectors, each by its match's repository and kind, with the
    /// stream and the label it gives
    /// (the-hosts-selectors-give-a-places-stream-and-label-in-one-order).
    selectors: BTreeMap<(Option<String>, Option<String>), Given>,
    /// The host's own pool.
    pool: Option<String>,
    /// The host's own multiplexer, view and terminal app.
    display: Display,
    /// The pools the configuration declares, by name.
    pools: BTreeMap<String, Pool>,
    /// The host's own reading of an account, or why there is none, by
    /// the path it is read at.
    usage: BTreeMap<String, Result<HostUsage, String>>,
    /// The configuration's values with their layers, whether its local
    /// layer was taken, and the keys passed over.
    configuration: HostConfiguration,
    /// The sources the configuration declares, by name.
    sources: BTreeMap<String, HostSource>,
    /// The kinds the configuration has the host take.
    kinds_taken: KindsTaken,
    /// Whether an attach kept the host's name.
    machine_kept: bool,
    /// Whether a start's hold makes a scope, false until set.
    scope: bool,
    /// Why a start's hold makes no scope, in the host's words, none until
    /// set.
    unscoped: Option<String>,
    /// What the next end of a hold leaves, in the host's words, once.
    leave: Option<String>,
}

/// What one scripted selector gives: a stream, a label or both.
#[derive(Clone, Debug, Default)]
struct Given {
    stream: Option<String>,
    label: Option<String>,
}

impl HostState {
    /// The key of `repository`'s tables: its address where any of the
    /// repository-keyed tables holds it, else its folder, as the host's
    /// configuration takes the address's table whole.
    fn table_for<'a>(&self, repository: &'a RepositoryName) -> &'a str {
        let holds = |address: &str| {
            self.repos.keys().any(|(named, _)| named == address)
                || self.repos_agents.contains_key(address)
        };
        repository
            .address
            .as_deref()
            .filter(|address| holds(address))
            .unwrap_or(&repository.folder)
    }

    /// The name the selectors know `repository` by: its address where any
    /// selector names it, else its folder, as the host's reads them.
    fn selector_name_for<'a>(&self, repository: &'a RepositoryName) -> &'a str {
        repository
            .address
            .as_deref()
            .filter(|address| {
                self.selectors
                    .keys()
                    .any(|(named, _)| named.as_deref() == Some(*address))
            })
            .unwrap_or(&repository.folder)
    }

    /// The first selector, for the repository and kind, then the kind,
    /// then the repository, whose `asked` gives a value, with the value,
    /// the step's `from` and the selector's match
    /// (the-hosts-selectors-give-a-places-stream-and-label-in-one-order).
    fn selected<F: Copy>(
        &self,
        repository: &RepositoryName,
        kind: &str,
        steps: [F; 3],
        asked: fn(&Given) -> &Option<String>,
    ) -> Option<(String, F, SelectorMatch)> {
        let repository = Some(self.selector_name_for(repository).to_string());
        let kind = Some(kind.to_string());
        [
            (repository.clone(), kind.clone()),
            (None, kind),
            (repository, None),
        ]
        .into_iter()
        .zip(steps)
        .find_map(|(key, from)| {
            let value = asked(self.selectors.get(&key)?).clone()?;
            let (repository, kind) = key;
            Some((value, from, SelectorMatch { repository, kind }))
        })
    }

    /// Sets or removes what the selector of `repository` and `kind` gives
    /// by `set`, the selector gone once it gives nothing.
    fn give(&mut self, repository: Option<&str>, kind: Option<&str>, set: impl FnOnce(&mut Given)) {
        let key = (repository.map(str::to_string), kind.map(str::to_string));
        let given = self.selectors.entry(key.clone()).or_default();
        set(given);
        if given.stream.is_none() && given.label.is_none() {
            self.selectors.remove(&key);
        }
    }
}

/// Where the fake host's configuration keeps its sources' files.
pub const SOURCES: &str = "/home/user/.config/flume/sources";

/// The fake host's lock of kinds.
pub const HOST_LOCK: &str = "/home/user/.config/flume/flume.lock";

/// flume's launcher as the fake host names it, its own executable by its
/// absolute path.
pub const LAUNCHER: &str = "/host/bin/flume";

/// The name the fake host's machine gives it until a scenario sets
/// another.
pub const FAKE_MACHINE: &str = "fake-host";

/// The file that declares the source `name` on the fake host.
pub fn source_file(name: &str) -> String {
    format!("{SOURCES}/{name}.toml")
}

impl Default for FakeHost {
    fn default() -> Self {
        FakeHost {
            state: Mutex::new(HostState {
                slept: 0,
                now: 1_000_000,
                moves: MOVES.get(),
                booted_at: None,
                signed_in_at: None,
                stops: vec![],
                secrets: 0,
                files: BTreeMap::new(),
                command: 1,
                alive: BTreeSet::from(["command-1".to_string()]),
                machine: FAKE_MACHINE.into(),
                bound: None,
                ends_expire: flume_seams::ENDS_EXPIRE,
                max_settles: flume_seams::MAX_SETTLES,
                readers_with_storage: vec![],
                telemetry: None,
                set_versions: None,
                attached_drives: BTreeMap::new(),
                clones: BTreeMap::new(),
                recipient: None,
                kinds: BTreeMap::new(),
                repos: BTreeMap::new(),
                repos_agents: BTreeMap::new(),
                streams_agents: BTreeMap::new(),
                every_agent: Settings::default(),
                servers: flume_seams::Servers::default(),
                context: BTreeMap::new(),
                plugins: BTreeMap::new(),
                login: BTreeMap::from([("HOME".to_string(), "/home/user".to_string())]),
                programs_found: BTreeMap::new(),
                roles: HostRoles::default(),
                streams: BTreeMap::new(),
                selectors: BTreeMap::new(),
                pool: None,
                display: Display::default(),
                pools: BTreeMap::new(),
                usage: BTreeMap::new(),
                sources: BTreeMap::new(),
                kinds_taken: KindsTaken::Every,
                machine_kept: false,
                configuration: HostConfiguration::default(),
                scope: false,
                unscoped: None,
                leave: None,
            }),
            room: Arc::default(),
            settles: Arc::default(),
            asleep: Mutex::default(),
            ending: Mutex::default(),
            log: Log::default(),
            logged: Log::default(),
        }
    }
}

impl FakeHost {
    pub fn advance(&self, seconds: Seconds) {
        lock(&self.state).now += seconds;
    }

    /// The computer sleeps `seconds`: its clock goes on, and no timer of a
    /// process on it does.
    pub fn sleeps(&self, seconds: Seconds) {
        let mut state = lock(&self.state);
        state.now += seconds;
        state.slept += seconds;
    }

    /// `then` runs once, at the next sleep, once the clock has moved: as
    /// another process acts while a command of flume's sleeps on the
    /// clock, a settle an agent's quiet started among them.
    pub fn at_next_sleep(&self, then: impl FnOnce() + Send + 'static) {
        lock(&self.asleep).push(Box::new(then));
    }

    /// Whether a start's hold makes a scope from now on: the words
    /// `/host/bin/hold <secret> --` and the scope `hold-<secret>`, and
    /// none of either while it has none.
    pub fn has_scope(&self, scope: bool) {
        lock(&self.state).scope = scope;
    }

    /// Why a start's hold makes no scope from now on, in `words`, as a
    /// host that holds its starts in scopes and could make none says it;
    /// a scope it makes says none.
    pub fn scope_fails(&self, words: &str) {
        lock(&self.state).unscoped = Some(words.to_string());
    }

    /// The next end of a hold leaves a process, in `words`, once; every
    /// other end answers ended.
    pub fn leave_at_next_end(&self, words: &str) {
        lock(&self.state).leave = Some(words.to_string());
    }

    /// `then` runs once, during the next end of a hold, so a test reads
    /// what stands while a hold ends.
    pub fn during_next_end(&self, then: impl FnOnce() + Send + 'static) {
        lock(&self.ending).push(Box::new(then));
    }

    /// The clock set to read `now`, for a scenario that names its times;
    /// set before anything reads it.
    pub fn set_now(&self, now: Seconds) {
        lock(&self.state).now = now;
    }

    /// A file written at the clock's now.
    pub fn write_file(&self, path: &str) {
        let mut state = lock(&self.state);
        let now = state.now;
        state.files.insert(path.to_string(), now);
    }

    pub fn remove_file(&self, path: &str) {
        lock(&self.state).files.remove(path);
    }

    /// The host reboots: its clock moves on a second and that time is its
    /// boot, so every start begun before it began before the boot. The
    /// fake terminal's agents stand as the test leaves them, so a test
    /// scripts whatever the terminal brings back
    /// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    /// It records its shutdown as it stops.
    pub fn reboot(&self) {
        self.reboot_after(1);
    }

    /// The host shuts down, records it, and boots `off` seconds later.
    pub fn reboot_after(&self, off: Seconds) {
        let mut state = lock(&self.state);
        let now = state.now;
        state.stops.push(now);
        state.now += off;
        state.booted_at = Some(state.now);
    }

    /// The host loses its power, so it records no shutdown, and boots a second
    /// later.
    pub fn lose_power(&self) {
        let mut state = lock(&self.state);
        state.now += 1;
        state.booted_at = Some(state.now);
    }

    /// The host's user signs out, which it records, and in again: its clock
    /// moves on a second and that time is their sign-in. The fake terminal's agents stand as the
    /// test leaves them, as after a reboot.
    pub fn sign_in_again(&self) {
        let mut state = lock(&self.state);
        let now = state.now;
        state.stops.push(now);
        state.now += 1;
        state.signed_in_at = Some(state.now);
    }

    /// The host restarts: every command of flume's that ran is gone, and
    /// the next runs under a new name.
    pub fn restart(&self) {
        let mut state = lock(&self.state);
        state.alive.clear();
        state.command += 1;
        let next = format!("command-{}", state.command);
        state.alive.insert(next);
    }

    /// Another command of flume's than this one, live.
    pub fn another_command(&self) -> String {
        let mut state = lock(&self.state);
        state.command += 1;
        let name = format!("command-{}", state.command);
        state.alive.insert(name.clone());
        name
    }

    pub fn end_command(&self, command: &str) {
        lock(&self.state).alive.remove(command);
    }

    /// The name the host's machine gives it, which a take records.
    pub fn set_machine(&self, name: &str) {
        lock(&self.state).machine = name.to_string();
    }

    /// The host goes by `name`, which its attach kept.
    pub fn keep_machine(&self, name: &str) {
        self.set_machine(name);
        lock(&self.state).machine_kept = true;
    }

    /// The bound on agents the host's configuration states, or none.
    pub fn set_bound(&self, bound: Option<u32>) {
        lock(&self.state).bound = bound;
    }

    /// The host's span for an end pending for a recipient, a week until
    /// set.
    pub fn set_ends_expire(&self, span: Seconds) {
        lock(&self.state).ends_expire = span;
    }

    /// The most places flume host settles at one time, as `[host]
    /// max_settles` gives it (workers-within-their-tools-limit).
    pub fn set_max_settles(&self, settles: usize) {
        lock(&self.state).max_settles = settles;
    }

    /// How many settles wait now for the lock of a place another settle
    /// holds, each for that settle alone.
    pub fn settles_waiting(&self) -> usize {
        self.settles.waiting.load(Ordering::SeqCst)
    }

    /// The host's readers with storage of their own, none until set
    /// (a-reader-with-storage-of-its-own-is-named-by-the-hosts-configuration).
    pub fn set_readers_with_storage(&self, readers: &[&str]) {
        lock(&self.state).readers_with_storage =
            readers.iter().map(|reader| reader.to_string()).collect();
    }

    /// The managed layer's `[telemetry]`, or none.
    pub fn set_telemetry(&self, table: Option<TelemetryTable>) {
        lock(&self.state).telemetry = table;
    }

    /// The managed layer's `[set]`, or none
    /// (flume-reads-the-sets-versions-from-its-managed-layers-set-table).
    pub fn set_set_versions(&self, set: Option<SetVersions>) {
        lock(&self.state).set_versions = set;
    }

    /// The drives the host's attachments name, each once and with no
    /// name; none clears them, a host that is not attached.
    pub fn set_attached_drives(&self, drives: &[&str]) {
        lock(&self.state).attached_drives = drives
            .iter()
            .map(|drive| (drive.to_string(), None))
            .collect();
    }

    /// The name the host's attachments give the attached drive `id`; a
    /// drive that is not attached takes none.
    pub fn name_drive(&self, id: &str, name: &str) {
        if let Some(named) = lock(&self.state).attached_drives.get_mut(id) {
            *named = Some(name.to_string());
        }
    }

    /// The folder of the host's clone of the repository `repository`,
    /// `owner/name`, or none, a host that keeps no clone of it.
    pub fn set_clone(&self, repository: &str, folder: Option<&str>) {
        let mut state = lock(&self.state);
        match folder {
            Some(folder) => state
                .clones
                .insert(repository.to_string(), folder.to_string()),
            None => state.clones.remove(repository),
        };
    }

    /// The recipient the calling command's environment names, or none.
    pub fn set_recipient(&self, recipient: Option<&str>) {
        lock(&self.state).recipient = recipient.map(str::to_string);
    }

    /// The settings the configuration gives `kind`'s agents, in
    /// `repository` or in every repository where none is named; empty
    /// settings remove them.
    pub fn set_settings(&self, repository: Option<&str>, kind: &str, settings: KindSettings) {
        let mut state = lock(&self.state);
        let empty = settings.is_empty();
        match repository {
            Some(repository) => {
                let key = (repository.to_string(), kind.to_string());
                if empty {
                    state.repos.remove(&key);
                } else {
                    state.repos.insert(key, settings);
                }
            }
            None if empty => {
                state.kinds.remove(kind);
            }
            None => {
                state.kinds.insert(kind.to_string(), settings);
            }
        }
    }

    /// The settings the configuration gives every kind's agents in
    /// `repository`, its `[repositories."<repository>".agents]`; empty settings
    /// remove them.
    pub fn set_every_kind(&self, repository: &str, settings: Settings) {
        let mut state = lock(&self.state);
        if settings == Settings::default() {
            state.repos_agents.remove(repository);
        } else {
            state.repos_agents.insert(repository.to_string(), settings);
        }
    }

    /// The settings the configuration gives every agent in `stream`, its
    /// `[agents.streams.<stream>]`; empty settings remove them.
    pub fn set_stream_settings(&self, stream: &str, settings: Settings) {
        let mut state = lock(&self.state);
        if settings == Settings::default() {
            state.streams_agents.remove(stream);
        } else {
            state.streams_agents.insert(stream.to_string(), settings);
        }
    }

    /// The settings the configuration gives every agent on the host, its
    /// `[agents]`.
    pub fn set_every_agent(&self, settings: Settings) {
        lock(&self.state).every_agent = settings;
    }

    /// The program `name` finds `file` in the login environment.
    pub fn set_program(&self, name: &str, file: &str) {
        let (name, file) = (name.into(), file.into());
        lock(&self.state).programs_found.insert(name, file);
    }

    /// The source of context `name` that the host's configuration names.
    pub fn set_context_source(&self, name: &str, source: ContextSource) {
        lock(&self.state).context.insert(name.into(), source);
    }

    /// Whose setup the host's agents start with, its `[agents] servers`.
    pub fn set_servers(&self, servers: flume_seams::Servers) {
        lock(&self.state).servers = servers;
    }

    /// The folder of the plugin `name`, its `[plugins]`, or none.
    pub fn set_plugin(&self, name: &str, folder: Option<&str>) {
        let mut state = lock(&self.state);
        match folder {
            Some(folder) => state.plugins.insert(name.to_string(), folder.to_string()),
            None => state.plugins.remove(name),
        };
    }

    /// A variable of the host user's login environment, or none; `HOME`
    /// is `/home/user` until set.
    pub fn set_login(&self, name: &str, value: Option<&str>) {
        let mut state = lock(&self.state);
        match value {
            Some(value) => state.login.insert(name.to_string(), value.to_string()),
            None => state.login.remove(name),
        };
    }

    /// The run a source declares for a role's address, in place of any
    /// entry declared for it; or none, the address's run taken away and
    /// any other entry left as it is.
    pub fn set_role(&self, address: &str, run: Option<RoleRun>) {
        self.set_entry(
            address,
            run.map(|run| RoleEntry::Run(Box::new(run))),
            |entry| matches!(entry, RoleEntry::Run(_)),
        );
    }

    /// The standing agent a source declares for a role's address, in
    /// place of any entry declared for it; or none, the address's
    /// standing agent taken away and any other entry left as it is.
    pub fn set_standing(&self, address: &str, agent: Option<StandingAgent>) {
        self.set_entry(address, agent.map(RoleEntry::Standing), |entry| {
            matches!(entry, RoleEntry::Standing(_))
        });
    }

    /// The address a source declares carried to another host, in place of
    /// any entry declared for it; or none, the carrying taken away and any
    /// other entry left as it is.
    pub fn set_carried(&self, address: &str, carried: Option<CarriedRole>) {
        self.set_entry(address, carried.map(RoleEntry::Carried), |entry| {
            matches!(entry, RoleEntry::Carried(_))
        });
    }

    /// `entry` declared for `address`, or, for none, the address's entry
    /// taken away where `taken` holds of it.
    fn set_entry(&self, address: &str, entry: Option<RoleEntry>, taken: fn(&RoleEntry) -> bool) {
        let declared = &mut lock(&self.state).roles.declared;
        match entry {
            Some(entry) => {
                declared.insert(address.to_string(), entry);
            }
            None => {
                if declared.get(address).is_some_and(taken) {
                    declared.remove(address);
                }
            }
        }
    }

    /// An entry of `source`'s that declares nothing for `address`, for
    /// `reason`, beside every other; its declaration, if one stands for
    /// the address, is left as it is.
    pub fn refuse_role(&self, address: &str, source: &str, reason: &str) {
        lock(&self.state).roles.refused.push(RoleRefused {
            address: address.into(),
            source: source.into(),
            reason: reason.into(),
        });
    }

    /// The roles file of `source`, `file`, cannot be read, for `reason`;
    /// or, for none, it is read again.
    pub fn set_roles_unread(&self, source: &str, unread: Option<(&str, &str)>) {
        let unread_files = &mut lock(&self.state).roles.unread;
        match unread {
            Some((file, reason)) => {
                unread_files.insert(
                    source.to_string(),
                    RolesUnread {
                        file: file.into(),
                        reason: reason.into(),
                    },
                );
            }
            None => {
                unread_files.remove(source);
            }
        }
    }

    /// The stream the configuration declares under `name`, or none.
    pub fn set_stream(&self, name: &str, stream: Option<Stream>) {
        let mut state = lock(&self.state);
        match stream {
            Some(stream) => state.streams.insert(name.to_string(), stream),
            None => state.streams.remove(name),
        };
    }

    /// The title the configuration declares for the stream `name`, or
    /// none, the stream declared with nothing else where it was not.
    pub fn set_title(&self, name: &str, title: Option<&str>) {
        lock(&self.state)
            .streams
            .entry(name.to_string())
            .or_default()
            .title = title.map(str::to_string);
    }

    /// The multiplexer, view and terminal app the configuration names for
    /// the stream `name`, each none where it names none, the stream
    /// declared where it was not.
    pub fn set_display(
        &self,
        name: &str,
        multiplexer: Option<&str>,
        view: Option<View>,
        terminal_app: Option<&str>,
    ) {
        let mut state = lock(&self.state);
        let stream = state.streams.entry(name.to_string()).or_default();
        stream.multiplexer = multiplexer.map(str::to_string);
        stream.view = view;
        stream.terminal_app = terminal_app.map(str::to_string);
    }

    /// The host's own multiplexer, view and terminal app, each none where
    /// the configuration names none.
    pub fn set_host_display(
        &self,
        multiplexer: Option<&str>,
        view: Option<View>,
        terminal_app: Option<&str>,
    ) {
        lock(&self.state).display = Display {
            multiplexer: multiplexer.map(str::to_string),
            view,
            terminal_app: terminal_app.map(str::to_string),
        };
    }

    /// The stream the selector for `kind` in `repository` gives, the
    /// selector for every kind in `repository` where no kind is given, or
    /// for `kind` in every repository where no repository is; none
    /// removes it, and the selector once it gives no label either.
    pub fn name_stream(&self, repository: Option<&str>, kind: Option<&str>, stream: Option<&str>) {
        lock(&self.state).give(repository, kind, |given| {
            given.stream = stream.map(str::to_string)
        });
    }

    /// The session the configuration names for the stream `name`'s
    /// agents, or none, the stream declared where it was not.
    pub fn set_stream_session(&self, name: &str, session: Option<&str>) {
        lock(&self.state)
            .streams
            .entry(name.to_string())
            .or_default()
            .session = session.map(str::to_string);
    }

    /// The table the configuration gives `kind` in the stream `name`, its
    /// session, its stages' tables and its other keys as the test writes
    /// them, or none, the stream declared where it was not.
    pub fn set_kind_sessions(&self, name: &str, kind: &str, sessions: Option<KindSessions>) {
        let mut state = lock(&self.state);
        let kinds = &mut state.streams.entry(name.to_string()).or_default().kinds;
        match sessions {
            Some(sessions) => kinds.insert(kind.to_string(), sessions),
            None => kinds.remove(kind),
        };
    }

    /// The share the configuration gives `label` of the stream `name`'s
    /// agents, or none, the stream declared where it was not.
    pub fn set_share(&self, name: &str, label: &str, share: Option<Share>) {
        let mut state = lock(&self.state);
        let labels = &mut state.streams.entry(name.to_string()).or_default().labels;
        match share {
            Some(share) => labels.insert(label.to_string(), share),
            None => labels.remove(label),
        };
    }

    /// The label the selector for `kind` in `repository` gives, the
    /// selector for every kind in `repository` where no kind is given, or
    /// for `kind` in every repository where no repository is; none
    /// removes it, and the selector once it gives no stream either.
    pub fn name_label(&self, repository: Option<&str>, kind: Option<&str>, label: Option<&str>) {
        lock(&self.state).give(repository, kind, |given| {
            given.label = label.map(str::to_string)
        });
    }

    /// The configuration as it stands: its values with their layers,
    /// whether its local layer was taken, and the keys passed over.
    pub fn set_configuration(&self, configuration: HostConfiguration) {
        lock(&self.state).configuration = configuration;
    }

    /// The configuration's value at `key`, as TOML writes it, from
    /// `layer`, in place of any it gave before.
    pub fn set_value(&self, key: &str, value: &str, layer: ConfigLayer) {
        let mut state = lock(&self.state);
        let values = &mut state.configuration.values;
        values.retain(|given| given.key != key);
        values.push(ConfigValue {
            key: key.to_string(),
            value: value.to_string(),
            layer,
        });
    }

    /// The host's own pool, or none.
    pub fn set_host_pool(&self, pool: Option<&str>) {
        lock(&self.state).pool = pool.map(str::to_string);
    }

    /// The pool the configuration declares under `name`, or none.
    pub fn set_pool(&self, name: &str, pool: Option<Pool>) {
        let mut state = lock(&self.state);
        match pool {
            Some(pool) => state.pools.insert(name.to_string(), pool),
            None => state.pools.remove(name),
        };
    }

    /// The host's reading at `path`, or why there is none, in place of
    /// any set before; every path no test set answers that the file is
    /// missing
    /// (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).
    pub fn set_usage(&self, path: &str, usage: Result<HostUsage, String>) {
        lock(&self.state).usage.insert(path.to_string(), usage);
    }

    /// The configuration declares the source `name` by its file, its
    /// packages in `kinds_dir`, in place of any it declared under that
    /// name.
    pub fn set_source(&self, name: &str, kinds_dir: &str) {
        self.source(
            name,
            HostSourceRead::Read {
                kinds_dir: kinds_dir.into(),
                roles: None,
            },
        );
    }

    /// The file of the source `name` cannot be read, for `reason`.
    pub fn faulty_source(&self, name: &str, reason: &str) {
        self.source(
            name,
            HostSourceRead::CouldNotRead {
                reason: reason.into(),
            },
        );
    }

    /// The configuration has the host take the kinds `taken` alone.
    pub fn set_kinds_taken(&self, taken: KindsTaken) {
        lock(&self.state).kinds_taken = taken;
    }

    /// The configuration declares no source `name`: its file is gone.
    pub fn remove_source(&self, name: &str) {
        lock(&self.state).sources.remove(name);
    }

    fn source(&self, name: &str, read: HostSourceRead) {
        lock(&self.state).sources.insert(
            name.into(),
            HostSource {
                file: source_file(name),
                read,
            },
        );
    }

    /// Whether the room lock is held now.
    pub fn room_taken(&self) -> bool {
        *lock(&self.room.taken)
    }
}

impl Host for FakeHost {
    fn now(&self) -> Seconds {
        let mut state = lock(&self.state);
        state.now += Seconds::from(state.moves);
        state.now
    }

    fn awake(&self) -> Seconds {
        let state = lock(&self.state);
        state.now.saturating_sub(state.slept)
    }

    fn booted_at(&self) -> Option<Seconds> {
        lock(&self.state).booted_at
    }

    fn signed_in_at(&self) -> Option<Seconds> {
        lock(&self.state).signed_in_at
    }

    fn stopped_between(&self, from: Seconds, to: Seconds) -> bool {
        let state = lock(&self.state);
        state.stops.iter().any(|at| (from..=to).contains(at))
    }

    fn sleep(&self, seconds: Seconds) {
        self.log.push(format!("sleep {seconds}"));
        self.advance(seconds);
        let asleep = std::mem::take(&mut *lock(&self.asleep));
        for then in asleep {
            then();
        }
    }

    fn secret(&self) -> Secret {
        let mut state = lock(&self.state);
        state.secrets += 1;
        Secret(format!("secret-{}", state.secrets))
    }

    fn write_time(&self, path: &str) -> Option<Seconds> {
        self.log.push(format!("write_time {path}"));
        lock(&self.state).files.get(path).copied()
    }

    fn command(&self) -> String {
        format!("command-{}", lock(&self.state).command)
    }

    /// A fixed launcher, as a scenario reads it in a run's script.
    fn launcher(&self) -> String {
        LAUNCHER.into()
    }

    fn alive(&self, command: &str) -> bool {
        lock(&self.state).alive.contains(command)
    }

    fn machine(&self) -> String {
        lock(&self.state).machine.clone()
    }

    fn machine_kept(&self) -> bool {
        lock(&self.state).machine_kept
    }

    fn bound(&self) -> Option<u32> {
        self.log.push("bound");
        lock(&self.state).bound
    }

    fn ends_expire(&self) -> Seconds {
        lock(&self.state).ends_expire
    }

    fn max_settles(&self) -> usize {
        lock(&self.state).max_settles
    }

    fn readers_with_storage(&self) -> Vec<String> {
        lock(&self.state).readers_with_storage.clone()
    }

    fn telemetry(&self) -> Option<TelemetryTable> {
        lock(&self.state).telemetry.clone()
    }

    fn set_versions(&self) -> Option<SetVersions> {
        lock(&self.state).set_versions.clone()
    }

    fn attached_drives(&self) -> Vec<AttachedDrive> {
        lock(&self.state)
            .attached_drives
            .iter()
            .map(|(id, name)| AttachedDrive {
                id: id.clone(),
                name: name.clone(),
            })
            .collect()
    }

    fn clone_of(&self, repository: &str) -> Option<String> {
        self.log.push(format!("clone_of {repository}"));
        lock(&self.state).clones.get(repository).cloned()
    }

    fn recipient(&self) -> Option<String> {
        self.log.push("recipient");
        lock(&self.state).recipient.clone()
    }

    fn roles(&self) -> HostRoles {
        self.log.push("roles");
        lock(&self.state).roles.clone()
    }

    fn declared(&self, address: &str) -> Result<RoleEntry, String> {
        self.log.push(format!("declared {address}"));
        lock(&self.state).roles.declared(address)
    }

    fn role(&self, address: &str) -> Option<RoleRun> {
        self.log.push(format!("role {address}"));
        lock(&self.state).roles.run(address)
    }

    fn standing(&self) -> BTreeMap<String, StandingAgent> {
        self.log.push("standing");
        lock(&self.state).roles.standing()
    }

    fn answerer(&self, stream: &str) -> Option<flume_seams::StreamAnswerer> {
        self.log.push(format!("answerer {stream}"));
        lock(&self.state).roles.answerer(stream)
    }

    fn answering(&self) -> Vec<flume_seams::AnsweringRole> {
        self.log.push("answering");
        lock(&self.state).roles.answering()
    }

    fn streams(&self) -> BTreeMap<String, Stream> {
        self.log.push("streams");
        let mut streams = lock(&self.state).streams.clone();
        streams.entry(DEFAULT_STREAM.to_string()).or_default();
        streams
    }

    fn stream_for(&self, repository: &RepositoryName, kind: &str) -> Option<StreamHeld> {
        let state = lock(&self.state);
        let named = state.selector_name_for(repository);
        self.log.push(format!("stream_for {named} {kind}"));
        let steps = [
            StreamFrom::HostRepositoryKind,
            StreamFrom::HostKind,
            StreamFrom::HostRepository,
        ];
        state
            .selected(repository, kind, steps, |given| &given.stream)
            .map(|(name, from, selector)| StreamHeld {
                name,
                from,
                selector: Some(selector),
                control: None,
            })
    }

    fn label_for(&self, repository: &RepositoryName, kind: &str) -> Option<LabelHeld> {
        let state = lock(&self.state);
        let named = state.selector_name_for(repository);
        self.log.push(format!("label_for {named} {kind}"));
        let steps = [
            LabelFrom::HostRepositoryKind,
            LabelFrom::HostKind,
            LabelFrom::HostRepository,
        ];
        state
            .selected(repository, kind, steps, |given| &given.label)
            .map(|(name, from, selector)| LabelHeld {
                name,
                from,
                selector: Some(selector),
            })
    }

    fn configuration(&self) -> HostConfiguration {
        self.log.push("configuration");
        lock(&self.state).configuration.clone()
    }

    fn pool_for(&self, stream: &str) -> Option<PoolNamed> {
        self.log.push(format!("pool_for {stream}"));
        let state = lock(&self.state);
        let named = |name: &String, from| PoolNamed {
            name: name.clone(),
            from,
        };
        state
            .streams
            .get(stream)
            .and_then(|stream| stream.pool.as_ref())
            .map(|name| named(name, PoolFrom::Stream))
            .or_else(|| state.pool.as_ref().map(|name| named(name, PoolFrom::Host)))
    }

    /// The stream's multiplexer, view and terminal app, each the
    /// stream's key where it names one, else the host's, else `fake`, a
    /// terminal view and `fake-window`, the fakes' own.
    fn display_for(&self, stream: &str) -> StreamDisplay {
        self.log.push(format!("display_for {stream}"));
        let state = lock(&self.state);
        let stream = state.streams.get(stream);
        let host = &state.display;
        let from = |stream: bool, host: bool| match (stream, host) {
            (true, _) => NamedBy::Stream,
            (false, true) => NamedBy::Host,
            (false, false) => NamedBy::Neither,
        };
        let named = |stream: Option<&String>, host: Option<&String>, default: &str| ProfileHeld {
            profile: stream.or(host).map_or(default, String::as_str).to_string(),
            from: from(stream.is_some(), host.is_some()),
        };
        let view = stream.and_then(|stream| stream.view);
        StreamDisplay {
            multiplexer: named(
                stream.and_then(|stream| stream.multiplexer.as_ref()),
                host.multiplexer.as_ref(),
                "fake",
            ),
            view: ViewHeld {
                view: view.or(host.view).unwrap_or(View::Terminal),
                from: from(view.is_some(), host.view.is_some()),
            },
            terminal_app: named(
                stream.and_then(|stream| stream.terminal_app.as_ref()),
                host.terminal_app.as_ref(),
                "fake-window",
            ),
        }
    }

    fn pool(&self, name: &str) -> Option<Pool> {
        self.log.push(format!("pool {name}"));
        lock(&self.state).pools.get(name).cloned()
    }

    fn context_sources(&self) -> BTreeMap<String, ContextSource> {
        self.log.push("context_sources");
        lock(&self.state).context.clone()
    }

    fn settings(&self, repository: &RepositoryName, kind: &str, stream: &str) -> HostSettings {
        let state = lock(&self.state);
        let repository = state.table_for(repository);
        self.log
            .push(format!("settings {repository} {kind} {stream}"));
        HostSettings {
            repository: state
                .repos
                .get(&(repository.to_string(), kind.to_string()))
                .cloned()
                .unwrap_or_default(),
            every_kind: state
                .repos_agents
                .get(repository)
                .cloned()
                .unwrap_or_default(),
            kind: state.kinds.get(kind).cloned().unwrap_or_default(),
            stream: state
                .streams_agents
                .get(stream)
                .cloned()
                .unwrap_or_default(),
            every_agent: state.every_agent.clone(),
            servers: state.servers,
            plugins: state.plugins.clone(),
        }
    }

    fn login(&self, name: &str) -> Option<String> {
        lock(&self.state).login.get(name).cloned()
    }

    fn program(&self, name: &str) -> Option<String> {
        lock(&self.state).programs_found.get(name).cloned()
    }

    fn usage(&self, path: &str) -> Result<HostUsage, String> {
        self.log.push(format!("usage {path}"));
        lock(&self.state)
            .usage
            .get(path)
            .cloned()
            .unwrap_or_else(|| Err("the file is missing".to_string()))
    }

    fn log(&self, line: &str) {
        eprintln!("flume host logs: {line}");
        if line.contains("no event says what the change") {
            unsaid(line.to_string());
        }
        self.logged.push(line);
    }

    fn kinds_taken(&self) -> KindsTaken {
        lock(&self.state).kinds_taken.clone()
    }

    fn sources(&self) -> BTreeMap<String, HostSource> {
        self.log.push("sources");
        lock(&self.state).sources.clone()
    }

    fn sources_dir(&self) -> Option<String> {
        Some(SOURCES.into())
    }

    fn kinds_lock(&self) -> Option<String> {
        Some(HOST_LOCK.into())
    }

    fn room(&self) -> RoomGuard {
        self.log.push("room");
        let mut taken = lock(&self.room.taken);
        while *taken {
            taken = self
                .room
                .freed
                .wait(taken)
                .unwrap_or_else(|poisoned| poisoned.into_inner());
        }
        *taken = true;
        RoomGuard::new(Held(self.room.clone()))
    }

    /// Logs nothing, so a scenario's log of the host reads as before.
    fn settle_lock(&self, place: &PlaceId, waits: bool) -> Option<RoomGuard> {
        let this = std::thread::current().id();
        let mut held = lock(&self.settles.held);
        loop {
            match held.get_mut(place) {
                None => {
                    held.insert(place.clone(), (this, 1));
                    break;
                }
                Some((by, times)) if *by == this => {
                    *times += 1;
                    break;
                }
                Some(_) if !waits => return None,
                Some(_) => {
                    self.settles.waiting.fetch_add(1, Ordering::SeqCst);
                    held = self
                        .settles
                        .freed
                        .wait(held)
                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                    self.settles.waiting.fetch_sub(1, Ordering::SeqCst);
                }
            }
        }
        Some(RoomGuard::new(Settling(
            self.settles.clone(),
            place.clone(),
        )))
    }

    fn hold(&self, secret: &Secret) -> StartHold {
        self.log.push(format!("hold {}", secret.0));
        let state = lock(&self.state);
        if !state.scope {
            return StartHold {
                unscoped: state.unscoped.clone(),
                ..StartHold::default()
            };
        }
        StartHold {
            words: vec!["/host/bin/hold".into(), secret.0.clone(), "--".into()],
            scope: Some(format!("hold-{}", secret.0)),
            unscoped: None,
        }
    }

    fn end_hold(&self, secret: &Secret) -> HoldEnded {
        self.log.push(format!("end_hold {}", secret.0));
        let ending = std::mem::take(&mut *lock(&self.ending));
        for then in ending {
            then();
        }
        match lock(&self.state).leave.take() {
            Some(words) => HoldEnded::Left { words },
            None => HoldEnded::Ended,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// seam-fakes' "A clone set and one not set": the fake host gives the
    /// folder a test set for a repository's `owner/name`, and none for any
    /// other (flume-hosts-clone-is-the-hosts-one-clone-of-a-repository).
    #[test]
    fn the_fake_host_gives_the_clones_a_test_sets() {
        let host = FakeHost::default();
        assert_eq!(host.clone_of("acme/atlas"), None);
        host.set_clone("acme/atlas", Some("/scratch/clones/acme/atlas"));
        assert_eq!(
            host.clone_of("acme/atlas").as_deref(),
            Some("/scratch/clones/acme/atlas")
        );
        assert_eq!(host.clone_of("acme/other"), None);
        host.set_clone("acme/atlas", None);
        assert_eq!(host.clone_of("acme/atlas"), None);
    }
}
