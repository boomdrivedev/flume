//! What the published forms ask of the table: read from the schemas that the
//! events are generated from, so a new event, field or word is asked for
//! without a line here.

use super::cases::Case;
use flume_events::{host, v10};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt;

/// What a field of an event holds.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Says {
    /// The event itself is written.
    Written,
    /// Null, or a list with nothing in it.
    Empty,
    /// Anything but null.
    Given,
    /// One word of a closed list.
    Word(String),
    /// A text or a list at the largest that the form takes.
    Full,
    /// One character or one item past it.
    Past,
    /// A text that no name holds, by what it has in it ([`shapes`]).
    Shaped(&'static str),
}

impl fmt::Display for Says {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Says::Written => f.write_str("written"),
            Says::Empty => f.write_str("empty"),
            Says::Given => f.write_str("given"),
            Says::Word(word) => write!(f, "`{word}`"),
            Says::Full => f.write_str("at its largest"),
            Says::Past => f.write_str("one past its largest"),
            Says::Shaped(what) => write!(f, "with {what}"),
        }
    }
}

/// The path and the token that a shaped text has. No event may hold the token,
/// and only an amendment's words may hold the path.
pub const A_PATH: &str = "/home/someone/places/one";
pub const A_TOKEN: &str = concat!("ghp_", "0123456789abcdefghijABCDEFGHIJ012345");

/// The shape of a text with the token in it.
pub const A_SECRET: &str = "a secret in it";

