// Written by `weir schema gen` from version 5 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///One tool that the host runs: its name and its version.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Tool {
    ///The tool's name: lowercase letters, digits and `-`, a letter or a digit first.
    pub name: ::std::string::String,
    pub version: Version,
}
///A version as its tool names it: a digit first, then letters, digits, `.`, `+`, `_` and `-`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Version(pub ::std::string::String);
impl ::std::ops::Deref for Version {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Version> for ::std::string::String {
    fn from(value: Version) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Version {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///The versions that the host runs: the Boomdrive set's version, and each tool's version, flume's among them.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v5.Versions")]
#[serde(deny_unknown_fields)]
pub struct Versions {
    ///The Boomdrive set's version, as the set names it, or null where the host runs no set.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub set: ::std::option::Option<::std::string::String>,
    ///Each tool that the host runs, with its version.
    pub tools: ::std::vec::Vec<Tool>,
}
impl ::livestore_schema::SchemaType for Tool {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "name",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("version", <Version as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Version {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 5,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 5's message shares: a version as its tool names it, and a tool with its version.\",\n  \"$defs\": {\n    \"version\": {\n      \"description\": \"A version as its tool names it: a digit first, then letters, digits, `.`, `+`, `_` and `-`.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"pattern\": \"^[0-9][0-9A-Za-z.+_-]{0,63}$\"\n    },\n    \"tool\": {\n      \"description\": \"One tool that the host runs: its name and its version.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"name\", \"version\"],\n      \"properties\": {\n        \"name\": {\n          \"description\": \"The tool's name: lowercase letters, digits and `-`, a letter or a digit first.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 64,\n          \"pattern\": \"^[a-z0-9][a-z0-9-]{0,63}$\"\n        },\n        \"version\": {\n          \"$ref\": \"#/$defs/version\"\n        }\n      }\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "Versions",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The versions that the host runs: the Boomdrive set's version, and each tool's version, flume's among them.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"set\", \"tools\"],\n  \"properties\": {\n    \"set\": {\n      \"description\": \"The Boomdrive set's version, as the set names it, or null where the host runs no set.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"pattern\": \"^[0-9][0-9A-Za-z.+_-]{0,63}$\"\n    },\n    \"tools\": {\n      \"description\": \"Each tool that the host runs, with its version.\",\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"maxItems\": 64,\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/tool\"\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"set\": \"0.55.4\",\n      \"tools\": [\n        {\n          \"name\": \"boom\",\n          \"version\": \"0.12.3\"\n        },\n        {\n          \"name\": \"flume\",\n          \"version\": \"0.51.4\"\n        },\n        {\n          \"name\": \"millpond\",\n          \"version\": \"0.8.1\"\n        },\n        {\n          \"name\": \"sluice\",\n          \"version\": \"0.40.2\"\n        },\n        {\n          \"name\": \"timber\",\n          \"version\": \"0.19.0\"\n        }\n      ]\n    },\n    {\n      \"set\": null,\n      \"tools\": [\n        {\n          \"name\": \"flume\",\n          \"version\": \"0.51.4\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
    ],
};
