// Written by `weir schema gen` from version 6 of the store's schema. Do not edit it by hand.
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
///One drive's follows that stand, whole, each a follow of another drive's releases on one channel that a member's yes made stand, which the cloud sends on the account's socket after each drive's repositories when it opens and at each change of them. An empty list names none. flume host takes the list as a set.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v6.DriveFollows")]
#[serde(deny_unknown_fields)]
pub struct DriveFollows {
    pub drive: DriveId,
    ///Each follow of the drive that stands, in the order they came to stand.
    pub follows: ::std::vec::Vec<DriveFollowsFollowsItem>,
}
///One follow: its id, the drive it follows and the channel.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct DriveFollowsFollowsItem {
    pub channel: Channel,
    pub followed: DriveId,
    pub id: FollowId,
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
impl ::livestore_schema::SchemaType for Channel {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for DriveFollowsFollowsItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("channel", <Channel as ::livestore_schema::SchemaType>::schema()),
            ("followed", <DriveId as ::livestore_schema::SchemaType>::schema()),
            ("id", <FollowId as ::livestore_schema::SchemaType>::schema()),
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
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 6,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"The definitions that version 6's message shares: a drive's id as version 3 gives it, a follow's id, and a channel.\",\n  \"$defs\": {\n    \"drive_id\": {\n      \"description\": \"A drive's id, as the account holds it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 128\n    },\n    \"follow_id\": {\n      \"description\": \"A follow, by the id the following drive gives it when its follow is asked: a UUID of version 4, hyphenated and in lower case.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"channel\": {\n      \"description\": \"A channel of the followed drive's releases: 1 to 64 letters, digits, `.`, `_` or `-`.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"pattern\": \"^[A-Za-z0-9._-]{1,64}$\"\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "DriveFollows",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"One drive's follows that stand, whole, each a follow of another drive's releases on one channel that a member's yes made stand, which the cloud sends on the account's socket after each drive's repositories when it opens and at each change of them. An empty list names none. flume host takes the list as a set.\",\n  \"x-permission\": \"boomdrive.account.write\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"drive\", \"follows\"],\n  \"properties\": {\n    \"drive\": {\n      \"$ref\": \"shared.schema.json#/$defs/drive_id\"\n    },\n    \"follows\": {\n      \"description\": \"Each follow of the drive that stands, in the order they came to stand.\",\n      \"type\": \"array\",\n      \"maxItems\": 256,\n      \"items\": {\n        \"description\": \"One follow: its id, the drive it follows and the channel.\",\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"id\", \"followed\", \"channel\"],\n        \"properties\": {\n          \"id\": {\n            \"$ref\": \"shared.schema.json#/$defs/follow_id\"\n          },\n          \"followed\": {\n            \"$ref\": \"shared.schema.json#/$defs/drive_id\"\n          },\n          \"channel\": {\n            \"$ref\": \"shared.schema.json#/$defs/channel\"\n          }\n        }\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"drive\": \"drv-a\",\n      \"follows\": [\n        {\n          \"id\": \"4f1c2a9e-8b3d-4c5e-9a7f-1b2c3d4e5f60\",\n          \"followed\": \"drv-b\",\n          \"channel\": \"stable\"\n        }\n      ]\n    },\n    {\n      \"drive\": \"drv-b\",\n      \"follows\": []\n    }\n  ]\n}\n",
        ),
    ],
};
