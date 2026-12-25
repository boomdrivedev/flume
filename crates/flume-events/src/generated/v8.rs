// Written by `weir schema gen` from version 8 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///The launch and the number of the lease that a place runs under, or null for a place that no lease gave.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Lease(pub ::std::option::Option<LeaseInner>);
impl ::std::ops::Deref for Lease {
    type Target = ::std::option::Option<LeaseInner>;
    fn deref(&self) -> &::std::option::Option<LeaseInner> {
        &self.0
    }
}
impl ::std::convert::From<Lease> for ::std::option::Option<LeaseInner> {
    fn from(value: Lease) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<LeaseInner>> for Lease {
    fn from(value: ::std::option::Option<LeaseInner>) -> Self {
        Self(value)
    }
}
///The launch and the number of the lease that a place runs under, or null for a place that no lease gave.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct LeaseInner {
    ///The lease's launch, by the id planning gives it.
    pub launch: ::std::string::String,
    pub number: i64,
}
///A place's id in flume's store: the 32 hexadecimal digits of its launch's trace.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct PlaceId(pub ::std::string::String);
impl ::std::ops::Deref for PlaceId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<PlaceId> for ::std::string::String {
    fn from(value: PlaceId) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for PlaceId {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A run's id: a UUID version 7, hyphenated and in lower case, which the start makes before flume opens the run's agent or runs its command.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct RunId(pub ::std::string::String);
impl ::std::ops::Deref for RunId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<RunId> for ::std::string::String {
    fn from(value: RunId) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for RunId {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A run of a place's stage started, with what it runs: the run's id, its stage by name, its number within the stage, when flume took the start, and whether the run runs an agent or its kind's command. The start commits it before flume opens the run's agent or runs its command.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v8.StageStarted")]
#[serde(deny_unknown_fields)]
pub struct StageStarted {
    pub lease: Lease,
    pub place: PlaceId,
    ///The run's number within its stage, from 1.
    pub run: i64,
    pub run_id: RunId,
    ///What the run runs: `agent`, the run's agent, or `command`, a command stage's run, which runs its kind's command in place of an agent.
    pub runs: StageStartedRuns,
    ///The stage's name, unique within its place.
    pub stage: ::std::string::String,
    ///When flume took the start.
    pub started_at: Time,
}
///What the run runs: `agent`, the run's agent, or `command`, a command stage's run, which runs its kind's command in place of an agent.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum StageStartedRuns {
    #[serde(rename = "agent")]
    Agent,
    #[serde(rename = "command")]
    Command,
}
///A moment, in RFC 3339 in UTC.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Time(pub ::std::string::String);
impl ::std::ops::Deref for Time {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Time> for ::std::string::String {
    fn from(value: Time) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Time {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::livestore_schema::SchemaType for Lease {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<LeaseInner> as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for LeaseInner {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "launch",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("number", <i64 as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for PlaceId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for RunId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for StageStartedRuns {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["agent", "command"])
    }
}
impl ::livestore_schema::SchemaType for Time {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 8,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"The definitions that version 8's events share.\",\n  \"$defs\": {\n    \"place_id\": {\n      \"description\": \"A place's id in flume's store: the 32 hexadecimal digits of its launch's trace.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"time\": {\n      \"description\": \"A moment, in RFC 3339 in UTC.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"lease\": {\n      \"description\": \"The launch and the number of the lease that a place runs under, or null for a place that no lease gave.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"launch\", \"number\"],\n      \"properties\": {\n        \"launch\": {\n          \"description\": \"The lease's launch, by the id planning gives it.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 64,\n          \"pattern\": \"^[A-Za-z0-9_-]+$\"\n        },\n        \"number\": { \"type\": \"integer\", \"minimum\": 1, \"maximum\": 9007199254740991 }\n      }\n    },\n    \"run_id\": {\n      \"description\": \"A run's id: a UUID version 7, hyphenated and in lower case, which the start makes before flume opens the run's agent or runs its command.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "StageStarted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run of a place's stage started, with what it runs: the run's id, its stage by name, its number within the stage, when flume took the start, and whether the run runs an agent or its kind's command. The start commits it before flume opens the run's agent or runs its command.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"run_id\", \"place\", \"lease\", \"stage\", \"run\", \"started_at\", \"runs\"],\n  \"properties\": {\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\"\n    },\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease\"\n    },\n    \"stage\": {\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 300,\n      \"description\": \"The stage's name, unique within its place.\"\n    },\n    \"run\": {\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991,\n      \"description\": \"The run's number within its stage, from 1.\"\n    },\n    \"started_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When flume took the start.\"\n    },\n    \"runs\": {\n      \"type\": \"string\",\n      \"enum\": [\"agent\", \"command\"],\n      \"description\": \"What the run runs: `agent`, the run's agent, or `command`, a command stage's run, which runs its kind's command in place of an agent.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"run_id\": \"019a7a3c-5e10-7a2b-8c4d-1e2f3a4b5c6d\",\n      \"place\": \"5d1f0b7e2c9a4e6b8f3a1c7d9e2b4f60\",\n      \"lease\": {\n        \"launch\": \"lch-c9f26e0fe1ecd1ac14e3eb77f6a53149\",\n        \"number\": 1\n      },\n      \"stage\": \"move\",\n      \"run\": 1,\n      \"started_at\": \"2026-11-12T14:31:00Z\",\n      \"runs\": \"command\"\n    },\n    {\n      \"run_id\": \"019a7a45-0f20-7b3c-9d5e-2f3a4b5c6d7e\",\n      \"place\": \"5d1f0b7e2c9a4e6b8f3a1c7d9e2b4f60\",\n      \"lease\": {\n        \"launch\": \"lch-c9f26e0fe1ecd1ac14e3eb77f6a53149\",\n        \"number\": 1\n      },\n      \"stage\": \"fix\",\n      \"run\": 1,\n      \"started_at\": \"2026-11-12T14:40:00Z\",\n      \"runs\": \"agent\"\n    }\n  ]\n}\n",
        ),
    ],
};
