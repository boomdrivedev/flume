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
    "v1.Capacity",
    "v2.Drives",
    "v2.Repositories",
    "v3.DriveRepositories",
    "v4.Capacity",
    "v4.Spoken",
    "v5.Versions",
    "v6.DriveFollows",
    "v7.DriveFollows",
    "v8.DrivePhases",
    "v8.Drives",
    "v9.Kinds",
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
pub const SKIPPABLE: &[&str] = &[];
/// Each event of each version: `<Name>` in the lowest version that
/// holds `<Name>`, and `V<N><Name>` in each later version `<N>`.
#[derive(Clone, Debug)]
pub enum Event {
    Capacity(v1::Capacity),
    Drives(v2::Drives),
    Repositories(v2::Repositories),
    DriveRepositories(v3::DriveRepositories),
    V4Capacity(v4::Capacity),
    Spoken(v4::Spoken),
    Versions(v5::Versions),
    DriveFollows(v6::DriveFollows),
    V7DriveFollows(v7::DriveFollows),
    DrivePhases(v8::DrivePhases),
    V8Drives(v8::Drives),
    Kinds(v9::Kinds),
}
impl ::std::convert::From<v1::Capacity> for Event {
    fn from(event: v1::Capacity) -> Self {
        Event::Capacity(event)
    }
}
impl ::std::convert::From<v2::Drives> for Event {
    fn from(event: v2::Drives) -> Self {
        Event::Drives(event)
    }
}
impl ::std::convert::From<v2::Repositories> for Event {
    fn from(event: v2::Repositories) -> Self {
        Event::Repositories(event)
    }
}
impl ::std::convert::From<v3::DriveRepositories> for Event {
    fn from(event: v3::DriveRepositories) -> Self {
        Event::DriveRepositories(event)
    }
}
impl ::std::convert::From<v4::Capacity> for Event {
    fn from(event: v4::Capacity) -> Self {
        Event::V4Capacity(event)
    }
}
impl ::std::convert::From<v4::Spoken> for Event {
    fn from(event: v4::Spoken) -> Self {
        Event::Spoken(event)
    }
}
impl ::std::convert::From<v5::Versions> for Event {
    fn from(event: v5::Versions) -> Self {
        Event::Versions(event)
    }
}
impl ::std::convert::From<v6::DriveFollows> for Event {
    fn from(event: v6::DriveFollows) -> Self {
        Event::DriveFollows(event)
    }
}
impl ::std::convert::From<v7::DriveFollows> for Event {
    fn from(event: v7::DriveFollows) -> Self {
        Event::V7DriveFollows(event)
    }
}
impl ::std::convert::From<v8::DrivePhases> for Event {
    fn from(event: v8::DrivePhases) -> Self {
        Event::DrivePhases(event)
    }
}
impl ::std::convert::From<v8::Drives> for Event {
    fn from(event: v8::Drives) -> Self {
        Event::V8Drives(event)
    }
}
impl ::std::convert::From<v9::Kinds> for Event {
    fn from(event: v9::Kinds) -> Self {
        Event::Kinds(event)
    }
}
impl Event {
    /// The name `v<N>.<Name>` of each event, by version and then by
    /// name.
    pub const NAMES: &'static [&'static str] = self::NAMES;
    /// The event's name, `v<N>.<Name>`.
    pub fn name(&self) -> &'static str {
        match self {
            Event::Capacity(_) => "v1.Capacity",
            Event::Drives(_) => "v2.Drives",
            Event::Repositories(_) => "v2.Repositories",
            Event::DriveRepositories(_) => "v3.DriveRepositories",
            Event::V4Capacity(_) => "v4.Capacity",
            Event::Spoken(_) => "v4.Spoken",
            Event::Versions(_) => "v5.Versions",
            Event::DriveFollows(_) => "v6.DriveFollows",
            Event::V7DriveFollows(_) => "v7.DriveFollows",
            Event::DrivePhases(_) => "v8.DrivePhases",
            Event::V8Drives(_) => "v8.Drives",
            Event::Kinds(_) => "v9.Kinds",
        }
    }
    /// The number of the event's version.
    pub fn version(&self) -> u32 {
        match self {
            Event::Capacity(_) => 1,
            Event::Drives(_) => 2,
            Event::Repositories(_) => 2,
            Event::DriveRepositories(_) => 3,
            Event::V4Capacity(_) => 4,
            Event::Spoken(_) => 4,
            Event::Versions(_) => 5,
            Event::DriveFollows(_) => 6,
            Event::V7DriveFollows(_) => 7,
            Event::DrivePhases(_) => 8,
            Event::V8Drives(_) => 8,
            Event::Kinds(_) => 9,
        }
    }
    /// The event's arguments, the JSON its type writes: null where
    /// its type could not write it, which its check refuses.
    pub fn args(&self) -> ::serde_json::Value {
        let written = match self {
            Event::Capacity(event) => ::serde_json::to_value(event),
            Event::Drives(event) => ::serde_json::to_value(event),
            Event::Repositories(event) => ::serde_json::to_value(event),
            Event::DriveRepositories(event) => ::serde_json::to_value(event),
            Event::V4Capacity(event) => ::serde_json::to_value(event),
            Event::Spoken(event) => ::serde_json::to_value(event),
            Event::Versions(event) => ::serde_json::to_value(event),
            Event::DriveFollows(event) => ::serde_json::to_value(event),
            Event::V7DriveFollows(event) => ::serde_json::to_value(event),
            Event::DrivePhases(event) => ::serde_json::to_value(event),
            Event::V8Drives(event) => ::serde_json::to_value(event),
            Event::Kinds(event) => ::serde_json::to_value(event),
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
            "v1.Capacity" => {
                ::serde_json::from_value(args).map(Event::Capacity).map_err(|_| unread())
            }
            "v2.Drives" => {
                ::serde_json::from_value(args).map(Event::Drives).map_err(|_| unread())
            }
            "v2.Repositories" => {
                ::serde_json::from_value(args)
                    .map(Event::Repositories)
                    .map_err(|_| unread())
            }
            "v3.DriveRepositories" => {
                ::serde_json::from_value(args)
                    .map(Event::DriveRepositories)
                    .map_err(|_| unread())
            }
            "v4.Capacity" => {
                ::serde_json::from_value(args)
                    .map(Event::V4Capacity)
                    .map_err(|_| unread())
            }
            "v4.Spoken" => {
                ::serde_json::from_value(args).map(Event::Spoken).map_err(|_| unread())
            }
            "v5.Versions" => {
                ::serde_json::from_value(args).map(Event::Versions).map_err(|_| unread())
            }
            "v6.DriveFollows" => {
                ::serde_json::from_value(args)
                    .map(Event::DriveFollows)
                    .map_err(|_| unread())
            }
            "v7.DriveFollows" => {
                ::serde_json::from_value(args)
                    .map(Event::V7DriveFollows)
                    .map_err(|_| unread())
            }
            "v8.DrivePhases" => {
                ::serde_json::from_value(args)
                    .map(Event::DrivePhases)
                    .map_err(|_| unread())
            }
            "v8.Drives" => {
                ::serde_json::from_value(args).map(Event::V8Drives).map_err(|_| unread())
            }
            "v9.Kinds" => {
                ::serde_json::from_value(args).map(Event::Kinds).map_err(|_| unread())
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
            Event::Capacity(event) => ::livestore_schema::EventInput::from(event.clone()),
            Event::Drives(event) => ::livestore_schema::EventInput::from(event.clone()),
            Event::Repositories(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::DriveRepositories(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V4Capacity(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::Spoken(event) => ::livestore_schema::EventInput::from(event.clone()),
            Event::Versions(event) => ::livestore_schema::EventInput::from(event.clone()),
            Event::DriveFollows(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V7DriveFollows(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::DrivePhases(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V8Drives(event) => ::livestore_schema::EventInput::from(event.clone()),
            Event::Kinds(event) => ::livestore_schema::EventInput::from(event.clone()),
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
