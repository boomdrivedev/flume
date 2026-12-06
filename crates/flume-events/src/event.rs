//! [`Event`] holds any one event of flume's store, of any version of the
//! store's schema. An event has a name, `v<N>.<Name>`, and a JSON value.
//! [`Event::read`] makes the event again from that name and JSON.

use crate::{v1, v2};
use livestore_schema::{Event as _, EventInput};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Declares [`Event`], with one variant for each event. Each variant holds
/// the generated struct of the event's version. The macro also declares the
/// reader that finds a variant by its name.
macro_rules! events {
    ($($variant:ident($ty:path)),+ $(,)?) => {
        /// An event of flume's store, of one version of its schema.
        #[derive(Clone, Debug)]
        pub enum Event {
            $(
                #[doc = concat!("`", stringify!($ty), "`.")]
                $variant($ty),
            )+
        }

        impl Event {
            /// The name of every event, `v<N>.<Name>`, in the order of
            /// declaration.
            pub const NAMES: &'static [&'static str] = &[$(<$ty>::NAME),+];

            /// The event's name, `v<N>.<Name>`, from its generated struct.
            pub fn name(&self) -> &'static str {
                match self {
                    $(Event::$variant(_) => <$ty>::NAME,)+
                }
            }

            /// The event's JSON. Its fields have the names that the schema
            /// gives them.
            pub fn json(&self) -> Value {
                let written = match self {
                    $(Event::$variant(event) => serde_json::to_value(event),)+
                };
                written.expect("a generated event writes its JSON")
            }

            /// The event in the form that LiveStore commits: its name and
            /// its JSON.
            pub fn input(&self) -> EventInput {
                match self {
                    $(Event::$variant(event) => event.clone().into(),)+
                }
            }

            /// Reads the event called `name` from its JSON. When `name` is
            /// no event's name, the error names it. When the JSON does not
            /// fit the event, the error says what is missing or extra.
            pub fn read(name: &str, json: Value) -> Result<Event, String> {
                match name {
                    $(
                        n if n == <$ty>::NAME => serde_json::from_value(json)
                            .map(Event::$variant)
                            .map_err(|error| format!("{name} cannot be read: {error}")),
                    )+
                    _ => Err(format!(
                        "{name} is no event of flume's store: an event is one of {}",
                        Event::NAMES.join(", ")
                    )),
                }
            }
        }

        $(
            impl From<$ty> for Event {
                fn from(event: $ty) -> Event {
                    Event::$variant(event)
                }
            }
        )+
    };
}

events! {
    PlaceLaunched(v1::PlaceLaunched),
    PlaceEnded(v1::PlaceEnded),
    StageStarted(v1::StageStarted),
    StageEnded(v1::StageEnded),
    QuestionAsked(v1::QuestionAsked),
    QuestionAnswered(v1::QuestionAnswered),
    QuestionHeld(v1::QuestionHeld),
    QuestionHoldEnded(v1::QuestionHoldEnded),
    QuestionMovesChanged(v1::QuestionMovesChanged),
    QuestionWordsChanged(v1::QuestionWordsChanged),
    LaunchOffered(v1::LaunchOffered),
    LeaseTaken(v1::LeaseTaken),
    LiveControlAsked(v1::LiveControlAsked),
    LiveControlAnswered(v1::LiveControlAnswered),
    MoveMade(v1::MoveMade),
    MoveAnswered(v1::MoveAnswered),
    V2StageEnded(v2::StageEnded),
}

impl Event {
    /// The id of the place that the event names. Events of a place, of its
    /// questions, and of a member's move and its answer name a place. It is
    /// none for the end of a run, because that event names its place only
    /// through its run. It is also none for an offer, a lease and a live
    /// control.
    pub fn place(&self) -> Option<&str> {
        match self {
            Event::PlaceLaunched(event) => Some(&event.place),
            Event::PlaceEnded(event) => Some(&event.place),
            Event::StageStarted(event) => Some(&event.place),
            Event::QuestionAsked(event) => Some(&event.place),
            Event::QuestionAnswered(event) => Some(&event.place),
            Event::QuestionHeld(event) => Some(&event.place),
            Event::QuestionHoldEnded(event) => Some(&event.place),
            Event::QuestionMovesChanged(event) => Some(&event.place),
            Event::QuestionWordsChanged(event) => Some(&event.place),
            Event::MoveMade(event) => Some(&event.place),
            Event::MoveAnswered(event) => Some(&event.place),
            Event::StageEnded(_)
            | Event::V2StageEnded(_)
            | Event::LaunchOffered(_)
            | Event::LeaseTaken(_)
            | Event::LiveControlAsked(_)
            | Event::LiveControlAnswered(_) => None,
        }
    }

    /// The version of the schema that the event belongs to, from its name.
    pub fn version(&self) -> u32 {
        self.name()
            .strip_prefix('v')
            .and_then(|rest| rest.split('.').next())
            .and_then(|number| number.parse().ok())
            .expect("an event's name is v<N>.<Name>")
    }
}

/// Two events are equal when their names are equal and their JSON is equal.
impl PartialEq for Event {
    fn eq(&self, other: &Event) -> bool {
        self.name() == other.name() && self.json() == other.json()
    }
}

impl Eq for Event {}

/// The whole written form of an event: `{"name": "v<N>.<Name>", "args": {...}}`.
#[derive(Serialize, Deserialize)]
struct Written {
    name: String,
    args: Value,
}

impl Serialize for Event {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Written {
            name: self.name().to_string(),
            args: self.json(),
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Event {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Event, D::Error> {
        let written = Written::deserialize(deserializer)?;
        Event::read(&written.name, written.args).map_err(serde::de::Error::custom)
    }
}
