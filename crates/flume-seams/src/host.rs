//! The host's own facts the core reads: its clock, a new secret, a
//! file's write time, whether a command of flume's still lives, the bound
//! on agents its configuration states, its streams with their sessions,
//! labels and displays, its pools of accounts, the labels it gives kinds,
//! its configuration's values with their layers, the sources of its
//! kinds and the roles they declare, each address's run, standing agent
//! or carrying, each stream's answerer and the roles that answer, a lock
//! over the room, and a lock over each place's settle. The host is not one
//! of the seams a repository or a stream binds to a profile.

use crate::{KindNamed, KindSettings, PlaceId, Seconds, Secret, Settings};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Which kinds the host's configuration has it take, `[host] kinds`, the
/// managed layer's alone
/// (the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it).
/// Each is a source and a name, and a version where the entry gives one,
/// matched on the identity that a kind's name resolved to. An entry with no
/// version names each version, and one with a version that one alone. A kind
/// that no list names is refused under `Only` and taken under `Except`, and
/// the default takes each.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KindsTaken {
    #[default]
    Every,
    Only(Vec<KindNamed>),
    Except(Vec<KindNamed>),
}

/// How each text of [`KindsTaken`] opens.
pub const KINDS_TAKEN: &str = "this computer's settings take";

impl KindsTaken {
    /// What the settings take, as status and each refusal say it; none
    /// where they take every kind.
    pub fn words(&self) -> Option<String> {
        let listed = |kinds: &[KindNamed], last: &str| {
            let kinds: Vec<&str> = kinds.iter().map(|kind| kind.spelled.as_str()).collect();
            match kinds.as_slice() {
                [rest @ .., end] if !rest.is_empty() => {
                    format!("{} {last} {end}", rest.join(", "))
                }
                _ => kinds.concat(),
            }
        };
        match self {
            KindsTaken::Every => None,
            KindsTaken::Only(kinds) => Some(format!("{KINDS_TAKEN} only {}", listed(kinds, "and"))),
            KindsTaken::Except(kinds) => Some(format!("{KINDS_TAKEN} no {}", listed(kinds, "or"))),
        }
    }

    /// Why the kind `name` of `source` is not taken at `version`, none where
    /// it is. With no version, one that a name leaves open, it is refused
    /// only where no version of it is taken. The words add the kind's own
    /// version where the list takes others of it alone.
    pub fn refuses(&self, source: &str, name: &str, version: Option<u32>) -> Option<String> {
        let mut listed = match self {
            KindsTaken::Every => return None,
            KindsTaken::Only(kinds) | KindsTaken::Except(kinds) => kinds
                .iter()
                .filter(|kind| kind.source.as_deref() == Some(source) && kind.name == name)
                .map(|kind| kind.version)
                .peekable(),
        };
        let others = listed.peek().is_some();
        let words = self.words()?;
        match (self, version) {
            (KindsTaken::Only(_), None) if others => None,
            (KindsTaken::Only(_), Some(asked)) if others => {
                let named = listed.any(|of| of.is_none_or(|of| of == asked));
                (!named).then(|| format!("{words}, not {source}/{name}@{asked}"))
            }
            (KindsTaken::Only(_), _) => Some(words),
            _ => listed
                .any(|of| of.is_none() || of == version)
                .then_some(words),
        }
    }
}

/// The stream every place runs in that nothing names a stream for, which
/// the host always declares (each-place-runs-in-one-stream-that-the-host-declares).
pub const DEFAULT_STREAM: &str = "default";

/// A stream the host's configuration declares
/// (each-place-runs-in-one-stream-that-the-host-declares). It holds:
/// its bound on agents running, none when it states none and the host's
/// bound alone holds it; its priority among streams, zero when it gives
/// none; the pool its agents' accounts come from, none when the host's
/// own pool stands; the whole percentage of a window past which an
/// account of that pool takes no new start of its agents, none when it
/// states none and its pool's alone holds
/// (a-stream-may-hold-its-own-threshold-below-its-pools); the terminal session its agents open in, none when it
/// names none and its name, or the terminal's own for the default stream,
/// stands; the sessions it names for kinds and their stages, by the
/// kind's name, none when it names none; its labels' shares of its
/// agents, by label, none when it states none; the terminal profile its
/// agents run in, the view a person is shown them in and the window's
/// profile, each none when it names none and the host's stands
/// (`Host::display_for`); and the title a window on its part of the
/// terminal carries, none when it gives none and its name stands.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stream {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agents: Option<u32>,
    #[serde(default)]
    pub priority: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pool: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub threshold: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub kinds: BTreeMap<String, KindSessions>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub labels: BTreeMap<String, Share>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub multiplexer: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view: Option<View>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terminal_app: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// A stream's table for a kind, `[streams.<stream>.kinds.<kind>]`: the
/// session the kind's agents open in, none where it names none; its
/// stages' tables, by the stage's name in the kind, none where it gives
/// none; and each other key it holds, which refuses every start that
/// reads it rather than the configuration
/// (an-agent-runs-in-its-streams-session-unless-its-settings-name-another-place).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KindSessions {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub stages: BTreeMap<String, StageSession>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unknown: Vec<String>,
}

/// A stream's table for one stage of a kind,
/// `[streams.<stream>.kinds.<kind>.stages.<stage>]`: the session that
/// stage's agents open in, none when it names none, and each other key
/// it holds, which refuses every start that reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageSession {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unknown: Vec<String>,
}

/// A session a stream names for its kinds and their stages, by its name:
/// each kind it names it for, and each stage as `<kind>.<stage>`, with
/// the layer its `session` came from, none of either when it names it
/// for none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamedSession {
    pub name: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub kinds: Vec<NamedFor>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stages: Vec<NamedFor>,
}

/// A kind, or a kind's stage as `<kind>.<stage>`, a session is named
/// for, and the layer of the configuration that names it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamedFor {
    pub name: String,
    pub layer: ConfigLayer,
}

