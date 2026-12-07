// Written by `weir schema gen` from version 1 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///flume host's capacity: the host's agents running, its bound and its room, and each of its streams.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.Capacity")]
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
///One stream of the host: its name, its priority, its agents running, its bound and its room.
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
        ])
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 1,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"The definitions that version 1's messages share.\",\n  \"$defs\": {\n    \"stream\": {\n      \"description\": \"One stream of the host: its name, its priority, its agents running, its bound and its room.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"name\", \"priority\", \"running\", \"bound\", \"room\"],\n      \"properties\": {\n        \"name\": {\n          \"description\": \"The stream's name, as the host's configuration declares it.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 64\n        },\n        \"priority\": {\n          \"description\": \"The stream's priority.\",\n          \"type\": \"integer\",\n          \"maximum\": 9007199254740991\n        },\n        \"running\": {\n          \"description\": \"The stream's agents running.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"bound\": {\n          \"description\": \"How many of the stream's agents may run at once, or null where the stream has no bound.\",\n          \"type\": [\"integer\", \"null\"],\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"room\": {\n          \"description\": \"How many more of the stream's agents may start: its bound less its agents running, 0 at the least, or null where the stream has no bound.\",\n          \"type\": [\"integer\", \"null\"],\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        }\n      }\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "Capacity",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"flume host's capacity: the host's agents running, its bound and its room, and each of its streams.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"running\", \"bound\", \"room\", \"streams\"],\n  \"properties\": {\n    \"running\": {\n      \"description\": \"The host's agents running.\",\n      \"type\": \"integer\",\n      \"minimum\": 0,\n      \"maximum\": 9007199254740991\n    },\n    \"bound\": {\n      \"description\": \"How many agents may run at once on the host, or null where the host has no bound.\",\n      \"type\": [\"integer\", \"null\"],\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"room\": {\n      \"description\": \"How many more agents may start on the host: its bound less its agents running, 0 at the least, or null where the host has no bound.\",\n      \"type\": [\"integer\", \"null\"],\n      \"minimum\": 0,\n      \"maximum\": 9007199254740991\n    },\n    \"streams\": {\n      \"description\": \"Each stream of the host.\",\n      \"type\": \"array\",\n      \"maxItems\": 16,\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/stream\"\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"running\": 3,\n      \"bound\": 4,\n      \"room\": 1,\n      \"streams\": [\n        {\n          \"name\": \"default\",\n          \"priority\": 0,\n          \"running\": 1,\n          \"bound\": null,\n          \"room\": null\n        },\n        {\n          \"name\": \"work\",\n          \"priority\": 10,\n          \"running\": 2,\n          \"bound\": 2,\n          \"room\": 0\n        }\n      ]\n    },\n    {\n      \"running\": 1,\n      \"bound\": null,\n      \"room\": null,\n      \"streams\": [\n        {\n          \"name\": \"default\",\n          \"priority\": 0,\n          \"running\": 1,\n          \"bound\": null,\n          \"room\": null\n        }\n      ]\n    }\n  ]\n}\n",
        ),
    ],
};
