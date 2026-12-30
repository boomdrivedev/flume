// Written by `weir schema gen` from version 1 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///What the person gave for one part: options, a number, the steps that they did or words, and words and files beside any of them. The writer holds what the form cannot refuse: no step stands twice, `words` stands beside `failed`, and a whole answer has 4 files at most.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Answer {
    ///The step that did not work, by its `id`. `words` stands beside it and says what happened.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub failed: ::std::option::Option<PartId>,
    ///The files that the person gave, 1 to 4.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub files: ::std::vec::Vec<AnswerFile>,
    ///The number that they set. Left out where they set none.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub number: ::std::option::Option<f64>,
    ///Each option that they picked, by its `id`.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub options: ::std::vec::Vec<PartId>,
    ///For `steps`, each step that is done, by its `id`, no two the same.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub steps: ::std::vec::Vec<PartId>,
    ///Their own words, at most 8,000 characters. A member or a team that they mention stands as `<@`, its id and `>`.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub words: ::std::option::Option<::std::string::String>,
}
///A file that the person gave with their answer, by its name, its type, its size and its digest. The file itself stands elsewhere.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct AnswerFile {
    ///The file's name, with no folder.
    pub name: ::std::string::String,
    ///The SHA-256 of the file's bytes, in 64 lowercase hexadecimal digits.
    pub sha256: ::std::string::String,
    ///The file's size, in bytes.
    pub size: i64,
    ///The file's media type, such as `image/png`.
    #[serde(rename = "type")]
    pub type_: ::std::string::String,
}
///A person's answer to a set, whole: what they gave for each part, by the part's `id`. A part with no `id` answers under its place in the set, from 1, so a question with its text alone answers under `1`. A part that they left empty has no entry.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Answers(pub ::std::collections::BTreeMap<::std::string::String, Answer>);
impl ::std::ops::Deref for Answers {
    type Target = ::std::collections::BTreeMap<::std::string::String, Answer>;
    fn deref(&self) -> &::std::collections::BTreeMap<::std::string::String, Answer> {
        &self.0
    }
}
impl ::std::convert::From<Answers>
for ::std::collections::BTreeMap<::std::string::String, Answer> {
    fn from(value: Answers) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::collections::BTreeMap<::std::string::String, Answer>>
for Answers {
    fn from(value: ::std::collections::BTreeMap<::std::string::String, Answer>) -> Self {
        Self(value)
    }
}
///A live control's act: pause, resume or drain a stream, give a place a priority, or move a place's agent to a stream.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "act")]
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
pub struct MoveAnswered {
    pub at: Time,
    pub done: bool,
    ///The host's own id for the store's drive, as the attachment of the account that holds the drive names it, or null where no attachment holds the drive.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub host: ::std::option::Option<::std::string::String>,
    pub id: MoveId,
    pub lease: Lease,
    pub place: PlaceId,
    ///What flume says of the move: why it did not do it, as where its `answers` do not fit the question's set, or, for a move done, what the act refused after it took the move; or null.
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
pub struct MoveMade {
    ///The answer to a question that was asked as a set, the `question_set` of its `v10.QuestionAsked`, whole, by each part. Left out for each other move, for a question with its text alone, and where the member answered in one text, which `words` then holds. All of it fits the claim that the member signs, whose payload `v9.MoveSigned` limits. Flume holds it to the question's set: each part and each option is there; each part that is asked and is not `optional` has an answer; a part whose `only_if` is not picked has none; a number is within `least` and `most`, and so is the count of the options picked of `several`; `one` takes one option; no option stands twice; and an entry holds an option, a number or words. Own words alone answer any part. Where one of these fails, `v1.MoveAnswered` has `done` false and says why in its words.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub answers: ::std::option::Option<Answers>,
    ///The member's id.
    pub by: ::std::string::String,
    pub id: MoveId,
    pub lease: Lease,
    pub made_at: Time,
    #[serde(rename = "move")]
    pub move_: Move,
    pub place: PlaceId,
    pub question: QuestionId,
    ///The answer's or the hold's words; null for a retry, for a drop and for an answer that gives `answers`, so that the answer is said once. Flume then writes the one text of the answer itself, from the question's set and `answers`, and so does the page where it shows the answer.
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
///A part's or an option's name: lowercase letters `a` to `z` and digits, in words joined by one hyphen, 64 characters at most.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct PartId(pub ::std::string::String);
impl ::std::ops::Deref for PartId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<PartId> for ::std::string::String {
    fn from(value: PartId) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for PartId {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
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
pub struct QuestionMovesChanged {
    pub at: Time,
    pub lease: Lease,
    ///The moves the question takes now, in the order answer, retry, hold, drop; none once it takes no move.
    pub moves: ::std::vec::Vec<Move>,
    pub place: PlaceId,
    pub question: QuestionId,
}
///A change of the words of a question that the place still waits on, by the question's id: its words now, and when flume read them. A wait keeps its question while it is the same move, and its own words can change, as a failed readiness that fails again at another step. It is for a question with its text alone: a set never changes under its question's id, and a changed set is a new question.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.QuestionWordsChanged")]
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
impl ::livestore_schema::SchemaType for Answer {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "failed",
                <::std::option::Option<
                    PartId,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "files",
                <::std::vec::Vec<AnswerFile> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "number",
                <::std::option::Option<f64> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "options",
                <::std::vec::Vec<PartId> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "steps",
                <::std::vec::Vec<PartId> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "words",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for AnswerFile {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "name",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "sha256",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("size", <i64 as ::livestore_schema::SchemaType>::schema()),
            ("type", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Answers {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::collections::BTreeMap<
            ::std::string::String,
            Answer,
        > as ::livestore_schema::SchemaType>::schema()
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
impl ::livestore_schema::SchemaType for PartId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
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
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 1,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"The definitions that version 1's events share. A question's answers are as version 1 of `formats/questions` held them when they came here, and are stable here.\",\n  \"$defs\": {\n    \"place_id\": {\n      \"description\": \"A place's id in flume's store: the 32 hexadecimal digits of its launch's trace.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"launch_id\": {\n      \"description\": \"A launch's id, as planning gives it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"pattern\": \"^[A-Za-z0-9_-]+$\"\n    },\n    \"time\": {\n      \"description\": \"A moment, in RFC 3339 in UTC.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"lease\": {\n      \"description\": \"The launch and the number of the lease that a place runs under, or null for a place that no lease gave.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"launch\", \"number\"],\n      \"properties\": {\n        \"launch\": { \"$ref\": \"#/$defs/launch_id\" },\n        \"number\": { \"type\": \"integer\", \"minimum\": 1, \"maximum\": 9007199254740991 }\n      }\n    },\n    \"run_id\": {\n      \"description\": \"A run's id: a UUID version 7, hyphenated and in lower case, which the start makes before flume opens the run's agent.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"question_id\": {\n      \"description\": \"A question's id: a UUID version 7, hyphenated and in lower case, of the time flume first read the question, which flume makes when it first asks the question and keeps for it.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"move_id\": {\n      \"description\": \"A member's move's id: a UUID version 7, hyphenated and in lower case, which the member's page makes when it makes the move.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"move\": {\n      \"description\": \"A move on a place's question: answer it, retry the stage or the submission it waits on, hold the move it waits on, or drop the place.\",\n      \"type\": \"string\",\n      \"enum\": [\"answer\", \"retry\", \"hold\", \"drop\"]\n    },\n    \"outcome\": {\n      \"description\": \"How a run ended, in status's word for it: it delivered, it ended short, it finished, its agent was lost, or its prompt was never begun.\",\n      \"type\": \"string\",\n      \"enum\": [\"delivered\", \"ended-short\", \"finished\", \"lost\", \"never-begun\"]\n    },\n    \"ended\": {\n      \"description\": \"Why a place's work ended: its submission landed, it was dropped, it was done, or its launch made no place.\",\n      \"type\": \"string\",\n      \"enum\": [\"landed\", \"dropped\", \"done\", \"refused\"]\n    },\n    \"control_act\": {\n      \"description\": \"A live control's act: pause, resume or drain a stream, give a place a priority, or move a place's agent to a stream.\",\n      \"oneOf\": [\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"act\", \"stream\"],\n          \"properties\": {\n            \"act\": { \"const\": \"pause\" },\n            \"stream\": { \"type\": \"string\", \"minLength\": 1, \"maxLength\": 200 }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"act\", \"stream\"],\n          \"properties\": {\n            \"act\": { \"const\": \"resume\" },\n            \"stream\": { \"type\": \"string\", \"minLength\": 1, \"maxLength\": 200 }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"act\", \"stream\"],\n          \"properties\": {\n            \"act\": { \"const\": \"drain\" },\n            \"stream\": { \"type\": \"string\", \"minLength\": 1, \"maxLength\": 200 }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"act\", \"place\", \"priority\"],\n          \"properties\": {\n            \"act\": { \"const\": \"reprioritise\" },\n            \"place\": { \"$ref\": \"#/$defs/place_id\" },\n            \"priority\": { \"type\": \"integer\", \"maximum\": 9007199254740991 }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"act\", \"place\", \"stream\"],\n          \"properties\": {\n            \"act\": { \"const\": \"move\" },\n            \"place\": { \"$ref\": \"#/$defs/place_id\" },\n            \"stream\": { \"type\": \"string\", \"minLength\": 1, \"maxLength\": 200 }\n          }\n        }\n      ]\n    },\n    \"part_id\": {\n      \"description\": \"A part's or an option's name: lowercase letters `a` to `z` and digits, in words joined by one hyphen, 64 characters at most.\",\n      \"type\": \"string\",\n      \"maxLength\": 64,\n      \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n    },\n    \"answers\": {\n      \"description\": \"A person's answer to a set, whole: what they gave for each part, by the part's `id`. A part with no `id` answers under its place in the set, from 1, so a question with its text alone answers under `1`. A part that they left empty has no entry.\",\n      \"type\": \"object\",\n      \"additionalProperties\": {\n        \"$ref\": \"#/$defs/answer\"\n      },\n      \"examples\": [\n        {\n          \"who\": {\n            \"options\": [\n              \"second\"\n            ]\n          }\n        },\n        {\n          \"days\": {\n            \"options\": [\n              \"late\",\n              \"high\"\n            ],\n            \"words\": \"And each one to another card.\"\n          }\n        },\n        {\n          \"limit\": {\n            \"number\": 300\n          }\n        },\n        {\n          \"told\": {\n            \"options\": [\n              \"yes\"\n            ]\n          },\n          \"from\": {\n            \"words\": \"help@example.com\"\n          }\n        },\n        {\n          \"1\": {\n            \"words\": \"12 Mill Lane\"\n          }\n        },\n        {\n          \"mail\": {\n            \"steps\": [\n              \"record\",\n              \"check\"\n            ]\n          }\n        },\n        {\n          \"mail\": {\n            \"steps\": [\n              \"record\"\n            ],\n            \"failed\": \"check\",\n            \"words\": \"It prints nothing.\",\n            \"files\": [\n              {\n                \"name\": \"terminal.png\",\n                \"type\": \"image/png\",\n                \"size\": 48213,\n                \"sha256\": \"f0a356b6204944badade9ae8f331aa676fde0bdf5ba754b2a563cde6317edeea\"\n              }\n            ]\n          }\n        }\n      ]\n    },\n    \"answer\": {\n      \"description\": \"What the person gave for one part: options, a number, the steps that they did or words, and words and files beside any of them. The writer holds what the form cannot refuse: no step stands twice, `words` stands beside `failed`, and a whole answer has 4 files at most.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"properties\": {\n        \"options\": {\n          \"description\": \"Each option that they picked, by its `id`.\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"items\": {\n            \"$ref\": \"#/$defs/part_id\"\n          }\n        },\n        \"number\": {\n          \"description\": \"The number that they set. Left out where they set none.\",\n          \"type\": \"number\"\n        },\n        \"words\": {\n          \"description\": \"Their own words, at most 8,000 characters. A member or a team that they mention stands as `<@`, its id and `>`.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 8000\n        },\n        \"steps\": {\n          \"description\": \"For `steps`, each step that is done, by its `id`, no two the same.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"$ref\": \"#/$defs/part_id\"\n          }\n        },\n        \"failed\": {\n          \"description\": \"The step that did not work, by its `id`. `words` stands beside it and says what happened.\",\n          \"$ref\": \"#/$defs/part_id\"\n        },\n        \"files\": {\n          \"description\": \"The files that the person gave, 1 to 4.\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"maxItems\": 4,\n          \"items\": {\n            \"$ref\": \"#/$defs/answer_file\"\n          }\n        }\n      }\n    },\n    \"answer_file\": {\n      \"description\": \"A file that the person gave with their answer, by its name, its type, its size and its digest. The file itself stands elsewhere.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"name\",\n        \"type\",\n        \"size\",\n        \"sha256\"\n      ],\n      \"properties\": {\n        \"name\": {\n          \"description\": \"The file's name, with no folder.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 200,\n          \"pattern\": \"^[^/]+$\"\n        },\n        \"type\": {\n          \"description\": \"The file's media type, such as `image/png`.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 200,\n          \"pattern\": \"^[^/\\\\s]+/[^/\\\\s]+$\"\n        },\n        \"size\": {\n          \"description\": \"The file's size, in bytes.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 10485760\n        },\n        \"sha256\": {\n          \"description\": \"The SHA-256 of the file's bytes, in 64 lowercase hexadecimal digits.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[0-9a-f]{64}$\"\n        }\n      }\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "LaunchOffered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A launch as planning gives it: its id, the lease's number and its expiry, the repository, the kind's identity, the place's name, the brief, the base, the stream, the priority, the intent and whether its submission is held.\",\n  \"x-permission\": \"boomdrive.launch.offer\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"launch\",\n    \"lease\",\n    \"expires_at\",\n    \"repository\",\n    \"kind\",\n    \"name\",\n    \"brief\",\n    \"base\",\n    \"stream\",\n    \"priority\",\n    \"intent\",\n    \"hold_submission\"\n  ],\n  \"properties\": {\n    \"launch\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id\"\n    },\n    \"lease\": {\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"expires_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    },\n    \"repository\": {\n      \"type\": \"string\",\n      \"maxLength\": 200,\n      \"pattern\": \"^[A-Za-z0-9][A-Za-z0-9_.-]*/[A-Za-z0-9_.-]+$\"\n    },\n    \"kind\": {\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 300\n    },\n    \"name\": {\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"brief\": {\n      \"type\": \"string\",\n      \"minLength\": 0,\n      \"maxLength\": 8000\n    },\n    \"base\": {\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 300\n    },\n    \"stream\": {\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 200\n    },\n    \"priority\": {\n      \"type\": \"integer\",\n      \"maximum\": 9007199254740991\n    },\n    \"intent\": {\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 200\n    },\n    \"hold_submission\": {\n      \"type\": \"boolean\"\n    }\n  },\n  \"examples\": [\n    {\n      \"launch\": \"c0ffee00-1234-4abc-9def-0123456789ab\",\n      \"lease\": 1,\n      \"expires_at\": \"2026-11-30T10:00:00Z\",\n      \"repository\": \"acme/atlas\",\n      \"kind\": \"flume/fix@2\",\n      \"name\": \"store-drives\",\n      \"brief\": \"Give each drive its store.\",\n      \"base\": \"main\",\n      \"stream\": null,\n      \"priority\": 0,\n      \"intent\": null,\n      \"hold_submission\": false\n    }\n  ]\n}\n",
        ),
        (
            "LeaseTaken",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"flume took a launch's lease: the launch, the lease's number, the place, the host where `host.toml` names one, and when.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"launch\", \"lease\", \"place\", \"host\", \"at\"],\n  \"properties\": {\n    \"launch\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id\"\n    },\n    \"lease\": {\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\"\n    },\n    \"host\": {\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 200\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"launch\": \"c0ffee00-1234-4abc-9def-0123456789ab\",\n      \"lease\": 1,\n      \"place\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n      \"host\": null,\n      \"at\": \"2026-11-30T09:16:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "LiveControlAnswered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"flume's answer to a live control: done or not, its words, the host, and when.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"id\", \"done\", \"words\", \"host\", \"at\"],\n  \"properties\": {\n    \"id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id\"\n    },\n    \"done\": {\n      \"type\": \"boolean\"\n    },\n    \"words\": {\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 8000\n    },\n    \"host\": {\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 200\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"id\": \"ctl-0001\",\n      \"done\": true,\n      \"words\": null,\n      \"host\": null,\n      \"at\": \"2026-11-30T09:00:05Z\"\n    },\n    {\n      \"id\": \"ctl-0002\",\n      \"done\": false,\n      \"words\": \"no place of that id stands on this host\",\n      \"host\": \"studio\",\n      \"at\": \"2026-11-30T09:01:05Z\"\n    }\n  ]\n}\n",
        ),
        (
            "LiveControlAsked",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A live control, by its id: pause, resume or drain a stream, give a place a priority, or move a place's agent to a stream.\",\n  \"x-permission\": \"boomdrive.hosts.manage\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"id\", \"control\", \"at\"],\n  \"properties\": {\n    \"id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id\"\n    },\n    \"control\": {\n      \"$ref\": \"shared.schema.json#/$defs/control_act\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"id\": \"ctl-0001\",\n      \"control\": {\n        \"act\": \"pause\",\n        \"stream\": \"default\"\n      },\n      \"at\": \"2026-11-30T09:00:00Z\"\n    },\n    {\n      \"id\": \"ctl-0002\",\n      \"control\": {\n        \"act\": \"reprioritise\",\n        \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n        \"priority\": 5\n      },\n      \"at\": \"2026-11-30T09:01:00Z\"\n    },\n    {\n      \"id\": \"ctl-0003\",\n      \"control\": {\n        \"act\": \"move\",\n        \"place\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n        \"stream\": \"fast\"\n      },\n      \"at\": \"2026-11-30T09:02:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "MoveAnswered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"flume's answer to a member's move, by the move's id: done or not, what flume says of the move, the host, and when.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"id\", \"place\", \"lease\", \"done\", \"words\", \"host\", \"at\"],\n  \"properties\": {\n    \"id\": {\n      \"$ref\": \"shared.schema.json#/$defs/move_id\"\n    },\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease\"\n    },\n    \"done\": {\n      \"type\": \"boolean\"\n    },\n    \"words\": {\n      \"description\": \"What flume says of the move: why it did not do it, as where its `answers` do not fit the question's set, or, for a move done, what the act refused after it took the move; or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 8000\n    },\n    \"host\": {\n      \"description\": \"The host's own id for the store's drive, as the attachment of the account that holds the drive names it, or null where no attachment holds the drive.\",\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 200\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"id\": \"019ad3b0-1a00-7b11-8c22-3d44e55f6071\",\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"done\": true,\n      \"words\": null,\n      \"host\": null,\n      \"at\": \"2026-11-30T09:30:02Z\"\n    },\n    {\n      \"id\": \"019ad3b1-0460-7c22-9d33-4e55f6607182\",\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"done\": false,\n      \"words\": \"the question takes no move now, so it takes no retry\",\n      \"host\": \"build-host\",\n      \"at\": \"2026-11-30T09:31:02Z\"\n    }\n  ]\n}\n",
        ),
        (
            "MoveMade",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A member's move on a place's question, by the question's id: the move, its words, the member who made it, and when.\",\n  \"x-permission\": \"boomdrive.rail.answer\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"id\", \"place\", \"lease\", \"question\", \"move\", \"words\", \"by\", \"made_at\"],\n  \"properties\": {\n    \"id\": {\n      \"$ref\": \"shared.schema.json#/$defs/move_id\"\n    },\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease\"\n    },\n    \"question\": {\n      \"$ref\": \"shared.schema.json#/$defs/question_id\"\n    },\n    \"move\": {\n      \"$ref\": \"shared.schema.json#/$defs/move\"\n    },\n    \"words\": {\n      \"description\": \"The answer's or the hold's words; null for a retry, for a drop and for an answer that gives `answers`, so that the answer is said once. Flume then writes the one text of the answer itself, from the question's set and `answers`, and so does the page where it shows the answer.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 8000\n    },\n    \"answers\": {\n      \"$ref\": \"shared.schema.json#/$defs/answers\",\n      \"description\": \"The answer to a question that was asked as a set, the `question_set` of its `v10.QuestionAsked`, whole, by each part. Left out for each other move, for a question with its text alone, and where the member answered in one text, which `words` then holds. All of it fits the claim that the member signs, whose payload `v9.MoveSigned` limits. Flume holds it to the question's set: each part and each option is there; each part that is asked and is not `optional` has an answer; a part whose `only_if` is not picked has none; a number is within `least` and `most`, and so is the count of the options picked of `several`; `one` takes one option; no option stands twice; and an entry holds an option, a number or words. Own words alone answer any part. Where one of these fails, `v1.MoveAnswered` has `done` false and says why in its words.\"\n    },\n    \"by\": {\n      \"description\": \"The member's id.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"made_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"id\": \"019ad3b0-1a00-7b11-8c22-3d44e55f6071\",\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"question\": \"019ad3a4-5b00-7a3c-9e21-4f0d6b7c8a91\",\n      \"move\": \"answer\",\n      \"words\": \"main, as the brief names it.\",\n      \"by\": \"member-7f3a\",\n      \"made_at\": \"2026-11-30T09:30:00Z\"\n    },\n    {\n      \"id\": \"019ad3b1-0460-7c22-9d33-4e55f6607182\",\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"question\": \"019ad3a9-7c00-7d44-a1b2-3c4d5e6f7081\",\n      \"move\": \"retry\",\n      \"words\": null,\n      \"by\": \"member-7f3a\",\n      \"made_at\": \"2026-11-30T09:31:00Z\"\n    },\n    {\n      \"id\": \"019ad3b1-eec0-7d33-ae44-5f6607718293\",\n      \"place\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n      \"lease\": {\n        \"launch\": \"c0ffee00-1234-4abc-9def-0123456789ab\",\n        \"number\": 1\n      },\n      \"question\": \"019ad3a6-ec80-7f02-8b5d-2c4e6a8b0d13\",\n      \"move\": \"hold\",\n      \"words\": \"on the person's desk\",\n      \"by\": \"member-2b9c\",\n      \"made_at\": \"2026-11-30T09:32:00Z\"\n    },\n    {\n      \"id\": \"019ad3b2-d920-7e44-bf55-6077182930a4\",\n      \"place\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n      \"lease\": {\n        \"launch\": \"c0ffee00-1234-4abc-9def-0123456789ab\",\n        \"number\": 1\n      },\n      \"question\": \"019ad3a6-ec80-7f02-8b5d-2c4e6a8b0d13\",\n      \"move\": \"drop\",\n      \"words\": null,\n      \"by\": \"member-2b9c\",\n      \"made_at\": \"2026-11-30T09:33:00Z\"\n    },\n    {\n      \"id\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"question\": \"019b5404-0011-7a3c-9e21-4f0d6b7c8a91\",\n      \"move\": \"answer\",\n      \"words\": null,\n      \"answers\": {\n        \"who\": {\n          \"options\": [\"second\"],\n          \"words\": \"On a weekend, the lead.\"\n        }\n      },\n      \"by\": \"member-7f3a\",\n      \"made_at\": \"2026-12-25T09:29:58Z\"\n    }\n  ]\n}\n",
        ),
        (
            "PlaceEnded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place's work ended: landed, dropped, done or refused, with the commit that landed, and when flume read or took the end. A place ends once.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"outcome\", \"commit\", \"ended_at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease\"\n    },\n    \"outcome\": {\n      \"$ref\": \"shared.schema.json#/$defs/ended\"\n    },\n    \"commit\": {\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"pattern\": \"^[0-9A-Za-z]+$\",\n      \"description\": \"The commit that landed, by its id, or null for an end that landed nothing.\"\n    },\n    \"ended_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When flume read or took the end.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"outcome\": \"landed\",\n      \"commit\": \"3213e81e7f0c2b3a\",\n      \"ended_at\": \"2026-11-30T09:50:00Z\"\n    },\n    {\n      \"place\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n      \"lease\": {\n        \"launch\": \"c0ffee00-1234-4abc-9def-0123456789ab\",\n        \"number\": 1\n      },\n      \"outcome\": \"dropped\",\n      \"commit\": null,\n      \"ended_at\": \"2026-11-30T10:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "PlaceLaunched",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place was launched: its name, its kind's identity, its repository, its branch and base, and when it was launched. A place launches once.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"name\", \"kind\", \"repository\", \"branch\", \"base\", \"launched_at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease\"\n    },\n    \"name\": {\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"kind\": {\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 300,\n      \"description\": \"The kind's identity as its source spells it, `<source>/<name>@<version>`.\"\n    },\n    \"repository\": {\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 200,\n      \"pattern\": \"^[A-Za-z0-9][A-Za-z0-9_.-]*/[A-Za-z0-9_.-]+$\",\n      \"description\": \"The repository by its `owner/name` on its forge alone, or null where its clone has no forge origin.\"\n    },\n    \"branch\": {\n      \"type\": \"string\",\n      \"maxLength\": 300,\n      \"description\": \"The place's branch, or empty for a standing role's place, which works on no branch of its own.\"\n    },\n    \"base\": {\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 300\n    },\n    \"launched_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"The launch's time.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"name\": \"store-drives\",\n      \"kind\": \"flume/fix@2\",\n      \"repository\": \"acme/atlas\",\n      \"branch\": \"fix/store-drives\",\n      \"base\": \"main\",\n      \"launched_at\": \"2026-11-30T09:15:00Z\"\n    },\n    {\n      \"place\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n      \"lease\": {\n        \"launch\": \"c0ffee00-1234-4abc-9def-0123456789ab\",\n        \"number\": 1\n      },\n      \"name\": \"keeps-a-store\",\n      \"kind\": \"acme/change@5\",\n      \"repository\": null,\n      \"branch\": \"change/keeps-a-store\",\n      \"base\": \"bolt/stores\",\n      \"launched_at\": \"2026-11-30T09:20:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "QuestionAnswered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The answer that flume took for a question, by the question's id: its words, who gave it and when.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"question\", \"words\", \"by\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease\"\n    },\n    \"question\": {\n      \"$ref\": \"shared.schema.json#/$defs/question_id\"\n    },\n    \"words\": {\n      \"type\": \"string\",\n      \"minLength\": 0,\n      \"maxLength\": 8000\n    },\n    \"by\": {\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 200\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"question\": \"019ad3a4-5b00-7a3c-9e21-4f0d6b7c8a91\",\n      \"words\": \"main, as the brief names it.\",\n      \"by\": \"design\",\n      \"at\": \"2026-11-30T09:30:00Z\"\n    },\n    {\n      \"place\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n      \"lease\": {\n        \"launch\": \"c0ffee00-1234-4abc-9def-0123456789ab\",\n        \"number\": 1\n      },\n      \"question\": \"019ad3a6-ec80-7f02-8b5d-2c4e6a8b0d13\",\n      \"words\": \"retry\",\n      \"by\": null,\n      \"at\": \"2026-11-30T09:31:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "QuestionAsked",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A question that waits on a place's caller, committed once for each question, by its key: a stop-short that needs an answer, by its end's key; a decision of a statechart place, by its id `<region>#<n>`; or any other wait, by `wait/<why>/<target>/<since>`. Its id, kept for it; its stage, its words and whom it names; when flume first read it; and the moves it takes when asked.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"id\",\n    \"place\",\n    \"lease\",\n    \"question\",\n    \"stage\",\n    \"words\",\n    \"addressee\",\n    \"asked_at\",\n    \"moves\"\n  ],\n  \"properties\": {\n    \"id\": {\n      \"$ref\": \"shared.schema.json#/$defs/question_id\"\n    },\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease\"\n    },\n    \"question\": {\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 400\n    },\n    \"stage\": {\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 300\n    },\n    \"words\": {\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 8000\n    },\n    \"addressee\": {\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 200,\n      \"description\": \"The role's address it names, or null.\"\n    },\n    \"asked_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    },\n    \"moves\": {\n      \"description\": \"The moves the question takes when asked, in the order answer, retry, hold, drop.\",\n      \"type\": \"array\",\n      \"maxItems\": 4,\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/move\"\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"id\": \"019ad3a4-5b00-7a3c-9e21-4f0d6b7c8a91\",\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"question\": \"stage/code/1/ended-short\",\n      \"stage\": \"code\",\n      \"words\": \"Which base does this fix land on?\",\n      \"addressee\": null,\n      \"asked_at\": \"2026-11-30T09:20:00Z\",\n      \"moves\": [\"answer\", \"retry\", \"hold\", \"drop\"]\n    },\n    {\n      \"id\": \"019ad3a6-ec80-7f02-8b5d-2c4e6a8b0d13\",\n      \"place\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n      \"lease\": {\n        \"launch\": \"c0ffee00-1234-4abc-9def-0123456789ab\",\n        \"number\": 1\n      },\n      \"question\": \"stages#1\",\n      \"stage\": \"stages.stopped\",\n      \"words\": \"stalled: retry or drop\",\n      \"addressee\": \"default/planner\",\n      \"asked_at\": \"2026-11-30T09:23:00Z\",\n      \"moves\": [\"answer\", \"hold\", \"drop\"]\n    },\n    {\n      \"id\": \"019ad3a9-7c00-7d44-a1b2-3c4d5e6f7081\",\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"question\": \"wait/lost/code/1764494400\",\n      \"stage\": \"code\",\n      \"words\": \"lost\",\n      \"addressee\": null,\n      \"asked_at\": \"2026-11-30T09:20:00Z\",\n      \"moves\": [\"retry\", \"hold\", \"drop\"]\n    }\n  ]\n}\n",
        ),
        (
            "QuestionHeld",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A hold on a question that the place waits on, by the question's id: its words, who held it and when. A later hold on the question replaces it.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"question\", \"words\", \"by\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease\"\n    },\n    \"question\": {\n      \"$ref\": \"shared.schema.json#/$defs/question_id\"\n    },\n    \"words\": {\n      \"description\": \"What the hold waits for, in the words of who held it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 8000\n    },\n    \"by\": {\n      \"description\": \"Who held it: the member whose move held it, or the recipient that flume hold acted as; null where flume read none.\",\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 200\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"question\": \"019ad3a9-7c00-7d44-a1b2-3c4d5e6f7081\",\n      \"words\": \"on the person's desk\",\n      \"by\": \"member-7f3a\",\n      \"at\": \"2026-11-30T09:24:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"question\": \"019ad3a4-5b00-7a3c-9e21-4f0d6b7c8a91\",\n      \"words\": \"east-planner has it\",\n      \"by\": null,\n      \"at\": \"2026-11-30T09:21:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "QuestionHoldEnded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The end of the hold on a question, by the question's id: the hold stands no more, since its bound passed or an act ended it, and when flume read it so. The question keeps the hold's words.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"question\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease\"\n    },\n    \"question\": {\n      \"$ref\": \"shared.schema.json#/$defs/question_id\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"question\": \"019ad3a9-7c00-7d44-a1b2-3c4d5e6f7081\",\n      \"at\": \"2026-11-30T10:24:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "QuestionMovesChanged",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A change of the moves that a question takes, by the question's id: the moves it takes now, none once it takes no move, and when flume read them.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"question\", \"moves\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease\"\n    },\n    \"question\": {\n      \"$ref\": \"shared.schema.json#/$defs/question_id\"\n    },\n    \"moves\": {\n      \"description\": \"The moves the question takes now, in the order answer, retry, hold, drop; none once it takes no move.\",\n      \"type\": \"array\",\n      \"maxItems\": 4,\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/move\"\n      }\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"question\": \"019ad3a4-5b00-7a3c-9e21-4f0d6b7c8a91\",\n      \"moves\": [],\n      \"at\": \"2026-11-30T09:30:01Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"question\": \"019ad3a9-7c00-7d44-a1b2-3c4d5e6f7081\",\n      \"moves\": [\"retry\", \"drop\"],\n      \"at\": \"2026-11-30T09:25:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "QuestionWordsChanged",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A change of the words of a question that the place still waits on, by the question's id: its words now, and when flume read them. A wait keeps its question while it is the same move, and its own words can change, as a failed readiness that fails again at another step. It is for a question with its text alone: a set never changes under its question's id, and a changed set is a new question.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"question\", \"words\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease\"\n    },\n    \"question\": {\n      \"$ref\": \"shared.schema.json#/$defs/question_id\"\n    },\n    \"words\": {\n      \"description\": \"What the question waits on now.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 8000\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"question\": \"019ad3a9-7c00-7d44-a1b2-3c4d5e6f7081\",\n      \"words\": \"not ready: build: exit 2\",\n      \"at\": \"2026-11-30T09:26:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StageEnded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run of a place's stage ended: the run by its id, the end's number within the run, its outcome, and when flume read it. A run ends more than once where its agent stops short and is answered. The write that records the end commits it first.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"run_id\", \"lease\", \"end\", \"outcome\", \"ended_at\"],\n  \"properties\": {\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease\"\n    },\n    \"end\": {\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991,\n      \"description\": \"The end's number within its run, from 1.\"\n    },\n    \"outcome\": {\n      \"$ref\": \"shared.schema.json#/$defs/outcome\"\n    },\n    \"ended_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When flume read the end.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"run_id\": \"019ad4a2-7c3e-7b10-8f2a-3c5d6e7f8a9b\",\n      \"lease\": null,\n      \"end\": 1,\n      \"outcome\": \"delivered\",\n      \"ended_at\": \"2026-11-30T09:40:00Z\"\n    },\n    {\n      \"run_id\": \"019ad4b0-1a2b-7c3d-9e4f-5a6b7c8d9e0f\",\n      \"lease\": {\n        \"launch\": \"c0ffee00-1234-4abc-9def-0123456789ab\",\n        \"number\": 1\n      },\n      \"end\": 2,\n      \"outcome\": \"ended-short\",\n      \"ended_at\": \"2026-11-30T10:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StageStarted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run of a place's stage started: the run's id, its stage by name, its number within the stage, and when flume took the start. The start commits it before flume opens the run's agent.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"run_id\", \"place\", \"lease\", \"stage\", \"run\", \"started_at\"],\n  \"properties\": {\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\"\n    },\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease\"\n    },\n    \"stage\": {\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 300,\n      \"description\": \"The stage's name, unique within its place.\"\n    },\n    \"run\": {\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991,\n      \"description\": \"The run's number within its stage, from 1.\"\n    },\n    \"started_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When flume took the start.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"run_id\": \"019ad4a2-7c3e-7b10-8f2a-3c5d6e7f8a9b\",\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"stage\": \"code\",\n      \"run\": 1,\n      \"started_at\": \"2026-11-30T09:20:00Z\"\n    },\n    {\n      \"run_id\": \"019ad4b0-1a2b-7c3d-9e4f-5a6b7c8d9e0f\",\n      \"place\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n      \"lease\": {\n        \"launch\": \"c0ffee00-1234-4abc-9def-0123456789ab\",\n        \"number\": 1\n      },\n      \"stage\": \"verify\",\n      \"run\": 2,\n      \"started_at\": \"2026-11-30T10:05:00Z\"\n    }\n  ]\n}\n",
        ),
    ],
};
