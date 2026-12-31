//! flume's one reader of the four lists that say what a session holds,
//! `skills`, `tools`, `subagents` and `plugins`, in an agents table and in a
//! statechart stage's `params` alike
//! (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).

use flume_seams::{Memories, Settings};
use toml::{Table, Value};

/// The four, in the order that a fault is told in.
pub const LISTS: [&str; 4] = ["skills", "tools", "subagents", "plugins"];

/// The four lists of `table` at `at`, each none where the table gives none,
/// and no other setting. A list that is no list of names, each tool that the
/// agent's profile does not list ([`crate::profiles::tool_listed`]) and each
/// plugin whose name is no folder's are each a fault that names the field.
pub fn read(table: &Table, at: &str, problems: &mut Vec<String>) -> Settings {
    let mut list = |key: &str, check: fn(&str) -> Result<(), String>| {
        let mut fault = |reason: String| problems.push(format!("{at}.{key}: {reason}"));
        let names = names(table.get(key)?).map_err(&mut fault).ok()?;
        for name in &names {
            if let Err(reason) = check(name) {
                fault(reason);
            }
        }
        Some(names)
    };
    Settings {
        skills: list("skills", |_| Ok(())),
        tools: list("tools", crate::profiles::tool_listed),
        subagents: list("subagents", |_| Ok(())),
        plugins: list("plugins", plugin),
        ..Settings::default()
    }
}

/// The names that `value` lists, in its order.
fn names(value: &Value) -> Result<Vec<String>, String> {
    let fault = || "must be a list of names, each a string that is not empty".to_string();
    value
        .as_array()
        .ok_or_else(fault)?
        .iter()
        .map(|name| match name.as_str() {
            Some(name) if !name.trim().is_empty() && !name.contains(char::is_control) => {
                Ok(name.to_string())
            }
            _ => Err(fault()),
        })
        .collect()
}

/// Refuses a plugin's name that could name no folder of its start's own.
pub fn plugin(name: &str) -> Result<(), String> {
    match name.is_empty() || name.starts_with('.') || name.contains(['/', '\\', ':']) {
        true => Err(format!("`{name}` is no plugin's name")),
        false => Ok(()),
    }
}

/// The `memories` of the agents table `table`, none where it gives none: one
/// word for every program. Any other value is refused in words that name it
/// and the two.
pub fn memories(table: &Table) -> Result<Option<Memories>, String> {
    match table.get("memories") {
        None => Ok(None),
        Some(Value::String(word)) => Memories::from_word(word).map(Some),
        Some(value) => Memories::from_word(&value.to_string()).map(Some),
    }
}

/// Refuses the first of the four that `table` holds, which neither a host nor
/// a launch gives.
pub fn none_of(table: &Table, at: &str) -> Result<(), String> {
    match LISTS.iter().find(|key| table.contains_key(**key)) {
        Some(key) => Err(format!("[{at}] {key} is no setting of the host's: {WHOSE}")),
        None => Ok(()),
    }
}

/// Who gives the four.
pub const WHOSE: &str = "a stage and its repository name what a session holds, in the kind's declaration and in the repository's [agents]";
