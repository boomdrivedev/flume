//! The keys that flume knows in the host's configuration, and the one pass
//! that judges a layer's keys before anything reads a value
//! (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
//!
//! The pass gives every fault of the layer on one line, in the order of
//! their keys in the file, each with what to write: a key flume does not
//! know, with the closest key its table takes; an old key, with its new
//! name (settings-keys-that-mislead-take-a-plainer-name); a length of time
//! with no unit (a-length-of-time-is-a-whole-number-and-one-unit); a
//! `[host] pin` that names a key by its old name; and a stream or a label
//! in a kind's or a repository's table, with the selector that gives it
//! (the-hosts-selectors-give-a-places-stream-and-label-in-one-order).
//!
//! It never enters what an agent program, an environment or a collector
//! reads. The words give the value of a length of time and of no other
//! key, since a file can hold a secret; but a selector is named by its
//! match, and a stream or a label is given in the selector to write.

use super::config::{dotted, key_path, quoted, SELECTORS};
use flume_seams::SelectorMatch;
use toml::de::{DeTable, DeValue};
use toml::Value;

/// What a known key holds, as the pass reads it.
enum Holds {
    /// A value that the reader judges, or another program's, which the
    /// pass never enters.
    Value,
    /// A length of time.
    Time,
    /// A length of time of at least a second.
    Span,
    /// The dotted keys of `[host] pin`.
    Pins,
    /// A table of keys.
    Table(&'static Keys),
    /// A table whose names the writer chooses, each name a table of keys.
    Named(&'static Keys),
    /// A list of tables of keys.
    List(&'static Keys),
}

/// The keys of one table.
struct Keys {
    /// The keys it takes, in the order the words list them.
    takes: &'static [&'static [(&'static str, Holds)]],
    /// Each old key, with its new name.
    old: &'static [(&'static str, &'static str)],
    /// Whose settings it holds, where it is an agents table.
    whose: Option<&'static str>,
    /// Whether the host's selectors give the `stream` and the `label` that
    /// it once held.
    selected: bool,
}

/// A table with no old key and no words of its own.
const PLAIN: Keys = Keys {
    takes: &[],
    old: &[],
    whose: None,
    selected: false,
};

/// The top of the file.
static FILE: Keys = Keys {
    takes: &[&[
        ("host", Holds::Table(&HOST)),
        ("streams", Holds::Named(&STREAM)),
        ("pools", Holds::Named(&POOL)),
        (SELECTORS, Holds::List(&SELECTOR)),
        ("kinds", Holds::Named(&KIND)),
        (REPOSITORIES, Holds::Named(&REPOSITORY)),
        ("agents", Holds::Table(&EVERY_AGENT)),
        ("plugins", Holds::Value),
        ("context", Holds::Named(&CONTEXT)),
        ("telemetry", Holds::Table(&TELEMETRY)),
        ("set", Holds::Table(&SET)),
    ]],
    ..PLAIN
};

static HOST: Keys = Keys {
    takes: &[&[
        ("max_agents", Holds::Value),
        ("multiplexer", Holds::Value),
        ("view", Holds::Value),
        ("terminal_app", Holds::Value),
        ("pool", Holds::Value),
        ("ends_expire", Holds::Span),
        ("max_settles", Holds::Value),
        ("readers_with_storage", Holds::Value),
        ("clones", Holds::Value),
        ("main_checkouts", Holds::Value),
        ("fetcher", Holds::Value),
        ("kinds", Holds::Value),
        ("inbox", Holds::Value),
        ("sources", Holds::Value),
        ("pin", Holds::Pins),
    ]],
    old: &[("agents", "max_agents"), ("terminal", "multiplexer")],
    ..PLAIN
};

static STREAM: Keys = Keys {
    takes: &[&[
        ("max_agents", Holds::Value),
        ("priority", Holds::Value),
        ("pool", Holds::Value),
        ("threshold", Holds::Value),
        ("session", Holds::Value),
        ("multiplexer", Holds::Value),
        ("view", Holds::Value),
        ("terminal_app", Holds::Value),
        ("title", Holds::Value),
        ("labels", Holds::Named(&LABEL)),
        ("kinds", Holds::Named(&STREAMS_KIND)),
    ]],
    old: &[("agents", "max_agents")],
    ..PLAIN
};

static LABEL: Keys = Keys {
    takes: &[&[("owed", Holds::Value), ("reserved", Holds::Value)]],
    ..PLAIN
};

static STREAMS_KIND: Keys = Keys {
    takes: &[&[
        ("session", Holds::Value),
        ("stages", Holds::Named(&STREAMS_STAGE)),
    ]],
    ..PLAIN
};

static STREAMS_STAGE: Keys = Keys {
    takes: &[&[("session", Holds::Value)]],
    ..PLAIN
};

static POOL: Keys = Keys {
    takes: &[&[
        ("strategy", Holds::Value),
        ("threshold", Holds::Value),
        ("accounts", Holds::List(&ACCOUNT)),
    ]],
    ..PLAIN
};

static ACCOUNT: Keys = Keys {
    takes: &[&[
        ("name", Holds::Value),
        ("program", Holds::Value),
        ("env", Holds::Value),
        ("max_agents", Holds::Value),
        ("usage", Holds::Value),
    ]],
    old: &[("agents", "max_agents")],
    ..PLAIN
};

static SELECTOR: Keys = Keys {
    takes: &[&[
        (MATCH, Holds::Table(&SELECTORS_MATCH)),
        ("stream", Holds::Value),
        ("label", Holds::Value),
    ]],
    ..PLAIN
};

static SELECTORS_MATCH: Keys = Keys {
    takes: &[&[("repository", Holds::Value), ("kind", Holds::Value)]],
    ..PLAIN
};

static KIND: Keys = Keys {
    takes: &[&[("agents", Holds::Table(&KINDS_AGENTS))]],
    selected: true,
    ..PLAIN
};

static REPOSITORY: Keys = Keys {
    takes: &[&[
        ("agents", Holds::Table(&REPOSITORYS_AGENTS)),
        ("kinds", Holds::Named(&KIND)),
    ]],
    selected: true,
    ..PLAIN
};

/// What every agents table takes. `model`, `effort` and `mode` can each be
/// a table that names programs, which the reader judges.
const AGENT: &[(&str, Holds)] = &[
    ("model", Holds::Value),
    ("effort", Holds::Value),
    ("mode", Holds::Value),
    ("instructions", Holds::Value),
    ("keep_open", Holds::Time),
    ("hibernate_after", Holds::Time),
    ("drive_variables", Holds::Value),
    ("memories", Holds::Value),
    ("programs", Holds::Named(&PROGRAM)),
];

static EVERY_AGENT: Keys = Keys {
    takes: &[
        AGENT,
        &[
            ("servers", Holds::Value),
            ("streams", Holds::Named(&STREAMS_AGENTS)),
        ],
    ],
    whose: Some("for every agent"),
    ..PLAIN
};

static STREAMS_AGENTS: Keys = Keys {
    takes: &[AGENT],
    whose: Some("for every agent in a stream"),
    ..PLAIN
};

static REPOSITORYS_AGENTS: Keys = Keys {
    takes: &[AGENT],
    whose: Some("for every kind of a repository"),
    ..PLAIN
};

static KINDS_AGENTS: Keys = Keys {
    takes: &[AGENT, &[("stages", Holds::Named(&STAGES_AGENTS))]],
    whose: Some("for a kind"),
    ..PLAIN
};

static STAGES_AGENTS: Keys = Keys {
    takes: &[AGENT],
    whose: Some("for a kind's stage"),
    ..PLAIN
};

/// An agent program's own settings are that program's to judge.
static PROGRAM: Keys = Keys {
    takes: &[&[("file", Holds::Value), ("settings", Holds::Value)]],
    ..PLAIN
};

/// A source of context, whose reader judges what each key holds.
static CONTEXT: Keys = Keys {
    takes: &[&[
        ("run", Holds::Value),
        ("file", Holds::Value),
        ("plugin", Holds::Value),
    ]],
    ..PLAIN
};

static TELEMETRY: Keys = Keys {
    takes: &[&[
        ("send", Holds::Value),
        ("collector", Holds::Value),
        ("service", Holds::Value),
        ("traces", Holds::Value),
        ("metrics", Holds::Value),
        ("logs", Holds::Value),
        ("attributes", Holds::Value),
    ]],
    ..PLAIN
};

static SET: Keys = Keys {
    takes: &[&[("version", Holds::Value), ("tools", Holds::Value)]],
    ..PLAIN
};

/// The table of what one repository's agents take, and its old name.
const REPOSITORIES: &str = "repositories";
const REPOS: &str = "repos";

/// A selector's match.
const MATCH: &str = "match";

impl Keys {
    /// What `key` holds, none where the table does not take it.
    fn holds(&self, key: &str) -> Option<&'static Holds> {
        self.takes
            .iter()
            .flat_map(|group| group.iter())
            .find(|(name, _)| *name == key)
            .map(|(_, holds)| holds)
    }

    /// The names of the keys the table takes.
    fn names(&self) -> Vec<&'static str> {
        self.takes
            .iter()
            .flat_map(|group| group.iter())
            .map(|(name, _)| *name)
            .collect()
    }
}

/// Whether a stream's table takes `key`.
pub(super) fn of_a_stream(key: &str) -> bool {
    STREAM.holds(key).is_some()
}

/// Refuses the layer whose TOML is `text` where any key of it is at fault,
/// in one line that names each. A text that is no TOML is the reader's to
/// refuse.
pub(super) fn judge(text: &str) -> Result<(), String> {
    match faults(text) {
        faults if faults.is_empty() => Ok(()),
        faults => Err(refusal(&faults)),
    }
}

/// The one line that names each of `faults`.
pub(super) fn refusal(faults: &[Fault]) -> String {
    let words: Vec<&str> = faults.iter().map(|fault| fault.words.as_str()).collect();
    words.join("; ")
}

/// Each key at fault of the layer whose TOML is `text`, in the file's
/// order; none for a text that is no TOML.
pub(super) fn faults(text: &str) -> Vec<Fault> {
    let Ok(table) = DeTable::parse(text) else {
        return vec![];
    };
    let mut pass = Pass::default();
    pass.walk(table.get_ref(), &FILE, &mut vec![], "");
    pass.faults.sort_by_key(|fault| fault.at);
    pass.faults
}

/// One key at fault.
pub(super) struct Fault {
    /// Where the key lies in the text, in bytes.
    pub at: usize,
    /// The dotted key, an item of a list by its place in it.
    pub key: String,
    /// What is wrong with it and what to write, naming it.
    pub words: String,
    /// The key as the file writes it, by its path, a list's item left out.
    path: Vec<String>,
    /// The table that its new name stands in, its own where it has none.
    table: Vec<String>,
}

impl Fault {
    /// Whether the key at `path` is this one or lies under it.
    pub fn names(&self, path: &[String]) -> bool {
        path.starts_with(&self.path)
    }

    /// The table that what to write in the key's place stands in.
    pub fn table(&self) -> &[String] {
        &self.table
    }
}

/// The faults found, and the item of a list that the pass is in: how many
/// segments of the path name the list, and the item's place in it.
#[derive(Default)]
struct Pass {
    faults: Vec<Fault>,
    item: Option<(usize, usize)>,
}

impl Pass {
    /// Adds the key at `path`, which lies at `at` in the text and is wrong
    /// as `words` say.
    fn fault(&mut self, at: usize, path: &[String], words: String) {
        let key = match self.item {
            Some((list, n)) if path.len() > list => {
                format!("{}[{n}].{}", dotted(&path[..list]), dotted(&path[list..]))
            }
            _ => dotted(path),
        };
        self.faults.push(Fault {
            at,
            key,
            words,
            path: path.to_vec(),
            table: path[..path.len().saturating_sub(1)].to_vec(),
        });
    }

    /// Judges each key of `table`, one of `keys` at `path`, which the words
    /// name as `at`, nothing at the top of the file.
    fn walk(&mut self, table: &DeTable<'_>, keys: &Keys, path: &mut Vec<String>, at: &str) {
        for (name, value) in table {
            let place = name.span().start;
            let key: &str = name.get_ref();
            let value = value.get_ref();
            if path.is_empty() && key == REPOS {
                self.repos(value, place);
                continue;
            }
            let Some(holds) = keys.holds(key) else {
                let words = unknown(key, value, keys, path, at);
                path.push(key.to_string());
                self.fault(place, path, words);
                path.pop();
                continue;
            };
            path.push(key.to_string());
            match holds {
                Holds::Value => {}
                Holds::Time | Holds::Span => {
                    if let Some(words) = no_unit(value, matches!(holds, Holds::Span)) {
                        self.fault(place, path, format!("{at} {key} {words}"));
                    }
                }
                Holds::Pins => self.pins(value, place, path),
                Holds::Table(inner) => {
                    if let Some(table) = value.as_table() {
                        let at = match path.first().is_some_and(|first| first == SELECTORS) {
                            true => format!("{at}: its {key}"),
                            false => format!("[{}]", dotted(path)),
                        };
                        self.walk(table, inner, path, &at);
                    }
                }
                Holds::Named(inner) => self.named(value, inner, path),
                Holds::List(inner) => {
                    let items = value.as_array().into_iter().flat_map(|items| items.iter());
                    for (n, item) in items.enumerate() {
                        let Some(table) = item.get_ref().as_table() else {
                            continue;
                        };
                        let at = match key == SELECTORS {
                            true => selector(table, n),
                            false => format!("[{}[{n}]]", dotted(path)),
                        };
                        self.item = Some((path.len(), n));
                        self.walk(table, inner, path, &at);
                        self.item = None;
                    }
                }
            }
            path.pop();
        }
    }

    /// Judges each table of `value`, whose names the writer chose, as one
    /// of `keys`.
    fn named(&mut self, value: &DeValue<'_>, keys: &Keys, path: &mut Vec<String>) {
        for (name, table) in value.as_table().into_iter().flatten() {
            let Some(table) = table.get_ref().as_table() else {
                continue;
            };
            path.push(name.get_ref().to_string());
            let at = format!("[{}]", dotted(path));
            self.walk(table, keys, path, &at);
            path.pop();
        }
    }

    /// Names `[repos]`, the old name of `[repositories]`, by each
    /// repository it holds, and judges what each holds as if under the new
    /// name, so a person mends both at once.
    fn repos(&mut self, value: &DeValue<'_>, place: usize) {
        let mut renamed = |at, name: Option<&str>| {
            let path = |table: &str| -> Vec<String> {
                let names = [Some(table), name];
                names.into_iter().flatten().map(str::to_string).collect()
            };
            let (old, new) = (path(REPOS), path(REPOSITORIES));
            let words = format!("[{}] is now [{}]", dotted(&old), dotted(&new));
            self.faults.push(Fault {
                at,
                key: dotted(&old),
                words,
                path: old,
                table: vec![REPOSITORIES.to_string()],
            });
        };
        let given = value.as_table().filter(|table| !table.is_empty());
        let Some(given) = given else {
            renamed(place, None);
            return;
        };
        for (name, _) in given {
            renamed(name.span().start, Some(name.get_ref()));
        }
        self.named(value, &REPOSITORY, &mut vec![REPOSITORIES.to_string()]);
    }

    /// Names each pin of `value`, the host's `pin` at `path`, that names a
    /// key by its old name.
    fn pins(&mut self, value: &DeValue<'_>, place: usize, path: &[String]) {
        let pins = value.as_array().into_iter().flat_map(|pins| pins.iter());
        for pin in pins {
            let Some(old) = pin.get_ref().as_str().and_then(key_path) else {
                continue;
            };
            let mut new = old.clone();
            if new[0] == REPOS {
                new[0] = REPOSITORIES.to_string();
            }
            if new.len() == 3 && new[0] == "streams" && new[2] == "agents" {
                new[2] = "max_agents".to_string();
            }
            if new != old {
                let words = format!("[host] pin {} is now {}", dotted(&old), dotted(&new));
                self.fault(pin.span().start.max(place), path, words);
            }
        }
    }
}

/// The words for `key`, which the table of `keys` at `path` does not take,
/// and which `at` names.
fn unknown(key: &str, value: &DeValue<'_>, keys: &Keys, path: &[String], at: &str) -> String {
    if path.is_empty() && key == "roles" {
        return "[roles] is no table of the host's configuration: a source declares each role, in the roles file its file in sources/ names (193, C.7)".to_string();
    }
    if let Some((_, new)) = keys.old.iter().find(|(old, _)| *old == key) {
        return format!("{at} {key} is now {new}");
    }
    if keys.selected && matches!(key, "stream" | "label") {
        return selected(key, value, path);
    }
    if let Some((whose, instead)) = keys.whose.zip(instead(key, path)) {
        return format!("{at} {key} is no setting of the host's {whose}: {instead}");
    }
    let names = keys.names();
    let key_words = match at {
        "" => format!("{} at the top of the file", quoted(key)),
        _ => format!("{at} {}", quoted(key)),
    };
    let closest = match weir_policy::closest(key, names.iter().copied()) {
        Some(name) => format!("the closest is {name}"),
        None => format!("the table takes {}", listed(&names)),
    };
    format!("{key_words} is no key of Flume's: {closest}")
}

/// Where the word of `key` goes, for a key that no agents table at `path`
/// holds but that a person can look for there; none for any other key.
fn instead(key: &str, path: &[String]) -> Option<&'static str> {
    match key {
        "program" => Some("the host chooses a program by the accounts it pools"),
        "env" => Some("an agent's environment is its account's alone"),
        "beside" => Some("the pane an agent opens beside is the launch's to name"),
        "stages" if !path.iter().any(|name| name == "stages") => Some(
            "a stage's name is its kind's, so a stage's settings go in [kinds.<kind>.agents.stages.<stage>]",
        ),
        "streams" => Some("a stream's settings go in [agents.streams.<stream>]"),
        "servers" => Some("it stands in [agents] alone, the host's one word for every agent"),
        _ if crate::names::LISTS.contains(&key) => Some(crate::names::WHOSE),
        _ => None,
    }
}

/// The words for a `stream` or a `label`, `key`, in the kind's or the
/// repository's table at `path`: the selector that gives it, its match and
/// its value as TOML writes them.
fn selected(key: &str, value: &DeValue<'_>, path: &[String]) -> String {
    let (repository, kind) = match path {
        [first, repository, rest @ ..] if first == REPOSITORIES => {
            (Some(repository.clone()), rest.get(1).cloned())
        }
        _ => (None, path.get(1).cloned()),
    };
    let at = SelectorMatch { repository, kind };
    let given = value.as_str().unwrap_or(match key {
        "stream" => "<stream>",
        _ => "<label>",
    });
    format!(
        "{}.{key}: a place's {key} is given by the host's selectors, as [[{SELECTORS}]] match = {at} {key} = {}",
        dotted(path),
        Value::String(given.to_string())
    )
}

/// The selector `table`, the `n`th, as the words name it: by what its
/// match takes, or by its place in the list where its match names nothing.
fn selector(table: &DeTable<'_>, n: usize) -> String {
    let given = table
        .get(MATCH)
        .and_then(|given| given.get_ref().as_table());
    let word = |key: &str| {
        let word = given?.get(key)?.get_ref().as_str()?;
        Some(word.to_string())
    };
    let named = SelectorMatch {
        repository: word("repository"),
        kind: word("kind"),
    };
    match named == SelectorMatch::default() {
        true => format!("[{SELECTORS}[{n}]]"),
        false => format!("the selector {named}"),
    }
}

/// The value of a length of time and what to write for it, where `value`
/// is a whole number with no unit; none for any other, which the reader
/// takes or refuses. A `span` is at least a second.
fn no_unit(value: &DeValue<'_>, span: bool) -> Option<String> {
    let (number, written) = match value {
        DeValue::String(text) => (text.to_string(), format!("{text:?}")),
        DeValue::Integer(number) if number.radix() == 10 => {
            let number = number.as_str().replace('_', "");
            (number.clone(), number)
        }
        _ => return None,
    };
    if number.is_empty() || !number.bytes().all(|digit| digit.is_ascii_digit()) {
        return None;
    }
    if span && number.bytes().all(|digit| digit == b'0') {
        return Some(format!(
            "= {written} has no unit, and an end expires at least a second after it was read: write \"1s\" or more"
        ));
    }
    Some(format!("= {written} has no unit: write \"{number}s\""))
}

/// `names` as a sentence lists them, `and` before the last.
fn listed(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => (*one).to_string(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::super::config::HostConfig;
    use flume_seams::{LocalLayer, Memories};

    /// The words a managed layer of `text` is refused in.
    fn refused(text: &str) -> String {
        let refused = HostConfig::parse(text).expect_err(text);
        assert!(!refused.contains('\n'), "on one line: {refused}");
        refused
    }

    /// The file that the Nix module renders from a setting of each key it
    /// declares.
    #[test]
    fn known_keys_each_known_key_is_taken() {
        let every = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../nix/tests/files/every-key.toml"
        );
        let text = std::fs::read_to_string(every).expect(every);
        assert_eq!(super::judge(&text), Ok(()));
    }

    #[test]
    fn known_keys_an_unknown_key_in_each_table() {
        for (text, words) in [
            (
                "[hosts]\nmax_agents = 4\n",
                "hosts at the top of the file is no key of Flume's: the closest is host",
            ),
            (
                "[host]\nmax_agnts = 4\n",
                "[host] max_agnts is no key of Flume's: the closest is max_agents",
            ),
            (
                "[streams.work]\npriorty = 1\n",
                "[streams.work] priorty is no key of Flume's: the closest is priority",
            ),
            (
                "[streams.work.kinds.research]\nlabel = \"inception\"\n",
                "[streams.work.kinds.research] label is no key of Flume's: the table takes session and stages",
            ),
            (
                "[streams.work.kinds.release.stages.review]\npool = \"work\"\n",
                "[streams.work.kinds.release.stages.review] pool is no key of Flume's: the table takes session",
            ),
            (
                "[pools.work]\ntreshold = 80\n",
                "[pools.work] treshold is no key of Flume's: the closest is threshold",
            ),
            (
                "[pools.work]\naccounts = [{ name = \"w\" }, { naem = \"v\" }]\n",
                "[pools.work.accounts[1]] naem is no key of Flume's: the closest is name",
            ),
            (
                "[kinds.fix]\nagent = {}\n",
                "[kinds.fix] agent is no key of Flume's: the closest is agents",
            ),
            (
                "[repositories.\"acme/web\"]\nkind = {}\n",
                "[repositories.\"acme/web\"] kind is no key of Flume's: the closest is kinds",
            ),
            (
                "[agents]\nkeep_opn = \"1h\"\n",
                "[agents] keep_opn is no key of Flume's: the closest is keep_open",
            ),
            (
                "[[selectors]]\nmatch = { kind = \"fix\" }\nstreem = \"work\"\n",
                "the selector { kind = \"fix\" } streem is no key of Flume's: the closest is stream",
            ),
            (
                "[[selectors]]\nmatch = { repo = \"acme/web\" }\nstream = \"work\"\n",
                "[selectors[0]]: its match repo is no key of Flume's: the table takes repository and kind",
            ),
            (
                "[context.rules]\nplugn = \"boom\"\n",
                "[context.rules] plugn is no key of Flume's: the closest is plugin",
            ),
            (
                "[kinds.fix.agents]\nservers = \"listed\"\n",
                "[kinds.fix.agents] servers is no setting of the host's for a kind: it stands in [agents] alone, the host's one word for every agent",
            ),
            (
                "[telemetry]\nmetric = true\n",
                "[telemetry] metric is no key of Flume's: the closest is metrics",
            ),
            (
                "[kinds.fix.agents]\nprogram = \"agent\"\n",
                "[kinds.fix.agents] program is no setting of the host's for a kind: the host chooses a program by the accounts it pools",
            ),
        ] {
            assert_eq!(refused(text), words, "{text}");
        }
        let colour = refused("[streams.work]\ncolour = 3\n");
        assert_eq!(
            colour,
            "[streams.work] colour is no key of Flume's: the table takes max_agents, priority, pool, threshold, session, multiplexer, view, terminal_app, title, labels and kinds"
        );
    }

    #[test]
    fn known_keys_a_labels_other_key() {
        for (keys, words) in [
            ("pool = \"ops\"", "pool is no key of Flume's"),
            ("reserve = 2", "reserve is no key of Flume's"),
            (
                "owed = 2\nkeep_free = 1",
                "keep_free is no key of Flume's: the table takes owed and reserved",
            ),
        ] {
            let refused = refused(&format!("[streams.work.labels.operation]\n{keys}\n"));
            assert!(
                refused.starts_with(&format!("[streams.work.labels.operation] {words}")),
                "{refused}"
            );
        }
    }

    #[test]
    fn known_keys_a_programs_settings_are_its_own() {
        let config = HostConfig::parse(
            "[agents.programs.agent.settings]\nrepos = 3\nagents = \"x\"\nkeep_open = \"0\"\n\
             [telemetry.attributes]\nrepos = \"x\"\n\
             [pools.work]\nstrategy = \"fill-first\"\n\
             accounts = [{ name = \"w\", program = \"agent\", env = { agents = \"4\" } }]\n",
        )
        .unwrap();
        let settings = serde_json::to_value(&config.every_agent.programs["agent"]).unwrap();
        let settings = settings["settings"].to_string();
        for held in ["\"repos\":3", "\"agents\":\"x\"", "\"keep_open\":\"0\""] {
            assert!(settings.contains(held), "{settings}");
        }
    }

    #[test]
    fn known_keys_a_refusal_gives_no_other_value() {
        let refused = refused(
            "[agents]\nkeep_open = \"90\"\n\
             [agents.programs.agent]\ntoken = \"s3cret-1\"\n\
             [agents.programs.agent.settings]\napiKey = \"s3cret-2\"\nkeep_open = \"0\"\n\
             [[selectors]]\nmatch = { kind = \"fix\", secret = \"s3cret-3\" }\nstream = \"work\"\n",
        );
        assert_eq!(
            refused,
            "[agents] keep_open = \"90\" has no unit: write \"90s\"; \
             [agents.programs.agent] token is no key of Flume's: the table takes file and settings; \
             the selector { kind = \"fix\" }: its match secret is no key of Flume's: the table takes repository and kind"
        );
    }

    #[test]
    fn known_keys_an_old_key_names_the_new_one() {
        for (text, words) in [
            (
                "[repos.\"acme/web\".agents]\nmodel = \"opus\"\n",
                "[repos.\"acme/web\"] is now [repositories.\"acme/web\"]",
            ),
            ("[repos]\n", "[repos] is now [repositories]"),
            ("[host]\nagents = 4\n", "[host] agents is now max_agents"),
            (
                "[streams.work]\nagents = 3\n",
                "[streams.work] agents is now max_agents",
            ),
            (
                "[pools.work]\naccounts = [{ name = \"w\", program = \"agent\", agents = 2 }]\n",
                "[pools.work.accounts[0]] agents is now max_agents",
            ),
            (
                "[host]\npin = [\"streams.work.agents\"]\n",
                "[host] pin streams.work.agents is now streams.work.max_agents",
            ),
            (
                "[host]\npin = ['repos.\"acme/web\".agents.model']\n",
                "[host] pin repos.\"acme/web\".agents.model is now repositories.\"acme/web\".agents.model",
            ),
        ] {
            assert_eq!(refused(text), words, "{text}");
        }
    }

    #[test]
    fn known_keys_three_old_keys_get_one_refusal() {
        let old = "[host]\nagents = 6\n[streams.work]\nagents = 3\n\
             [repos.\"acme/web\".agents]\nmodel = \"opus\"\n";
        let words = "[host] agents is now max_agents; \
             [streams.work] agents is now max_agents; \
             [repos.\"acme/web\"] is now [repositories.\"acme/web\"]";
        assert_eq!(refused(old), words);
        let managed = "[streams.work]\nmax_agents = 6\npriority = 1\n";
        let local = format!("{old}[agents]\nkeep_open = \"2h\"\n");
        let config = HostConfig::layers(managed, Some(&local)).unwrap();
        assert_eq!(config.streams["work"].agents, Some(6));
        assert_eq!(config.every_agent.keep_open, None, "left out whole");
        let LocalLayer::NotTaken { fault, .. } = &config.configuration.local else {
            panic!("the local layer is taken");
        };
        assert_eq!(fault.as_deref(), Some(words));
        let left_out = config.configuration.left_out.as_ref().expect("its faults");
        for key in ["host.agents", "streams.work.agents", "repos.\"acme/web\""] {
            assert!(
                (left_out.faults.iter()).any(|fault| fault.key.as_deref() == Some(key)),
                "{key}: {left_out:?}"
            );
        }
    }

    /// A setting of a repository, a kind in it and a stage, that came after
    /// the table took its name.
    #[test]
    fn known_keys_each_later_setting_reads_under_repositories() {
        let config = HostConfig::parse(
            "[repositories.\"acme/web\".agents]\nmemories = \"program\"\n\
             [repositories.\"acme/web\".kinds.fix.agents.stages.code]\n\
             keep_open = \"2d\"\ndrive_variables = [\"BOOM_DRIVE\"]\nmemories = \"off\"\n",
        )
        .unwrap();
        let every = &config.repos_agents["acme/web"];
        assert_eq!(every.memories, Some(Memories::Program));
        let code = &config.repos["acme/web"]["fix"].stages["code"];
        assert_eq!(code.keep_open.as_deref(), Some("2d"));
        assert_eq!(code.drive_variables, Some(vec!["BOOM_DRIVE".to_string()]));
        assert_eq!(code.memories, Some(Memories::Off));
    }

    #[test]
    fn known_keys_the_hosts_terminal_is_multiplexer() {
        for text in [
            "[host]\nterminal = \"mux\"\n",
            "[host]\nterminal = \"mux\"\nmultiplexer = \"printed\"\n",
        ] {
            assert_eq!(refused(text), "[host] terminal is now multiplexer");
        }
        let config = HostConfig::parse("[host]\nterminal_app = \"window\"\n").unwrap();
        assert_eq!(config.terminal_app.as_deref(), Some("window"));
    }

    #[test]
    fn known_keys_every_fault_at_once() {
        let refused = refused(
            "[host]\nagents = 6\nends_expire = \"0\"\n\
             [streams.work]\nagents = 3\n\
             [repos.\"acme/web\"]\nstream = \"work\"\n\
             [kinds.fix]\nlabel = \"operation\"\nmodle = \"opus\"\n",
        );
        assert_eq!(
            refused.split("; ").collect::<Vec<_>>(),
            [
                "[host] agents is now max_agents",
                "[host] ends_expire = \"0\" has no unit, and an end expires at least a second after it was read: write \"1s\" or more",
                "[streams.work] agents is now max_agents",
                "[repos.\"acme/web\"] is now [repositories.\"acme/web\"]",
                "repositories.\"acme/web\".stream: a place's stream is given by the host's selectors, as [[selectors]] match = { repository = \"acme/web\" } stream = \"work\"",
                "kinds.fix.label: a place's label is given by the host's selectors, as [[selectors]] match = { kind = \"fix\" } label = \"operation\"",
                "[kinds.fix] modle is no key of Flume's: the table takes agents",
            ],
            "in the file's order"
        );
    }

    #[test]
    fn known_keys_an_unknown_key_leaves_the_local_layer() {
        let config = HostConfig::layers(
            "[streams.work]\nmax_agents = 6\n",
            Some("[kinds.change.agents]\nmodle = \"opus\"\n[streams.work]\nmax_agents = 3\n"),
        )
        .unwrap();
        assert_eq!(config.streams["work"].agents, Some(6));
        assert_eq!(
            config.configuration.local,
            LocalLayer::NotTaken {
                keys: vec![],
                fault: Some(
                    "[kinds.change.agents] modle is no key of Flume's: the closest is model".into()
                ),
            }
        );
    }

    #[test]
    fn known_keys_a_time_has_a_unit() {
        let given = |written: &str| {
            let text = format!("[agents]\nkeep_open = {written}\n");
            HostConfig::parse(&text).map(|config| config.every_agent.keep_open)
        };
        for written in ["90s", "90m", "2h", "2d", "1w", "0s"] {
            assert_eq!(
                given(&format!("{written:?}")),
                Ok(Some(written.to_string()))
            );
        }
        for (written, write) in [("\"0\"", "0s"), ("\"90\"", "90s"), ("90", "90s")] {
            assert_eq!(
                given(written),
                Err(format!(
                    "[agents] keep_open = {written} has no unit: write {write:?}"
                ))
            );
        }
        for written in ["\"1h30m\"", "\"1.5h\"", "\"\"", "-90", "1.5"] {
            let refused = given(written).expect_err(written);
            assert!(
                refused.contains("agents.keep_open")
                    && refused.contains("a whole number and one unit, s, m, h, d or w"),
                "{written}: {refused}"
            );
        }
        let every = refused("[agents]\nhibernate_after = \"0\"\n[host]\nends_expire = 48\n");
        assert_eq!(
            every,
            "[agents] hibernate_after = \"0\" has no unit: write \"0s\"; \
             [host] ends_expire = 48 has no unit: write \"48s\""
        );
    }
}
