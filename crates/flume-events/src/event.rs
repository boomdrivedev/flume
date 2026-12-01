//! [`Event`]: one value for each event of each version of flume's store's
//! schema, with its name, `v<N>.<Name>`, and its JSON, read back from a
//! name and its JSON.

use crate::v1;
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
    LaunchAsked(v1::LaunchAsked),
    RetryAsked(v1::RetryAsked),
    StopAsked(v1::StopAsked),
    FinishAsked(v1::FinishAsked),
    DropAsked(v1::DropAsked),
    DoneAsked(v1::DoneAsked),
    HibernateAsked(v1::HibernateAsked),
    ResumeAsked(v1::ResumeAsked),
    TidyAsked(v1::TidyAsked),
    AnswerGiven(v1::AnswerGiven),
    MessageAsked(v1::MessageAsked),
    HoldAsked(v1::HoldAsked),
    PriorityAsked(v1::PriorityAsked),
    NeedsSaid(v1::NeedsSaid),
    EffectBegun(v1::EffectBegun),
    PlaceMade(v1::PlaceMade),
    ReadinessRan(v1::ReadinessRan),
    AgentStarted(v1::AgentStarted),
    AgentClosed(v1::AgentClosed),
    WordsHanded(v1::WordsHanded),
    Submitted(v1::Submitted),
    OutcomeConfirmed(v1::OutcomeConfirmed),
    FixLaunched(v1::FixLaunched),
    EndDelivered(v1::EndDelivered),
    EndNoticed(v1::EndNoticed),
    RoleWoken(v1::RoleWoken),
    CluesShown(v1::CluesShown),
    BranchOpened(v1::BranchOpened),
    BranchClosed(v1::BranchClosed),
    BaseTakenIn(v1::BaseTakenIn),
    PlaceTidied(v1::PlaceTidied),
    PlaceRemoved(v1::PlaceRemoved),
    EffectFailed(v1::EffectFailed),
    AgentRead(v1::AgentRead),
    PromptReceived(v1::PromptReceived),
    AgentRecorded(v1::AgentRecorded),
    EndRecorded(v1::EndRecorded),
    SubmissionDecided(v1::SubmissionDecided),
    ForecastRead(v1::ForecastRead),
    ChartTicked(v1::ChartTicked),
    ChartSessionsRecorded(v1::ChartSessionsRecorded),
    AccountMoved(v1::AccountMoved),
    StartUnsettled(v1::StartUnsettled),
    StartUncarried(v1::StartUncarried),
    WaitOpened(v1::WaitOpened),
    WaitEnded(v1::WaitEnded),
    HoldLapsed(v1::HoldLapsed),
    RoleUnwoken(v1::RoleUnwoken),
    FixEnded(v1::FixEnded),
    PlaceGone(v1::PlaceGone),
    LaunchOffered(v1::LaunchOffered),
    LeaseTaken(v1::LeaseTaken),
    LaunchDeclined(v1::LaunchDeclined),
    LiveControlAsked(v1::LiveControlAsked),
    LiveControlAnswered(v1::LiveControlAnswered),
}

impl Event {
    /// The id of the place the event is of, for an event of a place; none
    /// for an offer, a lease or a live control.
    pub fn place(&self) -> Option<&str> {
        match self {
            Event::LaunchAsked(event) => Some(&event.place),
            Event::RetryAsked(event) => Some(&event.place),
            Event::StopAsked(event) => Some(&event.place),
            Event::FinishAsked(event) => Some(&event.place),
            Event::DropAsked(event) => Some(&event.place),
            Event::DoneAsked(event) => Some(&event.place),
            Event::HibernateAsked(event) => Some(&event.place),
            Event::ResumeAsked(event) => Some(&event.place),
            Event::TidyAsked(event) => Some(&event.place),
            Event::AnswerGiven(event) => Some(&event.place),
            Event::MessageAsked(event) => Some(&event.place),
            Event::HoldAsked(event) => Some(&event.place),
            Event::PriorityAsked(event) => Some(&event.place),
            Event::NeedsSaid(event) => Some(&event.place),
            Event::EffectBegun(event) => Some(&event.place),
            Event::PlaceMade(event) => Some(&event.place),
            Event::ReadinessRan(event) => Some(&event.place),
            Event::AgentStarted(event) => Some(&event.place),
            Event::AgentClosed(event) => Some(&event.place),
            Event::WordsHanded(event) => Some(&event.place),
            Event::Submitted(event) => Some(&event.place),
            Event::OutcomeConfirmed(event) => Some(&event.place),
            Event::FixLaunched(event) => Some(&event.place),
            Event::EndDelivered(event) => Some(&event.place),
            Event::EndNoticed(event) => Some(&event.place),
            Event::RoleWoken(event) => Some(&event.place),
            Event::CluesShown(event) => Some(&event.place),
            Event::BranchOpened(event) => Some(&event.place),
            Event::BranchClosed(event) => Some(&event.place),
            Event::BaseTakenIn(event) => Some(&event.place),
            Event::PlaceTidied(event) => Some(&event.place),
            Event::PlaceRemoved(event) => Some(&event.place),
            Event::EffectFailed(event) => Some(&event.place),
            Event::AgentRead(event) => Some(&event.place),
            Event::PromptReceived(event) => Some(&event.place),
            Event::AgentRecorded(event) => Some(&event.place),
            Event::EndRecorded(event) => Some(&event.place),
            Event::SubmissionDecided(event) => Some(&event.place),
            Event::ForecastRead(event) => Some(&event.place),
            Event::ChartTicked(event) => Some(&event.place),
            Event::ChartSessionsRecorded(event) => Some(&event.place),
            Event::AccountMoved(event) => Some(&event.place),
            Event::StartUnsettled(event) => Some(&event.place),
            Event::StartUncarried(event) => Some(&event.place),
            Event::WaitOpened(event) => Some(&event.place),
            Event::WaitEnded(event) => Some(&event.place),
            Event::HoldLapsed(event) => Some(&event.place),
            Event::RoleUnwoken(event) => Some(&event.place),
            Event::FixEnded(event) => Some(&event.place),
            Event::PlaceGone(event) => Some(&event.place),
            Event::LaunchOffered(_)
            | Event::LeaseTaken(_)
            | Event::LaunchDeclined(_)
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
