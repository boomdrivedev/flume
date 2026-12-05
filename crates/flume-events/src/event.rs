//! [`Event`]: one value for each event of each version of flume's store's
//! schema, with its name, `v<N>.<Name>`, and its JSON, read back from a
//! name and its JSON.

use crate::{v1, v2};
use livestore_schema::{Event as _, EventInput};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Declares [`Event`] with one variant for each event, by the generated
/// struct of its version, and what reads every variant by its name.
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
            /// Every event's name, `v<N>.<Name>`, in the order they are
            /// declared.
            pub const NAMES: &'static [&'static str] = &[$(<$ty>::NAME),+];

            /// The event's name, `v<N>.<Name>`, as its generated struct
            /// gives it.
            pub fn name(&self) -> &'static str {
                match self {
                    $(Event::$variant(_) => <$ty>::NAME,)+
                }
            }

            /// The event's JSON, its fields as its schema names them.
            pub fn json(&self) -> Value {
                let written = match self {
                    $(Event::$variant(event) => serde_json::to_value(event),)+
                };
                written.expect("a generated event writes its JSON")
            }

            /// The event as LiveStore commits it, by its name and its JSON.
            pub fn input(&self) -> EventInput {
                match self {
                    $(Event::$variant(event) => event.clone().into(),)+
                }
            }

            /// The event of the name `name` read from its JSON; or why
            /// not, naming the name where it is no event's, or what its JSON
            /// lacks or holds that its event does not.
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
    /// The id of the place the event names, for an event of a place, a
    /// question's, a member's move and its answer among them; none
    /// for a run's end, which names its place only through its run, and
    /// for an offer, a lease or a live control.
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

    /// The version of the schema the event is of, from its name.
    pub fn version(&self) -> u32 {
        self.name()
            .strip_prefix('v')
            .and_then(|rest| rest.split('.').next())
            .and_then(|number| number.parse().ok())
            .expect("an event's name is v<N>.<Name>")
    }
}

/// Two events are the same where their names and their JSON are.
impl PartialEq for Event {
    fn eq(&self, other: &Event) -> bool {
        self.name() == other.name() && self.json() == other.json()
    }
}

impl Eq for Event {}

/// An event as it is written whole: `{"name": "v<N>.<Name>", "args": {...}}`.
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