/// A fault of a stream's table for a kind or a stage, by the table's
/// dotted key, `streams.work.kinds.research`, and the refusal it causes
/// every start that reads it: another key it holds, or a session that is
/// another stream's.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableFault {
    pub table: String,
    pub refused: String,
}

/// How a person is shown a stream's agents: in a window a terminal app
/// opens on the terminal's command, or in the terminal's own app
/// (a-person-opens-a-streams-session-by-its-name-and-the-window-is-the-persons).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum View {
    Terminal,
    App,
}

impl View {
    /// The view as the host's configuration and status spell it.
    pub fn name(self) -> &'static str {
        match self {
            View::Terminal => "terminal",
            View::App => "app",
        }
    }
}

/// Where a stream's multiplexer, view or terminal app came from: its
/// stream's key, the host's, or neither, the default standing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NamedBy {
    Stream,
    Host,
    Neither,
}

/// A profile by its name and where it came from. When neither the stream
/// nor the host names one, it is the default the host's reader names
/// (each-seam-is-bound-by-naming-one-profile-and-none-is-guessed).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileHeld {
    pub profile: String,
    pub from: NamedBy,
}

/// A stream's view and where it came from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewHeld {
    pub view: View,
    pub from: NamedBy,
}

/// A stream's terminal and how a person views it: the terminal profile
/// its agents run in, the view, and the window profile a terminal view
/// opens in
/// (each-stream-runs-its-agents-in-its-own-terminal-and-an-agent-stays-where-it-opened).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StreamDisplay {
    pub multiplexer: ProfileHeld,
    pub view: ViewHeld,
    pub terminal_app: ProfileHeld,
}

/// A label's share of its stream's agents: how many of the stream's
/// agents its places are owed, `owed`, and how many of those are held for
/// it alone, `reserved`, each a whole number of agents from zero, zero
/// when its table gives none; and each other key its table holds, which
/// refuses every start of the stream rather than the configuration
/// (a-label-is-a-share-of-its-streams-agents-and-nothing-more).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Share {
    #[serde(default)]
    pub owed: u32,
    #[serde(default)]
    pub reserved: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unknown: Vec<String>,
}

/// A selector's match: the repository it names, by its address or its
/// folder as written, and the kind, each none where the match names none
/// and never both none, each left out of the JSON where none (`selector`,
/// the-hosts-selectors-give-a-places-stream-and-label-in-one-order).
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct SelectorMatch {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
}

impl std::fmt::Display for SelectorMatch {
    /// The match as TOML writes an inline table, its repository before its
    /// kind: `{ repository = "/r", kind = "fix" }`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let keys: Vec<String> = [("repository", &self.repository), ("kind", &self.kind)]
            .into_iter()
            .filter_map(|(key, value)| value.as_ref().map(|value| (key, value)))
            .map(|(key, value)| {
                let written = serde_json::to_string(value).unwrap_or_default();
                format!("{key} = {written}")
            })
            .collect();
        match keys.is_empty() {
            true => write!(f, "{{}}"),
            false => write!(f, "{{ {} }}", keys.join(", ")),
        }
    }
}

/// Where a place's label came from: the host's selector for its
/// repository and kind, for its kind or for its repository, or the
/// kind's own (the-hosts-selectors-give-a-places-stream-and-label-in-one-order).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LabelFrom {
    HostRepositoryKind,
    HostKind,
    HostRepository,
    Kind,
}

/// A label by its name, where it came from, and the match of the
/// selector that gave it, none where no selector did, left out of the
/// JSON where none and read as none where a record holds none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LabelHeld {
    pub name: String,
    pub from: LabelFrom,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selector: Option<SelectorMatch>,
}

/// The layer of the host's configuration a value came from: the managed
/// `config.toml`, or the local `config.local.toml` read over it
/// (the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ConfigLayer {
    Managed,
    Local,
}

/// One value of the host's configuration by its dotted key, as TOML
/// writes it, an account's variable's as [`crate::SET`], and the layer
/// it came from (status-gives-each-fact-of-each-place-with-where-it-came-from).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfigValue {
    pub key: String,
    pub value: String,
    pub layer: ConfigLayer,
}

/// Whether the host's local layer was taken: no local file, taken, or
/// not taken at all, naming each key it may not set and, when it could
/// not be read, why.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "kebab-case")]
pub enum LocalLayer {
    #[default]
    NoFile,
    Taken,
    NotTaken {
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        keys: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fault: Option<String>,
    },
}

/// A key the local layer set that the managed layer pins, passed over,
/// with the pin that holds it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PinnedKey {
    pub key: String,
    pub pin: String,
}

/// One fault of a local layer that is not taken: the line of the file it
/// lies at and its dotted key, each where the file gives one, and the
/// words of what is wrong and what would be right, which hold no value
/// that could be a secret.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalFault {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    pub words: String,
}

/// A local layer that is not taken: its file, none for a configuration
/// read from text, and its faults in the order of their lines.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeftOut {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    #[serde(default)]
    pub faults: Vec<LocalFault>,
}

/// The host's configuration as it stands when asked: whether its local
/// layer was taken, every value with its layer, each local key passed over
/// with its pin, and, where the local layer is not taken, where it is
/// wrong and what would be right.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostConfiguration {
    pub local: LocalLayer,
    #[serde(default)]
    pub values: Vec<ConfigValue>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub passed_over: Vec<PinnedKey>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left_out: Option<LeftOut>,
}

/// The managed layer's `[telemetry]` as it reads
/// (flumes-telemetry-goes-only-where-the-hosts-managed-layer-says):
/// whether flume sends, the collector it sends to, its final `/` taken
/// off, none when it names none; the service it sends as, `flume` when
/// unset; whether each of traces, metrics and logs goes, each when unset;
/// and the attributes its resource names beside flume's own.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TelemetryTable {
    pub send: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collector: Option<String>,
    pub service: String,
    pub traces: bool,
    pub metrics: bool,
    pub logs: bool,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub attributes: BTreeMap<String, String>,
}

