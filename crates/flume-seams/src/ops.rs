//! The steps that give an event its meaning: each sets, appends, drops or
//! counts one value of a place's state, at a part of it and a path within
//! that part. [`crate::meaning`] gives each event's steps by its name, and
//! the fold and the store's materializers each take them, so the two read
//! one meaning (`each-place-is-a-state-machine-built-from-its-events`).
//!
//! A path names keys of objects only. A step whose path passes through a
//! value that is `null` or no object changes nothing, and a key that is
//! missing on the way is made an object, as SQLite's `json_set` does.

use crate::{EndHeld, HeldState, Seconds, StageHeld, StageState};
use serde::Serialize;
use serde_json::{Map, Value};

/// Where in a place's state a step acts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    /// A field of the place's state by its name, as [`HeldState`] writes
    /// it, one of [`PLACE_FIELDS`].
    Place(&'static str),
    /// The stage at an index.
    Stage(usize),
    /// The end of a key.
    End(String),
    /// The place's record.
    Record,
}

/// The fields of a place's state that a [`Part::Place`] step names, as
/// [`HeldState`] writes them; each is a column of the store's place.
pub const PLACE_FIELDS: [&str; 22] = [
    "phase",
    "readiness",
    "current",
    "submission",
    "failures",
    "priority",
    "shown",
    "role",
    "holds",
    "waiting",
    "stall_after",
    "unwoken",
    "moves",
    "unsettled",
    "uncarried",
    "terminals",
    "forecast",
    "fixes",
    "trace",
    "waits",
    "chart",
    "asked",
];

/// One step of an event's meaning.
#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    /// The value at `path` in `part` is `value`; an empty path sets the
    /// part whole.
    Set {
        part: Part,
        path: Vec<String>,
        value: Value,
    },
    /// `value` is appended to the list at `path` in `part`; a list that is
    /// not there is made.
    Push {
        part: Part,
        path: Vec<String>,
        value: Value,
    },
    /// Each item of the list at `path` in `part` that matches every
    /// `(field, value)` of `matching`, its value at `field`, or itself
    /// where `field` is empty, being that value, goes. Each value is a
    /// word, a number or a truth.
    Drop {
        part: Part,
        path: Vec<String>,
        matching: Vec<(Vec<String>, Value)>,
    },
    /// `field` of each item of the list at `path` in `part` that matches
    /// every `(field, value)` of `matching`, as [`Op::Drop`] matches, is
    /// `value`.
    SetWhere {
        part: Part,
        path: Vec<String>,
        matching: Vec<(Vec<String>, Value)>,
        field: Vec<String>,
        value: Value,
    },
    /// The whole number at `path` in `part` grows by `by`; one that is not
    /// there counts from 0.
    Add {
        part: Part,
        path: Vec<String>,
        by: i64,
    },
    /// The stage at `index` stands in `state`, since the event's time
    /// where it stood in another.
    StageState { index: usize, state: StageState },
    /// A stage follows the last, since the event's time.
    NewStage { stage: Box<StageHeld> },
    /// The end `end` is recorded by its key, in place of one of its key,
    /// after the others where it is new.
    End { end: Box<EndHeld> },
    /// The end `end` is recorded by its key after the others, where no end
    /// of its key stands; one that stands is kept as it is.
    EndNew { end: Box<EndHeld> },
    /// The submission waits on `waiting`, since the event's time where it
    /// waited on another or on nothing.
    SubmissionWaiting { waiting: Option<String> },
}

impl Op {
    /// The step setting `path` of `part` to `value`.
    pub fn set(part: Part, path: &[&str], value: impl Serialize) -> Op {
        Op::Set {
            part,
            path: owned(path),
            value: to_json(value),
        }
    }

    /// The step appending `value` to the list at `path` of `part`.
    pub fn push(part: Part, path: &[&str], value: impl Serialize) -> Op {
        Op::Push {
            part,
            path: owned(path),
            value: to_json(value),
        }
    }

    /// The step dropping each item of the list at `path` of `part` that
    /// matches every `(field, value)` of `matching`.
    pub fn drop(part: Part, path: &[&str], matching: &[(&[&str], Value)]) -> Op {
        Op::Drop {
            part,
            path: owned(path),
            matching: matched(matching),
        }
    }

    /// The step setting `field` of each item of the list at `path` of
    /// `part` that matches every `(field, value)` of `matching`.
    pub fn set_where(
        part: Part,
        path: &[&str],
        matching: &[(&[&str], Value)],
        field: &[&str],
        value: impl Serialize,
    ) -> Op {
        Op::SetWhere {
            part,
            path: owned(path),
            matching: matched(matching),
            field: owned(field),
            value: to_json(value),
        }
    }

