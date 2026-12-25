//! A program's own settings as the core takes them from one table of a
//! layer
//! (a-programs-own-settings-are-given-under-its-name-and-taken-whole-for-each-key).
//! Each key the program's agent profile reserves is left out of the
//! table's named file unread, a nested key out of the table that holds
//! it, its path kept in the file's `left_out`, and refused where the
//! table's `settings` gives it. Then every string left, at any depth, is
//! checked for a credential's shape before anything holds it, a refusal
//! naming the key's path, the layer and the file and never the value
//! (no-credential-in-the-repository). A table's `settings` are folded
//! over its file key by key, each key taken whole. The check rests on
//! shapes and is the same for every program: flume reads nothing else
//! inside a value, no `~` and no `$VAR`.

use crate::Engine;
use flume_seams::{Kind, KindSettings, Layer, NamedFile, ProgramSettings, Reserved, Settings};
use serde_json::Value;
use std::collections::BTreeMap;

/// A table of a layer as a refusal names it: its layer, and what it
/// gives settings to, `for every stage` or ``for the stage `code` ``.
#[derive(Clone, Debug)]
pub(crate) struct Table {
    pub layer: Layer,
    pub of: String,
}

impl Table {
    pub(crate) fn new(layer: Layer, of: impl Into<String>) -> Table {
        Table {
            layer,
            of: of.into(),
        }
    }

    /// A layer's table for every stage of the kind.
    pub(crate) fn every_stage(layer: Layer) -> Table {
        Table::new(layer, "for every stage")
    }

    /// A layer's table for the stage `stage` alone.
    pub(crate) fn stage(layer: Layer, stage: &str) -> Table {
        Table::new(layer, format!("for the stage `{stage}`"))
    }
}

/// The issuers' prefixes a token opens with.
const PREFIXES: [&str; 21] = [
    "sk-",
    "ghp_",
    "gho_",
    "ghu_",
    "ghs_",
    "ghr_",
    "github_pat_",
    "glpat-",
    "xoxb-",
    "xoxp-",
    "xoxa-",
    "xapp-",
    "AKIA",
    "ASIA",
    "AIza",
    "ya29.",
    "npm_",
    "pypi-",
    "hf_",
    "sk_live_",
    "rk_live_",
];

/// The endings of a key's name, in lower case with `_` and `-` taken out,
/// whose value is a secret.
const SECRET_NAMES: [&str; 10] = [
    "token",
    "secret",
    "password",
    "passwd",
    "apikey",
    "privatekey",
    "accesskey",
    "clientsecret",
    "authorization",
    "credentials",
];

