// Written by `weir schema gen` from version 10 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///A public key of ECDH on P-256: its uncompressed point's 65 bytes in base64url with no padding.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct AgreementKey(pub ::std::string::String);
impl ::std::ops::Deref for AgreementKey {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<AgreementKey> for ::std::string::String {
    fn from(value: AgreementKey) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for AgreementKey {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A line's number in its way, from 0.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Number(pub i64);
impl ::std::ops::Deref for Number {
    type Target = i64;
    fn deref(&self) -> &i64 {
        &self.0
    }
}
impl ::std::convert::From<Number> for i64 {
    fn from(value: Number) -> Self {
        value.0
    }
}
impl ::std::convert::From<i64> for Number {
    fn from(value: i64) -> Self {
        Self(value)
    }
}
///A relay's id, which the Host object makes at each ask: a lowercase version 4 UUID.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Relay(pub ::std::string::String);
impl ::std::ops::Deref for Relay {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Relay> for ::std::string::String {
    fn from(value: Relay) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Relay {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A member's page asks for a relay of the terminal of a place's agent. The cloud sends it only after it read from the account's ledger that a role of the member's on the drive opens a terminal: `owner` and `operator` do, and no other role does. `flume host` checks the touch in its own copy of the ledger at every ask, and the role there too once its reader of the ledger reads roles. It trusts no word of the cloud's for the touch. It answers once, with `v10.RelayOffered` or `v10.RelayRefused`.
#[derive(::livestore_schema::Event, ::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[event(name = "v10.RelayAsked")]
pub struct RelayAsked {
    ///The drive's id, as version 3 gives it.
    pub drive: ::std::string::String,
    ///The public key of the member's browser for this drive. The browser makes it, and its private half can't be exported from it. Two tabs of one browser give the same key, each for a relay of its own.
    pub key: AgreementKey,
    ///The member who asks: mbr- and a UUID in lower case.
    pub member: ::std::string::String,
    ///16 random bytes that the page makes for this ask, in base64url with no padding.
    pub nonce: ::std::string::String,
    ///The place's id in flume's store: 32 lowercase hexadecimal digits.
    pub place: ::std::string::String,
    ///The relay, by its id.
    pub relay: Relay,
    ///The member's signature by a key that stands for them in the account's ledger: an armored `sshsig` in `boomdrive`, made with a touch, over the lines `boomdrive/1`, `terminal-opened`, the domain's digest, the drive, the member, `key` and `touched_at`, each ending in a newline.
    pub touch: ::std::string::String,
    ///When the member touched their key for this browser and drive. The computer refuses one more than 8 hours old, or more than 5 minutes ahead of its clock.
    pub touched_at: Time,
    ///Whether to wake the agent's session first where it sleeps, with none of the member's words. False refuses a sleeping agent as `asleep`.
    pub wake: bool,
}
///The computer ended the relay. Nothing of it can go on, and the page asks a new one where the reason lets it.
#[derive(::livestore_schema::Event, ::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[event(name = "v10.RelayEnded")]
pub struct RelayEnded {
    ///Why: `gone`, where the agent's terminal went; `time`, where `ends_at` came; `permission`, where the member's key or role stands no more in the computer's copy of the ledger; `seal`, where a line did not open or its number was not the next; `stopped`, where `flume host` stops.
    pub reason: RelayEndedReason,
    ///The relay, by its id.
    pub relay: Relay,
}
///Why: `gone`, where the agent's terminal went; `time`, where `ends_at` came; `permission`, where the member's key or role stands no more in the computer's copy of the ledger; `seal`, where a line did not open or its number was not the next; `stopped`, where `flume host` stops.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum RelayEndedReason {
    #[serde(rename = "gone")]
    Gone,
    #[serde(rename = "time")]
    Time,
    #[serde(rename = "permission")]
    Permission,
    #[serde(rename = "seal")]
    Seal,
    #[serde(rename = "stopped")]
    Stopped,
}
///One line from the page to the computer, sealed. Within it is `{"text": …}` or `{"keys": [ … ]}`, as a caller of flume's relay writes them, or `{"seen": <number>}`, the number of the last screen that the page drew, as JSON in UTF-8, at most 16,384 bytes. The cloud passes it on and keeps none of it.
#[derive(::livestore_schema::Event, ::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[event(name = "v10.RelayKeys")]
pub struct RelayKeys {
    ///The line's number in its way, 0 for the first and one more for each. The nonce of the line's seal is 4 zero bytes and this number in 8 bytes, big-endian. A number that is not one more than the last ends the relay.
    pub number: Number,
    ///The relay, by its id.
    pub relay: Relay,
    ///The line sealed by AES-256-GCM under the relay's key for keys, with its 16 bytes of tag after it, in base64url with no padding.
    pub sealed: ::std::string::String,
}
///The page left the relay, or its connection was lost. The computer ends the relay and answers nothing. A relay that the computer does not hold is left as it is.
#[derive(::livestore_schema::Event, ::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[event(name = "v10.RelayLeft")]
pub struct RelayLeft {
    ///The relay, by its id.
    pub relay: Relay,
}
///The computer takes the ask. It gives a key that it made for this relay alone, signed by the key that the account's ledger holds for the computer. The page checks the signature under that key before it reads or sends a line. Screens follow at once.
#[derive(::livestore_schema::Event, ::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[event(name = "v10.RelayOffered")]
pub struct RelayOffered {
    ///When the relay ends at the latest: 8 hours after the ask's `touched_at`.
    pub ends_at: Time,
    ///The computer's public key for this relay.
    pub key: AgreementKey,
    ///The relay, by its id.
    pub relay: Relay,
    ///Ed25519 by the computer's key, 64 bytes in base64url with no padding, over the context `boomdrive.v1 terminal relay` and then, each after a NUL byte: the cloud's origin, the relay, the drive, the place, the member, the ask's key's 65 bytes, its nonce's 16 bytes, the computer's own key's 32 bytes, `key`'s 65 bytes and `ends_at`.
    pub signature: ::std::string::String,
}
///The computer refuses the ask. It holds no words, since a terminal's own words could stand in them. The page says each reason in its own words.
#[derive(::livestore_schema::Event, ::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[event(name = "v10.RelayRefused")]
pub struct RelayRefused {
    ///Why: `touch`, where the signature does not verify, its key does not stand for the member, or its time is out of bounds; `permission`, where no role of the member on the drive opens a terminal; `ledger`, where the computer cannot read its copy of the ledger; `place`, where it holds no such place of that drive; `asleep`, where the agent sleeps and `wake` is false; `wake`, where the session did not wake; `ended`, where the agent has ended and its session cannot go on; `terminal`, where the agent's terminal offers no relay; `busy`, where the computer already carries 8 relays.
    pub reason: RelayRefusedReason,
    ///The relay, by its id.
    pub relay: Relay,
}
///Why: `touch`, where the signature does not verify, its key does not stand for the member, or its time is out of bounds; `permission`, where no role of the member on the drive opens a terminal; `ledger`, where the computer cannot read its copy of the ledger; `place`, where it holds no such place of that drive; `asleep`, where the agent sleeps and `wake` is false; `wake`, where the session did not wake; `ended`, where the agent has ended and its session cannot go on; `terminal`, where the agent's terminal offers no relay; `busy`, where the computer already carries 8 relays.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum RelayRefusedReason {
    #[serde(rename = "touch")]
    Touch,
    #[serde(rename = "permission")]
    Permission,
    #[serde(rename = "ledger")]
    Ledger,
    #[serde(rename = "place")]
    Place,
    #[serde(rename = "asleep")]
    Asleep,
    #[serde(rename = "wake")]
    Wake,
    #[serde(rename = "ended")]
    Ended,
    #[serde(rename = "terminal")]
    Terminal,
    #[serde(rename = "busy")]
    Busy,
}
///One line from the computer to the page, sealed. Within it is one line of flume's relay, `{"screen": …}`, `{"unread": …}` or `{"untyped": …}`, as JSON in UTF-8, at most 262,144 bytes. The computer sends a screen only once the page has seen the last, and then the newest alone. The first screen that changes after a line of `text` or `keys` goes at once, and any other at most ten in a second. A screen is the terminal's text with its colours as ANSI escapes, and beside it stand `columns` and `rows`, the terminal's own size, and `cursor`, `{"column": …, "row": …}`, each from 0. Each of the three is left out where the terminal can't give it. No one asks the terminal to change its size. The cloud passes it on and keeps none of it.
#[derive(::livestore_schema::Event, ::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[event(name = "v10.RelayScreen")]
pub struct RelayScreen {
    ///The line's number in its way, 0 for the first and one more for each. The nonce of the line's seal is 4 zero bytes and this number in 8 bytes, big-endian. A number that is not one more than the last ends the relay.
    pub number: Number,
    ///The relay, by its id.
    pub relay: Relay,
    ///The line sealed by AES-256-GCM under the relay's key for screens, with its 16 bytes of tag after it, in base64url with no padding.
    pub sealed: ::std::string::String,
}
///Whether the computer relays an agent's terminal to a member's page. `flume host` sends it only where a `v4.Spoken` of its connection named 10: once at each such connection, and again at each change, each time under a new id. The cloud asks a relay only of a computer whose connection sent true, so a computer that sends none shows no terminal.
#[derive(::livestore_schema::Event, ::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[event(name = "v10.Terminals")]
pub struct Terminals {
    ///Whether the computer answers `v10.RelayAsked`.
    pub relays: bool,
}
///A time as RFC 3339 writes it in UTC, to the second. Its text is what is signed.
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
impl ::livestore_schema::SchemaType for AgreementKey {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Number {
    fn schema() -> ::livestore_schema::ValueSchema {
        <i64 as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Relay {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for RelayEndedReason {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "gone",
            "time",
            "permission",
            "seal",
            "stopped",
        ])
    }
}
impl ::livestore_schema::SchemaType for RelayRefusedReason {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "touch",
            "permission",
            "ledger",
            "place",
            "asleep",
            "wake",
            "ended",
            "terminal",
            "busy",
        ])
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
    number: 10,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 10's messages share. They carry a relay of one agent's terminal between a member's page and the computer, sealed so that the cloud, which carries it, reads none of it: a relay's id, a public key of its key agreement, a line's number and a time.\",\n  \"$defs\": {\n    \"relay\": {\n      \"description\": \"A relay's id, which the Host object makes at each ask: a lowercase version 4 UUID.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"agreement_key\": {\n      \"description\": \"A public key of ECDH on P-256: its uncompressed point's 65 bytes in base64url with no padding.\",\n      \"type\": \"string\",\n      \"pattern\": \"^B[A-Za-z0-9_-]{86}$\"\n    },\n    \"number\": {\n      \"description\": \"A line's number in its way, from 0.\",\n      \"type\": \"integer\",\n      \"minimum\": 0,\n      \"maximum\": 9007199254740991\n    },\n    \"time\": {\n      \"description\": \"A time as RFC 3339 writes it in UTC, to the second. Its text is what is signed.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z$\"\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "RelayAsked",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A member's page asks for a relay of the terminal of a place's agent. The cloud sends it only after it read from the account's ledger that a role of the member's on the drive opens a terminal: `owner` and `operator` do, and no other role does. `flume host` checks the touch in its own copy of the ledger at every ask, and the role there too once its reader of the ledger reads roles. It trusts no word of the cloud's for the touch. It answers once, with `v10.RelayOffered` or `v10.RelayRefused`.\",\n  \"x-permission\": \"boomdrive.account.write\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"relay\",\n    \"drive\",\n    \"place\",\n    \"member\",\n    \"key\",\n    \"nonce\",\n    \"touched_at\",\n    \"touch\",\n    \"wake\"\n  ],\n  \"properties\": {\n    \"relay\": {\n      \"description\": \"The relay, by its id.\",\n      \"$ref\": \"shared.schema.json#/$defs/relay\"\n    },\n    \"drive\": {\n      \"description\": \"The drive's id, as version 3 gives it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 128\n    },\n    \"place\": {\n      \"description\": \"The place's id in flume's store: 32 lowercase hexadecimal digits.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"member\": {\n      \"description\": \"The member who asks: mbr- and a UUID in lower case.\",\n      \"type\": \"string\",\n      \"pattern\": \"^mbr-[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$\"\n    },\n    \"key\": {\n      \"description\": \"The public key of the member's browser for this drive. The browser makes it, and its private half can't be exported from it. Two tabs of one browser give the same key, each for a relay of its own.\",\n      \"$ref\": \"shared.schema.json#/$defs/agreement_key\"\n    },\n    \"nonce\": {\n      \"description\": \"16 random bytes that the page makes for this ask, in base64url with no padding.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[A-Za-z0-9_-]{21}[AQgw]$\"\n    },\n    \"touched_at\": {\n      \"description\": \"When the member touched their key for this browser and drive. The computer refuses one more than 8 hours old, or more than 5 minutes ahead of its clock.\",\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    },\n    \"touch\": {\n      \"description\": \"The member's signature by a key that stands for them in the account's ledger: an armored `sshsig` in `boomdrive`, made with a touch, over the lines `boomdrive/1`, `terminal-opened`, the domain's digest, the drive, the member, `key` and `touched_at`, each ending in a newline.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 8192\n    },\n    \"wake\": {\n      \"description\": \"Whether to wake the agent's session first where it sleeps, with none of the member's words. False refuses a sleeping agent as `asleep`.\",\n      \"type\": \"boolean\"\n    }\n  },\n  \"examples\": [\n    {\n      \"relay\": \"6b1f0a52-3c7e-4d18-9f24-8a5de0b7c613\",\n      \"drive\": \"0bc8f58a-dcdf-80a9-974d-71196d4a35ed\",\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"member\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"key\": \"BG0QThqtASCOYbPdklXbP3MSHEWN36BFfxUe6tzAtIshHV-KUtfWFs9JfWNUwqNieg2SrqUVsV8p6ZhuLOBPSn8\",\n      \"nonce\": \"slmhOkIatgEEN2-mxslJcA\",\n      \"touched_at\": \"2026-12-28T20:15:00Z\",\n      \"touch\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEYad+/P0ghFmsCsS9OuC2kz6T6wq94cpzuJmpdUF34XuBJOun\\nPEzEJFWfcbL52qAsSmOT/OSBouqh/UML5oFAVgAAABFhcHAuYm9vbWRyaXZlLmRldgAAAA\\nlib29tZHJpdmUAAAAAAAAABnNoYTUxMgAAAYwAAAArd2ViYXV0aG4tc2stZWNkc2Etc2hh\\nMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQAAAEkAAAAhAJr22rOdrRrnyNTuMg7tZ6hcmyKIYv\\nGHXRjQbflqo/nWAAAAICA9zSUkCP3kwHH009JnEP+JvAaFy+GEftDfE2R6v1FBBQAAAAAA\\nAAAZaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldgAAAOZ7InR5cGUiOiJ3ZWJhdXRobi5nZX\\nQiLCJjaGFsbGVuZ2UiOiJVMU5JVTBsSEFBQUFDV0p2YjIxa2NtbDJaUUFBQUFBQUFBQUdj\\nMmhoTlRFeUFBQUFRTG9hYkxoTEliUWk4RXZYa0xJNzJ1ZndRYVBqemlNOXM2bEdYQXZ4R1\\ngzd1AzcGlSdTJMdFl2UU1IY2JIZmx1blpHSGVPUXVZdlRVem9BMUp4TkRvU3MiLCJvcmln\\naW4iOiJodHRwczovL2FwcC5ib29tZHJpdmUuZGV2IiwiY3Jvc3NPcmlnaW4iOmZhbHNlfQ\\nAAAAA=\\n-----END SSH SIGNATURE-----\\n\",\n      \"wake\": false\n    },\n    {\n      \"relay\": \"6b1f0a52-3c7e-4d18-9f24-8a5de0b7c613\",\n      \"drive\": \"0bc8f58a-dcdf-80a9-974d-71196d4a35ed\",\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"member\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"key\": \"BG0QThqtASCOYbPdklXbP3MSHEWN36BFfxUe6tzAtIshHV-KUtfWFs9JfWNUwqNieg2SrqUVsV8p6ZhuLOBPSn8\",\n      \"nonce\": \"slmhOkIatgEEN2-mxslJcA\",\n      \"touched_at\": \"2026-12-28T20:15:00Z\",\n      \"touch\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEYad+/P0ghFmsCsS9OuC2kz6T6wq94cpzuJmpdUF34XuBJOun\\nPEzEJFWfcbL52qAsSmOT/OSBouqh/UML5oFAVgAAABFhcHAuYm9vbWRyaXZlLmRldgAAAA\\nlib29tZHJpdmUAAAAAAAAABnNoYTUxMgAAAYwAAAArd2ViYXV0aG4tc2stZWNkc2Etc2hh\\nMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQAAAEkAAAAhAJr22rOdrRrnyNTuMg7tZ6hcmyKIYv\\nGHXRjQbflqo/nWAAAAICA9zSUkCP3kwHH009JnEP+JvAaFy+GEftDfE2R6v1FBBQAAAAAA\\nAAAZaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldgAAAOZ7InR5cGUiOiJ3ZWJhdXRobi5nZX\\nQiLCJjaGFsbGVuZ2UiOiJVMU5JVTBsSEFBQUFDV0p2YjIxa2NtbDJaUUFBQUFBQUFBQUdj\\nMmhoTlRFeUFBQUFRTG9hYkxoTEliUWk4RXZYa0xJNzJ1ZndRYVBqemlNOXM2bEdYQXZ4R1\\ngzd1AzcGlSdTJMdFl2UU1IY2JIZmx1blpHSGVPUXVZdlRVem9BMUp4TkRvU3MiLCJvcmln\\naW4iOiJodHRwczovL2FwcC5ib29tZHJpdmUuZGV2IiwiY3Jvc3NPcmlnaW4iOmZhbHNlfQ\\nAAAAA=\\n-----END SSH SIGNATURE-----\\n\",\n      \"wake\": true\n    }\n  ]\n}\n",
        ),
        (
            "RelayEnded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The computer ended the relay. Nothing of it can go on, and the page asks a new one where the reason lets it.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"relay\",\n    \"reason\"\n  ],\n  \"properties\": {\n    \"relay\": {\n      \"description\": \"The relay, by its id.\",\n      \"$ref\": \"shared.schema.json#/$defs/relay\"\n    },\n    \"reason\": {\n      \"description\": \"Why: `gone`, where the agent's terminal went; `time`, where `ends_at` came; `permission`, where the member's key or role stands no more in the computer's copy of the ledger; `seal`, where a line did not open or its number was not the next; `stopped`, where `flume host` stops.\",\n      \"enum\": [\n        \"gone\",\n        \"time\",\n        \"permission\",\n        \"seal\",\n        \"stopped\"\n      ]\n    }\n  },\n  \"examples\": [\n    {\n      \"relay\": \"6b1f0a52-3c7e-4d18-9f24-8a5de0b7c613\",\n      \"reason\": \"gone\"\n    },\n    {\n      \"relay\": \"6b1f0a52-3c7e-4d18-9f24-8a5de0b7c613\",\n      \"reason\": \"time\"\n    }\n  ]\n}\n",
        ),
        (
            "RelayKeys",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"One line from the page to the computer, sealed. Within it is `{\\\"text\\\": …}` or `{\\\"keys\\\": [ … ]}`, as a caller of flume's relay writes them, or `{\\\"seen\\\": <number>}`, the number of the last screen that the page drew, as JSON in UTF-8, at most 16,384 bytes. The cloud passes it on and keeps none of it.\",\n  \"x-permission\": \"boomdrive.account.write\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"relay\",\n    \"number\",\n    \"sealed\"\n  ],\n  \"properties\": {\n    \"relay\": {\n      \"description\": \"The relay, by its id.\",\n      \"$ref\": \"shared.schema.json#/$defs/relay\"\n    },\n    \"number\": {\n      \"description\": \"The line's number in its way, 0 for the first and one more for each. The nonce of the line's seal is 4 zero bytes and this number in 8 bytes, big-endian. A number that is not one more than the last ends the relay.\",\n      \"$ref\": \"shared.schema.json#/$defs/number\"\n    },\n    \"sealed\": {\n      \"description\": \"The line sealed by AES-256-GCM under the relay's key for keys, with its 16 bytes of tag after it, in base64url with no padding.\",\n      \"type\": \"string\",\n      \"minLength\": 24,\n      \"maxLength\": 21867,\n      \"pattern\": \"^[A-Za-z0-9_-]+$\"\n    }\n  },\n  \"examples\": [\n    {\n      \"relay\": \"6b1f0a52-3c7e-4d18-9f24-8a5de0b7c613\",\n      \"number\": 0,\n      \"sealed\": \"_XdcppD3feEvjwuXFXFDt1A_APQnSS7RQ0qFAQzt2w\"\n    },\n    {\n      \"relay\": \"6b1f0a52-3c7e-4d18-9f24-8a5de0b7c613\",\n      \"number\": 1,\n      \"sealed\": \"THp-PJALOFMY5WeH28aA7RD0BW2Jn77Ixv2QVNFZqRS4hw\"\n    },\n    {\n      \"relay\": \"6b1f0a52-3c7e-4d18-9f24-8a5de0b7c613\",\n      \"number\": 2,\n      \"sealed\": \"UAdupoNoWbFDv_MWUc5xK_y05MUEEDhYgMw\"\n    }\n  ]\n}\n",
        ),
        (
            "RelayLeft",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The page left the relay, or its connection was lost. The computer ends the relay and answers nothing. A relay that the computer does not hold is left as it is.\",\n  \"x-permission\": \"boomdrive.account.write\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"relay\"\n  ],\n  \"properties\": {\n    \"relay\": {\n      \"description\": \"The relay, by its id.\",\n      \"$ref\": \"shared.schema.json#/$defs/relay\"\n    }\n  },\n  \"examples\": [\n    {\n      \"relay\": \"6b1f0a52-3c7e-4d18-9f24-8a5de0b7c613\"\n    }\n  ]\n}\n",
        ),
        (
            "RelayOffered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The computer takes the ask. It gives a key that it made for this relay alone, signed by the key that the account's ledger holds for the computer. The page checks the signature under that key before it reads or sends a line. Screens follow at once.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"relay\",\n    \"key\",\n    \"ends_at\",\n    \"signature\"\n  ],\n  \"properties\": {\n    \"relay\": {\n      \"description\": \"The relay, by its id.\",\n      \"$ref\": \"shared.schema.json#/$defs/relay\"\n    },\n    \"key\": {\n      \"description\": \"The computer's public key for this relay.\",\n      \"$ref\": \"shared.schema.json#/$defs/agreement_key\"\n    },\n    \"ends_at\": {\n      \"description\": \"When the relay ends at the latest: 8 hours after the ask's `touched_at`.\",\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    },\n    \"signature\": {\n      \"description\": \"Ed25519 by the computer's key, 64 bytes in base64url with no padding, over the context `boomdrive.v1 terminal relay` and then, each after a NUL byte: the cloud's origin, the relay, the drive, the place, the member, the ask's key's 65 bytes, its nonce's 16 bytes, the computer's own key's 32 bytes, `key`'s 65 bytes and `ends_at`.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[A-Za-z0-9_-]{85}[AQgw]$\"\n    }\n  },\n  \"examples\": [\n    {\n      \"relay\": \"6b1f0a52-3c7e-4d18-9f24-8a5de0b7c613\",\n      \"key\": \"BA8L69sDpjOobs820ZniOGfyDRhvYyAI8uXo0JpSsv1EmJ6b-jQSCwMTSzcmzY-NRmwtejLIWtEtP9eHPHkT7Bo\",\n      \"ends_at\": \"2026-12-29T04:15:00Z\",\n      \"signature\": \"1ZC_WcD1fZ8xi8m3XLN-g3mq0gURVfG9UzdykPuGqijvHvoaLz24NQ_27U8urRPOucA1gec5L7Ke9H_2jZkjCg\"\n    }\n  ]\n}\n",
        ),
        (
            "RelayRefused",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The computer refuses the ask. It holds no words, since a terminal's own words could stand in them. The page says each reason in its own words.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"relay\",\n    \"reason\"\n  ],\n  \"properties\": {\n    \"relay\": {\n      \"description\": \"The relay, by its id.\",\n      \"$ref\": \"shared.schema.json#/$defs/relay\"\n    },\n    \"reason\": {\n      \"description\": \"Why: `touch`, where the signature does not verify, its key does not stand for the member, or its time is out of bounds; `permission`, where no role of the member on the drive opens a terminal; `ledger`, where the computer cannot read its copy of the ledger; `place`, where it holds no such place of that drive; `asleep`, where the agent sleeps and `wake` is false; `wake`, where the session did not wake; `ended`, where the agent has ended and its session cannot go on; `terminal`, where the agent's terminal offers no relay; `busy`, where the computer already carries 8 relays.\",\n      \"enum\": [\n        \"touch\",\n        \"permission\",\n        \"ledger\",\n        \"place\",\n        \"asleep\",\n        \"wake\",\n        \"ended\",\n        \"terminal\",\n        \"busy\"\n      ]\n    }\n  },\n  \"examples\": [\n    {\n      \"relay\": \"6b1f0a52-3c7e-4d18-9f24-8a5de0b7c613\",\n      \"reason\": \"asleep\"\n    },\n    {\n      \"relay\": \"6b1f0a52-3c7e-4d18-9f24-8a5de0b7c613\",\n      \"reason\": \"touch\"\n    }\n  ]\n}\n",
        ),
        (
            "RelayScreen",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"One line from the computer to the page, sealed. Within it is one line of flume's relay, `{\\\"screen\\\": …}`, `{\\\"unread\\\": …}` or `{\\\"untyped\\\": …}`, as JSON in UTF-8, at most 262,144 bytes. The computer sends a screen only once the page has seen the last, and then the newest alone. The first screen that changes after a line of `text` or `keys` goes at once, and any other at most ten in a second. A screen is the terminal's text with its colours as ANSI escapes, and beside it stand `columns` and `rows`, the terminal's own size, and `cursor`, `{\\\"column\\\": …, \\\"row\\\": …}`, each from 0. Each of the three is left out where the terminal can't give it. No one asks the terminal to change its size. The cloud passes it on and keeps none of it.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"relay\",\n    \"number\",\n    \"sealed\"\n  ],\n  \"properties\": {\n    \"relay\": {\n      \"description\": \"The relay, by its id.\",\n      \"$ref\": \"shared.schema.json#/$defs/relay\"\n    },\n    \"number\": {\n      \"description\": \"The line's number in its way, 0 for the first and one more for each. The nonce of the line's seal is 4 zero bytes and this number in 8 bytes, big-endian. A number that is not one more than the last ends the relay.\",\n      \"$ref\": \"shared.schema.json#/$defs/number\"\n    },\n    \"sealed\": {\n      \"description\": \"The line sealed by AES-256-GCM under the relay's key for screens, with its 16 bytes of tag after it, in base64url with no padding.\",\n      \"type\": \"string\",\n      \"minLength\": 24,\n      \"maxLength\": 349547,\n      \"pattern\": \"^[A-Za-z0-9_-]+$\"\n    }\n  },\n  \"examples\": [\n    {\n      \"relay\": \"6b1f0a52-3c7e-4d18-9f24-8a5de0b7c613\",\n      \"number\": 0,\n      \"sealed\": \"KQ1_lXuPIRzOG6UFCfwKMcRV-STi_MvddTPHbuoxRcseCljv69_dAEgYYOfDOMcq3IYfHIrwf0TepKvgA-Jq-n-3aPci3IUQDAcxid1-UYBoQ3L43PPOmbBqf1j3PqpOG1jJ1zjgiykuSnW79yUUHL_-elzYdQ\"\n    },\n    {\n      \"relay\": \"6b1f0a52-3c7e-4d18-9f24-8a5de0b7c613\",\n      \"number\": 1,\n      \"sealed\": \"CM7EMSRmAN3tFwaDncYAVtnLLhCWtyVRi86gGxbek50dANL-iNB9LzlIluQV2HVwnIrn8CydkQ\"\n    }\n  ]\n}\n",
        ),
        (
            "Terminals",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"Whether the computer relays an agent's terminal to a member's page. `flume host` sends it only where a `v4.Spoken` of its connection named 10: once at each such connection, and again at each change, each time under a new id. The cloud asks a relay only of a computer whose connection sent true, so a computer that sends none shows no terminal.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"relays\"\n  ],\n  \"properties\": {\n    \"relays\": {\n      \"description\": \"Whether the computer answers `v10.RelayAsked`.\",\n      \"type\": \"boolean\"\n    }\n  },\n  \"examples\": [\n    {\n      \"relays\": true\n    },\n    {\n      \"relays\": false\n    }\n  ]\n}\n",
        ),
    ],
};
