//! The host's configuration and directories: flume's state under
//! `$XDG_STATE_HOME/flume`, and its configuration in
//! `$XDG_CONFIG_HOME/flume/config.toml`, each beneath `$HOME` as the XDG
//! directories default where the variable is unset.
//!
//! A key of `[host]` that flume does not know refuses the configuration
//! (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
//! `[host] kinds`, the managed layer's alone, says which kinds the host
//! takes, `{ only = [..] }` or `{ except = [..] }`, each kind a source and
//! a name, with a version or none, every kind where it is left out
//! (a-launch-is-offered-only-to-hosts-that-can-take-it).
//!
//! The configuration's `[host] agents` is the bound on agents running
//! (how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it).
//! `[host] multiplexer` is the terminal profile bound for the host, and
//! `[host] terminal` is the word written before it and read as it
//! (each-stream-runs-its-agents-in-its-own-terminal-and-an-agent-stays-where-it-opened).
//! `[host] view` and `terminal_app` say how a person is shown a stream's
//! agents (a-person-opens-a-streams-session-by-its-name-and-the-window-is-the-persons).
//! `[host] ends_expire` is the span after which an end pending for a
//! recipient is expired, `<n>`, `<n>s`, `<n>m` or `<n>h` as `keep_open`
//! is, at least a second
//! (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
//! `[host] max_settles`, the managed layer's alone, is the most places
//! flume host settles at once, each in its own task, a whole number from
//! 1, eight where it is left out (workers-within-their-tools-limit).
//! A file or a word left out is no bound, the printed command, a terminal
//! view, the printed window and a week. Its `[host] readers_with_storage`,
//! the managed layer's alone, names each recipient that keeps its own
//! position in a store of its own, none where it is left out
//! (a-reader-with-storage-of-its-own-is-named-by-the-hosts-configuration).
//! Its `[host] clones`, the managed layer's alone, is the root of the
//! host's one clone of each repository, `<clones>/<owner>/<name>/<name>.git`,
//! an absolute path or a leading `~` the home, none where it is left out
//! (flume-hosts-clone-is-the-hosts-one-clone-of-a-repository,
//! flume-host-finds-an-offers-repository-under-the-clone-root-its-configuration-names).
//! Its `[host] main_checkouts`, the managed layer's alone, is the root of
//! each drive's main checkouts, `<main_checkouts>/<owner>/<name>`, and of
//! their workspaces, as `[host] clones` is read, none where it is left out,
//! and then flume host keeps no main checkout
//! (flume-host-keeps-a-main-checkout-of-each-repository).
//! Its `[host] fetcher`, the managed layer's alone, names the profile of
//! the host's fetcher, through which each act reads its base, a word the
//! profiles bind, flume's own fetch at a launch where it is left out
//! (flume-reads-whether-a-host-runs-sluice-from-one-fact).
//! Its `[host] inbox`, the managed layer's alone, names the profile of
//! the host's inbox, which keeps a drive's follows as the drive's sources,
//! none where it is left out; and its `[host] sources`, the managed
//! layer's alone, the drives whose sources this host runs, each follow of
//! which becomes a source of the drive's settings on this host, none
//! where it is left out, a drive named there with no inbox refused
//! (a-drive-follows-releases-by-one-choice-and-one-yes).
//! Its `[telemetry]`, the managed layer's alone, says whether flume sends
//! telemetry and to which collector on the host's loopback
//! (flumes-telemetry-goes-only-where-the-hosts-managed-layer-says).
//! Its `[set]`, the managed layer's alone, names the set of tools that the
//! host runs together with flume, as the configurer that installed them
//! writes it through flume's own settings: `version`, the set's version,
//! and `[set.tools]`, each tool of the set by its name with its version,
//! each of the forms of version 5 of flume host's socket. A local layer
//! that sets any key of it is not taken, and none where it is left out
//! (flume-reads-the-sets-versions-from-its-managed-layers-set-table).
//!
//! Its `[kinds.<kind>.agents]` and `[repos."<repository>".kinds.<kind>.agents]`
//! tables, each naming one stage's by a further `.stages.<stage>` table,
//! give a kind's agents in every repository and in one their `model`,
//! `effort`, `instructions`, `mode` and `keep_open`, each kept as
//! written, an effort its program's own word, a mode one of flume's four
//! or a table of programs whose entries are strings, `keep_open`, how
//! long an agent is kept open for an answer, and `hibernate_after`, how
//! long a conversation whose kind hibernates it may idle before it is
//! hibernated, each one time for every program, `<n>`, `<n>s`, `<n>m` or
//! `<n>h` (an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order),
//! and `drive_variables`, the names of the variables flume sets to the
//! id of the place's drive, which only the host's agents tables give
//! (an-agents-settings-give-it-its-places-drive).
//! A repository's key is its address, `<owner>/<name>` as its clone's
//! `origin` gives it on its forge, read as written, or its folder, a
//! leading `~` read as the home, as a launch names it. The address's
//! table is the repository's, whole, where `[repos]` holds one, and the
//! folder's otherwise, each key matched exactly
//! (each-place-runs-in-one-stream-that-the-host-declares). Its
//! `[repos."<repository>".agents]` gives the same for every kind in one
//! repository, its `[agents]` for every agent on the host and its
//! `[agents.streams.<stream>]` for every agent in one stream the host
//! declares, none of the three naming a program, an environment, a pane
//! beside or a stage, and the first no stream. Every agents table gives
//! `programs`, each program's own settings, read by flume's one reader
//! of them. A file an entry names is read on the host with the
//! configuration, absolute, under `~/` read as the home as a
//! repository's key is, or relative to the configuration's own
//! directory, where a link leads, and never with a `$VAR` read
//! (a-programs-own-settings-are-given-under-its-name-and-taken-whole-for-each-key).
//! It gives no `[roles]` table: a source declares each role, and a
//! configuration giving one is unreadable, naming it
//! (a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares).
//!
//! Its `[streams.<stream>]` tables declare the host's streams,
//! each with `agents`, `priority`, `pool`, `session`, `multiplexer`,
//! `view`, `terminal_app`, `title`, its labels' shares in
//! `[streams.<stream>.labels.<label>]`, and the session it names for a
//! kind in `[streams.<stream>.kinds.<kind>]` and for one stage of a kind
//! in that table's `.stages.<stage>`. `default` stands whether or not a
//! table declares it (each-place-runs-in-one-stream-that-the-host-declares).
//!
//! Its one table of selectors, `[[selectors]]`, gives each place its
//! stream and its label: each selector a `match` on `repository`, on
//! `kind` or on both, and a `stream`, a `label` or both, read in one
//! order, the selector for the repository and kind, then for the kind,
//! then for the repository, whatever their order in the file. A
//! selector's `repository` is an address, matched where any selector
//! names the place's address, else a folder, a leading `~` read as the
//! home, each matched exactly. Two selectors of one match, a selector
//! out of its form, and a `stream` or a `label` in `[kinds.<kind>]`,
//! `[repos."<repository>"]` or `[repos."<repository>".kinds.<kind>]`,
//! which keep the agents' settings alone, are refused, the words naming
//! the selector by its match as TOML writes it
//! (the-hosts-selectors-give-a-places-stream-and-label-in-one-order). Its
//! `[pools.<pool>]` tables declare its pools, each with `strategy` and
//! `accounts`, each account a `name`, a `program`, an `env` kept as
//! written and an optional `agents`, and `[host] pool` is the host's own
//! pool (accounts-exist-only-in-the-hosts-pools-and-no-kind-names-one).
//!
//! The configuration has two layers: `config.toml` is the
//! managed one, and `config.local.toml` beside it the local one, read
//! over it key by key, each key of [`LOCAL_KEYS`] it sets replacing the
//! managed one's whole, and each `stream` and `label` of its
//! `[[selectors]]` the managed selector's of the same match, a selector of
//! a match the managed layer has none of added. A local file setting any other key, or at fault,
//! is not taken at all, the managed layer read alone; a key `[host] pin`
//! holds is passed over. The reading keeps each value with its layer, an
//! `env` table's and an own setting's shaped as a credential as `<set>`.
//! No command writes either file
//! (the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it).
//!
//! The host's sources of kinds are files of the configuration's managed
//! layer, one each in `sources/` beside `config.toml`
//! (a-hosts-sources-declare-where-its-packages-lie-and-holding-one-runs-nothing).
//! The local layer declares none. Each regular file there, or
//! a link to one, whose name ends in `.toml` and begins with no `.`
//! declares the source its name less `.toml` names; every other entry is
//! ignored, so a source written beside as `.acme.toml.tmp` and renamed
//! over `acme.toml` is never read half written. Its key `kinds_dir` is the
//! directory holding the source's packages, and its key `roles`, where it
//! gives one, the file in which the source declares its roles, which
//! `roles.rs` reads at each ask; each absolute or under `~`, read as the
//! home. A file that is not TOML, gives no `kinds_dir`, a path neither
//! absolute nor under `~` or any other key, or takes a name the kinds
//! profile refuses for a source, is that source's fault alone, kept
//! with it and failing nothing else of the configuration; no `sources/`
//! is no source, and one that cannot be listed fails the configuration as
//! a `config.toml` that cannot be read does. flume writes nothing there.

use crate::profiles::kinds::weir::{named_with_source, source_fault};
use flume_seams::{
    read_span, Account, ConfigLayer, ConfigValue, ContextSource, HostConfiguration, HostSource,
    HostSourceRead, KindSessions, KindSettings, KindsTaken, LabelFrom, LabelHeld, LeftOut,
    LocalFault, LocalLayer, NamedBy, PinnedKey, Pool, PoolFrom, PoolNamed, ProfileHeld,
    RepositoryName, Seconds, SelectorMatch, Servers, SetVersions, Settings, Share, StageSession,
    Strategy, Stream, StreamDisplay, StreamFrom, StreamHeld, TelemetryTable, View, ViewHeld,
    DEFAULT_STREAM, ENDS_EXPIRE, SET,
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use toml::de::DeTable;
use toml::{Table, Value};

/// The profile a stream and the host naming none get, for its
/// multiplexer the printed command and for its terminal app the printed
/// window.
const PRINTED: &str = "printed";

/// The keys the local layer may set, each a path of segments, `*` any one
/// name: a stream's `agents`, `priority`, `points`, `pace`, `session` and
/// `multiplexer`, the `session` it names for a kind and for a kind's
/// stage, a label's `owed` and `reserved`, and every agents table, a kind's
/// every stage's and one stage's, a repository's for every kind, a
/// stream's and every agent's, each of its settings and in its `programs`
/// each program's `file` and each of its own settings a key of its own,
/// each plugin's folder, and each source of context
/// (the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it).
/// Each is one unit, its value taken whole. A change that gives the local
/// layer another key adds it here. The local layer's `[[selectors]]` are
/// read beside these, each selector's `stream` and `label` by its match,
/// and `[host] pin = ["selectors"]` passes all of them over.
pub const LOCAL_KEYS: &[&[&str]] = &[
    &["streams", "*", "agents"],
    &["streams", "*", "priority"],
    &["streams", "*", "points"],
    &["streams", "*", "pace"],
    &["streams", "*", "session"],
    &["streams", "*", "multiplexer"],
    &["streams", "*", "kinds", "*", "session"],
    &["streams", "*", "kinds", "*", "stages", "*", "session"],
    &["streams", "*", "labels", "*", "owed"],
    &["streams", "*", "labels", "*", "reserved"],
    &["kinds", "*", "agents", "*"],
    &["kinds", "*", "agents", "programs", "*", "file"],
    &["kinds", "*", "agents", "programs", "*", "settings", "*"],
    &["kinds", "*", "agents", "stages", "*", "*"],
    &[
        "kinds", "*", "agents", "stages", "*", "programs", "*", "file",
    ],
    &[
        "kinds", "*", "agents", "stages", "*", "programs", "*", "settings", "*",
    ],
    &["repos", "*", "kinds", "*", "agents", "*"],
    &[
        "repos", "*", "kinds", "*", "agents", "programs", "*", "file",
    ],
    &[
        "repos", "*", "kinds", "*", "agents", "programs", "*", "settings", "*",
    ],
    &["repos", "*", "kinds", "*", "agents", "stages", "*", "*"],
    &[
        "repos", "*", "kinds", "*", "agents", "stages", "*", "programs", "*", "file",
    ],
    &[
        "repos", "*", "kinds", "*", "agents", "stages", "*", "programs", "*", "settings", "*",
    ],
    &["repos", "*", "agents", "*"],
    &["repos", "*", "agents", "programs", "*", "file"],
    &["repos", "*", "agents", "programs", "*", "settings", "*"],
    &["plugins", "*"],
    &["context", "*"],
    &["agents", "*"],
    &["agents", "programs", "*", "file"],
    &["agents", "programs", "*", "settings", "*"],
    &["agents", "streams", "*", "*"],
    &["agents", "streams", "*", "programs", "*", "file"],
    &["agents", "streams", "*", "programs", "*", "settings", "*"],
];

/// The host's configuration as its layers state it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostConfig {
    /// The bound on agents running, every caller's counted together;
    /// none where the file states none
    /// (how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it).
    pub agents: Option<u32>,
    /// The terminal profile the host binds, `[host] multiplexer` or the
    /// word written before it, `[host] terminal`; none for the printed
    /// command
    /// (each-stream-runs-its-agents-in-its-own-terminal-and-an-agent-stays-where-it-opened).
    pub terminal: Option<String>,
    /// How the host's streams are shown to a person, `[host] view`; none
    /// for a terminal view
    /// (a-person-opens-a-streams-session-by-its-name-and-the-window-is-the-persons).
    pub view: Option<View>,
    /// The window profile the host binds, `[host] terminal_app`; none for
    /// the printed window.
    pub terminal_app: Option<String>,
    /// The span after which an end pending for a recipient is expired,
    /// `[host] ends_expire`; flume's own week where it gives none
    /// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
    pub ends_expire: Seconds,
    /// The most places flume host settles at once, each in its own task,
    /// `[host] max_settles`, the managed layer's alone; flume's own eight
    /// where it gives none (workers-within-their-tools-limit).
    pub max_settles: usize,
    /// Each recipient that keeps its own position in a store of its own,
    /// `[host] readers_with_storage`, the managed layer's alone; none
    /// where it gives none
    /// (a-reader-with-storage-of-its-own-is-named-by-the-hosts-configuration).
    pub readers_with_storage: Vec<String>,
    /// The root of the host's one clone of each repository, `[host]
    /// clones`, the managed layer's alone, a leading `~` read as the home;
    /// none where it gives none, and then the host keeps no clone flume
    /// finds by an address
    /// (flume-hosts-clone-is-the-hosts-one-clone-of-a-repository).
    pub clones: Option<String>,
    /// The root of each drive's main checkouts and their workspaces,
    /// `[host] main_checkouts`, the managed layer's alone, a leading `~`
    /// read as the home; none where it gives none, and then flume host
    /// keeps no main checkout and no workspace
    /// (flume-host-keeps-a-main-checkout-of-each-repository).
    pub main_checkouts: Option<String>,
    /// The profile of the host's fetcher, `[host] fetcher`, the managed
    /// layer's alone, as written; none where it gives none, and then the
    /// host's fetcher is flume's own fetch at a launch
    /// (flume-reads-whether-a-host-runs-sluice-from-one-fact).
    pub fetcher: Option<String>,
    /// The kinds that the host takes, `[host] kinds`, the managed layer's
    /// alone; every kind where it gives none
    /// (a-launch-is-offered-only-to-hosts-that-can-take-it).
    pub kinds_taken: KindsTaken,
    /// The profile of the host's inbox, `[host] inbox`, the managed
    /// layer's alone, a word the profiles bind; none where it gives none,
    /// and then the host keeps no drive's follows
    /// (a-drive-follows-releases-by-one-choice-and-one-yes).
    pub inbox: Option<String>,
    /// The drives whose sources this host runs, `[host] sources`, the
    /// managed layer's alone, by id: each follow of such a drive becomes a
    /// source of the drive's settings on this host; none where it gives
    /// none (a-drive-follows-releases-by-one-choice-and-one-yes).
    pub source_drives: Vec<String>,
    /// The managed layer's `[telemetry]`, none where it gives none, and
    /// then flume sends nothing
    /// (flumes-telemetry-goes-only-where-the-hosts-managed-layer-says).
    pub telemetry: Option<TelemetryTable>,
    /// The managed layer's `[set]`, the set of tools that the host runs
    /// together with flume, none where it gives none
    /// (flume-reads-the-sets-versions-from-its-managed-layers-set-table).
    pub set: Option<SetVersions>,
    /// The settings given each kind's agents in every repository, by the
    /// kind's name (an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order).
    pub kinds: BTreeMap<String, KindSettings>,
    /// The settings given each kind's agents in one repository, by its
    /// key, an address or a location, and the kind's name; every table
    /// read under `[repos]` is a key here.
    pub repos: BTreeMap<String, BTreeMap<String, KindSettings>>,
    /// The settings given every kind's agents in one repository, by its
    /// key, its `[repos."<repository>".agents]`.
    pub repos_agents: BTreeMap<String, Settings>,
    /// The settings given every agent in one stream, by the stream's
    /// name, its `[agents.streams.<stream>]`.
    pub streams_agents: BTreeMap<String, Settings>,
    /// The settings given every agent on the host, its `[agents]`.
    pub every_agent: Settings,
    /// Whose skills, tools, servers and hooks the host's agents start with,
    /// its `[agents] servers`, `listed` where it gives none
    /// (agents-that-run-as-their-person-may-keep-that-persons-claude-setup).
    pub servers: Servers,
    /// Where each plugin stands, its `[plugins]`, by the plugin's name
    /// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
    pub plugins: BTreeMap<String, String>,
    /// The sources of context that the host names, its `[context]`, by the
    /// source's name, each file's text read with the configuration; a
    /// repository's of the same name stands over it
    /// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
    pub context: BTreeMap<String, ContextSource>,
    /// The streams declared, by name, `default` among them always
    /// (each-place-runs-in-one-stream-that-the-host-declares).
    pub streams: BTreeMap<String, Stream>,
    /// The selectors, `[[selectors]]`, each keyed by its match as read, a
    /// repository's leading `~` the home
    /// (the-hosts-selectors-give-a-places-stream-and-label-in-one-order).
    pub selectors: BTreeMap<SelectorMatch, Selector>,
    /// The host's own pool, none where it names none
    /// (accounts-exist-only-in-the-hosts-pools-and-no-kind-names-one).
    pub pool: Option<String>,
    /// The pools declared, by name.
    pub pools: BTreeMap<String, Pool>,
    /// Every value with its layer, whether the local layer was taken, and
    /// each local key passed over with its pin; none of it where only one
    /// table was read
    /// (the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it).
    pub configuration: HostConfiguration,
    /// The sources of kinds declared in `sources/` beside the file, by
    /// name, each with its fault where it has one
    /// (a-hosts-sources-declare-where-its-packages-lie-and-holding-one-runs-nothing).
    pub sources: BTreeMap<String, HostSource>,
    /// The directory the file was read in, which holds `sources/` and the
    /// host's lock of kinds; none for a configuration read from text.
    pub dir: Option<PathBuf>,
}

/// One selector of the host's `[[selectors]]`: its match as written, a
/// repository's leading `~` kept, and the stream and the label it gives,
/// at least one of the two (`selector`,
/// the-hosts-selectors-give-a-places-stream-and-label-in-one-order).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selector {
    pub written: SelectorMatch,
    pub stream: Option<String>,
    pub label: Option<String>,
}

/// What a lookup of the selectors asks for: a place's stream or its
/// label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Asked {
    Stream,
    Label,
}

/// The step of the selectors' one order a selector was found at: the
/// repository and kind, the kind, or the repository.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    RepositoryKind,
    Kind,
    Repository,
}

/// What a lookup of the selectors gives: the value asked, the step it was
/// found at, and the selector's match as written.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Selected {
    value: String,
    step: Step,
    selector: SelectorMatch,
}

impl Default for HostConfig {
    fn default() -> Self {
        HostConfig {
            agents: None,
            terminal: None,
            view: None,
            terminal_app: None,
            ends_expire: ENDS_EXPIRE,
            max_settles: flume_seams::MAX_SETTLES,
            readers_with_storage: vec![],
            clones: None,
            main_checkouts: None,
            fetcher: None,
            kinds_taken: KindsTaken::Every,
            inbox: None,
            source_drives: vec![],
            telemetry: None,
            set: None,
            kinds: BTreeMap::new(),
            repos: BTreeMap::new(),
            repos_agents: BTreeMap::new(),
            streams_agents: BTreeMap::new(),
            every_agent: Settings::default(),
            servers: Servers::default(),
            plugins: BTreeMap::new(),
            context: BTreeMap::new(),
            streams: BTreeMap::from([(DEFAULT_STREAM.to_string(), Stream::default())]),
            selectors: BTreeMap::new(),
            pool: None,
            pools: BTreeMap::new(),
            configuration: HostConfiguration::default(),
            sources: BTreeMap::new(),
            dir: None,
        }
    }
}

impl HostConfig {
    /// The configuration in `path`, the managed layer with no local one,
    /// and the sources in `sources/` beside it: none of the file where
    /// there is none, and the file's fault named where it is not one.
    pub fn read(path: &Path) -> Result<HostConfig, String> {
        let managed = text_in(path).map_err(|error| format!("{}: {error}", path.display()))?;
        HostConfig::layers_in(&managed.unwrap_or_default(), None, &directory_of(path))
            .map_err(|fault| format!("{}: {fault}", path.display()))?
            .with_sources(path)
    }

    /// The configuration of the managed layer in `managed` and the local
    /// layer in `local` beside it, and the sources in `sources/` beside
    /// the managed one: a managed file's fault refuses it, naming the
    /// file, and a local file that cannot be read is not taken
    /// (the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it).
    pub fn read_layers(managed: &Path, local: &Path) -> Result<HostConfig, String> {
        let text = text_in(managed).map_err(|error| format!("{}: {error}", managed.display()))?;
        let managed_text = text.unwrap_or_default();
        let directory = directory_of(managed);
        let config = match text_in(local) {
            Ok(local) => HostConfig::layers_in(&managed_text, local.as_deref(), &directory),
            Err(fault) => HostConfig::layers_in(&managed_text, None, &directory).map(|config| {
                let words = format!("the file cannot be read as text: {fault}");
                config.local_not_taken(vec![], Some(fault), vec![fault_at(None, None, words)])
            }),
        };
        let mut config = config.map_err(|fault| format!("{}: {fault}", managed.display()))?;
        if let Some(left_out) = &mut config.configuration.left_out {
            left_out.file = Some(local.display().to_string());
        }
        config.context_set_in(managed, local);
        config.with_sources(managed)
    }

    /// Names with each source of context the file that sets it, `local`
    /// where the local layer gives it and `managed` otherwise.
    fn context_set_in(&mut self, managed: &Path, local: &Path) {
        for (name, source) in &mut self.context {
            // A source is one unit of the local layer, so its table is one value.
            let key = format!("context.{}", quoted(name));
            let is_local =
                |value: &ConfigValue| value.layer == ConfigLayer::Local && value.key == key;
            let by = match self.configuration.values.iter().any(is_local) {
                true => local,
                false => managed,
            };
            source.set_in = Some(by.display().to_string());
        }
    }

    /// This configuration with the sources in `sources/` beside the
    /// managed layer's `path`, and the directory `path` lies in, which
    /// holds the host's lock of kinds: the sources are the managed
    /// layer's, the local layer declaring none
    /// (a-hosts-sources-declare-where-its-packages-lie-and-holding-one-runs-nothing).
    fn with_sources(mut self, path: &Path) -> Result<HostConfig, String> {
        self.sources = read_sources(&path.with_file_name(SOURCES))?;
        self.dir = path.parent().map(Path::to_path_buf);
        Ok(self)
    }

    /// The configuration the managed layer's `managed` and the local
    /// layer's `local` state, none where there is no local file
    /// (the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it).
    /// The local layer's units are each key of [`LOCAL_KEYS`]
    /// it sets; one that `[host] pin` holds is passed over, and the rest
    /// replace the managed layer's whole, a repository's table found by
    /// its location as a key with `~` reads it. Its `[[selectors]]` are
    /// read as the managed layer's are, each `stream` and `label` replacing
    /// the managed selector's of the same match, a new match added, and all
    /// of them passed over where `[host] pin` holds `selectors`. A local
    /// layer that sets any other key, an old table's `stream` or `label`
    /// among them, is no TOML, whose selectors are out of their form, or
    /// whose units the reader refuses where the managed layer alone reads,
    /// is not taken at all. A fault of the
    /// managed layer, a pin of nothing the local layer may set among it,
    /// refuses the configuration. A settings file is read relative to the
    /// host's configuration directory.
    pub fn layers(managed: &str, local: Option<&str>) -> Result<HostConfig, String> {
        HostConfig::layers_in(managed, local, &host_directory())
    }

    /// The configuration `managed` and `local` state, as [`HostConfig::layers`]
    /// reads them, a settings file read relative to `directory`, the one
    /// both files share.
    pub fn layers_in(
        managed: &str,
        local: Option<&str>,
        directory: &Path,
    ) -> Result<HostConfig, String> {
        let text = managed;
        let managed: Table = text.parse().map_err(|error| format!("{error}"))?;
        let read = HostConfig::from_table(&managed, directory);
        let alone = read
            .map_err(|fault| session_at_line(text, fault))?
            .with_layers(&managed, LocalLayer::NoFile, &[], &[], vec![]);
        let Some(local) = local else {
            return Ok(alone);
        };
        let mut local_table: Table = match local.parse() {
            Ok(table) => table,
            Err(error) => {
                let line = error.span().map(|span| line_at(local, span.start));
                let at = fault_at(
                    line,
                    line.and_then(|line| key_on_line(local, line)),
                    format!("the file is not TOML: {}", error.message().trim_end()),
                );
                return Ok(alone.local_not_taken(
                    vec![],
                    Some(toml_fault(local, &error)),
                    vec![at],
                ));
            }
        };
        let given_selectors = local_table.remove(SELECTORS);
        let local_selectors = given_selectors
            .as_ref()
            .map(|given| {
                selectors_of(given).map_err(|fault| without_secrets(fault, &[SELECTORS], given))
            })
            .transpose();
        let found = LocalUnits::of(&local_table);
        if !found.keys.is_empty() || found.fault.is_some() || local_selectors.is_err() {
            let old_key = old_keys_refused(&local_table)
                .err()
                .map(|fault| without_secrets(fault, &[], &Value::Table(local_table.clone())));
            let mut faults: Vec<LocalFault> = found
                .keys
                .iter()
                .map(|key| {
                    let path = key_path(key).unwrap_or_default();
                    let moved = old_key
                        .clone()
                        .filter(|fault| fault.starts_with(&format!("{key}: ")));
                    fault_at(
                        line_of(local, &path),
                        Some(key.clone()),
                        moved.unwrap_or_else(|| may_not_set(&path)),
                    )
                })
                .collect();
            if let Some((path, fault)) = &found.fault {
                let line = line_of(local, path);
                faults.push(fault_at(line, Some(dotted(path)), fault.clone()));
            }
            if let (Some(given), Err(fault)) = (&given_selectors, &local_selectors) {
                let (line, key) = selector_at_fault(local, given);
                faults.push(fault_at(line, Some(key), fault.clone()));
            }
            let fault = found
                .fault
                .map(|(_, fault)| fault)
                .or(old_key)
                .or_else(|| local_selectors.as_ref().err().cloned());
            return Ok(alone.local_not_taken(found.keys, fault, faults));
        }
        let local_selectors = local_selectors.unwrap_or_default().unwrap_or_default();
        let pins = pins_of(&managed)?;
        let mut merged = managed.clone();
        let mut taken = vec![];
        let mut passed_over = vec![];
        let mut set = vec![];
        for (path, value) in found.units {
            let read = as_read(&path);
            match pins.iter().find(|(_, pin)| read.starts_with(pin)) {
                Some((pin, _)) => passed_over.push(PinnedKey {
                    key: dotted(&path),
                    pin: pin.clone(),
                }),
                None => {
                    set_at(&mut merged, &path, value.clone());
                    taken.push(read);
                    set.push((path, value));
                }
            }
        }
        let selectors_pin = pins
            .iter()
            .find(|(_, pin)| pin.as_slice() == [SELECTORS])
            .map(|(pin, _)| pin.clone());
        match HostConfig::from_table(&merged, directory) {
            Ok(mut config) => {
                let mut taken_selectors = vec![];
                for (read, local) in local_selectors {
                    if let Some(pin) = &selectors_pin {
                        passed_over.push(PinnedKey {
                            key: format!("{SELECTORS}[{}]", local.written),
                            pin: pin.clone(),
                        });
                        continue;
                    }
                    let held = config
                        .selectors
                        .entry(read.clone())
                        .or_insert_with(|| Selector {
                            written: local.written.clone(),
                            stream: None,
                            label: None,
                        });
                    if let Some(stream) = local.stream {
                        held.stream = Some(stream);
                        taken_selectors.push((read.clone(), "stream"));
                    }
                    if let Some(label) = local.label {
                        held.label = Some(label);
                        taken_selectors.push((read, "label"));
                    }
                }
                Ok(config.with_layers(
                    &merged,
                    LocalLayer::Taken,
                    &taken,
                    &taken_selectors,
                    passed_over,
                ))
            }
            Err(fault) => {
                let (at, words) = match unit_at_fault(&managed, &set, &fault, directory) {
                    Some((path, value)) => {
                        let under: Vec<&str> = path.iter().map(String::as_str).collect();
                        let words = without_secrets(fault, &under, value);
                        let line = line_of(local, path);
                        (fault_at(line, Some(dotted(path)), words.clone()), words)
                    }
                    None => (fault_at(None, None, fault.clone()), fault),
                };
                Ok(alone.local_not_taken(vec![], Some(words), vec![at]))
            }
        }
    }

    /// This configuration, read from the managed layer alone, with its
    /// local layer not taken for `keys` or `fault`, and `faults` saying
    /// where each lies and what would be right, in the order of their
    /// lines.
    fn local_not_taken(
        mut self,
        keys: Vec<String>,
        fault: Option<String>,
        mut faults: Vec<LocalFault>,
    ) -> HostConfig {
        faults.sort_by_key(|fault| fault.line);
        self.configuration.local = LocalLayer::NotTaken { keys, fault };
        self.configuration.left_out = Some(LeftOut { file: None, faults });
        self
    }

    /// This configuration with every value of `table`, the one it was
    /// read from, each local where it lies at or under a unit of `taken`,
    /// each selector's `stream` and `label` local where `taken_selectors`
    /// names its match and key, the local layer's state and the keys
    /// passed over.
    fn with_layers(
        self,
        table: &Table,
        local: LocalLayer,
        taken: &[Vec<String>],
        taken_selectors: &[(SelectorMatch, &str)],
        passed_over: Vec<PinnedKey>,
    ) -> HostConfig {
        let mut values = vec![];
        let mut selectors_given = false;
        for (name, value) in table {
            if !selectors_given && name.as_str() >= SELECTORS {
                self.selector_values(taken_selectors, &mut values);
                selectors_given = true;
            }
            if name == SELECTORS {
                continue;
            }
            let at = Leaf {
                path: vec![name.clone()],
                key: quoted(name),
                listed: true,
                secret: false,
            };
            values_of(value, at, taken, &mut values);
        }
        if !selectors_given {
            self.selector_values(taken_selectors, &mut values);
        }
        HostConfig {
            configuration: HostConfiguration {
                local,
                values,
                passed_over,
                left_out: None,
            },
            ..self
        }
    }

    /// The configuration `text` states, read as one table, with no layer
    /// kept, a settings file read relative to the host's configuration
    /// directory.
    pub fn parse(text: &str) -> Result<HostConfig, String> {
        HostConfig::parse_in(text, &host_directory())
    }

    /// The configuration `text` states, as [`HostConfig::parse`] reads it,
    /// a settings file read relative to `directory`.
    pub fn parse_in(text: &str, directory: &Path) -> Result<HostConfig, String> {
        let table: toml::Table = text.parse().map_err(|error| format!("{error}"))?;
        HostConfig::from_table(&table, directory).map_err(|fault| session_at_line(text, fault))
    }

    /// Each selector's `stream` and `label`, pushed onto `values` as
    /// `selectors[<match>].<key>`, the match as TOML writes an inline
    /// table and the value as TOML writes it, each local where
    /// `taken_selectors` names its match and key, else managed
    /// (status-gives-each-fact-of-each-place-with-where-it-came-from).
    fn selector_values(
        &self,
        taken_selectors: &[(SelectorMatch, &str)],
        values: &mut Vec<ConfigValue>,
    ) {
        for (read, selector) in &self.selectors {
            for (key, given) in [("stream", &selector.stream), ("label", &selector.label)] {
                let Some(given) = given else {
                    continue;
                };
                let local = taken_selectors
                    .iter()
                    .any(|(at, taken)| at == read && *taken == key);
                values.push(ConfigValue {
                    key: format!("{SELECTORS}[{}].{key}", selector.written),
                    value: Value::String(given.clone()).to_string(),
                    layer: if local {
                        ConfigLayer::Local
                    } else {
                        ConfigLayer::Managed
                    },
                });
            }
        }
    }

