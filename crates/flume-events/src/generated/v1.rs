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
///A move on a place's question: answer it, retry the stage or the submission it waits on, hold the move it waits on, or drop the place.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum Move {
    #[serde(rename = "answer")]
    Answer,
    #[serde(rename = "retry")]
    Retry,
    #[serde(rename = "hold")]
    Hold,
    #[serde(rename = "drop")]
    Drop,
}
///flume's answer to a member's move, by the move's id: done or not, what flume says of the move, the host, and when.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.MoveAnswered")]
#[serde(deny_unknown_fields)]
pub struct MoveAnswered {
    pub at: Time,
    pub done: bool,
    ///The host's own id for the store's drive, as the attachment of the account that holds the drive names it, or null where no attachment holds the drive.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub host: ::std::option::Option<::std::string::String>,
    pub id: MoveId,
    pub lease: Lease,
    pub place: PlaceId,
    ///What flume says of the move: why it did not do it, or, for a move done, what the act refused after it took the move; or null.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub words: ::std::option::Option<::std::string::String>,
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
///A member's move on a place's question, by the question's id: the move, its words, the member who made it, and when.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.MoveMade")]
#[serde(deny_unknown_fields)]
pub struct MoveMade {
    ///The member's id.
    pub by: ::std::string::String,
    pub id: MoveId,
    pub lease: Lease,
    pub made_at: Time,
    #[serde(rename = "move")]
    pub move_: Move,
    pub place: PlaceId,
    pub question: QuestionId,
    ///The answer's or the hold's words; null for a retry and a drop.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub words: ::std::option::Option<::std::string::String>,
}
///How a run ended, in status's word for it: it delivered, it ended short, it finished, its agent was lost, or its prompt was never begun.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum Outcome {
    #[serde(rename = "delivered")]
    Delivered,
    #[serde(rename = "ended-short")]
    EndedShort,
    #[serde(rename = "finished")]
    Finished,
    #[serde(rename = "lost")]
    Lost,
    #[serde(rename = "never-begun")]
    NeverBegun,
}
///A place's work ended: landed, dropped, done or refused, with the commit that landed, and when flume read or took the end. A place ends once.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.PlaceEnded")]
#[serde(deny_unknown_fields)]
pub struct PlaceEnded {
    ///The commit that landed, by its id, or null for an end that landed nothing.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub commit: ::std::option::Option<::std::string::String>,
    ///When flume read or took the end.
    pub ended_at: Time,
    pub lease: Lease,
    pub outcome: Ended,
    pub place: PlaceId,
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
///A place was launched: its name, its kind's identity, its repository, its branch and base, and when it was launched. A place launches once.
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
    ///The place's branch, or empty for a standing role's place, which works on no branch of its own.
    pub branch: ::std::string::String,
    ///The kind's identity as its source spells it, `<source>/<name>@<version>`.
    pub kind: ::std::string::String,
    ///The launch's time.
    pub launched_at: Time,
    pub lease: Lease,
    pub name: ::std::string::String,
    pub place: PlaceId,
    ///The repository by its `owner/name` on its forge alone, or null where its clone has no forge origin.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub repository: ::std::option::Option<::std::string::String>,
}
///The answer that flume took for a question, by the question's id: its words, who gave it and when.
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
    pub question: QuestionId,
    pub words: ::std::string::String,
}
///A question that waits on a place's caller, committed once for each question, by its key: a stop-short that needs an answer, by its end's key; a decision of a statechart place, by its id `<region>#<n>`; or any other wait, by `wait/<why>/<target>/<since>`. Its id, kept for it; its stage, its words and whom it names; when flume first read it; and the moves it takes when asked.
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
    pub asked_at: Time,
    pub id: QuestionId,
    pub lease: Lease,
    ///The moves the question takes when asked, in the order answer, retry, hold, drop.
    pub moves: ::std::vec::Vec<Move>,
    pub place: PlaceId,
    pub question: ::std::string::String,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub stage: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub words: ::std::option::Option<::std::string::String>,
}
///A hold on a question that the place waits on, by the question's id: its words, who held it and when. A later hold on the question replaces it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.QuestionHeld")]
#[serde(deny_unknown_fields)]
pub struct QuestionHeld {
    pub at: Time,
    ///Who held it: the member whose move held it, or the recipient that flume hold acted as; null where flume read none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub by: ::std::option::Option<::std::string::String>,
    pub lease: Lease,
    pub place: PlaceId,
    pub question: QuestionId,
    ///What the hold waits for, in the words of who held it.
    pub words: ::std::string::String,
}
///The end of the hold on a question, by the question's id: the hold stands no more, since its bound passed or an act ended it, and when flume read it so. The question keeps the hold's words.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.QuestionHoldEnded")]
#[serde(deny_unknown_fields)]
pub struct QuestionHoldEnded {
    pub at: Time,
    pub lease: Lease,
    pub place: PlaceId,
    pub question: QuestionId,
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
///A change of the moves that a question takes, by the question's id: the moves it takes now, none once it takes no move, and when flume read them.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.QuestionMovesChanged")]
#[serde(deny_unknown_fields)]
pub struct QuestionMovesChanged {
    pub at: Time,
    pub lease: Lease,
    ///The moves the question takes now, in the order answer, retry, hold, drop; none once it takes no move.
    pub moves: ::std::vec::Vec<Move>,
    pub place: PlaceId,
    pub question: QuestionId,
}
///A change of the words of a question that the place still waits on, by the question's id: its words now, and when flume read them. A wait keeps its question while it is the same move, and its own words can change, as a failed readiness that fails again at another step.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.QuestionWordsChanged")]
#[serde(deny_unknown_fields)]
pub struct QuestionWordsChanged {
    pub at: Time,
    pub lease: Lease,
    pub place: PlaceId,
    pub question: QuestionId,
    ///What the question waits on now.
    pub words: ::std::string::String,
}
///A run's id: a UUID version 7, hyphenated and in lower case, which the start makes before flume opens the run's agent.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct RunId(pub ::std::string::String);
impl ::std::ops::Deref for RunId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<RunId> for ::std::string::String {
    fn from(value: RunId) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for RunId {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A run of a place's stage ended: the run by its id, the end's number within the run, its outcome, and when flume read it. A run ends more than once where its agent stops short and is answered. The write that records the end commits it first.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.StageEnded")]
#[serde(deny_unknown_fields)]
pub struct StageEnded {
    ///The end's number within its run, from 1.
    pub end: i64,
    ///When flume read the end.
    pub ended_at: Time,
    pub lease: Lease,
    pub outcome: Outcome,
    pub run_id: RunId,
}
///A run of a place's stage started: the run's id, its stage by name, its number within the stage, and when flume took the start. The start commits it before flume opens the run's agent.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.StageStarted")]
#[serde(deny_unknown_fields)]
pub struct StageStarted {
    pub lease: Lease,
    pub place: PlaceId,
    ///The run's number within its stage, from 1.
    pub run: i64,
    pub run_id: RunId,
    ///The stage's name, unique within its place.
    pub stage: ::std::string::String,
    ///When flume took the start.
    pub started_at: Time,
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
impl ::livestore_schema::SchemaType for Move {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["answer", "retry", "hold", "drop"])
    }
}
impl ::livestore_schema::SchemaType for MoveId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Outcome {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "delivered",
            "ended-short",
            "finished",
            "lost",
            "never-begun",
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
impl ::livestore_schema::SchemaType for RunId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Time {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
