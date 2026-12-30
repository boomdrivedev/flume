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
///Why a place's work ended: its submission landed, it was dropped, it was done, or its launch made no place.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum Ended {
    #[serde(rename = "landed")]
    Landed,
    #[serde(rename = "dropped")]
    Dropped,
    #[serde(rename = "done")]
    Done,
    #[serde(rename = "refused")]
    Refused,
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
///A launch's id, as planning gives it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct LaunchId(pub ::std::string::String);
impl ::std::ops::Deref for LaunchId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<LaunchId> for ::std::string::String {
    fn from(value: LaunchId) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for LaunchId {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A launch as the drive's broker gives it: its id, the lease's number and its expiry, the repository, the kind's identity, the place's name, the brief, the base, the stream, the priority, the intent, the parameters for the kind's command stages, `saved`, the saved commit that it goes on from, and `planned_work`, the unit or the bolt of the drive's plan that it runs. A host saves the commits of a launch's place on the repository's remote, at `refs/sluice/work/<launch>/<lease number>`. `saved` names the launch and the lease of that ref, its head, and the stage that was running. The launch can be an earlier one of the same unit. The new place starts at that stage. A host whose own branch has the head in its history goes on from its branch. A host that has another branch moves it aside and fetches the commit. Any other host fetches the commit. Where `saved` is null or left out, the place starts at its first stage: a host that keeps a branch goes on from that branch, and any other host starts from the base. An offer that no host has taken can be written again at its number with a commit that was saved since, and the newest offer of a number stands.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v9.LaunchOffered")]
pub struct LaunchOffered {
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub base: ::std::option::Option<::std::string::String>,
    pub brief: ::std::string::String,
    pub expires_at: Time,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub intent: ::std::option::Option<::std::string::String>,
    pub kind: ::std::string::String,
    pub launch: LaunchId,
    pub lease: i64,
    pub name: ::std::string::String,
    ///The launch's parameters as text, which flume keeps byte for byte and hands to each of the kind's command stages that asks for them, and never reads or puts in a prompt; or null for a launch that gives none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub parameters: ::std::option::Option<::std::string::String>,
    ///The unit or the bolt of the drive's plan that the launch runs, by its type and the id that Rollway gives it, or null or left out for a launch that no plan started. By it a host knows a branch that it kept of the same unit from another unit's.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub planned_work: ::std::option::Option<LaunchOfferedPlannedWork>,
    pub priority: i64,
    pub repository: ::std::string::String,
    ///The saved commit that the launch goes on from, or null or left out where the offer names none.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub saved: ::std::option::Option<LaunchOfferedSaved>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub stream: ::std::option::Option<::std::string::String>,
}
///The unit or the bolt of the drive's plan that the launch runs, by its type and the id that Rollway gives it, or null or left out for a launch that no plan started. By it a host knows a branch that it kept of the same unit from another unit's.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct LaunchOfferedPlannedWork {
    ///The work's id in Rollway's store.
    pub id: ::std::string::String,
    ///The type of the work. A chore is a unit.
    #[serde(rename = "type")]
    pub type_: LaunchOfferedPlannedWorkType,
}
///The type of the work. A chore is a unit.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum LaunchOfferedPlannedWorkType {
    #[serde(rename = "unit")]
    Unit,
    #[serde(rename = "bolt")]
    Bolt,
}
///The saved commit that the launch goes on from, or null or left out where the offer names none.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct LaunchOfferedSaved {
    ///The saved commit, which the ref of the launch and the lease holds.
    pub head: Revision,
    ///The launch whose place's work was saved: this one, or an earlier one of the same unit.
    pub launch: LaunchId,
    ///The number of the lease that the work was saved under.
    pub lease: i64,
    ///The stage that was running when the commit was saved, by its name in the place.
    pub stage: ::std::string::String,
}
///The launch and the number of the lease that a place runs under, or null for a place that no lease gave.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Lease(pub ::std::option::Option<LeaseInner>);
impl ::std::ops::Deref for Lease {
    type Target = ::std::option::Option<LeaseInner>;
    fn deref(&self) -> &::std::option::Option<LeaseInner> {
        &self.0
    }
}
impl ::std::convert::From<Lease> for ::std::option::Option<LeaseInner> {
    fn from(value: Lease) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<LeaseInner>> for Lease {
    fn from(value: ::std::option::Option<LeaseInner>) -> Self {
        Self(value)
    }
}
///The launch and the number of the lease that a place runs under, or null for a place that no lease gave.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct LeaseInner {
    ///The lease's launch, by the id planning gives it.
    pub launch: ::std::string::String,
    pub number: i64,
}
///The cancel of a request to merge was requested. flume takes the branch out of the merge queue where it has not merged. A cancel can come before its request: the request's status is then `canceled`, and the request does nothing when it comes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v9.MergeCancelRequested")]
pub struct MergeCancelRequested {
    ///When the cancel was requested.
    pub at: Time,
    ///The launch whose request it cancels.
    pub launch: LaunchId,
    ///The number of the request that it cancels.
    pub request_number: RequestNumber,
}
///The merge of a base place's branch was requested, at the commit that its caller judged. A request made again under its number is the same request. flume queues nothing where the branch stands at another commit than `head`, or while a place on it is active, and says so by `v9.MergeStatusChanged`. Where the request's cancel came before it, it does nothing when it comes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v9.MergeRequested")]
pub struct MergeRequested {
    ///When it was requested.
    pub at: Time,
    ///The commit of the branch that the caller judged, by its full id.
    pub head: Revision,
    ///The launch of the base place whose branch is to be merged.
    pub launch: LaunchId,
    pub request_number: RequestNumber,
}
///The status of a request to merge a branch. `queued`: the branch is in the merge queue. `canceled`: the request was canceled before it merged. `merged`: the merge came before the cancel. `blocked`: nothing was queued, since a place on the branch has not ended. `head-changed`: nothing was queued, since the branch stands at another commit than the request names. `rejected`: nothing was queued, for the reason that the event gives. `failed`: the merge conflicted or failed, and its fixes are past their bound.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum MergeStatus {
    #[serde(rename = "queued")]
    Queued,
    #[serde(rename = "canceled")]
    Canceled,
    #[serde(rename = "merged")]
    Merged,
    #[serde(rename = "blocked")]
    Blocked,
    #[serde(rename = "head-changed")]
    HeadChanged,
    #[serde(rename = "rejected")]
    Rejected,
    #[serde(rename = "failed")]
    Failed,
}
///The status of a request to merge a branch changed, as flume read it. A request can have several statuses, `queued` and then `canceled` among them, and the newest in the store's order stands.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v9.MergeStatusChanged")]
pub struct MergeStatusChanged {
    ///Each active place on the branch that blocks the request, by its id, and empty for every status but `blocked`.
    pub active_places: ::std::vec::Vec<PlaceId>,
    ///When the status changed.
    pub at: Time,
    ///Where the branch stood when flume wrote this, by its commit's full id, or null where flume knows none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub head: ::std::option::Option<::std::string::String>,
    ///The launch whose request it is.
    pub launch: LaunchId,
    ///The base place, by its id, or null where the host knows none for the launch.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub place: ::std::option::Option<::std::string::String>,
    ///flume's own words for the status, or null.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub reason: ::std::option::Option<::std::string::String>,
    pub request_number: RequestNumber,
    pub status: MergeStatus,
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
///A member's claim of their move on a place's question: the move's id, its place, its question and the member, with the envelope they signed, a DSSE envelope of an in-toto statement of the move, its drive and the SHA-256 of the question as the member read it, signed by one touch of their passkey in timber-claim. The digest is that of the question's words, or, where it was asked as a set, of the set in RFC 8785's canonical JSON, whatever the move. The store's own method writes it after the v1.MoveMade it names, in the same push, once the Account's ledger took the signature as the member's. flume does nothing of it: it does the move from its v1.MoveMade.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v9.MoveSigned")]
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
pub struct MoveSignedEnvelopeSignaturesItem {
    ///The signing key's fingerprint, as ssh-keygen -l prints it.
    pub keyid: ::std::string::String,
    ///The SSHSIG blob of the signature, in timber-claim over DSSE's encoding of the statement, in standard base64.
    pub sig: ::std::string::String,
}
///A place's work ended: landed, dropped, done or refused, with the commit that landed, flume's words for the end, and the head of the branch that flume keeps. A place ends once. An end can come late, after its launch's lease took a newer number: flume stops the agent of the place at once, and drops the place only once the merge queue ended its submission with no merge. Such an end counts. Where it is `landed`, it ends the launch. Where it is `dropped`, the launch goes on under the newer number.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v9.PlaceEnded")]
pub struct PlaceEnded {
    ///The commit that landed, by its full id, or null for an end that landed nothing.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub commit: ::std::option::Option<::std::string::String>,
    ///When flume read or took the end.
    pub ended_at: Time,
    ///Where the branch that flume keeps stood when flume wrote the end, by its commit's full id: the place's own branch, or, for a refusal, the one that flume keeps for the same repository, kind and name. It is null or left out where flume keeps none.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub head: ::std::option::Option<::std::string::String>,
    ///The launch's id, as the place's launch gave it, or null or left out where it gave none.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub launch: ::std::option::Option<::std::string::String>,
    pub lease: Lease,
    pub outcome: Ended,
    pub place: PlaceId,
    ///flume's own words for the end, or null or left out where it has none.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reason: ::std::option::Option<::std::string::String>,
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
///A place was launched: the id that its caller gave the launch, its name, its kind's identity, its repository, its branch and base, when it was launched, the stream its agents run in and its priority at the launch. A place launches once, whoever launched it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v9.PlaceLaunched")]
pub struct PlaceLaunched {
    pub base: ::std::string::String,
    ///The place's branch, or empty for a standing role's place, which works on no branch of its own.
    pub branch: ::std::string::String,
    ///The kind's identity as its source spells it, `<source>/<name>@<version>`.
    pub kind: ::std::string::String,
    ///The id that the caller gave the launch, or null or left out where it gave none. Under a lease it is the lease's launch, so that a reader finds a launch's place by this property alone.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub launch: ::std::option::Option<::std::string::String>,
    ///The launch's time.
    pub launched_at: Time,
    pub lease: Lease,
    pub name: ::std::string::String,
    pub place: PlaceId,
    ///The place's priority at the launch. A higher priority starts first, and a priority may be below zero.
    pub priority: i64,
    ///The repository by its `owner/name` on its forge alone, or null where its clone has no forge origin.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub repository: ::std::option::Option<::std::string::String>,
    ///The name of the stream the place's agents run in, fixed at the launch.
    pub stream: ::std::string::String,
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
///The number of a request to merge a bolt's branch, from 1 for each launch of the bolt. A request made again under its number is the same request.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct RequestNumber(pub i64);
impl ::std::ops::Deref for RequestNumber {
    type Target = i64;
    fn deref(&self) -> &i64 {
        &self.0
    }
}
impl ::std::convert::From<RequestNumber> for i64 {
    fn from(value: RequestNumber) -> Self {
        value.0
    }
}
impl ::std::convert::From<i64> for RequestNumber {
    fn from(value: i64) -> Self {
        Self(value)
    }
}
///A commit, by its full id as sluice names it: 40 hexadecimal digits for SHA-1, or 64 for SHA-256.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Revision(pub ::std::string::String);
impl ::std::ops::Deref for Revision {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Revision> for ::std::string::String {
    fn from(value: Revision) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Revision {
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
impl ::livestore_schema::SchemaType for Ended {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "landed",
            "dropped",
            "done",
            "refused",
        ])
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
impl ::livestore_schema::SchemaType for LaunchId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for LaunchOfferedPlannedWork {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("id", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
            (
                "type",
                <LaunchOfferedPlannedWorkType as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for LaunchOfferedPlannedWorkType {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["unit", "bolt"])
    }
}
impl ::livestore_schema::SchemaType for LaunchOfferedSaved {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("head", <Revision as ::livestore_schema::SchemaType>::schema()),
            ("launch", <LaunchId as ::livestore_schema::SchemaType>::schema()),
            ("lease", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "stage",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for Lease {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<LeaseInner> as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for LeaseInner {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "launch",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("number", <i64 as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for MergeStatus {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "queued",
            "canceled",
            "merged",
            "blocked",
            "head-changed",
            "rejected",
            "failed",
        ])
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
impl ::livestore_schema::SchemaType for RequestNumber {
    fn schema() -> ::livestore_schema::ValueSchema {
        <i64 as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Revision {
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
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"The definitions that version 9's events share: the ids of a place, a question and a move, each of the form version 1 gives it, and a delivery's key, a reader, the way a delivery was handed over and a time, each as weir-delivery reads it (weir-delivery-alone-spells-a-deliverys-records); a launch's id, a lease and a place's end, as versions 7, 8 and 1 have them; a commit; and a request to merge with its status.\",\n  \"$defs\": {\n    \"place_id\": {\n      \"description\": \"A place's id in flume's store: the 32 hexadecimal digits of its launch's trace.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"question_id\": {\n      \"description\": \"A question's id: a UUID version 7, hyphenated and in lower case, of the time flume first read the question, which flume makes when it first asks the question and keeps for it.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"move_id\": {\n      \"description\": \"A member's move's id: a UUID version 7, hyphenated and in lower case, which the member's page makes when it makes the move.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"key\": {\n      \"description\": \"The key a delivery is recorded under, which names it alone in its store: an end's `<kind>--<name>/<token>/<end key>`, or a message's `message/<stream>/<role>/<token>`. One line, never empty, with no space or tab at either end.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[^ \\\\t\\\\r\\\\n]([^\\\\r\\\\n]*[^ \\\\t\\\\r\\\\n])?$\"\n    },\n    \"reader\": {\n      \"description\": \"A reader of a delivery, a recipient as flume names it. One line, never empty, with no space or tab at either end.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[^ \\\\t\\\\r\\\\n]([^\\\\r\\\\n]*[^ \\\\t\\\\r\\\\n])?$\"\n    },\n    \"way\": {\n      \"description\": \"The way a delivery was handed over, such as `notice`, `inbox`, `wait` or `message`. One line, never empty, with no space or tab at either end.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[^ \\\\t\\\\r\\\\n]([^\\\\r\\\\n]*[^ \\\\t\\\\r\\\\n])?$\"\n    },\n    \"time\": {\n      \"description\": \"A moment, in RFC 3339 with its offset, kept as written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"launch_id\": {\n      \"description\": \"A launch's id, as planning gives it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"pattern\": \"^[A-Za-z0-9_-]+$\"\n    },\n    \"lease\": {\n      \"description\": \"The launch and the number of the lease that a place runs under, or null for a place that no lease gave.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"launch\", \"number\"],\n      \"properties\": {\n        \"launch\": {\n          \"description\": \"The lease's launch, by the id planning gives it.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 64,\n          \"pattern\": \"^[A-Za-z0-9_-]+$\"\n        },\n        \"number\": {\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        }\n      }\n    },\n    \"ended\": {\n      \"description\": \"Why a place's work ended: its submission landed, it was dropped, it was done, or its launch made no place.\",\n      \"type\": \"string\",\n      \"enum\": [\"landed\", \"dropped\", \"done\", \"refused\"]\n    },\n    \"revision\": {\n      \"description\": \"A commit, by its full id as sluice names it: 40 hexadecimal digits for SHA-1, or 64 for SHA-256.\",\n      \"type\": \"string\",\n      \"pattern\": \"^([0-9a-f]{40}|[0-9a-f]{64})$\"\n    },\n    \"request_number\": {\n      \"description\": \"The number of a request to merge a bolt's branch, from 1 for each launch of the bolt. A request made again under its number is the same request.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"merge_status\": {\n      \"description\": \"The status of a request to merge a branch. `queued`: the branch is in the merge queue. `canceled`: the request was canceled before it merged. `merged`: the merge came before the cancel. `blocked`: nothing was queued, since a place on the branch has not ended. `head-changed`: nothing was queued, since the branch stands at another commit than the request names. `rejected`: nothing was queued, for the reason that the event gives. `failed`: the merge conflicted or failed, and its fixes are past their bound.\",\n      \"type\": \"string\",\n      \"enum\": [\"queued\", \"canceled\", \"merged\", \"blocked\", \"head-changed\", \"rejected\", \"failed\"]\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "Confirmation",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A reader's confirmation of the last delivery it took, by its key: its position in the store moves to that delivery's number. It holds no number. It replaces v4.Confirmation, and is in weir's one form, weir-confirmation/3.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"format\", \"key\", \"reader\", \"at\"],\n  \"properties\": {\n    \"format\": {\n      \"type\": \"string\",\n      \"const\": \"weir-confirmation/3\",\n      \"description\": \"The confirmation's format and major.\"\n    },\n    \"key\": {\n      \"$ref\": \"shared.schema.json#/$defs/key\"\n    },\n    \"reader\": {\n      \"$ref\": \"shared.schema.json#/$defs/reader\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When the reader confirmed it.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"format\": \"weir-confirmation/3\",\n      \"key\": \"fix--tidy-logs/1a2b3c4d/stage/code/1/delivered\",\n      \"reader\": \"ops\",\n      \"at\": \"2026-12-08T09:42:00Z\"\n    },\n    {\n      \"format\": \"weir-confirmation/3\",\n      \"key\": \"message/east/planner/0f1e2d3c\",\n      \"reader\": \"east/planner\",\n      \"at\": \"2026-12-08T10:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "Delivery",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A delivery recorded once under its key for its readers: an end of a place to its recipients, or a message to a role's address, with when it was recorded and when it expires. It holds no number: its number is its place in the store's settled order. The write that records an end commits its delivery first. It replaces v4.Delivery, and is in weir's one form, weir-delivery/3.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"format\", \"key\", \"readers\", \"message\", \"recorded_at\", \"expires_at\"],\n  \"properties\": {\n    \"format\": {\n      \"type\": \"string\",\n      \"const\": \"weir-delivery/3\",\n      \"description\": \"The delivery's format and major.\"\n    },\n    \"key\": {\n      \"$ref\": \"shared.schema.json#/$defs/key\"\n    },\n    \"readers\": {\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/reader\"\n      },\n      \"description\": \"Each reader it is for, at least one; weir-delivery refuses one named twice.\"\n    },\n    \"message\": {\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"description\": \"The words every reader is given: an end's notice but its way to confirm, or a message's sender and words.\"\n    },\n    \"recorded_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it was recorded.\"\n    },\n    \"expires_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it expires, fixed when it was recorded.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"format\": \"weir-delivery/3\",\n      \"key\": \"fix--tidy-logs/1a2b3c4d/stage/code/1/delivered\",\n      \"readers\": [\"ops\", \"acme/planner\"],\n      \"message\": \"fix--tidy-logs: code delivered.\",\n      \"recorded_at\": \"2026-12-08T09:40:00Z\",\n      \"expires_at\": \"2026-12-15T09:40:00Z\"\n    },\n    {\n      \"format\": \"weir-delivery/3\",\n      \"key\": \"message/east/planner/0f1e2d3c\",\n      \"readers\": [\"east/planner\"],\n      \"message\": \"ops messages east/planner:\\nthe nightly job failed\",\n      \"recorded_at\": \"2026-12-08T10:20:00Z\",\n      \"expires_at\": \"2026-12-10T10:20:00Z\"\n    }\n  ]\n}\n",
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
            "LaunchOffered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A launch as the drive's broker gives it: its id, the lease's number and its expiry, the repository, the kind's identity, the place's name, the brief, the base, the stream, the priority, the intent, the parameters for the kind's command stages, `saved`, the saved commit that it goes on from, and `planned_work`, the unit or the bolt of the drive's plan that it runs. A host saves the commits of a launch's place on the repository's remote, at `refs/sluice/work/<launch>/<lease number>`. `saved` names the launch and the lease of that ref, its head, and the stage that was running. The launch can be an earlier one of the same unit. The new place starts at that stage. A host whose own branch has the head in its history goes on from its branch. A host that has another branch moves it aside and fetches the commit. Any other host fetches the commit. Where `saved` is null or left out, the place starts at its first stage: a host that keeps a branch goes on from that branch, and any other host starts from the base. An offer that no host has taken can be written again at its number with a commit that was saved since, and the newest offer of a number stands.\",\n  \"x-permission\": \"boomdrive.launch.offer\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"launch\",\n    \"lease\",\n    \"expires_at\",\n    \"repository\",\n    \"kind\",\n    \"name\",\n    \"brief\",\n    \"base\",\n    \"stream\",\n    \"priority\",\n    \"intent\",\n    \"parameters\"\n  ],\n  \"properties\": {\n    \"launch\": { \"$ref\": \"shared.schema.json#/$defs/launch_id\" },\n    \"lease\": {\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"expires_at\": { \"$ref\": \"shared.schema.json#/$defs/time\" },\n    \"repository\": {\n      \"type\": \"string\",\n      \"maxLength\": 200,\n      \"pattern\": \"^[A-Za-z0-9][A-Za-z0-9_.-]*/[A-Za-z0-9_.-]+$\"\n    },\n    \"kind\": {\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 300\n    },\n    \"name\": {\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"brief\": {\n      \"type\": \"string\",\n      \"minLength\": 0,\n      \"maxLength\": 32768\n    },\n    \"base\": {\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 300\n    },\n    \"stream\": {\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 200\n    },\n    \"priority\": { \"type\": \"integer\", \"maximum\": 9007199254740991 },\n    \"intent\": {\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 200\n    },\n    \"parameters\": {\n      \"description\": \"The launch's parameters as text, which flume keeps byte for byte and hands to each of the kind's command stages that asks for them, and never reads or puts in a prompt; or null for a launch that gives none.\",\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 16384\n    },\n    \"saved\": {\n      \"description\": \"The saved commit that the launch goes on from, or null or left out where the offer names none.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"launch\", \"lease\", \"head\", \"stage\"],\n      \"properties\": {\n        \"launch\": {\n          \"description\": \"The launch whose place's work was saved: this one, or an earlier one of the same unit.\",\n          \"$ref\": \"shared.schema.json#/$defs/launch_id\"\n        },\n        \"lease\": {\n          \"description\": \"The number of the lease that the work was saved under.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"head\": {\n          \"description\": \"The saved commit, which the ref of the launch and the lease holds.\",\n          \"$ref\": \"shared.schema.json#/$defs/revision\"\n        },\n        \"stage\": {\n          \"description\": \"The stage that was running when the commit was saved, by its name in the place.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 300\n        }\n      }\n    },\n    \"planned_work\": {\n      \"description\": \"The unit or the bolt of the drive's plan that the launch runs, by its type and the id that Rollway gives it, or null or left out for a launch that no plan started. By it a host knows a branch that it kept of the same unit from another unit's.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"type\", \"id\"],\n      \"properties\": {\n        \"type\": {\n          \"description\": \"The type of the work. A chore is a unit.\",\n          \"type\": \"string\",\n          \"enum\": [\"unit\", \"bolt\"]\n        },\n        \"id\": {\n          \"description\": \"The work's id in Rollway's store.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[0-9a-f]{32}$\"\n        }\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n      \"lease\": 1,\n      \"expires_at\": \"2026-12-24T09:30:00Z\",\n      \"repository\": \"acme/site\",\n      \"kind\": \"acme/bolt@1\",\n      \"name\": \"orders-exported-as-csv\",\n      \"brief\": \"\",\n      \"base\": \"main\",\n      \"stream\": null,\n      \"priority\": 0,\n      \"intent\": null,\n      \"parameters\": null,\n      \"saved\": null,\n      \"planned_work\": {\n        \"type\": \"bolt\",\n        \"id\": \"a2fd697b8fc88845934e3ac225cbf08d\"\n      }\n    },\n    {\n      \"launch\": \"lch-7034704878bf24b504bbad616e392bb4\",\n      \"lease\": 1,\n      \"expires_at\": \"2026-12-24T09:32:00Z\",\n      \"repository\": \"acme/site\",\n      \"kind\": \"flume/change@1\",\n      \"name\": \"write-the-rows\",\n      \"brief\": \"Write each order as one row for each line.\",\n      \"base\": \"bolt/orders-exported-as-csv\",\n      \"stream\": null,\n      \"priority\": 0,\n      \"intent\": null,\n      \"parameters\": null,\n      \"saved\": null,\n      \"planned_work\": {\n        \"type\": \"unit\",\n        \"id\": \"554bbe2532433dc4b4c79ab0d4fa6780\"\n      }\n    },\n    {\n      \"launch\": \"lch-9ff5ace8b34aa3f1a6b413bf3caaae5b\",\n      \"lease\": 1,\n      \"expires_at\": \"2026-12-24T10:30:00Z\",\n      \"repository\": \"acme/site\",\n      \"kind\": \"flume/change@1\",\n      \"name\": \"name-each-column\",\n      \"brief\": \"Name each column in the first row.\",\n      \"base\": \"bolt/orders-exported-as-csv\",\n      \"stream\": null,\n      \"priority\": 0,\n      \"intent\": null,\n      \"parameters\": null,\n      \"saved\": null,\n      \"planned_work\": {\n        \"type\": \"unit\",\n        \"id\": \"c03bb9317777ad1c77de97aebe4b6ce5\"\n      }\n    },\n    {\n      \"launch\": \"lch-d61ee6289bc8b6f7c80277f9c2c4475e\",\n      \"lease\": 1,\n      \"expires_at\": \"2026-12-24T10:55:00Z\",\n      \"repository\": \"acme/site\",\n      \"kind\": \"flume/change@1\",\n      \"name\": \"name-each-column\",\n      \"brief\": \"Name each column in the first row.\\n\\nKeep one row for each line, and name the columns as the page names them.\",\n      \"base\": \"bolt/orders-exported-as-csv\",\n      \"stream\": null,\n      \"priority\": 0,\n      \"intent\": null,\n      \"parameters\": null,\n      \"saved\": {\n        \"launch\": \"lch-9ff5ace8b34aa3f1a6b413bf3caaae5b\",\n        \"lease\": 1,\n        \"head\": \"af11981ea066f1c2a50b6eb92f0930a98e75888a\",\n        \"stage\": \"code\"\n      },\n      \"planned_work\": {\n        \"type\": \"unit\",\n        \"id\": \"c03bb9317777ad1c77de97aebe4b6ce5\"\n      }\n    },\n    {\n      \"launch\": \"lch-4aabd9c3fca053f6223cd91e69eecca9\",\n      \"lease\": 1,\n      \"expires_at\": \"2026-12-24T11:41:00Z\",\n      \"repository\": \"acme/site\",\n      \"kind\": \"flume/change@1\",\n      \"name\": \"link-the-export\",\n      \"brief\": \"Link the export from the page of orders.\",\n      \"base\": \"bolt/orders-exported-as-csv\",\n      \"stream\": null,\n      \"priority\": 0,\n      \"intent\": null,\n      \"parameters\": null,\n      \"saved\": null,\n      \"planned_work\": {\n        \"type\": \"unit\",\n        \"id\": \"0da36c53606008af74355ed27a3d33a7\"\n      }\n    },\n    {\n      \"launch\": \"lch-c44732bc6c82fe6d4dd09845146242c6\",\n      \"lease\": 2,\n      \"expires_at\": \"2026-12-24T14:45:00Z\",\n      \"repository\": \"acme/site\",\n      \"kind\": \"flume/chore@1\",\n      \"name\": \"fix-the-footer\",\n      \"brief\": \"Give the footer the shop's new address.\",\n      \"base\": \"main\",\n      \"stream\": null,\n      \"priority\": 0,\n      \"intent\": null,\n      \"parameters\": null,\n      \"saved\": null\n    },\n    {\n      \"launch\": \"lch-c44732bc6c82fe6d4dd09845146242c6\",\n      \"lease\": 2,\n      \"expires_at\": \"2026-12-24T15:10:00Z\",\n      \"repository\": \"acme/site\",\n      \"kind\": \"flume/chore@1\",\n      \"name\": \"fix-the-footer\",\n      \"brief\": \"Give the footer the shop's new address.\",\n      \"base\": \"main\",\n      \"stream\": null,\n      \"priority\": 0,\n      \"intent\": null,\n      \"parameters\": null,\n      \"saved\": { \"launch\": \"lch-c44732bc6c82fe6d4dd09845146242c6\", \"lease\": 1, \"head\": \"9751096ebec747e6e3c248e839f4d96c88528886\", \"stage\": \"code\" }\n    }\n  ]\n}\n",
        ),
        (
            "MergeCancelRequested",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The cancel of a request to merge was requested. flume takes the branch out of the merge queue where it has not merged. A cancel can come before its request: the request's status is then `canceled`, and the request does nothing when it comes.\",\n  \"x-permission\": \"rollway.run\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"launch\", \"request_number\", \"at\"],\n  \"properties\": {\n    \"launch\": {\n      \"description\": \"The launch whose request it cancels.\",\n      \"$ref\": \"shared.schema.json#/$defs/launch_id\"\n    },\n    \"request_number\": {\n      \"description\": \"The number of the request that it cancels.\",\n      \"$ref\": \"shared.schema.json#/$defs/request_number\"\n    },\n    \"at\": {\n      \"description\": \"When the cancel was requested.\",\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n      \"request_number\": 1,\n      \"at\": \"2026-12-24T11:25:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "MergeRequested",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The merge of a base place's branch was requested, at the commit that its caller judged. A request made again under its number is the same request. flume queues nothing where the branch stands at another commit than `head`, or while a place on it is active, and says so by `v9.MergeStatusChanged`. Where the request's cancel came before it, it does nothing when it comes.\",\n  \"x-permission\": \"rollway.run\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"launch\", \"request_number\", \"head\", \"at\"],\n  \"properties\": {\n    \"launch\": {\n      \"description\": \"The launch of the base place whose branch is to be merged.\",\n      \"$ref\": \"shared.schema.json#/$defs/launch_id\"\n    },\n    \"request_number\": { \"$ref\": \"shared.schema.json#/$defs/request_number\" },\n    \"head\": {\n      \"description\": \"The commit of the branch that the caller judged, by its full id.\",\n      \"$ref\": \"shared.schema.json#/$defs/revision\"\n    },\n    \"at\": { \"description\": \"When it was requested.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n      \"request_number\": 1,\n      \"head\": \"056c3fe5cfcbc85096f914c1e68d74ea88856225\",\n      \"at\": \"2026-12-24T11:21:00Z\"\n    },\n    {\n      \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n      \"request_number\": 2,\n      \"head\": \"056c3fe5cfcbc85096f914c1e68d74ea88856225\",\n      \"at\": \"2026-12-24T11:27:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "MergeStatusChanged",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The status of a request to merge a branch changed, as flume read it. A request can have several statuses, `queued` and then `canceled` among them, and the newest in the store's order stands.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"launch\",\n    \"request_number\",\n    \"place\",\n    \"status\",\n    \"active_places\",\n    \"head\",\n    \"reason\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"launch\": {\n      \"description\": \"The launch whose request it is.\",\n      \"$ref\": \"shared.schema.json#/$defs/launch_id\"\n    },\n    \"request_number\": { \"$ref\": \"shared.schema.json#/$defs/request_number\" },\n    \"place\": {\n      \"description\": \"The base place, by its id, or null where the host knows none for the launch.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"status\": { \"$ref\": \"shared.schema.json#/$defs/merge_status\" },\n    \"active_places\": {\n      \"description\": \"Each active place on the branch that blocks the request, by its id, and empty for every status but `blocked`.\",\n      \"type\": \"array\",\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/place_id\" }\n    },\n    \"head\": {\n      \"description\": \"Where the branch stood when flume wrote this, by its commit's full id, or null where flume knows none.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^([0-9a-f]{40}|[0-9a-f]{64})$\"\n    },\n    \"reason\": {\n      \"description\": \"flume's own words for the status, or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 8000\n    },\n    \"at\": { \"description\": \"When the status changed.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n      \"request_number\": 1,\n      \"place\": \"0e561532132caa1b2c99273b1a7167e0\",\n      \"status\": \"queued\",\n      \"active_places\": [],\n      \"head\": \"056c3fe5cfcbc85096f914c1e68d74ea88856225\",\n      \"reason\": null,\n      \"at\": \"2026-12-24T11:22:00Z\"\n    },\n    {\n      \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n      \"request_number\": 1,\n      \"place\": \"0e561532132caa1b2c99273b1a7167e0\",\n      \"status\": \"canceled\",\n      \"active_places\": [],\n      \"head\": \"056c3fe5cfcbc85096f914c1e68d74ea88856225\",\n      \"reason\": null,\n      \"at\": \"2026-12-24T11:26:00Z\"\n    },\n    {\n      \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n      \"request_number\": 2,\n      \"place\": \"0e561532132caa1b2c99273b1a7167e0\",\n      \"status\": \"queued\",\n      \"active_places\": [],\n      \"head\": \"056c3fe5cfcbc85096f914c1e68d74ea88856225\",\n      \"reason\": null,\n      \"at\": \"2026-12-24T11:28:00Z\"\n    },\n    {\n      \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n      \"request_number\": 1,\n      \"place\": \"0e561532132caa1b2c99273b1a7167e0\",\n      \"status\": \"blocked\",\n      \"active_places\": [\"d5b65947a8272bd63b29b3b571c5fdab\"],\n      \"head\": \"16bc47d7376ede038af5e871c58aaaaf0277606f\",\n      \"reason\": \"A place on the branch has not ended: name-each-column.\",\n      \"at\": \"2026-12-24T10:40:00Z\"\n    },\n    {\n      \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n      \"request_number\": 1,\n      \"place\": \"0e561532132caa1b2c99273b1a7167e0\",\n      \"status\": \"head-changed\",\n      \"active_places\": [],\n      \"head\": \"f8e29370a23217f1b265237d6456bdcc1e7f5ce6\",\n      \"reason\": \"The branch stands at f8e29370a232, and the request names 056c3fe5cfcb.\",\n      \"at\": \"2026-12-24T11:22:00Z\"\n    },\n    {\n      \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n      \"request_number\": 1,\n      \"place\": \"0e561532132caa1b2c99273b1a7167e0\",\n      \"status\": \"merged\",\n      \"active_places\": [],\n      \"head\": \"056c3fe5cfcbc85096f914c1e68d74ea88856225\",\n      \"reason\": \"The merge came before the cancel.\",\n      \"at\": \"2026-12-24T11:26:00Z\"\n    },\n    {\n      \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n      \"request_number\": 1,\n      \"place\": \"0e561532132caa1b2c99273b1a7167e0\",\n      \"status\": \"failed\",\n      \"active_places\": [],\n      \"head\": \"056c3fe5cfcbc85096f914c1e68d74ea88856225\",\n      \"reason\": \"The branch conflicts with main, and no fix of it passed.\",\n      \"at\": \"2026-12-24T12:10:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "MoveSigned",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A member's claim of their move on a place's question: the move's id, its place, its question and the member, with the envelope they signed, a DSSE envelope of an in-toto statement of the move, its drive and the SHA-256 of the question as the member read it, signed by one touch of their passkey in timber-claim. The digest is that of the question's words, or, where it was asked as a set, of the set in RFC 8785's canonical JSON, whatever the move. The store's own method writes it after the v1.MoveMade it names, in the same push, once the Account's ledger took the signature as the member's. flume does nothing of it: it does the move from its v1.MoveMade.\",\n  \"x-permission\": \"boomdrive.rail.answer\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"move\",\n    \"place\",\n    \"question\",\n    \"by\",\n    \"envelope\"\n  ],\n  \"properties\": {\n    \"move\": {\n      \"$ref\": \"shared.schema.json#/$defs/move_id\"\n    },\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\"\n    },\n    \"question\": {\n      \"$ref\": \"shared.schema.json#/$defs/question_id\"\n    },\n    \"by\": {\n      \"description\": \"The member's id.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"envelope\": {\n      \"description\": \"The claim as the member signed it: DSSE's JSON envelope of the statement, with one signature.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"payloadType\",\n        \"payload\",\n        \"signatures\"\n      ],\n      \"properties\": {\n        \"payloadType\": {\n          \"description\": \"The payload type of an in-toto statement.\",\n          \"type\": \"string\",\n          \"const\": \"application/vnd.in-toto+json\"\n        },\n        \"payload\": {\n          \"description\": \"The statement's bytes, RFC 8785's canonical JSON in UTF-8, in standard base64.\",\n          \"type\": \"string\",\n          \"maxLength\": 65536,\n          \"pattern\": \"^(?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?$\"\n        },\n        \"signatures\": {\n          \"description\": \"The one signature of the statement.\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"maxItems\": 1,\n          \"items\": {\n            \"type\": \"object\",\n            \"additionalProperties\": false,\n            \"required\": [\n              \"keyid\",\n              \"sig\"\n            ],\n            \"properties\": {\n              \"keyid\": {\n                \"description\": \"The signing key's fingerprint, as ssh-keygen -l prints it.\",\n                \"type\": \"string\",\n                \"pattern\": \"^SHA256:[A-Za-z0-9+/]{43}$\"\n              },\n              \"sig\": {\n                \"description\": \"The SSHSIG blob of the signature, in timber-claim over DSSE's encoding of the statement, in standard base64.\",\n                \"type\": \"string\",\n                \"pattern\": \"^(?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?$\"\n              }\n            }\n          }\n        }\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"move\": \"019ad3b0-1a00-7b11-8c22-3d44e55f6071\",\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"question\": \"019ad3a4-5b00-7a3c-9e21-4f0d6b7c8a91\",\n      \"by\": \"member-7f3a\",\n      \"envelope\": {\n        \"payloadType\": \"application/vnd.in-toto+json\",\n        \"payload\": \"eyJfdHlwZSI6Imh0dHBzOi8vaW4tdG90by5pby9TdGF0ZW1lbnQvdjEiLCJwcmVkaWNhdGUiOnsiYm9keSI6eyJieSI6Im1lbWJlci03ZjNhIiwiZHJpdmUiOiI0ZGRhMjk2My03N2ZhLTg2YzktYTA1Ny0wMzMzZjA1ODc3OTEiLCJpZCI6IjAxOWFkM2IwLTFhMDAtN2IxMS04YzIyLTNkNDRlNTVmNjA3MSIsImxlYXNlIjpudWxsLCJtYWRlX2F0IjoiMjAyNi0xMS0zMFQwOTozMDowMFoiLCJtb3ZlIjoiYW5zd2VyIiwicGxhY2UiOiIwYWY3NjUxOTE2Y2Q0M2RkODQ0OGViMjExYzgwMzE5YyIsInF1ZXN0aW9uIjoiMDE5YWQzYTQtNWIwMC03YTNjLTllMjEtNGYwZDZiN2M4YTkxIiwid29yZHMiOiJtYWluLCBhcyB0aGUgYnJpZWYgbmFtZXMgaXQuIn19LCJwcmVkaWNhdGVUeXBlIjoiaHR0cHM6Ly9ib29tZHJpdmUuZGV2L2NsYWltL2Fuc3dlci92MSIsInN1YmplY3QiOlt7ImRpZ2VzdCI6eyJzaGEyNTYiOiI1M2M2NjlhMjZlMTg4YjQxZTBjNGVmOGVmNzY5NGZkMzI2MzFlNzExMWQwNmQyNzQ4NDJkNzBkNWU5NGZkOTExIn0sIm5hbWUiOiIwMTlhZDNhNC01YjAwLTdhM2MtOWUyMS00ZjBkNmI3YzhhOTEifV19\",\n        \"signatures\": [\n          {\n            \"keyid\": \"SHA256:2iO3koGaTXNpslvwugvxfEQjp1S0OAngwT0Q0+HqjGo\",\n            \"sig\": \"U1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQAAAAhuaXN0cDI1NgAAAEEEbe3tZBucyPRP1fqvA7ieMN5vOIaqKONadTx60RqYJud9ElXepngTmRbdUJkN4fHtAjdG3ZxtNV3sdvGKDMsgWAAAABFhcHAuYm9vbWRyaXZlLmRldgAAAAx0aW1iZXItY2xhaW0AAAAAAAAABnNoYTUxMgAAAZAAAAArd2ViYXV0aG4tc2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQAAAEkAAAAgBbXRiY6wL9aJ88pSwnkxZ2NJWNgv9SC3OGA5Z+CSgzkAAAAhALKcFSdtJeXoSUXrv5LzTDFd7a4cD3XTQZNuaBxMBnvMBQAAAAEAAAAZaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldgAAAOp7InR5cGUiOiJ3ZWJhdXRobi5nZXQiLCJjaGFsbGVuZ2UiOiJVMU5JVTBsSEFBQUFESFJwYldKbGNpMWpiR0ZwYlFBQUFBQUFBQUFHYzJoaE5URXlBQUFBUUQ3cVFReUZBOXRkY0hXb2RqTGVUYklJdUx3bjljcXVsYjV4ejhkVmFmLVNjM3JzSUpLbXpLb2tRMTlGVkJLcTZvWGpWU1lXS2k3aFhXTkpJQ2JVQzNRIiwib3JpZ2luIjoiaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldiIsImNyb3NzT3JpZ2luIjpmYWxzZX0AAAAA\"\n          }\n        ]\n      }\n    },\n    {\n      \"move\": \"019ad3b2-d920-7e44-bf55-6077182930a4\",\n      \"place\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n      \"question\": \"019ad3a6-ec80-7f02-8b5d-2c4e6a8b0d13\",\n      \"by\": \"member-2b9c\",\n      \"envelope\": {\n        \"payloadType\": \"application/vnd.in-toto+json\",\n        \"payload\": \"eyJfdHlwZSI6Imh0dHBzOi8vaW4tdG90by5pby9TdGF0ZW1lbnQvdjEiLCJwcmVkaWNhdGUiOnsiYm9keSI6eyJieSI6Im1lbWJlci0yYjljIiwiZHJpdmUiOiI0ZGRhMjk2My03N2ZhLTg2YzktYTA1Ny0wMzMzZjA1ODc3OTEiLCJpZCI6IjAxOWFkM2IyLWQ5MjAtN2U0NC1iZjU1LTYwNzcxODI5MzBhNCIsImxlYXNlIjp7ImxhdW5jaCI6ImMwZmZlZTAwLTEyMzQtNGFiYy05ZGVmLTAxMjM0NTY3ODlhYiIsIm51bWJlciI6MX0sIm1hZGVfYXQiOiIyMDI2LTExLTMwVDA5OjMzOjAwWiIsIm1vdmUiOiJkcm9wIiwicGxhY2UiOiI0YmY5MmYzNTc3YjM0ZGE2YTNjZTkyOWQwZTBlNDczNiIsInF1ZXN0aW9uIjoiMDE5YWQzYTYtZWM4MC03ZjAyLThiNWQtMmM0ZTZhOGIwZDEzIiwid29yZHMiOm51bGx9fSwicHJlZGljYXRlVHlwZSI6Imh0dHBzOi8vYm9vbWRyaXZlLmRldi9jbGFpbS9hbnN3ZXIvdjEiLCJzdWJqZWN0IjpbeyJkaWdlc3QiOnsic2hhMjU2IjoiY2IzODAyNTQwOTM1Njc4MjVkMjI2YWZhMGRjMTRhYTY2NzkyOTUwNmE5MDVmMjU5MmVkNzdiZjI5YzZkMDZiNCJ9LCJuYW1lIjoiMDE5YWQzYTYtZWM4MC03ZjAyLThiNWQtMmM0ZTZhOGIwZDEzIn1dfQ==\",\n        \"signatures\": [\n          {\n            \"keyid\": \"SHA256:7YmcrVoBBmLKksrmPzlAHqN/4PRU0exQsOY5ICNNBDM\",\n            \"sig\": \"U1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQAAAAhuaXN0cDI1NgAAAEEEdoh9vae0utqxj3FJKa+ftDWQruVCOiqquospewrQJdn1icZPNSp6HbZylfCA/+4Rhqn7bDYuKAHyFrl8DgsyugAAABFhcHAuYm9vbWRyaXZlLmRldgAAAAx0aW1iZXItY2xhaW0AAAAAAAAABnNoYTUxMgAAAZAAAAArd2ViYXV0aG4tc2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQAAAEkAAAAhANiYV9/7JoYPoAhCXbeLSKyo3NR2oWlQZv/peNyliEmXAAAAID0C6OBigbg6kR/rl6IRnUgU0tkJgl/1WTFGm8M01UO3BQAAAAEAAAAZaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldgAAAOp7InR5cGUiOiJ3ZWJhdXRobi5nZXQiLCJjaGFsbGVuZ2UiOiJVMU5JVTBsSEFBQUFESFJwYldKbGNpMWpiR0ZwYlFBQUFBQUFBQUFHYzJoaE5URXlBQUFBUUFncWNFOEdjQnQ1cnFNOEdocmxaT0dUSG41UW5acGNkVzlaY1d4NE4zUF9IcHJqYVFwQm1WbFNFR0xwYVZZN00wWk53ME1QT1k3VWdCSllvUk1ZdV84Iiwib3JpZ2luIjoiaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldiIsImNyb3NzT3JpZ2luIjpmYWxzZX0AAAAA\"\n          }\n        ]\n      }\n    },\n    {\n      \"move\": \"019b5406-0030-7a3c-9e21-4f0d6b7c8a93\",\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"question\": \"019b5404-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"by\": \"member-7f3a\",\n      \"envelope\": {\n        \"payloadType\": \"application/vnd.in-toto+json\",\n        \"payload\": \"eyJfdHlwZSI6Imh0dHBzOi8vaW4tdG90by5pby9TdGF0ZW1lbnQvdjEiLCJwcmVkaWNhdGUiOnsiYm9keSI6eyJhbnN3ZXJzIjpudWxsLCJieSI6Im1lbWJlci03ZjNhIiwiZHJpdmUiOiI0ZGRhMjk2My03N2ZhLTg2YzktYTA1Ny0wMzMzZjA1ODc3OTEiLCJpZCI6IjAxOWI1NDA2LTAwMzAtN2EzYy05ZTIxLTRmMGQ2YjdjOGE5MyIsImxlYXNlIjpudWxsLCJtYWRlX2F0IjoiMjAyNi0xMi0yNVQwOToyOTo1N1oiLCJtb3ZlIjoiYW5zd2VyIiwicGlja2VkIjpudWxsLCJwbGFjZSI6IjBhZjc2NTE5MTZjZDQzZGQ4NDQ4ZWIyMTFjODAzMTljIiwicXVlc3Rpb24iOiIwMTliNTQwNC0wMDEwLTdhM2MtOWUyMS00ZjBkNmI3YzhhOTEiLCJzYWlkIjpbXSwid29yZHMiOiJUaGUgc2Vjb25kIGZvcm0uIn19LCJwcmVkaWNhdGVUeXBlIjoiaHR0cHM6Ly9ib29tZHJpdmUuZGV2L2NsYWltL2Fuc3dlci92MSIsInN1YmplY3QiOlt7ImRpZ2VzdCI6eyJzaGEyNTYiOiJmNDc2MjI3OWZkZjY4ZjkyNzc4NjMyMjA4YjAwY2YwOTFiOGYwMGI1NzJkNTA4MDU2ZmFiMmMwYmIzMzdmNzE0In0sIm5hbWUiOiIwMTliNTQwNC0wMDEwLTdhM2MtOWUyMS00ZjBkNmI3YzhhOTEifV19\",\n        \"signatures\": [\n          {\n            \"keyid\": \"SHA256:HwvrC2jrifxQWpjMOsNhqiUQ4MjQAbCS4gSsIWKGCKc\",\n            \"sig\": \"U1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQAAAAhuaXN0cDI1NgAAAEEEC2DHOgmoR5YmzTi/wYlFA0c07wKIcejKJsCKVugabLQIkSty8RTFBtrcfF3dgXCwLrLXqPuGO86aS+LA638tDgAAABFhcHAuYm9vbWRyaXZlLmRldgAAAAx0aW1iZXItY2xhaW0AAAAAAAAABnNoYTUxMgAAAHkAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQAAAEoAAAAhAMB3HHTv7eDcWqVCuoirEmovan0vhvY9JkJJco1511WFAAAAIQC4dEPERqkgqW7AyDxch7nReWobp8ZkyZOBFe9+SUI2iwEAAAAB\"\n          }\n        ]\n      }\n    },\n    {\n      \"move\": \"019b5406-0020-7a3c-9e21-4f0d6b7c8a92\",\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"question\": \"019b5404-0011-7a3c-9e21-4f0d6b7c8a91\",\n      \"by\": \"member-7f3a\",\n      \"envelope\": {\n        \"payloadType\": \"application/vnd.in-toto+json\",\n        \"payload\": \"eyJfdHlwZSI6Imh0dHBzOi8vaW4tdG90by5pby9TdGF0ZW1lbnQvdjEiLCJwcmVkaWNhdGUiOnsiYm9keSI6eyJhbnN3ZXJzIjpudWxsLCJieSI6Im1lbWJlci03ZjNhIiwiZHJpdmUiOiI0ZGRhMjk2My03N2ZhLTg2YzktYTA1Ny0wMzMzZjA1ODc3OTEiLCJpZCI6IjAxOWI1NDA2LTAwMjAtN2EzYy05ZTIxLTRmMGQ2YjdjOGE5MiIsImxlYXNlIjpudWxsLCJtYWRlX2F0IjoiMjAyNi0xMi0yNVQwOToyOTo1OVoiLCJtb3ZlIjoiYXNrIiwicGlja2VkIjp7IndobyI6eyJvcHRpb25zIjpbInNlY29uZCJdfX0sInBsYWNlIjoiMGFmNzY1MTkxNmNkNDNkZDg0NDhlYjIxMWM4MDMxOWMiLCJxdWVzdGlvbiI6IjAxOWI1NDA0LTAwMTEtN2EzYy05ZTIxLTRmMGQ2YjdjOGE5MSIsInNhaWQiOltdLCJ3b3JkcyI6IkRvZXMgYSBzZWNvbmQgcGVyc29uIGNvc3QgdXMgYSBkYXk/In19LCJwcmVkaWNhdGVUeXBlIjoiaHR0cHM6Ly9ib29tZHJpdmUuZGV2L2NsYWltL2Fuc3dlci92MSIsInN1YmplY3QiOlt7ImRpZ2VzdCI6eyJzaGEyNTYiOiJmNDk2Yzg4NjIyZDk0N2RhZWMxNWZmMjc0NjQ4NjI0ZWRlNzYxYTkyZmUwYWY3YWZiYzlhY2I4MjI4ODc2ODMxIn0sIm5hbWUiOiIwMTliNTQwNC0wMDExLTdhM2MtOWUyMS00ZjBkNmI3YzhhOTEifV19\",\n        \"signatures\": [\n          {\n            \"keyid\": \"SHA256:HwvrC2jrifxQWpjMOsNhqiUQ4MjQAbCS4gSsIWKGCKc\",\n            \"sig\": \"U1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQAAAAhuaXN0cDI1NgAAAEEEC2DHOgmoR5YmzTi/wYlFA0c07wKIcejKJsCKVugabLQIkSty8RTFBtrcfF3dgXCwLrLXqPuGO86aS+LA638tDgAAABFhcHAuYm9vbWRyaXZlLmRldgAAAAx0aW1iZXItY2xhaW0AAAAAAAAABnNoYTUxMgAAAHkAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQAAAEoAAAAhAKNzXwg3jjALONHrEFcM+UOi662ji3qRwQdXU4k8B7CFAAAAIQDZl5RszjTXcH5hVBZm3YKCm08B1ui/3tXBKnshXe3nvAEAAAAB\"\n          }\n        ]\n      }\n    }\n  ]\n}\n",
        ),
        (
            "PlaceEnded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place's work ended: landed, dropped, done or refused, with the commit that landed, flume's words for the end, and the head of the branch that flume keeps. A place ends once. An end can come late, after its launch's lease took a newer number: flume stops the agent of the place at once, and drops the place only once the merge queue ended its submission with no merge. Such an end counts. Where it is `landed`, it ends the launch. Where it is `dropped`, the launch goes on under the newer number.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"outcome\", \"commit\", \"ended_at\"],\n  \"properties\": {\n    \"place\": { \"$ref\": \"shared.schema.json#/$defs/place_id\" },\n    \"launch\": {\n      \"description\": \"The launch's id, as the place's launch gave it, or null or left out where it gave none.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"pattern\": \"^[A-Za-z0-9_-]+$\"\n    },\n    \"lease\": { \"$ref\": \"shared.schema.json#/$defs/lease\" },\n    \"outcome\": { \"$ref\": \"shared.schema.json#/$defs/ended\" },\n    \"commit\": {\n      \"description\": \"The commit that landed, by its full id, or null for an end that landed nothing.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^([0-9a-f]{40}|[0-9a-f]{64})$\"\n    },\n    \"reason\": {\n      \"description\": \"flume's own words for the end, or null or left out where it has none.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 8000\n    },\n    \"head\": {\n      \"description\": \"Where the branch that flume keeps stood when flume wrote the end, by its commit's full id: the place's own branch, or, for a refusal, the one that flume keeps for the same repository, kind and name. It is null or left out where flume keeps none.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^([0-9a-f]{40}|[0-9a-f]{64})$\"\n    },\n    \"ended_at\": {\n      \"description\": \"When flume read or took the end.\",\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0e03403b5f6e619b4068f109652f4e5f\",\n      \"launch\": \"lch-7034704878bf24b504bbad616e392bb4\",\n      \"lease\": { \"launch\": \"lch-7034704878bf24b504bbad616e392bb4\", \"number\": 1 },\n      \"outcome\": \"landed\",\n      \"commit\": \"16bc47d7376ede038af5e871c58aaaaf0277606f\",\n      \"reason\": null,\n      \"head\": null,\n      \"ended_at\": \"2026-12-24T09:40:00Z\"\n    },\n    {\n      \"place\": \"0ef0986551865893a466aee751f907ec\",\n      \"launch\": \"lch-9ff5ace8b34aa3f1a6b413bf3caaae5b\",\n      \"lease\": { \"launch\": \"lch-9ff5ace8b34aa3f1a6b413bf3caaae5b\", \"number\": 1 },\n      \"outcome\": \"dropped\",\n      \"commit\": null,\n      \"reason\": \"A person dropped the place: the export writes one row for each order, and the brief asks for one row for each line.\",\n      \"head\": \"af11981ea066f1c2a50b6eb92f0930a98e75888a\",\n      \"ended_at\": \"2026-12-24T10:20:00Z\"\n    },\n    {\n      \"place\": \"d5b65947a8272bd63b29b3b571c5fdab\",\n      \"launch\": \"lch-d61ee6289bc8b6f7c80277f9c2c4475e\",\n      \"lease\": { \"launch\": \"lch-d61ee6289bc8b6f7c80277f9c2c4475e\", \"number\": 1 },\n      \"outcome\": \"landed\",\n      \"commit\": \"056c3fe5cfcbc85096f914c1e68d74ea88856225\",\n      \"reason\": null,\n      \"head\": null,\n      \"ended_at\": \"2026-12-24T11:10:00Z\"\n    },\n    {\n      \"place\": \"db01f5f02023f0c3f02c4bbf43bd6b1b\",\n      \"launch\": \"lch-4aabd9c3fca053f6223cd91e69eecca9\",\n      \"lease\": { \"launch\": \"lch-4aabd9c3fca053f6223cd91e69eecca9\", \"number\": 1 },\n      \"outcome\": \"refused\",\n      \"commit\": null,\n      \"reason\": \"a place of acme/site, flume/change@1 and link-the-export already stands: 4d1c0b7e9a2f\",\n      \"head\": null,\n      \"ended_at\": \"2026-12-24T11:12:00Z\"\n    },\n    {\n      \"place\": \"0e561532132caa1b2c99273b1a7167e0\",\n      \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n      \"lease\": { \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\", \"number\": 1 },\n      \"outcome\": \"landed\",\n      \"commit\": \"9f909fa1ca637809f4d3a8a5c9b871a31edb7e2b\",\n      \"reason\": null,\n      \"head\": null,\n      \"ended_at\": \"2026-12-24T13:20:00Z\"\n    },\n    {\n      \"place\": \"ec876e00580f184cc2e4d625f196e5e4\",\n      \"launch\": \"lch-3c6a2c164f26abc87b344eeb6b9a0a02\",\n      \"lease\": null,\n      \"outcome\": \"done\",\n      \"commit\": null,\n      \"reason\": \"The branch main already holds the change.\",\n      \"head\": null,\n      \"ended_at\": \"2026-12-24T13:50:00Z\"\n    },\n    {\n      \"place\": \"8e0ec2a6315b0477a3cee811bd99a4c7\",\n      \"launch\": \"lch-c44732bc6c82fe6d4dd09845146242c6\",\n      \"lease\": { \"launch\": \"lch-c44732bc6c82fe6d4dd09845146242c6\", \"number\": 1 },\n      \"outcome\": \"dropped\",\n      \"commit\": null,\n      \"reason\": \"Another lease replaced the place's, and the merge queue ended its submission with no merge.\",\n      \"head\": \"9751096ebec747e6e3c248e839f4d96c88528886\",\n      \"ended_at\": \"2026-12-24T14:40:00Z\"\n    },\n    {\n      \"place\": \"8e0ec2a6315b0477a3cee811bd99a4c7\",\n      \"launch\": \"lch-c44732bc6c82fe6d4dd09845146242c6\",\n      \"lease\": { \"launch\": \"lch-c44732bc6c82fe6d4dd09845146242c6\", \"number\": 1 },\n      \"outcome\": \"landed\",\n      \"commit\": \"9f909fa1ca637809f4d3a8a5c9b871a31edb7e2b\",\n      \"reason\": null,\n      \"head\": null,\n      \"ended_at\": \"2026-12-24T14:40:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "PlaceLaunched",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place was launched: the id that its caller gave the launch, its name, its kind's identity, its repository, its branch and base, when it was launched, the stream its agents run in and its priority at the launch. A place launches once, whoever launched it.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"lease\",\n    \"name\",\n    \"kind\",\n    \"repository\",\n    \"branch\",\n    \"base\",\n    \"launched_at\",\n    \"stream\",\n    \"priority\"\n  ],\n  \"properties\": {\n    \"place\": { \"$ref\": \"shared.schema.json#/$defs/place_id\" },\n    \"launch\": {\n      \"description\": \"The id that the caller gave the launch, or null or left out where it gave none. Under a lease it is the lease's launch, so that a reader finds a launch's place by this property alone.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"pattern\": \"^[A-Za-z0-9_-]+$\"\n    },\n    \"lease\": { \"$ref\": \"shared.schema.json#/$defs/lease\" },\n    \"name\": {\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"kind\": {\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 300,\n      \"description\": \"The kind's identity as its source spells it, `<source>/<name>@<version>`.\"\n    },\n    \"repository\": {\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 200,\n      \"pattern\": \"^[A-Za-z0-9][A-Za-z0-9_.-]*/[A-Za-z0-9_.-]+$\",\n      \"description\": \"The repository by its `owner/name` on its forge alone, or null where its clone has no forge origin.\"\n    },\n    \"branch\": {\n      \"type\": \"string\",\n      \"maxLength\": 300,\n      \"description\": \"The place's branch, or empty for a standing role's place, which works on no branch of its own.\"\n    },\n    \"base\": {\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 300\n    },\n    \"launched_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"The launch's time.\"\n    },\n    \"stream\": {\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"description\": \"The name of the stream the place's agents run in, fixed at the launch.\"\n    },\n    \"priority\": {\n      \"type\": \"integer\",\n      \"minimum\": -9007199254740991,\n      \"maximum\": 9007199254740991,\n      \"description\": \"The place's priority at the launch. A higher priority starts first, and a priority may be below zero.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0e561532132caa1b2c99273b1a7167e0\",\n      \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n      \"lease\": { \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\", \"number\": 1 },\n      \"name\": \"orders-exported-as-csv\",\n      \"kind\": \"acme/bolt@1\",\n      \"repository\": \"acme/site\",\n      \"branch\": \"bolt/orders-exported-as-csv\",\n      \"base\": \"main\",\n      \"launched_at\": \"2026-12-24T09:00:00Z\",\n      \"stream\": \"default\",\n      \"priority\": 0\n    },\n    {\n      \"place\": \"0e03403b5f6e619b4068f109652f4e5f\",\n      \"launch\": \"lch-7034704878bf24b504bbad616e392bb4\",\n      \"lease\": { \"launch\": \"lch-7034704878bf24b504bbad616e392bb4\", \"number\": 1 },\n      \"name\": \"write-the-rows\",\n      \"kind\": \"flume/change@1\",\n      \"repository\": \"acme/site\",\n      \"branch\": \"change/write-the-rows\",\n      \"base\": \"bolt/orders-exported-as-csv\",\n      \"launched_at\": \"2026-12-24T09:02:00Z\",\n      \"stream\": \"default\",\n      \"priority\": 0\n    },\n    {\n      \"place\": \"0ef0986551865893a466aee751f907ec\",\n      \"launch\": \"lch-9ff5ace8b34aa3f1a6b413bf3caaae5b\",\n      \"lease\": { \"launch\": \"lch-9ff5ace8b34aa3f1a6b413bf3caaae5b\", \"number\": 1 },\n      \"name\": \"name-each-column\",\n      \"kind\": \"flume/change@1\",\n      \"repository\": \"acme/site\",\n      \"branch\": \"change/name-each-column\",\n      \"base\": \"bolt/orders-exported-as-csv\",\n      \"launched_at\": \"2026-12-24T10:00:00Z\",\n      \"stream\": \"default\",\n      \"priority\": 0\n    },\n    {\n      \"place\": \"d5b65947a8272bd63b29b3b571c5fdab\",\n      \"launch\": \"lch-d61ee6289bc8b6f7c80277f9c2c4475e\",\n      \"lease\": { \"launch\": \"lch-d61ee6289bc8b6f7c80277f9c2c4475e\", \"number\": 1 },\n      \"name\": \"name-each-column\",\n      \"kind\": \"flume/change@1\",\n      \"repository\": \"acme/site\",\n      \"branch\": \"change/name-each-column\",\n      \"base\": \"bolt/orders-exported-as-csv\",\n      \"launched_at\": \"2026-12-24T10:25:00Z\",\n      \"stream\": \"default\",\n      \"priority\": 0\n    },\n    {\n      \"place\": \"ec876e00580f184cc2e4d625f196e5e4\",\n      \"launch\": \"lch-3c6a2c164f26abc87b344eeb6b9a0a02\",\n      \"lease\": null,\n      \"name\": \"fix-the-footer\",\n      \"kind\": \"flume/chore@1\",\n      \"repository\": \"acme/site\",\n      \"branch\": \"chore/fix-the-footer\",\n      \"base\": \"main\",\n      \"launched_at\": \"2026-12-24T13:31:00Z\",\n      \"stream\": \"default\",\n      \"priority\": 0\n    },\n    {\n      \"place\": \"e4a726d98ec0b7e177701fe3ea620022\",\n      \"launch\": null,\n      \"lease\": null,\n      \"name\": \"read-an-empty-order\",\n      \"kind\": \"flume/fix@1\",\n      \"repository\": \"acme/site\",\n      \"branch\": \"fix/read-an-empty-order\",\n      \"base\": \"main\",\n      \"launched_at\": \"2026-12-24T12:00:00Z\",\n      \"stream\": \"default\",\n      \"priority\": 0\n    }\n  ]\n}\n",
        ),
    ],
};