/// What a text can have in it beside too many characters that keeps it out of
/// a form (core rule 50h), each with such a text.
pub fn shapes() -> [(&'static str, String); 4] {
    [
        ("a path in it", format!("see {A_PATH} kept")),
        ("a leading `/`", "/operations".into()),
        (A_SECRET, format!("see {A_TOKEN} kept")),
        ("a line break in it", "two\nlines".into()),
    ]
}

/// The definitions whose text flume makes itself, or takes from an event of
/// the cloud that is held to the same bound, and the numbers.
const OF_ONE_LENGTH: [&str; 18] = [
    "bool",
    "call_id",
    "cause_id",
    "control_id",
    "count",
    "file",
    "int",
    "launch_id",
    "move_id",
    "place_id",
    "planned_work_id",
    "priority",
    "question_id",
    "revision",
    "run_id",
    "time",
    "token",
    "wait_id",
];

/// The fields that one macro fills for every event (machine/turn.rs, `drive!`
/// and `local!`).
const OF_EVERY_EVENT: [&str; 6] = [
    "at",
    "cause",
    "launch_id",
    "lease_number",
    "place",
    "place_id",
];

/// The events whose case says their launch, each by a launch with no lease.
const SAYS_ITS_LAUNCH: [&str; 2] = ["PlaceEnded", "PlaceLaunched"];

/// The events of a launch or of a member's message, which are of no place: the
/// cloud writes an offer, a request to close and a message, a decline is of an
/// offer that made none (flume-core's offers), and flume's answer to a message
/// names the message alone (flume-core's member_messages).
const OF_A_LAUNCH: [&str; 5] = [
    "ElaborationCloseRequested",
    "LaunchDeclined",
    "LaunchOffered",
    "MemberMessageAnswered",
    "MemberMessageSent",
];

#[derive(Default)]
struct Field {
    definition: String,
    /// The most characters or items that it takes.
    most: usize,
    asks: Vec<Says>,
}

pub struct Forms(BTreeMap<(String, String), Field>);

impl Forms {
    pub fn read() -> Forms {
        let mut forms = Forms(BTreeMap::new());
        for version in [v10::SCHEMA, host::v1::SCHEMA] {
            let json = |text: &str| serde_json::from_str::<Value>(text).expect("a schema");
            let shared = version.shared.map(json).expect("the shared definitions");
            let of_a_place = |event: &&str| !OF_A_LAUNCH.contains(event);
            for (event, file) in version.files.iter().filter(|(event, _)| of_a_place(event)) {
                let written = Field {
                    asks: vec![Says::Written],
                    ..Field::default()
                };
                forms.0.insert((event.to_string(), String::new()), written);
                forms.take(event, "", "", &json(file), &shared["$defs"]);
            }
        }
        forms
    }

    fn take(&mut self, event: &str, at: &str, definition: &str, schema: &Value, shared: &Value) {
        if let Some(named) = schema["$ref"].as_str() {
            let named = named.rsplit('/').next().unwrap_or(named);
            return self.take(event, at, named, &shared[named], shared);
        }
        let kind = definition.strip_suffix("_or_none").unwrap_or(definition);
        let is = |of: &str| {
            let types = &schema["type"];
            types == of
                || types
                    .as_array()
                    .is_some_and(|types| types.iter().any(|one| one == of))
        };
        let mut field = Field {
            definition: kind.to_string(),
            ..Field::default()
        };
        if is("null") || is("array") {
            field.asks.push(Says::Empty);
        }
        if is("null") {
            field.asks.push(Says::Given);
        }
        let sized = |field: &mut Field, most: &Value| {
            if let Some(most) = most.as_u64() {
                field.most = usize::try_from(most).expect("a bound");
                field.asks.extend([Says::Full, Says::Past]);
            }
        };
        if kind == "text" {
            sized(&mut field, &shared["words"]["maxLength"]);
        } else if !OF_ONE_LENGTH.contains(&kind) {
            sized(&mut field, &schema["maxLength"]);
            sized(&mut field, &schema["maxItems"]);
            let pattern = schema["pattern"].as_str().unwrap_or_default();
            let words = pattern
                .strip_prefix("^(")
                .and_then(|of| of.strip_suffix(")$"));
            let words = words.filter(|words| {
                words
                    .bytes()
                    .all(|b| b"_|".contains(&b) || b.is_ascii_lowercase())
            });
            let listed = schema["enum"].as_array().into_iter().flatten();
            let listed = listed.filter_map(Value::as_str);
            field.asks.extend(
                words
                    .into_iter()
                    .flat_map(|words| words.split('|'))
                    .chain(listed)
                    .map(|word| Says::Word(word.to_string())),
            );
        }
        // A word, a full text or a full list is given.
        if field.asks.len() > 2 {
            field.asks.retain(|says| *says != Says::Given);
        }
        if !field.asks.is_empty() {
            self.0.insert((event.into(), at.into()), field);
        }
        if kind == "text" {
            return;
        }
        for (name, part) in schema["properties"].as_object().into_iter().flatten() {
            let said = name == "launch_id" && SAYS_ITS_LAUNCH.contains(&event);
            if said || !(at.is_empty() && OF_EVERY_EVENT.contains(&&**name)) {
                self.take(event, &format!("{at}/{name}"), "", part, shared);
            }
        }
        if schema["items"].is_object() {
            self.take(event, &format!("{at}/*"), "", &schema["items"], shared);
        }
    }

    /// Everything that the forms ask of the table.
    pub fn asks(&self) -> Vec<(String, String, Says)> {
        let each = self.0.iter().flat_map(|((event, field), of)| {
            let asks = of.asks.iter().cloned();
            asks.map(|says| (event.clone(), field.clone(), says))
        });
        each.collect()
    }

    fn field(&self, event: &str, field: &str) -> &Field {
        let of = self.0.get(&(event.to_string(), field.to_string()));
        of.unwrap_or_else(|| panic!("the form of {event} has no field {field}"))
    }

    /// The type of the forms that the field is of.
    pub fn definition(&self, event: &str, field: &str) -> &str {
        &self.field(event, field).definition
    }

    pub fn most(&self, event: &str, field: &str) -> usize {
        self.field(event, field).most
    }

    /// A text of `length` characters of the kind that the field takes.
    pub fn text(&self, event: &str, field: &str, length: usize) -> String {
        let (opens, fills) = match self.field(event, field).definition.as_str() {
            "repository" => ("o/", "n"),
            "host_path" => ("/", "n"),
            "words" | "text" => ("", "word "),
            _ => ("", "n"),
        };
        let rest = fills.chars().cycle().take(length - opens.len() - 1);
        opens.chars().chain(rest).chain(['n']).collect()
    }

    /// Whether the event with `args` holds what `case` is there for.
    pub fn says(&self, case: &Case, args: &Value) -> bool {
        let of = self.field(case.event, case.field);
        let mut found = vec![args];
        for part in case.field.split('/').skip(1) {
            found = found
                .into_iter()
                .flat_map(|value| match part {
                    "*" => value.as_array().into_iter().flatten().collect(),
                    part => value.get(part).into_iter().collect::<Vec<_>>(),
                })
                .collect();
        }
        let text = of.definition == "text";
        let sized = |value: &Value| match value {
            Value::Array(items) => items.len(),
            Value::Object(parts) if text => {
                parts["text"].as_str().map_or(0, |of| of.chars().count())
            }
            Value::String(words) => words.chars().count(),
            _ => 0,
        };
        found.into_iter().any(|value| match &case.says {
            Says::Written => true,
            Says::Empty => value.is_null() || value.as_array().is_some_and(Vec::is_empty),
            Says::Given | Says::Shaped(_) => !value.is_null(),
            Says::Word(word) => value == word.as_str(),
            Says::Full => {
                sized(value) == case.most.unwrap_or(of.most)
                    && !(text && value["full_text_file"].is_string())
            }
            // Cut to what the form takes, with how much was left out at the end
            // and the whole in its file.
            Says::Past => {
                let says_so = || {
                    let words = value["text"].as_str().unwrap_or_default();
                    words.ends_with(" characters left out]")
                };
                let whole = value["full_text_file"].is_string();
                !text || sized(value) <= of.most && whole && says_so()
            }
        })
    }
}
