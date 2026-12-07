// Written by `weir schema gen` from version 3 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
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
///One drive's registered repositories, whole, as the account's members registered them to the drive, which the cloud sends on the account's socket after the account's drives when it opens and at each change of them. An empty list registers none. flume host takes the list as a set.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v3.DriveRepositories")]
#[serde(deny_unknown_fields)]
pub struct DriveRepositories {
    pub drive: DriveId,
    ///Each repository registered to the drive.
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
    number: 3,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"The definitions that version 3's messages share, each as version 2 gives it.\",\n  \"$defs\": {\n    \"drive_id\": {\n      \"description\": \"A drive's id, as the account holds it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 128\n    },\n    \"repository\": {\n      \"description\": \"A repository, by its owner and its name: `<owner>/<name>`.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[A-Za-z0-9][A-Za-z0-9-]{0,38}/[A-Za-z0-9._-]{1,100}$\"\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "DriveRepositories",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"One drive's registered repositories, whole, as the account's members registered them to the drive, which the cloud sends on the account's socket after the account's drives when it opens and at each change of them. An empty list registers none. flume host takes the list as a set.\",\n  \"x-permission\": \"boomdrive.account.write\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"drive\", \"repositories\"],\n  \"properties\": {\n    \"drive\": {\n      \"$ref\": \"shared.schema.json#/$defs/drive_id\"\n    },\n    \"repositories\": {\n      \"description\": \"Each repository registered to the drive.\",\n      \"type\": \"array\",\n      \"maxItems\": 512,\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/repository\"\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"drive\": \"drv-a\",\n      \"repositories\": [\"madswan/atlas\", \"madswan/tools\"]\n    },\n    {\n      \"drive\": \"drv-b\",\n      \"repositories\": []\n    }\n  ]\n}\n",
        ),
    ],
};
