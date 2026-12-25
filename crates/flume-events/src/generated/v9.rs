// Written by `weir schema gen` from version 9 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///A reader's confirmation of the last delivery it took, by its key: its position in the store moves to that delivery's number. It holds no number. It replaces v4.Confirmation, and is in weir's one form, weir-confirmation/3.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v9.Confirmation")]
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
///A delivery recorded once under its key for its readers: an end of a place to its recipients, or a message to a role's address, with when it was recorded and when it expires. It holds no number: its number is its place in the store's settled order. The write that records an end commits its delivery first. It replaces v4.Delivery, and is in weir's one form, weir-delivery/3.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v9.Delivery")]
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
///A delivery handed to one of its readers, by the way flume names, and when. It moves no reader's position. It replaces v4.Handover, and is in weir's one form, weir-handover/1.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v9.Handover")]
#[serde(deny_unknown_fields)]
pub struct Handover {
    ///When it was handed over.
    pub at: Time,
    ///The way it was handed over.
    pub by: Way,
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
///The key a delivery is recorded under, which names it alone in its store: an end's `<kind>--<name>/<token>/<end key>`, or a message's `message/<stream>/<role>/<token>`. One line, never empty, with no space or tab at either end.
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
///A name a reader has confirmed under, and when it first did. It replaces v4.Known, and is in weir's one form, weir-known/1.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v9.Known")]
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
///A member's move's id: a UUID version 7, hyphenated and in lower case, which the member's page makes when it makes the move.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct MoveId(pub ::std::string::String);
impl ::std::ops::Deref for MoveId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<MoveId> for ::std::string::String {
    fn from(value: MoveId) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for MoveId {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A member's claim of their move on a place's question: the move's id, its place, its question and the member, with the envelope they signed, a DSSE envelope of an in-toto statement of the move, its drive and the question's words as the member read them, signed by one touch of their passkey in timber-claim. The store's own method writes it after the v1.MoveMade it names, in the same push, once the Account's ledger took the signature as the member's. flume does nothing of it: it does the move from its v1.MoveMade.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v9.MoveSigned")]
#[serde(deny_unknown_fields)]
pub struct MoveSigned {
    ///The member's id.
    pub by: ::std::string::String,
    pub envelope: MoveSignedEnvelope,
    #[serde(rename = "move")]
    pub move_: MoveId,
    pub place: PlaceId,
    pub question: QuestionId,
}
///The claim as the member signed it: DSSE's JSON envelope of the statement, with one signature.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct MoveSignedEnvelope {
    ///The statement's bytes, RFC 8785's canonical JSON in UTF-8, in standard base64.
    pub payload: ::std::string::String,
    ///The payload type of an in-toto statement.
    #[serde(rename = "payloadType")]
    pub payload_type: MoveSignedEnvelopePayloadType,
    ///The one signature of the statement.
    pub signatures: ::std::vec::Vec<MoveSignedEnvelopeSignaturesItem>,
}
///The payload type of an in-toto statement.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum MoveSignedEnvelopePayloadType {
    #[serde(rename = "application/vnd.in-toto+json")]
    ApplicationVndInTotoJson,
}
///`MoveSignedEnvelopeSignaturesItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct MoveSignedEnvelopeSignaturesItem {
    ///The signing key's fingerprint, as ssh-keygen -l prints it.
    pub keyid: ::std::string::String,
    ///The SSHSIG blob of the signature, in timber-claim over DSSE's encoding of the statement, in standard base64.
    pub sig: ::std::string::String,
}
///A place's id in flume's store: the 32 hexadecimal digits of its launch's trace.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct PlaceId(pub ::std::string::String);
impl ::std::ops::Deref for PlaceId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<PlaceId> for ::std::string::String {
    fn from(value: PlaceId) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for PlaceId {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A question's id: a UUID version 7, hyphenated and in lower case, of the time flume first read the question, which flume makes when it first asks the question and keeps for it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct QuestionId(pub ::std::string::String);
impl ::std::ops::Deref for QuestionId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<QuestionId> for ::std::string::String {
    fn from(value: QuestionId) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for QuestionId {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A reader of a delivery, a recipient as flume names it. One line, never empty, with no space or tab at either end.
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
///The way a delivery was handed over, such as `notice`, `inbox`, `wait` or `message`. One line, never empty, with no space or tab at either end.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Way(pub ::std::string::String);
impl ::std::ops::Deref for Way {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Way> for ::std::string::String {
    fn from(value: Way) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Way {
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
impl ::livestore_schema::SchemaType for MoveId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for MoveSignedEnvelope {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "payload",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "payloadType",
                <MoveSignedEnvelopePayloadType as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "signatures",
                <::std::vec::Vec<
                    MoveSignedEnvelopeSignaturesItem,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for MoveSignedEnvelopePayloadType {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["application/vnd.in-toto+json"])
    }
}
impl ::livestore_schema::SchemaType for MoveSignedEnvelopeSignaturesItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "keyid",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("sig", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for PlaceId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for QuestionId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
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
impl ::livestore_schema::SchemaType for Way {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 9,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"The definitions that version 9's events share: the ids of a place, a question and a move, each of the form version 1 gives it, and a delivery's key, a reader, the way a delivery was handed over and a time, each as weir-delivery reads it (weir-delivery-alone-spells-a-deliverys-records).\",\n  \"$defs\": {\n    \"place_id\": {\n      \"description\": \"A place's id in flume's store: the 32 hexadecimal digits of its launch's trace.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"question_id\": {\n      \"description\": \"A question's id: a UUID version 7, hyphenated and in lower case, of the time flume first read the question, which flume makes when it first asks the question and keeps for it.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"move_id\": {\n      \"description\": \"A member's move's id: a UUID version 7, hyphenated and in lower case, which the member's page makes when it makes the move.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"key\": {\n      \"description\": \"The key a delivery is recorded under, which names it alone in its store: an end's `<kind>--<name>/<token>/<end key>`, or a message's `message/<stream>/<role>/<token>`. One line, never empty, with no space or tab at either end.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[^ \\\\t\\\\r\\\\n]([^\\\\r\\\\n]*[^ \\\\t\\\\r\\\\n])?$\"\n    },\n    \"reader\": {\n      \"description\": \"A reader of a delivery, a recipient as flume names it. One line, never empty, with no space or tab at either end.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[^ \\\\t\\\\r\\\\n]([^\\\\r\\\\n]*[^ \\\\t\\\\r\\\\n])?$\"\n    },\n    \"way\": {\n      \"description\": \"The way a delivery was handed over, such as `notice`, `inbox`, `wait` or `message`. One line, never empty, with no space or tab at either end.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[^ \\\\t\\\\r\\\\n]([^\\\\r\\\\n]*[^ \\\\t\\\\r\\\\n])?$\"\n    },\n    \"time\": {\n      \"description\": \"A moment, in RFC 3339 with its offset, kept as written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "Confirmation",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A reader's confirmation of the last delivery it took, by its key: its position in the store moves to that delivery's number. It holds no number. It replaces v4.Confirmation, and is in weir's one form, weir-confirmation/3.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"format\", \"key\", \"reader\", \"at\"],\n  \"properties\": {\n    \"format\": {\n      \"type\": \"string\",\n      \"const\": \"weir-confirmation/3\",\n      \"description\": \"The confirmation's format and major.\"\n    },\n    \"key\": {\n      \"$ref\": \"shared.schema.json#/$defs/key\"\n    },\n    \"reader\": {\n      \"$ref\": \"shared.schema.json#/$defs/reader\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When the reader confirmed it.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"format\": \"weir-confirmation/3\",\n      \"key\": \"fix--tidy-logs/1a2b3c4d/stage/code/1/delivered\",\n      \"reader\": \"ops\",\n      \"at\": \"2026-12-08T09:42:00Z\"\n    },\n    {\n      \"format\": \"weir-confirmation/3\",\n      \"key\": \"message/east/planner/0f1e2d3c\",\n      \"reader\": \"east/planner\",\n      \"at\": \"2026-12-08T10:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "Delivery",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A delivery recorded once under its key for its readers: an end of a place to its recipients, or a message to a role's address, with when it was recorded and when it expires. It holds no number: its number is its place in the store's settled order. The write that records an end commits its delivery first. It replaces v4.Delivery, and is in weir's one form, weir-delivery/3.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"format\", \"key\", \"readers\", \"message\", \"recorded_at\", \"expires_at\"],\n  \"properties\": {\n    \"format\": {\n      \"type\": \"string\",\n      \"const\": \"weir-delivery/3\",\n      \"description\": \"The delivery's format and major.\"\n    },\n    \"key\": {\n      \"$ref\": \"shared.schema.json#/$defs/key\"\n    },\n    \"readers\": {\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/reader\"\n      },\n      \"description\": \"Each reader it is for, at least one; weir-delivery refuses one named twice.\"\n    },\n    \"message\": {\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"description\": \"The words every reader is given: an end's notice but its way to confirm, or a message's sender and words.\"\n    },\n    \"recorded_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it was recorded.\"\n    },\n    \"expires_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it expires, fixed when it was recorded.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"format\": \"weir-delivery/3\",\n      \"key\": \"fix--tidy-logs/1a2b3c4d/stage/code/1/delivered\",\n      \"readers\": [\"ops\", \"madswan/planner\"],\n      \"message\": \"fix--tidy-logs: code delivered.\",\n      \"recorded_at\": \"2026-12-08T09:40:00Z\",\n      \"expires_at\": \"2026-12-15T09:40:00Z\"\n    },\n    {\n      \"format\": \"weir-delivery/3\",\n      \"key\": \"message/east/planner/0f1e2d3c\",\n      \"readers\": [\"east/planner\"],\n      \"message\": \"ops messages east/planner:\\nthe nightly job failed\",\n      \"recorded_at\": \"2026-12-08T10:20:00Z\",\n      \"expires_at\": \"2026-12-10T10:20:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "Handover",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A delivery handed to one of its readers, by the way flume names, and when. It moves no reader's position. It replaces v4.Handover, and is in weir's one form, weir-handover/1.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"format\", \"key\", \"reader\", \"by\", \"at\"],\n  \"properties\": {\n    \"format\": {\n      \"type\": \"string\",\n      \"const\": \"weir-handover/1\",\n      \"description\": \"The hand-over's format and major.\"\n    },\n    \"key\": {\n      \"$ref\": \"shared.schema.json#/$defs/key\"\n    },\n    \"reader\": {\n      \"$ref\": \"shared.schema.json#/$defs/reader\"\n    },\n    \"by\": {\n      \"$ref\": \"shared.schema.json#/$defs/way\",\n      \"description\": \"The way it was handed over.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it was handed over.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"format\": \"weir-handover/1\",\n      \"key\": \"fix--tidy-logs/1a2b3c4d/stage/code/1/delivered\",\n      \"reader\": \"ops\",\n      \"by\": \"notice\",\n      \"at\": \"2026-12-08T09:40:05Z\"\n    },\n    {\n      \"format\": \"weir-handover/1\",\n      \"key\": \"message/east/planner/0f1e2d3c\",\n      \"reader\": \"east/planner\",\n      \"by\": \"inbox\",\n      \"at\": \"2026-12-08T10:25:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "Known",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A name a reader has confirmed under, and when it first did. It replaces v4.Known, and is in weir's one form, weir-known/1.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"format\", \"reader\", \"known_at\"],\n  \"properties\": {\n    \"format\": {\n      \"type\": \"string\",\n      \"const\": \"weir-known/1\",\n      \"description\": \"The known name's format and major.\"\n    },\n    \"reader\": {\n      \"$ref\": \"shared.schema.json#/$defs/reader\"\n    },\n    \"known_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When a reader first confirmed under the name.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"format\": \"weir-known/1\",\n      \"reader\": \"ops\",\n      \"known_at\": \"2026-12-08T09:42:00Z\"\n    },\n    {\n      \"format\": \"weir-known/1\",\n      \"reader\": \"east/planner\",\n      \"known_at\": \"2026-12-08T10:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "MoveSigned",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A member's claim of their move on a place's question: the move's id, its place, its question and the member, with the envelope they signed, a DSSE envelope of an in-toto statement of the move, its drive and the question's words as the member read them, signed by one touch of their passkey in timber-claim. The store's own method writes it after the v1.MoveMade it names, in the same push, once the Account's ledger took the signature as the member's. flume does nothing of it: it does the move from its v1.MoveMade.\",\n  \"x-permission\": \"boomdrive.rail.answer\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"move\",\n    \"place\",\n    \"question\",\n    \"by\",\n    \"envelope\"\n  ],\n  \"properties\": {\n    \"move\": {\n      \"$ref\": \"shared.schema.json#/$defs/move_id\"\n    },\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\"\n    },\n    \"question\": {\n      \"$ref\": \"shared.schema.json#/$defs/question_id\"\n    },\n    \"by\": {\n      \"description\": \"The member's id.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"envelope\": {\n      \"description\": \"The claim as the member signed it: DSSE's JSON envelope of the statement, with one signature.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"payloadType\",\n        \"payload\",\n        \"signatures\"\n      ],\n      \"properties\": {\n        \"payloadType\": {\n          \"description\": \"The payload type of an in-toto statement.\",\n          \"type\": \"string\",\n          \"const\": \"application/vnd.in-toto+json\"\n        },\n        \"payload\": {\n          \"description\": \"The statement's bytes, RFC 8785's canonical JSON in UTF-8, in standard base64.\",\n          \"type\": \"string\",\n          \"maxLength\": 65536,\n          \"pattern\": \"^(?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?$\"\n        },\n        \"signatures\": {\n          \"description\": \"The one signature of the statement.\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"maxItems\": 1,\n          \"items\": {\n            \"type\": \"object\",\n            \"additionalProperties\": false,\n            \"required\": [\n              \"keyid\",\n              \"sig\"\n            ],\n            \"properties\": {\n              \"keyid\": {\n                \"description\": \"The signing key's fingerprint, as ssh-keygen -l prints it.\",\n                \"type\": \"string\",\n                \"pattern\": \"^SHA256:[A-Za-z0-9+/]{43}$\"\n              },\n              \"sig\": {\n                \"description\": \"The SSHSIG blob of the signature, in timber-claim over DSSE's encoding of the statement, in standard base64.\",\n                \"type\": \"string\",\n                \"pattern\": \"^(?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?$\"\n              }\n            }\n          }\n        }\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"move\": \"019ad3b0-1a00-7b11-8c22-3d44e55f6071\",\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"question\": \"019ad3a4-5b00-7a3c-9e21-4f0d6b7c8a91\",\n      \"by\": \"member-7f3a\",\n      \"envelope\": {\n        \"payloadType\": \"application/vnd.in-toto+json\",\n        \"payload\": \"eyJfdHlwZSI6Imh0dHBzOi8vaW4tdG90by5pby9TdGF0ZW1lbnQvdjEiLCJwcmVkaWNhdGUiOnsiYm9keSI6eyJieSI6Im1lbWJlci03ZjNhIiwiZHJpdmUiOiI0ZGRhMjk2My03N2ZhLTg2YzktYTA1Ny0wMzMzZjA1ODc3OTEiLCJpZCI6IjAxOWFkM2IwLTFhMDAtN2IxMS04YzIyLTNkNDRlNTVmNjA3MSIsImxlYXNlIjpudWxsLCJtYWRlX2F0IjoiMjAyNi0xMS0zMFQwOTozMDowMFoiLCJtb3ZlIjoiYW5zd2VyIiwicGxhY2UiOiIwYWY3NjUxOTE2Y2Q0M2RkODQ0OGViMjExYzgwMzE5YyIsInF1ZXN0aW9uIjoiMDE5YWQzYTQtNWIwMC03YTNjLTllMjEtNGYwZDZiN2M4YTkxIiwid29yZHMiOiJtYWluLCBhcyB0aGUgYnJpZWYgbmFtZXMgaXQuIn19LCJwcmVkaWNhdGVUeXBlIjoiaHR0cHM6Ly9ib29tZHJpdmUuZGV2L2NsYWltL2Fuc3dlci92MSIsInN1YmplY3QiOlt7ImRpZ2VzdCI6eyJzaGEyNTYiOiI1M2M2NjlhMjZlMTg4YjQxZTBjNGVmOGVmNzY5NGZkMzI2MzFlNzExMWQwNmQyNzQ4NDJkNzBkNWU5NGZkOTExIn0sIm5hbWUiOiIwMTlhZDNhNC01YjAwLTdhM2MtOWUyMS00ZjBkNmI3YzhhOTEifV19\",\n        \"signatures\": [\n          {\n            \"keyid\": \"SHA256:2iO3koGaTXNpslvwugvxfEQjp1S0OAngwT0Q0+HqjGo\",\n            \"sig\": \"U1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQAAAAhuaXN0cDI1NgAAAEEEbe3tZBucyPRP1fqvA7ieMN5vOIaqKONadTx60RqYJud9ElXepngTmRbdUJkN4fHtAjdG3ZxtNV3sdvGKDMsgWAAAABFhcHAuYm9vbWRyaXZlLmRldgAAAAx0aW1iZXItY2xhaW0AAAAAAAAABnNoYTUxMgAAAZAAAAArd2ViYXV0aG4tc2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQAAAEkAAAAgBbXRiY6wL9aJ88pSwnkxZ2NJWNgv9SC3OGA5Z+CSgzkAAAAhALKcFSdtJeXoSUXrv5LzTDFd7a4cD3XTQZNuaBxMBnvMBQAAAAEAAAAZaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldgAAAOp7InR5cGUiOiJ3ZWJhdXRobi5nZXQiLCJjaGFsbGVuZ2UiOiJVMU5JVTBsSEFBQUFESFJwYldKbGNpMWpiR0ZwYlFBQUFBQUFBQUFHYzJoaE5URXlBQUFBUUQ3cVFReUZBOXRkY0hXb2RqTGVUYklJdUx3bjljcXVsYjV4ejhkVmFmLVNjM3JzSUpLbXpLb2tRMTlGVkJLcTZvWGpWU1lXS2k3aFhXTkpJQ2JVQzNRIiwib3JpZ2luIjoiaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldiIsImNyb3NzT3JpZ2luIjpmYWxzZX0AAAAA\"\n          }\n        ]\n      }\n    },\n    {\n      \"move\": \"019ad3b2-d920-7e44-bf55-6077182930a4\",\n      \"place\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n      \"question\": \"019ad3a6-ec80-7f02-8b5d-2c4e6a8b0d13\",\n      \"by\": \"member-2b9c\",\n      \"envelope\": {\n        \"payloadType\": \"application/vnd.in-toto+json\",\n        \"payload\": \"eyJfdHlwZSI6Imh0dHBzOi8vaW4tdG90by5pby9TdGF0ZW1lbnQvdjEiLCJwcmVkaWNhdGUiOnsiYm9keSI6eyJieSI6Im1lbWJlci0yYjljIiwiZHJpdmUiOiI0ZGRhMjk2My03N2ZhLTg2YzktYTA1Ny0wMzMzZjA1ODc3OTEiLCJpZCI6IjAxOWFkM2IyLWQ5MjAtN2U0NC1iZjU1LTYwNzcxODI5MzBhNCIsImxlYXNlIjp7ImxhdW5jaCI6ImMwZmZlZTAwLTEyMzQtNGFiYy05ZGVmLTAxMjM0NTY3ODlhYiIsIm51bWJlciI6MX0sIm1hZGVfYXQiOiIyMDI2LTExLTMwVDA5OjMzOjAwWiIsIm1vdmUiOiJkcm9wIiwicGxhY2UiOiI0YmY5MmYzNTc3YjM0ZGE2YTNjZTkyOWQwZTBlNDczNiIsInF1ZXN0aW9uIjoiMDE5YWQzYTYtZWM4MC03ZjAyLThiNWQtMmM0ZTZhOGIwZDEzIiwid29yZHMiOm51bGx9fSwicHJlZGljYXRlVHlwZSI6Imh0dHBzOi8vYm9vbWRyaXZlLmRldi9jbGFpbS9hbnN3ZXIvdjEiLCJzdWJqZWN0IjpbeyJkaWdlc3QiOnsic2hhMjU2IjoiY2IzODAyNTQwOTM1Njc4MjVkMjI2YWZhMGRjMTRhYTY2NzkyOTUwNmE5MDVmMjU5MmVkNzdiZjI5YzZkMDZiNCJ9LCJuYW1lIjoiMDE5YWQzYTYtZWM4MC03ZjAyLThiNWQtMmM0ZTZhOGIwZDEzIn1dfQ==\",\n        \"signatures\": [\n          {\n            \"keyid\": \"SHA256:7YmcrVoBBmLKksrmPzlAHqN/4PRU0exQsOY5ICNNBDM\",\n            \"sig\": \"U1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQAAAAhuaXN0cDI1NgAAAEEEdoh9vae0utqxj3FJKa+ftDWQruVCOiqquospewrQJdn1icZPNSp6HbZylfCA/+4Rhqn7bDYuKAHyFrl8DgsyugAAABFhcHAuYm9vbWRyaXZlLmRldgAAAAx0aW1iZXItY2xhaW0AAAAAAAAABnNoYTUxMgAAAZAAAAArd2ViYXV0aG4tc2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQAAAEkAAAAhANiYV9/7JoYPoAhCXbeLSKyo3NR2oWlQZv/peNyliEmXAAAAID0C6OBigbg6kR/rl6IRnUgU0tkJgl/1WTFGm8M01UO3BQAAAAEAAAAZaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldgAAAOp7InR5cGUiOiJ3ZWJhdXRobi5nZXQiLCJjaGFsbGVuZ2UiOiJVMU5JVTBsSEFBQUFESFJwYldKbGNpMWpiR0ZwYlFBQUFBQUFBQUFHYzJoaE5URXlBQUFBUUFncWNFOEdjQnQ1cnFNOEdocmxaT0dUSG41UW5acGNkVzlaY1d4NE4zUF9IcHJqYVFwQm1WbFNFR0xwYVZZN00wWk53ME1QT1k3VWdCSllvUk1ZdV84Iiwib3JpZ2luIjoiaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldiIsImNyb3NzT3JpZ2luIjpmYWxzZX0AAAAA\"\n          }\n        ]\n      }\n    }\n  ]\n}\n",
        ),
    ],
};