    /// The configuration `table` states, its pins checked and no layer
    /// kept, a settings file read relative to `directory`.
    fn from_table(table: &Table, directory: &Path) -> Result<HostConfig, String> {
        pins_of(table)?;
        old_keys_refused(table)?;
        let mut config = HostConfig::default();
        if let Some(kinds) = table.get("kinds") {
            config.kinds = kinds_settings(kinds, "kinds", directory)?;
        }
        if let Some(selectors) = table.get(SELECTORS) {
            config.selectors = selectors_of(selectors)?;
        }
        if let Some(given) = table.get("repos") {
            let given = given
                .as_table()
                .ok_or("[repos] is not a table of repositories".to_string())?;
            for (repository, table) in given {
                let at = format!("repos.{}", quoted(repository));
                let table = table.as_table().ok_or(format!("[{at}] is not a table"))?;
                let location = home(repository);
                if let Some(agents) = table.get("agents") {
                    let settings = every_kind(agents, &format!("{at}.agents"), directory)?;
                    config.repos_agents.insert(location.clone(), settings);
                }
                let Some(kinds) = table.get("kinds") else {
                    config.repos.insert(location, BTreeMap::new());
                    continue;
                };
                let at = format!("{at}.kinds");
                config
                    .repos
                    .insert(location, kinds_settings(kinds, &at, directory)?);
            }
        }
        if table.contains_key("roles") {
            return Err(
                "[roles] is no table of the host's configuration: a source declares each role, in the roles file its file in sources/ names (193, C.7)"
                    .into(),
            );
        }
        if let Some(pools) = table.get("pools") {
            config.pools = pools_declared(pools)?;
        }
        if let Some(streams) = table.get("streams") {
            config.streams.extend(streams_declared(streams)?);
        }
        if let Some(agents) = table.get("agents") {
            (config.every_agent, config.streams_agents) =
                every_agent(agents, &config.streams, directory)?;
            config.servers = agents
                .as_table()
                .map_or(Ok(Servers::default()), servers_of)?;
        }
        if let Some(plugins) = table.get("plugins") {
            config.plugins = plugins_of(plugins)?;
        }
        config.context =
            crate::context::sources_of(table.get("context"), &|path| host_file(directory, path))?;
        if let Some(host) = table.get("host") {
            let host = host.as_table().ok_or("[host] is not a table".to_string())?;
            host_keys_known(host)?;
            config.agents = bound_of(host, "agents", "host")?;
            config.terminal = host_multiplexer(host)?;
            config.view = view_of(host, "host")?;
            config.terminal_app = text_of(host, "terminal_app", "host")
                .map_err(|_| "[host] terminal_app is not a name".to_string())?;
            config.pool = text_of(host, "pool", "host")?;
            config.ends_expire = ends_expire_of(host)?;
            config.max_settles = bound_of(host, "max_settles", "host")?
                .map_or(flume_seams::MAX_SETTLES, |settles| settles as usize);
            config.readers_with_storage = readers_with_storage_of(host)?;
            config.clones = clones_of(host)?;
            config.main_checkouts = main_checkouts_of(host)?;
            config.fetcher = fetcher_of(host)?;
            config.kinds_taken = kinds_taken_of(host)?;
            config.inbox = inbox_of(host)?;
            config.source_drives = source_drives_of(host)?;
            if !config.source_drives.is_empty() && config.inbox.is_none() {
                return Err(format!(
                    "host.inbox: is not given while host.sources names a drive: it names the profile of the host's inbox, which keeps each drive's follows, {}",
                    crate::profiles::inbox_profiles().join(" or ")
                ));
            }
        }
        if let Some(telemetry) = table.get("telemetry") {
            config.telemetry = Some(telemetry_of(telemetry)?);
        }
        if let Some(set) = table.get("set") {
            config.set = Some(set_of(set)?);
        }
        let declared = |pool: &str| config.pools.contains_key(pool);
        if let Some(pool) = config.pool.as_deref().filter(|pool| !declared(pool)) {
            return Err(format!(
                "[host] pool names the pool {pool}, which no [pools] table declares"
            ));
        }
        for (name, stream) in &config.streams {
            if let Some(pool) = stream.pool.as_deref().filter(|pool| !declared(pool)) {
                return Err(format!(
                    "[streams.{}] pool names the pool {pool}, which no [pools] table declares",
                    quoted(name)
                ));
            }
        }
        config.sessions_taken()?;
        Ok(config)
    }

    /// Refuses the first session that a stream names, for itself, a kind or
    /// a kind's stage, and that the stream's terminal can give no such name,
    /// by its key and with what may stand in one. So no start is the first
    /// to find it.
    fn sessions_taken(&self) -> Result<(), String> {
        for (name, stream) in &self.streams {
            let terminal = self.display_for(name).multiplexer.profile;
            let of_stream = vec!["streams", name.as_str()];
            let mut named = vec![(of_stream.clone(), &stream.session)];
            for (kind, table) in &stream.kinds {
                let of_kind = [of_stream.as_slice(), &["kinds", kind.as_str()]].concat();
                named.push((of_kind.clone(), &table.session));
                for (stage, table) in &table.stages {
                    let of_stage = [of_kind.as_slice(), &["stages", stage.as_str()]].concat();
                    named.push((of_stage, &table.session));
                }
            }
            for (at, session) in named {
                let refused = session
                    .as_ref()
                    .and_then(|session| crate::profiles::session_refused(&terminal, session));
                if let Some(refused) = refused {
                    let mut path: Vec<String> = at.into_iter().map(String::from).collect();
                    path.push("session".into());
                    return Err(format!("{}: {refused}", dotted(&path)));
                }
            }
        }
        Ok(())
    }

    /// The key of `repository`'s table: its address where `[repos]`
    /// holds a table under it, else its folder, so the address's table is
    /// taken whole and the folder's only where none names the address;
    /// matched exactly, with no star
    /// (each-place-runs-in-one-stream-that-the-host-declares).
    pub fn table_for<'a>(&self, repository: &'a RepositoryName) -> &'a str {
        repository
            .address
            .as_deref()
            .filter(|address| self.repos.contains_key(*address))
            .unwrap_or(&repository.folder)
    }

    /// The name the selectors know `repository` by: its address where any
    /// selector's `repository` is that address, exactly, else its folder,
    /// so a file written by folder reads as it did and one repository has
    /// one name in the selectors
    /// (the-hosts-selectors-give-a-places-stream-and-label-in-one-order).
    fn selector_name_for<'a>(&self, repository: &'a RepositoryName) -> &'a str {
        repository
            .address
            .as_deref()
            .filter(|address| {
                self.selectors
                    .keys()
                    .any(|named| named.repository.as_deref() == Some(*address))
            })
            .unwrap_or(&repository.folder)
    }

    /// The first selector, in the one order, that gives what is `asked`
    /// for `kind` in `repository`: the selector for the repository and
    /// kind, then for the kind, then for the repository, with the step it
    /// was found at and its match as written; none where no selector gives
    /// it (the-hosts-selectors-give-a-places-stream-and-label-in-one-order,
    /// flume-chooses-where-and-when-an-agent-runs-from-declared-settings-alone).
    fn selected(&self, repository: &RepositoryName, kind: &str, asked: Asked) -> Option<Selected> {
        let repository = self.selector_name_for(repository);
        let matching = |repository: Option<&str>, kind: Option<&str>| SelectorMatch {
            repository: repository.map(str::to_string),
            kind: kind.map(str::to_string),
        };
        [
            (matching(Some(repository), Some(kind)), Step::RepositoryKind),
            (matching(None, Some(kind)), Step::Kind),
            (matching(Some(repository), None), Step::Repository),
        ]
        .into_iter()
        .find_map(|(at, step)| {
            let selector = self.selectors.get(&at)?;
            let value = match asked {
                Asked::Stream => selector.stream.as_ref(),
                Asked::Label => selector.label.as_ref(),
            }?;
            Some(Selected {
                value: value.clone(),
                step,
                selector: selector.written.clone(),
            })
        })
    }

    /// The stream the selectors give `kind` in `repository`, in the one
    /// order, with where it came from and the selector that gave it
    /// (each-place-runs-in-one-stream-that-the-host-declares).
    pub fn stream_for(&self, repository: &RepositoryName, kind: &str) -> Option<StreamHeld> {
        self.selected(repository, kind, Asked::Stream)
            .map(|selected| StreamHeld {
                name: selected.value,
                from: match selected.step {
                    Step::RepositoryKind => StreamFrom::HostRepositoryKind,
                    Step::Kind => StreamFrom::HostKind,
                    Step::Repository => StreamFrom::HostRepository,
                },
                selector: Some(selected.selector),
                control: None,
            })
    }

    /// The label the selectors give `kind` in `repository`, in the order
    /// that gives its stream, a repository's selector among it, with where
    /// it came from and the selector that gave it
    /// (a-label-is-a-share-of-its-streams-agents-and-nothing-more).
    pub fn label_for(&self, repository: &RepositoryName, kind: &str) -> Option<LabelHeld> {
        self.selected(repository, kind, Asked::Label)
            .map(|selected| LabelHeld {
                name: selected.value,
                from: match selected.step {
                    Step::RepositoryKind => LabelFrom::HostRepositoryKind,
                    Step::Kind => LabelFrom::HostKind,
                    Step::Repository => LabelFrom::HostRepository,
                },
                selector: Some(selected.selector),
            })
    }

    /// The multiplexer, view and terminal app of a place in `stream`:
    /// each the stream's own, else the host's, else the printed command,
    /// a terminal view and the printed window
    /// (each-stream-runs-its-agents-in-its-own-terminal-and-an-agent-stays-where-it-opened).
    pub fn display_for(&self, stream: &str) -> StreamDisplay {
        let stream = self.streams.get(stream);
        let named = |own: Option<&String>, host: Option<&String>| match (own, host) {
            (Some(name), _) => ProfileHeld {
                profile: name.clone(),
                from: NamedBy::Stream,
            },
            (None, Some(name)) => ProfileHeld {
                profile: name.clone(),
                from: NamedBy::Host,
            },
            (None, None) => ProfileHeld {
                profile: PRINTED.into(),
                from: NamedBy::Neither,
            },
        };
        StreamDisplay {
            multiplexer: named(
                stream.and_then(|stream| stream.multiplexer.as_ref()),
                self.terminal.as_ref(),
            ),
            view: match (stream.and_then(|stream| stream.view), self.view) {
                (Some(view), _) => ViewHeld {
                    view,
                    from: NamedBy::Stream,
                },
                (None, Some(view)) => ViewHeld {
                    view,
                    from: NamedBy::Host,
                },
                (None, None) => ViewHeld {
                    view: View::Terminal,
                    from: NamedBy::Neither,
                },
            },
            terminal_app: named(
                stream.and_then(|stream| stream.terminal_app.as_ref()),
                self.terminal_app.as_ref(),
            ),
        }
    }

    /// The pool of a place in `stream`: the stream's own, else the
    /// host's (accounts-exist-only-in-the-hosts-pools-and-no-kind-names-one).
    pub fn pool_for(&self, stream: &str) -> Option<PoolNamed> {
        let named = |name: &String, from| PoolNamed {
            name: name.clone(),
            from,
        };
        self.streams
            .get(stream)
            .and_then(|stream| stream.pool.as_ref())
            .map(|name| named(name, PoolFrom::Stream))
            .or_else(|| self.pool.as_ref().map(|name| named(name, PoolFrom::Host)))
    }

    /// The host's configuration, `$XDG_CONFIG_HOME/flume/config.toml` and
    /// `config.local.toml` over it.
    pub fn of_host() -> Result<HostConfig, String> {
        HostConfig::read_layers(&config_file()?, &local_config_file()?)
    }
}

/// A file's text, none where there is no file.
fn text_in(path: &Path) -> Result<Option<String>, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("{error}")),
    }
}

/// A file's fault as TOML gives it, on one line, with the line of the
/// file it lies at.
fn toml_fault(text: &str, error: &toml::de::Error) -> String {
    let message = error.message().trim_end();
    match error.span() {
        Some(span) => {
            format!("{message} at line {}", line_at(text, span.start))
        }
        None => message.to_string(),
    }
}

/// `fault`, with the line of `text` that its key stands on where it refuses
/// a session's name ([`HostConfig::sessions_taken`]).
fn session_at_line(text: &str, fault: String) -> String {
    let line = fault
        .match_indices(": ")
        .find_map(|(at, _)| key_path(&fault[..at]))
        .filter(|path| {
            path.first().is_some_and(|key| key == "streams")
                && path.last().is_some_and(|key| key == "session")
        })
        .and_then(|path| line_of(text, &path));
    match line {
        Some(line) => format!("{fault}, at line {line}"),
        None => fault,
    }
}

/// The line of `text`, from 1, that the byte `at` lies on.
fn line_at(text: &str, at: usize) -> usize {
    let before = &text.as_bytes()[..at.min(text.len())];
    before.iter().filter(|byte| **byte == b'\n').count() + 1
}

/// One fault of the local layer, its `words` without the key they open with
/// where that is `key`.
fn fault_at(line: Option<usize>, key: Option<String>, words: String) -> LocalFault {
    let opening = key.as_ref().map(|key| format!("{key}: "));
    let words = opening
        .and_then(|opening| words.strip_prefix(&opening).map(str::to_string))
        .unwrap_or(words);
    LocalFault { line, key, words }
}

/// The line of the TOML `text` that the key at `path` stands on, or the
/// nearest table above it that the text names; none where it names none.
fn line_of(text: &str, path: &[String]) -> Option<usize> {
    let root = DeTable::parse(text).ok()?;
    let mut table = root.get_ref();
    let mut line = None;
    for segment in path {
        let Some((key, value)) = table.iter().find(|(key, _)| key.get_ref() == segment) else {
            break;
        };
        line = Some(line_at(text, key.span().start));
        let Some(inner) = value.get_ref().as_table() else {
            break;
        };
        table = inner;
    }
    line
}

/// The dotted key that the line `line` of `text`, which is no TOML from
/// there on, gives or whose table it opens. None where the lines before it
/// leave a value open, since the line may then be a part of that value,
/// and none where what stands for the key is shaped as a credential.
fn key_on_line(text: &str, line: usize) -> Option<String> {
    let mut start = 0;
    let lines: Vec<(usize, &str)> = text
        .split_inclusive('\n')
        .map(|line| {
            let at = start;
            start += line.len();
            (at, line.trim())
        })
        .collect();
    let begins_anew = |at: usize| text[..at].parse::<Table>().is_ok();
    let opens = |line: &str| {
        let (key, _) = line.trim_start_matches('[').split_once(']')?;
        key_path(key.trim())
    };
    let (at, own) = lines.get(line.checked_sub(1)?)?;
    if !begins_anew(*at) {
        return None;
    }
    let path = if own.starts_with('[') {
        opens(own)?
    } else {
        let (key, _) = own.split_once('=')?;
        let key = key_path(key.trim())?;
        let table = lines[..line - 1]
            .iter()
            .rev()
            .find(|(at, line)| line.starts_with('[') && begins_anew(*at));
        let mut path = match table {
            Some((_, line)) => opens(line)?,
            None => vec![],
        };
        path.extend(key);
        path
    };
    let secret = |name: &String| flume_core::shaped_as_credential("", name);
    (!path.iter().any(secret)).then(|| dotted(&path))
}

/// What would be right in place of the key at `path`, which the local
/// layer may not set: the names it may set in the nearest table above it
/// that holds some, of a stream's those alone that flume reads.
fn may_not_set(path: &[String]) -> String {
    let held = (0..path.len())
        .rev()
        .map(|n| &path[..n])
        .find(|table| table.is_empty() || leads_to_local_key(table))
        .unwrap_or_default();
    let of_a_stream = held.len() == 2 && held[0] == "streams";
    let mut names: Vec<&str> = LOCAL_KEYS
        .iter()
        .filter(|key| key.len() > held.len() && begins(key, held))
        .map(|key| key[held.len()])
        .filter(|name| *name != "*")
        .filter(|name| !of_a_stream || STREAM_WORDS.contains(name))
        .collect();
    let at = if held.is_empty() {
        names.push(SELECTORS);
        "at its top".to_string()
    } else {
        format!("under {}", dotted(held))
    };
    names.sort_unstable();
    names.dedup();
    let may = match names.is_empty() {
        true => String::new(),
        false => format!("; {at} it may set {}", names.join(", ")),
    };
    format!("the local layer may not set it{may}. Take it out, or set it in config.toml")
}

/// The line and the key of the first of the local layer's selectors that
/// refuses, `given` its `selectors` and `text` its file.
fn selector_at_fault(text: &str, given: &Value) -> (Option<usize>, String) {
    let whole = || (line_of(text, &[SELECTORS.to_string()]), SELECTORS.into());
    let Some(items) = given.as_array() else {
        return whole();
    };
    let Some(n) =
        (0..items.len()).find(|n| selectors_of(&Value::Array(items[..=*n].to_vec())).is_err())
    else {
        return whole();
    };
    let line = DeTable::parse(text).ok().and_then(|root| {
        let (_, selectors) = root
            .get_ref()
            .iter()
            .find(|(key, _)| key.get_ref() == SELECTORS)?;
        let item = selectors.get_ref().as_array()?.get(n)?;
        Some(line_at(text, item.span().start))
    });
    (line, format!("{SELECTORS}[{n}]"))
}

/// The unit of the local layer's `set` that makes the reader refuse with
/// `fault`: the first with which, and with those before it over `managed`,
/// it says so.
fn unit_at_fault<'a>(
    managed: &Table,
    set: &'a [(Vec<String>, Value)],
    fault: &str,
    directory: &Path,
) -> Option<&'a (Vec<String>, Value)> {
    let mut merged = managed.clone();
    set.iter().find(|(path, value)| {
        set_at(&mut merged, path, value.clone());
        HostConfig::from_table(&merged, directory).is_err_and(|refused| refused == fault)
    })
}

/// `words` with each string of `value`, which stands at `path`, given as
/// `<set>` where it could be a secret: one shaped as a credential, and
/// every one of a program's own settings
/// (a-programs-own-settings-are-given-under-its-name-and-taken-whole-for-each-key).
fn without_secrets(words: String, path: &[&str], value: &Value) -> String {
    let mut secrets = vec![];
    secrets_at(path, value, &mut secrets);
    // One that holds another goes before it, so that no part of it stays.
    secrets.sort_by_key(|secret| std::cmp::Reverse(secret.len()));
    secrets
        .iter()
        .fold(words, |words, secret| words.replace(secret.as_str(), SET))
}

/// Adds to `secrets` each string of `value`, at `path`, that could be a
/// secret, as it is and as TOML writes it with its quotes left.
fn secrets_at(path: &[&str], value: &Value, secrets: &mut Vec<String>) {
    match value {
        Value::String(text) => {
            let own = path
                .windows(3)
                .any(|run| run[0] == "programs" && run[2] == "settings");
            let name = path.last().copied().unwrap_or_default();
            if text.is_empty() || !(own || flume_core::shaped_as_credential(name, text)) {
                return;
            }
            let written = value.to_string();
            let written = written.trim_matches(|c| c == '"' || c == '\'');
            if !written.is_empty() {
                secrets.push(written.to_string());
            }
            secrets.push(text.clone());
        }
        Value::Array(items) => {
            for item in items {
                secrets_at(path, item, secrets);
            }
        }
        Value::Table(table) => {
            for (name, inner) in table {
                let mut at = path.to_vec();
                at.push(name);
                secrets_at(&at, inner, secrets);
            }
        }
        _ => {}
    }
}

/// Whether `path` matches the first segments of `key`, `*` matching any
/// one name.
fn begins(key: &[&str], path: &[String]) -> bool {
    path.len() <= key.len()
        && path
            .iter()
            .zip(key)
            .all(|(segment, word)| *word == "*" || segment == word)
}

/// Whether `path` is a key of [`LOCAL_KEYS`].
fn is_local_key(path: &[String]) -> bool {
    LOCAL_KEYS
        .iter()
        .any(|key| key.len() == path.len() && begins(key, path))
}

/// Whether `path` is a table holding some key of [`LOCAL_KEYS`].
fn leads_to_local_key(path: &[String]) -> bool {
    LOCAL_KEYS
        .iter()
        .any(|key| key.len() > path.len() && begins(key, path))
}

/// Whether the value `value` at `path` is one unit of the local layer's:
/// a key of [`LOCAL_KEYS`], unless it is a table holding a longer one,
/// as a kind's `agents.stages` does.
fn is_unit(path: &[String], value: &Value) -> bool {
    is_local_key(path) && !(value.is_table() && leads_to_local_key(path))
}

/// `path` with the repository segment after `repos` read as a
/// repository's key is, its leading `~` the home, so two spellings of
/// one repository compare equal.
fn as_read(path: &[String]) -> Vec<String> {
    let mut read = path.to_vec();
    if read.first().is_some_and(|first| first == "repos") {
        if let Some(repository) = read.get_mut(1) {
            *repository = home(repository);
        }
    }
    read
}

/// `path` as a dotted key in TOML's spelling.
fn dotted(path: &[String]) -> String {
    path.iter()
        .map(|segment| quoted(segment))
        .collect::<Vec<_>>()
        .join(".")
}

/// What a local layer's table holds: each unit it sets, by its path, in
/// order; each key it may not set, named once; and its fault, a table of
/// the list's that is no table, with its path.
#[derive(Default)]
struct LocalUnits {
    units: Vec<(Vec<String>, Value)>,
    keys: Vec<String>,
    fault: Option<(Vec<String>, String)>,
}

impl LocalUnits {
    /// The units, keys and fault of the local layer's `table`.
    fn of(table: &Table) -> LocalUnits {
        let mut found = LocalUnits::default();
        found.walk(table, &mut vec![]);
        found
    }

    /// Walks `table` at `path`, each table holding a key of the list
    /// walked further, and each top table, so a key it may not set is
    /// named by two segments.
    fn walk(&mut self, table: &Table, path: &mut Vec<String>) {
        for (name, value) in table {
            path.push(name.clone());
            match value {
                Value::Table(inner) if path.len() < 2 || leads_to_local_key(path) => {
                    self.walk(inner, path)
                }
                _ if is_local_key(path) => self.units.push((path.clone(), value.clone())),
                _ if leads_to_local_key(path) => {
                    self.fault.get_or_insert_with(|| {
                        (path.clone(), format!("[{}] is not a table", dotted(path)))
                    });
                }
                _ => {
                    let key = dotted(named_by(path));
                    if !self.keys.contains(&key) {
                        self.keys.push(key);
                    }
                }
            }
            path.pop();
        }
    }
}

/// The part of `path`, a key the local layer may not set, that names it:
/// the shortest that leads to no key of [`LOCAL_KEYS`], and at least two
/// segments where it has two, so everything in `[pools.work]` is named
/// `pools.work` and a stream's `pool` `streams.work.pool`.
fn named_by(path: &[String]) -> &[String] {
    let shortest = (1..=path.len())
        .find(|n| {
            let part = &path[..*n];
            !is_local_key(part) && !leads_to_local_key(part)
        })
        .unwrap_or(path.len());
    &path[..shortest.max(2).min(path.len())]
}

/// The managed layer's pins, `[host] pin`, each by its words as written
/// and its path as read, a repository's `~` the home: each a dotted key
/// in TOML's spelling, read by parsing `<pin> = 0` as a document, naming
/// a key of [`LOCAL_KEYS`], a table holding some, or `selectors`, which
/// passes over every local selector; any other refused
/// naming it (the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it).
fn pins_of(table: &Table) -> Result<Vec<(String, Vec<String>)>, String> {
    let Some(given) = table
        .get("host")
        .and_then(Value::as_table)
        .and_then(|host| host.get("pin"))
    else {
        return Ok(vec![]);
    };
    let given = given
        .as_array()
        .ok_or("[host] pin is not a list of dotted keys".to_string())?;
    let mut pins = vec![];
    for pin in given {
        let pin = pin
            .as_str()
            .ok_or(format!("[host] pin holds {pin}, which is not a dotted key"))?;
        let path = key_path(pin).ok_or(format!(
            "[host] pin holds {pin:?}, which is not a dotted key"
        ))?;
        if path.as_slice() != [SELECTORS] && !is_local_key(&path) && !leads_to_local_key(&path) {
            return Err(format!(
                "[host] pin holds {pin:?}, which names nothing the local layer may set"
            ));
        }
        pins.push((pin.to_string(), as_read(&path)));
    }
    Ok(pins)
}

/// The path the dotted key `key` names in TOML's spelling, read by parsing
/// `<key> = 0` as a document; none where that is not one key.
fn key_path(key: &str) -> Option<Vec<String>> {
    let mut table: Table = format!("{key} = 0").parse().ok()?;
    let mut path = vec![];
    loop {
        if table.len() != 1 {
            return None;
        }
        let (name, value) = table.into_iter().next()?;
        path.push(name);
        match value {
            Value::Table(inner) => table = inner,
            Value::Integer(0) => return Some(path),
            _ => return None,
        }
    }
}

/// Sets `value` at `path` in `table`, replacing what stands there whole,
/// each table on the way made where there is none; a repository's table
/// is the one whose key reads as the same location, `~` the home, where
/// the table has one.
fn set_at(table: &mut Table, path: &[String], value: Value) {
    let mut table = table;
    for (n, segment) in path.iter().enumerate() {
        let segment = if n == 1 && path[0] == "repos" {
            let location = home(segment);
            table
                .keys()
                .find(|key| home(key) == location)
                .cloned()
                .unwrap_or_else(|| segment.clone())
        } else {
            segment.clone()
        };
        if n + 1 == path.len() {
            table.insert(segment, value);
            return;
        }
        let entry = table
            .entry(segment)
            .or_insert_with(|| Value::Table(Table::new()));
        if !entry.is_table() {
            *entry = Value::Table(Table::new());
        }
        table = entry.as_table_mut().expect("a table was made");
    }
}

/// Where a value of the configuration lies: its path, its dotted key as
/// TOML writes it, whether it lies in no array, so its path may be a key
/// of [`LOCAL_KEYS`], and whether it lies in an `env` table.
struct Leaf {
    path: Vec<String>,
    key: String,
    listed: bool,
    secret: bool,
}

/// Every value `value` at `at` holds, pushed onto `values` by its dotted
/// key: a unit of [`LOCAL_KEYS`] whole, an array of tables by index
/// (`pools.work.accounts[0].name`), an `env` table's values and an
/// account's `usage` as `<set>` and never as written, and every other
/// leaf as TOML writes it; each local where it lies at or under a unit of
/// `taken`, else managed
/// (the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it,
/// an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).
fn values_of(value: &Value, at: Leaf, taken: &[Vec<String>], values: &mut Vec<ConfigValue>) {
    let layer = if at.listed && taken.iter().any(|unit| as_read(&at.path).starts_with(unit)) {
        ConfigLayer::Local
    } else {
        ConfigLayer::Managed
    };
    let mut push = |value: String| {
        values.push(ConfigValue {
            key: at.key.clone(),
            value,
            layer,
        })
    };
    let env = at.path.last().is_some_and(|name| name == "env");
    let reading = at.path.first().is_some_and(|name| name == "pools")
        && at.path.last().is_some_and(|name| name == "usage");
    match value {
        Value::Table(table) if at.secret || env || !(at.listed && is_unit(&at.path, value)) => {
            for (name, inner) in table {
                let mut path = at.path.clone();
                path.push(name.clone());
                let inner_at = Leaf {
                    path,
                    key: format!("{}.{}", at.key, quoted(name)),
                    listed: at.listed,
                    secret: at.secret || env,
                };
                values_of(inner, inner_at, taken, values);
            }
        }
        _ if at.secret || env || reading || own_credential(&at.path, value) => {
            push(SET.to_string())
        }
        Value::Array(items)
            if !items.is_empty()
                && items.iter().all(Value::is_table)
                && !(at.listed && is_unit(&at.path, value)) =>
        {
            for (n, item) in items.iter().enumerate() {
                let item_at = Leaf {
                    path: at.path.clone(),
                    key: format!("{}[{n}]", at.key),
                    listed: false,
                    secret: at.secret,
                };
                values_of(item, item_at, taken, values);
            }
        }
        _ => push(value.to_string()),
    }
}

/// Whether `value`, at `path`, is a program's own setting given inline,
/// `…programs.<program>.settings.<key>…`, holding a string shaped as a
/// credential, which status never gives as written: the launch and the
/// start refuse it, and the configuration's values give it as `<set>`
/// (a-programs-own-settings-are-given-under-its-name-and-taken-whole-for-each-key).
fn own_credential(path: &[String], value: &Value) -> bool {
    let own = path
        .windows(3)
        .any(|run| run[0] == "programs" && run[2] == "settings")
        && path.len() > 3;
    fn shaped(name: &str, value: &Value) -> bool {
        match value {
            Value::String(text) => flume_core::shaped_as_credential(name, text),
            Value::Array(items) => items.iter().any(|item| shaped(name, item)),
            Value::Table(table) => table.iter().any(|(key, inner)| shaped(key, inner)),
            _ => false,
        }
    }
    own && shaped(path.last().map_or("", String::as_str), value)
}

/// The directory beside `config.toml` holding a file for each source of
/// kinds the host declares
/// (a-hosts-sources-declare-where-its-packages-lie-and-holding-one-runs-nothing).
pub const SOURCES: &str = "sources";

/// The host's lock of kinds, beside `config.toml` (nothing-from-outside-runs-unlocked).
pub const KINDS_LOCK: &str = "flume.lock";

/// What ends the name of a source's file.
const SOURCE_FILE: &str = ".toml";

/// Every source the sources directory `dir` declares, by name: none where
/// there is no directory, and why it cannot be listed where it cannot.
/// Each file's fault is its own source's.
pub fn read_sources(dir: &Path) -> Result<BTreeMap<String, HostSource>, String> {
    let listed = |error: std::io::Error| format!("{}: {error}", dir.display());
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(error) => return Err(listed(error)),
    };
    let mut sources = BTreeMap::new();
    for entry in entries {
        let entry = entry.map_err(listed)?;
        let file_name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        let Some(name) = file_name.strip_suffix(SOURCE_FILE) else {
            continue;
        };
        if file_name.starts_with('.') || !path.is_file() {
            continue;
        }
        let read = match source_of(name, &path) {
            Ok((kinds_dir, roles)) => HostSourceRead::Read { kinds_dir, roles },
            Err(reason) => HostSourceRead::CouldNotRead { reason },
        };
        sources.insert(
            name.to_string(),
            HostSource {
                file: path.to_string_lossy().into_owned(),
                read,
            },
        );
    }
    Ok(sources)
}

/// The directory a source's file at `path` declares the source `name`'s
/// packages in, and the file it declares its roles in where it names one;
/// or every fault of the file.
fn source_of(name: &str, path: &Path) -> Result<(String, Option<String>), String> {
    let mut faults: Vec<String> = source_fault(name).into_iter().collect();
    let read = std::fs::read_to_string(path)
        .map_err(|error| format!("could not be read: {error}"))
        .and_then(|text| {
            text.parse::<Table>()
                .map_err(|error| format!("is not TOML: {}", error.message().trim()))
        });
    let table = match read {
        Ok(table) => table,
        Err(fault) => {
            faults.push(fault);
            return Err(faults.join("; "));
        }
    };
    for key in table
        .keys()
        .filter(|key| !matches!(key.as_str(), "kinds_dir" | "roles"))
    {
        faults.push(format!(
            "`{key}` is no key of a source's file, which gives `kinds_dir` and `roles`"
        ));
    }
    let mut path_of = |key: &str, what: &str| match table.get(key) {
        None => None,
        Some(Value::String(given)) => {
            let read = home(given);
            if Path::new(&read).is_absolute() {
                Some(read)
            } else {
                faults.push(format!(
                    "`{key}` is `{given}`, which is neither absolute nor under `~`"
                ));
                None
            }
        }
        Some(_) => {
            faults.push(format!("`{key}` is not a path to {what}"));
            None
        }
    };
    let kinds_dir = path_of("kinds_dir", "the directory holding the source's packages");
    let roles = path_of("roles", "the file declaring the source's roles");
    if !table.contains_key("kinds_dir") {
        faults.push("gives no `kinds_dir`, the directory holding the source's packages".into());
    }
    match kinds_dir {
        Some(kinds_dir) if faults.is_empty() => Ok((kinds_dir, roles)),
        _ => Err(faults.join("; ")),
    }
}

/// A key as TOML writes it in a table's name.
pub(crate) fn quoted(key: &str) -> String {
    if !key.is_empty()
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        key.to_string()
    } else {
        format!("{key:?}")
    }
}

/// A repository's key with a leading `~` read as `$HOME`; an address, or
/// any key with no leading `~`, as written.
pub(crate) fn home(location: &str) -> String {
    match (location.strip_prefix('~'), std::env::var("HOME")) {
        (Some(rest), Ok(home)) if rest.is_empty() || rest.starts_with('/') => {
            format!("{home}{rest}")
        }
        _ => location.to_string(),
    }
}

/// A `kinds` table of the configuration: each kind's `agents` table, by
/// the kind's name; a kind's table holding no `agents` gives nothing.
fn kinds_settings(
    kinds: &Value,
    at: &str,
    directory: &Path,
) -> Result<BTreeMap<String, KindSettings>, String> {
    let kinds = kinds
        .as_table()
        .ok_or(format!("[{at}] is not a table of kinds"))?;
    let mut settings = BTreeMap::new();
    for (kind, table) in kinds {
        let at = format!("{at}.{}", quoted(kind));
        let table = table.as_table().ok_or(format!("[{at}] is not a table"))?;
        let Some(agents) = table.get("agents") else {
            continue;
        };
        let at = format!("{at}.agents");
        let agents = agents
            .as_table()
            .ok_or(format!("[{at}] is not a table of settings"))?;
        let mut stages = BTreeMap::new();
        if let Some(named) = agents.get("stages") {
            let named = named
                .as_table()
                .ok_or(format!("[{at}.stages] is not a table of stages"))?;
            for (stage, own) in named {
                let at = format!("{at}.stages.{}", quoted(stage));
                let own = own.as_table().ok_or(format!("[{at}] is not a table"))?;
                stages.insert(stage.clone(), agent_settings(own, &at, directory)?);
            }
        }
        settings.insert(
            kind.clone(),
            KindSettings {
                every_stage: agent_settings(agents, &at, directory)?,
                stages,
            },
        );
    }
    Ok(settings)
}

/// A text word of `table`, none where it is left out, refused naming it
/// where it is no string.
fn text_of(table: &Table, name: &str, at: &str) -> Result<Option<String>, String> {
    match table.get(name) {
        None => Ok(None),
        Some(Value::String(value)) => Ok(Some(value.clone())),
        Some(_) => Err(format!("[{at}] {name} is not a string")),
    }
}

/// The host's multiplexer: `[host] multiplexer`, or `[host] terminal`,
/// the word written before it and read as it; a `[host]` giving both
/// refused naming both, and a value that is no name refused naming its
/// key.
fn host_multiplexer(host: &Table) -> Result<Option<String>, String> {
    let named =
        |key: &str| text_of(host, key, "host").map_err(|_| format!("[host] {key} is not a name"));
    match (named("multiplexer")?, named("terminal")?) {
        (Some(_), Some(_)) => Err(
            "[host] gives both terminal and multiplexer; terminal is the \
             word written before multiplexer, so give one"
                .to_string(),
        ),
        (multiplexer, terminal) => Ok(multiplexer.or(terminal)),
    }
}

/// The `view` of `table`, `terminal` or `app`, none where it is left out,
/// any other value refused naming its key and the two values.
fn view_of(table: &Table, at: &str) -> Result<Option<View>, String> {
    match table.get("view") {
        None => Ok(None),
        Some(Value::String(word)) if word == View::Terminal.name() => Ok(Some(View::Terminal)),
        Some(Value::String(word)) if word == View::App.name() => Ok(Some(View::App)),
        Some(value) => Err(format!(
            "[{at}] view is {value}, where a view is terminal or app"
        )),
    }
}

