// Written by `weir schema gen` from version 7 of the store's schema. Do not edit it by hand.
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
///A launch as planning gives it, with its parameters: its id, the lease's number and its expiry, the repository, the kind's identity, the place's name, the brief, the base, the stream, the priority, the intent, whether its submission is held, and the parameters for the kind's command stages.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v7.LaunchOffered")]
#[serde(deny_unknown_fields)]
pub struct LaunchOffered {
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub base: ::std::option::Option<::std::string::String>,
    pub brief: ::std::string::String,
    pub expires_at: Time,
    pub hold_submission: bool,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub intent: ::std::option::Option<::std::string::String>,
    pub kind: ::std::string::String,
    pub launch: LaunchId,
    pub lease: i64,
    pub name: ::std::string::String,
    ///The launch's parameters as text, which flume keeps byte for byte and hands to each of the kind's command stages that asks for them, and never reads or puts in a prompt; or null for a launch that gives none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub parameters: ::std::option::Option<::std::string::String>,
    pub priority: i64,
    pub repository: ::std::string::String,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub stream: ::std::option::Option<::std::string::String>,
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
impl ::livestore_schema::SchemaType for Time {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 7,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"The definitions that version 7's events share.\",\n  \"$defs\": {\n    \"launch_id\": {\n      \"description\": \"A launch's id, as planning gives it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"pattern\": \"^[A-Za-z0-9_-]+$\"\n    },\n    \"time\": {\n      \"description\": \"A moment, in RFC 3339 in UTC.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "LaunchOffered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A launch as planning gives it, with its parameters: its id, the lease's number and its expiry, the repository, the kind's identity, the place's name, the brief, the base, the stream, the priority, the intent, whether its submission is held, and the parameters for the kind's command stages.\",\n  \"x-permission\": \"boomdrive.launch.offer\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"launch\",\n    \"lease\",\n    \"expires_at\",\n    \"repository\",\n    \"kind\",\n    \"name\",\n    \"brief\",\n    \"base\",\n    \"stream\",\n    \"priority\",\n    \"intent\",\n    \"hold_submission\",\n    \"parameters\"\n  ],\n  \"properties\": {\n    \"launch\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id\"\n    },\n    \"lease\": {\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"expires_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    },\n    \"repository\": {\n      \"type\": \"string\",\n      \"maxLength\": 200,\n      \"pattern\": \"^[A-Za-z0-9][A-Za-z0-9_.-]*/[A-Za-z0-9_.-]+$\"\n    },\n    \"kind\": {\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 300\n    },\n    \"name\": {\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"brief\": {\n      \"type\": \"string\",\n      \"minLength\": 0,\n      \"maxLength\": 8000\n    },\n    \"base\": {\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 300\n    },\n    \"stream\": {\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 200\n    },\n    \"priority\": {\n      \"type\": \"integer\",\n      \"maximum\": 9007199254740991\n    },\n    \"intent\": {\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 200\n    },\n    \"hold_submission\": {\n      \"type\": \"boolean\"\n    },\n    \"parameters\": {\n      \"description\": \"The launch's parameters as text, which flume keeps byte for byte and hands to each of the kind's command stages that asks for them, and never reads or puts in a prompt; or null for a launch that gives none.\",\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 16384\n    }\n  },\n  \"examples\": [\n    {\n      \"launch\": \"lch-c9f26e0fe1ecd1ac14e3eb77f6a53149\",\n      \"lease\": 1,\n      \"expires_at\": \"2026-11-12T15:00:00Z\",\n      \"repository\": \"madswan/atlas\",\n      \"kind\": \"headwater/bump@1\",\n      \"name\": \"point-releases--20261112-1430--1\",\n      \"brief\": \"## zod v3.23.9\\n\\n- Fix a type error in z.object\\n\",\n      \"base\": null,\n      \"stream\": null,\n      \"priority\": 10,\n      \"intent\": null,\n      \"hold_submission\": false,\n      \"parameters\": \"{\\\"rule\\\":\\\"point-releases\\\",\\\"updates\\\":[{\\\"dependency\\\":\\\"pkg:npm/zod\\\",\\\"from\\\":\\\"3.23.8\\\",\\\"to\\\":\\\"3.23.9\\\",\\\"level\\\":\\\"patch\\\",\\\"move\\\":\\\"npm install zod@3.23.9\\\"}]}\"\n    },\n    {\n      \"launch\": \"lch-3f2a9c41d07e5b86a1c4e9f02d7b6a35\",\n      \"lease\": 1,\n      \"expires_at\": \"2026-12-03T10:30:00Z\",\n      \"repository\": \"madswan/atlas\",\n      \"kind\": \"flume/fix@1\",\n      \"name\": \"read-a-tab-as-the-width-3f2a9c\",\n      \"brief\": \"Read a tab as the width the user names.\",\n      \"base\": null,\n      \"stream\": null,\n      \"priority\": 0,\n      \"intent\": null,\n      \"hold_submission\": false,\n      \"parameters\": null\n    }\n  ]\n}\n",
        ),
    ],
};