/// A letter, a digit, `_` or `-`: a character of a token's run.
fn token(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

/// Each `$VAR` and `${VAR}` of `text`, with where it starts and ends, as
/// an account's `env` reads one.
fn variables(text: &str) -> Vec<(usize, usize)> {
    let named = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let first = |c: char| c.is_ascii_alphabetic() || c == '_';
    let mut found = vec![];
    for (at, _) in text.match_indices('$') {
        let after = &text[at + 1..];
        let end = match after.strip_prefix('{') {
            Some(braced) => braced.find('}').and_then(|close| {
                let name = &braced[..close];
                (name.starts_with(first) && name.chars().all(named)).then_some(close + 2)
            }),
            None => {
                let length = after.find(|c: char| !named(c)).unwrap_or(after.len());
                after.starts_with(first).then_some(length)
            }
        };
        if let Some(end) = end {
            found.push((at, at + 1 + end));
        }
    }
    found
}

/// `text` with each variable it names put out of every run, every other
/// byte where it was.
fn without_variables(text: &str) -> String {
    blanked(text, variables(text))
}

/// `text` with each of `spans` made blanks of the same length.
fn blanked(text: &str, spans: Vec<(usize, usize)>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut from = 0;
    for (start, end) in spans {
        if start < from {
            continue;
        }
        out.push_str(&text[from..start]);
        out.extend(std::iter::repeat_n(' ', end - start));
        from = end;
    }
    out.push_str(&text[from..]);
    out
}

/// Each whole hash of a file's content: its name, the characters of its
/// base64 and the `=` that fill it up.
const HASHES: [(&str, usize, usize); 3] =
    [("sha256-", 43, 1), ("sha384-", 64, 0), ("sha512-", 86, 2)];

/// Where `text` holds a public form that mixes cases and digits: a whole
/// hash of exactly its length, or a date and time, `20261225T070447Z`,
/// that opens a run and is followed by `-`, the time alone.
fn public_forms(text: &str) -> Vec<(usize, usize)> {
    let of_a_hash = |c: char| c.is_ascii_alphanumeric() || c == '+' || c == '/';
    let mut found = vec![];
    for (name, characters, fill) in HASHES {
        for (at, _) in text.match_indices(name) {
            let hash = &text[at + name.len()..];
            let length = hash.find(|c| !of_a_hash(c)).unwrap_or(hash.len());
            let after = &hash[length..];
            let filled = after.len() - after.trim_start_matches('=').len();
            let on = after[filled..].starts_with(|c| token(c) || of_a_hash(c));
            if opens_a_run(text, at) && length == characters && filled == fill && !(on && fill == 0)
            {
                found.push((at, at + name.len() + length + filled));
            }
        }
    }
    let digits = |from: usize, to: usize| {
        text.as_bytes()
            .get(from..to)
            .is_some_and(|part| part.iter().all(u8::is_ascii_digit))
    };
    for (t, _) in text.match_indices('T') {
        let Some(at) = t.checked_sub(8) else {
            continue;
        };
        let opens = digits(at, t) && !text[..at].ends_with(token);
        if opens && digits(t + 1, t + 7) && text[t + 7..].starts_with("Z-") {
            found.push((at, t + 8));
        }
    }
    found.sort_unstable();
    found
}

/// Whether a run opening at `at` of `text` stands on its own, not the
/// tail of a longer word.
fn opens_a_run(text: &str, at: usize) -> bool {
    text[..at]
        .chars()
        .next_back()
        .is_none_or(|before| !token(before) && before != '.')
}

/// The length of the run of a token's characters `text` opens with.
fn run(text: &str) -> usize {
    text.find(|c: char| !token(c)).unwrap_or(text.len())
}

/// The length of the JSON web token that `text` holds at `at`: three runs
/// of base64url joined by dots, the first opening `eyJ`.
fn web_token_at(text: &str, at: usize) -> Option<usize> {
    let rest = &text[at..];
    let first = run(rest);
    let after = rest[first..].strip_prefix('.')?;
    let second = run(after);
    let last = run(after[second..].strip_prefix('.')?);
    (second > 0 && last > 0).then_some(first + second + last + 2)
}

/// Where `text` first holds a value shaped as a credential, by its shape
/// alone: a token's known prefix followed by sixteen or more of its
/// characters, a private key, a JSON web token, or a run of 32 or more
/// mixing upper case, lower case and digits apart from any variable it
/// names, a whole hash of a file's content and a date and time.
pub fn credential_in(text: &str) -> Option<(usize, usize)> {
    let prefixed = PREFIXES.iter().find_map(|prefix| {
        text.match_indices(prefix).find_map(|(at, _)| {
            let after = run(&text[at + prefix.len()..]);
            (opens_a_run(text, at) && after >= 16).then_some((at, at + prefix.len() + after))
        })
    });
    let private_key = || {
        let at = text.find("-----BEGIN")?;
        let key = text.contains("PRIVATE KEY-----").then_some(&text[at..])?;
        let end = key.find("-----END").map_or(key.len(), |end| {
            let closing = end + "-----END".len();
            key[closing..]
                .find("-----")
                .map_or(key.len(), |dashes| closing + dashes + 5)
        });
        Some((at, at + end))
    };
    let web_token = || {
        text.match_indices("eyJ")
            .filter(|(at, _)| opens_a_run(text, *at))
            .find_map(|(at, _)| Some((at, at + web_token_at(text, at)?)))
    };
    let mixed = || {
        let apart = without_variables(&blanked(text, public_forms(text)));
        let mut at = 0;
        while at < apart.len() {
            let length = run(&apart[at..]);
            let run = &apart[at..at + length];
            if length >= 32
                && run.contains(|c: char| c.is_ascii_uppercase())
                && run.contains(|c: char| c.is_ascii_lowercase())
                && run.contains(|c: char| c.is_ascii_digit())
            {
                return Some((at, at + length));
            }
            at += length;
            at += apart[at..].chars().next().map_or(0, char::len_utf8);
        }
        None
    };
    prefixed
        .or_else(private_key)
        .or_else(web_token)
        .or_else(mixed)
}

/// Whether `text`, the value of the key `name`, is shaped as a credential:
/// it holds one ([`credential_in`]), or it is the value of a key named as a
/// secret's that names no variable.
pub fn shaped_as_credential(name: &str, text: &str) -> bool {
    let named: String = name
        .to_lowercase()
        .chars()
        .filter(|c| *c != '_' && *c != '-')
        .collect();
    let secret_named = SECRET_NAMES.iter().any(|secret| named.ends_with(secret))
        && !text.is_empty()
        && variables(text).is_empty();
    secret_named || credential_in(text).is_some()
}

/// The path of the first string under `value`, the value of the key
/// `name` at `path`, that is shaped as a credential, a member by `.` and
/// an item of a list by `[n]`; none where every string passes.
fn first_credential(path: &str, name: &str, value: &Value) -> Option<String> {
    match value {
        Value::String(text) => shaped_as_credential(name, text).then(|| path.to_string()),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .find_map(|(at, item)| first_credential(&format!("{path}[{at}]"), name, item)),
        Value::Object(members) => members
            .iter()
            .find_map(|(key, member)| first_credential(&format!("{path}.{key}"), key, member)),
        _ => None,
    }
}

/// Takes the key at `path`, `permissions.defaultMode` for a nested one,
/// out of `keys`, unread, the rest of the table that holds it kept;
/// whether it was there.
fn take_out(keys: &mut BTreeMap<String, Value>, path: &str) -> bool {
    match path.split_once('.') {
        None => keys.remove(path).is_some(),
        Some((top, rest)) => match keys.get_mut(top) {
            Some(Value::Object(members)) => take_out_of(members, rest),
            _ => false,
        },
    }
}

fn take_out_of(members: &mut serde_json::Map<String, Value>, path: &str) -> bool {
    match path.split_once('.') {
        None => members.remove(path).is_some(),
        Some((key, rest)) => match members.get_mut(key) {
            Some(Value::Object(inner)) => take_out_of(inner, rest),
            _ => false,
        },
    }
}

/// Whether `keys` give the key at `path`, a nested one by its path.
fn holds(keys: &BTreeMap<String, Value>, path: &str) -> bool {
    let mut parts = path.split('.');
    let Some(mut value) = parts.next().and_then(|top| keys.get(top)) else {
        return false;
    };
    for part in parts {
        match value.get(part) {
            Some(inner) => value = inner,
            None => return false,
        }
    }
    true
}

/// `entry`, `program`'s own settings as `table` gives them, with each key
/// of `reserved` left out of its named file, unread, its path kept in the
/// file's `left_out`; or why the table cannot be taken: a reserved key
/// its `settings` give, naming the key, the program, the table, the layer
/// and the key's owner, or a string shaped as a credential, naming its
/// key's path, the layer and the file where it came from one, and never
/// the value.
pub(crate) fn checked(
    program: &str,
    entry: &ProgramSettings,
    reserved: &[Reserved],
    table: &Table,
) -> Result<ProgramSettings, String> {
    let Table { layer, of } = table;
    let mut entry = entry.clone();
    if let Some(file) = entry.file.as_mut() {
        for Reserved { key, .. } in reserved {
            if take_out(&mut file.keys, key) && !file.left_out.contains(key) {
                file.left_out.push(key.clone());
            }
        }
    }
    if let Some(Reserved { key, owner }) = reserved
        .iter()
        .find(|reserved| holds(&entry.settings, &reserved.key))
    {
        return Err(format!(
            "`programs.{program}.settings.{key}`, which the layer `{layer}` gives {of}, is a key `{program}`'s agent profile reserves for {owner}: it is given there, and never among a program's own settings"
        ));
    }
    let given = entry
        .file
        .iter()
        .flat_map(|file| file.keys.iter().map(move |key| (key, Some(file))))
        .chain(entry.settings.iter().map(|key| (key, None)));
    for ((key, value), file) in given {
        let at = format!("programs.{program}.settings.{key}");
        if let Some(path) = first_credential(&at, key, value) {
            let by = file.map_or(String::new(), |file| format!(" by the file {}", file.read));
            return Err(format!(
                "`{path}`, which the layer `{layer}` gives {of}{by}, holds a value shaped as a credential, which flume never holds: a credential goes in the account's `env`, and the program reads it from its environment"
            ));
        }
    }
    Ok(entry)
}

/// One key of a table's own settings, folded: its value as written, and
/// the file it came from, none for a key the table's `settings` give.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Folded<'a> {
    pub value: &'a Value,
    pub file: Option<&'a NamedFile>,
}

