// Written by `weir schema gen` from version 4 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///A reader's confirmation of the last delivery it took, by its key: its position in the store moves to that delivery's number. It holds no number.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v4.Confirmation")]
#[serde(deny_unknown_fields)]
pub struct Confirmation {
    ///When the reader confirmed it.
    pub at: Time,
    ///The confirmation's format and major.
    pub format: ConfirmationFormat,
    pub key: Key,
    pub reader: Reader,
}
///The confirmation's format and major.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ConfirmationFormat {
    #[serde(rename = "weir-confirmation/3")]
    WeirConfirmation3,
}
///A delivery recorded once under its key for its readers: an end of a place to its recipients, or a message to a role's address, with when it was recorded and when it expires. It holds no number: its number is its place in the store's settled order. The write that records an end commits its delivery first.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v4.Delivery")]
#[serde(deny_unknown_fields)]
pub struct Delivery {
    ///When it expires, fixed when it was recorded.
    pub expires_at: Time,
    ///The delivery's format and major.
    pub format: DeliveryFormat,
    pub key: Key,
    ///The words every reader is given: an end's notice but its way to confirm, or a message's sender and words.
    pub message: ::std::string::String,
    ///Each reader it is for, at least one; weir-delivery refuses one named twice.
    pub readers: ::std::vec::Vec<Reader>,
    ///When it was recorded.
    pub recorded_at: Time,
}
///The delivery's format and major.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum DeliveryFormat {
    #[serde(rename = "weir-delivery/3")]
    WeirDelivery3,
}
///A delivery handed to one of its readers, by the way flume names, and when. It moves no reader's position.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v4.Handover")]
#[serde(deny_unknown_fields)]
pub struct Handover {
    ///When it was handed over.
    pub at: Time,
    ///The way it was handed over, such as `notice`, `inbox`, `wait` or `message`.
    pub by: ::std::string::String,
    ///The hand-over's format and major.
    pub format: HandoverFormat,
    pub key: Key,
    pub reader: Reader,
}
///The hand-over's format and major.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum HandoverFormat {
    #[serde(rename = "weir-handover/1")]
    WeirHandover1,
}
///The key a delivery is recorded under, which names it alone in its store: an end's `<kind>--<name>/<token>/<end key>`, or a message's `message/<stream>/<role>/<token>`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Key(pub ::std::string::String);
impl ::std::ops::Deref for Key {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Key> for ::std::string::String {
    fn from(value: Key) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Key {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A name a reader has confirmed under, and when it first did.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v4.Known")]
#[serde(deny_unknown_fields)]
pub struct Known {
    ///The known name's format and major.
    pub format: KnownFormat,
    ///When a reader first confirmed under the name.
    pub known_at: Time,
    pub reader: Reader,
}
///The known name's format and major.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum KnownFormat {
    #[serde(rename = "weir-known/1")]
    WeirKnown1,
}
///A reader of a delivery, a recipient as flume names it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Reader(pub ::std::string::String);
impl ::std::ops::Deref for Reader {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Reader> for ::std::string::String {
    fn from(value: Reader) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Reader {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A moment, in RFC 3339 with its offset, kept as written.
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
impl ::livestore_schema::SchemaType for ConfirmationFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["weir-confirmation/3"])
    }
}
impl ::livestore_schema::SchemaType for DeliveryFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["weir-delivery/3"])
    }
}
impl ::livestore_schema::SchemaType for HandoverFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["weir-handover/1"])
    }
}
impl ::livestore_schema::SchemaType for Key {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for KnownFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["weir-known/1"])
    }
}
impl ::livestore_schema::SchemaType for Reader {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Time {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 4,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"The definitions that version 4's events share: a delivery's events as weir-delivery spells them (weir-delivery-alone-spells-a-deliverys-records).\",\n  \"$defs\": {\n    \"time\": {\n      \"description\": \"A moment, in RFC 3339 with its offset, kept as written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"key\": {\n      \"description\": \"The key a delivery is recorded under, which names it alone in its store: an end's `<kind>--<name>/<token>/<end key>`, or a message's `message/<stream>/<role>/<token>`.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 512\n    },\n    \"reader\": {\n      \"description\": \"A reader of a delivery, a recipient as flume names it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "Confirmation",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A reader's confirmation of the last delivery it took, by its key: its position in the store moves to that delivery's number. It holds no number.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"format\", \"key\", \"reader\", \"at\"],\n  \"properties\": {\n    \"format\": {\n      \"type\": \"string\",\n      \"const\": \"weir-confirmation/3\",\n      \"description\": \"The confirmation's format and major.\"\n    },\n    \"key\": {\n      \"$ref\": \"shared.schema.json#/$defs/key\"\n    },\n    \"reader\": {\n      \"$ref\": \"shared.schema.json#/$defs/reader\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When the reader confirmed it.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"format\": \"weir-confirmation/3\",\n      \"key\": \"fix--tidy-logs/1a2b3c4d/stage/code/1/delivered\",\n      \"reader\": \"ops\",\n      \"at\": \"2026-12-08T09:42:00Z\"\n    },\n    {\n      \"format\": \"weir-confirmation/3\",\n      \"key\": \"message/east/planner/0f1e2d3c\",\n      \"reader\": \"east/planner\",\n      \"at\": \"2026-12-08T10:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "Delivery",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A delivery recorded once under its key for its readers: an end of a place to its recipients, or a message to a role's address, with when it was recorded and when it expires. It holds no number: its number is its place in the store's settled order. The write that records an end commits its delivery first.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"format\", \"key\", \"readers\", \"message\", \"recorded_at\", \"expires_at\"],\n  \"properties\": {\n    \"format\": {\n      \"type\": \"string\",\n      \"const\": \"weir-delivery/3\",\n      \"description\": \"The delivery's format and major.\"\n    },\n    \"key\": {\n      \"$ref\": \"shared.schema.json#/$defs/key\"\n    },\n    \"readers\": {\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/reader\"\n      },\n      \"description\": \"Each reader it is for, at least one; weir-delivery refuses one named twice.\"\n    },\n    \"message\": {\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 12000,\n      \"description\": \"The words every reader is given: an end's notice but its way to confirm, or a message's sender and words.\"\n    },\n    \"recorded_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it was recorded.\"\n    },\n    \"expires_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it expires, fixed when it was recorded.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"format\": \"weir-delivery/3\",\n      \"key\": \"fix--tidy-logs/1a2b3c4d/stage/code/1/delivered\",\n      \"readers\": [\"ops\", \"madswan/planner\"],\n      \"message\": \"fix--tidy-logs: code delivered.\",\n      \"recorded_at\": \"2026-12-08T09:40:00Z\",\n      \"expires_at\": \"2026-12-15T09:40:00Z\"\n    },\n    {\n      \"format\": \"weir-delivery/3\",\n      \"key\": \"message/east/planner/0f1e2d3c\",\n      \"readers\": [\"east/planner\"],\n      \"message\": \"ops messages east/planner:\\nthe nightly job failed\",\n      \"recorded_at\": \"2026-12-08T10:20:00Z\",\n      \"expires_at\": \"2026-12-10T10:20:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "Handover",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A delivery handed to one of its readers, by the way flume names, and when. It moves no reader's position.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"format\", \"key\", \"reader\", \"by\", \"at\"],\n  \"properties\": {\n    \"format\": {\n      \"type\": \"string\",\n      \"const\": \"weir-handover/1\",\n      \"description\": \"The hand-over's format and major.\"\n    },\n    \"key\": {\n      \"$ref\": \"shared.schema.json#/$defs/key\"\n    },\n    \"reader\": {\n      \"$ref\": \"shared.schema.json#/$defs/reader\"\n    },\n    \"by\": {\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 32,\n      \"pattern\": \"^[a-z-]+$\",\n      \"description\": \"The way it was handed over, such as `notice`, `inbox`, `wait` or `message`.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it was handed over.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"format\": \"weir-handover/1\",\n      \"key\": \"fix--tidy-logs/1a2b3c4d/stage/code/1/delivered\",\n      \"reader\": \"ops\",\n      \"by\": \"notice\",\n      \"at\": \"2026-12-08T09:40:05Z\"\n    },\n    {\n      \"format\": \"weir-handover/1\",\n      \"key\": \"message/east/planner/0f1e2d3c\",\n      \"reader\": \"east/planner\",\n      \"by\": \"inbox\",\n      \"at\": \"2026-12-08T10:25:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "Known",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A name a reader has confirmed under, and when it first did.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"format\", \"reader\", \"known_at\"],\n  \"properties\": {\n    \"format\": {\n      \"type\": \"string\",\n      \"const\": \"weir-known/1\",\n      \"description\": \"The known name's format and major.\"\n    },\n    \"reader\": {\n      \"$ref\": \"shared.schema.json#/$defs/reader\"\n    },\n    \"known_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When a reader first confirmed under the name.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"format\": \"weir-known/1\",\n      \"reader\": \"ops\",\n      \"known_at\": \"2026-12-08T09:42:00Z\"\n    },\n    {\n      \"format\": \"weir-known/1\",\n      \"reader\": \"east/planner\",\n      \"known_at\": \"2026-12-08T10:30:00Z\"\n    }\n  ]\n}\n",
        ),
    ],
};
