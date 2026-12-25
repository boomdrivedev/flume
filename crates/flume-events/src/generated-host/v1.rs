// Written by `weir schema gen` from version 1 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///What a session reported of its account's usage.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.AccountRead")]
pub struct AccountRead {
    ///The account's name in its pool.
    pub account: Name,
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The pool of accounts.
    pub pool: Name,
    ///The program that reported it.
    pub program: Name,
    ///The session that reported it, or null.
    pub session: NameOrNone,
    ///When the program took the reading. `at` stays the time of the write.
    pub taken_at: Time,
    ///Each usage window.
    pub windows: ::std::vec::Vec<UsageWindow>,
}
///An account has no room until a time.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.AccountSpent")]
pub struct AccountSpent {
    ///The account's name in its pool.
    pub account: Name,
    ///Whether it was already spent when it was tried.
    pub again: Bool,
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The pool of accounts.
    pub pool: Name,
    ///Whether the program gave the time, or flume guessed it.
    pub reset_read: Bool,
    ///When it has room again.
    pub until_at: Time,
    ///The usage window that is full, or null.
    pub window: NameOrNone,
    ///What the program said, or null.
    pub words: WordsOrNone,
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
///An agent that the terminal brought back was left alone in its pane.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.AgentLeft")]
pub struct AgentLeft {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The number of the end of that run which it belongs to. Null where the run had none.
    pub end: CountOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The agent's process, or null where flume read none.
    pub process: ProcessOrNone,
    ///The run.
    pub run_id: RunId,
}
///What the last reading of an agent showed, so a restart goes on counting. Each time is null while the agent was not read so.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.AgentRead")]
pub struct AgentRead {
    ///Since when it asks a person.
    pub asking_since_at: TimeOrNone,
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///When it was read quiet after its end.
    pub ended_quiet_at: TimeOrNone,
    ///How its process ended, or null while it runs.
    pub exited: ExitOrNone,
    ///Since when its processes run on after its end.
    pub outlives_since_at: TimeOrNone,
    ///Since when it waits on work of its own.
    pub own_work_since_at: TimeOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///Since when it is quiet.
    pub quiet_since_at: TimeOrNone,
    ///Which resume of the run it was: 0 for its first session.
    pub resume: Int,
    ///The run.
    pub run_id: RunId,
    ///Since when it did not answer.
    pub unanswered_since_at: TimeOrNone,
    ///Since when a part of it could not be read.
    pub unread_since_at: TimeOrNone,
    ///Since when it waits.
    pub waiting_since_at: TimeOrNone,
}
///The record that an agent keeps of its own session was found.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.AgentRecordFound")]
pub struct AgentRecordFound {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The record's path.
    pub record_path: HostPath,
    ///Which resume of the run it was: 0 for its first session.
    pub resume: Int,
    ///The run.
    pub run_id: RunId,
}
///A start's agent is known on this computer: its secret's file and its terminal.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.AgentRegistered")]
pub struct AgentRegistered {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The SHA-256 of the file that holds the command a person is to run, or null where the terminal ran it.
    pub printed_file: FileOrNone,
    ///Which resume of the run it was: 0 for its first session.
    pub resume: Int,
    ///The run.
    pub run_id: RunId,
    ///The SHA-256 of the file that holds the start's secret, which only the user of this computer can read. The secret itself is never here.
    pub secret_file: File,
    ///The terminal's profile, or null where none is known.
    pub terminal: NameOrNone,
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
///An ended place's branch was kept, since its base lacks some of its work.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.BranchKept")]
pub struct BranchKept {
    ///When it happened.
    pub at: Time,
    ///The branch.
    pub branch: Branch,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The branch's head.
    pub head: Revision,
    ///The place's kind.
    pub kind: Kind,
    ///The place's name.
    pub name: Name,
    ///The path of the repository's clone.
    pub repository_path: HostPath,
}
///A kept branch was taken up or removed.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.BranchReleased")]
pub struct BranchReleased {
    ///When it happened.
    pub at: Time,
    ///The branch.
    pub branch: Branch,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The path of the repository's clone.
    pub repository_path: HostPath,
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
///A checkout of a standing role's place stands on this computer, and where.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.CheckoutRegistered")]
pub struct CheckoutRegistered {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The checkout's number in its place.
    pub checkout: Int,
    ///The checkout's folder.
    pub folder_path: HostPath,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The path of the repository's clone.
    pub repository_path: HostPath,
}
///Status showed a place's clues, so it does not show the same line again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.CluesShown")]
pub struct CluesShown {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The line that was shown.
    pub clues: Words,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
}
///A live control's id, as version 1's `LiveControlAsked` gives it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct ControlId(pub ::std::string::String);
impl ::std::ops::Deref for ControlId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ControlId> for ::std::string::String {
    fn from(value: ControlId) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for ControlId {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///Which processes still run the conversation that a stage's start would carry.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ConversationProcessesRead")]
pub struct ConversationProcessesRead {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The process that was left alone in its pane, or null.
    pub left: ProcessOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The processes that run it.
    pub processes: ::std::vec::Vec<Process>,
    ///The stage.
    pub stage: Stage,
    ///Why they could not be read, or null.
    pub unread_words: WordsOrNone,
}
///A whole number from 1. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct CountOrNone(pub ::std::option::Option<i64>);
impl ::std::ops::Deref for CountOrNone {
    type Target = ::std::option::Option<i64>;
    fn deref(&self) -> &::std::option::Option<i64> {
        &self.0
    }
}
impl ::std::convert::From<CountOrNone> for ::std::option::Option<i64> {
    fn from(value: CountOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<i64>> for CountOrNone {
    fn from(value: ::std::option::Option<i64>) -> Self {
        Self(value)
    }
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
///An entry of the merge queue is not the place's, so it is not read again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.EntryPassedOver")]
pub struct EntryPassedOver {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The entry.
    pub entry: EntryId,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The words that say why.
    pub words: Words,
}
///How the program ended: with an exit code, by a signal, with neither known, gone, with its lease lapsed, never opened, never renewed, or by a restart of the computer.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ExitKind {
    #[serde(rename = "code")]
    Code,
    #[serde(rename = "signal")]
    Signal,
    #[serde(rename = "ended")]
    Ended,
    #[serde(rename = "gone")]
    Gone,
    #[serde(rename = "lapsed")]
    Lapsed,
    #[serde(rename = "never_opened")]
    NeverOpened,
    #[serde(rename = "never_renewed")]
    NeverRenewed,
    #[serde(rename = "rebooted")]
    Rebooted,
}
///How a process ended: its kind, its exit code, the signal that ended it, and when. The code is null for every kind but `code`, and the signal for every kind but `signal`. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct ExitOrNone(pub ::std::option::Option<ExitOrNoneInner>);
impl ::std::ops::Deref for ExitOrNone {
    type Target = ::std::option::Option<ExitOrNoneInner>;
    fn deref(&self) -> &::std::option::Option<ExitOrNoneInner> {
        &self.0
    }
}
impl ::std::convert::From<ExitOrNone> for ::std::option::Option<ExitOrNoneInner> {
    fn from(value: ExitOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<ExitOrNoneInner>> for ExitOrNone {
    fn from(value: ::std::option::Option<ExitOrNoneInner>) -> Self {
        Self(value)
    }
}
///How a process ended: its kind, its exit code, the signal that ended it, and when. The code is null for every kind but `code`, and the signal for every kind but `signal`. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ExitOrNoneInner {
    pub at: Time,
    pub code: IntOrNone,
    pub kind: ExitKind,
    pub signal: IntOrNone,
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
///An absolute path on this computer.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct HostPath(pub ::std::string::String);
impl ::std::ops::Deref for HostPath {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<HostPath> for ::std::string::String {
    fn from(value: HostPath) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for HostPath {
    fn from(value: ::std::string::String) -> Self {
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
///What goes through the merge queue: the place's submission, or its take of its base.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum LandingOf {
    #[serde(rename = "submission")]
    Submission,
    #[serde(rename = "take")]
    Take,
}
///A name on one line.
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
///A name on one line. Or null.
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
///A launch for a person's notes was made or refused.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.NotesLaunchEnded")]
pub struct NotesLaunchEnded {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The drive, by its name.
    pub drive: Name,
    ///The entry that sent the notes.
    pub entry: Int,
    ///The launched place's name.
    pub name: Name,
    ///The origin that the launch was owed for, as in NotesLaunchOwed.
    pub origin: Name,
    ///Why it was refused, or null where it was made.
    pub refused_words: WordsOrNone,
}
///A person's notes need a launch, which is owed until it ends.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.NotesLaunchOwed")]
pub struct NotesLaunchOwed {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The drive, by its name.
    pub drive: Name,
    ///The entry that sent the notes.
    pub entry: Int,
    ///The name of the place to launch.
    pub name: Name,
    ///The SHA-256 of the file that holds the notes.
    pub notes_file: File,
    ///The claims' origin.
    pub origin: Name,
    ///Who sent the notes.
    pub person: Address,
}
///How far the notes of a drive were read.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.NotesRead")]
pub struct NotesRead {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The drive, by its name.
    pub drive: Name,
    ///The entry that they were read to, or null before the first.
    pub position: IntOrNone,
    ///The claims' profile.
    pub profile: Name,
    ///Why they could not be read, or null.
    pub unread_words: WordsOrNone,
}
///This computer watches a claims' origin for the notes of a person, with what a launch for them needs.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.OriginAdded")]
pub struct OriginAdded {
    ///The repository, or null where its clone has no forge origin.
    pub address: RepositoryOrNone,
    ///When it happened.
    pub at: Time,
    ///The branch that a launch starts from.
    pub base: Branch,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The SHA-256 of the file that declares the kind, or null for one of flume's own.
    pub declaration_file: FileOrNone,
    ///The drive, by its name.
    pub drive: Name,
    ///The intent that a launch serves, or null.
    pub intent: NameOrNone,
    ///The kind that a launch runs as.
    pub kind: Kind,
    ///The name of the place that proposed.
    pub launched_name: Name,
    ///The claims' origin.
    pub origin: Name,
    ///The folder that the profile reads in.
    pub path: HostPath,
    ///The priority of a launch.
    pub priority: Priority,
    ///The claims' profile.
    pub profile: Name,
    ///Who gets a launch's ends.
    pub recipients: ::std::vec::Vec<Address>,
    ///The path of the repository's clone.
    pub repository_path: HostPath,
    ///The kind's source.
    pub source: Name,
    ///What the names of the launches begin with.
    pub stem: Name,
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
///A place stands on this computer, and where.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.PlaceRegistered")]
pub struct PlaceRegistered {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The drive, by its name.
    pub drive: Name,
    ///The folder that holds the repository's places.
    pub location_path: HostPath,
    ///The place's folder.
    pub path: HostPath,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The path of the repository's clone.
    pub repository_path: HostPath,
}
///A place no longer stands on this computer.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.PlaceUnregistered")]
pub struct PlaceUnregistered {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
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
///A process of this computer: its id, and when it started, which tells it from a later one with the same id.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Process {
    pub pid: Int,
    pub started_at: Time,
}
///A process of this computer: its id, and when it started, which tells it from a later one with the same id. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct ProcessOrNone(pub ::std::option::Option<ProcessOrNoneInner>);
impl ::std::ops::Deref for ProcessOrNone {
    type Target = ::std::option::Option<ProcessOrNoneInner>;
    fn deref(&self) -> &::std::option::Option<ProcessOrNoneInner> {
        &self.0
    }
}
impl ::std::convert::From<ProcessOrNone> for ::std::option::Option<ProcessOrNoneInner> {
    fn from(value: ProcessOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<ProcessOrNoneInner>> for ProcessOrNone {
    fn from(value: ::std::option::Option<ProcessOrNoneInner>) -> Self {
        Self(value)
    }
}
///A process of this computer: its id, and when it started, which tells it from a later one with the same id. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProcessOrNoneInner {
    pub pid: Int,
    pub started_at: Time,
}
///No process of a start is left.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ProcessTrackingEnded")]
pub struct ProcessTrackingEnded {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///Which resume of the run it was: 0 for its first session.
    pub resume: Int,
    ///The run.
    pub run_id: RunId,
}
///flume follows the processes of a start: those that carry its secret, and those in the scope that this computer made. It is written before the program runs, and every process is ended by it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ProcessTrackingStarted")]
pub struct ProcessTrackingStarted {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///Which resume of the run it was: 0 for its first session.
    pub resume: Int,
    ///The run.
    pub run_id: RunId,
    ///The scope that this computer made for the start, or null for none.
    pub scope: NameOrNone,
    ///The SHA-256 of the file that holds the start's secret. The secret itself is never here.
    pub secret_file: File,
    ///Why it made no scope, or null.
    pub unscoped_words: WordsOrNone,
}
///Which repositories of a drive this computer keeps. An empty list says that it keeps none.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.RepositoriesChanged")]
pub struct RepositoriesChanged {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The drive, by its name.
    pub drive: Name,
    ///The repositories.
    pub repositories: ::std::vec::Vec<Repository>,
}
///A repository by its `owner/name` on its forge.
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
///The last screen of an agent that never began was kept.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ScreenRead")]
pub struct ScreenRead {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The number of the end of that run which it belongs to. Null where the run had none.
    pub end: CountOrNone,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The run.
    pub run_id: RunId,
    ///The SHA-256 of the file that holds the screen.
    pub screen_file: File,
}
///An agent's session was given its name.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.SessionNamed")]
pub struct SessionNamed {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///Which resume of the run it was: 0 for its first session.
    pub resume: Int,
    ///The run.
    pub run_id: RunId,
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
///A stage took its place in this computer's line for room.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.StageOrdered")]
pub struct StageOrdered {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///Its place in the order that stages came.
    pub order: Int,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The stage.
    pub stage: Stage,
}
///A stream runs empty on this computer: what runs goes on, and nothing starts.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.StreamDrained")]
pub struct StreamDrained {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The live control that asked for it.
    pub control: ControlId,
    ///The drive, by its name.
    pub drive: Name,
    ///The stream, by its name.
    pub stream: Name,
}
///A stream starts no agent on this computer.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.StreamPaused")]
pub struct StreamPaused {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The live control that asked for it.
    pub control: ControlId,
    ///The drive, by its name.
    pub drive: Name,
    ///The stream, by its name.
    pub stream: Name,
}
///A stream starts agents on this computer again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.StreamResumed")]
pub struct StreamResumed {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The live control that asked for it.
    pub control: ControlId,
    ///The drive, by its name.
    pub drive: Name,
    ///The stream, by its name.
    pub stream: Name,
}
///The merge queue did not answer. The next settle asks again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.SubmissionUnread")]
pub struct SubmissionUnread {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///What was asked about.
    pub of: LandingOf,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The words that say why.
    pub words: Words,
}
///What flume made in a terminal, under a key of the terminal's profile.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.TerminalRecordChanged")]
pub struct TerminalRecordChanged {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The record's key.
    pub key: Name,
    ///The SHA-256 of the file that holds the record.
    pub record_file: File,
    ///The terminal's profile.
    pub terminal: Name,
}
///What flume made in a terminal under a key is gone.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.TerminalRecordRemoved")]
pub struct TerminalRecordRemoved {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The record's key.
    pub key: Name,
    ///The terminal's profile.
    pub terminal: Name,
}
///A place opened something in a terminal, which a tidy closes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.TerminalUsed")]
pub struct TerminalUsed {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///The place, by its id in flume's store.
    pub place: PlaceId,
    ///The terminal's profile.
    pub terminal: Name,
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
///One of an account's usage windows: its name, the share used in percent, and when it resets or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UsageWindow {
    pub name: Name,
    pub resets_at: TimeOrNone,
    pub used_percent: Int,
}
///The watch ended.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.WatchFinished")]
pub struct WatchFinished {
    ///When it happened.
    pub at: Time,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
}
///Somebody watches this computer's work.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.WatchStarted")]
pub struct WatchStarted {
    ///When it happened.
    pub at: Time,
    ///The process that watches, or null for flume's own.
    pub by: ProcessOrNone,
    ///The id of what caused the event: a request, an act, another event, or a turn of flume's own.
    pub cause: CauseId,
    ///How many seconds the watch may last.
    pub limit_seconds: Int,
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
///Words for a person to read, at most 8000 characters. They hold no secret, and no file's content. Or null.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct WordsOrNone(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for WordsOrNone {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<WordsOrNone> for ::std::option::Option<::std::string::String> {
    fn from(value: WordsOrNone) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>> for WordsOrNone {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
impl ::livestore_schema::SchemaType for Address {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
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
impl ::livestore_schema::SchemaType for CauseId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for ControlId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for CountOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<i64> as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for EntryId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for ExitKind {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "code",
            "signal",
            "ended",
            "gone",
            "lapsed",
            "never_opened",
            "never_renewed",
            "rebooted",
        ])
    }
}
impl ::livestore_schema::SchemaType for ExitOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ExitOrNoneInner,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for ExitOrNoneInner {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("at", <Time as ::livestore_schema::SchemaType>::schema()),
            ("code", <IntOrNone as ::livestore_schema::SchemaType>::schema()),
            ("kind", <ExitKind as ::livestore_schema::SchemaType>::schema()),
            ("signal", <IntOrNone as ::livestore_schema::SchemaType>::schema()),
        ])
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
impl ::livestore_schema::SchemaType for HostPath {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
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
impl ::livestore_schema::SchemaType for Kind {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for LandingOf {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["submission", "take"])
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
impl ::livestore_schema::SchemaType for PlaceId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Priority {
    fn schema() -> ::livestore_schema::ValueSchema {
        <i64 as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Process {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("pid", <Int as ::livestore_schema::SchemaType>::schema()),
            ("started_at", <Time as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for ProcessOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ProcessOrNoneInner,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for ProcessOrNoneInner {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("pid", <Int as ::livestore_schema::SchemaType>::schema()),
            ("started_at", <Time as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Repository {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for RepositoryOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ::std::string::String,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Revision {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for RunId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Stage {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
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
impl ::livestore_schema::SchemaType for UsageWindow {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("name", <Name as ::livestore_schema::SchemaType>::schema()),
            ("resets_at", <TimeOrNone as ::livestore_schema::SchemaType>::schema()),
            ("used_percent", <Int as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Words {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for WordsOrNone {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ::std::string::String,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 1,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"The definitions that version 1's events share. `<type>_or_none` is `<type>` or null.\",\n  \"$defs\": {\n    \"address\": {\n      \"description\": \"The address of a person, a role or another recipient, as flume's settings and deliveries spell it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200,\n      \"pattern\": \"^[^\\\\r\\\\n]+$\"\n    },\n    \"bool\": {\n      \"description\": \"True or false.\",\n      \"type\": \"boolean\"\n    },\n    \"branch\": {\n      \"description\": \"A git branch's name.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 300,\n      \"pattern\": \"^[^\\\\r\\\\n]+$\"\n    },\n    \"cause_id\": {\n      \"description\": \"The id of what caused an event.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"pattern\": \"^[A-Za-z0-9_-]+$\"\n    },\n    \"control_id\": {\n      \"description\": \"A live control's id, as version 1's `LiveControlAsked` gives it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"pattern\": \"^[A-Za-z0-9_-]+$\"\n    },\n    \"count_or_none\": {\n      \"description\": \"A whole number from 1. Or null.\",\n      \"type\": [\"integer\", \"null\"],\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"entry_id\": {\n      \"description\": \"The merge queue's id of an entry.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 64,\n      \"pattern\": \"^[^\\\\r\\\\n]+$\"\n    },\n    \"exit_kind\": {\n      \"description\": \"How the program ended: with an exit code, by a signal, with neither known, gone, with its lease lapsed, never opened, never renewed, or by a restart of the computer.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"code\",\n        \"signal\",\n        \"ended\",\n        \"gone\",\n        \"lapsed\",\n        \"never_opened\",\n        \"never_renewed\",\n        \"rebooted\"\n      ]\n    },\n    \"exit_or_none\": {\n      \"description\": \"How a process ended: its kind, its exit code, the signal that ended it, and when. The code is null for every kind but `code`, and the signal for every kind but `signal`. Or null.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"code\", \"signal\", \"kind\", \"at\"],\n      \"properties\": {\n        \"code\": { \"$ref\": \"#/$defs/int_or_none\" },\n        \"signal\": { \"$ref\": \"#/$defs/int_or_none\" },\n        \"kind\": { \"$ref\": \"#/$defs/exit_kind\" },\n        \"at\": { \"$ref\": \"#/$defs/time\" }\n      }\n    },\n    \"file\": {\n      \"description\": \"The SHA-256 of a file that stays on the computer, as 64 hexadecimal digits.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"file_or_none\": {\n      \"description\": \"The SHA-256 of a file that stays on the computer, as 64 hexadecimal digits. Or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"host_path\": {\n      \"description\": \"An absolute path on this computer.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 4096,\n      \"pattern\": \"^/\"\n    },\n    \"int\": {\n      \"description\": \"A whole number from 0.\",\n      \"type\": \"integer\",\n      \"minimum\": 0,\n      \"maximum\": 9007199254740991\n    },\n    \"int_or_none\": {\n      \"description\": \"A whole number from 0. Or null.\",\n      \"type\": [\"integer\", \"null\"],\n      \"minimum\": 0,\n      \"maximum\": 9007199254740991\n    },\n    \"kind\": {\n      \"description\": \"A kind's identity as its source spells it, `<source>/<name>@<version>`, or a kind as a setting names it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 300,\n      \"pattern\": \"^[^\\\\r\\\\n]+$\"\n    },\n    \"landing_of\": {\n      \"description\": \"What goes through the merge queue: the place's submission, or its take of its base.\",\n      \"type\": \"string\",\n      \"enum\": [\"submission\", \"take\"]\n    },\n    \"name\": {\n      \"description\": \"A name on one line.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200,\n      \"pattern\": \"^[^\\\\r\\\\n]+$\"\n    },\n    \"name_or_none\": {\n      \"description\": \"A name on one line. Or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 200,\n      \"pattern\": \"^[^\\\\r\\\\n]+$\"\n    },\n    \"place_id\": {\n      \"description\": \"A place's id in flume's store: the 32 hexadecimal digits of its launch's trace.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"priority\": {\n      \"description\": \"A place's priority. A higher priority starts first, and a priority may be below zero.\",\n      \"type\": \"integer\",\n      \"minimum\": -9007199254740991,\n      \"maximum\": 9007199254740991\n    },\n    \"process\": {\n      \"description\": \"A process of this computer: its id, and when it started, which tells it from a later one with the same id.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"pid\", \"started_at\"],\n      \"properties\": {\n        \"pid\": { \"$ref\": \"#/$defs/int\" },\n        \"started_at\": { \"$ref\": \"#/$defs/time\" }\n      }\n    },\n    \"process_or_none\": {\n      \"description\": \"A process of this computer: its id, and when it started, which tells it from a later one with the same id. Or null.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"pid\", \"started_at\"],\n      \"properties\": {\n        \"pid\": { \"$ref\": \"#/$defs/int\" },\n        \"started_at\": { \"$ref\": \"#/$defs/time\" }\n      }\n    },\n    \"repository\": {\n      \"description\": \"A repository by its `owner/name` on its forge.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200,\n      \"pattern\": \"^[A-Za-z0-9][A-Za-z0-9_.-]*/[A-Za-z0-9_.-]+$\"\n    },\n    \"repository_or_none\": {\n      \"description\": \"A repository by its `owner/name` on its forge. Or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 200,\n      \"pattern\": \"^[A-Za-z0-9][A-Za-z0-9_.-]*/[A-Za-z0-9_.-]+$\"\n    },\n    \"revision\": {\n      \"description\": \"A commit's full id, 40 or 64 hexadecimal digits.\",\n      \"type\": \"string\",\n      \"pattern\": \"^([0-9a-f]{40}|[0-9a-f]{64})$\"\n    },\n    \"run_id\": {\n      \"description\": \"A run's id: a UUID version 7, hyphenated and in lower case, which the start makes before flume opens the run's agent.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"stage\": {\n      \"description\": \"A stage's name, as its kind spells it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 300,\n      \"pattern\": \"^[^\\\\r\\\\n]+$\"\n    },\n    \"time\": {\n      \"description\": \"A moment, in RFC 3339 in UTC.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"time_or_none\": {\n      \"description\": \"A moment, in RFC 3339 in UTC. Or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"format\": \"date-time\"\n    },\n    \"usage_window\": {\n      \"description\": \"One of an account's usage windows: its name, the share used in percent, and when it resets or null.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"name\", \"used_percent\", \"resets_at\"],\n      \"properties\": {\n        \"name\": { \"$ref\": \"#/$defs/name\" },\n        \"used_percent\": { \"$ref\": \"#/$defs/int\" },\n        \"resets_at\": { \"$ref\": \"#/$defs/time_or_none\" }\n      }\n    },\n    \"words\": {\n      \"description\": \"Words for a person to read, at most 8000 characters. They hold no secret, and no file's content.\",\n      \"type\": \"string\",\n      \"maxLength\": 8000\n    },\n    \"words_or_none\": {\n      \"description\": \"Words for a person to read, at most 8000 characters. They hold no secret, and no file's content. Or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 8000\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "AccountRead",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"What a session reported of its account's usage.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"pool\",\n    \"account\",\n    \"program\",\n    \"session\",\n    \"windows\",\n    \"taken_at\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"pool\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The pool of accounts.\"\n    },\n    \"account\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The account's name in its pool.\"\n    },\n    \"program\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The program that reported it.\"\n    },\n    \"session\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The session that reported it, or null.\"\n    },\n    \"windows\": {\n      \"description\": \"Each usage window.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/usage_window\" }\n    },\n    \"taken_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When the program took the reading. `at` stays the time of the write.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"pool\": \"work\",\n      \"account\": \"seat-1\",\n      \"program\": \"claude\",\n      \"session\": null,\n      \"windows\": [\n        {\n          \"name\": \"five_hour\",\n          \"used_percent\": 61,\n          \"resets_at\": \"2026-12-25T14:00:00Z\"\n        }\n      ],\n      \"taken_at\": \"2026-12-25T09:29:00Z\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "AccountSpent",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"An account has no room until a time.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"pool\",\n    \"account\",\n    \"until_at\",\n    \"words\",\n    \"window\",\n    \"reset_read\",\n    \"again\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"pool\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The pool of accounts.\"\n    },\n    \"account\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The account's name in its pool.\"\n    },\n    \"until_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it has room again.\"\n    },\n    \"words\": {\n      \"$ref\": \"shared.schema.json#/$defs/words_or_none\",\n      \"description\": \"What the program said, or null.\"\n    },\n    \"window\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The usage window that is full, or null.\"\n    },\n    \"reset_read\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether the program gave the time, or flume guessed it.\"\n    },\n    \"again\": {\n      \"$ref\": \"shared.schema.json#/$defs/bool\",\n      \"description\": \"Whether it was already spent when it was tried.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"pool\": \"work\",\n      \"account\": \"seat-1\",\n      \"until_at\": \"2026-12-25T14:00:00Z\",\n      \"words\": null,\n      \"window\": \"five_hour\",\n      \"reset_read\": true,\n      \"again\": false,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "AgentLeft",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"An agent that the terminal brought back was left alone in its pane.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"run_id\", \"process\", \"end\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"process\": {\n      \"$ref\": \"shared.schema.json#/$defs/process_or_none\",\n      \"description\": \"The agent's process, or null where flume read none.\"\n    },\n    \"end\": {\n      \"$ref\": \"shared.schema.json#/$defs/count_or_none\",\n      \"description\": \"The number of the end of that run which it belongs to. Null where the run had none.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"process\": {\n        \"pid\": 4711,\n        \"started_at\": \"2026-12-25T09:00:00Z\"\n      },\n      \"end\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"process\": null,\n      \"end\": 1,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "AgentRead",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"What the last reading of an agent showed, so a restart goes on counting. Each time is null while the agent was not read so.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"run_id\",\n    \"resume\",\n    \"exited\",\n    \"quiet_since_at\",\n    \"asking_since_at\",\n    \"waiting_since_at\",\n    \"unread_since_at\",\n    \"own_work_since_at\",\n    \"unanswered_since_at\",\n    \"outlives_since_at\",\n    \"ended_quiet_at\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"resume\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"Which resume of the run it was: 0 for its first session.\"\n    },\n    \"exited\": {\n      \"$ref\": \"shared.schema.json#/$defs/exit_or_none\",\n      \"description\": \"How its process ended, or null while it runs.\"\n    },\n    \"quiet_since_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time_or_none\",\n      \"description\": \"Since when it is quiet.\"\n    },\n    \"asking_since_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time_or_none\",\n      \"description\": \"Since when it asks a person.\"\n    },\n    \"waiting_since_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time_or_none\",\n      \"description\": \"Since when it waits.\"\n    },\n    \"unread_since_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time_or_none\",\n      \"description\": \"Since when a part of it could not be read.\"\n    },\n    \"own_work_since_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time_or_none\",\n      \"description\": \"Since when it waits on work of its own.\"\n    },\n    \"unanswered_since_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time_or_none\",\n      \"description\": \"Since when it did not answer.\"\n    },\n    \"outlives_since_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time_or_none\",\n      \"description\": \"Since when its processes run on after its end.\"\n    },\n    \"ended_quiet_at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time_or_none\",\n      \"description\": \"When it was read quiet after its end.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"resume\": 0,\n      \"exited\": null,\n      \"quiet_since_at\": \"2026-12-25T09:20:00Z\",\n      \"asking_since_at\": null,\n      \"waiting_since_at\": null,\n      \"unread_since_at\": null,\n      \"own_work_since_at\": null,\n      \"unanswered_since_at\": null,\n      \"outlives_since_at\": null,\n      \"ended_quiet_at\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"resume\": 0,\n      \"exited\": {\n        \"code\": 0,\n        \"signal\": null,\n        \"kind\": \"code\",\n        \"at\": \"2026-12-25T09:29:00Z\"\n      },\n      \"quiet_since_at\": null,\n      \"asking_since_at\": null,\n      \"waiting_since_at\": null,\n      \"unread_since_at\": null,\n      \"own_work_since_at\": null,\n      \"unanswered_since_at\": null,\n      \"outlives_since_at\": null,\n      \"ended_quiet_at\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"resume\": 0,\n      \"exited\": {\n        \"code\": null,\n        \"signal\": null,\n        \"kind\": \"rebooted\",\n        \"at\": \"2026-12-25T09:29:00Z\"\n      },\n      \"quiet_since_at\": null,\n      \"asking_since_at\": null,\n      \"waiting_since_at\": null,\n      \"unread_since_at\": null,\n      \"own_work_since_at\": null,\n      \"unanswered_since_at\": null,\n      \"outlives_since_at\": null,\n      \"ended_quiet_at\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "AgentRecordFound",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The record that an agent keeps of its own session was found.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"run_id\", \"resume\", \"record_path\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"resume\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"Which resume of the run it was: 0 for its first session.\"\n    },\n    \"record_path\": {\n      \"$ref\": \"shared.schema.json#/$defs/host_path\",\n      \"description\": \"The record's path.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"resume\": 0,\n      \"record_path\": \"/work/records/0193f0a2.jsonl\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "AgentRegistered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A start's agent is known on this computer: its secret's file and its terminal.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"run_id\",\n    \"resume\",\n    \"secret_file\",\n    \"terminal\",\n    \"printed_file\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"resume\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"Which resume of the run it was: 0 for its first session.\"\n    },\n    \"secret_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file\",\n      \"description\": \"The SHA-256 of the file that holds the start's secret, which only the user of this computer can read. The secret itself is never here.\"\n    },\n    \"terminal\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The terminal's profile, or null where none is known.\"\n    },\n    \"printed_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file_or_none\",\n      \"description\": \"The SHA-256 of the file that holds the command a person is to run, or null where the terminal ran it.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"resume\": 0,\n      \"secret_file\": \"5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c\",\n      \"terminal\": \"tmux\",\n      \"printed_file\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"resume\": 1,\n      \"secret_file\": \"5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c\",\n      \"terminal\": null,\n      \"printed_file\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "BranchKept",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"An ended place's branch was kept, since its base lacks some of its work.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"repository_path\", \"branch\", \"kind\", \"name\", \"head\", \"cause\", \"at\"],\n  \"properties\": {\n    \"repository_path\": {\n      \"$ref\": \"shared.schema.json#/$defs/host_path\",\n      \"description\": \"The path of the repository's clone.\"\n    },\n    \"branch\": {\n      \"$ref\": \"shared.schema.json#/$defs/branch\",\n      \"description\": \"The branch.\"\n    },\n    \"kind\": {\n      \"$ref\": \"shared.schema.json#/$defs/kind\",\n      \"description\": \"The place's kind.\"\n    },\n    \"name\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The place's name.\"\n    },\n    \"head\": {\n      \"$ref\": \"shared.schema.json#/$defs/revision\",\n      \"description\": \"The branch's head.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"repository_path\": \"/work/clones/api\",\n      \"branch\": \"fix/store-drives\",\n      \"kind\": \"flume/fix@2\",\n      \"name\": \"store-drives\",\n      \"head\": \"4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "BranchReleased",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A kept branch was taken up or removed.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"repository_path\", \"branch\", \"cause\", \"at\"],\n  \"properties\": {\n    \"repository_path\": {\n      \"$ref\": \"shared.schema.json#/$defs/host_path\",\n      \"description\": \"The path of the repository's clone.\"\n    },\n    \"branch\": {\n      \"$ref\": \"shared.schema.json#/$defs/branch\",\n      \"description\": \"The branch.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"repository_path\": \"/work/clones/api\",\n      \"branch\": \"fix/store-drives\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "CheckoutRegistered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A checkout of a standing role's place stands on this computer, and where.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"checkout\", \"repository_path\", \"folder_path\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"checkout\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"The checkout's number in its place.\"\n    },\n    \"repository_path\": {\n      \"$ref\": \"shared.schema.json#/$defs/host_path\",\n      \"description\": \"The path of the repository's clone.\"\n    },\n    \"folder_path\": {\n      \"$ref\": \"shared.schema.json#/$defs/host_path\",\n      \"description\": \"The checkout's folder.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"checkout\": 2,\n      \"repository_path\": \"/work/clones/api\",\n      \"folder_path\": \"/work/places/a/store-drives/site\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "CluesShown",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"Status showed a place's clues, so it does not show the same line again.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"x-skippable\": true,\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"clues\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"clues\": {\n      \"$ref\": \"shared.schema.json#/$defs/words\",\n      \"description\": \"The line that was shown.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"clues\": \"Which of the two forms do you want?\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ConversationProcessesRead",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"Which processes still run the conversation that a stage's start would carry.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"stage\", \"processes\", \"unread_words\", \"left\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"stage\": {\n      \"$ref\": \"shared.schema.json#/$defs/stage\",\n      \"description\": \"The stage.\"\n    },\n    \"processes\": {\n      \"description\": \"The processes that run it.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/process\" }\n    },\n    \"unread_words\": {\n      \"$ref\": \"shared.schema.json#/$defs/words_or_none\",\n      \"description\": \"Why they could not be read, or null.\"\n    },\n    \"left\": {\n      \"$ref\": \"shared.schema.json#/$defs/process_or_none\",\n      \"description\": \"The process that was left alone in its pane, or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"stage\": \"code\",\n      \"processes\": [\n        {\n          \"pid\": 4711,\n          \"started_at\": \"2026-12-25T09:00:00Z\"\n        }\n      ],\n      \"unread_words\": null,\n      \"left\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "EntryPassedOver",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"An entry of the merge queue is not the place's, so it is not read again.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"x-skippable\": true,\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"entry\", \"words\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"entry\": {\n      \"$ref\": \"shared.schema.json#/$defs/entry_id\",\n      \"description\": \"The entry.\"\n    },\n    \"words\": {\n      \"$ref\": \"shared.schema.json#/$defs/words\",\n      \"description\": \"The words that say why.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"entry\": \"0193f0a2\",\n      \"words\": \"The entry is of an earlier place of the name.\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "NotesLaunchEnded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A launch for a person's notes was made or refused.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"drive\",\n    \"entry\",\n    \"name\",\n    \"refused_words\",\n    \"origin\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"drive\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The drive, by its name.\"\n    },\n    \"entry\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"The entry that sent the notes.\"\n    },\n    \"name\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The launched place's name.\"\n    },\n    \"refused_words\": {\n      \"$ref\": \"shared.schema.json#/$defs/words_or_none\",\n      \"description\": \"Why it was refused, or null where it was made.\"\n    },\n    \"origin\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The origin that the launch was owed for, as in NotesLaunchOwed.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"drive\": \"rivet\",\n      \"entry\": 8131,\n      \"name\": \"sign-in-codes-2\",\n      \"refused_words\": null,\n      \"origin\": \"api\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"drive\": \"rivet\",\n      \"entry\": 8131,\n      \"name\": \"sign-in-codes-2\",\n      \"refused_words\": \"A place of that name is live.\",\n      \"origin\": \"api\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "NotesLaunchOwed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A person's notes need a launch, which is owed until it ends.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"drive\", \"entry\", \"origin\", \"name\", \"person\", \"notes_file\", \"cause\", \"at\"],\n  \"properties\": {\n    \"drive\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The drive, by its name.\"\n    },\n    \"entry\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"The entry that sent the notes.\"\n    },\n    \"origin\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The claims' origin.\"\n    },\n    \"name\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The name of the place to launch.\"\n    },\n    \"person\": {\n      \"$ref\": \"shared.schema.json#/$defs/address\",\n      \"description\": \"Who sent the notes.\"\n    },\n    \"notes_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file\",\n      \"description\": \"The SHA-256 of the file that holds the notes.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"drive\": \"rivet\",\n      \"entry\": 8131,\n      \"origin\": \"api\",\n      \"name\": \"sign-in-codes-2\",\n      \"person\": \"ada\",\n      \"notes_file\": \"5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "NotesRead",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"How far the notes of a drive were read.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"drive\", \"profile\", \"position\", \"unread_words\", \"cause\", \"at\"],\n  \"properties\": {\n    \"drive\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The drive, by its name.\"\n    },\n    \"profile\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The claims' profile.\"\n    },\n    \"position\": {\n      \"$ref\": \"shared.schema.json#/$defs/int_or_none\",\n      \"description\": \"The entry that they were read to, or null before the first.\"\n    },\n    \"unread_words\": {\n      \"$ref\": \"shared.schema.json#/$defs/words_or_none\",\n      \"description\": \"Why they could not be read, or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"drive\": \"rivet\",\n      \"profile\": \"boom\",\n      \"position\": 8131,\n      \"unread_words\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"drive\": \"rivet\",\n      \"profile\": \"boom\",\n      \"position\": null,\n      \"unread_words\": \"Boom's store gave no answer.\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "OriginAdded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"This computer watches a claims' origin for the notes of a person, with what a launch for them needs.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"drive\",\n    \"profile\",\n    \"origin\",\n    \"address\",\n    \"repository_path\",\n    \"path\",\n    \"kind\",\n    \"source\",\n    \"declaration_file\",\n    \"launched_name\",\n    \"stem\",\n    \"base\",\n    \"priority\",\n    \"recipients\",\n    \"intent\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"drive\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The drive, by its name.\"\n    },\n    \"profile\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The claims' profile.\"\n    },\n    \"origin\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The claims' origin.\"\n    },\n    \"address\": {\n      \"$ref\": \"shared.schema.json#/$defs/repository_or_none\",\n      \"description\": \"The repository, or null where its clone has no forge origin.\"\n    },\n    \"repository_path\": {\n      \"$ref\": \"shared.schema.json#/$defs/host_path\",\n      \"description\": \"The path of the repository's clone.\"\n    },\n    \"path\": {\n      \"$ref\": \"shared.schema.json#/$defs/host_path\",\n      \"description\": \"The folder that the profile reads in.\"\n    },\n    \"kind\": {\n      \"$ref\": \"shared.schema.json#/$defs/kind\",\n      \"description\": \"The kind that a launch runs as.\"\n    },\n    \"source\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The kind's source.\"\n    },\n    \"declaration_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file_or_none\",\n      \"description\": \"The SHA-256 of the file that declares the kind, or null for one of flume's own.\"\n    },\n    \"launched_name\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The name of the place that proposed.\"\n    },\n    \"stem\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"What the names of the launches begin with.\"\n    },\n    \"base\": {\n      \"$ref\": \"shared.schema.json#/$defs/branch\",\n      \"description\": \"The branch that a launch starts from.\"\n    },\n    \"priority\": {\n      \"$ref\": \"shared.schema.json#/$defs/priority\",\n      \"description\": \"The priority of a launch.\"\n    },\n    \"recipients\": {\n      \"description\": \"Who gets a launch's ends.\",\n      \"type\": \"array\",\n      \"maxItems\": 500,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/address\" }\n    },\n    \"intent\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The intent that a launch serves, or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"drive\": \"rivet\",\n      \"profile\": \"boom\",\n      \"origin\": \"api\",\n      \"address\": \"acme/api\",\n      \"repository_path\": \"/work/clones/api\",\n      \"path\": \"/work/clones/api\",\n      \"kind\": \"flume/fix@2\",\n      \"source\": \"flume\",\n      \"declaration_file\": null,\n      \"launched_name\": \"sign-in-codes\",\n      \"stem\": \"sign-in-codes\",\n      \"base\": \"main\",\n      \"priority\": 0,\n      \"recipients\": [\"review\"],\n      \"intent\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "PlaceRegistered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place stands on this computer, and where.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"drive\", \"path\", \"repository_path\", \"location_path\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"drive\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The drive, by its name.\"\n    },\n    \"path\": {\n      \"$ref\": \"shared.schema.json#/$defs/host_path\",\n      \"description\": \"The place's folder.\"\n    },\n    \"repository_path\": {\n      \"$ref\": \"shared.schema.json#/$defs/host_path\",\n      \"description\": \"The path of the repository's clone.\"\n    },\n    \"location_path\": {\n      \"$ref\": \"shared.schema.json#/$defs/host_path\",\n      \"description\": \"The folder that holds the repository's places.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"drive\": \"rivet\",\n      \"path\": \"/work/places/a/store-drives\",\n      \"repository_path\": \"/work/clones/api\",\n      \"location_path\": \"/work/places\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "PlaceUnregistered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place no longer stands on this computer.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ProcessTrackingEnded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"No process of a start is left.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"run_id\", \"resume\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"resume\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"Which resume of the run it was: 0 for its first session.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"resume\": 0,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ProcessTrackingStarted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"flume follows the processes of a start: those that carry its secret, and those in the scope that this computer made. It is written before the program runs, and every process is ended by it.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"place\",\n    \"run_id\",\n    \"resume\",\n    \"secret_file\",\n    \"scope\",\n    \"unscoped_words\",\n    \"cause\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"resume\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"Which resume of the run it was: 0 for its first session.\"\n    },\n    \"secret_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file\",\n      \"description\": \"The SHA-256 of the file that holds the start's secret. The secret itself is never here.\"\n    },\n    \"scope\": {\n      \"$ref\": \"shared.schema.json#/$defs/name_or_none\",\n      \"description\": \"The scope that this computer made for the start, or null for none.\"\n    },\n    \"unscoped_words\": {\n      \"$ref\": \"shared.schema.json#/$defs/words_or_none\",\n      \"description\": \"Why it made no scope, or null.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"resume\": 0,\n      \"secret_file\": \"5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c\",\n      \"scope\": \"start-1\",\n      \"unscoped_words\": null,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"resume\": 0,\n      \"secret_file\": \"5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c\",\n      \"scope\": null,\n      \"unscoped_words\": \"This computer makes no scope.\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "RepositoriesChanged",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"Which repositories of a drive this computer keeps. An empty list says that it keeps none.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"drive\", \"repositories\", \"cause\", \"at\"],\n  \"properties\": {\n    \"drive\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The drive, by its name.\"\n    },\n    \"repositories\": {\n      \"description\": \"The repositories.\",\n      \"type\": \"array\",\n      \"maxItems\": 512,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/repository\" }\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"drive\": \"rivet\",\n      \"repositories\": [\"acme/api\", \"acme/site\"],\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    },\n    {\n      \"drive\": \"rivet\",\n      \"repositories\": [],\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ScreenRead",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The last screen of an agent that never began was kept.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"x-skippable\": true,\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"run_id\", \"screen_file\", \"end\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"screen_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file\",\n      \"description\": \"The SHA-256 of the file that holds the screen.\"\n    },\n    \"end\": {\n      \"$ref\": \"shared.schema.json#/$defs/count_or_none\",\n      \"description\": \"The number of the end of that run which it belongs to. Null where the run had none.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"screen_file\": \"5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c\",\n      \"end\": 1,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "SessionNamed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"An agent's session was given its name.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"x-skippable\": true,\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"run_id\", \"resume\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"run_id\": {\n      \"$ref\": \"shared.schema.json#/$defs/run_id\",\n      \"description\": \"The run.\"\n    },\n    \"resume\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"Which resume of the run it was: 0 for its first session.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"run_id\": \"019b5405-0010-7a3c-9e21-4f0d6b7c8a91\",\n      \"resume\": 0,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StageOrdered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A stage took its place in this computer's line for room.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"stage\", \"order\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"stage\": {\n      \"$ref\": \"shared.schema.json#/$defs/stage\",\n      \"description\": \"The stage.\"\n    },\n    \"order\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"Its place in the order that stages came.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"stage\": \"code\",\n      \"order\": 1,\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StreamDrained",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A stream runs empty on this computer: what runs goes on, and nothing starts.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"drive\", \"stream\", \"control\", \"cause\", \"at\"],\n  \"properties\": {\n    \"drive\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The drive, by its name.\"\n    },\n    \"stream\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The stream, by its name.\"\n    },\n    \"control\": {\n      \"$ref\": \"shared.schema.json#/$defs/control_id\",\n      \"description\": \"The live control that asked for it.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"drive\": \"rivet\",\n      \"stream\": \"default\",\n      \"control\": \"ctl-3fa85f64\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StreamPaused",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A stream starts no agent on this computer.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"drive\", \"stream\", \"control\", \"cause\", \"at\"],\n  \"properties\": {\n    \"drive\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The drive, by its name.\"\n    },\n    \"stream\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The stream, by its name.\"\n    },\n    \"control\": {\n      \"$ref\": \"shared.schema.json#/$defs/control_id\",\n      \"description\": \"The live control that asked for it.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"drive\": \"rivet\",\n      \"stream\": \"default\",\n      \"control\": \"ctl-3fa85f64\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "StreamResumed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A stream starts agents on this computer again.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"drive\", \"stream\", \"control\", \"cause\", \"at\"],\n  \"properties\": {\n    \"drive\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The drive, by its name.\"\n    },\n    \"stream\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The stream, by its name.\"\n    },\n    \"control\": {\n      \"$ref\": \"shared.schema.json#/$defs/control_id\",\n      \"description\": \"The live control that asked for it.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"drive\": \"rivet\",\n      \"stream\": \"default\",\n      \"control\": \"ctl-3fa85f64\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "SubmissionUnread",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The merge queue did not answer. The next settle asks again.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"x-skippable\": true,\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"of\", \"words\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"of\": {\n      \"$ref\": \"shared.schema.json#/$defs/landing_of\",\n      \"description\": \"What was asked about.\"\n    },\n    \"words\": {\n      \"$ref\": \"shared.schema.json#/$defs/words\",\n      \"description\": \"The words that say why.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"of\": \"submission\",\n      \"words\": \"The merge queue gave no answer in 10 seconds.\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "TerminalRecordChanged",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"What flume made in a terminal, under a key of the terminal's profile.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"terminal\", \"key\", \"record_file\", \"cause\", \"at\"],\n  \"properties\": {\n    \"terminal\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The terminal's profile.\"\n    },\n    \"key\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The record's key.\"\n    },\n    \"record_file\": {\n      \"$ref\": \"shared.schema.json#/$defs/file\",\n      \"description\": \"The SHA-256 of the file that holds the record.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"terminal\": \"tmux\",\n      \"key\": \"tab/default\",\n      \"record_file\": \"5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "TerminalRecordRemoved",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"What flume made in a terminal under a key is gone.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"terminal\", \"key\", \"cause\", \"at\"],\n  \"properties\": {\n    \"terminal\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The terminal's profile.\"\n    },\n    \"key\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The record's key.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"terminal\": \"tmux\",\n      \"key\": \"tab/default\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "TerminalUsed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A place opened something in a terminal, which a tidy closes.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"place\", \"terminal\", \"cause\", \"at\"],\n  \"properties\": {\n    \"place\": {\n      \"$ref\": \"shared.schema.json#/$defs/place_id\",\n      \"description\": \"The place, by its id in flume's store.\"\n    },\n    \"terminal\": {\n      \"$ref\": \"shared.schema.json#/$defs/name\",\n      \"description\": \"The terminal's profile.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"terminal\": \"tmux\",\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "WatchFinished",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The watch ended.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"cause\", \"at\"],\n  \"properties\": {\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "WatchStarted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"Somebody watches this computer's work.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"limit_seconds\", \"by\", \"cause\", \"at\"],\n  \"properties\": {\n    \"limit_seconds\": {\n      \"$ref\": \"shared.schema.json#/$defs/int\",\n      \"description\": \"How many seconds the watch may last.\"\n    },\n    \"by\": {\n      \"$ref\": \"shared.schema.json#/$defs/process_or_none\",\n      \"description\": \"The process that watches, or null for flume's own.\"\n    },\n    \"cause\": {\n      \"$ref\": \"shared.schema.json#/$defs/cause_id\",\n      \"description\": \"The id of what caused the event: a request, an act, another event, or a turn of flume's own.\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/time\",\n      \"description\": \"When it happened.\"\n    }\n  },\n  \"examples\": [\n    {\n      \"limit_seconds\": 3600,\n      \"by\": {\n        \"pid\": 4711,\n        \"started_at\": \"2026-12-25T09:00:00Z\"\n      },\n      \"cause\": \"019b5400-0001-7a3c-9e21-4f0d6b7c8a91\",\n      \"at\": \"2026-12-25T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
    ],
};