/// `entry`'s keys, its `settings` over its file key by key, each key
/// taken whole.
pub(crate) fn fold(entry: &ProgramSettings) -> BTreeMap<&str, Folded<'_>> {
    let mut keys = BTreeMap::new();
    if let Some(file) = &entry.file {
        for (key, value) in &file.keys {
            keys.insert(
                key.as_str(),
                Folded {
                    value,
                    file: Some(file),
                },
            );
        }
    }
    for (key, value) in &entry.settings {
        keys.insert(key.as_str(), Folded { value, file: None });
    }
    keys
}

impl Engine {
    /// The keys the agent profile binding `program` reserves, none where
    /// no profile binds it.
    pub(crate) fn reserved_of(&self, program: &str) -> Vec<Reserved> {
        self.agent(program)
            .map(|agent| agent.reserved())
            .unwrap_or_default()
    }

    /// `settings` with every program's entry checked as `table`'s, each
    /// against its own profile's reserved keys, or why the table cannot
    /// be taken.
    pub(crate) fn own_checked(
        &self,
        settings: &Settings,
        table: &Table,
    ) -> Result<Settings, String> {
        let programs = settings
            .programs
            .iter()
            .map(|(program, entry)| {
                checked(program, entry, &self.reserved_of(program), table)
                    .map(|entry| (program.clone(), entry))
            })
            .collect::<Result<_, _>>()?;
        Ok(Settings {
            programs,
            ..settings.clone()
        })
    }