/// The service flume sends as when `[telemetry]` names none.
pub const TELEMETRY_SERVICE: &str = "flume";

impl Default for TelemetryTable {
    /// The table every key of which is unset: it sends nothing.
    fn default() -> TelemetryTable {
        TelemetryTable {
            send: false,
            collector: None,
            service: TELEMETRY_SERVICE.into(),
            traces: true,
            metrics: true,
            logs: true,
            attributes: BTreeMap::new(),
        }
    }
}

/// The managed layer's `[set]` as it reads
/// (flume-reads-the-sets-versions-from-its-managed-layers-set-table): the
/// version of the set of tools that the host runs together with flume, and
/// each tool of the set by its name with its version, sorted by name, as
/// the configurer that installed them writes it; no tool where it names
/// none. Each version and each name takes the forms of version 5 of flume
/// host's socket.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetVersions {
    pub version: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tools: BTreeMap<String, String>,
}

/// How a pool chooses among its usable accounts: the first in order, the
/// one running the fewest of flume's agents, or the one with the most
/// left by a fresh reading, equals in order
/// (flume-chooses-an-account-at-each-start-under-the-room-lock).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Strategy {
    FillFirst,
    LeastBusy,
    MostLeft,
}

impl Strategy {
    /// The strategy as the host's configuration and status spell it.
    pub fn name(self) -> &'static str {
        match self {
            Strategy::FillFirst => "fill-first",
            Strategy::LeastBusy => "least-busy",
            Strategy::MostLeft => "most-left",
        }
    }
}

/// An account of a pool: its name, the agent program it runs, the
/// environment that signs that program in, each value as the
/// configuration wrote it, how many agents run on it at once, none when
/// it states none, and its `usage`, the path of the host's own reading of
/// it as the configuration wrote it, its `~` and `$VAR` read only when
/// the reading is asked, none when it names none. Its environment is an
/// agent's whole environment beyond the login environment
/// (accounts-exist-only-in-the-hosts-pools-and-no-kind-names-one). Its
/// reading is what its program reports in a session flume started, kept
/// in the account's own document, or the host's reading where that is
/// newer
/// (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    pub name: String,
    pub program: String,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agents: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<String>,
}

/// The host's own reading of an account, as the file its `usage` names
/// holds it: when the host read the account's allowance, by the host's
/// clock, and each of its usage windows. flume reads it and never writes
/// or keeps it
/// (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started,
/// a-held-seat-takes-no-start-before-the-reset-its-reading-names).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostUsage {
    pub read_at: Seconds,
    pub windows: Vec<UsageWindow>,
}

/// A pool of accounts, in order, the strategy by which one is chosen at
/// each start, and the whole percentage of a window past which an account
/// takes no new start, none when the pool states none and 100 holds
/// (an-account-past-its-threshold-takes-no-new-start).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pool {
    pub strategy: Strategy,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub threshold: Option<u32>,
    pub accounts: Vec<Account>,
}

/// An account's reading, kept in its own document by flume alone: when
/// flume took it, by the host's clock, the agent whose start's program
/// reported it, by its identity, the session it came from, none when the
/// agent's record names none, and each of its usage windows
/// (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).
/// The host's state directory writes `taken_at` as RFC 3339's with its
/// offset, UTC written `Z`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountReading {
    #[serde(with = "rfc3339")]
    pub taken_at: Seconds,
    pub agent: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    pub windows: Vec<UsageWindow>,
}

/// One usage window of an account's allowance: its name as the program
/// gives it, how much of it is used in hundredths of a percent, 0 to
/// 10000, and when it resets, none when the report gives none. The
/// host's state directory writes `used` as a share from 0 to 100, from
/// its hundredths, 42 or 23.5, and `resets_at` as RFC 3339's with its
/// offset, UTC written `Z`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsageWindow {
    pub name: String,
    #[serde(with = "share")]
    pub used: u32,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "rfc3339_or_none"
    )]
    pub resets_at: Option<Seconds>,
}

