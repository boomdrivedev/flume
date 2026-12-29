// Written by `weir schema gen` from version 9 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///One kind that a host holds, as an entry of its `flume.lock` records it: its identity, its hash, and the label its package declares, or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct HeldKind {
    ///The hash of the kind's package: `sha256:` and 64 lowercase hex digits.
    pub hash: ::std::string::String,
    ///A kind by its identity, `<source>/<name>@<version>`: its source and name each one to 64 of ASCII letters, digits, `.`, `_` and `-`, and its version a positive whole number.
    pub kind: ::std::string::String,
    ///The kind's label, as its package declares it. Null where the package declares none, where the host holds no package at this hash, and where the label is longer than 64 characters.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub label: ::std::option::Option<::std::string::String>,
}
///The kinds that the host's own `flume.lock` records, whole: each entry of its `[[kinds]]` that this form takes, to the first 256. `flume host` sends it only where a `v4.Spoken` of its connection named 9: once at each such connection, and again at each change of that lock, each time under a new id. It holds no kind that only a repository declares, since each drive of the account reads the one list. An empty list says that the lock records none. Flume's own kinds, of the source `flume`, run with no entry, so the list can lack one that the host runs. A host that sends no such message is not known to hold a kind or to lack one. The cloud closes the socket at a message that its own copy of version 9 refuses.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v9.Kinds")]
pub struct Kinds {
    ///Each kind that the host's lock records, to the first 256.
    pub kinds: ::std::vec::Vec<HeldKind>,
}
impl ::livestore_schema::SchemaType for HeldKind {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "hash",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "kind",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "label",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 9,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 9's message shares: a kind as an entry of a host's lock records it.\",\n  \"$defs\": {\n    \"held_kind\": {\n      \"description\": \"One kind that a host holds, as an entry of its `flume.lock` records it: its identity, its hash, and the label its package declares, or null.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"kind\",\n        \"hash\",\n        \"label\"\n      ],\n      \"properties\": {\n        \"kind\": {\n          \"description\": \"A kind by its identity, `<source>/<name>@<version>`: its source and name each one to 64 of ASCII letters, digits, `.`, `_` and `-`, and its version a positive whole number.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[A-Za-z0-9._-]{1,64}/[A-Za-z0-9._-]{1,64}@[1-9][0-9]{0,14}$\"\n        },\n        \"hash\": {\n          \"description\": \"The hash of the kind's package: `sha256:` and 64 lowercase hex digits.\",\n          \"type\": \"string\",\n          \"pattern\": \"^sha256:[0-9a-f]{64}$\"\n        },\n        \"label\": {\n          \"description\": \"The kind's label, as its package declares it. Null where the package declares none, where the host holds no package at this hash, and where the label is longer than 64 characters.\",\n          \"type\": [\n            \"string\",\n            \"null\"\n          ],\n          \"minLength\": 1,\n          \"maxLength\": 64\n        }\n      }\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "Kinds",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The kinds that the host's own `flume.lock` records, whole: each entry of its `[[kinds]]` that this form takes, to the first 256. `flume host` sends it only where a `v4.Spoken` of its connection named 9: once at each such connection, and again at each change of that lock, each time under a new id. It holds no kind that only a repository declares, since each drive of the account reads the one list. An empty list says that the lock records none. Flume's own kinds, of the source `flume`, run with no entry, so the list can lack one that the host runs. A host that sends no such message is not known to hold a kind or to lack one. The cloud closes the socket at a message that its own copy of version 9 refuses.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"kinds\"\n  ],\n  \"properties\": {\n    \"kinds\": {\n      \"description\": \"Each kind that the host's lock records, to the first 256.\",\n      \"type\": \"array\",\n      \"maxItems\": 256,\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/held_kind\"\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"kinds\": [\n        {\n          \"kind\": \"boomdrive/research@1\",\n          \"hash\": \"sha256:0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c4b5a69788796a5b4c3d2e1f0\",\n          \"label\": null\n        },\n        {\n          \"kind\": \"boomdrive/ruling@1\",\n          \"hash\": \"sha256:9a8b7c6d5e4f30211203f4e5d6c7b8a99a8b7c6d5e4f30211203f4e5d6c7b8a9\",\n          \"label\": null\n        }\n      ]\n    },\n    {\n      \"kinds\": [\n        {\n          \"kind\": \"boomdrive/research@1\",\n          \"hash\": \"sha256:0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c4b5a69788796a5b4c3d2e1f0\",\n          \"label\": \"research talk\"\n        }\n      ]\n    },\n    {\n      \"kinds\": []\n    }\n  ]\n}\n",
        ),
    ],
};
