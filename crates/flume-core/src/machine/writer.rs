//! The writer's checks of an event of a drive's store. The store syncs with
//! the cloud, so no event holds a host path or a secret, and a refusal
//! repeats neither.

use super::words::{holds_path, holds_secret, Known};
use flume_seams::Event;
use serde_json::Value;

/// The fields that hold an id, a revision or a fingerprint, which their own
/// types check. A long one can look like a token, so no shape of one is
/// read in them.
const IDS: [&str; 8] = [
    "id",
    "launch",
    "place",
    "run_id",
    "question",
    "commit",
    "key",
    "base_revision",
];

/// Why the writer refused an event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    Path,
    Secret,
}

/// An event that the writer refused: its name and version, the field and
/// why, never the field's value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    pub event: String,
    pub field: String,
    pub why: Why,
}

impl std::fmt::Display for Refused {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let holds = match self.why {
            Why::Path => "a path of this computer",
            Why::Secret => "a secret",
        };
        let Refused { event, field, .. } = self;
        write!(out, "{event} holds {holds} in its field {field}")
    }
}

/// Holds `event`, one of a drive's store, to what may leave the computer:
/// none of its strings is or holds a host path, one of `known`'s secrets or
/// a value shaped as a credential.
pub fn checked(event: &Event, known: &Known) -> Result<(), Refused> {
    match first_refused("", "", &event.args(), known) {
        None => Ok(()),
        Some((field, why)) => Err(Refused {
            event: event.name().to_string(),
            field,
            why,
        }),
    }
}

/// The path of the first string under `value`, the field `name` at `path`,
/// that no event may hold, a member by `.` and an item of a list by `[n]`.
fn first_refused(path: &str, name: &str, value: &Value, known: &Known) -> Option<(String, Why)> {
    match value {
        Value::String(text) => {
            let secret = if IDS.contains(&name) {
                known
                    .secrets
                    .iter()
                    .any(|secret| !secret.is_empty() && text.contains(secret.as_str()))
            } else {
                holds_secret(text, known)
            };
            let why = if secret {
                Why::Secret
            } else if holds_path(text) {
                Why::Path
            } else {
                return None;
            };
            Some((path.to_string(), why))
        }
        Value::Array(items) => items
            .iter()
            .enumerate()
            .find_map(|(at, item)| first_refused(&format!("{path}[{at}]"), name, item, known)),
        Value::Object(members) => members.iter().find_map(|(key, member)| {
            let path = match path {
                "" => key.clone(),
                path => format!("{path}.{key}"),
            };
            first_refused(&path, key, member, known)
        }),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../tests/writer.rs"]
mod tests;
