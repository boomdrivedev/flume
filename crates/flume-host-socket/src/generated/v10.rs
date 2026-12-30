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
///An amendment for a place that the host runs, whole. The cloud sends it to the host that runs the place, one amendment to a message. The host answers it with `v10.AmendmentAnswered`, by the amendment's id, and answers an amendment sent again in the same way.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.Amendment")]
pub struct Amendment {
    ///The amendment, whole.
    pub amendment: UnitAmendment,
    ///The drive's id, as version 3 gives it.
    pub drive: ::std::string::String,
    ///The place's id in flume's store: 32 lowercase hexadecimal digits.
    pub place: ::std::string::String,
}
///The host's answer to an amendment: it keeps the amendment with the place, it refuses it because the place's work is over, or it doesn't keep the amendment. An answer of `not_kept` is final for that id: the amendments after it go on, and one that names that id in `follows` is not kept either, for `follows`. A store that is behind, a full disk or an account that isn't the drive's is no answer at all.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "answer")]
pub enum AmendmentAnswer {
    #[serde(rename = "kept")]
    Kept {
        ///Whether the place's work waits in the merge queue, and so can land without the amendment.
        queued: bool,
    },
    #[serde(rename = "refused")]
    Refused {
        ///Why the host refuses it: `landed`, the work landed, or `ended`, the place ended otherwise.
        reason: AmendmentAnswerReason,
    },
    ///The computer doesn't keep this amendment. `reason` says why, and no words of the amendment ever stand in an answer.
    #[serde(rename = "not_kept")]
    NotKept {
        ///Why the computer doesn't keep the amendment. It gives `secret_in_words` where the amendment's `words` hold a secret. It gives `secret_in_change` where its `change` holds a secret. It gives `path_in_words` where its `words` hold a path of the computer. It gives `path_in_change` where its `change` holds a path of the computer. It gives `no_agent` where the place runs no agent of a unit, such as a base place, a role's place or a place of a kind with no agent stage. It gives `follows` where the amendment follows one that this place never kept. It gives `other` for anything else, whose cause stands in the computer's own log.
        reason: AmendmentAnswerReason,
    },
}
///Why the host refuses it: `landed`, the work landed, or `ended`, the place ended otherwise.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum AmendmentAnswerReason {
    #[serde(rename = "landed")]
    Landed,
    #[serde(rename = "ended")]
    Ended,
}
///The host's answer to an amendment, by the amendment's id: the host keeps it with the place, refuses it because the place's work landed or ended, or doesn't keep it, for another reason. An answer of `kept` says that flume holds the amendment, and never that an agent has it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.AmendmentAnswered")]
pub struct AmendmentAnswered {
    ///The amendment, by its id.
    pub amendment_id: AmendmentId,
    pub answer: AmendmentAnswer,
    ///When the host answered. Its answer is what held then.
    pub at: Time,
    ///The drive's id, as version 3 gives it.
    pub drive: ::std::string::String,
    ///The place's id in flume's store: 32 lowercase hexadecimal digits.
    pub place: ::std::string::String,
}
///An amendment's id, of the form its own `id` has: 32 lowercase hexadecimal digits, the same wherever the amendment is held.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct AmendmentId(pub ::std::string::String);
impl ::std::ops::Deref for AmendmentId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<AmendmentId> for ::std::string::String {
    fn from(value: AmendmentId) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for AmendmentId {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///Whether the computer gives an amendment to the agents of a running unit. `flume host` sends it only where a `v4.Spoken` of its connection named 10: once at each such connection, and again at each change, each time under a new id. The cloud sends `v10.Amendment` only to a computer whose connection sent true, so an amendment for any other waits.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.Amendments")]
pub struct Amendments {
    ///Whether the computer answers `v10.Amendment`.
    pub takes: bool,
}
///A line's number in its direction, from 0.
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
///A relay's id, which the cloud makes at each ask: a lowercase version 4 UUID.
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
///A member's page asks for a relay of the terminal of a place's agent. The cloud sends it only after it read from the account's ledger that a role of the member's on the drive opens a terminal: `owner` and `operator` do, and no other role does. `flume host` checks the touch in its own copy of the ledger at every ask, and takes no word of the cloud's for it. The touch covers the drive, the member, `key` and `touched_at`. It serves each place of the drive, on each of its computers, until it ends. It does not cover `relay`, `place`, `nonce` or `wake`. The computer's signature in `v10.RelayOffered` covers the first three, and nothing covers `wake`. That the member's role opens a terminal is the cloud's word, unless the computer refuses with `permission`. The computer answers once, with `v10.RelayOffered` or `v10.RelayRefused`, or with `v10.RelayEnded` where it stops before that. An ask that its copy of this file refuses, or that the page left, gets no answer.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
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
    ///The member's signature by a key that stands for them in the account's ledger: an armored `sshsig` in the namespace `boomdrive`, by a security key or a passkey that shows that a person was present, over the lines `boomdrive/1`, `terminal-opened`, the digest of the ledger's domain, `sha256:` and 64 lowercase hexadecimal digits, the drive, the member, `key` and `touched_at`, each ending in a newline.
    pub touch: ::std::string::String,
    ///When the member touched their key for this browser and drive. The computer refuses one that is 8 hours old or more, or more than 5 minutes ahead of its clock.
    pub touched_at: Time,
    ///Whether to wake the agent's session first where it sleeps, with none of the member's words. False refuses a sleeping agent as `asleep`.
    pub wake: bool,
}
///The computer ended the relay. Nothing of it can go on. The page can ask for a new one.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.RelayEnded")]
pub struct RelayEnded {
    ///Why, in lowercase words joined by `_`: `gone`, where the agent's terminal went, or the page sent lines faster than the terminal took them; `time`, where `ends_at` came; `permission`, where the member's key or role stands no more in the computer's copy of the ledger; `ledger`, where the computer can't read that copy; `seal`, where a line did not open or its number was not the next; `stopped`, where `flume host` stops, also before it answered the ask. The list can grow. A reader that does not know the word takes the relay as ended.
    pub reason: ::std::string::String,
    ///The relay, by its id.
    pub relay: Relay,
}
///One line from the page to the computer, sealed. Within it is one JSON object in UTF-8, at most 16,384 bytes, with exactly one property. `text` is a string, typed as it stands. `keys` is a list of keys by name, pressed in order: `enter`, `tab`, `esc`, `backspace`, `delete`, `insert`, `home`, `end`, `pageup`, `pagedown`, `up`, `down`, `left`, `right`, `space`, `f1` to `f12`, or one printable character, each with any of `ctrl+`, `alt+` and `shift+` before it, in that order. `size` is `{"columns": …, "rows": …}`, whole numbers from 20 to 500 and from 5 to 300, and asks for that size of the terminal. The computer decides, and its next `screen` says the size that holds. `seen` is the `number` of the last `v10.RelayScreen` that the page drew. The page says it for a line of `unread` too, which the computer does not wait for. The computer answers any other object, or a key of another name, with a line of `untyped`, and the relay goes on. The cloud passes the line on and keeps none of it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.RelayKeys")]
pub struct RelayKeys {
    ///The line's number in its direction, 0 for the first and one more for each. The nonce of the line's seal is 4 zero bytes and this number in 8 bytes, big-endian. A number that is not one more than the last ends the relay.
    pub number: Number,
    ///The relay, by its id.
    pub relay: Relay,
    ///The line sealed by AES-256-GCM with no associated data, under the key that `v10.RelayOffered` gives for the page's lines, with its 16 bytes of tag after it, in base64url with no padding.
    pub sealed: ::std::string::String,
}
///The page left the relay, or its connection was lost. The computer ends the relay and answers nothing. The computer takes no notice of a relay that it does not hold.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.RelayLeft")]
pub struct RelayLeft {
    ///The relay, by its id.
    pub relay: Relay,
}
///The computer takes the ask. It gives a key that it made for this relay alone, signed by the key that the account's ledger holds for the computer. Before the page reads or sends a line, it checks three things: the id of the place's computer, which it knew before it asked, is `hst-` and the first 32 hexadecimal digits of the SHA-256 of the key's 32 bytes; the account's ledger, as the cloud gives it to the page, holds the key for that computer, and no later entry revokes it; and the signature verifies under it. The two sides then make the same two keys. ECDH on P-256, of one side's private key and the other side's public key, gives 32 bytes. HKDF with SHA-256 takes them, with the SHA-256 of the bytes that `signature` signs as its salt, and gives 32 bytes for each direction: under the info `boomdrive.v1 terminal relay screen` for the computer's lines, and `boomdrive.v1 terminal relay keys` for the page's. Screens follow at once.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.RelayOffered")]
pub struct RelayOffered {
    ///When the relay ends at the latest: 8 hours after the ask's `touched_at`.
    pub ends_at: Time,
    ///The computer's public key for this relay.
    pub key: AgreementKey,
    ///The relay, by its id.
    pub relay: Relay,
    ///Ed25519 by the computer's key, 64 bytes in base64url with no padding, over the context `boomdrive.v1 terminal relay` and then, each after a NUL byte: the cloud's origin, as version 1 of `stores/ledger` gives one, such as `https://cloud.example`, the relay, the drive, the place, the member, the 65 bytes of the ask's `key`, the 16 bytes of its `nonce`, the 32 bytes of the computer's own key, the 65 bytes of `key` and `ends_at`.
    pub signature: ::std::string::String,
}
///The computer refuses the ask. It holds no words, since a terminal's own words could stand in them. The page says each reason in its own words.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.RelayRefused")]
pub struct RelayRefused {
    ///Why, in lowercase words joined by `_`: `touch`, where the signature does not verify, its key does not stand for the member, its time is out of bounds, or `key` is no point of P-256; `permission`, where no role of the member on the drive opens a terminal; `ledger`, where the computer can't read its copy of the ledger; `place`, where it holds no such place of that drive, or can't read the place or its own attachment to the drive; `asleep`, where the agent sleeps and `wake` is false; `wake`, where the session did not wake, or waits for room; `ended`, where the agent has ended and its session cannot go on, or its terminal went before its first screen; `terminal`, where the agent's terminal offers no relay, or the computer can't make its key or sign an offer; `busy`, where the computer already carries 8 relays, each ask that it still checks counted among them. The list can grow. A reader that does not know the word takes the relay as refused.
    pub reason: ::std::string::String,
    ///The relay, by its id.
    pub relay: Relay,
}
///One line from the computer to the page, sealed. Within it is one JSON object in UTF-8, at most 262,144 bytes, of one of three kinds. `screen` is the terminal's text, with its colours as ANSI escapes. Beside it stand, each only where the terminal gives it, `columns` and `rows`, the terminal's size in characters, and `cursor`, `{"column": …, "row": …}`, both counted from 0. A computer that takes `size` in a line of `v10.RelayKeys` gives `columns` and `rows` with each screen. `unread` is a string that says why no screen is given now, also where the screen is larger than a line. `untyped` is a string that says why the page's last input was not typed, or not all of it, and goes at once. Where the terminal can't type one key of a list, the keys around it are typed. The page takes no notice of a property that it does not know beside these, and leaves the relay at a line that holds none of the three. The computer sends a screen only once the page has seen the last, and then the newest alone. The first screen that changes after a line of `text` or `keys` goes at once, and any other at most ten in a second. The cloud passes the line on and keeps none of it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.RelayScreen")]
pub struct RelayScreen {
    ///The line's number in its direction, 0 for the first and one more for each. The nonce of the line's seal is 4 zero bytes and this number in 8 bytes, big-endian. A number that is not one more than the last ends the relay.
    pub number: Number,
    ///The relay, by its id.
    pub relay: Relay,
    ///The line sealed by AES-256-GCM with no associated data, under the key that `v10.RelayOffered` gives for the computer's lines, with its 16 bytes of tag after it, in base64url with no padding.
    pub sealed: ::std::string::String,
}
///Whether the computer relays an agent's terminal to a member's page. `flume host` sends it only where a `v4.Spoken` of its connection named 10: once at each such connection, and again at each change, each time under a new id. The cloud asks a relay only of a computer whose connection sent true, so a computer that sends none shows no terminal.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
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
///An amendment to a unit whose work has started, whole: its id, the amendment of the same attempt that it follows, the planning run that made it or none, each claim that caused it with the version that this replaced, the unit's new words, and what to change. A claim's difference is between its two versions, whose words Boom keeps. What approves an amendment is the person's signed accept of each claim's newer version, so it carries no signature of its own.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UnitAmendment {
    ///What to change in the work, in words for the unit's agent.
    pub change: ::std::string::String,
    ///Each claim whose newer version caused the amendment, with the version that the unit rested on: at least one.
    pub claims: ::std::vec::Vec<UnitAmendmentClaimsItem>,
    ///The amendment before it for the same attempt, by its id, or null for the attempt's first. Of two that follow the same one, the first in the store's order goes on.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub follows: ::std::option::Option<::std::string::String>,
    ///The amendment's id: 32 lowercase hexadecimal digits, made at random by the host that makes the amendment, and the same wherever the amendment is held.
    pub id: ::std::string::String,
    ///The place of the planning run that made it, by its id in flume's store: the 32 lowercase hexadecimal digits of its launch's trace. It is null where a person at the computer gave the amendment through flume's own command, and the drive's broker refuses such a one.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub made_by: ::std::option::Option<::std::string::String>,
    ///The unit's new words, whole, in place of the words it had.
    pub words: ::std::string::String,
}
///A claim's newer version and the version that it replaced, directly or through the versions between.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UnitAmendmentClaimsItem {
    ///The claim's newest version in force: its name in kebab case, `@` and its version, 12 lowercase hexadecimal digits.
    pub claim: ::std::string::String,
    ///The version that the unit rests on, by the plan or by the amendments handed over before this one, written as `claim` is.
    pub replaces: ::std::string::String,
}
impl ::livestore_schema::SchemaType for AgreementKey {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for AmendmentAnswer {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::union([
            ::livestore_schema::value_schema::struct_([
                ("answer", ::livestore_schema::value_schema::literal("kept")),
                ("queued", <bool as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("answer", ::livestore_schema::value_schema::literal("refused")),
                (
                    "reason",
                    <AmendmentAnswerReason as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("answer", ::livestore_schema::value_schema::literal("not_kept")),
                (
                    "reason",
                    <AmendmentAnswerReason as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
        ])
    }
}
impl ::livestore_schema::SchemaType for AmendmentAnswerReason {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["landed", "ended"])
    }
}
impl ::livestore_schema::SchemaType for AmendmentId {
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
impl ::livestore_schema::SchemaType for Time {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for UnitAmendment {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "change",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "claims",
                <::std::vec::Vec<
                    UnitAmendmentClaimsItem,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "follows",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("id", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
            (
                "made_by",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "words",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for UnitAmendmentClaimsItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "claim",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "replaces",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 10,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 10's messages share: a relay's id, a public key of its key agreement, a line's number and a time; and for `v10.Amendment` and `v10.AmendmentAnswered`, an amendment, its id and the host's answer to it. A `flume host` that does not know `v10.Amendment` leaves it unread and answers nothing. `v10.Terminals` and `v10.Amendments` each say what the computer takes. The other messages carry a relay of one agent's terminal between a member's page and the computer, sealed between the two, so that nobody who carries, stores or logs a line can read it. This rests on the page's own code, which the cloud serves, and on the keys that the account's ledger holds, which the cloud gives the page. Version 10 has one sealing, the one that `v10.RelayOffered` names. Another sealing is another version of the socket. Each message is closed: at a property that its own copy of version 10 does not have, or a value that it refuses, the cloud closes the socket, and `flume host` leaves the message unread and answers nothing. So a side sends no new property in this version before the other can read it. The `reason` of `v10.RelayRefused` and of `v10.RelayEnded` alone can gain words, and a word that the reader does not know closes nothing. The examples of one relay belong together: the first of `v10.RelayAsked`, that of `v10.RelayOffered`, and those of `v10.RelayKeys` and `v10.RelayScreen`. Its cloud's origin is `https://app.boomdrive.dev`. The digest of its ledger's domain is `sha256:a92e142112e5e189df790658e9a7094512b766a041e65d465a47225b52b6c42b`. Its computer is `hst-64dfb8de2770836a868155e657baef9f`, whose Ed25519 key is `BbAJnkaZiKCJzm-c_kA2wua4aku7yqUVt6JAfYl6aVE` in base64url. Its page's lines, opened, are `{\\\"text\\\":\\\"main\\\"}`, `{\\\"keys\\\":[\\\"enter\\\"]}`, `{\\\"seen\\\":0}`. Its computer's lines, opened, are `{\\\"screen\\\":\\\"\\\\u001b[1mWhich branch?\\\\u001b[0m\\\\n> \\\",\\\"columns\\\":120,\\\"rows\\\":40,\\\"cursor\\\":{\\\"column\\\":2,\\\"row\\\":1}}` and `{\\\"untyped\\\":\\\"f13 is no key flume names\\\"}`.\",\n  \"$defs\": {\n    \"relay\": {\n      \"description\": \"A relay's id, which the cloud makes at each ask: a lowercase version 4 UUID.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"agreement_key\": {\n      \"description\": \"A public key of ECDH on P-256: its uncompressed point's 65 bytes in base64url with no padding.\",\n      \"type\": \"string\",\n      \"pattern\": \"^B[A-P][A-Za-z0-9_-]{84}[AEIMQUYcgkosw048]$\"\n    },\n    \"number\": {\n      \"description\": \"A line's number in its direction, from 0.\",\n      \"type\": \"integer\",\n      \"minimum\": 0,\n      \"maximum\": 9007199254740991\n    },\n    \"time\": {\n      \"description\": \"A time as RFC 3339 writes it in UTC, to the second. Its text is what is signed.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z$\"\n    },\n    \"unit_amendment\": {\n      \"description\": \"An amendment to a unit whose work has started, whole: its id, the amendment of the same attempt that it follows, the planning run that made it or none, each claim that caused it with the version that this replaced, the unit's new words, and what to change. A claim's difference is between its two versions, whose words Boom keeps. What approves an amendment is the person's signed accept of each claim's newer version, so it carries no signature of its own.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"id\", \"follows\", \"made_by\", \"claims\", \"words\", \"change\"],\n      \"properties\": {\n        \"id\": {\n          \"description\": \"The amendment's id: 32 lowercase hexadecimal digits, made at random by the host that makes the amendment, and the same wherever the amendment is held.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[0-9a-f]{32}$\"\n        },\n        \"follows\": {\n          \"description\": \"The amendment before it for the same attempt, by its id, or null for the attempt's first. Of two that follow the same one, the first in the store's order goes on.\",\n          \"type\": [\"string\", \"null\"],\n          \"pattern\": \"^[0-9a-f]{32}$\"\n        },\n        \"made_by\": {\n          \"description\": \"The place of the planning run that made it, by its id in flume's store: the 32 lowercase hexadecimal digits of its launch's trace. It is null where a person at the computer gave the amendment through flume's own command, and the drive's broker refuses such a one.\",\n          \"type\": [\"string\", \"null\"],\n          \"pattern\": \"^[0-9a-f]{32}$\"\n        },\n        \"claims\": {\n          \"description\": \"Each claim whose newer version caused the amendment, with the version that the unit rested on: at least one.\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"items\": {\n            \"description\": \"A claim's newer version and the version that it replaced, directly or through the versions between.\",\n            \"type\": \"object\",\n            \"additionalProperties\": false,\n            \"required\": [\"claim\", \"replaces\"],\n            \"properties\": {\n              \"claim\": {\n                \"description\": \"The claim's newest version in force: its name in kebab case, `@` and its version, 12 lowercase hexadecimal digits.\",\n                \"type\": \"string\",\n                \"maxLength\": 300,\n                \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*@[0-9a-f]{12}$\"\n              },\n              \"replaces\": {\n                \"description\": \"The version that the unit rests on, by the plan or by the amendments handed over before this one, written as `claim` is.\",\n                \"type\": \"string\",\n                \"maxLength\": 300,\n                \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*@[0-9a-f]{12}$\"\n              }\n            }\n          }\n        },\n        \"words\": {\n          \"description\": \"The unit's new words, whole, in place of the words it had.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 8000\n        },\n        \"change\": {\n          \"description\": \"What to change in the work, in words for the unit's agent.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 8000\n        }\n      }\n    },\n    \"amendment_id\": {\n      \"description\": \"An amendment's id, of the form its own `id` has: 32 lowercase hexadecimal digits, the same wherever the amendment is held.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"amendment_answer\": {\n      \"description\": \"The host's answer to an amendment: it keeps the amendment with the place, it refuses it because the place's work is over, or it doesn't keep the amendment. An answer of `not_kept` is final for that id: the amendments after it go on, and one that names that id in `follows` is not kept either, for `follows`. A store that is behind, a full disk or an account that isn't the drive's is no answer at all.\",\n      \"oneOf\": [\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"answer\", \"queued\"],\n          \"properties\": {\n            \"answer\": { \"const\": \"kept\" },\n            \"queued\": {\n              \"description\": \"Whether the place's work waits in the merge queue, and so can land without the amendment.\",\n              \"type\": \"boolean\"\n            }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"answer\", \"reason\"],\n          \"properties\": {\n            \"answer\": { \"const\": \"refused\" },\n            \"reason\": {\n              \"description\": \"Why the host refuses it: `landed`, the work landed, or `ended`, the place ended otherwise.\",\n              \"type\": \"string\",\n              \"enum\": [\"landed\", \"ended\"]\n            }\n          }\n        },\n        {\n          \"description\": \"The computer doesn't keep this amendment. `reason` says why, and no words of the amendment ever stand in an answer.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"answer\", \"reason\"],\n          \"properties\": {\n            \"answer\": { \"const\": \"not_kept\" },\n            \"reason\": {\n              \"description\": \"Why the computer doesn't keep the amendment. It gives `secret_in_words` where the amendment's `words` hold a secret. It gives `secret_in_change` where its `change` holds a secret. It gives `path_in_words` where its `words` hold a path of the computer. It gives `path_in_change` where its `change` holds a path of the computer. It gives `no_agent` where the place runs no agent of a unit, such as a base place, a role's place or a place of a kind with no agent stage. It gives `follows` where the amendment follows one that this place never kept. It gives `other` for anything else, whose cause stands in the computer's own log.\",\n              \"type\": \"string\",\n              \"enum\": [\"secret_in_words\", \"secret_in_change\", \"path_in_words\", \"path_in_change\", \"no_agent\", \"follows\", \"other\"]\n            }\n          }\n        }\n      ]\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "Amendment",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"An amendment for a place that the host runs, whole. The cloud sends it to the host that runs the place, one amendment to a message. The host answers it with `v10.AmendmentAnswered`, by the amendment's id, and answers an amendment sent again in the same way.\",\n  \"x-permission\": \"boomdrive.account.write\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"drive\",\n    \"place\",\n    \"amendment\"\n  ],\n  \"properties\": {\n    \"drive\": {\n      \"description\": \"The drive's id, as version 3 gives it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 128\n    },\n    \"place\": {\n      \"description\": \"The place's id in flume's store: 32 lowercase hexadecimal digits.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"amendment\": {\n      \"description\": \"The amendment, whole.\",\n      \"$ref\": \"shared.schema.json#/$defs/unit_amendment\"\n    }\n  },\n  \"examples\": [\n    {\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"amendment\": {\n        \"id\": \"6e1b9d3f5a7c4e2b8d0f6a1c3e5b7d92\",\n        \"follows\": null,\n        \"made_by\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n        \"claims\": [\n          {\n            \"claim\": \"an-exported-order-has-one-row-for-each-line@5f6a7b8c9d0e\",\n            \"replaces\": \"an-exported-order-has-one-row-for-each-line@0c1d2e3f4a5b\"\n          }\n        ],\n        \"words\": \"Write each order as one row for each line, and give each row the currency of its order.\",\n        \"change\": \"Add the column `currency` after the price. Leave the other columns as they are.\"\n      }\n    },\n    {\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"amendment\": {\n        \"id\": \"b4d8f2a6c0e39517d3f7a1b5c9e02468\",\n        \"follows\": \"6e1b9d3f5a7c4e2b8d0f6a1c3e5b7d92\",\n        \"made_by\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n        \"claims\": [\n          {\n            \"claim\": \"an-export-writes-each-time-in-utc@2b3c4d5e6f70\",\n            \"replaces\": \"an-export-writes-each-time-in-utc@91a2b3c4d5e6\"\n          },\n          {\n            \"claim\": \"an-exported-order-has-one-row-for-each-line@8e9f0a1b2c3d\",\n            \"replaces\": \"an-exported-order-has-one-row-for-each-line@5f6a7b8c9d0e\"\n          }\n        ],\n        \"words\": \"Write each order as one row for each line, give each row the currency of its order, and write each time in UTC. Leave out an order that has no line.\",\n        \"change\": \"Write the time of each order in UTC, with a `Z` at its end. Leave out an order that has no line.\"\n      }\n    }\n  ]\n}\n",
        ),
        (
            "AmendmentAnswered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The host's answer to an amendment, by the amendment's id: the host keeps it with the place, refuses it because the place's work landed or ended, or doesn't keep it, for another reason. An answer of `kept` says that flume holds the amendment, and never that an agent has it.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"drive\",\n    \"place\",\n    \"amendment_id\",\n    \"answer\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"drive\": {\n      \"description\": \"The drive's id, as version 3 gives it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 128\n    },\n    \"place\": {\n      \"description\": \"The place's id in flume's store: 32 lowercase hexadecimal digits.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"amendment_id\": {\n      \"description\": \"The amendment, by its id.\",\n      \"$ref\": \"shared.schema.json#/$defs/amendment_id\"\n    },\n    \"answer\": {\n      \"$ref\": \"shared.schema.json#/$defs/amendment_answer\"\n    },\n    \"at\": {\n      \"description\": \"When the host answered. Its answer is what held then.\",\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"amendment_id\": \"6e1b9d3f5a7c4e2b8d0f6a1c3e5b7d92\",\n      \"answer\": {\n        \"answer\": \"kept\",\n        \"queued\": false\n      },\n      \"at\": \"2026-12-24T09:20:05Z\"\n    },\n    {\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"amendment_id\": \"6e1b9d3f5a7c4e2b8d0f6a1c3e5b7d92\",\n      \"answer\": {\n        \"answer\": \"kept\",\n        \"queued\": true\n      },\n      \"at\": \"2026-12-24T09:20:05Z\"\n    },\n    {\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"amendment_id\": \"6e1b9d3f5a7c4e2b8d0f6a1c3e5b7d92\",\n      \"answer\": {\n        \"answer\": \"refused\",\n        \"reason\": \"landed\"\n      },\n      \"at\": \"2026-12-24T09:20:05Z\"\n    },\n    {\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"amendment_id\": \"6e1b9d3f5a7c4e2b8d0f6a1c3e5b7d92\",\n      \"answer\": {\n        \"answer\": \"refused\",\n        \"reason\": \"ended\"\n      },\n      \"at\": \"2026-12-24T09:20:05Z\"\n    },\n    {\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"amendment_id\": \"6e1b9d3f5a7c4e2b8d0f6a1c3e5b7d92\",\n      \"answer\": {\n        \"answer\": \"not_kept\",\n        \"reason\": \"secret_in_words\"\n      },\n      \"at\": \"2026-12-24T09:20:05Z\"\n    }\n  ]\n}\n",
        ),
        (
            "Amendments",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"Whether the computer gives an amendment to the agents of a running unit. `flume host` sends it only where a `v4.Spoken` of its connection named 10: once at each such connection, and again at each change, each time under a new id. The cloud sends `v10.Amendment` only to a computer whose connection sent true, so an amendment for any other waits.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"takes\"\n  ],\n  \"properties\": {\n    \"takes\": {\n      \"description\": \"Whether the computer answers `v10.Amendment`.\",\n      \"type\": \"boolean\"\n    }\n  },\n  \"examples\": [\n    {\n      \"takes\": true\n    },\n    {\n      \"takes\": false\n    }\n  ]\n}\n",
        ),
        (
            "RelayAsked",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A member's page asks for a relay of the terminal of a place's agent. The cloud sends it only after it read from the account's ledger that a role of the member's on the drive opens a terminal: `owner` and `operator` do, and no other role does. `flume host` checks the touch in its own copy of the ledger at every ask, and takes no word of the cloud's for it. The touch covers the drive, the member, `key` and `touched_at`. It serves each place of the drive, on each of its computers, until it ends. It does not cover `relay`, `place`, `nonce` or `wake`. The computer's signature in `v10.RelayOffered` covers the first three, and nothing covers `wake`. That the member's role opens a terminal is the cloud's word, unless the computer refuses with `permission`. The computer answers once, with `v10.RelayOffered` or `v10.RelayRefused`, or with `v10.RelayEnded` where it stops before that. An ask that its copy of this file refuses, or that the page left, gets no answer.\",\n  \"x-permission\": \"boomdrive.account.write\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"relay\",\n    \"drive\",\n    \"place\",\n    \"member\",\n    \"key\",\n    \"nonce\",\n    \"touched_at\",\n    \"touch\",\n    \"wake\"\n  ],\n  \"properties\": {\n    \"relay\": {\n      \"description\": \"The relay, by its id.\",\n      \"$ref\": \"shared.schema.json#/$defs/relay\"\n    },\n    \"drive\": {\n      \"description\": \"The drive's id, as version 3 gives it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 128\n    },\n    \"place\": {\n      \"description\": \"The place's id in flume's store: 32 lowercase hexadecimal digits.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"member\": {\n      \"description\": \"The member who asks: mbr- and a UUID in lower case.\",\n      \"type\": \"string\",\n      \"pattern\": \"^mbr-[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$\"\n    },\n    \"key\": {\n      \"description\": \"The public key of the member's browser for this drive. The browser makes it, and its private half can't be exported from it. Two tabs of one browser give the same key, each for a relay of its own.\",\n      \"$ref\": \"shared.schema.json#/$defs/agreement_key\"\n    },\n    \"nonce\": {\n      \"description\": \"16 random bytes that the page makes for this ask, in base64url with no padding.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[A-Za-z0-9_-]{21}[AQgw]$\"\n    },\n    \"touched_at\": {\n      \"description\": \"When the member touched their key for this browser and drive. The computer refuses one that is 8 hours old or more, or more than 5 minutes ahead of its clock.\",\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    },\n    \"touch\": {\n      \"description\": \"The member's signature by a key that stands for them in the account's ledger: an armored `sshsig` in the namespace `boomdrive`, by a security key or a passkey that shows that a person was present, over the lines `boomdrive/1`, `terminal-opened`, the digest of the ledger's domain, `sha256:` and 64 lowercase hexadecimal digits, the drive, the member, `key` and `touched_at`, each ending in a newline.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 8192\n    },\n    \"wake\": {\n      \"description\": \"Whether to wake the agent's session first where it sleeps, with none of the member's words. False refuses a sleeping agent as `asleep`.\",\n      \"type\": \"boolean\"\n    }\n  },\n  \"examples\": [\n    {\n      \"relay\": \"6b1f0a52-3c7e-4d18-9f24-8a5de0b7c613\",\n      \"drive\": \"0bc8f58a-dcdf-80a9-974d-71196d4a35ed\",\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"member\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"key\": \"BG0QThqtASCOYbPdklXbP3MSHEWN36BFfxUe6tzAtIshHV-KUtfWFs9JfWNUwqNieg2SrqUVsV8p6ZhuLOBPSn8\",\n      \"nonce\": \"slmhOkIatgEEN2-mxslJcA\",\n      \"touched_at\": \"2026-12-28T20:15:00Z\",\n      \"touch\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEYad+/P0ghFmsCsS9OuC2kz6T6wq94cpzuJmpdUF34XuBJOun\\nPEzEJFWfcbL52qAsSmOT/OSBouqh/UML5oFAVgAAABFhcHAuYm9vbWRyaXZlLmRldgAAAA\\nlib29tZHJpdmUAAAAAAAAABnNoYTUxMgAAAYwAAAArd2ViYXV0aG4tc2stZWNkc2Etc2hh\\nMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQAAAEkAAAAhAJr22rOdrRrnyNTuMg7tZ6hcmyKIYv\\nGHXRjQbflqo/nWAAAAICA9zSUkCP3kwHH009JnEP+JvAaFy+GEftDfE2R6v1FBBQAAAAAA\\nAAAZaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldgAAAOZ7InR5cGUiOiJ3ZWJhdXRobi5nZX\\nQiLCJjaGFsbGVuZ2UiOiJVMU5JVTBsSEFBQUFDV0p2YjIxa2NtbDJaUUFBQUFBQUFBQUdj\\nMmhoTlRFeUFBQUFRTG9hYkxoTEliUWk4RXZYa0xJNzJ1ZndRYVBqemlNOXM2bEdYQXZ4R1\\ngzd1AzcGlSdTJMdFl2UU1IY2JIZmx1blpHSGVPUXVZdlRVem9BMUp4TkRvU3MiLCJvcmln\\naW4iOiJodHRwczovL2FwcC5ib29tZHJpdmUuZGV2IiwiY3Jvc3NPcmlnaW4iOmZhbHNlfQ\\nAAAAA=\\n-----END SSH SIGNATURE-----\\n\",\n      \"wake\": false\n    },\n    {\n      \"relay\": \"c2a94e07-58d3-4b6f-8e1a-3f7d60b9a245\",\n      \"drive\": \"0bc8f58a-dcdf-80a9-974d-71196d4a35ed\",\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"member\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"key\": \"BG0QThqtASCOYbPdklXbP3MSHEWN36BFfxUe6tzAtIshHV-KUtfWFs9JfWNUwqNieg2SrqUVsV8p6ZhuLOBPSn8\",\n      \"nonce\": \"Q7vN2xRkT0aLwYd9uZsF1g\",\n      \"touched_at\": \"2026-12-28T20:15:00Z\",\n      \"touch\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEYad+/P0ghFmsCsS9OuC2kz6T6wq94cpzuJmpdUF34XuBJOun\\nPEzEJFWfcbL52qAsSmOT/OSBouqh/UML5oFAVgAAABFhcHAuYm9vbWRyaXZlLmRldgAAAA\\nlib29tZHJpdmUAAAAAAAAABnNoYTUxMgAAAYwAAAArd2ViYXV0aG4tc2stZWNkc2Etc2hh\\nMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQAAAEkAAAAhAJr22rOdrRrnyNTuMg7tZ6hcmyKIYv\\nGHXRjQbflqo/nWAAAAICA9zSUkCP3kwHH009JnEP+JvAaFy+GEftDfE2R6v1FBBQAAAAAA\\nAAAZaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldgAAAOZ7InR5cGUiOiJ3ZWJhdXRobi5nZX\\nQiLCJjaGFsbGVuZ2UiOiJVMU5JVTBsSEFBQUFDV0p2YjIxa2NtbDJaUUFBQUFBQUFBQUdj\\nMmhoTlRFeUFBQUFRTG9hYkxoTEliUWk4RXZYa0xJNzJ1ZndRYVBqemlNOXM2bEdYQXZ4R1\\ngzd1AzcGlSdTJMdFl2UU1IY2JIZmx1blpHSGVPUXVZdlRVem9BMUp4TkRvU3MiLCJvcmln\\naW4iOiJodHRwczovL2FwcC5ib29tZHJpdmUuZGV2IiwiY3Jvc3NPcmlnaW4iOmZhbHNlfQ\\nAAAAA=\\n-----END SSH SIGNATURE-----\\n\",\n      \"wake\": true\n    }\n  ]\n}\n",
        ),
        (
            "RelayEnded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The computer ended the relay. Nothing of it can go on. The page can ask for a new one.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"relay\",\n    \"reason\"\n  ],\n  \"properties\": {\n    \"relay\": {\n      \"description\": \"The relay, by its id.\",\n      \"$ref\": \"shared.schema.json#/$defs/relay\"\n    },\n    \"reason\": {\n      \"description\": \"Why, in lowercase words joined by `_`: `gone`, where the agent's terminal went, or the page sent lines faster than the terminal took them; `time`, where `ends_at` came; `permission`, where the member's key or role stands no more in the computer's copy of the ledger; `ledger`, where the computer can't read that copy; `seal`, where a line did not open or its number was not the next; `stopped`, where `flume host` stops, also before it answered the ask. The list can grow. A reader that does not know the word takes the relay as ended.\",\n      \"type\": \"string\",\n      \"maxLength\": 64,\n      \"pattern\": \"^[a-z0-9]+(_[a-z0-9]+)*$\"\n    }\n  },\n  \"examples\": [\n    {\n      \"relay\": \"6b1f0a52-3c7e-4d18-9f24-8a5de0b7c613\",\n      \"reason\": \"gone\"\n    },\n    {\n      \"relay\": \"6b1f0a52-3c7e-4d18-9f24-8a5de0b7c613\",\n      \"reason\": \"time\"\n    },\n    {\n      \"relay\": \"6b1f0a52-3c7e-4d18-9f24-8a5de0b7c613\",\n      \"reason\": \"ledger\"\n    }\n  ]\n}\n",
        ),
        (
            "RelayKeys",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"One line from the page to the computer, sealed. Within it is one JSON object in UTF-8, at most 16,384 bytes, with exactly one property. `text` is a string, typed as it stands. `keys` is a list of keys by name, pressed in order: `enter`, `tab`, `esc`, `backspace`, `delete`, `insert`, `home`, `end`, `pageup`, `pagedown`, `up`, `down`, `left`, `right`, `space`, `f1` to `f12`, or one printable character, each with any of `ctrl+`, `alt+` and `shift+` before it, in that order. `size` is `{\\\"columns\\\": …, \\\"rows\\\": …}`, whole numbers from 20 to 500 and from 5 to 300, and asks for that size of the terminal. The computer decides, and its next `screen` says the size that holds. `seen` is the `number` of the last `v10.RelayScreen` that the page drew. The page says it for a line of `unread` too, which the computer does not wait for. The computer answers any other object, or a key of another name, with a line of `untyped`, and the relay goes on. The cloud passes the line on and keeps none of it.\",\n  \"x-permission\": \"boomdrive.account.write\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"relay\",\n    \"number\",\n    \"sealed\"\n  ],\n  \"properties\": {\n    \"relay\": {\n      \"description\": \"The relay, by its id.\",\n      \"$ref\": \"shared.schema.json#/$defs/relay\"\n    },\n    \"number\": {\n      \"description\": \"The line's number in its direction, 0 for the first and one more for each. The nonce of the line's seal is 4 zero bytes and this number in 8 bytes, big-endian. A number that is not one more than the last ends the relay.\",\n      \"$ref\": \"shared.schema.json#/$defs/number\"\n    },\n    \"sealed\": {\n      \"description\": \"The line sealed by AES-256-GCM with no associated data, under the key that `v10.RelayOffered` gives for the page's lines, with its 16 bytes of tag after it, in base64url with no padding.\",\n      \"type\": \"string\",\n      \"minLength\": 24,\n      \"maxLength\": 21867,\n      \"pattern\": \"^[A-Za-z0-9_-]+$\"\n    }\n  },\n  \"examples\": [\n    {\n      \"relay\": \"6b1f0a52-3c7e-4d18-9f24-8a5de0b7c613\",\n      \"number\": 0,\n      \"sealed\": \"_XdcppD3feEvjwuXFXFDt1A_APQnSS7RQ0qFAQzt2w\"\n    },\n    {\n      \"relay\": \"6b1f0a52-3c7e-4d18-9f24-8a5de0b7c613\",\n      \"number\": 1,\n      \"sealed\": \"THp-PJALOFMY5WeH28aA7RD0BW2Jn77Ixv2QVNFZqRS4hw\"\n    },\n    {\n      \"relay\": \"6b1f0a52-3c7e-4d18-9f24-8a5de0b7c613\",\n      \"number\": 2,\n      \"sealed\": \"UAdupoNoWbFDv_MWUc5xK_y05MUEEDhYgMw\"\n    }\n  ]\n}\n",
        ),
        (
            "RelayLeft",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The page left the relay, or its connection was lost. The computer ends the relay and answers nothing. The computer takes no notice of a relay that it does not hold.\",\n  \"x-permission\": \"boomdrive.account.write\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"relay\"\n  ],\n  \"properties\": {\n    \"relay\": {\n      \"description\": \"The relay, by its id.\",\n      \"$ref\": \"shared.schema.json#/$defs/relay\"\n    }\n  },\n  \"examples\": [\n    {\n      \"relay\": \"6b1f0a52-3c7e-4d18-9f24-8a5de0b7c613\"\n    }\n  ]\n}\n",
        ),
        (
            "RelayOffered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The computer takes the ask. It gives a key that it made for this relay alone, signed by the key that the account's ledger holds for the computer. Before the page reads or sends a line, it checks three things: the id of the place's computer, which it knew before it asked, is `hst-` and the first 32 hexadecimal digits of the SHA-256 of the key's 32 bytes; the account's ledger, as the cloud gives it to the page, holds the key for that computer, and no later entry revokes it; and the signature verifies under it. The two sides then make the same two keys. ECDH on P-256, of one side's private key and the other side's public key, gives 32 bytes. HKDF with SHA-256 takes them, with the SHA-256 of the bytes that `signature` signs as its salt, and gives 32 bytes for each direction: under the info `boomdrive.v1 terminal relay screen` for the computer's lines, and `boomdrive.v1 terminal relay keys` for the page's. Screens follow at once.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"relay\",\n    \"key\",\n    \"ends_at\",\n    \"signature\"\n  ],\n  \"properties\": {\n    \"relay\": {\n      \"description\": \"The relay, by its id.\",\n      \"$ref\": \"shared.schema.json#/$defs/relay\"\n    },\n    \"key\": {\n      \"description\": \"The computer's public key for this relay.\",\n      \"$ref\": \"shared.schema.json#/$defs/agreement_key\"\n    },\n    \"ends_at\": {\n      \"description\": \"When the relay ends at the latest: 8 hours after the ask's `touched_at`.\",\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    },\n    \"signature\": {\n      \"description\": \"Ed25519 by the computer's key, 64 bytes in base64url with no padding, over the context `boomdrive.v1 terminal relay` and then, each after a NUL byte: the cloud's origin, as version 1 of `stores/ledger` gives one, such as `https://cloud.example`, the relay, the drive, the place, the member, the 65 bytes of the ask's `key`, the 16 bytes of its `nonce`, the 32 bytes of the computer's own key, the 65 bytes of `key` and `ends_at`.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[A-Za-z0-9_-]{85}[AQgw]$\"\n    }\n  },\n  \"examples\": [\n    {\n      \"relay\": \"6b1f0a52-3c7e-4d18-9f24-8a5de0b7c613\",\n      \"key\": \"BA8L69sDpjOobs820ZniOGfyDRhvYyAI8uXo0JpSsv1EmJ6b-jQSCwMTSzcmzY-NRmwtejLIWtEtP9eHPHkT7Bo\",\n      \"ends_at\": \"2026-12-29T04:15:00Z\",\n      \"signature\": \"1ZC_WcD1fZ8xi8m3XLN-g3mq0gURVfG9UzdykPuGqijvHvoaLz24NQ_27U8urRPOucA1gec5L7Ke9H_2jZkjCg\"\n    }\n  ]\n}\n",
        ),
        (
            "RelayRefused",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The computer refuses the ask. It holds no words, since a terminal's own words could stand in them. The page says each reason in its own words.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"relay\",\n    \"reason\"\n  ],\n  \"properties\": {\n    \"relay\": {\n      \"description\": \"The relay, by its id.\",\n      \"$ref\": \"shared.schema.json#/$defs/relay\"\n    },\n    \"reason\": {\n      \"description\": \"Why, in lowercase words joined by `_`: `touch`, where the signature does not verify, its key does not stand for the member, its time is out of bounds, or `key` is no point of P-256; `permission`, where no role of the member on the drive opens a terminal; `ledger`, where the computer can't read its copy of the ledger; `place`, where it holds no such place of that drive, or can't read the place or its own attachment to the drive; `asleep`, where the agent sleeps and `wake` is false; `wake`, where the session did not wake, or waits for room; `ended`, where the agent has ended and its session cannot go on, or its terminal went before its first screen; `terminal`, where the agent's terminal offers no relay, or the computer can't make its key or sign an offer; `busy`, where the computer already carries 8 relays, each ask that it still checks counted among them. The list can grow. A reader that does not know the word takes the relay as refused.\",\n      \"type\": \"string\",\n      \"maxLength\": 64,\n      \"pattern\": \"^[a-z0-9]+(_[a-z0-9]+)*$\"\n    }\n  },\n  \"examples\": [\n    {\n      \"relay\": \"6b1f0a52-3c7e-4d18-9f24-8a5de0b7c613\",\n      \"reason\": \"asleep\"\n    },\n    {\n      \"relay\": \"6b1f0a52-3c7e-4d18-9f24-8a5de0b7c613\",\n      \"reason\": \"touch\"\n    }\n  ]\n}\n",
        ),
        (
            "RelayScreen",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"One line from the computer to the page, sealed. Within it is one JSON object in UTF-8, at most 262,144 bytes, of one of three kinds. `screen` is the terminal's text, with its colours as ANSI escapes. Beside it stand, each only where the terminal gives it, `columns` and `rows`, the terminal's size in characters, and `cursor`, `{\\\"column\\\": …, \\\"row\\\": …}`, both counted from 0. A computer that takes `size` in a line of `v10.RelayKeys` gives `columns` and `rows` with each screen. `unread` is a string that says why no screen is given now, also where the screen is larger than a line. `untyped` is a string that says why the page's last input was not typed, or not all of it, and goes at once. Where the terminal can't type one key of a list, the keys around it are typed. The page takes no notice of a property that it does not know beside these, and leaves the relay at a line that holds none of the three. The computer sends a screen only once the page has seen the last, and then the newest alone. The first screen that changes after a line of `text` or `keys` goes at once, and any other at most ten in a second. The cloud passes the line on and keeps none of it.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"relay\",\n    \"number\",\n    \"sealed\"\n  ],\n  \"properties\": {\n    \"relay\": {\n      \"description\": \"The relay, by its id.\",\n      \"$ref\": \"shared.schema.json#/$defs/relay\"\n    },\n    \"number\": {\n      \"description\": \"The line's number in its direction, 0 for the first and one more for each. The nonce of the line's seal is 4 zero bytes and this number in 8 bytes, big-endian. A number that is not one more than the last ends the relay.\",\n      \"$ref\": \"shared.schema.json#/$defs/number\"\n    },\n    \"sealed\": {\n      \"description\": \"The line sealed by AES-256-GCM with no associated data, under the key that `v10.RelayOffered` gives for the computer's lines, with its 16 bytes of tag after it, in base64url with no padding.\",\n      \"type\": \"string\",\n      \"minLength\": 24,\n      \"maxLength\": 349547,\n      \"pattern\": \"^[A-Za-z0-9_-]+$\"\n    }\n  },\n  \"examples\": [\n    {\n      \"relay\": \"6b1f0a52-3c7e-4d18-9f24-8a5de0b7c613\",\n      \"number\": 0,\n      \"sealed\": \"KQ1_lXuPIRzOG6UFCfwKMcRV-STi_MvddTPHbuoxRcseCljv69_dAEgYYOfDOMcq3IYfHIrwf0TepKvgA-Jq-n-3aPci3IUQDAcxid1-UYBoQ3L43PPOmbBqf1j3PqpOG1jJ1zjgiykuSnW79yUUHL_-elzYdQ\"\n    },\n    {\n      \"relay\": \"6b1f0a52-3c7e-4d18-9f24-8a5de0b7c613\",\n      \"number\": 1,\n      \"sealed\": \"CM7EMSRmAN3tFwaDncYAVtnLLhCWtyVRi86gGxbek50dANL-iNB9LzlIluQV2HVwnIrn8CydkQ\"\n    }\n  ]\n}\n",
        ),
        (
            "Terminals",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"Whether the computer relays an agent's terminal to a member's page. `flume host` sends it only where a `v4.Spoken` of its connection named 10: once at each such connection, and again at each change, each time under a new id. The cloud asks a relay only of a computer whose connection sent true, so a computer that sends none shows no terminal.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"relays\"\n  ],\n  \"properties\": {\n    \"relays\": {\n      \"description\": \"Whether the computer answers `v10.RelayAsked`.\",\n      \"type\": \"boolean\"\n    }\n  },\n  \"examples\": [\n    {\n      \"relays\": true\n    },\n    {\n      \"relays\": false\n    }\n  ]\n}\n",
        ),
    ],
};
