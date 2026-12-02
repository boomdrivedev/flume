// Written by `weir schema gen` from version 1 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///A move of a stage, or of an intent's affinity, from one account to another.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "on", deny_unknown_fields)]
pub enum AccountMove {
    #[serde(rename = "stage")]
    Stage {
        at: Seconds,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        carried: ::std::option::Option<bool>,
        from: ::std::string::String,
        stage: ::std::string::String,
        to: ::std::string::String,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        until: ::std::option::Option<Seconds>,
        why: AccountMoveWhy,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        window: ::std::option::Option<::std::string::String>,
    },
    #[serde(rename = "intent")]
    Intent {
        at: Seconds,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        carried: ::std::option::Option<bool>,
        from: ::std::string::String,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        program: ::std::option::Option<::std::string::String>,
        to: ::std::string::String,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        until: ::std::option::Option<Seconds>,
        why: AccountMoveWhy,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        window: ::std::option::Option<::std::string::String>,
    },
}
///`AccountMoveWhy`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum AccountMoveWhy {
    #[serde(rename = "spent")]
    Spent,
    #[serde(rename = "threshold")]
    Threshold,
    #[serde(rename = "full")]
    Full,
}
///A start's agent stopped at its account's usage limit, and its stage waits for room to start again under another account.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.AccountMoved")]
#[serde(deny_unknown_fields)]
pub struct AccountMoved {
    pub at: Time,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub place: PlaceId,
    pub room: RoomWait,
    ///The stage's name.
    pub stage: ::std::string::String,
    ///The start's number.
    pub start: i64,
}
///A caller's act on a place.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum Act {
    #[serde(rename = "retry")]
    Retry,
    #[serde(rename = "stop")]
    Stop,
    #[serde(rename = "drop")]
    Drop,
    #[serde(rename = "done")]
    Done,
    #[serde(rename = "finish")]
    Finish,
    #[serde(rename = "message")]
    Message,
    #[serde(rename = "needs")]
    Needs,
    #[serde(rename = "priority")]
    Priority,
    #[serde(rename = "hold")]
    Hold,
    #[serde(rename = "answer")]
    Answer,
    #[serde(rename = "decide")]
    Decide,
    #[serde(rename = "hibernate")]
    Hibernate,
    #[serde(rename = "resume")]
    Resume,
    #[serde(rename = "launch")]
    Launch,
    #[serde(rename = "tidy")]
    Tidy,
}
///A start's agent took an answer: its count of answers grows, and, kept open, it works again on its stage.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.AgentAnswered")]
#[serde(deny_unknown_fields)]
pub struct AgentAnswered {
    pub at: Time,
    ///The stage, by its index.
    pub index: i64,
    pub kept_open: bool,
    pub lease: Lease,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
    ///The start's number.
    pub start: i64,
}
///Since when a settle read a start's agent asking a person; with no `since`, it asks a person no more.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.AgentAsking")]
#[serde(deny_unknown_fields)]
pub struct AgentAsking {
    pub at: Time,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub place: PlaceId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub since: ::std::option::Option<Seconds>,
    ///The stage's name.
    pub stage: ::std::string::String,
    ///The start's number.
    pub start: i64,
}
///A start's agent was closed through its terminal, as the side effect `effect`, whose beginning names the stage, the start and the request the close serves.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.AgentClosed")]
#[serde(deny_unknown_fields)]
pub struct AgentClosed {
    pub at: Time,
    pub effect: EffectKey,
    pub lease: Lease,
    pub place: PlaceId,
}
///What a start's agent shows a person while it starts, or with no `dialog` that it shows none.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.AgentDialog")]
#[serde(deny_unknown_fields)]
pub struct AgentDialog {
    pub at: Time,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub dialog: ::std::option::Option<Dialog>,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
    ///The start's number.
    pub start: i64,
}
///A start's agent no longer runs, as flume read it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.AgentGone")]
#[serde(deny_unknown_fields)]
pub struct AgentGone {
    pub at: Time,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
    ///The start's number.
    pub start: i64,
}
///A hibernating start's agent ended: the stage hibernates, or, ended short, its session was ended then.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.AgentHibernated")]
#[serde(deny_unknown_fields)]
pub struct AgentHibernated {
    pub at: Time,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub ended_at: ::std::option::Option<Seconds>,
    pub ended_short: bool,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
    ///The start's number.
    pub start: i64,
}
///flume is hibernating a start's agent: since when, why, and its account; a stop-short's session closed with it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.AgentHibernating")]
#[serde(deny_unknown_fields)]
pub struct AgentHibernating {
    pub at: Time,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub closed: ::std::option::Option<SessionClosed>,
    pub hibernation: HibernationHeld,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
    ///The start's number.
    pub start: i64,
}
///A start's agent was lost: whether its process still runs, and what was read of the stage.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.AgentLost")]
#[serde(deny_unknown_fields)]
pub struct AgentLost {
    pub at: Time,
    pub end: StageEnd,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub live: bool,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
    ///The start's number.
    pub start: i64,
}
///A start's agent never began its stage: whether it was stopped, and what was read of it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.AgentNeverBegun")]
#[serde(deny_unknown_fields)]
pub struct AgentNeverBegun {
    pub at: Time,
    pub end: StageEnd,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
    ///The start's number.
    pub start: i64,
    pub stopped: bool,
}
///A start's agent was not opened: the stage never began, in the terminal's words.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.AgentNotOpened")]
#[serde(deny_unknown_fields)]
pub struct AgentNotOpened {
    pub at: Time,
    ///The side effect whose outcome this is, where one was begun.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub effect: ::std::option::Option<EffectKey>,
    pub failure: Words,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
    ///The start's number.
    pub start: i64,
}
///Whether a start's agent has worked past its stage's limit since the latest of its beginning, its last answer and its head's last move.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.AgentPastLimit")]
#[serde(deny_unknown_fields)]
pub struct AgentPastLimit {
    pub at: Time,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub past: bool,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
    ///The start's number.
    pub start: i64,
}
///Since when a settle read a start's agent quiet; with no `since`, it is quiet no more.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.AgentQuiet")]
#[serde(deny_unknown_fields)]
pub struct AgentQuiet {
    pub at: Time,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub place: PlaceId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub since: ::std::option::Option<Seconds>,
    ///The stage's name.
    pub stage: ::std::string::String,
    ///The start's number.
    pub start: i64,
}
///A start's agent said it started and waits for its prompt.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.AgentReady")]
#[serde(deny_unknown_fields)]
pub struct AgentReady {
    pub at: Time,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
    ///The start's number.
    pub start: i64,
}
///A start's agent was opened in its terminal and is no longer opening: the own files it was passed, the start check's digest of each variable its run resolved, and, where it came up, whether it carried its conversation and what it printed.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.AgentStarted")]
#[serde(deny_unknown_fields)]
pub struct AgentStarted {
    pub at: Time,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub carried: ::std::option::Option<bool>,
    ///The side effect whose outcome this is, where one was begun.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub effect: ::std::option::Option<EffectKey>,
    ///The start check's digest, keyed by the start's secret, of each variable the start's run resolved for its agent, by the variable's name: its HMAC-SHA256 in 64 hexadecimal digits, never a value.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub env: ::std::collections::BTreeMap<::std::string::String, ::std::string::String>,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub opened: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub own: ::std::option::Option<Digest>,
    pub place: PlaceId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub printed: ::std::option::Option<Digest>,
    ///The stage's name.
    pub stage: ::std::string::String,
    ///The start's number.
    pub start: i64,
}
///An answer being taken for a stop-short: who, the key, when and until when.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct AnswerClaim {
    pub at: Seconds,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub by: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub key: ::std::option::Option<::std::string::String>,
    pub until: Seconds,
}
///An answer's claim on the stop-short of an end's key went.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.AnswerClaimLet")]
#[serde(deny_unknown_fields)]
pub struct AnswerClaimLet {
    pub at: Time,
    pub key: ::std::string::String,
    pub lease: Lease,
    pub place: PlaceId,
}
///An answer claimed the stop-short of an end's key before it is typed.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.AnswerClaimed")]
#[serde(deny_unknown_fields)]
pub struct AnswerClaimed {
    pub at: Time,
    pub claim: AnswerClaim,
    pub key: ::std::string::String,
    pub lease: Lease,
    pub place: PlaceId,
}
///A caller or a person answered a question of the place: a statechart's decision by its region, the answer's words and who gave them; flume took it under `id` where it was a decision's.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.AnswerGiven")]
#[serde(deny_unknown_fields)]
pub struct AnswerGiven {
    pub at: Time,
    pub by: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    pub lease: Lease,
    pub place: PlaceId,
    pub question: ::std::string::String,
    pub request: RequestId,
    pub words: Words,
}
///The answer that answered a stop-short: its words, its act, when, how it was handed, who gave it and the key it named.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct AnswerHeld {
    pub act: Act,
    pub at: Seconds,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub by: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub key: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session: ::std::option::Option<Handed>,
    pub words: Words,
}
///flume took an answer to the stop-short of an end's key, and the end holds no claim.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.AnswerTaken")]
#[serde(deny_unknown_fields)]
pub struct AnswerTaken {
    pub answer: AnswerHeld,
    pub at: Time,
    pub key: ::std::string::String,
    pub lease: Lease,
    pub place: PlaceId,
}
///A fix flume launched for a base place: its number, its place's name, its place by digest, why, when, and how it ended.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "ended", deny_unknown_fields)]
pub enum BaseFix {
    #[serde(rename = "live")]
    Live {
        cause: FixCause,
        launched: Seconds,
        name: ::std::string::String,
        number: i64,
        place: Digest,
    },
    #[serde(rename = "landed")]
    Landed {
        cause: FixCause,
        commit: Revision,
        launched: Seconds,
        name: ::std::string::String,
        number: i64,
        place: Digest,
    },
    #[serde(rename = "dropped")]
    Dropped {
        cause: FixCause,
        launched: Seconds,
        name: ::std::string::String,
        number: i64,
        place: Digest,
    },
    #[serde(rename = "refused")]
    Refused {
        cause: FixCause,
        launched: Seconds,
        name: ::std::string::String,
        number: i64,
        place: Digest,
        reason: Words,
    },
}
///flume typed a recipient's batch of ends into its session, or did not, naming why: the outcome of the batch's send begun beside the place's task once the batch was claimed.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.BatchHanded")]
#[serde(deny_unknown_fields)]
pub struct BatchHanded {
    pub at: Time,
    ///The batch's send whose outcome this is.
    pub effect: EffectKey,
    ///Whether the terminal typed the batch into the recipient's session.
    pub handed: bool,
    pub lease: Lease,
    pub place: PlaceId,
    ///The recipient whose batch it is.
    pub recipient: ::std::string::String,
    ///Why the batch was not typed, where it was not.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub words: ::std::option::Option<::std::string::String>,
}
///A base place's branch was closed by the merge queue.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.BranchClosed")]
#[serde(deny_unknown_fields)]
pub struct BranchClosed {
    pub at: Time,
    pub effect: EffectKey,
    pub lease: Lease,
    pub place: PlaceId,
}
///The merge queue opened a base place's branch at a revision, and the base place is live.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.BranchOpened")]
#[serde(deny_unknown_fields)]
pub struct BranchOpened {
    pub at: Time,
    ///The side effect whose outcome this is, where one was begun.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub effect: ::std::option::Option<EffectKey>,
    pub lease: Lease,
    pub place: PlaceId,
    pub revision: Revision,
}
///A stage's wait to carry an earlier start's conversation.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct CarryFrom {
    pub carry: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cause: ::std::option::Option<CarryFromCause>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub resumed_by: ::std::option::Option<CarryFromResumedBy>,
    pub start: Identity,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub why: ::std::option::Option<Words>,
}
///`CarryFromCause`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum CarryFromCause {
    #[serde(rename = "spent")]
    Spent,
    #[serde(rename = "lost")]
    Lost,
    #[serde(rename = "hibernated")]
    Hibernated,
}
///`CarryFromResumedBy`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum CarryFromResumedBy {
    #[serde(rename = "caller")]
    Caller,
    #[serde(rename = "message")]
    Message,
    #[serde(rename = "answer")]
    Answer,
    #[serde(rename = "delivery")]
    Delivery,
}
///An answer given a decision.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ChartAnswer {
    pub answer: Words,
    pub at: Seconds,
    pub by: ::std::string::String,
    pub id: ::std::string::String,
    pub region: ::std::string::String,
}
///What a statechart place holds of its run: the engine's state, its template as a material, its answers, its stages, its words, whether it is over, and its decisions standing.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ChartHeld {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub answers: ::std::vec::Vec<ChartAnswer>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub decisions: ::std::vec::Vec<DecisionHeld>,
    pub over: bool,
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub stages: ::std::collections::BTreeMap<::std::string::String, ChartStageHeld>,
    pub state: ObjectHeld,
    pub template: Digest,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub words: ::std::option::Option<Words>,
}
///A session of a statechart kind's stage: its stage, entry and number, and its file and declaration as materials.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ChartSession {
    pub declared: Digest,
    pub entry: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub file: ::std::option::Option<Digest>,
    pub n: i64,
    pub stage: ::std::string::String,
}
///A stage of a statechart kind as its place holds it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ChartStageHeld {
    pub entry: i64,
    pub send_backs: i64,
}
///A statechart place's engine ticked once: its state, its decisions standing, whether its run is over, whether the place is due to be submitted or done, what its submission waits on, each stage it sent back, each stage it entered, each failure, and each session's stage it begins.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ChartTicked")]
#[serde(deny_unknown_fields)]
pub struct ChartTicked {
    pub at: Time,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub decisions: ::std::vec::Vec<DecisionHeld>,
    pub done: bool,
    pub due: bool,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub entered: ::std::vec::Vec<ChartTickedEnteredItem>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    pub lease: Lease,
    pub over: bool,
    pub place: PlaceId,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub sent_back: ::std::vec::Vec<ChartTickedSentBackItem>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageHeld>,
    pub state: ObjectHeld,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Words>,
}
///`ChartTickedEnteredItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ChartTickedEnteredItem {
    pub entry: i64,
    pub path: ::std::string::String,
    pub words_taken: bool,
}
///`ChartTickedSentBackItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ChartTickedSentBackItem {
    pub path: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub words: ::std::option::Option<Words>,
}
///The words a statechart place's next stage starts with, read from its submission's outcome.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ChartWordsRead")]
#[serde(deny_unknown_fields)]
pub struct ChartWordsRead {
    pub at: Time,
    pub lease: Lease,
    pub place: PlaceId,
    pub words: Words,
}
///A standing role's checkout: its repository and binding as materials, and where it stands.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct CheckoutHeld {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub address: ::std::option::Option<::std::string::String>,
    pub base: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub base_from: ::std::option::Option<::std::string::String>,
    pub binding: Digest,
    ///The checkout's folder under its place, by its name alone, never a path.
    pub folder: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub moved_at: ::std::option::Option<Seconds>,
    pub repository: Digest,
    pub revision: Revision,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub unmoved: ::std::option::Option<Unmoved>,
}
///One checkout's move by a start of a standing role's place: moved to its revision, with where its base was read and when, or kept where it stands, with why.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct CheckoutMove {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub base_from: ::std::option::Option<::std::string::String>,
    ///The checkout's folder under its place, by its name alone, never a path.
    pub folder: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub moved_at: ::std::option::Option<Seconds>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub revision: ::std::option::Option<Revision>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub unmoved: ::std::option::Option<Unmoved>,
}
///Each move a start of a standing role's place made of its checkouts: the checkout by its folder, moved to its revision, with where its base was read and when, or kept where it stands, with why.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.CheckoutsMoved")]
#[serde(deny_unknown_fields)]
pub struct CheckoutsMoved {
    pub at: Time,
    pub lease: Lease,
    pub moves: ::std::vec::Vec<CheckoutMove>,
    pub place: PlaceId,
}
///Why a close of an agent began, as a reason only. Its conclusion reads the request's own facts from the place's state, a retry's from its RetryAsked, and takes the next step for the state the place is in.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct CloseFor {
    pub is: CloseForIs,
}
///`CloseForIs`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum CloseForIs {
    #[serde(rename = "stop")]
    Stop,
    #[serde(rename = "drop")]
    Drop,
    #[serde(rename = "done")]
    Done,
    #[serde(rename = "finish")]
    Finish,
    #[serde(rename = "retry")]
    Retry,
    #[serde(rename = "tidy")]
    Tidy,
    #[serde(rename = "delivered")]
    Delivered,
    #[serde(rename = "hibernation")]
    Hibernation,
    #[serde(rename = "let-go")]
    LetGo,
    #[serde(rename = "spent")]
    Spent,
    #[serde(rename = "uncarried")]
    Uncarried,
    #[serde(rename = "unsettled")]
    Unsettled,
    #[serde(rename = "session")]
    Session,
    #[serde(rename = "foreign")]
    Foreign,
    #[serde(rename = "send-back")]
    SendBack,
}
///flume showed the place's clues for the end of a key.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.CluesShown")]
#[serde(deny_unknown_fields)]
pub struct CluesShown {
    pub at: Time,
    pub effect: EffectKey,
    pub key: ::std::string::String,
    pub lease: Lease,
    pub place: PlaceId,
}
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
///Whether a start carries its stage's earlier conversation, and why not.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Conversation {
    pub carried: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cause: ::std::option::Option<ConversationCause>,
    pub from: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub why: ::std::option::Option<Words>,
}
///`ConversationCause`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ConversationCause {
    #[serde(rename = "spent")]
    Spent,
    #[serde(rename = "lost")]
    Lost,
    #[serde(rename = "hibernated")]
    Hibernated,
}
///The start a stage's deliverable counts from.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Counted {
    pub at: Seconds,
    pub head: Revision,
    pub made_from: i64,
    pub start: i64,
}
///A decision standing.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct DecisionHeld {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub answers: ::std::vec::Vec<::std::string::String>,
    pub kind: ::std::string::String,
    pub region: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub shows: ::std::vec::Vec<Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub since: ::std::option::Option<Seconds>,
    pub state: ::std::string::String,
}
///A question an agent's program shows a person before it takes its prompt, and since when.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Dialog {
    pub since: Seconds,
    pub words: Words,
}
///A material of the place by its SHA-256, 64 hexadecimal digits: content that the store does not hold, a file in the place's own folder on its host.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Digest(pub ::std::string::String);
impl ::std::ops::Deref for Digest {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Digest> for ::std::string::String {
    fn from(value: Digest) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Digest {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A caller said the place's work is done.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.DoneAsked")]
#[serde(deny_unknown_fields)]
pub struct DoneAsked {
    pub at: Time,
    pub lease: Lease,
    pub place: PlaceId,
    pub request: RequestId,
}
///A caller dropped the place's work.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.DropAsked")]
#[serde(deny_unknown_fields)]
pub struct DropAsked {
    pub at: Time,
    pub lease: Lease,
    pub place: PlaceId,
    pub request: RequestId,
}
///A side effect the machine begins: its act, its key and what it acts on.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "act", deny_unknown_fields)]
pub enum Effect {
    #[serde(rename = "make")]
    Make { key: EffectKey },
    #[serde(rename = "ready")]
    Ready {
        key: EffectKey,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        then: ::std::option::Option<ReadyThen>,
    },
    #[serde(rename = "start")]
    Start {
        #[serde(deserialize_with = "::std::option::Option::deserialize")]
        account: ::std::option::Option<::std::string::String>,
        #[serde(deserialize_with = "::std::option::Option::deserialize")]
        effort: ::std::option::Option<::std::string::String>,
        identity: Identity,
        index: i64,
        key: EffectKey,
        #[serde(deserialize_with = "::std::option::Option::deserialize")]
        mode: ::std::option::Option<::std::string::String>,
        settings: Digest,
        span: SpanId,
        stage: ::std::string::String,
    },
    #[serde(rename = "close")]
    Close {
        #[serde(rename = "for")]
        for_: CloseFor,
        key: EffectKey,
        stage: ::std::string::String,
        start: i64,
    },
    #[serde(rename = "hand")]
    Hand {
        at: Seconds,
        #[serde(deserialize_with = "::std::option::Option::deserialize")]
        end: ::std::option::Option<::std::string::String>,
        key: EffectKey,
        offered: bool,
        stage: ::std::string::String,
        start: i64,
        until: Seconds,
        words: Words,
    },
    #[serde(rename = "submit")]
    Submit { key: EffectKey, submit: i64 },
    #[serde(rename = "confirm")]
    Confirm { key: EffectKey, submission: ::std::string::String },
    #[serde(rename = "launch-fix")]
    LaunchFix { key: EffectKey, name: ::std::string::String, number: i64 },
    #[serde(rename = "show")]
    Show { key: EffectKey },
    #[serde(rename = "prompt")]
    Prompt {
        key: EffectKey,
        ///How many times the prompt was sent before this sending.
        sending: i64,
        stage: ::std::string::String,
        start: i64,
    },
    #[serde(rename = "trust")]
    Trust { key: EffectKey, stage: ::std::string::String, start: i64 },
    #[serde(rename = "remove")]
    Remove {
        key: EffectKey,
        ///Whether the place's launch is undone: what its make made is removed before its own folder.
        undo: bool,
    },
    #[serde(rename = "batch")]
    Batch {
        ///The command of flume's that began the send: a send whose command is gone may have been typed, so it is typed no more.
        by: ::std::string::String,
        ///When the batch was claimed for the recipient, as its claims in the host's deliveries name it.
        claimed: Seconds,
        key: EffectKey,
        ///The key of each delivery the batch claimed.
        keys: ::std::vec::Vec<::std::string::String>,
        recipient: ::std::string::String,
        ///The session the batch is typed into, as the recipient was reached in it.
        session: ::std::string::String,
        ///The profile of the terminal that holds the session; none for the host's own.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        terminal: ::std::option::Option<::std::string::String>,
    },
    #[serde(rename = "open-branch")]
    OpenBranch { branch: ::std::string::String, key: EffectKey },
    #[serde(rename = "close-branch")]
    CloseBranch { branch: ::std::string::String, key: EffectKey },
    #[serde(rename = "tidy")]
    Tidy { key: EffectKey },
}
///The machine began a side effect of the place: its act and key and what it acts on, under the place's lease. A start's names the start whole, its stage's count of starts, each move between accounts, the terminal it opens in and what its stage counts from; a submit's names the submission it follows; a fix's launch names the fix.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.EffectBegun")]
#[serde(deny_unknown_fields)]
pub struct EffectBegun {
    pub at: Time,
    ///The submission the submit follows.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub before: ::std::option::Option<::std::string::String>,
    ///What the start's stage counts its deliverable from, where it counted from nothing before.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub counts: ::std::option::Option<Counted>,
    pub effect: Effect,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub fix: ::std::option::Option<BaseFix>,
    pub lease: Lease,
    ///Each move between accounts the start makes.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    pub place: PlaceId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub start: ::std::option::Option<StartHeld>,
    ///The stage's count of starts once this one is made.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub starts: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub terminal: ::std::option::Option<ProfileHeld>,
}
///A side effect of the place failed, in its words.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.EffectFailed")]
#[serde(deny_unknown_fields)]
pub struct EffectFailed {
    pub at: Time,
    pub effect: EffectKey,
    pub lease: Lease,
    pub place: PlaceId,
    pub words: Words,
}
///A side effect's key, `<act>/<n>`, by which its outcome names it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct EffectKey(pub ::std::string::String);
impl ::std::ops::Deref for EffectKey {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<EffectKey> for ::std::string::String {
    fn from(value: EffectKey) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for EffectKey {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///An end of a place, by what ended, with what flume read of it, its notices claimed, and a stop-short's answer and its claim.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "of", deny_unknown_fields)]
pub enum EndHeld {
    #[serde(rename = "stage")]
    Stage {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        answer: ::std::option::Option<AnswerHeld>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        answered: ::std::option::Option<i64>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        claim: ::std::option::Option<AnswerClaim>,
        end: StageEnd,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        quiet_from: ::std::option::Option<Seconds>,
        read_at: Seconds,
        stage: ::std::string::String,
        start: i64,
        state: HeldStageState,
    },
    #[serde(rename = "submission")]
    Submission {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        answer: ::std::option::Option<AnswerHeld>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        claim: ::std::option::Option<AnswerClaim>,
        read_at: Seconds,
        submit: i64,
        verdict: Verdict,
    },
    #[serde(rename = "stall")]
    Stall {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        answer: ::std::option::Option<AnswerHeld>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        answerer: ::std::option::Option<::std::string::String>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        claim: ::std::option::Option<AnswerClaim>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        lapsed: ::std::option::Option<Words>,
        read_at: Seconds,
        since: Seconds,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        stop_short: ::std::option::Option<StopShortWaited>,
        waiting: Words,
    },
    #[serde(rename = "over")]
    Over {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        answer: ::std::option::Option<AnswerHeld>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        claim: ::std::option::Option<AnswerClaim>,
        over: OverEnd,
        read_at: Seconds,
    },
}
///flume read an end of the place: a stage's start delivered, ended short, finished, lost or never begun, a submission's outcome, a stall, or the work's end, by its key, with what flume read of it. It is recorded once by its key, and recorded again in place of itself where flume reads more of it.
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
    pub at: Time,
    pub end: EndHeld,
    pub key: ::std::string::String,
    pub lease: Lease,
    pub place: PlaceId,
}
///An end flume asked for that the agent did not take, in its words.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.FailureRead")]
#[serde(deny_unknown_fields)]
pub struct FailureRead {
    pub at: Time,
    pub lease: Lease,
    pub place: PlaceId,
    pub words: Words,
}
///A caller asked flume to finish a stage that delivered, ending its agent.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.FinishAsked")]
#[serde(deny_unknown_fields)]
pub struct FinishAsked {
    pub at: Time,
    pub lease: Lease,
    pub place: PlaceId,
    pub request: RequestId,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub stage: ::std::option::Option<::std::string::String>,
}
///Why flume launched a base place's fix: a forecast conflict at the head and the base's revision, or the merge queue's failed or conflicting submission by its id.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "is", deny_unknown_fields)]
pub enum FixCause {
    #[serde(rename = "forecast")]
    Forecast { head: Revision, onto: Revision },
    #[serde(rename = "failed")]
    Failed { submission: ::std::string::String },
    #[serde(rename = "conflicted")]
    Conflicted {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        onto: ::std::option::Option<Revision>,
        submission: ::std::string::String,
    },
}
///A base place's fix ended: landed or dropped, and what the base place now waits on.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.FixEnded")]
#[serde(deny_unknown_fields)]
pub struct FixEnded {
    pub at: Time,
    ///The commit a landing made, for work over landed.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub commit: ::std::option::Option<Revision>,
    pub ended: FixEndedEnded,
    pub lease: Lease,
    pub number: i64,
    pub place: PlaceId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Words>,
}
///`FixEndedEnded`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum FixEndedEnded {
    #[serde(rename = "landed")]
    Landed,
    #[serde(rename = "dropped")]
    Dropped,
}
///A base place's fix was launched.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.FixLaunched")]
#[serde(deny_unknown_fields)]
pub struct FixLaunched {
    pub at: Time,
    pub effect: EffectKey,
    pub lease: Lease,
    pub place: PlaceId,
}
///The base place flume launched a fix for, by the digest of its place, the fix's number and why.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct FixOf {
    pub cause: FixCause,
    pub number: i64,
    pub place: Digest,
}
///A base place's fix was not launched, in its words, and what the base place now waits on.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.FixRefused")]
#[serde(deny_unknown_fields)]
pub struct FixRefused {
    pub at: Time,
    ///The side effect whose outcome this is, where one was begun.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub effect: ::std::option::Option<EffectKey>,
    pub lease: Lease,
    pub number: i64,
    pub place: PlaceId,
    pub reason: Words,
    pub waiting: Words,
}
///The merge queue's forecast of a branch onto its base, by what it is: clear at the head and the base's revision; in conflict there, with the files contested as a material, each entry ahead it meets and the merge queue's words; or not formed, and why.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "is", deny_unknown_fields)]
pub enum Forecast {
    #[serde(rename = "clear")]
    Clear { head: Revision, onto: Revision },
    #[serde(rename = "conflict")]
    Conflict {
        files: Digest,
        head: Revision,
        onto: Revision,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        with: ::std::vec::Vec<::std::string::String>,
        words: Words,
    },
    #[serde(rename = "could_not_read")]
    CouldNotRead { reason: Words },
}
///The newest forecast of a base place's branch, and when.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ForecastHeld {
    pub at: Seconds,
    pub forecast: Forecast,
}
///What the merge queue forecast of a base place's branch onto its base.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ForecastRead")]
#[serde(deny_unknown_fields)]
pub struct ForecastRead {
    pub at: Time,
    pub forecast: ForecastHeld,
    pub lease: Lease,
    pub place: PlaceId,
}
///An answer handed to the session of an agent kept open.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Handed {
    pub received_at: Seconds,
    pub sent_at: Seconds,
}
///flume is handing words to a start's agent until a time, or with no `until` no longer is.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.HandingMarked")]
#[serde(deny_unknown_fields)]
pub struct HandingMarked {
    pub at: Time,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
    ///The start's number.
    pub start: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub until: ::std::option::Option<Seconds>,
}
///A start's branch read at a new head, and when, so its agent's quiet is read again from then.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.HeadMoved")]
#[serde(deny_unknown_fields)]
pub struct HeadMoved {
    pub at: Time,
    pub head: Revision,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub moved_at: Seconds,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
    ///The start's number.
    pub start: i64,
}
///A stage's state, as the place holds it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum HeldStageState {
    #[serde(rename = "not_reached")]
    NotReached,
    #[serde(rename = "on_hold")]
    OnHold,
    #[serde(rename = "waiting_on_readiness")]
    WaitingOnReadiness,
    #[serde(rename = "waiting_for_room")]
    WaitingForRoom,
    #[serde(rename = "refused")]
    Refused,
    #[serde(rename = "starting")]
    Starting,
    #[serde(rename = "started")]
    Started,
    #[serde(rename = "begun")]
    Begun,
    #[serde(rename = "never_begun")]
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
    #[serde(rename = "ended_short")]
    EndedShort,
    #[serde(rename = "finished")]
    Finished,
    #[serde(rename = "hibernating")]
    Hibernating,
}
///A caller asked flume to hibernate a stage whose kind hibernates it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.HibernateAsked")]
#[serde(deny_unknown_fields)]
pub struct HibernateAsked {
    pub at: Time,
    pub force: bool,
    pub lease: Lease,
    pub place: PlaceId,
    pub request: RequestId,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub stage: ::std::option::Option<::std::string::String>,
}
///A start's agent hibernated: since when, why, and its account.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct HibernationHeld {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub account: ::std::option::Option<::std::string::String>,
    pub since: Seconds,
    pub why: HibernationHeldWhy,
}
///`HibernationHeldWhy`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum HibernationHeldWhy {
    #[serde(rename = "idle")]
    Idle,
    #[serde(rename = "caller")]
    Caller,
    #[serde(rename = "kept_open")]
    KeptOpen,
}
///The terminal refused to end a hibernating start's agent, and it runs on.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.HibernationRefused")]
#[serde(deny_unknown_fields)]
pub struct HibernationRefused {
    pub at: Time,
    pub closed_cleared: bool,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
    ///The start's number.
    pub start: i64,
}
///A hibernating start was stopped: its stage, or the stop-short it was kept open for.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.HibernationStopped")]
#[serde(deny_unknown_fields)]
pub struct HibernationStopped {
    pub at: Time,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
    pub stage_stopped: bool,
}
///A hold on a stage, the submission or the move the place waits on, with its words, since when, its bound and when it lapsed.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "on", deny_unknown_fields)]
pub enum Hold {
    #[serde(rename = "stage")]
    Stage {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        bound: ::std::option::Option<Seconds>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        lapsed: ::std::option::Option<Seconds>,
        since: Seconds,
        stage: ::std::string::String,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        words: ::std::option::Option<Words>,
    },
    #[serde(rename = "submission")]
    Submission {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        bound: ::std::option::Option<Seconds>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        lapsed: ::std::option::Option<Seconds>,
        since: Seconds,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        words: ::std::option::Option<Words>,
    },
    #[serde(rename = "waiting")]
    Waiting {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        bound: ::std::option::Option<Seconds>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        lapsed: ::std::option::Option<Seconds>,
        since: Seconds,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        words: ::std::option::Option<Words>,
    },
}
///A caller asked flume to hold a stage, the submission or the waiting move, with words and a bound; the stages it holds that waited for room stand on hold, and a hold on the waiting move takes the move flume read.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.HoldAsked")]
#[serde(deny_unknown_fields)]
pub struct HoldAsked {
    pub at: Time,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub bound: ::std::option::Option<Seconds>,
    ///Each stage that waited for room and is on hold now.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub held: ::std::vec::Vec<i64>,
    pub lease: Lease,
    pub on: HoldAskedOn,
    pub place: PlaceId,
    pub request: RequestId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub stage: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub words: ::std::option::Option<Words>,
}
///`HoldAskedOn`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum HoldAskedOn {
    #[serde(rename = "stage")]
    Stage,
    #[serde(rename = "submission")]
    Submission,
    #[serde(rename = "waiting")]
    Waiting,
}
///A hold of the place was lifted: on a stage, the submission or the waiting move.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.HoldLifted")]
#[serde(deny_unknown_fields)]
pub struct HoldLifted {
    pub at: Time,
    pub lease: Lease,
    pub on: HoldLiftedOn,
    pub place: PlaceId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub stage: ::std::option::Option<::std::string::String>,
}
///`HoldLiftedOn`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum HoldLiftedOn {
    #[serde(rename = "stage")]
    Stage,
    #[serde(rename = "submission")]
    Submission,
    #[serde(rename = "waiting")]
    Waiting,
}
///A start's agent's identity: its repository's id, its place, its stage, its start and its resume.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Identity {
    pub place: ::std::string::String,
    pub repository: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub resume: ::std::option::Option<i64>,
    pub stage: ::std::string::String,
    pub start: i64,
}
///The intent a place serves: the name its launch gave it, or its repository's id and base, with the digest that names it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "from", deny_unknown_fields)]
pub enum IntentKey {
    #[serde(rename = "launch")]
    Launch { digest: ::std::string::String, name: ::std::string::String },
    #[serde(rename = "base")]
    Base {
        base: ::std::string::String,
        digest: ::std::string::String,
        repository: ::std::string::String,
    },
}
///Why flume kept a place whose work is over: what its checkouts hold, as a material; a teardown step that failed and its words; an agent still live; its checkouts unreadable, and why; or a process of the host running its conversation.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "is", deny_unknown_fields)]
pub enum Kept {
    #[serde(rename = "holds")]
    Holds { holds: Digest },
    #[serde(rename = "teardown")]
    Teardown { step: ::std::string::String, words: Words },
    #[serde(rename = "agent_live")]
    AgentLive { identity: ::std::string::String },
    #[serde(rename = "unreadable")]
    Unreadable { reason: Words },
    #[serde(rename = "session_runs")]
    SessionRuns {
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        processes: ::std::vec::Vec<LiveProcess>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        unread: ::std::option::Option<Words>,
    },
}
///The kind a place runs as, by name: its name, version, identity and stages by name in order, none for a statechart kind.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct KindNamed {
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub identity: ::std::option::Option<::std::string::String>,
    pub name: ::std::string::String,
    pub stages: ::std::vec::Vec<::std::string::String>,
    pub version: i64,
}
///The label a place started under, and where it came from.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct LabelHeld {
    pub from: ::std::string::String,
    pub name: ::std::string::String,
}
///The forge refused the submission's landing, in its words.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.LandingRefused")]
#[serde(deny_unknown_fields)]
pub struct LandingRefused {
    pub at: Time,
    pub lease: Lease,
    pub place: PlaceId,
    pub waiting: Words,
}
///The submission is back in the merge queue after its landing was refused.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.LandingRetaken")]
#[serde(deny_unknown_fields)]
pub struct LandingRetaken {
    pub at: Time,
    pub lease: Lease,
    pub place: PlaceId,
}
///A caller asked flume to launch a place: the request's id, the command that asked, what the launch fixed of the place but its materials, which it names by their digest, its priority, its bound on a stall, its trace, the role it serves, the holds it puts, the submission it follows and a statechart's run. The place is making, each stage not reached. A second one for a place that one already launched changes nothing.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.LaunchAsked")]
#[serde(deny_unknown_fields)]
pub struct LaunchAsked {
    pub at: Time,
    ///The submission the place's first submission follows.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub before: ::std::option::Option<::std::string::String>,
    pub by: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///Each hold the launch puts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    pub place: PlaceId,
    pub priority: i64,
    pub record: PlaceRecord,
    pub request: RequestId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub role: ::std::option::Option<::std::string::String>,
    pub stall_after: Seconds,
    pub trace: TraceHeld,
}
///A host declined an offer of a launch that it cannot take: the launch, the lease's number, the host by the id that `LeaseTaken` names, the first thing the host lacks, and when.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.LaunchDeclined")]
#[serde(deny_unknown_fields)]
pub struct LaunchDeclined {
    pub at: Time,
    ///The host that declined, by the id that `LeaseTaken` names.
    pub host: ::std::string::String,
    pub lacks: LaunchDeclinedLacks,
    pub launch: LaunchId,
    pub lease: i64,
}
///The first thing the host lacks to take the launch, with its name: the repository by `owner/name`, the kind at its version, or what the repository declares to make ready.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct LaunchDeclinedLacks {
    pub name: ::std::string::String,
    pub what: LaunchDeclinedLacksWhat,
}
///`LaunchDeclinedLacksWhat`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum LaunchDeclinedLacksWhat {
    #[serde(rename = "repository")]
    Repository,
    #[serde(rename = "kind-version")]
    KindVersion,
    #[serde(rename = "readiness")]
    Readiness,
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
///A process of the host running a conversation.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct LiveProcess {
    pub pid: i64,
    pub started: Seconds,
}
///A caller asked flume to hand words to a place's agent, with who gave them and the key of the stop-short they answer.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.MessageAsked")]
#[serde(deny_unknown_fields)]
pub struct MessageAsked {
    pub at: Time,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub by: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub key: ::std::option::Option<::std::string::String>,
    pub lease: Lease,
    pub place: PlaceId,
    pub request: RequestId,
    pub words: Words,
}
///A message waiting on a start for its agent's take.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct MessageHeld {
    pub at: Seconds,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub by: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub taken_at: ::std::option::Option<Seconds>,
    pub words: Words,
}
///A message waits on a start for its agent to take it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.MessageOffered")]
#[serde(deny_unknown_fields)]
pub struct MessageOffered {
    pub at: Time,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub message: MessageHeld,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
    ///The start's number.
    pub start: i64,
}
///A start's agent took a message, and when.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.MessageTaken")]
#[serde(deny_unknown_fields)]
pub struct MessageTaken {
    pub at: Time,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub offered_at: Seconds,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
    ///The start's number.
    pub start: i64,
    pub taken_at: Seconds,
    pub words: Words,
}
///A message no longer waits on a start: by its words and when it was offered.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.MessageTakenBack")]
#[serde(deny_unknown_fields)]
pub struct MessageTakenBack {
    pub at: Time,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub offered_at: Seconds,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
    ///The start's number.
    pub start: i64,
    pub words: Words,
}
///A message's take was let go, and it waits on its start again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.MessageUntaken")]
#[serde(deny_unknown_fields)]
pub struct MessageUntaken {
    pub at: Time,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub offered_at: Seconds,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
    ///The start's number.
    pub start: i64,
    pub words: Words,
}
///The mode a start asked and the one its agent began in.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ModeBegan {
    pub asked: ::std::string::String,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub began: ::std::option::Option<::std::string::String>,
}
///A stage's agent stopped short: its words, whether it needs an answer or found work, whom its words are for, the lines it made, its group, until when it is kept open, and the record of a prompt it took then.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.NeedsSaid")]
#[serde(deny_unknown_fields)]
pub struct NeedsSaid {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub addressee: ::std::option::Option<::std::string::String>,
    pub at: Time,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub group: ::std::option::Option<Digest>,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub made: Digest,
    pub needs: NeedsSaidNeeds,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub open_until: ::std::option::Option<Seconds>,
    pub place: PlaceId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub record: ::std::option::Option<::std::string::String>,
    pub request: RequestId,
    ///The stage's name.
    pub stage: ::std::string::String,
    ///The start's number.
    pub start: i64,
    pub words: Words,
}
///`NeedsSaidNeeds`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum NeedsSaidNeeds {
    #[serde(rename = "needs_answer")]
    NeedsAnswer,
    #[serde(rename = "found_work")]
    FoundWork,
}
///The engine's state of a statechart.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ObjectHeld {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub applied: ::std::vec::Vec<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub counters: ::std::collections::BTreeMap<::std::string::String, i64>,
    pub entered_at: ::std::collections::BTreeMap<::std::string::String, Seconds>,
    pub regions: ::std::collections::BTreeMap<
        ::std::string::String,
        ::std::string::String,
    >,
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub set_aside: ::std::collections::BTreeMap<
        ::std::string::String,
        ::std::collections::BTreeMap<::std::string::String, ::std::string::String>,
    >,
}
///flume confirmed to the merge queue an outcome it acted on.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.OutcomeConfirmed")]
#[serde(deny_unknown_fields)]
pub struct OutcomeConfirmed {
    pub at: Time,
    pub effect: EffectKey,
    pub lease: Lease,
    pub place: PlaceId,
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
///Why a place's work is over, in its end: landed, dropped or done, and the commit it landed at.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct OverEnd {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub commit: ::std::option::Option<Revision>,
    pub is: Over,
}
///A branch the place's inbox passed over, with its words.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct PassedOver {
    pub branch: ::std::string::String,
    pub words: Words,
}
///The place is gone: why its work is over, and when it went, none where it never stood.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.PlaceGone")]
#[serde(deny_unknown_fields)]
pub struct PlaceGone {
    pub at: Time,
    ///The commit a landing made, for work over landed.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub commit: ::std::option::Option<Revision>,
    ///When it went.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub gone_at: ::std::option::Option<Seconds>,
    pub lease: Lease,
    ///Why the place's work is over.
    pub over: PlaceGoneOver,
    pub place: PlaceId,
}
///Why the place's work is over.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum PlaceGoneOver {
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
///flume kept the place, whose work is over, from its tidy, and why.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.PlaceKept")]
#[serde(deny_unknown_fields)]
pub struct PlaceKept {
    pub at: Time,
    pub kept: Kept,
    pub lease: Lease,
    pub place: PlaceId,
}
///The place's worktree and branch were made, or a standing role's place stood, and the place is live.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.PlaceMade")]
#[serde(deny_unknown_fields)]
pub struct PlaceMade {
    pub at: Time,
    ///The side effect whose outcome this is, where one was begun.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub effect: ::std::option::Option<EffectKey>,
    pub lease: Lease,
    pub place: PlaceId,
}
///What a launch fixed of a place, but its materials, which it names by their digest.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct PlaceRecord {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub address: ::std::option::Option<::std::string::String>,
    pub base: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub base_from: ::std::option::Option<PlaceRecordBaseFrom>,
    pub base_revision: Revision,
    ///The place's branch, none for a standing role's place, which holds checkouts and no branch.
    pub branch: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    pub declared: PlaceRecordDeclared,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub fix_of: ::std::option::Option<FixOf>,
    pub hold: ::std::vec::Vec<::std::string::String>,
    pub hold_submission: bool,
    pub hold_words: ::std::collections::BTreeMap<::std::string::String, Words>,
    pub intent: IntentKey,
    pub kind: KindNamed,
    pub location: Digest,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub mark: ::std::option::Option<::std::string::String>,
    pub materials: Digest,
    pub name: ::std::string::String,
    pub recipients: ::std::vec::Vec<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub recipients_from: ::std::option::Option<RecipientsFrom>,
    pub repository: Repository,
    pub stream: StreamHeld,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub token: ::std::option::Option<::std::string::String>,
}
///`PlaceRecordBaseFrom`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum PlaceRecordBaseFrom {
    #[serde(rename = "merge-queue")]
    MergeQueue,
    #[serde(rename = "origin")]
    Origin,
    #[serde(rename = "no-origin")]
    NoOrigin,
    #[serde(rename = "origin-lacks")]
    OriginLacks,
}
///`PlaceRecordDeclared`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum PlaceRecordDeclared {
    #[serde(rename = "launch")]
    Launch,
    #[serde(rename = "repository")]
    Repository,
    #[serde(rename = "flume")]
    Flume,
    #[serde(rename = "host")]
    Host,
}
///The place left flume's tables, no end of it pending, its own folder removed: the outcome of its removal. Its events stay.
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
    ///The removal whose outcome this is: the place's own folder removed, and what its make made where its launch was undone.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub effect: ::std::option::Option<EffectKey>,
    pub lease: Lease,
    pub place: PlaceId,
}
///The place stalled waiting on its caller: the stall's end, and whether a hold on the waiting move lapsed with it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.PlaceStalled")]
#[serde(deny_unknown_fields)]
pub struct PlaceStalled {
    pub at: Time,
    pub end: EndHeld,
    pub lapsed: bool,
    pub lease: Lease,
    pub place: PlaceId,
}
///The place is tidied once its tidy ended: its worktree and branch are gone or kept, its agents no longer run, and it stays tidied while an end of it is pending for a recipient.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.PlaceTidied")]
#[serde(deny_unknown_fields)]
pub struct PlaceTidied {
    pub at: Time,
    ///The commit a landing made, for work over landed.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub commit: ::std::option::Option<Revision>,
    pub lease: Lease,
    ///Why the place's work is over.
    pub over: PlaceTidiedOver,
    pub pending_for: ::std::vec::Vec<::std::string::String>,
    pub place: PlaceId,
    ///Each stage whose start no longer runs, by its index.
    pub stopped: ::std::vec::Vec<i64>,
    pub tidied_at: Seconds,
}
///Why the place's work is over.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum PlaceTidiedOver {
    #[serde(rename = "landed")]
    Landed,
    #[serde(rename = "dropped")]
    Dropped,
    #[serde(rename = "done")]
    Done,
}
///A caller set the place's priority.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.PriorityAsked")]
#[serde(deny_unknown_fields)]
pub struct PriorityAsked {
    pub at: Time,
    pub given: i64,
    pub lease: Lease,
    pub place: PlaceId,
    pub request: RequestId,
}
///A profile by its name, and what named it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ProfileHeld {
    pub from: ProfileHeldFrom,
    pub profile: ::std::string::String,
}
///`ProfileHeldFrom`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ProfileHeldFrom {
    #[serde(rename = "stream")]
    Stream,
    #[serde(rename = "host")]
    Host,
    #[serde(rename = "neither")]
    Neither,
}
///A stage's prompt as flume sent it: its text as a material, whether the start carried it, each sending and when it was received.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Prompt {
    pub carried: bool,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub received_at: ::std::option::Option<i64>,
    pub sendings: ::std::vec::Vec<Seconds>,
    pub text: Digest,
}
///A start's agent took its prompt: its record, and the stage has begun.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.PromptReceived")]
#[serde(deny_unknown_fields)]
pub struct PromptReceived {
    pub at: Time,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub place: PlaceId,
    pub record: ::std::string::String,
    ///The stage's name.
    pub stage: ::std::string::String,
    ///The start's number.
    pub start: i64,
}
///flume sent a start's prompt to its agent once more: the outcome of the prompt's send, where one was begun.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.PromptSent")]
#[serde(deny_unknown_fields)]
pub struct PromptSent {
    pub at: Time,
    ///The side effect whose outcome this is, where one was begun.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub effect: ::std::option::Option<EffectKey>,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
    ///The start's number.
    pub start: i64,
}
///Each readiness step's outcome and words.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Readiness {
    pub steps: ::std::vec::Vec<ReadyStep>,
}
///The place's readiness ran, with what each step said; where `index` is given, that stage stands in `state` after it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ReadinessRan")]
#[serde(deny_unknown_fields)]
pub struct ReadinessRan {
    pub at: Time,
    ///The side effect whose outcome this is, where one was begun.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub effect: ::std::option::Option<EffectKey>,
    ///The stage the readiness leaves in `state`.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub index: ::std::option::Option<i64>,
    pub lease: Lease,
    pub place: PlaceId,
    pub readiness: Readiness,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub state: ::std::option::Option<HeldStageState>,
}
///A readiness step's outcome and words.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ReadyStep {
    pub passed: bool,
    pub step: ::std::string::String,
    pub words: Words,
}
///What follows a readiness an act began beside the place's task, once it is concluded: the launch's first stage, or the stage a retry asked to start, named by the retry. Its conclusion reads the retry's words from its RetryAsked in the place's state.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ReadyThen {
    pub is: ReadyThenIs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub stage: ::std::option::Option<::std::string::String>,
}
///`ReadyThenIs`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ReadyThenIs {
    #[serde(rename = "launch")]
    Launch,
    #[serde(rename = "retry")]
    Retry,
}
///Where a launch took a place's recipients from: the launch, the environment, the session, an answerer or a standing agent with its source, the base place, or the role's run.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct RecipientsFrom {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub agent: ::std::option::Option<::std::string::String>,
    pub from: RecipientsFromFrom,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub source: ::std::option::Option<::std::string::String>,
}
///`RecipientsFromFrom`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum RecipientsFromFrom {
    #[serde(rename = "launch")]
    Launch,
    #[serde(rename = "environment")]
    Environment,
    #[serde(rename = "session")]
    Session,
    #[serde(rename = "answerer")]
    Answerer,
    #[serde(rename = "standing")]
    Standing,
    #[serde(rename = "base-place")]
    BasePlace,
    #[serde(rename = "role-run")]
    RoleRun,
}
///A repository by its `owner/name` on its forge, or by its id, the 12 hexadecimal digits of its common git directory's digest, where it has no forge origin.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Repository(pub ::std::string::String);
impl ::std::ops::Deref for Repository {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Repository> for ::std::string::String {
    fn from(value: Repository) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Repository {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A request's id, 32 hexadecimal digits that its command made.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct RequestId(pub ::std::string::String);
impl ::std::ops::Deref for RequestId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<RequestId> for ::std::string::String {
    fn from(value: RequestId) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for RequestId {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A caller asked flume to resume a hibernating stage, with its words.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ResumeAsked")]
#[serde(deny_unknown_fields)]
pub struct ResumeAsked {
    pub at: Time,
    pub lease: Lease,
    pub place: PlaceId,
    pub request: RequestId,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub stage: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub words: ::std::option::Option<::std::string::String>,
}
///One resume of a start.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ResumeHeld {
    pub at: Seconds,
    pub by: ResumeHeldBy,
    pub conversation: Conversation,
    pub identity: Identity,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub words: ::std::option::Option<Words>,
}
///`ResumeHeldBy`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ResumeHeldBy {
    #[serde(rename = "caller")]
    Caller,
    #[serde(rename = "message")]
    Message,
    #[serde(rename = "answer")]
    Answer,
    #[serde(rename = "delivery")]
    Delivery,
}
///A caller asked a retry of a stage, or of the submission where it names none, with its words, who gave them and the key of the stop-short they answer.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.RetryAsked")]
#[serde(deny_unknown_fields)]
pub struct RetryAsked {
    pub at: Time,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub by: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub key: ::std::option::Option<::std::string::String>,
    pub lease: Lease,
    pub place: PlaceId,
    pub request: RequestId,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub stage: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub words: ::std::option::Option<::std::string::String>,
}
///A commit, by its id.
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
///Why each role's address was not woken, by its address.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.RoleUnwoken")]
#[serde(deny_unknown_fields)]
pub struct RoleUnwoken {
    pub at: Time,
    pub lease: Lease,
    pub place: PlaceId,
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
}
///A stage waits for room on the host to start, with its place in the queue, its words and the conversation it carries; it is the place's current stage.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.RoomAwaited")]
#[serde(deny_unknown_fields)]
pub struct RoomAwaited {
    pub at: Time,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub place: PlaceId,
    pub room: RoomWait,
    ///The stage's name.
    pub stage: ::std::string::String,
}
///A stage's wait for room no longer carries a conversation.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.RoomCarryCleared")]
#[serde(deny_unknown_fields)]
pub struct RoomCarryCleared {
    pub at: Time,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
}
///What flume read of a stage's wait for room: each process that runs the conversation its start would carry, and what flume could not read of one.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.RoomRead")]
#[serde(deny_unknown_fields)]
pub struct RoomRead {
    pub at: Time,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub live: ::std::vec::Vec<LiveProcess>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub live_unread: ::std::option::Option<Words>,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
}
///A stage waiting for room on the host: its order, its words, and what it carries.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct RoomWait {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub carry: ::std::option::Option<CarryFrom>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub live: ::std::vec::Vec<LiveProcess>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub live_unread: ::std::option::Option<Words>,
    pub order: i64,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub words: ::std::option::Option<::std::string::String>,
}
///A moment by the host's clock, in seconds since the epoch.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Seconds(pub i64);
impl ::std::ops::Deref for Seconds {
    type Target = i64;
    fn deref(&self) -> &i64 {
        &self.0
    }
}
impl ::std::convert::From<Seconds> for i64 {
    fn from(value: Seconds) -> Self {
        value.0
    }
}
impl ::std::convert::From<i64> for Seconds {
    fn from(value: i64) -> Self {
        Self(value)
    }
}
///The submission's outcome sent the work back to a stage: that stage and those after it are not reached again, the submission is due no more and waits on nothing, and the stage starts with the words once the outcome is confirmed.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.SentBack")]
#[serde(deny_unknown_fields)]
pub struct SentBack {
    pub at: Time,
    ///The stage the work goes back to.
    pub index: i64,
    pub indices: ::std::vec::Vec<i64>,
    pub lease: Lease,
    pub place: PlaceId,
    ///The words the stage starts with.
    pub words: Words,
}
///An agent kept open for its answer let go: when, why, when it was ended and whether it was left in its pane.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct SessionClosed {
    pub at: Seconds,
    pub by: SessionClosedBy,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub ended_at: ::std::option::Option<Seconds>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub left_in_pane: ::std::option::Option<bool>,
}
///`SessionClosedBy`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum SessionClosedBy {
    #[serde(rename = "time")]
    Time,
    #[serde(rename = "stopped")]
    Stopped,
    #[serde(rename = "agent_ended")]
    AgentEnded,
    #[serde(rename = "account_spent")]
    AccountSpent,
    #[serde(rename = "hibernated")]
    Hibernated,
}
///A let-go session's agent ended; one let go to hibernate hibernates.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.SessionEnded")]
#[serde(deny_unknown_fields)]
pub struct SessionEnded {
    pub at: Time,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub hibernation: ::std::option::Option<HibernationHeld>,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
    ///The start's number.
    pub start: i64,
}
///The session a start's agent opened in, and where it came from.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct SessionHeld {
    pub from: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
}
///A let-go session was left in its pane.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.SessionLeftInPane")]
#[serde(deny_unknown_fields)]
pub struct SessionLeftInPane {
    pub at: Time,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
}
///flume let go of a stop-short's session kept open: when, why, when it was ended and whether it was left in its pane.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.SessionLetGo")]
#[serde(deny_unknown_fields)]
pub struct SessionLetGo {
    pub at: Time,
    pub closed: SessionClosed,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
}
///A span of the place's trace, 16 hexadecimal digits.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct SpanId(pub ::std::string::String);
impl ::std::ops::Deref for SpanId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<SpanId> for ::std::string::String {
    fn from(value: SpanId) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for SpanId {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A stage's end as it was read: its head, its report, a stop-short's words, and each part of what flume read that the store does not hold, as a material.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct StageEnd {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub addressee: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub closed: ::std::option::Option<SessionClosed>,
    pub commits: ::std::vec::Vec<Revision>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub group: ::std::option::Option<Digest>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub head: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub last_words: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub left_in_pane: ::std::option::Option<bool>,
    pub made: Digest,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub needs: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub open_until: ::std::option::Option<Seconds>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub report: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub screen: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub unsettled: ::std::option::Option<Unsettled>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub words: ::std::option::Option<::std::string::String>,
}
///What flume read of a stage's end so far, or with no `end` that it read none.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.StageEndRead")]
#[serde(deny_unknown_fields)]
pub struct StageEndRead {
    pub at: Time,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub end: ::std::option::Option<StageEnd>,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
}
///A start's agent ended its stage in `state`: delivered, finished, repeating or another end, with what was read of it.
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
    pub at: Time,
    pub counts_cleared: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub end: ::std::option::Option<StageEnd>,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
    ///The start's number.
    pub start: i64,
    pub state: HeldStageState,
}
///A stage of a place as it stands, its start and its end with it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct StageHeld {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub counts: ::std::option::Option<Counted>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub end: ::std::option::Option<StageHeldEnd>,
    pub name: ::std::string::String,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub refused_part: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub refused_setting: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub room: ::std::option::Option<StageHeldRoom>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session: ::std::option::Option<ChartSession>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub since: ::std::option::Option<i64>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub start: ::std::option::Option<StageHeldStart>,
    pub starts: i64,
    pub state: HeldStageState,
}
///`StageHeldEnd`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct StageHeldEnd {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub addressee: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub closed: ::std::option::Option<SessionClosed>,
    pub commits: ::std::vec::Vec<Revision>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub group: ::std::option::Option<Digest>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub head: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub last_words: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub left_in_pane: ::std::option::Option<bool>,
    pub made: Digest,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub needs: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub open_until: ::std::option::Option<Seconds>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub report: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub screen: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub unsettled: ::std::option::Option<Unsettled>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub words: ::std::option::Option<::std::string::String>,
}
///`StageHeldRoom`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct StageHeldRoom {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub carry: ::std::option::Option<CarryFrom>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub live: ::std::vec::Vec<LiveProcess>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub live_unread: ::std::option::Option<Words>,
    pub order: i64,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub words: ::std::option::Option<::std::string::String>,
}
///`StageHeldStart`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct StageHeldStart {
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub account: ::std::option::Option<StageHeldStartAccount>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub answered: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub asking_since: ::std::option::Option<Seconds>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub begun_at: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub conversation: ::std::option::Option<Conversation>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub counts: ::std::option::Option<Counted>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub dialog: ::std::option::Option<Dialog>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub first_quiet: ::std::option::Option<i64>,
    pub from: Digest,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub group: ::std::option::Option<Digest>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub handing: ::std::option::Option<Seconds>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub hibernated: ::std::option::Option<HibernationHeld>,
    pub identity: Identity,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub label: ::std::option::Option<LabelHeld>,
    pub last_head: Revision,
    pub last_head_move: Seconds,
    pub live: bool,
    pub made_from: i64,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub may_name: ::std::vec::Vec<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub messages: ::std::vec::Vec<MessageHeld>,
    pub n: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub opening: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub own: ::std::option::Option<Digest>,
    pub past_limit: bool,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub printed: ::std::option::Option<::std::string::String>,
    pub program: ::std::string::String,
    pub prompt: Prompt,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub record: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub resumes: ::std::vec::Vec<ResumeHeld>,
    pub secret: Digest,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session: ::std::option::Option<SessionHeld>,
    pub settings: Digest,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub span: ::std::option::Option<SpanId>,
    pub start_head: Revision,
    pub start_record: StartRecord,
    pub started_at: Seconds,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub terminal: ::std::option::Option<ProfileHeld>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub words: ::std::option::Option<::std::string::String>,
}
///`StageHeldStartAccount`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct StageHeldStartAccount {
    pub from: StageHeldStartAccountFrom,
    pub name: ::std::string::String,
    pub pool: ::std::string::String,
}
///`StageHeldStartAccountFrom`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum StageHeldStartAccountFrom {
    #[serde(rename = "affinity")]
    Affinity,
    #[serde(rename = "strategy")]
    Strategy,
    #[serde(rename = "conversation")]
    Conversation,
}
///A stage stands on hold.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.StageOnHold")]
#[serde(deny_unknown_fields)]
pub struct StageOnHold {
    pub at: Time,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
}
///A start's agent no longer runs, and its stage waits for room to start again, carrying its conversation.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.StageRequeued")]
#[serde(deny_unknown_fields)]
pub struct StageRequeued {
    pub at: Time,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub place: PlaceId,
    pub room: RoomWait,
    ///The stage's name.
    pub stage: ::std::string::String,
    ///The start's number.
    pub start: i64,
}
///A stage that had not started was stopped.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.StageStopped")]
#[serde(deny_unknown_fields)]
pub struct StageStopped {
    pub at: Time,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
}
///Whether a stage stands stuck, its agent quiet past its limit with nothing delivered, or at work again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.StageStuck")]
#[serde(deny_unknown_fields)]
pub struct StageStuck {
    pub at: Time,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
    pub stuck: bool,
}
///The stages after a retried one are not reached again; where `submission` is true, the submission is due no more, waits on nothing and its landing is no longer refused.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.StagesUnreached")]
#[serde(deny_unknown_fields)]
pub struct StagesUnreached {
    pub at: Time,
    pub indices: ::std::vec::Vec<i64>,
    pub lease: Lease,
    pub place: PlaceId,
    pub submission: bool,
}
///One start of a stage and its agent, each part the store does not hold, the start's secret, settings and their layers, its prompt's text, its own settings and its printed command among them, a material.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct StartHeld {
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub account: ::std::option::Option<StartHeldAccount>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub answered: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub asking_since: ::std::option::Option<Seconds>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub begun_at: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub conversation: ::std::option::Option<Conversation>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub counts: ::std::option::Option<Counted>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub dialog: ::std::option::Option<Dialog>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub first_quiet: ::std::option::Option<i64>,
    pub from: Digest,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub group: ::std::option::Option<Digest>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub handing: ::std::option::Option<Seconds>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub hibernated: ::std::option::Option<HibernationHeld>,
    pub identity: Identity,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub label: ::std::option::Option<LabelHeld>,
    pub last_head: Revision,
    pub last_head_move: Seconds,
    pub live: bool,
    pub made_from: i64,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub may_name: ::std::vec::Vec<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub messages: ::std::vec::Vec<MessageHeld>,
    pub n: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub opening: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub own: ::std::option::Option<Digest>,
    pub past_limit: bool,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub printed: ::std::option::Option<::std::string::String>,
    pub program: ::std::string::String,
    pub prompt: Prompt,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub record: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub resumes: ::std::vec::Vec<ResumeHeld>,
    pub secret: Digest,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session: ::std::option::Option<SessionHeld>,
    pub settings: Digest,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub span: ::std::option::Option<SpanId>,
    pub start_head: Revision,
    pub start_record: StartRecord,
    pub started_at: Seconds,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub terminal: ::std::option::Option<ProfileHeld>,
    ///When flume answered the folder-trust question the agent's program asked once its open returned, where it did: a start's one answer.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trusted: ::std::option::Option<Seconds>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub words: ::std::option::Option<::std::string::String>,
}
///`StartHeldAccount`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct StartHeldAccount {
    pub from: StartHeldAccountFrom,
    pub name: ::std::string::String,
    pub pool: ::std::string::String,
}
///`StartHeldAccountFrom`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum StartHeldAccountFrom {
    #[serde(rename = "affinity")]
    Affinity,
    #[serde(rename = "strategy")]
    Strategy,
    #[serde(rename = "conversation")]
    Conversation,
}
///What a start's agent is to run under: its program, its account and each variable's keyed digest, never a value.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct StartRecord {
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub account: ::std::option::Option<::std::string::String>,
    pub env: ::std::collections::BTreeMap<::std::string::String, ::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub mode: ::std::option::Option<::std::string::String>,
    pub program: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session: ::std::option::Option<::std::string::String>,
}
///A stage's start was refused before its agent was opened: the part of its prompt that could not be filled, or the setting at fault.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.StartRefused")]
#[serde(deny_unknown_fields)]
pub struct StartRefused {
    pub at: Time,
    ///Whether the stage is the place's current one now.
    pub current: bool,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub part: ::std::option::Option<::std::string::String>,
    pub place: PlaceId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub setting: ::std::option::Option<Words>,
    ///The stage's name.
    pub stage: ::std::string::String,
}
///A start that carried a conversation did not begin, in its words.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.StartUncarried")]
#[serde(deny_unknown_fields)]
pub struct StartUncarried {
    pub at: Time,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
    ///The start's number.
    pub start: i64,
    pub words: Words,
}
///A start's agent began unsettled, as its program reported.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.StartUnsettled")]
#[serde(deny_unknown_fields)]
pub struct StartUnsettled {
    pub at: Time,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
    ///The start's number.
    pub start: i64,
    pub unsettled: Unsettled,
}
///A caller asked flume to stop a stage's agent.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.StopAsked")]
#[serde(deny_unknown_fields)]
pub struct StopAsked {
    pub at: Time,
    pub lease: Lease,
    pub place: PlaceId,
    pub request: RequestId,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub stage: ::std::option::Option<::std::string::String>,
}
///The stop-short a stalled place waits on.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct StopShortWaited {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub addressee: ::std::option::Option<::std::string::String>,
    pub key: ::std::string::String,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub needs: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub words: ::std::option::Option<::std::string::String>,
}
///The stream a place runs in, and where it came from.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct StreamHeld {
    pub from: ::std::string::String,
    pub name: ::std::string::String,
}
///The merge queue's verdict on the submission, as flume acted on it, and what the place now waits on.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.SubmissionDecided")]
#[serde(deny_unknown_fields)]
pub struct SubmissionDecided {
    pub at: Time,
    pub lease: Lease,
    pub place: PlaceId,
    pub verdict: Verdict,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Words>,
}
///Whether the place is due to be submitted.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.SubmissionDue")]
#[serde(deny_unknown_fields)]
pub struct SubmissionDue {
    pub at: Time,
    pub due: bool,
    pub lease: Lease,
    pub place: PlaceId,
}
///flume read the place's submission again, and the submissions that passed it over.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.SubmissionRead")]
#[serde(deny_unknown_fields)]
pub struct SubmissionRead {
    pub at: Time,
    pub lease: Lease,
    pub passed_over: ::std::vec::Vec<PassedOver>,
    pub place: PlaceId,
}
///The merge queue took the submission under its id.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.SubmissionTaken")]
#[serde(deny_unknown_fields)]
pub struct SubmissionTaken {
    pub at: Time,
    pub id: ::std::string::String,
    pub lease: Lease,
    pub place: PlaceId,
}
///flume could not read the place's submission, in the merge queue's words.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.SubmissionUnread")]
#[serde(deny_unknown_fields)]
pub struct SubmissionUnread {
    pub at: Time,
    pub lease: Lease,
    pub place: PlaceId,
    pub words: Words,
}
///What the place's submission waits on, or with no `waiting` that it waits on nothing.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.SubmissionWaits")]
#[serde(deny_unknown_fields)]
pub struct SubmissionWaits {
    pub at: Time,
    pub lease: Lease,
    pub place: PlaceId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Words>,
}
///The place was submitted to the merge queue: the submission's id and request, the one it follows, the outcome the merge queue decided at once with the key its confirm names, or the merge queue's refusal and what the place now waits on.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.Submitted")]
#[serde(deny_unknown_fields)]
pub struct Submitted {
    pub at: Time,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub before: ::std::option::Option<::std::string::String>,
    ///The key the confirm of the outcome decided at once names.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub confirm: ::std::option::Option<::std::string::String>,
    ///The outcome the merge queue decided at once for the submission, which flume acts on once the submit is concluded.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub decided: ::std::option::Option<Verdict>,
    ///The side effect whose outcome this is, where one was begun.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub effect: ::std::option::Option<EffectKey>,
    ///The merge queue's words where it decided at once to hold the submission's landing.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub held: ::std::option::Option<Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    pub lease: Lease,
    ///The base's revision the merge queue tested a conflict it decided at once against.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub onto: ::std::option::Option<Revision>,
    pub place: PlaceId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub refused: ::std::option::Option<Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission_request: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Words>,
}
///The recipients a tidied place's ends are still pending for.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.TidiedPending")]
#[serde(deny_unknown_fields)]
pub struct TidiedPending {
    pub at: Time,
    pub lease: Lease,
    pub pending_for: ::std::vec::Vec<::std::string::String>,
    pub place: PlaceId,
}
///A caller asked flume to tidy the place.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.TidyAsked")]
#[serde(deny_unknown_fields)]
pub struct TidyAsked {
    pub at: Time,
    pub lease: Lease,
    pub place: PlaceId,
    pub request: RequestId,
}
///The place's tidy, the side effect `effect`, ended: its worktree, its branch and what its terminals made for it removed, or the place kept and why; each branch kept, with the commits its base lacks or the merge queue's words; and what each terminal closed and kept.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.TidyEnded")]
#[serde(deny_unknown_fields)]
pub struct TidyEnded {
    pub at: Time,
    ///Each branch the tidy kept, named once.
    pub branches_kept: ::std::vec::Vec<TidyEndedBranchesKeptItem>,
    pub effect: EffectKey,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub kept: ::std::option::Option<Kept>,
    pub lease: Lease,
    pub place: PlaceId,
    ///Whether the tidy removed the place's worktree and branch, as it does where nothing keeps the place.
    pub removed: bool,
    ///What each terminal closed and kept of what it made for the place, by the terminal's profile.
    pub terminals_tidied: ::std::vec::Vec<TidyEndedTerminalsTidiedItem>,
}
///`TidyEndedBranchesKeptItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct TidyEndedBranchesKeptItem {
    pub branch: ::std::string::String,
    pub commits: ::std::vec::Vec<Revision>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reason: ::std::option::Option<Words>,
}
///`TidyEndedTerminalsTidiedItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct TidyEndedTerminalsTidiedItem {
    pub closed: ::std::vec::Vec<::std::string::String>,
    pub kept: ::std::vec::Vec<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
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
///The place's work is over, and its trace ended then.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.TraceEnded")]
#[serde(deny_unknown_fields)]
pub struct TraceEnded {
    pub at: Time,
    pub lease: Lease,
    pub place: PlaceId,
}
///A place's trace: its 32 hex digits, its place's span's 16, when the place's span runs from, and when it went.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct TraceHeld {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub ended: ::std::option::Option<Seconds>,
    pub from: Seconds,
    pub span: SpanId,
    pub trace: ::std::string::String,
}
///flume answered the folder-trust question an agent's program asked once its open returned: the outcome of the trust answer begun beside the place's task.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.TrustAnswered")]
#[serde(deny_unknown_fields)]
pub struct TrustAnswered {
    ///Whether the terminal answered the question, which its screen showed as the answer was typed.
    pub answered: bool,
    pub at: Time,
    ///The trust answer whose outcome this is.
    pub effect: EffectKey,
    ///The stage, by its index.
    pub index: i64,
    pub lease: Lease,
    pub place: PlaceId,
    ///The stage's name.
    pub stage: ::std::string::String,
    ///The start's number.
    pub start: i64,
}
///A checkout's move not made.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Unmoved {
    pub at: Seconds,
    pub reason: Words,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tip: ::std::option::Option<Revision>,
}
///How an agent began otherwise than its start recorded, by its variables' names alone.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Unsettled {
    pub different: ::std::vec::Vec<::std::string::String>,
    pub missing: ::std::vec::Vec<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub mode: ::std::option::Option<ModeBegan>,
    pub program: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session: ::std::option::Option<bool>,
}
///The merge queue's verdict on a submission: what it is, landed, failed, in conflict with its base, withdrawn or refused, and the facts it holds: the commit it landed at and whether the place and its branch were removed, the files contested as a material, the merge queue's words of a failure or a conflict, and the reason of a refusal.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Verdict {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub branch_removed: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub commit: ::std::option::Option<Revision>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Digest>,
    pub is: VerdictIs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub place_removed: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reason: ::std::option::Option<Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub words: ::std::option::Option<Words>,
}
///`VerdictIs`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum VerdictIs {
    #[serde(rename = "landed")]
    Landed,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "conflict")]
    Conflict,
    #[serde(rename = "withdrawn")]
    Withdrawn,
    #[serde(rename = "refused")]
    Refused,
}
///A wait of the place ended, by its span.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.WaitEnded")]
#[serde(deny_unknown_fields)]
pub struct WaitEnded {
    pub at: Time,
    pub lease: Lease,
    pub place: PlaceId,
    pub span: SpanId,
}
///An open wait of a place: its span, whom it waits on, its move, its stage and since when.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct WaitHeld {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub held: ::std::option::Option<bool>,
    #[serde(rename = "move")]
    pub move_: ::std::string::String,
    pub on: WaitHeldOn,
    pub since: Seconds,
    pub span: SpanId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub stage: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub stalled: ::std::option::Option<bool>,
}
///`WaitHeldOn`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum WaitHeldOn {
    #[serde(rename = "caller")]
    Caller,
    #[serde(rename = "host")]
    Host,
    #[serde(rename = "merge-queue")]
    MergeQueue,
    #[serde(rename = "person")]
    Person,
}
///An open wait of the place, by its span, was held by a hold, or the place stalled on it, since it opened: the two facts the settle decided of it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.WaitMarked")]
#[serde(deny_unknown_fields)]
pub struct WaitMarked {
    pub at: Time,
    pub held: bool,
    pub lease: Lease,
    pub place: PlaceId,
    pub span: SpanId,
    pub stalled: bool,
}
///A wait of the place opened: its span, whom it waits on, its move, its stage, since when, and whether a hold holds it or the place stalled on it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.WaitOpened")]
#[serde(deny_unknown_fields)]
pub struct WaitOpened {
    pub at: Time,
    pub held: bool,
    pub lease: Lease,
    #[serde(rename = "move")]
    pub move_: ::std::string::String,
    pub on: WaitOpenedOn,
    pub place: PlaceId,
    pub since: Seconds,
    pub span: SpanId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub stage: ::std::option::Option<::std::string::String>,
    pub stalled: bool,
}
///`WaitOpenedOn`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum WaitOpenedOn {
    #[serde(rename = "caller")]
    Caller,
    #[serde(rename = "host")]
    Host,
    #[serde(rename = "merge-queue")]
    MergeQueue,
    #[serde(rename = "person")]
    Person,
}
///The move a place waits on its caller for, why, since when, its words, and whether it stalled.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Waiting {
    pub act: Act,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub closed: ::std::option::Option<SessionClosed>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub open_until: ::std::option::Option<Seconds>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub since: ::std::option::Option<i64>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub stage: ::std::option::Option<::std::string::String>,
    pub stalled: bool,
    pub why: Waits,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub words: ::std::option::Option<::std::string::String>,
}
///flume read the move the place waits on its caller for, or, with no `waiting`, that it waits on none; where the move is another than the one it waited on, a hold on the waiting move goes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.WaitingRead")]
#[serde(deny_unknown_fields)]
pub struct WaitingRead {
    pub at: Time,
    pub lease: Lease,
    pub moved: bool,
    pub place: PlaceId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
}
///Why a place waits on its caller.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum Waits {
    #[serde(rename = "on_hold")]
    OnHold,
    #[serde(rename = "answer")]
    Answer,
    #[serde(rename = "lost")]
    Lost,
    #[serde(rename = "never_begun")]
    NeverBegun,
    #[serde(rename = "dialog")]
    Dialog,
    #[serde(rename = "unready")]
    Unready,
    #[serde(rename = "refused")]
    Refused,
    #[serde(rename = "stopped")]
    Stopped,
    #[serde(rename = "past_bound")]
    PastBound,
    #[serde(rename = "submission")]
    Submission,
    #[serde(rename = "delivered")]
    Delivered,
    #[serde(rename = "unsubmitted")]
    Unsubmitted,
    #[serde(rename = "forge_refused")]
    ForgeRefused,
    #[serde(rename = "decision")]
    Decision,
}
///Words, inline: a person's, an agent's or a tool's.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Words(pub ::std::string::String);
impl ::std::ops::Deref for Words {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Words> for ::std::string::String {
    fn from(value: Words) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Words {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///Words were handed to a start's agent: when they were last sent or taken, and when the agent's own record read them received.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.WordsHanded")]
#[serde(deny_unknown_fields)]
pub struct WordsHanded {
    pub at: Time,
    pub effect: EffectKey,
    pub lease: Lease,
    pub place: PlaceId,
    pub received_at: Seconds,
    pub sent_at: Seconds,
}
///The place's work is over: landed, dropped or done.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.WorkOver")]
#[serde(deny_unknown_fields)]
pub struct WorkOver {
    pub at: Time,
    ///The commit a landing made, for work over landed.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub commit: ::std::option::Option<Revision>,
    pub lease: Lease,
    ///Why the place's work is over.
    pub over: WorkOverOver,
    pub place: PlaceId,
}
///Why the place's work is over.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum WorkOverOver {
    #[serde(rename = "landed")]
    Landed,
    #[serde(rename = "dropped")]
    Dropped,
    #[serde(rename = "done")]
    Done,
}
impl ::livestore_schema::SchemaType for AccountMove {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::union([
            ::livestore_schema::value_schema::struct_([
                ("on", ::livestore_schema::value_schema::literal("stage")),
                ("at", <Seconds as ::livestore_schema::SchemaType>::schema()),
                (
                    "carried",
                    <::std::option::Option<
                        bool,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "from",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "stage",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "to",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "until",
                    <::std::option::Option<
                        Seconds,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                ("why", <AccountMoveWhy as ::livestore_schema::SchemaType>::schema()),
                (
                    "window",
                    <::std::option::Option<
                        ::std::string::String,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("on", ::livestore_schema::value_schema::literal("intent")),
                ("at", <Seconds as ::livestore_schema::SchemaType>::schema()),
                (
                    "carried",
                    <::std::option::Option<
                        bool,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "from",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "program",
                    <::std::option::Option<
                        ::std::string::String,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "to",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "until",
                    <::std::option::Option<
                        Seconds,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                ("why", <AccountMoveWhy as ::livestore_schema::SchemaType>::schema()),
                (
                    "window",
                    <::std::option::Option<
                        ::std::string::String,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
        ])
    }
}
impl ::livestore_schema::SchemaType for AccountMoveWhy {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["spent", "threshold", "full"])
    }
}
impl ::livestore_schema::SchemaType for Act {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "retry",
            "stop",
            "drop",
            "done",
            "finish",
            "message",
            "needs",
            "priority",
            "hold",
            "answer",
            "decide",
            "hibernate",
            "resume",
            "launch",
            "tidy",
        ])
    }
}
impl ::livestore_schema::SchemaType for AnswerClaim {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("at", <Seconds as ::livestore_schema::SchemaType>::schema()),
            (
                "by",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "key",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("until", <Seconds as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for AnswerHeld {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("act", <Act as ::livestore_schema::SchemaType>::schema()),
            ("at", <Seconds as ::livestore_schema::SchemaType>::schema()),
            (
                "by",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "key",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "session",
                <::std::option::Option<
                    Handed,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("words", <Words as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for BaseFix {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::union([
            ::livestore_schema::value_schema::struct_([
                ("ended", ::livestore_schema::value_schema::literal("live")),
                ("cause", <FixCause as ::livestore_schema::SchemaType>::schema()),
                ("launched", <Seconds as ::livestore_schema::SchemaType>::schema()),
                (
                    "name",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                ("number", <i64 as ::livestore_schema::SchemaType>::schema()),
                ("place", <Digest as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("ended", ::livestore_schema::value_schema::literal("landed")),
                ("cause", <FixCause as ::livestore_schema::SchemaType>::schema()),
                ("commit", <Revision as ::livestore_schema::SchemaType>::schema()),
                ("launched", <Seconds as ::livestore_schema::SchemaType>::schema()),
                (
                    "name",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                ("number", <i64 as ::livestore_schema::SchemaType>::schema()),
                ("place", <Digest as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("ended", ::livestore_schema::value_schema::literal("dropped")),
                ("cause", <FixCause as ::livestore_schema::SchemaType>::schema()),
                ("launched", <Seconds as ::livestore_schema::SchemaType>::schema()),
                (
                    "name",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                ("number", <i64 as ::livestore_schema::SchemaType>::schema()),
                ("place", <Digest as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("ended", ::livestore_schema::value_schema::literal("refused")),
                ("cause", <FixCause as ::livestore_schema::SchemaType>::schema()),
                ("launched", <Seconds as ::livestore_schema::SchemaType>::schema()),
                (
                    "name",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                ("number", <i64 as ::livestore_schema::SchemaType>::schema()),
                ("place", <Digest as ::livestore_schema::SchemaType>::schema()),
                ("reason", <Words as ::livestore_schema::SchemaType>::schema()),
            ]),
        ])
    }
}
impl ::livestore_schema::SchemaType for CarryFrom {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("carry", <bool as ::livestore_schema::SchemaType>::schema()),
            (
                "cause",
                <::std::option::Option<
                    CarryFromCause,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "resumed_by",
                <::std::option::Option<
                    CarryFromResumedBy,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("start", <Identity as ::livestore_schema::SchemaType>::schema()),
            (
                "why",
                <::std::option::Option<
                    Words,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for CarryFromCause {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["spent", "lost", "hibernated"])
    }
}
impl ::livestore_schema::SchemaType for CarryFromResumedBy {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "caller",
            "message",
            "answer",
            "delivery",
        ])
    }
}
impl ::livestore_schema::SchemaType for ChartAnswer {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("answer", <Words as ::livestore_schema::SchemaType>::schema()),
            ("at", <Seconds as ::livestore_schema::SchemaType>::schema()),
            ("by", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
            ("id", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
            (
                "region",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for ChartHeld {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "answers",
                <::std::vec::Vec<
                    ChartAnswer,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "decisions",
                <::std::vec::Vec<
                    DecisionHeld,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("over", <bool as ::livestore_schema::SchemaType>::schema()),
            (
                "stages",
                <::std::collections::BTreeMap<
                    ::std::string::String,
                    ChartStageHeld,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("state", <ObjectHeld as ::livestore_schema::SchemaType>::schema()),
            ("template", <Digest as ::livestore_schema::SchemaType>::schema()),
            (
                "words",
                <::std::option::Option<
                    Words,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for ChartSession {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("declared", <Digest as ::livestore_schema::SchemaType>::schema()),
            ("entry", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "file",
                <::std::option::Option<
                    Digest,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("n", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "stage",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for ChartStageHeld {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("entry", <i64 as ::livestore_schema::SchemaType>::schema()),
            ("send_backs", <i64 as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for ChartTickedEnteredItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("entry", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "path",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("words_taken", <bool as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for ChartTickedSentBackItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "path",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "words",
                <::std::option::Option<
                    Words,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for CheckoutHeld {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "address",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "base",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "base_from",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("binding", <Digest as ::livestore_schema::SchemaType>::schema()),
            (
                "folder",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "moved_at",
                <::std::option::Option<
                    Seconds,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("repository", <Digest as ::livestore_schema::SchemaType>::schema()),
            ("revision", <Revision as ::livestore_schema::SchemaType>::schema()),
            (
                "unmoved",
                <::std::option::Option<
                    Unmoved,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for CheckoutMove {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "base_from",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "folder",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "moved_at",
                <::std::option::Option<
                    Seconds,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "revision",
                <::std::option::Option<
                    Revision,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "unmoved",
                <::std::option::Option<
                    Unmoved,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for CloseFor {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("is", <CloseForIs as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for CloseForIs {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "stop",
            "drop",
            "done",
            "finish",
            "retry",
            "tidy",
            "delivered",
            "hibernation",
            "let-go",
            "spent",
            "uncarried",
            "unsettled",
            "session",
            "foreign",
            "send-back",
        ])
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
impl ::livestore_schema::SchemaType for Conversation {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("carried", <bool as ::livestore_schema::SchemaType>::schema()),
            (
                "cause",
                <::std::option::Option<
                    ConversationCause,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("from", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "why",
                <::std::option::Option<
                    Words,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for ConversationCause {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["spent", "lost", "hibernated"])
    }
}
impl ::livestore_schema::SchemaType for Counted {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("at", <Seconds as ::livestore_schema::SchemaType>::schema()),
            ("head", <Revision as ::livestore_schema::SchemaType>::schema()),
            ("made_from", <i64 as ::livestore_schema::SchemaType>::schema()),
            ("start", <i64 as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for DecisionHeld {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "answers",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "kind",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "region",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "shows",
                <::std::vec::Vec<Words> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "since",
                <::std::option::Option<
                    Seconds,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "state",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for Dialog {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("since", <Seconds as ::livestore_schema::SchemaType>::schema()),
            ("words", <Words as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Digest {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Effect {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::union([
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("make")),
                ("key", <EffectKey as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("ready")),
                ("key", <EffectKey as ::livestore_schema::SchemaType>::schema()),
                (
                    "then",
                    <::std::option::Option<
                        ReadyThen,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("start")),
                (
                    "account",
                    <::std::option::Option<
                        ::std::string::String,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "effort",
                    <::std::option::Option<
                        ::std::string::String,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                ("identity", <Identity as ::livestore_schema::SchemaType>::schema()),
                ("index", <i64 as ::livestore_schema::SchemaType>::schema()),
                ("key", <EffectKey as ::livestore_schema::SchemaType>::schema()),
                (
                    "mode",
                    <::std::option::Option<
                        ::std::string::String,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                ("settings", <Digest as ::livestore_schema::SchemaType>::schema()),
                ("span", <SpanId as ::livestore_schema::SchemaType>::schema()),
                (
                    "stage",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("close")),
                ("for", <CloseFor as ::livestore_schema::SchemaType>::schema()),
                ("key", <EffectKey as ::livestore_schema::SchemaType>::schema()),
                (
                    "stage",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                ("start", <i64 as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("hand")),
                ("at", <Seconds as ::livestore_schema::SchemaType>::schema()),
                (
                    "end",
                    <::std::option::Option<
                        ::std::string::String,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                ("key", <EffectKey as ::livestore_schema::SchemaType>::schema()),
                ("offered", <bool as ::livestore_schema::SchemaType>::schema()),
                (
                    "stage",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                ("start", <i64 as ::livestore_schema::SchemaType>::schema()),
                ("until", <Seconds as ::livestore_schema::SchemaType>::schema()),
                ("words", <Words as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("submit")),
                ("key", <EffectKey as ::livestore_schema::SchemaType>::schema()),
                ("submit", <i64 as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("confirm")),
                ("key", <EffectKey as ::livestore_schema::SchemaType>::schema()),
                (
                    "submission",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("launch-fix")),
                ("key", <EffectKey as ::livestore_schema::SchemaType>::schema()),
                (
                    "name",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                ("number", <i64 as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("show")),
                ("key", <EffectKey as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("prompt")),
                ("key", <EffectKey as ::livestore_schema::SchemaType>::schema()),
                ("sending", <i64 as ::livestore_schema::SchemaType>::schema()),
                (
                    "stage",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                ("start", <i64 as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("trust")),
                ("key", <EffectKey as ::livestore_schema::SchemaType>::schema()),
                (
                    "stage",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                ("start", <i64 as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("remove")),
                ("key", <EffectKey as ::livestore_schema::SchemaType>::schema()),
                ("undo", <bool as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("batch")),
                (
                    "by",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                ("claimed", <Seconds as ::livestore_schema::SchemaType>::schema()),
                ("key", <EffectKey as ::livestore_schema::SchemaType>::schema()),
                (
                    "keys",
                    <::std::vec::Vec<
                        ::std::string::String,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "recipient",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "session",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "terminal",
                    <::std::option::Option<
                        ::std::string::String,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("open-branch")),
                (
                    "branch",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                ("key", <EffectKey as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("close-branch")),
                (
                    "branch",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                ("key", <EffectKey as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("tidy")),
                ("key", <EffectKey as ::livestore_schema::SchemaType>::schema()),
            ]),
        ])
    }
}
impl ::livestore_schema::SchemaType for EffectKey {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for EndHeld {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::union([
            ::livestore_schema::value_schema::struct_([
                ("of", ::livestore_schema::value_schema::literal("stage")),
                (
                    "answer",
                    <::std::option::Option<
                        AnswerHeld,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "answered",
                    <::std::option::Option<
                        i64,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "claim",
                    <::std::option::Option<
                        AnswerClaim,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                ("end", <StageEnd as ::livestore_schema::SchemaType>::schema()),
                (
                    "quiet_from",
                    <::std::option::Option<
                        Seconds,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                ("read_at", <Seconds as ::livestore_schema::SchemaType>::schema()),
                (
                    "stage",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                ("start", <i64 as ::livestore_schema::SchemaType>::schema()),
                ("state", <HeldStageState as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("of", ::livestore_schema::value_schema::literal("submission")),
                (
                    "answer",
                    <::std::option::Option<
                        AnswerHeld,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "claim",
                    <::std::option::Option<
                        AnswerClaim,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                ("read_at", <Seconds as ::livestore_schema::SchemaType>::schema()),
                ("submit", <i64 as ::livestore_schema::SchemaType>::schema()),
                ("verdict", <Verdict as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("of", ::livestore_schema::value_schema::literal("stall")),
                (
                    "answer",
                    <::std::option::Option<
                        AnswerHeld,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "answerer",
                    <::std::option::Option<
                        ::std::string::String,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "claim",
                    <::std::option::Option<
                        AnswerClaim,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "lapsed",
                    <::std::option::Option<
                        Words,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                ("read_at", <Seconds as ::livestore_schema::SchemaType>::schema()),
                ("since", <Seconds as ::livestore_schema::SchemaType>::schema()),
                (
                    "stop_short",
                    <::std::option::Option<
                        StopShortWaited,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                ("waiting", <Words as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("of", ::livestore_schema::value_schema::literal("over")),
                (
                    "answer",
                    <::std::option::Option<
                        AnswerHeld,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "claim",
                    <::std::option::Option<
                        AnswerClaim,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                ("over", <OverEnd as ::livestore_schema::SchemaType>::schema()),
                ("read_at", <Seconds as ::livestore_schema::SchemaType>::schema()),
            ]),
        ])
    }
}
impl ::livestore_schema::SchemaType for FixCause {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::union([
            ::livestore_schema::value_schema::struct_([
                ("is", ::livestore_schema::value_schema::literal("forecast")),
                ("head", <Revision as ::livestore_schema::SchemaType>::schema()),
                ("onto", <Revision as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("is", ::livestore_schema::value_schema::literal("failed")),
                (
                    "submission",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("is", ::livestore_schema::value_schema::literal("conflicted")),
                (
                    "onto",
                    <::std::option::Option<
                        Revision,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "submission",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
        ])
    }
}
impl ::livestore_schema::SchemaType for FixEndedEnded {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["landed", "dropped"])
    }
}
impl ::livestore_schema::SchemaType for FixOf {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("cause", <FixCause as ::livestore_schema::SchemaType>::schema()),
            ("number", <i64 as ::livestore_schema::SchemaType>::schema()),
            ("place", <Digest as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Forecast {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::union([
            ::livestore_schema::value_schema::struct_([
                ("is", ::livestore_schema::value_schema::literal("clear")),
                ("head", <Revision as ::livestore_schema::SchemaType>::schema()),
                ("onto", <Revision as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("is", ::livestore_schema::value_schema::literal("conflict")),
                ("files", <Digest as ::livestore_schema::SchemaType>::schema()),
                ("head", <Revision as ::livestore_schema::SchemaType>::schema()),
                ("onto", <Revision as ::livestore_schema::SchemaType>::schema()),
                (
                    "with",
                    <::std::vec::Vec<
                        ::std::string::String,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                ("words", <Words as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("is", ::livestore_schema::value_schema::literal("could_not_read")),
                ("reason", <Words as ::livestore_schema::SchemaType>::schema()),
            ]),
        ])
    }
}
impl ::livestore_schema::SchemaType for ForecastHeld {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("at", <Seconds as ::livestore_schema::SchemaType>::schema()),
            ("forecast", <Forecast as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Handed {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("received_at", <Seconds as ::livestore_schema::SchemaType>::schema()),
            ("sent_at", <Seconds as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for HeldStageState {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "not_reached",
            "on_hold",
            "waiting_on_readiness",
            "waiting_for_room",
            "refused",
            "starting",
            "started",
            "begun",
            "never_begun",
            "stuck",
            "lost",
            "stopped",
            "delivered",
            "repeating",
            "ended_short",
            "finished",
            "hibernating",
        ])
    }
}
impl ::livestore_schema::SchemaType for HibernationHeld {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "account",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("since", <Seconds as ::livestore_schema::SchemaType>::schema()),
            ("why", <HibernationHeldWhy as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for HibernationHeldWhy {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["idle", "caller", "kept_open"])
    }
}
impl ::livestore_schema::SchemaType for Hold {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::union([
            ::livestore_schema::value_schema::struct_([
                ("on", ::livestore_schema::value_schema::literal("stage")),
                (
                    "bound",
                    <::std::option::Option<
                        Seconds,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "lapsed",
                    <::std::option::Option<
                        Seconds,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                ("since", <Seconds as ::livestore_schema::SchemaType>::schema()),
                (
                    "stage",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "words",
                    <::std::option::Option<
                        Words,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("on", ::livestore_schema::value_schema::literal("submission")),
                (
                    "bound",
                    <::std::option::Option<
                        Seconds,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "lapsed",
                    <::std::option::Option<
                        Seconds,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                ("since", <Seconds as ::livestore_schema::SchemaType>::schema()),
                (
                    "words",
                    <::std::option::Option<
                        Words,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("on", ::livestore_schema::value_schema::literal("waiting")),
                (
                    "bound",
                    <::std::option::Option<
                        Seconds,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "lapsed",
                    <::std::option::Option<
                        Seconds,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                ("since", <Seconds as ::livestore_schema::SchemaType>::schema()),
                (
                    "words",
                    <::std::option::Option<
                        Words,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
        ])
    }
}
impl ::livestore_schema::SchemaType for HoldAskedOn {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["stage", "submission", "waiting"])
    }
}
impl ::livestore_schema::SchemaType for HoldLiftedOn {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["stage", "submission", "waiting"])
    }
}
impl ::livestore_schema::SchemaType for Identity {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "place",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "repository",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "resume",
                <::std::option::Option<i64> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "stage",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("start", <i64 as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for IntentKey {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::union([
            ::livestore_schema::value_schema::struct_([
                ("from", ::livestore_schema::value_schema::literal("launch")),
                (
                    "digest",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "name",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("from", ::livestore_schema::value_schema::literal("base")),
                (
                    "base",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "digest",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "repository",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
        ])
    }
}
impl ::livestore_schema::SchemaType for Kept {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::union([
            ::livestore_schema::value_schema::struct_([
                ("is", ::livestore_schema::value_schema::literal("holds")),
                ("holds", <Digest as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("is", ::livestore_schema::value_schema::literal("teardown")),
                (
                    "step",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                ("words", <Words as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("is", ::livestore_schema::value_schema::literal("agent_live")),
                (
                    "identity",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("is", ::livestore_schema::value_schema::literal("unreadable")),
                ("reason", <Words as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("is", ::livestore_schema::value_schema::literal("session_runs")),
                (
                    "processes",
                    <::std::vec::Vec<
                        LiveProcess,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "unread",
                    <::std::option::Option<
                        Words,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
        ])
    }
}
impl ::livestore_schema::SchemaType for KindNamed {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "identity",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "name",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "stages",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("version", <i64 as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for LabelHeld {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "from",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("name", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for LaunchDeclinedLacks {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "name",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "what",
                <LaunchDeclinedLacksWhat as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for LaunchDeclinedLacksWhat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "repository",
            "kind-version",
            "readiness",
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
impl ::livestore_schema::SchemaType for LiveProcess {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("pid", <i64 as ::livestore_schema::SchemaType>::schema()),
            ("started", <Seconds as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for MessageHeld {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("at", <Seconds as ::livestore_schema::SchemaType>::schema()),
            (
                "by",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "taken_at",
                <::std::option::Option<
                    Seconds,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("words", <Words as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for ModeBegan {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "asked",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "began",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for NeedsSaidNeeds {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["needs_answer", "found_work"])
    }
}
impl ::livestore_schema::SchemaType for ObjectHeld {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "applied",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "counters",
                <::std::collections::BTreeMap<
                    ::std::string::String,
                    i64,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "entered_at",
                <::std::collections::BTreeMap<
                    ::std::string::String,
                    Seconds,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "regions",
                <::std::collections::BTreeMap<
                    ::std::string::String,
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "set_aside",
                <::std::collections::BTreeMap<
                    ::std::string::String,
                    ::std::collections::BTreeMap<
                        ::std::string::String,
                        ::std::string::String,
                    >,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for Over {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["landed", "dropped", "done"])
    }
}
impl ::livestore_schema::SchemaType for OverEnd {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "commit",
                <::std::option::Option<
                    Revision,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("is", <Over as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for PassedOver {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "branch",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("words", <Words as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for PlaceGoneOver {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["landed", "dropped", "done"])
    }
}
impl ::livestore_schema::SchemaType for PlaceId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for PlaceRecord {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "address",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "base",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "base_from",
                <::std::option::Option<
                    PlaceRecordBaseFrom,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("base_revision", <Revision as ::livestore_schema::SchemaType>::schema()),
            (
                "branch",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "checkouts",
                <::std::vec::Vec<
                    CheckoutHeld,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "declared",
                <PlaceRecordDeclared as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "fix_of",
                <::std::option::Option<
                    FixOf,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "hold",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("hold_submission", <bool as ::livestore_schema::SchemaType>::schema()),
            (
                "hold_words",
                <::std::collections::BTreeMap<
                    ::std::string::String,
                    Words,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("intent", <IntentKey as ::livestore_schema::SchemaType>::schema()),
            ("kind", <KindNamed as ::livestore_schema::SchemaType>::schema()),
            ("location", <Digest as ::livestore_schema::SchemaType>::schema()),
            (
                "mark",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("materials", <Digest as ::livestore_schema::SchemaType>::schema()),
            (
                "name",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "recipients",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "recipients_from",
                <::std::option::Option<
                    RecipientsFrom,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("repository", <Repository as ::livestore_schema::SchemaType>::schema()),
            ("stream", <StreamHeld as ::livestore_schema::SchemaType>::schema()),
            (
                "token",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for PlaceRecordBaseFrom {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "merge-queue",
            "origin",
            "no-origin",
            "origin-lacks",
        ])
    }
}
impl ::livestore_schema::SchemaType for PlaceRecordDeclared {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "launch",
            "repository",
            "flume",
            "host",
        ])
    }
}
impl ::livestore_schema::SchemaType for PlaceTidiedOver {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["landed", "dropped", "done"])
    }
}
impl ::livestore_schema::SchemaType for ProfileHeld {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("from", <ProfileHeldFrom as ::livestore_schema::SchemaType>::schema()),
            (
                "profile",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for ProfileHeldFrom {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["stream", "host", "neither"])
    }
}
impl ::livestore_schema::SchemaType for Prompt {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("carried", <bool as ::livestore_schema::SchemaType>::schema()),
            (
                "received_at",
                <::std::option::Option<i64> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "sendings",
                <::std::vec::Vec<Seconds> as ::livestore_schema::SchemaType>::schema(),
            ),
            ("text", <Digest as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Readiness {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "steps",
                <::std::vec::Vec<ReadyStep> as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for ReadyStep {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("passed", <bool as ::livestore_schema::SchemaType>::schema()),
            (
                "step",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("words", <Words as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for ReadyThen {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("is", <ReadyThenIs as ::livestore_schema::SchemaType>::schema()),
            (
                "stage",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for ReadyThenIs {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["launch", "retry"])
    }
}
impl ::livestore_schema::SchemaType for RecipientsFrom {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "agent",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("from", <RecipientsFromFrom as ::livestore_schema::SchemaType>::schema()),
            (
                "source",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for RecipientsFromFrom {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "launch",
            "environment",
            "session",
            "answerer",
            "standing",
            "base-place",
            "role-run",
        ])
    }
}
impl ::livestore_schema::SchemaType for Repository {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for RequestId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for ResumeHeld {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("at", <Seconds as ::livestore_schema::SchemaType>::schema()),
            ("by", <ResumeHeldBy as ::livestore_schema::SchemaType>::schema()),
            ("conversation", <Conversation as ::livestore_schema::SchemaType>::schema()),
            ("identity", <Identity as ::livestore_schema::SchemaType>::schema()),
            (
                "words",
                <::std::option::Option<
                    Words,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for ResumeHeldBy {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "caller",
            "message",
            "answer",
            "delivery",
        ])
    }
}
impl ::livestore_schema::SchemaType for Revision {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for RoomWait {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "carry",
                <::std::option::Option<
                    CarryFrom,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "live",
                <::std::vec::Vec<
                    LiveProcess,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "live_unread",
                <::std::option::Option<
                    Words,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("order", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "words",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for Seconds {
    fn schema() -> ::livestore_schema::ValueSchema {
        <i64 as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for SessionClosed {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("at", <Seconds as ::livestore_schema::SchemaType>::schema()),
            ("by", <SessionClosedBy as ::livestore_schema::SchemaType>::schema()),
            (
                "ended_at",
                <::std::option::Option<
                    Seconds,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "left_in_pane",
                <::std::option::Option<bool> as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for SessionClosedBy {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "time",
            "stopped",
            "agent_ended",
            "account_spent",
            "hibernated",
        ])
    }
}
impl ::livestore_schema::SchemaType for SessionHeld {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "from",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "name",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for SpanId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for StageEnd {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "addressee",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "closed",
                <::std::option::Option<
                    SessionClosed,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "commits",
                <::std::vec::Vec<Revision> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "group",
                <::std::option::Option<
                    Digest,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "head",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "last_words",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "left_in_pane",
                <::std::option::Option<bool> as ::livestore_schema::SchemaType>::schema(),
            ),
            ("made", <Digest as ::livestore_schema::SchemaType>::schema()),
            (
                "needs",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "open_until",
                <::std::option::Option<
                    Seconds,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "report",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "screen",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "unsettled",
                <::std::option::Option<
                    Unsettled,
                > as ::livestore_schema::SchemaType>::schema(),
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
impl ::livestore_schema::SchemaType for StageHeld {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "counts",
                <::std::option::Option<
                    Counted,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "end",
                <::std::option::Option<
                    StageHeldEnd,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "name",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "refused_part",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "refused_setting",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "room",
                <::std::option::Option<
                    StageHeldRoom,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "session",
                <::std::option::Option<
                    ChartSession,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "since",
                <::std::option::Option<i64> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "start",
                <::std::option::Option<
                    StageHeldStart,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("starts", <i64 as ::livestore_schema::SchemaType>::schema()),
            ("state", <HeldStageState as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for StageHeldEnd {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "addressee",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "closed",
                <::std::option::Option<
                    SessionClosed,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "commits",
                <::std::vec::Vec<Revision> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "group",
                <::std::option::Option<
                    Digest,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "head",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "last_words",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "left_in_pane",
                <::std::option::Option<bool> as ::livestore_schema::SchemaType>::schema(),
            ),
            ("made", <Digest as ::livestore_schema::SchemaType>::schema()),
            (
                "needs",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "open_until",
                <::std::option::Option<
                    Seconds,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "report",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "screen",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "unsettled",
                <::std::option::Option<
                    Unsettled,
                > as ::livestore_schema::SchemaType>::schema(),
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
impl ::livestore_schema::SchemaType for StageHeldRoom {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "carry",
                <::std::option::Option<
                    CarryFrom,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "live",
                <::std::vec::Vec<
                    LiveProcess,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "live_unread",
                <::std::option::Option<
                    Words,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("order", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "words",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for StageHeldStart {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "account",
                <::std::option::Option<
                    StageHeldStartAccount,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "answered",
                <::std::option::Option<i64> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "asking_since",
                <::std::option::Option<
                    Seconds,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "begun_at",
                <::std::option::Option<i64> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "conversation",
                <::std::option::Option<
                    Conversation,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "counts",
                <::std::option::Option<
                    Counted,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "dialog",
                <::std::option::Option<
                    Dialog,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "first_quiet",
                <::std::option::Option<i64> as ::livestore_schema::SchemaType>::schema(),
            ),
            ("from", <Digest as ::livestore_schema::SchemaType>::schema()),
            (
                "group",
                <::std::option::Option<
                    Digest,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "handing",
                <::std::option::Option<
                    Seconds,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "hibernated",
                <::std::option::Option<
                    HibernationHeld,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("identity", <Identity as ::livestore_schema::SchemaType>::schema()),
            (
                "label",
                <::std::option::Option<
                    LabelHeld,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("last_head", <Revision as ::livestore_schema::SchemaType>::schema()),
            ("last_head_move", <Seconds as ::livestore_schema::SchemaType>::schema()),
            ("live", <bool as ::livestore_schema::SchemaType>::schema()),
            ("made_from", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "may_name",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "messages",
                <::std::vec::Vec<
                    MessageHeld,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("n", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "opening",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "own",
                <::std::option::Option<
                    Digest,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("past_limit", <bool as ::livestore_schema::SchemaType>::schema()),
            (
                "printed",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "program",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("prompt", <Prompt as ::livestore_schema::SchemaType>::schema()),
            (
                "record",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "resumes",
                <::std::vec::Vec<ResumeHeld> as ::livestore_schema::SchemaType>::schema(),
            ),
            ("secret", <Digest as ::livestore_schema::SchemaType>::schema()),
            (
                "session",
                <::std::option::Option<
                    SessionHeld,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("settings", <Digest as ::livestore_schema::SchemaType>::schema()),
            (
                "span",
                <::std::option::Option<
                    SpanId,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("start_head", <Revision as ::livestore_schema::SchemaType>::schema()),
            ("start_record", <StartRecord as ::livestore_schema::SchemaType>::schema()),
            ("started_at", <Seconds as ::livestore_schema::SchemaType>::schema()),
            (
                "terminal",
                <::std::option::Option<
                    ProfileHeld,
                > as ::livestore_schema::SchemaType>::schema(),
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
impl ::livestore_schema::SchemaType for StageHeldStartAccount {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "from",
                <StageHeldStartAccountFrom as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "name",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("pool", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for StageHeldStartAccountFrom {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "affinity",
            "strategy",
            "conversation",
        ])
    }
}
impl ::livestore_schema::SchemaType for StartHeld {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "account",
                <::std::option::Option<
                    StartHeldAccount,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "answered",
                <::std::option::Option<i64> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "asking_since",
                <::std::option::Option<
                    Seconds,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "begun_at",
                <::std::option::Option<i64> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "conversation",
                <::std::option::Option<
                    Conversation,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "counts",
                <::std::option::Option<
                    Counted,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "dialog",
                <::std::option::Option<
                    Dialog,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "first_quiet",
                <::std::option::Option<i64> as ::livestore_schema::SchemaType>::schema(),
            ),
            ("from", <Digest as ::livestore_schema::SchemaType>::schema()),
            (
                "group",
                <::std::option::Option<
                    Digest,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "handing",
                <::std::option::Option<
                    Seconds,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "hibernated",
                <::std::option::Option<
                    HibernationHeld,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("identity", <Identity as ::livestore_schema::SchemaType>::schema()),
            (
                "label",
                <::std::option::Option<
                    LabelHeld,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("last_head", <Revision as ::livestore_schema::SchemaType>::schema()),
            ("last_head_move", <Seconds as ::livestore_schema::SchemaType>::schema()),
            ("live", <bool as ::livestore_schema::SchemaType>::schema()),
            ("made_from", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "may_name",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "messages",
                <::std::vec::Vec<
                    MessageHeld,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("n", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "opening",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "own",
                <::std::option::Option<
                    Digest,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("past_limit", <bool as ::livestore_schema::SchemaType>::schema()),
            (
                "printed",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "program",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("prompt", <Prompt as ::livestore_schema::SchemaType>::schema()),
            (
                "record",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "resumes",
                <::std::vec::Vec<ResumeHeld> as ::livestore_schema::SchemaType>::schema(),
            ),
            ("secret", <Digest as ::livestore_schema::SchemaType>::schema()),
            (
                "session",
                <::std::option::Option<
                    SessionHeld,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("settings", <Digest as ::livestore_schema::SchemaType>::schema()),
            (
                "span",
                <::std::option::Option<
                    SpanId,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("start_head", <Revision as ::livestore_schema::SchemaType>::schema()),
            ("start_record", <StartRecord as ::livestore_schema::SchemaType>::schema()),
            ("started_at", <Seconds as ::livestore_schema::SchemaType>::schema()),
            (
                "terminal",
                <::std::option::Option<
                    ProfileHeld,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "trusted",
                <::std::option::Option<
                    Seconds,
                > as ::livestore_schema::SchemaType>::schema(),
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
impl ::livestore_schema::SchemaType for StartHeldAccount {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("from", <StartHeldAccountFrom as ::livestore_schema::SchemaType>::schema()),
            (
                "name",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("pool", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for StartHeldAccountFrom {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "affinity",
            "strategy",
            "conversation",
        ])
    }
}
impl ::livestore_schema::SchemaType for StartRecord {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "account",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "env",
                <::std::collections::BTreeMap<
                    ::std::string::String,
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "mode",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "program",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "session",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for StopShortWaited {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "addressee",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("key", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
            (
                "needs",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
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
impl ::livestore_schema::SchemaType for StreamHeld {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "from",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("name", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for TidyEndedBranchesKeptItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "branch",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "commits",
                <::std::vec::Vec<Revision> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "reason",
                <::std::option::Option<
                    Words,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for TidyEndedTerminalsTidiedItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "closed",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "kept",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "profile",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for Time {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for TraceHeld {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "ended",
                <::std::option::Option<
                    Seconds,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("from", <Seconds as ::livestore_schema::SchemaType>::schema()),
            ("span", <SpanId as ::livestore_schema::SchemaType>::schema()),
            (
                "trace",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for Unmoved {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("at", <Seconds as ::livestore_schema::SchemaType>::schema()),
            ("reason", <Words as ::livestore_schema::SchemaType>::schema()),
            (
                "tip",
                <::std::option::Option<
                    Revision,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for Unsettled {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "different",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "missing",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "mode",
                <::std::option::Option<
                    ModeBegan,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("program", <bool as ::livestore_schema::SchemaType>::schema()),
            (
                "session",
                <::std::option::Option<bool> as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for Verdict {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "branch_removed",
                <::std::option::Option<bool> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "commit",
                <::std::option::Option<
                    Revision,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "files",
                <::std::option::Option<
                    Digest,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("is", <VerdictIs as ::livestore_schema::SchemaType>::schema()),
            (
                "place_removed",
                <::std::option::Option<bool> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "reason",
                <::std::option::Option<
                    Words,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "words",
                <::std::option::Option<
                    Words,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for VerdictIs {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "landed",
            "failed",
            "conflict",
            "withdrawn",
            "refused",
        ])
    }
}
impl ::livestore_schema::SchemaType for WaitHeld {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "held",
                <::std::option::Option<bool> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "move",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("on", <WaitHeldOn as ::livestore_schema::SchemaType>::schema()),
            ("since", <Seconds as ::livestore_schema::SchemaType>::schema()),
            ("span", <SpanId as ::livestore_schema::SchemaType>::schema()),
            (
                "stage",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "stalled",
                <::std::option::Option<bool> as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for WaitHeldOn {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "caller",
            "host",
            "merge-queue",
            "person",
        ])
    }
}
impl ::livestore_schema::SchemaType for WaitOpenedOn {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "caller",
            "host",
            "merge-queue",
            "person",
        ])
    }
}
impl ::livestore_schema::SchemaType for Waiting {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("act", <Act as ::livestore_schema::SchemaType>::schema()),
            (
                "closed",
                <::std::option::Option<
                    SessionClosed,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "open_until",
                <::std::option::Option<
                    Seconds,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "since",
                <::std::option::Option<i64> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "stage",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("stalled", <bool as ::livestore_schema::SchemaType>::schema()),
            ("why", <Waits as ::livestore_schema::SchemaType>::schema()),
            (
                "words",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for Waits {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "on_hold",
            "answer",
            "lost",
            "never_begun",
            "dialog",
            "unready",
            "refused",
            "stopped",
            "past_bound",
            "submission",
            "delivered",
            "unsubmitted",
            "forge_refused",
            "decision",
        ])
    }
}
impl ::livestore_schema::SchemaType for Words {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for WorkOverOver {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["landed", "dropped", "done"])
    }
}
