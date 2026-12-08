// Written by `weir schema gen` from version 3 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///A launch's id, as planning gives it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct LaunchId(pub ::std::string::String);
impl ::std::ops::Deref for LaunchId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<LaunchId> for ::std::string::String {
    fn from(value: LaunchId) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for LaunchId {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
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
    pub launch: LaunchId,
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
///A place was launched: its name, its kind's identity, its repository, its branch and base, when it was launched, the stream its agents run in and its priority at the launch. A place launches once, whoever launched it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v3.PlaceLaunched")]
#[serde(deny_unknown_fields)]
pub struct PlaceLaunched {
    pub base: ::std::string::String,
    ///The place's branch, or empty for a standing role's place, which works on no branch of its own.
    pub branch: ::std::string::String,
    ///The kind's identity as its source spells it, `<source>/<name>@<version>`.
    pub kind: ::std::string::String,
    ///The launch's time.
    pub launched_at: Time,
    pub lease: Lease,
    pub name: ::std::string::String,
    pub place: PlaceId,
    ///The place's priority at the launch. A higher priority starts first, and a priority may be below zero.
    pub priority: i64,
    ///The repository by its `owner/name` on its forge alone, or null where its clone has no forge origin.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub repository: ::std::option::Option<::std::string::String>,
    ///The name of the stream the place's agents run in, fixed at the launch.
    pub stream: ::std::string::String,
}
///A caller changed a place's priority: the new priority, and when flume took the change. flume commits it before it writes the change.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v3.PlacePriorityChanged")]
#[serde(deny_unknown_fields)]
pub struct PlacePriorityChanged {
    ///When flume took the change.
    pub changed_at: Time,
    pub lease: Lease,
    pub place: PlaceId,
    ///The place's new priority. A higher priority starts first, and a priority may be below zero.
    pub priority: i64,
}
///A stage of a place waits for room: the stage by its name, and when flume first read the wait. It holds neither the place's stream nor its priority, which are the place's, nor the stage's place among the stages that wait, which moves at every start. The write that leaves the stage waiting commits it first.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v3.RoomWaitBegan")]
#[serde(deny_unknown_fields)]
pub struct RoomWaitBegan {
    ///When flume first read the wait.
    pub began_at: Time,
    pub lease: Lease,
    pub place: PlaceId,
    ///The stage's name, unique within its place.
    pub stage: ::std::string::String,
}
///A stage of a place waits for room no more: the stage by its name, and when flume read the end. Its start, a hold on it, its place's end or any other write that takes it out of the wait ends it, and that write commits it first. A stage that waits again begins a new wait.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v3.RoomWaitEnded")]
#[serde(deny_unknown_fields)]
pub struct RoomWaitEnded {
    ///When flume read the end.
    pub ended_at: Time,
    pub lease: Lease,
    pub place: PlaceId,
    ///The stage's name, unique within its place.
    pub stage: ::std::string::String,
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
impl ::livestore_schema::SchemaType for LaunchId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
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
            ("launch", <LaunchId as ::livestore_schema::SchemaType>::schema()),
            ("number", <i64 as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for PlaceId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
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
    number: 3,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"The definitions that version 3's events share.\",\n  \"$defs\": {\n    \"place_id\": {\n      \"description\": \"A place's id in flume's store: the 32 hexadecimal digits of its launch's trace.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"launch_id\": {\n      \"description\": \"A launch's id, as planning gives it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"pattern\": \"^[A-Za-z0-9_-]+$\"\n    },\n    \"time\": {\n      \"description\": \"A moment, in RFC 3339 in UTC.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"lease\": {\n      \"description\": \"The launch and the number of the lease that a place runs under, or null for a place that no lease gave.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"launch\", \"number\"],\n      \"properties\": {\n        \"launch\": { \"$ref\": \"#/$defs/launch_id\" },\n        \"number\": { \"type\": \"integer\", \"minimum\": 1, \"maximum\": 9007199254740991 }\n      }\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "PlaceLaunched",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place was launched: its name, its kind's identity, its repository, its branch and base, when it was launched, the stream its agents run in and its priority at the launch. A place launches once, whoever launched it.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"lease\",\n    \"name\",\n    \"kind\",\n    \"repository\",\n    \"branch\",\n    \"base\",\n    \"launched_at\",\n    \"stream\",\n    \"priority\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease\"\n    },\n    \"name\": {\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"kind\": {\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 300,\n      \"description\": \"The kind's identity as its source spells it, `<source>/<name>@<version>`.\"\n    },\n    \"repository\": {\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 200,\n      \"pattern\": \"^[A-Za-z0-9][A-Za-z0-9_.-]*/[A-Za-z0-9_.-]+$\",\n      \"description\": \"The repository by its `owner/name` on its forge alone, or null where its clone has no forge origin.\"\n    },\n    \"branch\": {\n      \"type\": \"string\",\n      \"maxLength\": 300,\n      \"description\": \"The place's branch, or empty for a standing role's place, which works on no branch of its own.\"\n    },\n    \"base\": {\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 300\n    },\n    \"launched_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"The launch's time.\"\n    },\n    \"stream\": {\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"description\": \"The name of the stream the place's agents run in, fixed at the launch.\"\n    },\n    \"priority\": {\n      \"type\": \"integer\",\n      \"minimum\": -9007199254740991,\n      \"maximum\": 9007199254740991,\n      \"description\": \"The place's priority at the launch. A higher priority starts first, and a priority may be below zero.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"name\": \"store-drives\",\n      \"kind\": \"flume/fix@2\",\n      \"repository\": \"madswan/atlas\",\n      \"branch\": \"fix/store-drives\",\n      \"base\": \"main\",\n      \"launched_at\": \"2026-12-08T09:15:00Z\",\n      \"stream\": \"default\",\n      \"priority\": 0\n    },\n    {\n      \"place\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n      \"lease\": {\n        \"launch\": \"c0ffee00-1234-4abc-9def-0123456789ab\",\n        \"number\": 1\n      },\n      \"name\": \"keeps-a-store\",\n      \"kind\": \"madswan/change@5\",\n      \"repository\": null,\n      \"branch\": \"change/keeps-a-store\",\n      \"base\": \"bolt/stores\",\n      \"launched_at\": \"2026-12-08T09:20:00Z\",\n      \"stream\": \"work\",\n      \"priority\": 5\n    }\n  ]\n}\n",
        ),
        (
            "PlacePriorityChanged",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A caller changed a place's priority: the new priority, and when flume took the change. flume commits it before it writes the change.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"priority\", \"changed_at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease\"\n    },\n    \"priority\": {\n      \"type\": \"integer\",\n      \"minimum\": -9007199254740991,\n      \"maximum\": 9007199254740991,\n      \"description\": \"The place's new priority. A higher priority starts first, and a priority may be below zero.\"\n    },\n    \"changed_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When flume took the change.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"priority\": 7,\n      \"changed_at\": \"2026-12-08T09:30:00Z\"\n    },\n    {\n      \"place\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n      \"lease\": {\n        \"launch\": \"c0ffee00-1234-4abc-9def-0123456789ab\",\n        \"number\": 1\n      },\n      \"priority\": -2,\n      \"changed_at\": \"2026-12-08T09:35:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "RoomWaitBegan",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A stage of a place waits for room: the stage by its name, and when flume first read the wait. It holds neither the place's stream nor its priority, which are the place's, nor the stage's place among the stages that wait, which moves at every start. The write that leaves the stage waiting commits it first.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"stage\", \"began_at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease\"\n    },\n    \"stage\": {\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 300,\n      \"description\": \"The stage's name, unique within its place.\"\n    },\n    \"began_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When flume first read the wait.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"stage\": \"code\",\n      \"began_at\": \"2026-12-08T09:16:00Z\"\n    },\n    {\n      \"place\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n      \"lease\": {\n        \"launch\": \"c0ffee00-1234-4abc-9def-0123456789ab\",\n        \"number\": 1\n      },\n      \"stage\": \"verify\",\n      \"began_at\": \"2026-12-08T10:05:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "RoomWaitEnded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A stage of a place waits for room no more: the stage by its name, and when flume read the end. Its start, a hold on it, its place's end or any other write that takes it out of the wait ends it, and that write commits it first. A stage that waits again begins a new wait.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"stage\", \"ended_at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease\"\n    },\n    \"stage\": {\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 300,\n      \"description\": \"The stage's name, unique within its place.\"\n    },\n    \"ended_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When flume read the end.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"stage\": \"code\",\n      \"ended_at\": \"2026-12-08T09:40:00Z\"\n    },\n    {\n      \"place\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n      \"lease\": {\n        \"launch\": \"c0ffee00-1234-4abc-9def-0123456789ab\",\n        \"number\": 1\n      },\n      \"stage\": \"verify\",\n      \"ended_at\": \"2026-12-08T10:20:00Z\"\n    }\n  ]\n}\n",
        ),
    ],
};