    /// The step adding `by` to the number at `path` of `part`.
    pub fn add(part: Part, path: &[&str], by: i64) -> Op {
        Op::Add {
            part,
            path: owned(path),
            by,
        }
    }
}

/// A path's keys, owned.
fn owned(path: &[&str]) -> Vec<String> {
    path.iter().map(|key| (*key).to_string()).collect()
}

/// A match's fields and values, owned.
fn matched(matching: &[(&[&str], Value)]) -> Vec<(Vec<String>, Value)> {
    matching
        .iter()
        .map(|(field, value)| (owned(field), value.clone()))
        .collect()
}

/// `value` as JSON; null where it writes none.
pub fn to_json(value: impl Serialize) -> Value {
    serde_json::to_value(value).unwrap_or(Value::Null)
}

/// The value a missing place field stands for: an empty list or map for
/// one written so, and null for the others.
pub fn empty_of(field: &str) -> Value {
    match field {
        "failures" | "holds" | "moves" | "unsettled" | "uncarried" | "terminals" | "fixes"
        | "waits" | "asked" => Value::Array(vec![]),
        "unwoken" => Value::Object(Map::new()),
        _ => Value::Null,
    }
}

impl HeldState {
    /// Applies each step of `ops` in turn, `at` the event's time: each
    /// part's JSON taken once, every step of the event on it taken in
    /// turn, and the part read back once, as the store's tables take the
    /// steps on a column, so a value between two steps need not read as
    /// its type.
    pub fn take(&mut self, ops: &[Op], at: Seconds) {
        let mut open: Vec<(Part, Value)> = vec![];
        for op in ops {
            match op {
                Op::Set { part, .. }
                | Op::Push { part, .. }
                | Op::Drop { part, .. }
                | Op::SetWhere { part, .. }
                | Op::Add { part, .. } => {
                    let at_part = match open.iter().position(|(was, _)| was == part) {
                        Some(at_part) => at_part,
                        None => match self.part_json(part) {
                            Some(json) => {
                                open.push((part.clone(), json));
                                open.len() - 1
                            }
                            None => continue,
                        },
                    };
                    take_on(&mut open[at_part].1, op);
                }
                typed => {
                    for (part, json) in open.drain(..) {
                        self.read_back(&part, json);
                    }
                    self.take_one(typed, at);
                }
            }
        }
        for (part, json) in open {
            self.read_back(&part, json);
        }
    }

    /// The JSON of `part` of the place's state; none where the place has
    /// no such part.
    fn part_json(&self, part: &Part) -> Option<Value> {
        match part {
            Part::Stage(index) => serde_json::to_value(self.stages.get(*index)?).ok(),
            Part::End(key) => serde_json::to_value(
                self.ends
                    .iter()
                    .find(|end| end.of.end_key().to_string() == *key)?,
            )
            .ok(),
            Part::Record => serde_json::to_value(&self.place).ok(),
            Part::Place(field) => {
                let value = self.field_json(field)?;
                Some(if value.is_null() {
                    empty_of(field)
                } else {
                    value
                })
            }
        }
    }

    /// Reads `json` back as `part` of the place's state; a part that no
    /// longer reads as its type changes nothing.
    fn read_back(&mut self, part: &Part, json: Value) {
        match part {
            Part::Stage(index) => {
                if let (Some(stage), Ok(read)) =
                    (self.stages.get_mut(*index), serde_json::from_value(json))
                {
                    *stage = read;
                }
            }
            Part::End(key) => {
                if let (Some(end), Ok(read)) = (
                    self.ends
                        .iter_mut()
                        .find(|end| end.of.end_key().to_string() == *key),
                    serde_json::from_value(json),
                ) {
                    *end = read;
                }
            }
            Part::Record => {
                if let Ok(read) = serde_json::from_value(json) {
                    self.place = read;
                }
            }
            Part::Place(field) => self.place_field(field, json),
        }
    }

    fn take_one(&mut self, op: &Op, at: Seconds) {
        match op {
            Op::StageState { index, state } => {
                if let Some(stage) = self.stages.get_mut(*index) {
                    if stage.state != *state {
                        stage.since = Some(at);
                    }
                    stage.state = *state;
                }
            }
            Op::NewStage { stage } => {
                let mut stage = (**stage).clone();
                stage.since = Some(at);
                self.stages.push(stage);
            }
            Op::End { end } => match self.ends.iter_mut().find(|held| held.same(&end.of)) {
                Some(held) => *held = (**end).clone(),
                None => self.ends.push((**end).clone()),
            },
            Op::EndNew { end } => {
                if !self.ends.iter().any(|held| held.same(&end.of)) {
                    self.ends.push((**end).clone());
                }
            }
            Op::SubmissionWaiting { waiting } => {
                let submission = &mut self.submission;
                submission.waiting_since = match (waiting, &submission.waiting) {
                    (None, _) => None,
                    (Some(now), Some(was)) if now == was => submission.waiting_since,
                    (Some(_), _) => Some(at),
                };
                submission.waiting = waiting.clone();
            }
            // A path step is taken through its part's JSON by `take`.
            _ => {}
        }
    }