/// A time by the host's clock as RFC 3339 writes it, UTC written `Z`, the
/// seconds whole.
pub fn rfc3339_of(seconds: Seconds) -> String {
    i64::try_from(seconds)
        .ok()
        .and_then(|seconds| chrono::DateTime::<chrono::Utc>::from_timestamp(seconds, 0))
        .map(|at| at.to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
        .unwrap_or_else(|| seconds.to_string())
}

/// A time RFC 3339 writes with its offset, read as seconds by the host's
/// clock, a fraction of a second dropped. None when RFC 3339 cannot read
/// it or it is before 1970.
pub fn rfc3339_read(written: &str) -> Option<Seconds> {
    chrono::DateTime::parse_from_rfc3339(written)
        .ok()
        .and_then(|at| Seconds::try_from(at.timestamp()).ok())
}

/// A time written as RFC 3339's.
pub(crate) mod rfc3339 {
    use crate::Seconds;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(seconds: &Seconds, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&super::rfc3339_of(*seconds))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Seconds, D::Error> {
        let written = String::deserialize(deserializer)?;
        super::rfc3339_read(&written).ok_or_else(|| {
            serde::de::Error::custom(format!("`{written}` is no time RFC 3339 reads"))
        })
    }
}

/// A time written as RFC 3339's when there is one.
mod rfc3339_or_none {
    use crate::Seconds;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(
        seconds: &Option<Seconds>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        match seconds {
            Some(seconds) => super::rfc3339::serialize(seconds, serializer),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<Seconds>, D::Error> {
        match Option::<String>::deserialize(deserializer)? {
            Some(written) => super::rfc3339_read(&written).map(Some).ok_or_else(|| {
                serde::de::Error::custom(format!("`{written}` is no time RFC 3339 reads"))
            }),
            None => Ok(None),
        }
    }
}

/// Hundredths of a percent written as a share from 0 to 100, a whole
/// number when it is one.
mod share {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(hundredths: &u32, serializer: S) -> Result<S::Ok, S::Error> {
        match hundredths % 100 {
            0 => serializer.serialize_u32(hundredths / 100),
            _ => serializer.serialize_f64(f64::from(*hundredths) / 100.0),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u32, D::Error> {
        let share = f64::deserialize(deserializer)?;
        if !(0.0..=100.0).contains(&share) {
            return Err(serde::de::Error::custom(format!(
                "{share} is not a share from 0 to 100"
            )));
        }
        Ok((share * 100.0).round() as u32)
    }
}

/// A repository as the host's configuration names it: by its address,
/// `<owner>/<name>` as its clone's `origin` gives it on its forge, else by
/// its folder. The host's tables for a repository are the address's when
/// the configuration has a table under it, whole, and the folder's
/// otherwise.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepositoryName {
    /// `<owner>/<name>` as its clone's origin gives it on its forge; none
    /// where it has no forge origin, or a place held none.
    pub address: Option<String>,
    /// The folder that holds it, as a launch names it.
    pub folder: String,
}

impl RepositoryName {
    /// A repository named by its folder alone, with no address.
    pub fn of_folder(folder: impl Into<String>) -> RepositoryName {
        RepositoryName {
            address: None,
            folder: folder.into(),
        }
    }
}

/// Where a place's stream came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StreamFrom {
    /// The launch named it.
    Launch,
    /// The intent's affinity stood in it, which the event of a launch can
    /// name and no launch of flume gives.
    Intent,
    /// The host's selector for the repository and kind.
    HostRepositoryKind,
    /// The host's selector for the repository.
    HostRepository,
    /// The host's selector for the kind.
    HostKind,
    /// The place's drive's own stream, where an attachment of the host
    /// names the drive
    /// (an-attached-drives-places-run-in-a-stream-of-the-drives-own).
    Drive,
    /// Nothing named one.
    Default,
    /// A live control's move gave it, after the launch
    /// (a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents).
    Move,
}

/// A drive that an attachment of the host names: its id, and its name
/// where the attachment gives one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttachedDrive {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// A stream by its name, where it came from, the match of the selector
/// that gave it, none where no selector did, and the id of the live
/// control whose move gave it, none where no move did. Each is left out of
/// the JSON where none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StreamHeld {
    pub name: String,
    pub from: StreamFrom,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selector: Option<SelectorMatch>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub control: Option<String>,
}

/// Where a stage's pool came from: its stream's `pool`, or the host's
/// own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PoolFrom {
    Stream,
    Host,
}

/// A pool by its name and where it came from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PoolNamed {
    pub name: String,
    pub from: PoolFrom,
}

/// The host's room lock, held while this guard lives and released when
/// it is dropped (flume-chooses-an-account-at-each-start-under-the-room-lock).
pub struct RoomGuard(#[allow(dead_code)] Box<dyn Send>);

impl RoomGuard {
    /// A guard that keeps the lock as long as `held` lives.
    pub fn new(held: impl Send + 'static) -> RoomGuard {
        RoomGuard(Box::new(held))
    }
}

impl std::fmt::Debug for RoomGuard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("RoomGuard")
    }
}

/// The settings the host's configuration gives a kind's agents in one
/// repository and one stream, each value as the configuration wrote it,
/// each table none when the configuration gives none
/// (an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostSettings {
    /// For the kind in one repository.
    pub repository: KindSettings,
    /// For every kind in the repository, its
    /// `[repos."<repository>".agents]`, beneath its table for the kind.
    #[serde(default)]
    pub every_kind: Settings,
    /// For the kind in every repository.
    pub kind: KindSettings,
    /// For every agent in the stream, its `[agents.streams.<stream>]`.
    #[serde(default)]
    pub stream: Settings,
    /// For every agent on the host, its `[agents]`.
    #[serde(default)]
    pub every_agent: Settings,
    /// Whose setup its agents' sessions start with, its `[agents] servers`.
    #[serde(default)]
    pub servers: crate::Servers,
    /// The folder of each plugin, its `[plugins]`, by the plugin's name.
    #[serde(default)]
    pub plugins: BTreeMap<String, String>,
}

/// The run a source declares for a role's address, as the
/// `[roles."<stream>/<role>"]` entry of the roles file its declaration
/// names gives it: the source that declares it; the repository it is
/// launched in, by its location on the host, and the kind it is launched
/// as, one of its source's own named by its name, its version the
/// locks'; at the priority given, zero where it gives none; on the base
/// named, the repository's default branch where it names none; with the
/// brief, the place's name (else `<stream>-<role>`), the intent, its words
/// and the agents' settings it gives, each none where it gives none; the words of
/// what the role answers, which a stage's prompt gives; and whether it
/// stands behind its address's stream. Its stream is its address's, and
/// it names none of its own
/// (a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoleRun {
    #[serde(default)]
    pub source: String,
    /// The repository the run is launched in; for a standing role's
    /// entry, which gives `repositories`, the first of them.
    pub repository: String,
    /// A standing role's repositories, by their locations on the host,
    /// in the entry's order, its place holding a checkout of each. None
    /// when the entry gives `repository`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub repositories: Vec<String>,
    pub kind: String,
    #[serde(default)]
    pub priority: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brief: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intent: Option<String>,
    /// The words of `intent`, which each agent of the run starts with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intent_brief: Option<String>,
    #[serde(default, skip_serializing_if = "RoleAgents::is_empty")]
    pub agents: RoleAgents,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answers: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub answerer: bool,
    /// The kinds the run's session launches its projects as, each by its
    /// name as a launch names it, with the words of when it serves, which
    /// its prompt gives; none when the entry names none. flume checks no
    /// kind against a source, and refuses no launch for its kind not
    /// being named here.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub kinds: BTreeMap<String, String>,
}

