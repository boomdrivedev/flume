// Written by `weir schema gen` from version 10 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///A stage or a launch goes on under another account.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.AccountChanged")]
pub struct AccountChanged {
    ///When the account before has room again, or null where that is not known.
    pub account_full_until_at: TimeOrNone,
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///Whether the conversation went with it. Null where there was no conversation.
    pub conversation_carried: BoolOrNone,
    ///The account before.
    pub from_account: Name,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The pool of accounts.
    pub pool: Name,
    ///Why it changed.
    pub reason: AccountWhy,
    ///The stage whose work goes on, or null for a launch's next start.
    pub stage: StageOrNone,
    ///The account from now on.
    pub to_account: Name,
    ///The usage window that passed its threshold, or null.
    pub usage_window: NameOrNone,
}
///How flume chose the account: the program's affinity, the pool's strategy, or the conversation that the start carries. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct AccountSourceOrNone(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for AccountSourceOrNone {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<AccountSourceOrNone>
for ::std::option::Option<::std::string::String> {
    fn from(value: AccountSourceOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>>
for AccountSourceOrNone {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
///Why the account changed: its usage limit was reached, its usage passed the threshold, or it runs as many agents as it may.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum AccountWhy {
    #[serde(rename = "usage_limit_reached")]
    UsageLimitReached,
    #[serde(rename = "usage_threshold_passed")]
    UsageThresholdPassed,
    #[serde(rename = "agent_limit_reached")]
    AgentLimitReached,
}
///The address of a person, a role or another recipient, as flume's settings and deliveries spell it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Address(pub ::std::string::String);
impl ::std::ops::Deref for Address {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Address> for ::std::string::String {
    fn from(value: Address) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Address {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///The address of a person, a role or another recipient, as flume's settings and deliveries spell it. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct AddressOrNone(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for AddressOrNone {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<AddressOrNone>
for ::std::option::Option<::std::string::String> {
    fn from(value: AddressOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>>
for AddressOrNone {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
///The option that the writer would pick, and why.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Advice {
    ///The option, by its `id`.
    pub option: PartId,
    ///The reason, in plain words.
    pub why: QuestionWords,
}
///A run's agent no longer waits in a dialog.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.AgentDialogClosed")]
pub struct AgentDialogClosed {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The run.
    pub run_id: RunId,
}
///A run's agent waits in a dialog of its program. The dialog's words stay on the computer.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.AgentDialogOpened")]
pub struct AgentDialogOpened {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The SHA-256 of the file that holds the dialog's words.
    pub dialog_file: File,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The run.
    pub run_id: RunId,
}
///A run's agent was opened in its terminal.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.AgentOpened")]
pub struct AgentOpened {
    ///When it happened.
    pub at: Time,
    ///The call that opened it.
    pub call_id: CallId,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///Which resume of the run it was: 0 for its first session.
    pub resume_number: Int,
    ///The run.
    pub run_id: RunId,
}
///A run's agent said that it began.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.AgentStarted")]
pub struct AgentStarted {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///Whether the agent's session had an inbox when it began, by which an answer reaches it with nothing typed in its terminal. Where it is false, an answer is typed there, which clears what somebody typed there and did not send. Left out for a command's run, which is no agent, and where an older Flume wrote the event: a reader then takes it as false.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub inbox: ::std::option::Option<bool>,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///Which resume of the run it was: 0 for its first session.
    pub resume_number: Int,
    ///The run.
    pub run_id: RunId,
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
///An amendment that flume keeps with a place whose work has started, whole. A place's amendments are in the store's order, the order in which they came. An amendment that flume refuses is not kept, and has no event.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.AmendmentKept")]
pub struct AmendmentKept {
    ///The amendment that the place keeps, whole.
    pub amendment: UnitAmendment,
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
}
///An agent of a place has an amendment that flume keeps with the place: the run whose agent has it, the amendment by its id, and how the agent came to have it. An amendment has one such event for each run whose agent has it, and none where no agent has it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.AmendmentReceived")]
pub struct AmendmentReceived {
    ///The amendment, by its id.
    pub amendment_id: AmendmentId,
    ///When the agent confirmed the message, or started or resumed with the amendment in its prompt.
    pub at: Time,
    ///How the agent has it: `message`, the agent confirmed the message that carried it, or `prompt`, the agent started or resumed with it in its prompt.
    pub by: AmendmentReceivedBy,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The run whose agent has it.
    pub run_id: RunId,
}
///How the agent has it: `message`, the agent confirmed the message that carried it, or `prompt`, the agent started or resumed with it in its prompt.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum AmendmentReceivedBy {
    #[serde(rename = "message")]
    Message,
    #[serde(rename = "prompt")]
    Prompt,
}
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
///How an answer reached the agent: as a message to the agent that was kept open, or as a retry of its stage.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum AnswerAct {
    #[serde(rename = "message")]
    Message,
    #[serde(rename = "retry")]
    Retry,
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
///How a person answers a part, in lowercase words joined by `_`: `words`, in words, `one`, by one option, `several`, by several, `number`, by a number, or `steps`, by the steps that they did. Their own words are always possible. The list can grow: a reader that does not know the word shows the part's text and takes words, and shows each option that the part has as a line with its detail, to read and not to pick. It hides no part of the question for that, also none that waits on an option of this part, and the answer in own words counts. The writer refuses a word that its list lacks, and names it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct AnswerKind(pub ::std::string::String);
impl ::std::ops::Deref for AnswerKind {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<AnswerKind> for ::std::string::String {
    fn from(value: AnswerKind) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for AnswerKind {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///The agent that stopped short has its answer. `prerequisites` names work that comes first, and the place goes on by itself once all of it is there. At most one of a work's `channel` and `installation` is set, and `soak_time` only beside `installation`: the writer holds it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.AnswerReceived")]
pub struct AnswerReceived {
    ///The answer.
    pub answer_text: Text,
    ///Who answered, or null where the caller gave no name.
    pub answered_by: AddressOrNone,
    ///The answer to a question that was asked as a set, whole, by each part, as the agent gets it. Each secret and each path is taken out of its words. `answer_text` says it in one text beside it. Left out where the question had its text alone, where somebody answered in one text, as from the command line, or where an older Flume wrote the event. No other event says the answer of an agent that stopped short.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub answers: ::std::option::Option<Answers>,
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The start that the stage's deliverable counts from. Or null where a fresh agent carries the answer.
    pub deliverable_baseline: CountedOrNone,
    ///How the answer reached the agent.
    pub delivery_method: AnswerAct,
    ///The key of the end that it answers, or null.
    pub end_key: EndKeyOrNone,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The other work that must come first, one entry for each. The place waits for all of it, with one wait for each. Empty where the answer names no work.
    pub prerequisites: ::std::vec::Vec<Work>,
    ///The question that it answers.
    pub question_id: QuestionId,
    ///The run.
    pub run_id: RunId,
    ///When the answer was sent, or null where that is not known.
    pub sent_at: TimeOrNone,
    ///Where the answer came from, where a person typed it in the agent's own terminal and the agent recorded it. `answered_by` is null then. Left out for every other answer, and where an older Flume wrote the event.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub typed: ::std::option::Option<TypedAnswer>,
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
///The merge queue gave the outcome of a merge of the base's newer commits into a place's branch.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.BaseMergeEnded")]
pub struct BaseMergeEnded {
    ///When it happened.
    pub at: Time,
    ///The base merge's number in its place, from 1.
    pub base_merge_number: Int,
    ///The revision of the base that it was judged onto, or null where the merge queue named none.
    pub base_revision: RevisionOrNone,
    ///The head of the place's branch when the base merge ended. Or null where it could not be read.
    pub branch_head: RevisionOrNone,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The SHA-256 of the file that lists the paths in conflict, or null where there are none.
    pub conflicting_paths_file: FileOrNone,
    ///The submissions that it conflicts with, as the merge queue names them.
    pub conflicting_submissions: ::std::vec::Vec<Entry>,
    ///The commit that landed, or null where nothing landed.
    pub landed_revision: RevisionOrNone,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The merge queue's words, or null.
    pub merge_queue_message: TextOrNone,
    ///What came of it.
    pub outcome: Verdict,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
}
///The merge of the base's newer commits into a place's branch is in the merge queue.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.BaseMergeQueued")]
pub struct BaseMergeQueued {
    ///When it happened.
    pub at: Time,
    ///The base merge's number in its place, from 1.
    pub base_merge_number: Int,
    ///The base's commit that it merges, or null where the merge queue picks it.
    pub base_revision: RevisionOrNone,
    ///The call that asked for it.
    pub call_id: CallId,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The number that the merge queue gave the base merge, or null where it gave none yet.
    pub merge_queue_number: EntryIdOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The number of the one that this one follows, or null for the first.
    pub previous_merge_queue_number: EntryIdOrNone,
    ///The id of the request to the merge queue, or null where it gave none.
    pub queue_request_id: NameOrNone,
}
///The commit of the base that a place counts its own commits from changed.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.BaseRevisionChanged")]
pub struct BaseRevisionChanged {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The base's commit from now on.
    pub revision: Revision,
    ///Where it was read.
    pub source: BaseSource,
}
///Where a base's revision was read: the merge queue, the origin, the clone alone because it has no origin, or the clone because the origin lacks the branch.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum BaseSource {
    #[serde(rename = "merge_queue")]
    MergeQueue,
    #[serde(rename = "origin")]
    Origin,
    #[serde(rename = "no_origin")]
    NoOrigin,
    #[serde(rename = "origin_lacks")]
    OriginLacks,
}
///The profiles that a repository binds for its place, its change, its merge queue and its claims, each null where it binds none.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Binding {
    pub change: NameOrNone,
    pub claims: NameOrNone,
    pub merge_queue: NameOrNone,
    pub place: NameOrNone,
}
///A branch that the merge queue keeps back, the check, and the path in the repository that the check read. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct BlockedBranchOrNone(pub ::std::option::Option<BlockedBranchOrNoneInner>);
impl ::std::ops::Deref for BlockedBranchOrNone {
    type Target = ::std::option::Option<BlockedBranchOrNoneInner>;
    fn deref(&self) -> &::std::option::Option<BlockedBranchOrNoneInner> {
        &self.0
    }
}
impl ::std::convert::From<BlockedBranchOrNone>
for ::std::option::Option<BlockedBranchOrNoneInner> {
    fn from(value: BlockedBranchOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<BlockedBranchOrNoneInner>>
for BlockedBranchOrNone {
    fn from(value: ::std::option::Option<BlockedBranchOrNoneInner>) -> Self {
        Self(value)
    }
}
///A branch that the merge queue keeps back, the check, and the path in the repository that the check read. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BlockedBranchOrNoneInner {
    pub branch: Branch,
    ///The check, as the repository's settings name it, such as `web:test` or `//web:test`.
    pub check: ::std::string::String,
    pub path: Text,
}
///True or false.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Bool(pub bool);
impl ::std::ops::Deref for Bool {
    type Target = bool;
    fn deref(&self) -> &bool {
        &self.0
    }
}
impl ::std::convert::From<Bool> for bool {
    fn from(value: Bool) -> Self {
        value.0
    }
}
impl ::std::convert::From<bool> for Bool {
    fn from(value: bool) -> Self {
        Self(value)
    }
}
///True or false. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct BoolOrNone(pub ::std::option::Option<bool>);
impl ::std::ops::Deref for BoolOrNone {
    type Target = ::std::option::Option<bool>;
    fn deref(&self) -> &::std::option::Option<bool> {
        &self.0
    }
}
impl ::std::convert::From<BoolOrNone> for ::std::option::Option<bool> {
    fn from(value: BoolOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<bool>> for BoolOrNone {
    fn from(value: ::std::option::Option<bool>) -> Self {
        Self(value)
    }
}
///A git branch's name.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Branch(pub ::std::string::String);
impl ::std::ops::Deref for Branch {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Branch> for ::std::string::String {
    fn from(value: Branch) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Branch {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///The branch's head moved while a run was at work. The next one puts a missed one right.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.BranchHeadMoved")]
pub struct BranchHeadMoved {
    ///When it happened.
    pub at: Time,
    ///The branch's head now.
    pub branch_head: Revision,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The run.
    pub run_id: RunId,
}
///A git branch's name. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct BranchOrNone(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for BranchOrNone {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<BranchOrNone>
for ::std::option::Option<::std::string::String> {
    fn from(value: BranchOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>>
for BranchOrNone {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
///A call's id: a UUID version 7, hyphenated and in lower case, which flume makes before the call starts.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct CallId(pub ::std::string::String);
impl ::std::ops::Deref for CallId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<CallId> for ::std::string::String {
    fn from(value: CallId) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for CallId {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///How a call ended: it was done, it failed, its time ran out, or it never started.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum CallOutcome {
    #[serde(rename = "done")]
    Done,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "timed_out")]
    TimedOut,
    #[serde(rename = "not_started")]
    NotStarted,
}
///The type of a call to something outside flume: about a place's worktree, its setup, its agent, its terminal's branch, the merge queue, a checkout, a launch, a role's start, or a commit saved on the repository's remote.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum CallType {
    #[serde(rename = "create_worktree")]
    CreateWorktree,
    #[serde(rename = "run_setup")]
    RunSetup,
    #[serde(rename = "open_agent")]
    OpenAgent,
    #[serde(rename = "close_agent")]
    CloseAgent,
    #[serde(rename = "send_message")]
    SendMessage,
    #[serde(rename = "end_processes")]
    EndProcesses,
    #[serde(rename = "submit")]
    Submit,
    #[serde(rename = "withdraw")]
    Withdraw,
    #[serde(rename = "merge_base_branch")]
    MergeBaseBranch,
    #[serde(rename = "open_branch")]
    OpenBranch,
    #[serde(rename = "close_branch")]
    CloseBranch,
    #[serde(rename = "move_checkout")]
    MoveCheckout,
    #[serde(rename = "launch_place")]
    LaunchPlace,
    #[serde(rename = "wake_role")]
    WakeRole,
    #[serde(rename = "remove_worktree")]
    RemoveWorktree,
    #[serde(rename = "save_work")]
    SaveWork,
    #[serde(rename = "remove_saved_work")]
    RemoveSavedWork,
}
///Why a conversation goes on in another start: its account reached its usage limit, its agent was lost, or it hibernated.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum CarryCause {
    #[serde(rename = "usage_limit_reached")]
    UsageLimitReached,
    #[serde(rename = "lost")]
    Lost,
    #[serde(rename = "hibernated")]
    Hibernated,
}
///What a stage's next start carries of an earlier run: the run and its resume, why the conversation moves on, whether it is carried, the words that say why not or null, and what resumed it or null. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct CarryOrNone(pub ::std::option::Option<CarryOrNoneInner>);
impl ::std::ops::Deref for CarryOrNone {
    type Target = ::std::option::Option<CarryOrNoneInner>;
    fn deref(&self) -> &::std::option::Option<CarryOrNoneInner> {
        &self.0
    }
}
impl ::std::convert::From<CarryOrNone> for ::std::option::Option<CarryOrNoneInner> {
    fn from(value: CarryOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<CarryOrNoneInner>> for CarryOrNone {
    fn from(value: ::std::option::Option<CarryOrNoneInner>) -> Self {
        Self(value)
    }
}
///What a stage's next start carries of an earlier run: the run and its resume, why the conversation moves on, whether it is carried, the words that say why not or null, and what resumed it or null. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CarryOrNoneInner {
    pub carry_failure_reason: TextOrNone,
    pub conversation_carried: Bool,
    pub reason: CarryCause,
    pub resume_number: Int,
    pub resumed_by: ResumedByOrNone,
    pub run_id: RunId,
}
///The id of what caused an event.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct CauseId(pub ::std::string::String);
impl ::std::ops::Deref for CauseId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<CauseId> for ::std::string::String {
    fn from(value: CauseId) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for CauseId {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A standing role's place got a checkout of one of its repositories.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.CheckoutAdded")]
pub struct CheckoutAdded {
    ///When it happened.
    pub at: Time,
    ///The branch that the checkout follows.
    pub base_branch: Branch,
    ///The profiles that the repository binds.
    pub binding: Binding,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The checkout's number in its place, counted from 0.
    pub checkout_number: Int,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The repository, or null where its clone has no forge origin.
    pub repository: RepositoryOrNone,
    ///The commit that it stands at.
    pub revision: Revision,
    ///Where that commit was read.
    pub source: BaseSource,
}
///A checkout could not move to its branch's newer commit. Nothing is decided from it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.CheckoutMoveFailed")]
pub struct CheckoutMoveFailed {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The checkout's number in its place, counted from 0.
    pub checkout_number: Int,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The words that say why.
    pub reason: Text,
    ///The commit that it was to move to, or null where it could not be read.
    pub target_revision: RevisionOrNone,
}
///A checkout moved to its branch's newer commit.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.CheckoutMoved")]
pub struct CheckoutMoved {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The checkout's number in its place, counted from 0.
    pub checkout_number: Int,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The commit that it stands at now.
    pub revision: Revision,
    ///Where that commit was read.
    pub source: BaseSource,
}
///Why an agent's session was closed: its time ran out, a caller stopped it, the agent ended, its account reached its limit, or it hibernated.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ClosedBy {
    #[serde(rename = "time_ran_out")]
    TimeRanOut,
    #[serde(rename = "stopped")]
    Stopped,
    #[serde(rename = "agent_ended")]
    AgentEnded,
    #[serde(rename = "account_limit_reached")]
    AccountLimitReached,
    #[serde(rename = "hibernated")]
    Hibernated,
}
///A live control's id, as version 1's `LiveControlAsked` gives it. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct ControlIdOrNone(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for ControlIdOrNone {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<ControlIdOrNone>
for ::std::option::Option<::std::string::String> {
    fn from(value: ControlIdOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>>
for ControlIdOrNone {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
///A conversation could not be carried into another start.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.ConversationCarryFailed")]
pub struct ConversationCarryFailed {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The words that say why.
    pub reason: Text,
    ///The run.
    pub run_id: RunId,
}
///The earlier run whose conversation a start goes on from: its number, why it goes on, whether it is carried, and the words that say why not, or null. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct ConversationOrNone(pub ::std::option::Option<ConversationOrNoneInner>);
impl ::std::ops::Deref for ConversationOrNone {
    type Target = ::std::option::Option<ConversationOrNoneInner>;
    fn deref(&self) -> &::std::option::Option<ConversationOrNoneInner> {
        &self.0
    }
}
impl ::std::convert::From<ConversationOrNone>
for ::std::option::Option<ConversationOrNoneInner> {
    fn from(value: ConversationOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<ConversationOrNoneInner>>
for ConversationOrNone {
    fn from(value: ::std::option::Option<ConversationOrNoneInner>) -> Self {
        Self(value)
    }
}
///The earlier run whose conversation a start goes on from: its number, why it goes on, whether it is carried, and the words that say why not, or null. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConversationOrNoneInner {
    pub carry_failure_reason: TextOrNone,
    pub conversation_carried: Bool,
    pub reason: CarryCause,
    pub run_number: Count,
}
///A whole number from 1.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Count(pub i64);
impl ::std::ops::Deref for Count {
    type Target = i64;
    fn deref(&self) -> &i64 {
        &self.0
    }
}
impl ::std::convert::From<Count> for i64 {
    fn from(value: Count) -> Self {
        value.0
    }
}
impl ::std::convert::From<i64> for Count {
    fn from(value: i64) -> Self {
        Self(value)
    }
}
///The start that a stage's deliverable counts from: its run's number, its time, the branch's head then, or null where it could not be read or the place has no branch, the number of things recorded as made then, the entry of Boom's log then or null, and why that log could not be read then or null. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct CountedOrNone(pub ::std::option::Option<CountedOrNoneInner>);
impl ::std::ops::Deref for CountedOrNone {
    type Target = ::std::option::Option<CountedOrNoneInner>;
    fn deref(&self) -> &::std::option::Option<CountedOrNoneInner> {
        &self.0
    }
}
impl ::std::convert::From<CountedOrNone> for ::std::option::Option<CountedOrNoneInner> {
    fn from(value: CountedOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<CountedOrNoneInner>> for CountedOrNone {
    fn from(value: ::std::option::Option<CountedOrNoneInner>) -> Self {
        Self(value)
    }
}
///The start that a stage's deliverable counts from: its run's number, its time, the branch's head then, or null where it could not be read or the place has no branch, the number of things recorded as made then, the entry of Boom's log then or null, and why that log could not be read then or null. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CountedOrNoneInner {
    pub boom_entry: IntOrNone,
    pub boom_entry_unread_reason: TextOrNone,
    pub branch_head: RevisionOrNone,
    pub recorded_item_count: Int,
    pub run_number: Count,
    pub started_at: Time,
}
///A statechart's counter: its name and its value.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Counter {
    pub name: Name,
    pub value: Int,
}
///A decision that a place's statechart asked was answered. `prerequisites` names work that comes first, and the place goes on by itself once all of it is there. At most one of a work's `channel` and `installation` is set, and `soak_time` only beside `installation`: the writer holds it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.DecisionAnswered")]
pub struct DecisionAnswered {
    ///The answer that was chosen.
    pub answer: Name,
    ///The answer's id, which makes a repeat do nothing.
    pub answer_id: TransitionId,
    ///Who answered, or null where the caller gave no name.
    pub answered_by: AddressOrNone,
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The other work that must come first, one entry for each. The place waits for all of it, with one wait for each. Empty where the answer names no work.
    pub prerequisites: ::std::vec::Vec<Work>,
    ///The region that asked.
    pub region: Stage,
}
///What declared the place's kind: the launch, the repository, flume or the host.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum DeclaredBy {
    #[serde(rename = "launch")]
    Launch,
    #[serde(rename = "repository")]
    Repository,
    #[serde(rename = "flume")]
    Flume,
    #[serde(rename = "host")]
    Host,
}
///The close of an elaboration was requested of a computer that a launch of it was offered to, once Rollway's store holds an `ElaborationEnded`: for the launch that this names, and for each other launch of the elaboration that was offered and has not ended. A second request for the same launch is the same request, and the first counts. The computer that holds the launch's place writes its own `FinishRequested`. A computer that has not launched it yet launches nothing. An elaboration that is opened again has a new launch, so a late request never ends its new place.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.ElaborationCloseRequested")]
pub struct ElaborationCloseRequested {
    ///When it was requested.
    pub at: Time,
    ///The newest entry of Boom's log when the elaboration closed, or 0, as Rollway's `ElaborationEnded` holds it. A note opens the elaboration again only where the entry that sent it is a higher number, never by a time.
    pub boom_entry: i64,
    ///A launch of the elaboration.
    pub launch_id: LaunchId,
    ///The member who closed it, by their id, or null where its intents or its kind did.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub requested_by: ::std::option::Option<::std::string::String>,
    ///Whether the stages of its kind that come after the talk run. False where the intent that closed it was canceled or rejected, and else true.
    pub runs_later_stages: Bool,
}
///The key of the end that an answer names, as the end's delivery holds it. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct EndKeyOrNone(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for EndKeyOrNone {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<EndKeyOrNone>
for ::std::option::Option<::std::string::String> {
    fn from(value: EndKeyOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>>
for EndKeyOrNone {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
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
///A submission in the merge queue: its number, and its branch or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Entry {
    pub branch: BranchOrNone,
    pub id: EntryId,
}
///The number that the merge queue gave a submission or a base merge.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct EntryId(pub ::std::string::String);
impl ::std::ops::Deref for EntryId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<EntryId> for ::std::string::String {
    fn from(value: EntryId) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for EntryId {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///The merge queue's id of an entry. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct EntryIdOrNone(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for EntryIdOrNone {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<EntryIdOrNone>
for ::std::option::Option<::std::string::String> {
    fn from(value: EntryIdOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>>
for EntryIdOrNone {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
///A call to something outside flume finished, and how.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.ExternalCallFinished")]
pub struct ExternalCallFinished {
    ///When it happened.
    pub at: Time,
    ///The call, by its id.
    pub call_id: CallId,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///What the outside said, or null where it said nothing to keep. Its `full_text_file` is the whole of those words alone.
    pub external_message: TextOrNone,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///How it ended.
    pub outcome: CallOutcome,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The SHA-256 of a file of flume's own with what the call gave, or null.
    pub result_file: FileOrNone,
}
///A call to something outside flume started. It is written before the call, for every call, so a restart finds the call and looks whether it was done.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.ExternalCallStarted")]
pub struct ExternalCallStarted {
    ///When it happened.
    pub at: Time,
    ///The call, by its id.
    pub call_id: CallId,
    ///What the call does.
    pub call_type: CallType,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The SHA-256 of the file with what the call was given, kept on the computer, so that a restart can carry it on. Or null.
    pub input_file: FileOrNone,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///How many seconds the call may take.
    pub limit_seconds: Int,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The run it is for, or null where it is for none.
    pub run_id: RunIdOrNone,
    ///The stage it is for, or null for a call of the whole place.
    pub stage: StageOrNone,
}
///The SHA-256 of a file that stays on the computer, as 64 hexadecimal digits.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct File(pub ::std::string::String);
impl ::std::ops::Deref for File {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<File> for ::std::string::String {
    fn from(value: File) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for File {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///The SHA-256 of a file that stays on the computer, as 64 hexadecimal digits. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct FileOrNone(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for FileOrNone {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<FileOrNone> for ::std::option::Option<::std::string::String> {
    fn from(value: FileOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>> for FileOrNone {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
///A caller said that a conversation is done, so the place goes on.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.FinishRequested")]
pub struct FinishRequested {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///What the close of an elaboration says, or null for a finish that is no close. So flume decides by its own event, also on a drive with no cloud, where the command that closes an elaboration gives both facts.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub close: ::std::option::Option<FinishRequestedClose>,
    ///Whether the caller forced it, though the agent was at work.
    pub forced: Bool,
    ///What the caller tells the next stage, or null.
    pub instructions: TextOrNone,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///Who asked for it, or null where the caller gave no name.
    pub requested_by: AddressOrNone,
    ///The conversation's run, or null for a place that has no run yet, as where it still waits for room.
    pub run_id: RunIdOrNone,
}
///What the close of an elaboration says, or null for a finish that is no close. So flume decides by its own event, also on a drive with no cloud, where the command that closes an elaboration gives both facts.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FinishRequestedClose {
    ///The newest entry of Boom's log when the elaboration closed, or 0, as Rollway's `ElaborationEnded` holds it. A note opens the elaboration again only where the entry that sent it is a higher number, never by a time.
    pub boom_entry: i64,
    ///Whether the stages of its kind that come after the talk run. False where the intent that closed it was canceled or rejected, and else true.
    pub runs_later_stages: Bool,
}
///Why a fix is needed: the kind of cause, and the head, the revision it was judged onto and the number that the merge queue gave the submission, each null where the cause has none.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FixCause {
    pub base_revision: RevisionOrNone,
    pub branch_head: RevisionOrNone,
    pub kind: FixCauseKind,
    pub merge_queue_number: EntryIdOrNone,
}
///What went wrong: a forecast conflict, a submission that failed or conflicted, or a base merge that conflicted or failed.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum FixCauseKind {
    #[serde(rename = "forecast")]
    Forecast,
    #[serde(rename = "submission_failed")]
    SubmissionFailed,
    #[serde(rename = "submission_conflicted")]
    SubmissionConflicted,
    #[serde(rename = "base_merge_conflicted")]
    BaseMergeConflicted,
    #[serde(rename = "base_merge_failed")]
    BaseMergeFailed,
}
///A base place's fix ended.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.FixEnded")]
pub struct FixEnded {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The fix's number in its base place, from 1.
    pub fix_number: Int,
    ///The commit that landed, or null where nothing landed.
    pub landed_revision: RevisionOrNone,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///How it ended.
    pub outcome: FixOutcome,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///Why, or null.
    pub reason: TextOrNone,
}
///A base place launched a fix.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.FixLaunched")]
pub struct FixLaunched {
    ///When it happened.
    pub at: Time,
    ///The base's commit that the fix is for, or null.
    pub base_revision: RevisionOrNone,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///Why the fix is needed.
    pub fix_cause: FixCause,
    ///The fix's number in its base place, from 1.
    pub fix_number: Int,
    ///The fix's place, by its id.
    pub fix_place_id: PlaceId,
    ///The name of the fix's place.
    pub fix_place_name: Name,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
}
///How a fix ended: it landed, it was dropped, or its launch was refused.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum FixOutcome {
    #[serde(rename = "landed")]
    Landed,
    #[serde(rename = "dropped")]
    Dropped,
    #[serde(rename = "refused")]
    Refused,
}
///The base place that a fix is for, the fix's number there, and its cause. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct FixRefOrNone(pub ::std::option::Option<FixRefOrNoneInner>);
impl ::std::ops::Deref for FixRefOrNone {
    type Target = ::std::option::Option<FixRefOrNoneInner>;
    fn deref(&self) -> &::std::option::Option<FixRefOrNoneInner> {
        &self.0
    }
}
impl ::std::convert::From<FixRefOrNone> for ::std::option::Option<FixRefOrNoneInner> {
    fn from(value: FixRefOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<FixRefOrNoneInner>> for FixRefOrNone {
    fn from(value: ::std::option::Option<FixRefOrNoneInner>) -> Self {
        Self(value)
    }
}
///The base place that a fix is for, the fix's number there, and its cause. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FixRefOrNoneInner {
    pub cause: FixCause,
    pub fix_number: Int,
    pub place_id: PlaceId,
}
///Whether a branch would merge: clear, or in conflict.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum Forecast {
    #[serde(rename = "clear")]
    Clear,
    #[serde(rename = "conflict")]
    Conflict,
}
///Why a conversation hibernated: it was idle, a caller asked, its kept-open time ran out, or it waits for a person's review of claims.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum HibernatedBy {
    #[serde(rename = "idle")]
    Idle,
    #[serde(rename = "caller")]
    Caller,
    #[serde(rename = "kept_open")]
    KeptOpen,
    #[serde(rename = "claims_review")]
    ClaimsReview,
}
///Why a conversation hibernated: it was idle, a caller asked, its kept-open time ran out, or it waits for a person's review of claims. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct HibernatedByOrNone(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for HibernatedByOrNone {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<HibernatedByOrNone>
for ::std::option::Option<::std::string::String> {
    fn from(value: HibernatedByOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>>
for HibernatedByOrNone {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
///A whole number from 0.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Int(pub i64);
impl ::std::ops::Deref for Int {
    type Target = i64;
    fn deref(&self) -> &i64 {
        &self.0
    }
}
impl ::std::convert::From<Int> for i64 {
    fn from(value: Int) -> Self {
        value.0
    }
}
impl ::std::convert::From<i64> for Int {
    fn from(value: i64) -> Self {
        Self(value)
    }
}
///A whole number from 0. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct IntOrNone(pub ::std::option::Option<i64>);
impl ::std::ops::Deref for IntOrNone {
    type Target = ::std::option::Option<i64>;
    fn deref(&self) -> &::std::option::Option<i64> {
        &self.0
    }
}
impl ::std::convert::From<IntOrNone> for ::std::option::Option<i64> {
    fn from(value: IntOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<i64>> for IntOrNone {
    fn from(value: ::std::option::Option<i64>) -> Self {
        Self(value)
    }
}
///The intent that a place serves: its name, and its digest. The SHA-256 of its document, or null where the launch gave a name alone. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct IntentOrNone(pub ::std::option::Option<IntentOrNoneInner>);
impl ::std::ops::Deref for IntentOrNone {
    type Target = ::std::option::Option<IntentOrNoneInner>;
    fn deref(&self) -> &::std::option::Option<IntentOrNoneInner> {
        &self.0
    }
}
impl ::std::convert::From<IntentOrNone> for ::std::option::Option<IntentOrNoneInner> {
    fn from(value: IntentOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<IntentOrNoneInner>> for IntentOrNone {
    fn from(value: ::std::option::Option<IntentOrNoneInner>) -> Self {
        Self(value)
    }
}
///The intent that a place serves: its name, and its digest. The SHA-256 of its document, or null where the launch gave a name alone. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct IntentOrNoneInner {
    pub digest: FileOrNone,
    pub name: Name,
}
///A kind's identity as its source spells it, `<source>/<name>@<version>`, or a kind as a setting names it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Kind(pub ::std::string::String);
impl ::std::ops::Deref for Kind {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Kind> for ::std::string::String {
    fn from(value: Kind) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Kind {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A kind's identity as its source spells it, `<source>/<name>@<version>`, or a kind as a setting names it. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct KindOrNone(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for KindOrNone {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<KindOrNone> for ::std::option::Option<::std::string::String> {
    fn from(value: KindOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>> for KindOrNone {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
///Where a kind was read: its identity, its source, the revision it was read at or null, and its hash or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct KindSource {
    pub hash: FileOrNone,
    pub identity: Kind,
    pub revision: RevisionOrNone,
    pub source: Name,
}
///Which setting gave a label: the host's for the repository and the kind, the host's for the kind, the host's for the repository, or the kind's own. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct LabelSourceOrNone(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for LabelSourceOrNone {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<LabelSourceOrNone>
for ::std::option::Option<::std::string::String> {
    fn from(value: LabelSourceOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>>
for LabelSourceOrNone {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
///What goes through the merge queue: the place's submission, or the merge of its base into its branch.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum LandingOf {
    #[serde(rename = "submission")]
    Submission,
    #[serde(rename = "base_merge")]
    BaseMerge,
}
///The merge queue refuses to land the work until a person acts.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.LandingRefused")]
pub struct LandingRefused {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The words that say why.
    pub reason: Text,
    ///What it refuses.
    pub refused_operation: LandingOf,
}
///A host declined a launch's offer at a lease's number: the launch, the lease's number, the host, why, flume's words, and when. It names no place. A host declines a lease once for each thing in the way, and never twice for the same one, also where two of them come and go in turn.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.LaunchDeclined")]
pub struct LaunchDeclined {
    ///When the host declined it.
    pub at: Time,
    ///The host that declined, as its `host.toml` names it.
    pub host: ::std::string::String,
    ///The launch, by its id.
    pub launch_id: LaunchId,
    ///The number of the lease whose offer the host declined.
    pub lease_number: LeaseNumber,
    ///The first thing in the way that the host found. `repository`: The host has no clone of the repository that a launch can use. `kind`: The host can't run the kind, or the offer can't be run as it is: its input, its name or a hold that it asks for. `stream`: The host has no stream that the place can run in. `blocked`: The repository and the kind are here, and something else stops the start: a branch or a change of the same name, a commit that can't be fetched, or settings that can't be read. `room`: A start would wait now: for room on the host or in the account, or on a paused stream.
    pub reason: LaunchDeclinedReason,
    ///flume's words for it. They begin with what stands in the way.
    pub words: ::std::string::String,
}
///The first thing in the way that the host found. `repository`: The host has no clone of the repository that a launch can use. `kind`: The host can't run the kind, or the offer can't be run as it is: its input, its name or a hold that it asks for. `stream`: The host has no stream that the place can run in. `blocked`: The repository and the kind are here, and something else stops the start: a branch or a change of the same name, a commit that can't be fetched, or settings that can't be read. `room`: A start would wait now: for room on the host or in the account, or on a paused stream.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum LaunchDeclinedReason {
    #[serde(rename = "repository")]
    Repository,
    #[serde(rename = "kind")]
    Kind,
    #[serde(rename = "stream")]
    Stream,
    #[serde(rename = "blocked")]
    Blocked,
    #[serde(rename = "room")]
    Room,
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
///A launch's id, as planning gives it. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct LaunchIdOrNone(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for LaunchIdOrNone {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<LaunchIdOrNone>
for ::std::option::Option<::std::string::String> {
    fn from(value: LaunchIdOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>>
for LaunchIdOrNone {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
///A launch as the drive's broker gives it: its id, the lease's number and its expiry, the repository, the kind's identity, the place's name, the brief, the base, the stream, the priority, the intent, the parameters for the kind's command stages, `saved`, the saved commit that it goes on from, `planned_work`, the unit or the bolt of the drive's plan that it runs, `elaboration`, the elaboration that it runs, and `host`, the one computer that may take it. A host saves the commits of a launch's place on the repository's remote, at `refs/sluice/work/<launch_id>/<lease_number>`. `saved` names the launch and the lease of that ref, its head, and the stage that was running. The launch can be an earlier one of the same unit. The new place starts at that stage. A host whose own branch has the head in its history goes on from its branch. A host that has another branch moves it aside and fetches the commit. Any other host fetches the commit. Where `saved` is null, the place starts at its first stage: a host that keeps a branch goes on from that branch, and any other host starts from the base. An offer that no host has taken can be written again at its number with a commit that was saved since, and the newest offer of a number stands.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.LaunchOffered")]
pub struct LaunchOffered {
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub base: ::std::option::Option<::std::string::String>,
    pub brief: ::std::string::String,
    ///The elaboration that the launch runs, by its id in Rollway's store, or null for work that no elaboration started. Each rule that the launch's agent proposes carries it.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub elaboration: ::std::option::Option<::std::string::String>,
    pub expires_at: Time,
    ///The one computer that may take the launch, by its id, or null where any computer that can may take it. Only the launch of an elaboration names one. An elaboration that has a computer is offered to that one alone, and never with null. One that a member goes on with elsewhere is offered to the computer that they picked. Another computer neither takes nor declines such an offer.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub host: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub intent: ::std::option::Option<::std::string::String>,
    pub kind: ::std::string::String,
    ///The launch, by its id.
    pub launch_id: LaunchId,
    ///The number of the lease that the offer gives.
    pub lease_number: LeaseNumber,
    pub name: ::std::string::String,
    ///The launch's parameters as text, which flume keeps byte for byte and hands to each of the kind's command stages that asks for them, and never reads or puts in a prompt; or null for a launch that gives none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub parameters: ::std::option::Option<::std::string::String>,
    ///The unit or the bolt of the drive's plan that the launch runs, by its type and the id that Rollway gives it, or null for a launch that no plan started. By it a host knows a branch that it kept of the same unit from another unit's.
    pub planned_work: PlannedWorkOrNone,
    pub priority: i64,
    pub repository: ::std::string::String,
    ///The saved commit that the launch goes on from, or null where the offer names none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub saved: ::std::option::Option<LaunchOfferedSaved>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub stream: ::std::option::Option<::std::string::String>,
}
///The saved commit that the launch goes on from, or null where the offer names none.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct LaunchOfferedSaved {
    ///The saved commit, which the ref of the launch and the lease holds.
    pub head: Revision,
    ///The launch whose place's work was saved: this one, or an earlier one of the same unit.
    pub launch_id: LaunchId,
    ///The number of the lease that the work was saved under.
    pub lease_number: LeaseNumber,
    ///The stage that was running when the commit was saved, by its name in the place.
    pub stage: ::std::string::String,
}
///The number of a launch's lease, from 1.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct LeaseNumber(pub i64);
impl ::std::ops::Deref for LeaseNumber {
    type Target = i64;
    fn deref(&self) -> &i64 {
        &self.0
    }
}
impl ::std::convert::From<LeaseNumber> for i64 {
    fn from(value: LeaseNumber) -> Self {
        value.0
    }
}
impl ::std::convert::From<i64> for LeaseNumber {
    fn from(value: i64) -> Self {
        Self(value)
    }
}
///The number of a launch's lease, from 1. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct LeaseNumberOrNone(pub ::std::option::Option<i64>);
impl ::std::ops::Deref for LeaseNumberOrNone {
    type Target = ::std::option::Option<i64>;
    fn deref(&self) -> &::std::option::Option<i64> {
        &self.0
    }
}
impl ::std::convert::From<LeaseNumberOrNone> for ::std::option::Option<i64> {
    fn from(value: LeaseNumberOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<i64>> for LeaseNumberOrNone {
    fn from(value: ::std::option::Option<i64>) -> Self {
        Self(value)
    }
}
///flume's answer to a member's message, by the message's id: done or not, why not, the host, and when. The first answer to a message counts. Until then the signals of the message count as new, and also where `done` is false, as where the place ended before.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.MemberMessageAnswered")]
pub struct MemberMessageAnswered {
    ///When flume answered.
    pub at: Time,
    ///Whether flume keeps the message for the agent.
    pub done: bool,
    ///The host's own id for the store's drive, as the attachment of the account that holds the drive names it, or null where no attachment holds the drive.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub host: ::std::option::Option<::std::string::String>,
    pub message_id: MessageId,
    ///Why flume does not keep it, or null.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub words: ::std::option::Option<::std::string::String>,
}
///A member's words to the agent of an open elaboration, such as by "Go on". The store's own method writes it in the member's name. It is signed, since an agent works from it, and flume checks the signature against its copy of the account's keys. A sleeping agent wakes in its session, and a working one gets the words at the end of its turn. It answers no question. While the computer is away, the message waits for it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.MemberMessageSent")]
pub struct MemberMessageSent {
    ///When it was sent.
    pub at: Time,
    ///The member's id.
    pub by: ::std::string::String,
    pub envelope: MemberMessageSentEnvelope,
    ///The launch that runs the elaboration.
    pub launch_id: LaunchId,
    pub message_id: MessageId,
    pub said: Said,
    ///What the member adds, or empty. One of `said` and `words` is not empty: the writer holds that, since the form can't.
    pub words: ::std::string::String,
}
///The message as the member signed it, in the form of `v9.MoveSigned.envelope`: DSSE's JSON envelope of the statement, with one signature. Its statement has the predicate type `https://boomdrive.dev/claim/message/v1`, and its predicate holds `body` alone: `drive`, `launch` and `message`. Its one subject is the message: `name` is the message's id, and `digest.sha256` the SHA-256, in 64 lowercase hexadecimal digits, of the RFC 8785 JSON, in UTF-8, of `{ "said", "words" }`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct MemberMessageSentEnvelope {
    ///The statement's bytes, RFC 8785's canonical JSON in UTF-8, in standard base64.
    pub payload: ::std::string::String,
    ///The payload type of an in-toto statement.
    #[serde(rename = "payloadType")]
    pub payload_type: MemberMessageSentEnvelopePayloadType,
    ///The one signature of the statement.
    pub signatures: ::std::vec::Vec<MemberMessageSentEnvelopeSignaturesItem>,
}
///The payload type of an in-toto statement.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum MemberMessageSentEnvelopePayloadType {
    #[serde(rename = "application/vnd.in-toto+json")]
    ApplicationVndInTotoJson,
}
///`MemberMessageSentEnvelopeSignaturesItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct MemberMessageSentEnvelopeSignaturesItem {
    ///The signing key's fingerprint, as ssh-keygen -l prints it.
    pub keyid: ::std::string::String,
    ///The SSHSIG blob of the signature, in timber-claim over DSSE's encoding of the statement, in standard base64.
    pub sig: ::std::string::String,
}
///Whether a place's branch would merge into its base changed.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.MergeForecastChanged")]
pub struct MergeForecastChanged {
    ///When it happened.
    pub at: Time,
    ///The base's commit that it was judged onto.
    pub base_revision: Revision,
    ///The branch's head that was judged.
    pub branch_head: Revision,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The SHA-256 of the file that lists the paths in conflict, or null where there are none.
    pub conflicting_paths_file: FileOrNone,
    ///The submissions that it conflicts with, as the merge queue names them.
    pub conflicting_submissions: ::std::vec::Vec<Entry>,
    ///Whether it would merge.
    pub forecast: Forecast,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The merge queue's words, or null.
    pub merge_queue_message: TextOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
}
///What stops a base place's merge in the merge queue: the cause of the fix that it needs, the queue's branch, the revision it was judged onto or null, and the file of the paths in conflict or null. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct MergeProblemOrNone(pub ::std::option::Option<MergeProblemOrNoneInner>);
impl ::std::ops::Deref for MergeProblemOrNone {
    type Target = ::std::option::Option<MergeProblemOrNoneInner>;
    fn deref(&self) -> &::std::option::Option<MergeProblemOrNoneInner> {
        &self.0
    }
}
impl ::std::convert::From<MergeProblemOrNone>
for ::std::option::Option<MergeProblemOrNoneInner> {
    fn from(value: MergeProblemOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<MergeProblemOrNoneInner>>
for MergeProblemOrNone {
    fn from(value: ::std::option::Option<MergeProblemOrNoneInner>) -> Self {
        Self(value)
    }
}
///What stops a base place's merge in the merge queue: the cause of the fix that it needs, the queue's branch, the revision it was judged onto or null, and the file of the paths in conflict or null. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct MergeProblemOrNoneInner {
    pub base_revision: RevisionOrNone,
    pub cause: FixCause,
    pub conflicting_paths_file: FileOrNone,
    pub queue_branch: Branch,
}
///The id of a member's message to an elaboration's agent: a UUID version 7, hyphenated and in lower case, which the member's page makes.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct MessageId(pub ::std::string::String);
impl ::std::ops::Deref for MessageId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<MessageId> for ::std::string::String {
    fn from(value: MessageId) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for MessageId {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A move on a place's question: answer it, retry the stage or the submission it waits on, drop the place, or ask something back in place of an answer. Version 10 has no hold.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum Move {
    #[serde(rename = "answer")]
    Answer,
    #[serde(rename = "retry")]
    Retry,
    #[serde(rename = "drop")]
    Drop,
    #[serde(rename = "ask")]
    Ask,
}
///A member's move changed the place.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.MoveApplied")]
pub struct MoveApplied {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The member's move, by its id.
    pub move_id: MoveId,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
}
///A place claimed a member's move, so that no other turn does it a second time.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.MoveClaimed")]
pub struct MoveClaimed {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///Whether this same write changed the place for the move. False where MoveApplied or the move's answer says it later.
    pub is_applied: Bool,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The member's move, by its id.
    pub move_id: MoveId,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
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
///A member's move on a place's question, by the question's id: the move, its words, what the member had picked where they asked something back, the new words that go with it, the member who made it, and when. It stands in place of version 1's: `v9.MoveSigned` names it, and `v1.MoveAnswered` answers it. The statement that the member signs, which `v9.MoveSigned.envelope` holds, keeps the names of `v1.MoveMade` for its fields. Its body holds `drive`, `id`, `place`, `lease`, `question`, `move`, `words`, `answers`, `picked`, `said`, `by` and `made_at`, and each of them always stands: `answers` and `picked` as null, and `said` as an empty list, where they hold nothing. `lease` is `{ "launch", "number" }`, or null where `lease_number` is null. The third and the fourth example of `v9.MoveSigned` are the claims of the first and the fifth example here.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.MoveMade")]
pub struct MoveMade {
    ///The answer to a question that was asked as a set, the `question_set` of its `v10.QuestionAsked`, whole, by each part. Null for each other move, for a question with its text alone, and where the member answered in one text, which `words` then holds. All of it fits the claim that the member signs, whose payload `v9.MoveSigned` limits. Flume holds it to the question's set: each part and each option is there; each part that is asked and is not `optional` has an answer; a part whose `only_if` is not picked has none; a number is within `least` and `most`, and so is the count of the options picked of `several`; `one` takes one option; no option stands twice; and an entry holds an option, a number, words, steps or files. The cloud writes an answer with `steps`, `failed` or `files` as this event alone: a flume that reads the older form of an answer refuses a `v1.MoveMade` that holds one of them. Own words alone answer any part. Where one of these fails, `v1.MoveAnswered` has `done` false and says why in its words.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub answers: ::std::option::Option<
        ::std::collections::BTreeMap<::std::string::String, Answer>,
    >,
    ///The member's id.
    pub by: ::std::string::String,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///When the member made it.
    pub made_at: Time,
    ///The move. Flume does it only where the question's `allowed_moves` holds it. An `ask` ends the question under its id, and flume writes `v10.QuestionAskedBack` for it.
    #[serde(rename = "move")]
    pub move_: Move,
    ///The move's id, which its member's page makes: `move` of `v9.MoveSigned` and `id` of `v1.MoveAnswered`.
    pub move_id: MoveId,
    ///For an `ask`, what the member had picked till then, by each part of the set, in the form of `answers`: `{}` where nothing. It is no answer. Null for each other move.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub picked: ::std::option::Option<
        ::std::collections::BTreeMap<::std::string::String, Answer>,
    >,
    ///The place, by its id in flume's store: `place` of `v9.MoveSigned` and of `v1.MoveAnswered`.
    pub place_id: PlaceId,
    ///The question that the move answers: `question` of `v9.MoveSigned`.
    pub question_id: QuestionId,
    ///The new words that go to the agent with this answer, in the order that the card shows them, no signal twice, empty where there are none. The words of a move that flume did not do count as new again.
    pub said: Said,
    ///The answer's words, or what an `ask` asks back; null for a retry, for a drop and for an answer that gives `answers`, so that the answer is said once. Flume then writes the one text of the answer itself, from the question's set and `answers`, and so does the page where it shows the answer.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub words: ::std::option::Option<::std::string::String>,
}
///A move on a place's question: answer it, retry the stage or the submission it waits on, drop the place, or ask something back in place of an answer. Version 10 has no hold. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct MoveOrNone(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for MoveOrNone {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<MoveOrNone> for ::std::option::Option<::std::string::String> {
    fn from(value: MoveOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>> for MoveOrNone {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
///A name on one line that does not begin with `/`, so no absolute path is one.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Name(pub ::std::string::String);
impl ::std::ops::Deref for Name {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Name> for ::std::string::String {
    fn from(value: Name) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Name {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A name on one line that does not begin with `/`, so no absolute path is one. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct NameOrNone(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for NameOrNone {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<NameOrNone> for ::std::option::Option<::std::string::String> {
    fn from(value: NameOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>> for NameOrNone {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
///Why an agent stopped short: it needs an answer, or it found work that is not its own. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct NeedsOrNone(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for NeedsOrNone {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<NeedsOrNone> for ::std::option::Option<::std::string::String> {
    fn from(value: NeedsOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>> for NeedsOrNone {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
///The notes of a person that a place was launched for: the place whose proposal they are on, the claims' origin, the entry that sent them, how many they are, and the stem of the launched names. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct NotesRefOrNone(pub ::std::option::Option<NotesRefOrNoneInner>);
impl ::std::ops::Deref for NotesRefOrNone {
    type Target = ::std::option::Option<NotesRefOrNoneInner>;
    fn deref(&self) -> &::std::option::Option<NotesRefOrNoneInner> {
        &self.0
    }
}
impl ::std::convert::From<NotesRefOrNone>
for ::std::option::Option<NotesRefOrNoneInner> {
    fn from(value: NotesRefOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<NotesRefOrNoneInner>>
for NotesRefOrNone {
    fn from(value: ::std::option::Option<NotesRefOrNoneInner>) -> Self {
        Self(value)
    }
}
///The notes of a person that a place was launched for: the place whose proposal they are on, the claims' origin, the entry that sent them, how many they are, and the stem of the launched names. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct NotesRefOrNoneInner {
    pub claims_origin: Name,
    pub entry: Int,
    pub note_count: Int,
    pub place_id: PlaceId,
    pub place_name_stem: Name,
}
///What must be picked before a part is asked.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct OnlyIf {
    ///The option of that part, by its `id`.
    pub option: PartId,
    ///The other part of the same set, by its `id`.
    pub question: PartId,
}
///How a run ended, in status's word for it: it delivered, it ended short, it finished, its agent was lost, its prompt was never begun, or its command failed.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum Outcome {
    #[serde(rename = "delivered")]
    Delivered,
    #[serde(rename = "ended_short")]
    EndedShort,
    #[serde(rename = "finished")]
    Finished,
    #[serde(rename = "lost")]
    Lost,
    #[serde(rename = "never_begun")]
    NeverBegun,
    #[serde(rename = "failed")]
    Failed,
}
///Whether a program's own settings were passed to it: it has none, they were passed, or the program refused them.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum OwnSettings {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "passed")]
    Passed,
    #[serde(rename = "refused")]
    Refused,
}
///A piece of work that an agent runs on its own: its id, and since when or null. Its description is in the start's folder.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct OwnTask {
    pub id: Name,
    pub running_since_at: TimeOrNone,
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
///A place's branch, or empty for a standing role's place, which works on no branch of its own.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct PlaceBranch(pub ::std::string::String);
impl ::std::ops::Deref for PlaceBranch {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<PlaceBranch> for ::std::string::String {
    fn from(value: PlaceBranch) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for PlaceBranch {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///Nothing of the place's work is left on its computer.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.PlaceCleanedUp")]
pub struct PlaceCleanedUp {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
}
///A place's work ended: how, at which commit, and why. An end can come late, after its launch's lease took a newer number, since flume drops such a place only once the merge queue ended its submission with no merge. Such an end counts: `landed` ends the launch, and after `dropped` the launch goes on under the newer number.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.PlaceEnded")]
pub struct PlaceEnded {
    ///When it happened.
    pub at: Time,
    ///The branch's head at the end, or null where none was read.
    pub branch_head: RevisionOrNone,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///Whether a place that lands its work ended with nothing to land.
    pub had_nothing_to_land: Bool,
    ///Whether flume keeps the branch.
    pub is_branch_kept: Bool,
    ///The commit that landed, or null where nothing landed.
    pub landed_revision: RevisionOrNone,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///How the work ended.
    pub outcome: Ended,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///Why it ended, or null.
    pub reason: TextOrNone,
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
///A place's id in flume's store: the 32 hexadecimal digits of its launch's trace. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct PlaceIdOrNone(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for PlaceIdOrNone {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<PlaceIdOrNone>
for ::std::option::Option<::std::string::String> {
    fn from(value: PlaceIdOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>>
for PlaceIdOrNone {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
///A place was launched, with everything that its launch settled. It is written before the worktree is made. A place launches once.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.PlaceLaunched")]
pub struct PlaceLaunched {
    ///When it happened.
    pub at: Time,
    ///The branch that it starts from and lands on.
    pub base_branch: Branch,
    ///The base's commit that the place starts from.
    pub base_revision: Revision,
    ///Where that commit was read.
    pub base_source: BaseSource,
    ///The profiles that the repository binds.
    pub binding: Binding,
    ///The place's branch, or empty for a standing role's place.
    pub branch: PlaceBranch,
    ///What the launch asks for, or null.
    pub brief: TextOrNone,
    ///The caller's own name for the work, to find it by, or null.
    pub caller_reference: NameOrNone,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The origin that its claims are proposed on, or null for a place that proposes none.
    pub claims_origin: NameOrNone,
    ///Whether the place's kind says that an elaboration it runs closes by itself. The kind says it by a key of the same name, false where it is left out. Whoever closes the elaboration reads it here, since no other store holds what a kind says.
    pub closes_itself: Bool,
    ///What declared the kind.
    pub declared_by: DeclaredBy,
    ///The random part of the keys of the place's deliveries.
    pub delivery_key_random_part: Token,
    ///The elaboration that the place runs, by its id in Rollway's store, or null for work that no elaboration started. Flume gives it to the place's agents as `BOOM_CORRELATION`, and the place's own id where it is null.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub elaboration: ::std::option::Option<::std::string::String>,
    ///The kind that the place's fixes run as, or null for a place that launches none.
    pub fix_kind: NameOrNone,
    ///The base place that this place is a fix for, or null.
    pub fix_reference: FixRefOrNone,
    ///The intent it serves, or null for none.
    pub intent: IntentOrNone,
    ///The kind's name.
    pub kind: Name,
    ///The SHA-256 of what flume keeps of the kind, made with a salt, so two launches of one kind have two.
    pub kind_file: File,
    ///Where the kind was read.
    pub kind_source: KindSource,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///Whether a landing on its base starts a merge of the base into the place's branch.
    pub merges_base_after_landing: Bool,
    ///The notes that this place was launched for, or null.
    pub notes_reference: NotesRefOrNone,
    ///The SHA-256 of the file that holds the launch's parameters, or null for none.
    pub params_file: FileOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The place's name.
    pub place_name: Name,
    ///The unit or the bolt of the drive's plan that the launch runs, or null for a launch by hand. By it flume knows a kept branch of the same unit from another unit's.
    pub planned_work: PlannedWorkOrNone,
    ///The place's priority at the launch.
    pub priority: Priority,
    ///The live control that gave the priority, by its id, or null.
    pub priority_control_id: ControlIdOrNone,
    ///What gave the priority.
    pub priority_source: PrioritySource,
    ///The promotion policy of the place's submission, as its launch names it. `auto` where the launch names none.
    pub promotion_policy: PromotionPolicy,
    ///Who gets the place's ends.
    pub recipients: ::std::vec::Vec<Address>,
    ///Where the launch took its recipients from.
    pub recipients_source: RecipientsSource,
    ///The repository, or null where its clone has no forge origin.
    pub repository: RepositoryOrNone,
    ///The role's address for a standing role's place, else null.
    pub role: AddressOrNone,
    ///The SHA-256 of the file that holds the launch's settings.
    pub settings_file: File,
    ///The kind's stages, in order.
    pub stages: ::std::vec::Vec<Stage>,
    ///How many seconds the place may wait on a person or an agent before it is stalled.
    pub stall_after_seconds: Int,
    ///The stream that the place's agents run in.
    pub stream: Name,
    ///The live control that named the stream, by its id, or null.
    pub stream_control_id: ControlIdOrNone,
    ///The selector of the setting that named the stream, or null.
    pub stream_selector: SelectorOrNone,
    ///What named the stream.
    pub stream_source: StreamSource,
    ///The SHA-256 of the kind's statechart, or null for a kind with none.
    pub template_file: FileOrNone,
    ///Whether the place's work goes to the merge queue.
    pub uses_merge_queue: Bool,
}
///A place's priority changed.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.PlacePriorityChanged")]
pub struct PlacePriorityChanged {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The live control that gave it, by its id, or null.
    pub control_id: ControlIdOrNone,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The place's priority from now on.
    pub priority: Priority,
    ///What gave it.
    pub priority_source: PrioritySource,
}
///Something of a place's work failed, and its status shows it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.PlaceProblemFound")]
pub struct PlaceProblemFound {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///What went wrong, or null where nothing said.
    pub error_text: TextOrNone,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
}
///A place's next agents run in another stream.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.PlaceStreamChanged")]
pub struct PlaceStreamChanged {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The live control that moved it, by its id, or null.
    pub control_id: ControlIdOrNone,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The stream, by its name.
    pub stream: Name,
    ///The selector of the setting that named it, or null.
    pub stream_selector: SelectorOrNone,
    ///What named the stream.
    pub stream_source: StreamSource,
}
///The id that Rollway gives a unit or a bolt.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct PlannedWorkId(pub ::std::string::String);
impl ::std::ops::Deref for PlannedWorkId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<PlannedWorkId> for ::std::string::String {
    fn from(value: PlannedWorkId) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for PlannedWorkId {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A piece of work of the drive's plan: a unit or a bolt, by its type and the id that Rollway gives it. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct PlannedWorkOrNone(pub ::std::option::Option<PlannedWorkOrNoneInner>);
impl ::std::ops::Deref for PlannedWorkOrNone {
    type Target = ::std::option::Option<PlannedWorkOrNoneInner>;
    fn deref(&self) -> &::std::option::Option<PlannedWorkOrNoneInner> {
        &self.0
    }
}
impl ::std::convert::From<PlannedWorkOrNone>
for ::std::option::Option<PlannedWorkOrNoneInner> {
    fn from(value: PlannedWorkOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<PlannedWorkOrNoneInner>>
for PlannedWorkOrNone {
    fn from(value: ::std::option::Option<PlannedWorkOrNoneInner>) -> Self {
        Self(value)
    }
}
///A piece of work of the drive's plan: a unit or a bolt, by its type and the id that Rollway gives it. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PlannedWorkOrNoneInner {
    pub work_id: PlannedWorkId,
    pub work_type: PlannedWorkType,
}
///The type of a piece of work of the plan.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum PlannedWorkType {
    #[serde(rename = "unit")]
    Unit,
    #[serde(rename = "bolt")]
    Bolt,
}
///A place's priority. A higher priority starts first, and a priority may be below zero.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Priority(pub i64);
impl ::std::ops::Deref for Priority {
    type Target = i64;
    fn deref(&self) -> &i64 {
        &self.0
    }
}
impl ::std::convert::From<Priority> for i64 {
    fn from(value: Priority) -> Self {
        value.0
    }
}
impl ::std::convert::From<i64> for Priority {
    fn from(value: i64) -> Self {
        Self(value)
    }
}
///What gave a priority: the launch, the launch offer, the origin, the role, a caller's command, or a live control.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum PrioritySource {
    #[serde(rename = "launch")]
    Launch,
    #[serde(rename = "offer")]
    Offer,
    #[serde(rename = "origin")]
    Origin,
    #[serde(rename = "role")]
    Role,
    #[serde(rename = "caller")]
    Caller,
    #[serde(rename = "control")]
    Control,
}
///Whether a submission merges once its required checks pass, `auto`, or also waits for an approval, `manual`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum PromotionPolicy {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "manual")]
    Manual,
}
///A run's agent has its prompt.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.PromptReceived")]
pub struct PromptReceived {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///Which resume of the run it was: 0 for its first session.
    pub resume_number: Int,
    ///The run.
    pub run_id: RunId,
}
///A run's prompt was sent to its agent.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.PromptSent")]
pub struct PromptSent {
    ///When it happened.
    pub at: Time,
    ///Which attempt it was, from 1.
    pub attempt: Int,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///Whether the agent goes on in an earlier conversation.
    pub conversation_carried: Bool,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The SHA-256 of the file that holds the prompt.
    pub prompt_file: File,
    ///Which resume of the run it was: 0 for its first session.
    pub resume_number: Int,
    ///The run.
    pub run_id: RunId,
}
///One part of a set. Its text alone is a whole question, answered in words. The writer holds what the form cannot refuse: either each part of a set has an `id`, no two the same, or none has; `answer` and `takes` are each a word of its list, and a misspelled one goes back to who wrote it; `answer` stands beside the fields that belong to it; `least` is not above `most`; no two steps have one `id`; and `advice` and `only_if` name an option that is there.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Question {
    ///The option that the writer would pick, with its reason. It is marked, and never picked beforehand.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub advice: ::std::option::Option<Advice>,
    ///How a person answers the part. A part without it is answered in words.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub answer: ::std::option::Option<AnswerKind>,
    ///For `words`, a text that the person changes. It is no answer until they send it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub draft: ::std::option::Option<QuestionWords>,
    ///The part's name in its set, which its answer and another part's `only_if` name. Either each part of a set has one or none has.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<PartId>,
    ///For `several`, the fewest options to pick. For `number`, the lowest number.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub least: ::std::option::Option<f64>,
    ///For `words`, true where the answer takes more than one line.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub long: ::std::option::Option<bool>,
    ///For `several`, the most options to pick. For `number`, the highest number.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub most: ::std::option::Option<f64>,
    ///The part is asked only once this option of another part is picked.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub only_if: ::std::option::Option<OnlyIf>,
    ///True where the part can stay empty.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub optional: ::std::option::Option<bool>,
    ///For `one` and `several`, what the person can pick. None is picked beforehand, and the person can always use their own words.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub options: ::std::vec::Vec<QuestionOption>,
    ///An artifact of the work that shows what the part asks about, by its name there, as `view` is.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shows: ::std::option::Option<::std::string::String>,
    ///For `number`, where the control stands at first. A number that the person did not set is no answer.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub start: ::std::option::Option<f64>,
    ///For `steps`, what the person does, one step or more, in their order.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub steps: ::std::vec::Vec<QuestionStep>,
    ///For `words`, texts that the person can take, each with where it was found.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub suggestions: ::std::vec::Vec<Suggestion>,
    ///For `words`, what they are, in lowercase words joined by `_`: `email`, an email address, `link` or `date`. Any words where it is left out. The list can grow: a reader that does not know the word takes any words and checks nothing. The writer refuses a word that its list lacks, and names it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub takes: ::std::option::Option<::std::string::String>,
    ///What is asked, in plain words. A page draws it as text, so a tag shows as it was written.
    pub text: ::std::string::String,
    ///For `number`, what is counted, such as `pounds` or `days`.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub unit: ::std::option::Option<QuestionWords>,
    ///For `number`, what the design book holds after the answer. In its words, `{number}` stands where the number goes. The options of `one` and `several` each have their own.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub writes: ::std::vec::Vec<Write>,
}
///A place's question was answered, by whoever answered it. `prerequisites` names work that comes first, and the place goes on by itself once all of it is there. At most one of a work's `channel` and `installation` is set, and `soak_time` only beside `installation`: the writer holds it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.QuestionAnswered")]
pub struct QuestionAnswered {
    ///The answer.
    pub answer_text: Text,
    ///Who answered, or null where the caller gave no name.
    pub answered_by: AddressOrNone,
    ///The answer to a question that was asked as a set, whole, by each part. Each secret and each path is taken out of its words. `answer_text` says it in one text beside it. Left out where the question had its text alone, where somebody answered in one text, as from the command line, or where an older Flume wrote the event.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub answers: ::std::option::Option<Answers>,
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The other work that must come first, one entry for each. The place waits for all of it, with one wait for each. Empty where the answer names no work.
    pub prerequisites: ::std::vec::Vec<Work>,
    ///The question.
    pub question_id: QuestionId,
}
///A place waits on somebody's answer. A question asked again has a new id and a new key.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.QuestionAsked")]
pub struct QuestionAsked {
    ///The role that is to answer, whose agent then does, or null where the place's recipients answer.
    pub addressee: AddressOrNone,
    ///The moves that it takes. It holds `ask` only where an agent stands behind the question: there is nobody to ask behind a question of a statechart or of the merge queue.
    pub allowed_moves: ::std::vec::Vec<Move>,
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The question's id.
    pub question_id: QuestionId,
    ///The question's key.
    pub question_key: QuestionKey,
    ///The question as a set of parts, each with how a person answers it. `question_text` says it in one text beside it. It never changes under the question's id: a changed set is a new question. Flume asks no set that holds a secret or a path of the computer. Left out where the question has its text alone, or where an older Flume wrote the event.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub question_set: ::std::option::Option<Set>,
    ///What is asked, or null where the moves say it all.
    pub question_text: TextOrNone,
    ///The region of the statechart that asks, and its state. Null for a stage's question.
    pub region_state: RegionStateOrNone,
    ///The stage that asks, or null where the whole place or a region of its statechart does.
    pub stage: StageOrNone,
}
///A person asked something back in place of an answer to a place's question. It ends the question under its id, and neither `QuestionAnswered` nor `AnswerReceived` is written for it. The agent gets the words as it gets a message, and asks the set again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.QuestionAskedBack")]
pub struct QuestionAskedBack {
    ///Who asked back, or null where the caller gave no name.
    pub asked_by: AddressOrNone,
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///What the person had picked till then, by each part of the set, in the form of an answer: `{}` where nothing. It is no answer. Each secret and each path is taken out of its words.
    pub picked: Answers,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The question that the person asked back on.
    pub question_id: QuestionId,
    ///What the person asked back.
    pub words: Text,
}
///A question's id: a UUID version 7, hyphenated and in lower case, which flume makes when it first asks the question and keeps for it.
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
///A question's id: a UUID version 7, hyphenated and in lower case, which flume makes when it first asks the question and keeps for it. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct QuestionIdOrNone(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for QuestionIdOrNone {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<QuestionIdOrNone>
for ::std::option::Option<::std::string::String> {
    fn from(value: QuestionIdOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>>
for QuestionIdOrNone {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
///A question's key: the same for the same question of a place however often flume reads it. A question asked again has a new one.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct QuestionKey(pub ::std::string::String);
impl ::std::ops::Deref for QuestionKey {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<QuestionKey> for ::std::string::String {
    fn from(value: QuestionKey) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for QuestionKey {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///One thing that the person can pick.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct QuestionOption {
    ///What picking it means, in one line.
    pub detail: QuestionWords,
    ///The option's name in its part, which the answer holds.
    pub id: PartId,
    ///The option in a few words.
    pub label: QuestionWords,
    ///An artifact of the work that shows the option, by its name there, as `view` is.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shows: ::std::option::Option<::std::string::String>,
    ///What is at stake where the person picks this. The page then asks for a second press.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub stakes: ::std::option::Option<Stakes>,
    ///What the design book holds once the person picks this. Left out where the words come after the answer.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub writes: ::std::vec::Vec<Write>,
}
///One step that the person does.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct QuestionStep {
    ///The command that the person runs, in one line.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub command: ::std::option::Option<::std::string::String>,
    ///The step's name in its part, which the answer holds.
    pub id: PartId,
    ///The page where the person does it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub link: ::std::option::Option<::std::string::String>,
    ///What to do, in plain words.
    pub text: QuestionWords,
}
///Words for a person to read, as plain text. A page draws them as text, so a tag shows as it was written.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct QuestionWords(pub ::std::string::String);
impl ::std::ops::Deref for QuestionWords {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<QuestionWords> for ::std::string::String {
    fn from(value: QuestionWords) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for QuestionWords {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///Where a launch took its recipients from: the launch itself, its environment, its session, the answerer behind its stream, a standing agent, the base place of a fix, a role's run, or the agent of the place that launched it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum RecipientsFrom {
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
    #[serde(rename = "base_place")]
    BasePlace,
    #[serde(rename = "role_run")]
    RoleRun,
    #[serde(rename = "place_agent")]
    PlaceAgent,
}
///Where a launch took its recipients from, with the standing agent's name and the source that names the address, each null where it has none.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RecipientsSource {
    pub address_source: NameOrNone,
    pub source_kind: RecipientsFrom,
    pub standing_agent: NameOrNone,
}
///One region of a statechart: its name, the state it is in, and when it entered it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RegionState {
    pub entered_at: Time,
    pub region: Stage,
    pub state: Stage,
}
///One region of a statechart: its name, the state it is in, and when it entered it. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct RegionStateOrNone(pub ::std::option::Option<RegionStateOrNoneInner>);
impl ::std::ops::Deref for RegionStateOrNone {
    type Target = ::std::option::Option<RegionStateOrNoneInner>;
    fn deref(&self) -> &::std::option::Option<RegionStateOrNoneInner> {
        &self.0
    }
}
impl ::std::convert::From<RegionStateOrNone>
for ::std::option::Option<RegionStateOrNoneInner> {
    fn from(value: RegionStateOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<RegionStateOrNoneInner>>
for RegionStateOrNone {
    fn from(value: ::std::option::Option<RegionStateOrNoneInner>) -> Self {
        Self(value)
    }
}
///One region of a statechart: its name, the state it is in, and when it entered it. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RegionStateOrNoneInner {
    pub entered_at: Time,
    pub region: Stage,
    pub state: Stage,
}
///What the person asked back, and what the agent says to it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Reply {
    ///What the person asked, in their words.
    pub asked: QuestionWords,
    ///What the agent says to it.
    pub words: QuestionWords,
}
///A repository by its `owner/name` on its forge. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct RepositoryOrNone(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for RepositoryOrNone {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<RepositoryOrNone>
for ::std::option::Option<::std::string::String> {
    fn from(value: RepositoryOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>>
for RepositoryOrNone {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
///What resumed a conversation: a caller, a message, an answer, an end's delivery, or a person's review of claims.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ResumedBy {
    #[serde(rename = "caller")]
    Caller,
    #[serde(rename = "message")]
    Message,
    #[serde(rename = "answer")]
    Answer,
    #[serde(rename = "delivery")]
    Delivery,
    #[serde(rename = "claims_review")]
    ClaimsReview,
}
///What resumed a conversation: a caller, a message, an answer, an end's delivery, or a person's review of claims. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct ResumedByOrNone(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for ResumedByOrNone {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<ResumedByOrNone>
for ::std::option::Option<::std::string::String> {
    fn from(value: ResumedByOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>>
for ResumedByOrNone {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
///A caller asked to start a stage or the submission again. `prerequisites` names work that comes first, and the place goes on by itself once all of it is there. At most one of a work's `channel` and `installation` is set, and `soak_time` only beside `installation`: the writer holds it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.RetryRequested")]
pub struct RetryRequested {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///Whether the caller forced it, though the agent was at work.
    pub forced: Bool,
    ///What the caller tells the next run, or null.
    pub instructions: TextOrNone,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///Work that comes first.
    pub prerequisites: ::std::vec::Vec<Work>,
    ///Who asked for it, or null where the caller gave no name.
    pub requested_by: AddressOrNone,
    ///What starts again.
    pub retry_target: RetryTarget,
    ///The stage named, or null where the retry names none.
    pub stage: StageOrNone,
}
///What a retry starts again: a stage or the submission.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum RetryTarget {
    #[serde(rename = "stage")]
    Stage,
    #[serde(rename = "submission")]
    Submission,
}
///A commit's full id, 40 or 64 hexadecimal digits.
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
///A commit's full id, 40 or 64 hexadecimal digits. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct RevisionOrNone(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for RevisionOrNone {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<RevisionOrNone>
for ::std::option::Option<::std::string::String> {
    fn from(value: RevisionOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>>
for RevisionOrNone {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
///A role could not be started for a delivery, which still waits for it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.RoleWakeFailed")]
pub struct RoleWakeFailed {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The words that say why.
    pub reason: Text,
    ///The role's address.
    pub role: Address,
}
///The wake of a role that had failed is over: the role was started, or its delivery was read.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.RoleWakeFailureEnded")]
pub struct RoleWakeFailureEnded {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The role's address.
    pub role: Address,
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
///A run's id: a UUID version 7, hyphenated and in lower case, which the start makes before flume opens the run's agent. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct RunIdOrNone(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for RunIdOrNone {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<RunIdOrNone> for ::std::option::Option<::std::string::String> {
    fn from(value: RunIdOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>> for RunIdOrNone {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
///The new words that a member hands on to an elaboration's agent, in the order that the card shows them, empty where there are none. The writer holds that no signal stands twice, since the form can't.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Said(pub ::std::vec::Vec<SaidItem>);
impl ::std::ops::Deref for Said {
    type Target = ::std::vec::Vec<SaidItem>;
    fn deref(&self) -> &::std::vec::Vec<SaidItem> {
        &self.0
    }
}
impl ::std::convert::From<Said> for ::std::vec::Vec<SaidItem> {
    fn from(value: Said) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::vec::Vec<SaidItem>> for Said {
    fn from(value: ::std::vec::Vec<SaidItem>) -> Self {
        Self(value)
    }
}
///`SaidItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SaidItem {
    ///The signal that holds the words, `<key>#<n>`.
    pub signal: ::std::string::String,
    ///The signal's words.
    pub words: ::std::string::String,
}
///Which places a stream's setting takes: those of a repository, of a kind, or of both, each null where it does not say. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct SelectorOrNone(pub ::std::option::Option<SelectorOrNoneInner>);
impl ::std::ops::Deref for SelectorOrNone {
    type Target = ::std::option::Option<SelectorOrNoneInner>;
    fn deref(&self) -> &::std::option::Option<SelectorOrNoneInner> {
        &self.0
    }
}
impl ::std::convert::From<SelectorOrNone>
for ::std::option::Option<SelectorOrNoneInner> {
    fn from(value: SelectorOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<SelectorOrNoneInner>>
for SelectorOrNone {
    fn from(value: ::std::option::Option<SelectorOrNoneInner>) -> Self {
        Self(value)
    }
}
///Which places a stream's setting takes: those of a repository, of a kind, or of both, each null where it does not say. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SelectorOrNoneInner {
    pub kind: KindOrNone,
    pub repository: NameOrNone,
}
///What sent work back: the submission, a later stage, or a decision.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum SentBackSource {
    #[serde(rename = "submission")]
    Submission,
    #[serde(rename = "later_stage")]
    LaterStage,
    #[serde(rename = "decision")]
    Decision,
}
///A run's session was closed.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.SessionClosed")]
pub struct SessionClosed {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///Why it hibernated, where `reason` is `hibernated`. Or null.
    pub hibernation_reason: HibernatedByOrNone,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///Why it was closed.
    pub reason: ClosedBy,
    ///The run.
    pub run_id: RunId,
}
///The session of a conversation hibernated: its agent ended, and the conversation is kept.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.SessionHibernated")]
pub struct SessionHibernated {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///Why it hibernated.
    pub reason: HibernatedBy,
    ///The run.
    pub run_id: RunId,
}
///A run ended, and its agent is kept open for an answer.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.SessionKeptOpen")]
pub struct SessionKeptOpen {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The run.
    pub run_id: RunId,
    ///Until when it is kept open.
    pub until_at: Time,
}
///The session of a conversation that hibernated goes on.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.SessionResumed")]
pub struct SessionResumed {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///Which resume of the run it is, from 1.
    pub resume_number: Int,
    ///What resumed it.
    pub resumed_by: ResumedBy,
    ///The run.
    pub run_id: RunId,
    ///The SHA-256 of the file that holds the resumed start's settings and its record.
    pub start_file: File,
}
///What named the session that an agent opens in: the launch, the stream's setting for the stage or for the kind, the stream's own, the stream's name, the place's own, or the role. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct SessionSourceOrNone(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for SessionSourceOrNone {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<SessionSourceOrNone>
for ::std::option::Option<::std::string::String> {
    fn from(value: SessionSourceOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>>
for SessionSourceOrNone {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
///The session of an open conversation went idle.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.SessionWentIdle")]
pub struct SessionWentIdle {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///When the conversation went quiet.
    pub quiet_since_at: Time,
    ///The run.
    pub run_id: RunId,
}
///What an agent asks a person at once: one part or more, answered together. A set never changes under its question's id: a changed set is a new question.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Set {
    ///The question that this one asks again, by its id. The page takes what the person had picked there into this one.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub follows: ::std::option::Option<::std::string::String>,
    ///The set's parts, in the order in which they are asked.
    pub questions: ::std::vec::Vec<Question>,
    ///What the person asked back about the question that this set asks again, and what the agent says to it. `replies` and `follows` stand together.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub replies: ::std::vec::Vec<Reply>,
    ///An artifact of the work, by its name there, such as mockups to pick from. It opens over the parts, and each part that it does not show stands below it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub view: ::std::option::Option<::std::string::String>,
}
///A state that a region of a statechart left and can return to: the region, the inner region, and its state.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SetAside {
    pub inner: Stage,
    pub region: Stage,
    pub state: Stage,
}
///One setting of a start and the layer that gave it. Its value is never here.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SettingSource {
    pub setting: Name,
    pub source: Name,
}
///How an agent began otherwise than its start asked: the names of the variables that are missing or differ, whether its program, its session or its process differ, and the mode it began in or null. No value is here.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SettingsDifference {
    pub actual_mode: NameOrNone,
    ///The first 500. The names of the variables that differ.
    pub differing_variables: ::std::vec::Vec<Name>,
    ///The first 500. The names of the variables that are missing.
    pub missing_variables: ::std::vec::Vec<Name>,
    pub process_differs: Bool,
    pub program_differs: Bool,
    pub session_differs: Bool,
}
///How an agent began otherwise than its start asked: the names of the variables that are missing or differ, whether its program, its session or its process differ, and the mode it began in or null. No value is here. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct SettingsDifferenceOrNone(
    pub ::std::option::Option<SettingsDifferenceOrNoneInner>,
);
impl ::std::ops::Deref for SettingsDifferenceOrNone {
    type Target = ::std::option::Option<SettingsDifferenceOrNoneInner>;
    fn deref(&self) -> &::std::option::Option<SettingsDifferenceOrNoneInner> {
        &self.0
    }
}
impl ::std::convert::From<SettingsDifferenceOrNone>
for ::std::option::Option<SettingsDifferenceOrNoneInner> {
    fn from(value: SettingsDifferenceOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<SettingsDifferenceOrNoneInner>>
for SettingsDifferenceOrNone {
    fn from(value: ::std::option::Option<SettingsDifferenceOrNoneInner>) -> Self {
        Self(value)
    }
}
///How an agent began otherwise than its start asked: the names of the variables that are missing or differ, whether its program, its session or its process differ, and the mode it began in or null. No value is here. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SettingsDifferenceOrNoneInner {
    pub actual_mode: NameOrNone,
    ///The first 500. The names of the variables that differ.
    pub differing_variables: ::std::vec::Vec<Name>,
    ///The first 500. The names of the variables that are missing.
    pub missing_variables: ::std::vec::Vec<Name>,
    pub process_differs: Bool,
    pub program_differs: Bool,
    pub session_differs: Bool,
}
///A step of a place's setup finished. What its command printed stays on the computer.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.SetupStepFinished")]
pub struct SetupStepFinished {
    ///When it happened.
    pub at: Time,
    ///The call that ran the setup.
    pub call_id: CallId,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The SHA-256 of the file that holds what the step printed, or null where it printed nothing.
    pub output_file: FileOrNone,
    ///Whether the step passed.
    pub passed: Bool,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The step's name.
    pub step: Name,
}
///How long the work must run there first: a whole number and one unit, `s`, `m`, `h`, `d` or `w`. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct SoakTimeOrNone(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for SoakTimeOrNone {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<SoakTimeOrNone>
for ::std::option::Option<::std::string::String> {
    fn from(value: SoakTimeOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>>
for SoakTimeOrNone {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
///A stage's name, as its kind spells it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Stage(pub ::std::string::String);
impl ::std::ops::Deref for Stage {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Stage> for ::std::string::String {
    fn from(value: Stage) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Stage {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A run ended, with everything that its end gave.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.StageEnded")]
pub struct StageEnded {
    ///The role that a stop-short is for, or null for the place's recipients.
    pub addressee: AddressOrNone,
    ///How many answers its agent took in its session.
    pub answer_count: Int,
    ///When it happened.
    pub at: Time,
    ///The branch's head at the end, or null for a place with no branch.
    pub branch_head: RevisionOrNone,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The claims' origin that held no review of a stage that proposes, or null.
    pub claims_origin_without_review: NameOrNone,
    ///The words that it ended with, or null.
    pub closing_message: TextOrNone,
    ///Which end of the run it is, from 1.
    pub end_number: Count,
    ///The exit code as the shell gives it: 128 and the signal's number where a signal ended the program. Null where no exit was recorded.
    pub exit_code: IntOrNone,
    ///The SHA-256 of the agent's last words, or null.
    pub last_words_file: FileOrNone,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///How it ended.
    pub outcome: Outcome,
    ///The SHA-256 of its command's output, or null for an agent.
    pub output_file: FileOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The SHA-256 of the file that lists what the run recorded as made, or null.
    pub recorded_items_file: FileOrNone,
    ///The SHA-256 of the run's report, or null for none.
    pub report_file: FileOrNone,
    ///The run.
    pub run_id: RunId,
    ///Whether the stage runs again, since its work isn't whole yet.
    pub runs_again: Bool,
    ///How its agent began otherwise than asked, or null.
    pub settings_difference: SettingsDifferenceOrNone,
    ///The stage.
    pub stage: Stage,
    ///Why its agent stopped short, or null where it did not.
    pub stop_short_reason: NeedsOrNone,
    ///The task group that it was given, or null.
    pub task_group: TaskGroupOrNone,
    ///How many commits the run made on the branch, where it did not deliver.
    pub undelivered_commit_count: Int,
    ///The newest 500 commits that the run made on the branch, where it did not deliver.
    pub undelivered_commits: ::std::vec::Vec<Revision>,
}
///A place entered a stage, for the first time or again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.StageEntered")]
pub struct StageEntered {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///Which entry of the stage it is, from 1.
    pub entry_number: Int,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The stage, by its path in the statechart.
    pub stage_path: Stage,
}
///A stage's name, as its kind spells it. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct StageOrNone(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for StageOrNone {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<StageOrNone> for ::std::option::Option<::std::string::String> {
    fn from(value: StageOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>> for StageOrNone {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
///A run that was read as stuck, or as never begun, goes on.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.StageRecovered")]
pub struct StageRecovered {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The run.
    pub run_id: RunId,
}
///An entry of a statechart's stage got one more agent or command.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.StageSessionAdded")]
pub struct StageSessionAdded {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The SHA-256 of the file that declares its part.
    pub declaration_file: File,
    ///Which entry of the stage it is.
    pub entry_number: Int,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The number of the agent or the command in the entry.
    pub session_number: Int,
    ///The stage, by its path in the statechart.
    pub stage_path: Stage,
}
///What delayed a stage's start is over.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.StageStartDelayEnded")]
pub struct StageStartDelayEnded {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The stage.
    pub stage: Stage,
}
///A stage can't start yet, since the host, its stream or its account has no room. Which of them lacks room can change while it waits, so flume works it out at each read.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.StageStartDelayed")]
pub struct StageStartDelayed {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The start that the stage's deliverable will count from. Or null.
    pub deliverable_baseline: CountedOrNone,
    ///The conversation that it carries, or null.
    pub earlier_conversation: CarryOrNone,
    ///What the stage starts with once it has room, or null.
    pub instructions: TextOrNone,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The stage.
    pub stage: Stage,
}
///The start of a stage was refused, because a part of it or a setting is missing.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.StageStartRefused")]
pub struct StageStartRefused {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///Whether a setting is missing. `reason` names it.
    pub is_setting_missing: Bool,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The words that say why.
    pub reason: Text,
    ///The stage.
    pub stage: Stage,
    ///The part that could not be filled, or null.
    pub unfilled_part: NameOrNone,
}
///A run of a stage started, with everything that its start settled. It is written before the agent is opened.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.StageStarted")]
pub struct StageStarted {
    ///The account's name, or null where it runs under none.
    pub account: NameOrNone,
    ///How the account was chosen, or null where it runs under none.
    pub account_source: AccountSourceOrNone,
    ///The roles that a stop-short of it may name.
    pub allowed_addressees: ::std::vec::Vec<Address>,
    ///When it happened.
    pub at: Time,
    ///The entry of Boom's log at the start, or null for a stage that proposes nothing and where the log could not be read.
    pub boom_entry: IntOrNone,
    ///Why Boom's log could not be read then, or null.
    pub boom_entry_unread_reason: TextOrNone,
    ///The branch's head at the start. Null where it could not be read, or where the place has no branch.
    pub branch_head: RevisionOrNone,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The earlier start that its deliverable counts from, or null where it counts from itself.
    pub deliverable_baseline: CountedOrNone,
    ///The conversation that it goes on from, or null.
    pub earlier_conversation: ConversationOrNone,
    ///What a retry or a submission that was sent back tells it, or null.
    pub instructions: TextOrNone,
    ///The label that its agent counts toward, or null.
    pub label: NameOrNone,
    ///What gave the label, or null.
    pub label_source: LabelSourceOrNone,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The pool of its account, or null where it runs under none.
    pub pool: NameOrNone,
    ///The program that it runs.
    pub program: Name,
    ///Whether the program's own settings were passed.
    pub program_settings_status: OwnSettings,
    ///How many things the place's stages had recorded as made by then.
    pub recorded_item_count: Int,
    ///The run's id.
    pub run_id: RunId,
    ///The run's number in its stage, from 1.
    pub run_number: Count,
    ///Whether it runs a command and no agent.
    pub runs_command: Bool,
    ///The session that its agent opens in, or null.
    pub session_name: NameOrNone,
    ///What named the session, or null for an agent opened beside a pane.
    pub session_source: SessionSourceOrNone,
    ///Which layer gave each setting. No value is here.
    pub setting_sources: ::std::vec::Vec<SettingSource>,
    ///The stage.
    pub stage: Stage,
    ///The SHA-256 of the file that holds the start's settings and its record.
    pub start_file: File,
    ///The stream, by its name.
    pub stream: Name,
    ///The task group that it was given, or null.
    pub task_group: TaskGroupOrNone,
}
///A run was stopped, as a caller asked.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.StageStopped")]
pub struct StageStopped {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The run.
    pub run_id: RunId,
}
///A run's agent is quiet with nothing delivered.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.StageStuck")]
pub struct StageStuck {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The SHA-256 of the agent's last words, or null.
    pub last_words_file: FileOrNone,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///Since when it is quiet.
    pub quiet_since_at: Time,
    ///The run.
    pub run_id: RunId,
}
///A run went past its stage's time. Nothing is ended for it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.StageTimeLimitPassed")]
pub struct StageTimeLimitPassed {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The stage's time, in seconds.
    pub limit_seconds: Int,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The run.
    pub run_id: RunId,
}
///What is at stake with an option.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Stakes {
    ///What kind it is, in lowercase words joined by `_`: `spends`, it spends money, `permanent`, it can't be undone, or `public`, others see it. The list can grow: a reader that does not know the word shows the words and asks for the second press all the same.
    pub kind: ::std::string::String,
    ///What is at stake, in plain words.
    pub words: QuestionWords,
}
///A run's agent began otherwise than its start asked.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.StartSettingsDiffered")]
pub struct StartSettingsDiffered {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The run.
    pub run_id: RunId,
    ///What differed, by name alone.
    pub settings_difference: SettingsDifference,
}
///A caller asked to stop a run, or the place's current one.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.StopRequested")]
pub struct StopRequested {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///Whether the caller forced it, though the agent was at work.
    pub forced: Bool,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///Who stopped it, or null where the caller gave no name.
    pub requested_by: AddressOrNone,
    ///The run to stop, or null for a place with no run at work.
    pub run_id: RunIdOrNone,
}
///What named a stream: the launch, the intent, a setting of the host for the repository and the kind, for the repository or for the kind, the drive, the default, or a move.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum StreamSource {
    #[serde(rename = "launch")]
    Launch,
    #[serde(rename = "intent")]
    Intent,
    #[serde(rename = "host_repository_kind")]
    HostRepositoryKind,
    #[serde(rename = "host_repository")]
    HostRepository,
    #[serde(rename = "host_kind")]
    HostKind,
    #[serde(rename = "drive")]
    Drive,
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "move")]
    Move,
}
///A place's finished work cannot go to the merge queue yet.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.SubmissionBlocked")]
pub struct SubmissionBlocked {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The words that say why.
    pub reason: Text,
}
///The merge queue gave a submission's outcome.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.SubmissionEnded")]
pub struct SubmissionEnded {
    ///When it happened.
    pub at: Time,
    ///The revision of the base that it was judged onto, or null where the merge queue named none. Null also for an earlier submission, of which flume keeps none.
    pub base_revision: RevisionOrNone,
    ///Whether the merge queue removed the place's branch.
    pub branch_removed: Bool,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The SHA-256 of the file that lists the paths in conflict, or null where there are none.
    pub conflicting_paths_file: FileOrNone,
    ///The submissions that it conflicts with, as the merge queue names them. Empty also for an earlier submission, of which flume keeps none.
    pub conflicting_submissions: ::std::vec::Vec<Entry>,
    ///The commit that landed, or null where nothing landed.
    pub landed_revision: RevisionOrNone,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The merge queue's words, or null.
    pub merge_queue_message: TextOrNone,
    ///What came of it.
    pub outcome: Verdict,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The submission's number in its place, from 1.
    pub submission_number: Int,
    ///Whether the merge queue removed the place's worktree.
    pub worktree_removed: Bool,
}
///A place's work is in the merge queue.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.SubmissionQueued")]
pub struct SubmissionQueued {
    ///When it happened.
    pub at: Time,
    ///The call that submitted it.
    pub call_id: CallId,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The number that the merge queue gave the submission, or null where it gave none yet.
    pub merge_queue_number: EntryIdOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The number of the submission that this one follows, or null for the first.
    pub previous_merge_queue_number: EntryIdOrNone,
    ///The id of the request to the merge queue, or null where it gave none.
    pub queue_request_id: NameOrNone,
    ///The submission's number in its place, from 1.
    pub submission_number: Int,
}
///A text that the person can take.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Suggestion {
    ///Where it was found.
    pub from: QuestionWords,
    ///The text.
    pub text: QuestionWords,
}
///The task group that a repetition of a stage was given: its position from 0, its number as the tasks file writes it or null, and how many tasks it holds. Its title and its tasks are in the start's file. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct TaskGroupOrNone(pub ::std::option::Option<TaskGroupOrNoneInner>);
impl ::std::ops::Deref for TaskGroupOrNone {
    type Target = ::std::option::Option<TaskGroupOrNoneInner>;
    fn deref(&self) -> &::std::option::Option<TaskGroupOrNoneInner> {
        &self.0
    }
}
impl ::std::convert::From<TaskGroupOrNone>
for ::std::option::Option<TaskGroupOrNoneInner> {
    fn from(value: TaskGroupOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<TaskGroupOrNoneInner>>
for TaskGroupOrNone {
    fn from(value: ::std::option::Option<TaskGroupOrNoneInner>) -> Self {
        Self(value)
    }
}
///The task group that a repetition of a stage was given: its position from 0, its number as the tasks file writes it or null, and how many tasks it holds. Its title and its tasks are in the start's file. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct TaskGroupOrNoneInner {
    pub index: Int,
    pub task_count: Int,
    pub written_number: NameOrNone,
}
///Words with each secret and each path taken out. `full_text_file` is the SHA-256 of the whole text where the words differ from it, else null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Text {
    pub full_text_file: FileOrNone,
    pub text: Words,
}
///Words with each secret and each path taken out. `full_text_file` is the SHA-256 of the whole text where the words differ from it, else null. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct TextOrNone(pub ::std::option::Option<TextOrNoneInner>);
impl ::std::ops::Deref for TextOrNone {
    type Target = ::std::option::Option<TextOrNoneInner>;
    fn deref(&self) -> &::std::option::Option<TextOrNoneInner> {
        &self.0
    }
}
impl ::std::convert::From<TextOrNone> for ::std::option::Option<TextOrNoneInner> {
    fn from(value: TextOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<TextOrNoneInner>> for TextOrNone {
    fn from(value: ::std::option::Option<TextOrNoneInner>) -> Self {
        Self(value)
    }
}
///Words with each secret and each path taken out. `full_text_file` is the SHA-256 of the whole text where the words differ from it, else null. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct TextOrNoneInner {
    pub full_text_file: FileOrNone,
    pub text: Words,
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
///A moment, in RFC 3339 in UTC. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct TimeOrNone(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for TimeOrNone {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<TimeOrNone> for ::std::option::Option<::std::string::String> {
    fn from(value: TimeOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>> for TimeOrNone {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
///The random part of the keys of a place's deliveries. It opens nothing.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Token(pub ::std::string::String);
impl ::std::ops::Deref for Token {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Token> for ::std::string::String {
    fn from(value: Token) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Token {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A place's statechart moved.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.TransitionApplied")]
pub struct TransitionApplied {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///Each counter after it.
    pub counters: ::std::vec::Vec<Counter>,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///Each region's state after it.
    pub regions: ::std::vec::Vec<RegionState>,
    ///Each state that a region can return to.
    pub returnable_states: ::std::vec::Vec<SetAside>,
    ///The id of this change: `start` at the launch, the id of the answer that made it, or one that flume makes.
    pub transition: TransitionId,
}
///A transition's id.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct TransitionId(pub ::std::string::String);
impl ::std::ops::Deref for TransitionId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<TransitionId> for ::std::string::String {
    fn from(value: TransitionId) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for TransitionId {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///Where an answer came from that a person typed in the agent's own terminal, and what they typed there. The agent named the prompts, and flume read each one's words from the agent's conversation on that computer. It names nobody, since nobody can tell who sat at the keys, and no member signed it. Nothing else of the terminal is kept.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct TypedAnswer {
    ///The computer whose terminal it was typed in, by its own name, or null where it gives none.
    pub host: NameOrNone,
    ///Each prompt that the answer was taken from, whole, in the order in which they were typed. The stage's deliverable counts from the first.
    pub prompts: ::std::vec::Vec<TypedPrompt>,
}
///One prompt that a person typed to an agent.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct TypedPrompt {
    ///Its words, with each secret and each path taken out.
    pub text: Text,
    ///When they sent it to the agent.
    pub typed_at: Time,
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
///What came of a submission or a base merge: it landed, it failed its checks, it conflicted, it was withdrawn, it was refused, or the merge queue holds no record of it any more.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum Verdict {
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
    #[serde(rename = "no_record")]
    NoRecord,
}
///What is known of an open wait changed.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.WaitChanged")]
pub struct WaitChanged {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///Why it still waits, or why it could not be read, or null.
    pub reason: TextOrNone,
    ///How many claims still wait, also those past the first 500. Or null for a wait on no review, and where the claims could not be read.
    pub unanswered_claim_count: IntOrNone,
    ///The first 500. The review's claims that still wait for an answer, each by its name and version. Empty for a wait on no review.
    pub unanswered_claims: ::std::vec::Vec<::std::string::String>,
    ///The wait, by its id.
    pub wait_id: WaitId,
}
///A wait ended. A wait on other work says by what.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.WaitEnded")]
pub struct WaitEnded {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///What became of the work, or null for a wait on something else.
    pub prerequisite_end: WorkEndOrNone,
    ///The entry of Boom's log that the review was taken at, or null for a wait on no review.
    pub review_end_boom_entry: IntOrNone,
    ///The wait, by its id.
    pub wait_id: WaitId,
}
///A wait's id: a UUID version 7, hyphenated and in lower case.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct WaitId(pub ::std::string::String);
impl ::std::ops::Deref for WaitId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<WaitId> for ::std::string::String {
    fn from(value: WaitId) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for WaitId {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///What a place waits on: a person; `answering_agent`, an agent that is to answer a question; `unreadable_agent`, an agent of which flume can't read something, so that flume neither finds it stuck nor ends it; `agent_still_running`, an agent that still runs after its run was closed; another work alone, which `prerequisite` names; the agent's own tasks; the places that still work on its branch; the merge queue; a person's review of claims; or the person who stopped the work and starts it again.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum WaitOn {
    #[serde(rename = "person")]
    Person,
    #[serde(rename = "answering_agent")]
    AnsweringAgent,
    #[serde(rename = "unreadable_agent")]
    UnreadableAgent,
    #[serde(rename = "agent_still_running")]
    AgentStillRunning,
    #[serde(rename = "prerequisite")]
    Prerequisite,
    #[serde(rename = "agent_tasks")]
    AgentTasks,
    #[serde(rename = "places_on_branch")]
    PlacesOnBranch,
    #[serde(rename = "merge_queue")]
    MergeQueue,
    #[serde(rename = "claims_review")]
    ClaimsReview,
    #[serde(rename = "restart_after_stop")]
    RestartAfterStop,
}
///A wait went past its time, and is reported once. `question_id`, `answerer` and `answerer_unknown_reason` say more of a wait on a person or on an answering agent. Each is null for a wait on anything else.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.WaitOverdue")]
pub struct WaitOverdue {
    ///Who is to answer, or null where nobody is known and for a wait on no person and no answering agent.
    pub answerer: AddressOrNone,
    ///Why nobody is known to answer, or null.
    pub answerer_unknown_reason: TextOrNone,
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The question that waits, or null where the wait belongs to none.
    pub question_id: QuestionIdOrNone,
    ///The wait, by its id.
    pub wait_id: WaitId,
}
///A place started to wait, on one person, one role, one other work or one other thing. A place that waits on three works has three waits. The writer sets `prerequisite` where `waiting_on` is `prerequisite`, and no other time, and gives `blocked_branch` as null where `waiting_on` is not `merge_queue`: the schema cannot say so.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.WaitStarted")]
pub struct WaitStarted {
    ///The first 500. The agent's own work that it waits for.
    pub agent_tasks: ::std::vec::Vec<OwnTask>,
    ///When it happened.
    pub at: Time,
    ///The move that it waits for, never `ask`, or null where no move is asked.
    pub awaited_move: MoveOrNone,
    ///The branch that the merge queue keeps back, the check, and the path in the repository that the check read, or null.
    pub blocked_branch: BlockedBranchOrNone,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The claims' origin whose review it waits for, or null.
    pub claims_origin: NameOrNone,
    ///The submissions that it conflicts with, as the merge queue names them.
    pub conflicting_submissions: ::std::vec::Vec<Entry>,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///What stops its merge, or null.
    pub merge_problem: MergeProblemOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The other work that it waits for, or null where it waits on something else.
    pub prerequisite: WorkOrNone,
    ///The question that a wait on a person or on an answering agent asks, or the one whose answer named the work; else null.
    pub question_id: QuestionIdOrNone,
    ///Why it waits, or null.
    pub reason: TextOrNone,
    ///The entry of Boom's log that the review of claims began at, or null for a wait on no review.
    pub review_start_boom_entry: IntOrNone,
    ///The run that waits, or null.
    pub run_id: RunIdOrNone,
    ///The stage that waits, or null where the whole place does.
    pub stage: StageOrNone,
    ///The wait, by its id.
    pub wait_id: WaitId,
    ///What it waits on.
    pub waiting_on: WaitOn,
    ///Since when it waits.
    pub waiting_since_at: Time,
}
///Words for a person to read, at most 8000 characters. They hold no secret, and no file's content.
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
///Other work that must come first: its name, with its repository and its place where they are known; and the channel or the installation where it must run, with how long it must run there. With neither, the work is done once it merged. The writer sets at most one of `channel` and `installation`, and `soak_time` only beside `installation`: the schema cannot say so.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Work {
    pub channel: NameOrNone,
    pub installation: NameOrNone,
    pub name: Name,
    pub place_id: PlaceIdOrNone,
    pub repository: RepositoryOrNone,
    pub soak_time: SoakTimeOrNone,
}
///A place's work is ready for the merge queue.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.WorkBecameReadyToSubmit")]
pub struct WorkBecameReadyToSubmit {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
}
///By what a wait on other work ended. `landed_revision` is the merged commit where the work merged, or the commit of its landing where it runs. `version` is the version that holds it, where it runs. Each is null for every other result. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct WorkEndOrNone(pub ::std::option::Option<WorkEndOrNoneInner>);
impl ::std::ops::Deref for WorkEndOrNone {
    type Target = ::std::option::Option<WorkEndOrNoneInner>;
    fn deref(&self) -> &::std::option::Option<WorkEndOrNoneInner> {
        &self.0
    }
}
impl ::std::convert::From<WorkEndOrNone> for ::std::option::Option<WorkEndOrNoneInner> {
    fn from(value: WorkEndOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<WorkEndOrNoneInner>> for WorkEndOrNone {
    fn from(value: ::std::option::Option<WorkEndOrNoneInner>) -> Self {
        Self(value)
    }
}
///By what a wait on other work ended. `landed_revision` is the merged commit where the work merged, or the commit of its landing where it runs. `version` is the version that holds it, where it runs. Each is null for every other result. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct WorkEndOrNoneInner {
    pub landed_revision: RevisionOrNone,
    pub outcome: WorkResult,
    pub version: NameOrNone,
}
///Other work that must come first: its name, with its repository and its place where they are known; and the channel or the installation where it must run, with how long it must run there. With neither, the work is done once it merged. The writer sets at most one of `channel` and `installation`, and `soak_time` only beside `installation`: the schema cannot say so. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct WorkOrNone(pub ::std::option::Option<WorkOrNoneInner>);
impl ::std::ops::Deref for WorkOrNone {
    type Target = ::std::option::Option<WorkOrNoneInner>;
    fn deref(&self) -> &::std::option::Option<WorkOrNoneInner> {
        &self.0
    }
}
impl ::std::convert::From<WorkOrNone> for ::std::option::Option<WorkOrNoneInner> {
    fn from(value: WorkOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<WorkOrNoneInner>> for WorkOrNone {
    fn from(value: ::std::option::Option<WorkOrNoneInner>) -> Self {
        Self(value)
    }
}
///Other work that must come first: its name, with its repository and its place where they are known; and the channel or the installation where it must run, with how long it must run there. With neither, the work is done once it merged. The writer sets at most one of `channel` and `installation`, and `soak_time` only beside `installation`: the schema cannot say so. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct WorkOrNoneInner {
    pub channel: NameOrNone,
    pub installation: NameOrNone,
    pub name: Name,
    pub place_id: PlaceIdOrNone,
    pub repository: RepositoryOrNone,
    pub soak_time: SoakTimeOrNone,
}
///What became of the work: it merged, it runs where the wait asks, it was dropped, it was sent back, its wait closed a circle of waits, or a newer answer replaced the wait.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum WorkResult {
    #[serde(rename = "merged")]
    Merged,
    #[serde(rename = "runs")]
    Runs,
    #[serde(rename = "dropped")]
    Dropped,
    #[serde(rename = "sent_back")]
    SentBack,
    #[serde(rename = "circle")]
    Circle,
    #[serde(rename = "replaced")]
    Replaced,
}
///A place's work was sent back to be corrected.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.WorkSentBack")]
pub struct WorkSentBack {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///What is to be mended, or null.
    pub correction_needed: TextOrNone,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///What sent it back.
    pub sent_back_by: SentBackSource,
    ///How many times work was sent back in this place, submissions and found work together.
    pub sent_back_count: Int,
    ///The stage that works on it next, or null where the kind has none for it.
    pub stage: StageOrNone,
}
///A place's worktree stands on its branch, so stages can start in it. For a base place, which has no worktree, its branch.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.WorktreeCreated")]
pub struct WorktreeCreated {
    ///When it happened.
    pub at: Time,
    ///The call that made it.
    pub call_id: CallId,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
    ///The commit it was made at.
    pub revision: Revision,
}
///A place's worktree was removed. For a base place, which has no worktree, its branch.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.WorktreeRemoved")]
pub struct WorktreeRemoved {
    ///When it happened.
    pub at: Time,
    ///The call that removed it.
    pub call_id: CallId,
    ///The id of what caused the event: a request, a call, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.
    pub launch_id: LaunchIdOrNone,
    ///The number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease_number: LeaseNumberOrNone,
    ///The place, by its id in flume's store.
    pub place_id: PlaceId,
}
///What one paragraph of a claim says after the answer.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Write {
    ///The claim, by its name alone.
    pub claim: ::std::string::String,
    ///The context of a claim that does not exist yet, by its name. Left out where the claim exists.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub context: ::std::option::Option<::std::string::String>,
    ///The paragraph of the claim that the words replace, or that they are, from 1.
    pub paragraph: i64,
    ///The paragraph's words, whole, in Markdown as Boom keeps a claim's body.
    pub words: QuestionWords,
}
impl ::livestore_schema::SchemaType for AccountSourceOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ::std::string::String,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for AccountWhy {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "usage_limit_reached",
            "usage_threshold_passed",
            "agent_limit_reached",
        ])
    }
}
impl ::livestore_schema::SchemaType for Address {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for AddressOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ::std::string::String,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Advice {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("option", <PartId as ::livestore_schema::SchemaType>::schema()),
            ("why", <QuestionWords as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for AmendmentId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for AmendmentReceivedBy {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["message", "prompt"])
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
impl ::livestore_schema::SchemaType for AnswerAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["message", "retry"])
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
impl ::livestore_schema::SchemaType for AnswerKind {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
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
impl ::livestore_schema::SchemaType for BaseSource {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "merge_queue",
            "origin",
            "no_origin",
            "origin_lacks",
        ])
    }
}
impl ::livestore_schema::SchemaType for Binding {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("change", <NameOrNone as ::livestore_schema::SchemaType>::schema()),
            ("claims", <NameOrNone as ::livestore_schema::SchemaType>::schema()),
            ("merge_queue", <NameOrNone as ::livestore_schema::SchemaType>::schema()),
            ("place", <NameOrNone as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for BlockedBranchOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            BlockedBranchOrNoneInner,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for BlockedBranchOrNoneInner {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("branch", <Branch as ::livestore_schema::SchemaType>::schema()),
            (
                "check",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("path", <Text as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Bool {
    fn schema() -> ::livestore_schema::ValueSchema {
        <bool as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for BoolOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<bool> as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Branch {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for BranchOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ::std::string::String,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for CallId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for CallOutcome {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "done",
            "failed",
            "timed_out",
            "not_started",
        ])
    }
}
impl ::livestore_schema::SchemaType for CallType {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "create_worktree",
            "run_setup",
            "open_agent",
            "close_agent",
            "send_message",
            "end_processes",
            "submit",
            "withdraw",
            "merge_base_branch",
            "open_branch",
            "close_branch",
            "move_checkout",
            "launch_place",
            "wake_role",
            "remove_worktree",
            "save_work",
            "remove_saved_work",
        ])
    }
}
impl ::livestore_schema::SchemaType for CarryCause {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "usage_limit_reached",
            "lost",
            "hibernated",
        ])
    }
}
impl ::livestore_schema::SchemaType for CarryOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            CarryOrNoneInner,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for CarryOrNoneInner {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "carry_failure_reason",
                <TextOrNone as ::livestore_schema::SchemaType>::schema(),
            ),
            ("conversation_carried", <Bool as ::livestore_schema::SchemaType>::schema()),
            ("reason", <CarryCause as ::livestore_schema::SchemaType>::schema()),
            ("resume_number", <Int as ::livestore_schema::SchemaType>::schema()),
            (
                "resumed_by",
                <ResumedByOrNone as ::livestore_schema::SchemaType>::schema(),
            ),
            ("run_id", <RunId as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for CauseId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for ClosedBy {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "time_ran_out",
            "stopped",
            "agent_ended",
            "account_limit_reached",
            "hibernated",
        ])
    }
}
impl ::livestore_schema::SchemaType for ControlIdOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ::std::string::String,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for ConversationOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ConversationOrNoneInner,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for ConversationOrNoneInner {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "carry_failure_reason",
                <TextOrNone as ::livestore_schema::SchemaType>::schema(),
            ),
            ("conversation_carried", <Bool as ::livestore_schema::SchemaType>::schema()),
            ("reason", <CarryCause as ::livestore_schema::SchemaType>::schema()),
            ("run_number", <Count as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Count {
    fn schema() -> ::livestore_schema::ValueSchema {
        <i64 as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for CountedOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            CountedOrNoneInner,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for CountedOrNoneInner {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("boom_entry", <IntOrNone as ::livestore_schema::SchemaType>::schema()),
            (
                "boom_entry_unread_reason",
                <TextOrNone as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "branch_head",
                <RevisionOrNone as ::livestore_schema::SchemaType>::schema(),
            ),
            ("recorded_item_count", <Int as ::livestore_schema::SchemaType>::schema()),
            ("run_number", <Count as ::livestore_schema::SchemaType>::schema()),
            ("started_at", <Time as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Counter {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("name", <Name as ::livestore_schema::SchemaType>::schema()),
            ("value", <Int as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for DeclaredBy {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "launch",
            "repository",
            "flume",
            "host",
        ])
    }
}
impl ::livestore_schema::SchemaType for EndKeyOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ::std::string::String,
        > as ::livestore_schema::SchemaType>::schema()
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
impl ::livestore_schema::SchemaType for Entry {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("branch", <BranchOrNone as ::livestore_schema::SchemaType>::schema()),
            ("id", <EntryId as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for EntryId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for EntryIdOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ::std::string::String,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for File {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for FileOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ::std::string::String,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for FinishRequestedClose {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("boom_entry", <i64 as ::livestore_schema::SchemaType>::schema()),
            ("runs_later_stages", <Bool as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for FixCause {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "base_revision",
                <RevisionOrNone as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "branch_head",
                <RevisionOrNone as ::livestore_schema::SchemaType>::schema(),
            ),
            ("kind", <FixCauseKind as ::livestore_schema::SchemaType>::schema()),
            (
                "merge_queue_number",
                <EntryIdOrNone as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for FixCauseKind {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "forecast",
            "submission_failed",
            "submission_conflicted",
            "base_merge_conflicted",
            "base_merge_failed",
        ])
    }
}
impl ::livestore_schema::SchemaType for FixOutcome {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["landed", "dropped", "refused"])
    }
}
impl ::livestore_schema::SchemaType for FixRefOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            FixRefOrNoneInner,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for FixRefOrNoneInner {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("cause", <FixCause as ::livestore_schema::SchemaType>::schema()),
            ("fix_number", <Int as ::livestore_schema::SchemaType>::schema()),
            ("place_id", <PlaceId as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Forecast {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["clear", "conflict"])
    }
}
impl ::livestore_schema::SchemaType for HibernatedBy {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "idle",
            "caller",
            "kept_open",
            "claims_review",
        ])
    }
}
impl ::livestore_schema::SchemaType for HibernatedByOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ::std::string::String,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Int {
    fn schema() -> ::livestore_schema::ValueSchema {
        <i64 as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for IntOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<i64> as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for IntentOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            IntentOrNoneInner,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for IntentOrNoneInner {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("digest", <FileOrNone as ::livestore_schema::SchemaType>::schema()),
            ("name", <Name as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Kind {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for KindOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ::std::string::String,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for KindSource {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("hash", <FileOrNone as ::livestore_schema::SchemaType>::schema()),
            ("identity", <Kind as ::livestore_schema::SchemaType>::schema()),
            ("revision", <RevisionOrNone as ::livestore_schema::SchemaType>::schema()),
            ("source", <Name as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for LabelSourceOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ::std::string::String,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for LandingOf {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["submission", "base_merge"])
    }
}
impl ::livestore_schema::SchemaType for LaunchDeclinedReason {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "repository",
            "kind",
            "stream",
            "blocked",
            "room",
        ])
    }
}
impl ::livestore_schema::SchemaType for LaunchId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for LaunchIdOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ::std::string::String,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for LaunchOfferedSaved {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("head", <Revision as ::livestore_schema::SchemaType>::schema()),
            ("launch_id", <LaunchId as ::livestore_schema::SchemaType>::schema()),
            ("lease_number", <LeaseNumber as ::livestore_schema::SchemaType>::schema()),
            (
                "stage",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for LeaseNumber {
    fn schema() -> ::livestore_schema::ValueSchema {
        <i64 as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for LeaseNumberOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<i64> as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for MemberMessageSentEnvelope {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "payload",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "payloadType",
                <MemberMessageSentEnvelopePayloadType as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "signatures",
                <::std::vec::Vec<
                    MemberMessageSentEnvelopeSignaturesItem,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for MemberMessageSentEnvelopePayloadType {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["application/vnd.in-toto+json"])
    }
}
impl ::livestore_schema::SchemaType for MemberMessageSentEnvelopeSignaturesItem {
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
impl ::livestore_schema::SchemaType for MergeProblemOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            MergeProblemOrNoneInner,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for MergeProblemOrNoneInner {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "base_revision",
                <RevisionOrNone as ::livestore_schema::SchemaType>::schema(),
            ),
            ("cause", <FixCause as ::livestore_schema::SchemaType>::schema()),
            (
                "conflicting_paths_file",
                <FileOrNone as ::livestore_schema::SchemaType>::schema(),
            ),
            ("queue_branch", <Branch as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for MessageId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Move {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["answer", "retry", "drop", "ask"])
    }
}
impl ::livestore_schema::SchemaType for MoveId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for MoveOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ::std::string::String,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Name {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for NameOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ::std::string::String,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for NeedsOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ::std::string::String,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for NotesRefOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            NotesRefOrNoneInner,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for NotesRefOrNoneInner {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("claims_origin", <Name as ::livestore_schema::SchemaType>::schema()),
            ("entry", <Int as ::livestore_schema::SchemaType>::schema()),
            ("note_count", <Int as ::livestore_schema::SchemaType>::schema()),
            ("place_id", <PlaceId as ::livestore_schema::SchemaType>::schema()),
            ("place_name_stem", <Name as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for OnlyIf {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("option", <PartId as ::livestore_schema::SchemaType>::schema()),
            ("question", <PartId as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Outcome {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "delivered",
            "ended_short",
            "finished",
            "lost",
            "never_begun",
            "failed",
        ])
    }
}
impl ::livestore_schema::SchemaType for OwnSettings {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["none", "passed", "refused"])
    }
}
impl ::livestore_schema::SchemaType for OwnTask {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("id", <Name as ::livestore_schema::SchemaType>::schema()),
            (
                "running_since_at",
                <TimeOrNone as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for PartId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for PlaceBranch {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for PlaceId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for PlaceIdOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ::std::string::String,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for PlannedWorkId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for PlannedWorkOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            PlannedWorkOrNoneInner,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for PlannedWorkOrNoneInner {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("work_id", <PlannedWorkId as ::livestore_schema::SchemaType>::schema()),
            ("work_type", <PlannedWorkType as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for PlannedWorkType {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["unit", "bolt"])
    }
}
impl ::livestore_schema::SchemaType for Priority {
    fn schema() -> ::livestore_schema::ValueSchema {
        <i64 as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for PrioritySource {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "launch",
            "offer",
            "origin",
            "role",
            "caller",
            "control",
        ])
    }
}
impl ::livestore_schema::SchemaType for PromotionPolicy {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["auto", "manual"])
    }
}
impl ::livestore_schema::SchemaType for Question {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "advice",
                <::std::option::Option<
                    Advice,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "answer",
                <::std::option::Option<
                    AnswerKind,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "draft",
                <::std::option::Option<
                    QuestionWords,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "id",
                <::std::option::Option<
                    PartId,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "least",
                <::std::option::Option<f64> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "long",
                <::std::option::Option<bool> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "most",
                <::std::option::Option<f64> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "only_if",
                <::std::option::Option<
                    OnlyIf,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "optional",
                <::std::option::Option<bool> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "options",
                <::std::vec::Vec<
                    QuestionOption,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "shows",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "start",
                <::std::option::Option<f64> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "steps",
                <::std::vec::Vec<
                    QuestionStep,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "suggestions",
                <::std::vec::Vec<Suggestion> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "takes",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "text",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "unit",
                <::std::option::Option<
                    QuestionWords,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "writes",
                <::std::vec::Vec<Write> as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for QuestionId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for QuestionIdOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ::std::string::String,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for QuestionKey {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for QuestionOption {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("detail", <QuestionWords as ::livestore_schema::SchemaType>::schema()),
            ("id", <PartId as ::livestore_schema::SchemaType>::schema()),
            ("label", <QuestionWords as ::livestore_schema::SchemaType>::schema()),
            (
                "shows",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "stakes",
                <::std::option::Option<
                    Stakes,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "writes",
                <::std::vec::Vec<Write> as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for QuestionStep {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "command",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("id", <PartId as ::livestore_schema::SchemaType>::schema()),
            (
                "link",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("text", <QuestionWords as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for QuestionWords {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for RecipientsFrom {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "launch",
            "environment",
            "session",
            "answerer",
            "standing",
            "base_place",
            "role_run",
            "place_agent",
        ])
    }
}
impl ::livestore_schema::SchemaType for RecipientsSource {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("address_source", <NameOrNone as ::livestore_schema::SchemaType>::schema()),
            (
                "source_kind",
                <RecipientsFrom as ::livestore_schema::SchemaType>::schema(),
            ),
            ("standing_agent", <NameOrNone as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for RegionState {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("entered_at", <Time as ::livestore_schema::SchemaType>::schema()),
            ("region", <Stage as ::livestore_schema::SchemaType>::schema()),
            ("state", <Stage as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for RegionStateOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            RegionStateOrNoneInner,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for RegionStateOrNoneInner {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("entered_at", <Time as ::livestore_schema::SchemaType>::schema()),
            ("region", <Stage as ::livestore_schema::SchemaType>::schema()),
            ("state", <Stage as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Reply {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("asked", <QuestionWords as ::livestore_schema::SchemaType>::schema()),
            ("words", <QuestionWords as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for RepositoryOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ::std::string::String,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for ResumedBy {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "caller",
            "message",
            "answer",
            "delivery",
            "claims_review",
        ])
    }
}
impl ::livestore_schema::SchemaType for ResumedByOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ::std::string::String,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for RetryTarget {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["stage", "submission"])
    }
}
impl ::livestore_schema::SchemaType for Revision {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for RevisionOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ::std::string::String,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for RunId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for RunIdOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ::std::string::String,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Said {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::vec::Vec<SaidItem> as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for SaidItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "signal",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "words",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for SelectorOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            SelectorOrNoneInner,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for SelectorOrNoneInner {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("kind", <KindOrNone as ::livestore_schema::SchemaType>::schema()),
            ("repository", <NameOrNone as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for SentBackSource {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "submission",
            "later_stage",
            "decision",
        ])
    }
}
impl ::livestore_schema::SchemaType for SessionSourceOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ::std::string::String,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Set {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "follows",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "questions",
                <::std::vec::Vec<Question> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "replies",
                <::std::vec::Vec<Reply> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "view",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for SetAside {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("inner", <Stage as ::livestore_schema::SchemaType>::schema()),
            ("region", <Stage as ::livestore_schema::SchemaType>::schema()),
            ("state", <Stage as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for SettingSource {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("setting", <Name as ::livestore_schema::SchemaType>::schema()),
            ("source", <Name as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for SettingsDifference {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("actual_mode", <NameOrNone as ::livestore_schema::SchemaType>::schema()),
            (
                "differing_variables",
                <::std::vec::Vec<Name> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "missing_variables",
                <::std::vec::Vec<Name> as ::livestore_schema::SchemaType>::schema(),
            ),
            ("process_differs", <Bool as ::livestore_schema::SchemaType>::schema()),
            ("program_differs", <Bool as ::livestore_schema::SchemaType>::schema()),
            ("session_differs", <Bool as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for SettingsDifferenceOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            SettingsDifferenceOrNoneInner,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for SettingsDifferenceOrNoneInner {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("actual_mode", <NameOrNone as ::livestore_schema::SchemaType>::schema()),
            (
                "differing_variables",
                <::std::vec::Vec<Name> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "missing_variables",
                <::std::vec::Vec<Name> as ::livestore_schema::SchemaType>::schema(),
            ),
            ("process_differs", <Bool as ::livestore_schema::SchemaType>::schema()),
            ("program_differs", <Bool as ::livestore_schema::SchemaType>::schema()),
            ("session_differs", <Bool as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for SoakTimeOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ::std::string::String,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Stage {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for StageOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ::std::string::String,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Stakes {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "kind",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("words", <QuestionWords as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for StreamSource {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "launch",
            "intent",
            "host_repository_kind",
            "host_repository",
            "host_kind",
            "drive",
            "default",
            "move",
        ])
    }
}
impl ::livestore_schema::SchemaType for Suggestion {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("from", <QuestionWords as ::livestore_schema::SchemaType>::schema()),
            ("text", <QuestionWords as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for TaskGroupOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            TaskGroupOrNoneInner,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for TaskGroupOrNoneInner {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("index", <Int as ::livestore_schema::SchemaType>::schema()),
            ("task_count", <Int as ::livestore_schema::SchemaType>::schema()),
            ("written_number", <NameOrNone as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Text {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("full_text_file", <FileOrNone as ::livestore_schema::SchemaType>::schema()),
            ("text", <Words as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for TextOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            TextOrNoneInner,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for TextOrNoneInner {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("full_text_file", <FileOrNone as ::livestore_schema::SchemaType>::schema()),
            ("text", <Words as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Time {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for TimeOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ::std::string::String,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Token {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for TransitionId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for TypedAnswer {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("host", <NameOrNone as ::livestore_schema::SchemaType>::schema()),
            (
                "prompts",
                <::std::vec::Vec<
                    TypedPrompt,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for TypedPrompt {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("text", <Text as ::livestore_schema::SchemaType>::schema()),
            ("typed_at", <Time as ::livestore_schema::SchemaType>::schema()),
        ])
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
impl ::livestore_schema::SchemaType for Verdict {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "landed",
            "failed",
            "conflict",
            "withdrawn",
            "refused",
            "no_record",
        ])
    }
}
impl ::livestore_schema::SchemaType for WaitId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for WaitOn {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "person",
            "answering_agent",
            "unreadable_agent",
            "agent_still_running",
            "prerequisite",
            "agent_tasks",
            "places_on_branch",
            "merge_queue",
            "claims_review",
            "restart_after_stop",
        ])
    }
}
impl ::livestore_schema::SchemaType for Words {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Work {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("channel", <NameOrNone as ::livestore_schema::SchemaType>::schema()),
            ("installation", <NameOrNone as ::livestore_schema::SchemaType>::schema()),
            ("name", <Name as ::livestore_schema::SchemaType>::schema()),
            ("place_id", <PlaceIdOrNone as ::livestore_schema::SchemaType>::schema()),
            (
                "repository",
                <RepositoryOrNone as ::livestore_schema::SchemaType>::schema(),
            ),
            ("soak_time", <SoakTimeOrNone as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for WorkEndOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            WorkEndOrNoneInner,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for WorkEndOrNoneInner {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "landed_revision",
                <RevisionOrNone as ::livestore_schema::SchemaType>::schema(),
            ),
            ("outcome", <WorkResult as ::livestore_schema::SchemaType>::schema()),
            ("version", <NameOrNone as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for WorkOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            WorkOrNoneInner,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for WorkOrNoneInner {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("channel", <NameOrNone as ::livestore_schema::SchemaType>::schema()),
            ("installation", <NameOrNone as ::livestore_schema::SchemaType>::schema()),
            ("name", <Name as ::livestore_schema::SchemaType>::schema()),
            ("place_id", <PlaceIdOrNone as ::livestore_schema::SchemaType>::schema()),
            (
                "repository",
                <RepositoryOrNone as ::livestore_schema::SchemaType>::schema(),
            ),
            ("soak_time", <SoakTimeOrNone as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for WorkResult {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "merged",
            "runs",
            "dropped",
            "sent_back",
            "circle",
            "replaced",
        ])
    }
}
impl ::livestore_schema::SchemaType for Write {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "claim",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "context",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("paragraph", <i64 as ::livestore_schema::SchemaType>::schema()),
            ("words", <QuestionWords as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 10,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"The definitions that version 10's events share. A question's set and its answers are word for word as `formats/questions` holds them. `<type>_or_none` is `<type>` or null.\",\n  \"$defs\": {\n    \"account_source_or_none\": {\n      \"description\": \"How flume chose the account: the program's affinity, the pool's strategy, or the conversation that the start carries. Or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^(affinity|strategy|conversation)$\"\n    },\n    \"account_why\": {\n      \"description\": \"Why the account changed: its usage limit was reached, its usage passed the threshold, or it runs as many agents as it may.\",\n      \"type\": \"string\",\n      \"enum\": [\"usage_limit_reached\", \"usage_threshold_passed\", \"agent_limit_reached\"]\n    },\n    \"call_id\": {\n      \"description\": \"A call's id: a UUID version 7, hyphenated and in lower case, which flume makes before the call starts.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"call_type\": {\n      \"description\": \"The type of a call to something outside flume: about a place's worktree, its setup, its agent, its terminal's branch, the merge queue, a checkout, a launch, a role's start, or a commit saved on the repository's remote.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"create_worktree\",\n        \"run_setup\",\n        \"open_agent\",\n        \"close_agent\",\n        \"send_message\",\n        \"end_processes\",\n        \"submit\",\n        \"withdraw\",\n        \"merge_base_branch\",\n        \"open_branch\",\n        \"close_branch\",\n        \"move_checkout\",\n        \"launch_place\",\n        \"wake_role\",\n        \"remove_worktree\",\n        \"save_work\",\n        \"remove_saved_work\"\n      ]\n    },\n    \"call_outcome\": {\n      \"description\": \"How a call ended: it was done, it failed, its time ran out, or it never started.\",\n      \"type\": \"string\",\n      \"enum\": [\"done\", \"failed\", \"timed_out\", \"not_started\"]\n    },\n    \"address\": {\n      \"description\": \"The address of a person, a role or another recipient, as flume's settings and deliveries spell it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"address_or_none\": {\n      \"description\": \"The address of a person, a role or another recipient, as flume's settings and deliveries spell it. Or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 200,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"answer_act\": {\n      \"description\": \"How an answer reached the agent: as a message to the agent that was kept open, or as a retry of its stage.\",\n      \"type\": \"string\",\n      \"enum\": [\"message\", \"retry\"]\n    },\n    \"base_source\": {\n      \"description\": \"Where a base's revision was read: the merge queue, the origin, the clone alone because it has no origin, or the clone because the origin lacks the branch.\",\n      \"type\": \"string\",\n      \"enum\": [\"merge_queue\", \"origin\", \"no_origin\", \"origin_lacks\"]\n    },\n    \"binding\": {\n      \"description\": \"The profiles that a repository binds for its place, its change, its merge queue and its claims, each null where it binds none.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"place\", \"change\", \"merge_queue\", \"claims\"],\n      \"properties\": {\n        \"place\": { \"$ref\": \"#/$defs/name_or_none\" },\n        \"change\": { \"$ref\": \"#/$defs/name_or_none\" },\n        \"merge_queue\": { \"$ref\": \"#/$defs/name_or_none\" },\n        \"claims\": { \"$ref\": \"#/$defs/name_or_none\" }\n      }\n    },\n    \"blocked_branch_or_none\": {\n      \"description\": \"A branch that the merge queue keeps back, the check, and the path in the repository that the check read. Or null.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"branch\", \"check\", \"path\"],\n      \"properties\": {\n        \"branch\": { \"$ref\": \"#/$defs/branch\" },\n        \"check\": {\n          \"description\": \"The check, as the repository's settings name it, such as `web:test` or `//web:test`.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 200,\n          \"pattern\": \"^[^\\\\r\\\\n]+$\"\n        },\n        \"path\": { \"$ref\": \"#/$defs/text\" }\n      }\n    },\n    \"bool\": {\n      \"description\": \"True or false.\",\n      \"type\": \"boolean\"\n    },\n    \"bool_or_none\": {\n      \"description\": \"True or false. Or null.\",\n      \"type\": [\"boolean\", \"null\"]\n    },\n    \"branch\": {\n      \"description\": \"A git branch's name.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 300,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"branch_or_none\": {\n      \"description\": \"A git branch's name. Or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 300,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"carry_or_none\": {\n      \"description\": \"What a stage's next start carries of an earlier run: the run and its resume, why the conversation moves on, whether it is carried, the words that say why not or null, and what resumed it or null. Or null.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\n        \"run_id\",\n        \"resume_number\",\n        \"reason\",\n        \"conversation_carried\",\n        \"carry_failure_reason\",\n        \"resumed_by\"\n      ],\n      \"properties\": {\n        \"run_id\": { \"$ref\": \"#/$defs/run_id\" },\n        \"resume_number\": { \"$ref\": \"#/$defs/int\" },\n        \"reason\": { \"$ref\": \"#/$defs/carry_cause\" },\n        \"conversation_carried\": { \"$ref\": \"#/$defs/bool\" },\n        \"carry_failure_reason\": { \"$ref\": \"#/$defs/text_or_none\" },\n        \"resumed_by\": { \"$ref\": \"#/$defs/resumed_by_or_none\" }\n      }\n    },\n    \"carry_cause\": {\n      \"description\": \"Why a conversation goes on in another start: its account reached its usage limit, its agent was lost, or it hibernated.\",\n      \"type\": \"string\",\n      \"enum\": [\"usage_limit_reached\", \"lost\", \"hibernated\"]\n    },\n    \"cause_id\": {\n      \"description\": \"The id of what caused an event.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"pattern\": \"^[A-Za-z0-9_-]+$\"\n    },\n    \"closed_by\": {\n      \"description\": \"Why an agent's session was closed: its time ran out, a caller stopped it, the agent ended, its account reached its limit, or it hibernated.\",\n      \"type\": \"string\",\n      \"enum\": [\"time_ran_out\", \"stopped\", \"agent_ended\", \"account_limit_reached\", \"hibernated\"]\n    },\n    \"merge_problem_or_none\": {\n      \"description\": \"What stops a base place's merge in the merge queue: the cause of the fix that it needs, the queue's branch, the revision it was judged onto or null, and the file of the paths in conflict or null. Or null.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"cause\", \"queue_branch\", \"base_revision\", \"conflicting_paths_file\"],\n      \"properties\": {\n        \"cause\": { \"$ref\": \"#/$defs/fix_cause\" },\n        \"queue_branch\": { \"$ref\": \"#/$defs/branch\" },\n        \"base_revision\": { \"$ref\": \"#/$defs/revision_or_none\" },\n        \"conflicting_paths_file\": { \"$ref\": \"#/$defs/file_or_none\" }\n      }\n    },\n    \"control_id_or_none\": {\n      \"description\": \"A live control's id, as version 1's `LiveControlAsked` gives it. Or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"pattern\": \"^[A-Za-z0-9_-]+$\"\n    },\n    \"conversation_or_none\": {\n      \"description\": \"The earlier run whose conversation a start goes on from: its number, why it goes on, whether it is carried, and the words that say why not, or null. Or null.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"run_number\", \"reason\", \"conversation_carried\", \"carry_failure_reason\"],\n      \"properties\": {\n        \"run_number\": { \"$ref\": \"#/$defs/count\" },\n        \"reason\": { \"$ref\": \"#/$defs/carry_cause\" },\n        \"conversation_carried\": { \"$ref\": \"#/$defs/bool\" },\n        \"carry_failure_reason\": { \"$ref\": \"#/$defs/text_or_none\" }\n      }\n    },\n    \"count\": {\n      \"description\": \"A whole number from 1.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"counted_or_none\": {\n      \"description\": \"The start that a stage's deliverable counts from: its run's number, its time, the branch's head then, or null where it could not be read or the place has no branch, the number of things recorded as made then, the entry of Boom's log then or null, and why that log could not be read then or null. Or null.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\n        \"run_number\",\n        \"started_at\",\n        \"branch_head\",\n        \"recorded_item_count\",\n        \"boom_entry\",\n        \"boom_entry_unread_reason\"\n      ],\n      \"properties\": {\n        \"run_number\": { \"$ref\": \"#/$defs/count\" },\n        \"started_at\": { \"$ref\": \"#/$defs/time\" },\n        \"branch_head\": { \"$ref\": \"#/$defs/revision_or_none\" },\n        \"recorded_item_count\": { \"$ref\": \"#/$defs/int\" },\n        \"boom_entry\": { \"$ref\": \"#/$defs/int_or_none\" },\n        \"boom_entry_unread_reason\": { \"$ref\": \"#/$defs/text_or_none\" }\n      }\n    },\n    \"counter\": {\n      \"description\": \"A statechart's counter: its name and its value.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"name\", \"value\"],\n      \"properties\": {\n        \"name\": { \"$ref\": \"#/$defs/name\" },\n        \"value\": { \"$ref\": \"#/$defs/int\" }\n      }\n    },\n    \"declared_by\": {\n      \"description\": \"What declared the place's kind: the launch, the repository, flume or the host.\",\n      \"type\": \"string\",\n      \"enum\": [\"launch\", \"repository\", \"flume\", \"host\"]\n    },\n    \"end_key_or_none\": {\n      \"description\": \"The key of the end that an answer names, as the end's delivery holds it. Or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 400,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"ended\": {\n      \"description\": \"Why a place's work ended: its submission landed, it was dropped, it was done, or its launch made no place.\",\n      \"type\": \"string\",\n      \"enum\": [\"landed\", \"dropped\", \"done\", \"refused\"]\n    },\n    \"entry\": {\n      \"description\": \"A submission in the merge queue: its number, and its branch or null.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"id\", \"branch\"],\n      \"properties\": {\n        \"id\": { \"$ref\": \"#/$defs/entry_id\" },\n        \"branch\": { \"$ref\": \"#/$defs/branch_or_none\" }\n      }\n    },\n    \"entry_id\": {\n      \"description\": \"The number that the merge queue gave a submission or a base merge.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"entry_id_or_none\": {\n      \"description\": \"The merge queue's id of an entry. Or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"file\": {\n      \"description\": \"The SHA-256 of a file that stays on the computer, as 64 hexadecimal digits.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"file_or_none\": {\n      \"description\": \"The SHA-256 of a file that stays on the computer, as 64 hexadecimal digits. Or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"fix_cause\": {\n      \"description\": \"Why a fix is needed: the kind of cause, and the head, the revision it was judged onto and the number that the merge queue gave the submission, each null where the cause has none.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"kind\", \"branch_head\", \"base_revision\", \"merge_queue_number\"],\n      \"properties\": {\n        \"kind\": { \"$ref\": \"#/$defs/fix_cause_kind\" },\n        \"branch_head\": { \"$ref\": \"#/$defs/revision_or_none\" },\n        \"base_revision\": { \"$ref\": \"#/$defs/revision_or_none\" },\n        \"merge_queue_number\": { \"$ref\": \"#/$defs/entry_id_or_none\" }\n      }\n    },\n    \"fix_cause_kind\": {\n      \"description\": \"What went wrong: a forecast conflict, a submission that failed or conflicted, or a base merge that conflicted or failed.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"forecast\",\n        \"submission_failed\",\n        \"submission_conflicted\",\n        \"base_merge_conflicted\",\n        \"base_merge_failed\"\n      ]\n    },\n    \"fix_outcome\": {\n      \"description\": \"How a fix ended: it landed, it was dropped, or its launch was refused.\",\n      \"type\": \"string\",\n      \"enum\": [\"landed\", \"dropped\", \"refused\"]\n    },\n    \"fix_ref_or_none\": {\n      \"description\": \"The base place that a fix is for, the fix's number there, and its cause. Or null.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"place_id\", \"fix_number\", \"cause\"],\n      \"properties\": {\n        \"place_id\": { \"$ref\": \"#/$defs/place_id\" },\n        \"fix_number\": { \"$ref\": \"#/$defs/int\" },\n        \"cause\": { \"$ref\": \"#/$defs/fix_cause\" }\n      }\n    },\n    \"forecast\": {\n      \"description\": \"Whether a branch would merge: clear, or in conflict.\",\n      \"type\": \"string\",\n      \"enum\": [\"clear\", \"conflict\"]\n    },\n    \"task_group_or_none\": {\n      \"description\": \"The task group that a repetition of a stage was given: its position from 0, its number as the tasks file writes it or null, and how many tasks it holds. Its title and its tasks are in the start's file. Or null.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"index\", \"written_number\", \"task_count\"],\n      \"properties\": {\n        \"index\": { \"$ref\": \"#/$defs/int\" },\n        \"written_number\": { \"$ref\": \"#/$defs/name_or_none\" },\n        \"task_count\": { \"$ref\": \"#/$defs/int\" }\n      }\n    },\n    \"hibernated_by\": {\n      \"description\": \"Why a conversation hibernated: it was idle, a caller asked, its kept-open time ran out, or it waits for a person's review of claims.\",\n      \"type\": \"string\",\n      \"enum\": [\"idle\", \"caller\", \"kept_open\", \"claims_review\"]\n    },\n    \"hibernated_by_or_none\": {\n      \"description\": \"Why a conversation hibernated: it was idle, a caller asked, its kept-open time ran out, or it waits for a person's review of claims. Or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^(idle|caller|kept_open|claims_review)$\"\n    },\n    \"int\": {\n      \"description\": \"A whole number from 0.\",\n      \"type\": \"integer\",\n      \"minimum\": 0,\n      \"maximum\": 9007199254740991\n    },\n    \"int_or_none\": {\n      \"description\": \"A whole number from 0. Or null.\",\n      \"type\": [\"integer\", \"null\"],\n      \"minimum\": 0,\n      \"maximum\": 9007199254740991\n    },\n    \"intent_or_none\": {\n      \"description\": \"The intent that a place serves: its name, and its digest. The SHA-256 of its document, or null where the launch gave a name alone. Or null.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"name\", \"digest\"],\n      \"properties\": {\n        \"name\": { \"$ref\": \"#/$defs/name\" },\n        \"digest\": { \"$ref\": \"#/$defs/file_or_none\" }\n      }\n    },\n    \"kind\": {\n      \"description\": \"A kind's identity as its source spells it, `<source>/<name>@<version>`, or a kind as a setting names it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 300,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"kind_or_none\": {\n      \"description\": \"A kind's identity as its source spells it, `<source>/<name>@<version>`, or a kind as a setting names it. Or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 300,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"kind_source\": {\n      \"description\": \"Where a kind was read: its identity, its source, the revision it was read at or null, and its hash or null.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"identity\", \"source\", \"revision\", \"hash\"],\n      \"properties\": {\n        \"identity\": { \"$ref\": \"#/$defs/kind\" },\n        \"source\": { \"$ref\": \"#/$defs/name\" },\n        \"revision\": { \"$ref\": \"#/$defs/revision_or_none\" },\n        \"hash\": { \"$ref\": \"#/$defs/file_or_none\" }\n      }\n    },\n    \"label_source_or_none\": {\n      \"description\": \"Which setting gave a label: the host's for the repository and the kind, the host's for the kind, the host's for the repository, or the kind's own. Or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^(host_repository_kind|host_kind|host_repository|kind)$\"\n    },\n    \"landing_of\": {\n      \"description\": \"What goes through the merge queue: the place's submission, or the merge of its base into its branch.\",\n      \"type\": \"string\",\n      \"enum\": [\"submission\", \"base_merge\"]\n    },\n    \"launch_id\": {\n      \"description\": \"A launch's id, as planning gives it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"pattern\": \"^[A-Za-z0-9_-]+$\"\n    },\n    \"launch_id_or_none\": {\n      \"description\": \"A launch's id, as planning gives it. Or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"pattern\": \"^[A-Za-z0-9_-]+$\"\n    },\n    \"lease_number\": {\n      \"description\": \"The number of a launch's lease, from 1.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"lease_number_or_none\": {\n      \"description\": \"The number of a launch's lease, from 1. Or null.\",\n      \"type\": [\"integer\", \"null\"],\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"move\": {\n      \"description\": \"A move on a place's question: answer it, retry the stage or the submission it waits on, drop the place, or ask something back in place of an answer. Version 10 has no hold.\",\n      \"type\": \"string\",\n      \"enum\": [\"answer\", \"retry\", \"drop\", \"ask\"]\n    },\n    \"move_or_none\": {\n      \"description\": \"A move on a place's question: answer it, retry the stage or the submission it waits on, drop the place, or ask something back in place of an answer. Version 10 has no hold. Or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^(answer|retry|drop|ask)$\"\n    },\n    \"message_id\": {\n      \"description\": \"The id of a member's message to an elaboration's agent: a UUID version 7, hyphenated and in lower case, which the member's page makes.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"said\": {\n      \"description\": \"The new words that a member hands on to an elaboration's agent, in the order that the card shows them, empty where there are none. The writer holds that no signal stands twice, since the form can't.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"signal\", \"words\"],\n        \"properties\": {\n          \"signal\": {\n            \"description\": \"The signal that holds the words, `<key>#<n>`.\",\n            \"type\": \"string\",\n            \"minLength\": 1\n          },\n          \"words\": {\n            \"description\": \"The signal's words.\",\n            \"type\": \"string\",\n            \"minLength\": 1\n          }\n        }\n      }\n    },\n    \"move_id\": {\n      \"description\": \"A member's move's id: a UUID version 7, hyphenated and in lower case, which the member's page makes when it makes the move.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"name\": {\n      \"description\": \"A name on one line that does not begin with `/`, so no absolute path is one.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"name_or_none\": {\n      \"description\": \"A name on one line that does not begin with `/`, so no absolute path is one. Or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 200,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"needs_or_none\": {\n      \"description\": \"Why an agent stopped short: it needs an answer, or it found work that is not its own. Or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^(needs_answer|found_work)$\"\n    },\n    \"notes_ref_or_none\": {\n      \"description\": \"The notes of a person that a place was launched for: the place whose proposal they are on, the claims' origin, the entry that sent them, how many they are, and the stem of the launched names. Or null.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"place_id\", \"claims_origin\", \"entry\", \"note_count\", \"place_name_stem\"],\n      \"properties\": {\n        \"place_id\": { \"$ref\": \"#/$defs/place_id\" },\n        \"claims_origin\": { \"$ref\": \"#/$defs/name\" },\n        \"entry\": { \"$ref\": \"#/$defs/int\" },\n        \"note_count\": { \"$ref\": \"#/$defs/int\" },\n        \"place_name_stem\": { \"$ref\": \"#/$defs/name\" }\n      }\n    },\n    \"outcome\": {\n      \"description\": \"How a run ended, in status's word for it: it delivered, it ended short, it finished, its agent was lost, its prompt was never begun, or its command failed.\",\n      \"type\": \"string\",\n      \"enum\": [\"delivered\", \"ended_short\", \"finished\", \"lost\", \"never_begun\", \"failed\"]\n    },\n    \"own_settings\": {\n      \"description\": \"Whether a program's own settings were passed to it: it has none, they were passed, or the program refused them.\",\n      \"type\": \"string\",\n      \"enum\": [\"none\", \"passed\", \"refused\"]\n    },\n    \"own_task\": {\n      \"description\": \"A piece of work that an agent runs on its own: its id, and since when or null. Its description is in the start's folder.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"id\", \"running_since_at\"],\n      \"properties\": {\n        \"id\": { \"$ref\": \"#/$defs/name\" },\n        \"running_since_at\": { \"$ref\": \"#/$defs/time_or_none\" }\n      }\n    },\n    \"place_branch\": {\n      \"description\": \"A place's branch, or empty for a standing role's place, which works on no branch of its own.\",\n      \"type\": \"string\",\n      \"maxLength\": 300,\n      \"pattern\": \"^([^/\\\\r\\\\n][^\\\\r\\\\n]*)?$\"\n    },\n    \"place_id\": {\n      \"description\": \"A place's id in flume's store: the 32 hexadecimal digits of its launch's trace.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"place_id_or_none\": {\n      \"description\": \"A place's id in flume's store: the 32 hexadecimal digits of its launch's trace. Or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"planned_work_or_none\": {\n      \"description\": \"A piece of work of the drive's plan: a unit or a bolt, by its type and the id that Rollway gives it. Or null.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"work_type\", \"work_id\"],\n      \"properties\": {\n        \"work_type\": { \"$ref\": \"#/$defs/planned_work_type\" },\n        \"work_id\": { \"$ref\": \"#/$defs/planned_work_id\" }\n      }\n    },\n    \"planned_work_id\": {\n      \"description\": \"The id that Rollway gives a unit or a bolt.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"planned_work_type\": {\n      \"description\": \"The type of a piece of work of the plan.\",\n      \"type\": \"string\",\n      \"enum\": [\"unit\", \"bolt\"]\n    },\n    \"priority\": {\n      \"description\": \"A place's priority. A higher priority starts first, and a priority may be below zero.\",\n      \"type\": \"integer\",\n      \"minimum\": -9007199254740991,\n      \"maximum\": 9007199254740991\n    },\n    \"priority_source\": {\n      \"description\": \"What gave a priority: the launch, the launch offer, the origin, the role, a caller's command, or a live control.\",\n      \"type\": \"string\",\n      \"enum\": [\"launch\", \"offer\", \"origin\", \"role\", \"caller\", \"control\"]\n    },\n    \"promotion_policy\": {\n      \"description\": \"Whether a submission merges once its required checks pass, `auto`, or also waits for an approval, `manual`.\",\n      \"type\": \"string\",\n      \"enum\": [\"auto\", \"manual\"]\n    },\n    \"question_id\": {\n      \"description\": \"A question's id: a UUID version 7, hyphenated and in lower case, which flume makes when it first asks the question and keeps for it.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"question_id_or_none\": {\n      \"description\": \"A question's id: a UUID version 7, hyphenated and in lower case, which flume makes when it first asks the question and keeps for it. Or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"question_key\": {\n      \"description\": \"A question's key: the same for the same question of a place however often flume reads it. A question asked again has a new one.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 400,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"recipients_from\": {\n      \"description\": \"Where a launch took its recipients from: the launch itself, its environment, its session, the answerer behind its stream, a standing agent, the base place of a fix, a role's run, or the agent of the place that launched it.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"launch\",\n        \"environment\",\n        \"session\",\n        \"answerer\",\n        \"standing\",\n        \"base_place\",\n        \"role_run\",\n        \"place_agent\"\n      ]\n    },\n    \"recipients_source\": {\n      \"description\": \"Where a launch took its recipients from, with the standing agent's name and the source that names the address, each null where it has none.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"source_kind\", \"standing_agent\", \"address_source\"],\n      \"properties\": {\n        \"source_kind\": { \"$ref\": \"#/$defs/recipients_from\" },\n        \"standing_agent\": { \"$ref\": \"#/$defs/name_or_none\" },\n        \"address_source\": { \"$ref\": \"#/$defs/name_or_none\" }\n      }\n    },\n    \"region_state\": {\n      \"description\": \"One region of a statechart: its name, the state it is in, and when it entered it.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"region\", \"state\", \"entered_at\"],\n      \"properties\": {\n        \"region\": { \"$ref\": \"#/$defs/stage\" },\n        \"state\": { \"$ref\": \"#/$defs/stage\" },\n        \"entered_at\": { \"$ref\": \"#/$defs/time\" }\n      }\n    },\n    \"region_state_or_none\": {\n      \"description\": \"One region of a statechart: its name, the state it is in, and when it entered it. Or null.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"region\", \"state\", \"entered_at\"],\n      \"properties\": {\n        \"region\": { \"$ref\": \"#/$defs/stage\" },\n        \"state\": { \"$ref\": \"#/$defs/stage\" },\n        \"entered_at\": { \"$ref\": \"#/$defs/time\" }\n      }\n    },\n    \"repository_or_none\": {\n      \"description\": \"A repository by its `owner/name` on its forge. Or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 200,\n      \"pattern\": \"^[A-Za-z0-9][A-Za-z0-9_.-]*/[A-Za-z0-9_.-]+$\"\n    },\n    \"resumed_by\": {\n      \"description\": \"What resumed a conversation: a caller, a message, an answer, an end's delivery, or a person's review of claims.\",\n      \"type\": \"string\",\n      \"enum\": [\"caller\", \"message\", \"answer\", \"delivery\", \"claims_review\"]\n    },\n    \"resumed_by_or_none\": {\n      \"description\": \"What resumed a conversation: a caller, a message, an answer, an end's delivery, or a person's review of claims. Or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^(caller|message|answer|delivery|claims_review)$\"\n    },\n    \"retry_target\": {\n      \"description\": \"What a retry starts again: a stage or the submission.\",\n      \"type\": \"string\",\n      \"enum\": [\"stage\", \"submission\"]\n    },\n    \"revision\": {\n      \"description\": \"A commit's full id, 40 or 64 hexadecimal digits.\",\n      \"type\": \"string\",\n      \"pattern\": \"^([0-9a-f]{40}|[0-9a-f]{64})$\"\n    },\n    \"revision_or_none\": {\n      \"description\": \"A commit's full id, 40 or 64 hexadecimal digits. Or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^([0-9a-f]{40}|[0-9a-f]{64})$\"\n    },\n    \"run_id\": {\n      \"description\": \"A run's id: a UUID version 7, hyphenated and in lower case, which the start makes before flume opens the run's agent.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"run_id_or_none\": {\n      \"description\": \"A run's id: a UUID version 7, hyphenated and in lower case, which the start makes before flume opens the run's agent. Or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"selector_or_none\": {\n      \"description\": \"Which places a stream's setting takes: those of a repository, of a kind, or of both, each null where it does not say. Or null.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"repository\", \"kind\"],\n      \"properties\": {\n        \"repository\": { \"$ref\": \"#/$defs/name_or_none\" },\n        \"kind\": { \"$ref\": \"#/$defs/kind_or_none\" }\n      }\n    },\n    \"sent_back_source\": {\n      \"description\": \"What sent work back: the submission, a later stage, or a decision.\",\n      \"type\": \"string\",\n      \"enum\": [\"submission\", \"later_stage\", \"decision\"]\n    },\n    \"session_source_or_none\": {\n      \"description\": \"What named the session that an agent opens in: the launch, the stream's setting for the stage or for the kind, the stream's own, the stream's name, the place's own, or the role. Or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^(launch|stream_stage|stream_kind|stream|stream_name|own|role)$\"\n    },\n    \"set_aside\": {\n      \"description\": \"A state that a region of a statechart left and can return to: the region, the inner region, and its state.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"region\", \"inner\", \"state\"],\n      \"properties\": {\n        \"region\": { \"$ref\": \"#/$defs/stage\" },\n        \"inner\": { \"$ref\": \"#/$defs/stage\" },\n        \"state\": { \"$ref\": \"#/$defs/stage\" }\n      }\n    },\n    \"setting_source\": {\n      \"description\": \"One setting of a start and the layer that gave it. Its value is never here.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"setting\", \"source\"],\n      \"properties\": {\n        \"setting\": { \"$ref\": \"#/$defs/name\" },\n        \"source\": { \"$ref\": \"#/$defs/name\" }\n      }\n    },\n    \"settings_difference\": {\n      \"description\": \"How an agent began otherwise than its start asked: the names of the variables that are missing or differ, whether its program, its session or its process differ, and the mode it began in or null. No value is here.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"missing_variables\",\n        \"differing_variables\",\n        \"program_differs\",\n        \"session_differs\",\n        \"process_differs\",\n        \"actual_mode\"\n      ],\n      \"properties\": {\n        \"missing_variables\": {\n          \"description\": \"The first 500. The names of the variables that are missing.\",\n          \"type\": \"array\",\n          \"maxItems\": 500,\n          \"items\": { \"$ref\": \"#/$defs/name\" }\n        },\n        \"differing_variables\": {\n          \"description\": \"The first 500. The names of the variables that differ.\",\n          \"type\": \"array\",\n          \"maxItems\": 500,\n          \"items\": { \"$ref\": \"#/$defs/name\" }\n        },\n        \"program_differs\": { \"$ref\": \"#/$defs/bool\" },\n        \"session_differs\": { \"$ref\": \"#/$defs/bool\" },\n        \"process_differs\": { \"$ref\": \"#/$defs/bool\" },\n        \"actual_mode\": { \"$ref\": \"#/$defs/name_or_none\" }\n      }\n    },\n    \"settings_difference_or_none\": {\n      \"description\": \"How an agent began otherwise than its start asked: the names of the variables that are missing or differ, whether its program, its session or its process differ, and the mode it began in or null. No value is here. Or null.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\n        \"missing_variables\",\n        \"differing_variables\",\n        \"program_differs\",\n        \"session_differs\",\n        \"process_differs\",\n        \"actual_mode\"\n      ],\n      \"properties\": {\n        \"missing_variables\": {\n          \"description\": \"The first 500. The names of the variables that are missing.\",\n          \"type\": \"array\",\n          \"maxItems\": 500,\n          \"items\": { \"$ref\": \"#/$defs/name\" }\n        },\n        \"differing_variables\": {\n          \"description\": \"The first 500. The names of the variables that differ.\",\n          \"type\": \"array\",\n          \"maxItems\": 500,\n          \"items\": { \"$ref\": \"#/$defs/name\" }\n        },\n        \"program_differs\": { \"$ref\": \"#/$defs/bool\" },\n        \"session_differs\": { \"$ref\": \"#/$defs/bool\" },\n        \"process_differs\": { \"$ref\": \"#/$defs/bool\" },\n        \"actual_mode\": { \"$ref\": \"#/$defs/name_or_none\" }\n      }\n    },\n    \"soak_time_or_none\": {\n      \"description\": \"How long the work must run there first: a whole number and one unit, `s`, `m`, `h`, `d` or `w`. Or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 2,\n      \"maxLength\": 20,\n      \"pattern\": \"^[1-9][0-9]*[smhdw]$\"\n    },\n    \"stage\": {\n      \"description\": \"A stage's name, as its kind spells it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 400,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"stage_or_none\": {\n      \"description\": \"A stage's name, as its kind spells it. Or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 400,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"stream_source\": {\n      \"description\": \"What named a stream: the launch, the intent, a setting of the host for the repository and the kind, for the repository or for the kind, the drive, the default, or a move.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"launch\",\n        \"intent\",\n        \"host_repository_kind\",\n        \"host_repository\",\n        \"host_kind\",\n        \"drive\",\n        \"default\",\n        \"move\"\n      ]\n    },\n    \"text\": {\n      \"description\": \"Words with each secret and each path taken out. `full_text_file` is the SHA-256 of the whole text where the words differ from it, else null.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"text\", \"full_text_file\"],\n      \"properties\": {\n        \"text\": { \"$ref\": \"#/$defs/words\" },\n        \"full_text_file\": { \"$ref\": \"#/$defs/file_or_none\" }\n      }\n    },\n    \"text_or_none\": {\n      \"description\": \"Words with each secret and each path taken out. `full_text_file` is the SHA-256 of the whole text where the words differ from it, else null. Or null.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"text\", \"full_text_file\"],\n      \"properties\": {\n        \"text\": { \"$ref\": \"#/$defs/words\" },\n        \"full_text_file\": { \"$ref\": \"#/$defs/file_or_none\" }\n      }\n    },\n    \"time\": {\n      \"description\": \"A moment, in RFC 3339 in UTC.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"time_or_none\": {\n      \"description\": \"A moment, in RFC 3339 in UTC. Or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"format\": \"date-time\"\n    },\n    \"token\": {\n      \"description\": \"The random part of the keys of a place's deliveries. It opens nothing.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"transition_id\": {\n      \"description\": \"A transition's id.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 400,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"verdict\": {\n      \"description\": \"What came of a submission or a base merge: it landed, it failed its checks, it conflicted, it was withdrawn, it was refused, or the merge queue holds no record of it any more.\",\n      \"type\": \"string\",\n      \"enum\": [\"landed\", \"failed\", \"conflict\", \"withdrawn\", \"refused\", \"no_record\"]\n    },\n    \"wait_id\": {\n      \"description\": \"A wait's id: a UUID version 7, hyphenated and in lower case.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"wait_on\": {\n      \"description\": \"What a place waits on: a person; `answering_agent`, an agent that is to answer a question; `unreadable_agent`, an agent of which flume can't read something, so that flume neither finds it stuck nor ends it; `agent_still_running`, an agent that still runs after its run was closed; another work alone, which `prerequisite` names; the agent's own tasks; the places that still work on its branch; the merge queue; a person's review of claims; or the person who stopped the work and starts it again.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"person\",\n        \"answering_agent\",\n        \"unreadable_agent\",\n        \"agent_still_running\",\n        \"prerequisite\",\n        \"agent_tasks\",\n        \"places_on_branch\",\n        \"merge_queue\",\n        \"claims_review\",\n        \"restart_after_stop\"\n      ]\n    },\n    \"words\": {\n      \"description\": \"Words for a person to read, at most 8000 characters. They hold no secret, and no file's content.\",\n      \"type\": \"string\",\n      \"maxLength\": 8000\n    },\n    \"work\": {\n      \"description\": \"Other work that must come first: its name, with its repository and its place where they are known; and the channel or the installation where it must run, with how long it must run there. With neither, the work is done once it merged. The writer sets at most one of `channel` and `installation`, and `soak_time` only beside `installation`: the schema cannot say so.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"place_id\", \"repository\", \"name\", \"channel\", \"installation\", \"soak_time\"],\n      \"properties\": {\n        \"place_id\": { \"$ref\": \"#/$defs/place_id_or_none\" },\n        \"repository\": { \"$ref\": \"#/$defs/repository_or_none\" },\n        \"name\": { \"$ref\": \"#/$defs/name\" },\n        \"channel\": { \"$ref\": \"#/$defs/name_or_none\" },\n        \"installation\": { \"$ref\": \"#/$defs/name_or_none\" },\n        \"soak_time\": { \"$ref\": \"#/$defs/soak_time_or_none\" }\n      }\n    },\n    \"work_or_none\": {\n      \"description\": \"Other work that must come first: its name, with its repository and its place where they are known; and the channel or the installation where it must run, with how long it must run there. With neither, the work is done once it merged. The writer sets at most one of `channel` and `installation`, and `soak_time` only beside `installation`: the schema cannot say so. Or null.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"place_id\", \"repository\", \"name\", \"channel\", \"installation\", \"soak_time\"],\n      \"properties\": {\n        \"place_id\": { \"$ref\": \"#/$defs/place_id_or_none\" },\n        \"repository\": { \"$ref\": \"#/$defs/repository_or_none\" },\n        \"name\": { \"$ref\": \"#/$defs/name\" },\n        \"channel\": { \"$ref\": \"#/$defs/name_or_none\" },\n        \"installation\": { \"$ref\": \"#/$defs/name_or_none\" },\n        \"soak_time\": { \"$ref\": \"#/$defs/soak_time_or_none\" }\n      }\n    },\n    \"work_end_or_none\": {\n      \"description\": \"By what a wait on other work ended. `landed_revision` is the merged commit where the work merged, or the commit of its landing where it runs. `version` is the version that holds it, where it runs. Each is null for every other result. Or null.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"outcome\", \"landed_revision\", \"version\"],\n      \"properties\": {\n        \"outcome\": { \"$ref\": \"#/$defs/work_result\" },\n        \"landed_revision\": { \"$ref\": \"#/$defs/revision_or_none\" },\n        \"version\": { \"$ref\": \"#/$defs/name_or_none\" }\n      }\n    },\n    \"work_result\": {\n      \"description\": \"What became of the work: it merged, it runs where the wait asks, it was dropped, it was sent back, its wait closed a circle of waits, or a newer answer replaced the wait.\",\n      \"type\": \"string\",\n      \"enum\": [\"merged\", \"runs\", \"dropped\", \"sent_back\", \"circle\", \"replaced\"]\n    },\n    \"set\": {\n      \"description\": \"What an agent asks a person at once: one part or more, answered together. A set never changes under its question's id: a changed set is a new question.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"questions\"],\n      \"properties\": {\n        \"questions\": {\n          \"description\": \"The set's parts, in the order in which they are asked.\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"items\": { \"$ref\": \"#/$defs/question\" }\n        },\n        \"view\": {\n          \"description\": \"An artifact of the work, by its name there, such as mockups to pick from. It opens over the parts, and each part that it does not show stands below it.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 400\n        },\n        \"replies\": {\n          \"description\": \"What the person asked back about the question that this set asks again, and what the agent says to it. `replies` and `follows` stand together.\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"items\": { \"$ref\": \"#/$defs/reply\" }\n        },\n        \"follows\": {\n          \"description\": \"The question that this one asks again, by its id. The page takes what the person had picked there into this one.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 200\n        }\n      },\n      \"examples\": [\n        {\n          \"questions\": [\n            {\n              \"id\": \"who\",\n              \"text\": \"Who may give a refund over £500?\",\n              \"answer\": \"one\",\n              \"options\": [\n                {\n                  \"id\": \"second\",\n                  \"label\": \"A second person\",\n                  \"detail\": \"Anyone else on support says yes first.\",\n                  \"writes\": [\n                    {\n                      \"claim\": \"how-a-refund-is-given\",\n                      \"paragraph\": 1,\n                      \"words\": \"Support can refund any order up to £500. Above £500, a second person on support says yes first.\"\n                    }\n                  ]\n                },\n                {\n                  \"id\": \"lead\",\n                  \"label\": \"The team's lead\",\n                  \"detail\": \"The lead of support says yes first.\"\n                }\n              ],\n              \"advice\": {\n                \"option\": \"second\",\n                \"why\": \"A second person is there on each shift, and the lead is not.\"\n              }\n            }\n          ]\n        },\n        {\n          \"questions\": [\n            {\n              \"id\": \"days\",\n              \"text\": \"In which cases does a refund need a reason?\",\n              \"answer\": \"several\",\n              \"least\": 1,\n              \"most\": 2,\n              \"options\": [\n                {\n                  \"id\": \"late\",\n                  \"label\": \"A late refund\",\n                  \"detail\": \"More than 30 days after the order.\",\n                  \"writes\": [\n                    {\n                      \"claim\": \"a-late-refund-has-a-reason\",\n                      \"context\": \"refunds\",\n                      \"paragraph\": 1,\n                      \"words\": \"A refund more than 30 days after the order gives its reason.\"\n                    }\n                  ]\n                },\n                {\n                  \"id\": \"high\",\n                  \"label\": \"A high refund\",\n                  \"detail\": \"Above £500.\"\n                },\n                {\n                  \"id\": \"second\",\n                  \"label\": \"A second refund\",\n                  \"detail\": \"The order had one before.\"\n                }\n              ]\n            }\n          ]\n        },\n        {\n          \"questions\": [\n            {\n              \"id\": \"limit\",\n              \"text\": \"Up to which sum does support refund alone?\",\n              \"answer\": \"number\",\n              \"least\": 0,\n              \"most\": 1000,\n              \"unit\": \"pounds\",\n              \"start\": 500,\n              \"writes\": [\n                {\n                  \"claim\": \"how-a-refund-is-given\",\n                  \"paragraph\": 1,\n                  \"words\": \"Support can refund any order up to £{number}.\"\n                }\n              ]\n            }\n          ]\n        },\n        {\n          \"questions\": [\n            {\n              \"id\": \"told\",\n              \"text\": \"Is the customer told by mail?\",\n              \"answer\": \"one\",\n              \"options\": [\n                {\n                  \"id\": \"yes\",\n                  \"label\": \"By mail\",\n                  \"detail\": \"The mail goes out with the refund.\"\n                },\n                {\n                  \"id\": \"no\",\n                  \"label\": \"On the page alone\",\n                  \"detail\": \"The order's page says it.\"\n                }\n              ]\n            },\n            {\n              \"id\": \"from\",\n              \"text\": \"From which address does the mail come?\",\n              \"answer\": \"words\",\n              \"takes\": \"email\",\n              \"suggestions\": [\n                {\n                  \"text\": \"help@example.com\",\n                  \"from\": \"The footer of the shop's page\"\n                }\n              ],\n              \"only_if\": {\n                \"question\": \"told\",\n                \"option\": \"yes\"\n              }\n            },\n            {\n              \"id\": \"mail\",\n              \"text\": \"What does the mail say?\",\n              \"answer\": \"words\",\n              \"long\": true,\n              \"draft\": \"Your refund is on its way.\",\n              \"optional\": true,\n              \"only_if\": {\n                \"question\": \"told\",\n                \"option\": \"yes\"\n              }\n            }\n          ]\n        },\n        {\n          \"questions\": [\n            {\n              \"id\": \"page\",\n              \"text\": \"Which of the two pages do you want?\",\n              \"answer\": \"one\",\n              \"options\": [\n                {\n                  \"id\": \"a\",\n                  \"label\": \"The list\",\n                  \"detail\": \"Each refund on one line.\"\n                },\n                {\n                  \"id\": \"b\",\n                  \"label\": \"The cards\",\n                  \"detail\": \"Each refund on a card.\"\n                }\n              ]\n            }\n          ],\n          \"view\": \"refund-pages\"\n        },\n        {\n          \"questions\": [\n            {\n              \"text\": \"What is the street now?\"\n            }\n          ]\n        },\n        {\n          \"questions\": [\n            {\n              \"id\": \"mail\",\n              \"text\": \"Let the shop send mail from its own address.\",\n              \"answer\": \"steps\",\n              \"steps\": [\n                {\n                  \"id\": \"record\",\n                  \"text\": \"Add the record at the domain's page.\",\n                  \"link\": \"https://dns.example.com/records\"\n                },\n                {\n                  \"id\": \"check\",\n                  \"text\": \"Check that the record is there.\",\n                  \"command\": \"dig +short TXT mail.example.com\"\n                }\n              ]\n            }\n          ]\n        },\n        {\n          \"questions\": [\n            {\n              \"id\": \"old\",\n              \"text\": \"What becomes of the old orders?\",\n              \"shows\": \"old-orders\",\n              \"answer\": \"one\",\n              \"options\": [\n                {\n                  \"id\": \"keep\",\n                  \"label\": \"Keep them\",\n                  \"detail\": \"They stay where they are.\"\n                },\n                {\n                  \"id\": \"delete\",\n                  \"label\": \"Delete them\",\n                  \"detail\": \"Each order from before 2020 goes.\",\n                  \"shows\": \"orders-that-go\",\n                  \"stakes\": {\n                    \"kind\": \"permanent\",\n                    \"words\": \"Nobody can bring them back.\"\n                  }\n                }\n              ]\n            }\n          ],\n          \"replies\": [\n            {\n              \"asked\": \"How many orders are that old?\",\n              \"words\": \"There are 1,204, and none was opened this year.\"\n            }\n          ],\n          \"follows\": \"019b3e2a-5c00-7d10-8a21-3b4c5d6e7f80\"\n        }\n      ]\n    },\n    \"question\": {\n      \"description\": \"One part of a set. Its text alone is a whole question, answered in words. The writer holds what the form cannot refuse: either each part of a set has an `id`, no two the same, or none has; `answer` and `takes` are each a word of its list, and a misspelled one goes back to who wrote it; `answer` stands beside the fields that belong to it; `least` is not above `most`; no two steps have one `id`; and `advice` and `only_if` name an option that is there.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"text\"],\n      \"properties\": {\n        \"id\": {\n          \"description\": \"The part's name in its set, which its answer and another part's `only_if` name. Either each part of a set has one or none has.\",\n          \"$ref\": \"#/$defs/part_id\"\n        },\n        \"text\": {\n          \"description\": \"What is asked, in plain words. A page draws it as text, so a tag shows as it was written.\",\n          \"type\": \"string\",\n          \"minLength\": 1\n        },\n        \"shows\": {\n          \"description\": \"An artifact of the work that shows what the part asks about, by its name there, as `view` is.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 400\n        },\n        \"answer\": {\n          \"description\": \"How a person answers the part. A part without it is answered in words.\",\n          \"$ref\": \"#/$defs/answer_kind\"\n        },\n        \"optional\": {\n          \"description\": \"True where the part can stay empty.\",\n          \"type\": \"boolean\"\n        },\n        \"options\": {\n          \"description\": \"For `one` and `several`, what the person can pick. None is picked beforehand, and the person can always use their own words.\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"items\": { \"$ref\": \"#/$defs/question_option\" }\n        },\n        \"steps\": {\n          \"description\": \"For `steps`, what the person does, one step or more, in their order.\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"items\": { \"$ref\": \"#/$defs/question_step\" }\n        },\n        \"least\": {\n          \"description\": \"For `several`, the fewest options to pick. For `number`, the lowest number.\",\n          \"type\": \"number\"\n        },\n        \"most\": {\n          \"description\": \"For `several`, the most options to pick. For `number`, the highest number.\",\n          \"type\": \"number\"\n        },\n        \"takes\": {\n          \"description\": \"For `words`, what they are, in lowercase words joined by `_`: `email`, an email address, `link` or `date`. Any words where it is left out. The list can grow: a reader that does not know the word takes any words and checks nothing. The writer refuses a word that its list lacks, and names it.\",\n          \"type\": \"string\",\n          \"maxLength\": 64,\n          \"pattern\": \"^[a-z0-9]+(_[a-z0-9]+)*$\"\n        },\n        \"long\": {\n          \"description\": \"For `words`, true where the answer takes more than one line.\",\n          \"type\": \"boolean\"\n        },\n        \"draft\": {\n          \"description\": \"For `words`, a text that the person changes. It is no answer until they send it.\",\n          \"$ref\": \"#/$defs/question_words\"\n        },\n        \"suggestions\": {\n          \"description\": \"For `words`, texts that the person can take, each with where it was found.\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"items\": { \"$ref\": \"#/$defs/suggestion\" }\n        },\n        \"unit\": {\n          \"description\": \"For `number`, what is counted, such as `pounds` or `days`.\",\n          \"$ref\": \"#/$defs/question_words\"\n        },\n        \"start\": {\n          \"description\": \"For `number`, where the control stands at first. A number that the person did not set is no answer.\",\n          \"type\": \"number\"\n        },\n        \"only_if\": {\n          \"description\": \"The part is asked only once this option of another part is picked.\",\n          \"$ref\": \"#/$defs/only_if\"\n        },\n        \"writes\": {\n          \"description\": \"For `number`, what the design book holds after the answer. In its words, `{number}` stands where the number goes. The options of `one` and `several` each have their own.\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"items\": { \"$ref\": \"#/$defs/write\" }\n        },\n        \"advice\": {\n          \"description\": \"The option that the writer would pick, with its reason. It is marked, and never picked beforehand.\",\n          \"$ref\": \"#/$defs/advice\"\n        }\n      }\n    },\n    \"answer_kind\": {\n      \"description\": \"How a person answers a part, in lowercase words joined by `_`: `words`, in words, `one`, by one option, `several`, by several, `number`, by a number, or `steps`, by the steps that they did. Their own words are always possible. The list can grow: a reader that does not know the word shows the part's text and takes words, and shows each option that the part has as a line with its detail, to read and not to pick. It hides no part of the question for that, also none that waits on an option of this part, and the answer in own words counts. The writer refuses a word that its list lacks, and names it.\",\n      \"type\": \"string\",\n      \"maxLength\": 64,\n      \"pattern\": \"^[a-z0-9]+(_[a-z0-9]+)*$\"\n    },\n    \"question_option\": {\n      \"description\": \"One thing that the person can pick.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"id\", \"label\", \"detail\"],\n      \"properties\": {\n        \"id\": {\n          \"description\": \"The option's name in its part, which the answer holds.\",\n          \"$ref\": \"#/$defs/part_id\"\n        },\n        \"label\": {\n          \"description\": \"The option in a few words.\",\n          \"$ref\": \"#/$defs/question_words\"\n        },\n        \"detail\": {\n          \"description\": \"What picking it means, in one line.\",\n          \"$ref\": \"#/$defs/question_words\"\n        },\n        \"shows\": {\n          \"description\": \"An artifact of the work that shows the option, by its name there, as `view` is.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 400\n        },\n        \"stakes\": {\n          \"description\": \"What is at stake where the person picks this. The page then asks for a second press.\",\n          \"$ref\": \"#/$defs/stakes\"\n        },\n        \"writes\": {\n          \"description\": \"What the design book holds once the person picks this. Left out where the words come after the answer.\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"items\": { \"$ref\": \"#/$defs/write\" }\n        }\n      }\n    },\n    \"stakes\": {\n      \"description\": \"What is at stake with an option.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"kind\", \"words\"],\n      \"properties\": {\n        \"kind\": {\n          \"description\": \"What kind it is, in lowercase words joined by `_`: `spends`, it spends money, `permanent`, it can't be undone, or `public`, others see it. The list can grow: a reader that does not know the word shows the words and asks for the second press all the same.\",\n          \"type\": \"string\",\n          \"maxLength\": 64,\n          \"pattern\": \"^[a-z0-9]+(_[a-z0-9]+)*$\"\n        },\n        \"words\": {\n          \"description\": \"What is at stake, in plain words.\",\n          \"$ref\": \"#/$defs/question_words\"\n        }\n      }\n    },\n    \"question_step\": {\n      \"description\": \"One step that the person does.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"id\", \"text\"],\n      \"properties\": {\n        \"id\": {\n          \"description\": \"The step's name in its part, which the answer holds.\",\n          \"$ref\": \"#/$defs/part_id\"\n        },\n        \"text\": {\n          \"description\": \"What to do, in plain words.\",\n          \"$ref\": \"#/$defs/question_words\"\n        },\n        \"link\": {\n          \"description\": \"The page where the person does it.\",\n          \"type\": \"string\",\n          \"pattern\": \"^https://\"\n        },\n        \"command\": {\n          \"description\": \"The command that the person runs, in one line.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"pattern\": \"^[^\\\\r\\\\n]+$\"\n        }\n      }\n    },\n    \"reply\": {\n      \"description\": \"What the person asked back, and what the agent says to it.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"asked\", \"words\"],\n      \"properties\": {\n        \"asked\": {\n          \"description\": \"What the person asked, in their words.\",\n          \"$ref\": \"#/$defs/question_words\"\n        },\n        \"words\": {\n          \"description\": \"What the agent says to it.\",\n          \"$ref\": \"#/$defs/question_words\"\n        }\n      }\n    },\n    \"write\": {\n      \"description\": \"What one paragraph of a claim says after the answer.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"claim\", \"paragraph\", \"words\"],\n      \"properties\": {\n        \"claim\": {\n          \"description\": \"The claim, by its name alone.\",\n          \"type\": \"string\",\n          \"maxLength\": 200,\n          \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n        },\n        \"context\": {\n          \"description\": \"The context of a claim that does not exist yet, by its name. Left out where the claim exists.\",\n          \"type\": \"string\",\n          \"maxLength\": 200,\n          \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n        },\n        \"paragraph\": {\n          \"description\": \"The paragraph of the claim that the words replace, or that they are, from 1.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"words\": {\n          \"description\": \"The paragraph's words, whole, in Markdown as Boom keeps a claim's body.\",\n          \"$ref\": \"#/$defs/question_words\"\n        }\n      }\n    },\n    \"advice\": {\n      \"description\": \"The option that the writer would pick, and why.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"option\", \"why\"],\n      \"properties\": {\n        \"option\": {\n          \"description\": \"The option, by its `id`.\",\n          \"$ref\": \"#/$defs/part_id\"\n        },\n        \"why\": {\n          \"description\": \"The reason, in plain words.\",\n          \"$ref\": \"#/$defs/question_words\"\n        }\n      }\n    },\n    \"suggestion\": {\n      \"description\": \"A text that the person can take.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"text\", \"from\"],\n      \"properties\": {\n        \"text\": {\n          \"description\": \"The text.\",\n          \"$ref\": \"#/$defs/question_words\"\n        },\n        \"from\": {\n          \"description\": \"Where it was found.\",\n          \"$ref\": \"#/$defs/question_words\"\n        }\n      }\n    },\n    \"only_if\": {\n      \"description\": \"What must be picked before a part is asked.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"question\", \"option\"],\n      \"properties\": {\n        \"question\": {\n          \"description\": \"The other part of the same set, by its `id`.\",\n          \"$ref\": \"#/$defs/part_id\"\n        },\n        \"option\": {\n          \"description\": \"The option of that part, by its `id`.\",\n          \"$ref\": \"#/$defs/part_id\"\n        }\n      }\n    },\n    \"part_id\": {\n      \"description\": \"A part's or an option's name: lowercase letters `a` to `z` and digits, in words joined by one hyphen, 64 characters at most.\",\n      \"type\": \"string\",\n      \"maxLength\": 64,\n      \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n    },\n    \"question_words\": {\n      \"description\": \"Words for a person to read, as plain text. A page draws them as text, so a tag shows as it was written.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"answers\": {\n      \"description\": \"A person's answer to a set, whole: what they gave for each part, by the part's `id`. A part with no `id` answers under its place in the set, from 1, so a question with its text alone answers under `1`. A part that they left empty has no entry.\",\n      \"type\": \"object\",\n      \"additionalProperties\": { \"$ref\": \"#/$defs/answer\" },\n      \"examples\": [\n        {\n          \"who\": {\n            \"options\": [\"second\"]\n          }\n        },\n        {\n          \"days\": {\n            \"options\": [\"late\", \"high\"],\n            \"words\": \"And each one to another card.\"\n          }\n        },\n        {\n          \"limit\": {\n            \"number\": 300\n          }\n        },\n        {\n          \"told\": {\n            \"options\": [\"yes\"]\n          },\n          \"from\": {\n            \"words\": \"help@example.com\"\n          }\n        },\n        {\n          \"1\": {\n            \"words\": \"12 Mill Lane\"\n          }\n        },\n        {\n          \"mail\": {\n            \"steps\": [\"record\", \"check\"]\n          }\n        },\n        {\n          \"mail\": {\n            \"steps\": [\"record\"],\n            \"failed\": \"check\",\n            \"words\": \"It prints nothing.\",\n            \"files\": [\n              {\n                \"name\": \"terminal.png\",\n                \"type\": \"image/png\",\n                \"size\": 48213,\n                \"sha256\": \"f0a356b6204944badade9ae8f331aa676fde0bdf5ba754b2a563cde6317edeea\"\n              }\n            ]\n          }\n        }\n      ]\n    },\n    \"answer\": {\n      \"description\": \"What the person gave for one part: options, a number, the steps that they did or words, and words and files beside any of them. The writer holds what the form cannot refuse: no step stands twice, `words` stands beside `failed`, and a whole answer has 4 files at most.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"properties\": {\n        \"options\": {\n          \"description\": \"Each option that they picked, by its `id`.\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"items\": { \"$ref\": \"#/$defs/part_id\" }\n        },\n        \"number\": {\n          \"description\": \"The number that they set. Left out where they set none.\",\n          \"type\": \"number\"\n        },\n        \"words\": {\n          \"description\": \"Their own words, at most 8,000 characters. A member or a team that they mention stands as `<@`, its id and `>`.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 8000\n        },\n        \"steps\": {\n          \"description\": \"For `steps`, each step that is done, by its `id`, no two the same.\",\n          \"type\": \"array\",\n          \"items\": { \"$ref\": \"#/$defs/part_id\" }\n        },\n        \"failed\": {\n          \"description\": \"The step that did not work, by its `id`. `words` stands beside it and says what happened.\",\n          \"$ref\": \"#/$defs/part_id\"\n        },\n        \"files\": {\n          \"description\": \"The files that the person gave, 1 to 4.\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"maxItems\": 4,\n          \"items\": { \"$ref\": \"#/$defs/answer_file\" }\n        }\n      }\n    },\n    \"answer_file\": {\n      \"description\": \"A file that the person gave with their answer, by its name, its type, its size and its digest. The file itself stands elsewhere.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"name\", \"type\", \"size\", \"sha256\"],\n      \"properties\": {\n        \"name\": {\n          \"description\": \"The file's name, with no folder.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 200,\n          \"pattern\": \"^[^/]+$\"\n        },\n        \"type\": {\n          \"description\": \"The file's media type, such as `image/png`.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 200,\n          \"pattern\": \"^[^/\\\\s]+/[^/\\\\s]+$\"\n        },\n        \"size\": {\n          \"description\": \"The file's size, in bytes.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 10485760\n        },\n        \"sha256\": {\n          \"description\": \"The SHA-256 of the file's bytes, in 64 lowercase hexadecimal digits.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[0-9a-f]{64}$\"\n        }\n      }\n    },\n    \"typed_answer\": {\n      \"description\": \"Where an answer came from that a person typed in the agent's own terminal, and what they typed there. The agent named the prompts, and flume read each one's words from the agent's conversation on that computer. It names nobody, since nobody can tell who sat at the keys, and no member signed it. Nothing else of the terminal is kept.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"host\", \"prompts\"],\n      \"properties\": {\n        \"host\": {\n          \"$ref\": \"#/$defs/name_or_none\",\n          \"description\": \"The computer whose terminal it was typed in, by its own name, or null where it gives none.\"\n        },\n        \"prompts\": {\n          \"description\": \"Each prompt that the answer was taken from, whole, in the order in which they were typed. The stage's deliverable counts from the first.\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"maxItems\": 500,\n          \"items\": { \"$ref\": \"#/$defs/typed_prompt\" }\n        }\n      }\n    },\n    \"typed_prompt\": {\n      \"description\": \"One prompt that a person typed to an agent.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"text\", \"typed_at\"],\n      \"properties\": {\n        \"text\": {\n          \"$ref\": \"#/$defs/text\",\n          \"description\": \"Its words, with each secret and each path taken out.\"\n        },\n        \"typed_at\": {\n          \"$ref\": \"#/$defs/time\",\n          \"description\": \"When they sent it to the agent.\"\n        }\n      }\n    },\n    \"unit_amendment\": {\n      \"description\": \"An amendment to a unit whose work has started, whole: its id, the amendment of the same attempt that it follows, the planning run that made it or none, each claim that caused it with the version that this replaced, the unit's new words, and what to change. A claim's difference is between its two versions, whose words Boom keeps. What approves an amendment is the person's signed accept of each claim's newer version, so it carries no signature of its own.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"id\", \"follows\", \"made_by\", \"claims\", \"words\", \"change\"],\n      \"properties\": {\n        \"id\": {\n          \"description\": \"The amendment's id: 32 lowercase hexadecimal digits, made at random by the host that makes the amendment, and the same wherever the amendment is held.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[0-9a-f]{32}$\"\n        },\n        \"follows\": {\n          \"description\": \"The amendment before it for the same attempt, by its id, or null for the attempt's first. Of two that follow the same one, the first in the store's order goes on.\",\n          \"type\": [\"string\", \"null\"],\n          \"pattern\": \"^[0-9a-f]{32}$\"\n        },\n        \"made_by\": {\n          \"description\": \"The place of the planning run that made it, by its id in flume's store: the 32 lowercase hexadecimal digits of its launch's trace. It is null where a person at the computer gave the amendment through flume's own command, and the drive's broker refuses such a one.\",\n          \"type\": [\"string\", \"null\"],\n          \"pattern\": \"^[0-9a-f]{32}$\"\n        },\n        \"claims\": {\n          \"description\": \"Each claim whose newer version caused the amendment, with the version that the unit rested on: at least one.\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"items\": {\n            \"description\": \"A claim's newer version and the version that it replaced, directly or through the versions between.\",\n            \"type\": \"object\",\n            \"additionalProperties\": false,\n            \"required\": [\"claim\", \"replaces\"],\n            \"properties\": {\n              \"claim\": {\n                \"description\": \"The claim's newest version in force: its name in kebab case, `@` and its version, 12 lowercase hexadecimal digits.\",\n                \"type\": \"string\",\n                \"maxLength\": 300,\n                \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*@[0-9a-f]{12}$\"\n              },\n              \"replaces\": {\n                \"description\": \"The version that the unit rests on, by the plan or by the amendments handed over before this one, written as `claim` is.\",\n                \"type\": \"string\",\n                \"maxLength\": 300,\n                \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*@[0-9a-f]{12}$\"\n              }\n            }\n          }\n        },\n        \"words\": {\n          \"description\": \"The unit's new words, whole, in place of the words it had.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 8000\n        },\n        \"change\": {\n          \"description\": \"What to change in the work, in words for the unit's agent.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 8000\n        }\n      }\n    },\n    \"amendment_id\": {\n      \"description\": \"An amendment's id, of the form its own `id` has: 32 lowercase hexadecimal digits, the same wherever the amendment is held.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "AccountChanged",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A stage or a launch goes on under another account.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"x-skippable\": true,\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"stage\",\n    \"pool\",\n    \"from_account\",\n    \"to_account\",\n    \"reason\",\n    \"conversation_carried\",\n    \"usage_window\",\n    \"account_full_until_at\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"stage\": {\n      \"$ref\": \"shared.schema.json#/$defs/stage_or_none\",\n      \"description\": \"The stage whose work goes on, or null for a launch's next start.\"\n    },\n    \"pool\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The pool of accounts.\"\n    },\n    \"from_account\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The account before.\"\n    },\n    \"to_account\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The account from now on.\"\n    },\n    \"reason\": {\n      \"$ref\": \"shared.schema.json#/$defs/account_why\",\n      \"description\": \"Why it changed.\"\n    },\n    \"conversation_carried\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool_or_none\",\n      \"description\": \"Whether the conversation went with it. Null where there was no conversation.\"\n    },\n    \"usage_window\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The usage window that passed its threshold, or null.\"\n    },\n    \"account_full_until_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time_or_none\",\n      \"description\": \"When the account before has room again, or null where that is not known.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"stage\": \"code\",\n      \"pool\": \"work\",\n      \"from_account\": \"seat-1\",\n      \"to_account\": \"seat-2\",\n      \"reason\": \"usage_threshold_passed\",\n      \"conversation_carried\": true,\n      \"usage_window\": \"five_hour\",\n      \"account_full_until_at\": \"2026-12-25T14:00:00Z\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"stage\": null,\n      \"pool\": \"work\",\n      \"from_account\": \"seat-1\",\n      \"to_account\": \"seat-2\",\n      \"reason\": \"agent_limit_reached\",\n      \"conversation_carried\": null,\n      \"usage_window\": null,\n      \"account_full_until_at\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "AgentDialogClosed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run's agent no longer waits in a dialog.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place_id\", \"launch_id\", \"lease_number\", \"run_id\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "AgentDialogOpened",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run's agent waits in a dialog of its program. The dialog's words stay on the computer.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place_id\", \"launch_id\", \"lease_number\", \"run_id\", \"dialog_file\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"dialog_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file\",\n      \"description\": \"The SHA-256 of the file that holds the dialog's words.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"dialog_file\": \"5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "AgentOpened",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run's agent was opened in its terminal.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"call_id\",\n    \"run_id\",\n    \"resume_number\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"call_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/call_id\",\n      \"description\": \"The call that opened it.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"resume_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"Which resume of the run it was: 0 for its first session.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"call_id\": \"019b5401-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"resume_number\": 0,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "AgentStarted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run's agent said that it began.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place_id\", \"launch_id\", \"lease_number\", \"run_id\", \"resume_number\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"resume_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"Which resume of the run it was: 0 for its first session.\"\n    },\n    \"inbox\": {\n      \"type\": \"boolean\",\n      \"description\": \"Whether the agent's session had an inbox when it began, by which an answer reaches it with nothing typed in its terminal. Where it is false, an answer is typed there, which clears what somebody typed there and did not send. Left out for a command's run, which is no agent, and where an older Flume wrote the event: a reader then takes it as false.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"resume_number\": 0,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"resume_number\": 0,\n      \"inbox\": true,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"resume_number\": 1,\n      \"inbox\": false,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "AmendmentKept",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"An amendment that flume keeps with a place whose work has started, whole. A place's amendments are in the store's order, the order in which they came. An amendment that flume refuses is not kept, and has no event.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place_id\", \"launch_id\", \"lease_number\", \"amendment\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"amendment\": {\n      \"description\": \"The amendment that the place keeps, whole.\",\n      \"$ref\": \"shared.schema.json#/$defs/unit_amendment\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": \"lch-7034704878bf24b504bbad616e392bb4\",\n      \"lease_number\": 1,\n      \"amendment\": {\n        \"id\": \"6e1b9d3f5a7c4e2b8d0f6a1c3e5b7d92\",\n        \"follows\": null,\n        \"made_by\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n        \"claims\": [\n          {\n            \"claim\": \"an-exported-order-has-one-row-for-each-line@5f6a7b8c9d0e\",\n            \"replaces\": \"an-exported-order-has-one-row-for-each-line@0c1d2e3f4a5b\"\n          }\n        ],\n        \"words\": \"Write each order as one row for each line, and give each row the currency of its order.\",\n        \"change\": \"Add the column `currency` after the price. Leave the other columns as they are.\"\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-24T09:20:05Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"amendment\": {\n        \"id\": \"b4d8f2a6c0e39517d3f7a1b5c9e02468\",\n        \"follows\": \"6e1b9d3f5a7c4e2b8d0f6a1c3e5b7d92\",\n        \"made_by\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n        \"claims\": [\n          {\n            \"claim\": \"an-export-writes-each-time-in-utc@2b3c4d5e6f70\",\n            \"replaces\": \"an-export-writes-each-time-in-utc@91a2b3c4d5e6\"\n          },\n          {\n            \"claim\": \"an-exported-order-has-one-row-for-each-line@8e9f0a1b2c3d\",\n            \"replaces\": \"an-exported-order-has-one-row-for-each-line@5f6a7b8c9d0e\"\n          }\n        ],\n        \"words\": \"Write each order as one row for each line, give each row the currency of its order, and write each time in UTC. Leave out an order that has no line.\",\n        \"change\": \"Write the time of each order in UTC, with a `Z` at its end. Leave out an order that has no line.\"\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-24T09:30:05Z\"\n    }\n  ]\n}\n",
        ),
        (
            "AmendmentReceived",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"An agent of a place has an amendment that flume keeps with the place: the run whose agent has it, the amendment by its id, and how the agent came to have it. An amendment has one such event for each run whose agent has it, and none where no agent has it.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"run_id\",\n    \"amendment_id\",\n    \"by\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"description\": \"The run whose agent has it.\",\n      \"$ref\": \"shared.schema.json#/$defs/run_id\"\n    },\n    \"amendment_id\": {\n      \"description\": \"The amendment, by its id.\",\n      \"$ref\": \"shared.schema.json#/$defs/amendment_id\"\n    },\n    \"by\": {\n      \"description\": \"How the agent has it: `message`, the agent confirmed the message that carried it, or `prompt`, the agent started or resumed with it in its prompt.\",\n      \"type\": \"string\",\n      \"enum\": [\"message\", \"prompt\"]\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"description\": \"When the agent confirmed the message, or started or resumed with the amendment in its prompt.\",\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": \"lch-7034704878bf24b504bbad616e392bb4\",\n      \"lease_number\": 1,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"amendment_id\": \"6e1b9d3f5a7c4e2b8d0f6a1c3e5b7d92\",\n      \"by\": \"message\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-24T09:24:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": \"lch-7034704878bf24b504bbad616e392bb4\",\n      \"lease_number\": 1,\n      \"run_id\": \"019b5406-0020-7a3c-9e21-4f0d6b7c8a92\",\n      \"amendment_id\": \"6e1b9d3f5a7c4e2b8d0f6a1c3e5b7d92\",\n      \"by\": \"prompt\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-24T09:36:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "AnswerReceived",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The agent that stopped short has its answer. `prerequisites` names work that comes first, and the place goes on by itself once all of it is there. At most one of a work's `channel` and `installation` is set, and `soak_time` only beside `installation`: the writer holds it.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"question_id\",\n    \"run_id\",\n    \"delivery_method\",\n    \"end_key\",\n    \"answer_text\",\n    \"prerequisites\",\n    \"answered_by\",\n    \"sent_at\",\n    \"deliverable_baseline\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"question_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/question_id\",\n      \"description\": \"The question that it answers.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"delivery_method\": {\n      \"$ref\": \"shared.schema.json#/$defs/answer_act\",\n      \"description\": \"How the answer reached the agent.\"\n    },\n    \"end_key\": {\n      \"$ref\": \"shared.schema.json#/$defs/end_key_or_none\",\n      \"description\": \"The key of the end that it answers, or null.\"\n    },\n    \"answer_text\": {\n      \"$ref\": \"shared.schema.json#/$defs/text\",\n      \"description\": \"The answer.\"\n    },\n    \"prerequisites\": {\n      \"description\": \"The other work that must come first, one entry for each. The place waits for all of it, with one wait for each. Empty where the answer names no work.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/work\" }\n    },\n    \"answered_by\": {\n      \"$ref\": \"shared.schema.json#/$defs/address_or_none\",\n      \"description\": \"Who answered, or null where the caller gave no name.\"\n    },\n    \"answers\": {\n      \"$ref\": \"shared.schema.json#/$defs/answers\",\n      \"description\": \"The answer to a question that was asked as a set, whole, by each part, as the agent gets it. Each secret and each path is taken out of its words. `answer_text` says it in one text beside it. Left out where the question had its text alone, where somebody answered in one text, as from the command line, or where an older Flume wrote the event. No other event says the answer of an agent that stopped short.\"\n    },\n    \"typed\": {\n      \"$ref\": \"shared.schema.json#/$defs/typed_answer\",\n      \"description\": \"Where the answer came from, where a person typed it in the agent's own terminal and the agent recorded it. `answered_by` is null then. Left out for every other answer, and where an older Flume wrote the event.\"\n    },\n    \"sent_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time_or_none\",\n      \"description\": \"When the answer was sent, or null where that is not known.\"\n    },\n    \"deliverable_baseline\": {\n      \"$ref\": \"shared.schema.json#/$defs/counted_or_none\",\n      \"description\": \"The start that the stage's deliverable counts from. Or null where a fresh agent carries the answer.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"question_id\": \"019b5404-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"delivery_method\": \"message\",\n      \"end_key\": \"code/1/ended-short\",\n      \"answer_text\": {\n        \"text\": \"Use the second form.\",\n        \"full_text_file\": null\n      },\n      \"prerequisites\": [],\n      \"answered_by\": \"ada\",\n      \"sent_at\": \"2026-12-25T09:29:58Z\",\n      \"deliverable_baseline\": {\n        \"run_number\": 1,\n        \"started_at\": \"2026-12-25T08:10:00Z\",\n        \"branch_head\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n        \"recorded_item_count\": 0,\n        \"boom_entry\": null,\n        \"boom_entry_unread_reason\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"question_id\": \"019b5404-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"delivery_method\": \"retry\",\n      \"end_key\": null,\n      \"answer_text\": {\n        \"text\": \"Use the second form.\",\n        \"full_text_file\": null\n      },\n      \"prerequisites\": [\n        {\n          \"place_id\": null,\n          \"repository\": \"acme/site\",\n          \"name\": \"write-the-rows\",\n          \"channel\": null,\n          \"installation\": null,\n          \"soak_time\": null\n        }\n      ],\n      \"answered_by\": null,\n      \"sent_at\": null,\n      \"deliverable_baseline\": {\n        \"run_number\": 1,\n        \"started_at\": \"2026-12-25T08:10:00Z\",\n        \"branch_head\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n        \"recorded_item_count\": 0,\n        \"boom_entry\": null,\n        \"boom_entry_unread_reason\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"question_id\": \"019b5404-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"delivery_method\": \"retry\",\n      \"end_key\": \"code/1/ended-short\",\n      \"answer_text\": {\n        \"text\": \"Use the second form.\",\n        \"full_text_file\": null\n      },\n      \"prerequisites\": [],\n      \"answered_by\": \"ada\",\n      \"sent_at\": \"2026-12-25T09:29:58Z\",\n      \"deliverable_baseline\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"question_id\": \"019b5404-0011-7a3c-9e21-4f0d6b7c8a91\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"delivery_method\": \"message\",\n      \"end_key\": \"code/1/ended-short\",\n      \"answer_text\": {\n        \"text\": \"Who may give a refund over £500? A second person. On a weekend, the lead.\",\n        \"full_text_file\": null\n      },\n      \"prerequisites\": [],\n      \"answered_by\": \"ada\",\n      \"answers\": {\n        \"who\": {\n          \"options\": [\"second\"],\n          \"words\": \"On a weekend, the lead.\"\n        }\n      },\n      \"sent_at\": \"2026-12-25T09:29:58Z\",\n      \"deliverable_baseline\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"question_id\": \"019b5404-0011-7a3c-9e21-4f0d6b7c8a91\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"delivery_method\": \"message\",\n      \"end_key\": \"code/1/ended-short\",\n      \"answer_text\": {\n        \"text\": \"Who may give a refund over £500? A second person. On a weekend it is the lead.\",\n        \"full_text_file\": null\n      },\n      \"prerequisites\": [],\n      \"answered_by\": null,\n      \"answers\": {\n        \"who\": {\n          \"options\": [\"second\"],\n          \"words\": \"On a weekend it is the lead.\"\n        }\n      },\n      \"typed\": {\n        \"host\": \"build-host\",\n        \"prompts\": [\n          {\n            \"text\": {\n              \"text\": \"A second person, I think.\",\n              \"full_text_file\": null\n            },\n            \"typed_at\": \"2026-12-25T09:27:10Z\"\n          },\n          {\n            \"text\": {\n              \"text\": \"On a weekend it is the lead.\",\n              \"full_text_file\": null\n            },\n            \"typed_at\": \"2026-12-25T09:29:40Z\"\n          }\n        ]\n      },\n      \"sent_at\": \"2026-12-25T09:29:40Z\",\n      \"deliverable_baseline\": {\n        \"run_number\": 1,\n        \"started_at\": \"2026-12-25T09:27:10Z\",\n        \"branch_head\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n        \"recorded_item_count\": 0,\n        \"boom_entry\": null,\n        \"boom_entry_unread_reason\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "BaseMergeEnded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The merge queue gave the outcome of a merge of the base's newer commits into a place's branch.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"base_merge_number\",\n    \"outcome\",\n    \"base_revision\",\n    \"landed_revision\",\n    \"merge_queue_message\",\n    \"conflicting_paths_file\",\n    \"conflicting_submissions\",\n    \"branch_head\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"base_merge_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"The base merge's number in its place, from 1.\"\n    },\n    \"outcome\": {\n      \"$ref\": \"shared.schema.json#/$defs/verdict\",\n      \"description\": \"What came of it.\"\n    },\n    \"base_revision\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision_or_none\",\n      \"description\": \"The revision of the base that it was judged onto, or null where the merge queue named none.\"\n    },\n    \"landed_revision\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision_or_none\",\n      \"description\": \"The commit that landed, or null where nothing landed.\"\n    },\n    \"merge_queue_message\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"The merge queue's words, or null.\"\n    },\n    \"conflicting_paths_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file_or_none\",\n      \"description\": \"The SHA-256 of the file that lists the paths in conflict, or null where there are none.\"\n    },\n    \"conflicting_submissions\": {\n      \"description\": \"The submissions that it conflicts with, as the merge queue names them.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/entry\" }\n    },\n    \"branch_head\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision_or_none\",\n      \"description\": \"The head of the place's branch when the base merge ended. Or null where it could not be read.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"base_merge_number\": 1,\n      \"outcome\": \"landed\",\n      \"base_revision\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n      \"landed_revision\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"merge_queue_message\": null,\n      \"conflicting_paths_file\": null,\n      \"conflicting_submissions\": [],\n      \"branch_head\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"base_merge_number\": 1,\n      \"outcome\": \"no_record\",\n      \"base_revision\": null,\n      \"landed_revision\": null,\n      \"merge_queue_message\": null,\n      \"conflicting_paths_file\": null,\n      \"conflicting_submissions\": [],\n      \"branch_head\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "BaseMergeQueued",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The merge of the base's newer commits into a place's branch is in the merge queue.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"call_id\",\n    \"base_merge_number\",\n    \"merge_queue_number\",\n    \"queue_request_id\",\n    \"previous_merge_queue_number\",\n    \"base_revision\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"call_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/call_id\",\n      \"description\": \"The call that asked for it.\"\n    },\n    \"base_merge_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"The base merge's number in its place, from 1.\"\n    },\n    \"merge_queue_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/entry_id_or_none\",\n      \"description\": \"The number that the merge queue gave the base merge, or null where it gave none yet.\"\n    },\n    \"queue_request_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The id of the request to the merge queue, or null where it gave none.\"\n    },\n    \"previous_merge_queue_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/entry_id_or_none\",\n      \"description\": \"The number of the one that this one follows, or null for the first.\"\n    },\n    \"base_revision\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision_or_none\",\n      \"description\": \"The base's commit that it merges, or null where the merge queue picks it.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"call_id\": \"019b5401-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"base_merge_number\": 1,\n      \"merge_queue_number\": \"0193f0a2\",\n      \"queue_request_id\": null,\n      \"previous_merge_queue_number\": null,\n      \"base_revision\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "BaseRevisionChanged",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The commit of the base that a place counts its own commits from changed.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place_id\", \"launch_id\", \"lease_number\", \"revision\", \"source\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"revision\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision\",\n      \"description\": \"The base's commit from now on.\"\n    },\n    \"source\": {\n      \"$ref\": \"shared.schema.json#/$defs/base_source\",\n      \"description\": \"Where it was read.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"revision\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n      \"source\": \"merge_queue\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "BranchHeadMoved",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The branch's head moved while a run was at work. The next one puts a missed one right.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"x-skippable\": true,\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place_id\", \"launch_id\", \"lease_number\", \"run_id\", \"branch_head\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"branch_head\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision\",\n      \"description\": \"The branch's head now.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"branch_head\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "CheckoutAdded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A standing role's place got a checkout of one of its repositories.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"checkout_number\",\n    \"repository\",\n    \"base_branch\",\n    \"binding\",\n    \"revision\",\n    \"source\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"checkout_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"The checkout's number in its place, counted from 0.\"\n    },\n    \"repository\": {\n      \"$ref\": \"shared.schema.json#/$defs/repository_or_none\",\n      \"description\": \"The repository, or null where its clone has no forge origin.\"\n    },\n    \"base_branch\": {\n      \"$ref\": \"shared.schema.json#/$defs/branch\",\n      \"description\": \"The branch that the checkout follows.\"\n    },\n    \"binding\": {\n      \"$ref\": \"shared.schema.json#/$defs/binding\",\n      \"description\": \"The profiles that the repository binds.\"\n    },\n    \"revision\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision\",\n      \"description\": \"The commit that it stands at.\"\n    },\n    \"source\": {\n      \"$ref\": \"shared.schema.json#/$defs/base_source\",\n      \"description\": \"Where that commit was read.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"checkout_number\": 2,\n      \"repository\": \"acme/site\",\n      \"base_branch\": \"main\",\n      \"binding\": {\n        \"place\": \"worktree\",\n        \"change\": \"openspec\",\n        \"merge_queue\": \"sluice\",\n        \"claims\": null\n      },\n      \"revision\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n      \"source\": \"origin\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "CheckoutMoveFailed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A checkout could not move to its branch's newer commit. Nothing is decided from it.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"x-skippable\": true,\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"checkout_number\",\n    \"target_revision\",\n    \"reason\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"checkout_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"The checkout's number in its place, counted from 0.\"\n    },\n    \"target_revision\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision_or_none\",\n      \"description\": \"The commit that it was to move to, or null where it could not be read.\"\n    },\n    \"reason\": {\n      \"$ref\": \"shared.schema.json#/$defs/text\",\n      \"description\": \"The words that say why.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"checkout_number\": 2,\n      \"target_revision\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"reason\": {\n        \"text\": \"The checkout has changes that are not committed.\",\n        \"full_text_file\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "CheckoutMoved",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A checkout moved to its branch's newer commit.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"checkout_number\",\n    \"revision\",\n    \"source\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"checkout_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"The checkout's number in its place, counted from 0.\"\n    },\n    \"revision\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision\",\n      \"description\": \"The commit that it stands at now.\"\n    },\n    \"source\": {\n      \"$ref\": \"shared.schema.json#/$defs/base_source\",\n      \"description\": \"Where that commit was read.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"checkout_number\": 2,\n      \"revision\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"source\": \"origin\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ConversationCarryFailed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A conversation could not be carried into another start.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place_id\", \"launch_id\", \"lease_number\", \"run_id\", \"reason\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"reason\": {\n      \"$ref\": \"shared.schema.json#/$defs/text\",\n      \"description\": \"The words that say why.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"reason\": {\n        \"text\": \"The program keeps no record of the conversation.\",\n        \"full_text_file\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "DecisionAnswered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A decision that a place's statechart asked was answered. `prerequisites` names work that comes first, and the place goes on by itself once all of it is there. At most one of a work's `channel` and `installation` is set, and `soak_time` only beside `installation`: the writer holds it.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"answer_id\",\n    \"region\",\n    \"answer\",\n    \"prerequisites\",\n    \"answered_by\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"answer_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/transition_id\",\n      \"description\": \"The answer's id, which makes a repeat do nothing.\"\n    },\n    \"region\": {\n      \"$ref\": \"shared.schema.json#/$defs/stage\",\n      \"description\": \"The region that asked.\"\n    },\n    \"answer\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The answer that was chosen.\"\n    },\n    \"prerequisites\": {\n      \"description\": \"The other work that must come first, one entry for each. The place waits for all of it, with one wait for each. Empty where the answer names no work.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/work\" }\n    },\n    \"answered_by\": {\n      \"$ref\": \"shared.schema.json#/$defs/address_or_none\",\n      \"description\": \"Who answered, or null where the caller gave no name.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"answer_id\": \"ans-7\",\n      \"region\": \"main\",\n      \"answer\": \"go-on\",\n      \"prerequisites\": [],\n      \"answered_by\": \"ada\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"answer_id\": \"ans-8\",\n      \"region\": \"main\",\n      \"answer\": \"go-on\",\n      \"prerequisites\": [\n        {\n          \"place_id\": null,\n          \"repository\": \"acme/site\",\n          \"name\": \"write-the-rows\",\n          \"channel\": null,\n          \"installation\": null,\n          \"soak_time\": null\n        }\n      ],\n      \"answered_by\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ElaborationCloseRequested",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The close of an elaboration was requested of a computer that a launch of it was offered to, once Rollway's store holds an `ElaborationEnded`: for the launch that this names, and for each other launch of the elaboration that was offered and has not ended. A second request for the same launch is the same request, and the first counts. The computer that holds the launch's place writes its own `FinishRequested`. A computer that has not launched it yet launches nothing. An elaboration that is opened again has a new launch, so a late request never ends its new place.\",\n  \"x-permission\": \"rollway.run\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"launch_id\", \"runs_later_stages\", \"boom_entry\", \"requested_by\", \"at\"],\n  \"properties\": {\n    \"launch_id\": {\n      \"description\": \"A launch of the elaboration.\",\n      \"$ref\": \"shared.schema.json#/$defs/launch_id\"\n    },\n    \"runs_later_stages\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether the stages of its kind that come after the talk run. False where the intent that closed it was canceled or rejected, and else true.\"\n    },\n    \"boom_entry\": {\n      \"description\": \"The newest entry of Boom's log when the elaboration closed, or 0, as Rollway's `ElaborationEnded` holds it. A note opens the elaboration again only where the entry that sent it is a higher number, never by a time.\",\n      \"type\": \"integer\",\n      \"minimum\": 0,\n      \"maximum\": 9007199254740991\n    },\n    \"requested_by\": {\n      \"description\": \"The member who closed it, by their id, or null where its intents or its kind did.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"at\": {\n      \"description\": \"When it was requested.\",\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"launch_id\": \"lch-d042409958877c573c55b4790a7bee29\",\n      \"runs_later_stages\": true,\n      \"boom_entry\": 9120,\n      \"requested_by\": \"mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40\",\n      \"at\": \"2026-12-16T16:00:01Z\"\n    },\n    {\n      \"launch_id\": \"lch-e6ba5e5a62452ca753d075e043efb54d\",\n      \"runs_later_stages\": true,\n      \"boom_entry\": 10554,\n      \"requested_by\": null,\n      \"at\": \"2026-12-27T18:00:01Z\"\n    },\n    {\n      \"launch_id\": \"lch-cf7779aa1b6e28f0a6ef0367ef0c7fdf\",\n      \"runs_later_stages\": false,\n      \"boom_entry\": 10612,\n      \"requested_by\": null,\n      \"at\": \"2026-12-28T12:00:01Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ExternalCallFinished",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A call to something outside flume finished, and how.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"call_id\",\n    \"outcome\",\n    \"external_message\",\n    \"result_file\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"call_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/call_id\",\n      \"description\": \"The call, by its id.\"\n    },\n    \"outcome\": {\n      \"$ref\": \"shared.schema.json#/$defs/call_outcome\",\n      \"description\": \"How it ended.\"\n    },\n    \"external_message\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"What the outside said, or null where it said nothing to keep. Its `full_text_file` is the whole of those words alone.\"\n    },\n    \"result_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file_or_none\",\n      \"description\": \"The SHA-256 of a file of flume's own with what the call gave, or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"call_id\": \"019b5401-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"outcome\": \"done\",\n      \"external_message\": null,\n      \"result_file\": \"5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"call_id\": \"019b5401-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"outcome\": \"timed_out\",\n      \"external_message\": {\n        \"text\": \"The remote gave no answer in 120 seconds.\",\n        \"full_text_file\": null\n      },\n      \"result_file\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ExternalCallStarted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A call to something outside flume started. It is written before the call, for every call, so a restart finds the call and looks whether it was done.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"call_id\",\n    \"call_type\",\n    \"stage\",\n    \"run_id\",\n    \"limit_seconds\",\n    \"input_file\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"call_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/call_id\",\n      \"description\": \"The call, by its id.\"\n    },\n    \"call_type\": {\n      \"$ref\": \"shared.schema.json#/$defs/call_type\",\n      \"description\": \"What the call does.\"\n    },\n    \"stage\": {\n      \"$ref\": \"shared.schema.json#/$defs/stage_or_none\",\n      \"description\": \"The stage it is for, or null for a call of the whole place.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id_or_none\",\n      \"description\": \"The run it is for, or null where it is for none.\"\n    },\n    \"limit_seconds\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"How many seconds the call may take.\"\n    },\n    \"input_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file_or_none\",\n      \"description\": \"The SHA-256 of the file with what the call was given, kept on the computer, so that a restart can carry it on. Or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"call_id\": \"019b5401-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"call_type\": \"open_agent\",\n      \"stage\": \"code\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"limit_seconds\": 60,\n      \"input_file\": \"5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"call_id\": \"019b5401-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"call_type\": \"save_work\",\n      \"stage\": \"code\",\n      \"run_id\": null,\n      \"limit_seconds\": 120,\n      \"input_file\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "FinishRequested",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A caller said that a conversation is done, so the place goes on.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"run_id\",\n    \"instructions\",\n    \"requested_by\",\n    \"forced\",\n    \"close\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id_or_none\",\n      \"description\": \"The conversation's run, or null for a place that has no run yet, as where it still waits for room.\"\n    },\n    \"instructions\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"What the caller tells the next stage, or null.\"\n    },\n    \"requested_by\": {\n      \"$ref\": \"shared.schema.json#/$defs/address_or_none\",\n      \"description\": \"Who asked for it, or null where the caller gave no name.\"\n    },\n    \"forced\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether the caller forced it, though the agent was at work.\"\n    },\n    \"close\": {\n      \"description\": \"What the close of an elaboration says, or null for a finish that is no close. So flume decides by its own event, also on a drive with no cloud, where the command that closes an elaboration gives both facts.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"runs_later_stages\", \"boom_entry\"],\n      \"properties\": {\n        \"runs_later_stages\": {\n          \"description\": \"Whether the stages of its kind that come after the talk run. False where the intent that closed it was canceled or rejected, and else true.\",\n          \"$ref\": \"shared.schema.json#/$defs/bool\"\n        },\n        \"boom_entry\": {\n          \"description\": \"The newest entry of Boom's log when the elaboration closed, or 0, as Rollway's `ElaborationEnded` holds it. A note opens the elaboration again only where the entry that sent it is a higher number, never by a time.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        }\n      }\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"instructions\": {\n        \"text\": \"Take the second form.\",\n        \"full_text_file\": null\n      },\n      \"requested_by\": \"ada\",\n      \"forced\": false,\n      \"close\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": null,\n      \"instructions\": null,\n      \"requested_by\": null,\n      \"forced\": false,\n      \"close\": {\n        \"runs_later_stages\": false,\n        \"boom_entry\": 10612\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"instructions\": null,\n      \"requested_by\": \"ada\",\n      \"forced\": false,\n      \"close\": {\n        \"runs_later_stages\": true,\n        \"boom_entry\": 9120\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "FixEnded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A base place's fix ended.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"fix_number\",\n    \"outcome\",\n    \"landed_revision\",\n    \"reason\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"fix_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"The fix's number in its base place, from 1.\"\n    },\n    \"outcome\": {\n      \"$ref\": \"shared.schema.json#/$defs/fix_outcome\",\n      \"description\": \"How it ended.\"\n    },\n    \"landed_revision\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision_or_none\",\n      \"description\": \"The commit that landed, or null where nothing landed.\"\n    },\n    \"reason\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"Why, or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"fix_number\": 1,\n      \"outcome\": \"landed\",\n      \"landed_revision\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"reason\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "FixLaunched",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A base place launched a fix.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"fix_number\",\n    \"fix_place_name\",\n    \"fix_place_id\",\n    \"fix_cause\",\n    \"base_revision\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"fix_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"The fix's number in its base place, from 1.\"\n    },\n    \"fix_place_name\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The name of the fix's place.\"\n    },\n    \"fix_place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The fix's place, by its id.\"\n    },\n    \"fix_cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/fix_cause\",\n      \"description\": \"Why the fix is needed.\"\n    },\n    \"base_revision\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision_or_none\",\n      \"description\": \"The base's commit that the fix is for, or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"fix_number\": 1,\n      \"fix_place_name\": \"keeps-a-store-fix-1\",\n      \"fix_place_id\": \"7d1c5a0be2f94c6f8f0f3a5e9b2d4c61\",\n      \"fix_cause\": {\n        \"kind\": \"forecast\",\n        \"branch_head\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n        \"base_revision\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n        \"merge_queue_number\": null\n      },\n      \"base_revision\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "LandingRefused",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The merge queue refuses to land the work until a person acts.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"refused_operation\",\n    \"reason\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"refused_operation\": {\n      \"$ref\": \"shared.schema.json#/$defs/landing_of\",\n      \"description\": \"What it refuses.\"\n    },\n    \"reason\": {\n      \"$ref\": \"shared.schema.json#/$defs/text\",\n      \"description\": \"The words that say why.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"refused_operation\": \"submission\",\n      \"reason\": {\n        \"text\": \"The bolt waits for its approval.\",\n        \"full_text_file\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "LaunchDeclined",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A host declined a launch's offer at a lease's number: the launch, the lease's number, the host, why, flume's words, and when. It names no place. A host declines a lease once for each thing in the way, and never twice for the same one, also where two of them come and go in turn.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"launch_id\", \"lease_number\", \"host\", \"reason\", \"words\", \"at\"],\n  \"properties\": {\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id\",\n      \"description\": \"The launch, by its id.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number\",\n      \"description\": \"The number of the lease whose offer the host declined.\"\n    },\n    \"host\": {\n      \"description\": \"The host that declined, as its `host.toml` names it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"reason\": {\n      \"description\": \"The first thing in the way that the host found. `repository`: The host has no clone of the repository that a launch can use. `kind`: The host can't run the kind, or the offer can't be run as it is: its input, its name or a hold that it asks for. `stream`: The host has no stream that the place can run in. `blocked`: The repository and the kind are here, and something else stops the start: a branch or a change of the same name, a commit that can't be fetched, or settings that can't be read. `room`: A start would wait now: for room on the host or in the account, or on a paused stream.\",\n      \"type\": \"string\",\n      \"enum\": [\"repository\", \"kind\", \"stream\", \"blocked\", \"room\"]\n    },\n    \"words\": {\n      \"description\": \"flume's words for it. They begin with what stands in the way.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 1000\n    },\n    \"at\": { \"$ref\": \"shared.schema.json#/$defs/time\", \"description\": \"When the host declined it.\" }\n  },\n  \"examples\": [\n    {\n      \"launch_id\": \"c0ffee00-1234-4abc-9def-0123456789ab\",\n      \"lease_number\": 1,\n      \"host\": \"hst-0123456789abcdef0123456789abcdef\",\n      \"reason\": \"repository\",\n      \"words\": \"this host keeps no clone of acme/atlas\",\n      \"at\": \"2026-12-11T09:16:00Z\"\n    },\n    {\n      \"launch_id\": \"c0ffee00-1234-4abc-9def-0123456789ab\",\n      \"lease_number\": 1,\n      \"host\": \"hst-0123456789abcdef0123456789abcdef\",\n      \"reason\": \"kind\",\n      \"words\": \"the kind acme/bolt@2 is not on this host\",\n      \"at\": \"2026-12-11T09:17:00Z\"\n    },\n    {\n      \"launch_id\": \"c0ffee00-1234-4abc-9def-0123456789ab\",\n      \"lease_number\": 1,\n      \"host\": \"hst-0123456789abcdef0123456789abcdef\",\n      \"reason\": \"stream\",\n      \"words\": \"this host declares no stream for acme/atlas\",\n      \"at\": \"2026-12-11T09:18:00Z\"\n    },\n    {\n      \"launch_id\": \"c0ffee00-1234-4abc-9def-0123456789ab\",\n      \"lease_number\": 1,\n      \"host\": \"hst-0123456789abcdef0123456789abcdef\",\n      \"reason\": \"blocked\",\n      \"words\": \"the branch change/write-the-rows exists already\",\n      \"at\": \"2026-12-11T09:19:00Z\"\n    },\n    {\n      \"launch_id\": \"c0ffee00-1234-4abc-9def-0123456789ab\",\n      \"lease_number\": 2,\n      \"host\": \"hst-fedcba9876543210fedcba9876543210\",\n      \"reason\": \"room\",\n      \"words\": \"a stage waits for room in the stream work\",\n      \"at\": \"2026-12-11T09:46:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "LaunchOffered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A launch as the drive's broker gives it: its id, the lease's number and its expiry, the repository, the kind's identity, the place's name, the brief, the base, the stream, the priority, the intent, the parameters for the kind's command stages, `saved`, the saved commit that it goes on from, `planned_work`, the unit or the bolt of the drive's plan that it runs, `elaboration`, the elaboration that it runs, and `host`, the one computer that may take it. A host saves the commits of a launch's place on the repository's remote, at `refs/sluice/work/<launch_id>/<lease_number>`. `saved` names the launch and the lease of that ref, its head, and the stage that was running. The launch can be an earlier one of the same unit. The new place starts at that stage. A host whose own branch has the head in its history goes on from its branch. A host that has another branch moves it aside and fetches the commit. Any other host fetches the commit. Where `saved` is null, the place starts at its first stage: a host that keeps a branch goes on from that branch, and any other host starts from the base. An offer that no host has taken can be written again at its number with a commit that was saved since, and the newest offer of a number stands.\",\n  \"x-permission\": \"boomdrive.launch.offer\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"launch_id\",\n    \"lease_number\",\n    \"expires_at\",\n    \"repository\",\n    \"kind\",\n    \"name\",\n    \"brief\",\n    \"base\",\n    \"stream\",\n    \"priority\",\n    \"intent\",\n    \"parameters\",\n    \"saved\",\n    \"planned_work\",\n    \"elaboration\",\n    \"host\"\n  ],\n  \"properties\": {\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id\",\n      \"description\": \"The launch, by its id.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number\",\n      \"description\": \"The number of the lease that the offer gives.\"\n    },\n    \"expires_at\": { \"$ref\": \"shared.schema.json#/$defs/time\" },\n    \"repository\": {\n      \"type\": \"string\",\n      \"maxLength\": 200,\n      \"pattern\": \"^[A-Za-z0-9][A-Za-z0-9_.-]*/[A-Za-z0-9_.-]+$\"\n    },\n    \"kind\": { \"type\": \"string\", \"minLength\": 1, \"maxLength\": 300 },\n    \"name\": { \"type\": \"string\", \"minLength\": 1, \"maxLength\": 200 },\n    \"brief\": { \"type\": \"string\", \"minLength\": 0, \"maxLength\": 32768 },\n    \"base\": { \"type\": [\"string\", \"null\"], \"maxLength\": 300 },\n    \"stream\": { \"type\": [\"string\", \"null\"], \"maxLength\": 200 },\n    \"priority\": { \"type\": \"integer\", \"maximum\": 9007199254740991 },\n    \"intent\": { \"type\": [\"string\", \"null\"], \"maxLength\": 200 },\n    \"parameters\": {\n      \"description\": \"The launch's parameters as text, which flume keeps byte for byte and hands to each of the kind's command stages that asks for them, and never reads or puts in a prompt; or null for a launch that gives none.\",\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 16384\n    },\n    \"saved\": {\n      \"description\": \"The saved commit that the launch goes on from, or null where the offer names none.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"launch_id\", \"lease_number\", \"head\", \"stage\"],\n      \"properties\": {\n        \"launch_id\": {\n          \"$ref\": \"shared.schema.json#/$defs/launch_id\",\n          \"description\": \"The launch whose place's work was saved: this one, or an earlier one of the same unit.\"\n        },\n        \"lease_number\": {\n          \"$ref\": \"shared.schema.json#/$defs/lease_number\",\n          \"description\": \"The number of the lease that the work was saved under.\"\n        },\n        \"head\": {\n          \"description\": \"The saved commit, which the ref of the launch and the lease holds.\",\n          \"$ref\": \"shared.schema.json#/$defs/revision\"\n        },\n        \"stage\": {\n          \"description\": \"The stage that was running when the commit was saved, by its name in the place.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 300\n        }\n      }\n    },\n    \"planned_work\": {\n      \"$ref\": \"shared.schema.json#/$defs/planned_work_or_none\",\n      \"description\": \"The unit or the bolt of the drive's plan that the launch runs, by its type and the id that Rollway gives it, or null for a launch that no plan started. By it a host knows a branch that it kept of the same unit from another unit's.\"\n    },\n    \"elaboration\": {\n      \"description\": \"The elaboration that the launch runs, by its id in Rollway's store, or null for work that no elaboration started. Each rule that the launch's agent proposes carries it.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"host\": {\n      \"description\": \"The one computer that may take the launch, by its id, or null where any computer that can may take it. Only the launch of an elaboration names one. An elaboration that has a computer is offered to that one alone, and never with null. One that a member goes on with elsewhere is offered to the computer that they picked. Another computer neither takes nor declines such an offer.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^hst-[0-9a-f]{32}$\"\n    }\n  },\n  \"examples\": [\n    {\n      \"launch_id\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n      \"lease_number\": 1,\n      \"expires_at\": \"2026-12-24T09:30:00Z\",\n      \"repository\": \"acme/site\",\n      \"kind\": \"acme/bolt@1\",\n      \"name\": \"orders-exported-as-csv\",\n      \"brief\": \"\",\n      \"base\": \"main\",\n      \"stream\": null,\n      \"priority\": 0,\n      \"intent\": null,\n      \"parameters\": null,\n      \"saved\": null,\n      \"planned_work\": { \"work_type\": \"bolt\", \"work_id\": \"a2fd697b8fc88845934e3ac225cbf08d\" },\n      \"elaboration\": null,\n      \"host\": null\n    },\n    {\n      \"launch_id\": \"lch-7034704878bf24b504bbad616e392bb4\",\n      \"lease_number\": 1,\n      \"expires_at\": \"2026-12-24T09:32:00Z\",\n      \"repository\": \"acme/site\",\n      \"kind\": \"flume/change@1\",\n      \"name\": \"write-the-rows\",\n      \"brief\": \"Write each order as one row for each line.\",\n      \"base\": \"bolt/orders-exported-as-csv\",\n      \"stream\": null,\n      \"priority\": 0,\n      \"intent\": null,\n      \"parameters\": null,\n      \"saved\": null,\n      \"planned_work\": { \"work_type\": \"unit\", \"work_id\": \"554bbe2532433dc4b4c79ab0d4fa6780\" },\n      \"elaboration\": null,\n      \"host\": null\n    },\n    {\n      \"launch_id\": \"lch-9ff5ace8b34aa3f1a6b413bf3caaae5b\",\n      \"lease_number\": 1,\n      \"expires_at\": \"2026-12-24T10:30:00Z\",\n      \"repository\": \"acme/site\",\n      \"kind\": \"flume/change@1\",\n      \"name\": \"name-each-column\",\n      \"brief\": \"Name each column in the first row.\",\n      \"base\": \"bolt/orders-exported-as-csv\",\n      \"stream\": null,\n      \"priority\": 0,\n      \"intent\": null,\n      \"parameters\": null,\n      \"saved\": null,\n      \"planned_work\": { \"work_type\": \"unit\", \"work_id\": \"c03bb9317777ad1c77de97aebe4b6ce5\" },\n      \"elaboration\": null,\n      \"host\": null\n    },\n    {\n      \"launch_id\": \"lch-d61ee6289bc8b6f7c80277f9c2c4475e\",\n      \"lease_number\": 1,\n      \"expires_at\": \"2026-12-24T10:55:00Z\",\n      \"repository\": \"acme/site\",\n      \"kind\": \"flume/change@1\",\n      \"name\": \"name-each-column\",\n      \"brief\": \"Name each column in the first row.\\n\\nKeep one row for each line, and name the columns as the page names them.\",\n      \"base\": \"bolt/orders-exported-as-csv\",\n      \"stream\": null,\n      \"priority\": 0,\n      \"intent\": null,\n      \"parameters\": null,\n      \"saved\": {\n        \"launch_id\": \"lch-9ff5ace8b34aa3f1a6b413bf3caaae5b\",\n        \"lease_number\": 1,\n        \"head\": \"af11981ea066f1c2a50b6eb92f0930a98e75888a\",\n        \"stage\": \"code\"\n      },\n      \"planned_work\": { \"work_type\": \"unit\", \"work_id\": \"c03bb9317777ad1c77de97aebe4b6ce5\" },\n      \"elaboration\": null,\n      \"host\": null\n    },\n    {\n      \"launch_id\": \"lch-4aabd9c3fca053f6223cd91e69eecca9\",\n      \"lease_number\": 1,\n      \"expires_at\": \"2026-12-24T11:41:00Z\",\n      \"repository\": \"acme/site\",\n      \"kind\": \"flume/change@1\",\n      \"name\": \"link-the-export\",\n      \"brief\": \"Link the export from the page of orders.\",\n      \"base\": \"bolt/orders-exported-as-csv\",\n      \"stream\": null,\n      \"priority\": 0,\n      \"intent\": null,\n      \"parameters\": null,\n      \"saved\": null,\n      \"planned_work\": { \"work_type\": \"unit\", \"work_id\": \"0da36c53606008af74355ed27a3d33a7\" },\n      \"elaboration\": null,\n      \"host\": null\n    },\n    {\n      \"launch_id\": \"lch-c44732bc6c82fe6d4dd09845146242c6\",\n      \"lease_number\": 2,\n      \"expires_at\": \"2026-12-24T14:45:00Z\",\n      \"repository\": \"acme/site\",\n      \"kind\": \"flume/chore@1\",\n      \"name\": \"fix-the-footer\",\n      \"brief\": \"Give the footer the shop's new address.\",\n      \"base\": \"main\",\n      \"stream\": null,\n      \"priority\": 0,\n      \"intent\": null,\n      \"parameters\": null,\n      \"saved\": null,\n      \"planned_work\": { \"work_type\": \"unit\", \"work_id\": \"216da57d6bd58fe45f68dd972215660b\" },\n      \"elaboration\": null,\n      \"host\": null\n    },\n    {\n      \"launch_id\": \"lch-c44732bc6c82fe6d4dd09845146242c6\",\n      \"lease_number\": 2,\n      \"expires_at\": \"2026-12-24T15:10:00Z\",\n      \"repository\": \"acme/site\",\n      \"kind\": \"flume/chore@1\",\n      \"name\": \"fix-the-footer\",\n      \"brief\": \"Give the footer the shop's new address.\",\n      \"base\": \"main\",\n      \"stream\": null,\n      \"priority\": 0,\n      \"intent\": null,\n      \"parameters\": null,\n      \"saved\": {\n        \"launch_id\": \"lch-c44732bc6c82fe6d4dd09845146242c6\",\n        \"lease_number\": 1,\n        \"head\": \"9751096ebec747e6e3c248e839f4d96c88528886\",\n        \"stage\": \"code\"\n      },\n      \"planned_work\": { \"work_type\": \"unit\", \"work_id\": \"216da57d6bd58fe45f68dd972215660b\" },\n      \"elaboration\": null,\n      \"host\": null\n    },\n    {\n      \"launch_id\": \"lch-d042409958877c573c55b4790a7bee29\",\n      \"lease_number\": 1,\n      \"expires_at\": \"2026-12-10T10:35:00Z\",\n      \"repository\": \"acme/site\",\n      \"kind\": \"boomdrive/elaboration@1\",\n      \"name\": \"which-acts-a-member-signs-and-with-which-key\",\n      \"brief\": \"Which acts a member signs, and with which key\",\n      \"base\": \"main\",\n      \"stream\": null,\n      \"priority\": 0,\n      \"intent\": null,\n      \"parameters\": null,\n      \"saved\": null,\n      \"planned_work\": null,\n      \"elaboration\": \"4e6a8c0b2d4f6a8c1e3b5d7f9a0c2e4b\",\n      \"host\": \"hst-0123456789abcdef0123456789abcdef\"\n    }\n  ]\n}\n",
        ),
        (
            "MemberMessageAnswered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"flume's answer to a member's message, by the message's id: done or not, why not, the host, and when. The first answer to a message counts. Until then the signals of the message count as new, and also where `done` is false, as where the place ended before.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"message_id\", \"done\", \"words\", \"host\", \"at\"],\n  \"properties\": {\n    \"message_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/message_id\"\n    },\n    \"done\": {\n      \"description\": \"Whether flume keeps the message for the agent.\",\n      \"type\": \"boolean\"\n    },\n    \"words\": {\n      \"description\": \"Why flume does not keep it, or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 8000\n    },\n    \"host\": {\n      \"description\": \"The host's own id for the store's drive, as the attachment of the account that holds the drive names it, or null where no attachment holds the drive.\",\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 200\n    },\n    \"at\": {\n      \"description\": \"When flume answered.\",\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"message_id\": \"019b6a10-0010-7c44-a155-6e7f8091a2b3\",\n      \"done\": true,\n      \"words\": null,\n      \"host\": \"hst-0123456789abcdef0123456789abcdef\",\n      \"at\": \"2026-12-29T14:00:02Z\"\n    },\n    {\n      \"message_id\": \"019b6a14-9400-7d55-b266-7f8091a2b3c4\",\n      \"done\": false,\n      \"words\": \"the place ended before the message came\",\n      \"host\": \"hst-0123456789abcdef0123456789abcdef\",\n      \"at\": \"2026-12-29T14:05:03Z\"\n    }\n  ]\n}\n",
        ),
        (
            "MemberMessageSent",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A member's words to the agent of an open elaboration, such as by \\\"Go on\\\". The store's own method writes it in the member's name. It is signed, since an agent works from it, and flume checks the signature against its copy of the account's keys. A sleeping agent wakes in its session, and a working one gets the words at the end of its turn. It answers no question. While the computer is away, the message waits for it.\",\n  \"x-permission\": \"boomdrive.rail.answer\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"message_id\", \"launch_id\", \"said\", \"words\", \"by\", \"envelope\", \"at\"],\n  \"properties\": {\n    \"message_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/message_id\"\n    },\n    \"launch_id\": {\n      \"description\": \"The launch that runs the elaboration.\",\n      \"$ref\": \"shared.schema.json#/$defs/launch_id\"\n    },\n    \"said\": {\n      \"$ref\": \"shared.schema.json#/$defs/said\"\n    },\n    \"words\": {\n      \"description\": \"What the member adds, or empty. One of `said` and `words` is not empty: the writer holds that, since the form can't.\",\n      \"type\": \"string\",\n      \"maxLength\": 8000\n    },\n    \"by\": {\n      \"description\": \"The member's id.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"envelope\": {\n      \"description\": \"The message as the member signed it, in the form of `v9.MoveSigned.envelope`: DSSE's JSON envelope of the statement, with one signature. Its statement has the predicate type `https://boomdrive.dev/claim/message/v1`, and its predicate holds `body` alone: `drive`, `launch` and `message`. Its one subject is the message: `name` is the message's id, and `digest.sha256` the SHA-256, in 64 lowercase hexadecimal digits, of the RFC 8785 JSON, in UTF-8, of `{ \\\"said\\\", \\\"words\\\" }`.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"payloadType\", \"payload\", \"signatures\"],\n      \"properties\": {\n        \"payloadType\": {\n          \"description\": \"The payload type of an in-toto statement.\",\n          \"type\": \"string\",\n          \"const\": \"application/vnd.in-toto+json\"\n        },\n        \"payload\": {\n          \"description\": \"The statement's bytes, RFC 8785's canonical JSON in UTF-8, in standard base64.\",\n          \"type\": \"string\",\n          \"maxLength\": 65536,\n          \"pattern\": \"^(?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?$\"\n        },\n        \"signatures\": {\n          \"description\": \"The one signature of the statement.\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"maxItems\": 1,\n          \"items\": {\n            \"type\": \"object\",\n            \"additionalProperties\": false,\n            \"required\": [\"keyid\", \"sig\"],\n            \"properties\": {\n              \"keyid\": {\n                \"description\": \"The signing key's fingerprint, as ssh-keygen -l prints it.\",\n                \"type\": \"string\",\n                \"pattern\": \"^SHA256:[A-Za-z0-9+/]{43}$\"\n              },\n              \"sig\": {\n                \"description\": \"The SSHSIG blob of the signature, in timber-claim over DSSE's encoding of the statement, in standard base64.\",\n                \"type\": \"string\",\n                \"pattern\": \"^(?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?$\"\n              }\n            }\n          }\n        }\n      }\n    },\n    \"at\": {\n      \"description\": \"When it was sent.\",\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"message_id\": \"019b6a10-0010-7c44-a155-6e7f8091a2b3\",\n      \"launch_id\": \"lch-d042409958877c573c55b4790a7bee29\",\n      \"said\": [\n        {\n          \"signal\": \"palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\",\n          \"words\": \"A refund above 300 euros waits for the lead.\"\n        },\n        {\n          \"signal\": \"palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1\",\n          \"words\": \"The shop closes at noon on a Saturday.\"\n        }\n      ],\n      \"words\": \"\",\n      \"by\": \"member-7f3a\",\n      \"envelope\": {\n        \"payloadType\": \"application/vnd.in-toto+json\",\n        \"payload\": \"eyJfdHlwZSI6Imh0dHBzOi8vaW4tdG90by5pby9TdGF0ZW1lbnQvdjEiLCJwcmVkaWNhdGUiOnsiYm9keSI6eyJkcml2ZSI6IjRkZGEyOTYzLTc3ZmEtODZjOS1hMDU3LTAzMzNmMDU4Nzc5MSIsImxhdW5jaCI6ImxjaC1kMDQyNDA5OTU4ODc3YzU3M2M1NWI0NzkwYTdiZWUyOSIsIm1lc3NhZ2UiOiIwMTliNmExMC0wMDEwLTdjNDQtYTE1NS02ZTdmODA5MWEyYjMifX0sInByZWRpY2F0ZVR5cGUiOiJodHRwczovL2Jvb21kcml2ZS5kZXYvY2xhaW0vbWVzc2FnZS92MSIsInN1YmplY3QiOlt7ImRpZ2VzdCI6eyJzaGEyNTYiOiI5MTRjOWU0NDVhYjc5MTIyMzBhOGI4MWIzNmE4NzhjODZlZmNhNTQ5M2NhOTE1ZmQxMzE2NTI1ODI5ZTZiMTZmIn0sIm5hbWUiOiIwMTliNmExMC0wMDEwLTdjNDQtYTE1NS02ZTdmODA5MWEyYjMifV19\",\n        \"signatures\": [\n          {\n            \"keyid\": \"SHA256:HwvrC2jrifxQWpjMOsNhqiUQ4MjQAbCS4gSsIWKGCKc\",\n            \"sig\": \"U1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQAAAAhuaXN0cDI1NgAAAEEEC2DHOgmoR5YmzTi/wYlFA0c07wKIcejKJsCKVugabLQIkSty8RTFBtrcfF3dgXCwLrLXqPuGO86aS+LA638tDgAAABFhcHAuYm9vbWRyaXZlLmRldgAAAAx0aW1iZXItY2xhaW0AAAAAAAAABnNoYTUxMgAAAHgAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQAAAEkAAAAgV4Mwi9tnbSwZwp/KPrWltp7YHS9HStx34KBDODWbhsUAAAAhAMzsVIDH8VEHN5lNhxBjtpgh3sOvbsSb3G0+aV3j8SF8AQAAAAE=\"\n          }\n        ]\n      },\n      \"at\": \"2026-12-29T14:00:00Z\"\n    },\n    {\n      \"message_id\": \"019b6a14-9400-7d55-b266-7f8091a2b3c4\",\n      \"launch_id\": \"lch-d042409958877c573c55b4790a7bee29\",\n      \"said\": [],\n      \"words\": \"Go on with what a page shows.\",\n      \"by\": \"member-7f3a\",\n      \"envelope\": {\n        \"payloadType\": \"application/vnd.in-toto+json\",\n        \"payload\": \"eyJfdHlwZSI6Imh0dHBzOi8vaW4tdG90by5pby9TdGF0ZW1lbnQvdjEiLCJwcmVkaWNhdGUiOnsiYm9keSI6eyJkcml2ZSI6IjRkZGEyOTYzLTc3ZmEtODZjOS1hMDU3LTAzMzNmMDU4Nzc5MSIsImxhdW5jaCI6ImxjaC1kMDQyNDA5OTU4ODc3YzU3M2M1NWI0NzkwYTdiZWUyOSIsIm1lc3NhZ2UiOiIwMTliNmExNC05NDAwLTdkNTUtYjI2Ni03ZjgwOTFhMmIzYzQifX0sInByZWRpY2F0ZVR5cGUiOiJodHRwczovL2Jvb21kcml2ZS5kZXYvY2xhaW0vbWVzc2FnZS92MSIsInN1YmplY3QiOlt7ImRpZ2VzdCI6eyJzaGEyNTYiOiJmZjlkMmM2N2FhMzZjMzZiNGEwMmZlOGMxZjkzNGZlMjYzZmUwZGUxMmY5NzAxOTcyZjUyMGQ1MDdhNzdlZDY3In0sIm5hbWUiOiIwMTliNmExNC05NDAwLTdkNTUtYjI2Ni03ZjgwOTFhMmIzYzQifV19\",\n        \"signatures\": [\n          {\n            \"keyid\": \"SHA256:HwvrC2jrifxQWpjMOsNhqiUQ4MjQAbCS4gSsIWKGCKc\",\n            \"sig\": \"U1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQAAAAhuaXN0cDI1NgAAAEEEC2DHOgmoR5YmzTi/wYlFA0c07wKIcejKJsCKVugabLQIkSty8RTFBtrcfF3dgXCwLrLXqPuGO86aS+LA638tDgAAABFhcHAuYm9vbWRyaXZlLmRldgAAAAx0aW1iZXItY2xhaW0AAAAAAAAABnNoYTUxMgAAAHgAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQAAAEkAAAAgHMTgK+jBPkzMQqZqy1dDOZVVaDDxXhgsauGhYeSe78MAAAAhAIqbiNOp5W96wBGH3lixAbJag9C1qVB/aM2l+bD67ToiAQAAAAE=\"\n          }\n        ]\n      },\n      \"at\": \"2026-12-29T14:05:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "MergeForecastChanged",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"Whether a place's branch would merge into its base changed.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"branch_head\",\n    \"base_revision\",\n    \"forecast\",\n    \"conflicting_paths_file\",\n    \"conflicting_submissions\",\n    \"merge_queue_message\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"branch_head\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision\",\n      \"description\": \"The branch's head that was judged.\"\n    },\n    \"base_revision\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision\",\n      \"description\": \"The base's commit that it was judged onto.\"\n    },\n    \"forecast\": {\n      \"$ref\": \"shared.schema.json#/$defs/forecast\",\n      \"description\": \"Whether it would merge.\"\n    },\n    \"conflicting_paths_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file_or_none\",\n      \"description\": \"The SHA-256 of the file that lists the paths in conflict, or null where there are none.\"\n    },\n    \"conflicting_submissions\": {\n      \"description\": \"The submissions that it conflicts with, as the merge queue names them.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/entry\" }\n    },\n    \"merge_queue_message\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"The merge queue's words, or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"branch_head\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"base_revision\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n      \"forecast\": \"conflict\",\n      \"conflicting_paths_file\": \"8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a\",\n      \"conflicting_submissions\": [\n        {\n          \"id\": \"0193f0a2\",\n          \"branch\": \"fix/store-drives\"\n        }\n      ],\n      \"merge_queue_message\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "MoveApplied",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A member's move changed the place.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place_id\", \"launch_id\", \"lease_number\", \"move_id\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"move_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/move_id\",\n      \"description\": \"The member's move, by its id.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"move_id\": \"019b5403-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "MoveClaimed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place claimed a member's move, so that no other turn does it a second time.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place_id\", \"launch_id\", \"lease_number\", \"move_id\", \"is_applied\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"move_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/move_id\",\n      \"description\": \"The member's move, by its id.\"\n    },\n    \"is_applied\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether this same write changed the place for the move. False where MoveApplied or the move's answer says it later.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"move_id\": \"019b5403-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"is_applied\": true,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"move_id\": \"019b5403-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"is_applied\": false,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "MoveMade",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A member's move on a place's question, by the question's id: the move, its words, what the member had picked where they asked something back, the new words that go with it, the member who made it, and when. It stands in place of version 1's: `v9.MoveSigned` names it, and `v1.MoveAnswered` answers it. The statement that the member signs, which `v9.MoveSigned.envelope` holds, keeps the names of `v1.MoveMade` for its fields. Its body holds `drive`, `id`, `place`, `lease`, `question`, `move`, `words`, `answers`, `picked`, `said`, `by` and `made_at`, and each of them always stands: `answers` and `picked` as null, and `said` as an empty list, where they hold nothing. `lease` is `{ \\\"launch\\\", \\\"number\\\" }`, or null where `lease_number` is null. The third and the fourth example of `v9.MoveSigned` are the claims of the first and the fifth example here.\",\n  \"x-permission\": \"boomdrive.rail.answer\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"move_id\",\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"question_id\",\n    \"move\",\n    \"words\",\n    \"answers\",\n    \"picked\",\n    \"said\",\n    \"by\",\n    \"made_at\"\n  ],\n  \"properties\": {\n    \"move_id\": {\n      \"description\": \"The move's id, which its member's page makes: `move` of `v9.MoveSigned` and `id` of `v1.MoveAnswered`.\",\n      \"$ref\": \"shared.schema.json#/$defs/move_id\"\n    },\n    \"place_id\": {\n      \"description\": \"The place, by its id in flume's store: `place` of `v9.MoveSigned` and of `v1.MoveAnswered`.\",\n      \"$ref\": \"shared.schema.json#/$defs/place_id\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"question_id\": {\n      \"description\": \"The question that the move answers: `question` of `v9.MoveSigned`.\",\n      \"$ref\": \"shared.schema.json#/$defs/question_id\"\n    },\n    \"move\": {\n      \"$ref\": \"shared.schema.json#/$defs/move\",\n      \"description\": \"The move. Flume does it only where the question's `allowed_moves` holds it. An `ask` ends the question under its id, and flume writes `v10.QuestionAskedBack` for it.\"\n    },\n    \"words\": {\n      \"description\": \"The answer's words, or what an `ask` asks back; null for a retry, for a drop and for an answer that gives `answers`, so that the answer is said once. Flume then writes the one text of the answer itself, from the question's set and `answers`, and so does the page where it shows the answer.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 8000\n    },\n    \"answers\": {\n      \"description\": \"The answer to a question that was asked as a set, the `question_set` of its `v10.QuestionAsked`, whole, by each part. Null for each other move, for a question with its text alone, and where the member answered in one text, which `words` then holds. All of it fits the claim that the member signs, whose payload `v9.MoveSigned` limits. Flume holds it to the question's set: each part and each option is there; each part that is asked and is not `optional` has an answer; a part whose `only_if` is not picked has none; a number is within `least` and `most`, and so is the count of the options picked of `several`; `one` takes one option; no option stands twice; and an entry holds an option, a number, words, steps or files. The cloud writes an answer with `steps`, `failed` or `files` as this event alone: a flume that reads the older form of an answer refuses a `v1.MoveMade` that holds one of them. Own words alone answer any part. Where one of these fails, `v1.MoveAnswered` has `done` false and says why in its words.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": {\n        \"$ref\": \"shared.schema.json#/$defs/answer\"\n      }\n    },\n    \"picked\": {\n      \"description\": \"For an `ask`, what the member had picked till then, by each part of the set, in the form of `answers`: `{}` where nothing. It is no answer. Null for each other move.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": {\n        \"$ref\": \"shared.schema.json#/$defs/answer\"\n      }\n    },\n    \"said\": {\n      \"description\": \"The new words that go to the agent with this answer, in the order that the card shows them, no signal twice, empty where there are none. The words of a move that flume did not do count as new again.\",\n      \"$ref\": \"shared.schema.json#/$defs/said\"\n    },\n    \"by\": {\n      \"description\": \"The member's id.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"made_at\": {\n      \"description\": \"When the member made it.\",\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"move_id\": \"019b5406-0030-7a3c-9e21-4f0d6b7c8a93\",\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"question_id\": \"019b5404-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"move\": \"answer\",\n      \"words\": \"The second form.\",\n      \"answers\": null,\n      \"picked\": null,\n      \"said\": [],\n      \"by\": \"member-7f3a\",\n      \"made_at\": \"2026-12-25T09:29:57Z\"\n    },\n    {\n      \"move_id\": \"019ad3b1-0460-7c22-9d33-4e55f6607182\",\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"question_id\": \"019ad3a9-7c00-7d44-a1b2-3c4d5e6f7081\",\n      \"move\": \"retry\",\n      \"words\": null,\n      \"answers\": null,\n      \"picked\": null,\n      \"said\": [],\n      \"by\": \"member-7f3a\",\n      \"made_at\": \"2026-11-30T09:31:00Z\"\n    },\n    {\n      \"move_id\": \"019ad3b2-d920-7e44-bf55-6077182930a4\",\n      \"place_id\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n      \"launch_id\": \"c0ffee00-1234-4abc-9def-0123456789ab\",\n      \"lease_number\": 1,\n      \"question_id\": \"019ad3a6-ec80-7f02-8b5d-2c4e6a8b0d13\",\n      \"move\": \"drop\",\n      \"words\": null,\n      \"answers\": null,\n      \"picked\": null,\n      \"said\": [],\n      \"by\": \"member-2b9c\",\n      \"made_at\": \"2026-11-30T09:33:00Z\"\n    },\n    {\n      \"move_id\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"question_id\": \"019b5404-0011-7a3c-9e21-4f0d6b7c8a91\",\n      \"move\": \"answer\",\n      \"words\": null,\n      \"answers\": {\n        \"who\": {\n          \"options\": [\"second\"],\n          \"words\": \"On a weekend, the lead.\"\n        }\n      },\n      \"picked\": null,\n      \"said\": [\n        {\n          \"signal\": \"palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\",\n          \"words\": \"A refund above 300 euros waits for the lead.\"\n        }\n      ],\n      \"by\": \"member-7f3a\",\n      \"made_at\": \"2026-12-25T09:29:58Z\"\n    },\n    {\n      \"move_id\": \"019b5406-0020-7a3c-9e21-4f0d6b7c8a92\",\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"question_id\": \"019b5404-0011-7a3c-9e21-4f0d6b7c8a91\",\n      \"move\": \"ask\",\n      \"words\": \"Does a second person cost us a day?\",\n      \"answers\": null,\n      \"picked\": {\n        \"who\": {\n          \"options\": [\"second\"]\n        }\n      },\n      \"said\": [],\n      \"by\": \"member-7f3a\",\n      \"made_at\": \"2026-12-25T09:29:59Z\"\n    }\n  ]\n}\n",
        ),
        (
            "PlaceCleanedUp",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"Nothing of the place's work is left on its computer.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place_id\", \"launch_id\", \"lease_number\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "PlaceEnded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place's work ended: how, at which commit, and why. An end can come late, after its launch's lease took a newer number, since flume drops such a place only once the merge queue ended its submission with no merge. Such an end counts: `landed` ends the launch, and after `dropped` the launch goes on under the newer number.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"outcome\",\n    \"landed_revision\",\n    \"branch_head\",\n    \"is_branch_kept\",\n    \"had_nothing_to_land\",\n    \"reason\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"outcome\": {\n      \"$ref\": \"shared.schema.json#/$defs/ended\",\n      \"description\": \"How the work ended.\"\n    },\n    \"landed_revision\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision_or_none\",\n      \"description\": \"The commit that landed, or null where nothing landed.\"\n    },\n    \"branch_head\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision_or_none\",\n      \"description\": \"The branch's head at the end, or null where none was read.\"\n    },\n    \"is_branch_kept\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether flume keeps the branch.\"\n    },\n    \"had_nothing_to_land\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether a place that lands its work ended with nothing to land.\"\n    },\n    \"reason\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"Why it ended, or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n      \"lease_number\": 1,\n      \"outcome\": \"landed\",\n      \"landed_revision\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"branch_head\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"is_branch_kept\": true,\n      \"had_nothing_to_land\": false,\n      \"reason\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"outcome\": \"dropped\",\n      \"landed_revision\": null,\n      \"branch_head\": null,\n      \"is_branch_kept\": false,\n      \"had_nothing_to_land\": false,\n      \"reason\": {\n        \"text\": \"The work is not needed any more.\",\n        \"full_text_file\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"outcome\": \"done\",\n      \"landed_revision\": null,\n      \"branch_head\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"is_branch_kept\": false,\n      \"had_nothing_to_land\": true,\n      \"reason\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "PlaceLaunched",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place was launched, with everything that its launch settled. It is written before the worktree is made. A place launches once.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"planned_work\",\n    \"elaboration\",\n    \"closes_itself\",\n    \"intent\",\n    \"place_name\",\n    \"kind\",\n    \"repository\",\n    \"branch\",\n    \"base_branch\",\n    \"base_revision\",\n    \"base_source\",\n    \"declared_by\",\n    \"kind_source\",\n    \"kind_file\",\n    \"template_file\",\n    \"settings_file\",\n    \"params_file\",\n    \"stages\",\n    \"uses_merge_queue\",\n    \"promotion_policy\",\n    \"binding\",\n    \"brief\",\n    \"caller_reference\",\n    \"recipients\",\n    \"recipients_source\",\n    \"role\",\n    \"stream\",\n    \"stream_source\",\n    \"stream_selector\",\n    \"stream_control_id\",\n    \"priority\",\n    \"priority_source\",\n    \"priority_control_id\",\n    \"stall_after_seconds\",\n    \"fix_kind\",\n    \"fix_reference\",\n    \"notes_reference\",\n    \"claims_origin\",\n    \"merges_base_after_landing\",\n    \"delivery_key_random_part\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"planned_work\": {\n      \"$ref\": \"shared.schema.json#/$defs/planned_work_or_none\",\n      \"description\": \"The unit or the bolt of the drive's plan that the launch runs, or null for a launch by hand. By it flume knows a kept branch of the same unit from another unit's.\"\n    },\n    \"elaboration\": {\n      \"description\": \"The elaboration that the place runs, by its id in Rollway's store, or null for work that no elaboration started. Flume gives it to the place's agents as `BOOM_CORRELATION`, and the place's own id where it is null.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"closes_itself\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether the place's kind says that an elaboration it runs closes by itself. The kind says it by a key of the same name, false where it is left out. Whoever closes the elaboration reads it here, since no other store holds what a kind says.\"\n    },\n    \"intent\": {\n      \"$ref\": \"shared.schema.json#/$defs/intent_or_none\",\n      \"description\": \"The intent it serves, or null for none.\"\n    },\n    \"place_name\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The place's name.\"\n    },\n    \"kind\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The kind's name.\"\n    },\n    \"repository\": {\n      \"$ref\": \"shared.schema.json#/$defs/repository_or_none\",\n      \"description\": \"The repository, or null where its clone has no forge origin.\"\n    },\n    \"branch\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_branch\",\n      \"description\": \"The place's branch, or empty for a standing role's place.\"\n    },\n    \"base_branch\": {\n      \"$ref\": \"shared.schema.json#/$defs/branch\",\n      \"description\": \"The branch that it starts from and lands on.\"\n    },\n    \"base_revision\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision\",\n      \"description\": \"The base's commit that the place starts from.\"\n    },\n    \"base_source\": {\n      \"$ref\": \"shared.schema.json#/$defs/base_source\",\n      \"description\": \"Where that commit was read.\"\n    },\n    \"declared_by\": {\n      \"$ref\": \"shared.schema.json#/$defs/declared_by\",\n      \"description\": \"What declared the kind.\"\n    },\n    \"kind_source\": {\n      \"$ref\": \"shared.schema.json#/$defs/kind_source\",\n      \"description\": \"Where the kind was read.\"\n    },\n    \"kind_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file\",\n      \"description\": \"The SHA-256 of what flume keeps of the kind, made with a salt, so two launches of one kind have two.\"\n    },\n    \"template_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file_or_none\",\n      \"description\": \"The SHA-256 of the kind's statechart, or null for a kind with none.\"\n    },\n    \"settings_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file\",\n      \"description\": \"The SHA-256 of the file that holds the launch's settings.\"\n    },\n    \"params_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file_or_none\",\n      \"description\": \"The SHA-256 of the file that holds the launch's parameters, or null for none.\"\n    },\n    \"stages\": {\n      \"description\": \"The kind's stages, in order.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/stage\" }\n    },\n    \"uses_merge_queue\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether the place's work goes to the merge queue.\"\n    },\n    \"promotion_policy\": {\n      \"$ref\": \"shared.schema.json#/$defs/promotion_policy\",\n      \"description\": \"The promotion policy of the place's submission, as its launch names it. `auto` where the launch names none.\"\n    },\n    \"binding\": {\n      \"$ref\": \"shared.schema.json#/$defs/binding\",\n      \"description\": \"The profiles that the repository binds.\"\n    },\n    \"brief\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"What the launch asks for, or null.\"\n    },\n    \"caller_reference\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The caller's own name for the work, to find it by, or null.\"\n    },\n    \"recipients\": {\n      \"description\": \"Who gets the place's ends.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/address\" }\n    },\n    \"recipients_source\": {\n      \"$ref\": \"shared.schema.json#/$defs/recipients_source\",\n      \"description\": \"Where the launch took its recipients from.\"\n    },\n    \"role\": {\n      \"$ref\": \"shared.schema.json#/$defs/address_or_none\",\n      \"description\": \"The role's address for a standing role's place, else null.\"\n    },\n    \"stream\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The stream that the place's agents run in.\"\n    },\n    \"stream_source\": {\n      \"$ref\": \"shared.schema.json#/$defs/stream_source\",\n      \"description\": \"What named the stream.\"\n    },\n    \"stream_selector\": {\n      \"$ref\": \"shared.schema.json#/$defs/selector_or_none\",\n      \"description\": \"The selector of the setting that named the stream, or null.\"\n    },\n    \"stream_control_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/control_id_or_none\",\n      \"description\": \"The live control that named the stream, by its id, or null.\"\n    },\n    \"priority\": {\n      \"$ref\": \"shared.schema.json#/$defs/priority\",\n      \"description\": \"The place's priority at the launch.\"\n    },\n    \"priority_source\": {\n      \"$ref\": \"shared.schema.json#/$defs/priority_source\",\n      \"description\": \"What gave the priority.\"\n    },\n    \"priority_control_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/control_id_or_none\",\n      \"description\": \"The live control that gave the priority, by its id, or null.\"\n    },\n    \"stall_after_seconds\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"How many seconds the place may wait on a person or an agent before it is stalled.\"\n    },\n    \"fix_kind\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The kind that the place's fixes run as, or null for a place that launches none.\"\n    },\n    \"fix_reference\": {\n      \"$ref\": \"shared.schema.json#/$defs/fix_ref_or_none\",\n      \"description\": \"The base place that this place is a fix for, or null.\"\n    },\n    \"notes_reference\": {\n      \"$ref\": \"shared.schema.json#/$defs/notes_ref_or_none\",\n      \"description\": \"The notes that this place was launched for, or null.\"\n    },\n    \"claims_origin\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The origin that its claims are proposed on, or null for a place that proposes none.\"\n    },\n    \"merges_base_after_landing\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether a landing on its base starts a merge of the base into the place's branch.\"\n    },\n    \"delivery_key_random_part\": {\n      \"$ref\": \"shared.schema.json#/$defs/token\",\n      \"description\": \"The random part of the keys of the place's deliveries.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"planned_work\": null,\n      \"elaboration\": null,\n      \"closes_itself\": false,\n      \"intent\": null,\n      \"place_name\": \"store-drives\",\n      \"kind\": \"fix\",\n      \"repository\": \"acme/api\",\n      \"branch\": \"fix/store-drives\",\n      \"base_branch\": \"main\",\n      \"base_revision\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n      \"base_source\": \"merge_queue\",\n      \"declared_by\": \"flume\",\n      \"kind_source\": {\n        \"identity\": \"flume/fix@2\",\n        \"source\": \"flume\",\n        \"revision\": null,\n        \"hash\": null\n      },\n      \"kind_file\": \"1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a\",\n      \"template_file\": null,\n      \"settings_file\": \"2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b\",\n      \"params_file\": null,\n      \"stages\": [\"code\"],\n      \"uses_merge_queue\": true,\n      \"promotion_policy\": \"auto\",\n      \"binding\": {\n        \"place\": \"worktree\",\n        \"change\": \"openspec\",\n        \"merge_queue\": \"sluice\",\n        \"claims\": null\n      },\n      \"brief\": {\n        \"text\": \"Store each drive's rows.\",\n        \"full_text_file\": null\n      },\n      \"caller_reference\": null,\n      \"recipients\": [\"review\"],\n      \"recipients_source\": {\n        \"source_kind\": \"launch\",\n        \"standing_agent\": null,\n        \"address_source\": null\n      },\n      \"role\": null,\n      \"stream\": \"default\",\n      \"stream_source\": \"default\",\n      \"stream_selector\": null,\n      \"stream_control_id\": null,\n      \"priority\": 0,\n      \"priority_source\": \"launch\",\n      \"priority_control_id\": null,\n      \"stall_after_seconds\": 300,\n      \"fix_kind\": null,\n      \"fix_reference\": null,\n      \"notes_reference\": null,\n      \"claims_origin\": null,\n      \"merges_base_after_landing\": false,\n      \"delivery_key_random_part\": \"b7c1e2\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n      \"launch_id\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n      \"lease_number\": 1,\n      \"planned_work\": {\n        \"work_type\": \"unit\",\n        \"work_id\": \"554bbe2532433dc4b4c79ab0d4fa6780\"\n      },\n      \"elaboration\": null,\n      \"closes_itself\": false,\n      \"intent\": {\n        \"name\": \"steady-stores\",\n        \"digest\": \"3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c\"\n      },\n      \"place_name\": \"keeps-a-store\",\n      \"kind\": \"change\",\n      \"repository\": null,\n      \"branch\": \"change/keeps-a-store\",\n      \"base_branch\": \"bolt/stores\",\n      \"base_revision\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n      \"base_source\": \"origin\",\n      \"declared_by\": \"repository\",\n      \"kind_source\": {\n        \"identity\": \"acme/change@5\",\n        \"source\": \"repository\",\n        \"revision\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n        \"hash\": \"4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d\"\n      },\n      \"kind_file\": \"1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a\",\n      \"template_file\": \"6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e\",\n      \"settings_file\": \"2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b\",\n      \"params_file\": \"7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f\",\n      \"stages\": [\"propose\", \"apply\", \"verify\"],\n      \"uses_merge_queue\": true,\n      \"promotion_policy\": \"manual\",\n      \"binding\": {\n        \"place\": \"worktree\",\n        \"change\": \"openspec\",\n        \"merge_queue\": \"sluice\",\n        \"claims\": null\n      },\n      \"brief\": null,\n      \"caller_reference\": \"acme/12\",\n      \"recipients\": [],\n      \"recipients_source\": {\n        \"source_kind\": \"standing\",\n        \"standing_agent\": \"planner\",\n        \"address_source\": \"host\"\n      },\n      \"role\": null,\n      \"stream\": \"work\",\n      \"stream_source\": \"host_kind\",\n      \"stream_selector\": {\n        \"repository\": null,\n        \"kind\": \"change\"\n      },\n      \"stream_control_id\": null,\n      \"priority\": 5,\n      \"priority_source\": \"offer\",\n      \"priority_control_id\": null,\n      \"stall_after_seconds\": 300,\n      \"fix_kind\": null,\n      \"fix_reference\": null,\n      \"notes_reference\": null,\n      \"claims_origin\": null,\n      \"merges_base_after_landing\": false,\n      \"delivery_key_random_part\": \"b7c1e2\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"7d3e1f5a92b84c06a1d9e4f7c2b85036\",\n      \"launch_id\": \"invoice-export-7\",\n      \"lease_number\": null,\n      \"planned_work\": null,\n      \"elaboration\": null,\n      \"closes_itself\": false,\n      \"intent\": {\n        \"name\": \"steady-stores\",\n        \"digest\": null\n      },\n      \"place_name\": \"name-drives\",\n      \"kind\": \"fix\",\n      \"repository\": \"acme/api\",\n      \"branch\": \"fix/name-drives\",\n      \"base_branch\": \"main\",\n      \"base_revision\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n      \"base_source\": \"merge_queue\",\n      \"declared_by\": \"flume\",\n      \"kind_source\": {\n        \"identity\": \"flume/fix@2\",\n        \"source\": \"flume\",\n        \"revision\": null,\n        \"hash\": null\n      },\n      \"kind_file\": \"1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a\",\n      \"template_file\": null,\n      \"settings_file\": \"2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b\",\n      \"params_file\": null,\n      \"stages\": [\"code\"],\n      \"uses_merge_queue\": true,\n      \"promotion_policy\": \"auto\",\n      \"binding\": {\n        \"place\": \"worktree\",\n        \"change\": \"openspec\",\n        \"merge_queue\": \"sluice\",\n        \"claims\": null\n      },\n      \"brief\": {\n        \"text\": \"Name each drive's rows.\",\n        \"full_text_file\": null\n      },\n      \"caller_reference\": null,\n      \"recipients\": [\"fix/store-drives\"],\n      \"recipients_source\": {\n        \"source_kind\": \"place_agent\",\n        \"standing_agent\": null,\n        \"address_source\": null\n      },\n      \"role\": null,\n      \"stream\": \"default\",\n      \"stream_source\": \"default\",\n      \"stream_selector\": null,\n      \"stream_control_id\": null,\n      \"priority\": 0,\n      \"priority_source\": \"launch\",\n      \"priority_control_id\": null,\n      \"stall_after_seconds\": 300,\n      \"fix_kind\": null,\n      \"fix_reference\": null,\n      \"notes_reference\": null,\n      \"claims_origin\": null,\n      \"merges_base_after_landing\": false,\n      \"delivery_key_random_part\": \"c4d9f3\",\n      \"cause\": \"019b5400-0002-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"2c6f8e0b4d1a4f739b5e7d2a8c0f1e36\",\n      \"launch_id\": \"lch-3f9d1c7e5b2a4860917d3e8f6c4b2a10\",\n      \"lease_number\": 1,\n      \"planned_work\": null,\n      \"elaboration\": \"0c5e7a1b2d3f4a5b6c7d8e9f00112233\",\n      \"closes_itself\": true,\n      \"intent\": {\n        \"name\": \"steady-stores\",\n        \"digest\": null\n      },\n      \"place_name\": \"who-checks-a-refund\",\n      \"kind\": \"research\",\n      \"repository\": \"acme/api\",\n      \"branch\": \"research/who-checks-a-refund\",\n      \"base_branch\": \"main\",\n      \"base_revision\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n      \"base_source\": \"merge_queue\",\n      \"declared_by\": \"flume\",\n      \"kind_source\": {\n        \"identity\": \"flume/research@1\",\n        \"source\": \"flume\",\n        \"revision\": null,\n        \"hash\": null\n      },\n      \"kind_file\": \"1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a\",\n      \"template_file\": null,\n      \"settings_file\": \"2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b\",\n      \"params_file\": null,\n      \"stages\": [\"research\"],\n      \"uses_merge_queue\": false,\n      \"promotion_policy\": \"auto\",\n      \"binding\": {\n        \"place\": \"worktree\",\n        \"change\": \"openspec\",\n        \"merge_queue\": \"sluice\",\n        \"claims\": null\n      },\n      \"brief\": {\n        \"text\": \"Find who checks a refund.\",\n        \"full_text_file\": null\n      },\n      \"caller_reference\": null,\n      \"recipients\": [],\n      \"recipients_source\": {\n        \"source_kind\": \"launch\",\n        \"standing_agent\": null,\n        \"address_source\": null\n      },\n      \"role\": null,\n      \"stream\": \"default\",\n      \"stream_source\": \"default\",\n      \"stream_selector\": null,\n      \"stream_control_id\": null,\n      \"priority\": 0,\n      \"priority_source\": \"offer\",\n      \"priority_control_id\": null,\n      \"stall_after_seconds\": 300,\n      \"fix_kind\": null,\n      \"fix_reference\": null,\n      \"notes_reference\": null,\n      \"claims_origin\": null,\n      \"merges_base_after_landing\": false,\n      \"delivery_key_random_part\": \"c4d9f3\",\n      \"cause\": \"019b5400-0002-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "PlacePriorityChanged",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place's priority changed.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"priority\",\n    \"priority_source\",\n    \"control_id\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"priority\": {\n      \"$ref\": \"shared.schema.json#/$defs/priority\",\n      \"description\": \"The place's priority from now on.\"\n    },\n    \"priority_source\": {\n      \"$ref\": \"shared.schema.json#/$defs/priority_source\",\n      \"description\": \"What gave it.\"\n    },\n    \"control_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/control_id_or_none\",\n      \"description\": \"The live control that gave it, by its id, or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"priority\": 5,\n      \"priority_source\": \"caller\",\n      \"control_id\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"priority\": -5,\n      \"priority_source\": \"control\",\n      \"control_id\": \"ctl-3fa85f64\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "PlaceProblemFound",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"Something of a place's work failed, and its status shows it.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place_id\", \"launch_id\", \"lease_number\", \"error_text\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"error_text\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"What went wrong, or null where nothing said.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"error_text\": {\n        \"text\": \"The agent's session could not be closed.\",\n        \"full_text_file\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"error_text\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "PlaceStreamChanged",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place's next agents run in another stream.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"stream\",\n    \"stream_source\",\n    \"stream_selector\",\n    \"control_id\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"stream\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The stream, by its name.\"\n    },\n    \"stream_source\": {\n      \"$ref\": \"shared.schema.json#/$defs/stream_source\",\n      \"description\": \"What named the stream.\"\n    },\n    \"stream_selector\": {\n      \"$ref\": \"shared.schema.json#/$defs/selector_or_none\",\n      \"description\": \"The selector of the setting that named it, or null.\"\n    },\n    \"control_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/control_id_or_none\",\n      \"description\": \"The live control that moved it, by its id, or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"stream\": \"work\",\n      \"stream_source\": \"move\",\n      \"stream_selector\": null,\n      \"control_id\": \"ctl-3fa85f64\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "PromptReceived",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run's agent has its prompt.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place_id\", \"launch_id\", \"lease_number\", \"run_id\", \"resume_number\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"resume_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"Which resume of the run it was: 0 for its first session.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"resume_number\": 0,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "PromptSent",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run's prompt was sent to its agent.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"run_id\",\n    \"resume_number\",\n    \"attempt\",\n    \"prompt_file\",\n    \"conversation_carried\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"resume_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"Which resume of the run it was: 0 for its first session.\"\n    },\n    \"attempt\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"Which attempt it was, from 1.\"\n    },\n    \"prompt_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file\",\n      \"description\": \"The SHA-256 of the file that holds the prompt.\"\n    },\n    \"conversation_carried\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether the agent goes on in an earlier conversation.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"resume_number\": 0,\n      \"attempt\": 1,\n      \"prompt_file\": \"5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c\",\n      \"conversation_carried\": false,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "QuestionAnswered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place's question was answered, by whoever answered it. `prerequisites` names work that comes first, and the place goes on by itself once all of it is there. At most one of a work's `channel` and `installation` is set, and `soak_time` only beside `installation`: the writer holds it.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"question_id\",\n    \"answer_text\",\n    \"prerequisites\",\n    \"answered_by\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"question_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/question_id\",\n      \"description\": \"The question.\"\n    },\n    \"answer_text\": {\n      \"$ref\": \"shared.schema.json#/$defs/text\",\n      \"description\": \"The answer.\"\n    },\n    \"prerequisites\": {\n      \"description\": \"The other work that must come first, one entry for each. The place waits for all of it, with one wait for each. Empty where the answer names no work.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/work\" }\n    },\n    \"answered_by\": {\n      \"$ref\": \"shared.schema.json#/$defs/address_or_none\",\n      \"description\": \"Who answered, or null where the caller gave no name.\"\n    },\n    \"answers\": {\n      \"$ref\": \"shared.schema.json#/$defs/answers\",\n      \"description\": \"The answer to a question that was asked as a set, whole, by each part. Each secret and each path is taken out of its words. `answer_text` says it in one text beside it. Left out where the question had its text alone, where somebody answered in one text, as from the command line, or where an older Flume wrote the event.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"question_id\": \"019b5404-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"answer_text\": {\n        \"text\": \"Use the second form.\",\n        \"full_text_file\": null\n      },\n      \"prerequisites\": [],\n      \"answered_by\": \"ada\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"question_id\": \"019b5404-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"answer_text\": {\n        \"text\": \"Yes, once these three are there.\",\n        \"full_text_file\": null\n      },\n      \"prerequisites\": [\n        {\n          \"place_id\": null,\n          \"repository\": \"acme/site\",\n          \"name\": \"write-the-rows\",\n          \"channel\": null,\n          \"installation\": null,\n          \"soak_time\": null\n        },\n        {\n          \"place_id\": null,\n          \"repository\": \"acme/parser\",\n          \"name\": \"the-parser-reads-lists\",\n          \"channel\": \"parser/team\",\n          \"installation\": null,\n          \"soak_time\": null\n        },\n        {\n          \"place_id\": null,\n          \"repository\": \"acme/api\",\n          \"name\": \"the-api-gives-sign-in-codes\",\n          \"channel\": null,\n          \"installation\": \"api/production\",\n          \"soak_time\": \"1d\"\n        }\n      ],\n      \"answered_by\": \"ada\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"question_id\": \"019b5404-0011-7a3c-9e21-4f0d6b7c8a91\",\n      \"answer_text\": {\n        \"text\": \"A second person.\",\n        \"full_text_file\": null\n      },\n      \"prerequisites\": [],\n      \"answered_by\": \"ada\",\n      \"answers\": {\n        \"who\": {\n          \"options\": [\"second\"]\n        }\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "QuestionAsked",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place waits on somebody's answer. A question asked again has a new id and a new key.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"question_id\",\n    \"question_key\",\n    \"stage\",\n    \"region_state\",\n    \"question_text\",\n    \"addressee\",\n    \"allowed_moves\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"question_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/question_id\",\n      \"description\": \"The question's id.\"\n    },\n    \"question_key\": {\n      \"$ref\": \"shared.schema.json#/$defs/question_key\",\n      \"description\": \"The question's key.\"\n    },\n    \"stage\": {\n      \"$ref\": \"shared.schema.json#/$defs/stage_or_none\",\n      \"description\": \"The stage that asks, or null where the whole place or a region of its statechart does.\"\n    },\n    \"region_state\": {\n      \"$ref\": \"shared.schema.json#/$defs/region_state_or_none\",\n      \"description\": \"The region of the statechart that asks, and its state. Null for a stage's question.\"\n    },\n    \"question_text\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"What is asked, or null where the moves say it all.\"\n    },\n    \"addressee\": {\n      \"$ref\": \"shared.schema.json#/$defs/address_or_none\",\n      \"description\": \"The role that is to answer, whose agent then does, or null where the place's recipients answer.\"\n    },\n    \"allowed_moves\": {\n      \"description\": \"The moves that it takes. It holds `ask` only where an agent stands behind the question: there is nobody to ask behind a question of a statechart or of the merge queue.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/move\" }\n    },\n    \"question_set\": {\n      \"$ref\": \"shared.schema.json#/$defs/set\",\n      \"description\": \"The question as a set of parts, each with how a person answers it. `question_text` says it in one text beside it. It never changes under the question's id: a changed set is a new question. Flume asks no set that holds a secret or a path of the computer. Left out where the question has its text alone, or where an older Flume wrote the event.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"question_id\": \"019b5404-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"question_key\": \"code/1/ended-short\",\n      \"stage\": \"code\",\n      \"region_state\": null,\n      \"question_text\": {\n        \"text\": \"Which of the two forms do you want?\",\n        \"full_text_file\": null\n      },\n      \"addressee\": null,\n      \"allowed_moves\": [\"answer\", \"drop\"],\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"question_id\": \"019b5404-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"question_key\": \"code/1/lost\",\n      \"stage\": \"code\",\n      \"region_state\": null,\n      \"question_text\": null,\n      \"addressee\": \"review\",\n      \"allowed_moves\": [\"retry\", \"drop\"],\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"question_id\": \"019b5404-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"question_key\": \"main#1\",\n      \"stage\": null,\n      \"region_state\": {\n        \"region\": \"main\",\n        \"state\": \"main.asks_to_go_on\",\n        \"entered_at\": \"2026-12-25T09:30:00Z\"\n      },\n      \"question_text\": {\n        \"text\": \"Does the work go on?\",\n        \"full_text_file\": null\n      },\n      \"addressee\": null,\n      \"allowed_moves\": [\"answer\", \"drop\"],\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"question_id\": \"019b5404-0011-7a3c-9e21-4f0d6b7c8a91\",\n      \"question_key\": \"code/1/ended-short\",\n      \"stage\": \"code\",\n      \"region_state\": null,\n      \"question_text\": {\n        \"text\": \"Who may give a refund over £500?\",\n        \"full_text_file\": null\n      },\n      \"addressee\": null,\n      \"allowed_moves\": [\"answer\", \"ask\", \"drop\"],\n      \"question_set\": {\n        \"questions\": [\n          {\n            \"id\": \"who\",\n            \"text\": \"Who may give a refund over £500?\",\n            \"answer\": \"one\",\n            \"options\": [\n              {\n                \"id\": \"second\",\n                \"label\": \"A second person\",\n                \"detail\": \"Anyone else on support says yes first.\",\n                \"writes\": [\n                  {\n                    \"claim\": \"how-a-refund-is-given\",\n                    \"paragraph\": 1,\n                    \"words\": \"Support can refund any order up to £500. Above £500, a second person on support says yes first.\"\n                  }\n                ]\n              },\n              {\n                \"id\": \"lead\",\n                \"label\": \"The team's lead\",\n                \"detail\": \"The lead of support says yes first.\"\n              }\n            ],\n            \"advice\": {\n              \"option\": \"second\",\n              \"why\": \"A second person is there on each shift, and the lead is not.\"\n            }\n          }\n        ]\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "QuestionAskedBack",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A person asked something back in place of an answer to a place's question. It ends the question under its id, and neither `QuestionAnswered` nor `AnswerReceived` is written for it. The agent gets the words as it gets a message, and asks the set again.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"question_id\",\n    \"words\",\n    \"picked\",\n    \"asked_by\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"question_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/question_id\",\n      \"description\": \"The question that the person asked back on.\"\n    },\n    \"words\": {\n      \"$ref\": \"shared.schema.json#/$defs/text\",\n      \"description\": \"What the person asked back.\"\n    },\n    \"picked\": {\n      \"$ref\": \"shared.schema.json#/$defs/answers\",\n      \"description\": \"What the person had picked till then, by each part of the set, in the form of an answer: `{}` where nothing. It is no answer. Each secret and each path is taken out of its words.\"\n    },\n    \"asked_by\": {\n      \"$ref\": \"shared.schema.json#/$defs/address_or_none\",\n      \"description\": \"Who asked back, or null where the caller gave no name.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"question_id\": \"019b5404-0011-7a3c-9e21-4f0d6b7c8a91\",\n      \"words\": { \"text\": \"Does a second person cost us a day?\", \"full_text_file\": null },\n      \"picked\": { \"who\": { \"options\": [\"second\"] } },\n      \"asked_by\": \"ada\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"question_id\": \"019b5404-0011-7a3c-9e21-4f0d6b7c8a91\",\n      \"words\": { \"text\": \"What is a refund here?\", \"full_text_file\": null },\n      \"picked\": {},\n      \"asked_by\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "RetryRequested",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A caller asked to start a stage or the submission again. `prerequisites` names work that comes first, and the place goes on by itself once all of it is there. At most one of a work's `channel` and `installation` is set, and `soak_time` only beside `installation`: the writer holds it.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"retry_target\",\n    \"stage\",\n    \"instructions\",\n    \"prerequisites\",\n    \"requested_by\",\n    \"forced\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"retry_target\": {\n      \"$ref\": \"shared.schema.json#/$defs/retry_target\",\n      \"description\": \"What starts again.\"\n    },\n    \"stage\": {\n      \"$ref\": \"shared.schema.json#/$defs/stage_or_none\",\n      \"description\": \"The stage named, or null where the retry names none.\"\n    },\n    \"instructions\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"What the caller tells the next run, or null.\"\n    },\n    \"prerequisites\": {\n      \"description\": \"Work that comes first.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/work\" }\n    },\n    \"requested_by\": {\n      \"$ref\": \"shared.schema.json#/$defs/address_or_none\",\n      \"description\": \"Who asked for it, or null where the caller gave no name.\"\n    },\n    \"forced\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether the caller forced it, though the agent was at work.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"retry_target\": \"stage\",\n      \"stage\": \"code\",\n      \"instructions\": {\n        \"text\": \"Go on once the client's new names are merged.\",\n        \"full_text_file\": null\n      },\n      \"prerequisites\": [\n        {\n          \"place_id\": null,\n          \"repository\": \"acme/api\",\n          \"name\": \"the-client-takes-the-new-names\",\n          \"channel\": null,\n          \"installation\": null,\n          \"soak_time\": null\n        }\n      ],\n      \"requested_by\": \"ada\",\n      \"forced\": false,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"retry_target\": \"submission\",\n      \"stage\": null,\n      \"instructions\": null,\n      \"prerequisites\": [],\n      \"requested_by\": null,\n      \"forced\": true,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "RoleWakeFailed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A role could not be started for a delivery, which still waits for it.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"x-skippable\": true,\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place_id\", \"launch_id\", \"lease_number\", \"role\", \"reason\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"role\": {\n      \"$ref\": \"shared.schema.json#/$defs/address\",\n      \"description\": \"The role's address.\"\n    },\n    \"reason\": {\n      \"$ref\": \"shared.schema.json#/$defs/text\",\n      \"description\": \"The words that say why.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"role\": \"review\",\n      \"reason\": {\n        \"text\": \"The role's stream has no room.\",\n        \"full_text_file\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "RoleWakeFailureEnded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The wake of a role that had failed is over: the role was started, or its delivery was read.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"x-skippable\": true,\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place_id\", \"launch_id\", \"lease_number\", \"role\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"role\": {\n      \"$ref\": \"shared.schema.json#/$defs/address\",\n      \"description\": \"The role's address.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"role\": \"review\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "SessionClosed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run's session was closed.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"run_id\",\n    \"reason\",\n    \"hibernation_reason\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"reason\": {\n      \"$ref\": \"shared.schema.json#/$defs/closed_by\",\n      \"description\": \"Why it was closed.\"\n    },\n    \"hibernation_reason\": {\n      \"$ref\": \"shared.schema.json#/$defs/hibernated_by_or_none\",\n      \"description\": \"Why it hibernated, where `reason` is `hibernated`. Or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"reason\": \"time_ran_out\",\n      \"hibernation_reason\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"reason\": \"hibernated\",\n      \"hibernation_reason\": \"idle\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "SessionHibernated",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The session of a conversation hibernated: its agent ended, and the conversation is kept.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place_id\", \"launch_id\", \"lease_number\", \"run_id\", \"reason\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"reason\": {\n      \"$ref\": \"shared.schema.json#/$defs/hibernated_by\",\n      \"description\": \"Why it hibernated.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"reason\": \"idle\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "SessionKeptOpen",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run ended, and its agent is kept open for an answer.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place_id\", \"launch_id\", \"lease_number\", \"run_id\", \"until_at\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"until_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"Until when it is kept open.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"until_at\": \"2026-12-25T10:30:00Z\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "SessionResumed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The session of a conversation that hibernated goes on.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"run_id\",\n    \"resume_number\",\n    \"resumed_by\",\n    \"start_file\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"resume_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"Which resume of the run it is, from 1.\"\n    },\n    \"resumed_by\": {\n      \"$ref\": \"shared.schema.json#/$defs/resumed_by\",\n      \"description\": \"What resumed it.\"\n    },\n    \"start_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file\",\n      \"description\": \"The SHA-256 of the file that holds the resumed start's settings and its record.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"resume_number\": 1,\n      \"resumed_by\": \"answer\",\n      \"start_file\": \"5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "SessionWentIdle",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The session of an open conversation went idle.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place_id\", \"launch_id\", \"lease_number\", \"run_id\", \"quiet_since_at\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"quiet_since_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When the conversation went quiet.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"quiet_since_at\": \"2026-12-25T09:20:00Z\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "SetupStepFinished",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A step of a place's setup finished. What its command printed stays on the computer.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"call_id\",\n    \"step\",\n    \"passed\",\n    \"output_file\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"call_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/call_id\",\n      \"description\": \"The call that ran the setup.\"\n    },\n    \"step\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The step's name.\"\n    },\n    \"passed\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether the step passed.\"\n    },\n    \"output_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file_or_none\",\n      \"description\": \"The SHA-256 of the file that holds what the step printed, or null where it printed nothing.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"call_id\": \"019b5401-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"step\": \"toolchain\",\n      \"passed\": true,\n      \"output_file\": \"5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StageEnded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run ended, with everything that its end gave.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"run_id\",\n    \"stage\",\n    \"end_number\",\n    \"outcome\",\n    \"branch_head\",\n    \"report_file\",\n    \"closing_message\",\n    \"stop_short_reason\",\n    \"addressee\",\n    \"last_words_file\",\n    \"undelivered_commits\",\n    \"undelivered_commit_count\",\n    \"recorded_items_file\",\n    \"task_group\",\n    \"exit_code\",\n    \"output_file\",\n    \"settings_difference\",\n    \"answer_count\",\n    \"claims_origin_without_review\",\n    \"runs_again\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"stage\": {\n      \"$ref\": \"shared.schema.json#/$defs/stage\",\n      \"description\": \"The stage.\"\n    },\n    \"end_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/count\",\n      \"description\": \"Which end of the run it is, from 1.\"\n    },\n    \"outcome\": {\n      \"$ref\": \"shared.schema.json#/$defs/outcome\",\n      \"description\": \"How it ended.\"\n    },\n    \"branch_head\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision_or_none\",\n      \"description\": \"The branch's head at the end, or null for a place with no branch.\"\n    },\n    \"report_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file_or_none\",\n      \"description\": \"The SHA-256 of the run's report, or null for none.\"\n    },\n    \"closing_message\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"The words that it ended with, or null.\"\n    },\n    \"stop_short_reason\": {\n      \"$ref\": \"shared.schema.json#/$defs/needs_or_none\",\n      \"description\": \"Why its agent stopped short, or null where it did not.\"\n    },\n    \"addressee\": {\n      \"$ref\": \"shared.schema.json#/$defs/address_or_none\",\n      \"description\": \"The role that a stop-short is for, or null for the place's recipients.\"\n    },\n    \"last_words_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file_or_none\",\n      \"description\": \"The SHA-256 of the agent's last words, or null.\"\n    },\n    \"undelivered_commits\": {\n      \"description\": \"The newest 500 commits that the run made on the branch, where it did not deliver.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/revision\" }\n    },\n    \"undelivered_commit_count\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"How many commits the run made on the branch, where it did not deliver.\"\n    },\n    \"recorded_items_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file_or_none\",\n      \"description\": \"The SHA-256 of the file that lists what the run recorded as made, or null.\"\n    },\n    \"task_group\": {\n      \"$ref\": \"shared.schema.json#/$defs/task_group_or_none\",\n      \"description\": \"The task group that it was given, or null.\"\n    },\n    \"exit_code\": {\n      \"$ref\": \"shared.schema.json#/$defs/int_or_none\",\n      \"description\": \"The exit code as the shell gives it: 128 and the signal's number where a signal ended the program. Null where no exit was recorded.\"\n    },\n    \"output_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file_or_none\",\n      \"description\": \"The SHA-256 of its command's output, or null for an agent.\"\n    },\n    \"settings_difference\": {\n      \"$ref\": \"shared.schema.json#/$defs/settings_difference_or_none\",\n      \"description\": \"How its agent began otherwise than asked, or null.\"\n    },\n    \"answer_count\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"How many answers its agent took in its session.\"\n    },\n    \"claims_origin_without_review\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The claims' origin that held no review of a stage that proposes, or null.\"\n    },\n    \"runs_again\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether the stage runs again, since its work isn't whole yet.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"stage\": \"code\",\n      \"end_number\": 1,\n      \"outcome\": \"delivered\",\n      \"branch_head\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"report_file\": \"5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c\",\n      \"closing_message\": null,\n      \"stop_short_reason\": null,\n      \"addressee\": null,\n      \"last_words_file\": null,\n      \"undelivered_commits\": [],\n      \"undelivered_commit_count\": 0,\n      \"recorded_items_file\": null,\n      \"task_group\": null,\n      \"exit_code\": null,\n      \"output_file\": null,\n      \"settings_difference\": null,\n      \"answer_count\": 0,\n      \"claims_origin_without_review\": null,\n      \"runs_again\": false,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"stage\": \"code\",\n      \"end_number\": 1,\n      \"outcome\": \"ended_short\",\n      \"branch_head\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"report_file\": null,\n      \"closing_message\": {\n        \"text\": \"Which of the two forms do you want?\",\n        \"full_text_file\": null\n      },\n      \"stop_short_reason\": \"needs_answer\",\n      \"addressee\": null,\n      \"last_words_file\": null,\n      \"undelivered_commits\": [\"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\"],\n      \"undelivered_commit_count\": 1,\n      \"recorded_items_file\": null,\n      \"task_group\": null,\n      \"exit_code\": null,\n      \"output_file\": null,\n      \"settings_difference\": null,\n      \"answer_count\": 0,\n      \"claims_origin_without_review\": null,\n      \"runs_again\": false,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"stage\": \"code\",\n      \"end_number\": 1,\n      \"outcome\": \"failed\",\n      \"branch_head\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"report_file\": null,\n      \"closing_message\": null,\n      \"stop_short_reason\": null,\n      \"addressee\": null,\n      \"last_words_file\": null,\n      \"undelivered_commits\": [],\n      \"undelivered_commit_count\": 0,\n      \"recorded_items_file\": null,\n      \"task_group\": null,\n      \"exit_code\": 1,\n      \"output_file\": \"5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c\",\n      \"settings_difference\": null,\n      \"answer_count\": 0,\n      \"claims_origin_without_review\": null,\n      \"runs_again\": false,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"stage\": \"code\",\n      \"end_number\": 1,\n      \"outcome\": \"delivered\",\n      \"branch_head\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"report_file\": \"5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c\",\n      \"closing_message\": null,\n      \"stop_short_reason\": null,\n      \"addressee\": null,\n      \"last_words_file\": null,\n      \"undelivered_commits\": [],\n      \"undelivered_commit_count\": 0,\n      \"recorded_items_file\": null,\n      \"task_group\": {\n        \"index\": 0,\n        \"written_number\": \"1\",\n        \"task_count\": 4\n      },\n      \"exit_code\": null,\n      \"output_file\": null,\n      \"settings_difference\": null,\n      \"answer_count\": 0,\n      \"claims_origin_without_review\": null,\n      \"runs_again\": true,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StageEntered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place entered a stage, for the first time or again.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"stage_path\",\n    \"entry_number\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"stage_path\": {\n      \"$ref\": \"shared.schema.json#/$defs/stage\",\n      \"description\": \"The stage, by its path in the statechart.\"\n    },\n    \"entry_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"Which entry of the stage it is, from 1.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"stage_path\": \"main.move\",\n      \"entry_number\": 2,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StageRecovered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run that was read as stuck, or as never begun, goes on.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place_id\", \"launch_id\", \"lease_number\", \"run_id\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StageSessionAdded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"An entry of a statechart's stage got one more agent or command.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"stage_path\",\n    \"entry_number\",\n    \"session_number\",\n    \"declaration_file\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"stage_path\": {\n      \"$ref\": \"shared.schema.json#/$defs/stage\",\n      \"description\": \"The stage, by its path in the statechart.\"\n    },\n    \"entry_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"Which entry of the stage it is.\"\n    },\n    \"session_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"The number of the agent or the command in the entry.\"\n    },\n    \"declaration_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file\",\n      \"description\": \"The SHA-256 of the file that declares its part.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"stage_path\": \"main.move\",\n      \"entry_number\": 1,\n      \"session_number\": 2,\n      \"declaration_file\": \"5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StageStartDelayEnded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"What delayed a stage's start is over.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place_id\", \"launch_id\", \"lease_number\", \"stage\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"stage\": {\n      \"$ref\": \"shared.schema.json#/$defs/stage\",\n      \"description\": \"The stage.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"stage\": \"code\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StageStartDelayed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A stage can't start yet, since the host, its stream or its account has no room. Which of them lacks room can change while it waits, so flume works it out at each read.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"stage\",\n    \"instructions\",\n    \"earlier_conversation\",\n    \"deliverable_baseline\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"stage\": {\n      \"$ref\": \"shared.schema.json#/$defs/stage\",\n      \"description\": \"The stage.\"\n    },\n    \"instructions\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"What the stage starts with once it has room, or null.\"\n    },\n    \"earlier_conversation\": {\n      \"$ref\": \"shared.schema.json#/$defs/carry_or_none\",\n      \"description\": \"The conversation that it carries, or null.\"\n    },\n    \"deliverable_baseline\": {\n      \"$ref\": \"shared.schema.json#/$defs/counted_or_none\",\n      \"description\": \"The start that the stage's deliverable will count from. Or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"stage\": \"code\",\n      \"instructions\": {\n        \"text\": \"Store each drive's rows.\",\n        \"full_text_file\": null\n      },\n      \"earlier_conversation\": null,\n      \"deliverable_baseline\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"stage\": \"code\",\n      \"instructions\": {\n        \"text\": \"Yes, use the second form.\",\n        \"full_text_file\": null\n      },\n      \"earlier_conversation\": {\n        \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n        \"resume_number\": 0,\n        \"reason\": \"hibernated\",\n        \"conversation_carried\": true,\n        \"carry_failure_reason\": null,\n        \"resumed_by\": \"answer\"\n      },\n      \"deliverable_baseline\": {\n        \"run_number\": 1,\n        \"started_at\": \"2026-12-25T09:00:00Z\",\n        \"branch_head\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n        \"recorded_item_count\": 0,\n        \"boom_entry\": null,\n        \"boom_entry_unread_reason\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"stage\": \"propose\",\n      \"instructions\": null,\n      \"earlier_conversation\": null,\n      \"deliverable_baseline\": {\n        \"run_number\": 1,\n        \"started_at\": \"2026-12-25T08:10:00Z\",\n        \"branch_head\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n        \"recorded_item_count\": 0,\n        \"boom_entry\": null,\n        \"boom_entry_unread_reason\": {\n          \"text\": \"Boom did not answer.\",\n          \"full_text_file\": null\n        }\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"stage\": \"code\",\n      \"instructions\": null,\n      \"earlier_conversation\": null,\n      \"deliverable_baseline\": {\n        \"run_number\": 1,\n        \"started_at\": \"2026-12-25T08:10:00Z\",\n        \"branch_head\": null,\n        \"recorded_item_count\": 0,\n        \"boom_entry\": null,\n        \"boom_entry_unread_reason\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StageStartRefused",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The start of a stage was refused, because a part of it or a setting is missing.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"stage\",\n    \"unfilled_part\",\n    \"is_setting_missing\",\n    \"reason\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"stage\": {\n      \"$ref\": \"shared.schema.json#/$defs/stage\",\n      \"description\": \"The stage.\"\n    },\n    \"unfilled_part\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The part that could not be filled, or null.\"\n    },\n    \"is_setting_missing\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether a setting is missing. `reason` names it.\"\n    },\n    \"reason\": {\n      \"$ref\": \"shared.schema.json#/$defs/text\",\n      \"description\": \"The words that say why.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"stage\": \"code\",\n      \"unfilled_part\": null,\n      \"is_setting_missing\": true,\n      \"reason\": {\n        \"text\": \"The host's environment does not set CACHE_DIR.\",\n        \"full_text_file\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"stage\": \"propose\",\n      \"unfilled_part\": \"claims\",\n      \"is_setting_missing\": false,\n      \"reason\": {\n        \"text\": \"The repository binds no claims.\",\n        \"full_text_file\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StageStarted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run of a stage started, with everything that its start settled. It is written before the agent is opened.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"run_id\",\n    \"stage\",\n    \"run_number\",\n    \"runs_command\",\n    \"program\",\n    \"setting_sources\",\n    \"start_file\",\n    \"pool\",\n    \"account\",\n    \"account_source\",\n    \"branch_head\",\n    \"recorded_item_count\",\n    \"deliverable_baseline\",\n    \"boom_entry\",\n    \"boom_entry_unread_reason\",\n    \"instructions\",\n    \"task_group\",\n    \"allowed_addressees\",\n    \"earlier_conversation\",\n    \"session_name\",\n    \"session_source\",\n    \"label\",\n    \"label_source\",\n    \"stream\",\n    \"program_settings_status\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run's id.\"\n    },\n    \"stage\": {\n      \"$ref\": \"shared.schema.json#/$defs/stage\",\n      \"description\": \"The stage.\"\n    },\n    \"run_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/count\",\n      \"description\": \"The run's number in its stage, from 1.\"\n    },\n    \"runs_command\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether it runs a command and no agent.\"\n    },\n    \"program\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The program that it runs.\"\n    },\n    \"setting_sources\": {\n      \"description\": \"Which layer gave each setting. No value is here.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/setting_source\" }\n    },\n    \"start_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file\",\n      \"description\": \"The SHA-256 of the file that holds the start's settings and its record.\"\n    },\n    \"pool\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The pool of its account, or null where it runs under none.\"\n    },\n    \"account\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The account's name, or null where it runs under none.\"\n    },\n    \"account_source\": {\n      \"$ref\": \"shared.schema.json#/$defs/account_source_or_none\",\n      \"description\": \"How the account was chosen, or null where it runs under none.\"\n    },\n    \"branch_head\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision_or_none\",\n      \"description\": \"The branch's head at the start. Null where it could not be read, or where the place has no branch.\"\n    },\n    \"recorded_item_count\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"How many things the place's stages had recorded as made by then.\"\n    },\n    \"deliverable_baseline\": {\n      \"$ref\": \"shared.schema.json#/$defs/counted_or_none\",\n      \"description\": \"The earlier start that its deliverable counts from, or null where it counts from itself.\"\n    },\n    \"boom_entry\": {\n      \"$ref\": \"shared.schema.json#/$defs/int_or_none\",\n      \"description\": \"The entry of Boom's log at the start, or null for a stage that proposes nothing and where the log could not be read.\"\n    },\n    \"boom_entry_unread_reason\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"Why Boom's log could not be read then, or null.\"\n    },\n    \"instructions\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"What a retry or a submission that was sent back tells it, or null.\"\n    },\n    \"task_group\": {\n      \"$ref\": \"shared.schema.json#/$defs/task_group_or_none\",\n      \"description\": \"The task group that it was given, or null.\"\n    },\n    \"allowed_addressees\": {\n      \"description\": \"The roles that a stop-short of it may name.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/address\" }\n    },\n    \"earlier_conversation\": {\n      \"$ref\": \"shared.schema.json#/$defs/conversation_or_none\",\n      \"description\": \"The conversation that it goes on from, or null.\"\n    },\n    \"session_name\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The session that its agent opens in, or null.\"\n    },\n    \"session_source\": {\n      \"$ref\": \"shared.schema.json#/$defs/session_source_or_none\",\n      \"description\": \"What named the session, or null for an agent opened beside a pane.\"\n    },\n    \"label\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The label that its agent counts toward, or null.\"\n    },\n    \"label_source\": {\n      \"$ref\": \"shared.schema.json#/$defs/label_source_or_none\",\n      \"description\": \"What gave the label, or null.\"\n    },\n    \"stream\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The stream, by its name.\"\n    },\n    \"program_settings_status\": {\n      \"$ref\": \"shared.schema.json#/$defs/own_settings\",\n      \"description\": \"Whether the program's own settings were passed.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"stage\": \"code\",\n      \"run_number\": 1,\n      \"runs_command\": false,\n      \"program\": \"claude\",\n      \"setting_sources\": [\n        {\n          \"setting\": \"model\",\n          \"source\": \"host-kind\"\n        }\n      ],\n      \"start_file\": \"5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c\",\n      \"pool\": \"work\",\n      \"account\": \"seat-1\",\n      \"account_source\": \"affinity\",\n      \"branch_head\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n      \"recorded_item_count\": 0,\n      \"deliverable_baseline\": null,\n      \"boom_entry\": null,\n      \"boom_entry_unread_reason\": null,\n      \"instructions\": null,\n      \"task_group\": null,\n      \"allowed_addressees\": [\"review\"],\n      \"earlier_conversation\": null,\n      \"session_name\": \"work\",\n      \"session_source\": \"stream_name\",\n      \"label\": null,\n      \"label_source\": null,\n      \"stream\": \"work\",\n      \"program_settings_status\": \"passed\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"stage\": \"code\",\n      \"run_number\": 2,\n      \"runs_command\": true,\n      \"program\": \"sh\",\n      \"setting_sources\": [],\n      \"start_file\": \"5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c\",\n      \"pool\": null,\n      \"account\": null,\n      \"account_source\": null,\n      \"branch_head\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"recorded_item_count\": 0,\n      \"deliverable_baseline\": null,\n      \"boom_entry\": null,\n      \"boom_entry_unread_reason\": null,\n      \"instructions\": null,\n      \"task_group\": null,\n      \"allowed_addressees\": [],\n      \"earlier_conversation\": null,\n      \"session_name\": null,\n      \"session_source\": \"own\",\n      \"label\": null,\n      \"label_source\": null,\n      \"stream\": \"work\",\n      \"program_settings_status\": \"none\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"stage\": \"propose\",\n      \"run_number\": 1,\n      \"runs_command\": false,\n      \"program\": \"claude\",\n      \"setting_sources\": [\n        {\n          \"setting\": \"model\",\n          \"source\": \"host-kind\"\n        }\n      ],\n      \"start_file\": \"5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c\",\n      \"pool\": \"work\",\n      \"account\": \"seat-1\",\n      \"account_source\": \"affinity\",\n      \"branch_head\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n      \"recorded_item_count\": 0,\n      \"deliverable_baseline\": null,\n      \"boom_entry\": null,\n      \"boom_entry_unread_reason\": {\n        \"text\": \"Boom did not answer.\",\n        \"full_text_file\": null\n      },\n      \"instructions\": null,\n      \"task_group\": null,\n      \"allowed_addressees\": [\"review\"],\n      \"earlier_conversation\": null,\n      \"session_name\": \"work\",\n      \"session_source\": \"stream_name\",\n      \"label\": null,\n      \"label_source\": null,\n      \"stream\": \"work\",\n      \"program_settings_status\": \"passed\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"stage\": \"code\",\n      \"run_number\": 1,\n      \"runs_command\": false,\n      \"program\": \"claude\",\n      \"setting_sources\": [\n        {\n          \"setting\": \"model\",\n          \"source\": \"host-kind\"\n        }\n      ],\n      \"start_file\": \"5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c\",\n      \"pool\": \"work\",\n      \"account\": \"seat-1\",\n      \"account_source\": \"affinity\",\n      \"branch_head\": null,\n      \"recorded_item_count\": 0,\n      \"deliverable_baseline\": null,\n      \"boom_entry\": null,\n      \"boom_entry_unread_reason\": null,\n      \"instructions\": null,\n      \"task_group\": null,\n      \"allowed_addressees\": [\"review\"],\n      \"earlier_conversation\": null,\n      \"session_name\": null,\n      \"session_source\": null,\n      \"label\": null,\n      \"label_source\": null,\n      \"stream\": \"work\",\n      \"program_settings_status\": \"passed\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StageStopped",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run was stopped, as a caller asked.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place_id\", \"launch_id\", \"lease_number\", \"run_id\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StageStuck",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run's agent is quiet with nothing delivered.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"run_id\",\n    \"quiet_since_at\",\n    \"last_words_file\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"quiet_since_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"Since when it is quiet.\"\n    },\n    \"last_words_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file_or_none\",\n      \"description\": \"The SHA-256 of the agent's last words, or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"quiet_since_at\": \"2026-12-25T09:20:00Z\",\n      \"last_words_file\": \"5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"quiet_since_at\": \"2026-12-25T09:20:00Z\",\n      \"last_words_file\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StageTimeLimitPassed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run went past its stage's time. Nothing is ended for it.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"x-skippable\": true,\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place_id\", \"launch_id\", \"lease_number\", \"run_id\", \"limit_seconds\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"limit_seconds\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"The stage's time, in seconds.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"limit_seconds\": 3600,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StartSettingsDiffered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run's agent began otherwise than its start asked.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"run_id\",\n    \"settings_difference\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"settings_difference\": {\n      \"$ref\": \"shared.schema.json#/$defs/settings_difference\",\n      \"description\": \"What differed, by name alone.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"settings_difference\": {\n        \"missing_variables\": [\"CACHE_DIR\"],\n        \"differing_variables\": [],\n        \"program_differs\": false,\n        \"session_differs\": false,\n        \"process_differs\": false,\n        \"actual_mode\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StopRequested",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A caller asked to stop a run, or the place's current one.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"run_id\",\n    \"requested_by\",\n    \"forced\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id_or_none\",\n      \"description\": \"The run to stop, or null for a place with no run at work.\"\n    },\n    \"requested_by\": {\n      \"$ref\": \"shared.schema.json#/$defs/address_or_none\",\n      \"description\": \"Who stopped it, or null where the caller gave no name.\"\n    },\n    \"forced\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether the caller forced it, though the agent was at work.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"requested_by\": \"ada\",\n      \"forced\": false,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"run_id\": null,\n      \"requested_by\": null,\n      \"forced\": false,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "SubmissionBlocked",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place's finished work cannot go to the merge queue yet.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place_id\", \"launch_id\", \"lease_number\", \"reason\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"reason\": {\n      \"$ref\": \"shared.schema.json#/$defs/text\",\n      \"description\": \"The words that say why.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"reason\": {\n        \"text\": \"The branch has a commit that no task names.\",\n        \"full_text_file\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "SubmissionEnded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The merge queue gave a submission's outcome.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"submission_number\",\n    \"outcome\",\n    \"base_revision\",\n    \"landed_revision\",\n    \"merge_queue_message\",\n    \"conflicting_paths_file\",\n    \"conflicting_submissions\",\n    \"worktree_removed\",\n    \"branch_removed\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"submission_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"The submission's number in its place, from 1.\"\n    },\n    \"outcome\": {\n      \"$ref\": \"shared.schema.json#/$defs/verdict\",\n      \"description\": \"What came of it.\"\n    },\n    \"base_revision\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision_or_none\",\n      \"description\": \"The revision of the base that it was judged onto, or null where the merge queue named none. Null also for an earlier submission, of which flume keeps none.\"\n    },\n    \"landed_revision\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision_or_none\",\n      \"description\": \"The commit that landed, or null where nothing landed.\"\n    },\n    \"merge_queue_message\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"The merge queue's words, or null.\"\n    },\n    \"conflicting_paths_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file_or_none\",\n      \"description\": \"The SHA-256 of the file that lists the paths in conflict, or null where there are none.\"\n    },\n    \"conflicting_submissions\": {\n      \"description\": \"The submissions that it conflicts with, as the merge queue names them. Empty also for an earlier submission, of which flume keeps none.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/entry\" }\n    },\n    \"worktree_removed\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether the merge queue removed the place's worktree.\"\n    },\n    \"branch_removed\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether the merge queue removed the place's branch.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"submission_number\": 1,\n      \"outcome\": \"landed\",\n      \"base_revision\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n      \"landed_revision\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"merge_queue_message\": null,\n      \"conflicting_paths_file\": null,\n      \"conflicting_submissions\": [],\n      \"worktree_removed\": true,\n      \"branch_removed\": true,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"submission_number\": 1,\n      \"outcome\": \"conflict\",\n      \"base_revision\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n      \"landed_revision\": null,\n      \"merge_queue_message\": null,\n      \"conflicting_paths_file\": \"8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a\",\n      \"conflicting_submissions\": [\n        {\n          \"id\": \"0193f0a2\",\n          \"branch\": \"fix/store-drives\"\n        }\n      ],\n      \"worktree_removed\": false,\n      \"branch_removed\": false,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"submission_number\": 1,\n      \"outcome\": \"no_record\",\n      \"base_revision\": null,\n      \"landed_revision\": null,\n      \"merge_queue_message\": null,\n      \"conflicting_paths_file\": null,\n      \"conflicting_submissions\": [],\n      \"worktree_removed\": false,\n      \"branch_removed\": false,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "SubmissionQueued",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place's work is in the merge queue.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"call_id\",\n    \"submission_number\",\n    \"merge_queue_number\",\n    \"queue_request_id\",\n    \"previous_merge_queue_number\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"call_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/call_id\",\n      \"description\": \"The call that submitted it.\"\n    },\n    \"submission_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"The submission's number in its place, from 1.\"\n    },\n    \"merge_queue_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/entry_id_or_none\",\n      \"description\": \"The number that the merge queue gave the submission, or null where it gave none yet.\"\n    },\n    \"queue_request_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The id of the request to the merge queue, or null where it gave none.\"\n    },\n    \"previous_merge_queue_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/entry_id_or_none\",\n      \"description\": \"The number of the submission that this one follows, or null for the first.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"call_id\": \"019b5401-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"submission_number\": 1,\n      \"merge_queue_number\": \"0193f0a2\",\n      \"queue_request_id\": null,\n      \"previous_merge_queue_number\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "TransitionApplied",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place's statechart moved.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"transition\",\n    \"regions\",\n    \"counters\",\n    \"returnable_states\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"transition\": {\n      \"$ref\": \"shared.schema.json#/$defs/transition_id\",\n      \"description\": \"The id of this change: `start` at the launch, the id of the answer that made it, or one that flume makes.\"\n    },\n    \"regions\": {\n      \"description\": \"Each region's state after it.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/region_state\" }\n    },\n    \"counters\": {\n      \"description\": \"Each counter after it.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/counter\" }\n    },\n    \"returnable_states\": {\n      \"description\": \"Each state that a region can return to.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/set_aside\" }\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"transition\": \"t-0004\",\n      \"regions\": [\n        {\n          \"region\": \"main\",\n          \"state\": \"code\",\n          \"entered_at\": \"2026-12-25T09:30:00Z\"\n        }\n      ],\n      \"counters\": [\n        {\n          \"name\": \"rounds\",\n          \"value\": 1\n        }\n      ],\n      \"returnable_states\": [],\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "WaitChanged",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"What is known of an open wait changed.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"wait_id\",\n    \"reason\",\n    \"unanswered_claim_count\",\n    \"unanswered_claims\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"wait_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/wait_id\",\n      \"description\": \"The wait, by its id.\"\n    },\n    \"reason\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"Why it still waits, or why it could not be read, or null.\"\n    },\n    \"unanswered_claim_count\": {\n      \"$ref\": \"shared.schema.json#/$defs/int_or_none\",\n      \"description\": \"How many claims still wait, also those past the first 500. Or null for a wait on no review, and where the claims could not be read.\"\n    },\n    \"unanswered_claims\": {\n      \"description\": \"The first 500. The review's claims that still wait for an answer, each by its name and version. Empty for a wait on no review.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": {\n        \"type\": \"string\",\n        \"minLength\": 1,\n        \"maxLength\": 300\n      }\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"wait_id\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"reason\": null,\n      \"unanswered_claim_count\": 2,\n      \"unanswered_claims\": [\n        \"each-submission-carries-the-promotion-policy-that-its-caller-names@4f0d6b7c8a91\",\n        \"a-bolts-close-waits-on-no-review@f51c20009fed\"\n      ],\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"wait_id\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"reason\": {\n        \"text\": \"The installation's versions could not be read.\",\n        \"full_text_file\": null\n      },\n      \"unanswered_claim_count\": null,\n      \"unanswered_claims\": [],\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "WaitEnded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A wait ended. A wait on other work says by what.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"wait_id\",\n    \"prerequisite_end\",\n    \"review_end_boom_entry\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"wait_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/wait_id\",\n      \"description\": \"The wait, by its id.\"\n    },\n    \"prerequisite_end\": {\n      \"$ref\": \"shared.schema.json#/$defs/work_end_or_none\",\n      \"description\": \"What became of the work, or null for a wait on something else.\"\n    },\n    \"review_end_boom_entry\": {\n      \"$ref\": \"shared.schema.json#/$defs/int_or_none\",\n      \"description\": \"The entry of Boom's log that the review was taken at, or null for a wait on no review.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"wait_id\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"prerequisite_end\": {\n        \"outcome\": \"merged\",\n        \"landed_revision\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n        \"version\": null\n      },\n      \"review_end_boom_entry\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"wait_id\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"prerequisite_end\": {\n        \"outcome\": \"runs\",\n        \"landed_revision\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n        \"version\": \"2.4.0\"\n      },\n      \"review_end_boom_entry\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"wait_id\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"prerequisite_end\": {\n        \"outcome\": \"dropped\",\n        \"landed_revision\": null,\n        \"version\": null\n      },\n      \"review_end_boom_entry\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"wait_id\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"prerequisite_end\": {\n        \"outcome\": \"sent_back\",\n        \"landed_revision\": null,\n        \"version\": null\n      },\n      \"review_end_boom_entry\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"wait_id\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"prerequisite_end\": {\n        \"outcome\": \"circle\",\n        \"landed_revision\": null,\n        \"version\": null\n      },\n      \"review_end_boom_entry\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"wait_id\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"prerequisite_end\": {\n        \"outcome\": \"replaced\",\n        \"landed_revision\": null,\n        \"version\": null\n      },\n      \"review_end_boom_entry\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"wait_id\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"prerequisite_end\": null,\n      \"review_end_boom_entry\": 8131,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"wait_id\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"prerequisite_end\": null,\n      \"review_end_boom_entry\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "WaitOverdue",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A wait went past its time, and is reported once. `question_id`, `answerer` and `answerer_unknown_reason` say more of a wait on a person or on an answering agent. Each is null for a wait on anything else.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"wait_id\",\n    \"question_id\",\n    \"answerer\",\n    \"answerer_unknown_reason\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"wait_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/wait_id\",\n      \"description\": \"The wait, by its id.\"\n    },\n    \"question_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/question_id_or_none\",\n      \"description\": \"The question that waits, or null where the wait belongs to none.\"\n    },\n    \"answerer\": {\n      \"$ref\": \"shared.schema.json#/$defs/address_or_none\",\n      \"description\": \"Who is to answer, or null where nobody is known and for a wait on no person and no answering agent.\"\n    },\n    \"answerer_unknown_reason\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"Why nobody is known to answer, or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"wait_id\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"question_id\": \"019b5404-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"answerer\": \"review\",\n      \"answerer_unknown_reason\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"wait_id\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"question_id\": null,\n      \"answerer\": null,\n      \"answerer_unknown_reason\": {\n        \"text\": \"No agent stands behind the stream.\",\n        \"full_text_file\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"wait_id\": \"019b5406-0011-7a3c-9e21-4f0d6b7c8a91\",\n      \"question_id\": null,\n      \"answerer\": null,\n      \"answerer_unknown_reason\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "WaitStarted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place started to wait, on one person, one role, one other work or one other thing. A place that waits on three works has three waits. The writer sets `prerequisite` where `waiting_on` is `prerequisite`, and no other time, and gives `blocked_branch` as null where `waiting_on` is not `merge_queue`: the schema cannot say so.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"wait_id\",\n    \"waiting_on\",\n    \"prerequisite\",\n    \"question_id\",\n    \"stage\",\n    \"run_id\",\n    \"awaited_move\",\n    \"waiting_since_at\",\n    \"reason\",\n    \"agent_tasks\",\n    \"conflicting_submissions\",\n    \"merge_problem\",\n    \"blocked_branch\",\n    \"review_start_boom_entry\",\n    \"claims_origin\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"wait_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/wait_id\",\n      \"description\": \"The wait, by its id.\"\n    },\n    \"waiting_on\": {\n      \"$ref\": \"shared.schema.json#/$defs/wait_on\",\n      \"description\": \"What it waits on.\"\n    },\n    \"prerequisite\": {\n      \"$ref\": \"shared.schema.json#/$defs/work_or_none\",\n      \"description\": \"The other work that it waits for, or null where it waits on something else.\"\n    },\n    \"question_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/question_id_or_none\",\n      \"description\": \"The question that a wait on a person or on an answering agent asks, or the one whose answer named the work; else null.\"\n    },\n    \"stage\": {\n      \"$ref\": \"shared.schema.json#/$defs/stage_or_none\",\n      \"description\": \"The stage that waits, or null where the whole place does.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id_or_none\",\n      \"description\": \"The run that waits, or null.\"\n    },\n    \"awaited_move\": {\n      \"$ref\": \"shared.schema.json#/$defs/move_or_none\",\n      \"description\": \"The move that it waits for, never `ask`, or null where no move is asked.\"\n    },\n    \"waiting_since_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"Since when it waits.\"\n    },\n    \"reason\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"Why it waits, or null.\"\n    },\n    \"agent_tasks\": {\n      \"description\": \"The first 500. The agent's own work that it waits for.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/own_task\" }\n    },\n    \"conflicting_submissions\": {\n      \"description\": \"The submissions that it conflicts with, as the merge queue names them.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/entry\" }\n    },\n    \"merge_problem\": {\n      \"$ref\": \"shared.schema.json#/$defs/merge_problem_or_none\",\n      \"description\": \"What stops its merge, or null.\"\n    },\n    \"blocked_branch\": {\n      \"$ref\": \"shared.schema.json#/$defs/blocked_branch_or_none\",\n      \"description\": \"The branch that the merge queue keeps back, the check, and the path in the repository that the check read, or null.\"\n    },\n    \"review_start_boom_entry\": {\n      \"$ref\": \"shared.schema.json#/$defs/int_or_none\",\n      \"description\": \"The entry of Boom's log that the review of claims began at, or null for a wait on no review.\"\n    },\n    \"claims_origin\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The claims' origin whose review it waits for, or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"wait_id\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"waiting_on\": \"person\",\n      \"prerequisite\": null,\n      \"question_id\": \"019b5404-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"stage\": \"code\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"awaited_move\": \"answer\",\n      \"waiting_since_at\": \"2026-12-25T09:30:00Z\",\n      \"reason\": {\n        \"text\": \"Which of the two forms do you want?\",\n        \"full_text_file\": null\n      },\n      \"agent_tasks\": [],\n      \"conflicting_submissions\": [],\n      \"merge_problem\": null,\n      \"blocked_branch\": null,\n      \"review_start_boom_entry\": null,\n      \"claims_origin\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"wait_id\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"waiting_on\": \"answering_agent\",\n      \"prerequisite\": null,\n      \"question_id\": \"019b5404-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"stage\": \"code\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"awaited_move\": \"answer\",\n      \"waiting_since_at\": \"2026-12-25T09:30:00Z\",\n      \"reason\": {\n        \"text\": \"Does the parser take an empty list?\",\n        \"full_text_file\": null\n      },\n      \"agent_tasks\": [],\n      \"conflicting_submissions\": [],\n      \"merge_problem\": null,\n      \"blocked_branch\": null,\n      \"review_start_boom_entry\": null,\n      \"claims_origin\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"wait_id\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"waiting_on\": \"prerequisite\",\n      \"prerequisite\": {\n        \"place_id\": null,\n        \"repository\": \"acme/api\",\n        \"name\": \"the-api-gives-sign-in-codes\",\n        \"channel\": null,\n        \"installation\": \"api/production\",\n        \"soak_time\": \"1d\"\n      },\n      \"question_id\": \"019b5404-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"stage\": \"code\",\n      \"run_id\": null,\n      \"awaited_move\": null,\n      \"waiting_since_at\": \"2026-12-25T09:30:00Z\",\n      \"reason\": null,\n      \"agent_tasks\": [],\n      \"conflicting_submissions\": [],\n      \"merge_problem\": null,\n      \"blocked_branch\": null,\n      \"review_start_boom_entry\": null,\n      \"claims_origin\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n      \"launch_id\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n      \"lease_number\": 1,\n      \"wait_id\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"waiting_on\": \"prerequisite\",\n      \"prerequisite\": {\n        \"place_id\": \"7d1c5a0be2f94c6f8f0f3a5e9b2d4c61\",\n        \"repository\": \"acme/site\",\n        \"name\": \"write-the-rows\",\n        \"channel\": null,\n        \"installation\": null,\n        \"soak_time\": null\n      },\n      \"question_id\": null,\n      \"stage\": null,\n      \"run_id\": null,\n      \"awaited_move\": null,\n      \"waiting_since_at\": \"2026-12-25T09:30:00Z\",\n      \"reason\": null,\n      \"agent_tasks\": [],\n      \"conflicting_submissions\": [],\n      \"merge_problem\": null,\n      \"blocked_branch\": null,\n      \"review_start_boom_entry\": null,\n      \"claims_origin\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"wait_id\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"waiting_on\": \"merge_queue\",\n      \"prerequisite\": null,\n      \"question_id\": null,\n      \"stage\": null,\n      \"run_id\": null,\n      \"awaited_move\": null,\n      \"waiting_since_at\": \"2026-12-25T09:30:00Z\",\n      \"reason\": null,\n      \"agent_tasks\": [],\n      \"conflicting_submissions\": [\n        {\n          \"id\": \"0193f0a2\",\n          \"branch\": \"fix/store-drives\"\n        }\n      ],\n      \"merge_problem\": {\n        \"cause\": {\n          \"kind\": \"submission_conflicted\",\n          \"branch_head\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n          \"base_revision\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n          \"merge_queue_number\": \"0193f0a2\"\n        },\n        \"queue_branch\": \"main\",\n        \"base_revision\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n        \"conflicting_paths_file\": \"8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a\"\n      },\n      \"blocked_branch\": null,\n      \"review_start_boom_entry\": null,\n      \"claims_origin\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"wait_id\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"waiting_on\": \"merge_queue\",\n      \"prerequisite\": null,\n      \"question_id\": null,\n      \"stage\": null,\n      \"run_id\": null,\n      \"awaited_move\": null,\n      \"waiting_since_at\": \"2026-12-25T09:30:00Z\",\n      \"reason\": null,\n      \"agent_tasks\": [],\n      \"conflicting_submissions\": [],\n      \"merge_problem\": null,\n      \"blocked_branch\": {\n        \"branch\": \"fix/store-drives\",\n        \"check\": \"//home/web:test\",\n        \"path\": {\n          \"text\": \"docs/drives.md\",\n          \"full_text_file\": null\n        }\n      },\n      \"review_start_boom_entry\": null,\n      \"claims_origin\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"wait_id\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"waiting_on\": \"claims_review\",\n      \"prerequisite\": null,\n      \"question_id\": null,\n      \"stage\": \"propose\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"awaited_move\": null,\n      \"waiting_since_at\": \"2026-12-25T09:30:00Z\",\n      \"reason\": null,\n      \"agent_tasks\": [],\n      \"conflicting_submissions\": [],\n      \"merge_problem\": null,\n      \"blocked_branch\": null,\n      \"review_start_boom_entry\": 8120,\n      \"claims_origin\": \"api\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"wait_id\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"waiting_on\": \"restart_after_stop\",\n      \"prerequisite\": null,\n      \"question_id\": null,\n      \"stage\": \"code\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"awaited_move\": null,\n      \"waiting_since_at\": \"2026-12-25T09:30:00Z\",\n      \"reason\": null,\n      \"agent_tasks\": [],\n      \"conflicting_submissions\": [],\n      \"merge_problem\": null,\n      \"blocked_branch\": null,\n      \"review_start_boom_entry\": null,\n      \"claims_origin\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"wait_id\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"waiting_on\": \"agent_tasks\",\n      \"prerequisite\": null,\n      \"question_id\": null,\n      \"stage\": \"code\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"awaited_move\": null,\n      \"waiting_since_at\": \"2026-12-25T09:30:00Z\",\n      \"reason\": null,\n      \"agent_tasks\": [\n        {\n          \"id\": \"b41c\",\n          \"running_since_at\": \"2026-12-25T09:28:00Z\"\n        }\n      ],\n      \"conflicting_submissions\": [],\n      \"merge_problem\": null,\n      \"blocked_branch\": null,\n      \"review_start_boom_entry\": null,\n      \"claims_origin\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"wait_id\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"waiting_on\": \"places_on_branch\",\n      \"prerequisite\": null,\n      \"question_id\": null,\n      \"stage\": null,\n      \"run_id\": null,\n      \"awaited_move\": null,\n      \"waiting_since_at\": \"2026-12-25T09:30:00Z\",\n      \"reason\": null,\n      \"agent_tasks\": [],\n      \"conflicting_submissions\": [],\n      \"merge_problem\": null,\n      \"blocked_branch\": null,\n      \"review_start_boom_entry\": null,\n      \"claims_origin\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"wait_id\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"waiting_on\": \"unreadable_agent\",\n      \"prerequisite\": null,\n      \"question_id\": null,\n      \"stage\": \"code\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"awaited_move\": null,\n      \"waiting_since_at\": \"2026-12-25T09:30:00Z\",\n      \"reason\": {\n        \"text\": \"The agent's screen could not be read.\",\n        \"full_text_file\": null\n      },\n      \"agent_tasks\": [],\n      \"conflicting_submissions\": [],\n      \"merge_problem\": null,\n      \"blocked_branch\": null,\n      \"review_start_boom_entry\": null,\n      \"claims_origin\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"wait_id\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"waiting_on\": \"agent_still_running\",\n      \"prerequisite\": null,\n      \"question_id\": null,\n      \"stage\": \"code\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"awaited_move\": null,\n      \"waiting_since_at\": \"2026-12-25T09:30:00Z\",\n      \"reason\": null,\n      \"agent_tasks\": [],\n      \"conflicting_submissions\": [],\n      \"merge_problem\": null,\n      \"blocked_branch\": null,\n      \"review_start_boom_entry\": null,\n      \"claims_origin\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "WorkBecameReadyToSubmit",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place's work is ready for the merge queue.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place_id\", \"launch_id\", \"lease_number\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "WorkSentBack",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place's work was sent back to be corrected.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place_id\",\n    \"launch_id\",\n    \"lease_number\",\n    \"stage\",\n    \"sent_back_by\",\n    \"sent_back_count\",\n    \"correction_needed\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"stage\": {\n      \"$ref\": \"shared.schema.json#/$defs/stage_or_none\",\n      \"description\": \"The stage that works on it next, or null where the kind has none for it.\"\n    },\n    \"sent_back_by\": {\n      \"$ref\": \"shared.schema.json#/$defs/sent_back_source\",\n      \"description\": \"What sent it back.\"\n    },\n    \"sent_back_count\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"How many times work was sent back in this place, submissions and found work together.\"\n    },\n    \"correction_needed\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"What is to be mended, or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"stage\": \"code\",\n      \"sent_back_by\": \"submission\",\n      \"sent_back_count\": 1,\n      \"correction_needed\": {\n        \"text\": \"The check `test` failed.\",\n        \"full_text_file\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "WorktreeCreated",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place's worktree stands on its branch, so stages can start in it. For a base place, which has no worktree, its branch.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place_id\", \"launch_id\", \"lease_number\", \"call_id\", \"revision\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"call_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/call_id\",\n      \"description\": \"The call that made it.\"\n    },\n    \"revision\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision\",\n      \"description\": \"The commit it was made at.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"call_id\": \"019b5401-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"revision\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "WorktreeRemoved",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place's worktree was removed. For a base place, which has no worktree, its branch.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place_id\", \"launch_id\", \"lease_number\", \"call_id\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"launch_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The launch that gave the place, or null where its caller gave the launch no id. It can stand without a lease: `lease_number` says whether a lease gave the place.\"\n    },\n    \"lease_number\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_number_or_none\",\n      \"description\": \"The number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"call_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/call_id\",\n      \"description\": \"The call that removed it.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, a call, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place_id\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"launch_id\": null,\n      \"lease_number\": null,\n      \"call_id\": \"019b5401-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
    ],
};
