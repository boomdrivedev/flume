// Written by `weir schema gen` from version 1 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///A live control's act: pause, resume or drain a stream, give a place a priority, or move a place's agent to a stream.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "act", deny_unknown_fields)]
pub enum ControlAct {
    #[serde(rename = "pause")]
    Pause { stream: ::std::string::String },
    #[serde(rename = "resume")]
    Resume { stream: ::std::string::String },
    #[serde(rename = "drain")]
    Drain { stream: ::std::string::String },
    #[serde(rename = "reprioritise")]
    Reprioritise { place: PlaceId, priority: i64 },
    #[serde(rename = "move")]
    Move { place: PlaceId, stream: ::std::string::String },
}
///An end of a place, by its key: of a stage, of a submission, a stall or the work's end, with its stage and start where it has them, its word, and when flume read it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.EndRecorded")]
#[serde(deny_unknown_fields)]
pub struct EndRecorded {
    pub key: ::std::string::String,
    pub lease: Lease,
    pub of: EndRecordedOf,
    pub place: PlaceId,
    pub read_at: Time,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub stage: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub start: ::std::option::Option<i64>,
    pub word: ::std::string::String,
}
///`EndRecordedOf`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum EndRecordedOf {
    #[serde(rename = "stage")]
    Stage,
    #[serde(rename = "submission")]
    Submission,
    #[serde(rename = "stall")]
    Stall,
    #[serde(rename = "over")]
    Over,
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
///A launch as planning gives it: its id, the lease's number and its expiry, the repository, the kind's identity, the place's name, the brief, the base, the stream, the priority, the intent and whether its submission is held.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.LaunchOffered")]
#[serde(deny_unknown_fields)]
pub struct LaunchOffered {
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub base: ::std::option::Option<::std::string::String>,
    pub brief: ::std::string::String,
    pub expires_at: Time,
    pub hold_submission: bool,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub intent: ::std::option::Option<::std::string::String>,
    pub kind: ::std::string::String,
    pub launch: LaunchId,
    pub lease: i64,
    pub name: ::std::string::String,
    pub priority: i64,
    pub repository: ::std::string::String,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub stream: ::std::option::Option<::std::string::String>,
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
#[serde(deny_unknown_fields)]
pub struct LeaseInner {
    pub launch: LaunchId,
    pub number: i64,
}
///flume took a launch's lease: the launch, the lease's number, the place, the host where `host.toml` names one, and when.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.LeaseTaken")]
#[serde(deny_unknown_fields)]
pub struct LeaseTaken {
    pub at: Time,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub host: ::std::option::Option<::std::string::String>,
    pub launch: LaunchId,
    pub lease: i64,
    pub place: PlaceId,
}
///flume's answer to a live control: done or not, its words, the host, and when.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.LiveControlAnswered")]
#[serde(deny_unknown_fields)]
pub struct LiveControlAnswered {
    pub at: Time,
    pub done: bool,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub host: ::std::option::Option<::std::string::String>,
    pub id: LaunchId,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub words: ::std::option::Option<::std::string::String>,
}
///A live control, by its id: pause, resume or drain a stream, give a place a priority, or move a place's agent to a stream.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.LiveControlAsked")]
#[serde(deny_unknown_fields)]
pub struct LiveControlAsked {
    pub at: Time,
    pub control: ControlAct,
    pub id: LaunchId,
}
///Why a place's work is over.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum Over {
    #[serde(rename = "landed")]
    Landed,
    #[serde(rename = "dropped")]
    Dropped,
    #[serde(rename = "done")]
    Done,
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
///A place was launched: its name, its kind, its repository, its branch and base, whether it lands, its stream, its mark and its kind's stages by name in order. A second one for the same place replaces those facts.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.PlaceLaunched")]
#[serde(deny_unknown_fields)]
pub struct PlaceLaunched {
    pub base: ::std::string::String,
    pub branch: ::std::string::String,
    ///The kind's identity, `<source>/<name>@<version>`, or null where the launch kept none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub identity: ::std::option::Option<::std::string::String>,
    pub kind: ::std::string::String,
    pub lands: bool,
    ///When the place was launched, or null where its document names no trace.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub launched_at: ::std::option::Option<::std::string::String>,
    pub lease: Lease,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub mark: ::std::option::Option<::std::string::String>,
    pub name: ::std::string::String,
    pub place: PlaceId,
    ///The repository by its `owner/name` on its forge alone, or null where its clone has no forge origin.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub repository: ::std::option::Option<::std::string::String>,
    ///The kind's stages by name, in order; none for a statechart kind, whose stages come as they are entered.
    pub stages: ::std::vec::Vec<::std::string::String>,
    pub stream: ::std::string::String,
    pub version: i64,
}
///A place's phase changed: making, live, over, gone or tidied, with why its work is over, where it is, and the commit that landed.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.PlacePhaseChanged")]
#[serde(deny_unknown_fields)]
pub struct PlacePhaseChanged {
    ///When it went or was tidied, or null where its phase has no time.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub at: ::std::option::Option<::std::string::String>,
    ///The commit that landed, by its id, or null.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub commit: ::std::option::Option<::std::string::String>,
    pub lease: Lease,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub over: ::std::option::Option<Over>,
    pub phase: PlacePhaseChangedPhase,
    pub place: PlaceId,
}
///`PlacePhaseChangedPhase`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum PlacePhaseChangedPhase {
    #[serde(rename = "making")]
    Making,
    #[serde(rename = "live")]
    Live,
    #[serde(rename = "over")]
    Over,
    #[serde(rename = "gone")]
    Gone,
    #[serde(rename = "tidied")]
    Tidied,
}
///A place's document is gone from its host.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.PlaceRemoved")]
#[serde(deny_unknown_fields)]
pub struct PlaceRemoved {
    pub at: Time,
    pub lease: Lease,
    pub place: PlaceId,
}
///The answer that flume took for a question: its words, who gave it and when.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.QuestionAnswered")]
#[serde(deny_unknown_fields)]
pub struct QuestionAnswered {
    pub at: Time,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub by: ::std::option::Option<::std::string::String>,
    pub lease: Lease,
    pub place: PlaceId,
    pub question: ::std::string::String,
    pub words: ::std::string::String,
}
///A question that waits on a person: a stop-short that needs an answer, by its end's key, or a decision of a statechart place, by its id `<region>#<n>`; its stage, its words and whom it names.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.QuestionAsked")]
#[serde(deny_unknown_fields)]
pub struct QuestionAsked {
    ///The role's address it names, or null.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub addressee: ::std::option::Option<::std::string::String>,
    pub lease: Lease,
    pub place: PlaceId,
    pub question: ::std::string::String,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub stage: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub words: ::std::option::Option<::std::string::String>,
}
///A stage of a place, by its index and name: its state in status's words, how many times it started, and since when it stands so.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.StageChanged")]
#[serde(deny_unknown_fields)]
pub struct StageChanged {
    pub index: i64,
    pub lease: Lease,
    pub name: ::std::string::String,
    pub place: PlaceId,
    ///Since when it stands so, or null where its held state gives no time.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub since: ::std::option::Option<::std::string::String>,
    pub starts: i64,
    pub state: StageState,
}
///A stage's state, in status's word for it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum StageState {
    #[serde(rename = "not-reached")]
    NotReached,
    #[serde(rename = "on-hold")]
    OnHold,
    #[serde(rename = "waiting-on-readiness")]
    WaitingOnReadiness,
    #[serde(rename = "waiting-for-room")]
    WaitingForRoom,
    #[serde(rename = "refused")]
    Refused,
    #[serde(rename = "starting")]
    Starting,
    #[serde(rename = "started")]
    Started,
    #[serde(rename = "begun")]
    Begun,
    #[serde(rename = "never-begun")]
    NeverBegun,
    #[serde(rename = "stuck")]
    Stuck,
    #[serde(rename = "lost")]
    Lost,
    #[serde(rename = "stopped")]
    Stopped,
    #[serde(rename = "delivered")]
    Delivered,
    #[serde(rename = "repeating")]
    Repeating,
    #[serde(rename = "ended-short")]
    EndedShort,
    #[serde(rename = "finished")]
    Finished,
    #[serde(rename = "hibernating")]
    Hibernating,
}
///A moment, in RFC 3339 in UTC.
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
impl ::livestore_schema::SchemaType for ControlAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::union([
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("pause")),
                (
                    "stream",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("resume")),
                (
                    "stream",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("drain")),
                (
                    "stream",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("reprioritise")),
                ("place", <PlaceId as ::livestore_schema::SchemaType>::schema()),
                ("priority", <i64 as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("move")),
                ("place", <PlaceId as ::livestore_schema::SchemaType>::schema()),
                (
                    "stream",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
        ])
    }
}
impl ::livestore_schema::SchemaType for EndRecordedOf {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "stage",
            "submission",
            "stall",
            "over",
        ])
    }
}
impl ::livestore_schema::SchemaType for LaunchId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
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
            ("launch", <LaunchId as ::livestore_schema::SchemaType>::schema()),
            ("number", <i64 as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Over {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["landed", "dropped", "done"])
    }
}
impl ::livestore_schema::SchemaType for PlaceId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for PlacePhaseChangedPhase {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "making",
            "live",
            "over",
            "gone",
            "tidied",
        ])
    }
}
impl ::livestore_schema::SchemaType for StageState {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "not-reached",
            "on-hold",
            "waiting-on-readiness",
            "waiting-for-room",
            "refused",
            "starting",
            "started",
            "begun",
            "never-begun",
            "stuck",
            "lost",
            "stopped",
            "delivered",
            "repeating",
            "ended-short",
            "finished",
            "hibernating",
        ])
    }
}
impl ::livestore_schema::SchemaType for Time {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