/// The folder a standing role's checkout of the repository at `location`
/// takes under its place's location: the location's last part, a
/// trailing `.git` dropped, so a bare repository's `flume.git` gives
/// `flume`.
pub fn checkout_folder(location: &str) -> String {
    let last = location
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or_default();
    last.strip_suffix(".git").unwrap_or(last).to_string()
}

/// The settings a role's entry gives its run's agents under its `agents`
/// table, as a launch's `--agent` gives them: every stage's, and each
/// stage's by the stage's name under `stages`, which come before every
/// stage's. None when it gives none.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoleAgents {
    #[serde(default, skip_serializing_if = "is_unset")]
    pub every_stage: Settings,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub stages: BTreeMap<String, Settings>,
}

impl RoleAgents {
    /// Whether the entry gives its run's agents no setting.
    pub fn is_empty(&self) -> bool {
        is_unset(&self.every_stage) && self.stages.is_empty()
    }
}

/// Whether settings give nothing.
fn is_unset(settings: &Settings) -> bool {
    *settings == Settings::default()
}

/// The standing agent a source declares for a role's address, as its
/// roles file's entry gives it with `agent`: the source that declares
/// it; the name the terminal knows the agent by, which a caller keeps
/// standing; the session it lives in when the entry names one, else its
/// address's stream's own; the words of what the role answers; and
/// whether it stands behind its address's stream. It is found in its
/// address's stream's terminal, the address's ends go into it, and flume
/// starts, wakes and keeps nothing of it
/// (a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StandingAgent {
    #[serde(default)]
    pub source: String,
    pub agent: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answers: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub answerer: bool,
}

/// An address a source declares carried, `carried = true`, its run on
/// another host and its stream that host's: the source, and the words of
/// what the role answers when it gives them. flume launches nothing for
/// it and keeps its ends pending.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CarriedRole {
    pub source: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answers: Option<String>,
}

/// What one entry of a source's roles file declares for its address: a
/// run, a standing agent, or the address carried to another host.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoleEntry {
    Run(Box<RoleRun>),
    Standing(StandingAgent),
    Carried(CarriedRole),
}

impl RoleEntry {
    /// The source that declares it.
    pub fn source(&self) -> &str {
        match self {
            RoleEntry::Run(run) => &run.source,
            RoleEntry::Standing(agent) => &agent.source,
            RoleEntry::Carried(carried) => &carried.source,
        }
    }

    /// The words of what the role answers, none where it gives none.
    pub fn answers(&self) -> Option<&str> {
        match self {
            RoleEntry::Run(run) => run.answers.as_deref(),
            RoleEntry::Standing(agent) => agent.answers.as_deref(),
            RoleEntry::Carried(carried) => carried.answers.as_deref(),
        }
    }

    /// Whether it stands behind its address's stream; a carried address
    /// never does.
    pub fn answerer(&self) -> bool {
        match self {
            RoleEntry::Run(run) => run.answerer,
            RoleEntry::Standing(agent) => agent.answerer,
            RoleEntry::Carried(_) => false,
        }
    }
}

/// An entry of a source's roles file that declares nothing for its
/// address: the address as the entry names it, the source, and why: the
/// entry at fault, its address's stream one the host does not declare,
/// the address another entry declares too, or another address whose run
/// would be the same place (one-live-place-for-each-repository-kind-and-name).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoleRefused {
    pub address: String,
    pub source: String,
    pub reason: String,
}

/// A source's roles file that cannot be read, so declares no role: the
/// file as the source's declaration names it, read, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RolesUnread {
    pub file: String,
    pub reason: String,
}

/// A role's address and the source that declares it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct DeclaredBy {
    pub address: String,
    pub source: String,
}

/// Who stands behind a stream: the one role its sources declare to, an
/// address of the stream, with its source; or the roles that each
/// declare to, two or more, so none stands behind it
/// (the-answerer-behind-a-stream-gets-each-stall-of-its-places).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StreamAnswerer {
    Stands(DeclaredBy),
    Contested { roles: Vec<DeclaredBy> },
}

/// A role a source declares with the words of what it answers: its
/// address, its stream and the words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnsweringRole {
    pub address: String,
    pub stream: String,
    pub answers: String,
}

/// What the host's sources declare of roles, read from the roles file
/// each source's declaration names as they stand when asked, and never
/// kept: each address one entry declares, with that entry; each entry
/// that declares nothing for its address, with why; and each source whose
/// roles file cannot be read, by the source, with the file and why.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostRoles {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub declared: BTreeMap<String, RoleEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub refused: Vec<RoleRefused>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub unread: BTreeMap<String, RolesUnread>,
}

impl HostRoles {
    /// What the sources declare for `address`, or why nothing is: each
    /// entry's reason that names it and declares nothing, else that no
    /// source declares it.
    pub fn declared(&self, address: &str) -> Result<RoleEntry, String> {
        if let Some(entry) = self.declared.get(address) {
            return Ok(entry.clone());
        }
        let mut reasons: Vec<&str> = vec![];
        for refused in self
            .refused
            .iter()
            .filter(|refused| refused.address == address)
        {
            if !reasons.contains(&refused.reason.as_str()) {
                reasons.push(&refused.reason);
            }
        }
        if reasons.is_empty() {
            Err(format!("no source of the host declares {address}"))
        } else {
            Err(reasons.join("; "))
        }
    }

    /// The run a source declares for `address`. None when it declares a
    /// standing agent, a carried address or nothing.
    pub fn run(&self, address: &str) -> Option<RoleRun> {
        match self.declared.get(address) {
            Some(RoleEntry::Run(run)) => Some(RoleRun::clone(run)),
            _ => None,
        }
    }

    /// Each address a source declares a standing agent for, by the
    /// address.
    pub fn standing(&self) -> BTreeMap<String, StandingAgent> {
        self.declared
            .iter()
            .filter_map(|(address, entry)| match entry {
                RoleEntry::Standing(agent) => Some((address.clone(), agent.clone())),
                _ => None,
            })
            .collect()
    }

