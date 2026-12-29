// Written by `weir schema gen` from version 1 of the store's schema. Do not edit it by hand.
#![allow(dead_code, missing_docs, clippy::all, clippy::pedantic, clippy::nursery)]
pub mod v1;
/// The number of each version of the schema, in order.
pub const VERSIONS: &[u32] = &[1];
/// The name `v<N>.<Name>` of each event or body, by version and
/// then by name.
pub const NAMES: &[&str] = &[
    "v1.AccountRead",
    "v1.AccountSpent",
    "v1.AgentLeft",
    "v1.AgentRead",
    "v1.AgentRecordFound",
    "v1.AgentRegistered",
    "v1.BranchKept",
    "v1.BranchReleased",
    "v1.CheckoutRegistered",
    "v1.CluesShown",
    "v1.ConversationProcessesRead",
    "v1.NotesLaunchEnded",
    "v1.NotesLaunchOwed",
    "v1.NotesRead",
    "v1.OriginAdded",
    "v1.PlaceRegistered",
    "v1.PlaceUnregistered",
    "v1.ProcessTrackingEnded",
    "v1.ProcessTrackingStarted",
    "v1.RepositoriesChanged",
    "v1.ScreenRead",
    "v1.SessionNamed",
    "v1.StageOrdered",
    "v1.StreamDrained",
    "v1.StreamPaused",
    "v1.StreamResumed",
    "v1.TerminalRecordChanged",
    "v1.TerminalRecordRemoved",
    "v1.TerminalUsed",
    "v1.WatchFinished",
    "v1.WatchStarted",
];
/// The text of each version's files.
const SCHEMA: &[::weir_instance::Version<'static>] = &[v1::SCHEMA];
/// Holds `args` to the file of `name`, `v<N>.<Name>`, as weir's one
/// check does: every limit and format of the file, with the
/// version's own shared definitions, fetching nothing.
pub fn check(
    name: &str,
    args: &::serde_json::Value,
) -> ::std::result::Result<(), ::weir_instance::Refused> {
    ::weir_instance::check(SCHEMA, name, args)
}
/// Builds the checker of `name`, `v<N>.<Name>`, as weir's one check
/// builds it: it holds any number of values to the file and builds
/// nothing more. The caller keeps it. A name of no event is refused.
pub fn checker(
    name: &str,
) -> ::std::result::Result<::weir_instance::Checker, ::weir_instance::Refused> {
    ::weir_instance::checker(SCHEMA, name)
}
/// The name `v<N>.<Name>` of each event marked skippable, by
/// version and then by name: a reader that does not know one of
/// these events may pass over it. Every other event is critical,
/// and a reader that does not know it stops at it.
pub const SKIPPABLE: &[&str] = &["v1.CluesShown", "v1.ScreenRead", "v1.SessionNamed"];
/// Each event of each version: `<Name>` in the lowest version that
/// holds `<Name>`, and `V<N><Name>` in each later version `<N>`.
#[derive(Clone, Debug)]
pub enum Event {
    AccountRead(v1::AccountRead),
    AccountSpent(v1::AccountSpent),
    AgentLeft(v1::AgentLeft),
    AgentRead(v1::AgentRead),
    AgentRecordFound(v1::AgentRecordFound),
    AgentRegistered(v1::AgentRegistered),
    BranchKept(v1::BranchKept),
    BranchReleased(v1::BranchReleased),
    CheckoutRegistered(v1::CheckoutRegistered),
    CluesShown(v1::CluesShown),
    ConversationProcessesRead(v1::ConversationProcessesRead),
    NotesLaunchEnded(v1::NotesLaunchEnded),
    NotesLaunchOwed(v1::NotesLaunchOwed),
    NotesRead(v1::NotesRead),
    OriginAdded(v1::OriginAdded),
    PlaceRegistered(v1::PlaceRegistered),
    PlaceUnregistered(v1::PlaceUnregistered),
    ProcessTrackingEnded(v1::ProcessTrackingEnded),
    ProcessTrackingStarted(v1::ProcessTrackingStarted),
    RepositoriesChanged(v1::RepositoriesChanged),
    ScreenRead(v1::ScreenRead),
    SessionNamed(v1::SessionNamed),
    StageOrdered(v1::StageOrdered),
    StreamDrained(v1::StreamDrained),
    StreamPaused(v1::StreamPaused),
    StreamResumed(v1::StreamResumed),
    TerminalRecordChanged(v1::TerminalRecordChanged),
    TerminalRecordRemoved(v1::TerminalRecordRemoved),
    TerminalUsed(v1::TerminalUsed),
    WatchFinished(v1::WatchFinished),
    WatchStarted(v1::WatchStarted),
}
impl ::std::convert::From<v1::AccountRead> for Event {
    fn from(event: v1::AccountRead) -> Self {
        Event::AccountRead(event)
    }
}
impl ::std::convert::From<v1::AccountSpent> for Event {
    fn from(event: v1::AccountSpent) -> Self {
        Event::AccountSpent(event)
    }
}
impl ::std::convert::From<v1::AgentLeft> for Event {
    fn from(event: v1::AgentLeft) -> Self {
        Event::AgentLeft(event)
    }
}
impl ::std::convert::From<v1::AgentRead> for Event {
    fn from(event: v1::AgentRead) -> Self {
        Event::AgentRead(event)
    }
}
impl ::std::convert::From<v1::AgentRecordFound> for Event {
    fn from(event: v1::AgentRecordFound) -> Self {
        Event::AgentRecordFound(event)
    }
}
impl ::std::convert::From<v1::AgentRegistered> for Event {
    fn from(event: v1::AgentRegistered) -> Self {
        Event::AgentRegistered(event)
    }
}
impl ::std::convert::From<v1::BranchKept> for Event {
    fn from(event: v1::BranchKept) -> Self {
        Event::BranchKept(event)
    }
}
impl ::std::convert::From<v1::BranchReleased> for Event {
    fn from(event: v1::BranchReleased) -> Self {
        Event::BranchReleased(event)
    }
}
impl ::std::convert::From<v1::CheckoutRegistered> for Event {
    fn from(event: v1::CheckoutRegistered) -> Self {
        Event::CheckoutRegistered(event)
    }
}
impl ::std::convert::From<v1::CluesShown> for Event {
    fn from(event: v1::CluesShown) -> Self {
        Event::CluesShown(event)
    }
}
impl ::std::convert::From<v1::ConversationProcessesRead> for Event {
    fn from(event: v1::ConversationProcessesRead) -> Self {
        Event::ConversationProcessesRead(event)
    }
}
impl ::std::convert::From<v1::NotesLaunchEnded> for Event {
    fn from(event: v1::NotesLaunchEnded) -> Self {
        Event::NotesLaunchEnded(event)
    }
}
impl ::std::convert::From<v1::NotesLaunchOwed> for Event {
    fn from(event: v1::NotesLaunchOwed) -> Self {
        Event::NotesLaunchOwed(event)
    }
}
impl ::std::convert::From<v1::NotesRead> for Event {
    fn from(event: v1::NotesRead) -> Self {
        Event::NotesRead(event)
    }
}
impl ::std::convert::From<v1::OriginAdded> for Event {
    fn from(event: v1::OriginAdded) -> Self {
        Event::OriginAdded(event)
    }
}
impl ::std::convert::From<v1::PlaceRegistered> for Event {
    fn from(event: v1::PlaceRegistered) -> Self {
        Event::PlaceRegistered(event)
    }
}
impl ::std::convert::From<v1::PlaceUnregistered> for Event {
    fn from(event: v1::PlaceUnregistered) -> Self {
        Event::PlaceUnregistered(event)
    }
}
impl ::std::convert::From<v1::ProcessTrackingEnded> for Event {
    fn from(event: v1::ProcessTrackingEnded) -> Self {
        Event::ProcessTrackingEnded(event)
    }
}
impl ::std::convert::From<v1::ProcessTrackingStarted> for Event {
    fn from(event: v1::ProcessTrackingStarted) -> Self {
        Event::ProcessTrackingStarted(event)
    }
}
impl ::std::convert::From<v1::RepositoriesChanged> for Event {
    fn from(event: v1::RepositoriesChanged) -> Self {
        Event::RepositoriesChanged(event)
    }
}
impl ::std::convert::From<v1::ScreenRead> for Event {
    fn from(event: v1::ScreenRead) -> Self {
        Event::ScreenRead(event)
    }
}
impl ::std::convert::From<v1::SessionNamed> for Event {
    fn from(event: v1::SessionNamed) -> Self {
        Event::SessionNamed(event)
    }
}
impl ::std::convert::From<v1::StageOrdered> for Event {
    fn from(event: v1::StageOrdered) -> Self {
        Event::StageOrdered(event)
    }
}
impl ::std::convert::From<v1::StreamDrained> for Event {
    fn from(event: v1::StreamDrained) -> Self {
        Event::StreamDrained(event)
    }
}
impl ::std::convert::From<v1::StreamPaused> for Event {
    fn from(event: v1::StreamPaused) -> Self {
        Event::StreamPaused(event)
    }
}
impl ::std::convert::From<v1::StreamResumed> for Event {
    fn from(event: v1::StreamResumed) -> Self {
        Event::StreamResumed(event)
    }
}
impl ::std::convert::From<v1::TerminalRecordChanged> for Event {
    fn from(event: v1::TerminalRecordChanged) -> Self {
        Event::TerminalRecordChanged(event)
    }
}
impl ::std::convert::From<v1::TerminalRecordRemoved> for Event {
    fn from(event: v1::TerminalRecordRemoved) -> Self {
        Event::TerminalRecordRemoved(event)
    }
}
impl ::std::convert::From<v1::TerminalUsed> for Event {
    fn from(event: v1::TerminalUsed) -> Self {
        Event::TerminalUsed(event)
    }
}
impl ::std::convert::From<v1::WatchFinished> for Event {
    fn from(event: v1::WatchFinished) -> Self {
        Event::WatchFinished(event)
    }
}
impl ::std::convert::From<v1::WatchStarted> for Event {
    fn from(event: v1::WatchStarted) -> Self {
        Event::WatchStarted(event)
    }
}
impl Event {
    /// The name `v<N>.<Name>` of each event, by version and then by
    /// name.
    pub const NAMES: &'static [&'static str] = self::NAMES;
    /// The event's name, `v<N>.<Name>`.
    pub fn name(&self) -> &'static str {
        match self {
            Event::AccountRead(_) => "v1.AccountRead",
            Event::AccountSpent(_) => "v1.AccountSpent",
            Event::AgentLeft(_) => "v1.AgentLeft",
            Event::AgentRead(_) => "v1.AgentRead",
            Event::AgentRecordFound(_) => "v1.AgentRecordFound",
            Event::AgentRegistered(_) => "v1.AgentRegistered",
            Event::BranchKept(_) => "v1.BranchKept",
            Event::BranchReleased(_) => "v1.BranchReleased",
            Event::CheckoutRegistered(_) => "v1.CheckoutRegistered",
            Event::CluesShown(_) => "v1.CluesShown",
            Event::ConversationProcessesRead(_) => "v1.ConversationProcessesRead",
            Event::NotesLaunchEnded(_) => "v1.NotesLaunchEnded",
            Event::NotesLaunchOwed(_) => "v1.NotesLaunchOwed",
            Event::NotesRead(_) => "v1.NotesRead",
            Event::OriginAdded(_) => "v1.OriginAdded",
            Event::PlaceRegistered(_) => "v1.PlaceRegistered",
            Event::PlaceUnregistered(_) => "v1.PlaceUnregistered",
            Event::ProcessTrackingEnded(_) => "v1.ProcessTrackingEnded",
            Event::ProcessTrackingStarted(_) => "v1.ProcessTrackingStarted",
            Event::RepositoriesChanged(_) => "v1.RepositoriesChanged",
            Event::ScreenRead(_) => "v1.ScreenRead",
            Event::SessionNamed(_) => "v1.SessionNamed",
            Event::StageOrdered(_) => "v1.StageOrdered",
            Event::StreamDrained(_) => "v1.StreamDrained",
            Event::StreamPaused(_) => "v1.StreamPaused",
            Event::StreamResumed(_) => "v1.StreamResumed",
            Event::TerminalRecordChanged(_) => "v1.TerminalRecordChanged",
            Event::TerminalRecordRemoved(_) => "v1.TerminalRecordRemoved",
            Event::TerminalUsed(_) => "v1.TerminalUsed",
            Event::WatchFinished(_) => "v1.WatchFinished",
            Event::WatchStarted(_) => "v1.WatchStarted",
        }
    }
    /// The number of the event's version.
    pub fn version(&self) -> u32 {
        match self {
            Event::AccountRead(_) => 1,
            Event::AccountSpent(_) => 1,
            Event::AgentLeft(_) => 1,
            Event::AgentRead(_) => 1,
            Event::AgentRecordFound(_) => 1,
            Event::AgentRegistered(_) => 1,
            Event::BranchKept(_) => 1,
            Event::BranchReleased(_) => 1,
            Event::CheckoutRegistered(_) => 1,
            Event::CluesShown(_) => 1,
            Event::ConversationProcessesRead(_) => 1,
            Event::NotesLaunchEnded(_) => 1,
            Event::NotesLaunchOwed(_) => 1,
            Event::NotesRead(_) => 1,
            Event::OriginAdded(_) => 1,
            Event::PlaceRegistered(_) => 1,
            Event::PlaceUnregistered(_) => 1,
            Event::ProcessTrackingEnded(_) => 1,
            Event::ProcessTrackingStarted(_) => 1,
            Event::RepositoriesChanged(_) => 1,
            Event::ScreenRead(_) => 1,
            Event::SessionNamed(_) => 1,
            Event::StageOrdered(_) => 1,
            Event::StreamDrained(_) => 1,
            Event::StreamPaused(_) => 1,
            Event::StreamResumed(_) => 1,
            Event::TerminalRecordChanged(_) => 1,
            Event::TerminalRecordRemoved(_) => 1,
            Event::TerminalUsed(_) => 1,
            Event::WatchFinished(_) => 1,
            Event::WatchStarted(_) => 1,
        }
    }
    /// The event's arguments, the JSON its type writes: null where
    /// its type could not write it, which its check refuses.
    pub fn args(&self) -> ::serde_json::Value {
        let written = match self {
            Event::AccountRead(event) => ::serde_json::to_value(event),
            Event::AccountSpent(event) => ::serde_json::to_value(event),
            Event::AgentLeft(event) => ::serde_json::to_value(event),
            Event::AgentRead(event) => ::serde_json::to_value(event),
            Event::AgentRecordFound(event) => ::serde_json::to_value(event),
            Event::AgentRegistered(event) => ::serde_json::to_value(event),
            Event::BranchKept(event) => ::serde_json::to_value(event),
            Event::BranchReleased(event) => ::serde_json::to_value(event),
            Event::CheckoutRegistered(event) => ::serde_json::to_value(event),
            Event::CluesShown(event) => ::serde_json::to_value(event),
            Event::ConversationProcessesRead(event) => ::serde_json::to_value(event),
            Event::NotesLaunchEnded(event) => ::serde_json::to_value(event),
            Event::NotesLaunchOwed(event) => ::serde_json::to_value(event),
            Event::NotesRead(event) => ::serde_json::to_value(event),
            Event::OriginAdded(event) => ::serde_json::to_value(event),
            Event::PlaceRegistered(event) => ::serde_json::to_value(event),
            Event::PlaceUnregistered(event) => ::serde_json::to_value(event),
            Event::ProcessTrackingEnded(event) => ::serde_json::to_value(event),
            Event::ProcessTrackingStarted(event) => ::serde_json::to_value(event),
            Event::RepositoriesChanged(event) => ::serde_json::to_value(event),
            Event::ScreenRead(event) => ::serde_json::to_value(event),
            Event::SessionNamed(event) => ::serde_json::to_value(event),
            Event::StageOrdered(event) => ::serde_json::to_value(event),
            Event::StreamDrained(event) => ::serde_json::to_value(event),
            Event::StreamPaused(event) => ::serde_json::to_value(event),
            Event::StreamResumed(event) => ::serde_json::to_value(event),
            Event::TerminalRecordChanged(event) => ::serde_json::to_value(event),
            Event::TerminalRecordRemoved(event) => ::serde_json::to_value(event),
            Event::TerminalUsed(event) => ::serde_json::to_value(event),
            Event::WatchFinished(event) => ::serde_json::to_value(event),
            Event::WatchStarted(event) => ::serde_json::to_value(event),
        };
        written.unwrap_or(::serde_json::Value::Null)
    }
    /// Holds the event's arguments to its version. A writer makes its
    /// event from JSON with `write`, which refuses a property that the
    /// version lacks and names its place. It builds a checker for
    /// this one event: for many events, call `check_by`.
    pub fn check(&self) -> ::std::result::Result<(), ::weir_instance::Refused> {
        self::check(self.name(), &self.args())
    }
    /// `check`, by the checker of the event's name that `checkers`
    /// hold.
    pub fn check_by(
        &self,
        checkers: &(impl ::weir_instance::Checkers + ?Sized),
    ) -> ::std::result::Result<(), ::weir_instance::Refused> {
        checkers.checker(self.name())?.check(&self.args())
    }
    /// Reads the event of `name`, which a store gave, from its
    /// arguments: leaves out each property that the event's version
    /// lacks, at any depth, and holds the rest to the version. A
    /// name of no event is refused, and so are arguments whose rest
    /// the check refuses, as it refuses it. A writer makes its event
    /// with `write`, which refuses a property that this read would
    /// leave out. It builds a checker for this one event: for many
    /// events, call `read_by`.
    pub fn read(
        name: &str,
        args: ::serde_json::Value,
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        let args = ::weir_instance::read(SCHEMA, name, args)?;
        Event::typed(name, args)
    }
    /// `read`, by the checker of `name` that `checkers` hold.
    pub fn read_by(
        name: &str,
        args: ::serde_json::Value,
        checkers: &(impl ::weir_instance::Checkers + ?Sized),
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        let args = checkers.checker(name)?.read(args)?;
        Event::typed(name, args)
    }
    /// Makes the event of `name`, which a tool means to write, from
    /// its arguments. It refuses a property that the event's version
    /// lacks, at any depth, naming the place of each, and then what
    /// the check refuses. It writes nothing. It builds a checker for
    /// this one event: for many events, call `write_by`.
    pub fn write(
        name: &str,
        args: ::serde_json::Value,
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        ::weir_instance::write(SCHEMA, name, &args)?;
        Event::typed(name, args)
    }
    /// `write`, by the checker of `name` that `checkers` hold.
    pub fn write_by(
        name: &str,
        args: ::serde_json::Value,
        checkers: &(impl ::weir_instance::Checkers + ?Sized),
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        checkers.checker(name)?.write(&args)?;
        Event::typed(name, args)
    }
    /// The event of `name` from arguments that its version takes.
    fn typed(
        name: &str,
        args: ::serde_json::Value,
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        let unread = || ::weir_instance::Refused::Unread {
            name: name.to_string(),
        };
        match name {
            "v1.AccountRead" => {
                ::serde_json::from_value(args)
                    .map(Event::AccountRead)
                    .map_err(|_| unread())
            }
            "v1.AccountSpent" => {
                ::serde_json::from_value(args)
                    .map(Event::AccountSpent)
                    .map_err(|_| unread())
            }
            "v1.AgentLeft" => {
                ::serde_json::from_value(args)
                    .map(Event::AgentLeft)
                    .map_err(|_| unread())
            }
            "v1.AgentRead" => {
                ::serde_json::from_value(args)
                    .map(Event::AgentRead)
                    .map_err(|_| unread())
            }
            "v1.AgentRecordFound" => {
                ::serde_json::from_value(args)
                    .map(Event::AgentRecordFound)
                    .map_err(|_| unread())
            }
            "v1.AgentRegistered" => {
                ::serde_json::from_value(args)
                    .map(Event::AgentRegistered)
                    .map_err(|_| unread())
            }
            "v1.BranchKept" => {
                ::serde_json::from_value(args)
                    .map(Event::BranchKept)
                    .map_err(|_| unread())
            }
            "v1.BranchReleased" => {
                ::serde_json::from_value(args)
                    .map(Event::BranchReleased)
                    .map_err(|_| unread())
            }
            "v1.CheckoutRegistered" => {
                ::serde_json::from_value(args)
                    .map(Event::CheckoutRegistered)
                    .map_err(|_| unread())
            }
            "v1.CluesShown" => {
                ::serde_json::from_value(args)
                    .map(Event::CluesShown)
                    .map_err(|_| unread())
            }
            "v1.ConversationProcessesRead" => {
                ::serde_json::from_value(args)
                    .map(Event::ConversationProcessesRead)
                    .map_err(|_| unread())
            }
            "v1.NotesLaunchEnded" => {
                ::serde_json::from_value(args)
                    .map(Event::NotesLaunchEnded)
                    .map_err(|_| unread())
            }
            "v1.NotesLaunchOwed" => {
                ::serde_json::from_value(args)
                    .map(Event::NotesLaunchOwed)
                    .map_err(|_| unread())
            }
            "v1.NotesRead" => {
                ::serde_json::from_value(args)
                    .map(Event::NotesRead)
                    .map_err(|_| unread())
            }
            "v1.OriginAdded" => {
                ::serde_json::from_value(args)
                    .map(Event::OriginAdded)
                    .map_err(|_| unread())
            }
            "v1.PlaceRegistered" => {
                ::serde_json::from_value(args)
                    .map(Event::PlaceRegistered)
                    .map_err(|_| unread())
            }
            "v1.PlaceUnregistered" => {
                ::serde_json::from_value(args)
                    .map(Event::PlaceUnregistered)
                    .map_err(|_| unread())
            }
            "v1.ProcessTrackingEnded" => {
                ::serde_json::from_value(args)
                    .map(Event::ProcessTrackingEnded)
                    .map_err(|_| unread())
            }
            "v1.ProcessTrackingStarted" => {
                ::serde_json::from_value(args)
                    .map(Event::ProcessTrackingStarted)
                    .map_err(|_| unread())
            }
            "v1.RepositoriesChanged" => {
                ::serde_json::from_value(args)
                    .map(Event::RepositoriesChanged)
                    .map_err(|_| unread())
            }
            "v1.ScreenRead" => {
                ::serde_json::from_value(args)
                    .map(Event::ScreenRead)
                    .map_err(|_| unread())
            }
            "v1.SessionNamed" => {
                ::serde_json::from_value(args)
                    .map(Event::SessionNamed)
                    .map_err(|_| unread())
            }
            "v1.StageOrdered" => {
                ::serde_json::from_value(args)
                    .map(Event::StageOrdered)
                    .map_err(|_| unread())
            }
            "v1.StreamDrained" => {
                ::serde_json::from_value(args)
                    .map(Event::StreamDrained)
                    .map_err(|_| unread())
            }
            "v1.StreamPaused" => {
                ::serde_json::from_value(args)
                    .map(Event::StreamPaused)
                    .map_err(|_| unread())
            }
            "v1.StreamResumed" => {
                ::serde_json::from_value(args)
                    .map(Event::StreamResumed)
                    .map_err(|_| unread())
            }
            "v1.TerminalRecordChanged" => {
                ::serde_json::from_value(args)
                    .map(Event::TerminalRecordChanged)
                    .map_err(|_| unread())
            }
            "v1.TerminalRecordRemoved" => {
                ::serde_json::from_value(args)
                    .map(Event::TerminalRecordRemoved)
                    .map_err(|_| unread())
            }
            "v1.TerminalUsed" => {
                ::serde_json::from_value(args)
                    .map(Event::TerminalUsed)
                    .map_err(|_| unread())
            }
            "v1.WatchFinished" => {
                ::serde_json::from_value(args)
                    .map(Event::WatchFinished)
                    .map_err(|_| unread())
            }
            "v1.WatchStarted" => {
                ::serde_json::from_value(args)
                    .map(Event::WatchStarted)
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
    /// It builds a checker for this one event: for many events, call
    /// `input_by`.
    pub fn input(
        &self,
    ) -> ::std::result::Result<
        ::livestore_schema::EventInput,
        ::weir_instance::Refused,
    > {
        self.check()?;
        Ok(self.unchecked())
    }
    /// `input`, by the checker of the event's name that `checkers`
    /// hold.
    pub fn input_by(
        &self,
        checkers: &(impl ::weir_instance::Checkers + ?Sized),
    ) -> ::std::result::Result<
        ::livestore_schema::EventInput,
        ::weir_instance::Refused,
    > {
        self.check_by(checkers)?;
        Ok(self.unchecked())
    }
    /// LiveStore's input of the event, which passed its check.
    fn unchecked(&self) -> ::livestore_schema::EventInput {
        match self {
            Event::AccountRead(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::AccountSpent(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::AgentLeft(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::AgentRead(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::AgentRecordFound(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::AgentRegistered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::BranchKept(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::BranchReleased(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::CheckoutRegistered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::CluesShown(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::ConversationProcessesRead(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::NotesLaunchEnded(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::NotesLaunchOwed(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::NotesRead(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::OriginAdded(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::PlaceRegistered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::PlaceUnregistered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::ProcessTrackingEnded(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::ProcessTrackingStarted(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::RepositoriesChanged(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::ScreenRead(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::SessionNamed(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::StageOrdered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::StreamDrained(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::StreamPaused(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::StreamResumed(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::TerminalRecordChanged(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::TerminalRecordRemoved(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::TerminalUsed(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::WatchFinished(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::WatchStarted(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
        }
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
