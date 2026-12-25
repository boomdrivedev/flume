// Written by `weir schema gen` from versions 1, 2, 3, 4, 5, 6, 7, 8 and 9 of the store's schema. Do not edit it by hand.
#![allow(dead_code, missing_docs, clippy::all, clippy::pedantic, clippy::nursery)]
pub mod v1;
pub mod v2;
pub mod v3;
pub mod v4;
pub mod v5;
pub mod v6;
pub mod v7;
pub mod v8;
pub mod v9;
/// The number of each version of the schema, in order.
pub const VERSIONS: &[u32] = &[1, 2, 3, 4, 5, 6, 7, 8, 9];
/// The name `v<N>.<Name>` of each event or body, by version and
/// then by name.
pub const NAMES: &[&str] = &[
    "v1.LaunchOffered",
    "v1.LeaseTaken",
    "v1.LiveControlAnswered",
    "v1.LiveControlAsked",
    "v1.MoveAnswered",
    "v1.MoveMade",
    "v1.PlaceEnded",
    "v1.PlaceLaunched",
    "v1.QuestionAnswered",
    "v1.QuestionAsked",
    "v1.QuestionHeld",
    "v1.QuestionHoldEnded",
    "v1.QuestionMovesChanged",
    "v1.QuestionWordsChanged",
    "v1.StageEnded",
    "v1.StageStarted",
    "v2.StageEnded",
    "v3.PlaceLaunched",
    "v3.PlacePriorityChanged",
    "v3.RoomWaitBegan",
    "v3.RoomWaitEnded",
    "v4.Confirmation",
    "v4.Delivery",
    "v4.Handover",
    "v4.Known",
    "v5.LaunchDeclined",
    "v6.ReadingTaken",
    "v7.LaunchOffered",
    "v8.StageStarted",
    "v9.Confirmation",
    "v9.Delivery",
    "v9.Handover",
    "v9.Known",
    "v9.MoveSigned",
];
/// The text of each version's files.
const SCHEMA: &[::weir_instance::Version<'static>] = &[
    v1::SCHEMA,
    v2::SCHEMA,
    v3::SCHEMA,
    v4::SCHEMA,
    v5::SCHEMA,
    v6::SCHEMA,
    v7::SCHEMA,
    v8::SCHEMA,
    v9::SCHEMA,
];
/// Holds `args` to the file of `name`, `v<N>.<Name>`, as weir's one
/// check does: every limit and format of the file, with the
/// version's own shared definitions, fetching nothing.
pub fn check(
    name: &str,
    args: &::serde_json::Value,
) -> ::std::result::Result<(), ::weir_instance::Refused> {
    ::weir_instance::check(SCHEMA, name, args)
}
/// Each event of each version: `<Name>` in the lowest version that
/// holds `<Name>`, and `V<N><Name>` in each later version `<N>`.
#[derive(Clone, Debug)]
pub enum Event {
    LaunchOffered(v1::LaunchOffered),
    LeaseTaken(v1::LeaseTaken),
    LiveControlAnswered(v1::LiveControlAnswered),
    LiveControlAsked(v1::LiveControlAsked),
    MoveAnswered(v1::MoveAnswered),
    MoveMade(v1::MoveMade),
    PlaceEnded(v1::PlaceEnded),
    PlaceLaunched(v1::PlaceLaunched),
    QuestionAnswered(v1::QuestionAnswered),
    QuestionAsked(v1::QuestionAsked),
    QuestionHeld(v1::QuestionHeld),
    QuestionHoldEnded(v1::QuestionHoldEnded),
    QuestionMovesChanged(v1::QuestionMovesChanged),
    QuestionWordsChanged(v1::QuestionWordsChanged),
    StageEnded(v1::StageEnded),
    StageStarted(v1::StageStarted),
    V2StageEnded(v2::StageEnded),
    V3PlaceLaunched(v3::PlaceLaunched),
    PlacePriorityChanged(v3::PlacePriorityChanged),
    RoomWaitBegan(v3::RoomWaitBegan),
    RoomWaitEnded(v3::RoomWaitEnded),
    Confirmation(v4::Confirmation),
    Delivery(v4::Delivery),
    Handover(v4::Handover),
    Known(v4::Known),
    LaunchDeclined(v5::LaunchDeclined),
    ReadingTaken(v6::ReadingTaken),
    V7LaunchOffered(v7::LaunchOffered),
    V8StageStarted(v8::StageStarted),
    V9Confirmation(v9::Confirmation),
    V9Delivery(v9::Delivery),
    V9Handover(v9::Handover),
    V9Known(v9::Known),
    MoveSigned(v9::MoveSigned),
}
impl ::std::convert::From<v1::LaunchOffered> for Event {
    fn from(event: v1::LaunchOffered) -> Self {
        Event::LaunchOffered(event)
    }
}
impl ::std::convert::From<v1::LeaseTaken> for Event {
    fn from(event: v1::LeaseTaken) -> Self {
        Event::LeaseTaken(event)
    }
}
impl ::std::convert::From<v1::LiveControlAnswered> for Event {
    fn from(event: v1::LiveControlAnswered) -> Self {
        Event::LiveControlAnswered(event)
    }
}
impl ::std::convert::From<v1::LiveControlAsked> for Event {
    fn from(event: v1::LiveControlAsked) -> Self {
        Event::LiveControlAsked(event)
    }
}
impl ::std::convert::From<v1::MoveAnswered> for Event {
    fn from(event: v1::MoveAnswered) -> Self {
        Event::MoveAnswered(event)
    }
}
impl ::std::convert::From<v1::MoveMade> for Event {
    fn from(event: v1::MoveMade) -> Self {
        Event::MoveMade(event)
    }
}
impl ::std::convert::From<v1::PlaceEnded> for Event {
    fn from(event: v1::PlaceEnded) -> Self {
        Event::PlaceEnded(event)
    }
}
impl ::std::convert::From<v1::PlaceLaunched> for Event {
    fn from(event: v1::PlaceLaunched) -> Self {
        Event::PlaceLaunched(event)
    }
}
impl ::std::convert::From<v1::QuestionAnswered> for Event {
    fn from(event: v1::QuestionAnswered) -> Self {
        Event::QuestionAnswered(event)
    }
}
impl ::std::convert::From<v1::QuestionAsked> for Event {
    fn from(event: v1::QuestionAsked) -> Self {
        Event::QuestionAsked(event)
    }
}
impl ::std::convert::From<v1::QuestionHeld> for Event {
    fn from(event: v1::QuestionHeld) -> Self {
        Event::QuestionHeld(event)
    }
}
impl ::std::convert::From<v1::QuestionHoldEnded> for Event {
    fn from(event: v1::QuestionHoldEnded) -> Self {
        Event::QuestionHoldEnded(event)
    }
}
impl ::std::convert::From<v1::QuestionMovesChanged> for Event {
    fn from(event: v1::QuestionMovesChanged) -> Self {
        Event::QuestionMovesChanged(event)
    }
}
impl ::std::convert::From<v1::QuestionWordsChanged> for Event {
    fn from(event: v1::QuestionWordsChanged) -> Self {
        Event::QuestionWordsChanged(event)
    }
}
impl ::std::convert::From<v1::StageEnded> for Event {
    fn from(event: v1::StageEnded) -> Self {
        Event::StageEnded(event)
    }
}
impl ::std::convert::From<v1::StageStarted> for Event {
    fn from(event: v1::StageStarted) -> Self {
        Event::StageStarted(event)
    }
}
impl ::std::convert::From<v2::StageEnded> for Event {
    fn from(event: v2::StageEnded) -> Self {
        Event::V2StageEnded(event)
    }
}
impl ::std::convert::From<v3::PlaceLaunched> for Event {
    fn from(event: v3::PlaceLaunched) -> Self {
        Event::V3PlaceLaunched(event)
    }
}
impl ::std::convert::From<v3::PlacePriorityChanged> for Event {
    fn from(event: v3::PlacePriorityChanged) -> Self {
        Event::PlacePriorityChanged(event)
    }
}
impl ::std::convert::From<v3::RoomWaitBegan> for Event {
    fn from(event: v3::RoomWaitBegan) -> Self {
        Event::RoomWaitBegan(event)
    }
}
impl ::std::convert::From<v3::RoomWaitEnded> for Event {
    fn from(event: v3::RoomWaitEnded) -> Self {
        Event::RoomWaitEnded(event)
    }
}
impl ::std::convert::From<v4::Confirmation> for Event {
    fn from(event: v4::Confirmation) -> Self {
        Event::Confirmation(event)
    }
}
impl ::std::convert::From<v4::Delivery> for Event {
    fn from(event: v4::Delivery) -> Self {
        Event::Delivery(event)
    }
}
impl ::std::convert::From<v4::Handover> for Event {
    fn from(event: v4::Handover) -> Self {
        Event::Handover(event)
    }
}
impl ::std::convert::From<v4::Known> for Event {
    fn from(event: v4::Known) -> Self {
        Event::Known(event)
    }
}
impl ::std::convert::From<v5::LaunchDeclined> for Event {
    fn from(event: v5::LaunchDeclined) -> Self {
        Event::LaunchDeclined(event)
    }
}
impl ::std::convert::From<v6::ReadingTaken> for Event {
    fn from(event: v6::ReadingTaken) -> Self {
        Event::ReadingTaken(event)
    }
}
impl ::std::convert::From<v7::LaunchOffered> for Event {
    fn from(event: v7::LaunchOffered) -> Self {
        Event::V7LaunchOffered(event)
    }
}
impl ::std::convert::From<v8::StageStarted> for Event {
    fn from(event: v8::StageStarted) -> Self {
        Event::V8StageStarted(event)
    }
}
impl ::std::convert::From<v9::Confirmation> for Event {
    fn from(event: v9::Confirmation) -> Self {
        Event::V9Confirmation(event)
    }
}
impl ::std::convert::From<v9::Delivery> for Event {
    fn from(event: v9::Delivery) -> Self {
        Event::V9Delivery(event)
    }
}
impl ::std::convert::From<v9::Handover> for Event {
    fn from(event: v9::Handover) -> Self {
        Event::V9Handover(event)
    }
}
impl ::std::convert::From<v9::Known> for Event {
    fn from(event: v9::Known) -> Self {
        Event::V9Known(event)
    }
}
impl ::std::convert::From<v9::MoveSigned> for Event {
    fn from(event: v9::MoveSigned) -> Self {
        Event::MoveSigned(event)
    }
}
impl Event {
    /// The name `v<N>.<Name>` of each event, by version and then by
    /// name.
    pub const NAMES: &'static [&'static str] = self::NAMES;
    /// The event's name, `v<N>.<Name>`.
    pub fn name(&self) -> &'static str {
        match self {
            Event::LaunchOffered(_) => "v1.LaunchOffered",
            Event::LeaseTaken(_) => "v1.LeaseTaken",
            Event::LiveControlAnswered(_) => "v1.LiveControlAnswered",
            Event::LiveControlAsked(_) => "v1.LiveControlAsked",
            Event::MoveAnswered(_) => "v1.MoveAnswered",
            Event::MoveMade(_) => "v1.MoveMade",
            Event::PlaceEnded(_) => "v1.PlaceEnded",
            Event::PlaceLaunched(_) => "v1.PlaceLaunched",
            Event::QuestionAnswered(_) => "v1.QuestionAnswered",
            Event::QuestionAsked(_) => "v1.QuestionAsked",
            Event::QuestionHeld(_) => "v1.QuestionHeld",
            Event::QuestionHoldEnded(_) => "v1.QuestionHoldEnded",
            Event::QuestionMovesChanged(_) => "v1.QuestionMovesChanged",
            Event::QuestionWordsChanged(_) => "v1.QuestionWordsChanged",
            Event::StageEnded(_) => "v1.StageEnded",
            Event::StageStarted(_) => "v1.StageStarted",
            Event::V2StageEnded(_) => "v2.StageEnded",
            Event::V3PlaceLaunched(_) => "v3.PlaceLaunched",
            Event::PlacePriorityChanged(_) => "v3.PlacePriorityChanged",
            Event::RoomWaitBegan(_) => "v3.RoomWaitBegan",
            Event::RoomWaitEnded(_) => "v3.RoomWaitEnded",
            Event::Confirmation(_) => "v4.Confirmation",
            Event::Delivery(_) => "v4.Delivery",
            Event::Handover(_) => "v4.Handover",
            Event::Known(_) => "v4.Known",
            Event::LaunchDeclined(_) => "v5.LaunchDeclined",
            Event::ReadingTaken(_) => "v6.ReadingTaken",
            Event::V7LaunchOffered(_) => "v7.LaunchOffered",
            Event::V8StageStarted(_) => "v8.StageStarted",
            Event::V9Confirmation(_) => "v9.Confirmation",
            Event::V9Delivery(_) => "v9.Delivery",
            Event::V9Handover(_) => "v9.Handover",
            Event::V9Known(_) => "v9.Known",
            Event::MoveSigned(_) => "v9.MoveSigned",
        }
    }
    /// The number of the event's version.
    pub fn version(&self) -> u32 {
        match self {
            Event::LaunchOffered(_) => 1,
            Event::LeaseTaken(_) => 1,
            Event::LiveControlAnswered(_) => 1,
            Event::LiveControlAsked(_) => 1,
            Event::MoveAnswered(_) => 1,
            Event::MoveMade(_) => 1,
            Event::PlaceEnded(_) => 1,
            Event::PlaceLaunched(_) => 1,
            Event::QuestionAnswered(_) => 1,
            Event::QuestionAsked(_) => 1,
            Event::QuestionHeld(_) => 1,
            Event::QuestionHoldEnded(_) => 1,
            Event::QuestionMovesChanged(_) => 1,
            Event::QuestionWordsChanged(_) => 1,
            Event::StageEnded(_) => 1,
            Event::StageStarted(_) => 1,
            Event::V2StageEnded(_) => 2,
            Event::V3PlaceLaunched(_) => 3,
            Event::PlacePriorityChanged(_) => 3,
            Event::RoomWaitBegan(_) => 3,
            Event::RoomWaitEnded(_) => 3,
            Event::Confirmation(_) => 4,
            Event::Delivery(_) => 4,
            Event::Handover(_) => 4,
            Event::Known(_) => 4,
            Event::LaunchDeclined(_) => 5,
            Event::ReadingTaken(_) => 6,
            Event::V7LaunchOffered(_) => 7,
            Event::V8StageStarted(_) => 8,
            Event::V9Confirmation(_) => 9,
            Event::V9Delivery(_) => 9,
            Event::V9Handover(_) => 9,
            Event::V9Known(_) => 9,
            Event::MoveSigned(_) => 9,
        }
    }
    /// The event's arguments, the JSON its type writes: null where
    /// its type could not write it, which its check refuses.
    pub fn args(&self) -> ::serde_json::Value {
        let written = match self {
            Event::LaunchOffered(event) => ::serde_json::to_value(event),
            Event::LeaseTaken(event) => ::serde_json::to_value(event),
            Event::LiveControlAnswered(event) => ::serde_json::to_value(event),
            Event::LiveControlAsked(event) => ::serde_json::to_value(event),
            Event::MoveAnswered(event) => ::serde_json::to_value(event),
            Event::MoveMade(event) => ::serde_json::to_value(event),
            Event::PlaceEnded(event) => ::serde_json::to_value(event),
            Event::PlaceLaunched(event) => ::serde_json::to_value(event),
            Event::QuestionAnswered(event) => ::serde_json::to_value(event),
            Event::QuestionAsked(event) => ::serde_json::to_value(event),
            Event::QuestionHeld(event) => ::serde_json::to_value(event),
            Event::QuestionHoldEnded(event) => ::serde_json::to_value(event),
            Event::QuestionMovesChanged(event) => ::serde_json::to_value(event),
            Event::QuestionWordsChanged(event) => ::serde_json::to_value(event),
            Event::StageEnded(event) => ::serde_json::to_value(event),
            Event::StageStarted(event) => ::serde_json::to_value(event),
            Event::V2StageEnded(event) => ::serde_json::to_value(event),
            Event::V3PlaceLaunched(event) => ::serde_json::to_value(event),
            Event::PlacePriorityChanged(event) => ::serde_json::to_value(event),
            Event::RoomWaitBegan(event) => ::serde_json::to_value(event),
            Event::RoomWaitEnded(event) => ::serde_json::to_value(event),
            Event::Confirmation(event) => ::serde_json::to_value(event),
            Event::Delivery(event) => ::serde_json::to_value(event),
            Event::Handover(event) => ::serde_json::to_value(event),
            Event::Known(event) => ::serde_json::to_value(event),
            Event::LaunchDeclined(event) => ::serde_json::to_value(event),
            Event::ReadingTaken(event) => ::serde_json::to_value(event),
            Event::V7LaunchOffered(event) => ::serde_json::to_value(event),
            Event::V8StageStarted(event) => ::serde_json::to_value(event),
            Event::V9Confirmation(event) => ::serde_json::to_value(event),
            Event::V9Delivery(event) => ::serde_json::to_value(event),
            Event::V9Handover(event) => ::serde_json::to_value(event),
            Event::V9Known(event) => ::serde_json::to_value(event),
            Event::MoveSigned(event) => ::serde_json::to_value(event),
        };
        written.unwrap_or(::serde_json::Value::Null)
    }
    /// Holds the event's arguments to its version.
    pub fn check(&self) -> ::std::result::Result<(), ::weir_instance::Refused> {
        self::check(self.name(), &self.args())
    }
    /// Reads the event of `name` from its arguments, only once they
    /// pass its check: a name of no event is refused, and so are
    /// arguments the check refuses, as it refuses them.
    pub fn read(
        name: &str,
        args: ::serde_json::Value,
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        self::check(name, &args)?;
        let unread = || ::weir_instance::Refused::Unread {
            name: name.to_string(),
        };
        match name {
            "v1.LaunchOffered" => {
                ::serde_json::from_value(args)
                    .map(Event::LaunchOffered)
                    .map_err(|_| unread())
            }
            "v1.LeaseTaken" => {
                ::serde_json::from_value(args)
                    .map(Event::LeaseTaken)
                    .map_err(|_| unread())
            }
            "v1.LiveControlAnswered" => {
                ::serde_json::from_value(args)
                    .map(Event::LiveControlAnswered)
                    .map_err(|_| unread())
            }
            "v1.LiveControlAsked" => {
                ::serde_json::from_value(args)
                    .map(Event::LiveControlAsked)
                    .map_err(|_| unread())
            }
            "v1.MoveAnswered" => {
                ::serde_json::from_value(args)
                    .map(Event::MoveAnswered)
                    .map_err(|_| unread())
            }
            "v1.MoveMade" => {
                ::serde_json::from_value(args).map(Event::MoveMade).map_err(|_| unread())
            }
            "v1.PlaceEnded" => {
                ::serde_json::from_value(args)
                    .map(Event::PlaceEnded)
                    .map_err(|_| unread())
            }
            "v1.PlaceLaunched" => {
                ::serde_json::from_value(args)
                    .map(Event::PlaceLaunched)
                    .map_err(|_| unread())
            }
            "v1.QuestionAnswered" => {
                ::serde_json::from_value(args)
                    .map(Event::QuestionAnswered)
                    .map_err(|_| unread())
            }
            "v1.QuestionAsked" => {
                ::serde_json::from_value(args)
                    .map(Event::QuestionAsked)
                    .map_err(|_| unread())
            }
            "v1.QuestionHeld" => {
                ::serde_json::from_value(args)
                    .map(Event::QuestionHeld)
                    .map_err(|_| unread())
            }
            "v1.QuestionHoldEnded" => {
                ::serde_json::from_value(args)
                    .map(Event::QuestionHoldEnded)
                    .map_err(|_| unread())
            }
            "v1.QuestionMovesChanged" => {
                ::serde_json::from_value(args)
                    .map(Event::QuestionMovesChanged)
                    .map_err(|_| unread())
            }
            "v1.QuestionWordsChanged" => {
                ::serde_json::from_value(args)
                    .map(Event::QuestionWordsChanged)
                    .map_err(|_| unread())
            }
            "v1.StageEnded" => {
                ::serde_json::from_value(args)
                    .map(Event::StageEnded)
                    .map_err(|_| unread())
            }
            "v1.StageStarted" => {
                ::serde_json::from_value(args)
                    .map(Event::StageStarted)
                    .map_err(|_| unread())
            }
            "v2.StageEnded" => {
                ::serde_json::from_value(args)
                    .map(Event::V2StageEnded)
                    .map_err(|_| unread())
            }
            "v3.PlaceLaunched" => {
                ::serde_json::from_value(args)
                    .map(Event::V3PlaceLaunched)
                    .map_err(|_| unread())
            }
            "v3.PlacePriorityChanged" => {
                ::serde_json::from_value(args)
                    .map(Event::PlacePriorityChanged)
                    .map_err(|_| unread())
            }
            "v3.RoomWaitBegan" => {
                ::serde_json::from_value(args)
                    .map(Event::RoomWaitBegan)
                    .map_err(|_| unread())
            }
            "v3.RoomWaitEnded" => {
                ::serde_json::from_value(args)
                    .map(Event::RoomWaitEnded)
                    .map_err(|_| unread())
            }
            "v4.Confirmation" => {
                ::serde_json::from_value(args)
                    .map(Event::Confirmation)
                    .map_err(|_| unread())
            }
            "v4.Delivery" => {
                ::serde_json::from_value(args).map(Event::Delivery).map_err(|_| unread())
            }
            "v4.Handover" => {
                ::serde_json::from_value(args).map(Event::Handover).map_err(|_| unread())
            }
            "v4.Known" => {
                ::serde_json::from_value(args).map(Event::Known).map_err(|_| unread())
            }
            "v5.LaunchDeclined" => {
                ::serde_json::from_value(args)
                    .map(Event::LaunchDeclined)
                    .map_err(|_| unread())
            }
            "v6.ReadingTaken" => {
                ::serde_json::from_value(args)
                    .map(Event::ReadingTaken)
                    .map_err(|_| unread())
            }
            "v7.LaunchOffered" => {
                ::serde_json::from_value(args)
                    .map(Event::V7LaunchOffered)
                    .map_err(|_| unread())
            }
            "v8.StageStarted" => {
                ::serde_json::from_value(args)
                    .map(Event::V8StageStarted)
                    .map_err(|_| unread())
            }
            "v9.Confirmation" => {
                ::serde_json::from_value(args)
                    .map(Event::V9Confirmation)
                    .map_err(|_| unread())
            }
            "v9.Delivery" => {
                ::serde_json::from_value(args)
                    .map(Event::V9Delivery)
                    .map_err(|_| unread())
            }
            "v9.Handover" => {
                ::serde_json::from_value(args)
                    .map(Event::V9Handover)
                    .map_err(|_| unread())
            }
            "v9.Known" => {
                ::serde_json::from_value(args).map(Event::V9Known).map_err(|_| unread())
            }
            "v9.MoveSigned" => {
                ::serde_json::from_value(args)
                    .map(Event::MoveSigned)
                    .map_err(|_| unread())
            }
            _ => {
                Err(::weir_instance::Refused::Unknown {
                    name: name.to_string(),
                })
            }
        }
    }
    /// LiveStore's input of the event, only once it passes its check.
    pub fn input(
        &self,
    ) -> ::std::result::Result<
        ::livestore_schema::EventInput,
        ::weir_instance::Refused,
    > {
        self.check()?;
        Ok(
            match self {
                Event::LaunchOffered(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::LeaseTaken(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::LiveControlAnswered(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::LiveControlAsked(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::MoveAnswered(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::MoveMade(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::PlaceEnded(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::PlaceLaunched(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::QuestionAnswered(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::QuestionAsked(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::QuestionHeld(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::QuestionHoldEnded(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::QuestionMovesChanged(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::QuestionWordsChanged(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::StageEnded(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::StageStarted(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::V2StageEnded(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::V3PlaceLaunched(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::PlacePriorityChanged(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::RoomWaitBegan(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::RoomWaitEnded(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::Confirmation(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::Delivery(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::Handover(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::Known(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::LaunchDeclined(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::ReadingTaken(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::V7LaunchOffered(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::V8StageStarted(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::V9Confirmation(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::V9Delivery(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::V9Handover(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::V9Known(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::MoveSigned(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
            },
        )
    }
}
impl ::std::cmp::PartialEq for Event {
    fn eq(&self, other: &Self) -> bool {
        self.name() == other.name() && self.args() == other.args()
    }
}
impl ::std::cmp::Eq for Event {}
impl ::serde::Serialize for Event {
    fn serialize<S: ::serde::Serializer>(
        &self,
        serializer: S,
    ) -> ::std::result::Result<S::Ok, S::Error> {
        use ::serde::ser::SerializeStruct;
        let mut form = serializer.serialize_struct("Event", 2)?;
        form.serialize_field("name", self.name())?;
        form.serialize_field("args", &self.args())?;
        form.end()
    }
}
impl<'de> ::serde::Deserialize<'de> for Event {
    fn deserialize<D: ::serde::Deserializer<'de>>(
        deserializer: D,
    ) -> ::std::result::Result<Self, D::Error> {
        #[derive(::serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Form {
            name: ::std::string::String,
            args: ::serde_json::Value,
        }
        let form = Form::deserialize(deserializer)?;
        Event::read(&form.name, form.args).map_err(::serde::de::Error::custom)
    }
}
