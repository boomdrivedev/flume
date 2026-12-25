//! The one way of an event to a drive's store. The store syncs with the
//! cloud, so from version 10 on no event holds a host path or a secret, and
//! a refusal repeats neither. An event of an earlier version keeps its words
//! as they were written: what guards it is that a request with a secret is
//! refused before anything is written ([`crate::requests`]).

use super::words::{holds_path, holds_secret, Known};
use flume_seams::{DriveStore, Event};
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

/// The first version whose words are cleaned, and whose events are held to
/// it.
const CLEANED_FROM: u32 = 10;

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

/// Commits `events` to `store`, all or none, and answers how many it took.
/// Every commit of flume goes through here, which `root:fence` holds.
pub fn write(store: &dyn DriveStore, events: &[Event]) -> Result<u64, String> {
    for event in events {
        checked(event, &Known::default()).map_err(|refused| refused.to_string())?;
    }
    store.commit(events)
}

/// Holds `event`, one of a drive's store, to what may leave the computer.
/// One of an earlier version than 10 passes with its words as they are.
pub fn checked(event: &Event, known: &Known) -> Result<(), Refused> {
    if version(event.name()) < CLEANED_FROM {
        return Ok(());
    }
    fields_checked(event.name(), &event.args(), known)
}

/// The version that an event's name, `v<N>.<Name>`, opens with. A name with
/// none reads as the newest, so it is held to every check.
fn version(name: &str) -> u32 {
    name.strip_prefix('v')
        .and_then(|rest| rest.split_once('.'))
        .and_then(|(version, _)| version.parse().ok())
        .unwrap_or(u32::MAX)
}

/// Holds the fields `args` of the event `name` to the writer's rule: none of
/// its strings is or holds a host path, one of `known`'s secrets or a value
/// shaped as a credential.
fn fields_checked(name: &str, args: &Value, known: &Known) -> Result<(), Refused> {
    match first_refused("", "", args, known) {
        None => Ok(()),
        Some((field, why)) => Err(Refused {
            event: name.to_string(),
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
