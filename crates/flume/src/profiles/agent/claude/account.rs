//! What a listed start takes from the account's own settings file,
//! `settings.json` of its configuration home, which `--setting-sources
//! project` leaves out: its sign-in, its permission rules, its style of
//! answers, the person's consent to a mode that has a dialog, and the
//! variables of its `env`, which go into no file, since a value can be a
//! secret. All else of the file is the person's own setup
//! (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
//! flume reads the file at the start and writes nothing to it.

use super::{carry, plugins, settings};
use flume_seams::Memories;
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The file's name, under the account's configuration home.
pub const FILE: &str = "settings.json";

/// The key of the permission rules, and the one of them flume's `mode` owns.
const PERMISSIONS: &str = "permissions";
const DEFAULT_MODE: &str = "defaultMode";

/// The key of the style of answers.
const STYLE: &str = "outputStyle";

/// Each `--permission-mode` value that the program opens a dialog for, with
/// the key that records that the person accepted it.
pub const CONSENTS: [(&str, &str); 2] = [
    ("bypassPermissions", "skipDangerousModePermissionPrompt"),
    ("auto", "skipAutoPermissionPrompt"),
];

/// The variables that flume sets for a listed start or that would load the
/// person's own plugins, which the account's file does not give it.
const OWN: [&str; 4] = [
    carry::CONFIG_DIR,
    plugins::DIRS,
    super::person::VARIABLE,
    settings::NO_AUTO_MEMORY,
];

/// The account's settings file as it stands at a start.
#[derive(Clone, Debug, Default)]
pub struct Account {
    file: PathBuf,
    keys: Map<String, Value>,
}

impl Account {
    /// The file of the account whose environment is `env`, `login` the host
    /// user's home; with no key where there is no such file. Or why it does
    /// not read, naming the file: its rules and its sign-in would be left
    /// out unseen.
    pub fn of(env: &BTreeMap<String, String>, login: Option<&Path>) -> Result<Account, String> {
        match carry::home(env, login) {
            Some(home) => Account::read(home.join(FILE)),
            None => Ok(Account::default()),
        }
    }

    /// The file at `file`; see [`Account::of`].
    pub fn read(file: PathBuf) -> Result<Account, String> {
        let text = match std::fs::read_to_string(&file) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Account {
                    file,
                    keys: Map::new(),
                })
            }
            Err(error) => return Err(unread(&file, &error.to_string())),
        };
        match serde_json::from_str(&text) {
            Ok(Value::Object(keys)) => Ok(Account { file, keys }),
            Ok(_) => Err(unread(&file, "it is no JSON object")),
            // The fault gives its place alone, never what stands there.
            Err(error) => Err(unread(
                &file,
                &format!("no JSON at line {} column {}", error.line(), error.column()),
            )),
        }
    }

    /// The key that says the person accepted `mode`, where the program has
    /// a dialog for it and the file holds it; none for a mode with no
    /// dialog. Or why the start is refused, naming the key, the file and how
    /// a person gives it. flume never gives it
    /// (flume-answers-for-an-agent-only-whether-it-may-work-in-the-place).
    pub fn consent(&self, mode: Option<&str>) -> Result<Option<&'static str>, String> {
        let Some((mode, key)) = CONSENTS.into_iter().find(|(asked, _)| mode == Some(*asked)) else {
            return Ok(None);
        };
        if self.keys.get(key) == Some(&Value::Bool(true)) {
            return Ok(Some(key));
        }
        let home = self.file.parent().unwrap_or(&self.file).display();
        Err(format!(
            "its mode is `{mode}`, and {} does not hold `{key}` as true, so the program would ask whether its person accepts that mode: that person starts `{}={home} {} {} {mode}` once and accepts",
            self.file.display(),
            carry::CONFIG_DIR,
            super::NAME,
            super::mode::FLAG,
        ))
    }

    /// Adds to `own`, the layers' keys, what the file gives of the account's
    /// sign-in, its rules but for the mode, its style, the consent to
    /// `mode`, and, with `memories` on, the folder of its notes: a layer's
    /// value first, two lists of rules joined.
    pub fn carried(
        &self,
        own: &mut BTreeMap<String, Value>,
        mode: Option<&str>,
        memories: Memories,
    ) {
        let consent = self.consent(mode).ok().flatten();
        let notes = (memories == Memories::Program).then_some(settings::NOTES_FOLDER);
        for key in settings::sign_in()
            .chain([STYLE])
            .chain(consent)
            .chain(notes)
        {
            if let Some(value) = self.keys.get(key) {
                own.entry(key.into()).or_insert_with(|| value.clone());
            }
        }
        let Some(Value::Object(rules)) = self.keys.get(PERMISSIONS) else {
            return;
        };
        let held = own
            .entry(PERMISSIONS.into())
            .or_insert_with(|| Value::Object(Map::new()));
        let Value::Object(held) = held else {
            return;
        };
        for (key, value) in rules.iter().filter(|(key, _)| *key != DEFAULT_MODE) {
            match (held.get_mut(key), value) {
                (None, _) => {
                    held.insert(key.clone(), value.clone());
                }
                (Some(Value::Array(held)), Value::Array(more)) => {
                    for rule in more {
                        if !held.contains(rule) {
                            held.push(rule.clone());
                        }
                    }
                }
                (Some(_), _) => {}
            }
        }
        if held.is_empty() {
            own.remove(PERMISSIONS);
        }
    }

    /// The variables of the file's `env` that the program is given beneath
    /// `given`, the account's environment with the drive's variables: none
    /// that `given` holds, and none that flume or the terminal sets.
    pub fn variables(&self, given: &BTreeMap<String, String>) -> BTreeMap<String, String> {
        let Some(Value::Object(env)) = self.keys.get("env") else {
            return BTreeMap::new();
        };
        env.iter()
            .filter(|(name, _)| {
                let name = name.as_str();
                !given.contains_key(name)
                    && !name.starts_with("FLUME_")
                    && !flume_core::TERMINALS_OWN.contains(&name)
                    && !flume_core::TELEMETRYS_OWN.contains(&name)
                    && !OWN.contains(&name)
            })
            .filter_map(|(name, value)| {
                let value = match value {
                    Value::String(text) => text.clone(),
                    Value::Number(_) | Value::Bool(_) => value.to_string(),
                    _ => return None,
                };
                Some((name.clone(), value))
            })
            .collect()
    }

    /// The file itself.
    pub fn file(&self) -> &Path {
        &self.file
    }
}

fn unread(file: &Path, why: &str) -> String {
    format!(
        "the account's settings, {}, do not read: {why}",
        file.display()
    )
}
