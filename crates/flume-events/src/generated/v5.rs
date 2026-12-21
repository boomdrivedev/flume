// Written by `weir schema gen` from version 5 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///A host declined a launch's offer at a lease's number: the launch, the lease's number, the host, the first thing it lacks, flume's words for why, and when. It names no place.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v5.LaunchDeclined")]
#[serde(deny_unknown_fields)]
pub struct LaunchDeclined {
    ///When the host declined it.
    pub at: Time,
    ///The host that declined, as its `host.toml` names it.
    pub host: ::std::string::String,
    ///The first thing the host lacks to take the launch: its clone of the repository, a kind it can run, a stream it can run, or room in the stream.
    pub lack: LaunchDeclinedLack,
    pub launch: LaunchId,
    ///The number of the lease whose offer the host declined.
    pub lease: i64,
    ///flume's words for why the host cannot take the launch.
    pub words: ::std::string::String,
}
///The first thing the host lacks to take the launch: its clone of the repository, a kind it can run, a stream it can run, or room in the stream.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum LaunchDeclinedLack {
    #[serde(rename = "repository")]
    Repository,
    #[serde(rename = "kind")]
    Kind,
    #[serde(rename = "stream")]
    Stream,
    #[serde(rename = "room")]
    Room,
}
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
impl ::livestore_schema::SchemaType for LaunchDeclinedLack {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "repository",
            "kind",
            "stream",
            "room",
        ])
    }
}
impl ::livestore_schema::SchemaType for LaunchId {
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
    number: 5,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"The definitions that version 5's events share.\",\n  \"$defs\": {\n    \"launch_id\": {\n      \"description\": \"A launch's id, as planning gives it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"pattern\": \"^[A-Za-z0-9_-]+$\"\n    },\n    \"time\": {\n      \"description\": \"A moment, in RFC 3339 in UTC.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "LaunchDeclined",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A host declined a launch's offer at a lease's number: the launch, the lease's number, the host, the first thing it lacks, flume's words for why, and when. It names no place.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"launch\", \"lease\", \"host\", \"lack\", \"words\", \"at\"],\n  \"properties\": {\n    \"launch\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id\"\n    },\n    \"lease\": {\n      \"description\": \"The number of the lease whose offer the host declined.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"host\": {\n      \"description\": \"The host that declined, as its `host.toml` names it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"lack\": {\n      \"description\": \"The first thing the host lacks to take the launch: its clone of the repository, a kind it can run, a stream it can run, or room in the stream.\",\n      \"type\": \"string\",\n      \"enum\": [\"repository\", \"kind\", \"stream\", \"room\"]\n    },\n    \"words\": {\n      \"description\": \"flume's words for why the host cannot take the launch.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 1000\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When the host declined it.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"launch\": \"c0ffee00-1234-4abc-9def-0123456789ab\",\n      \"lease\": 1,\n      \"host\": \"hst-0123456789abcdef0123456789abcdef\",\n      \"lack\": \"repository\",\n      \"words\": \"this host keeps no clone of madswan/atlas\",\n      \"at\": \"2026-12-11T09:16:00Z\"\n    },\n    {\n      \"launch\": \"c0ffee00-1234-4abc-9def-0123456789ab\",\n      \"lease\": 2,\n      \"host\": \"hst-fedcba9876543210fedcba9876543210\",\n      \"lack\": \"room\",\n      \"words\": \"a stage waits for room in the stream work\",\n      \"at\": \"2026-12-11T09:46:00Z\"\n    }\n  ]\n}\n",
        ),
    ],
};
