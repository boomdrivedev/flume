// Written by `weir schema gen` from version 2 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///One drive of the account: its id and, where it has one, its name.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Drive {
    pub id: DriveId,
    ///The drive's name, as the account's members gave it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
}
///A drive's id, as the account holds it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct DriveId(pub ::std::string::String);
impl ::std::ops::Deref for DriveId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<DriveId> for ::std::string::String {
    fn from(value: DriveId) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for DriveId {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///The account's drives, whole, in the order the account made them, which the cloud sends on the account's socket when it opens and at each drive made, renamed or removed.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v2.Drives")]
#[serde(deny_unknown_fields)]
pub struct Drives {
    ///Each drive of the account.
    pub drives: ::std::vec::Vec<Drive>,
}
///One drive's repositories, whole, as the host's configuration gives them, which flume host sends on the socket of the account whose host.toml names the drive. An empty list drops the host's repositories on the drive. flume host sends each name once, and a receiver takes the list as a set.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v2.Repositories")]
#[serde(deny_unknown_fields)]
pub struct Repositories {
    pub drive: DriveId,
    ///Each repository of the drive.
    pub repositories: ::std::vec::Vec<Repository>,
}
///A repository, by its owner and its name: `<owner>/<name>`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Repository(pub ::std::string::String);
impl ::std::ops::Deref for Repository {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Repository> for ::std::string::String {
    fn from(value: Repository) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Repository {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::livestore_schema::SchemaType for Drive {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("id", <DriveId as ::livestore_schema::SchemaType>::schema()),
            (
                "name",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for DriveId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Repository {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 2,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"The definitions that version 2's messages share.\",\n  \"$defs\": {\n    \"drive_id\": {\n      \"description\": \"A drive's id, as the account holds it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 128\n    },\n    \"drive\": {\n      \"description\": \"One drive of the account: its id and, where it has one, its name.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"id\"],\n      \"properties\": {\n        \"id\": {\n          \"$ref\": \"#/$defs/drive_id\"\n        },\n        \"name\": {\n          \"description\": \"The drive's name, as the account's members gave it.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 64\n        }\n      }\n    },\n    \"repository\": {\n      \"description\": \"A repository, by its owner and its name: `<owner>/<name>`.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[A-Za-z0-9][A-Za-z0-9-]{0,38}/[A-Za-z0-9._-]{1,100}$\"\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "Drives",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The account's drives, whole, in the order the account made them, which the cloud sends on the account's socket when it opens and at each drive made, renamed or removed.\",\n  \"x-permission\": \"boomdrive.account.write\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"drives\"],\n  \"properties\": {\n    \"drives\": {\n      \"description\": \"Each drive of the account.\",\n      \"type\": \"array\",\n      \"maxItems\": 256,\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/drive\"\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"drives\": [\n        {\n          \"id\": \"drv-a\",\n          \"name\": \"atlas\"\n        },\n        {\n          \"id\": \"drv-b\",\n          \"name\": \"boreas\"\n        }\n      ]\n    },\n    {\n      \"drives\": [\n        {\n          \"id\": \"drv-c\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "Repositories",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"One drive's repositories, whole, as the host's configuration gives them, which flume host sends on the socket of the account whose host.toml names the drive. An empty list drops the host's repositories on the drive. flume host sends each name once, and a receiver takes the list as a set.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"drive\", \"repositories\"],\n  \"properties\": {\n    \"drive\": {\n      \"$ref\": \"shared.schema.json#/$defs/drive_id\"\n    },\n    \"repositories\": {\n      \"description\": \"Each repository of the drive.\",\n      \"type\": \"array\",\n      \"maxItems\": 512,\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/repository\"\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"drive\": \"drv-a\",\n      \"repositories\": [\"boomdrivedev/boom\", \"boomdrivedev/flume\"]\n    },\n    {\n      \"drive\": \"drv-b\",\n      \"repositories\": []\n    }\n  ]\n}\n",
        ),
    ],
};
