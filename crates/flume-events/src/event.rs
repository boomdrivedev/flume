//! [`Event`]: one value for each event of each version of flume's store's
//! schema, with its name, `v<N>.<Name>`, and its JSON, read back from a
//! name and its JSON.

use crate::v1;
use livestore_schema::{Event as _, EventInput};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Declares [`Event`] with one variant for each event, by the generated
/// struct of its version boxed, so an event is as small as its box
/// whatever its facts, and what reads every variant by its name.
macro_rules! events {
    ($($variant:ident($ty:path)),+ $(,)?) => {
        /// An event of flume's store, of one version of its schema.
        #[derive(Clone, Debug)]
        pub enum Event {
            $(
                #[doc = concat!("`", stringify!($ty), "`.")]
                $variant(Box<$ty>),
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
                    $(Event::$variant(event) => (**event).clone().into(),)+
                }
            }

            /// The event of the name `name` read from its JSON; or why
            /// not, naming the name where it is no event's, or what its JSON
            /// lacks or holds that its event does not.
            pub fn read(name: &str, json: Value) -> Result<Event, String> {
                match name {
                    $(
                        n if n == <$ty>::NAME => serde_json::from_value(json)
                            .map(|event| Event::$variant(Box::new(event)))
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
                    Event::$variant(Box::new(event))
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
    CluesShown(v1::CluesShown),
    BranchOpened(v1::BranchOpened),
    BranchClosed(v1::BranchClosed),
    PlaceTidied(v1::PlaceTidied),
    TidyEnded(v1::TidyEnded),
    PlaceRemoved(v1::PlaceRemoved),
    EffectFailed(v1::EffectFailed),
    PromptReceived(v1::PromptReceived),
    EndRecorded(v1::EndRecorded),
    SubmissionDecided(v1::SubmissionDecided),
    ForecastRead(v1::ForecastRead),
    ChartTicked(v1::ChartTicked),
    AccountMoved(v1::AccountMoved),
    StartUnsettled(v1::StartUnsettled),
    StartUncarried(v1::StartUncarried),
    WaitOpened(v1::WaitOpened),
    WaitEnded(v1::WaitEnded),
    RoleUnwoken(v1::RoleUnwoken),
    FixEnded(v1::FixEnded),
    PlaceGone(v1::PlaceGone),
    WaitingRead(v1::WaitingRead),
    WaitMarked(v1::WaitMarked),
    WorkOver(v1::WorkOver),
    PlaceKept(v1::PlaceKept),
    TidiedPending(v1::TidiedPending),
    CheckoutsMoved(v1::CheckoutsMoved),
    StartRefused(v1::StartRefused),
    RoomAwaited(v1::RoomAwaited),
    RoomRead(v1::RoomRead),
    RoomCarryCleared(v1::RoomCarryCleared),
    StageRequeued(v1::StageRequeued),
    AgentNotOpened(v1::AgentNotOpened),
    AgentGone(v1::AgentGone),
    AgentDialog(v1::AgentDialog),
    AgentReady(v1::AgentReady),
    PromptSent(v1::PromptSent),
    TrustAnswered(v1::TrustAnswered),
    BatchHanded(v1::BatchHanded),
    AgentAsking(v1::AgentAsking),
    HeadMoved(v1::HeadMoved),
    AgentQuiet(v1::AgentQuiet),
    AgentPastLimit(v1::AgentPastLimit),
    StageStuck(v1::StageStuck),
    AgentLost(v1::AgentLost),
    AgentNeverBegun(v1::AgentNeverBegun),
    StageEndRead(v1::StageEndRead),
    StageEnded(v1::StageEnded),
    StageStopped(v1::StageStopped),
    StageOnHold(v1::StageOnHold),
    StagesUnreached(v1::StagesUnreached),
    SentBack(v1::SentBack),
    FailureRead(v1::FailureRead),
    HoldLifted(v1::HoldLifted),
    AnswerTaken(v1::AnswerTaken),
    AnswerClaimed(v1::AnswerClaimed),
    AnswerClaimLet(v1::AnswerClaimLet),
    AgentAnswered(v1::AgentAnswered),
    MessageOffered(v1::MessageOffered),
    MessageTakenBack(v1::MessageTakenBack),
    MessageUntaken(v1::MessageUntaken),
    MessageTaken(v1::MessageTaken),
    HandingMarked(v1::HandingMarked),
    PlaceStalled(v1::PlaceStalled),
    SubmissionUnread(v1::SubmissionUnread),
    SubmissionRead(v1::SubmissionRead),
    LandingRefused(v1::LandingRefused),
    LandingRetaken(v1::LandingRetaken),
    SubmissionTaken(v1::SubmissionTaken),
    SubmissionDue(v1::SubmissionDue),
    SubmissionWaits(v1::SubmissionWaits),
    FixRefused(v1::FixRefused),
    HibernationStopped(v1::HibernationStopped),
    AgentHibernating(v1::AgentHibernating),
    HibernationRefused(v1::HibernationRefused),
    AgentHibernated(v1::AgentHibernated),
    SessionLetGo(v1::SessionLetGo),
    SessionEnded(v1::SessionEnded),
    SessionLeftInPane(v1::SessionLeftInPane),
    ChartWordsRead(v1::ChartWordsRead),
    TraceEnded(v1::TraceEnded),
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
            Event::CluesShown(event) => Some(&event.place),
            Event::BranchOpened(event) => Some(&event.place),
            Event::BranchClosed(event) => Some(&event.place),
            Event::PlaceTidied(event) => Some(&event.place),
            Event::TidyEnded(event) => Some(&event.place),
            Event::PlaceRemoved(event) => Some(&event.place),
            Event::EffectFailed(event) => Some(&event.place),
            Event::PromptReceived(event) => Some(&event.place),
            Event::EndRecorded(event) => Some(&event.place),
            Event::SubmissionDecided(event) => Some(&event.place),
            Event::ForecastRead(event) => Some(&event.place),
            Event::ChartTicked(event) => Some(&event.place),
            Event::AccountMoved(event) => Some(&event.place),
            Event::StartUnsettled(event) => Some(&event.place),
            Event::StartUncarried(event) => Some(&event.place),
            Event::WaitOpened(event) => Some(&event.place),
            Event::WaitEnded(event) => Some(&event.place),
            Event::RoleUnwoken(event) => Some(&event.place),
            Event::FixEnded(event) => Some(&event.place),
            Event::PlaceGone(event) => Some(&event.place),
            Event::TraceEnded(event) => Some(&event.place),
            Event::ChartWordsRead(event) => Some(&event.place),
            Event::SessionLeftInPane(event) => Some(&event.place),
            Event::SessionEnded(event) => Some(&event.place),
            Event::SessionLetGo(event) => Some(&event.place),
            Event::AgentHibernated(event) => Some(&event.place),
            Event::HibernationRefused(event) => Some(&event.place),
            Event::AgentHibernating(event) => Some(&event.place),
            Event::HibernationStopped(event) => Some(&event.place),
            Event::FixRefused(event) => Some(&event.place),
            Event::SubmissionWaits(event) => Some(&event.place),
            Event::SubmissionDue(event) => Some(&event.place),
            Event::SubmissionTaken(event) => Some(&event.place),
            Event::LandingRetaken(event) => Some(&event.place),
            Event::LandingRefused(event) => Some(&event.place),
            Event::SubmissionRead(event) => Some(&event.place),
            Event::SubmissionUnread(event) => Some(&event.place),
            Event::PlaceStalled(event) => Some(&event.place),
            Event::HandingMarked(event) => Some(&event.place),
            Event::MessageTaken(event) => Some(&event.place),
            Event::MessageUntaken(event) => Some(&event.place),
            Event::MessageTakenBack(event) => Some(&event.place),
            Event::MessageOffered(event) => Some(&event.place),
            Event::AgentAnswered(event) => Some(&event.place),
            Event::AnswerClaimLet(event) => Some(&event.place),
            Event::AnswerClaimed(event) => Some(&event.place),
            Event::AnswerTaken(event) => Some(&event.place),
            Event::HoldLifted(event) => Some(&event.place),
            Event::FailureRead(event) => Some(&event.place),
            Event::SentBack(event) => Some(&event.place),
            Event::StagesUnreached(event) => Some(&event.place),
            Event::StageOnHold(event) => Some(&event.place),
            Event::StageStopped(event) => Some(&event.place),
            Event::StageEnded(event) => Some(&event.place),
            Event::StageEndRead(event) => Some(&event.place),
            Event::AgentNeverBegun(event) => Some(&event.place),
            Event::AgentLost(event) => Some(&event.place),
            Event::AgentAsking(event) => Some(&event.place),
            Event::HeadMoved(event) => Some(&event.place),
            Event::AgentQuiet(event) => Some(&event.place),
            Event::AgentPastLimit(event) => Some(&event.place),
            Event::StageStuck(event) => Some(&event.place),
            Event::PromptSent(event) => Some(&event.place),
            Event::TrustAnswered(event) => Some(&event.place),
            Event::BatchHanded(event) => Some(&event.place),
            Event::AgentReady(event) => Some(&event.place),
            Event::AgentDialog(event) => Some(&event.place),
            Event::AgentGone(event) => Some(&event.place),
            Event::AgentNotOpened(event) => Some(&event.place),
            Event::StageRequeued(event) => Some(&event.place),
            Event::RoomCarryCleared(event) => Some(&event.place),
            Event::RoomRead(event) => Some(&event.place),
            Event::RoomAwaited(event) => Some(&event.place),
            Event::StartRefused(event) => Some(&event.place),
            Event::CheckoutsMoved(event) => Some(&event.place),
            Event::TidiedPending(event) => Some(&event.place),
            Event::PlaceKept(event) => Some(&event.place),
            Event::WorkOver(event) => Some(&event.place),
            Event::WaitMarked(event) => Some(&event.place),
            Event::WaitingRead(event) => Some(&event.place),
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