/// A bound of `table`, the host's, a stream's or an account's `agents`:
/// a whole number from 1, none where it is left out
/// (how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it).
fn bound_of(table: &Table, name: &str, at: &str) -> Result<Option<u32>, String> {
    let Some(value) = table.get(name) else {
        return Ok(None);
    };
    value
        .as_integer()
        .and_then(|bound| u32::try_from(bound).ok())
        .filter(|bound| *bound > 0)
        .map(Some)
        .ok_or(format!("[{at}] {name} is not a whole number from 1"))
}

/// Refuses a key of `table` that is none of `words`, naming it.
fn only(table: &Table, words: &[&str], at: &str, what: &str) -> Result<(), String> {
    match table.keys().find(|key| !words.contains(&key.as_str())) {
        Some(unknown) => Err(format!("[{at}] {unknown} is no word of {what}")),
        None => Ok(()),
    }
}

/// The keys of `[host]`: every one that flume reads there. A change that
/// reads another adds it here.
const HOST_KEYS: [&str; 16] = [
    "agents",
    "multiplexer",
    "terminal",
    "view",
    "terminal_app",
    "pool",
    "ends_expire",
    "max_settles",
    "readers_with_storage",
    "clones",
    "main_checkouts",
    "fetcher",
    "kinds",
    "inbox",
    "sources",
    "pin",
];

/// Refuses a key of `[host]` that flume does not know, naming it and the
/// closest that flume does, where one is close: a key passed over in silence
/// would leave the host with less than its writer asked for
/// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
fn host_keys_known(host: &Table) -> Result<(), String> {
    let known = |key: &&String| HOST_KEYS.contains(&key.as_str());
    let Some(unknown) = host.keys().find(|key| !known(key)) else {
        return Ok(());
    };
    let closest = weir_policy::closest(unknown, HOST_KEYS)
        .map(|key| format!("; the closest is {key}"))
        .unwrap_or_default();
    Err(format!("[host] {unknown} is no key of [host]{closest}"))
}

/// The key of the host's one table of selectors
/// (the-hosts-selectors-give-a-places-stream-and-label-in-one-order).
const SELECTORS: &str = "selectors";

/// The words a selector holds: its match, and the stream and the label it
/// gives.
const SELECTOR_WORDS: [&str; 3] = ["match", "stream", "label"];

/// The words a selector's match holds.
const MATCH_WORDS: [&str; 2] = ["repository", "kind"];

/// What a selector's match is, for the words of a refusal.
const A_MATCH: &str = "a selector matches a repository, a kind or both, as match = { repository = \"acme/acme\", kind = \"fix\" }";

/// The host's `selectors`: a list of tables, each a selector
/// [`selector_of`] reads, keyed by its match as read, a repository's
/// leading `~` the home; any other value refused naming `selectors`, and
/// two selectors of one match refused naming the first's
/// (the-hosts-selectors-give-a-places-stream-and-label-in-one-order).
fn selectors_of(given: &Value) -> Result<BTreeMap<SelectorMatch, Selector>, String> {
    let items = given
        .as_array()
        .filter(|items| items.iter().all(Value::is_table))
        .ok_or(format!(
            "{SELECTORS} is {given}, where the selectors are a list of tables, each a [[{SELECTORS}]] section"
        ))?;
    let mut selectors = BTreeMap::new();
    for item in items {
        let selector = selector_of(item.as_table().expect("each item is a table"))?;
        let read = SelectorMatch {
            repository: selector.written.repository.as_deref().map(home),
            kind: selector.written.kind.clone(),
        };
        if let Some(held) = selectors.get(&read) {
            let held: &Selector = held;
            let other = match held.written == selector.written {
                true => String::new(),
                false => format!(", the other written {}", selector.written),
            };
            return Err(format!(
                "the selector {}: two selectors have its match{other}",
                held.written
            ));
        }
        selectors.insert(read, selector);
    }
    Ok(selectors)
}

/// A selector's match as TOML writes an inline table, its repository and
/// kind first and any other key it holds after them, for the words of a
/// refusal.
fn match_written(given: &Table) -> String {
    let mut keys: Vec<&String> = MATCH_WORDS
        .iter()
        .filter_map(|word| given.get_key_value(*word).map(|(key, _)| key))
        .collect();
    keys.extend(
        given
            .keys()
            .filter(|key| !MATCH_WORDS.contains(&key.as_str())),
    );
    let written: Vec<String> = keys
        .into_iter()
        .map(|key| format!("{} = {}", quoted(key), given[key.as_str()]))
        .collect();
    format!("{{ {} }}", written.join(", "))
}

/// One selector's table: a `match` on `repository`, on `kind` or on both,
/// each a name, and a `stream`, a `label` or both, a stream a name and a
/// label one word of letters, digits, `-` and `_`. No match, an empty one,
/// a key of the selector's or of its match's it does not read, a value out
/// of its form, and a selector that gives neither are refused, the words
/// naming the selector by its match as TOML writes it
/// (the-hosts-selectors-give-a-places-stream-and-label-in-one-order).
fn selector_of(table: &Table) -> Result<Selector, String> {
    let given = match table.get("match") {
        None => {
            return Err(format!(
                "{SELECTORS}: a selector gives no match, where {A_MATCH}"
            ))
        }
        Some(Value::Table(given)) if given.is_empty() => {
            return Err(format!(
                "{SELECTORS}: a selector's match is {{}}, where {A_MATCH}"
            ))
        }
        Some(Value::Table(given)) => given,
        Some(other) => {
            return Err(format!(
                "{SELECTORS}: a selector's match is {other}, where {A_MATCH}"
            ))
        }
    };
    let named = match_written(given);
    if let Some(key) = given
        .keys()
        .find(|key| !MATCH_WORDS.contains(&key.as_str()))
    {
        return Err(format!(
            "the selector {named}: its match holds {key}, where {A_MATCH}"
        ));
    }
    let word = |key: &str| {
        match given.get(key) {
        None => Ok(None),
        Some(Value::String(word)) if !word.is_empty() => Ok(Some(word.clone())),
        Some(other) => Err(format!(
            "the selector {named}: its match's {key} is {other}, where a match's {key} is a {key}'s name"
        )),
    }
    };
    let written = SelectorMatch {
        repository: word("repository")?,
        kind: word("kind")?,
    };
    if let Some(key) = table
        .keys()
        .find(|key| !SELECTOR_WORDS.contains(&key.as_str()))
    {
        return Err(format!(
            "the selector {named} holds {key}, which a selector does not read: a selector holds match, stream and label"
        ));
    }
    let stream = match table.get("stream") {
        None => None,
        Some(Value::String(stream)) if !stream.is_empty() => Some(stream.clone()),
        Some(other) => {
            return Err(format!(
                "the selector {named}: its stream is {other}, where a stream is a stream's name"
            ))
        }
    };
    let label = match table.get("label") {
        None => None,
        Some(Value::String(label)) if is_label(label) => Some(label.clone()),
        Some(other) => {
            return Err(format!(
                "the selector {named}: its label is {other}, where a label is one word of letters, digits, - and _"
            ))
        }
    };
    if stream.is_none() && label.is_none() {
        return Err(format!(
            "the selector {named} gives no stream and no label, where a selector gives a stream, a label or both"
        ));
    }
    Ok(Selector {
        written,
        stream,
        label,
    })
}

/// Refuses a `stream` or a `label` in `[kinds.<kind>]`,
/// `[repos."<repository>"]` or `[repos."<repository>".kinds.<kind>]`,
/// which the host's selectors give, naming the dotted key and the selector
/// that gives it, its match and its value as TOML writes them; those
/// tables keep the agents' settings alone
/// (the-hosts-selectors-give-a-places-stream-and-label-in-one-order).
fn old_keys_refused(table: &Table) -> Result<(), String> {
    let refused = |key: String, given: &str, value: &Value, at: SelectorMatch| {
        Err(format!(
            "{key}: a place's {given} is given by the host's selectors, as [[{SELECTORS}]] match = {at} {given} = {value}"
        ))
    };
    let under = |table: &Value| table.as_table().cloned().unwrap_or_default();
    let kinds_of = |table: &Table| under(table.get("kinds").unwrap_or(&Value::Table(Table::new())));
    for (kind, own) in kinds_of(table) {
        for given in ["stream", "label"] {
            if let Some(value) = under(&own).get(given) {
                return refused(
                    format!("kinds.{}.{given}", quoted(&kind)),
                    given,
                    value,
                    SelectorMatch {
                        repository: None,
                        kind: Some(kind.clone()),
                    },
                );
            }
        }
    }
    for (repository, own) in under(table.get("repos").unwrap_or(&Value::Table(Table::new()))) {
        let own = under(&own);
        for given in ["stream", "label"] {
            if let Some(value) = own.get(given) {
                return refused(
                    format!("repos.{}.{given}", quoted(&repository)),
                    given,
                    value,
                    SelectorMatch {
                        repository: Some(repository.clone()),
                        kind: None,
                    },
                );
            }
        }
        for (kind, own) in kinds_of(&own) {
            for given in ["stream", "label"] {
                if let Some(value) = under(&own).get(given) {
                    return refused(
                        format!(
                            "repos.{}.kinds.{}.{given}",
                            quoted(&repository),
                            quoted(&kind)
                        ),
                        given,
                        value,
                        SelectorMatch {
                            repository: Some(repository.clone()),
                            kind: Some(kind.clone()),
                        },
                    );
                }
            }
        }
    }
    Ok(())
}

/// Whether `word` is a label: one word of letters, digits, `-` and `_`.
fn is_label(word: &str) -> bool {
    !word.is_empty()
        && word
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// A stream's `labels` table: each label's share, its `owed` and
/// `reserved` each a whole number of agents from 0, 0 where left out, and
/// each other key of its table kept unknown, `reserve` and `keep_free`
/// among them with no alias, which refuses the stream's starts rather than
/// the configuration (a-label-is-a-share-of-its-streams-agents-and-nothing-more).
fn shares_of(table: &Table, at: &str) -> Result<BTreeMap<String, Share>, String> {
    let Some(labels) = table.get("labels") else {
        return Ok(BTreeMap::new());
    };
    let labels = labels
        .as_table()
        .ok_or(format!("[{at}.labels] is not a table of labels"))?;
    let mut shares = BTreeMap::new();
    for (label, share) in labels {
        let at = format!("{at}.labels.{}", quoted(label));
        let share = share.as_table().ok_or(format!("[{at}] is not a table"))?;
        let count = |name: &str| match share.get(name) {
            None => Ok(0),
            Some(value) => value
                .as_integer()
                .and_then(|count| u32::try_from(count).ok())
                .ok_or(format!(
                    "[{at}] {name} is not a whole number of agents from 0"
                )),
        };
        shares.insert(
            label.clone(),
            Share {
                owed: count("owed")?,
                reserved: count("reserved")?,
                unknown: share
                    .keys()
                    .filter(|key| !matches!(key.as_str(), "owed" | "reserved"))
                    .cloned()
                    .collect(),
            },
        );
    }
    Ok(shares)
}

/// A stream's `kinds` table: the session each kind's table names, and each
/// of its stages' tables, by the kind's name and the stage's; each other
/// key of either table kept unknown, which refuses the starts that read
/// it rather than the configuration; and a `session` that is no string,
/// or a `stages` that is no table of tables, refused naming its table and
/// the key (an-agent-runs-in-its-streams-session-unless-its-settings-name-another-place).
fn kinds_sessions(table: &Table, at: &str) -> Result<BTreeMap<String, KindSessions>, String> {
    let Some(kinds) = table.get("kinds") else {
        return Ok(BTreeMap::new());
    };
    let kinds = kinds
        .as_table()
        .ok_or(format!("[{at}.kinds] is not a table of kinds"))?;
    let unknown = |table: &Table, words: &[&str]| -> Vec<String> {
        table
            .keys()
            .filter(|key| !words.contains(&key.as_str()))
            .cloned()
            .collect()
    };
    let mut sessions = BTreeMap::new();
    for (kind, own) in kinds {
        let at = format!("{at}.kinds.{}", quoted(kind));
        let own = own.as_table().ok_or(format!("[{at}] is not a table"))?;
        let mut stages = BTreeMap::new();
        if let Some(named) = own.get("stages") {
            let named = named
                .as_table()
                .ok_or(format!("[{at}.stages] is not a table of stages"))?;
            for (stage, table) in named {
                let at = format!("{at}.stages.{}", quoted(stage));
                let table = table.as_table().ok_or(format!("[{at}] is not a table"))?;
                stages.insert(
                    stage.clone(),
                    StageSession {
                        session: text_of(table, "session", &at)?,
                        unknown: unknown(table, &["session"]),
                    },
                );
            }
        }
        sessions.insert(
            kind.clone(),
            KindSessions {
                session: text_of(own, "session", &at)?,
                stages,
                unknown: unknown(own, &["session", "stages"]),
            },
        );
    }
    Ok(sessions)
}

/// The keys a stream's table is read for.
const STREAM_WORDS: &[&str] = &[
    "agents",
    "priority",
    "pool",
    "threshold",
    "session",
    "multiplexer",
    "view",
    "terminal_app",
    "title",
    "labels",
    "kinds",
];

/// The `streams` table: each stream with its bound, its priority, zero
/// where it gives none, its pool, its threshold on its pool's accounts,
/// read as a pool's (a-stream-may-hold-its-own-threshold-below-its-pools),
/// its session, the sessions it names for
/// its kinds and their stages, its multiplexer, its view, its terminal
/// app, its title and its labels' shares; a key a stream does not know
/// refused naming it (each-place-runs-in-one-stream-that-the-host-declares).
fn streams_declared(streams: &Value) -> Result<BTreeMap<String, Stream>, String> {
    let streams = streams
        .as_table()
        .ok_or("[streams] is not a table of streams".to_string())?;
    let mut declared = BTreeMap::new();
    for (name, table) in streams {
        let at = format!("streams.{}", quoted(name));
        let table = table.as_table().ok_or(format!("[{at}] is not a table"))?;
        only(table, STREAM_WORDS, &at, "a stream")?;
        let priority = match table.get("priority") {
            None => 0,
            Some(value) => value
                .as_integer()
                .ok_or(format!("[{at}] priority is not a whole number"))?,
        };
        declared.insert(
            name.clone(),
            Stream {
                agents: bound_of(table, "agents", &at)?,
                priority,
                pool: text_of(table, "pool", &at)?,
                threshold: threshold_of(table, &at)?,
                session: text_of(table, "session", &at)?,
                kinds: kinds_sessions(table, &at)?,
                labels: shares_of(table, &at)?,
                multiplexer: text_of(table, "multiplexer", &at)?,
                view: view_of(table, &at)?,
                terminal_app: text_of(table, "terminal_app", &at)?,
                title: text_of(table, "title", &at)?,
            },
        );
    }
    Ok(declared)
}

/// The `pools` table: each pool's strategy, its optional threshold and
/// its accounts in order, each with a name, a program, an `env` kept as
/// written, an optional bound and an optional `usage`, the path of the
/// host's own reading of it kept as written
/// (accounts-exist-only-in-the-hosts-pools-and-no-kind-names-one,
/// an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).
/// A pool with no accounts, two accounts of one name, an account with no
/// name or program, a value either cannot hold, or a key either does not
/// know is refused naming it.
fn pools_declared(pools: &Value) -> Result<BTreeMap<String, Pool>, String> {
    let pools = pools
        .as_table()
        .ok_or("[pools] is not a table of pools".to_string())?;
    let mut declared = BTreeMap::new();
    for (name, table) in pools {
        let at = format!("pools.{}", quoted(name));
        let table = table.as_table().ok_or(format!("[{at}] is not a table"))?;
        only(table, &["strategy", "threshold", "accounts"], &at, "a pool")?;
        let strategy = match text_of(table, "strategy", &at)?.as_deref() {
            Some("fill-first") => Strategy::FillFirst,
            Some("least-busy") => Strategy::LeastBusy,
            Some("most-left") => Strategy::MostLeft,
            Some(other) => {
                return Err(format!(
                "[{at}] strategy is {other}, where a pool's strategy is fill-first, least-busy or most-left"
            ))
            }
            None => return Err(format!("[{at}] names no strategy")),
        };
        let threshold = threshold_of(table, &at)?;
        let given = match table.get("accounts") {
            None => vec![],
            Some(Value::Array(given)) => given.clone(),
            Some(_) => return Err(format!("[{at}] accounts is not a list of accounts")),
        };
        if given.is_empty() {
            return Err(format!("[{at}] accounts names no account"));
        }
        let mut accounts: Vec<Account> = vec![];
        for (n, account) in given.iter().enumerate() {
            let at = format!("{at}.accounts[{n}]");
            let account = account.as_table().ok_or(format!("[{at}] is not a table"))?;
            only(
                account,
                &["name", "program", "env", "agents", "usage"],
                &at,
                "an account",
            )?;
            let name = text_of(account, "name", &at)?.ok_or(format!("[{at}] names no name"))?;
            if accounts.iter().any(|held| held.name == name) {
                return Err(format!(
                    "[{at}] name {name} names a second account of the pool"
                ));
            }
            accounts.push(Account {
                program: text_of(account, "program", &at)?
                    .ok_or(format!("[{at}] names no program"))?,
                env: env_of(account, &at)?,
                agents: bound_of(account, "agents", &at)?,
                usage: usage_of(account, &at)?,
                name,
            });
        }
        declared.insert(
            name.clone(),
            Pool {
                strategy,
                threshold,
                accounts,
            },
        );
    }
    Ok(declared)
}

/// A pool's `threshold`, a whole percentage from 1 to 100, none where it
/// is left out and 100 holds (an-account-past-its-threshold-takes-no-new-start),
/// and a stream's, read the same, none where it is left out and its
/// pool's alone holds (a-stream-may-hold-its-own-threshold-below-its-pools).
fn threshold_of(table: &Table, at: &str) -> Result<Option<u32>, String> {
    let Some(value) = table.get("threshold") else {
        return Ok(None);
    };
    value
        .as_integer()
        .and_then(|threshold| u32::try_from(threshold).ok())
        .filter(|threshold| (1..=100).contains(threshold))
        .map(Some)
        .ok_or(format!(
            "[{at}] threshold is not a whole percentage from 1 to 100"
        ))
}

/// An account's `usage`, the path of the host's own reading of it kept
/// as written, its `~` and `$VAR` read only when the reading is asked;
/// none where it is left out
/// (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).
fn usage_of(account: &Table, at: &str) -> Result<Option<String>, String> {
    match text_of(account, "usage", at)? {
        Some(usage) if usage.is_empty() => Err(format!("[{at}] usage is empty")),
        usage => Ok(usage),
    }
}

/// An `env` table of variables, each value kept as written.
fn env_of(table: &Table, at: &str) -> Result<BTreeMap<String, String>, String> {
    let mut env = BTreeMap::new();
    if let Some(given) = table.get("env") {
        let given = given
            .as_table()
            .ok_or(format!("[{at}] env is not a table of variables"))?;
        for (name, value) in given {
            let value = value
                .as_str()
                .ok_or(format!("[{at}] env.{name} is not a string"))?;
            env.insert(name.clone(), value.to_string());
        }
    }
    Ok(env)
}

/// The host's `[agents]`, its settings for every agent, and each of its
/// `[agents.streams.<stream>]`, every agent's in a stream `streams`
/// declares, by the stream's name; a `program`, an `env`, a `beside` or a
/// `stages` in either, or a stream no `[streams]` table declares, refused
/// naming the table and the key.
fn every_agent(
    agents: &Value,
    streams: &BTreeMap<String, Stream>,
    directory: &Path,
) -> Result<(Settings, BTreeMap<String, Settings>), String> {
    const NAMES: &[&str] = &["program", "env", "beside", "stages"];
    let agents = agents
        .as_table()
        .ok_or("[agents] is not a table of settings".to_string())?;
    refuse(agents, "agents", "for every agent", NAMES)?;
    let mut by_stream = BTreeMap::new();
    if let Some(named) = agents.get("streams") {
        let named = named
            .as_table()
            .ok_or("[agents.streams] is not a table of streams".to_string())?;
        for (stream, table) in named {
            let at = format!("agents.streams.{}", quoted(stream));
            if !streams.contains_key(stream) {
                return Err(format!(
                    "[{at}] names the stream {stream}, which no [streams] table declares"
                ));
            }
            let table = table.as_table().ok_or(format!("[{at}] is not a table"))?;
            refuse(table, &at, "for every agent in a stream", NAMES)?;
            by_stream.insert(stream.clone(), agent_settings(table, &at, directory)?);
        }
    }
    Ok((agent_settings(agents, "agents", directory)?, by_stream))
}

/// A repository's `[repos."<repository>".agents]` at `at`, the host's
/// settings for every kind in it; a `program`, an `env`, a `beside`, a
/// `stages` or a `streams` refused naming the table and the key.
fn every_kind(agents: &Value, at: &str, directory: &Path) -> Result<Settings, String> {
    let agents = agents
        .as_table()
        .ok_or(format!("[{at}] is not a table of settings"))?;
    refuse(
        agents,
        at,
        "for every kind of a repository",
        &["program", "env", "beside", "stages", "streams"],
    )?;
    agent_settings(agents, at, directory)
}

/// Refuses the first of `names` that the agents table `table` at `at`
/// holds, naming the table, the key and where its word goes instead.
fn refuse(table: &Table, at: &str, whose: &str, names: &[&str]) -> Result<(), String> {
    let Some(name) = names.iter().find(|name| table.contains_key(**name)) else {
        return Ok(());
    };
    let instead = match *name {
        "program" => "the host chooses a program by the accounts it pools",
        "env" => "an agent's environment is its account's alone",
        "beside" => "the pane an agent opens beside is the launch's to name",
        "stages" => {
            "a stage's name is its kind's, so a stage's settings go in [kinds.<kind>.agents.stages.<stage>]"
        }
        _ => "a stream's settings go in [agents.streams.<stream>]",
    };
    Err(format!(
        "[{at}] {name} is no setting of the host's {whose}: {instead}"
    ))
}

/// One agents table's `model`, `effort`, `instructions`, `mode`,
/// `keep_open`, `hibernate_after`, `drive_variables` and `programs`, each
/// as written. The
/// model and the effort are each a string, its program's own name or
/// word, or a table of programs, read by [`crate::per_program::read`],
/// which the agent's profile takes or refuses
/// (a-model-and-an-effort-are-the-programs-own-words-passed-as-written).
/// The mode is read as a declaration's is
/// (an-agents-mode-is-one-of-flumes-four-or-its-programs-own-mapped-exactly).
/// `keep_open` is read by [`keep_open_of`], `hibernate_after` by
/// [`hibernate_after_of`], `drive_variables` by [`drive_variables_of`],
/// `memories` by [`crate::names::memories`],
/// and `programs` by flume's one reader of them, a
/// file read by [`host_file`]. `skills`, `tools`, `subagents` and `plugins`,
/// which a stage and its repository name, are refused, and so is `servers`
/// anywhere but in `[agents]`. Any other key, `stages` among them, is not
/// a setting of the host's.
fn agent_settings(table: &Table, at: &str, directory: &Path) -> Result<Settings, String> {
    crate::names::none_of(table, at)?;
    if at != "agents" && table.contains_key("servers") {
        return Err(format!(
            "[{at}] servers stands in [agents] alone: it is the host's one word for every agent"
        ));
    }
    let text = |name: &str| match table.get(name) {
        None => Ok(None),
        Some(Value::String(value)) => Ok(Some(value.clone())),
        Some(_) => Err(format!("[{at}] {name} is not a string")),
    };
    let per_program = |name: &str| {
        table
            .get(name)
            .map(crate::per_program::read)
            .transpose()
            .map_err(|reason| format!("[{at}] {name}: {reason}"))
    };
    let mode = table
        .get("mode")
        .map(crate::mode::read)
        .transpose()
        .map_err(|reason| format!("[{at}] mode: {reason}"))?;
    let programs = table
        .get("programs")
        .map(|programs| crate::own::read(programs, at, &|written| host_file(directory, written)))
        .transpose()?
        .unwrap_or_default();
    Ok(Settings {
        model: per_program("model")?,
        effort: per_program("effort")?,
        instructions: text("instructions")?,
        mode,
        programs,
        keep_open: keep_open_of(table, at)?,
        hibernate_after: hibernate_after_of(table, at)?,
        drive_variables: drive_variables_of(table, at)?,
        memories: crate::names::memories(table)
            .map_err(|reason| format!("{at}.memories: {reason}"))?,
        ..Settings::default()
    })
}

/// The host's `[agents] servers`, `listed` where it gives none; any other
/// value refused naming it and the two
/// (agents-that-run-as-their-person-may-keep-that-persons-claude-setup).
fn servers_of(agents: &Table) -> Result<Servers, String> {
    let Some(value) = agents.get("servers") else {
        return Ok(Servers::default());
    };
    [Servers::Listed, Servers::Account]
        .into_iter()
        .find(|servers| value.as_str() == Some(servers.word()))
        .ok_or_else(|| {
            format!(
                "agents.servers: {value} is not whose setup an agent starts with, which is \"listed\" or \"account\""
            )
        })
}

/// The host's `[plugins]`: the folder of each plugin, an absolute path, by
/// the plugin's name.
fn plugins_of(plugins: &Value) -> Result<BTreeMap<String, String>, String> {
    let plugins = plugins
        .as_table()
        .ok_or("[plugins] is not a table of folders by plugin")?;
    let mut read = BTreeMap::new();
    for (name, folder) in plugins {
        let at = format!("plugins.{}", quoted(name));
        crate::names::plugin(name).map_err(|reason| format!("{at}: {reason}"))?;
        let folder = folder
            .as_str()
            .filter(|folder| Path::new(folder).is_absolute())
            .ok_or_else(|| format!("{at}: {folder} is not the absolute path of its folder"))?;
        read.insert(name.clone(), folder.to_string());
    }
    Ok(read)
}

/// An agents table's `drive_variables` at `at`, the names of the
/// variables of its agents' environment that flume sets to the id of
/// their place's drive, so a tool an agent runs reads that drive's
/// records while flume names no tool
/// (an-agents-settings-give-it-its-places-drive): a list of strings, kept
/// in its order, an empty one among them, none where the table gives
/// none. A value that is no list of strings, a name that is no variable's
/// name, `[A-Za-z_][A-Za-z0-9_]*`, a name given twice, and a name flume or
/// the terminal sets for every agent, one that starts `FLUME_` or one of
/// [`flume_core::TERMINALS_OWN`] and [`flume_core::TELEMETRYS_OWN`], are
/// refused naming the table, the key and the name.
pub(super) fn drive_variables_of(table: &Table, at: &str) -> Result<Option<Vec<String>>, String> {
    let key = format!("{at}.drive_variables");
    let Some(value) = table.get("drive_variables") else {
        return Ok(None);
    };
    let Value::Array(names) = value else {
        return Err(format!(
            "{key} is not a list of names: it is a list of the names of variables, as [\"TOOL_DRIVE\"]"
        ));
    };
    let mut read: Vec<String> = Vec::with_capacity(names.len());
    for name in names {
        let Value::String(name) = name else {
            return Err(format!(
                "{key}: {name} is not a name: it is a list of the names of variables, as [\"TOOL_DRIVE\"]"
            ));
        };
        if !is_variable_name(name) {
            return Err(format!(
                "{key}: `{name}` is no variable's name, which is letters, digits and `_`, and begins with no digit"
            ));
        }
        if name.starts_with("FLUME_")
            || flume_core::TERMINALS_OWN.contains(&name.as_str())
            || flume_core::TELEMETRYS_OWN.contains(&name.as_str())
        {
            return Err(format!(
                "{key}: `{name}` is a variable that flume or the terminal sets for every agent, so no drive variable takes it"
            ));
        }
        if read.contains(name) {
            return Err(format!("{key}: `{name}` is given twice"));
        }
        read.push(name.clone());
    }
    Ok(Some(read))
}

/// Whether `name` is a variable's name, `[A-Za-z_][A-Za-z0-9_]*`.
fn is_variable_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
        && chars.all(|next| next.is_ascii_alphanumeric() || next == '_')
}

/// An agents table's `keep_open` at `at`, how long its agents are kept
/// open for an answer: a string [`read_span`] takes, kept as written,
/// none where the table gives none; any other value, a table of programs
/// among them, refused naming the table and the key, since it is flume's
/// one time for every program
/// (an-agent-that-needs-an-answer-is-kept-open-for-a-time).
pub(super) fn keep_open_of(table: &Table, at: &str) -> Result<Option<String>, String> {
    time_of(table, at, "keep_open")
}

/// An agents table's `hibernate_after` at `at`, how long a conversation
/// whose kind hibernates it may idle before it is hibernated: read as
/// [`keep_open_of`] reads `keep_open`, one time for every program, kept
/// as written, none where the table gives none, and any other value
/// refused naming the table and the key
/// (a-stage-that-hibernates-ends-its-agent-and-keeps-its-session-for-a-resume).
pub(super) fn hibernate_after_of(table: &Table, at: &str) -> Result<Option<String>, String> {
    time_of(table, at, "hibernate_after")
}

/// An agents table's time `key` at `at`, flume's own and one for every
/// program: a string [`read_span`] takes, kept as written; any other
/// value refused naming the table and the key and the forms it takes.
fn time_of(table: &Table, at: &str, key: &str) -> Result<Option<String>, String> {
    match table.get(key) {
        None => Ok(None),
        Some(Value::String(written)) => read_span(written)
            .map(|_| Some(written.clone()))
            .map_err(|reason| format!("{at}.{key}: {reason}")),
        Some(Value::Table(_)) => Err(format!(
            "{at}.{key} is one time for every program, never a table of programs: \
             it is <n>, <n>s, <n>m or <n>h"
        )),
        Some(_) => Err(format!(
            "{at}.{key} is not a string: it is <n>, <n>s, <n>m or <n>h"
        )),
    }
}

/// `[host] ends_expire`, the span after which an end pending for a
/// recipient is expired: a string [`read_span`] takes, as `keep_open` is
/// written, of at least a second, since a delivery's span is; flume's own
/// week where the table gives none; `0` and any other value refused naming
/// the key (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
fn ends_expire_of(host: &Table) -> Result<Seconds, String> {
    let refused = |why: String| format!("host.ends_expire: {why}");
    match host.get("ends_expire") {
        None => Ok(ENDS_EXPIRE),
        Some(Value::String(written)) => match read_span(written).map_err(refused)? {
            0 => Err(refused(format!(
                "{written} is no span: an end expires at least a second after it was read"
            ))),
            span => Ok(span),
        },
        Some(_) => Err(refused(
            "is not a string: it is <n>, <n>s, <n>m or <n>h".into(),
        )),
    }
}

/// `[host] readers_with_storage`, each recipient that keeps its own
/// position in a store of its own: a list of non-empty names; none where
/// the table gives none; any other form refused naming the key
/// (a-reader-with-storage-of-its-own-is-named-by-the-hosts-configuration).
fn readers_with_storage_of(host: &Table) -> Result<Vec<String>, String> {
    let refused = |why: &str| format!("host.readers_with_storage: {why}");
    match host.get("readers_with_storage") {
        None => Ok(vec![]),
        Some(Value::Array(names)) => names
            .iter()
            .map(|name| match name {
                Value::String(name) if !name.trim().is_empty() => Ok(name.clone()),
                Value::String(_) => Err(refused("names a reader by no name")),
                _ => Err(refused("holds a value that is not a reader's name")),
            })
            .collect(),
        Some(_) => Err(refused(
            "is not a list: it is a list of readers' names, as [\"runner\"]",
        )),
    }
}

