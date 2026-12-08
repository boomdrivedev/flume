// Written by `weir schema gen` from version 4 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///flume host's capacity, as the account sees it: the host's agents running, its bound and its room, and each of its streams with the account's stages that wait for room in it, in the order flume starts them.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v4.Capacity")]
#[serde(deny_unknown_fields)]
pub struct Capacity {
    ///How many agents may run at once on the host, or null where the host has no bound.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub bound: ::std::option::Option<i64>,
    ///How many more agents may start on the host: its bound less its agents running, 0 at the least, or null where the host has no bound.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub room: ::std::option::Option<i64>,
    ///The host's agents running.
    pub running: i64,
    ///Each stream of the host.
    pub streams: ::std::vec::Vec<Stream>,
}
///The versions of the socket that the cloud speaks, which the cloud sends on the account's socket when it opens, naming each version it speaks. flume host takes the list as a set.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v4.Spoken")]
#[serde(deny_unknown_fields)]
pub struct Spoken {
    ///Each version of the socket that the cloud speaks.
    pub versions: ::std::vec::Vec<i64>,
}
///One stream of the host: its name, its priority, its agents running, its bound and its room, and the account's stages that wait for room in it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Stream {
    ///How many of the stream's agents may run at once, or null where the stream has no bound.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub bound: ::std::option::Option<i64>,
    ///The stream's name, as the host's configuration declares it.
    pub name: ::std::string::String,
    ///The stream's priority.
    pub priority: i64,
    ///How many more of the stream's agents may start: its bound less its agents running, 0 at the least, or null where the stream has no bound.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub room: ::std::option::Option<i64>,
    ///The stream's agents running.
    pub running: i64,
    ///The account's stages that wait for room in the stream, in the order flume starts them, the first 64 of them at most. A stage of a drive that is not the account's counts in the line of each stage behind it, and is never named.
    pub waiting: ::std::vec::Vec<WaitingStage>,
}
///One of the account's stages that wait for room: its place, its stage, its place in line in its stream and the room it lacks.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct WaitingStage {
    ///The room it lacks: the host's, its stream's, the room its stream's other labels hold reserved past its label's share, or its pool's.
    pub lacks: WaitingStageLacks,
    ///Its place in line in its stream: one more than the stages that wait before it there, of any drive or of none.
    pub line: i64,
    ///Its place's id in flume's store: the 32 hexadecimal digits of its launch's trace.
    pub place: ::std::string::String,
    ///The stage's name, unique within its place.
    pub stage: ::std::string::String,
}
///The room it lacks: the host's, its stream's, the room its stream's other labels hold reserved past its label's share, or its pool's.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum WaitingStageLacks {
    #[serde(rename = "host")]
    Host,
    #[serde(rename = "stream")]
    Stream,
    #[serde(rename = "label")]
    Label,
    #[serde(rename = "pool")]
    Pool,
}
impl ::livestore_schema::SchemaType for Stream {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "bound",
                <::std::option::Option<i64> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "name",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("priority", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "room",
                <::std::option::Option<i64> as ::livestore_schema::SchemaType>::schema(),
            ),
            ("running", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "waiting",
                <::std::vec::Vec<
                    WaitingStage,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for WaitingStage {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("lacks", <WaitingStageLacks as ::livestore_schema::SchemaType>::schema()),
            ("line", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "place",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "stage",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for WaitingStageLacks {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["host", "stream", "label", "pool"])
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 4,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"The definitions that version 4's messages share: version 1's stream, with the account's stages that wait for room in it.\",\n  \"$defs\": {\n    \"stream\": {\n      \"description\": \"One stream of the host: its name, its priority, its agents running, its bound and its room, and the account's stages that wait for room in it.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"name\", \"priority\", \"running\", \"bound\", \"room\", \"waiting\"],\n      \"properties\": {\n        \"name\": {\n          \"description\": \"The stream's name, as the host's configuration declares it.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 64\n        },\n        \"priority\": {\n          \"description\": \"The stream's priority.\",\n          \"type\": \"integer\",\n          \"maximum\": 9007199254740991\n        },\n        \"running\": {\n          \"description\": \"The stream's agents running.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"bound\": {\n          \"description\": \"How many of the stream's agents may run at once, or null where the stream has no bound.\",\n          \"type\": [\"integer\", \"null\"],\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"room\": {\n          \"description\": \"How many more of the stream's agents may start: its bound less its agents running, 0 at the least, or null where the stream has no bound.\",\n          \"type\": [\"integer\", \"null\"],\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"waiting\": {\n          \"description\": \"The account's stages that wait for room in the stream, in the order flume starts them, the first 64 of them at most. A stage of a drive that is not the account's counts in the line of each stage behind it, and is never named.\",\n          \"type\": \"array\",\n          \"maxItems\": 64,\n          \"items\": {\n            \"$ref\": \"#/$defs/waiting_stage\"\n          }\n        }\n      }\n    },\n    \"waiting_stage\": {\n      \"description\": \"One of the account's stages that wait for room: its place, its stage, its place in line in its stream and the room it lacks.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"place\", \"stage\", \"line\", \"lacks\"],\n      \"properties\": {\n        \"place\": {\n          \"description\": \"Its place's id in flume's store: the 32 hexadecimal digits of its launch's trace.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[0-9a-f]{32}$\"\n        },\n        \"stage\": {\n          \"description\": \"The stage's name, unique within its place.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 300\n        },\n        \"line\": {\n          \"description\": \"Its place in line in its stream: one more than the stages that wait before it there, of any drive or of none.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"lacks\": {\n          \"description\": \"The room it lacks: the host's, its stream's, the room its stream's other labels hold reserved past its label's share, or its pool's.\",\n          \"type\": \"string\",\n          \"enum\": [\"host\", \"stream\", \"label\", \"pool\"]\n        }\n      }\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "Capacity",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"flume host's capacity, as the account sees it: the host's agents running, its bound and its room, and each of its streams with the account's stages that wait for room in it, in the order flume starts them.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"running\", \"bound\", \"room\", \"streams\"],\n  \"properties\": {\n    \"running\": {\n      \"description\": \"The host's agents running.\",\n      \"type\": \"integer\",\n      \"minimum\": 0,\n      \"maximum\": 9007199254740991\n    },\n    \"bound\": {\n      \"description\": \"How many agents may run at once on the host, or null where the host has no bound.\",\n      \"type\": [\"integer\", \"null\"],\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"room\": {\n      \"description\": \"How many more agents may start on the host: its bound less its agents running, 0 at the least, or null where the host has no bound.\",\n      \"type\": [\"integer\", \"null\"],\n      \"minimum\": 0,\n      \"maximum\": 9007199254740991\n    },\n    \"streams\": {\n      \"description\": \"Each stream of the host.\",\n      \"type\": \"array\",\n      \"maxItems\": 16,\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/stream\"\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"running\": 3,\n      \"bound\": 4,\n      \"room\": 1,\n      \"streams\": [\n        {\n          \"name\": \"default\",\n          \"priority\": 0,\n          \"running\": 1,\n          \"bound\": null,\n          \"room\": null,\n          \"waiting\": []\n        },\n        {\n          \"name\": \"work\",\n          \"priority\": 10,\n          \"running\": 2,\n          \"bound\": 2,\n          \"room\": 0,\n          \"waiting\": []\n        }\n      ]\n    },\n    {\n      \"running\": 4,\n      \"bound\": 4,\n      \"room\": 0,\n      \"streams\": [\n        {\n          \"name\": \"work\",\n          \"priority\": 10,\n          \"running\": 4,\n          \"bound\": null,\n          \"room\": null,\n          \"waiting\": [\n            {\n              \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n              \"stage\": \"code\",\n              \"line\": 1,\n              \"lacks\": \"host\"\n            },\n            {\n              \"place\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n              \"stage\": \"design\",\n              \"line\": 2,\n              \"lacks\": \"stream\"\n            },\n            {\n              \"place\": \"a3ce929d0e0e47364bf92f3577b34da6\",\n              \"stage\": \"verify\",\n              \"line\": 4,\n              \"lacks\": \"label\"\n            },\n            {\n              \"place\": \"8448eb211c80319c0af7651916cd43dd\",\n              \"stage\": \"plan\",\n              \"line\": 5,\n              \"lacks\": \"pool\"\n            }\n          ]\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "Spoken",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The versions of the socket that the cloud speaks, which the cloud sends on the account's socket when it opens, naming each version it speaks. flume host takes the list as a set.\",\n  \"x-permission\": \"boomdrive.account.write\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"versions\"],\n  \"properties\": {\n    \"versions\": {\n      \"description\": \"Each version of the socket that the cloud speaks.\",\n      \"type\": \"array\",\n      \"maxItems\": 64,\n      \"items\": {\n        \"description\": \"A version of the socket, by its number.\",\n        \"type\": \"integer\",\n        \"minimum\": 1,\n        \"maximum\": 9007199254740991\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"versions\": [1, 2, 3, 4]\n    }\n  ]\n}\n",
        ),
    ],
};
