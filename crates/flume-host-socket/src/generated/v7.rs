// Written by `weir schema gen` from version 7 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///A channel of the followed drive's releases: 1 to 64 letters, digits, `.`, `_` or `-`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Channel(pub ::std::string::String);
impl ::std::ops::Deref for Channel {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Channel> for ::std::string::String {
    fn from(value: Channel) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Channel {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///One drive's follows that stand, whole, each a follow of another drive's releases on one channel that a member's yes made stand, with each repository it reads and each repository's packages, which the cloud sends on the account's socket after each drive's repositories when it opens and at each change of them or of what they read. An empty list names none. flume host takes the list as a set.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v7.DriveFollows")]
#[serde(deny_unknown_fields)]
pub struct DriveFollows {
    pub drive: DriveId,
    ///Each follow of the drive that stands, in the order they came to stand.
    pub follows: ::std::vec::Vec<DriveFollowsFollowsItem>,
}
///One follow: its id, the channel and each repository it reads.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct DriveFollowsFollowsItem {
    pub channel: Channel,
    pub id: FollowId,
    ///Each repository the follow reads, in the order the followed drive registered them. An empty list reads none.
    pub repositories: ::std::vec::Vec<DriveFollowsFollowsItemRepositoriesItem>,
}
///One repository the follow reads: its name and its packages.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct DriveFollowsFollowsItemRepositoriesItem {
    pub name: Repository,
    ///Each package the follow reads of the repository.
    pub packages: ::std::vec::Vec<Package>,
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
///A follow, by the id the following drive gives it when its follow is asked: a UUID of version 4, hyphenated and in lower case.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct FollowId(pub ::std::string::String);
impl ::std::ops::Deref for FollowId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<FollowId> for ::std::string::String {
    fn from(value: FollowId) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for FollowId {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A package that a follow reads, by its Package URL: `pkg:github/<owner>/<name>`, the repository's owner and name in lower case, the identity headwater gives a GitHub repository.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Package(pub ::std::string::String);
impl ::std::ops::Deref for Package {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Package> for ::std::string::String {
    fn from(value: Package) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Package {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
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
impl ::livestore_schema::SchemaType for Channel {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for DriveFollowsFollowsItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("channel", <Channel as ::livestore_schema::SchemaType>::schema()),
            ("id", <FollowId as ::livestore_schema::SchemaType>::schema()),
            (
                "repositories",
                <::std::vec::Vec<
                    DriveFollowsFollowsItemRepositoriesItem,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for DriveFollowsFollowsItemRepositoriesItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("name", <Repository as ::livestore_schema::SchemaType>::schema()),
            (
                "packages",
                <::std::vec::Vec<Package> as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for DriveId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for FollowId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Package {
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
    number: 7,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"The definitions that version 7's message shares: a drive's id and a repository as version 3 gives them, a follow's id and a channel as version 6 gives them, and a package.\",\n  \"$defs\": {\n    \"drive_id\": {\n      \"description\": \"A drive's id, as the account holds it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 128\n    },\n    \"repository\": {\n      \"description\": \"A repository, by its owner and its name: `<owner>/<name>`.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[A-Za-z0-9][A-Za-z0-9-]{0,38}/[A-Za-z0-9._-]{1,100}$\"\n    },\n    \"follow_id\": {\n      \"description\": \"A follow, by the id the following drive gives it when its follow is asked: a UUID of version 4, hyphenated and in lower case.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"channel\": {\n      \"description\": \"A channel of the followed drive's releases: 1 to 64 letters, digits, `.`, `_` or `-`.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"pattern\": \"^[A-Za-z0-9._-]{1,64}$\"\n    },\n    \"package\": {\n      \"description\": \"A package that a follow reads, by its Package URL: `pkg:github/<owner>/<name>`, the repository's owner and name in lower case, the identity headwater gives a GitHub repository.\",\n      \"type\": \"string\",\n      \"pattern\": \"^pkg:github/[a-z0-9][a-z0-9-]{0,38}/[a-z0-9._-]{1,100}$\"\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "DriveFollows",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"One drive's follows that stand, whole, each a follow of another drive's releases on one channel that a member's yes made stand, with each repository it reads and each repository's packages, which the cloud sends on the account's socket after each drive's repositories when it opens and at each change of them or of what they read. An empty list names none. flume host takes the list as a set.\",\n  \"x-permission\": \"boomdrive.account.write\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"drive\", \"follows\"],\n  \"properties\": {\n    \"drive\": {\n      \"$ref\": \"shared.schema.json#/$defs/drive_id\"\n    },\n    \"follows\": {\n      \"description\": \"Each follow of the drive that stands, in the order they came to stand.\",\n      \"type\": \"array\",\n      \"maxItems\": 256,\n      \"items\": {\n        \"description\": \"One follow: its id, the channel and each repository it reads.\",\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"id\", \"channel\", \"repositories\"],\n        \"properties\": {\n          \"id\": {\n            \"$ref\": \"shared.schema.json#/$defs/follow_id\"\n          },\n          \"channel\": {\n            \"$ref\": \"shared.schema.json#/$defs/channel\"\n          },\n          \"repositories\": {\n            \"description\": \"Each repository the follow reads, in the order the followed drive registered them. An empty list reads none.\",\n            \"type\": \"array\",\n            \"maxItems\": 512,\n            \"items\": {\n              \"description\": \"One repository the follow reads: its name and its packages.\",\n              \"type\": \"object\",\n              \"additionalProperties\": false,\n              \"required\": [\"name\", \"packages\"],\n              \"properties\": {\n                \"name\": {\n                  \"$ref\": \"shared.schema.json#/$defs/repository\"\n                },\n                \"packages\": {\n                  \"description\": \"Each package the follow reads of the repository.\",\n                  \"type\": \"array\",\n                  \"minItems\": 1,\n                  \"maxItems\": 64,\n                  \"items\": {\n                    \"$ref\": \"shared.schema.json#/$defs/package\"\n                  }\n                }\n              }\n            }\n          }\n        }\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"drive\": \"drv-a\",\n      \"follows\": [\n        {\n          \"id\": \"4f1c2a9e-8b3d-4c5e-9a7f-1b2c3d4e5f60\",\n          \"channel\": \"stable\",\n          \"repositories\": [\n            {\n              \"name\": \"madswan/web\",\n              \"packages\": [\"pkg:github/madswan/web\"]\n            }\n          ]\n        }\n      ]\n    },\n    {\n      \"drive\": \"drv-b\",\n      \"follows\": []\n    }\n  ]\n}\n",
        ),
    ],
};