    /// A kind's table of `layer` checked, for every stage and each stage
    /// it names.
    pub(crate) fn own_checked_kind(
        &self,
        settings: &KindSettings,
        layer: Layer,
    ) -> Result<KindSettings, String> {
        let stages = settings
            .stages
            .iter()
            .map(|(stage, own)| {
                self.own_checked(own, &Table::stage(layer, stage))
                    .map(|own| (stage.clone(), own))
            })
            .collect::<Result<_, _>>()?;
        Ok(KindSettings {
            every_stage: self.own_checked(&settings.every_stage, &Table::every_stage(layer))?,
            stages,
        })
    }

    /// `kind` with its declaration's own settings checked, its table for
    /// every stage and each stage's own.
    pub(crate) fn own_checked_declaration(&self, kind: &Kind) -> Result<Kind, String> {
        let mut kind = kind.clone();
        kind.agents = self.own_checked_kind(&kind.agents, Layer::Kind)?;
        for stage in &mut kind.stages {
            let table = Table::stage(Layer::Kind, &stage.name);
            stage.agents = stage
                .agents
                .iter()
                .map(|agents| self.own_checked(agents, &table))
                .collect::<Result<_, _>>()?;
        }
        Ok(kind)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const TWENTY: &str = "a1B2c3D4e5F6g7H8i9J0";

    fn host() -> Table {
        Table::new(Layer::Host, "for every agent")
    }

    fn reserved() -> Vec<Reserved> {
        vec![
            Reserved {
                key: "env".into(),
                owner: "the account".into(),
            },
            Reserved {
                key: "perms.mode".into(),
                owner: "flume's mode".into(),
            },
        ]
    }

    fn inline(keys: Value) -> ProgramSettings {
        ProgramSettings {
            file: None,
            settings: serde_json::from_value(keys).expect("a table"),
        }
    }

    fn by_file(keys: Value) -> ProgramSettings {
        ProgramSettings {
            file: Some(NamedFile {
                written: "agent.json".into(),
                read: "/host/flume/agent.json".into(),
                keys: serde_json::from_value(keys).expect("a table"),
                left_out: vec![],
            }),
            settings: BTreeMap::new(),
        }
    }

    /// The cases of the four tests below, one table that flume's module
    /// holds its own port of the shapes to as well: each a key's `name`,
    /// its `text`, whether it is `shaped` as a credential, the `test`
    /// that holds it, and, where the case needs one, `why`.
    const CASES: &str = include_str!("../tests/credential-shapes.json");

    /// Each case of the table that `test` holds, every one read by
    /// `shaped_as_credential` as the table says, a failure naming the
    /// case's key and text.
    fn holds_its_cases(test: &str) {
        let cases: Vec<Value> = serde_json::from_str(CASES).expect("credential-shapes.json");
        let field = |case: &Value, key: &str| case[key].as_str().map(str::to_string);
        let mut held = 0;
        for case in cases.iter().filter(|case| case["test"] == test) {
            let name = field(case, "name").expect("a case's name");
            let text = field(case, "text").expect("a case's text");
            let shaped = case["shaped"].as_bool().expect("a case's shaped");
            let why = field(case, "why")
                .map(|why| format!(": {why}"))
                .unwrap_or_default();
            assert_eq!(
                shaped_as_credential(&name, &text),
                shaped,
                "{name} = {text}{why}"
            );
            held += 1;
        }
        assert!(held > 0, "credential-shapes.json holds no case of {test}");
    }

    #[test]
    fn each_shape_is_a_credential() {
        holds_its_cases("each_shape_is_a_credential");
    }

    #[test]
    fn a_value_that_passes() {
        holds_its_cases("a_value_that_passes");
    }

    #[test]
    fn a_public_form_is_no_credential() {
        holds_its_cases("a_public_form_is_no_credential");
    }

    #[test]
    fn a_variable_named_rather_than_a_value() {
        holds_its_cases("a_variable_named_rather_than_a_value");
    }

    #[test]
    fn a_credential_is_refused_naming_its_path_and_never_its_value() {
        let token = format!("sk-{TWENTY}");
        let entry = by_file(json!({ "line": { "command": format!("run --key {token}") } }));
        let refused = checked("agent", &entry, &[], &host()).unwrap_err();
        assert!(
            refused.contains("`programs.agent.settings.line.command`"),
            "{refused}"
        );
        assert!(refused.contains("`host`"), "{refused}");
        assert!(refused.contains("/host/flume/agent.json"), "{refused}");
        assert!(refused.contains("account's `env`"), "{refused}");
        assert!(!refused.contains(TWENTY), "{refused}");
        let inline_entry = inline(json!({ "headers": { "Authorization": "Bearer abc" } }));
        let refused = checked("agent", &inline_entry, &[], &host()).unwrap_err();
        assert!(
            refused.contains("`programs.agent.settings.headers.Authorization`"),
            "{refused}"
        );
        assert!(!refused.contains("by the file"), "{refused}");
        assert!(!refused.contains("abc"), "{refused}");
        let listed = inline(json!({ "hooks": [{ "command": "a" }, { "command": token }] }));
        let refused = checked("agent", &listed, &[], &host()).unwrap_err();
        assert!(
            refused.contains("`programs.agent.settings.hooks[1].command`"),
            "{refused}"
        );
    }

    #[test]
    fn a_reserved_key_of_a_file_is_left_out() {
        let entry = by_file(json!({
            "env": { "PEOPLE": "1" },
            "perms": { "mode": "full", "allow": ["a"] },
            "line": "people",
        }));
        let taken = checked("agent", &entry, &reserved(), &host()).expect("taken");
        let file = taken.file.as_ref().expect("a file");
        assert_eq!(file.left_out, vec!["env".to_string(), "perms.mode".into()]);
        assert_eq!(
            serde_json::to_value(&file.keys).unwrap(),
            json!({ "perms": { "allow": ["a"] }, "line": "people" })
        );
        assert_eq!(
            checked("agent", &taken, &reserved(), &host()),
            Ok(taken.clone()),
            "taking it again changes nothing"
        );
    }

    #[test]
    fn a_reserved_key_inline_is_refused() {
        let entry = inline(json!({ "env": { "X": "1" } }));
        let table = Table::every_stage(Layer::Launch);
        let refused = checked("agent", &entry, &reserved(), &table).unwrap_err();
        for named in [
            "`programs.agent.settings.env`",
            "`agent`",
            "`launch`",
            "for every stage",
            "the account",
        ] {
            assert!(refused.contains(named), "{named}: {refused}");
        }
        assert!(!refused.contains("\"1\""), "{refused}");
    }

    #[test]
    fn a_nested_reserved_key() {
        let entry = inline(json!({ "perms": { "mode": "full" } }));
        let refused = checked(
            "agent",
            &entry,
            &reserved(),
            &Table::stage(Layer::Repository, "code"),
        )
        .unwrap_err();
        assert!(
            refused.contains("`programs.agent.settings.perms.mode`"),
            "{refused}"
        );
        assert!(refused.contains("for the stage `code`"), "{refused}");
        assert!(refused.contains("flume's mode"), "{refused}");
        let allowed = inline(json!({ "perms": { "allow": ["a"] } }));
        assert!(checked("agent", &allowed, &reserved(), &host()).is_ok());
        let nested = by_file(json!({ "perms": { "inner": { "mode": "x" }, "mode": "y" } }));
        let reserved = [Reserved {
            key: "perms.inner.mode".into(),
            owner: "flume's mode".into(),
        }];
        let taken = checked("agent", &nested, &reserved, &host()).expect("taken");
        let file = taken.file.expect("a file");
        assert_eq!(
            serde_json::to_value(&file.keys).unwrap(),
            json!({ "perms": { "inner": {}, "mode": "y" } })
        );
        assert_eq!(file.left_out, vec!["perms.inner.mode".to_string()]);
    }

    #[test]
    fn a_credential_under_a_key_left_out_is_never_read() {
        let entry = by_file(json!({
            "env": { "TOKEN": format!("ghp_{TWENTY}") },
            "line": "people",
        }));
        assert!(checked("agent", &entry, &[], &host()).is_err());
        let taken = checked("agent", &entry, &reserved(), &host()).expect("taken");
        let held = serde_json::to_string(&taken).unwrap();
        assert!(!held.contains(TWENTY), "{held}");
        assert!(held.contains("\"env\""), "env named in left_out: {held}");
    }

    #[test]
    fn a_tables_settings_fold_over_its_file() {
        let mut entry =
            by_file(json!({ "tui": "fullscreen", "line": "file", "hooks": { "a": 1 } }));
        entry.settings = serde_json::from_value(json!({ "line": "inline", "hooks": {} })).unwrap();
        let folded = fold(&entry);
        let file = entry.file.as_ref();
        assert_eq!(
            folded.get("tui"),
            Some(&Folded {
                value: &json!("fullscreen"),
                file
            })
        );
        assert_eq!(
            folded.get("line"),
            Some(&Folded {
                value: &json!("inline"),
                file: None
            })
        );
        assert_eq!(
            folded.get("hooks"),
            Some(&Folded {
                value: &json!({}),
                file: None
            }),
            "a key taken whole"
        );
        assert!(fold(&ProgramSettings::default()).is_empty());
    }
}