/// `[host] kinds`, the kinds that the host takes: a table of one list, `only`
/// or `except`, of one kind at least, each a source and a name, `flume/fix`,
/// with a version or none, read by weir's reader of a kind's name; every kind
/// where the table gives none. A name with no source is refused, since the
/// list is matched on the identity that a kind resolved to, and so is each
/// other form, naming its key.
fn kinds_taken_of(host: &Table) -> Result<KindsTaken, String> {
    const FORMS: &str =
        "it is { only = [\"flume/fix\"] } or { except = [\"flume/fix\"] }, one of the two";
    let Some(given) = host.get("kinds") else {
        return Ok(KindsTaken::Every);
    };
    let mut lists = given.as_table().into_iter().flatten();
    let (key, list) = match (lists.next(), lists.next()) {
        (Some((key, list)), None) if key == "only" || key == "except" => (key, list),
        _ => return Err(format!("host.kinds: {given} does not say it: {FORMS}")),
    };
    let refused = |why: String| format!("host.kinds.{key}: {why}");
    let list = (list.as_array().filter(|list| !list.is_empty()))
        .ok_or_else(|| refused("is not a list of one kind at least".into()))?;
    let kinds = list
        .iter()
        .map(|kind| {
            let text = kind
                .as_str()
                .ok_or_else(|| refused(format!("{kind} is not a kind's name")))?;
            named_with_source(text).map_err(refused)
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(match key.as_str() {
        "only" => KindsTaken::Only(kinds),
        _ => KindsTaken::Except(kinds),
    })
}

/// `[host] clones`, the root of the host's one clone of each repository:
/// an absolute path, or one whose leading `~` is the home, read as the
/// home; none where the table gives none; any other form refused naming
/// the key (flume-hosts-clone-is-the-hosts-one-clone-of-a-repository).
fn clones_of(host: &Table) -> Result<Option<String>, String> {
    root_of(
        host,
        "clones",
        "the folder of the host's clones, as \"~/.local/share/boomdrive/repositories\"",
    )
}

/// `[host] main_checkouts`, the root of each drive's main checkouts and
/// their workspaces, read as `[host] clones` is
/// (flume-host-keeps-a-main-checkout-of-each-repository).
fn main_checkouts_of(host: &Table) -> Result<Option<String>, String> {
    root_of(
        host,
        "main_checkouts",
        "the folder of the host's main checkouts, as \"~/Code\"",
    )
}

/// The root `[host] <key>` names, `names` saying what it names: an
/// absolute path, or one whose leading `~` is the home, read as the home;
/// none where the table gives none; any other form refused naming the key.
fn root_of(host: &Table, key: &str, names: &str) -> Result<Option<String>, String> {
    let refused = |why: &str| format!("host.{key}: {why}: it names {names}");
    match host.get(key) {
        None => Ok(None),
        Some(Value::String(root)) => {
            let homed = root == "~" || root.starts_with("~/");
            if !homed && !Path::new(root).is_absolute() {
                return Err(refused("is no absolute path and does not begin with ~"));
            }
            Ok(Some(home(root)))
        }
        Some(_) => Err(refused("is not a path")),
    }
}

/// `[host] fetcher`, the profile of the host's fetcher, as written: a
/// word, which the profiles bind; none where the table gives none; any
/// other form refused naming the key
/// (flume-reads-whether-a-host-runs-sluice-from-one-fact).
fn fetcher_of(host: &Table) -> Result<Option<String>, String> {
    match host.get("fetcher") {
        None => Ok(None),
        Some(Value::String(word)) if !word.is_empty() => Ok(Some(word.clone())),
        Some(_) => {
            Err("host.fetcher: is not a word: it names the profile of the host's fetcher".into())
        }
    }
}

/// `[host] inbox`, the profile of the host's inbox: a word that names
/// one of the inbox's profiles; none where the table gives none; any
/// other form refused naming the key and the profiles
/// (a-drive-follows-releases-by-one-choice-and-one-yes).
fn inbox_of(host: &Table) -> Result<Option<String>, String> {
    match host.get("inbox") {
        None => Ok(None),
        Some(Value::String(word)) if !word.is_empty() => {
            crate::profiles::inbox_profile(word).map(|profile| Some(profile.to_string()))
        }
        Some(_) => Err(format!(
            "host.inbox: is not a word: it names the profile of the host's inbox, {}",
            crate::profiles::inbox_profiles().join(" or ")
        )),
    }
}

/// `[host] sources`, the drives whose sources this host runs: a list of
/// drives' ids, each a non-empty string; none where the table gives none;
/// any other form refused naming the key
/// (a-drive-follows-releases-by-one-choice-and-one-yes).
fn source_drives_of(host: &Table) -> Result<Vec<String>, String> {
    let refused = |why: &str| format!("host.sources: {why}");
    match host.get("sources") {
        None => Ok(vec![]),
        Some(Value::Array(drives)) => drives
            .iter()
            .map(|drive| match drive {
                Value::String(drive) if !drive.trim().is_empty() => Ok(drive.clone()),
                Value::String(_) => Err(refused("names a drive by no id")),
                _ => Err(refused("holds a value that is not a drive's id")),
            })
            .collect(),
        Some(_) => Err(refused(
            "is not a list: it is a list of the ids of the drives whose sources this host runs, as [\"drv-a\"]",
        )),
    }
}

/// The keys `[telemetry]` reads.
const TELEMETRY_KEYS: [&str; 7] = [
    "send",
    "collector",
    "service",
    "traces",
    "metrics",
    "logs",
    "attributes",
];

/// `[telemetry]`, the managed layer's alone, as its keys read: `send`,
/// `traces`, `metrics` and `logs` each a boolean; `collector` an address
/// [`collector_of`] takes, which a table that sends names; `service` a
/// non-empty string; `[telemetry.attributes]` each a string not shaped as
/// a credential. Any other key, and any value its key does not take, is
/// refused naming the key and never a value
/// (flumes-telemetry-goes-only-where-the-hosts-managed-layer-says).
fn telemetry_of(value: &Value) -> Result<TelemetryTable, String> {
    let table = value
        .as_table()
        .ok_or("[telemetry] is not a table".to_string())?;
    if let Some(unknown) = table
        .keys()
        .find(|key| !TELEMETRY_KEYS.contains(&key.as_str()))
    {
        return Err(format!(
            "telemetry.{} is no key of [telemetry]: it reads {} (C.7)",
            quoted(unknown),
            TELEMETRY_KEYS.join(", ")
        ));
    }
    let flag = |key: &str, unset: bool| match table.get(key) {
        None => Ok(unset),
        Some(Value::Boolean(flag)) => Ok(*flag),
        Some(_) => Err(format!("[telemetry] {key} is not true or false")),
    };
    let mut read = TelemetryTable {
        send: flag("send", false)?,
        traces: flag("traces", true)?,
        metrics: flag("metrics", true)?,
        logs: flag("logs", true)?,
        ..TelemetryTable::default()
    };
    read.collector = match table.get("collector") {
        None => None,
        Some(Value::String(written)) => Some(collector_of(written)?),
        Some(_) => return Err("[telemetry] collector is not a string".into()),
    };
    if read.send && read.collector.is_none() {
        return Err(
            "[telemetry] collector is not named, where send = true sends to it (216, C.7)".into(),
        );
    }
    match table.get("service") {
        None => {}
        Some(Value::String(service)) if !service.trim().is_empty() => {
            read.service = service.clone();
        }
        Some(_) => return Err("[telemetry] service is not a name".into()),
    }
    if let Some(attributes) = table.get("attributes") {
        let attributes = attributes
            .as_table()
            .ok_or("[telemetry] attributes is not a table".to_string())?;
        for (name, value) in attributes {
            let key = format!("telemetry.attributes.{}", quoted(name));
            let Value::String(text) = value else {
                return Err(format!("{key} is not a string"));
            };
            if flume_core::shaped_as_credential(name, text) {
                return Err(format!(
                    "{key} is shaped as a credential, which flume sends nowhere (core.50, core.56)"
                ));
            }
            read.attributes.insert(name.clone(), text.clone());
        }
    }
    Ok(read)
}

/// The keys `[set]` reads.
const SET_KEYS: [&str; 2] = ["version", "tools"];

/// The most tools other than `flume` that `[set.tools]` names: version 5
/// of flume host's socket carries at most 64 tools, flume's own among
/// them.
const SET_TOOLS: usize = 63;

/// A version's form, as version 5 of flume host's socket reads it.
const VERSION_FORM: &str =
    "it is 1 to 64 characters, a digit first, then letters, digits, `.`, `+`, `_` and `-`";

/// Whether `text` is a version of version 5's form: 1 to 64 characters, a
/// digit first, then letters, digits, `.`, `+`, `_` and `-`.
fn is_version(text: &str) -> bool {
    let mut chars = text.chars();
    matches!(chars.next(), Some(first) if first.is_ascii_digit())
        && text.len() <= 64
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '+' | '_' | '-'))
}

/// Whether `name` is a tool's name of version 5's form: 1 to 64 lowercase
/// letters, digits and `-`, a letter or a digit first.
fn is_tool_name(name: &str) -> bool {
    let lower = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
    let mut chars = name.chars();
    matches!(chars.next(), Some(first) if lower(first))
        && name.len() <= 64
        && chars.all(|c| lower(c) || c == '-')
}

/// `[set]`, the managed layer's alone, as its keys read: `version`, which
/// it requires, a version; `[set.tools]`, each tool by its name with its
/// version, at most [`SET_TOOLS`] other than `flume`, none where it gives
/// none. Each version and each name takes version 5's form. Any other key,
/// and any value its key does not take, is refused naming the key
/// (flume-reads-the-sets-versions-from-its-managed-layers-set-table).
fn set_of(value: &Value) -> Result<SetVersions, String> {
    let table = value.as_table().ok_or("[set] is not a table".to_string())?;
    if let Some(unknown) = table.keys().find(|key| !SET_KEYS.contains(&key.as_str())) {
        return Err(format!(
            "set.{} is no key of [set]: it reads {} (C.7)",
            quoted(unknown),
            SET_KEYS.join(", ")
        ));
    }
    let version = match table.get("version") {
        None => {
            return Err(
                "[set] version is not given: it is the version of the set of tools the host runs together with flume (C.7)"
                    .into(),
            )
        }
        Some(Value::String(version)) if is_version(version) => version.clone(),
        Some(_) => return Err(format!("set.version is not a version: {VERSION_FORM} (C.7)")),
    };
    let mut tools = BTreeMap::new();
    if let Some(given) = table.get("tools") {
        let given = given.as_table().ok_or(
            "[set] tools is not a table of each tool by its name with its version".to_string(),
        )?;
        for (name, version) in given {
            let key = format!("set.tools.{}", quoted(name));
            if !is_tool_name(name) {
                return Err(format!(
                    "{key} is not a tool's name: it is 1 to 64 lowercase letters, digits and `-`, a letter or a digit first (C.7)"
                ));
            }
            let Value::String(version) = version.clone() else {
                return Err(format!("{key} is not a version: {VERSION_FORM} (C.7)"));
            };
            if !is_version(&version) {
                return Err(format!("{key} is not a version: {VERSION_FORM} (C.7)"));
            }
            tools.insert(name.clone(), version);
        }
        let others = tools.keys().filter(|name| *name != "flume").count();
        if others > SET_TOOLS {
            return Err(format!(
                "[set.tools] names {others} tools other than flume, where it names at most {SET_TOOLS} (C.7)"
            ));
        }
    }
    Ok(SetVersions { version, tools })
}

/// The collector `[telemetry]` names, as written: `http://`, a host of
/// the loopback (`localhost`, an address of `127.0.0.0/8` or `[::1]`),
/// `:` and a port, and at most a path, its final `/` taken off; else
/// refused naming `[telemetry] collector` and what it lacks, and never
/// its value (flumes-telemetry-goes-only-where-the-hosts-managed-layer-says).
fn collector_of(written: &str) -> Result<String, String> {
    let lacks = |what: &str| {
        format!(
            "[telemetry] collector is not {what}: it is http://, a host of the loopback, a port and at most a path (C.7)"
        )
    };
    let rest = written
        .strip_prefix("http://")
        .ok_or_else(|| lacks("plain HTTP"))?;
    let (authority, path) = match rest.find('/') {
        Some(at) => rest.split_at(at),
        None => (rest, ""),
    };
    let (host, port) = match authority.strip_prefix('[') {
        Some(bracketed) => {
            let (address, after) = bracketed
                .split_once(']')
                .ok_or_else(|| lacks("on the host's loopback"))?;
            let host_is = address == "::1";
            match after.strip_prefix(':') {
                Some(port) => (host_is.then_some(()), Some(port)),
                None if after.is_empty() => (host_is.then_some(()), None),
                None => (None, None),
            }
        }
        None => {
            let (host, port) = match authority.rsplit_once(':') {
                Some((host, port)) => (host, Some(port)),
                None => (authority, None),
            };
            let loopback = host.eq_ignore_ascii_case("localhost") || {
                let octets: Vec<&str> = host.split('.').collect();
                octets.len() == 4
                    && octets[0] == "127"
                    && octets.iter().all(|octet| {
                        !octet.is_empty()
                            && octet.len() <= 3
                            && octet.bytes().all(|digit| digit.is_ascii_digit())
                            && octet.parse::<u16>().is_ok_and(|n| n <= 255)
                    })
            };
            (loopback.then_some(()), port)
        }
    };
    host.ok_or_else(|| lacks("on the host's loopback"))?;
    let port = port.ok_or_else(|| lacks("given a port"))?;
    if port.is_empty()
        || port.len() > 5
        || !port.bytes().all(|digit| digit.is_ascii_digit())
        || !port.parse::<u32>().is_ok_and(|n| (1..=65535).contains(&n))
    {
        return Err(lacks("given a port"));
    }
    if path
        .chars()
        .any(|c| c.is_whitespace() || c.is_control() || matches!(c, '?' | '#' | '@' | '\\'))
    {
        return Err(lacks("given at most a path"));
    }
    Ok(written.strip_suffix('/').unwrap_or(written).to_string())
}

/// A settings file a host's agents table names at `written`, read on the
/// host now: absolute, beginning `~/` read against the home as a
/// repository's key is, or relative to `directory`, the configuration's,
/// read where it leads when it is a link, and with no `$VAR` read
/// (a-programs-own-settings-are-given-under-its-name-and-taken-whole-for-each-key).
/// Its path read and its text, or why it cannot be read,
/// naming it.
fn host_file(directory: &Path, written: &str) -> Result<(String, String), String> {
    let path = directory.join(home(written));
    let read = path.display().to_string();
    std::fs::read_to_string(&path)
        .map(|text| (read.clone(), text))
        .map_err(|error| format!("{read} could not be read: {error}"))
}

/// The directory a configuration file lies in, where its settings files
/// are read relative to.
fn directory_of(file: &Path) -> PathBuf {
    file.parent().map(Path::to_path_buf).unwrap_or_default()
}

/// The host's configuration directory, `$XDG_CONFIG_HOME/flume`; none
/// where neither it nor `$HOME` is set, so a relative file is read
/// against the working directory.
fn host_directory() -> PathBuf {
    config_file()
        .map(|file| directory_of(&file))
        .unwrap_or_default()
}

/// An XDG directory: the variable `name` where it names an absolute
/// path, otherwise `$HOME/<under>`.
fn xdg(name: &str, under: &str) -> Result<PathBuf, String> {
    if let Some(dir) = std::env::var_os(name)
        .map(PathBuf::from)
        .filter(|dir| dir.is_absolute())
    {
        return Ok(dir);
    }
    std::env::var_os("HOME")
        .map(|home| PathBuf::from(home).join(under))
        .ok_or_else(|| format!("neither ${name} nor $HOME is set"))
}

/// flume's state on the host, `$XDG_STATE_HOME/flume`.
pub fn flume_state() -> Result<PathBuf, String> {
    xdg("XDG_STATE_HOME", ".local/state").map(|dir| dir.join("flume"))
}

/// flume's cache on the host, `$XDG_CACHE_HOME/flume`: what flume keeps
/// between commands and could make again, so that removing it loses
/// nothing.
pub fn flume_cache() -> Result<PathBuf, String> {
    xdg("XDG_CACHE_HOME", ".cache").map(|dir| dir.join("flume"))
}

/// flume's own data on the host, `$XDG_DATA_HOME/flume`.
pub fn flume_data() -> Result<PathBuf, String> {
    xdg("XDG_DATA_HOME", ".local/share").map(|dir| dir.join("flume"))
}

/// The host's configuration file, `$XDG_CONFIG_HOME/flume/config.toml`.
pub fn config_file() -> Result<PathBuf, String> {
    xdg("XDG_CONFIG_HOME", ".config").map(|dir| dir.join("flume").join("config.toml"))
}