    /// The JSON of the field `field` of the place's state.
    fn field_json(&self, field: &str) -> Option<Value> {
        macro_rules! fields {
            ($($name:literal => $field:ident),+ $(,)?) => {
                match field {
                    $($name => serde_json::to_value(&self.$field).ok(),)+
                    _ => None,
                }
            };
        }
        fields! {
            "phase" => phase,
            "readiness" => readiness,
            "current" => current,
            "submission" => submission,
            "failures" => failures,
            "priority" => priority,
            "shown" => shown,
            "role" => role,
            "holds" => holds,
            "waiting" => waiting,
            "stall_after" => stall_after,
            "unwoken" => unwoken,
            "moves" => moves,
            "unsettled" => unsettled,
            "uncarried" => uncarried,
            "terminals" => terminals,
            "forecast" => forecast,
            "fixes" => fixes,
            "trace" => trace,
            "waits" => waits,
            "chart" => chart,
            "asked" => asked,
        }
    }

    /// Reads `json` back as the field `field` of the place's state.
    fn place_field(&mut self, field: &str, json: Value) {
        macro_rules! fields {
            ($($name:literal => $field:ident),+ $(,)?) => {
                match field {
                    $($name => {
                        if let Ok(read) = serde_json::from_value(json) {
                            self.$field = read;
                        }
                    })+
                    _ => {}
                }
            };
        }
        fields! {
            "phase" => phase,
            "readiness" => readiness,
            "current" => current,
            "submission" => submission,
            "failures" => failures,
            "priority" => priority,
            "shown" => shown,
            "role" => role,
            "holds" => holds,
            "waiting" => waiting,
            "stall_after" => stall_after,
            "unwoken" => unwoken,
            "moves" => moves,
            "unsettled" => unsettled,
            "uncarried" => uncarried,
            "terminals" => terminals,
            "forecast" => forecast,
            "fixes" => fixes,
            "trace" => trace,
            "waits" => waits,
            "chart" => chart,
            "asked" => asked,
        }
    }
}

/// Takes the path step `op` on the JSON `root` of its part.
pub fn take_on(root: &mut Value, op: &Op) {
    match op {
        Op::Set { path, value, .. } => {
            if let Some(slot) = slot(root, path) {
                *slot = value.clone();
            }
        }
        Op::Push { path, value, .. } => {
            if let Some(slot) = slot(root, path) {
                if !slot.is_array() {
                    *slot = Value::Array(vec![]);
                }
                if let Value::Array(items) = slot {
                    items.push(value.clone());
                }
            }
        }
        Op::Drop { path, matching, .. } => {
            if let Some(Value::Array(items)) = slot(root, path) {
                items.retain(|item| !matches(item, matching));
            }
        }
        Op::SetWhere {
            path,
            matching,
            field,
            value,
            ..
        } => {
            if let Some(Value::Array(items)) = slot(root, path) {
                for item in items.iter_mut().filter(|item| matches(item, matching)) {
                    if let Some(slot) = slot(item, field) {
                        *slot = value.clone();
                    }
                }
            }
        }
        Op::Add { path, by, .. } => {
            if let Some(slot) = slot(root, path) {
                let was = slot.as_i64().unwrap_or(0);
                *slot = Value::from(was + by);
            }
        }
        _ => {}
    }
}

/// The value at `path` under `root`, made where a key on the way is
/// missing; none where the way passes through a value that is no object.
fn slot<'a>(root: &'a mut Value, path: &[String]) -> Option<&'a mut Value> {
    let mut at = root;
    for (n, key) in path.iter().enumerate() {
        let Value::Object(map) = at else {
            return None;
        };
        let last = n + 1 == path.len();
        at = map.entry(key.clone()).or_insert_with(|| {
            if last {
                Value::Null
            } else {
                Value::Object(Map::new())
            }
        });
    }
    Some(at)
}

/// The value at `path` under `item`, read only.
fn at_path<'a>(item: &'a Value, path: &[String]) -> Option<&'a Value> {
    path.iter().try_fold(item, |at, key| at.get(key.as_str()))
}

/// Whether `item` matches every `(field, value)` of `matching`.
fn matches(item: &Value, matching: &[(Vec<String>, Value)]) -> bool {
    matching
        .iter()
        .all(|(field, value)| at_path(item, field) == Some(value))
}