    /// Who stands behind `stream`. None when no declared role stands
    /// behind it.
    pub fn answerer(&self, stream: &str) -> Option<StreamAnswerer> {
        let mut roles: Vec<DeclaredBy> = self
            .declared
            .iter()
            .filter(|(address, entry)| entry.answerer() && stream_of(address) == stream)
            .map(|(address, entry)| DeclaredBy {
                address: address.clone(),
                source: entry.source().to_string(),
            })
            .collect();
        match roles.len() {
            0 => None,
            1 => roles.pop().map(StreamAnswerer::Stands),
            _ => Some(StreamAnswerer::Contested { roles }),
        }
    }

    /// Every address a source declares with the words of what it
    /// answers, a run's, a standing agent's or a carried one's, each with
    /// its stream and its words, in the addresses' order.
    pub fn answering(&self) -> Vec<AnsweringRole> {
        self.declared
            .iter()
            .filter_map(|(address, entry)| {
                entry.answers().map(|answers| AnsweringRole {
                    address: address.clone(),
                    stream: stream_of(address).to_string(),
                    answers: answers.to_string(),
                })
            })
            .collect()
    }
}

/// A source the host's configuration declares by a file of its own in its
/// sources directory, the file's name less `.toml` being the source's:
/// the file, and the directory its packages lie in or why the file
/// cannot be read
/// (a-hosts-sources-declare-where-its-packages-lie-and-holding-one-runs-nothing).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostSource {
    pub file: String,
    pub read: HostSourceRead,
}

/// A source's file read: the directory holding its packages, and the file
/// in which it declares its roles when it names one, none when it names
/// none, each leading `~` read as the host user's home; or why the file
/// cannot be read, a name that is flume's own source's, the repository's
/// or a launch's among the reasons.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HostSourceRead {
    Read {
        kinds_dir: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        roles: Option<String>,
    },
    CouldNotRead {
        reason: String,
    },
}

/// Whether a recipient's name is a role's address, `<stream>/<role>`,
/// each part a word of letters, digits, `.`, `_` and `-`: the role a
/// source declares for a stream. Any other name is a session's
/// (a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares).
pub fn is_address(name: &str) -> bool {
    let word = |part: &str| {
        !part.is_empty()
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    };
    name.split_once('/')
        .is_some_and(|(stream, role)| word(stream) && word(role))
}

/// The address of the agent of the place `short`, `<kind>--<name>`, whose
/// launch drew `token`: `place/<kind>--<name>/<token>`. Its three parts keep
/// it apart from a role's address, and its token apart from every other
/// launch of the place's name
/// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
pub fn place_address(short: &str, token: &str) -> String {
    format!("place/{short}/{token}")
}

/// The short name and the token of the place whose agent `address` names,
/// as [`place_address`] writes it; none where it is no such address.
pub fn place_of(address: &str) -> Option<(&str, &str)> {
    let (short, token) = address.strip_prefix("place/")?.split_once('/')?;
    let (kind, name) = short.split_once("--")?;
    (!kind.is_empty() && !name.is_empty() && !token.is_empty() && !token.contains('/'))
        .then_some((short, token))
}

/// The role an address names, its part after its stream.
pub fn role_of(address: &str) -> &str {
    address.split_once('/').map_or(address, |(_, role)| role)
}

/// The stream an address names, its part before its role: the stream a
/// role's run runs in and its standing agent is found in.
pub fn stream_of(address: &str) -> &str {
    address.split_once('/').map_or("", |(stream, _)| stream)
}

/// What holds a start's processes: the words a terminal starts its
/// program after, and the scope they make; none of either where the host
/// has no scope, and then the start's secret in its environment alone
/// marks what it started
/// (every-process-of-a-stages-agent-ends-with-the-agent). Where the host
/// holds its starts in scopes and could make none, `unscoped` says why,
/// since the start then runs in its terminal's cgroup, which a memory
/// kill shares (a-memory-kill-ends-only-the-work-it-kills-in); none
/// otherwise.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartHold {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub words: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unscoped: Option<String>,
}

/// An end of a start's hold: every process of it ended, or what it left,
/// in the host's words
/// (every-process-of-a-stages-agent-ends-with-the-agent).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "end", rename_all = "snake_case")]
pub enum HoldEnded {
    Ended,
    Left { words: String },
}

/// What a host that builds no hold answers an end of one.
pub const ENDS_NO_HOLD: &str = "this host ends no start's processes";

/// The host's facts.
pub trait Host: Send + Sync {
    /// The host's clock.
    fn now(&self) -> Seconds;

    /// How long this process has run by a clock that stands still while the
    /// computer sleeps, as every timer of the process does. The host's clock
    /// goes on meanwhile, so what the two differ by between two readings is
    /// how long the computer slept.
    fn awake(&self) -> Seconds;

    /// A wait inside a command of flume's.
    fn sleep(&self, seconds: Seconds);

    /// When the host last booted, by its clock. No process flume recorded
    /// before it outlives it, so a start begun before it is exited by the
    /// reboot, whatever its terminal brings back
    /// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    /// None by default, a host that gives none, whose starts' watches
    /// answer alone.
    fn booted_at(&self) -> Option<Seconds> {
        None
    }

    /// When the user of this process last signed in on the host, by its
    /// clock, while they are. A sign-out ends the agents of its user, so a
    /// start begun before it whose agent does not live was cut off by the
    /// sign-out before it. None by default, and on a host that gives no such
    /// time: flume then says nothing of a sign-out.
    fn signed_in_at(&self) -> Option<Seconds> {
        None
    }

    /// Whether the system recorded, from `from` to `to`, that it shut down or
    /// that this process's user signed out. False by default, and on a host
    /// that keeps no such record: flume then doesn't say that a stop explains
    /// an end before it.
    fn stopped_between(&self, from: Seconds, to: Seconds) -> bool {
        let _ = (from, to);
        false
    }