/// The host's local layer, `$XDG_CONFIG_HOME/flume/config.local.toml`.
pub fn local_config_file() -> Result<PathBuf, String> {
    config_file().map(|file| file.with_file_name("config.local.toml"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use flume_seams::{Mode, ModeSetting};

    /// A repository named by its folder alone.
    fn folder(repository: &str) -> RepositoryName {
        RepositoryName::of_folder(repository)
    }

    #[test]
    fn a_bound_and_a_terminal_stated() {
        let config = HostConfig::parse("[host]\nagents = 2\nterminal = \"pane\"\n").unwrap();
        assert_eq!(config.agents, Some(2));
        assert_eq!(config.terminal.as_deref(), Some("pane"));
    }

    #[test]
    fn a_word_left_out_is_none() {
        assert_eq!(HostConfig::parse("").unwrap(), HostConfig::default());
        assert_eq!(
            HostConfig::parse("[host]\nagents = 3\n").unwrap(),
            HostConfig {
                agents: Some(3),
                ..HostConfig::default()
            }
        );
    }

    #[test]
    fn settings_for_a_kind_and_for_a_repositorys_kind() {
        let config = HostConfig::parse(
            "[kinds.change.agents]\nmodel = \"opus\"\ninstructions = \"be brief\"\n\
             [repos.\"/r\".kinds.change.agents.stages.verify]\nmodel = \"sonnet\"\n",
        )
        .unwrap();
        let kind = &config.kinds["change"];
        assert_eq!(
            kind.every_stage
                .model
                .as_ref()
                .and_then(flume_seams::PerProgram::one),
            Some("opus")
        );
        assert_eq!(kind.every_stage.instructions.as_deref(), Some("be brief"));
        let repository = &config.repos["/r"]["change"];
        assert_eq!(repository.every_stage, Settings::default());
        assert_eq!(
            repository.stages["verify"]
                .model
                .as_ref()
                .and_then(flume_seams::PerProgram::one),
            Some("sonnet")
        );
    }

    #[test]
    fn a_mode_for_a_kind_and_a_table_for_a_repositorys_stage() {
        // A mode of flume's four at the host-kind layer, and a table of
        // programs for one stage at the host-repository layer
        // (an-agents-mode-is-one-of-flumes-four-or-its-programs-own-mapped-exactly).
        let config = HostConfig::parse(
            "[kinds.fix.agents]\nmode = \"edits\"\n\
             [repos.\"/r\".kinds.fix.agents.stages.code]\nmode = { agent = \"careful\" }\n",
        )
        .unwrap();
        assert_eq!(
            config.kinds["fix"].every_stage.mode,
            Some(ModeSetting::Flume(Mode::Edits))
        );
        let repository = &config.repos["/r"]["fix"];
        assert_eq!(repository.every_stage, Settings::default());
        assert_eq!(
            repository.stages["code"].mode,
            Some(ModeSetting::Programs(BTreeMap::from([(
                "agent".to_string(),
                "careful".to_string()
            )])))
        );
    }

    #[test]
    fn a_mode_that_is_neither_is_refused_naming_the_table_and_mode() {
        // A program's own value given bare, a number and a table whose
        // entry is no string.
        for mode in ["\"careful\"", "3", "{ agent = 3 }"] {
            let text = format!("[kinds.fix.agents]\nmode = {mode}\n");
            let refused = HostConfig::parse(&text).unwrap_err();
            assert!(
                refused.contains("kinds.fix.agents") && refused.contains("mode"),
                "{text}: {refused}"
            );
        }
        let refused = HostConfig::parse("[repos.\"/r\".kinds.fix.agents.stages.code]\nmode = {}\n")
            .unwrap_err();
        assert!(
            refused.contains("kinds.fix.agents.stages.code") && refused.contains("mode"),
            "{refused}"
        );
    }

    #[test]
    fn an_effort_for_a_kind_and_one_for_a_repositorys_stage() {
        // An effort for a kind at the host-kind layer, and a table of
        // programs for a repository's stage at the host-repository layer,
        // each its program's own word kept as written
        // (a-model-and-an-effort-are-the-programs-own-words-passed-as-written).
        let config = HostConfig::parse(
            "[kinds.fix.agents]\neffort = \"high\"\n\
             [repos.\"/r\".kinds.fix.agents.stages.code]\neffort = { agent = \"xhigh\" }\n",
        )
        .unwrap();
        let xhigh = Some(flume_seams::PerProgram::Programs(BTreeMap::from([(
            "agent".to_string(),
            "xhigh".to_string(),
        )])));
        assert_eq!(
            config.kinds["fix"]
                .every_stage
                .effort
                .as_ref()
                .and_then(flume_seams::PerProgram::one),
            Some("high")
        );
        let repository = &config.repos["/r"]["fix"];
        assert_eq!(repository.every_stage, Settings::default());
        assert_eq!(repository.stages["code"].effort, xhigh);
        let scratch = Scratch::new("effort-layers");
        let host = super::super::RealHost::new(scratch.0.join("state"), config, None);
        let settings = flume_seams::Host::settings(&host, &folder("/r"), "fix", "default");
        assert_eq!(
            settings
                .kind
                .every_stage
                .effort
                .as_ref()
                .and_then(flume_seams::PerProgram::one),
            Some("high"),
            "the host-kind layer"
        );
        assert_eq!(
            settings.repository.for_stage("code").effort,
            xhigh,
            "the host-repository layer"
        );
    }

    /// The store-profile spec's "A model for a kind and a table for a
    /// repository's stage" and "A model that is neither".
    #[test]
    fn the_hosts_tables_give_a_model_or_a_table_of_programs() {
        let config = HostConfig::parse(
            "[kinds.fix.agents]\nmodel = \"sonnet\"\n\
             [repos.\"/r\".kinds.fix.agents.stages.code]\n\
             model = { agent = \"opus\", other = \"gpt-5.5\" }\n",
        )
        .unwrap();
        let table = Some(flume_seams::PerProgram::Programs(BTreeMap::from([
            ("agent".to_string(), "opus".to_string()),
            ("other".to_string(), "gpt-5.5".to_string()),
        ])));
        let scratch = Scratch::new("model-layers");
        let host = super::super::RealHost::new(scratch.0.join("state"), config, None);
        let settings = flume_seams::Host::settings(&host, &folder("/r"), "fix", "default");
        assert_eq!(
            settings.kind.every_stage.model,
            Some("sonnet".into()),
            "the host-kind layer"
        );
        assert_eq!(
            settings.repository.for_stage("code").model,
            table,
            "the host-repository layer"
        );
        for text in [
            "[kinds.fix.agents]\nmodel = 4\n",
            "[kinds.fix.agents]\nmodel = {}\n",
            "[kinds.fix.agents]\nmodel = { agent = 4 }\n",
        ] {
            let refused = HostConfig::parse(text).unwrap_err();
            assert!(
                refused.contains("kinds.fix.agents") && refused.contains("model"),
                "{text}: {refused}"
            );
        }
    }

    #[test]
    fn an_effort_that_is_no_word_is_refused_naming_the_table_and_effort() {
        // A number, a table naming no program and a table whose entry is
        // no string, in a kind's table and every other.
        for text in [
            "[kinds.fix.agents]\neffort = 3\n",
            "[kinds.fix.agents]\neffort = {}\n",
            "[kinds.fix.agents]\neffort = { agent = 3 }\n",
        ] {
            let refused = HostConfig::parse(text).unwrap_err();
            assert!(
                refused.contains("kinds.fix.agents") && refused.contains("effort"),
                "{text}: {refused}"
            );
        }
        for (text, table) in [
            ("[agents]\neffort = 3\n", "[agents]"),
            (
                "[streams.work]\n[agents.streams.work]\neffort = 3\n",
                "[agents.streams.work]",
            ),
            ("[repos.\"/r\".agents]\neffort = 3\n", "agents]"),
        ] {
            let refused = HostConfig::parse(text).unwrap_err();
            assert!(
                refused.contains(table) && refused.contains("effort"),
                "{text}: {refused}"
            );
        }
    }

    #[test]
    fn a_setting_that_is_no_string_is_refused() {
        let refused = HostConfig::parse("[kinds.change.agents]\nmodel = 4\n").unwrap_err();
        assert!(
            refused.contains("kinds.change.agents") && refused.contains("model"),
            "{refused}"
        );
    }

    #[test]
    fn an_ends_expire_stated() {
        // A span stated in the managed layer, read with its layer.
        let config = HostConfig::layers("[host]\nends_expire = \"48h\"\n", None).unwrap();
        assert_eq!(config.ends_expire, 48 * 60 * 60);
        assert_eq!(
            value_at(&config, "host.ends_expire"),
            Some(("\"48h\"".into(), ConfigLayer::Managed))
        );
    }

    #[test]
    fn no_ends_expire_stated() {
        // No span stated: flume's own week.
        let config = HostConfig::layers("[host]\nagents = 3\n", None).unwrap();
        assert_eq!(config.ends_expire, 604_800);
        assert_eq!(HostConfig::default().ends_expire, ENDS_EXPIRE);
        assert_eq!(value_at(&config, "host.ends_expire"), None);
    }

    #[test]
    fn an_ends_expire_refused() {
        // `0`, a form no time takes and a number not written as a string
        // each refuse the configuration naming `host.ends_expire`.
        for written in ["\"0\"", "\"2d\"", "48"] {
            let refused =
                HostConfig::parse(&format!("[host]\nends_expire = {written}\n")).unwrap_err();
            assert!(refused.contains("host.ends_expire"), "{written}: {refused}");
        }
    }

    #[test]
    fn an_ends_expire_in_the_local_layer() {
        // A span in the local layer: the local layer is not taken, status
        // naming the key, and the span reads a week
        // (the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it).
        let config = HostConfig::layers(
            "[host]\nagents = 3\n",
            Some("[host]\nends_expire = \"1h\"\n"),
        )
        .unwrap();
        assert_eq!(
            config.configuration.local,
            LocalLayer::NotTaken {
                keys: vec!["host.ends_expire".into()],
                fault: None,
            }
        );
        assert_eq!(config.ends_expire, ENDS_EXPIRE);
    }

    #[test]
    fn the_settles_at_once_stated_or_not() {
        // The managed layer's count read with its layer, and flume's own
        // eight where neither layer gives one
        // (workers-within-their-tools-limit).
        let config = HostConfig::layers("[host]\nmax_settles = 3\n", None).unwrap();
        assert_eq!(config.max_settles, 3);
        assert_eq!(
            value_at(&config, "host.max_settles"),
            Some(("3".into(), ConfigLayer::Managed))
        );
        let config = HostConfig::layers("[host]\nagents = 3\n", None).unwrap();
        assert_eq!(config.max_settles, flume_seams::MAX_SETTLES);
        assert_eq!(HostConfig::default().max_settles, 8);
    }

    #[test]
    fn the_settles_at_once_refused() {
        // `0`, a negative count and a count written as a string each refuse
        // the configuration naming `max_settles`.
        for written in ["0", "-2", "\"4\""] {
            let refused =
                HostConfig::parse(&format!("[host]\nmax_settles = {written}\n")).unwrap_err();
            assert!(refused.contains("max_settles"), "{written}: {refused}");
        }
    }

    #[test]
    fn the_settles_at_once_in_the_local_layer() {
        // A count in the local layer: the local layer is not taken, status
        // naming the key, and the count reads flume's own
        // (the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it).
        let config =
            HostConfig::layers("[host]\nagents = 3\n", Some("[host]\nmax_settles = 2\n")).unwrap();
        assert_eq!(
            config.configuration.local,
            LocalLayer::NotTaken {
                keys: vec!["host.max_settles".into()],
                fault: None,
            }
        );
        assert_eq!(config.max_settles, flume_seams::MAX_SETTLES);
    }

    #[test]
    fn readers_with_storage_stated() {
        // The managed layer's list read, and status giving it from the
        // managed layer
        // (a-reader-with-storage-of-its-own-is-named-by-the-hosts-configuration).
        let config =
            HostConfig::layers("[host]\nreaders_with_storage = [\"runner\"]\n", None).unwrap();
        assert_eq!(config.readers_with_storage, vec!["runner".to_string()]);
        assert_eq!(
            value_at(&config, "host.readers_with_storage"),
            Some(("[\"runner\"]".into(), ConfigLayer::Managed))
        );
    }

    #[test]
    fn readers_with_storage_not_stated() {
        // No readers stated: no reader with storage of its own.
        let config = HostConfig::layers("[host]\nagents = 3\n", None).unwrap();
        assert!(config.readers_with_storage.is_empty());
        assert!(HostConfig::default().readers_with_storage.is_empty());
        assert_eq!(value_at(&config, "host.readers_with_storage"), None);
    }

    #[test]
    fn readers_with_storage_refused() {
        // A name not in a list, a name that is empty and a number in a
        // list each refuse the configuration naming
        // `host.readers_with_storage`.
        for written in ["\"runner\"", "[\"\"]", "[3]"] {
            let refused = HostConfig::parse(&format!("[host]\nreaders_with_storage = {written}\n"))
                .unwrap_err();
            assert!(
                refused.contains("host.readers_with_storage"),
                "{written}: {refused}"
            );
        }
    }

    #[test]
    fn readers_with_storage_in_the_local_layer() {
        // Readers in the local layer: the local layer is not taken, status
        // naming the key, and the host names no reader with storage of its
        // own (the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it).
        let config = HostConfig::layers(
            "[host]\nagents = 3\n",
            Some("[host]\nreaders_with_storage = [\"runner\"]\n"),
        )
        .unwrap();
        assert_eq!(
            config.configuration.local,
            LocalLayer::NotTaken {
                keys: vec!["host.readers_with_storage".into()],
                fault: None,
            }
        );
        assert!(config.readers_with_storage.is_empty());
    }

    /// host-configuration's scenarios of the managed layer's inbox: the
    /// profile named, "No inbox named", "An inbox refused" and "An inbox
    /// in the local layer" (C.7;
    /// a-drive-follows-releases-by-one-choice-and-one-yes).
    #[test]
    fn the_hosts_inbox_is_the_managed_layers() {
        let profile = crate::profiles::inbox_profiles()[0];
        let config = HostConfig::layers(&format!("[host]\ninbox = \"{profile}\"\n"), None).unwrap();
        assert_eq!(config.inbox.as_deref(), Some(profile));
        assert_eq!(
            value_at(&config, "host.inbox"),
            Some((format!("\"{profile}\""), ConfigLayer::Managed)),
            "status gives host.inbox from the managed layer"
        );

        let none = HostConfig::layers("[host]\nagents = 3\n", None).unwrap();
        assert_eq!(none.inbox, None);
        assert_eq!(HostConfig::default().inbox, None);

        let refused = HostConfig::layers("[host]\ninbox = \"mailbox\"\n", None).unwrap_err();
        for word in ["host.inbox", "mailbox", profile] {
            assert!(refused.contains(word), "{word} in: {refused}");
        }
        let refused = HostConfig::layers("[host]\ninbox = 3\n", None).unwrap_err();
        assert!(refused.contains("host.inbox"), "{refused}");

        let local = HostConfig::layers(
            "[host]\nagents = 3\n",
            Some(&format!("[host]\ninbox = \"{profile}\"\n")),
        )
        .unwrap();
        assert_eq!(
            local.configuration.local,
            LocalLayer::NotTaken {
                keys: vec!["host.inbox".into()],
                fault: None,
            }
        );
        assert_eq!(local.inbox, None);
    }

    /// host-configuration's "Two drives named", "Sources refused" and
    /// "Sources in the local layer" (C.7;
    /// a-drive-follows-releases-by-one-choice-and-one-yes).
    #[test]
    fn the_drives_whose_sources_the_host_runs_are_the_managed_layers() {
        let profile = crate::profiles::inbox_profiles()[0];
        let config = HostConfig::layers(
            &format!("[host]\ninbox = \"{profile}\"\nsources = [\"drv-a\", \"drv-b\"]\n"),
            None,
        )
        .unwrap();
        assert_eq!(config.source_drives, ["drv-a", "drv-b"]);
        assert_eq!(
            value_at(&config, "host.sources"),
            Some(("[\"drv-a\", \"drv-b\"]".into(), ConfigLayer::Managed)),
            "status gives host.sources from the managed layer"
        );
        let none = HostConfig::layers("[host]\nagents = 3\n", None).unwrap();
        assert!(none.source_drives.is_empty());

        for written in ["\"drv-a\"", "[\"\"]", "[3]"] {
            let refused = HostConfig::layers(
                &format!("[host]\ninbox = \"{profile}\"\nsources = {written}\n"),
                None,
            )
            .unwrap_err();
            assert!(refused.contains("host.sources"), "{written}: {refused}");
        }
        let refused = HostConfig::layers("[host]\nsources = [\"drv-a\"]\n", None).unwrap_err();
        assert!(refused.contains("host.inbox"), "{refused}");
        let empty = HostConfig::layers("[host]\nsources = []\n", None).unwrap();
        assert!(
            empty.source_drives.is_empty(),
            "an empty list names no drive"
        );

        let local = HostConfig::layers(
            &format!("[host]\ninbox = \"{profile}\"\n"),
            Some("[host]\nsources = [\"drv-a\"]\n"),
        )
        .unwrap();
        assert_eq!(
            local.configuration.local,
            LocalLayer::NotTaken {
                keys: vec!["host.sources".into()],
                fault: None,
            }
        );
        assert!(local.source_drives.is_empty());
        assert_eq!(local.inbox.as_deref(), Some(profile));
    }

    /// host-configuration's "The managed layer names the root of the
    /// host's clones": a root named under the home, from the managed
    /// layer; none named; a root refused; and a root in the local layer
    /// not taken (C.7; flume-hosts-clone-is-the-hosts-one-clone-of-a-repository).
    #[test]
    fn the_hosts_clone_root_is_the_managed_layers() {
        let home = std::env::var("HOME").expect("a home");
        let written = "~/.local/share/boomdrive/repositories";
        let config =
            HostConfig::layers(&format!("[host]\nclones = \"{written}\"\n"), None).unwrap();
        assert_eq!(
            config.clones,
            Some(format!("{home}/.local/share/boomdrive/repositories"))
        );
        assert_eq!(
            value_at(&config, "host.clones"),
            Some((format!("\"{written}\""), ConfigLayer::Managed))
        );
        let absolute = HostConfig::parse("[host]\nclones = \"/srv/repositories\"\n").unwrap();
        assert_eq!(absolute.clones.as_deref(), Some("/srv/repositories"));

        // No root named: none, and no value in status.
        let none = HostConfig::layers("[host]\nagents = 3\n", None).unwrap();
        assert_eq!(none.clones, None);
        assert_eq!(HostConfig::default().clones, None);
        assert_eq!(value_at(&none, "host.clones"), None);

        // A relative path, a home of another user and a number each refuse
        // the configuration naming `host.clones`.
        for written in ["\"repositories\"", "\"~other/repositories\"", "3"] {
            let refused = HostConfig::parse(&format!("[host]\nclones = {written}\n")).unwrap_err();
            assert!(refused.contains("host.clones"), "{written}: {refused}");
        }

        // A root in the local layer over a managed layer that gives none:
        // the local layer is not taken, status naming the key, and the host
        // names no root.
        let local = HostConfig::layers(
            "[host]\nagents = 3\n",
            Some("[host]\nclones = \"/elsewhere\"\n"),
        )
        .unwrap();
        assert_eq!(
            local.configuration.local,
            LocalLayer::NotTaken {
                keys: vec!["host.clones".into()],
                fault: None,
            }
        );
        assert_eq!(local.clones, None);
    }

    /// host-configuration's "The managed layer names the root of the
    /// host's main checkouts": a root named under the home, from the
    /// managed layer; none named; a root refused; and a root in the local
    /// layer not taken (C.7; flume-host-keeps-a-main-checkout-of-each-repository).
    #[test]
    fn the_hosts_main_checkouts_root_is_the_managed_layers() {
        let home = std::env::var("HOME").expect("a home");
        let config = HostConfig::layers("[host]\nmain_checkouts = \"~/Code\"\n", None).unwrap();
        assert_eq!(config.main_checkouts, Some(format!("{home}/Code")));
        assert_eq!(
            value_at(&config, "host.main_checkouts"),
            Some(("\"~/Code\"".to_string(), ConfigLayer::Managed))
        );

        // No root named: none, and no value in status.
        let none = HostConfig::layers("[host]\nagents = 3\n", None).unwrap();
        assert_eq!(none.main_checkouts, None);
        assert_eq!(HostConfig::default().main_checkouts, None);
        assert_eq!(value_at(&none, "host.main_checkouts"), None);

        // A relative path, a home of another user and a number each refuse
        // the configuration naming `host.main_checkouts`.
        for written in ["\"Code\"", "\"~other/Code\"", "3"] {
            let refused =
                HostConfig::parse(&format!("[host]\nmain_checkouts = {written}\n")).unwrap_err();
            assert!(
                refused.contains("host.main_checkouts"),
                "{written}: {refused}"
            );
        }

        // A root in the local layer over a managed layer that gives none:
        // the local layer is not taken, status naming the key, and the host
        // names no root.
        let local = HostConfig::layers(
            "[host]\nagents = 3\n",
            Some("[host]\nmain_checkouts = \"/elsewhere\"\n"),
        )
        .unwrap();
        assert_eq!(
            local.configuration.local,
            LocalLayer::NotTaken {
                keys: vec!["host.main_checkouts".into()],
                fault: None,
            }
        );
        assert_eq!(local.main_checkouts, None);
    }

    /// host-configuration's "The managed layer says which kinds the host
    /// takes": each of the two forms, over kinds it names and one that no
    /// list names, as a kind added tomorrow is; and no key.
    #[test]
    fn the_kinds_the_host_takes_are_the_managed_layers() {
        let config =
            HostConfig::layers("[host]\nkinds = { only = [\"timber/apply\"] }\n", None).unwrap();
        let only = "this computer's settings take only timber/apply";
        assert_eq!(config.kinds_taken.words().as_deref(), Some(only));
        assert_eq!(config.kinds_taken.refuses("timber", "apply", Some(1)), None);
        for (source, name) in [("flume", "fix"), ("timber", "tomorrow"), ("repo", "apply")] {
            let refused = config.kinds_taken.refuses(source, name, Some(1));
            assert_eq!(refused.as_deref(), Some(only), "{source}/{name}");
        }
        assert_eq!(
            value_at(&config, "host.kinds.only"),
            Some(("[\"timber/apply\"]".to_string(), ConfigLayer::Managed))
        );

        let except = "[host]\nkinds = { except = [\"timber/apply\", \"flume/fix\"] }\n";
        let config = HostConfig::layers(except, None).unwrap();
        let no = "this computer's settings take no timber/apply or flume/fix";
        for (source, name) in [("timber", "apply"), ("flume", "fix")] {
            let refused = config.kinds_taken.refuses(source, name, Some(1));
            assert_eq!(refused.as_deref(), Some(no), "{source}/{name}");
        }
        for (source, name) in [("timber", "tomorrow"), ("repo", "apply")] {
            assert_eq!(
                config.kinds_taken.refuses(source, name, Some(1)),
                None,
                "{source}/{name}"
            );
        }

        let none = HostConfig::layers("[host]\nagents = 3\n", None).unwrap();
        assert_eq!(none.kinds_taken, KindsTaken::Every);
        assert_eq!(none.kinds_taken.words(), None);
        assert_eq!(none.kinds_taken.refuses("timber", "apply", Some(1)), None);
    }

    /// The same requirement's "A version": an entry with one names that
    /// version alone, and one without names each.
    #[test]
    fn a_version_of_an_entry_names_that_version_alone() {
        let read = |kinds: &str| {
            HostConfig::parse(&format!("[host]\nkinds = {{ {kinds} }}\n"))
                .unwrap()
                .kinds_taken
        };
        let one = "this computer's settings take only timber/apply@1";
        let only = read("only = [\"timber/apply@1\"]");
        assert_eq!(only.refuses("timber", "apply", Some(1)), None);
        let said = format!("{one}, not timber/apply@2");
        assert_eq!(only.refuses("timber", "apply", Some(2)), Some(said));
        assert_eq!(only.refuses("flume", "fix", Some(1)).as_deref(), Some(one));
        // No version named yet: it is judged once it resolves.
        assert_eq!(only.refuses("timber", "apply", None), None);

        let except = read("except = [\"timber/apply@1\"]");
        assert_eq!(
            except.refuses("timber", "apply", Some(1)).as_deref(),
            Some("this computer's settings take no timber/apply@1")
        );
        assert_eq!(except.refuses("timber", "apply", Some(2)), None);
        assert_eq!(except.refuses("timber", "apply", None), None);

        // Old and new side by side, and an entry of each version.
        let both = read("only = [\"timber/apply@1\", \"timber/apply@2\", \"flume/fix\"]");
        assert_eq!(both.refuses("timber", "apply", Some(2)), None);
        assert_eq!(both.refuses("flume", "fix", Some(9)), None);
    }

    /// The same requirement's "Any other form".
    #[test]
    fn kinds_taken_in_any_other_form_are_refused() {
        for written in [
            "{}",
            "{ only = [\"flume/fix\"], except = [\"timber/apply\"] }",
            "{ onyl = [\"flume/fix\"] }",
            "[\"flume/fix\"]",
            "\"flume/fix\"",
            "{ only = [] }",
            "{ except = [] }",
            "{ only = \"flume/fix\" }",
            "{ only = [3] }",
            "{ only = [\"fix\"] }",
            "{ only = [\"fix@3\"] }",
            "{ only = [\"flume/fix@0\"] }",
            "{ only = [\"flume/fix@*\"] }",
            "{ only = [\"flume/*\"] }",
            "{ except = [\"*\"] }",
            "{ except = [\"flume/fix\", \"\"] }",
        ] {
            let refused = HostConfig::parse(&format!("[host]\nkinds = {written}\n")).unwrap_err();
            assert!(refused.contains("host.kinds"), "{written}: {refused}");
        }
    }

    /// The same requirement's "Kinds in the local layer": it neither widens
    /// nor sets what the managed layer says.
    #[test]
    fn kinds_taken_in_the_local_layer_are_not_taken() {
        let local = "[host]\nkinds = { except = [\"flume/plan\"] }\n";
        for managed in ["", "[host]\nkinds = { only = [\"timber/apply\"] }\n"] {
            let config = HostConfig::layers(managed, Some(local)).unwrap();
            let LocalLayer::NotTaken { keys, .. } = &config.configuration.local else {
                panic!("the local layer is taken over {managed:?}");
            };
            assert!(
                keys.iter().all(|key| key.starts_with("host.kinds")) && !keys.is_empty(),
                "{keys:?}"
            );
            let alone = HostConfig::layers(managed, None).unwrap();
            assert_eq!(config.kinds_taken, alone.kinds_taken, "{managed:?}");
        }
    }

    /// host-configuration's "A key of the host's table that flume does not
    /// know is refused": the file, the table, the key and the closest one,
    /// and none where none is close. Each key that flume reads is taken.
    #[test]
    fn a_key_of_the_hosts_table_that_flume_does_not_know_is_refused() {
        let refused = HostConfig::parse("[host]\nkind = { only = [\"flume/fix\"] }\n").unwrap_err();
        assert_eq!(
            refused,
            "[host] kind is no key of [host]; the closest is kinds"
        );
        let refused = HostConfig::parse("[host]\nquarterdeck = 3\n").unwrap_err();
        assert_eq!(refused, "[host] quarterdeck is no key of [host]");

        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("config.toml");
        std::fs::write(&file, "[host]\nagnets = 3\n").unwrap();
        let refused = HostConfig::read(&file).unwrap_err();
        assert!(
            refused.contains("config.toml") && refused.contains("[host] agnets"),
            "{refused}"
        );

        let profile = crate::profiles::inbox_profiles()[0];
        let every = "[host]\nagents = 3\nmultiplexer = \"printed\"\nview = \"app\"\n\
            terminal_app = \"printed\"\npool = \"work\"\nends_expire = \"48h\"\n\
            max_settles = 4\nreaders_with_storage = [\"runner\"]\nclones = \"/c\"\n\
            main_checkouts = \"/m\"\nfetcher = \"git\"\nkinds = { only = [\"flume/fix\"] }\n\
            inbox = \"INBOX\"\nsources = [\"drv-a\"]\npin = [\"streams\"]\n\
            [pools.work]\nstrategy = \"fill-first\"\n\
            accounts = [{ name = \"w\", program = \"agent\" }]\n"
            .replace("INBOX", profile);
        HostConfig::parse(&every).expect("each key that flume reads");
        HostConfig::parse("[host]\nterminal = \"printed\"\n").expect("the word before multiplexer");
    }

    #[test]
    fn telemetry_none_where_the_managed_layer_gives_none() {
        // No table, no telemetry
        // (flumes-telemetry-goes-only-where-the-hosts-managed-layer-says).
        assert_eq!(HostConfig::parse("").unwrap().telemetry, None);
        assert_eq!(HostConfig::default().telemetry, None);
    }

    #[test]
    fn telemetry_a_table_that_sends() {
        // A table that sends: the collector's final `/` taken off, the
        // service `flume`, traces off and the rest on, each value given
        // with its layer.
        let config = HostConfig::layers(
            "[telemetry]
send = true
collector = \"http://localhost:4318/\"
traces = false
\
             [telemetry.attributes]\n\"deployment.environment\" = \"lab\"\n",
            None,
        )
        .unwrap();
        assert_eq!(
            config.telemetry,
            Some(TelemetryTable {
                send: true,
                collector: Some("http://localhost:4318".into()),
                service: "flume".into(),
                traces: false,
                metrics: true,
                logs: true,
                attributes: BTreeMap::from([("deployment.environment".into(), "lab".into())]),
            })
        );
        for (key, value) in [
            ("telemetry.send", "true"),
            ("telemetry.collector", "\"http://localhost:4318/\""),
            ("telemetry.traces", "false"),
            ("telemetry.attributes.\"deployment.environment\"", "\"lab\""),
        ] {
            assert_eq!(
                value_at(&config, key),
                Some((value.to_string(), ConfigLayer::Managed)),
                "{key}"
            );
        }
        let quiet = HostConfig::parse(
            "[telemetry]
service = \"flume-lab\"
",
        )
        .unwrap();
        assert_eq!(
            quiet.telemetry,
            Some(TelemetryTable {
                service: "flume-lab".into(),
                ..TelemetryTable::default()
            }),
            "a table that does not send needs no collector"
        );
    }

    #[test]
    fn telemetry_a_collector_on_the_loopback() {
        // Each host of the loopback with a port, and at most a path.
        for (written, read) in [
            ("http://localhost:4318", "http://localhost:4318"),
            ("http://127.0.0.1:4318/", "http://127.0.0.1:4318"),
            ("http://127.1.2.3:4318/otlp", "http://127.1.2.3:4318/otlp"),
            ("http://[::1]:4318", "http://[::1]:4318"),
        ] {
            let config = HostConfig::parse(&format!(
                "[telemetry]
send = true
collector = \"{written}\"
"
            ))
            .unwrap_or_else(|refused| panic!("{written}: {refused}"));
            assert_eq!(
                config
                    .telemetry
                    .and_then(|table| table.collector)
                    .as_deref(),
                Some(read),
                "{written}"
            );
        }
    }

    #[test]
    fn telemetry_a_collector_off_the_loopback() {
        // A collector that is not plain HTTP to a port of the loopback with
        // at most a path: each refused naming `[telemetry] collector` and
        // what it lacks, and never its value.
        for (written, lacks) in [
            ("https://localhost:4318", "plain HTTP"),
            ("localhost:4318", "plain HTTP"),
            ("http://otel.example:4318", "the host's loopback"),
            ("http://10.0.0.1:4318", "the host's loopback"),
            ("http://user@localhost:4318", "the host's loopback"),
            ("http://[::2]:4318", "the host's loopback"),
            ("http://localhost", "a port"),
            ("http://localhost:", "a port"),
            ("http://localhost:99999", "a port"),
            ("http://localhost:4318/v1?x=1", "a path"),
        ] {
            let refused = HostConfig::parse(&format!(
                "[telemetry]
send = true
collector = \"{written}\"
"
            ))
            .unwrap_err();
            assert!(
                refused.contains("[telemetry] collector") && refused.contains(lacks),
                "{written}: {refused}"
            );
            assert!(!refused.contains(written), "{written}: {refused}");
        }
    }

    #[test]
    fn telemetry_a_table_that_sends_names_its_collector() {
        // A table that sends and names no collector is refused, naming
        // `[telemetry] collector` and `send = true`.
        let refused = HostConfig::parse(
            "[telemetry]
send = true
",
        )
        .unwrap_err();
        assert!(
            refused.contains("[telemetry] collector") && refused.contains("send = true"),
            "{refused}"
        );
    }

    #[test]
    fn telemetry_a_key_it_does_not_read() {
        // An unknown key named, an attribute shaped as a credential named
        // and never its value, and a value its key does not take named by
        // its key.
        let refused = HostConfig::parse(
            "[telemetry]
headers = \"x\"
",
        )
        .unwrap_err();
        assert!(refused.contains("telemetry.headers"), "{refused}");
        let token = "ghp_0123456789abcdefghijABCDEFGHIJ012345";
        let refused = HostConfig::parse(&format!(
            "[telemetry]
send = false
[telemetry.attributes]
token = \"{token}\"
"
        ))
        .unwrap_err();
        assert!(refused.contains("telemetry.attributes.token"), "{refused}");
        assert!(!refused.contains(token), "{refused}");
        for (written, key) in [
            ("send = \"yes\"", "[telemetry] send"),
            ("traces = 1", "[telemetry] traces"),
            ("metrics = \"no\"", "[telemetry] metrics"),
            ("logs = \"tail\"", "[telemetry] logs"),
            ("service = \"\"", "[telemetry] service"),
            ("collector = 4318", "[telemetry] collector"),
            ("attributes = \"team=ops\"", "[telemetry] attributes"),
            (
                "[telemetry.attributes]\nteam = 1",
                "telemetry.attributes.team",
            ),
        ] {
            let refused = HostConfig::parse(&format!(
                "[telemetry]
{written}
"
            ))
            .unwrap_err();
            assert!(refused.contains(key), "{written}: {refused}");
        }
    }

    #[test]
    fn telemetry_set_by_the_local_layer() {
        // The local layer turns telemetry on: no key of it is taken,
        // status names `telemetry.send`, and nothing is sent
        // (flumes-telemetry-goes-only-where-the-hosts-managed-layer-says).
        let config = HostConfig::layers(
            "[host]
agents = 3
",
            Some(
                "[telemetry]
send = true
collector = \"http://localhost:4318\"
",
            ),
        )
        .unwrap();
        let LocalLayer::NotTaken { keys, fault: None } = &config.configuration.local else {
            panic!("the local layer taken: {:?}", config.configuration.local);
        };
        assert!(keys.contains(&"telemetry.send".to_string()), "{keys:?}");
        assert_eq!(config.telemetry, None);
        assert_eq!(config.agents, Some(3));
    }

    #[test]
    fn the_sets_versions_are_the_managed_layers() {
        // host-configuration's "A set and its tools", "A set with no tools
        // named" and "No set": the managed layer's `[set]` read with each
        // tool by its name, each key given with its layer
        // (flume-reads-the-sets-versions-from-its-managed-layers-set-table).
        let config = HostConfig::layers(
            "[set]
version = \"0.55.4\"

[set.tools]
weir = \"0.125.0\"
boom = \"0.38.0\"
",
            None,
        )
        .unwrap();
        assert_eq!(
            config.set,
            Some(SetVersions {
                version: "0.55.4".into(),
                tools: BTreeMap::from([
                    ("boom".into(), "0.38.0".into()),
                    ("weir".into(), "0.125.0".into()),
                ]),
            })
        );
        for (key, value) in [
            ("set.version", "\"0.55.4\""),
            ("set.tools.boom", "\"0.38.0\""),
            ("set.tools.weir", "\"0.125.0\""),
        ] {
            assert_eq!(
                value_at(&config, key),
                Some((value.to_string(), ConfigLayer::Managed)),
                "{key}"
            );
        }

        let alone = HostConfig::parse("[set]\nversion = \"0.55.4\"\n").unwrap();
        assert_eq!(
            alone.set,
            Some(SetVersions {
                version: "0.55.4".into(),
                tools: BTreeMap::new(),
            })
        );

        assert_eq!(HostConfig::parse("[host]\nagents = 3\n").unwrap().set, None);
        assert_eq!(HostConfig::default().set, None);
    }

    #[test]
    fn a_set_that_does_not_read_is_refused() {
        // host-configuration's "A key the set does not read", "A set with
        // no version", "Versions and names that do not read" and "Too many
        // tools": each refused naming its key
        // (flume-reads-the-sets-versions-from-its-managed-layers-set-table).
        let refused = |text: &str| {
            HostConfig::parse(text).expect_err(&format!("the configuration takes {text}"))
        };
        let channel = refused("[set]\nversion = \"0.55.4\"\nchannel = \"beta\"\n");
        assert!(channel.contains("set.channel"), "{channel}");
        let unversioned = refused("[set.tools]\nweir = \"0.125.0\"\n");
        assert!(unversioned.contains("[set] version"), "{unversioned}");

        let long = format!("0{}", "1".repeat(64));
        for (written, key) in [
            ("[set]\nversion = \"v0.55.4\"\n".to_string(), "set.version"),
            (format!("[set]\nversion = \"{long}\"\n"), "set.version"),
            ("[set]\nversion = 55\n".to_string(), "set.version"),
            (
                "[set]\nversion = \"0.55.4\"\n[set.tools]\nWeir = \"0.125.0\"\n".to_string(),
                "set.tools.Weir",
            ),
            (
                "[set]\nversion = \"0.55.4\"\n[set.tools]\nweir = \"latest\"\n".to_string(),
                "set.tools.weir",
            ),
        ] {
            let why = refused(&written);
            assert!(why.contains(key), "{written}: {why}");
        }

        let tools = |count: usize| {
            let mut text =
                "[set]\nversion = \"0.55.4\"\n[set.tools]\nflume = \"0.51.4\"\n".to_string();
            for n in 0..count {
                text.push_str(&format!("tool-{n} = \"1.0.0\"\n"));
            }
            text
        };
        let most = HostConfig::parse(&tools(63)).unwrap();
        assert_eq!(most.set.map(|set| set.tools.len()), Some(64));
        let many = refused(&tools(64));
        assert!(many.contains("[set.tools]"), "{many}");
    }

    #[test]
    fn the_local_layer_sets_no_set() {
        // host-configuration's "The local layer gives a set's version": no
        // key of the local layer is taken, status names `set.version`, and
        // the set is the managed layer's
        // (the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it).
        let config = HostConfig::layers(
            "[set]\nversion = \"0.55.4\"\n",
            Some("[set]\nversion = \"0.56.0\"\n"),
        )
        .unwrap();
        assert_eq!(
            config.configuration.local,
            LocalLayer::NotTaken {
                keys: vec!["set.version".into()],
                fault: None,
            }
        );
        assert_eq!(config.set.map(|set| set.version).as_deref(), Some("0.55.4"));
    }

    #[test]
    fn a_keep_open_for_a_kind_and_for_one_stage() {
        // A time for a kind and for one stage, each kept as written, in
        // the managed layer and the local one over it
        // (an-agent-that-needs-an-answer-is-kept-open-for-a-time).
        let text = "[kinds.change.agents]\nkeep_open = \"30m\"\n\
             [kinds.change.agents.stages.verify]\nkeep_open = \"0\"\n";
        let config = HostConfig::parse(text).unwrap();
        let change = &config.kinds["change"];
        assert_eq!(change.every_stage.keep_open.as_deref(), Some("30m"));
        assert_eq!(change.stages["verify"].keep_open.as_deref(), Some("0"));
        let config = HostConfig::layers(
            text,
            Some("[kinds.change.agents.stages.verify]\nkeep_open = \"90s\"\n"),
        )
        .unwrap();
        assert_eq!(config.configuration.local, LocalLayer::Taken);
        let change = &config.kinds["change"];
        assert_eq!(change.every_stage.keep_open.as_deref(), Some("30m"));
        assert_eq!(change.stages["verify"].keep_open.as_deref(), Some("90s"));
        assert_eq!(
            value_at(&config, "kinds.change.agents.stages.verify.keep_open"),
            Some(("\"90s\"".into(), ConfigLayer::Local))
        );
    }

    #[test]
    fn a_hosts_hibernate_after_for_a_kind_and_for_one_stage() {
        // Each agents table of the host's gives
        // `hibernate_after` as it gives `keep_open`, kept as written, in
        // the managed layer and the local one over it, beside the
        // repository's, the stream's and every agent's.
        let text = "[kinds.research.agents]\nhibernate_after = \"20m\"\n\
             [kinds.research.agents.stages.talk]\nhibernate_after = \"0\"\n";
        let config = HostConfig::parse(text).unwrap();
        let research = &config.kinds["research"];
        assert_eq!(research.every_stage.hibernate_after.as_deref(), Some("20m"));
        assert_eq!(
            research.stages["talk"].hibernate_after.as_deref(),
            Some("0")
        );
        assert_eq!(research.every_stage.keep_open, None);
        let config = HostConfig::layers(
            text,
            Some("[kinds.research.agents.stages.talk]\nhibernate_after = \"90s\"\n"),
        )
        .unwrap();
        assert_eq!(config.configuration.local, LocalLayer::Taken);
        let research = &config.kinds["research"];
        assert_eq!(research.every_stage.hibernate_after.as_deref(), Some("20m"));
        assert_eq!(
            research.stages["talk"].hibernate_after.as_deref(),
            Some("90s")
        );
        assert_eq!(
            value_at(&config, "kinds.research.agents.stages.talk.hibernate_after"),
            Some(("\"90s\"".into(), ConfigLayer::Local))
        );
        let config = HostConfig::parse(
            "[streams.work]\n\
             [agents.streams.work]\nhibernate_after = \"10m\"\n\
             [agents]\nhibernate_after = \"45m\"\n\
             [repos.\"/r\".agents]\nhibernate_after = \"2h\"\n\
             [repos.\"/r\".kinds.research.agents.stages.talk]\nhibernate_after = \"5m\"\n",
        )
        .unwrap();
        assert_eq!(
            config.streams_agents["work"].hibernate_after.as_deref(),
            Some("10m")
        );
        assert_eq!(config.every_agent.hibernate_after.as_deref(), Some("45m"));
        assert_eq!(
            config.repos_agents["/r"].hibernate_after.as_deref(),
            Some("2h")
        );
        assert_eq!(
            config.repos["/r"]["research"].stages["talk"]
                .hibernate_after
                .as_deref(),
            Some("5m")
        );
    }

    #[test]
    fn a_hosts_hibernate_after_in_another_form_is_refused() {
        // Named by its table and key with the forms it takes,
        // never a table of programs; a local one so refused leaves the
        // local layer untaken, naming why.
        let forms = "<n>, <n>s, <n>m or <n>h";
        for (text, named) in [
            (
                "[kinds.research.agents]\nhibernate_after = \"an hour\"\n",
                "kinds.research.agents.hibernate_after",
            ),
            (
                "[kinds.research.agents.stages.talk]\nhibernate_after = \"+5m\"\n",
                "kinds.research.agents.stages.talk.hibernate_after",
            ),
            (
                "[agents]\nhibernate_after = 3600\n",
                "agents.hibernate_after",
            ),
            (
                "[agents]\nhibernate_after = { agent = \"1h\" }\n",
                "agents.hibernate_after",
            ),
        ] {
            let refused = HostConfig::parse(text).unwrap_err();
            assert!(
                refused.contains(named) && refused.contains(forms),
                "{text}: {refused}"
            );
        }
        let refused =
            HostConfig::parse("[agents]\nhibernate_after = { agent = \"1h\" }\n").unwrap_err();
        assert!(refused.contains("never a table of programs"), "{refused}");
        let config = HostConfig::layers(
            "[agents]\nhibernate_after = \"1h\"\n",
            Some("[kinds.research.agents]\nhibernate_after = \"an hour\"\n"),
        )
        .unwrap();
        let LocalLayer::NotTaken { fault, .. } = &config.configuration.local else {
            panic!("the local layer taken: {:?}", config.configuration.local);
        };
        let fault = fault.as_deref().unwrap_or_default();
        assert!(
            fault.contains("kinds.research.agents.hibernate_after"),
            "{fault}"
        );
        assert_eq!(config.every_agent.hibernate_after.as_deref(), Some("1h"));
        assert!(
            !config.kinds.contains_key("research"),
            "the managed layer alone"
        );
    }

    #[test]
    fn a_hosts_drive_variables_for_a_kind_and_for_one_stage() {
        // Each agents table of the host's gives `drive_variables`, a list
        // of names kept in its order, an empty one among them, in the
        // managed layer and the local one over it, beside the
        // repository's, the stream's and every agent's
        // (an-agents-settings-give-it-its-places-drive).
        let text = "[kinds.change.agents]\ndrive_variables = [\"TOOL_DRIVE\", \"OTHER_DRIVE\"]\n\
             [kinds.change.agents.stages.verify]\ndrive_variables = [\"OTHER_DRIVE\"]\n";
        let config = HostConfig::parse(text).unwrap();
        let change = &config.kinds["change"];
        assert_eq!(
            change.every_stage.drive_variables,
            Some(vec!["TOOL_DRIVE".into(), "OTHER_DRIVE".into()])
        );
        assert_eq!(
            change.stages["verify"].drive_variables,
            Some(vec!["OTHER_DRIVE".into()])
        );
        assert_eq!(change.every_stage.keep_open, None);
        let config = HostConfig::layers(
            text,
            Some("[kinds.change.agents.stages.verify]\ndrive_variables = []\n"),
        )
        .unwrap();
        assert_eq!(config.configuration.local, LocalLayer::Taken);
        let change = &config.kinds["change"];
        assert_eq!(
            change.every_stage.drive_variables,
            Some(vec!["TOOL_DRIVE".into(), "OTHER_DRIVE".into()])
        );
        assert_eq!(change.stages["verify"].drive_variables, Some(vec![]));
        assert_eq!(
            value_at(&config, "kinds.change.agents.stages.verify.drive_variables")
                .map(|(_, layer)| layer),
            Some(ConfigLayer::Local)
        );
        let config = HostConfig::parse(
            "[streams.work]\n\
             [agents.streams.work]\ndrive_variables = [\"OTHER_DRIVE\"]\n\
             [agents]\ndrive_variables = [\"TOOL_DRIVE\"]\n\
             [repos.\"/r\".agents]\ndrive_variables = []\n\
             [repos.\"/r\".kinds.fix.agents.stages.code]\ndrive_variables = [\"_drive\"]\n",
        )
        .unwrap();
        assert_eq!(
            config.streams_agents["work"].drive_variables,
            Some(vec!["OTHER_DRIVE".into()])
        );
        assert_eq!(
            config.every_agent.drive_variables,
            Some(vec!["TOOL_DRIVE".into()])
        );
        assert_eq!(config.repos_agents["/r"].drive_variables, Some(vec![]));
        assert_eq!(
            config.repos["/r"]["fix"].stages["code"].drive_variables,
            Some(vec!["_drive".into()])
        );
        let config = HostConfig::parse("[agents]\nkeep_open = \"1h\"\n").unwrap();
        assert_eq!(config.every_agent.drive_variables, None);
    }

    #[test]
    fn a_hosts_drive_variables_that_do_not_read_are_refused() {
        // A name that is no variable's, a name flume or the terminal sets
        // for every agent, and a value that is no list of names, each
        // refused naming the table, the key and the name; a local one so
        // refused leaves the local layer untaken, naming why
        // (an-agents-settings-give-it-its-places-drive).
        let sets = "flume or the terminal sets for every agent";
        for (text, named, name, why) in [
            (
                "[kinds.fix.agents]\ndrive_variables = [\"TOOL-DRIVE\"]\n",
                "kinds.fix.agents.drive_variables",
                "TOOL-DRIVE",
                "no variable's name",
            ),
            (
                "[kinds.fix.agents]\ndrive_variables = [\"1DRIVE\"]\n",
                "kinds.fix.agents.drive_variables",
                "1DRIVE",
                "no variable's name",
            ),
            (
                "[kinds.fix.agents]\ndrive_variables = [\"\"]\n",
                "kinds.fix.agents.drive_variables",
                "``",
                "no variable's name",
            ),
            (
                "[kinds.fix.agents.stages.code]\ndrive_variables = [\"TOOL DRIVE\"]\n",
                "kinds.fix.agents.stages.code.drive_variables",
                "TOOL DRIVE",
                "no variable's name",
            ),
            (
                "[agents]\ndrive_variables = [\"FLUME_DRIVE\"]\n",
                "agents.drive_variables",
                "FLUME_DRIVE",
                sets,
            ),
            (
                "[agents]\ndrive_variables = [\"PATH\"]\n",
                "agents.drive_variables",
                "PATH",
                sets,
            ),
            (
                "[agents]\ndrive_variables = [\"SHELL\"]\n",
                "agents.drive_variables",
                "SHELL",
                sets,
            ),
            (
                "[agents]\ndrive_variables = [\"TRACEPARENT\"]\n",
                "agents.drive_variables",
                "TRACEPARENT",
                sets,
            ),
            (
                "[repos.\"/r\".agents]\ndrive_variables = [\"OTEL_RESOURCE_ATTRIBUTES\"]\n",
                "repos.\"/r\".agents.drive_variables",
                "OTEL_RESOURCE_ATTRIBUTES",
                sets,
            ),
            (
                "[agents]\ndrive_variables = \"TOOL_DRIVE\"\n",
                "agents.drive_variables",
                "",
                "not a list of names",
            ),
            (
                "[agents]\ndrive_variables = [\"TOOL_DRIVE\", \"TOOL_DRIVE\"]\n",
                "agents.drive_variables",
                "TOOL_DRIVE",
                "given twice",
            ),
            (
                "[agents]\ndrive_variables = [1]\n",
                "agents.drive_variables",
                "1",
                "is not a name",
            ),
            (
                "[streams.work]\n[agents.streams.work]\ndrive_variables = { tool = \"TOOL_DRIVE\" }\n",
                "agents.streams.work.drive_variables",
                "",
                "not a list of names",
            ),
        ] {
            let refused = HostConfig::parse(text).unwrap_err();
            assert!(
                refused.contains(named) && refused.contains(name) && refused.contains(why),
                "{text}: {refused}"
            );
        }
        let config = HostConfig::layers(
            "[agents]\ndrive_variables = [\"TOOL_DRIVE\"]\n",
            Some("[kinds.fix.agents]\ndrive_variables = [\"FLUME_PLACE\"]\n"),
        )
        .unwrap();
        let LocalLayer::NotTaken { fault, .. } = &config.configuration.local else {
            panic!("the local layer taken: {:?}", config.configuration.local);
        };
        let fault = fault.as_deref().unwrap_or_default();
        assert!(
            fault.contains("kinds.fix.agents.drive_variables") && fault.contains("FLUME_PLACE"),
            "{fault}"
        );
        assert_eq!(
            config.every_agent.drive_variables,
            Some(vec!["TOOL_DRIVE".into()])
        );
        assert!(!config.kinds.contains_key("fix"), "the managed layer alone");
    }

    #[test]
    fn a_keep_open_for_a_stream_and_for_every_agent() {
        // A time for a stream and for every agent, and a repository's for
        // every kind and for one kind, each as written.
        let config = HostConfig::parse(
            "[streams.work]\n\
             [agents.streams.work]\nkeep_open = \"10m\"\n\
             [agents]\nkeep_open = \"45m\"\n\
             [repos.\"/r\".agents]\nkeep_open = \"2h\"\n\
             [repos.\"/r\".kinds.fix.agents.stages.code]\nkeep_open = \"5m\"\n",
        )
        .unwrap();
        assert_eq!(
            config.streams_agents["work"].keep_open.as_deref(),
            Some("10m")
        );
        assert_eq!(config.every_agent.keep_open.as_deref(), Some("45m"));
        assert_eq!(config.repos_agents["/r"].keep_open.as_deref(), Some("2h"));
        assert_eq!(
            config.repos["/r"]["fix"].stages["code"]
                .keep_open
                .as_deref(),
            Some("5m")
        );
        let config = HostConfig::layers(
            "[streams.work]\n[agents]\nkeep_open = \"45m\"\n",
            Some("[agents]\nkeep_open = \"15m\"\n[agents.streams.work]\nkeep_open = \"1h\"\n"),
        )
        .unwrap();
        assert_eq!(config.configuration.local, LocalLayer::Taken);
        assert_eq!(config.every_agent.keep_open.as_deref(), Some("15m"));
        assert_eq!(
            config.streams_agents["work"].keep_open.as_deref(),
            Some("1h")
        );
    }

    #[test]
    fn a_keep_open_in_another_form_is_refused() {
        // A time in another form, named by its table and key with the
        // forms it takes; a local one so refused leaves the local layer
        // untaken, naming why.
        let forms = "<n>, <n>s, <n>m or <n>h";
        for (text, named) in [
            (
                "[kinds.fix.agents]\nkeep_open = \"an hour\"\n",
                "kinds.fix.agents.keep_open",
            ),
            (
                "[kinds.fix.agents.stages.code]\nkeep_open = \"+5m\"\n",
                "kinds.fix.agents.stages.code.keep_open",
            ),
            ("[agents]\nkeep_open = 3600\n", "agents.keep_open"),
        ] {
            let refused = HostConfig::parse(text).unwrap_err();
            assert!(
                refused.contains(named) && refused.contains(forms),
                "{text}: {refused}"
            );
        }
        let config = HostConfig::layers(
            "[agents]\nkeep_open = \"1h\"\n",
            Some("[kinds.fix.agents]\nkeep_open = \"an hour\"\n"),
        )
        .unwrap();
        let LocalLayer::NotTaken { fault, .. } = &config.configuration.local else {
            panic!("the local layer taken: {:?}", config.configuration.local);
        };
        let fault = fault.as_deref().unwrap_or_default();
        assert!(fault.contains("kinds.fix.agents.keep_open"), "{fault}");
        assert_eq!(config.every_agent.keep_open.as_deref(), Some("1h"));
        assert!(!config.kinds.contains_key("fix"), "the managed layer alone");
    }

    #[test]
    fn a_keep_open_table_of_programs_is_refused() {
        // A table of programs refused: one time for every program, never
        // a table.
        for (text, named) in [
            (
                "[agents]\nkeep_open = { agent = \"1h\" }\n",
                "agents.keep_open",
            ),
            (
                "[repos.\"/r\".kinds.fix.agents.stages.code.keep_open]\nagent = \"1h\"\n",
                "repos.\"/r\".kinds.fix.agents.stages.code.keep_open",
            ),
        ] {
            let refused = HostConfig::parse(text).unwrap_err();
            assert!(
                refused.contains(named) && refused.contains("one time for every program"),
                "{text}: {refused}"
            );
        }
    }

    /// A `[roles]` table makes the host's configuration unreadable, since a
    /// source declares each role
    /// (a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares).
    #[test]
    fn a_roles_table_makes_the_configuration_unreadable() {
        for text in [
            "[roles.\"east/planner\"]\nrepository = \"/r\"\nkind = \"turn\"\n",
            "[roles.\"east/planner\"]\nagent = \"east-planner\"\n",
        ] {
            let refused = HostConfig::parse(text).unwrap_err();
            assert!(
                refused.contains("[roles]") && refused.contains("a source declares each role"),
                "{refused}"
            );
        }
    }

    #[test]
    fn a_roles_table_in_the_local_layer_is_not_taken() {
        // The local layer sets no `[roles]`, which is no key of its list
        // (the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it).
        let config = HostConfig::layers(
            "",
            Some("[roles.\"east/planner\"]\nagent = \"east-planner\"\n"),
        )
        .unwrap();
        let LocalLayer::NotTaken { keys, .. } = config.configuration.local else {
            panic!("the local layer taken");
        };
        assert_eq!(keys, vec!["roles.\"east/planner\""]);
    }

    /// A whole host's configuration: the host's bound, two streams, one
    /// with labels and a session for a kind, two pools, and two selectors,
    /// one giving a repository's stream and one a kind's label. Its program is `agent`, since code
    /// outside a profile names no program (code-outside-a-profile-names-no-tool).
    /// `personal` gives no `points` or `pace`, which this reader refuses.
    const C7: &str = r#"
[host]
agents = 8

[streams.work]
agents = 5
priority = 10
pool = "work"

[streams.work.labels.operation]
owed = 2
reserved = 1

[streams.work.labels.construction]
owed = 2

[streams.work.kinds.research]
session = "work-design"

[streams.personal]
agents = 3
pool = "personal"

[pools.work]
strategy = "fill-first"
accounts = [
  { name = "work-1", program = "agent", env = { AGENT_HOME = "~/.agent-work-1" }, agents = 4 },
  { name = "work-2", program = "agent", env = { AGENT_HOME = "~/.agent-work-2" } },
]

[pools.personal]
strategy = "least-busy"
accounts = [{ name = "personal", program = "agent", env = { AGENT_HOME = "~/.agent-personal" } }]

[[selectors]]
match = { repository = "~/Code/acme" }
stream = "work"

[[selectors]]
match = { kind = "research" }
label = "inception"
"#;

    #[test]
    fn c7s_example_read_whole() {
        let config = HostConfig::parse(C7).unwrap();
        assert_eq!(config.agents, Some(8));
        assert_eq!(
            config.streams.keys().collect::<Vec<_>>(),
            vec!["default", "personal", "work"]
        );
        let acme = &format!("{}/Code/acme", std::env::var("HOME").expect("the home"));
        let stream = config.stream_for(&folder(acme), "fix").unwrap();
        assert_eq!(
            stream,
            StreamHeld {
                name: "work".into(),
                from: StreamFrom::HostRepository,
                selector: Some(matching(Some("~/Code/acme"), None)),
                control: None,
            }
        );
        let pool = config.pool_for(&stream.name).unwrap();
        assert_eq!(
            pool,
            PoolNamed {
                name: "work".into(),
                from: PoolFrom::Stream,
            }
        );
        let work = &config.pools["work"];
        // work is fill-first and states no threshold, so 100 holds; its
        // accounts name no reading
        // (an-account-past-its-threshold-takes-no-new-start).
        assert_eq!(work.strategy, Strategy::FillFirst);
        assert_eq!(work.threshold, None);
        assert_eq!(
            work.accounts,
            vec![
                Account {
                    name: "work-1".into(),
                    program: "agent".into(),
                    env: BTreeMap::from([("AGENT_HOME".into(), "~/.agent-work-1".into())]),
                    agents: Some(4),
                    usage: None,
                },
                Account {
                    name: "work-2".into(),
                    program: "agent".into(),
                    env: BTreeMap::from([("AGENT_HOME".into(), "~/.agent-work-2".into())]),
                    agents: None,
                    usage: None,
                },
            ],
            "in order, each env kept as written"
        );
        assert_eq!(config.pools["personal"].strategy, Strategy::LeastBusy);
        assert_eq!(config.stream_for(&folder("/elsewhere"), "fix"), None);
        assert_eq!(config.pool_for("default"), None, "no pool for default");
        // Two of work's five owed to operation, one of them kept free for
        // it, and two to construction; research's places inception's
        // (a-label-is-a-share-of-its-streams-agents-and-nothing-more).
        assert_eq!(
            config.streams["work"].labels,
            BTreeMap::from([
                (
                    "construction".to_string(),
                    Share {
                        owed: 2,
                        reserved: 0,
                        unknown: vec![],
                    }
                ),
                (
                    "operation".to_string(),
                    Share {
                        owed: 2,
                        reserved: 1,
                        unknown: vec![],
                    }
                ),
            ])
        );
        assert_eq!(config.streams["personal"].labels, BTreeMap::new());
        assert_eq!(
            config.label_for(&folder(acme), "research"),
            Some(LabelHeld {
                name: "inception".into(),
                from: LabelFrom::HostKind,
                selector: Some(matching(None, Some("research"))),
            })
        );
        assert_eq!(config.label_for(&folder(acme), "fix"), None);
        assert_eq!(
            config.streams["work"].session, None,
            "work's agents in the session of its name"
        );
        // A research place's agents opening in `work-design`, every other
        // agent of work's in `work`
        // (an-agent-runs-in-its-streams-session-unless-its-settings-name-another-place).
        assert_eq!(
            config.streams["work"].kinds,
            BTreeMap::from([(
                "research".to_string(),
                KindSessions {
                    session: Some("work-design".into()),
                    ..KindSessions::default()
                }
            )])
        );
        assert_eq!(config.streams["personal"].kinds, BTreeMap::new());
        let with_points = C7.replace(
            "pool = \"personal\"\n",
            "pool = \"personal\"\npoints = 8\npace = { points = 13, per = \"day\" }\n",
        );
        let refused = HostConfig::parse(&with_points).unwrap_err();
        assert!(
            refused.contains("streams.personal")
                && (refused.contains("points") || refused.contains("pace")),
            "{refused}"
        );
    }

    /// The three selectors of the one order's first scenario: `/r`'s
    /// stream and label, the chore's, and `/r`'s fix's label.
    fn in_one_order() -> [String; 3] {
        [
            selector("match = { repository = \"/r\" }\nstream = \"work\"\nlabel = \"planning\""),
            selector("match = { kind = \"chore\" }\nstream = \"personal\"\nlabel = \"operation\""),
            selector("match = { repository = \"/r\", kind = \"fix\" }\nlabel = \"construction\""),
        ]
    }

    #[test]
    fn selectors_in_one_order() {
        // The repository and kind, then the kind, then the repository, for
        // the stream and the label alike, whatever the file's order
        // (the-hosts-selectors-give-a-places-stream-and-label-in-one-order).
        let r = Some("/r");
        let stream = |name: &str, from, at| {
            Some(StreamHeld {
                name: name.into(),
                from,
                selector: Some(at),
                control: None,
            })
        };
        let label = |name: &str, from, at| {
            Some(LabelHeld {
                name: name.into(),
                from,
                selector: Some(at),
            })
        };
        let written = in_one_order();
        let mut reversed = written.clone();
        reversed.reverse();
        for text in [written.concat(), reversed.concat()] {
            let config = HostConfig::parse(&text).unwrap();
            let chore = matching(None, Some("chore"));
            assert_eq!(
                config.stream_for(&folder("/r"), "chore"),
                stream("personal", StreamFrom::HostKind, chore.clone()),
                "the kind's selector before the repository's"
            );
            assert_eq!(
                config.label_for(&folder("/r"), "chore"),
                label("operation", LabelFrom::HostKind, chore)
            );
            assert_eq!(
                config.stream_for(&folder("/r"), "fix"),
                stream("work", StreamFrom::HostRepository, matching(r, None)),
                "the repository and kind's selector gives no stream"
            );
            assert_eq!(
                config.label_for(&folder("/r"), "fix"),
                label(
                    "construction",
                    LabelFrom::HostRepositoryKind,
                    matching(r, Some("fix"))
                )
            );
            assert_eq!(
                config.stream_for(&folder("/r"), "deploy"),
                stream("work", StreamFrom::HostRepository, matching(r, None))
            );
            assert_eq!(
                config.label_for(&folder("/r"), "deploy"),
                label("planning", LabelFrom::HostRepository, matching(r, None)),
                "a repository's selector gives a label too"
            );
        }
        let alone = HostConfig::parse(&in_one_order()[2]).unwrap();
        assert_eq!(
            alone.label_for(&folder("/r"), "fix"),
            label(
                "construction",
                LabelFrom::HostRepositoryKind,
                matching(r, Some("fix"))
            )
        );
        assert_eq!(
            alone.stream_for(&folder("/r"), "fix"),
            None,
            "a selector that gives a label alone gives no stream"
        );
    }

    #[test]
    fn selectors_by_address_else_by_folder() {
        // The address where any selector names it, else the folder, a
        // leading `~` the home
        // (each-place-runs-in-one-stream-that-the-host-declares).
        let acme = RepositoryName {
            address: Some("acme/acme".into()),
            folder: "/r".into(),
        };
        let given = |text: &str, repository: &RepositoryName| {
            HostConfig::parse(text)
                .unwrap()
                .stream_for(repository, "fix")
                .map(|held| (held.name, held.from))
        };
        assert_eq!(
            given(
                &selector("match = { repository = \"acme/acme\" }\nstream = \"work\""),
                &acme
            ),
            Some(("work".into(), StreamFrom::HostRepository))
        );
        assert_eq!(
            given(
                &(selector("match = { repository = \"/r\" }\nstream = \"work\"")
                    + &selector("match = { repository = \"acme/acme\" }\nstream = \"personal\"")),
                &folder("/r")
            ),
            Some(("work".into(), StreamFrom::HostRepository)),
            "a repository with no address by its folder"
        );
        let home = std::env::var("HOME").expect("the home");
        let in_code = RepositoryName {
            address: Some("acme/acme".into()),
            folder: format!("{home}/Code/acme"),
        };
        assert_eq!(
            given(
                &selector("match = { repository = \"~/Code/acme\" }\nstream = \"work\""),
                &in_code
            ),
            Some(("work".into(), StreamFrom::HostRepository)),
            "a file written by folder reads as it did"
        );
        assert_eq!(
            given(
                &(selector("match = { repository = \"acme/acme\" }\nstream = \"work\"")
                    + &selector(
                        "match = { repository = \"/r\", kind = \"fix\" }\nstream = \"personal\""
                    )),
                &acme
            ),
            Some(("work".into(), StreamFrom::HostRepository)),
            "the folder's selector not read where one names the address"
        );
    }

    #[test]
    fn selectors_matched_exactly() {
        // No case folded and no star.
        let config = HostConfig::parse(
            &(selector("match = { repository = \"Acme/acme\" }\nstream = \"work\"")
                + &selector("match = { repository = \"acme/*\" }\nstream = \"personal\"")),
        )
        .unwrap();
        let acme = RepositoryName {
            address: Some("acme/acme".into()),
            folder: "/r".into(),
        };
        assert_eq!(config.stream_for(&acme, "fix"), None);
    }

    /// A selector's match on `repository`, on `kind` or on both.
    fn matching(repository: Option<&str>, kind: Option<&str>) -> SelectorMatch {
        SelectorMatch {
            repository: repository.map(str::to_string),
            kind: kind.map(str::to_string),
        }
    }

    /// One `[[selectors]]` section holding `body`.
    fn selector(body: &str) -> String {
        format!("[[selectors]]\n{body}\n")
    }

    #[test]
    fn selectors_three_read() {
        // Each selector with its match and what it gives, keyed by its
        // match, and none where the file gives none
        // (the-hosts-selectors-give-a-places-stream-and-label-in-one-order).
        let config = HostConfig::parse(
            &[
                selector(
                    "match = { repository = \"boomdrivedev/blueprints\", kind = \"research\" }\n\
                     stream = \"boomdrive-talks\"",
                ),
                selector("match = { kind = \"fix\" }\nlabel = \"operation\""),
                selector(
                    "match = { repository = \"boomdrivedev/blueprints\" }\nstream = \"boomdrive\"",
                ),
            ]
            .concat(),
        )
        .unwrap();
        let held = |at: SelectorMatch, stream: Option<&str>, label: Option<&str>| {
            (
                at.clone(),
                Selector {
                    written: at,
                    stream: stream.map(str::to_string),
                    label: label.map(str::to_string),
                },
            )
        };
        assert_eq!(
            config.selectors,
            BTreeMap::from([
                held(
                    matching(Some("boomdrivedev/blueprints"), Some("research")),
                    Some("boomdrive-talks"),
                    None,
                ),
                held(matching(None, Some("fix")), None, Some("operation")),
                held(
                    matching(Some("boomdrivedev/blueprints"), None),
                    Some("boomdrive"),
                    None,
                ),
            ])
        );
        let blueprints = RepositoryName {
            address: Some("boomdrivedev/blueprints".into()),
            folder: "/b".into(),
        };
        assert_eq!(
            config.stream_for(&blueprints, "research"),
            Some(StreamHeld {
                name: "boomdrive-talks".into(),
                from: StreamFrom::HostRepositoryKind,
                selector: Some(matching(Some("boomdrivedev/blueprints"), Some("research"))),
                control: None,
            })
        );
        let none = HostConfig::parse("[streams.work]\nagents = 2\n").unwrap();
        assert_eq!(none.selectors, BTreeMap::new());
        assert_eq!(none.stream_for(&blueprints, "research"), None);
        assert_eq!(none.label_for(&blueprints, "fix"), None);
    }

    #[test]
    fn selectors_out_of_their_form_are_refused() {
        // Each refusal names the selector by its match as TOML writes it
        // (the-hosts-selectors-give-a-places-stream-and-label-in-one-order).
        let home = std::env::var("HOME").expect("the home");
        let fix = "{ kind = \"fix\" }";
        let a_match = "a selector matches a repository, a kind or both";
        let a_label = "a label is one word of letters, digits, - and _";
        for (text, named) in [
            (
                selector("match = { kind = \"fix\" }\nstream = \"work\"")
                    + &selector("match = { kind = \"fix\" }\nlabel = \"operation\""),
                vec![fix, "two selectors have its match"],
            ),
            (
                selector("match = { repository = \"~/Code/acme\" }\nstream = \"work\"")
                    + &selector(&format!(
                        "match = {{ repository = \"{home}/Code/acme\" }}\nstream = \"personal\""
                    )),
                vec![
                    "{ repository = \"~/Code/acme\" }",
                    "two selectors have its match",
                ],
            ),
            (
                selector("match = {}\nstream = \"work\""),
                vec!["selectors", a_match],
            ),
            (selector("stream = \"work\""), vec!["selectors", a_match]),
            (
                selector("match = \"fix\"\nstream = \"work\""),
                vec!["selectors", a_match],
            ),
            (
                selector("match = { kind = \"fix\" }"),
                vec![fix, "gives no stream and no label"],
            ),
            (
                selector("match = { kind = \"fix\" }\nstream = \"work\"\npriority = 3"),
                vec![fix, "priority"],
            ),
            (
                selector("match = { kind = \"fix\", stage = \"code\" }\nstream = \"work\""),
                vec!["{ kind = \"fix\", stage = \"code\" }", "stage"],
            ),
            (
                "selectors = \"work\"\n".to_string(),
                vec!["selectors", "a list of tables"],
            ),
            (
                "[selectors]\nmatch = { kind = \"fix\" }\n".to_string(),
                vec!["selectors", "a list of tables"],
            ),
            (
                selector("match = { kind = 3 }\nstream = \"work\""),
                vec!["{ kind = 3 }", "match's kind"],
            ),
            (
                selector("match = { repository = \"\" }\nstream = \"work\""),
                vec!["match's repository"],
            ),
            (
                selector("match = { kind = \"fix\" }\nstream = 3"),
                vec![fix, "its stream is 3"],
            ),
            (
                selector("match = { kind = \"fix\" }\nlabel = \"two words\""),
                vec![fix, "its label", a_label],
            ),
            (
                selector("match = { kind = \"fix\" }\nlabel = \"\""),
                vec![fix, "its label", a_label],
            ),
            (
                selector("match = { kind = \"fix\" }\nlabel = \"a.b\""),
                vec![fix, "its label", a_label],
            ),
            (
                selector("match = { kind = \"fix\" }\nlabel = 3"),
                vec![fix, "its label", a_label],
            ),
        ] {
            let refused = HostConfig::parse(&text).unwrap_err();
            for words in named {
                assert!(refused.contains(words), "{text}: {refused}");
            }
        }
        for word in ["operation", "night-ops", "ops_2", "A1"] {
            let text = selector(&format!("match = {{ kind = \"fix\" }}\nlabel = \"{word}\""));
            assert_eq!(
                HostConfig::parse(&text)
                    .unwrap()
                    .label_for(&folder("/r"), "fix")
                    .map(|held| held.name),
                Some(word.to_string())
            );
        }
    }

    #[test]
    fn a_labels_table_holding_a_pool_is_read_with_the_pool_unknown() {
        // The configuration read, the key kept for the start
        // that reads it to refuse.
        let config = HostConfig::parse(
            "[streams.work]\nagents = 5\n\
             [streams.work.labels.operation]\nowed = 1\npool = \"ops\"\npoints = 3\n",
        )
        .unwrap();
        assert_eq!(
            config.streams["work"].labels["operation"],
            Share {
                owed: 1,
                reserved: 0,
                unknown: vec!["points".into(), "pool".into()],
            }
        );
    }

    #[test]
    fn a_labels_share_that_is_no_count_is_refused() {
        // Whole numbers from zero.
        for (text, named) in [
            ("[streams.work.labels.operation]\nowed = -1\n", "owed"),
            (
                "[streams.work.labels.operation]\nreserved = \"one\"\n",
                "reserved",
            ),
            (
                "[streams.work.labels]\noperation = 2\n",
                "streams.work.labels.operation",
            ),
            ("[streams.work]\nlabels = 2\n", "streams.work.labels"),
        ] {
            let refused = HostConfig::parse(text).unwrap_err();
            assert!(refused.contains(named), "{text}: {refused}");
        }
        let config = HostConfig::parse("[streams.work.labels.operation]\nowed = 0\n").unwrap();
        assert_eq!(config.streams["work"].labels["operation"], Share::default());
    }

    #[test]
    fn a_session_in_a_streams_table_and_none_in_an_agents_table() {
        // A stream's session read; a kind's agents table,
        // every stage's or one stage's, gives none as a setting.
        let config = HostConfig::parse(
            "[streams.work]\nsession = \"office\"\n\
             [kinds.fix.agents]\nsession = \"y\"\nmodel = \"opus\"\n\
             [kinds.fix.agents.stages.code]\nsession = \"z\"\n\
             [repos.\"/r\".kinds.fix.agents]\nsession = \"y\"\n",
        )
        .unwrap();
        assert_eq!(config.streams["work"].session.as_deref(), Some("office"));
        let fix = &config.kinds["fix"];
        assert_eq!(fix.every_stage.session, None);
        assert_eq!(
            fix.every_stage
                .model
                .as_ref()
                .and_then(flume_seams::PerProgram::one),
            Some("opus")
        );
        assert_eq!(fix.stages["code"], Settings::default());
        assert_eq!(config.repos["/r"]["fix"].every_stage, Settings::default());
        let refused = HostConfig::parse("[streams.work]\nsession = 3\n").unwrap_err();
        assert!(refused.contains("session"), "{refused}");
    }

    #[test]
    fn a_name_that_no_event_could_hold_refuses_no_file() {
        // A session, a stream, a pool and an account of such a name are read
        // as they are written, since only what uses one is refused, where a
        // stream or an account is taken for a start.
        let long = "w".repeat(201);
        let text = format!(
            "[streams.{long}]\nagents = 1\n[streams.work]\nsession = \"/tmp/a\"\npool = {long:?}\n\
             [pools.{long}]\nstrategy = \"fill-first\"\n\
             accounts = [{{ name = {long:?}, program = \"agent\" }}]\n"
        );
        let config = HostConfig::parse(&text).expect("the file");
        assert!(config.streams.contains_key(&long));
        assert_eq!(config.streams["work"].session.as_deref(), Some("/tmp/a"));
        assert_eq!(config.pools[&long].accounts[0].name, long);
    }

    #[test]
    fn a_kinds_session_and_a_stages_read_with_each_other_key_unknown() {
        // The sessions read, each other key kept for the start
        // that reads its table to refuse.
        let config = HostConfig::parse(
            "[streams.work.kinds.research]\nsession = \"work-design\"\nlabel = \"inception\"\n\
             [streams.work.kinds.release.stages.review]\nsession = \"work-review\"\npool = \"work\"\n",
        )
        .unwrap();
        assert_eq!(
            config.streams["work"].kinds,
            BTreeMap::from([
                (
                    "release".to_string(),
                    KindSessions {
                        session: None,
                        stages: BTreeMap::from([(
                            "review".to_string(),
                            StageSession {
                                session: Some("work-review".into()),
                                unknown: vec!["pool".into()],
                            }
                        )]),
                        unknown: vec![],
                    }
                ),
                (
                    "research".to_string(),
                    KindSessions {
                        session: Some("work-design".into()),
                        stages: BTreeMap::new(),
                        unknown: vec!["label".into()],
                    }
                ),
            ])
        );
        assert_eq!(config.streams["default"].kinds, BTreeMap::new());
    }

    #[test]
    fn a_session_that_is_no_word() {
        // A kind's or a stage's `session` no string, or its tables no
        // tables, refused naming the table and the key.
        let refused =
            HostConfig::parse("[streams.work.kinds.research]\nsession = 3\n").unwrap_err();
        assert_eq!(
            refused,
            "[streams.work.kinds.research] session is not a string"
        );
        for (text, table, key) in [
            (
                "[streams.work.kinds.release.stages.review]\nsession = true\n",
                "streams.work.kinds.release.stages.review",
                "session",
            ),
            (
                "[streams.work.kinds.release]\nstages = 3\n",
                "streams.work.kinds.release",
                "stages",
            ),
            (
                "[streams.work.kinds.release.stages]\nreview = \"work-review\"\n",
                "streams.work.kinds.release.stages",
                "review",
            ),
            (
                "[streams.work.kinds]\nresearch = \"work-design\"\n",
                "streams.work.kinds",
                "research",
            ),
            ("[streams.work]\nkinds = 3\n", "streams.work", "kinds"),
        ] {
            let refused = HostConfig::parse(text).unwrap_err();
            assert!(
                refused.contains(table) && refused.contains(key),
                "{text}: {refused}"
            );
        }
    }

    #[test]
    fn labels_sessions_and_a_kinds_label_set_locally() {
        // Each a key the local layer may set, and
        // a label's pool one it may not.
        let config = HostConfig::layers(
            &format!(
                "{WORK}[streams.work.labels.operation]\nowed = 1\n{}",
                selector("match = { kind = \"research\" }\nlabel = \"inception\"")
            ),
            Some(&format!(
                "[streams.work]\nsession = \"office\"\n\
                 [streams.work.labels.operation]\nowed = 3\n{}",
                selector("match = { kind = \"research\" }\nlabel = \"operation\"")
            )),
        )
        .unwrap();
        assert_eq!(config.configuration.local, LocalLayer::Taken);
        let work = &config.streams["work"];
        assert_eq!(work.session.as_deref(), Some("office"));
        assert_eq!(work.labels["operation"].owed, 3);
        assert_eq!(work.agents, Some(6));
        assert_eq!(
            config
                .label_for(&folder("/r"), "research")
                .map(|held| held.name),
            Some("operation".into())
        );
        assert_eq!(
            value_at(&config, "streams.work.labels.operation.owed"),
            Some(("3".into(), ConfigLayer::Local))
        );
        assert_eq!(
            value_at(&config, "selectors[{ kind = \"research\" }].label"),
            Some(("\"operation\"".into(), ConfigLayer::Local))
        );
        let config = HostConfig::layers(
            WORK,
            Some("[streams.work.labels.operation]\nowed = 1\npool = \"ops\"\n"),
        )
        .unwrap();
        assert_eq!(
            config.configuration.local,
            LocalLayer::NotTaken {
                keys: vec!["streams.work.labels.operation.pool".into()],
                fault: None,
            }
        );
        let config = HostConfig::layers(
            WORK,
            Some(&selector(
                "match = { kind = \"fix\" }\nlabel = \"two words\"",
            )),
        )
        .unwrap();
        let LocalLayer::NotTaken { keys, fault } = &config.configuration.local else {
            panic!("a label that is no word taken");
        };
        assert!(keys.is_empty());
        assert!(
            fault.as_deref().is_some_and(
                |fault| fault.contains("{ kind = \"fix\" }") && fault.contains("label")
            ),
            "{fault:?}"
        );
    }

    #[test]
    fn a_labels_reserve_and_keep_free_are_read_unknown() {
        // No words of a label's table, read with no alias and kept for the
        // start that reads them to refuse
        // (a-label-is-a-share-of-its-streams-agents-and-nothing-more).
        let config = HostConfig::parse(
            "[streams.work]\nagents = 5\n\
             [streams.work.labels.operation]\nreserve = 2\nkeep_free = 1\n",
        )
        .unwrap();
        assert_eq!(
            config.streams["work"].labels["operation"],
            Share {
                owed: 0,
                reserved: 0,
                unknown: vec!["keep_free".into(), "reserve".into()],
            }
        );
    }

    #[test]
    fn a_local_label_reserve_is_not_taken() {
        // A label's `owed` and `reserved` are the local
        // layer's keys, and `reserve` is none of them.
        let config =
            HostConfig::layers(WORK, Some("[streams.work.labels.operation]\nreserve = 3\n"))
                .unwrap();
        assert_eq!(
            config.configuration.local,
            LocalLayer::NotTaken {
                keys: vec!["streams.work.labels.operation.reserve".into()],
                fault: None,
            }
        );
        assert!(config.streams["work"].labels.is_empty());
        let config = HostConfig::layers(
            WORK,
            Some("[streams.work.labels.operation]\nowed = 3\nreserved = 1\n"),
        )
        .unwrap();
        assert_eq!(config.configuration.local, LocalLayer::Taken);
        assert_eq!(
            config.streams["work"].labels["operation"],
            Share {
                owed: 3,
                reserved: 1,
                unknown: vec![],
            }
        );
        for key in ["owed", "reserved"] {
            assert_eq!(
                value_at(&config, &format!("streams.work.labels.operation.{key}"))
                    .map(|(_, layer)| layer),
                Some(ConfigLayer::Local),
                "{key}"
            );
        }
    }

    #[test]
    fn a_kinds_session_and_a_stages_set_locally() {
        // Each a key the local layer may set, kept with
        // its layer.
        let config = HostConfig::layers(
            &format!("{WORK}[streams.work.kinds.research]\nsession = \"work-design\"\n"),
            Some(
                "[streams.work.kinds.research]\nsession = \"work-research\"\n\
                 [streams.work.kinds.release.stages.review]\nsession = \"work-review\"\n",
            ),
        )
        .unwrap();
        assert_eq!(config.configuration.local, LocalLayer::Taken);
        let work = &config.streams["work"];
        assert_eq!(
            work.kinds["research"].session.as_deref(),
            Some("work-research")
        );
        assert_eq!(
            work.kinds["release"].stages["review"].session.as_deref(),
            Some("work-review")
        );
        assert_eq!(work.agents, Some(6));
        assert_eq!(
            value_at(&config, "streams.work.kinds.research.session"),
            Some(("\"work-research\"".into(), ConfigLayer::Local))
        );
        assert_eq!(
            value_at(&config, "streams.work.kinds.release.stages.review.session"),
            Some(("\"work-review\"".into(), ConfigLayer::Local))
        );
    }

    #[test]
    fn a_kinds_table_key_the_local_layer_cannot_set() {
        // A kind's or a stage's table holding any key but its
        // session, set locally, is a key the local layer may not set.
        for (local, key) in [
            (
                "[streams.work.kinds.research]\nlabel = \"inception\"\n",
                "streams.work.kinds.research.label",
            ),
            (
                "[streams.work.kinds.release.stages.review]\npool = \"work\"\n",
                "streams.work.kinds.release.stages.review.pool",
            ),
        ] {
            let config = HostConfig::layers(WORK, Some(local)).unwrap();
            assert_eq!(
                config.configuration.local,
                LocalLayer::NotTaken {
                    keys: vec![key.into()],
                    fault: None,
                },
                "{local}"
            );
            assert_eq!(config.streams["work"].kinds, BTreeMap::new(), "{local}");
        }
    }

    #[test]
    fn two_streams_declared() {
        let config = HostConfig::parse(
            "[host]\nagents = 8\n\
             [streams.work]\nagents = 5\npriority = 10\npool = \"work\"\n\
             [streams.personal]\nagents = 3\n\
             [pools.work]\nstrategy = \"fill-first\"\naccounts = [{ name = \"w\", program = \"agent\" }]\n",
        )
        .unwrap();
        assert_eq!(
            config.streams,
            BTreeMap::from([
                ("default".to_string(), Stream::default()),
                (
                    "personal".to_string(),
                    Stream {
                        agents: Some(3),
                        priority: 0,
                        pool: None,
                        ..Stream::default()
                    }
                ),
                (
                    "work".to_string(),
                    Stream {
                        agents: Some(5),
                        priority: 10,
                        pool: Some("work".into()),
                        ..Stream::default()
                    }
                ),
            ]),
            "personal at priority zero, and default held by the host's eight alone"
        );
    }

    #[test]
    fn no_streams() {
        let config = HostConfig::parse("[host]\nagents = 2\n").unwrap();
        assert_eq!(
            config.streams,
            BTreeMap::from([("default".to_string(), Stream::default())])
        );
        assert_eq!(config.stream_for(&folder("/r"), "fix"), None);
        assert_eq!(config.pool_for("default"), None);
    }

    #[test]
    fn the_default_stream_states_its_own() {
        let config = HostConfig::parse("[streams.default]\nagents = 2\npriority = -1\n").unwrap();
        assert_eq!(
            config.streams,
            BTreeMap::from([(
                "default".to_string(),
                Stream {
                    agents: Some(2),
                    priority: -1,
                    pool: None,
                    ..Stream::default()
                }
            )])
        );
    }

    #[test]
    fn the_streams_pool_before_the_hosts() {
        let config = HostConfig::parse(
            "[host]\npool = \"personal\"\n\
             [streams.work]\npool = \"work\"\n[streams.personal]\n\
             [pools.work]\nstrategy = \"fill-first\"\naccounts = [{ name = \"w\", program = \"agent\" }]\n\
             [pools.personal]\nstrategy = \"least-busy\"\naccounts = [{ name = \"p\", program = \"agent\" }]\n",
        )
        .unwrap();
        let pool = |stream| config.pool_for(stream).unwrap();
        assert_eq!(
            pool("work"),
            PoolNamed {
                name: "work".into(),
                from: PoolFrom::Stream,
            }
        );
        for stream in ["personal", "default"] {
            assert_eq!(
                pool(stream),
                PoolNamed {
                    name: "personal".into(),
                    from: PoolFrom::Host,
                }
            );
        }
    }

    #[test]
    fn a_configuration_that_refuses_names_the_key() {
        let account = "accounts = [{ name = \"w\", program = \"agent\" }]";
        for (text, named) in [
            ("[streams.work]\npool = \"missing\"\n".to_string(), "missing"),
            ("[host]\npool = \"missing\"\n".to_string(), "missing"),
            (
                format!("[pools.work]\nstrategy = \"round-robin\"\n{account}\n"),
                "round-robin",
            ),
            (format!("[pools.work]\n{account}\n"), "strategy"),
            ("[pools.work]\nstrategy = \"fill-first\"\n".to_string(), "accounts"),
            (
                "[pools.work]\nstrategy = \"fill-first\"\naccounts = []\n".to_string(),
                "accounts",
            ),
            (
                "[pools.work]\nstrategy = \"fill-first\"\naccounts = [{ name = \"w\", program = \"agent\" }, { name = \"w\", program = \"agent\" }]\n".to_string(),
                "second account",
            ),
            (
                "[pools.work]\nstrategy = \"fill-first\"\naccounts = [{ program = \"agent\" }]\n".to_string(),
                "name",
            ),
            (
                "[pools.work]\nstrategy = \"fill-first\"\naccounts = [{ name = \"w\" }]\n".to_string(),
                "program",
            ),
            (
                "[pools.work]\nstrategy = \"fill-first\"\naccounts = [{ name = \"w\", program = \"agent\", agents = 0 }]\n".to_string(),
                "agents",
            ),
            (
                "[pools.work]\nstrategy = \"fill-first\"\naccounts = [{ name = \"w\", program = \"agent\", env = { A = 1 } }]\n".to_string(),
                "env.A",
            ),
            ("[streams.work]\nagents = -2\n".to_string(), "agents"),
            ("[streams.work]\nagents = \"five\"\n".to_string(), "agents"),
            ("[streams.work]\npriority = \"high\"\n".to_string(), "priority"),
            ("[streams.work]\nshare = 3\n".to_string(), "share"),
            ("[repos.\"/r\"]\nstream = 3\n".to_string(), "stream"),
            ("[kinds.fix]\nstream = 3\n".to_string(), "stream"),
        ] {
            let refused = HostConfig::parse(&text).unwrap_err();
            assert!(refused.contains(named), "{text}: {refused}");
        }
    }

    /// A most-left pool: its strategy and its threshold, an account naming
    /// no reading, and one whose `usage` names the host's reading of it,
    /// kept as written
    /// (an-account-past-its-threshold-takes-no-new-start,
    /// an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).
    #[test]
    fn a_most_left_pool() {
        let config = HostConfig::parse(
            "[pools.work]\nstrategy = \"most-left\"\nthreshold = 85\n\
             accounts = [{ name = \"work-1\", program = \"agent\" },\n\
             { name = \"work-2\", program = \"agent\", usage = \"~/.local/state/usage/work-2.json\" }]\n",
        )
        .unwrap();
        let work = &config.pools["work"];
        assert_eq!(work.strategy, Strategy::MostLeft);
        assert_eq!(work.threshold, Some(85));
        assert_eq!(
            work.accounts,
            vec![
                Account {
                    name: "work-1".into(),
                    program: "agent".into(),
                    env: BTreeMap::new(),
                    agents: None,
                    usage: None,
                },
                Account {
                    name: "work-2".into(),
                    program: "agent".into(),
                    env: BTreeMap::new(),
                    agents: None,
                    usage: Some("~/.local/state/usage/work-2.json".into()),
                },
            ]
        );
        for threshold in [1, 100] {
            let config = HostConfig::parse(&format!(
                "[pools.work]\nstrategy = \"least-busy\"\nthreshold = {threshold}\n\
                 accounts = [{{ name = \"w\", program = \"agent\" }}]\n"
            ))
            .unwrap();
            assert_eq!(config.pools["work"].threshold, Some(threshold));
        }
    }

    /// An account's `usage` that is empty or no string is refused naming
    /// the account and the key, and one that names a path is given as
    /// `<set>` among the values, never as written
    /// (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).
    #[test]
    fn an_accounts_usage() {
        for (usage, words) in [
            ("\"\"", "[pools.work.accounts[0]] usage is empty"),
            ("7", "[pools.work.accounts[0]] usage is not a string"),
        ] {
            let text = format!(
                "[pools.work]\nstrategy = \"fill-first\"\n\
                 accounts = [{{ name = \"work-1\", program = \"agent\", usage = {usage} }}]\n"
            );
            assert_eq!(HostConfig::parse(&text).unwrap_err(), words, "{text}");
        }
        let config = HostConfig::layers(
            "[pools.work]\nstrategy = \"fill-first\"\n\
             accounts = [{ name = \"work-1\", program = \"agent\", usage = \"~/.local/state/usage/work-1.json\" }]\n",
            None,
        )
        .unwrap();
        let values: Vec<(&str, &str)> = config
            .configuration
            .values
            .iter()
            .map(|value| (value.key.as_str(), value.value.as_str()))
            .collect();
        assert!(
            values.contains(&("pools.work.accounts[0].usage", SET)),
            "{values:?}"
        );
        assert!(
            !values
                .iter()
                .any(|(_, value)| value.contains("usage/work-1")),
            "the path in {values:?}"
        );
    }

    /// A threshold and a strategy that refuse: each names its key, and the
    /// strategy's words name all three.
    #[test]
    fn a_threshold_and_a_strategy_that_refuse() {
        let account = "accounts = [{ name = \"w\", program = \"agent\" }]";
        for (text, words) in [
            (
                format!("[pools.work]\nstrategy = \"fill-first\"\nthreshold = 0\n{account}\n"),
                "[pools.work] threshold is not a whole percentage from 1 to 100",
            ),
            (
                format!("[pools.work]\nstrategy = \"fill-first\"\nthreshold = 101\n{account}\n"),
                "[pools.work] threshold is not a whole percentage from 1 to 100",
            ),
            (
                format!("[pools.work]\nstrategy = \"fill-first\"\nthreshold = \"90%\"\n{account}\n"),
                "[pools.work] threshold is not a whole percentage from 1 to 100",
            ),
            (
                format!("[pools.work]\nstrategy = \"fill-first\"\nthreshold = 90.5\n{account}\n"),
                "[pools.work] threshold is not a whole percentage from 1 to 100",
            ),
            (
                format!("[pools.work]\nstrategy = \"round-robin\"\n{account}\n"),
                "[pools.work] strategy is round-robin, where a pool's strategy is fill-first, least-busy or most-left",
            ),
        ] {
            assert_eq!(HostConfig::parse(&text).unwrap_err(), words, "{text}");
        }
    }

    /// A pool's threshold is the managed layer's alone: a local layer
    /// setting it is not taken
    /// (the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it).
    #[test]
    fn a_threshold_is_the_managed_layers() {
        let managed = "[pools.work]\nstrategy = \"most-left\"\nthreshold = 85\n\
             accounts = [{ name = \"w\", program = \"agent\" }]\n";
        let config = HostConfig::layers(managed, None).unwrap();
        let values: Vec<(&str, &str)> = config
            .configuration
            .values
            .iter()
            .map(|value| (value.key.as_str(), value.value.as_str()))
            .collect();
        for value in [
            ("pools.work.strategy", "\"most-left\""),
            ("pools.work.threshold", "85"),
        ] {
            assert!(values.contains(&value), "{value:?} in {values:?}");
        }
        for local in [
            "[pools.work]\nthreshold = 50\n",
            "[pools.work]\nstrategy = \"most-left\"\nthreshold = 50\n\
             accounts = [{ name = \"w\", program = \"agent\" }]\n",
        ] {
            let config = HostConfig::layers(managed, Some(local)).unwrap();
            assert_eq!(
                config.configuration.local,
                LocalLayer::NotTaken {
                    keys: vec!["pools.work".into()],
                    fault: None,
                },
                "{local}"
            );
            assert_eq!(config.pools["work"].threshold, Some(85));
        }
    }

    /// A stream's threshold: 1, 60 and 100 each read, none where the
    /// stream gives none
    /// (a-stream-may-hold-its-own-threshold-below-its-pools).
    #[test]
    fn a_streams_threshold() {
        for threshold in [1, 60, 100] {
            let config = HostConfig::parse(&format!(
                "[streams.vpp]\npool = \"weyland\"\nthreshold = {threshold}\n\
                 [streams.weyland]\npool = \"weyland\"\n\
                 [pools.weyland]\nstrategy = \"fill-first\"\n\
                 accounts = [{{ name = \"work-1\", program = \"agent\" }}]\n"
            ))
            .unwrap();
            assert_eq!(config.streams["vpp"].threshold, Some(threshold));
            assert_eq!(config.streams["weyland"].threshold, None);
        }
    }

    /// A stream's threshold that refuses names its key and that it is not
    /// a whole percentage from 1 to 100, in a pool's words
    /// (a-stream-may-hold-its-own-threshold-below-its-pools).
    #[test]
    fn a_streams_threshold_that_refuses() {
        for threshold in ["0", "101", "\"60%\"", "60.5"] {
            let text = format!("[streams.vpp]\nthreshold = {threshold}\n");
            assert_eq!(
                HostConfig::parse(&text).unwrap_err(),
                "[streams.vpp] threshold is not a whole percentage from 1 to 100",
                "{text}"
            );
        }
    }

    /// A stream's threshold is the managed layer's alone: a local layer
    /// setting it is not taken, and the key not taken is named
    /// (the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it,
    /// a-stream-may-hold-its-own-threshold-below-its-pools).
    #[test]
    fn a_streams_threshold_set_locally() {
        let managed = "[streams.vpp]\nthreshold = 60\n";
        let config = HostConfig::layers(managed, Some("[streams.vpp]\nthreshold = 80\n")).unwrap();
        assert_eq!(
            config.configuration.local,
            LocalLayer::NotTaken {
                keys: vec!["streams.vpp.threshold".into()],
                fault: None,
            }
        );
        assert_eq!(config.streams["vpp"].threshold, Some(60));
        let values: Vec<(&str, &str, ConfigLayer)> = config
            .configuration
            .values
            .iter()
            .map(|value| (value.key.as_str(), value.value.as_str(), value.layer))
            .collect();
        assert!(
            values.contains(&("streams.vpp.threshold", "60", ConfigLayer::Managed)),
            "{values:?}"
        );
    }

    #[test]
    fn a_bound_that_is_no_count_is_refused() {
        assert!(HostConfig::parse("[host]\nagents = -1\n").is_err());
        assert!(HostConfig::parse("[host]\nagents = \"two\"\n").is_err());
    }

    #[test]
    fn a_hosts_bound_of_zero_is_refused() {
        // The host's bound is a whole number from 1,
        // as a stream's and an account's are.
        let refused = HostConfig::parse("[host]\nagents = 0\n").unwrap_err();
        assert!(
            refused.contains("[host] agents") && refused.contains("from 1"),
            "{refused}"
        );
        assert_eq!(
            HostConfig::parse("[host]\nagents = 1\n").unwrap().agents,
            Some(1)
        );
    }

    /// A managed layer giving `work` six agents and the pool `work`.
    const WORK: &str = "[streams.work]\nagents = 6\npool = \"work\"\n\
         [pools.work]\nstrategy = \"fill-first\"\n\
         accounts = [{ name = \"w\", program = \"agent\", env = { AGENT_HOME = \"~/.agent-w\" } }]\n";

    /// The configuration's value at `key`, with its layer.
    fn value_at(config: &HostConfig, key: &str) -> Option<(String, ConfigLayer)> {
        config
            .configuration
            .values
            .iter()
            .find(|value| value.key == key)
            .map(|value| (value.value.clone(), value.layer))
    }

    #[test]
    fn a_streams_bound_and_priority_set_locally() {
        // The local layer's three agents and priority 30 over
        // the managed layer's six, the pool the managed layer's.
        let config =
            HostConfig::layers(WORK, Some("[streams.work]\nagents = 3\npriority = 30\n")).unwrap();
        assert_eq!(config.configuration.local, LocalLayer::Taken);
        let work = &config.streams["work"];
        assert_eq!(
            (work.agents, work.priority, work.pool.as_deref()),
            (Some(3), 30, Some("work"))
        );
        assert_eq!(
            value_at(&config, "streams.work.agents"),
            Some(("3".into(), ConfigLayer::Local))
        );
        assert_eq!(
            value_at(&config, "streams.work.priority"),
            Some(("30".into(), ConfigLayer::Local))
        );
        assert_eq!(
            value_at(&config, "streams.work.pool"),
            Some(("\"work\"".into(), ConfigLayer::Managed))
        );
        assert_eq!(config.configuration.passed_over, vec![]);
    }

    #[test]
    fn a_kinds_settings_key_by_key() {
        // The local model, the managed instructions.
        let config = HostConfig::layers(
            "[kinds.change.agents]\nmodel = \"opus\"\ninstructions = \"be brief\"\n",
            Some("[kinds.change.agents]\nmodel = \"sonnet\"\n"),
        )
        .unwrap();
        let change = &config.kinds["change"].every_stage;
        assert_eq!(
            change.model.as_ref().and_then(flume_seams::PerProgram::one),
            Some("sonnet")
        );
        assert_eq!(change.instructions.as_deref(), Some("be brief"));
        assert_eq!(
            value_at(&config, "kinds.change.agents.model"),
            Some(("\"sonnet\"".into(), ConfigLayer::Local))
        );
        assert_eq!(
            value_at(&config, "kinds.change.agents.instructions"),
            Some(("\"be brief\"".into(), ConfigLayer::Managed))
        );
    }

    #[test]
    fn an_effort_for_every_agent_set_locally() {
        // The local layer's effort for every agent over
        // the managed layer's, the configuration naming the local layer
        // as where it came from.
        let config = HostConfig::layers(
            "[agents]\neffort = \"medium\"\nmodel = \"opus\"\n",
            Some("[agents]\neffort = \"high\"\n"),
        )
        .unwrap();
        assert_eq!(
            config
                .every_agent
                .effort
                .as_ref()
                .and_then(flume_seams::PerProgram::one),
            Some("high")
        );
        assert_eq!(
            config
                .every_agent
                .model
                .as_ref()
                .and_then(flume_seams::PerProgram::one),
            Some("opus")
        );
        assert_eq!(
            value_at(&config, "agents.effort"),
            Some(("\"high\"".into(), ConfigLayer::Local))
        );
        assert_eq!(config.configuration.passed_over, vec![]);
    }

    #[test]
    fn one_stages_settings_and_a_mode_each_taken_whole() {
        // A stage's model under `stages`, and a mode's
        // table of programs one unit, replacing the managed one whole.
        let config = HostConfig::layers(
            "[kinds.fix.agents]\nmode = { agent = \"careful\", other = \"wide\" }\n\
             [kinds.fix.agents.stages.code]\nmodel = \"opus\"\ninstructions = \"test first\"\n",
            Some(
                "[kinds.fix.agents]\nmode = { agent = \"edits\" }\n\
                 [kinds.fix.agents.stages.code]\nmodel = \"sonnet\"\n",
            ),
        )
        .unwrap();
        let fix = &config.kinds["fix"];
        assert_eq!(
            fix.every_stage.mode,
            Some(ModeSetting::Programs(BTreeMap::from([(
                "agent".to_string(),
                "edits".to_string()
            )]))),
            "the managed table's other program goes with it"
        );
        assert_eq!(
            fix.stages["code"]
                .model
                .as_ref()
                .and_then(flume_seams::PerProgram::one),
            Some("sonnet")
        );
        assert_eq!(
            fix.stages["code"].instructions.as_deref(),
            Some("test first")
        );
        assert_eq!(
            value_at(&config, "kinds.fix.agents.mode"),
            Some(("{ agent = \"edits\" }".into(), ConfigLayer::Local)),
            "a unit given whole"
        );
        assert_eq!(
            value_at(&config, "kinds.fix.agents.stages.code.instructions"),
            Some(("\"test first\"".into(), ConfigLayer::Managed))
        );
    }

    #[test]
    fn no_local_file() {
        // The managed layer alone, every value its own.
        let config = HostConfig::layers(WORK, None).unwrap();
        assert_eq!(config.configuration.local, LocalLayer::NoFile);
        assert_eq!(config.streams["work"].agents, Some(6));
        assert!(!config.configuration.values.is_empty());
        assert!(config
            .configuration
            .values
            .iter()
            .all(|value| value.layer == ConfigLayer::Managed));
    }

    #[test]
    fn every_value_as_toml_writes_it_and_no_variables() {
        // An array of tables by index, an account's
        // variables `<set>`, a pin's list as written.
        let config = HostConfig::layers(
            &format!("[host]\nagents = 8\npin = [\"streams.work.agents\"]\n{WORK}"),
            None,
        )
        .unwrap();
        let values: Vec<(&str, &str)> = config
            .configuration
            .values
            .iter()
            .map(|value| (value.key.as_str(), value.value.as_str()))
            .collect();
        for value in [
            ("host.agents", "8"),
            ("host.pin", "[\"streams.work.agents\"]"),
            ("streams.work.agents", "6"),
            ("pools.work.strategy", "\"fill-first\""),
            ("pools.work.accounts[0].name", "\"w\""),
            ("pools.work.accounts[0].program", "\"agent\""),
            ("pools.work.accounts[0].env.AGENT_HOME", SET),
        ] {
            assert!(values.contains(&value), "{value:?} in {values:?}");
        }
        assert!(
            !values.iter().any(|(_, value)| value.contains(".agent-w")),
            "a variable's value in {values:?}"
        );
    }

    #[test]
    fn words_give_no_part_of_a_value_that_holds_another() {
        // Two own settings, one the start of the other, in each order
        // (no-tool-repeats-a-secret-or-a-private-name).
        let (short, long) = ("blue-kettle", "blue-kettle-on-the-hob");
        for (first, second) in [(short, long), (long, short)] {
            let table: Table =
                toml::from_str(&format!("a = \"{first}\"\nb = \"{second}\"")).unwrap();
            let path = ["agents", "programs", "agent", "settings"];
            assert_eq!(
                without_secrets(
                    format!("no {first}, no {second}"),
                    &path,
                    &Value::Table(table)
                ),
                format!("no {SET}, no {SET}")
            );
        }
    }

    #[test]
    fn an_own_setting_shaped_as_a_credential_is_given_as_set() {
        // An own setting's value is given as written where it is not
        // shaped as a credential, and as `<set>` where it is, at any depth
        // and under any agents table
        // (a-programs-own-settings-are-given-under-its-name-and-taken-whole-for-each-key).
        let config = HostConfig::layers(
            "[agents.programs.agent.settings]
             line = \"~/bin/line $HOME\"
             status = { command = \"run --key sk-a1B2c3D4e5F6g7H8i9J0\" }
             [kinds.fix.agents.programs.agent.settings]
             headers = { Authorization = \"Bearer abc\" }
",
            None,
        )
        .unwrap();
        assert_eq!(
            value_at(&config, "agents.programs.agent.settings.line"),
            Some(("\"~/bin/line $HOME\"".into(), ConfigLayer::Managed))
        );
        for key in [
            "agents.programs.agent.settings.status",
            "kinds.fix.agents.programs.agent.settings.headers",
        ] {
            assert_eq!(
                value_at(&config, key).map(|(value, _)| value),
                Some(SET.to_string()),
                "{key}"
            );
        }
        assert!(
            !config
                .configuration
                .values
                .iter()
                .any(|value| value.value.contains("a1B2") || value.value.contains("abc")),
            "a credential among {:?}",
            config.configuration.values
        );
    }

    #[test]
    fn a_local_file_that_sets_a_pool() {
        // No key of it taken, its pool named.
        let config = HostConfig::layers(
            WORK,
            Some(
                "[streams.work]\nagents = 3\n\
                 [pools.work]\nstrategy = \"least-busy\"\n\
                 accounts = [{ name = \"local\", program = \"agent\" }]\n",
            ),
        )
        .unwrap();
        assert_eq!(
            config.configuration.local,
            LocalLayer::NotTaken {
                keys: vec!["pools.work".into()],
                fault: None,
            }
        );
        assert_eq!(config.streams["work"].agents, Some(6));
        assert_eq!(config.pools["work"].strategy, Strategy::FillFirst);
        assert!(config
            .configuration
            .values
            .iter()
            .all(|value| value.layer == ConfigLayer::Managed));
    }

    #[test]
    fn a_streams_pool_set_locally() {
        // A stream's pool is the managed layer's alone.
        let config =
            HostConfig::layers(WORK, Some("[streams.work]\npool = \"personal\"\n")).unwrap();
        assert_eq!(
            config.configuration.local,
            LocalLayer::NotTaken {
                keys: vec!["streams.work.pool".into()],
                fault: None,
            }
        );
        assert_eq!(config.streams["work"].pool.as_deref(), Some("work"));
    }

    #[test]
    fn the_keys_and_none() {
        // A stream's multiplexer, view and terminal app its
        // own, else the host's, else the default; its title its own, the
        // core naming it by its name where none, which status gives
        // through the binary in commands.rs's the_keys_and_none_in_status.
        let config = HostConfig::parse(
            "[host]\nmultiplexer = \"mux\"\nterminal_app = \"app-window\"\n\
             [streams.office]\nterminal_app = \"terminal\"\ntitle = \"Office Agents\"\n\
             [streams.personal]\n",
        )
        .unwrap();
        let held = |profile: &str, from| ProfileHeld {
            profile: profile.into(),
            from,
        };
        let neither = ViewHeld {
            view: View::Terminal,
            from: NamedBy::Neither,
        };
        assert_eq!(
            config.display_for("office"),
            StreamDisplay {
                multiplexer: held("mux", NamedBy::Host),
                view: neither.clone(),
                terminal_app: held("terminal", NamedBy::Stream),
            }
        );
        assert_eq!(
            config.streams["office"].title.as_deref(),
            Some("Office Agents")
        );
        assert_eq!(
            config.display_for("personal"),
            StreamDisplay {
                multiplexer: held("mux", NamedBy::Host),
                view: neither,
                terminal_app: held("app-window", NamedBy::Host),
            }
        );
        assert_eq!(config.streams["personal"].title, None);
        let config = HostConfig::parse(
            "[host]\nview = \"app\"\n[streams.work]\nmultiplexer = \"mux\"\nview = \"terminal\"\n",
        )
        .unwrap();
        let work = config.display_for("work");
        assert_eq!(work.multiplexer, held("mux", NamedBy::Stream));
        assert_eq!(
            work.view,
            ViewHeld {
                view: View::Terminal,
                from: NamedBy::Stream,
            }
        );
        assert_eq!(
            config.display_for("default"),
            StreamDisplay {
                multiplexer: held(PRINTED, NamedBy::Neither),
                view: ViewHeld {
                    view: View::App,
                    from: NamedBy::Host,
                },
                terminal_app: held(PRINTED, NamedBy::Neither),
            }
        );
    }

    #[test]
    fn the_word_written_before() {
        // `[host] terminal` read as `[host] multiplexer`, and both
        // refused naming both.
        let config = HostConfig::parse("[host]\nterminal = \"mux\"\n").unwrap();
        assert_eq!(config.display_for("default").multiplexer.profile, "mux");
        assert_eq!(
            config.display_for("default").multiplexer.from,
            NamedBy::Host
        );
        let config = HostConfig::parse("[host]\nmultiplexer = \"mux\"\n").unwrap();
        assert_eq!(config.terminal.as_deref(), Some("mux"));
        let refused = HostConfig::parse("[host]\nterminal = \"mux\"\nmultiplexer = \"printed\"\n")
            .unwrap_err();
        assert!(
            refused.contains("terminal") && refused.contains("multiplexer"),
            "{refused}"
        );
        let refused = HostConfig::parse("[host]\nmultiplexer = 3\n").unwrap_err();
        assert!(refused.contains("[host] multiplexer"), "{refused}");
    }

    #[test]
    fn a_view_no_word_names() {
        // A view is terminal or app, the key and both values named.
        let refused = HostConfig::parse("[streams.work]\nview = \"tab\"\n").unwrap_err();
        assert!(
            refused.contains("[streams.work] view")
                && refused.contains("\"tab\"")
                && refused.contains("terminal or app"),
            "{refused}"
        );
        let refused = HostConfig::parse("[host]\nview = 1\n").unwrap_err();
        assert!(refused.contains("[host] view"), "{refused}");
    }

    #[test]
    fn a_title_that_is_no_text() {
        // A stream's title is a text, and its terminal app and
        // multiplexer names.
        for text in [
            "[streams.work]\ntitle = 3\n",
            "[streams.work]\nterminal_app = 3\n",
            "[streams.work]\nmultiplexer = true\n",
            "[host]\nterminal_app = []\n",
        ] {
            let key = text.lines().nth(1).unwrap().split(' ').next().unwrap();
            let refused = HostConfig::parse(text).unwrap_err();
            assert!(refused.contains(key), "{text}: {refused}");
        }
        let refused = HostConfig::parse("[streams.work]\ntitle = 3\n").unwrap_err();
        assert!(refused.contains("[streams.work] title"), "{refused}");
    }

    #[test]
    fn a_streams_multiplexer_set_locally() {
        // A stream's multiplexer a key the local layer may
        // set, kept with its layer.
        let config = HostConfig::layers(
            "[host]\nmultiplexer = \"mux\"\n[streams.trial]\nmultiplexer = \"printed\"\n",
            Some("[streams.trial]\nmultiplexer = \"mux\"\n"),
        )
        .unwrap();
        assert_eq!(config.configuration.local, LocalLayer::Taken);
        assert_eq!(
            config.display_for("trial").multiplexer,
            ProfileHeld {
                profile: "mux".into(),
                from: NamedBy::Stream,
            }
        );
        assert_eq!(
            value_at(&config, "streams.trial.multiplexer"),
            Some(("\"mux\"".into(), ConfigLayer::Local))
        );
        assert_eq!(
            value_at(&config, "host.multiplexer"),
            Some(("\"mux\"".into(), ConfigLayer::Managed))
        );
    }

    #[test]
    fn a_streams_view_set_locally() {
        // A stream's view the managed layer's alone.
        let config = HostConfig::layers(WORK, Some("[streams.work]\nview = \"app\"\n")).unwrap();
        assert_eq!(
            config.configuration.local,
            LocalLayer::NotTaken {
                keys: vec!["streams.work.view".into()],
                fault: None,
            }
        );
        assert_eq!(config.display_for("work").view.view, View::Terminal);
    }

    #[test]
    fn a_terminal_app_set_by_the_local_layer() {
        // A stream's terminal app and title, and every key of `[host]`,
        // the managed layer's alone; open uses the managed layer's
        // terminal app
        // (the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it).
        let managed = format!("{WORK}[host]\nterminal_app = \"app-window\"\n");
        let config = HostConfig::layers(
            &managed,
            Some("[streams.work]\nterminal_app = \"terminal\"\n"),
        )
        .unwrap();
        assert_eq!(
            config.configuration.local,
            LocalLayer::NotTaken {
                keys: vec!["streams.work.terminal_app".into()],
                fault: None,
            }
        );
        assert_eq!(
            config.display_for("work").terminal_app,
            ProfileHeld {
                profile: "app-window".into(),
                from: NamedBy::Host,
            }
        );
        for (local, key) in [
            ("[streams.work]\ntitle = \"Mine\"\n", "streams.work.title"),
            ("[host]\nmultiplexer = \"mux\"\n", "host.multiplexer"),
            ("[host]\nview = \"app\"\n", "host.view"),
            ("[host]\nterminal_app = \"terminal\"\n", "host.terminal_app"),
        ] {
            let config = HostConfig::layers(&managed, Some(local)).unwrap();
            assert_eq!(
                config.configuration.local,
                LocalLayer::NotTaken {
                    keys: vec![key.into()],
                    fault: None,
                },
                "{local}"
            );
        }
    }

    #[test]
    fn each_key_the_local_layer_may_not_set_named_once() {
        // By the shortest part of its path that leads to no key the
        // local layer may set, and at least two segments.
        let config = HostConfig::layers(
            "",
            Some(
                "[pools.work]\nstrategy = \"fill-first\"\naccounts = [{ name = \"w\", program = \"agent\" }]\n\
                 [host]\nagents = 2\n\
                 [roles.\"a/b\"]\nrepository = \"/r\"\nkind = \"planner\"\n\
                 [streams.work]\nagents = 3\npool = \"x\"\n",
            ),
        )
        .unwrap();
        let LocalLayer::NotTaken { mut keys, fault } = config.configuration.local else {
            panic!("the local layer taken");
        };
        keys.sort();
        assert_eq!(
            keys,
            vec![
                "host.agents",
                "pools.work",
                "roles.\"a/b\"",
                "streams.work.pool"
            ]
        );
        assert_eq!(fault, None);
        assert_eq!(config.streams["default"], Stream::default());
        assert!(!config.streams.contains_key("work"), "no key of it taken");
    }

    #[test]
    fn a_local_file_at_fault() {
        // Not TOML, or a value its key refuses, and the managed
        // layer read alone.
        for (local, named) in [
            ("[streams.work\nagents = 3\n", "line 1"),
            ("[streams.work]\nagents = \"three\"\n", "agents"),
            ("streams = 3\n", "[streams] is not a table"),
        ] {
            let config = HostConfig::layers(WORK, Some(local)).unwrap();
            let LocalLayer::NotTaken { keys, fault } = &config.configuration.local else {
                panic!("{local}: {:?}", config.configuration.local);
            };
            assert!(keys.is_empty(), "{local}: {keys:?}");
            let fault = fault.as_deref().unwrap_or_default();
            assert!(fault.contains(named), "{local}: {fault}");
            assert_eq!(config.streams["work"].agents, Some(6), "{local}");
            assert!(
                !fault.contains('\n'),
                "{local}: the fault on one line: {fault}"
            );
        }
    }

    /// Each kind of fault of the local layer, with its line, its key and
    /// what would be right, and no value that could be a secret, in one
    /// table (wrong-input-is-one-table-of-cases-for-each-input).
    #[test]
    fn a_local_file_left_out_says_where_and_what_would_be_right() {
        // Made here, so no scan of this file takes it for a real one.
        let secret = format!("ghp_{}", "16C7e42F292c6912E7710c838347Ae178B4a");
        let cases = [
            (
                "a key of the managed layer's",
                "[streams.work]\nagents = 3\n\n[pools.work]\nstrategy = \"fill-first\"\n"
                    .to_string(),
            ),
            ("a key misspelled", "[streams.work]\nagnets = 3\n".into()),
            (
                "a value its key refuses",
                "[streams.work]\npriority = 3\nagents = \"three\"\n".into(),
            ),
            ("a table that is none", "\nstreams = 3\n".into()),
            (
                "no TOML",
                "[streams.work]\npriority = 3\nagents = \n".into(),
            ),
            (
                "a key given twice",
                "[streams.work]\nagents = 3\nagents = 4\n".into(),
            ),
            (
                "a selector",
                selector("match = { kind = \"fix\" }\nlabel = \"planning\"")
                    + &selector("match = { kind = \"chore\" }"),
            ),
            ("an old key", "[kinds.chore]\nstream = \"work\"\n".into()),
            (
                "a secret in a value",
                format!("[agents]\nkeep_open = \"1h\"\n[plugins]\nqueue = \"{secret}\"\n"),
            ),
            (
                "a secret on a line of its own",
                format!("[agents]\n{secret} = \n"),
            ),
            (
                "a secret in a value left open",
                format!("[agents]\ninstructions = \"\"\"\ntoken = {secret}\n"),
            ),
        ];
        let mut told = String::new();
        for (what, local) in cases {
            let config = HostConfig::layers(WORK, Some(&local)).unwrap();
            assert_eq!(config.streams["work"].agents, Some(6), "{what}");
            let left_out = config.configuration.left_out.as_ref().expect(what);
            let json = serde_json::to_string(&config.configuration).unwrap();
            assert!(!json.contains(&secret), "{what}: {json}");
            told.push_str(&format!("# {what}\n"));
            for LocalFault { line, key, words } in &left_out.faults {
                let line = line.map_or("-".into(), |line| line.to_string());
                let key = key.as_deref().unwrap_or("-");
                // What the reader of TOML says after this is its own.
                let words = match words.split_once("not TOML: ") {
                    Some((words, _)) => format!("{words}not TOML"),
                    None => words.clone(),
                };
                told.push_str(&format!("{line} | {key} | {words}\n"));
            }
        }
        assert_eq!(told, include_str!("left_out.txt"));
        let taken = HostConfig::layers(WORK, Some("[streams.work]\nagents = 3\n")).unwrap();
        assert_eq!(taken.configuration.left_out, None, "the file mended");
    }

    #[test]
    fn a_stream_only_the_local_layer_names() {
        // Declared by the local layer with no pool, so its
        // places take the host's.
        let config = HostConfig::layers(
            "[host]\npool = \"personal\"\n\
             [pools.personal]\nstrategy = \"least-busy\"\naccounts = [{ name = \"p\", program = \"agent\" }]\n",
            Some(&format!(
                "[streams.nightly]\nagents = 1\n{}",
                selector("match = { kind = \"chore\" }\nstream = \"nightly\"")
            )),
        )
        .unwrap();
        assert_eq!(config.configuration.local, LocalLayer::Taken);
        assert_eq!(config.streams["nightly"].agents, Some(1));
        assert_eq!(
            config.stream_for(&folder("/r"), "chore"),
            Some(StreamHeld {
                name: "nightly".into(),
                from: StreamFrom::HostKind,
                selector: Some(matching(None, Some("chore"))),
                control: None,
            })
        );
        assert_eq!(
            config.pool_for("nightly"),
            Some(PoolNamed {
                name: "personal".into(),
                from: PoolFrom::Host,
            })
        );
        assert_eq!(
            value_at(&config, "streams.nightly.agents"),
            Some(("1".into(), ConfigLayer::Local))
        );
        assert_eq!(
            value_at(&config, "host.pool"),
            Some(("\"personal\"".into(), ConfigLayer::Managed))
        );
    }

    #[test]
    fn one_key_pinned() {
        // The priority taken, the agents passed over and named
        // with their pin.
        let config = HostConfig::layers(
            &format!("[host]\npin = [\"streams.work.agents\"]\n{WORK}"),
            Some("[streams.work]\nagents = 3\npriority = 30\n"),
        )
        .unwrap();
        assert_eq!(config.configuration.local, LocalLayer::Taken);
        let work = &config.streams["work"];
        assert_eq!((work.agents, work.priority), (Some(6), 30));
        assert_eq!(
            config.configuration.passed_over,
            vec![PinnedKey {
                key: "streams.work.agents".into(),
                pin: "streams.work.agents".into(),
            }]
        );
        assert_eq!(
            value_at(&config, "streams.work.agents"),
            Some(("6".into(), ConfigLayer::Managed))
        );
        assert_eq!(
            value_at(&config, "streams.work.priority"),
            Some(("30".into(), ConfigLayer::Local))
        );
    }

    #[test]
    fn a_table_pinned() {
        // Both of work's keys passed over, the fix's stream taken.
        let config = HostConfig::layers(
            &format!("[host]\npin = [\"streams.work\"]\n{WORK}"),
            Some(&format!(
                "[streams.work]\nagents = 3\nsession = \"office\"\n{}",
                selector("match = { kind = \"fix\" }\nstream = \"work\"")
            )),
        )
        .unwrap();
        assert_eq!(config.configuration.local, LocalLayer::Taken);
        let mut passed: Vec<(String, String)> = config
            .configuration
            .passed_over
            .iter()
            .map(|over| (over.key.clone(), over.pin.clone()))
            .collect();
        passed.sort();
        assert_eq!(
            passed,
            vec![
                ("streams.work.agents".into(), "streams.work".into()),
                ("streams.work.session".into(), "streams.work".into()),
            ]
        );
        assert_eq!(config.streams["work"].agents, Some(6));
        assert_eq!(config.streams["work"].session, None);
        assert_eq!(
            config
                .stream_for(&folder("/r"), "fix")
                .map(|held| held.name),
            Some("work".into())
        );
    }

    #[test]
    fn a_kinds_session_pinned() {
        // The agents of work taken, and research's session passed over
        // and named with its pin, by the table holding it or by the key.
        let managed = format!(
            "{WORK}[streams.work.kinds.research]\nsession = \"work-design\"\n\
             [streams.work.kinds.release.stages.review]\nsession = \"work-review\"\n"
        );
        let local = "[streams.work]\nagents = 3\n\
             [streams.work.kinds.research]\nsession = \"work-research\"\n\
             [streams.work.kinds.release.stages.review]\nsession = \"work-local\"\n";
        let config = HostConfig::layers(
            &format!("[host]\npin = [\"streams.work.kinds\"]\n{managed}"),
            Some(local),
        )
        .unwrap();
        assert_eq!(config.configuration.local, LocalLayer::Taken);
        let work = &config.streams["work"];
        assert_eq!(work.agents, Some(3));
        assert_eq!(
            work.kinds["research"].session.as_deref(),
            Some("work-design")
        );
        assert_eq!(
            work.kinds["release"].stages["review"].session.as_deref(),
            Some("work-review")
        );
        assert_eq!(
            config.configuration.passed_over,
            vec![
                PinnedKey {
                    key: "streams.work.kinds.release.stages.review.session".into(),
                    pin: "streams.work.kinds".into(),
                },
                PinnedKey {
                    key: "streams.work.kinds.research.session".into(),
                    pin: "streams.work.kinds".into(),
                },
            ]
        );
        assert_eq!(
            value_at(&config, "streams.work.kinds.research.session"),
            Some(("\"work-design\"".into(), ConfigLayer::Managed))
        );
        assert_eq!(
            value_at(&config, "streams.work.agents"),
            Some(("3".into(), ConfigLayer::Local))
        );
        let config = HostConfig::layers(
            &format!("[host]\npin = [\"streams.work.kinds.research.session\"]\n{managed}"),
            Some(local),
        )
        .unwrap();
        let work = &config.streams["work"];
        assert_eq!(
            work.kinds["research"].session.as_deref(),
            Some("work-design")
        );
        assert_eq!(
            work.kinds["release"].stages["review"].session.as_deref(),
            Some("work-local"),
            "the stage's session no pin holds"
        );
        let refused = HostConfig::layers(
            &format!("[host]\npin = [\"streams.work.kinds.research.label\"]\n{managed}"),
            None,
        )
        .unwrap_err();
        assert!(
            refused.contains("[host] pin") && refused.contains("streams.work.kinds.research.label"),
            "{refused}"
        );
    }

    #[test]
    fn a_pin_of_nothing_the_local_layer_sets() {
        // Refused naming the pin, as any fault of the managed layer
        // is, whether or not there is a local file.
        for pin in [
            "\"pools.work\"",
            "\"host.agents\"",
            "\"streams.work.pool\"",
            "\"streams.work.agents.more\"",
            "\"kinds.fix.stream\"",
            "\"selectors.stream\"",
            "\"no key\"",
            "3",
        ] {
            let managed = format!("[host]\npin = [{pin}]\n{WORK}");
            for local in [None, Some("[streams.work]\nagents = 3\n")] {
                let refused = HostConfig::layers(&managed, local).unwrap_err();
                assert!(
                    refused.contains("[host] pin") && refused.contains(pin.trim_matches('"')),
                    "{pin}: {refused}"
                );
            }
        }
        for pin in [
            "\"streams\"",
            "\"kinds.fix.agents\"",
            "'repos.\"/r\".agents'",
            "\"selectors\"",
        ] {
            let managed = format!("[host]\npin = [{pin}]\n");
            assert!(HostConfig::layers(&managed, None).is_ok(), "{pin}");
        }
    }

    #[test]
    fn a_pin_of_a_repositorys_key_with_the_home_or_tilde() {
        // A repository's key in a pin, in the local layer and in the
        // managed one each read with its `~` the home.
        let home = std::env::var("HOME").expect("the home");
        let at_home = format!("{home}/Code/acme");
        for (pinned, local) in [
            ("~/Code/acme", at_home.as_str()),
            (at_home.as_str(), "~/Code/acme"),
        ] {
            let config = HostConfig::layers(
                &format!(
                    "[host]\npin = ['repos.\"{pinned}\".agents.keep_open']\n\
                     [repos.\"~/Code/acme\".agents]\nkeep_open = \"2h\"\n"
                ),
                Some(&format!(
                    "[repos.\"{local}\".agents]\nkeep_open = \"30m\"\n\
                     [repos.\"{local}\".kinds.fix.agents]\nmodel = \"haiku\"\n"
                )),
            )
            .unwrap();
            assert_eq!(
                config.configuration.passed_over,
                vec![PinnedKey {
                    key: format!("repos.\"{local}\".agents.keep_open"),
                    pin: format!("repos.\"{pinned}\".agents.keep_open"),
                }],
                "{pinned} pinning {local}"
            );
            assert_eq!(
                config.repos_agents[&at_home].keep_open.as_deref(),
                Some("2h")
            );
            assert_eq!(
                config.repos[&at_home]["fix"]
                    .every_stage
                    .model
                    .as_ref()
                    .and_then(flume_seams::PerProgram::one),
                Some("haiku"),
                "the local kind's setting set into the managed repository's table"
            );
            assert_eq!(
                value_at(&config, "repos.\"~/Code/acme\".kinds.fix.agents.model"),
                Some(("\"haiku\"".into(), ConfigLayer::Local))
            );
        }
    }

    /// A scratch directory of the test's own, removed when dropped.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(label: &str) -> Scratch {
            let dir =
                std::env::temp_dir().join(format!("flume-config-{label}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("the scratch directory");
            Scratch(dir)
        }

        /// Writes `text` at `name` in the directory, and gives its path.
        fn write(&self, name: &str, text: &str) -> PathBuf {
            let path = self.0.join(name);
            std::fs::write(&path, text).expect("the file");
            path
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// `path` as a key beginning `~/` reads it: up from the home to the
    /// root and down to `path`, so a scratch file is named under the home
    /// with nothing written there.
    fn under_home(path: &Path) -> String {
        let home = std::env::var("HOME").expect("$HOME is set");
        let up = Path::new(&home).components().count() - 1;
        format!(
            "~/{}{}",
            "../".repeat(up),
            path.to_string_lossy().trim_start_matches('/')
        )
    }

    #[test]
    fn settings_for_every_agent_and_for_a_stream() {
        // `[agents]` and `[agents.streams.<stream>]`
        // give `model`, `mode`, `instructions` and `programs`, a file
        // under the home read on the host; the host's settings for a
        // place's repository, stream and every agent as the caller names
        // the stream.
        let scratch = Scratch::new("every-agent");
        let people = scratch.write(
            "agent-settings.json",
            r#"{ "tui": "fullscreen", "outputStyle": "plain" }"#,
        );
        let written = under_home(&people);
        let config = scratch.write(
            "config.toml",
            &format!(
                "[agents]\nmodel = \"sonnet\"\nmode = \"edits\"\ninstructions = \"Be brief.\"\n\
                 [agents.programs.agent]\nfile = {written:?}\n\
                 settings = {{ statusLine = {{ type = \"command\", command = \"line\" }} }}\n\
                 [streams.work]\n\
                 [agents.streams.work]\nmodel = \"opus\"\n\
                 [agents.streams.work.programs.agent.settings]\ntui = \"default\"\n\
                 [repos.\"/r\".agents]\ninstructions = \"Mind the tagline.\"\n"
            ),
        );
        let config = HostConfig::read(&config).unwrap();
        let every = &config.every_agent;
        assert_eq!(
            every.model.as_ref().and_then(flume_seams::PerProgram::one),
            Some("sonnet")
        );
        assert_eq!(every.mode, Some(ModeSetting::Flume(Mode::Edits)));
        assert_eq!(every.instructions.as_deref(), Some("Be brief."));
        let agent = &every.programs["agent"];
        assert_eq!(
            agent.settings["statusLine"],
            serde_json::json!({ "type": "command", "command": "line" })
        );
        let file = agent.file.as_ref().expect("the file");
        assert_eq!(file.written, written);
        assert_eq!(file.read, home(&written), "the home read for ~/");
        assert_eq!(file.keys["tui"], serde_json::json!("fullscreen"));
        let work = &config.streams_agents["work"];
        assert_eq!(
            work.model.as_ref().and_then(flume_seams::PerProgram::one),
            Some("opus")
        );
        assert_eq!(
            work.programs["agent"].settings["tui"],
            serde_json::json!("default")
        );
        let every = every.clone();
        let host = super::super::RealHost::new(scratch.0.join("state"), config, None);
        let in_work = flume_seams::Host::settings(&host, &folder("/r"), "fix", "work");
        assert_eq!(in_work.every_agent, every);
        assert_eq!(
            in_work
                .stream
                .model
                .as_ref()
                .and_then(flume_seams::PerProgram::one),
            Some("opus")
        );
        assert_eq!(
            in_work.every_kind.instructions.as_deref(),
            Some("Mind the tagline.")
        );
        let in_default = flume_seams::Host::settings(&host, &folder("/s"), "fix", "default");
        assert_eq!(in_default.stream, Settings::default());
        assert_eq!(in_default.every_kind, Settings::default());
        assert_eq!(
            in_default
                .every_agent
                .model
                .as_ref()
                .and_then(flume_seams::PerProgram::one),
            Some("sonnet")
        );
    }

    #[test]
    fn a_table_for_every_agent_or_a_stream_cannot_hold() {
        // A program, an environment, a pane beside or a stage in
        // `[agents]` or a stream's, and a stream the host does not
        // declare, refused naming the table and the key.
        for (text, named) in [
            ("[agents]\nprogram = \"agent\"\n", "[agents] program"),
            ("[agents]\nenv = { X = \"1\" }\n", "[agents] env"),
            ("[agents]\nbeside = \"pane\"\n", "[agents] beside"),
            (
                "[agents.stages.code]\nmodel = \"opus\"\n",
                "[agents] stages is no setting of the host's for every agent: a stage's name is its kind's, so a stage's settings go in [kinds.<kind>.agents.stages.<stage>]",
            ),
            (
                "[streams.work]\n[agents.streams.work]\nprogram = \"agent\"\n",
                "[agents.streams.work] program",
            ),
            (
                "[streams.work]\n[agents.streams.work.stages.code]\nmodel = \"opus\"\n",
                "[agents.streams.work] stages",
            ),
            (
                "[agents.streams.missing]\nmodel = \"opus\"\n",
                "[agents.streams.missing] names the stream missing, which no [streams] table declares",
            ),
            ("[agents]\nstreams = 3\n", "[agents.streams] is not a table"),
            ("agents = 3\n", "[agents] is not a table"),
        ] {
            let refused = HostConfig::parse(text).unwrap_err();
            assert!(refused.contains(named), "{text}: {refused}");
        }
        let config = HostConfig::parse("[agents.streams.default]\nmodel = \"opus\"\n").unwrap();
        assert_eq!(
            config.streams_agents["default"]
                .model
                .as_ref()
                .and_then(flume_seams::PerProgram::one),
            Some("opus"),
            "default always stands"
        );
    }

    #[test]
    fn own_settings_for_a_kind_and_for_a_repositorys_stage() {
        // Every agents table of the host's gives
        // `programs`, a file relative to the configuration's directory.
        let scratch = Scratch::new("kind-own");
        scratch.write(
            "fix-code.json",
            r#"{ "statusLine": { "type": "command", "command": "fix-line" } }"#,
        );
        let config = scratch.write(
            "config.toml",
            "[kinds.fix.agents.programs.agent.settings]\ntui = \"fullscreen\"\n\
             [repos.\"/r\".kinds.fix.agents.stages.code.programs.agent]\nfile = \"fix-code.json\"\n",
        );
        let config = HostConfig::read(&config).unwrap();
        assert_eq!(
            config.kinds["fix"].every_stage.programs["agent"].settings["tui"],
            serde_json::json!("fullscreen")
        );
        let file = config.repos["/r"]["fix"].stages["code"].programs["agent"]
            .file
            .clone()
            .expect("the file");
        assert_eq!(file.written, "fix-code.json");
        assert_eq!(
            file.read,
            scratch.0.join("fix-code.json").display().to_string()
        );
        assert_eq!(
            file.keys["statusLine"],
            serde_json::json!({ "type": "command", "command": "fix-line" })
        );
    }

    #[test]
    fn a_programs_that_is_no_table_of_entries() {
        // Refused naming the table and `programs`; a program's
        // key beside its file, and a date, refused naming the key.
        for (text, named) in [
            ("[agents]\nprograms = \"agent\"\n", "agents.programs:"),
            ("[agents.programs]\nagent = 3\n", "agents.programs.agent:"),
            (
                "[agents.programs.agent]\nline = \"a\"\n",
                "agents.programs.agent.line: is no word of a program's entry, which gives file and settings: a program's own settings go under settings",
            ),
            (
                "[agents.programs.agent.settings]\nsince = 2026-11-01\n",
                "agents.programs.agent.settings.since: is a date or time, which flume cannot pass on: give it as a string",
            ),
            (
                "[kinds.fix.agents.stages.code.programs]\nagent = \"x\"\n",
                "kinds.fix.agents.stages.code.programs.agent:",
            ),
        ] {
            let refused = HostConfig::parse(text).unwrap_err();
            assert!(refused.contains(named), "{text}: {refused}");
        }
    }

    #[test]
    fn a_hosts_file_flume_cannot_read() {
        // A name neither `.json` nor `.toml`, a file that does
        // not exist or does not parse, refused naming the field and the
        // file; no `$VAR` read in a path.
        let scratch = Scratch::new("bad-file");
        scratch.write("broken.json", "{ not json");
        for (file, words) in [
            (
                "settings.yaml",
                "settings.yaml is named neither .json nor .toml",
            ),
            ("missing.json", "missing.json could not be read"),
            ("broken.json", "broken.json does not parse as JSON"),
            ("$HOME/x.json", "$HOME/x.json could not be read"),
        ] {
            let config = scratch.write(
                "config.toml",
                &format!("[agents.programs.agent]\nfile = {file:?}\n"),
            );
            let refused = HostConfig::read(&config).unwrap_err();
            assert!(
                refused.contains("agents.programs.agent.file: ") && refused.contains(words),
                "{file}: {refused}"
            );
        }
    }

    #[test]
    fn a_hosts_file_read_where_its_link_leads() {
        // A link its configurer keeps, read where it leads, at
        // each reading of the configuration.
        let scratch = Scratch::new("linked");
        let first = scratch.write("first.json", r#"{ "tui": "fullscreen" }"#);
        let second = scratch.write("second.json", r#"{ "tui": "default" }"#);
        let link = scratch.0.join("agent-settings.json");
        std::os::unix::fs::symlink(&first, &link).unwrap();
        let config = scratch.write(
            "config.toml",
            "[agents.programs.agent]\nfile = \"agent-settings.json\"\n",
        );
        let keys = || {
            HostConfig::read(&config).unwrap().every_agent.programs["agent"]
                .file
                .clone()
                .unwrap()
                .keys
        };
        assert_eq!(keys()["tui"], serde_json::json!("fullscreen"));
        std::fs::remove_file(&link).unwrap();
        std::os::unix::fs::symlink(&second, &link).unwrap();
        assert_eq!(keys()["tui"], serde_json::json!("default"), "read again");
    }

    #[test]
    fn a_forks_table_for_every_kind() {
        // `[repos."<repository>".agents]` by the
        // repository's location, `~` the home.
        let config = HostConfig::parse(
            "[repos.\"~/Code/upstream-fork\".agents.programs.agent.settings]\n\
             attribution = { commit = \"\", pr = \"\", sessionUrl = false }\n\
             [repos.\"~/Code/upstream-fork\".kinds.fix.agents]\nmodel = \"opus\"\n",
        )
        .unwrap();
        let fork = home("~/Code/upstream-fork");
        assert_eq!(
            config.repos_agents[&fork].programs["agent"].settings["attribution"],
            serde_json::json!({ "commit": "", "pr": "", "sessionUrl": false })
        );
        assert_eq!(
            config.repos[&fork]["fix"]
                .every_stage
                .model
                .as_ref()
                .and_then(flume_seams::PerProgram::one),
            Some("opus"),
            "beside its kinds' tables"
        );
    }

    #[test]
    fn a_repositorys_table_that_names_a_stage() {
        // A stage, a program, an environment, a pane beside or a
        // stream in `[repos."<repository>".agents]`, refused naming the
        // table and the key.
        for key in ["stages.code", "program", "env", "beside", "streams.work"] {
            let (table, value) = match key.split_once('.') {
                Some((table, name)) => (format!(".{table}.{name}"), "model = \"opus\""),
                None => (String::new(), ""),
            };
            let text = match value {
                "" => format!("[repos.\"/r\".agents]\n{key} = \"agent\"\n"),
                value => format!("[repos.\"/r\".agents{table}]\n{value}\n"),
            };
            let refused = HostConfig::parse(&text).unwrap_err();
            let name = key.split('.').next().unwrap();
            assert!(
                refused.contains(&format!("[repos.\"/r\".agents] {name} is no setting")),
                "{text}: {refused}"
            );
        }
    }

    /// place-status's "The host's two files".
    #[test]
    fn a_hosts_source_names_the_file_that_sets_it() {
        let scratch = Scratch::new("context-set-in");
        let managed = scratch.write(
            "config.toml",
            "[context.claims]\nrun = [\"claims\"]\n[context.\"the style\"]\nrun = [\"style\"]\n",
        );
        let set_in = |config: &HostConfig, name: &str| config.context[name].set_in.clone();
        let named = |path: &Path| Some(path.display().to_string());
        let alone = HostConfig::read_layers(&managed, &managed.with_file_name("none")).unwrap();
        assert_eq!(set_in(&alone, "claims"), named(&managed));
        let local = scratch.write(
            "config.local.toml",
            "[context.\"the style\"]\nrun = [\"own\"]\n[context.mine]\nrun = [\"mine\"]\n",
        );
        let config = HostConfig::read_layers(&managed, &local).unwrap();
        assert_eq!(config.configuration.local, LocalLayer::Taken);
        assert_eq!(set_in(&config, "claims"), named(&managed));
        assert_eq!(set_in(&config, "the style"), named(&local));
        assert_eq!(set_in(&config, "mine"), named(&local));
    }

    #[test]
    fn own_settings_set_locally_key_by_key() {
        // Each own setting and each file of every
        // agents table one key of the local layer's, a file read beside
        // the configuration, and a pin holding one.
        let scratch = Scratch::new("own-local");
        scratch.write("local.json", r#"{ "outputStyle": "plain" }"#);
        let managed = scratch.write(
            "config.toml",
            "[host]\npin = [\"agents.programs.agent.settings.line\"]\n\
             [streams.work]\n\
             [agents.programs.agent.settings]\ntui = \"fullscreen\"\nline = \"managed\"\n\
             [repos.\"/r\".agents]\nmodel = \"opus\"\n",
        );
        let local = scratch.write(
            "config.local.toml",
            "[agents.programs.agent]\nfile = \"local.json\"\n\
             [agents.programs.agent.settings]\ntui = \"default\"\nline = \"local\"\n\
             [agents.streams.work]\nmodel = \"haiku\"\n\
             [repos.\"/r\".agents.programs.agent.settings]\nattribution = { commit = \"\" }\n\
             [kinds.fix.agents.stages.code.programs.agent.settings]\ntui = \"code\"\n",
        );
        let config = HostConfig::read_layers(&managed, &local).unwrap();
        assert_eq!(config.configuration.local, LocalLayer::Taken);
        let agent = &config.every_agent.programs["agent"];
        assert_eq!(agent.settings["tui"], serde_json::json!("default"));
        assert_eq!(
            agent.settings["line"],
            serde_json::json!("managed"),
            "pinned"
        );
        assert_eq!(
            agent.file.as_ref().unwrap().keys["outputStyle"],
            serde_json::json!("plain")
        );
        assert_eq!(
            config.streams_agents["work"]
                .model
                .as_ref()
                .and_then(flume_seams::PerProgram::one),
            Some("haiku")
        );
        let r = &config.repos_agents["/r"];
        assert_eq!(
            r.model.as_ref().and_then(flume_seams::PerProgram::one),
            Some("opus"),
            "the managed key kept"
        );
        assert_eq!(
            r.programs["agent"].settings["attribution"],
            serde_json::json!({ "commit": "" })
        );
        assert_eq!(
            config.kinds["fix"].stages["code"].programs["agent"].settings["tui"],
            serde_json::json!("code")
        );
        assert_eq!(
            value_at(&config, "agents.programs.agent.settings.tui"),
            Some(("\"default\"".into(), ConfigLayer::Local))
        );
        assert_eq!(
            config.configuration.passed_over,
            vec![PinnedKey {
                key: "agents.programs.agent.settings.line".into(),
                pin: "agents.programs.agent.settings.line".into(),
            }]
        );
        let bad = scratch.write(
            "config.local.toml",
            "[agents.programs.agent]\nfile = \"gone.json\"\n",
        );
        let config = HostConfig::read_layers(&managed, &bad).unwrap();
        let LocalLayer::NotTaken { keys, fault } = &config.configuration.local else {
            panic!("a local file naming no file taken");
        };
        assert!(keys.is_empty(), "{keys:?}");
        assert!(
            fault
                .as_deref()
                .is_some_and(|fault| fault.contains("gone.json")),
            "{fault:?}"
        );
        assert!(config.every_agent.programs["agent"].file.is_none());
    }

    /// The repository at `/r` named by its address `acme/acme`.
    fn acme_at_r() -> RepositoryName {
        RepositoryName {
            address: Some("acme/acme".into()),
            folder: "/r".into(),
        }
    }

    #[test]
    fn by_address_the_address_table_gives_its_settings() {
        // Every table under the address's key read for the repository its
        // clone's origin names so
        // (each-place-runs-in-one-stream-that-the-host-declares).
        let config = HostConfig::parse(
            "[repos.\"acme/acme\".kinds.fix.agents]\nmodel = \"haiku\"\n\
             [repos.\"acme/acme\".agents]\nkeep_open = \"2h\"\n",
        )
        .unwrap();
        let acme = acme_at_r();
        assert_eq!(config.table_for(&acme), "acme/acme");
        let scratch = Scratch::new("by-address");
        let host = super::super::RealHost::new(scratch.0.join("state"), config, None);
        let settings = flume_seams::Host::settings(&host, &acme, "fix", "default");
        assert_eq!(
            settings
                .repository
                .every_stage
                .model
                .as_ref()
                .and_then(flume_seams::PerProgram::one),
            Some("haiku")
        );
        assert_eq!(settings.every_kind.keep_open.as_deref(), Some("2h"));
        let unnamed = flume_seams::Host::settings(&host, &folder("/r"), "fix", "default");
        assert_eq!(
            unnamed,
            flume_seams::HostSettings::default(),
            "no table for /r"
        );
    }

    /// The settings of a fix in `repository` that `config` gives.
    fn fix_settings(config: HostConfig, repository: &RepositoryName) -> flume_seams::HostSettings {
        let scratch = Scratch::new("by-address");
        let host = super::super::RealHost::new(scratch.0.join("state"), config, None);
        flume_seams::Host::settings(&host, repository, "fix", "default")
    }

    #[test]
    fn by_address_a_folder_table_reads_where_no_table_names_the_address() {
        // A file written by folder reads as it did.
        let home = std::env::var("HOME").expect("the home");
        let config =
            HostConfig::parse("[repos.\"~/Code/acme\".agents]\nkeep_open = \"1h\"\n").unwrap();
        let acme = RepositoryName {
            address: Some("acme/acme".into()),
            folder: format!("{home}/Code/acme"),
        };
        assert_eq!(
            fix_settings(config, &acme).every_kind.keep_open.as_deref(),
            Some("1h")
        );
    }

    #[test]
    fn by_address_the_address_table_stands_whole_over_the_folders() {
        // One table per repository, the folder's not read once the
        // address has one.
        let config = HostConfig::parse(
            "[repos.\"acme/acme\".agents]\nkeep_open = \"2h\"\n\
             [repos.\"/r\".kinds.fix.agents]\nmodel = \"haiku\"\n",
        )
        .unwrap();
        let settings = fix_settings(config, &acme_at_r());
        assert_eq!(settings.every_kind.keep_open.as_deref(), Some("2h"));
        assert_eq!(settings.repository.every_stage.model, None);
    }

    #[test]
    fn by_address_a_repository_with_no_address_takes_its_folders_table() {
        // A clone with no forge origin named by its folder.
        let config = HostConfig::parse(
            "[repos.\"/r\".agents]\nkeep_open = \"1h\"\n\
             [repos.\"acme/acme\".agents]\nkeep_open = \"2h\"\n",
        )
        .unwrap();
        assert_eq!(
            fix_settings(config, &folder("/r"))
                .every_kind
                .keep_open
                .as_deref(),
            Some("1h")
        );
    }

    #[test]
    fn by_address_a_key_is_matched_exactly() {
        // No case folded and no star.
        let config = HostConfig::parse(
            "[repos.\"Acme/acme\".agents]\nkeep_open = \"1h\"\n\
             [repos.\"acme/*\".agents]\nkeep_open = \"2h\"\n",
        )
        .unwrap();
        let acme = acme_at_r();
        assert_eq!(config.table_for(&acme), "/r");
        assert_eq!(fix_settings(config, &acme).every_kind.keep_open, None);
    }

    #[test]
    fn by_address_a_setting_is_set_locally_and_pinned() {
        // The local layer sets an address's key under the same key, and a
        // pin names it as any other (C.7; core.45).
        let managed = "[repos.\"acme/acme\".agents]\nkeep_open = \"2h\"\n";
        let local = "[repos.\"acme/acme\".agents]\nkeep_open = \"30m\"\n";
        let config = HostConfig::layers(managed, Some(local)).unwrap();
        assert_eq!(config.configuration.local, LocalLayer::Taken);
        assert_eq!(
            fix_settings(config, &acme_at_r())
                .every_kind
                .keep_open
                .as_deref(),
            Some("30m")
        );
        let key = "repos.\"acme/acme\".agents.keep_open";
        let pinned = format!("[host]\npin = ['{key}']\n{managed}");
        let config = HostConfig::layers(&pinned, Some(local)).unwrap();
        assert_eq!(
            config.configuration.passed_over,
            vec![PinnedKey {
                key: key.into(),
                pin: key.into(),
            }]
        );
        assert_eq!(
            fix_settings(config, &acme_at_r())
                .every_kind
                .keep_open
                .as_deref(),
            Some("2h")
        );
    }

    #[test]
    fn selectors_an_old_tables_stream_or_label_is_refused() {
        // A kind's and a repository's tables keep the agents' settings
        // alone, the words naming the selector to write
        // (the-hosts-selectors-give-a-places-stream-and-label-in-one-order).
        for (text, named) in [
            (
                "[kinds.fix]\nlabel = \"operation\"\n",
                vec![
                    "kinds.fix.label",
                    "[[selectors]]",
                    "match = { kind = \"fix\" }",
                    "label = \"operation\"",
                ],
            ),
            (
                "[kinds.fix]\nstream = \"work\"\n",
                vec![
                    "kinds.fix.stream",
                    "match = { kind = \"fix\" }",
                    "stream = \"work\"",
                ],
            ),
            (
                "[repos.\"acme/acme\"]\nstream = \"work\"\n",
                vec![
                    "repos.\"acme/acme\".stream",
                    "[[selectors]]",
                    "match = { repository = \"acme/acme\" }",
                    "stream = \"work\"",
                ],
            ),
            (
                "[repos.\"acme/acme\"]\nlabel = \"planning\"\n",
                vec![
                    "repos.\"acme/acme\".label",
                    "match = { repository = \"acme/acme\" }",
                    "label = \"planning\"",
                ],
            ),
            (
                "[repos.\"acme/acme\".kinds.fix]\nstream = \"personal\"\n",
                vec![
                    "repos.\"acme/acme\".kinds.fix.stream",
                    "match = { repository = \"acme/acme\", kind = \"fix\" }",
                    "stream = \"personal\"",
                ],
            ),
            (
                "[repos.\"~/Code/acme\".kinds.fix]\nlabel = \"operation\"\n",
                vec![
                    "repos.\"~/Code/acme\".kinds.fix.label",
                    "match = { repository = \"~/Code/acme\", kind = \"fix\" }",
                    "label = \"operation\"",
                ],
            ),
        ] {
            let refused = HostConfig::parse(text).unwrap_err();
            for words in named {
                assert!(refused.contains(words), "{text}: {refused}");
            }
        }
        let config = HostConfig::parse(
            "[kinds.fix.agents]\nmodel = \"haiku\"\n\
             [repos.\"acme/acme\".agents]\nkeep_open = \"2h\"\n",
        )
        .unwrap();
        assert_eq!(
            config.kinds["fix"]
                .every_stage
                .model
                .as_ref()
                .and_then(flume_seams::PerProgram::one),
            Some("haiku")
        );
        assert_eq!(
            config.repos_agents["acme/acme"].keep_open.as_deref(),
            Some("2h")
        );
    }

    #[test]
    fn selectors_an_old_key_in_the_local_layer_is_not_taken() {
        // A key the local layer may not set, its fault naming the selector
        // to write (the-hosts-selectors-give-a-places-stream-and-label-in-one-order).
        let config =
            HostConfig::layers(WORK, Some("[kinds.chore]\nstream = \"nightly\"\n")).unwrap();
        let LocalLayer::NotTaken { keys, fault } = &config.configuration.local else {
            panic!("an old key taken");
        };
        assert_eq!(keys, &vec!["kinds.chore.stream".to_string()]);
        let fault = fault.as_deref().unwrap_or_default();
        for words in [
            "kinds.chore.stream",
            "[[selectors]]",
            "match = { kind = \"chore\" }",
            "stream = \"nightly\"",
        ] {
            assert!(fault.contains(words), "{fault}");
        }
        assert_eq!(config.streams["work"].agents, Some(6));
        assert_eq!(config.stream_for(&folder("/r"), "chore"), None);
    }

    #[test]
    fn by_address_a_stream_is_set_locally_and_pinned() {
        // The local layer sets an address's selector by the same match,
        // and the pin `selectors` passes it over
        // (the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it).
        let managed = selector("match = { repository = \"acme/acme\" }\nstream = \"work\"");
        let local = selector("match = { repository = \"acme/acme\" }\nstream = \"personal\"");
        let acme = acme_at_r();
        let config = HostConfig::layers(&managed, Some(&local)).unwrap();
        assert_eq!(config.configuration.local, LocalLayer::Taken);
        assert_eq!(
            config.stream_for(&acme, "fix").map(|held| held.name),
            Some("personal".into())
        );
        let key = "selectors[{ repository = \"acme/acme\" }]";
        assert_eq!(
            value_at(&config, &format!("{key}.stream")),
            Some(("\"personal\"".into(), ConfigLayer::Local))
        );
        let pinned = format!("[host]\npin = [\"selectors\"]\n{managed}");
        let config = HostConfig::layers(&pinned, Some(&local)).unwrap();
        assert_eq!(
            config.stream_for(&acme, "fix").map(|held| held.name),
            Some("work".into())
        );
        assert_eq!(
            value_at(&config, &format!("{key}.stream")),
            Some(("\"work\"".into(), ConfigLayer::Managed))
        );
        assert_eq!(
            config.configuration.passed_over,
            vec![PinnedKey {
                key: key.into(),
                pin: "selectors".into(),
            }]
        );
    }

    /// A managed selector of `{ kind = "fix" }` giving `work` and
    /// `operation`.
    fn managed_fix() -> String {
        selector("match = { kind = \"fix\" }\nstream = \"work\"\nlabel = \"operation\"")
    }

    #[test]
    fn selectors_set_locally_by_match() {
        // A local selector's stream and label each over the managed
        // selector's of its match, and a new match added
        // (the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it).
        let config = HostConfig::layers(
            &managed_fix(),
            Some(&selector(
                "match = { kind = \"fix\" }\nstream = \"personal\"",
            )),
        )
        .unwrap();
        assert_eq!(config.configuration.local, LocalLayer::Taken);
        let fix = matching(None, Some("fix"));
        assert_eq!(
            config.stream_for(&folder("/r"), "fix"),
            Some(StreamHeld {
                name: "personal".into(),
                from: StreamFrom::HostKind,
                selector: Some(fix.clone()),
                control: None,
            })
        );
        assert_eq!(
            config.label_for(&folder("/r"), "fix"),
            Some(LabelHeld {
                name: "operation".into(),
                from: LabelFrom::HostKind,
                selector: Some(fix),
            })
        );
        let config = HostConfig::layers(
            &managed_fix(),
            Some(
                &(selector("match = { repository = \"/r\" }\nstream = \"nightly\"")
                    + "[streams.nightly]\nagents = 1\n"),
            ),
        )
        .unwrap();
        assert_eq!(config.configuration.local, LocalLayer::Taken);
        assert_eq!(config.streams["nightly"].agents, Some(1));
        assert_eq!(
            config.stream_for(&folder("/r"), "chore"),
            Some(StreamHeld {
                name: "nightly".into(),
                from: StreamFrom::HostRepository,
                selector: Some(matching(Some("/r"), None)),
                control: None,
            })
        );
        assert_eq!(
            config
                .stream_for(&folder("/r"), "fix")
                .map(|held| held.name),
            Some("work".into()),
            "the managed selectors kept"
        );
    }

    #[test]
    fn selectors_pinned() {
        // The pin `selectors` passes over every local selector, each named
        // by its match, and the rest of the local layer is taken; local
        // selectors out of their form leave the local layer not taken.
        let managed = format!(
            "[host]\npin = [\"selectors\"]\n[streams.work]\nagents = 6\n{}",
            selector("match = { kind = \"fix\" }\nstream = \"work\"")
        );
        let config = HostConfig::layers(
            &managed,
            Some(
                &("[streams.work]\nagents = 3\n".to_string()
                    + &selector("match = { kind = \"fix\" }\nstream = \"personal\"")),
            ),
        )
        .unwrap();
        assert_eq!(config.configuration.local, LocalLayer::Taken);
        assert_eq!(config.streams["work"].agents, Some(3));
        assert_eq!(
            config
                .stream_for(&folder("/r"), "fix")
                .map(|held| held.name),
            Some("work".into())
        );
        assert_eq!(
            config.configuration.passed_over,
            vec![PinnedKey {
                key: "selectors[{ kind = \"fix\" }]".into(),
                pin: "selectors".into(),
            }]
        );
        for local in [
            selector("match = { kind = \"fix\" }\nstream = \"personal\"")
                + &selector("match = { kind = \"fix\" }\nlabel = \"planning\""),
            selector("match = { kind = \"fix\" }") + "[streams.work]\nagents = 3\n",
        ] {
            let config = HostConfig::layers(&managed_fix(), Some(&local)).unwrap();
            let LocalLayer::NotTaken { keys, fault } = &config.configuration.local else {
                panic!("local selectors at fault taken: {local}");
            };
            assert!(keys.is_empty(), "{keys:?}");
            assert!(
                fault
                    .as_deref()
                    .is_some_and(|fault| fault.contains("{ kind = \"fix\" }")),
                "{fault:?}"
            );
            assert_eq!(
                config
                    .stream_for(&folder("/r"), "fix")
                    .map(|held| held.name),
                Some("work".into()),
                "the managed layer read alone"
            );
            assert_eq!(config.streams.get("work"), None);
        }
    }

    #[test]
    fn selectors_values_with_their_layers() {
        // Each selector's stream and label by its match, with its layer
        // (status-gives-each-fact-of-each-place-with-where-it-came-from).
        let config = HostConfig::layers(
            &managed_fix(),
            Some(&selector(
                "match = { kind = \"fix\" }\nstream = \"personal\"",
            )),
        )
        .unwrap();
        assert_eq!(
            value_at(&config, "selectors[{ kind = \"fix\" }].stream"),
            Some(("\"personal\"".into(), ConfigLayer::Local))
        );
        assert_eq!(
            value_at(&config, "selectors[{ kind = \"fix\" }].label"),
            Some(("\"operation\"".into(), ConfigLayer::Managed))
        );
        let keys: Vec<&str> = config
            .configuration
            .values
            .iter()
            .map(|value| value.key.as_str())
            .filter(|key| key.starts_with("selectors"))
            .collect();
        assert_eq!(
            keys,
            [
                "selectors[{ kind = \"fix\" }].stream",
                "selectors[{ kind = \"fix\" }].label"
            ],
            "no match given as a value of its own"
        );
        let alone = HostConfig::layers(&managed_fix(), None).unwrap();
        assert_eq!(
            value_at(&alone, "selectors[{ kind = \"fix\" }].stream"),
            Some(("\"work\"".into(), ConfigLayer::Managed))
        );
    }
}
