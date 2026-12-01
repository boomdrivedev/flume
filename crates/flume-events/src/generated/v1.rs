// Written by `weir schema gen` from version 1 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///The account a start runs under: its pool, its name and what chose it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct AccountHeld {
    pub from: AccountHeldFrom,
    pub name: ::std::string::String,
    pub pool: ::std::string::String,
}
///`AccountHeldFrom`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum AccountHeldFrom {
    #[serde(rename = "affinity")]
    Affinity,
    #[serde(rename = "strategy")]
    Strategy,
    #[serde(rename = "conversation")]
    Conversation,
}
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
///A stage, or an intent's affinity, moved from one account to another.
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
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
}
///A start's agent was ended.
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    pub effect: EffectKey,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
}
///flume read a start's agent where it lives.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.AgentRead")]
#[serde(deny_unknown_fields)]
pub struct AgentRead {
    pub at: Time,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
}
///A start's agent's own record was read.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.AgentRecorded")]
#[serde(deny_unknown_fields)]
pub struct AgentRecorded {
    pub at: Time,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
}
///A start's agent opened in its terminal.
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
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    pub effect: EffectKey,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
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
///A caller answered a stop-short by its end's key, or a decision by its id: the answer flume took, with who gave it.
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
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub by: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    pub question: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    pub request: RequestId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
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
///A fix flume launched for a base place: its number, its place's name, its place by digest, why, when, and how it ended.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "ended", deny_unknown_fields)]
pub enum BaseFix {
    #[serde(rename = "live")]
    Live {
        ///Why flume launched the fix, as flume's FixCause writes it.
        cause: ::serde_json::Value,
        launched: Seconds,
        name: ::std::string::String,
        number: i64,
        place: Digest,
    },
    #[serde(rename = "landed")]
    Landed {
        ///Why flume launched the fix, as flume's FixCause writes it.
        cause: ::serde_json::Value,
        commit: Revision,
        launched: Seconds,
        name: ::std::string::String,
        number: i64,
        place: Digest,
    },
    #[serde(rename = "dropped")]
    Dropped {
        ///Why flume launched the fix, as flume's FixCause writes it.
        cause: ::serde_json::Value,
        launched: Seconds,
        name: ::std::string::String,
        number: i64,
        place: Digest,
    },
    #[serde(rename = "refused")]
    Refused {
        ///Why flume launched the fix, as flume's FixCause writes it.
        cause: ::serde_json::Value,
        launched: Seconds,
        name: ::std::string::String,
        number: i64,
        place: Digest,
        reason: Words,
    },
}
///A base place's base was submitted to its branch.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.BaseTakenIn")]
#[serde(deny_unknown_fields)]
pub struct BaseTakenIn {
    pub at: Time,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    pub effect: EffectKey,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    pub effect: EffectKey,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
}
///A base place's branch was opened by the merge queue.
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    pub effect: EffectKey,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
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
///A statechart place's stage recorded its sessions, each declaration a material.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ChartSessionsRecorded")]
#[serde(deny_unknown_fields)]
pub struct ChartSessionsRecorded {
    pub at: Time,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
}
///A stage of a statechart kind as its place holds it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ChartStageHeld {
    pub entry: i64,
    pub send_backs: i64,
}
///A statechart place's engine ticked once: its state, its decisions standing, whether it is over and its words.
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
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
    pub folder: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub moved_at: ::std::option::Option<Seconds>,
    pub repository: Digest,
    pub revision: Revision,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub unmoved: ::std::option::Option<Unmoved>,
}
///Each part of the place the event sets to none, or to no item.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Cleared(pub ::std::vec::Vec<ClearedItem>);
impl ::std::ops::Deref for Cleared {
    type Target = ::std::vec::Vec<ClearedItem>;
    fn deref(&self) -> &::std::vec::Vec<ClearedItem> {
        &self.0
    }
}
impl ::std::convert::From<Cleared> for ::std::vec::Vec<ClearedItem> {
    fn from(value: Cleared) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::vec::Vec<ClearedItem>> for Cleared {
    fn from(value: ::std::vec::Vec<ClearedItem>) -> Self {
        Self(value)
    }
}
///`ClearedItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ClearedItem {
    #[serde(rename = "current")]
    Current,
    #[serde(rename = "shown")]
    Shown,
    #[serde(rename = "waiting")]
    Waiting,
    #[serde(rename = "forecast")]
    Forecast,
    #[serde(rename = "trace")]
    Trace,
    #[serde(rename = "chart")]
    Chart,
    #[serde(rename = "failures")]
    Failures,
    #[serde(rename = "holds")]
    Holds,
    #[serde(rename = "unwoken")]
    Unwoken,
    #[serde(rename = "moves")]
    Moves,
    #[serde(rename = "unsettled")]
    Unsettled,
    #[serde(rename = "uncarried")]
    Uncarried,
    #[serde(rename = "terminals")]
    Terminals,
    #[serde(rename = "fixes")]
    Fixes,
    #[serde(rename = "waits")]
    Waits,
    #[serde(rename = "checkouts")]
    Checkouts,
}
///The place's clues were shown.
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    pub effect: EffectKey,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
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
///A hand-over of an end to one recipient: to whom, when and by what.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Delivery {
    pub at: Seconds,
    pub by: DeliveryBy,
    pub recipient: ::std::string::String,
}
///`DeliveryBy`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum DeliveryBy {
    #[serde(rename = "notice")]
    Notice,
    #[serde(rename = "wait")]
    Wait,
    #[serde(rename = "inbox")]
    Inbox,
    #[serde(rename = "session_start")]
    SessionStart,
    #[serde(rename = "message")]
    Message,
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    pub request: RequestId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    pub request: RequestId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
}
///A side effect the machine begins: its act, its key and what it acts on.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "act", deny_unknown_fields)]
pub enum Effect {
    #[serde(rename = "make")]
    Make { key: EffectKey },
    #[serde(rename = "ready")]
    Ready { key: EffectKey },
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
    Close { key: EffectKey, stage: ::std::string::String, start: i64 },
    #[serde(rename = "hand")]
    Hand {
        #[serde(deserialize_with = "::std::option::Option::deserialize")]
        end: ::std::option::Option<::std::string::String>,
        key: EffectKey,
        stage: ::std::string::String,
        start: i64,
    },
    #[serde(rename = "submit")]
    Submit { key: EffectKey, submit: i64 },
    #[serde(rename = "confirm")]
    Confirm { key: EffectKey, submission: ::std::string::String },
    #[serde(rename = "launch-fix")]
    LaunchFix { key: EffectKey, name: ::std::string::String, number: i64 },
    #[serde(rename = "deliver")]
    Deliver {
        end: ::std::string::String,
        key: EffectKey,
        recipient: ::std::string::String,
    },
    #[serde(rename = "notice")]
    Notice {
        end: ::std::string::String,
        key: EffectKey,
        recipient: ::std::string::String,
    },
    #[serde(rename = "wake")]
    Wake { address: ::std::string::String, key: EffectKey },
    #[serde(rename = "show")]
    Show { key: EffectKey },
    #[serde(rename = "open-branch")]
    OpenBranch { branch: ::std::string::String, key: EffectKey },
    #[serde(rename = "close-branch")]
    CloseBranch { branch: ::std::string::String, key: EffectKey },
    #[serde(rename = "take-in")]
    TakeIn { key: EffectKey },
    #[serde(rename = "tidy")]
    Tidy { key: EffectKey },
}
///The machine began a side effect of the place: its act and key and what it acts on, under the place's lease.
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    pub effect: Effect,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
}
///A side effect of the place failed, with its words.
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    pub effect: EffectKey,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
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
///An end of the place was recorded in the host's deliveries for its recipients.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.EndDelivered")]
#[serde(deny_unknown_fields)]
pub struct EndDelivered {
    pub at: Time,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    pub effect: EffectKey,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
}
///An end of a place, by what ended, with what flume read of it, its deliveries of the old form, its notices claimed, and a stop-short's answer and its claim.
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
        deliveries: ::std::vec::Vec<Delivery>,
        end: StageEnd,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        noticing: ::std::vec::Vec<NoticeClaim>,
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
        deliveries: ::std::vec::Vec<Delivery>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        noticing: ::std::vec::Vec<NoticeClaim>,
        read_at: Seconds,
        submit: i64,
        ///The merge queue's outcome, as flume's Verdict writes it.
        verdict: ::serde_json::Value,
    },
    #[serde(rename = "stall")]
    Stall {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        answer: ::std::option::Option<AnswerHeld>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        answerer: ::std::option::Option<::std::string::String>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        answerer_read: ::std::option::Option<bool>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        claim: ::std::option::Option<AnswerClaim>,
        deliveries: ::std::vec::Vec<Delivery>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        lapsed: ::std::option::Option<Words>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        noticing: ::std::vec::Vec<NoticeClaim>,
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
        deliveries: ::std::vec::Vec<Delivery>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        noticing: ::std::vec::Vec<NoticeClaim>,
        ///Why the work is over, as flume's Over writes it.
        over: ::serde_json::Value,
        read_at: Seconds,
    },
}
///A notice of an end was sent to its recipient.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.EndNoticed")]
#[serde(deny_unknown_fields)]
pub struct EndNoticed {
    pub at: Time,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    pub effect: EffectKey,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
}
///An end of the place, by its key: of a stage, of a submission, a stall or the work's end, with what flume read of it.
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    pub end: EndHeld,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub key: ::std::string::String,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    pub request: RequestId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub stage: ::std::option::Option<::std::string::String>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
}
///A base place's fix ended.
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    pub effect: EffectKey,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
}
///The base place flume launched a fix for, by the digest of its place, the fix's number and why.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct FixOf {
    ///Why the fix was launched, as flume's FixCause writes it.
    pub cause: ::serde_json::Value,
    pub number: i64,
    pub place: Digest,
}
///The newest forecast of a base place's branch, and when.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ForecastHeld {
    pub at: Seconds,
    ///The forecast, as flume's Forecast writes it.
    pub forecast: ::serde_json::Value,
}
///flume read a forecast of a base place's branch against its base.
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
}
///An answer handed to the session of an agent kept open.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Handed {
    pub received_at: Seconds,
    pub sent_at: Seconds,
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    pub force: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    pub request: RequestId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub stage: ::std::option::Option<::std::string::String>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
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
///A caller held a stage, the submission or the move the place waits on, or let a hold go.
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
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub bound: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    pub on: ::std::string::String,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    pub put: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    pub request: RequestId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub words: ::std::option::Option<::std::string::String>,
}
///A hold on the move the place waits on lapsed at its bound.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.HoldLapsed")]
#[serde(deny_unknown_fields)]
pub struct HoldLapsed {
    pub at: Time,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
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
///A caller asked flume to launch a place: the request's id, the command that asked, what the launch fixed of the place but its materials, which it names by their digest, its priority, its bound on a stall, its trace, and the role it serves. The place is making, each stage not reached. A second one for a place that one already launched changes nothing.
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
    pub by: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    pub priority: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    pub record: PlaceRecord,
    pub request: RequestId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub role: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    pub stall_after: Seconds,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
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
///A caller asked flume to hand words to a place's agent.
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    pub request: RequestId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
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
///The mode a start asked and the one its agent began in.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ModeBegan {
    pub asked: ::std::string::String,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub began: ::std::option::Option<::std::string::String>,
}
///A stage's agent stopped short, needing an answer or having found work, with its words and the role they are for.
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
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub addressee: ::std::option::Option<::std::string::String>,
    pub at: Time,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    pub needs: StopKind,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    pub request: RequestId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    pub stage: ::std::string::String,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    pub start: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
    pub words: Words,
}
///A notice of an end claimed for a recipient before its send.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct NoticeClaim {
    pub at: Seconds,
    pub recipient: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub sending: ::std::option::Option<bool>,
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    pub effect: EffectKey,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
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
///A branch the place's inbox passed over, with its words.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct PassedOver {
    pub branch: ::std::string::String,
    pub words: Words,
}
///flume read the place's work over, or the place gone from its host.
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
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
///The place's worktree and branch were made.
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    pub effect: EffectKey,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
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
///The place left flume's tables, no end of it pending; its events stay.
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
}
///The place's worktree and branch were removed, the last step of its tidy.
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    pub effect: EffectKey,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
}
///A caller gave a place a priority.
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    pub given: i64,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    pub request: RequestId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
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
///A start's agent received its prompt.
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
}
///Each readiness step's outcome and words.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Readiness {
    pub steps: ::std::vec::Vec<ReadyStep>,
}
///The place's readiness ran, each step with its outcome and words.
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    pub effect: EffectKey,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
}
///A readiness step's outcome and words.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ReadyStep {
    pub passed: bool,
    pub step: ::std::string::String,
    pub words: Words,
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    pub request: RequestId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub stage: ::std::option::Option<::std::string::String>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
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
///A caller asked a retry of a stage, or of the submission where it names none, with its words.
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    pub request: RequestId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub stage: ::std::option::Option<::std::string::String>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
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
///A role's address the place has an end pending for was not woken, and why.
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
}
///A role's address the place has an end pending for was woken.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.RoleWoken")]
#[serde(deny_unknown_fields)]
pub struct RoleWoken {
    pub at: Time,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    pub effect: EffectKey,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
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
///The session a start's agent opened in, and where it came from.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct SessionHeld {
    pub from: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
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
///A stage of a place as it stands, its start and its end with it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct StageHeld {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub counts: ::std::option::Option<Counted>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub end: ::std::option::Option<StageHeldEnd>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub made_from: ::std::option::Option<i64>,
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
///A stage of the place by its index, as the event sets it whole.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct StageSet {
    pub index: i64,
    pub stage: StageHeld,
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
///A start that carried its stage's conversation did not begin.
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
}
///A start's agent began without the settings its start recorded.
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    pub request: RequestId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub stage: ::std::option::Option<::std::string::String>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
}
///Whether a stop-short needs an answer or found work.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum StopKind {
    #[serde(rename = "needs_answer")]
    NeedsAnswer,
    #[serde(rename = "found_work")]
    FoundWork,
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
///flume read the merge queue's outcome of the place's submission.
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
}
///A landing kind's submission as the place holds it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct SubmissionHeld {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub before: ::std::option::Option<::std::string::String>,
    pub due: bool,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub landing_refused: ::std::option::Option<bool>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub passed_over: ::std::vec::Vec<PassedOver>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub request: ::std::option::Option<::std::string::String>,
    pub send_backs: i64,
    pub submits: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submitting: ::std::option::Option<bool>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub unread: ::std::option::Option<::std::string::String>,
    ///The last outcome flume collected, or its refusal at submit, as flume's Verdict writes it, or null.
    pub verdict: ::serde_json::Value,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub waiting: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub waiting_since: ::std::option::Option<i64>,
}
///The merge queue took the place's submission, or refused it.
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
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    pub effect: EffectKey,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    pub request: RequestId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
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
///A start that carried its stage's conversation and did not begin.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct UncarriedStart {
    pub at: Seconds,
    pub stage: ::std::string::String,
    pub start: i64,
    pub words: Words,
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
///A start whose agent began without the settings its start recorded.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct UnsettledStart {
    pub at: Seconds,
    pub different: ::std::vec::Vec<::std::string::String>,
    pub missing: ::std::vec::Vec<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub mode: ::std::option::Option<ModeBegan>,
    pub program: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session: ::std::option::Option<bool>,
    pub stage: ::std::string::String,
    pub start: i64,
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    pub span: SpanId,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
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
///A wait of the place opened, with its span and whom it waits on.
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    pub span: SpanId,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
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
///Words were handed to a start's agent kept open.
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chart: ::std::option::Option<ChartHeld>,
    ///A standing role's checkouts, as they now stand.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkouts: ::std::vec::Vec<CheckoutHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared: ::std::option::Option<Cleared>,
    ///The stage the place most recently started, by its index.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    pub effect: EffectKey,
    ///Each end the event sets, by its key.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ends: ::std::vec::Vec<EndHeld>,
    ///Each end flume asked for that the agent did not take.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub failures: ::std::vec::Vec<Words>,
    ///Every fix flume launched for the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fixes: ::std::vec::Vec<BaseFix>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forecast: ::std::option::Option<ForecastHeld>,
    ///Every hold of the place.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub holds: ::std::vec::Vec<Hold>,
    pub lease: Lease,
    ///Every move of the place between accounts.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub moves: ::std::vec::Vec<AccountMove>,
    ///Where the place stands as a whole, as flume's Phase writes it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<::serde_json::Value>,
    pub place: PlaceId,
    ///The place's priority, higher first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readiness: ::std::option::Option<Readiness>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shown: ::std::option::Option<Words>,
    ///Each stage the event sets, whole, by its index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<StageSet>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission: ::std::option::Option<SubmissionHeld>,
    ///Every terminal a start of the place opened its agent in.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terminals: ::std::vec::Vec<ProfileHeld>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace: ::std::option::Option<TraceHeld>,
    ///Every start that carried a conversation and did not begin.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub uncarried: ::std::vec::Vec<UncarriedStart>,
    ///Every start whose agent began unsettled.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unsettled: ::std::vec::Vec<UnsettledStart>,
    ///Why each role's address was not woken.
    #[serde(default, skip_serializing_if = "::std::collections::BTreeMap::is_empty")]
    pub unwoken: ::std::collections::BTreeMap<::std::string::String, Words>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting: ::std::option::Option<Waiting>,
    ///Every wait of the place open.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<WaitHeld>,
}
impl ::livestore_schema::SchemaType for AccountHeld {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("from", <AccountHeldFrom as ::livestore_schema::SchemaType>::schema()),
            (
                "name",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("pool", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for AccountHeldFrom {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "affinity",
            "strategy",
            "conversation",
        ])
    }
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
                (
                    "cause",
                    <::serde_json::Value as ::livestore_schema::SchemaType>::schema(),
                ),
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
                (
                    "cause",
                    <::serde_json::Value as ::livestore_schema::SchemaType>::schema(),
                ),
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
                (
                    "cause",
                    <::serde_json::Value as ::livestore_schema::SchemaType>::schema(),
                ),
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
                (
                    "cause",
                    <::serde_json::Value as ::livestore_schema::SchemaType>::schema(),
                ),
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
impl ::livestore_schema::SchemaType for Cleared {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::vec::Vec<ClearedItem> as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for ClearedItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "current",
            "shown",
            "waiting",
            "forecast",
            "trace",
            "chart",
            "failures",
            "holds",
            "unwoken",
            "moves",
            "unsettled",
            "uncarried",
            "terminals",
            "fixes",
            "waits",
            "checkouts",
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
impl ::livestore_schema::SchemaType for Delivery {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("at", <Seconds as ::livestore_schema::SchemaType>::schema()),
            ("by", <DeliveryBy as ::livestore_schema::SchemaType>::schema()),
            (
                "recipient",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for DeliveryBy {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "notice",
            "wait",
            "inbox",
            "session_start",
            "message",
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
                ("key", <EffectKey as ::livestore_schema::SchemaType>::schema()),
                (
                    "stage",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                ("start", <i64 as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("hand")),
                (
                    "end",
                    <::std::option::Option<
                        ::std::string::String,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                ("key", <EffectKey as ::livestore_schema::SchemaType>::schema()),
                (
                    "stage",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                ("start", <i64 as ::livestore_schema::SchemaType>::schema()),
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
                ("act", ::livestore_schema::value_schema::literal("deliver")),
                (
                    "end",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                ("key", <EffectKey as ::livestore_schema::SchemaType>::schema()),
                (
                    "recipient",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("notice")),
                (
                    "end",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                ("key", <EffectKey as ::livestore_schema::SchemaType>::schema()),
                (
                    "recipient",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("wake")),
                (
                    "address",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                ("key", <EffectKey as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("show")),
                ("key", <EffectKey as ::livestore_schema::SchemaType>::schema()),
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
                ("act", ::livestore_schema::value_schema::literal("take-in")),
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
                (
                    "deliveries",
                    <::std::vec::Vec<
                        Delivery,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                ("end", <StageEnd as ::livestore_schema::SchemaType>::schema()),
                (
                    "noticing",
                    <::std::vec::Vec<
                        NoticeClaim,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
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
                (
                    "deliveries",
                    <::std::vec::Vec<
                        Delivery,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "noticing",
                    <::std::vec::Vec<
                        NoticeClaim,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                ("read_at", <Seconds as ::livestore_schema::SchemaType>::schema()),
                ("submit", <i64 as ::livestore_schema::SchemaType>::schema()),
                (
                    "verdict",
                    <::serde_json::Value as ::livestore_schema::SchemaType>::schema(),
                ),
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
                    "answerer_read",
                    <::std::option::Option<
                        bool,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "claim",
                    <::std::option::Option<
                        AnswerClaim,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "deliveries",
                    <::std::vec::Vec<
                        Delivery,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "lapsed",
                    <::std::option::Option<
                        Words,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "noticing",
                    <::std::vec::Vec<
                        NoticeClaim,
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
                (
                    "deliveries",
                    <::std::vec::Vec<
                        Delivery,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "noticing",
                    <::std::vec::Vec<
                        NoticeClaim,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "over",
                    <::serde_json::Value as ::livestore_schema::SchemaType>::schema(),
                ),
                ("read_at", <Seconds as ::livestore_schema::SchemaType>::schema()),
            ]),
        ])
    }
}
impl ::livestore_schema::SchemaType for FixOf {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("cause", <::serde_json::Value as ::livestore_schema::SchemaType>::schema()),
            ("number", <i64 as ::livestore_schema::SchemaType>::schema()),
            ("place", <Digest as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for ForecastHeld {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("at", <Seconds as ::livestore_schema::SchemaType>::schema()),
            (
                "forecast",
                <::serde_json::Value as ::livestore_schema::SchemaType>::schema(),
            ),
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
impl ::livestore_schema::SchemaType for NoticeClaim {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("at", <Seconds as ::livestore_schema::SchemaType>::schema()),
            (
                "recipient",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "sending",
                <::std::option::Option<bool> as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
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
                "made_from",
                <::std::option::Option<i64> as ::livestore_schema::SchemaType>::schema(),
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
impl ::livestore_schema::SchemaType for StageSet {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("index", <i64 as ::livestore_schema::SchemaType>::schema()),
            ("stage", <StageHeld as ::livestore_schema::SchemaType>::schema()),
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
impl ::livestore_schema::SchemaType for StopKind {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["needs_answer", "found_work"])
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
impl ::livestore_schema::SchemaType for SubmissionHeld {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "before",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("due", <bool as ::livestore_schema::SchemaType>::schema()),
            (
                "id",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "landing_refused",
                <::std::option::Option<bool> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "passed_over",
                <::std::vec::Vec<PassedOver> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "request",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("send_backs", <i64 as ::livestore_schema::SchemaType>::schema()),
            ("submits", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "submitting",
                <::std::option::Option<bool> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "unread",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "verdict",
                <::serde_json::Value as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "waiting",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "waiting_since",
                <::std::option::Option<i64> as ::livestore_schema::SchemaType>::schema(),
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
impl ::livestore_schema::SchemaType for UncarriedStart {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("at", <Seconds as ::livestore_schema::SchemaType>::schema()),
            (
                "stage",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("start", <i64 as ::livestore_schema::SchemaType>::schema()),
            ("words", <Words as ::livestore_schema::SchemaType>::schema()),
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
impl ::livestore_schema::SchemaType for UnsettledStart {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("at", <Seconds as ::livestore_schema::SchemaType>::schema()),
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
            (
                "stage",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("start", <i64 as ::livestore_schema::SchemaType>::schema()),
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
