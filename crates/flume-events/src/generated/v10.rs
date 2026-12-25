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
    ///When it happened.
    pub at: Time,
    ///Whether the conversation went with it.
    pub carried: Bool,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The account before.
    pub from: Name,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///What changed its account.
    pub on: AccountOn,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The pool of accounts.
    pub pool: Name,
    ///The stage, or null for a launch.
    pub stage: StageOrNone,
    ///The account from now on.
    pub to: Name,
    ///When the account before has room again, or null where that is not known.
    pub until_at: TimeOrNone,
    ///Why it changed.
    pub why: AccountWhy,
    ///The usage window that was full, or null.
    pub window: NameOrNone,
}
///What changed its account: a stage's work that goes on, or a launch's next start.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum AccountOn {
    #[serde(rename = "stage")]
    Stage,
    #[serde(rename = "launch")]
    Launch,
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
///Why the account changed: its usage limit was reached, its threshold was passed, or it has no room.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum AccountWhy {
    #[serde(rename = "spent")]
    Spent,
    #[serde(rename = "threshold")]
    Threshold,
    #[serde(rename = "full")]
    Full,
}
///An act ended, and how.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.ActEnded")]
pub struct ActEnded {
    ///The act, by its id.
    pub act: ActId,
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///How it ended.
    pub result: ActResult,
    ///What the outside said, or null where it said nothing to keep.
    pub words: TextOrNone,
}
///An act's id: a UUID version 7, hyphenated and in lower case, which flume makes before the act begins.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct ActId(pub ::std::string::String);
impl ::std::ops::Deref for ActId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ActId> for ::std::string::String {
    fn from(value: ActId) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for ActId {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A kind of act, which is a call to something outside flume: a place's worktree, its setup, its agent, its terminal's branch, the merge queue, a checkout, a launch, a role's start, or a commit saved on the repository's remote.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ActKind {
    #[serde(rename = "create_place")]
    CreatePlace,
    #[serde(rename = "run_setup")]
    RunSetup,
    #[serde(rename = "open_agent")]
    OpenAgent,
    #[serde(rename = "close_agent")]
    CloseAgent,
    #[serde(rename = "hand_words")]
    HandWords,
    #[serde(rename = "end_processes")]
    EndProcesses,
    #[serde(rename = "submit")]
    Submit,
    #[serde(rename = "withdraw")]
    Withdraw,
    #[serde(rename = "take_base")]
    TakeBase,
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
    #[serde(rename = "remove_place")]
    RemovePlace,
    #[serde(rename = "save_work")]
    SaveWork,
    #[serde(rename = "remove_saved_work")]
    RemoveSavedWork,
}
///How an act ended: it was done, it failed, its time ran out, or it never started.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ActResult {
    #[serde(rename = "done")]
    Done,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "timed_out")]
    TimedOut,
    #[serde(rename = "not_started")]
    NotStarted,
}
///An act began: a call to something outside flume. It is written before the call, so a restart finds the act and looks whether it was done.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.ActStarted")]
pub struct ActStarted {
    ///The act, by its id.
    pub act: ActId,
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The SHA-256 of the file with what the act was given, kept on the computer, so that a restart can carry it on. Or null.
    pub given_file: FileOrNone,
    ///What the act does.
    pub kind: ActKind,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///How many seconds the act may take.
    pub limit_seconds: Int,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The run it is for, or null where it is for none.
    pub run_id: RunIdOrNone,
    ///The stage it is for, or null for an act of the whole place.
    pub stage: StageOrNone,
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
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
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
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The SHA-256 of the file that holds the dialog's words.
    pub dialog_file: File,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The run.
    pub run_id: RunId,
}
///The branch's head moved while a run was at work. The next one puts a missed one right.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.AgentHeadMoved")]
pub struct AgentHeadMoved {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The branch's head now.
    pub head: Revision,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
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
    ///The act that opened it.
    pub act: ActId,
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///Which resume of the run it was: 0 for its first session.
    pub resume: Int,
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
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///Which resume of the run it was: 0 for its first session.
    pub resume: Int,
    ///The run.
    pub run_id: RunId,
}
///How an answer reached the agent: as a message to the agent that was kept open, or as a retry of its stage.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum AnswerAct {
    #[serde(rename = "message")]
    Message,
    #[serde(rename = "retry")]
    Retry,
}
///The agent that stopped short has its answer. `waits` names work that comes first, and the place goes on by itself once all of it is there. At most one of a work's `channel` and `installation` is set, and `soak_time` only beside `installation`: the writer holds it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.AnswerReceived")]
pub struct AnswerReceived {
    ///How the answer reached the agent.
    pub act: AnswerAct,
    ///When it happened.
    pub at: Time,
    ///Who answered, or null where the caller gave no name.
    pub by: AddressOrNone,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The start that the stage's deliverable counts from.
    pub counted: Counted,
    ///The key of the end that it answers, or null.
    pub key: EndKeyOrNone,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The question that it answers.
    pub question: QuestionId,
    ///The run.
    pub run_id: RunId,
    ///When the answer was sent, or null where that is not known.
    pub sent_at: TimeOrNone,
    ///The other work that must come first, one entry for each. The place waits for all of it, with one wait for each. Empty where the answer names no work.
    pub waits: ::std::vec::Vec<Work>,
    ///The answer.
    pub words: Text,
}
///Who answers a question: a person or an agent.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum AnsweredBy {
    #[serde(rename = "person")]
    Person,
    #[serde(rename = "agent")]
    Agent,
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
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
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
    pub check: Name,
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
///Why a conversation goes on in another start: its account was spent, its agent was lost, or it hibernated.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum CarryCause {
    #[serde(rename = "spent")]
    Spent,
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
    pub carried: Bool,
    pub cause: CarryCause,
    pub resume: Int,
    pub resumed_by: ResumedByOrNone,
    pub run_id: RunId,
    pub words: TextOrNone,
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
    ///The repository, or null where its clone has no forge origin.
    pub address: RepositoryOrNone,
    ///When it happened.
    pub at: Time,
    ///The branch that the checkout follows.
    pub base: Branch,
    ///The profiles that the repository binds.
    pub binding: Binding,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The checkout's number in its place.
    pub checkout: Int,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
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
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The checkout's number in its place.
    pub checkout: Int,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The commit that it was to move to, or null where it could not be read.
    pub tip: RevisionOrNone,
    ///The words that say why.
    pub words: Text,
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
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The checkout's number in its place.
    pub checkout: Int,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The commit that it stands at now.
    pub revision: Revision,
    ///Where that commit was read.
    pub source: BaseSource,
}
///Why an agent's session was closed: its time ran out, a caller stopped it, the agent ended, its account was spent, or it hibernated.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ClosedBy {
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
///What a base place contests in the merge queue: the cause of the fix that it needs, the queue's branch, the revision it was judged onto or null, and the file of the paths in conflict or null. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct ContestOrNone(pub ::std::option::Option<ContestOrNoneInner>);
impl ::std::ops::Deref for ContestOrNone {
    type Target = ::std::option::Option<ContestOrNoneInner>;
    fn deref(&self) -> &::std::option::Option<ContestOrNoneInner> {
        &self.0
    }
}
impl ::std::convert::From<ContestOrNone> for ::std::option::Option<ContestOrNoneInner> {
    fn from(value: ContestOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<ContestOrNoneInner>> for ContestOrNone {
    fn from(value: ::std::option::Option<ContestOrNoneInner>) -> Self {
        Self(value)
    }
}
///What a base place contests in the merge queue: the cause of the fix that it needs, the queue's branch, the revision it was judged onto or null, and the file of the paths in conflict or null. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ContestOrNoneInner {
    pub cause: FixCause,
    pub files_file: FileOrNone,
    pub onto: RevisionOrNone,
    pub queue: Branch,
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
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The run.
    pub run_id: RunId,
    ///The words that say why.
    pub words: Text,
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
    pub carried: Bool,
    pub cause: CarryCause,
    pub run: Count,
    pub words: TextOrNone,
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
///The start that a stage's deliverable counts from: its run's number, its time, the branch's head then, the number of things recorded as made then, and the entry of Boom's log then or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Counted {
    pub at: Time,
    pub boom_entry: IntOrNone,
    pub head: Revision,
    pub made_count: Int,
    pub run: Count,
}
///The start that a stage's deliverable counts from: its run's number, its time, the branch's head then, the number of things recorded as made then, and the entry of Boom's log then or null. Or null.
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
///The start that a stage's deliverable counts from: its run's number, its time, the branch's head then, the number of things recorded as made then, and the entry of Boom's log then or null. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CountedOrNoneInner {
    pub at: Time,
    pub boom_entry: IntOrNone,
    pub head: Revision,
    pub made_count: Int,
    pub run: Count,
}
///A statechart's counter: its name and its value.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Counter {
    pub name: Name,
    pub value: Int,
}
///A decision that a place's statechart asked was answered. `waits` names work that comes first, and the place goes on by itself once all of it is there. At most one of a work's `channel` and `installation` is set, and `soak_time` only beside `installation`: the writer holds it.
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
    pub answer_id: Name,
    ///When it happened.
    pub at: Time,
    ///Who answered.
    pub by: Address,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The region that asked.
    pub region: Name,
    ///The other work that must come first, one entry for each. The place waits for all of it, with one wait for each. Empty where the answer names no work.
    pub waits: ::std::vec::Vec<Work>,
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
///An entry of the merge queue: its id, and its branch or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Entry {
    pub branch: BranchOrNone,
    pub id: EntryId,
}
///The merge queue's id of an entry.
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
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///Whether the caller forced it, though the agent was at work.
    pub forced: Bool,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The conversation's run.
    pub run_id: RunId,
    ///What the caller tells the next stage, or null.
    pub words: TextOrNone,
}
///Why a fix is needed: the kind of cause, and the head, the revision it was judged onto and the merge queue's entry, each null where the cause has none.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FixCause {
    pub entry: EntryIdOrNone,
    pub head: RevisionOrNone,
    pub kind: FixCauseKind,
    pub onto: RevisionOrNone,
}
///What went wrong: a forecast conflict, a submission that failed or conflicted, or a take that conflicted or failed.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum FixCauseKind {
    #[serde(rename = "forecast")]
    Forecast,
    #[serde(rename = "submission_failed")]
    SubmissionFailed,
    #[serde(rename = "submission_conflicted")]
    SubmissionConflicted,
    #[serde(rename = "take_conflicted")]
    TakeConflicted,
    #[serde(rename = "take_failed")]
    TakeFailed,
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
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The commit that landed, or null where nothing landed.
    pub commit: RevisionOrNone,
    ///The fix's number in its base place, from 1.
    pub fix: Int,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///How it ended.
    pub outcome: FixOutcome,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///Why, or null.
    pub words: TextOrNone,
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
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The fix's number in its base place, from 1.
    pub fix: Int,
    ///Why the fix is needed.
    pub fix_cause: FixCause,
    ///The fix's place.
    pub fix_place: PlaceId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The fix's place's name.
    pub name: Name,
    ///The base's commit that the fix is for, or null.
    pub onto: RevisionOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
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
    pub fix: Int,
    pub place: PlaceId,
}
///Whether a branch would merge: clear, or in conflict.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum Forecast {
    #[serde(rename = "clear")]
    Clear,
    #[serde(rename = "conflict")]
    Conflict,
}
///Whether a place's branch would merge into its base changed.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.ForecastChanged")]
pub struct ForecastChanged {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The merge queue's entries that it names.
    pub entries: ::std::vec::Vec<Entry>,
    ///The SHA-256 of the file that lists the paths in conflict, or null where there are none.
    pub files_file: FileOrNone,
    ///The branch's head that was judged.
    pub head: Revision,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The base's commit that it was judged onto.
    pub onto: Revision,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///Whether it would merge.
    pub result: Forecast,
    ///The merge queue's words, or null.
    pub words: TextOrNone,
}
///The task group that a repetition of a stage was given: its position from 0, its number as the tasks file writes it or null, and how many tasks it holds. Its title and its tasks are in the start's file. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct GroupOrNone(pub ::std::option::Option<GroupOrNoneInner>);
impl ::std::ops::Deref for GroupOrNone {
    type Target = ::std::option::Option<GroupOrNoneInner>;
    fn deref(&self) -> &::std::option::Option<GroupOrNoneInner> {
        &self.0
    }
}
impl ::std::convert::From<GroupOrNone> for ::std::option::Option<GroupOrNoneInner> {
    fn from(value: GroupOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<GroupOrNoneInner>> for GroupOrNone {
    fn from(value: ::std::option::Option<GroupOrNoneInner>) -> Self {
        Self(value)
    }
}
///The task group that a repetition of a stage was given: its position from 0, its number as the tasks file writes it or null, and how many tasks it holds. Its title and its tasks are in the start's file. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupOrNoneInner {
    pub index: Int,
    pub number: NameOrNone,
    pub tasks: Int,
}
///Why a conversation hibernated: it was idle, a caller asked, its kept-open time ran out, or it waits for a person's round.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum HibernatedBy {
    #[serde(rename = "idle")]
    Idle,
    #[serde(rename = "caller")]
    Caller,
    #[serde(rename = "kept_open")]
    KeptOpen,
    #[serde(rename = "round")]
    Round,
}
///Why a conversation hibernated: it was idle, a caller asked, its kept-open time ran out, or it waits for a person's round. Or null.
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
///The intent that a place serves: its name, and the SHA-256 of its document. Or null.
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
///The intent that a place serves: its name, and the SHA-256 of its document. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct IntentOrNoneInner {
    pub digest: File,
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
///What goes through the merge queue: the place's submission, or its take of its base.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum LandingOf {
    #[serde(rename = "submission")]
    Submission,
    #[serde(rename = "take")]
    Take,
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
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///What it refuses.
    pub of: LandingOf,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The words that say why.
    pub words: Text,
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
///The launch and the number of the lease that a place runs under.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Lease {
    pub launch: LaunchId,
    pub number: Count,
}
///The launch and the number of the lease that a place runs under. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct LeaseOrNone(pub ::std::option::Option<LeaseOrNoneInner>);
impl ::std::ops::Deref for LeaseOrNone {
    type Target = ::std::option::Option<LeaseOrNoneInner>;
    fn deref(&self) -> &::std::option::Option<LeaseOrNoneInner> {
        &self.0
    }
}
impl ::std::convert::From<LeaseOrNone> for ::std::option::Option<LeaseOrNoneInner> {
    fn from(value: LeaseOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<LeaseOrNoneInner>> for LeaseOrNone {
    fn from(value: ::std::option::Option<LeaseOrNoneInner>) -> Self {
        Self(value)
    }
}
///The launch and the number of the lease that a place runs under. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct LeaseOrNoneInner {
    pub launch: LaunchId,
    pub number: Count,
}
///A move that answers a place's question: answer it, retry the stage or the submission it waits on, or drop the place. Version 10 has no hold.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum Move {
    #[serde(rename = "answer")]
    Answer,
    #[serde(rename = "retry")]
    Retry,
    #[serde(rename = "drop")]
    Drop,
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
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The member's move, by its id.
    pub made: MoveId,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///Whether the move changed the place, or found nothing left to do.
    pub taken: Bool,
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
///A move that answers a place's question: answer it, retry the stage or the submission it waits on, or drop the place. Version 10 has no hold. Or null.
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
///A member's move changed the place.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.MoveTaken")]
pub struct MoveTaken {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The member's move, by its id.
    pub made: MoveId,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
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
    pub entry: Int,
    pub notes: Int,
    pub origin: Name,
    pub place: PlaceId,
    pub stem: Name,
}
///How a run ended, in status's word for it: it delivered, it ended short, it finished, its agent was lost, its prompt was never begun, or its command failed.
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
    pub since_at: TimeOrNone,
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
///A place's worktree stands on its branch, so stages can start in it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.PlaceCreated")]
pub struct PlaceCreated {
    ///The act that made it.
    pub act: ActId,
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The commit it was made at.
    pub revision: Revision,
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
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The commit that landed, or null where nothing landed.
    pub commit: RevisionOrNone,
    ///The head of the branch that flume keeps, or null where it keeps none.
    pub head: RevisionOrNone,
    ///The id that the caller gave the launch, or null where it gave none. Under a lease it is the lease's launch.
    pub launch: LaunchIdOrNone,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///How the work ended.
    pub outcome: Ended,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///Why it ended, or null.
    pub words: TextOrNone,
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
    pub base: Branch,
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
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The origin that its claims are proposed on, or null for a place that proposes none.
    pub claims_origin: NameOrNone,
    ///What declared the kind.
    pub declared_by: DeclaredBy,
    ///The kind that the place's fixes run as, or null for a place that launches none.
    pub fix_kind: NameOrNone,
    ///The base place that this place is a fix for, or null.
    pub fix_of: FixRefOrNone,
    ///Whether a landing on its base starts a take of it.
    pub follows_takes: Bool,
    ///The intent it serves, or null for none.
    pub intent: IntentOrNone,
    ///The kind's name.
    pub kind: Name,
    ///The SHA-256 of the kind's file as it was read.
    pub kind_file: File,
    ///Where the kind was read.
    pub kind_source: KindSource,
    ///Whether the place's work goes to the merge queue.
    pub lands: Bool,
    ///The id that the caller gave the launch, or null where it gave none. Under a lease it is the lease's launch.
    pub launch: LaunchIdOrNone,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The mark that the launch gave the place, or null.
    pub mark: NameOrNone,
    ///The place's name.
    pub name: Name,
    ///The notes that this place was launched for, or null.
    pub notes_of: NotesRefOrNone,
    ///The SHA-256 of the file that holds the launch's parameters, or null for none.
    pub params_file: FileOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The unit or the bolt of the drive's plan that the launch runs, or null for a launch by hand. By it flume knows a kept branch of the same unit from another unit's.
    pub planned_work: PlannedWorkOrNone,
    ///The place's priority at the launch.
    pub priority: Priority,
    ///The live control that gave the priority, or null.
    pub priority_control: ControlIdOrNone,
    ///What gave the priority.
    pub priority_source: PrioritySource,
    ///The promotion policy of the place's submission, as its launch names it.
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
    ///The live control that named the stream, or null.
    pub stream_control: ControlIdOrNone,
    ///The selector of the setting that named the stream, or null.
    pub stream_selector: SelectorOrNone,
    ///What named the stream.
    pub stream_source: StreamSource,
    ///The SHA-256 of the kind's statechart, or null for a kind with none.
    pub template_file: FileOrNone,
    ///The random part of the keys of the place's deliveries.
    pub token: Token,
    ///The names of the variables that the settings give. No value is here.
    pub variables: ::std::vec::Vec<Name>,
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
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The live control that gave it, or null.
    pub control: ControlIdOrNone,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The place's priority from now on.
    pub priority: Priority,
    ///What gave it.
    pub source: PrioritySource,
}
///A place's worktree was removed.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.PlaceRemoved")]
pub struct PlaceRemoved {
    ///The act that removed it.
    pub act: ActId,
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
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
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The live control that moved it, or null.
    pub control: ControlIdOrNone,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The selector of the setting that named it, or null.
    pub selector: SelectorOrNone,
    ///What named the stream.
    pub source: StreamSource,
    ///The stream, by its name.
    pub stream: Name,
}
///Nothing of an ended place is left on the computer.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.PlaceTidied")]
pub struct PlaceTidied {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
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
///A piece of work of the drive's plan: a unit or a bolt, by its type and the id that Rollway gives it. A chore is a unit. Or null.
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
///A piece of work of the drive's plan: a unit or a bolt, by its type and the id that Rollway gives it. A chore is a unit. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PlannedWorkOrNoneInner {
    pub id: PlannedWorkId,
    #[serde(rename = "type")]
    pub type_: PlannedWorkType,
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
///A caller raised a place's promotion policy to `manual`, so its submission also waits for an approval. Nothing sets the policy back to `auto`.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.PromotionPolicyRaised")]
pub struct PromotionPolicyRaised {
    ///When it happened.
    pub at: Time,
    ///Who raised it, or null where the caller gave no name.
    pub by: AddressOrNone,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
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
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///Which resume of the run it was: 0 for its first session.
    pub resume: Int,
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
    ///Whether the agent carries an earlier conversation.
    pub carried: Bool,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The SHA-256 of the file that holds the prompt.
    pub prompt_file: File,
    ///Which resume of the run it was: 0 for its first session.
    pub resume: Int,
    ///The run.
    pub run_id: RunId,
}
///A place's question was answered, by whoever answered it. `waits` names work that comes first, and the place goes on by itself once all of it is there. At most one of a work's `channel` and `installation` is set, and `soak_time` only beside `installation`: the writer holds it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.QuestionAnswered")]
pub struct QuestionAnswered {
    ///When it happened.
    pub at: Time,
    ///Who answered, or null where the caller gave no name.
    pub by: AddressOrNone,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The question.
    pub question: QuestionId,
    ///The other work that must come first, one entry for each. The place waits for all of it, with one wait for each. Empty where the answer names no work.
    pub waits: ::std::vec::Vec<Work>,
    ///The answer.
    pub words: Text,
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
    ///The role or the person that it is for, or null for the place's recipients.
    pub addressee: AddressOrNone,
    ///Whether a person or an agent answers it.
    pub answered_by: AnsweredBy,
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The question's id.
    pub id: QuestionId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The moves that it takes.
    pub moves: ::std::vec::Vec<Move>,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The question's key.
    pub question: QuestionKey,
    ///The stage that asks, or null where the whole place does.
    pub stage: StageOrNone,
    ///What is asked, or null where the moves say it all.
    pub words: TextOrNone,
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
///A step of a place's setup finished. What its command printed stays on the computer.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.ReadinessStepFinished")]
pub struct ReadinessStepFinished {
    ///The act that ran the setup.
    pub act: ActId,
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The SHA-256 of the file that holds what the step printed, or null where it printed nothing.
    pub output_file: FileOrNone,
    ///Whether the step passed.
    pub passed: Bool,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The step's name.
    pub step: Name,
}
///Where a launch took its recipients from: the launch itself, its environment, its session, the answerer behind its stream, a standing agent, the base place of a fix, or a role's run.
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
}
///Where a launch took its recipients from, with the standing agent's name and the source that names the address, each null where it has none.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RecipientsSource {
    pub agent: NameOrNone,
    pub from: RecipientsFrom,
    pub source: NameOrNone,
}
///One region of a statechart: its name, the state it is in, and when it entered it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RegionState {
    pub entered_at: Time,
    pub region: Name,
    pub state: Name,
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
///What resumed a conversation: a caller, a message, an answer, an end's delivery, or a person's round.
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
    #[serde(rename = "round")]
    Round,
}
///What resumed a conversation: a caller, a message, an answer, an end's delivery, or a person's round. Or null.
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
///A caller asked to start a stage or the submission again. `waits` names work that comes first, and the place goes on by itself once all of it is there. At most one of a work's `channel` and `installation` is set, and `soak_time` only beside `installation`: the writer holds it.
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
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///Whether the caller forced it, though the agent was at work.
    pub forced: Bool,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The stage named, or null where the target names none.
    pub stage: StageOrNone,
    ///What starts again.
    pub target: RetryTarget,
    ///The other work that must come first, one entry for each. The place waits for all of it, with one wait for each. Empty where the answer names no work.
    pub waits: ::std::vec::Vec<Work>,
    ///What the caller tells the next run, or null.
    pub words: TextOrNone,
}
///What a retry starts again: the stage that is current, a stage named, or the submission.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum RetryTarget {
    #[serde(rename = "current")]
    Current,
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
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The role's address.
    pub role: Address,
    ///The words that say why.
    pub words: Text,
}
///A role was started for a delivery.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.RoleWoken")]
pub struct RoleWoken {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The role's address.
    pub role: Address,
}
///A stage began to wait for room: of the host, of its stream or of its account. Which of them lacks room can change while it waits, so flume works it out at each read.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.RoomWaitBegan")]
pub struct RoomWaitBegan {
    ///When it happened.
    pub at: Time,
    ///The conversation that it carries, or null.
    pub carry: CarryOrNone,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The start that the stage's deliverable will count from. Or null.
    pub counted: CountedOrNone,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The stage.
    pub stage: Stage,
    ///What the stage starts with once it has room.
    pub words: Text,
}
///A stage no longer waits for room.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.RoomWaitEnded")]
pub struct RoomWaitEnded {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The stage.
    pub stage: Stage,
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
///What sent work back: the submission, a later stage that found work, or a decision.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum SentBackSource {
    #[serde(rename = "submission")]
    Submission,
    #[serde(rename = "found_work")]
    FoundWork,
    #[serde(rename = "decision")]
    Decision,
}
///An entry of a statechart's stage got one more agent.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.SessionAdded")]
pub struct SessionAdded {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The SHA-256 of the file that declares the agent's part.
    pub declaration_file: File,
    ///Which entry of the stage it is.
    pub entry: Int,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The agent's number in the entry.
    pub session: Int,
    ///The stage.
    pub stage: Stage,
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
    ///Why it was closed.
    pub by: ClosedBy,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///Why it hibernated, where `by` is `hibernated`. Or null.
    pub hibernated_by: HibernatedByOrNone,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The run.
    pub run_id: RunId,
}
///An open conversation went idle.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.SessionIdled")]
pub struct SessionIdled {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///When the conversation went quiet.
    pub quiet_since_at: Time,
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
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The run.
    pub run_id: RunId,
    ///Until when it is kept open.
    pub until_at: Time,
}
///What named the session that an agent opens in: the launch, the stream's setting for the stage or for the kind, the stream's own, the stream's name, the place's own, or the role.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum SessionSource {
    #[serde(rename = "launch")]
    Launch,
    #[serde(rename = "stream_stage")]
    StreamStage,
    #[serde(rename = "stream_kind")]
    StreamKind,
    #[serde(rename = "stream")]
    Stream,
    #[serde(rename = "stream_name")]
    StreamName,
    #[serde(rename = "own")]
    Own,
    #[serde(rename = "role")]
    Role,
}
///A state that a region of a statechart left and can return to: the region, the inner region, and its state.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SetAside {
    pub inner: Name,
    pub region: Name,
    pub state: Name,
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
    pub different: ::std::vec::Vec<Name>,
    pub missing: ::std::vec::Vec<Name>,
    pub mode: NameOrNone,
    pub process: Bool,
    pub program: Bool,
    pub session: Bool,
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
    pub different: ::std::vec::Vec<Name>,
    pub missing: ::std::vec::Vec<Name>,
    pub mode: NameOrNone,
    pub process: Bool,
    pub program: Bool,
    pub session: Bool,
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
    pub answers: Int,
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The commits that the run made on the branch, where it did not deliver.
    pub commits: ::std::vec::Vec<Revision>,
    ///Which end of the run it is, from 1.
    pub end: Count,
    ///Its command's exit code, or null for an agent or a command that a signal ended.
    pub exit_code: IntOrNone,
    ///The task group that it was given, or null.
    pub group: GroupOrNone,
    ///The branch's head at the end, or null for a place with no branch.
    pub head: RevisionOrNone,
    ///The SHA-256 of the agent's last words, or null.
    pub last_words_file: FileOrNone,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The SHA-256 of the file that lists what the run recorded as made, or null.
    pub made_file: FileOrNone,
    ///Why its agent stopped short, or null where it did not.
    pub needs: NeedsOrNone,
    ///The claims' origin that held no round of a stage that proposes, or null.
    pub no_round_on: NameOrNone,
    ///How it ended.
    pub outcome: Outcome,
    ///The SHA-256 of its command's output, or null for an agent.
    pub output_file: FileOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///Whether the stage runs again, since its work isn't whole yet.
    pub repeats: Bool,
    ///The SHA-256 of the run's report, or null for none.
    pub report_file: FileOrNone,
    ///The run.
    pub run_id: RunId,
    ///How its agent began otherwise than asked, or null.
    pub settings_missing: SettingsDifferenceOrNone,
    ///The stage.
    pub stage: Stage,
    ///The words that it ended with, or null.
    pub words: TextOrNone,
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
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///Which entry of the stage it is, from 1.
    pub entry: Int,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///How many things the place's stages had recorded as made by then.
    pub made_count: Int,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The stage.
    pub stage: Stage,
}
///A conversation hibernated: its agent ended, and the conversation is kept.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.StageHibernated")]
pub struct StageHibernated {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The run.
    pub run_id: RunId,
    ///Why it hibernated.
    pub why: HibernatedBy,
}
///A run went past its stage's time. Nothing is ended for it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.StageLimitPassed")]
pub struct StageLimitPassed {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The stage's time, in seconds.
    pub limit_seconds: Int,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The run.
    pub run_id: RunId,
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
///A run that was stuck works again.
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
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The run.
    pub run_id: RunId,
}
///A stage could not start, because a part of it or a setting is missing.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.StageRefused")]
pub struct StageRefused {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The part that could not be filled, or null.
    pub part: NameOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The setting that is missing, or null.
    pub setting: NameOrNone,
    ///The stage.
    pub stage: Stage,
    ///The words that say why.
    pub words: Text,
}
///A conversation that hibernated goes on.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.StageResumed")]
pub struct StageResumed {
    ///When it happened.
    pub at: Time,
    ///What resumed it.
    pub by: ResumedBy,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///Which resume of the run it is, from 1.
    pub resume: Int,
    ///The run.
    pub run_id: RunId,
    ///The SHA-256 of the file that holds the resumed start's settings and its record.
    pub start_file: File,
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
    ///When it happened.
    pub at: Time,
    ///The entry of Boom's log at the start, or null for a stage that proposes nothing.
    pub boom_entry: IntOrNone,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///Whether it runs a command and no agent.
    pub command: Bool,
    ///The conversation that it goes on from, or null.
    pub conversation: ConversationOrNone,
    ///The earlier start that its deliverable counts from, or null where it counts from itself.
    pub counted: CountedOrNone,
    ///The task group that it was given, or null.
    pub group: GroupOrNone,
    ///The label that its agent counts toward, or null.
    pub label: NameOrNone,
    ///What gave the label, or null.
    pub label_source: LabelSourceOrNone,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///How many things the place's stages had recorded as made by then.
    pub made_count: Int,
    ///The roles that a stop-short of it may name.
    pub may_name: ::std::vec::Vec<Address>,
    ///Whether the program's own settings were passed.
    pub own_settings: OwnSettings,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The pool of its account, or null where it runs under none.
    pub pool: NameOrNone,
    ///The program that it runs.
    pub program: Name,
    ///The run's number in its stage, from 1.
    pub run: Count,
    ///The run's id.
    pub run_id: RunId,
    ///The session that its agent opens in, or null.
    pub session_name: NameOrNone,
    ///What named the session.
    pub session_source: SessionSource,
    ///Which layer gave each setting. No value is here.
    pub settings_from: ::std::vec::Vec<SettingSource>,
    ///The stage.
    pub stage: Stage,
    ///The SHA-256 of the file that holds the start's settings and its record.
    pub start_file: File,
    ///The branch's head at the start.
    pub start_head: Revision,
    ///The stream, by its name.
    pub stream: Name,
    ///What a retry or a submission that was sent back tells it, or null.
    pub words: TextOrNone,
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
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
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
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///Since when it is quiet.
    pub quiet_since_at: Time,
    ///The run.
    pub run_id: RunId,
    ///What flume read of it, or null.
    pub words: TextOrNone,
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
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///What differed, by name alone.
    pub difference: SettingsDifference,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The run.
    pub run_id: RunId,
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
    ///Who stopped it, or null where the caller gave no name.
    pub by: AddressOrNone,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///Whether the caller forced it, though the agent was at work.
    pub forced: Bool,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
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
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The words that say why.
    pub words: Text,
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
    ///Whether the merge queue removed the place's branch.
    pub branch_removed: Bool,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The commit that landed, or null where nothing landed.
    pub commit: RevisionOrNone,
    ///The merge queue's entries that it names.
    pub entries: ::std::vec::Vec<Entry>,
    ///The SHA-256 of the file that lists the paths in conflict, or null where there are none.
    pub files_file: FileOrNone,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The revision of the base that it was judged onto, or null where the merge queue named none.
    pub onto: RevisionOrNone,
    ///What came of it.
    pub outcome: Verdict,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///Whether the merge queue removed the place's worktree.
    pub place_removed: Bool,
    ///The submission's number in its place, from 1.
    pub submission: Int,
    ///The merge queue's words, or null.
    pub words: TextOrNone,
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
    ///The act that submitted it.
    pub act: ActId,
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The merge queue's entry, or null where it gave none yet.
    pub entry: EntryIdOrNone,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The entry that this one follows, or null for the first.
    pub previous_entry: EntryIdOrNone,
    ///The id of the request to the merge queue, or null where it gave none.
    pub request: NameOrNone,
    ///The submission's number in its place, from 1.
    pub submission: Int,
}
///A place's work is ready for the merge queue.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.SubmissionRequested")]
pub struct SubmissionRequested {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
}
///The merge queue gave a take's outcome.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.TakeEnded")]
pub struct TakeEnded {
    ///When it happened.
    pub at: Time,
    ///The head of the place's branch when the take ended. Or null where it could not be read.
    pub branch_head: RevisionOrNone,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The commit that landed, or null where nothing landed.
    pub commit: RevisionOrNone,
    ///The merge queue's entries that it names.
    pub entries: ::std::vec::Vec<Entry>,
    ///The SHA-256 of the file that lists the paths in conflict, or null where there are none.
    pub files_file: FileOrNone,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The revision of the base that it was judged onto, or null where the merge queue named none.
    pub onto: RevisionOrNone,
    ///What came of it.
    pub outcome: Verdict,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The take's number in its place, from 1.
    pub take: Int,
    ///The merge queue's words, or null.
    pub words: TextOrNone,
}
///A place's take of its base is in the merge queue.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.TakeQueued")]
pub struct TakeQueued {
    ///The act that asked for it.
    pub act: ActId,
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The merge queue's entry, or null where it gave none yet.
    pub entry: EntryIdOrNone,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The entry that this one follows, or null for the first.
    pub previous_entry: EntryIdOrNone,
    ///The id of the request to the merge queue, or null where it gave none.
    pub request: NameOrNone,
    ///The base's commit that it takes, or null where the merge queue picks it.
    pub revision: RevisionOrNone,
    ///The take's number in its place, from 1.
    pub take: Int,
}
///A place is to take its base's newer commits in.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.TakeRequested")]
pub struct TakeRequested {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The take's number in its place, from 1.
    pub take: Int,
}
///Words with each secret and each path taken out. `file` is the SHA-256 of the whole text where the words differ from it, else null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Text {
    pub file: FileOrNone,
    pub words: Words,
}
///Words with each secret and each path taken out. `file` is the SHA-256 of the whole text where the words differ from it, else null. Or null.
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
///Words with each secret and each path taken out. `file` is the SHA-256 of the whole text where the words differ from it, else null. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct TextOrNoneInner {
    pub file: FileOrNone,
    pub words: Words,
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
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///Each counter after it.
    pub counters: ::std::vec::Vec<Counter>,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///Each region's state after it.
    pub regions: ::std::vec::Vec<RegionState>,
    ///Each state that a region can return to.
    pub set_aside: ::std::vec::Vec<SetAside>,
    ///The transition.
    pub transition: TransitionId,
}
///A transition's id, as the statechart's engine names it.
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
///What came of a submission or a take: it landed, it failed its checks, it conflicted, it was withdrawn, or it was refused.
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
}
///A place began to wait, on one person, one role, one other work or one other thing. A place that waits on three works has three waits. The writer sets `work` where `on` is `work`, and no other time, and gives `blocked_branch` as null where `on` is not `merge_queue`: the schema cannot say so.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.WaitBegan")]
pub struct WaitBegan {
    ///When it happened.
    pub at: Time,
    ///The branch that the merge queue keeps back, the check, and the path in the repository that the check read, or null.
    pub blocked_branch: BlockedBranchOrNone,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///What it contests in the merge queue, or null.
    pub contest: ContestOrNone,
    ///The merge queue's entries that it names.
    pub entries: ::std::vec::Vec<Entry>,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The move that it waits for, or null where no move is asked.
    #[serde(rename = "move")]
    pub move_: MoveOrNone,
    ///What it waits on.
    pub on: WaitOn,
    ///The claims' origin whose round it waits for, or null.
    pub origin: NameOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The question that a wait on a person or an agent asks, or the one whose answer named the work; else null.
    pub question: QuestionIdOrNone,
    ///The entry of Boom's log that the round began at, or null for a wait on no round.
    pub round_from: IntOrNone,
    ///The run that waits, or null.
    pub run_id: RunIdOrNone,
    ///Since when it waits.
    pub since_at: Time,
    ///The stage that waits, or null where the whole place does.
    pub stage: StageOrNone,
    ///The agent's own work that it waits for.
    pub tasks: ::std::vec::Vec<OwnTask>,
    ///The wait, by its id.
    pub wait: WaitId,
    ///Why it waits, or null.
    pub words: TextOrNone,
    ///The other work that it waits for, or null where it waits on something else.
    pub work: WorkOrNone,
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
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The merge queue's entries that it names.
    pub entries: ::std::vec::Vec<Entry>,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The wait, by its id.
    pub wait: WaitId,
    ///How many of the round's claims still wait for an answer, or null for a wait on no round.
    pub waiting: IntOrNone,
    ///Why it still waits, or why it could not be read, or null.
    pub words: TextOrNone,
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
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The entry of Boom's log that the round was taken at, or null for a wait on no round.
    pub taken: IntOrNone,
    ///The wait, by its id.
    pub wait: WaitId,
    ///What became of the work, or null for a wait on something else.
    pub work_end: WorkEndOrNone,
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
///A wait went past its time and was reported once.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.WaitLimitPassed")]
pub struct WaitLimitPassed {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The wait, by its id.
    pub wait: WaitId,
}
///What a place waits on: a person, an agent, other work, the merge queue, a person's round, or the person who stopped the work and starts it again.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum WaitOn {
    #[serde(rename = "person")]
    Person,
    #[serde(rename = "agent")]
    Agent,
    #[serde(rename = "work")]
    Work,
    #[serde(rename = "merge_queue")]
    MergeQueue,
    #[serde(rename = "round")]
    Round,
    #[serde(rename = "stop")]
    Stop,
}
///A wait on a person or an agent went past the place's time, and is reported once. It is never written for a wait on other work, on the merge queue, on a round or after a stop: the schema cannot say so, since it names the wait by its id alone.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.WaitStalled")]
pub struct WaitStalled {
    ///Who is to answer, or null where nobody is known.
    pub answerer: AddressOrNone,
    ///Why nobody is known, or null.
    pub answerer_words: TextOrNone,
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The question that waits, or null.
    pub question: QuestionIdOrNone,
    ///The wait, by its id.
    pub wait: WaitId,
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
///Other work that must come first, in the form of a unit's `waits`: its name, with its repository and its place where they are known; and the channel or the installation where it must run, spelled as the unit's `on` spells it, with how long it must run there. With neither, the work is done once it merged. The writer sets at most one of `channel` and `installation`, and `soak_time` only beside `installation`: the schema cannot say so.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Work {
    pub channel: NameOrNone,
    pub installation: NameOrNone,
    pub name: Name,
    pub place: PlaceIdOrNone,
    pub repository: RepositoryOrNone,
    pub soak_time: SoakTimeOrNone,
}
///By what a wait on other work ended. `commit` is the merged commit where the work merged, or the commit of its landing where it runs. `version` is the version that holds it, where it runs. Each is null for every other result. Or null.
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
///By what a wait on other work ended. `commit` is the merged commit where the work merged, or the commit of its landing where it runs. `version` is the version that holds it, where it runs. Each is null for every other result. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct WorkEndOrNoneInner {
    pub commit: RevisionOrNone,
    pub result: WorkResult,
    pub version: NameOrNone,
}
///Other work that must come first, in the form of a unit's `waits`: its name, with its repository and its place where they are known; and the channel or the installation where it must run, spelled as the unit's `on` spells it, with how long it must run there. With neither, the work is done once it merged. The writer sets at most one of `channel` and `installation`, and `soak_time` only beside `installation`: the schema cannot say so. Or null.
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
///Other work that must come first, in the form of a unit's `waits`: its name, with its repository and its place where they are known; and the channel or the installation where it must run, spelled as the unit's `on` spells it, with how long it must run there. With neither, the work is done once it merged. The writer sets at most one of `channel` and `installation`, and `soak_time` only beside `installation`: the schema cannot say so. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct WorkOrNoneInner {
    pub channel: NameOrNone,
    pub installation: NameOrNone,
    pub name: Name,
    pub place: PlaceIdOrNone,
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
///The head of a place's branch stands on the repository's own remote, at `refs/sluice/work/<launch>/<lease number>`. A launch that is granted again goes on from the newest one. The place always has a lease here, since the lease names the ref.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v10.WorkSaved")]
pub struct WorkSaved {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The commit that stands on the remote.
    pub head: Revision,
    ///The launch and the number of the lease that the place runs under, which name the ref. Never null.
    pub lease: Lease,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The stage that was running when the push began, or the stage that ended for a save at a stage's end.
    pub stage: Stage,
}
///A place's work was sent back for another round.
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
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///How many times that source sent it back so far.
    pub count: Int,
    ///The launch and the number of the lease that the place runs under, or null for a place that no lease gave.
    pub lease: LeaseOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///What sent it back.
    pub source: SentBackSource,
    ///The stage that works on it next, or null where the kind has none for it.
    pub stage: StageOrNone,
    ///What is to be mended, or null.
    pub words: TextOrNone,
}
impl ::livestore_schema::SchemaType for AccountOn {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["stage", "launch"])
    }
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
        ::livestore_schema::value_schema::literals(["spent", "threshold", "full"])
    }
}
impl ::livestore_schema::SchemaType for ActId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for ActKind {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "create_place",
            "run_setup",
            "open_agent",
            "close_agent",
            "hand_words",
            "end_processes",
            "submit",
            "withdraw",
            "take_base",
            "open_branch",
            "close_branch",
            "move_checkout",
            "launch_place",
            "wake_role",
            "remove_place",
            "save_work",
            "remove_saved_work",
        ])
    }
}
impl ::livestore_schema::SchemaType for ActResult {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "done",
            "failed",
            "timed_out",
            "not_started",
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
impl ::livestore_schema::SchemaType for AnswerAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["message", "retry"])
    }
}
impl ::livestore_schema::SchemaType for AnsweredBy {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["person", "agent"])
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
            ("check", <Name as ::livestore_schema::SchemaType>::schema()),
            ("path", <Text as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Bool {
    fn schema() -> ::livestore_schema::ValueSchema {
        <bool as ::livestore_schema::SchemaType>::schema()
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
impl ::livestore_schema::SchemaType for CarryCause {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["spent", "lost", "hibernated"])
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
            ("carried", <Bool as ::livestore_schema::SchemaType>::schema()),
            ("cause", <CarryCause as ::livestore_schema::SchemaType>::schema()),
            ("resume", <Int as ::livestore_schema::SchemaType>::schema()),
            (
                "resumed_by",
                <ResumedByOrNone as ::livestore_schema::SchemaType>::schema(),
            ),
            ("run_id", <RunId as ::livestore_schema::SchemaType>::schema()),
            ("words", <TextOrNone as ::livestore_schema::SchemaType>::schema()),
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
            "time",
            "stopped",
            "agent_ended",
            "account_spent",
            "hibernated",
        ])
    }
}
impl ::livestore_schema::SchemaType for ContestOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ContestOrNoneInner,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for ContestOrNoneInner {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("cause", <FixCause as ::livestore_schema::SchemaType>::schema()),
            ("files_file", <FileOrNone as ::livestore_schema::SchemaType>::schema()),
            ("onto", <RevisionOrNone as ::livestore_schema::SchemaType>::schema()),
            ("queue", <Branch as ::livestore_schema::SchemaType>::schema()),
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
            ("carried", <Bool as ::livestore_schema::SchemaType>::schema()),
            ("cause", <CarryCause as ::livestore_schema::SchemaType>::schema()),
            ("run", <Count as ::livestore_schema::SchemaType>::schema()),
            ("words", <TextOrNone as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Count {
    fn schema() -> ::livestore_schema::ValueSchema {
        <i64 as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Counted {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("at", <Time as ::livestore_schema::SchemaType>::schema()),
            ("boom_entry", <IntOrNone as ::livestore_schema::SchemaType>::schema()),
            ("head", <Revision as ::livestore_schema::SchemaType>::schema()),
            ("made_count", <Int as ::livestore_schema::SchemaType>::schema()),
            ("run", <Count as ::livestore_schema::SchemaType>::schema()),
        ])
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
            ("at", <Time as ::livestore_schema::SchemaType>::schema()),
            ("boom_entry", <IntOrNone as ::livestore_schema::SchemaType>::schema()),
            ("head", <Revision as ::livestore_schema::SchemaType>::schema()),
            ("made_count", <Int as ::livestore_schema::SchemaType>::schema()),
            ("run", <Count as ::livestore_schema::SchemaType>::schema()),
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
impl ::livestore_schema::SchemaType for FixCause {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("entry", <EntryIdOrNone as ::livestore_schema::SchemaType>::schema()),
            ("head", <RevisionOrNone as ::livestore_schema::SchemaType>::schema()),
            ("kind", <FixCauseKind as ::livestore_schema::SchemaType>::schema()),
            ("onto", <RevisionOrNone as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for FixCauseKind {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "forecast",
            "submission_failed",
            "submission_conflicted",
            "take_conflicted",
            "take_failed",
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
            ("fix", <Int as ::livestore_schema::SchemaType>::schema()),
            ("place", <PlaceId as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Forecast {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["clear", "conflict"])
    }
}
impl ::livestore_schema::SchemaType for GroupOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            GroupOrNoneInner,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for GroupOrNoneInner {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("index", <Int as ::livestore_schema::SchemaType>::schema()),
            ("number", <NameOrNone as ::livestore_schema::SchemaType>::schema()),
            ("tasks", <Int as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for HibernatedBy {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "idle",
            "caller",
            "kept_open",
            "round",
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
            ("digest", <File as ::livestore_schema::SchemaType>::schema()),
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
        ::livestore_schema::value_schema::literals(["submission", "take"])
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
impl ::livestore_schema::SchemaType for Lease {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("launch", <LaunchId as ::livestore_schema::SchemaType>::schema()),
            ("number", <Count as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for LeaseOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            LeaseOrNoneInner,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for LeaseOrNoneInner {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("launch", <LaunchId as ::livestore_schema::SchemaType>::schema()),
            ("number", <Count as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Move {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["answer", "retry", "drop"])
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
            ("entry", <Int as ::livestore_schema::SchemaType>::schema()),
            ("notes", <Int as ::livestore_schema::SchemaType>::schema()),
            ("origin", <Name as ::livestore_schema::SchemaType>::schema()),
            ("place", <PlaceId as ::livestore_schema::SchemaType>::schema()),
            ("stem", <Name as ::livestore_schema::SchemaType>::schema()),
        ])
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
            ("since_at", <TimeOrNone as ::livestore_schema::SchemaType>::schema()),
        ])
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
            ("id", <PlannedWorkId as ::livestore_schema::SchemaType>::schema()),
            ("type", <PlannedWorkType as ::livestore_schema::SchemaType>::schema()),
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
        ])
    }
}
impl ::livestore_schema::SchemaType for RecipientsSource {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("agent", <NameOrNone as ::livestore_schema::SchemaType>::schema()),
            ("from", <RecipientsFrom as ::livestore_schema::SchemaType>::schema()),
            ("source", <NameOrNone as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for RegionState {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("entered_at", <Time as ::livestore_schema::SchemaType>::schema()),
            ("region", <Name as ::livestore_schema::SchemaType>::schema()),
            ("state", <Name as ::livestore_schema::SchemaType>::schema()),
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
            "round",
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
        ::livestore_schema::value_schema::literals(["current", "stage", "submission"])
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
            "found_work",
            "decision",
        ])
    }
}
impl ::livestore_schema::SchemaType for SessionSource {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "launch",
            "stream_stage",
            "stream_kind",
            "stream",
            "stream_name",
            "own",
            "role",
        ])
    }
}
impl ::livestore_schema::SchemaType for SetAside {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("inner", <Name as ::livestore_schema::SchemaType>::schema()),
            ("region", <Name as ::livestore_schema::SchemaType>::schema()),
            ("state", <Name as ::livestore_schema::SchemaType>::schema()),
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
            (
                "different",
                <::std::vec::Vec<Name> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "missing",
                <::std::vec::Vec<Name> as ::livestore_schema::SchemaType>::schema(),
            ),
            ("mode", <NameOrNone as ::livestore_schema::SchemaType>::schema()),
            ("process", <Bool as ::livestore_schema::SchemaType>::schema()),
            ("program", <Bool as ::livestore_schema::SchemaType>::schema()),
            ("session", <Bool as ::livestore_schema::SchemaType>::schema()),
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
            (
                "different",
                <::std::vec::Vec<Name> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "missing",
                <::std::vec::Vec<Name> as ::livestore_schema::SchemaType>::schema(),
            ),
            ("mode", <NameOrNone as ::livestore_schema::SchemaType>::schema()),
            ("process", <Bool as ::livestore_schema::SchemaType>::schema()),
            ("program", <Bool as ::livestore_schema::SchemaType>::schema()),
            ("session", <Bool as ::livestore_schema::SchemaType>::schema()),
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
impl ::livestore_schema::SchemaType for Text {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("file", <FileOrNone as ::livestore_schema::SchemaType>::schema()),
            ("words", <Words as ::livestore_schema::SchemaType>::schema()),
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
            ("file", <FileOrNone as ::livestore_schema::SchemaType>::schema()),
            ("words", <Words as ::livestore_schema::SchemaType>::schema()),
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
impl ::livestore_schema::SchemaType for Verdict {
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
impl ::livestore_schema::SchemaType for WaitId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for WaitOn {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "person",
            "agent",
            "work",
            "merge_queue",
            "round",
            "stop",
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
            ("place", <PlaceIdOrNone as ::livestore_schema::SchemaType>::schema()),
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
            ("commit", <RevisionOrNone as ::livestore_schema::SchemaType>::schema()),
            ("result", <WorkResult as ::livestore_schema::SchemaType>::schema()),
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
            ("place", <PlaceIdOrNone as ::livestore_schema::SchemaType>::schema()),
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
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 10,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"The definitions that version 10's events share. `<type>_or_none` is `<type>` or null.\",\n  \"$defs\": {\n    \"account_on\": {\n      \"description\": \"What changed its account: a stage's work that goes on, or a launch's next start.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"stage\",\n        \"launch\"\n      ]\n    },\n    \"account_source_or_none\": {\n      \"description\": \"How flume chose the account: the program's affinity, the pool's strategy, or the conversation that the start carries. Or null.\",\n      \"type\": [\n        \"string\",\n        \"null\"\n      ],\n      \"pattern\": \"^(affinity|strategy|conversation)$\"\n    },\n    \"account_why\": {\n      \"description\": \"Why the account changed: its usage limit was reached, its threshold was passed, or it has no room.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"spent\",\n        \"threshold\",\n        \"full\"\n      ]\n    },\n    \"act_id\": {\n      \"description\": \"An act's id: a UUID version 7, hyphenated and in lower case, which flume makes before the act begins.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"act_kind\": {\n      \"description\": \"A kind of act, which is a call to something outside flume: a place's worktree, its setup, its agent, its terminal's branch, the merge queue, a checkout, a launch, a role's start, or a commit saved on the repository's remote.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"create_place\",\n        \"run_setup\",\n        \"open_agent\",\n        \"close_agent\",\n        \"hand_words\",\n        \"end_processes\",\n        \"submit\",\n        \"withdraw\",\n        \"take_base\",\n        \"open_branch\",\n        \"close_branch\",\n        \"move_checkout\",\n        \"launch_place\",\n        \"wake_role\",\n        \"remove_place\",\n        \"save_work\",\n        \"remove_saved_work\"\n      ]\n    },\n    \"act_result\": {\n      \"description\": \"How an act ended: it was done, it failed, its time ran out, or it never started.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"done\",\n        \"failed\",\n        \"timed_out\",\n        \"not_started\"\n      ]\n    },\n    \"address\": {\n      \"description\": \"The address of a person, a role or another recipient, as flume's settings and deliveries spell it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"address_or_none\": {\n      \"description\": \"The address of a person, a role or another recipient, as flume's settings and deliveries spell it. Or null.\",\n      \"type\": [\n        \"string\",\n        \"null\"\n      ],\n      \"minLength\": 1,\n      \"maxLength\": 200,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"answer_act\": {\n      \"description\": \"How an answer reached the agent: as a message to the agent that was kept open, or as a retry of its stage.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"message\",\n        \"retry\"\n      ]\n    },\n    \"answered_by\": {\n      \"description\": \"Who answers a question: a person or an agent.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"person\",\n        \"agent\"\n      ]\n    },\n    \"base_source\": {\n      \"description\": \"Where a base's revision was read: the merge queue, the origin, the clone alone because it has no origin, or the clone because the origin lacks the branch.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"merge_queue\",\n        \"origin\",\n        \"no_origin\",\n        \"origin_lacks\"\n      ]\n    },\n    \"binding\": {\n      \"description\": \"The profiles that a repository binds for its place, its change, its merge queue and its claims, each null where it binds none.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"place\",\n        \"change\",\n        \"merge_queue\",\n        \"claims\"\n      ],\n      \"properties\": {\n        \"place\": {\n          \"$ref\": \"#/$defs/name_or_none\"\n        },\n        \"change\": {\n          \"$ref\": \"#/$defs/name_or_none\"\n        },\n        \"merge_queue\": {\n          \"$ref\": \"#/$defs/name_or_none\"\n        },\n        \"claims\": {\n          \"$ref\": \"#/$defs/name_or_none\"\n        }\n      }\n    },\n    \"blocked_branch_or_none\": {\n      \"description\": \"A branch that the merge queue keeps back, the check, and the path in the repository that the check read. Or null.\",\n      \"type\": [\n        \"object\",\n        \"null\"\n      ],\n      \"additionalProperties\": false,\n      \"required\": [\n        \"branch\",\n        \"check\",\n        \"path\"\n      ],\n      \"properties\": {\n        \"branch\": {\n          \"$ref\": \"#/$defs/branch\"\n        },\n        \"check\": {\n          \"$ref\": \"#/$defs/name\"\n        },\n        \"path\": {\n          \"$ref\": \"#/$defs/text\"\n        }\n      }\n    },\n    \"bool\": {\n      \"description\": \"True or false.\",\n      \"type\": \"boolean\"\n    },\n    \"branch\": {\n      \"description\": \"A git branch's name.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 300,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"branch_or_none\": {\n      \"description\": \"A git branch's name. Or null.\",\n      \"type\": [\n        \"string\",\n        \"null\"\n      ],\n      \"minLength\": 1,\n      \"maxLength\": 300,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"carry_or_none\": {\n      \"description\": \"What a stage's next start carries of an earlier run: the run and its resume, why the conversation moves on, whether it is carried, the words that say why not or null, and what resumed it or null. Or null.\",\n      \"type\": [\n        \"object\",\n        \"null\"\n      ],\n      \"additionalProperties\": false,\n      \"required\": [\n        \"run_id\",\n        \"resume\",\n        \"cause\",\n        \"carried\",\n        \"words\",\n        \"resumed_by\"\n      ],\n      \"properties\": {\n        \"run_id\": {\n          \"$ref\": \"#/$defs/run_id\"\n        },\n        \"resume\": {\n          \"$ref\": \"#/$defs/int\"\n        },\n        \"cause\": {\n          \"$ref\": \"#/$defs/carry_cause\"\n        },\n        \"carried\": {\n          \"$ref\": \"#/$defs/bool\"\n        },\n        \"words\": {\n          \"$ref\": \"#/$defs/text_or_none\"\n        },\n        \"resumed_by\": {\n          \"$ref\": \"#/$defs/resumed_by_or_none\"\n        }\n      }\n    },\n    \"carry_cause\": {\n      \"description\": \"Why a conversation goes on in another start: its account was spent, its agent was lost, or it hibernated.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"spent\",\n        \"lost\",\n        \"hibernated\"\n      ]\n    },\n    \"cause_id\": {\n      \"description\": \"The id of what caused an event.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"pattern\": \"^[A-Za-z0-9_-]+$\"\n    },\n    \"closed_by\": {\n      \"description\": \"Why an agent's session was closed: its time ran out, a caller stopped it, the agent ended, its account was spent, or it hibernated.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"time\",\n        \"stopped\",\n        \"agent_ended\",\n        \"account_spent\",\n        \"hibernated\"\n      ]\n    },\n    \"contest_or_none\": {\n      \"description\": \"What a base place contests in the merge queue: the cause of the fix that it needs, the queue's branch, the revision it was judged onto or null, and the file of the paths in conflict or null. Or null.\",\n      \"type\": [\n        \"object\",\n        \"null\"\n      ],\n      \"additionalProperties\": false,\n      \"required\": [\n        \"cause\",\n        \"queue\",\n        \"onto\",\n        \"files_file\"\n      ],\n      \"properties\": {\n        \"cause\": {\n          \"$ref\": \"#/$defs/fix_cause\"\n        },\n        \"queue\": {\n          \"$ref\": \"#/$defs/branch\"\n        },\n        \"onto\": {\n          \"$ref\": \"#/$defs/revision_or_none\"\n        },\n        \"files_file\": {\n          \"$ref\": \"#/$defs/file_or_none\"\n        }\n      }\n    },\n    \"control_id_or_none\": {\n      \"description\": \"A live control's id, as version 1's `LiveControlAsked` gives it. Or null.\",\n      \"type\": [\n        \"string\",\n        \"null\"\n      ],\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"pattern\": \"^[A-Za-z0-9_-]+$\"\n    },\n    \"conversation_or_none\": {\n      \"description\": \"The earlier run whose conversation a start goes on from: its number, why it goes on, whether it is carried, and the words that say why not, or null. Or null.\",\n      \"type\": [\n        \"object\",\n        \"null\"\n      ],\n      \"additionalProperties\": false,\n      \"required\": [\n        \"run\",\n        \"cause\",\n        \"carried\",\n        \"words\"\n      ],\n      \"properties\": {\n        \"run\": {\n          \"$ref\": \"#/$defs/count\"\n        },\n        \"cause\": {\n          \"$ref\": \"#/$defs/carry_cause\"\n        },\n        \"carried\": {\n          \"$ref\": \"#/$defs/bool\"\n        },\n        \"words\": {\n          \"$ref\": \"#/$defs/text_or_none\"\n        }\n      }\n    },\n    \"count\": {\n      \"description\": \"A whole number from 1.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"counted\": {\n      \"description\": \"The start that a stage's deliverable counts from: its run's number, its time, the branch's head then, the number of things recorded as made then, and the entry of Boom's log then or null.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"run\",\n        \"at\",\n        \"head\",\n        \"made_count\",\n        \"boom_entry\"\n      ],\n      \"properties\": {\n        \"run\": {\n          \"$ref\": \"#/$defs/count\"\n        },\n        \"at\": {\n          \"$ref\": \"#/$defs/time\"\n        },\n        \"head\": {\n          \"$ref\": \"#/$defs/revision\"\n        },\n        \"made_count\": {\n          \"$ref\": \"#/$defs/int\"\n        },\n        \"boom_entry\": {\n          \"$ref\": \"#/$defs/int_or_none\"\n        }\n      }\n    },\n    \"counted_or_none\": {\n      \"description\": \"The start that a stage's deliverable counts from: its run's number, its time, the branch's head then, the number of things recorded as made then, and the entry of Boom's log then or null. Or null.\",\n      \"type\": [\n        \"object\",\n        \"null\"\n      ],\n      \"additionalProperties\": false,\n      \"required\": [\n        \"run\",\n        \"at\",\n        \"head\",\n        \"made_count\",\n        \"boom_entry\"\n      ],\n      \"properties\": {\n        \"run\": {\n          \"$ref\": \"#/$defs/count\"\n        },\n        \"at\": {\n          \"$ref\": \"#/$defs/time\"\n        },\n        \"head\": {\n          \"$ref\": \"#/$defs/revision\"\n        },\n        \"made_count\": {\n          \"$ref\": \"#/$defs/int\"\n        },\n        \"boom_entry\": {\n          \"$ref\": \"#/$defs/int_or_none\"\n        }\n      }\n    },\n    \"counter\": {\n      \"description\": \"A statechart's counter: its name and its value.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"name\",\n        \"value\"\n      ],\n      \"properties\": {\n        \"name\": {\n          \"$ref\": \"#/$defs/name\"\n        },\n        \"value\": {\n          \"$ref\": \"#/$defs/int\"\n        }\n      }\n    },\n    \"declared_by\": {\n      \"description\": \"What declared the place's kind: the launch, the repository, flume or the host.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"launch\",\n        \"repository\",\n        \"flume\",\n        \"host\"\n      ]\n    },\n    \"end_key_or_none\": {\n      \"description\": \"The key of the end that an answer names, as the end's delivery holds it. Or null.\",\n      \"type\": [\n        \"string\",\n        \"null\"\n      ],\n      \"minLength\": 1,\n      \"maxLength\": 400,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"ended\": {\n      \"description\": \"Why a place's work ended: its submission landed, it was dropped, it was done, or its launch made no place.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"landed\",\n        \"dropped\",\n        \"done\",\n        \"refused\"\n      ]\n    },\n    \"entry\": {\n      \"description\": \"An entry of the merge queue: its id, and its branch or null.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"id\",\n        \"branch\"\n      ],\n      \"properties\": {\n        \"id\": {\n          \"$ref\": \"#/$defs/entry_id\"\n        },\n        \"branch\": {\n          \"$ref\": \"#/$defs/branch_or_none\"\n        }\n      }\n    },\n    \"entry_id\": {\n      \"description\": \"The merge queue's id of an entry.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"entry_id_or_none\": {\n      \"description\": \"The merge queue's id of an entry. Or null.\",\n      \"type\": [\n        \"string\",\n        \"null\"\n      ],\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"file\": {\n      \"description\": \"The SHA-256 of a file that stays on the computer, as 64 hexadecimal digits.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"file_or_none\": {\n      \"description\": \"The SHA-256 of a file that stays on the computer, as 64 hexadecimal digits. Or null.\",\n      \"type\": [\n        \"string\",\n        \"null\"\n      ],\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"fix_cause\": {\n      \"description\": \"Why a fix is needed: the kind of cause, and the head, the revision it was judged onto and the merge queue's entry, each null where the cause has none.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"kind\",\n        \"head\",\n        \"onto\",\n        \"entry\"\n      ],\n      \"properties\": {\n        \"kind\": {\n          \"$ref\": \"#/$defs/fix_cause_kind\"\n        },\n        \"head\": {\n          \"$ref\": \"#/$defs/revision_or_none\"\n        },\n        \"onto\": {\n          \"$ref\": \"#/$defs/revision_or_none\"\n        },\n        \"entry\": {\n          \"$ref\": \"#/$defs/entry_id_or_none\"\n        }\n      }\n    },\n    \"fix_cause_kind\": {\n      \"description\": \"What went wrong: a forecast conflict, a submission that failed or conflicted, or a take that conflicted or failed.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"forecast\",\n        \"submission_failed\",\n        \"submission_conflicted\",\n        \"take_conflicted\",\n        \"take_failed\"\n      ]\n    },\n    \"fix_outcome\": {\n      \"description\": \"How a fix ended: it landed, it was dropped, or its launch was refused.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"landed\",\n        \"dropped\",\n        \"refused\"\n      ]\n    },\n    \"fix_ref_or_none\": {\n      \"description\": \"The base place that a fix is for, the fix's number there, and its cause. Or null.\",\n      \"type\": [\n        \"object\",\n        \"null\"\n      ],\n      \"additionalProperties\": false,\n      \"required\": [\n        \"place\",\n        \"fix\",\n        \"cause\"\n      ],\n      \"properties\": {\n        \"place\": {\n          \"$ref\": \"#/$defs/place_id\"\n        },\n        \"fix\": {\n          \"$ref\": \"#/$defs/int\"\n        },\n        \"cause\": {\n          \"$ref\": \"#/$defs/fix_cause\"\n        }\n      }\n    },\n    \"forecast\": {\n      \"description\": \"Whether a branch would merge: clear, or in conflict.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"clear\",\n        \"conflict\"\n      ]\n    },\n    \"group_or_none\": {\n      \"description\": \"The task group that a repetition of a stage was given: its position from 0, its number as the tasks file writes it or null, and how many tasks it holds. Its title and its tasks are in the start's file. Or null.\",\n      \"type\": [\n        \"object\",\n        \"null\"\n      ],\n      \"additionalProperties\": false,\n      \"required\": [\n        \"index\",\n        \"number\",\n        \"tasks\"\n      ],\n      \"properties\": {\n        \"index\": {\n          \"$ref\": \"#/$defs/int\"\n        },\n        \"number\": {\n          \"$ref\": \"#/$defs/name_or_none\"\n        },\n        \"tasks\": {\n          \"$ref\": \"#/$defs/int\"\n        }\n      }\n    },\n    \"hibernated_by\": {\n      \"description\": \"Why a conversation hibernated: it was idle, a caller asked, its kept-open time ran out, or it waits for a person's round.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"idle\",\n        \"caller\",\n        \"kept_open\",\n        \"round\"\n      ]\n    },\n    \"int\": {\n      \"description\": \"A whole number from 0.\",\n      \"type\": \"integer\",\n      \"minimum\": 0,\n      \"maximum\": 9007199254740991\n    },\n    \"int_or_none\": {\n      \"description\": \"A whole number from 0. Or null.\",\n      \"type\": [\n        \"integer\",\n        \"null\"\n      ],\n      \"minimum\": 0,\n      \"maximum\": 9007199254740991\n    },\n    \"intent_or_none\": {\n      \"description\": \"The intent that a place serves: its name, and the SHA-256 of its document. Or null.\",\n      \"type\": [\n        \"object\",\n        \"null\"\n      ],\n      \"additionalProperties\": false,\n      \"required\": [\n        \"name\",\n        \"digest\"\n      ],\n      \"properties\": {\n        \"name\": {\n          \"$ref\": \"#/$defs/name\"\n        },\n        \"digest\": {\n          \"$ref\": \"#/$defs/file\"\n        }\n      }\n    },\n    \"kind\": {\n      \"description\": \"A kind's identity as its source spells it, `<source>/<name>@<version>`, or a kind as a setting names it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 300,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"kind_or_none\": {\n      \"description\": \"A kind's identity as its source spells it, `<source>/<name>@<version>`, or a kind as a setting names it. Or null.\",\n      \"type\": [\n        \"string\",\n        \"null\"\n      ],\n      \"minLength\": 1,\n      \"maxLength\": 300,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"kind_source\": {\n      \"description\": \"Where a kind was read: its identity, its source, the revision it was read at or null, and its hash or null.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"identity\",\n        \"source\",\n        \"revision\",\n        \"hash\"\n      ],\n      \"properties\": {\n        \"identity\": {\n          \"$ref\": \"#/$defs/kind\"\n        },\n        \"source\": {\n          \"$ref\": \"#/$defs/name\"\n        },\n        \"revision\": {\n          \"$ref\": \"#/$defs/revision_or_none\"\n        },\n        \"hash\": {\n          \"$ref\": \"#/$defs/file_or_none\"\n        }\n      }\n    },\n    \"label_source_or_none\": {\n      \"description\": \"Which setting gave a label: the host's for the repository and the kind, the host's for the kind, the host's for the repository, or the kind's own. Or null.\",\n      \"type\": [\n        \"string\",\n        \"null\"\n      ],\n      \"pattern\": \"^(host_repository_kind|host_kind|host_repository|kind)$\"\n    },\n    \"landing_of\": {\n      \"description\": \"What goes through the merge queue: the place's submission, or its take of its base.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"submission\",\n        \"take\"\n      ]\n    },\n    \"launch_id\": {\n      \"description\": \"A launch's id, as planning gives it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"pattern\": \"^[A-Za-z0-9_-]+$\"\n    },\n    \"launch_id_or_none\": {\n      \"description\": \"A launch's id, as planning gives it. Or null.\",\n      \"type\": [\n        \"string\",\n        \"null\"\n      ],\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"pattern\": \"^[A-Za-z0-9_-]+$\"\n    },\n    \"lease\": {\n      \"description\": \"The launch and the number of the lease that a place runs under.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"launch\",\n        \"number\"\n      ],\n      \"properties\": {\n        \"launch\": {\n          \"$ref\": \"#/$defs/launch_id\"\n        },\n        \"number\": {\n          \"$ref\": \"#/$defs/count\"\n        }\n      }\n    },\n    \"lease_or_none\": {\n      \"description\": \"The launch and the number of the lease that a place runs under. Or null.\",\n      \"type\": [\n        \"object\",\n        \"null\"\n      ],\n      \"additionalProperties\": false,\n      \"required\": [\n        \"launch\",\n        \"number\"\n      ],\n      \"properties\": {\n        \"launch\": {\n          \"$ref\": \"#/$defs/launch_id\"\n        },\n        \"number\": {\n          \"$ref\": \"#/$defs/count\"\n        }\n      }\n    },\n    \"move\": {\n      \"description\": \"A move that answers a place's question: answer it, retry the stage or the submission it waits on, or drop the place. Version 10 has no hold.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"answer\",\n        \"retry\",\n        \"drop\"\n      ]\n    },\n    \"move_or_none\": {\n      \"description\": \"A move that answers a place's question: answer it, retry the stage or the submission it waits on, or drop the place. Version 10 has no hold. Or null.\",\n      \"type\": [\n        \"string\",\n        \"null\"\n      ],\n      \"pattern\": \"^(answer|retry|drop)$\"\n    },\n    \"move_id\": {\n      \"description\": \"A member's move's id: a UUID version 7, hyphenated and in lower case, which the member's page makes when it makes the move.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"name\": {\n      \"description\": \"A name on one line that does not begin with `/`, so no absolute path is one.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"name_or_none\": {\n      \"description\": \"A name on one line that does not begin with `/`, so no absolute path is one. Or null.\",\n      \"type\": [\n        \"string\",\n        \"null\"\n      ],\n      \"minLength\": 1,\n      \"maxLength\": 200,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"needs_or_none\": {\n      \"description\": \"Why an agent stopped short: it needs an answer, or it found work that is not its own. Or null.\",\n      \"type\": [\n        \"string\",\n        \"null\"\n      ],\n      \"pattern\": \"^(needs_answer|found_work)$\"\n    },\n    \"notes_ref_or_none\": {\n      \"description\": \"The notes of a person that a place was launched for: the place whose proposal they are on, the claims' origin, the entry that sent them, how many they are, and the stem of the launched names. Or null.\",\n      \"type\": [\n        \"object\",\n        \"null\"\n      ],\n      \"additionalProperties\": false,\n      \"required\": [\n        \"place\",\n        \"origin\",\n        \"entry\",\n        \"notes\",\n        \"stem\"\n      ],\n      \"properties\": {\n        \"place\": {\n          \"$ref\": \"#/$defs/place_id\"\n        },\n        \"origin\": {\n          \"$ref\": \"#/$defs/name\"\n        },\n        \"entry\": {\n          \"$ref\": \"#/$defs/int\"\n        },\n        \"notes\": {\n          \"$ref\": \"#/$defs/int\"\n        },\n        \"stem\": {\n          \"$ref\": \"#/$defs/name\"\n        }\n      }\n    },\n    \"outcome\": {\n      \"description\": \"How a run ended, in status's word for it: it delivered, it ended short, it finished, its agent was lost, its prompt was never begun, or its command failed.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"delivered\",\n        \"ended-short\",\n        \"finished\",\n        \"lost\",\n        \"never-begun\",\n        \"failed\"\n      ]\n    },\n    \"own_settings\": {\n      \"description\": \"Whether a program's own settings were passed to it: it has none, they were passed, or the program refused them.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"none\",\n        \"passed\",\n        \"refused\"\n      ]\n    },\n    \"own_task\": {\n      \"description\": \"A piece of work that an agent runs on its own: its id, and since when or null. Its description is in the start's folder.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"id\",\n        \"since_at\"\n      ],\n      \"properties\": {\n        \"id\": {\n          \"$ref\": \"#/$defs/name\"\n        },\n        \"since_at\": {\n          \"$ref\": \"#/$defs/time_or_none\"\n        }\n      }\n    },\n    \"place_branch\": {\n      \"description\": \"A place's branch, or empty for a standing role's place, which works on no branch of its own.\",\n      \"type\": \"string\",\n      \"maxLength\": 300,\n      \"pattern\": \"^([^/\\\\r\\\\n][^\\\\r\\\\n]*)?$\"\n    },\n    \"place_id\": {\n      \"description\": \"A place's id in flume's store: the 32 hexadecimal digits of its launch's trace.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"place_id_or_none\": {\n      \"description\": \"A place's id in flume's store: the 32 hexadecimal digits of its launch's trace. Or null.\",\n      \"type\": [\n        \"string\",\n        \"null\"\n      ],\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"planned_work_or_none\": {\n      \"description\": \"A piece of work of the drive's plan: a unit or a bolt, by its type and the id that Rollway gives it. A chore is a unit. Or null.\",\n      \"type\": [\n        \"object\",\n        \"null\"\n      ],\n      \"additionalProperties\": false,\n      \"required\": [\n        \"type\",\n        \"id\"\n      ],\n      \"properties\": {\n        \"type\": {\n          \"$ref\": \"#/$defs/planned_work_type\"\n        },\n        \"id\": {\n          \"$ref\": \"#/$defs/planned_work_id\"\n        }\n      }\n    },\n    \"planned_work_id\": {\n      \"description\": \"The id that Rollway gives a unit or a bolt.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"planned_work_type\": {\n      \"description\": \"The type of a piece of work of the plan.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"unit\",\n        \"bolt\"\n      ]\n    },\n    \"priority\": {\n      \"description\": \"A place's priority. A higher priority starts first, and a priority may be below zero.\",\n      \"type\": \"integer\",\n      \"minimum\": -9007199254740991,\n      \"maximum\": 9007199254740991\n    },\n    \"priority_source\": {\n      \"description\": \"What gave a priority: the launch, the launch offer, the origin, the role, a caller's command, or a live control.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"launch\",\n        \"offer\",\n        \"origin\",\n        \"role\",\n        \"caller\",\n        \"control\"\n      ]\n    },\n    \"promotion_policy\": {\n      \"description\": \"Whether a submission merges once its required checks pass, `auto`, or also waits for an approval, `manual`.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"auto\",\n        \"manual\"\n      ]\n    },\n    \"question_id\": {\n      \"description\": \"A question's id: a UUID version 7, hyphenated and in lower case, which flume makes when it first asks the question and keeps for it.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"question_id_or_none\": {\n      \"description\": \"A question's id: a UUID version 7, hyphenated and in lower case, which flume makes when it first asks the question and keeps for it. Or null.\",\n      \"type\": [\n        \"string\",\n        \"null\"\n      ],\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"question_key\": {\n      \"description\": \"A question's key: the same for the same question of a place however often flume reads it. A question asked again has a new one.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 400,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"recipients_from\": {\n      \"description\": \"Where a launch took its recipients from: the launch itself, its environment, its session, the answerer behind its stream, a standing agent, the base place of a fix, or a role's run.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"launch\",\n        \"environment\",\n        \"session\",\n        \"answerer\",\n        \"standing\",\n        \"base_place\",\n        \"role_run\"\n      ]\n    },\n    \"recipients_source\": {\n      \"description\": \"Where a launch took its recipients from, with the standing agent's name and the source that names the address, each null where it has none.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"from\",\n        \"agent\",\n        \"source\"\n      ],\n      \"properties\": {\n        \"from\": {\n          \"$ref\": \"#/$defs/recipients_from\"\n        },\n        \"agent\": {\n          \"$ref\": \"#/$defs/name_or_none\"\n        },\n        \"source\": {\n          \"$ref\": \"#/$defs/name_or_none\"\n        }\n      }\n    },\n    \"region_state\": {\n      \"description\": \"One region of a statechart: its name, the state it is in, and when it entered it.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"region\",\n        \"state\",\n        \"entered_at\"\n      ],\n      \"properties\": {\n        \"region\": {\n          \"$ref\": \"#/$defs/name\"\n        },\n        \"state\": {\n          \"$ref\": \"#/$defs/name\"\n        },\n        \"entered_at\": {\n          \"$ref\": \"#/$defs/time\"\n        }\n      }\n    },\n    \"repository_or_none\": {\n      \"description\": \"A repository by its `owner/name` on its forge. Or null.\",\n      \"type\": [\n        \"string\",\n        \"null\"\n      ],\n      \"minLength\": 1,\n      \"maxLength\": 200,\n      \"pattern\": \"^[A-Za-z0-9][A-Za-z0-9_.-]*/[A-Za-z0-9_.-]+$\"\n    },\n    \"resumed_by\": {\n      \"description\": \"What resumed a conversation: a caller, a message, an answer, an end's delivery, or a person's round.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"caller\",\n        \"message\",\n        \"answer\",\n        \"delivery\",\n        \"round\"\n      ]\n    },\n    \"resumed_by_or_none\": {\n      \"description\": \"What resumed a conversation: a caller, a message, an answer, an end's delivery, or a person's round. Or null.\",\n      \"type\": [\n        \"string\",\n        \"null\"\n      ],\n      \"pattern\": \"^(caller|message|answer|delivery|round)$\"\n    },\n    \"retry_target\": {\n      \"description\": \"What a retry starts again: the stage that is current, a stage named, or the submission.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"current\",\n        \"stage\",\n        \"submission\"\n      ]\n    },\n    \"revision\": {\n      \"description\": \"A commit's full id, 40 or 64 hexadecimal digits.\",\n      \"type\": \"string\",\n      \"pattern\": \"^([0-9a-f]{40}|[0-9a-f]{64})$\"\n    },\n    \"revision_or_none\": {\n      \"description\": \"A commit's full id, 40 or 64 hexadecimal digits. Or null.\",\n      \"type\": [\n        \"string\",\n        \"null\"\n      ],\n      \"pattern\": \"^([0-9a-f]{40}|[0-9a-f]{64})$\"\n    },\n    \"run_id\": {\n      \"description\": \"A run's id: a UUID version 7, hyphenated and in lower case, which the start makes before flume opens the run's agent.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"run_id_or_none\": {\n      \"description\": \"A run's id: a UUID version 7, hyphenated and in lower case, which the start makes before flume opens the run's agent. Or null.\",\n      \"type\": [\n        \"string\",\n        \"null\"\n      ],\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"selector_or_none\": {\n      \"description\": \"Which places a stream's setting takes: those of a repository, of a kind, or of both, each null where it does not say. Or null.\",\n      \"type\": [\n        \"object\",\n        \"null\"\n      ],\n      \"additionalProperties\": false,\n      \"required\": [\n        \"repository\",\n        \"kind\"\n      ],\n      \"properties\": {\n        \"repository\": {\n          \"$ref\": \"#/$defs/name_or_none\"\n        },\n        \"kind\": {\n          \"$ref\": \"#/$defs/kind_or_none\"\n        }\n      }\n    },\n    \"sent_back_source\": {\n      \"description\": \"What sent work back: the submission, a later stage that found work, or a decision.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"submission\",\n        \"found_work\",\n        \"decision\"\n      ]\n    },\n    \"session_source\": {\n      \"description\": \"What named the session that an agent opens in: the launch, the stream's setting for the stage or for the kind, the stream's own, the stream's name, the place's own, or the role.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"launch\",\n        \"stream_stage\",\n        \"stream_kind\",\n        \"stream\",\n        \"stream_name\",\n        \"own\",\n        \"role\"\n      ]\n    },\n    \"set_aside\": {\n      \"description\": \"A state that a region of a statechart left and can return to: the region, the inner region, and its state.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"region\",\n        \"inner\",\n        \"state\"\n      ],\n      \"properties\": {\n        \"region\": {\n          \"$ref\": \"#/$defs/name\"\n        },\n        \"inner\": {\n          \"$ref\": \"#/$defs/name\"\n        },\n        \"state\": {\n          \"$ref\": \"#/$defs/name\"\n        }\n      }\n    },\n    \"setting_source\": {\n      \"description\": \"One setting of a start and the layer that gave it. Its value is never here.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"setting\",\n        \"source\"\n      ],\n      \"properties\": {\n        \"setting\": {\n          \"$ref\": \"#/$defs/name\"\n        },\n        \"source\": {\n          \"$ref\": \"#/$defs/name\"\n        }\n      }\n    },\n    \"settings_difference\": {\n      \"description\": \"How an agent began otherwise than its start asked: the names of the variables that are missing or differ, whether its program, its session or its process differ, and the mode it began in or null. No value is here.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"missing\",\n        \"different\",\n        \"program\",\n        \"session\",\n        \"process\",\n        \"mode\"\n      ],\n      \"properties\": {\n        \"missing\": {\n          \"type\": \"array\",\n          \"maxItems\": 500,\n          \"items\": {\n            \"$ref\": \"#/$defs/name\"\n          }\n        },\n        \"different\": {\n          \"type\": \"array\",\n          \"maxItems\": 500,\n          \"items\": {\n            \"$ref\": \"#/$defs/name\"\n          }\n        },\n        \"program\": {\n          \"$ref\": \"#/$defs/bool\"\n        },\n        \"session\": {\n          \"$ref\": \"#/$defs/bool\"\n        },\n        \"process\": {\n          \"$ref\": \"#/$defs/bool\"\n        },\n        \"mode\": {\n          \"$ref\": \"#/$defs/name_or_none\"\n        }\n      }\n    },\n    \"settings_difference_or_none\": {\n      \"description\": \"How an agent began otherwise than its start asked: the names of the variables that are missing or differ, whether its program, its session or its process differ, and the mode it began in or null. No value is here. Or null.\",\n      \"type\": [\n        \"object\",\n        \"null\"\n      ],\n      \"additionalProperties\": false,\n      \"required\": [\n        \"missing\",\n        \"different\",\n        \"program\",\n        \"session\",\n        \"process\",\n        \"mode\"\n      ],\n      \"properties\": {\n        \"missing\": {\n          \"type\": \"array\",\n          \"maxItems\": 500,\n          \"items\": {\n            \"$ref\": \"#/$defs/name\"\n          }\n        },\n        \"different\": {\n          \"type\": \"array\",\n          \"maxItems\": 500,\n          \"items\": {\n            \"$ref\": \"#/$defs/name\"\n          }\n        },\n        \"program\": {\n          \"$ref\": \"#/$defs/bool\"\n        },\n        \"session\": {\n          \"$ref\": \"#/$defs/bool\"\n        },\n        \"process\": {\n          \"$ref\": \"#/$defs/bool\"\n        },\n        \"mode\": {\n          \"$ref\": \"#/$defs/name_or_none\"\n        }\n      }\n    },\n    \"soak_time_or_none\": {\n      \"description\": \"How long the work must run there first: a whole number and one unit, `s`, `m`, `h`, `d` or `w`. Or null.\",\n      \"type\": [\n        \"string\",\n        \"null\"\n      ],\n      \"minLength\": 2,\n      \"maxLength\": 20,\n      \"pattern\": \"^[1-9][0-9]*[smhdw]$\"\n    },\n    \"stage\": {\n      \"description\": \"A stage's name, as its kind spells it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 300,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"stage_or_none\": {\n      \"description\": \"A stage's name, as its kind spells it. Or null.\",\n      \"type\": [\n        \"string\",\n        \"null\"\n      ],\n      \"minLength\": 1,\n      \"maxLength\": 300,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"stream_source\": {\n      \"description\": \"What named a stream: the launch, the intent, a setting of the host for the repository and the kind, for the repository or for the kind, the drive, the default, or a move.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"launch\",\n        \"intent\",\n        \"host_repository_kind\",\n        \"host_repository\",\n        \"host_kind\",\n        \"drive\",\n        \"default\",\n        \"move\"\n      ]\n    },\n    \"text\": {\n      \"description\": \"Words with each secret and each path taken out. `file` is the SHA-256 of the whole text where the words differ from it, else null.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"words\",\n        \"file\"\n      ],\n      \"properties\": {\n        \"words\": {\n          \"$ref\": \"#/$defs/words\"\n        },\n        \"file\": {\n          \"$ref\": \"#/$defs/file_or_none\"\n        }\n      }\n    },\n    \"text_or_none\": {\n      \"description\": \"Words with each secret and each path taken out. `file` is the SHA-256 of the whole text where the words differ from it, else null. Or null.\",\n      \"type\": [\n        \"object\",\n        \"null\"\n      ],\n      \"additionalProperties\": false,\n      \"required\": [\n        \"words\",\n        \"file\"\n      ],\n      \"properties\": {\n        \"words\": {\n          \"$ref\": \"#/$defs/words\"\n        },\n        \"file\": {\n          \"$ref\": \"#/$defs/file_or_none\"\n        }\n      }\n    },\n    \"time\": {\n      \"description\": \"A moment, in RFC 3339 in UTC.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"time_or_none\": {\n      \"description\": \"A moment, in RFC 3339 in UTC. Or null.\",\n      \"type\": [\n        \"string\",\n        \"null\"\n      ],\n      \"format\": \"date-time\"\n    },\n    \"token\": {\n      \"description\": \"The random part of the keys of a place's deliveries. It opens nothing.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"transition_id\": {\n      \"description\": \"A transition's id, as the statechart's engine names it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200,\n      \"pattern\": \"^[^/\\\\r\\\\n][^\\\\r\\\\n]*$\"\n    },\n    \"verdict\": {\n      \"description\": \"What came of a submission or a take: it landed, it failed its checks, it conflicted, it was withdrawn, or it was refused.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"landed\",\n        \"failed\",\n        \"conflict\",\n        \"withdrawn\",\n        \"refused\"\n      ]\n    },\n    \"wait_id\": {\n      \"description\": \"A wait's id: a UUID version 7, hyphenated and in lower case.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"wait_on\": {\n      \"description\": \"What a place waits on: a person, an agent, other work, the merge queue, a person's round, or the person who stopped the work and starts it again.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"person\",\n        \"agent\",\n        \"work\",\n        \"merge_queue\",\n        \"round\",\n        \"stop\"\n      ]\n    },\n    \"words\": {\n      \"description\": \"Words for a person to read, at most 8000 characters. They hold no secret, and no file's content.\",\n      \"type\": \"string\",\n      \"maxLength\": 8000\n    },\n    \"work\": {\n      \"description\": \"Other work that must come first, in the form of a unit's `waits`: its name, with its repository and its place where they are known; and the channel or the installation where it must run, spelled as the unit's `on` spells it, with how long it must run there. With neither, the work is done once it merged. The writer sets at most one of `channel` and `installation`, and `soak_time` only beside `installation`: the schema cannot say so.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"place\",\n        \"repository\",\n        \"name\",\n        \"channel\",\n        \"installation\",\n        \"soak_time\"\n      ],\n      \"properties\": {\n        \"place\": {\n          \"$ref\": \"#/$defs/place_id_or_none\"\n        },\n        \"repository\": {\n          \"$ref\": \"#/$defs/repository_or_none\"\n        },\n        \"name\": {\n          \"$ref\": \"#/$defs/name\"\n        },\n        \"channel\": {\n          \"$ref\": \"#/$defs/name_or_none\"\n        },\n        \"installation\": {\n          \"$ref\": \"#/$defs/name_or_none\"\n        },\n        \"soak_time\": {\n          \"$ref\": \"#/$defs/soak_time_or_none\"\n        }\n      }\n    },\n    \"work_or_none\": {\n      \"description\": \"Other work that must come first, in the form of a unit's `waits`: its name, with its repository and its place where they are known; and the channel or the installation where it must run, spelled as the unit's `on` spells it, with how long it must run there. With neither, the work is done once it merged. The writer sets at most one of `channel` and `installation`, and `soak_time` only beside `installation`: the schema cannot say so. Or null.\",\n      \"type\": [\n        \"object\",\n        \"null\"\n      ],\n      \"additionalProperties\": false,\n      \"required\": [\n        \"place\",\n        \"repository\",\n        \"name\",\n        \"channel\",\n        \"installation\",\n        \"soak_time\"\n      ],\n      \"properties\": {\n        \"place\": {\n          \"$ref\": \"#/$defs/place_id_or_none\"\n        },\n        \"repository\": {\n          \"$ref\": \"#/$defs/repository_or_none\"\n        },\n        \"name\": {\n          \"$ref\": \"#/$defs/name\"\n        },\n        \"channel\": {\n          \"$ref\": \"#/$defs/name_or_none\"\n        },\n        \"installation\": {\n          \"$ref\": \"#/$defs/name_or_none\"\n        },\n        \"soak_time\": {\n          \"$ref\": \"#/$defs/soak_time_or_none\"\n        }\n      }\n    },\n    \"work_end_or_none\": {\n      \"description\": \"By what a wait on other work ended. `commit` is the merged commit where the work merged, or the commit of its landing where it runs. `version` is the version that holds it, where it runs. Each is null for every other result. Or null.\",\n      \"type\": [\n        \"object\",\n        \"null\"\n      ],\n      \"additionalProperties\": false,\n      \"required\": [\n        \"result\",\n        \"commit\",\n        \"version\"\n      ],\n      \"properties\": {\n        \"result\": {\n          \"$ref\": \"#/$defs/work_result\"\n        },\n        \"commit\": {\n          \"$ref\": \"#/$defs/revision_or_none\"\n        },\n        \"version\": {\n          \"$ref\": \"#/$defs/name_or_none\"\n        }\n      }\n    },\n    \"work_result\": {\n      \"description\": \"What became of the work: it merged, it runs where the wait asks, it was dropped, it was sent back, its wait closed a circle of waits, or a newer answer replaced the wait.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"merged\",\n        \"runs\",\n        \"dropped\",\n        \"sent_back\",\n        \"circle\",\n        \"replaced\"\n      ]\n    },\n    \"hibernated_by_or_none\": {\n      \"description\": \"Why a conversation hibernated: it was idle, a caller asked, its kept-open time ran out, or it waits for a person's round. Or null.\",\n      \"type\": [\n        \"string\",\n        \"null\"\n      ],\n      \"pattern\": \"^(idle|caller|kept_open|round)$\"\n    }\n  }\n}",
    ),
    files: &[
        (
            "AccountChanged",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A stage or a launch goes on under another account.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"x-skippable\": true,\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"lease\",\n    \"on\",\n    \"stage\",\n    \"pool\",\n    \"from\",\n    \"to\",\n    \"why\",\n    \"carried\",\n    \"window\",\n    \"until_at\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"on\": {\n      \"$ref\": \"shared.schema.json#/$defs/account_on\",\n      \"description\": \"What changed its account.\"\n    },\n    \"stage\": {\n      \"$ref\": \"shared.schema.json#/$defs/stage_or_none\",\n      \"description\": \"The stage, or null for a launch.\"\n    },\n    \"pool\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The pool of accounts.\"\n    },\n    \"from\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The account before.\"\n    },\n    \"to\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The account from now on.\"\n    },\n    \"why\": {\n      \"$ref\": \"shared.schema.json#/$defs/account_why\",\n      \"description\": \"Why it changed.\"\n    },\n    \"carried\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether the conversation went with it.\"\n    },\n    \"window\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The usage window that was full, or null.\"\n    },\n    \"until_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time_or_none\",\n      \"description\": \"When the account before has room again, or null where that is not known.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"on\": \"stage\",\n      \"stage\": \"code\",\n      \"pool\": \"work\",\n      \"from\": \"seat-1\",\n      \"to\": \"seat-2\",\n      \"why\": \"threshold\",\n      \"carried\": true,\n      \"window\": \"five_hour\",\n      \"until_at\": \"2026-12-25T14:00:00Z\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ActEnded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"An act ended, and how.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"act\", \"result\", \"words\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"act\": {\n      \"$ref\": \"shared.schema.json#/$defs/act_id\",\n      \"description\": \"The act, by its id.\"\n    },\n    \"result\": {\n      \"$ref\": \"shared.schema.json#/$defs/act_result\",\n      \"description\": \"How it ended.\"\n    },\n    \"words\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"What the outside said, or null where it said nothing to keep.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"act\": \"019b5401-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"result\": \"done\",\n      \"words\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"act\": \"019b5401-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"result\": \"timed_out\",\n      \"words\": {\n        \"words\": \"The remote gave no answer in 120 seconds.\",\n        \"file\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ActStarted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"An act began: a call to something outside flume. It is written before the call, so a restart finds the act and looks whether it was done.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"lease\",\n    \"act\",\n    \"kind\",\n    \"stage\",\n    \"run_id\",\n    \"limit_seconds\",\n    \"given_file\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"act\": {\n      \"$ref\": \"shared.schema.json#/$defs/act_id\",\n      \"description\": \"The act, by its id.\"\n    },\n    \"kind\": {\n      \"$ref\": \"shared.schema.json#/$defs/act_kind\",\n      \"description\": \"What the act does.\"\n    },\n    \"stage\": {\n      \"$ref\": \"shared.schema.json#/$defs/stage_or_none\",\n      \"description\": \"The stage it is for, or null for an act of the whole place.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id_or_none\",\n      \"description\": \"The run it is for, or null where it is for none.\"\n    },\n    \"limit_seconds\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"How many seconds the act may take.\"\n    },\n    \"given_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file_or_none\",\n      \"description\": \"The SHA-256 of the file with what the act was given, kept on the computer, so that a restart can carry it on. Or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"act\": \"019b5401-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"kind\": \"open_agent\",\n      \"stage\": \"code\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"limit_seconds\": 60,\n      \"given_file\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"act\": \"019b5401-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"kind\": \"save_work\",\n      \"stage\": \"code\",\n      \"run_id\": null,\n      \"limit_seconds\": 120,\n      \"given_file\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "AgentDialogClosed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run's agent no longer waits in a dialog.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"run_id\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "AgentDialogOpened",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run's agent waits in a dialog of its program. The dialog's words stay on the computer.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"run_id\", \"dialog_file\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"dialog_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file\",\n      \"description\": \"The SHA-256 of the file that holds the dialog's words.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"dialog_file\": \"5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "AgentHeadMoved",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The branch's head moved while a run was at work. The next one puts a missed one right.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"x-skippable\": true,\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"run_id\", \"head\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"head\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision\",\n      \"description\": \"The branch's head now.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"head\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "AgentOpened",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run's agent was opened in its terminal.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"act\", \"run_id\", \"resume\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"act\": {\n      \"$ref\": \"shared.schema.json#/$defs/act_id\",\n      \"description\": \"The act that opened it.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"resume\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"Which resume of the run it was: 0 for its first session.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"act\": \"019b5401-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"resume\": 0,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "AgentStarted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run's agent said that it began.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"run_id\", \"resume\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"resume\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"Which resume of the run it was: 0 for its first session.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"resume\": 0,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "AnswerReceived",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The agent that stopped short has its answer. `waits` names work that comes first, and the place goes on by itself once all of it is there. At most one of a work's `channel` and `installation` is set, and `soak_time` only beside `installation`: the writer holds it.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"lease\",\n    \"question\",\n    \"run_id\",\n    \"act\",\n    \"key\",\n    \"words\",\n    \"waits\",\n    \"by\",\n    \"sent_at\",\n    \"counted\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"question\": {\n      \"$ref\": \"shared.schema.json#/$defs/question_id\",\n      \"description\": \"The question that it answers.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"act\": {\n      \"$ref\": \"shared.schema.json#/$defs/answer_act\",\n      \"description\": \"How the answer reached the agent.\"\n    },\n    \"key\": {\n      \"$ref\": \"shared.schema.json#/$defs/end_key_or_none\",\n      \"description\": \"The key of the end that it answers, or null.\"\n    },\n    \"words\": {\n      \"$ref\": \"shared.schema.json#/$defs/text\",\n      \"description\": \"The answer.\"\n    },\n    \"waits\": {\n      \"description\": \"The other work that must come first, one entry for each. The place waits for all of it, with one wait for each. Empty where the answer names no work.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/work\" }\n    },\n    \"by\": {\n      \"$ref\": \"shared.schema.json#/$defs/address_or_none\",\n      \"description\": \"Who answered, or null where the caller gave no name.\"\n    },\n    \"sent_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time_or_none\",\n      \"description\": \"When the answer was sent, or null where that is not known.\"\n    },\n    \"counted\": {\n      \"$ref\": \"shared.schema.json#/$defs/counted\",\n      \"description\": \"The start that the stage's deliverable counts from.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"question\": \"019b5404-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"act\": \"message\",\n      \"key\": \"code/1/ended-short\",\n      \"words\": {\n        \"words\": \"Use the second form.\",\n        \"file\": null\n      },\n      \"waits\": [],\n      \"by\": \"ada\",\n      \"sent_at\": \"2026-12-25T09:29:58Z\",\n      \"counted\": {\n        \"run\": 1,\n        \"at\": \"2026-12-25T08:10:00Z\",\n        \"head\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n        \"made_count\": 0,\n        \"boom_entry\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"question\": \"019b5404-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"act\": \"retry\",\n      \"key\": null,\n      \"words\": {\n        \"words\": \"Use the second form.\",\n        \"file\": null\n      },\n      \"waits\": [\n        {\n          \"place\": null,\n          \"repository\": \"acme/site\",\n          \"name\": \"write-the-rows\",\n          \"channel\": null,\n          \"installation\": null,\n          \"soak_time\": null\n        }\n      ],\n      \"by\": null,\n      \"sent_at\": null,\n      \"counted\": {\n        \"run\": 1,\n        \"at\": \"2026-12-25T08:10:00Z\",\n        \"head\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n        \"made_count\": 0,\n        \"boom_entry\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "BaseRevisionChanged",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The commit of the base that a place counts its own commits from changed.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"revision\", \"source\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"revision\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision\",\n      \"description\": \"The base's commit from now on.\"\n    },\n    \"source\": {\n      \"$ref\": \"shared.schema.json#/$defs/base_source\",\n      \"description\": \"Where it was read.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"revision\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n      \"source\": \"merge_queue\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "CheckoutAdded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A standing role's place got a checkout of one of its repositories.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"lease\",\n    \"checkout\",\n    \"address\",\n    \"base\",\n    \"binding\",\n    \"revision\",\n    \"source\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"checkout\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"The checkout's number in its place.\"\n    },\n    \"address\": {\n      \"$ref\": \"shared.schema.json#/$defs/repository_or_none\",\n      \"description\": \"The repository, or null where its clone has no forge origin.\"\n    },\n    \"base\": {\n      \"$ref\": \"shared.schema.json#/$defs/branch\",\n      \"description\": \"The branch that the checkout follows.\"\n    },\n    \"binding\": {\n      \"$ref\": \"shared.schema.json#/$defs/binding\",\n      \"description\": \"The profiles that the repository binds.\"\n    },\n    \"revision\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision\",\n      \"description\": \"The commit that it stands at.\"\n    },\n    \"source\": {\n      \"$ref\": \"shared.schema.json#/$defs/base_source\",\n      \"description\": \"Where that commit was read.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"checkout\": 2,\n      \"address\": \"acme/site\",\n      \"base\": \"main\",\n      \"binding\": {\n        \"place\": \"worktree\",\n        \"change\": \"openspec\",\n        \"merge_queue\": \"sluice\",\n        \"claims\": null\n      },\n      \"revision\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n      \"source\": \"origin\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "CheckoutMoveFailed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A checkout could not move to its branch's newer commit. Nothing is decided from it.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"x-skippable\": true,\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"checkout\", \"tip\", \"words\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"checkout\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"The checkout's number in its place.\"\n    },\n    \"tip\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision_or_none\",\n      \"description\": \"The commit that it was to move to, or null where it could not be read.\"\n    },\n    \"words\": {\n      \"$ref\": \"shared.schema.json#/$defs/text\",\n      \"description\": \"The words that say why.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"checkout\": 2,\n      \"tip\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"words\": {\n        \"words\": \"The checkout has changes that are not committed.\",\n        \"file\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "CheckoutMoved",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A checkout moved to its branch's newer commit.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"checkout\", \"revision\", \"source\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"checkout\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"The checkout's number in its place.\"\n    },\n    \"revision\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision\",\n      \"description\": \"The commit that it stands at now.\"\n    },\n    \"source\": {\n      \"$ref\": \"shared.schema.json#/$defs/base_source\",\n      \"description\": \"Where that commit was read.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"checkout\": 2,\n      \"revision\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"source\": \"origin\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ConversationCarryFailed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A conversation could not be carried into another start.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"run_id\", \"words\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"words\": {\n      \"$ref\": \"shared.schema.json#/$defs/text\",\n      \"description\": \"The words that say why.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"words\": {\n        \"words\": \"The program keeps no record of the conversation.\",\n        \"file\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "DecisionAnswered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A decision that a place's statechart asked was answered. `waits` names work that comes first, and the place goes on by itself once all of it is there. At most one of a work's `channel` and `installation` is set, and `soak_time` only beside `installation`: the writer holds it.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"lease\",\n    \"answer_id\",\n    \"region\",\n    \"answer\",\n    \"waits\",\n    \"by\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"answer_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The answer's id, which makes a repeat do nothing.\"\n    },\n    \"region\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The region that asked.\"\n    },\n    \"answer\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The answer that was chosen.\"\n    },\n    \"waits\": {\n      \"description\": \"The other work that must come first, one entry for each. The place waits for all of it, with one wait for each. Empty where the answer names no work.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/work\" }\n    },\n    \"by\": {\n      \"$ref\": \"shared.schema.json#/$defs/address\",\n      \"description\": \"Who answered.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"answer_id\": \"ans-7\",\n      \"region\": \"main\",\n      \"answer\": \"go-on\",\n      \"waits\": [],\n      \"by\": \"ada\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"answer_id\": \"ans-8\",\n      \"region\": \"main\",\n      \"answer\": \"go-on\",\n      \"waits\": [\n        {\n          \"place\": null,\n          \"repository\": \"acme/site\",\n          \"name\": \"write-the-rows\",\n          \"channel\": null,\n          \"installation\": null,\n          \"soak_time\": null\n        }\n      ],\n      \"by\": \"ada\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "FinishRequested",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A caller said that a conversation is done, so the place goes on.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"run_id\", \"words\", \"forced\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The conversation's run.\"\n    },\n    \"words\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"What the caller tells the next stage, or null.\"\n    },\n    \"forced\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether the caller forced it, though the agent was at work.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"words\": {\n        \"words\": \"Take the second form.\",\n        \"file\": null\n      },\n      \"forced\": false,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "FixEnded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A base place's fix ended.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"fix\", \"outcome\", \"commit\", \"words\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"fix\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"The fix's number in its base place, from 1.\"\n    },\n    \"outcome\": {\n      \"$ref\": \"shared.schema.json#/$defs/fix_outcome\",\n      \"description\": \"How it ended.\"\n    },\n    \"commit\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision_or_none\",\n      \"description\": \"The commit that landed, or null where nothing landed.\"\n    },\n    \"words\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"Why, or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"fix\": 1,\n      \"outcome\": \"landed\",\n      \"commit\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"words\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "FixLaunched",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A base place launched a fix.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"lease\",\n    \"fix\",\n    \"name\",\n    \"fix_place\",\n    \"fix_cause\",\n    \"onto\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"fix\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"The fix's number in its base place, from 1.\"\n    },\n    \"name\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The fix's place's name.\"\n    },\n    \"fix_place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The fix's place.\"\n    },\n    \"fix_cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/fix_cause\",\n      \"description\": \"Why the fix is needed.\"\n    },\n    \"onto\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision_or_none\",\n      \"description\": \"The base's commit that the fix is for, or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"fix\": 1,\n      \"name\": \"keeps-a-store-fix-1\",\n      \"fix_place\": \"7d1c5a0be2f94c6f8f0f3a5e9b2d4c61\",\n      \"fix_cause\": {\n        \"kind\": \"forecast\",\n        \"head\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n        \"onto\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n        \"entry\": null\n      },\n      \"onto\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ForecastChanged",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"Whether a place's branch would merge into its base changed.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"lease\",\n    \"head\",\n    \"onto\",\n    \"result\",\n    \"files_file\",\n    \"entries\",\n    \"words\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"head\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision\",\n      \"description\": \"The branch's head that was judged.\"\n    },\n    \"onto\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision\",\n      \"description\": \"The base's commit that it was judged onto.\"\n    },\n    \"result\": {\n      \"$ref\": \"shared.schema.json#/$defs/forecast\",\n      \"description\": \"Whether it would merge.\"\n    },\n    \"files_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file_or_none\",\n      \"description\": \"The SHA-256 of the file that lists the paths in conflict, or null where there are none.\"\n    },\n    \"entries\": {\n      \"description\": \"The merge queue's entries that it names.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/entry\" }\n    },\n    \"words\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"The merge queue's words, or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"head\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"onto\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n      \"result\": \"conflict\",\n      \"files_file\": \"8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a\",\n      \"entries\": [\n        {\n          \"id\": \"0193f0a2\",\n          \"branch\": \"fix/store-drives\"\n        }\n      ],\n      \"words\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "LandingRefused",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The merge queue refuses to land the work until a person acts.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"of\", \"words\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"of\": {\n      \"$ref\": \"shared.schema.json#/$defs/landing_of\",\n      \"description\": \"What it refuses.\"\n    },\n    \"words\": {\n      \"$ref\": \"shared.schema.json#/$defs/text\",\n      \"description\": \"The words that say why.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"of\": \"submission\",\n      \"words\": {\n        \"words\": \"The bolt waits for its approval.\",\n        \"file\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "MoveClaimed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place claimed a member's move, so that no other turn does it a second time.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"made\", \"taken\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"made\": {\n      \"$ref\": \"shared.schema.json#/$defs/move_id\",\n      \"description\": \"The member's move, by its id.\"\n    },\n    \"taken\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether the move changed the place, or found nothing left to do.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"made\": \"019b5403-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"taken\": true,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "MoveTaken",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A member's move changed the place.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"made\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"made\": {\n      \"$ref\": \"shared.schema.json#/$defs/move_id\",\n      \"description\": \"The member's move, by its id.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"made\": \"019b5403-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "PlaceCreated",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place's worktree stands on its branch, so stages can start in it.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"act\", \"revision\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"act\": {\n      \"$ref\": \"shared.schema.json#/$defs/act_id\",\n      \"description\": \"The act that made it.\"\n    },\n    \"revision\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision\",\n      \"description\": \"The commit it was made at.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"act\": \"019b5401-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"revision\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "PlaceEnded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place's work ended: how, at which commit, and why. An end can come late, after its launch's lease took a newer number, since flume drops such a place only once the merge queue ended its submission with no merge. Such an end counts: `landed` ends the launch, and after `dropped` the launch goes on under the newer number.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"lease\",\n    \"launch\",\n    \"outcome\",\n    \"commit\",\n    \"head\",\n    \"words\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"launch\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The id that the caller gave the launch, or null where it gave none. Under a lease it is the lease's launch.\"\n    },\n    \"outcome\": {\n      \"$ref\": \"shared.schema.json#/$defs/ended\",\n      \"description\": \"How the work ended.\"\n    },\n    \"commit\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision_or_none\",\n      \"description\": \"The commit that landed, or null where nothing landed.\"\n    },\n    \"head\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision_or_none\",\n      \"description\": \"The head of the branch that flume keeps, or null where it keeps none.\"\n    },\n    \"words\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"Why it ended, or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": {\n        \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n        \"number\": 1\n      },\n      \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n      \"outcome\": \"landed\",\n      \"commit\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"head\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"words\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"launch\": null,\n      \"outcome\": \"dropped\",\n      \"commit\": null,\n      \"head\": null,\n      \"words\": {\n        \"words\": \"The work is not needed any more.\",\n        \"file\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "PlaceLaunched",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place was launched, with everything that its launch settled. It is written before the worktree is made. A place launches once.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"lease\",\n    \"launch\",\n    \"planned_work\",\n    \"intent\",\n    \"name\",\n    \"kind\",\n    \"repository\",\n    \"branch\",\n    \"base\",\n    \"base_revision\",\n    \"base_source\",\n    \"declared_by\",\n    \"kind_source\",\n    \"kind_file\",\n    \"template_file\",\n    \"settings_file\",\n    \"params_file\",\n    \"variables\",\n    \"stages\",\n    \"lands\",\n    \"promotion_policy\",\n    \"binding\",\n    \"brief\",\n    \"mark\",\n    \"recipients\",\n    \"recipients_source\",\n    \"role\",\n    \"stream\",\n    \"stream_source\",\n    \"stream_selector\",\n    \"stream_control\",\n    \"priority\",\n    \"priority_source\",\n    \"priority_control\",\n    \"stall_after_seconds\",\n    \"fix_kind\",\n    \"fix_of\",\n    \"notes_of\",\n    \"claims_origin\",\n    \"follows_takes\",\n    \"token\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"launch\": {\n      \"$ref\": \"shared.schema.json#/$defs/launch_id_or_none\",\n      \"description\": \"The id that the caller gave the launch, or null where it gave none. Under a lease it is the lease's launch.\"\n    },\n    \"planned_work\": {\n      \"$ref\": \"shared.schema.json#/$defs/planned_work_or_none\",\n      \"description\": \"The unit or the bolt of the drive's plan that the launch runs, or null for a launch by hand. By it flume knows a kept branch of the same unit from another unit's.\"\n    },\n    \"intent\": {\n      \"$ref\": \"shared.schema.json#/$defs/intent_or_none\",\n      \"description\": \"The intent it serves, or null for none.\"\n    },\n    \"name\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The place's name.\"\n    },\n    \"kind\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The kind's name.\"\n    },\n    \"repository\": {\n      \"$ref\": \"shared.schema.json#/$defs/repository_or_none\",\n      \"description\": \"The repository, or null where its clone has no forge origin.\"\n    },\n    \"branch\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_branch\",\n      \"description\": \"The place's branch, or empty for a standing role's place.\"\n    },\n    \"base\": {\n      \"$ref\": \"shared.schema.json#/$defs/branch\",\n      \"description\": \"The branch that it starts from and lands on.\"\n    },\n    \"base_revision\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision\",\n      \"description\": \"The base's commit that the place starts from.\"\n    },\n    \"base_source\": {\n      \"$ref\": \"shared.schema.json#/$defs/base_source\",\n      \"description\": \"Where that commit was read.\"\n    },\n    \"declared_by\": {\n      \"$ref\": \"shared.schema.json#/$defs/declared_by\",\n      \"description\": \"What declared the kind.\"\n    },\n    \"kind_source\": {\n      \"$ref\": \"shared.schema.json#/$defs/kind_source\",\n      \"description\": \"Where the kind was read.\"\n    },\n    \"kind_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file\",\n      \"description\": \"The SHA-256 of the kind's file as it was read.\"\n    },\n    \"template_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file_or_none\",\n      \"description\": \"The SHA-256 of the kind's statechart, or null for a kind with none.\"\n    },\n    \"settings_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file\",\n      \"description\": \"The SHA-256 of the file that holds the launch's settings.\"\n    },\n    \"params_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file_or_none\",\n      \"description\": \"The SHA-256 of the file that holds the launch's parameters, or null for none.\"\n    },\n    \"variables\": {\n      \"description\": \"The names of the variables that the settings give. No value is here.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/name\" }\n    },\n    \"stages\": {\n      \"description\": \"The kind's stages, in order.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/stage\" }\n    },\n    \"lands\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether the place's work goes to the merge queue.\"\n    },\n    \"promotion_policy\": {\n      \"$ref\": \"shared.schema.json#/$defs/promotion_policy\",\n      \"description\": \"The promotion policy of the place's submission, as its launch names it.\"\n    },\n    \"binding\": {\n      \"$ref\": \"shared.schema.json#/$defs/binding\",\n      \"description\": \"The profiles that the repository binds.\"\n    },\n    \"brief\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"What the launch asks for, or null.\"\n    },\n    \"mark\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The mark that the launch gave the place, or null.\"\n    },\n    \"recipients\": {\n      \"description\": \"Who gets the place's ends.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/address\" }\n    },\n    \"recipients_source\": {\n      \"$ref\": \"shared.schema.json#/$defs/recipients_source\",\n      \"description\": \"Where the launch took its recipients from.\"\n    },\n    \"role\": {\n      \"$ref\": \"shared.schema.json#/$defs/address_or_none\",\n      \"description\": \"The role's address for a standing role's place, else null.\"\n    },\n    \"stream\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The stream that the place's agents run in.\"\n    },\n    \"stream_source\": {\n      \"$ref\": \"shared.schema.json#/$defs/stream_source\",\n      \"description\": \"What named the stream.\"\n    },\n    \"stream_selector\": {\n      \"$ref\": \"shared.schema.json#/$defs/selector_or_none\",\n      \"description\": \"The selector of the setting that named the stream, or null.\"\n    },\n    \"stream_control\": {\n      \"$ref\": \"shared.schema.json#/$defs/control_id_or_none\",\n      \"description\": \"The live control that named the stream, or null.\"\n    },\n    \"priority\": {\n      \"$ref\": \"shared.schema.json#/$defs/priority\",\n      \"description\": \"The place's priority at the launch.\"\n    },\n    \"priority_source\": {\n      \"$ref\": \"shared.schema.json#/$defs/priority_source\",\n      \"description\": \"What gave the priority.\"\n    },\n    \"priority_control\": {\n      \"$ref\": \"shared.schema.json#/$defs/control_id_or_none\",\n      \"description\": \"The live control that gave the priority, or null.\"\n    },\n    \"stall_after_seconds\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"How many seconds the place may wait on a person or an agent before it is stalled.\"\n    },\n    \"fix_kind\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The kind that the place's fixes run as, or null for a place that launches none.\"\n    },\n    \"fix_of\": {\n      \"$ref\": \"shared.schema.json#/$defs/fix_ref_or_none\",\n      \"description\": \"The base place that this place is a fix for, or null.\"\n    },\n    \"notes_of\": {\n      \"$ref\": \"shared.schema.json#/$defs/notes_ref_or_none\",\n      \"description\": \"The notes that this place was launched for, or null.\"\n    },\n    \"claims_origin\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The origin that its claims are proposed on, or null for a place that proposes none.\"\n    },\n    \"follows_takes\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether a landing on its base starts a take of it.\"\n    },\n    \"token\": {\n      \"$ref\": \"shared.schema.json#/$defs/token\",\n      \"description\": \"The random part of the keys of the place's deliveries.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"launch\": null,\n      \"planned_work\": null,\n      \"intent\": null,\n      \"name\": \"store-drives\",\n      \"kind\": \"fix\",\n      \"repository\": \"acme/api\",\n      \"branch\": \"fix/store-drives\",\n      \"base\": \"main\",\n      \"base_revision\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n      \"base_source\": \"merge_queue\",\n      \"declared_by\": \"flume\",\n      \"kind_source\": {\n        \"identity\": \"flume/fix@2\",\n        \"source\": \"flume\",\n        \"revision\": null,\n        \"hash\": null\n      },\n      \"kind_file\": \"1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a\",\n      \"template_file\": null,\n      \"settings_file\": \"2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b\",\n      \"params_file\": null,\n      \"variables\": [\"CACHE_DIR\"],\n      \"stages\": [\"code\"],\n      \"lands\": true,\n      \"promotion_policy\": \"auto\",\n      \"binding\": {\n        \"place\": \"worktree\",\n        \"change\": \"openspec\",\n        \"merge_queue\": \"sluice\",\n        \"claims\": null\n      },\n      \"brief\": {\n        \"words\": \"Store each drive's rows.\",\n        \"file\": null\n      },\n      \"mark\": null,\n      \"recipients\": [\"review\"],\n      \"recipients_source\": {\n        \"from\": \"launch\",\n        \"agent\": null,\n        \"source\": null\n      },\n      \"role\": null,\n      \"stream\": \"default\",\n      \"stream_source\": \"default\",\n      \"stream_selector\": null,\n      \"stream_control\": null,\n      \"priority\": 0,\n      \"priority_source\": \"launch\",\n      \"priority_control\": null,\n      \"stall_after_seconds\": 300,\n      \"fix_kind\": null,\n      \"fix_of\": null,\n      \"notes_of\": null,\n      \"claims_origin\": null,\n      \"follows_takes\": false,\n      \"token\": \"b7c1e2\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n      \"lease\": {\n        \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n        \"number\": 1\n      },\n      \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n      \"planned_work\": {\n        \"type\": \"unit\",\n        \"id\": \"554bbe2532433dc4b4c79ab0d4fa6780\"\n      },\n      \"intent\": {\n        \"name\": \"steady-stores\",\n        \"digest\": \"3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c\"\n      },\n      \"name\": \"keeps-a-store\",\n      \"kind\": \"change\",\n      \"repository\": null,\n      \"branch\": \"change/keeps-a-store\",\n      \"base\": \"bolt/stores\",\n      \"base_revision\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n      \"base_source\": \"origin\",\n      \"declared_by\": \"repository\",\n      \"kind_source\": {\n        \"identity\": \"acme/change@5\",\n        \"source\": \"repository\",\n        \"revision\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n        \"hash\": \"4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d\"\n      },\n      \"kind_file\": \"1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a\",\n      \"template_file\": \"6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e\",\n      \"settings_file\": \"2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b\",\n      \"params_file\": \"7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f\",\n      \"variables\": [],\n      \"stages\": [\"propose\", \"apply\", \"verify\"],\n      \"lands\": true,\n      \"promotion_policy\": \"manual\",\n      \"binding\": {\n        \"place\": \"worktree\",\n        \"change\": \"openspec\",\n        \"merge_queue\": \"sluice\",\n        \"claims\": null\n      },\n      \"brief\": null,\n      \"mark\": \"acme/12\",\n      \"recipients\": [],\n      \"recipients_source\": {\n        \"from\": \"standing\",\n        \"agent\": \"planner\",\n        \"source\": \"host\"\n      },\n      \"role\": null,\n      \"stream\": \"work\",\n      \"stream_source\": \"host_kind\",\n      \"stream_selector\": {\n        \"repository\": null,\n        \"kind\": \"change\"\n      },\n      \"stream_control\": null,\n      \"priority\": 5,\n      \"priority_source\": \"offer\",\n      \"priority_control\": null,\n      \"stall_after_seconds\": 300,\n      \"fix_kind\": null,\n      \"fix_of\": null,\n      \"notes_of\": null,\n      \"claims_origin\": null,\n      \"follows_takes\": false,\n      \"token\": \"b7c1e2\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "PlacePriorityChanged",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place's priority changed.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"priority\", \"source\", \"control\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"priority\": {\n      \"$ref\": \"shared.schema.json#/$defs/priority\",\n      \"description\": \"The place's priority from now on.\"\n    },\n    \"source\": {\n      \"$ref\": \"shared.schema.json#/$defs/priority_source\",\n      \"description\": \"What gave it.\"\n    },\n    \"control\": {\n      \"$ref\": \"shared.schema.json#/$defs/control_id_or_none\",\n      \"description\": \"The live control that gave it, or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"priority\": 5,\n      \"source\": \"caller\",\n      \"control\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"priority\": -5,\n      \"source\": \"control\",\n      \"control\": \"ctl-3fa85f64\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "PlaceRemoved",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place's worktree was removed.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"act\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"act\": {\n      \"$ref\": \"shared.schema.json#/$defs/act_id\",\n      \"description\": \"The act that removed it.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"act\": \"019b5401-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "PlaceStreamChanged",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place's next agents run in another stream.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"stream\", \"source\", \"selector\", \"control\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"stream\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The stream, by its name.\"\n    },\n    \"source\": {\n      \"$ref\": \"shared.schema.json#/$defs/stream_source\",\n      \"description\": \"What named the stream.\"\n    },\n    \"selector\": {\n      \"$ref\": \"shared.schema.json#/$defs/selector_or_none\",\n      \"description\": \"The selector of the setting that named it, or null.\"\n    },\n    \"control\": {\n      \"$ref\": \"shared.schema.json#/$defs/control_id_or_none\",\n      \"description\": \"The live control that moved it, or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"stream\": \"work\",\n      \"source\": \"move\",\n      \"selector\": null,\n      \"control\": \"ctl-3fa85f64\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "PlaceTidied",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"Nothing of an ended place is left on the computer.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "PromotionPolicyRaised",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A caller raised a place's promotion policy to `manual`, so its submission also waits for an approval. Nothing sets the policy back to `auto`.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"lease\",\n    \"by\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"by\": {\n      \"$ref\": \"shared.schema.json#/$defs/address_or_none\",\n      \"description\": \"Who raised it, or null where the caller gave no name.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n      \"lease\": {\n        \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n        \"number\": 1\n      },\n      \"by\": \"planner\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"by\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "PromptReceived",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run's agent has its prompt.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"run_id\", \"resume\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"resume\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"Which resume of the run it was: 0 for its first session.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"resume\": 0,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "PromptSent",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run's prompt was sent to its agent.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"lease\",\n    \"run_id\",\n    \"resume\",\n    \"attempt\",\n    \"prompt_file\",\n    \"carried\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"resume\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"Which resume of the run it was: 0 for its first session.\"\n    },\n    \"attempt\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"Which attempt it was, from 1.\"\n    },\n    \"prompt_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file\",\n      \"description\": \"The SHA-256 of the file that holds the prompt.\"\n    },\n    \"carried\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether the agent carries an earlier conversation.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"resume\": 0,\n      \"attempt\": 1,\n      \"prompt_file\": \"5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c\",\n      \"carried\": false,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "QuestionAnswered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place's question was answered, by whoever answered it. `waits` names work that comes first, and the place goes on by itself once all of it is there. At most one of a work's `channel` and `installation` is set, and `soak_time` only beside `installation`: the writer holds it.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"question\", \"words\", \"waits\", \"by\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"question\": {\n      \"$ref\": \"shared.schema.json#/$defs/question_id\",\n      \"description\": \"The question.\"\n    },\n    \"words\": {\n      \"$ref\": \"shared.schema.json#/$defs/text\",\n      \"description\": \"The answer.\"\n    },\n    \"waits\": {\n      \"description\": \"The other work that must come first, one entry for each. The place waits for all of it, with one wait for each. Empty where the answer names no work.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/work\" }\n    },\n    \"by\": {\n      \"$ref\": \"shared.schema.json#/$defs/address_or_none\",\n      \"description\": \"Who answered, or null where the caller gave no name.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"question\": \"019b5404-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"words\": {\n        \"words\": \"Use the second form.\",\n        \"file\": null\n      },\n      \"waits\": [],\n      \"by\": \"ada\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"question\": \"019b5404-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"words\": {\n        \"words\": \"Yes, once these three are there.\",\n        \"file\": null\n      },\n      \"waits\": [\n        {\n          \"place\": null,\n          \"repository\": \"acme/site\",\n          \"name\": \"write-the-rows\",\n          \"channel\": null,\n          \"installation\": null,\n          \"soak_time\": null\n        },\n        {\n          \"place\": null,\n          \"repository\": \"acme/parser\",\n          \"name\": \"the-parser-reads-lists\",\n          \"channel\": \"parser/team\",\n          \"installation\": null,\n          \"soak_time\": null\n        },\n        {\n          \"place\": null,\n          \"repository\": \"acme/api\",\n          \"name\": \"the-api-gives-sign-in-codes\",\n          \"channel\": null,\n          \"installation\": \"api/production\",\n          \"soak_time\": \"1d\"\n        }\n      ],\n      \"by\": \"ada\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "QuestionAsked",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place waits on somebody's answer. A question asked again has a new id and a new key.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"lease\",\n    \"id\",\n    \"question\",\n    \"stage\",\n    \"words\",\n    \"answered_by\",\n    \"addressee\",\n    \"moves\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"id\": {\n      \"$ref\": \"shared.schema.json#/$defs/question_id\",\n      \"description\": \"The question's id.\"\n    },\n    \"question\": {\n      \"$ref\": \"shared.schema.json#/$defs/question_key\",\n      \"description\": \"The question's key.\"\n    },\n    \"stage\": {\n      \"$ref\": \"shared.schema.json#/$defs/stage_or_none\",\n      \"description\": \"The stage that asks, or null where the whole place does.\"\n    },\n    \"words\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"What is asked, or null where the moves say it all.\"\n    },\n    \"answered_by\": {\n      \"$ref\": \"shared.schema.json#/$defs/answered_by\",\n      \"description\": \"Whether a person or an agent answers it.\"\n    },\n    \"addressee\": {\n      \"$ref\": \"shared.schema.json#/$defs/address_or_none\",\n      \"description\": \"The role or the person that it is for, or null for the place's recipients.\"\n    },\n    \"moves\": {\n      \"description\": \"The moves that it takes.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/move\" }\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"id\": \"019b5404-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"question\": \"code/1/ended-short\",\n      \"stage\": \"code\",\n      \"words\": {\n        \"words\": \"Which of the two forms do you want?\",\n        \"file\": null\n      },\n      \"answered_by\": \"person\",\n      \"addressee\": null,\n      \"moves\": [\"answer\", \"drop\"],\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"id\": \"019b5404-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"question\": \"code/1/lost\",\n      \"stage\": \"code\",\n      \"words\": null,\n      \"answered_by\": \"agent\",\n      \"addressee\": \"review\",\n      \"moves\": [\"retry\", \"drop\"],\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ReadinessStepFinished",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A step of a place's setup finished. What its command printed stays on the computer.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"act\", \"step\", \"passed\", \"output_file\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"act\": {\n      \"$ref\": \"shared.schema.json#/$defs/act_id\",\n      \"description\": \"The act that ran the setup.\"\n    },\n    \"step\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The step's name.\"\n    },\n    \"passed\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether the step passed.\"\n    },\n    \"output_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file_or_none\",\n      \"description\": \"The SHA-256 of the file that holds what the step printed, or null where it printed nothing.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"act\": \"019b5401-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"step\": \"toolchain\",\n      \"passed\": true,\n      \"output_file\": \"5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "RetryRequested",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A caller asked to start a stage or the submission again. `waits` names work that comes first, and the place goes on by itself once all of it is there. At most one of a work's `channel` and `installation` is set, and `soak_time` only beside `installation`: the writer holds it.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"lease\",\n    \"target\",\n    \"stage\",\n    \"words\",\n    \"waits\",\n    \"forced\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"target\": {\n      \"$ref\": \"shared.schema.json#/$defs/retry_target\",\n      \"description\": \"What starts again.\"\n    },\n    \"stage\": {\n      \"$ref\": \"shared.schema.json#/$defs/stage_or_none\",\n      \"description\": \"The stage named, or null where the target names none.\"\n    },\n    \"words\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"What the caller tells the next run, or null.\"\n    },\n    \"waits\": {\n      \"description\": \"The other work that must come first, one entry for each. The place waits for all of it, with one wait for each. Empty where the answer names no work.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/work\" }\n    },\n    \"forced\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether the caller forced it, though the agent was at work.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"target\": \"stage\",\n      \"stage\": \"code\",\n      \"words\": {\n        \"words\": \"Go on once the client's new names are merged.\",\n        \"file\": null\n      },\n      \"waits\": [\n        {\n          \"place\": null,\n          \"repository\": \"acme/api\",\n          \"name\": \"the-client-takes-the-new-names\",\n          \"channel\": null,\n          \"installation\": null,\n          \"soak_time\": null\n        }\n      ],\n      \"forced\": false,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"target\": \"current\",\n      \"stage\": null,\n      \"words\": null,\n      \"waits\": [],\n      \"forced\": true,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "RoleWakeFailed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A role could not be started for a delivery, which still waits for it.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"x-skippable\": true,\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"role\", \"words\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"role\": {\n      \"$ref\": \"shared.schema.json#/$defs/address\",\n      \"description\": \"The role's address.\"\n    },\n    \"words\": {\n      \"$ref\": \"shared.schema.json#/$defs/text\",\n      \"description\": \"The words that say why.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"role\": \"review\",\n      \"words\": {\n        \"words\": \"The role's stream has no room.\",\n        \"file\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "RoleWoken",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A role was started for a delivery.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"x-skippable\": true,\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"role\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"role\": {\n      \"$ref\": \"shared.schema.json#/$defs/address\",\n      \"description\": \"The role's address.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"role\": \"review\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "RoomWaitBegan",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A stage began to wait for room: of the host, of its stream or of its account. Which of them lacks room can change while it waits, so flume works it out at each read.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"lease\",\n    \"stage\",\n    \"words\",\n    \"carry\",\n    \"counted\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"stage\": {\n      \"$ref\": \"shared.schema.json#/$defs/stage\",\n      \"description\": \"The stage.\"\n    },\n    \"words\": {\n      \"$ref\": \"shared.schema.json#/$defs/text\",\n      \"description\": \"What the stage starts with once it has room.\"\n    },\n    \"carry\": {\n      \"$ref\": \"shared.schema.json#/$defs/carry_or_none\",\n      \"description\": \"The conversation that it carries, or null.\"\n    },\n    \"counted\": {\n      \"$ref\": \"shared.schema.json#/$defs/counted_or_none\",\n      \"description\": \"The start that the stage's deliverable will count from. Or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"stage\": \"code\",\n      \"words\": {\n        \"words\": \"Store each drive's rows.\",\n        \"file\": null\n      },\n      \"carry\": null,\n      \"counted\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"stage\": \"code\",\n      \"words\": {\n        \"words\": \"Yes, use the second form.\",\n        \"file\": null\n      },\n      \"carry\": {\n        \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n        \"resume\": 0,\n        \"cause\": \"hibernated\",\n        \"carried\": true,\n        \"words\": null,\n        \"resumed_by\": \"answer\"\n      },\n      \"counted\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "RoomWaitEnded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A stage no longer waits for room.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"stage\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"stage\": {\n      \"$ref\": \"shared.schema.json#/$defs/stage\",\n      \"description\": \"The stage.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"stage\": \"code\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "SessionAdded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"An entry of a statechart's stage got one more agent.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"lease\",\n    \"stage\",\n    \"entry\",\n    \"session\",\n    \"declaration_file\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"stage\": {\n      \"$ref\": \"shared.schema.json#/$defs/stage\",\n      \"description\": \"The stage.\"\n    },\n    \"entry\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"Which entry of the stage it is.\"\n    },\n    \"session\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"The agent's number in the entry.\"\n    },\n    \"declaration_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file\",\n      \"description\": \"The SHA-256 of the file that declares the agent's part.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"stage\": \"code\",\n      \"entry\": 1,\n      \"session\": 2,\n      \"declaration_file\": \"5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "SessionClosed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run's session was closed.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"lease\",\n    \"run_id\",\n    \"by\",\n    \"hibernated_by\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"by\": {\n      \"$ref\": \"shared.schema.json#/$defs/closed_by\",\n      \"description\": \"Why it was closed.\"\n    },\n    \"hibernated_by\": {\n      \"$ref\": \"shared.schema.json#/$defs/hibernated_by_or_none\",\n      \"description\": \"Why it hibernated, where `by` is `hibernated`. Or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"by\": \"time\",\n      \"hibernated_by\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "SessionIdled",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"An open conversation went idle.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"lease\",\n    \"run_id\",\n    \"quiet_since_at\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"quiet_since_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When the conversation went quiet.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"quiet_since_at\": \"2026-12-25T09:20:00Z\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "SessionKeptOpen",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run ended, and its agent is kept open for an answer.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"run_id\", \"until_at\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"until_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"Until when it is kept open.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"until_at\": \"2026-12-25T10:30:00Z\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StageEnded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run ended, with everything that its end gave.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"lease\",\n    \"run_id\",\n    \"stage\",\n    \"end\",\n    \"outcome\",\n    \"head\",\n    \"report_file\",\n    \"words\",\n    \"needs\",\n    \"addressee\",\n    \"last_words_file\",\n    \"commits\",\n    \"made_file\",\n    \"group\",\n    \"exit_code\",\n    \"output_file\",\n    \"settings_missing\",\n    \"answers\",\n    \"no_round_on\",\n    \"repeats\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"stage\": {\n      \"$ref\": \"shared.schema.json#/$defs/stage\",\n      \"description\": \"The stage.\"\n    },\n    \"end\": {\n      \"$ref\": \"shared.schema.json#/$defs/count\",\n      \"description\": \"Which end of the run it is, from 1.\"\n    },\n    \"outcome\": {\n      \"$ref\": \"shared.schema.json#/$defs/outcome\",\n      \"description\": \"How it ended.\"\n    },\n    \"head\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision_or_none\",\n      \"description\": \"The branch's head at the end, or null for a place with no branch.\"\n    },\n    \"report_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file_or_none\",\n      \"description\": \"The SHA-256 of the run's report, or null for none.\"\n    },\n    \"words\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"The words that it ended with, or null.\"\n    },\n    \"needs\": {\n      \"$ref\": \"shared.schema.json#/$defs/needs_or_none\",\n      \"description\": \"Why its agent stopped short, or null where it did not.\"\n    },\n    \"addressee\": {\n      \"$ref\": \"shared.schema.json#/$defs/address_or_none\",\n      \"description\": \"The role that a stop-short is for, or null for the place's recipients.\"\n    },\n    \"last_words_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file_or_none\",\n      \"description\": \"The SHA-256 of the agent's last words, or null.\"\n    },\n    \"commits\": {\n      \"description\": \"The commits that the run made on the branch, where it did not deliver.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/revision\"\n      }\n    },\n    \"made_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file_or_none\",\n      \"description\": \"The SHA-256 of the file that lists what the run recorded as made, or null.\"\n    },\n    \"group\": {\n      \"$ref\": \"shared.schema.json#/$defs/group_or_none\",\n      \"description\": \"The task group that it was given, or null.\"\n    },\n    \"exit_code\": {\n      \"$ref\": \"shared.schema.json#/$defs/int_or_none\",\n      \"description\": \"Its command's exit code, or null for an agent or a command that a signal ended.\"\n    },\n    \"output_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file_or_none\",\n      \"description\": \"The SHA-256 of its command's output, or null for an agent.\"\n    },\n    \"settings_missing\": {\n      \"$ref\": \"shared.schema.json#/$defs/settings_difference_or_none\",\n      \"description\": \"How its agent began otherwise than asked, or null.\"\n    },\n    \"answers\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"How many answers its agent took in its session.\"\n    },\n    \"no_round_on\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The claims' origin that held no round of a stage that proposes, or null.\"\n    },\n    \"repeats\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether the stage runs again, since its work isn't whole yet.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"stage\": \"code\",\n      \"end\": 1,\n      \"outcome\": \"delivered\",\n      \"head\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"report_file\": \"5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c\",\n      \"words\": null,\n      \"needs\": null,\n      \"addressee\": null,\n      \"last_words_file\": null,\n      \"commits\": [],\n      \"made_file\": null,\n      \"group\": null,\n      \"exit_code\": null,\n      \"output_file\": null,\n      \"settings_missing\": null,\n      \"answers\": 0,\n      \"no_round_on\": null,\n      \"repeats\": false,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"stage\": \"code\",\n      \"end\": 1,\n      \"outcome\": \"ended-short\",\n      \"head\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"report_file\": null,\n      \"words\": {\n        \"words\": \"Which of the two forms do you want?\",\n        \"file\": null\n      },\n      \"needs\": \"needs_answer\",\n      \"addressee\": null,\n      \"last_words_file\": null,\n      \"commits\": [\n        \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\"\n      ],\n      \"made_file\": null,\n      \"group\": null,\n      \"exit_code\": null,\n      \"output_file\": null,\n      \"settings_missing\": null,\n      \"answers\": 0,\n      \"no_round_on\": null,\n      \"repeats\": false,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"stage\": \"code\",\n      \"end\": 1,\n      \"outcome\": \"failed\",\n      \"head\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"report_file\": null,\n      \"words\": null,\n      \"needs\": null,\n      \"addressee\": null,\n      \"last_words_file\": null,\n      \"commits\": [],\n      \"made_file\": null,\n      \"group\": null,\n      \"exit_code\": 1,\n      \"output_file\": \"5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c\",\n      \"settings_missing\": null,\n      \"answers\": 0,\n      \"no_round_on\": null,\n      \"repeats\": false,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StageEntered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place entered a stage, for the first time or again.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"stage\", \"entry\", \"made_count\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"stage\": {\n      \"$ref\": \"shared.schema.json#/$defs/stage\",\n      \"description\": \"The stage.\"\n    },\n    \"entry\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"Which entry of the stage it is, from 1.\"\n    },\n    \"made_count\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"How many things the place's stages had recorded as made by then.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"stage\": \"code\",\n      \"entry\": 2,\n      \"made_count\": 3,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StageHibernated",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A conversation hibernated: its agent ended, and the conversation is kept.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"run_id\", \"why\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"why\": {\n      \"$ref\": \"shared.schema.json#/$defs/hibernated_by\",\n      \"description\": \"Why it hibernated.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"why\": \"idle\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StageLimitPassed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run went past its stage's time. Nothing is ended for it.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"x-skippable\": true,\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"run_id\", \"limit_seconds\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"limit_seconds\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"The stage's time, in seconds.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"limit_seconds\": 3600,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StageRecovered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run that was stuck works again.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"run_id\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StageRefused",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A stage could not start, because a part of it or a setting is missing.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"stage\", \"part\", \"setting\", \"words\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"stage\": {\n      \"$ref\": \"shared.schema.json#/$defs/stage\",\n      \"description\": \"The stage.\"\n    },\n    \"part\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The part that could not be filled, or null.\"\n    },\n    \"setting\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The setting that is missing, or null.\"\n    },\n    \"words\": {\n      \"$ref\": \"shared.schema.json#/$defs/text\",\n      \"description\": \"The words that say why.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"stage\": \"code\",\n      \"part\": null,\n      \"setting\": \"CACHE_DIR\",\n      \"words\": {\n        \"words\": \"The host's environment does not set CACHE_DIR.\",\n        \"file\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StageResumed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A conversation that hibernated goes on.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"lease\",\n    \"run_id\",\n    \"resume\",\n    \"by\",\n    \"start_file\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"resume\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"Which resume of the run it is, from 1.\"\n    },\n    \"by\": {\n      \"$ref\": \"shared.schema.json#/$defs/resumed_by\",\n      \"description\": \"What resumed it.\"\n    },\n    \"start_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file\",\n      \"description\": \"The SHA-256 of the file that holds the resumed start's settings and its record.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"resume\": 1,\n      \"by\": \"answer\",\n      \"start_file\": \"abababababababababababababababababababababababababababababababab\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StageStarted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run of a stage started, with everything that its start settled. It is written before the agent is opened.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"lease\",\n    \"run_id\",\n    \"stage\",\n    \"run\",\n    \"command\",\n    \"program\",\n    \"settings_from\",\n    \"start_file\",\n    \"pool\",\n    \"account\",\n    \"account_source\",\n    \"start_head\",\n    \"made_count\",\n    \"counted\",\n    \"boom_entry\",\n    \"words\",\n    \"group\",\n    \"may_name\",\n    \"conversation\",\n    \"session_name\",\n    \"session_source\",\n    \"label\",\n    \"label_source\",\n    \"stream\",\n    \"own_settings\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run's id.\"\n    },\n    \"stage\": {\n      \"$ref\": \"shared.schema.json#/$defs/stage\",\n      \"description\": \"The stage.\"\n    },\n    \"run\": {\n      \"$ref\": \"shared.schema.json#/$defs/count\",\n      \"description\": \"The run's number in its stage, from 1.\"\n    },\n    \"command\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether it runs a command and no agent.\"\n    },\n    \"program\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The program that it runs.\"\n    },\n    \"settings_from\": {\n      \"description\": \"Which layer gave each setting. No value is here.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/setting_source\" }\n    },\n    \"start_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file\",\n      \"description\": \"The SHA-256 of the file that holds the start's settings and its record.\"\n    },\n    \"pool\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The pool of its account, or null where it runs under none.\"\n    },\n    \"account\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The account's name, or null where it runs under none.\"\n    },\n    \"account_source\": {\n      \"$ref\": \"shared.schema.json#/$defs/account_source_or_none\",\n      \"description\": \"How the account was chosen, or null where it runs under none.\"\n    },\n    \"start_head\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision\",\n      \"description\": \"The branch's head at the start.\"\n    },\n    \"made_count\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"How many things the place's stages had recorded as made by then.\"\n    },\n    \"counted\": {\n      \"$ref\": \"shared.schema.json#/$defs/counted_or_none\",\n      \"description\": \"The earlier start that its deliverable counts from, or null where it counts from itself.\"\n    },\n    \"boom_entry\": {\n      \"$ref\": \"shared.schema.json#/$defs/int_or_none\",\n      \"description\": \"The entry of Boom's log at the start, or null for a stage that proposes nothing.\"\n    },\n    \"words\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"What a retry or a submission that was sent back tells it, or null.\"\n    },\n    \"group\": {\n      \"$ref\": \"shared.schema.json#/$defs/group_or_none\",\n      \"description\": \"The task group that it was given, or null.\"\n    },\n    \"may_name\": {\n      \"description\": \"The roles that a stop-short of it may name.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/address\" }\n    },\n    \"conversation\": {\n      \"$ref\": \"shared.schema.json#/$defs/conversation_or_none\",\n      \"description\": \"The conversation that it goes on from, or null.\"\n    },\n    \"session_name\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The session that its agent opens in, or null.\"\n    },\n    \"session_source\": {\n      \"$ref\": \"shared.schema.json#/$defs/session_source\",\n      \"description\": \"What named the session.\"\n    },\n    \"label\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The label that its agent counts toward, or null.\"\n    },\n    \"label_source\": {\n      \"$ref\": \"shared.schema.json#/$defs/label_source_or_none\",\n      \"description\": \"What gave the label, or null.\"\n    },\n    \"stream\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The stream, by its name.\"\n    },\n    \"own_settings\": {\n      \"$ref\": \"shared.schema.json#/$defs/own_settings\",\n      \"description\": \"Whether the program's own settings were passed.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"stage\": \"code\",\n      \"run\": 1,\n      \"command\": false,\n      \"program\": \"claude\",\n      \"settings_from\": [\n        {\n          \"setting\": \"model\",\n          \"source\": \"host-kind\"\n        }\n      ],\n      \"start_file\": \"5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c\",\n      \"pool\": \"work\",\n      \"account\": \"seat-1\",\n      \"account_source\": \"affinity\",\n      \"start_head\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n      \"made_count\": 0,\n      \"counted\": null,\n      \"boom_entry\": null,\n      \"words\": null,\n      \"group\": null,\n      \"may_name\": [\"review\"],\n      \"conversation\": null,\n      \"session_name\": \"work\",\n      \"session_source\": \"stream_name\",\n      \"label\": null,\n      \"label_source\": null,\n      \"stream\": \"work\",\n      \"own_settings\": \"passed\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"stage\": \"code\",\n      \"run\": 2,\n      \"command\": true,\n      \"program\": \"sh\",\n      \"settings_from\": [],\n      \"start_file\": \"5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c\",\n      \"pool\": null,\n      \"account\": null,\n      \"account_source\": null,\n      \"start_head\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"made_count\": 0,\n      \"counted\": null,\n      \"boom_entry\": null,\n      \"words\": null,\n      \"group\": null,\n      \"may_name\": [],\n      \"conversation\": null,\n      \"session_name\": null,\n      \"session_source\": \"own\",\n      \"label\": null,\n      \"label_source\": null,\n      \"stream\": \"work\",\n      \"own_settings\": \"none\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StageStopped",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run was stopped, as a caller asked.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"run_id\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StageStuck",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run's agent is quiet with nothing delivered.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"run_id\", \"quiet_since_at\", \"words\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"quiet_since_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"Since when it is quiet.\"\n    },\n    \"words\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"What flume read of it, or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"quiet_since_at\": \"2026-12-25T09:20:00Z\",\n      \"words\": {\n        \"words\": \"The agent is quiet and delivered nothing.\",\n        \"file\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StartSettingsDiffered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A run's agent began otherwise than its start asked.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"run_id\", \"difference\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"difference\": {\n      \"$ref\": \"shared.schema.json#/$defs/settings_difference\",\n      \"description\": \"What differed, by name alone.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"difference\": {\n        \"missing\": [\"CACHE_DIR\"],\n        \"different\": [],\n        \"program\": false,\n        \"session\": false,\n        \"process\": false,\n        \"mode\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StopRequested",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A caller asked to stop a run, or the place's current one.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"run_id\", \"by\", \"forced\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id_or_none\",\n      \"description\": \"The run to stop, or null for a place with no run at work.\"\n    },\n    \"by\": {\n      \"$ref\": \"shared.schema.json#/$defs/address_or_none\",\n      \"description\": \"Who stopped it, or null where the caller gave no name.\"\n    },\n    \"forced\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether the caller forced it, though the agent was at work.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"by\": \"ada\",\n      \"forced\": false,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"run_id\": null,\n      \"by\": null,\n      \"forced\": false,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "SubmissionBlocked",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place's finished work cannot go to the merge queue yet.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"words\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"words\": {\n      \"$ref\": \"shared.schema.json#/$defs/text\",\n      \"description\": \"The words that say why.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"words\": {\n        \"words\": \"The branch has a commit that no task names.\",\n        \"file\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "SubmissionEnded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The merge queue gave a submission's outcome.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"lease\",\n    \"submission\",\n    \"outcome\",\n    \"onto\",\n    \"commit\",\n    \"words\",\n    \"files_file\",\n    \"entries\",\n    \"place_removed\",\n    \"branch_removed\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"submission\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"The submission's number in its place, from 1.\"\n    },\n    \"outcome\": {\n      \"$ref\": \"shared.schema.json#/$defs/verdict\",\n      \"description\": \"What came of it.\"\n    },\n    \"onto\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision_or_none\",\n      \"description\": \"The revision of the base that it was judged onto, or null where the merge queue named none.\"\n    },\n    \"commit\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision_or_none\",\n      \"description\": \"The commit that landed, or null where nothing landed.\"\n    },\n    \"words\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"The merge queue's words, or null.\"\n    },\n    \"files_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file_or_none\",\n      \"description\": \"The SHA-256 of the file that lists the paths in conflict, or null where there are none.\"\n    },\n    \"entries\": {\n      \"description\": \"The merge queue's entries that it names.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/entry\" }\n    },\n    \"place_removed\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether the merge queue removed the place's worktree.\"\n    },\n    \"branch_removed\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether the merge queue removed the place's branch.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"submission\": 1,\n      \"outcome\": \"landed\",\n      \"onto\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n      \"commit\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"words\": null,\n      \"files_file\": null,\n      \"entries\": [],\n      \"place_removed\": true,\n      \"branch_removed\": true,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"submission\": 1,\n      \"outcome\": \"conflict\",\n      \"onto\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n      \"commit\": null,\n      \"words\": null,\n      \"files_file\": \"8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a\",\n      \"entries\": [\n        {\n          \"id\": \"0193f0a2\",\n          \"branch\": \"fix/store-drives\"\n        }\n      ],\n      \"place_removed\": false,\n      \"branch_removed\": false,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "SubmissionQueued",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place's work is in the merge queue.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"lease\",\n    \"act\",\n    \"submission\",\n    \"entry\",\n    \"request\",\n    \"previous_entry\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"act\": {\n      \"$ref\": \"shared.schema.json#/$defs/act_id\",\n      \"description\": \"The act that submitted it.\"\n    },\n    \"submission\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"The submission's number in its place, from 1.\"\n    },\n    \"entry\": {\n      \"$ref\": \"shared.schema.json#/$defs/entry_id_or_none\",\n      \"description\": \"The merge queue's entry, or null where it gave none yet.\"\n    },\n    \"request\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The id of the request to the merge queue, or null where it gave none.\"\n    },\n    \"previous_entry\": {\n      \"$ref\": \"shared.schema.json#/$defs/entry_id_or_none\",\n      \"description\": \"The entry that this one follows, or null for the first.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"act\": \"019b5401-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"submission\": 1,\n      \"entry\": \"0193f0a2\",\n      \"request\": null,\n      \"previous_entry\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "SubmissionRequested",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place's work is ready for the merge queue.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "TakeEnded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The merge queue gave a take's outcome.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"lease\",\n    \"take\",\n    \"outcome\",\n    \"onto\",\n    \"commit\",\n    \"words\",\n    \"files_file\",\n    \"entries\",\n    \"branch_head\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"take\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"The take's number in its place, from 1.\"\n    },\n    \"outcome\": {\n      \"$ref\": \"shared.schema.json#/$defs/verdict\",\n      \"description\": \"What came of it.\"\n    },\n    \"onto\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision_or_none\",\n      \"description\": \"The revision of the base that it was judged onto, or null where the merge queue named none.\"\n    },\n    \"commit\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision_or_none\",\n      \"description\": \"The commit that landed, or null where nothing landed.\"\n    },\n    \"words\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"The merge queue's words, or null.\"\n    },\n    \"files_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file_or_none\",\n      \"description\": \"The SHA-256 of the file that lists the paths in conflict, or null where there are none.\"\n    },\n    \"entries\": {\n      \"description\": \"The merge queue's entries that it names.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/entry\"\n      }\n    },\n    \"branch_head\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision_or_none\",\n      \"description\": \"The head of the place's branch when the take ended. Or null where it could not be read.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"take\": 1,\n      \"outcome\": \"landed\",\n      \"onto\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n      \"commit\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"words\": null,\n      \"files_file\": null,\n      \"entries\": [],\n      \"branch_head\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "TakeQueued",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place's take of its base is in the merge queue.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"lease\",\n    \"act\",\n    \"take\",\n    \"entry\",\n    \"request\",\n    \"previous_entry\",\n    \"revision\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"act\": {\n      \"$ref\": \"shared.schema.json#/$defs/act_id\",\n      \"description\": \"The act that asked for it.\"\n    },\n    \"take\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"The take's number in its place, from 1.\"\n    },\n    \"entry\": {\n      \"$ref\": \"shared.schema.json#/$defs/entry_id_or_none\",\n      \"description\": \"The merge queue's entry, or null where it gave none yet.\"\n    },\n    \"request\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The id of the request to the merge queue, or null where it gave none.\"\n    },\n    \"previous_entry\": {\n      \"$ref\": \"shared.schema.json#/$defs/entry_id_or_none\",\n      \"description\": \"The entry that this one follows, or null for the first.\"\n    },\n    \"revision\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision_or_none\",\n      \"description\": \"The base's commit that it takes, or null where the merge queue picks it.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"act\": \"019b5401-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"take\": 1,\n      \"entry\": \"0193f0a2\",\n      \"request\": null,\n      \"previous_entry\": null,\n      \"revision\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "TakeRequested",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place is to take its base's newer commits in.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"take\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"take\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"The take's number in its place, from 1.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"take\": 1,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "TransitionApplied",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place's statechart moved.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"lease\",\n    \"transition\",\n    \"regions\",\n    \"counters\",\n    \"set_aside\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"transition\": {\n      \"$ref\": \"shared.schema.json#/$defs/transition_id\",\n      \"description\": \"The transition.\"\n    },\n    \"regions\": {\n      \"description\": \"Each region's state after it.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/region_state\" }\n    },\n    \"counters\": {\n      \"description\": \"Each counter after it.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/counter\" }\n    },\n    \"set_aside\": {\n      \"description\": \"Each state that a region can return to.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/set_aside\" }\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"transition\": \"t-0004\",\n      \"regions\": [\n        {\n          \"region\": \"main\",\n          \"state\": \"code\",\n          \"entered_at\": \"2026-12-25T09:30:00Z\"\n        }\n      ],\n      \"counters\": [\n        {\n          \"name\": \"rounds\",\n          \"value\": 1\n        }\n      ],\n      \"set_aside\": [],\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "WaitBegan",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place began to wait, on one person, one role, one other work or one other thing. A place that waits on three works has three waits. The writer sets `work` where `on` is `work`, and no other time, and gives `blocked_branch` as null where `on` is not `merge_queue`: the schema cannot say so.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"lease\",\n    \"wait\",\n    \"on\",\n    \"work\",\n    \"question\",\n    \"stage\",\n    \"run_id\",\n    \"move\",\n    \"since_at\",\n    \"words\",\n    \"tasks\",\n    \"entries\",\n    \"contest\",\n    \"blocked_branch\",\n    \"round_from\",\n    \"origin\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"wait\": {\n      \"$ref\": \"shared.schema.json#/$defs/wait_id\",\n      \"description\": \"The wait, by its id.\"\n    },\n    \"on\": {\n      \"$ref\": \"shared.schema.json#/$defs/wait_on\",\n      \"description\": \"What it waits on.\"\n    },\n    \"work\": {\n      \"$ref\": \"shared.schema.json#/$defs/work_or_none\",\n      \"description\": \"The other work that it waits for, or null where it waits on something else.\"\n    },\n    \"question\": {\n      \"$ref\": \"shared.schema.json#/$defs/question_id_or_none\",\n      \"description\": \"The question that a wait on a person or an agent asks, or the one whose answer named the work; else null.\"\n    },\n    \"stage\": {\n      \"$ref\": \"shared.schema.json#/$defs/stage_or_none\",\n      \"description\": \"The stage that waits, or null where the whole place does.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id_or_none\",\n      \"description\": \"The run that waits, or null.\"\n    },\n    \"move\": {\n      \"$ref\": \"shared.schema.json#/$defs/move_or_none\",\n      \"description\": \"The move that it waits for, or null where no move is asked.\"\n    },\n    \"since_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"Since when it waits.\"\n    },\n    \"words\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"Why it waits, or null.\"\n    },\n    \"tasks\": {\n      \"description\": \"The agent's own work that it waits for.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/own_task\" }\n    },\n    \"entries\": {\n      \"description\": \"The merge queue's entries that it names.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/entry\" }\n    },\n    \"contest\": {\n      \"$ref\": \"shared.schema.json#/$defs/contest_or_none\",\n      \"description\": \"What it contests in the merge queue, or null.\"\n    },\n    \"blocked_branch\": {\n      \"$ref\": \"shared.schema.json#/$defs/blocked_branch_or_none\",\n      \"description\": \"The branch that the merge queue keeps back, the check, and the path in the repository that the check read, or null.\"\n    },\n    \"round_from\": {\n      \"$ref\": \"shared.schema.json#/$defs/int_or_none\",\n      \"description\": \"The entry of Boom's log that the round began at, or null for a wait on no round.\"\n    },\n    \"origin\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The claims' origin whose round it waits for, or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"wait\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"on\": \"person\",\n      \"work\": null,\n      \"question\": \"019b5404-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"stage\": \"code\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"move\": \"answer\",\n      \"since_at\": \"2026-12-25T09:30:00Z\",\n      \"words\": {\n        \"words\": \"Which of the two forms do you want?\",\n        \"file\": null\n      },\n      \"tasks\": [],\n      \"entries\": [],\n      \"contest\": null,\n      \"blocked_branch\": null,\n      \"round_from\": null,\n      \"origin\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"wait\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"on\": \"agent\",\n      \"work\": null,\n      \"question\": \"019b5404-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"stage\": \"code\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"move\": \"answer\",\n      \"since_at\": \"2026-12-25T09:30:00Z\",\n      \"words\": {\n        \"words\": \"Does the parser take an empty list?\",\n        \"file\": null\n      },\n      \"tasks\": [],\n      \"entries\": [],\n      \"contest\": null,\n      \"blocked_branch\": null,\n      \"round_from\": null,\n      \"origin\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"wait\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"on\": \"work\",\n      \"work\": {\n        \"place\": null,\n        \"repository\": \"acme/api\",\n        \"name\": \"the-api-gives-sign-in-codes\",\n        \"channel\": null,\n        \"installation\": \"api/production\",\n        \"soak_time\": \"1d\"\n      },\n      \"question\": \"019b5404-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"stage\": \"code\",\n      \"run_id\": null,\n      \"move\": null,\n      \"since_at\": \"2026-12-25T09:30:00Z\",\n      \"words\": null,\n      \"tasks\": [],\n      \"entries\": [],\n      \"contest\": null,\n      \"blocked_branch\": null,\n      \"round_from\": null,\n      \"origin\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n      \"lease\": {\n        \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n        \"number\": 1\n      },\n      \"wait\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"on\": \"work\",\n      \"work\": {\n        \"place\": \"7d1c5a0be2f94c6f8f0f3a5e9b2d4c61\",\n        \"repository\": \"acme/site\",\n        \"name\": \"write-the-rows\",\n        \"channel\": null,\n        \"installation\": null,\n        \"soak_time\": null\n      },\n      \"question\": null,\n      \"stage\": null,\n      \"run_id\": null,\n      \"move\": null,\n      \"since_at\": \"2026-12-25T09:30:00Z\",\n      \"words\": null,\n      \"tasks\": [],\n      \"entries\": [],\n      \"contest\": null,\n      \"blocked_branch\": null,\n      \"round_from\": null,\n      \"origin\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"wait\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"on\": \"merge_queue\",\n      \"work\": null,\n      \"question\": null,\n      \"stage\": null,\n      \"run_id\": null,\n      \"move\": null,\n      \"since_at\": \"2026-12-25T09:30:00Z\",\n      \"words\": null,\n      \"tasks\": [],\n      \"entries\": [\n        {\n          \"id\": \"0193f0a2\",\n          \"branch\": \"fix/store-drives\"\n        }\n      ],\n      \"contest\": {\n        \"cause\": {\n          \"kind\": \"submission_conflicted\",\n          \"head\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n          \"onto\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n          \"entry\": \"0193f0a2\"\n        },\n        \"queue\": \"main\",\n        \"onto\": \"9b1d2c3e4f5061728394a5b6c7d8e9f001122334\",\n        \"files_file\": \"8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a\"\n      },\n      \"blocked_branch\": null,\n      \"round_from\": null,\n      \"origin\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"wait\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"on\": \"merge_queue\",\n      \"work\": null,\n      \"question\": null,\n      \"stage\": null,\n      \"run_id\": null,\n      \"move\": null,\n      \"since_at\": \"2026-12-25T09:30:00Z\",\n      \"words\": null,\n      \"tasks\": [],\n      \"entries\": [],\n      \"contest\": null,\n      \"blocked_branch\": {\n        \"branch\": \"fix/store-drives\",\n        \"check\": \"check-docs\",\n        \"path\": {\n          \"words\": \"docs/drives.md\",\n          \"file\": null\n        }\n      },\n      \"round_from\": null,\n      \"origin\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"wait\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"on\": \"round\",\n      \"work\": null,\n      \"question\": null,\n      \"stage\": \"propose\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"move\": null,\n      \"since_at\": \"2026-12-25T09:30:00Z\",\n      \"words\": null,\n      \"tasks\": [],\n      \"entries\": [],\n      \"contest\": null,\n      \"blocked_branch\": null,\n      \"round_from\": 8120,\n      \"origin\": \"api\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"wait\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"on\": \"stop\",\n      \"work\": null,\n      \"question\": null,\n      \"stage\": \"code\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"move\": null,\n      \"since_at\": \"2026-12-25T09:30:00Z\",\n      \"words\": null,\n      \"tasks\": [],\n      \"entries\": [],\n      \"contest\": null,\n      \"blocked_branch\": null,\n      \"round_from\": null,\n      \"origin\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "WaitChanged",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"What is known of an open wait changed.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"wait\", \"words\", \"waiting\", \"entries\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"wait\": {\n      \"$ref\": \"shared.schema.json#/$defs/wait_id\",\n      \"description\": \"The wait, by its id.\"\n    },\n    \"words\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"Why it still waits, or why it could not be read, or null.\"\n    },\n    \"waiting\": {\n      \"$ref\": \"shared.schema.json#/$defs/int_or_none\",\n      \"description\": \"How many of the round's claims still wait for an answer, or null for a wait on no round.\"\n    },\n    \"entries\": {\n      \"description\": \"The merge queue's entries that it names.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/entry\" }\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"wait\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"words\": null,\n      \"waiting\": 2,\n      \"entries\": [],\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"wait\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"words\": {\n        \"words\": \"The installation's versions could not be read.\",\n        \"file\": null\n      },\n      \"waiting\": null,\n      \"entries\": [],\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "WaitEnded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A wait ended. A wait on other work says by what.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"wait\", \"work_end\", \"taken\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"wait\": {\n      \"$ref\": \"shared.schema.json#/$defs/wait_id\",\n      \"description\": \"The wait, by its id.\"\n    },\n    \"work_end\": {\n      \"$ref\": \"shared.schema.json#/$defs/work_end_or_none\",\n      \"description\": \"What became of the work, or null for a wait on something else.\"\n    },\n    \"taken\": {\n      \"$ref\": \"shared.schema.json#/$defs/int_or_none\",\n      \"description\": \"The entry of Boom's log that the round was taken at, or null for a wait on no round.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"wait\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"work_end\": {\n        \"result\": \"merged\",\n        \"commit\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n        \"version\": null\n      },\n      \"taken\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"wait\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"work_end\": {\n        \"result\": \"runs\",\n        \"commit\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n        \"version\": \"2.4.0\"\n      },\n      \"taken\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"wait\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"work_end\": {\n        \"result\": \"dropped\",\n        \"commit\": null,\n        \"version\": null\n      },\n      \"taken\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"wait\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"work_end\": {\n        \"result\": \"sent_back\",\n        \"commit\": null,\n        \"version\": null\n      },\n      \"taken\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"wait\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"work_end\": {\n        \"result\": \"circle\",\n        \"commit\": null,\n        \"version\": null\n      },\n      \"taken\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"wait\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"work_end\": {\n        \"result\": \"replaced\",\n        \"commit\": null,\n        \"version\": null\n      },\n      \"taken\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"wait\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"work_end\": null,\n      \"taken\": 8131,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"wait\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"work_end\": null,\n      \"taken\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "WaitLimitPassed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A wait went past its time and was reported once.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"wait\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"wait\": {\n      \"$ref\": \"shared.schema.json#/$defs/wait_id\",\n      \"description\": \"The wait, by its id.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"wait\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "WaitStalled",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A wait on a person or an agent went past the place's time, and is reported once. It is never written for a wait on other work, on the merge queue, on a round or after a stop: the schema cannot say so, since it names the wait by its id alone.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"lease\",\n    \"wait\",\n    \"question\",\n    \"answerer\",\n    \"answerer_words\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"wait\": {\n      \"$ref\": \"shared.schema.json#/$defs/wait_id\",\n      \"description\": \"The wait, by its id.\"\n    },\n    \"question\": {\n      \"$ref\": \"shared.schema.json#/$defs/question_id_or_none\",\n      \"description\": \"The question that waits, or null.\"\n    },\n    \"answerer\": {\n      \"$ref\": \"shared.schema.json#/$defs/address_or_none\",\n      \"description\": \"Who is to answer, or null where nobody is known.\"\n    },\n    \"answerer_words\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"Why nobody is known, or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"wait\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"question\": \"019b5404-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"answerer\": \"review\",\n      \"answerer_words\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"wait\": \"019b5406-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"question\": null,\n      \"answerer\": null,\n      \"answerer_words\": {\n        \"words\": \"No agent stands behind the stream.\",\n        \"file\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "WorkSaved",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The head of a place's branch stands on the repository's own remote, at `refs/sluice/work/<launch>/<lease number>`. A launch that is granted again goes on from the newest one. The place always has a lease here, since the lease names the ref.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"head\", \"stage\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease\",\n      \"description\": \"The launch and the number of the lease that the place runs under, which name the ref. Never null.\"\n    },\n    \"head\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision\",\n      \"description\": \"The commit that stands on the remote.\"\n    },\n    \"stage\": {\n      \"$ref\": \"shared.schema.json#/$defs/stage\",\n      \"description\": \"The stage that was running when the push began, or the stage that ended for a save at a stage's end.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": {\n        \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n        \"number\": 1\n      },\n      \"head\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"stage\": \"code\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "WorkSentBack",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place's work was sent back for another round.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"lease\", \"stage\", \"source\", \"count\", \"words\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"lease\": {\n      \"$ref\": \"shared.schema.json#/$defs/lease_or_none\",\n      \"description\": \"The launch and the number of the lease that the place runs under, or null for a place that no lease gave.\"\n    },\n    \"stage\": {\n      \"$ref\": \"shared.schema.json#/$defs/stage_or_none\",\n      \"description\": \"The stage that works on it next, or null where the kind has none for it.\"\n    },\n    \"source\": {\n      \"$ref\": \"shared.schema.json#/$defs/sent_back_source\",\n      \"description\": \"What sent it back.\"\n    },\n    \"count\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"How many times that source sent it back so far.\"\n    },\n    \"words\": {\n      \"$ref\": \"shared.schema.json#/$defs/text_or_none\",\n      \"description\": \"What is to be mended, or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"lease\": null,\n      \"stage\": \"code\",\n      \"source\": \"submission\",\n      \"count\": 1,\n      \"words\": {\n        \"words\": \"The check `test` failed.\",\n        \"file\": null\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
    ],
};