    /// A secret no other start has
    /// (an-agent-stops-short-only-through-flume-with-its-starts-secret).
    fn secret(&self) -> Secret;

    /// A file's write time by the host's clock, if it exists.
    fn write_time(&self, path: &str) -> Option<Seconds>;

    /// This command of flume's, as held state names the launch making a
    /// place.
    fn command(&self) -> String;

    /// flume's own executable by its absolute path, which a command
    /// stage's run script runs as flume's launcher and to tell flume its
    /// exit (a-commands-run-script-keeps-its-output-and-tells-its-exit).
    fn launcher(&self) -> String;

    /// Whether a command of flume's named in held state still lives
    /// (no-act-leaves-a-worktree-or-branch-that-the-held-state-does-not-name).
    fn alive(&self, command: &str) -> bool;

    /// The host's own name, the one that its attach kept, else the one that
    /// its system gives (a-host-is-named-once-at-its-first-attach), which a
    /// take on a stop-short's answer records, so a command reads whether the
    /// take's command lives only on the host it was taken on. Empty by
    /// default, a host that gives none, whose takes no host reads as its own.
    fn machine(&self) -> String {
        String::new()
    }

    /// Whether [`Host::machine`] is the name that an attach kept. False by
    /// default, a host whose name is its system's.
    fn machine_kept(&self) -> bool {
        false
    }

    /// The bound on agents running that the host's configuration states,
    /// every caller's counted together. None when it states none, and
    /// then the host keeps no queue
    /// (how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it).
    fn bound(&self) -> Option<u32>;

    /// The recipient the calling command's environment names in
    /// `FLUME_RECIPIENT`, a launch's default recipient. None when it
    /// names none.
    fn recipient(&self) -> Option<String>;

    /// The settings the host's configuration gives `kind`'s agents in
    /// `repository` and in `stream`, the place's, and every agent's, as
    /// it stands now: read at every start, never kept in held state. The
    /// repository's tables are its address's when the configuration has a
    /// table under it, whole, else its folder's
    /// (an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order).
    fn settings(&self, repository: &RepositoryName, kind: &str, stream: &str) -> HostSettings;

    /// The sources of context that the host's configuration names, its
    /// `[context]`, by their names, as it stands now, each file with its
    /// text
    /// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
    fn context_sources(&self) -> BTreeMap<String, crate::ContextSource>;

    /// What the host's sources declare of roles, read from their roles
    /// files as they stand now, and never kept.
    fn roles(&self) -> HostRoles;

    /// What the sources declare for a role's address, or why nothing is,
    /// as they stand now.
    fn declared(&self, address: &str) -> Result<RoleEntry, String> {
        self.roles().declared(address)
    }

    /// The run a source declares for a role's address, as it stands now.
    /// None when it declares no run for it.
    fn role(&self, address: &str) -> Option<RoleRun> {
        self.roles().run(address)
    }

    /// Each address a source declares a standing agent for, by the
    /// address, as the sources stand now: read at each delivery and each
    /// status, never kept, and none of them a run's, which `role` gives.
    fn standing(&self) -> BTreeMap<String, StandingAgent> {
        self.roles().standing()
    }

    /// Who stands behind `stream`, as the sources stand now. None when
    /// no role does.
    fn answerer(&self, stream: &str) -> Option<StreamAnswerer> {
        self.roles().answerer(stream)
    }

    /// Every address a source declares with the words of what it
    /// answers, as the sources stand now.
    fn answering(&self) -> Vec<AnsweringRole> {
        self.roles().answering()
    }

    /// The streams the host's configuration declares, by name, as it
    /// stands now: `default` among them always, held by the host's bound
    /// alone when no `[streams.default]` table states its own.
    fn streams(&self) -> BTreeMap<String, Stream>;

    /// The stream the host's selectors give `kind` in `repository`, as
    /// they stand now: the first selector that gives one, for the
    /// repository and kind, else for the kind, else for the repository,
    /// with where it came from and the selector's match; none when none
    /// gives one. The repository is named by its address where any
    /// selector names that address, else by its folder
    /// (the-hosts-selectors-give-a-places-stream-and-label-in-one-order).
    fn stream_for(&self, repository: &RepositoryName, kind: &str) -> Option<StreamHeld>;

    /// The label the host's selectors give `kind` in `repository`, as
    /// they stand now, in the order and by the name [`Host::stream_for`]
    /// reads them, with where it came from and the selector's match; none
    /// when none gives one.
    fn label_for(&self, repository: &RepositoryName, kind: &str) -> Option<LabelHeld>;

    /// The host's configuration as it stands now: every value with its
    /// layer, whether the local layer was taken, and each key passed over
    /// with its pin.
    fn configuration(&self) -> HostConfiguration;

    /// The pool of a place in `stream`, as the host's configuration
    /// stands now: the stream's own, else the host's, with where it came
    /// from. None when neither names one, and then the place's agents run
    /// under no account.
    fn pool_for(&self, stream: &str) -> Option<PoolNamed>;

    /// The multiplexer, view and terminal app of a place in `stream`, as
    /// the host's configuration stands now: each the stream's own, else
    /// the host's, else the default the host's reader names, with where
    /// it came from.
    fn display_for(&self, stream: &str) -> StreamDisplay;

    /// The pool the host's configuration declares under `name`, as it
    /// stands now.
    fn pool(&self, name: &str) -> Option<Pool>;

    /// A variable of the host user's login environment, `HOME` among
    /// them, never of the calling command's session. None when it lacks
    /// it (an-agent-gets-only-its-prompts-settings-identity-and-place-in-its-login-environment).
    fn login(&self, name: &str) -> Option<String>;

    /// The file that a command's program `name` finds in the host user's
    /// login environment, by its whole path: the first on the folders of its
    /// `PATH` that may run, or the file itself where `name` is a whole path.
    /// None where it finds none.
    fn program(&self, name: &str) -> Option<String>;

