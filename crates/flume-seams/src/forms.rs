//! The form version 1 of flume's store writes five of flume's own enums
//! in: a merge queue's verdict and forecast, why a fix was launched, why a
//! place's work is over in its end, and why a place is kept. Each is an
//! object whose field `is` names what it is, beside the facts it holds,
//! as weir's closed schemas write a union; flume's answers write each with
//! its name as the key of an object around its facts
//! (`each-stores-schema-is-closed-json-schema-one-folder-per-version`,
//! `version-one-writes-flumes-own-enums-by-their-name-in-is`).
//! An event's writer gives each in version 1's form, and its meaning reads
//! each back in flume's, so the answers keep their form.

use crate::to_json;
use serde::Serialize;
use serde_json::{Map, Value};

/// Each field of an event that holds one, by the event's name, the field,
/// and the path to it in that field.
const HELD: &[(&str, &str, &[&str])] = &[
    ("v1.SubmissionDecided", "verdict", &[]),
    ("v1.Submitted", "decided", &[]),
    ("v1.PlaceKept", "kept", &[]),
    ("v1.TidyEnded", "kept", &[]),
    ("v1.ForecastRead", "forecast", &["forecast"]),
    ("v1.EffectBegun", "fix", &["cause"]),
    ("v1.LaunchAsked", "record", &["fix_of", "cause"]),
    ("v1.EndRecorded", "end", &["verdict"]),
    ("v1.EndRecorded", "end", &["over"]),
    ("v1.PlaceStalled", "end", &["verdict"]),
    ("v1.PlaceStalled", "end", &["over"]),
];

/// The names flume's answers write alone, since they hold no fact.
const ALONE: &[&str] = &["withdrawn", "dropped", "done"];

/// `held`, as flume's answers write it, in version 1's form: its name in
/// `is`, beside its facts. A value in version 1's form already is given as
/// it is.
pub fn tagged(held: Value) -> Value {
    match held {
        Value::String(name) => {
            let mut form = Map::new();
            form.insert("is".into(), Value::String(name));
            Value::Object(form)
        }
        Value::Object(held) if held.len() == 1 => {
            let Some((name, facts)) = held.into_iter().next() else {
                return Value::Null;
            };
            let mut form = Map::new();
            form.insert("is".into(), Value::String(name.clone()));
            match facts {
                Value::Object(facts) => form.extend(facts),
                Value::Null => {}
                facts => {
                    let mut held = Map::new();
                    held.insert(name, facts);
                    return Value::Object(held);
                }
            }
            Value::Object(form)
        }
        held => held,
    }
}

/// `form`, as version 1 writes it, in the form flume's answers write: its
/// name alone where it holds no fact and is one of those, else its name as
/// the key of an object around its facts.
pub fn untagged(form: Value) -> Value {
    let Value::Object(mut facts) = form else {
        return form;
    };
    match facts.remove("is") {
        Some(Value::String(name)) if facts.is_empty() && ALONE.contains(&name.as_str()) => {
            Value::String(name)
        }
        Some(Value::String(name)) => {
            let mut held = Map::new();
            held.insert(name, Value::Object(facts));
            Value::Object(held)
        }
        Some(other) => {
            facts.insert("is".into(), other);
            Value::Object(facts)
        }
        None => Value::Object(facts),
    }
}

/// The value at `path` in `value`, where it holds one.
fn at<'v>(value: &'v mut Value, path: &[&str]) -> Option<&'v mut Value> {
    path.iter()
        .try_fold(value, |value, key| value.get_mut(*key))
}

/// Each path in the field `key` of the event `event` that holds one.
fn paths<'a>(event: &'a str, key: &'a str) -> impl Iterator<Item = &'static [&'static str]> + 'a {
    HELD.iter()
        .filter(move |(named, field, _)| *named == event && *field == key)
        .map(|(_, _, path)| *path)
}

/// The field `key` of the event `event`, as flume's types write it, in
/// version 1's form.
pub fn to_event(event: &str, key: &str, value: &mut Value) {
    for path in paths(event, key) {
        if let Some(held) = at(value, path) {
            *held = tagged(held.take());
        }
    }
}

/// The field `key` of the event `event`, `value` as weir's types write
/// it, in the form flume's types read.
pub fn to_held(event: &str, key: &str, value: impl Serialize) -> Value {
    let mut value = to_json(value);
    for path in paths(event, key) {
        if let Some(form) = at(&mut value, path) {
            *form = untagged(form.take());
        }
    }
    value
}

/// The fields `json` of the event `event`, as version 1 writes them, in
/// the form flume's types read.
pub fn event_to_held(event: &str, json: &mut Value) {
    let Some(fields) = json.as_object_mut() else {
        return;
    };
    for (key, value) in fields.iter_mut() {
        if paths(event, key).next().is_some() {
            *value = to_held(event, key, value.take());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Forecast, Kept, Material, Over, Revision, Verdict};
    use serde_json::json;

    fn both_ways<T: Serialize + serde::de::DeserializeOwned + PartialEq + std::fmt::Debug>(
        held: T,
        form: Value,
    ) {
        let written = to_json(&held);
        assert_eq!(tagged(written.clone()), form, "the form of {held:?}");
        let read: T = serde_json::from_value(untagged(form)).expect("read back");
        assert_eq!(read, held);
    }

    #[test]
    fn each_enum_is_written_by_its_name_beside_its_facts_and_read_back() {
        let commit = Revision::new("9fceb02d0ae598e95dc970b74767f19372d61af8");
        both_ways(
            Verdict::Landed {
                commit: commit.clone(),
                place_removed: false,
                branch_removed: true,
            },
            json!({"is": "landed", "commit": commit, "place_removed": false, "branch_removed": true}),
        );
        both_ways(Verdict::Withdrawn, json!({"is": "withdrawn"}));
        let files: Material<Vec<String>> = vec!["README.md".to_string()].into();
        both_ways(
            Verdict::Conflict {
                files: files.clone(),
                words: "conflicts".into(),
            },
            json!({"is": "conflict", "files": files.digest(), "words": "conflicts"}),
        );
        both_ways(Over::Done, json!({"is": "done"}));
        both_ways(
            Over::Landed {
                commit: commit.clone(),
            },
            json!({"is": "landed", "commit": commit}),
        );
        both_ways(
            Forecast::CouldNotRead {
                reason: "no queue".into(),
            },
            json!({"is": "could_not_read", "reason": "no queue"}),
        );
        both_ways(
            Kept::SessionRuns {
                processes: vec![],
                unread: None,
            },
            json!({"is": "session_runs"}),
        );
    }

    #[test]
    fn an_events_field_is_written_and_read_at_its_path() {
        let mut end = json!({"of": "over", "over": "dropped", "read_at": 5});
        to_event("v1.EndRecorded", "end", &mut end);
        assert_eq!(end["over"], json!({"is": "dropped"}));
        let held = to_held("v1.EndRecorded", "end", &end);
        assert_eq!(held["over"], "dropped");
        let mut other = json!({"over": "dropped"});
        to_event("v1.PlaceGone", "over", &mut other);
        assert_eq!(other, json!({"over": "dropped"}), "a field no form holds");
    }
}
