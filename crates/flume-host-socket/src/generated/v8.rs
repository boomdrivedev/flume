// Written by `weir schema gen` from version 8 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///A connection of the drive's gateway, by its name: 1 to 40 lowercase letters, digits or `_`, starting with a letter.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Connection(pub ::std::string::String);
impl ::std::ops::Deref for Connection {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Connection> for ::std::string::String {
    fn from(value: Connection) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Connection {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///What a phase gets at each connection that the drive's list names no exception of: it reads, or it acts too.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum Default {
    #[serde(rename = "read")]
    Read,
    #[serde(rename = "act")]
    Act,
}
///A drive of the account, by its id and its name, with the stores the cloud keeps for it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Drive {
    ///The drive's id.
    pub id: ::std::string::String,
    ///The drive's name, left out once its text is erased.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    ///Each store the cloud keeps for the drive and whose schema it publishes, by its name, each once, in the order of the cloud's list of stores.
    pub stores: ::std::vec::Vec<Store>,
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
///One drive's list of what each phase gets at each connection, whole: each phase's default and each exception, where a phase gets other than its default at one connection. The cloud sends it on the account's socket after each drive's follows when it opens, and at each change of the list. An empty list of exceptions names none. flume host takes the list as the drive's whole list.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v8.DrivePhases")]
#[serde(deny_unknown_fields)]
pub struct DrivePhases {
    pub defaults: DrivePhasesDefaults,
    pub drive: DriveId,
    ///Each exception of the drive's list, by its connection and then its phase.
    pub exceptions: ::std::vec::Vec<DrivePhasesExceptionsItem>,
}
///Each phase's default.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct DrivePhasesDefaults {
    pub construction: Default,
    pub inception: Default,
    pub operation: Default,
}
///One exception: a connection, a phase, and what the phase gets there.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct DrivePhasesExceptionsItem {
    pub connection: Connection,
    pub gets: Gets,
    pub phase: Phase,
}
///The account's drives, whole, in the order the account made them, each with the stores the cloud keeps for it, as the attach's answer gives each drive: version 2's Drives with each drive's stores. The cloud sends it on the account's socket after v2.Drives when it opens, and at each change of the drives or of a drive's stores. flume host keeps each drive and its stores from it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v8.Drives")]
#[serde(deny_unknown_fields)]
pub struct Drives {
    ///Each drive of the account.
    pub drives: ::std::vec::Vec<Drive>,
}
///What a phase gets at a connection: none of it, a read, or its acts too.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum Gets {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "read")]
    Read,
    #[serde(rename = "act")]
    Act,
}
///A phase of the drive's work.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum Phase {
    #[serde(rename = "inception")]
    Inception,
    #[serde(rename = "construction")]
    Construction,
    #[serde(rename = "operation")]
    Operation,
}
///A store's name, a lowercase letter and then at most 31 lowercase letters and digits.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Store(pub ::std::string::String);
impl ::std::ops::Deref for Store {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Store> for ::std::string::String {
    fn from(value: Store) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Store {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::livestore_schema::SchemaType for Connection {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Default {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["read", "act"])
    }
}
impl ::livestore_schema::SchemaType for Drive {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("id", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
            (
                "name",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "stores",
                <::std::vec::Vec<Store> as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for DriveId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for DrivePhasesDefaults {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("construction", <Default as ::livestore_schema::SchemaType>::schema()),
            ("inception", <Default as ::livestore_schema::SchemaType>::schema()),
            ("operation", <Default as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for DrivePhasesExceptionsItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("connection", <Connection as ::livestore_schema::SchemaType>::schema()),
            ("gets", <Gets as ::livestore_schema::SchemaType>::schema()),
            ("phase", <Phase as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Gets {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["none", "read", "act"])
    }
}
impl ::livestore_schema::SchemaType for Phase {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "inception",
            "construction",
            "operation",
        ])
    }
}
impl ::livestore_schema::SchemaType for Store {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 8,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"The definitions that version 8's messages share: a drive's id as version 3 gives it, a connection of the drive's gateway by its name, a phase, a phase's default and what a phase gets at a connection; and a drive with its stores and a store, each as the attach's answer of the host's calls defines them, which test/node/one-drive.test.ts holds alike, since a file refers only to its own version's definitions.\",\n  \"$defs\": {\n    \"drive_id\": {\n      \"description\": \"A drive's id, as the account holds it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 128\n    },\n    \"connection\": {\n      \"description\": \"A connection of the drive's gateway, by its name: 1 to 40 lowercase letters, digits or `_`, starting with a letter.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[a-z][a-z0-9_]{0,39}$\"\n    },\n    \"phase\": {\n      \"description\": \"A phase of the drive's work.\",\n      \"enum\": [\"inception\", \"construction\", \"operation\"]\n    },\n    \"default\": {\n      \"description\": \"What a phase gets at each connection that the drive's list names no exception of: it reads, or it acts too.\",\n      \"enum\": [\"read\", \"act\"]\n    },\n    \"gets\": {\n      \"description\": \"What a phase gets at a connection: none of it, a read, or its acts too.\",\n      \"enum\": [\"none\", \"read\", \"act\"]\n    },\n    \"drive\": {\n      \"description\": \"A drive of the account, by its id and its name, with the stores the cloud keeps for it.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"id\", \"stores\"],\n      \"properties\": {\n        \"id\": { \"description\": \"The drive's id.\", \"type\": \"string\" },\n        \"name\": {\n          \"description\": \"The drive's name, left out once its text is erased.\",\n          \"type\": \"string\"\n        },\n        \"stores\": {\n          \"description\": \"Each store the cloud keeps for the drive and whose schema it publishes, by its name, each once, in the order of the cloud's list of stores.\",\n          \"type\": \"array\",\n          \"items\": { \"$ref\": \"#/$defs/store\" }\n        }\n      }\n    },\n    \"store\": {\n      \"description\": \"A store's name, a lowercase letter and then at most 31 lowercase letters and digits.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[a-z][a-z0-9]{0,31}$\"\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "DrivePhases",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"One drive's list of what each phase gets at each connection, whole: each phase's default and each exception, where a phase gets other than its default at one connection. The cloud sends it on the account's socket after each drive's follows when it opens, and at each change of the list. An empty list of exceptions names none. flume host takes the list as the drive's whole list.\",\n  \"x-permission\": \"boomdrive.account.write\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"drive\", \"defaults\", \"exceptions\"],\n  \"properties\": {\n    \"drive\": {\n      \"$ref\": \"shared.schema.json#/$defs/drive_id\"\n    },\n    \"defaults\": {\n      \"description\": \"Each phase's default.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"inception\", \"construction\", \"operation\"],\n      \"properties\": {\n        \"inception\": {\n          \"$ref\": \"shared.schema.json#/$defs/default\"\n        },\n        \"construction\": {\n          \"$ref\": \"shared.schema.json#/$defs/default\"\n        },\n        \"operation\": {\n          \"$ref\": \"shared.schema.json#/$defs/default\"\n        }\n      }\n    },\n    \"exceptions\": {\n      \"description\": \"Each exception of the drive's list, by its connection and then its phase.\",\n      \"type\": \"array\",\n      \"maxItems\": 1024,\n      \"items\": {\n        \"description\": \"One exception: a connection, a phase, and what the phase gets there.\",\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"connection\", \"phase\", \"gets\"],\n        \"properties\": {\n          \"connection\": {\n            \"$ref\": \"shared.schema.json#/$defs/connection\"\n          },\n          \"phase\": {\n            \"$ref\": \"shared.schema.json#/$defs/phase\"\n          },\n          \"gets\": {\n            \"$ref\": \"shared.schema.json#/$defs/gets\"\n          }\n        }\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"drive\": \"drv-a\",\n      \"defaults\": {\n        \"inception\": \"read\",\n        \"construction\": \"read\",\n        \"operation\": \"act\"\n      },\n      \"exceptions\": []\n    },\n    {\n      \"drive\": \"drv-b\",\n      \"defaults\": {\n        \"inception\": \"read\",\n        \"construction\": \"read\",\n        \"operation\": \"act\"\n      },\n      \"exceptions\": [\n        {\n          \"connection\": \"workos_production\",\n          \"phase\": \"operation\",\n          \"gets\": \"read\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "Drives",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The account's drives, whole, in the order the account made them, each with the stores the cloud keeps for it, as the attach's answer gives each drive: version 2's Drives with each drive's stores. The cloud sends it on the account's socket after v2.Drives when it opens, and at each change of the drives or of a drive's stores. flume host keeps each drive and its stores from it.\",\n  \"x-permission\": \"boomdrive.account.write\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"drives\"],\n  \"properties\": {\n    \"drives\": {\n      \"description\": \"Each drive of the account.\",\n      \"type\": \"array\",\n      \"maxItems\": 256,\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/drive\"\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"drives\": [\n        {\n          \"id\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n          \"name\": \"atlas\",\n          \"stores\": [\"flume\", \"sluice\", \"boom\", \"millpond\", \"timber\", \"rollway\"]\n        },\n        {\n          \"id\": \"16fd2706-8baf-433b-82eb-8c7fada847da\",\n          \"name\": \"boreas\",\n          \"stores\": [\"flume\", \"sluice\", \"boom\", \"millpond\", \"timber\", \"rollway\"]\n        }\n      ]\n    },\n    {\n      \"drives\": [\n        {\n          \"id\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n          \"stores\": []\n        }\n      ]\n    },\n    {\n      \"drives\": []\n    }\n  ]\n}\n",
        ),
    ],
};