    /// The host's own reading of an account in the file at `path`, an
    /// absolute path, as it stands now, read and never written; or why
    /// there is none, in words that name no path
    /// (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).
    fn usage(&self, path: &str) -> Result<HostUsage, String>;

    /// A line written to the host's log, for what fails nothing, as a
    /// clue that failed to show.
    fn log(&self, line: &str);

    /// The host-wide lock over the room, held until the guard is dropped,
    /// so two starts at once never pass the bound
    /// (flume-chooses-an-account-at-each-start-under-the-room-lock).
    fn room(&self) -> RoomGuard;

    /// The host-wide lock over the settle of the place `place`, held until
    /// the guard is dropped, so no two settles of one place run at once,
    /// whichever process runs them, while the settles of two places run
    /// side by side (flume-host-decides-each-places-events-in-turn,
    /// places-are-independent). Where `waits`, it waits for the settle of
    /// the place that holds it, and for that settle alone; otherwise it
    /// answers none while another settle holds it.
    fn settle_lock(&self, place: &PlaceId, waits: bool) -> Option<RoomGuard>;

    /// The most places flume host settles at one time, each in its own
    /// task, `[host] max_settles` as the host's configuration stands now
    /// (workers-within-their-tools-limit). `MAX_SETTLES` by default.
    fn max_settles(&self) -> usize {
        MAX_SETTLES
    }

    /// The kinds that the host takes, `[host] kinds` as the host's
    /// configuration stands now; every kind by default.
    fn kinds_taken(&self) -> KindsTaken {
        KindsTaken::Every
    }

    /// The sources the host's configuration declares, by name, as they
    /// stand now, each source's fault its own. None by default, a host
    /// with no sources directory.
    fn sources(&self) -> BTreeMap<String, HostSource> {
        BTreeMap::new()
    }

    /// The directory the host's configuration keeps its sources' files in,
    /// a source named by `<source>.toml` there. None by default.
    fn sources_dir(&self) -> Option<String> {
        None
    }

    /// The host's lock of kinds, `$XDG_CONFIG_HOME/flume/flume.lock`, read
    /// as it stands (nothing-from-outside-runs-unlocked). None by default,
    /// a host that keeps no lock.
    fn kinds_lock(&self) -> Option<String> {
        None
    }

    /// The span after which an end pending for a recipient is expired,
    /// `[host] ends_expire` as the host's configuration stands now, read
    /// at each delivery's record and fixed there
    /// (a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown).
    /// `ENDS_EXPIRE` by default.
    fn ends_expire(&self) -> Seconds {
        ENDS_EXPIRE
    }

    /// Each recipient that keeps its own position in a store of its own,
    /// `[host] readers_with_storage` as the host's configuration stands
    /// now, for which flume holds no position. None by default
    /// (a-reader-with-storage-of-its-own-is-named-by-the-hosts-configuration).
    fn readers_with_storage(&self) -> Vec<String> {
        vec![]
    }

    /// The managed layer's `[telemetry]` as the host's configuration
    /// stands now. None when it gives none, and then flume sends nothing
    /// (flumes-telemetry-goes-only-where-the-hosts-managed-layer-says).
    /// None by default.
    fn telemetry(&self) -> Option<TelemetryTable> {
        None
    }

    /// The managed layer's `[set]` as the host's configuration stands
    /// now: the set of tools that the host runs together with flume, with
    /// its version and each tool's. None when it gives none, and by default
    /// (flume-reads-the-sets-versions-from-its-managed-layers-set-table).
    fn set_versions(&self) -> Option<SetVersions> {
        None
    }

    /// Each drive that an attachment of the host names, by its id with
    /// the name the attachment gives it, in order of the id, as the
    /// attachments stand now; none on a host that is not attached or whose
    /// attachments cannot be read, and none by default
    /// (a-places-drive-is-the-one-its-launch-names). A drive that two
    /// attachments name takes the name the first gives, in the order of
    /// the accounts' ids.
    fn attached_drives(&self) -> Vec<AttachedDrive> {
        Vec::new()
    }

    /// The folder of the host's one clone of the repository whose address
    /// is `repository`, `<owner>/<name>`: the folder that holds the clone's
    /// bare repository under the root of clones that the host's
    /// configuration names, as it stands now. None where no bare
    /// repository stands there, where the configuration names no root, and
    /// by default, a host that keeps no clone. flume finds an offer's
    /// repository by its address here alone, makes no folder of its own
    /// and clones nothing
    /// (flume-hosts-clone-is-the-hosts-one-clone-of-a-repository,
    /// flume-host-finds-an-offers-repository-under-the-clone-root-its-configuration-names).
    fn clone_of(&self, _repository: &str) -> Option<String> {
        None
    }

    /// The hold of the start whose secret is `secret`: the words its
    /// terminal starts its program after and the scope they make. None of
    /// either by default, a host that builds no hold
    /// (every-process-of-a-stages-agent-ends-with-the-agent).
    fn hold(&self, _secret: &Secret) -> StartHold {
        StartHold::default()
    }

    /// Ends every process of the start whose secret is `secret`, its
    /// scope's and each that carries its mark, and answers whether any
    /// was left. Left, in words saying so, by default, a host that ends
    /// no hold (every-process-of-a-stages-agent-ends-with-the-agent).
    fn end_hold(&self, _secret: &Secret) -> HoldEnded {
        HoldEnded::Left {
            words: ENDS_NO_HOLD.into(),
        }
    }
}

/// flume's own span after which an end pending for a recipient is
/// expired, when the host's configuration gives none: a week.
pub const ENDS_EXPIRE: Seconds = 7 * 24 * 60 * 60;

/// flume's own count of the places flume host settles at one time, each
/// in its own task, when the host's configuration gives none: the count of
/// places status reads side by side (workers-within-their-tools-limit).
pub const MAX_SETTLES: usize = 8;
