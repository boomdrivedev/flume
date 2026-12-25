// Written by `weir schema gen` from version 6 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///flume took an account's reading: the host, the pool and the account as the host's configuration names them, the account's program, each usage window its program reported, when flume took it, and the session that reported it, absent where the agent's record names none.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v6.ReadingTaken")]
#[serde(deny_unknown_fields)]
pub struct ReadingTaken {
    ///flume's account, as the host's configuration names it in its pool: a login of the program that flume's agents run on, and no Account of Boomdrive's.
    pub account: ::std::string::String,
    ///The host whose configuration names the account, as its `host.toml` names it.
    pub host: ::std::string::String,
    ///The pool that holds the account, as the host's configuration names it.
    pub pool: ::std::string::String,
    ///The agent program that the account runs, such as `claude`, which gives each window's name its meaning.
    pub program: ::std::string::String,
    ///The program's session that reported the windows.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session: ::std::option::Option<::std::string::String>,
    ///When flume took the reading, by the host's clock.
    pub taken_at: Time,
    ///Each usage window the program reported, in the order the program gave them.
    pub windows: ::std::vec::Vec<UsageWindow>,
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
///One usage window that an account's program reported: its name as the program gives it, how much of it is used in hundredths of a percent, and when it resets, absent where the program gave no reset.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct UsageWindow {
    ///The window's name, as the program gives it.
    pub name: ::std::string::String,
    ///When the window resets, as the program gave it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub resets_at: ::std::option::Option<Time>,
    ///How much of the window is used, in hundredths of a percent: 0 is none and 10000 is all of it.
    pub used: i64,
}
impl ::livestore_schema::SchemaType for Time {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for UsageWindow {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "name",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "resets_at",
                <::std::option::Option<Time> as ::livestore_schema::SchemaType>::schema(),
            ),
            ("used", <i64 as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 6,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"The definitions that version 6's events share.\",\n  \"$defs\": {\n    \"time\": {\n      \"description\": \"A moment, in RFC 3339 in UTC.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"usage_window\": {\n      \"description\": \"One usage window that an account's program reported: its name as the program gives it, how much of it is used in hundredths of a percent, and when it resets, absent where the program gave no reset.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"name\", \"used\"],\n      \"properties\": {\n        \"name\": {\n          \"description\": \"The window's name, as the program gives it.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 100\n        },\n        \"used\": {\n          \"description\": \"How much of the window is used, in hundredths of a percent: 0 is none and 10000 is all of it.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 10000\n        },\n        \"resets_at\": {\n          \"$ref\": \"#/$defs/time\",\n          \"description\": \"When the window resets, as the program gave it.\"\n        }\n      }\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "ReadingTaken",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"flume took an account's reading: the host, the pool and the account as the host's configuration names them, the account's program, each usage window its program reported, when flume took it, and the session that reported it, absent where the agent's record names none.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"host\", \"pool\", \"account\", \"program\", \"windows\", \"taken_at\"],\n  \"properties\": {\n    \"host\": {\n      \"description\": \"The host whose configuration names the account, as its `host.toml` names it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"pool\": {\n      \"description\": \"The pool that holds the account, as the host's configuration names it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"account\": {\n      \"description\": \"flume's account, as the host's configuration names it in its pool: a login of the program that flume's agents run on, and no Account of Boomdrive's.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"program\": {\n      \"description\": \"The agent program that the account runs, such as `claude`, which gives each window's name its meaning.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 64\n    },\n    \"windows\": {\n      \"description\": \"Each usage window the program reported, in the order the program gave them.\",\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"maxItems\": 16,\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/usage_window\"\n      }\n    },\n    \"taken_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When flume took the reading, by the host's clock.\"\n    },\n    \"session\": {\n      \"description\": \"The program's session that reported the windows.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    }\n  },\n  \"examples\": [\n    {\n      \"host\": \"hst-0123456789abcdef0123456789abcdef\",\n      \"pool\": \"work\",\n      \"account\": \"work-1\",\n      \"program\": \"claude\",\n      \"windows\": [\n        {\n          \"name\": \"five_hour\",\n          \"used\": 4200,\n          \"resets_at\": \"2026-12-12T14:00:00Z\"\n        },\n        {\n          \"name\": \"seven_day\",\n          \"used\": 9150,\n          \"resets_at\": \"2026-12-15T09:00:00Z\"\n        }\n      ],\n      \"taken_at\": \"2026-12-12T11:20:00Z\",\n      \"session\": \"0b5c3f1e-8d2a-4c6f-9e1b-7a3d5f9c2e84\"\n    },\n    {\n      \"host\": \"hst-0123456789abcdef0123456789abcdef\",\n      \"pool\": \"work\",\n      \"account\": \"work-2\",\n      \"program\": \"claude\",\n      \"windows\": [\n        {\n          \"name\": \"seven_day\",\n          \"used\": 2350\n        }\n      ],\n      \"taken_at\": \"2026-12-12T11:25:00Z\"\n    }\n  ]\n}\n",
        ),
    ],
};
