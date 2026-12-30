// Written by `weir schema gen` from versions 1, 2, 3, 4, 5, 6, 7, 8, 9 and 10 of the store's schema. Do not edit it by hand.
#![allow(dead_code, missing_docs, clippy::all, clippy::pedantic, clippy::nursery)]
pub mod v1;
pub mod v2;
pub mod v3;
pub mod v4;
pub mod v5;
pub mod v6;
pub mod v7;
pub mod v8;
pub mod v9;
pub mod v10;
/// The number of each version of the schema, in order.
pub const VERSIONS: &[u32] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
/// The name `v<N>.<Name>` of each event or body, by version and
/// then by name.
pub const NAMES: &[&str] = &[
    "v1.LaunchOffered",
    "v1.LeaseTaken",
    "v1.LiveControlAnswered",
    "v1.LiveControlAsked",
    "v1.MoveAnswered",
    "v1.MoveMade",
    "v1.PlaceEnded",
    "v1.PlaceLaunched",
    "v1.QuestionAnswered",
    "v1.QuestionAsked",
    "v1.QuestionHeld",
    "v1.QuestionHoldEnded",
    "v1.QuestionMovesChanged",
    "v1.QuestionWordsChanged",
    "v1.StageEnded",
    "v1.StageStarted",
    "v2.StageEnded",
    "v3.PlaceLaunched",
    "v3.PlacePriorityChanged",
    "v3.RoomWaitBegan",
    "v3.RoomWaitEnded",
    "v4.Confirmation",
    "v4.Delivery",
    "v4.Handover",
    "v4.Known",
    "v5.LaunchDeclined",
    "v6.ReadingTaken",
    "v7.LaunchOffered",
    "v8.StageStarted",
    "v9.Confirmation",
    "v9.Delivery",
    "v9.Handover",
    "v9.Known",
    "v9.LaunchOffered",
    "v9.MergeCancelRequested",
    "v9.MergeRequested",
    "v9.MergeStatusChanged",
    "v9.MoveSigned",
    "v9.PlaceEnded",
    "v9.PlaceLaunched",
    "v10.AccountChanged",
    "v10.AgentDialogClosed",
    "v10.AgentDialogOpened",
    "v10.AgentOpened",
    "v10.AgentStarted",
    "v10.AmendmentKept",
    "v10.AmendmentReceived",
    "v10.AnswerReceived",
    "v10.BaseMergeEnded",
    "v10.BaseMergeQueued",
    "v10.BaseRevisionChanged",
    "v10.BranchHeadMoved",
    "v10.CheckoutAdded",
    "v10.CheckoutMoveFailed",
    "v10.CheckoutMoved",
    "v10.ConversationCarryFailed",
    "v10.DecisionAnswered",
    "v10.ElaborationCloseRequested",
    "v10.ExternalCallFinished",
    "v10.ExternalCallStarted",
    "v10.FinishRequested",
    "v10.FixEnded",
    "v10.FixLaunched",
    "v10.LandingRefused",
    "v10.LaunchDeclined",
    "v10.LaunchOffered",
    "v10.MemberMessageAnswered",
    "v10.MemberMessageSent",
    "v10.MergeForecastChanged",
    "v10.MoveApplied",
    "v10.MoveClaimed",
    "v10.MoveMade",
    "v10.PlaceCleanedUp",
    "v10.PlaceEnded",
    "v10.PlaceLaunched",
    "v10.PlacePriorityChanged",
    "v10.PlaceProblemFound",
    "v10.PlaceStreamChanged",
    "v10.PromptReceived",
    "v10.PromptSent",
    "v10.QuestionAnswered",
    "v10.QuestionAsked",
    "v10.QuestionAskedBack",
    "v10.RetryRequested",
    "v10.RoleWakeFailed",
    "v10.RoleWakeFailureEnded",
    "v10.SessionClosed",
    "v10.SessionHibernated",
    "v10.SessionKeptOpen",
    "v10.SessionResumed",
    "v10.SessionWentIdle",
    "v10.SetupStepFinished",
    "v10.StageEnded",
    "v10.StageEntered",
    "v10.StageRecovered",
    "v10.StageSessionAdded",
    "v10.StageStartDelayEnded",
    "v10.StageStartDelayed",
    "v10.StageStartRefused",
    "v10.StageStarted",
    "v10.StageStopped",
    "v10.StageStuck",
    "v10.StageTimeLimitPassed",
    "v10.StartSettingsDiffered",
    "v10.StopRequested",
    "v10.SubmissionBlocked",
    "v10.SubmissionEnded",
    "v10.SubmissionQueued",
    "v10.TransitionApplied",
    "v10.WaitChanged",
    "v10.WaitEnded",
    "v10.WaitOverdue",
    "v10.WaitStarted",
    "v10.WorkBecameReadyToSubmit",
    "v10.WorkSentBack",
    "v10.WorktreeCreated",
    "v10.WorktreeRemoved",
];
/// The text of each version's files.
const SCHEMA: &[::weir_instance::Version<'static>] = &[
    v1::SCHEMA,
    v2::SCHEMA,
    v3::SCHEMA,
    v4::SCHEMA,
    v5::SCHEMA,
    v6::SCHEMA,
    v7::SCHEMA,
    v8::SCHEMA,
    v9::SCHEMA,
    v10::SCHEMA,
];
/// Holds `args` to the file of `name`, `v<N>.<Name>`, as weir's one
/// check does: every limit and format of the file, with the
/// version's own shared definitions, fetching nothing.
pub fn check(
    name: &str,
    args: &::serde_json::Value,
) -> ::std::result::Result<(), ::weir_instance::Refused> {
    ::weir_instance::check(SCHEMA, name, args)
}
/// Builds the checker of `name`, `v<N>.<Name>`, as weir's one check
/// builds it: it holds any number of values to the file and builds
/// nothing more. The caller keeps it. A name of no event is refused.
pub fn checker(
    name: &str,
) -> ::std::result::Result<::weir_instance::Checker, ::weir_instance::Refused> {
    ::weir_instance::checker(SCHEMA, name)
}
/// The name `v<N>.<Name>` of each event marked skippable, by
/// version and then by name: a reader that does not know one of
/// these events may pass over it. Every other event is critical,
/// and a reader that does not know it stops at it.
pub const SKIPPABLE: &[&str] = &[
    "v10.AccountChanged",
    "v10.BranchHeadMoved",
    "v10.CheckoutMoveFailed",
    "v10.RoleWakeFailed",
    "v10.RoleWakeFailureEnded",
    "v10.StageTimeLimitPassed",
];
/// Each event of each version: `<Name>` in the lowest version that
/// holds `<Name>`, and `V<N><Name>` in each later version `<N>`.
#[derive(Clone, Debug)]
pub enum Event {
    LaunchOffered(v1::LaunchOffered),
    LeaseTaken(v1::LeaseTaken),
    LiveControlAnswered(v1::LiveControlAnswered),
    LiveControlAsked(v1::LiveControlAsked),
    MoveAnswered(v1::MoveAnswered),
    MoveMade(v1::MoveMade),
    PlaceEnded(v1::PlaceEnded),
    PlaceLaunched(v1::PlaceLaunched),
    QuestionAnswered(v1::QuestionAnswered),
    QuestionAsked(v1::QuestionAsked),
    QuestionHeld(v1::QuestionHeld),
    QuestionHoldEnded(v1::QuestionHoldEnded),
    QuestionMovesChanged(v1::QuestionMovesChanged),
    QuestionWordsChanged(v1::QuestionWordsChanged),
    StageEnded(v1::StageEnded),
    StageStarted(v1::StageStarted),
    V2StageEnded(v2::StageEnded),
    V3PlaceLaunched(v3::PlaceLaunched),
    PlacePriorityChanged(v3::PlacePriorityChanged),
    RoomWaitBegan(v3::RoomWaitBegan),
    RoomWaitEnded(v3::RoomWaitEnded),
    Confirmation(v4::Confirmation),
    Delivery(v4::Delivery),
    Handover(v4::Handover),
    Known(v4::Known),
    LaunchDeclined(v5::LaunchDeclined),
    ReadingTaken(v6::ReadingTaken),
    V7LaunchOffered(v7::LaunchOffered),
    V8StageStarted(v8::StageStarted),
    V9Confirmation(v9::Confirmation),
    V9Delivery(v9::Delivery),
    V9Handover(v9::Handover),
    V9Known(v9::Known),
    V9LaunchOffered(v9::LaunchOffered),
    MergeCancelRequested(v9::MergeCancelRequested),
    MergeRequested(v9::MergeRequested),
    MergeStatusChanged(v9::MergeStatusChanged),
    MoveSigned(v9::MoveSigned),
    V9PlaceEnded(v9::PlaceEnded),
    V9PlaceLaunched(v9::PlaceLaunched),
    AccountChanged(v10::AccountChanged),
    AgentDialogClosed(v10::AgentDialogClosed),
    AgentDialogOpened(v10::AgentDialogOpened),
    AgentOpened(v10::AgentOpened),
    AgentStarted(v10::AgentStarted),
    AmendmentKept(v10::AmendmentKept),
    AmendmentReceived(v10::AmendmentReceived),
    AnswerReceived(v10::AnswerReceived),
    BaseMergeEnded(v10::BaseMergeEnded),
    BaseMergeQueued(v10::BaseMergeQueued),
    BaseRevisionChanged(v10::BaseRevisionChanged),
    BranchHeadMoved(v10::BranchHeadMoved),
    CheckoutAdded(v10::CheckoutAdded),
    CheckoutMoveFailed(v10::CheckoutMoveFailed),
    CheckoutMoved(v10::CheckoutMoved),
    ConversationCarryFailed(v10::ConversationCarryFailed),
    DecisionAnswered(v10::DecisionAnswered),
    ElaborationCloseRequested(v10::ElaborationCloseRequested),
    ExternalCallFinished(v10::ExternalCallFinished),
    ExternalCallStarted(v10::ExternalCallStarted),
    FinishRequested(v10::FinishRequested),
    FixEnded(v10::FixEnded),
    FixLaunched(v10::FixLaunched),
    LandingRefused(v10::LandingRefused),
    V10LaunchDeclined(v10::LaunchDeclined),
    V10LaunchOffered(v10::LaunchOffered),
    MemberMessageAnswered(v10::MemberMessageAnswered),
    MemberMessageSent(v10::MemberMessageSent),
    MergeForecastChanged(v10::MergeForecastChanged),
    MoveApplied(v10::MoveApplied),
    MoveClaimed(v10::MoveClaimed),
    V10MoveMade(v10::MoveMade),
    PlaceCleanedUp(v10::PlaceCleanedUp),
    V10PlaceEnded(v10::PlaceEnded),
    V10PlaceLaunched(v10::PlaceLaunched),
    V10PlacePriorityChanged(v10::PlacePriorityChanged),
    PlaceProblemFound(v10::PlaceProblemFound),
    PlaceStreamChanged(v10::PlaceStreamChanged),
    PromptReceived(v10::PromptReceived),
    PromptSent(v10::PromptSent),
    V10QuestionAnswered(v10::QuestionAnswered),
    V10QuestionAsked(v10::QuestionAsked),
    QuestionAskedBack(v10::QuestionAskedBack),
    RetryRequested(v10::RetryRequested),
    RoleWakeFailed(v10::RoleWakeFailed),
    RoleWakeFailureEnded(v10::RoleWakeFailureEnded),
    SessionClosed(v10::SessionClosed),
    SessionHibernated(v10::SessionHibernated),
    SessionKeptOpen(v10::SessionKeptOpen),
    SessionResumed(v10::SessionResumed),
    SessionWentIdle(v10::SessionWentIdle),
    SetupStepFinished(v10::SetupStepFinished),
    V10StageEnded(v10::StageEnded),
    StageEntered(v10::StageEntered),
    StageRecovered(v10::StageRecovered),
    StageSessionAdded(v10::StageSessionAdded),
    StageStartDelayEnded(v10::StageStartDelayEnded),
    StageStartDelayed(v10::StageStartDelayed),
    StageStartRefused(v10::StageStartRefused),
    V10StageStarted(v10::StageStarted),
    StageStopped(v10::StageStopped),
    StageStuck(v10::StageStuck),
    StageTimeLimitPassed(v10::StageTimeLimitPassed),
    StartSettingsDiffered(v10::StartSettingsDiffered),
    StopRequested(v10::StopRequested),
    SubmissionBlocked(v10::SubmissionBlocked),
    SubmissionEnded(v10::SubmissionEnded),
    SubmissionQueued(v10::SubmissionQueued),
    TransitionApplied(v10::TransitionApplied),
    WaitChanged(v10::WaitChanged),
    WaitEnded(v10::WaitEnded),
    WaitOverdue(v10::WaitOverdue),
    WaitStarted(v10::WaitStarted),
    WorkBecameReadyToSubmit(v10::WorkBecameReadyToSubmit),
    WorkSentBack(v10::WorkSentBack),
    WorktreeCreated(v10::WorktreeCreated),
    WorktreeRemoved(v10::WorktreeRemoved),
}
impl ::std::convert::From<v1::LaunchOffered> for Event {
    fn from(event: v1::LaunchOffered) -> Self {
        Event::LaunchOffered(event)
    }
}
impl ::std::convert::From<v1::LeaseTaken> for Event {
    fn from(event: v1::LeaseTaken) -> Self {
        Event::LeaseTaken(event)
    }
}
impl ::std::convert::From<v1::LiveControlAnswered> for Event {
    fn from(event: v1::LiveControlAnswered) -> Self {
        Event::LiveControlAnswered(event)
    }
}
impl ::std::convert::From<v1::LiveControlAsked> for Event {
    fn from(event: v1::LiveControlAsked) -> Self {
        Event::LiveControlAsked(event)
    }
}
impl ::std::convert::From<v1::MoveAnswered> for Event {
    fn from(event: v1::MoveAnswered) -> Self {
        Event::MoveAnswered(event)
    }
}
impl ::std::convert::From<v1::MoveMade> for Event {
    fn from(event: v1::MoveMade) -> Self {
        Event::MoveMade(event)
    }
}
impl ::std::convert::From<v1::PlaceEnded> for Event {
    fn from(event: v1::PlaceEnded) -> Self {
        Event::PlaceEnded(event)
    }
}
impl ::std::convert::From<v1::PlaceLaunched> for Event {
    fn from(event: v1::PlaceLaunched) -> Self {
        Event::PlaceLaunched(event)
    }
}
impl ::std::convert::From<v1::QuestionAnswered> for Event {
    fn from(event: v1::QuestionAnswered) -> Self {
        Event::QuestionAnswered(event)
    }
}
impl ::std::convert::From<v1::QuestionAsked> for Event {
    fn from(event: v1::QuestionAsked) -> Self {
        Event::QuestionAsked(event)
    }
}
impl ::std::convert::From<v1::QuestionHeld> for Event {
    fn from(event: v1::QuestionHeld) -> Self {
        Event::QuestionHeld(event)
    }
}
impl ::std::convert::From<v1::QuestionHoldEnded> for Event {
    fn from(event: v1::QuestionHoldEnded) -> Self {
        Event::QuestionHoldEnded(event)
    }
}
impl ::std::convert::From<v1::QuestionMovesChanged> for Event {
    fn from(event: v1::QuestionMovesChanged) -> Self {
        Event::QuestionMovesChanged(event)
    }
}
impl ::std::convert::From<v1::QuestionWordsChanged> for Event {
    fn from(event: v1::QuestionWordsChanged) -> Self {
        Event::QuestionWordsChanged(event)
    }
}
impl ::std::convert::From<v1::StageEnded> for Event {
    fn from(event: v1::StageEnded) -> Self {
        Event::StageEnded(event)
    }
}
impl ::std::convert::From<v1::StageStarted> for Event {
    fn from(event: v1::StageStarted) -> Self {
        Event::StageStarted(event)
    }
}
impl ::std::convert::From<v2::StageEnded> for Event {
    fn from(event: v2::StageEnded) -> Self {
        Event::V2StageEnded(event)
    }
}
impl ::std::convert::From<v3::PlaceLaunched> for Event {
    fn from(event: v3::PlaceLaunched) -> Self {
        Event::V3PlaceLaunched(event)
    }
}
impl ::std::convert::From<v3::PlacePriorityChanged> for Event {
    fn from(event: v3::PlacePriorityChanged) -> Self {
        Event::PlacePriorityChanged(event)
    }
}
impl ::std::convert::From<v3::RoomWaitBegan> for Event {
    fn from(event: v3::RoomWaitBegan) -> Self {
        Event::RoomWaitBegan(event)
    }
}
impl ::std::convert::From<v3::RoomWaitEnded> for Event {
    fn from(event: v3::RoomWaitEnded) -> Self {
        Event::RoomWaitEnded(event)
    }
}
impl ::std::convert::From<v4::Confirmation> for Event {
    fn from(event: v4::Confirmation) -> Self {
        Event::Confirmation(event)
    }
}
impl ::std::convert::From<v4::Delivery> for Event {
    fn from(event: v4::Delivery) -> Self {
        Event::Delivery(event)
    }
}
impl ::std::convert::From<v4::Handover> for Event {
    fn from(event: v4::Handover) -> Self {
        Event::Handover(event)
    }
}
impl ::std::convert::From<v4::Known> for Event {
    fn from(event: v4::Known) -> Self {
        Event::Known(event)
    }
}
impl ::std::convert::From<v5::LaunchDeclined> for Event {
    fn from(event: v5::LaunchDeclined) -> Self {
        Event::LaunchDeclined(event)
    }
}
impl ::std::convert::From<v6::ReadingTaken> for Event {
    fn from(event: v6::ReadingTaken) -> Self {
        Event::ReadingTaken(event)
    }
}
impl ::std::convert::From<v7::LaunchOffered> for Event {
    fn from(event: v7::LaunchOffered) -> Self {
        Event::V7LaunchOffered(event)
    }
}
impl ::std::convert::From<v8::StageStarted> for Event {
    fn from(event: v8::StageStarted) -> Self {
        Event::V8StageStarted(event)
    }
}
impl ::std::convert::From<v9::Confirmation> for Event {
    fn from(event: v9::Confirmation) -> Self {
        Event::V9Confirmation(event)
    }
}
impl ::std::convert::From<v9::Delivery> for Event {
    fn from(event: v9::Delivery) -> Self {
        Event::V9Delivery(event)
    }
}
impl ::std::convert::From<v9::Handover> for Event {
    fn from(event: v9::Handover) -> Self {
        Event::V9Handover(event)
    }
}
impl ::std::convert::From<v9::Known> for Event {
    fn from(event: v9::Known) -> Self {
        Event::V9Known(event)
    }
}
impl ::std::convert::From<v9::LaunchOffered> for Event {
    fn from(event: v9::LaunchOffered) -> Self {
        Event::V9LaunchOffered(event)
    }
}
impl ::std::convert::From<v9::MergeCancelRequested> for Event {
    fn from(event: v9::MergeCancelRequested) -> Self {
        Event::MergeCancelRequested(event)
    }
}
impl ::std::convert::From<v9::MergeRequested> for Event {
    fn from(event: v9::MergeRequested) -> Self {
        Event::MergeRequested(event)
    }
}
impl ::std::convert::From<v9::MergeStatusChanged> for Event {
    fn from(event: v9::MergeStatusChanged) -> Self {
        Event::MergeStatusChanged(event)
    }
}
impl ::std::convert::From<v9::MoveSigned> for Event {
    fn from(event: v9::MoveSigned) -> Self {
        Event::MoveSigned(event)
    }
}
impl ::std::convert::From<v9::PlaceEnded> for Event {
    fn from(event: v9::PlaceEnded) -> Self {
        Event::V9PlaceEnded(event)
    }
}
impl ::std::convert::From<v9::PlaceLaunched> for Event {
    fn from(event: v9::PlaceLaunched) -> Self {
        Event::V9PlaceLaunched(event)
    }
}
impl ::std::convert::From<v10::AccountChanged> for Event {
    fn from(event: v10::AccountChanged) -> Self {
        Event::AccountChanged(event)
    }
}
impl ::std::convert::From<v10::AgentDialogClosed> for Event {
    fn from(event: v10::AgentDialogClosed) -> Self {
        Event::AgentDialogClosed(event)
    }
}
impl ::std::convert::From<v10::AgentDialogOpened> for Event {
    fn from(event: v10::AgentDialogOpened) -> Self {
        Event::AgentDialogOpened(event)
    }
}
impl ::std::convert::From<v10::AgentOpened> for Event {
    fn from(event: v10::AgentOpened) -> Self {
        Event::AgentOpened(event)
    }
}
impl ::std::convert::From<v10::AgentStarted> for Event {
    fn from(event: v10::AgentStarted) -> Self {
        Event::AgentStarted(event)
    }
}
impl ::std::convert::From<v10::AmendmentKept> for Event {
    fn from(event: v10::AmendmentKept) -> Self {
        Event::AmendmentKept(event)
    }
}
impl ::std::convert::From<v10::AmendmentReceived> for Event {
    fn from(event: v10::AmendmentReceived) -> Self {
        Event::AmendmentReceived(event)
    }
}
impl ::std::convert::From<v10::AnswerReceived> for Event {
    fn from(event: v10::AnswerReceived) -> Self {
        Event::AnswerReceived(event)
    }
}
impl ::std::convert::From<v10::BaseMergeEnded> for Event {
    fn from(event: v10::BaseMergeEnded) -> Self {
        Event::BaseMergeEnded(event)
    }
}
impl ::std::convert::From<v10::BaseMergeQueued> for Event {
    fn from(event: v10::BaseMergeQueued) -> Self {
        Event::BaseMergeQueued(event)
    }
}
impl ::std::convert::From<v10::BaseRevisionChanged> for Event {
    fn from(event: v10::BaseRevisionChanged) -> Self {
        Event::BaseRevisionChanged(event)
    }
}
impl ::std::convert::From<v10::BranchHeadMoved> for Event {
    fn from(event: v10::BranchHeadMoved) -> Self {
        Event::BranchHeadMoved(event)
    }
}
impl ::std::convert::From<v10::CheckoutAdded> for Event {
    fn from(event: v10::CheckoutAdded) -> Self {
        Event::CheckoutAdded(event)
    }
}
impl ::std::convert::From<v10::CheckoutMoveFailed> for Event {
    fn from(event: v10::CheckoutMoveFailed) -> Self {
        Event::CheckoutMoveFailed(event)
    }
}
impl ::std::convert::From<v10::CheckoutMoved> for Event {
    fn from(event: v10::CheckoutMoved) -> Self {
        Event::CheckoutMoved(event)
    }
}
impl ::std::convert::From<v10::ConversationCarryFailed> for Event {
    fn from(event: v10::ConversationCarryFailed) -> Self {
        Event::ConversationCarryFailed(event)
    }
}
impl ::std::convert::From<v10::DecisionAnswered> for Event {
    fn from(event: v10::DecisionAnswered) -> Self {
        Event::DecisionAnswered(event)
    }
}
impl ::std::convert::From<v10::ElaborationCloseRequested> for Event {
    fn from(event: v10::ElaborationCloseRequested) -> Self {
        Event::ElaborationCloseRequested(event)
    }
}
impl ::std::convert::From<v10::ExternalCallFinished> for Event {
    fn from(event: v10::ExternalCallFinished) -> Self {
        Event::ExternalCallFinished(event)
    }
}
impl ::std::convert::From<v10::ExternalCallStarted> for Event {
    fn from(event: v10::ExternalCallStarted) -> Self {
        Event::ExternalCallStarted(event)
    }
}
impl ::std::convert::From<v10::FinishRequested> for Event {
    fn from(event: v10::FinishRequested) -> Self {
        Event::FinishRequested(event)
    }
}
impl ::std::convert::From<v10::FixEnded> for Event {
    fn from(event: v10::FixEnded) -> Self {
        Event::FixEnded(event)
    }
}
impl ::std::convert::From<v10::FixLaunched> for Event {
    fn from(event: v10::FixLaunched) -> Self {
        Event::FixLaunched(event)
    }
}
impl ::std::convert::From<v10::LandingRefused> for Event {
    fn from(event: v10::LandingRefused) -> Self {
        Event::LandingRefused(event)
    }
}
impl ::std::convert::From<v10::LaunchDeclined> for Event {
    fn from(event: v10::LaunchDeclined) -> Self {
        Event::V10LaunchDeclined(event)
    }
}
impl ::std::convert::From<v10::LaunchOffered> for Event {
    fn from(event: v10::LaunchOffered) -> Self {
        Event::V10LaunchOffered(event)
    }
}
impl ::std::convert::From<v10::MemberMessageAnswered> for Event {
    fn from(event: v10::MemberMessageAnswered) -> Self {
        Event::MemberMessageAnswered(event)
    }
}
impl ::std::convert::From<v10::MemberMessageSent> for Event {
    fn from(event: v10::MemberMessageSent) -> Self {
        Event::MemberMessageSent(event)
    }
}
impl ::std::convert::From<v10::MergeForecastChanged> for Event {
    fn from(event: v10::MergeForecastChanged) -> Self {
        Event::MergeForecastChanged(event)
    }
}
impl ::std::convert::From<v10::MoveApplied> for Event {
    fn from(event: v10::MoveApplied) -> Self {
        Event::MoveApplied(event)
    }
}
impl ::std::convert::From<v10::MoveClaimed> for Event {
    fn from(event: v10::MoveClaimed) -> Self {
        Event::MoveClaimed(event)
    }
}
impl ::std::convert::From<v10::MoveMade> for Event {
    fn from(event: v10::MoveMade) -> Self {
        Event::V10MoveMade(event)
    }
}
impl ::std::convert::From<v10::PlaceCleanedUp> for Event {
    fn from(event: v10::PlaceCleanedUp) -> Self {
        Event::PlaceCleanedUp(event)
    }
}
impl ::std::convert::From<v10::PlaceEnded> for Event {
    fn from(event: v10::PlaceEnded) -> Self {
        Event::V10PlaceEnded(event)
    }
}
impl ::std::convert::From<v10::PlaceLaunched> for Event {
    fn from(event: v10::PlaceLaunched) -> Self {
        Event::V10PlaceLaunched(event)
    }
}
impl ::std::convert::From<v10::PlacePriorityChanged> for Event {
    fn from(event: v10::PlacePriorityChanged) -> Self {
        Event::V10PlacePriorityChanged(event)
    }
}
impl ::std::convert::From<v10::PlaceProblemFound> for Event {
    fn from(event: v10::PlaceProblemFound) -> Self {
        Event::PlaceProblemFound(event)
    }
}
impl ::std::convert::From<v10::PlaceStreamChanged> for Event {
    fn from(event: v10::PlaceStreamChanged) -> Self {
        Event::PlaceStreamChanged(event)
    }
}
impl ::std::convert::From<v10::PromptReceived> for Event {
    fn from(event: v10::PromptReceived) -> Self {
        Event::PromptReceived(event)
    }
}
impl ::std::convert::From<v10::PromptSent> for Event {
    fn from(event: v10::PromptSent) -> Self {
        Event::PromptSent(event)
    }
}
impl ::std::convert::From<v10::QuestionAnswered> for Event {
    fn from(event: v10::QuestionAnswered) -> Self {
        Event::V10QuestionAnswered(event)
    }
}
impl ::std::convert::From<v10::QuestionAsked> for Event {
    fn from(event: v10::QuestionAsked) -> Self {
        Event::V10QuestionAsked(event)
    }
}
impl ::std::convert::From<v10::QuestionAskedBack> for Event {
    fn from(event: v10::QuestionAskedBack) -> Self {
        Event::QuestionAskedBack(event)
    }
}
impl ::std::convert::From<v10::RetryRequested> for Event {
    fn from(event: v10::RetryRequested) -> Self {
        Event::RetryRequested(event)
    }
}
impl ::std::convert::From<v10::RoleWakeFailed> for Event {
    fn from(event: v10::RoleWakeFailed) -> Self {
        Event::RoleWakeFailed(event)
    }
}
impl ::std::convert::From<v10::RoleWakeFailureEnded> for Event {
    fn from(event: v10::RoleWakeFailureEnded) -> Self {
        Event::RoleWakeFailureEnded(event)
    }
}
impl ::std::convert::From<v10::SessionClosed> for Event {
    fn from(event: v10::SessionClosed) -> Self {
        Event::SessionClosed(event)
    }
}
impl ::std::convert::From<v10::SessionHibernated> for Event {
    fn from(event: v10::SessionHibernated) -> Self {
        Event::SessionHibernated(event)
    }
}
impl ::std::convert::From<v10::SessionKeptOpen> for Event {
    fn from(event: v10::SessionKeptOpen) -> Self {
        Event::SessionKeptOpen(event)
    }
}
impl ::std::convert::From<v10::SessionResumed> for Event {
    fn from(event: v10::SessionResumed) -> Self {
        Event::SessionResumed(event)
    }
}
impl ::std::convert::From<v10::SessionWentIdle> for Event {
    fn from(event: v10::SessionWentIdle) -> Self {
        Event::SessionWentIdle(event)
    }
}
impl ::std::convert::From<v10::SetupStepFinished> for Event {
    fn from(event: v10::SetupStepFinished) -> Self {
        Event::SetupStepFinished(event)
    }
}
impl ::std::convert::From<v10::StageEnded> for Event {
    fn from(event: v10::StageEnded) -> Self {
        Event::V10StageEnded(event)
    }
}
impl ::std::convert::From<v10::StageEntered> for Event {
    fn from(event: v10::StageEntered) -> Self {
        Event::StageEntered(event)
    }
}
impl ::std::convert::From<v10::StageRecovered> for Event {
    fn from(event: v10::StageRecovered) -> Self {
        Event::StageRecovered(event)
    }
}
impl ::std::convert::From<v10::StageSessionAdded> for Event {
    fn from(event: v10::StageSessionAdded) -> Self {
        Event::StageSessionAdded(event)
    }
}
impl ::std::convert::From<v10::StageStartDelayEnded> for Event {
    fn from(event: v10::StageStartDelayEnded) -> Self {
        Event::StageStartDelayEnded(event)
    }
}
impl ::std::convert::From<v10::StageStartDelayed> for Event {
    fn from(event: v10::StageStartDelayed) -> Self {
        Event::StageStartDelayed(event)
    }
}
impl ::std::convert::From<v10::StageStartRefused> for Event {
    fn from(event: v10::StageStartRefused) -> Self {
        Event::StageStartRefused(event)
    }
}
impl ::std::convert::From<v10::StageStarted> for Event {
    fn from(event: v10::StageStarted) -> Self {
        Event::V10StageStarted(event)
    }
}
impl ::std::convert::From<v10::StageStopped> for Event {
    fn from(event: v10::StageStopped) -> Self {
        Event::StageStopped(event)
    }
}
impl ::std::convert::From<v10::StageStuck> for Event {
    fn from(event: v10::StageStuck) -> Self {
        Event::StageStuck(event)
    }
}
impl ::std::convert::From<v10::StageTimeLimitPassed> for Event {
    fn from(event: v10::StageTimeLimitPassed) -> Self {
        Event::StageTimeLimitPassed(event)
    }
}
impl ::std::convert::From<v10::StartSettingsDiffered> for Event {
    fn from(event: v10::StartSettingsDiffered) -> Self {
        Event::StartSettingsDiffered(event)
    }
}
impl ::std::convert::From<v10::StopRequested> for Event {
    fn from(event: v10::StopRequested) -> Self {
        Event::StopRequested(event)
    }
}
impl ::std::convert::From<v10::SubmissionBlocked> for Event {
    fn from(event: v10::SubmissionBlocked) -> Self {
        Event::SubmissionBlocked(event)
    }
}
impl ::std::convert::From<v10::SubmissionEnded> for Event {
    fn from(event: v10::SubmissionEnded) -> Self {
        Event::SubmissionEnded(event)
    }
}
impl ::std::convert::From<v10::SubmissionQueued> for Event {
    fn from(event: v10::SubmissionQueued) -> Self {
        Event::SubmissionQueued(event)
    }
}
impl ::std::convert::From<v10::TransitionApplied> for Event {
    fn from(event: v10::TransitionApplied) -> Self {
        Event::TransitionApplied(event)
    }
}
impl ::std::convert::From<v10::WaitChanged> for Event {
    fn from(event: v10::WaitChanged) -> Self {
        Event::WaitChanged(event)
    }
}
impl ::std::convert::From<v10::WaitEnded> for Event {
    fn from(event: v10::WaitEnded) -> Self {
        Event::WaitEnded(event)
    }
}
impl ::std::convert::From<v10::WaitOverdue> for Event {
    fn from(event: v10::WaitOverdue) -> Self {
        Event::WaitOverdue(event)
    }
}
impl ::std::convert::From<v10::WaitStarted> for Event {
    fn from(event: v10::WaitStarted) -> Self {
        Event::WaitStarted(event)
    }
}
impl ::std::convert::From<v10::WorkBecameReadyToSubmit> for Event {
    fn from(event: v10::WorkBecameReadyToSubmit) -> Self {
        Event::WorkBecameReadyToSubmit(event)
    }
}
impl ::std::convert::From<v10::WorkSentBack> for Event {
    fn from(event: v10::WorkSentBack) -> Self {
        Event::WorkSentBack(event)
    }
}
impl ::std::convert::From<v10::WorktreeCreated> for Event {
    fn from(event: v10::WorktreeCreated) -> Self {
        Event::WorktreeCreated(event)
    }
}
impl ::std::convert::From<v10::WorktreeRemoved> for Event {
    fn from(event: v10::WorktreeRemoved) -> Self {
        Event::WorktreeRemoved(event)
    }
}
impl Event {
    /// The name `v<N>.<Name>` of each event, by version and then by
    /// name.
    pub const NAMES: &'static [&'static str] = self::NAMES;
    /// The event's name, `v<N>.<Name>`.
    pub fn name(&self) -> &'static str {
        match self {
            Event::LaunchOffered(_) => "v1.LaunchOffered",
            Event::LeaseTaken(_) => "v1.LeaseTaken",
            Event::LiveControlAnswered(_) => "v1.LiveControlAnswered",
            Event::LiveControlAsked(_) => "v1.LiveControlAsked",
            Event::MoveAnswered(_) => "v1.MoveAnswered",
            Event::MoveMade(_) => "v1.MoveMade",
            Event::PlaceEnded(_) => "v1.PlaceEnded",
            Event::PlaceLaunched(_) => "v1.PlaceLaunched",
            Event::QuestionAnswered(_) => "v1.QuestionAnswered",
            Event::QuestionAsked(_) => "v1.QuestionAsked",
            Event::QuestionHeld(_) => "v1.QuestionHeld",
            Event::QuestionHoldEnded(_) => "v1.QuestionHoldEnded",
            Event::QuestionMovesChanged(_) => "v1.QuestionMovesChanged",
            Event::QuestionWordsChanged(_) => "v1.QuestionWordsChanged",
            Event::StageEnded(_) => "v1.StageEnded",
            Event::StageStarted(_) => "v1.StageStarted",
            Event::V2StageEnded(_) => "v2.StageEnded",
            Event::V3PlaceLaunched(_) => "v3.PlaceLaunched",
            Event::PlacePriorityChanged(_) => "v3.PlacePriorityChanged",
            Event::RoomWaitBegan(_) => "v3.RoomWaitBegan",
            Event::RoomWaitEnded(_) => "v3.RoomWaitEnded",
            Event::Confirmation(_) => "v4.Confirmation",
            Event::Delivery(_) => "v4.Delivery",
            Event::Handover(_) => "v4.Handover",
            Event::Known(_) => "v4.Known",
            Event::LaunchDeclined(_) => "v5.LaunchDeclined",
            Event::ReadingTaken(_) => "v6.ReadingTaken",
            Event::V7LaunchOffered(_) => "v7.LaunchOffered",
            Event::V8StageStarted(_) => "v8.StageStarted",
            Event::V9Confirmation(_) => "v9.Confirmation",
            Event::V9Delivery(_) => "v9.Delivery",
            Event::V9Handover(_) => "v9.Handover",
            Event::V9Known(_) => "v9.Known",
            Event::V9LaunchOffered(_) => "v9.LaunchOffered",
            Event::MergeCancelRequested(_) => "v9.MergeCancelRequested",
            Event::MergeRequested(_) => "v9.MergeRequested",
            Event::MergeStatusChanged(_) => "v9.MergeStatusChanged",
            Event::MoveSigned(_) => "v9.MoveSigned",
            Event::V9PlaceEnded(_) => "v9.PlaceEnded",
            Event::V9PlaceLaunched(_) => "v9.PlaceLaunched",
            Event::AccountChanged(_) => "v10.AccountChanged",
            Event::AgentDialogClosed(_) => "v10.AgentDialogClosed",
            Event::AgentDialogOpened(_) => "v10.AgentDialogOpened",
            Event::AgentOpened(_) => "v10.AgentOpened",
            Event::AgentStarted(_) => "v10.AgentStarted",
            Event::AmendmentKept(_) => "v10.AmendmentKept",
            Event::AmendmentReceived(_) => "v10.AmendmentReceived",
            Event::AnswerReceived(_) => "v10.AnswerReceived",
            Event::BaseMergeEnded(_) => "v10.BaseMergeEnded",
            Event::BaseMergeQueued(_) => "v10.BaseMergeQueued",
            Event::BaseRevisionChanged(_) => "v10.BaseRevisionChanged",
            Event::BranchHeadMoved(_) => "v10.BranchHeadMoved",
            Event::CheckoutAdded(_) => "v10.CheckoutAdded",
            Event::CheckoutMoveFailed(_) => "v10.CheckoutMoveFailed",
            Event::CheckoutMoved(_) => "v10.CheckoutMoved",
            Event::ConversationCarryFailed(_) => "v10.ConversationCarryFailed",
            Event::DecisionAnswered(_) => "v10.DecisionAnswered",
            Event::ElaborationCloseRequested(_) => "v10.ElaborationCloseRequested",
            Event::ExternalCallFinished(_) => "v10.ExternalCallFinished",
            Event::ExternalCallStarted(_) => "v10.ExternalCallStarted",
            Event::FinishRequested(_) => "v10.FinishRequested",
            Event::FixEnded(_) => "v10.FixEnded",
            Event::FixLaunched(_) => "v10.FixLaunched",
            Event::LandingRefused(_) => "v10.LandingRefused",
            Event::V10LaunchDeclined(_) => "v10.LaunchDeclined",
            Event::V10LaunchOffered(_) => "v10.LaunchOffered",
            Event::MemberMessageAnswered(_) => "v10.MemberMessageAnswered",
            Event::MemberMessageSent(_) => "v10.MemberMessageSent",
            Event::MergeForecastChanged(_) => "v10.MergeForecastChanged",
            Event::MoveApplied(_) => "v10.MoveApplied",
            Event::MoveClaimed(_) => "v10.MoveClaimed",
            Event::V10MoveMade(_) => "v10.MoveMade",
            Event::PlaceCleanedUp(_) => "v10.PlaceCleanedUp",
            Event::V10PlaceEnded(_) => "v10.PlaceEnded",
            Event::V10PlaceLaunched(_) => "v10.PlaceLaunched",
            Event::V10PlacePriorityChanged(_) => "v10.PlacePriorityChanged",
            Event::PlaceProblemFound(_) => "v10.PlaceProblemFound",
            Event::PlaceStreamChanged(_) => "v10.PlaceStreamChanged",
            Event::PromptReceived(_) => "v10.PromptReceived",
            Event::PromptSent(_) => "v10.PromptSent",
            Event::V10QuestionAnswered(_) => "v10.QuestionAnswered",
            Event::V10QuestionAsked(_) => "v10.QuestionAsked",
            Event::QuestionAskedBack(_) => "v10.QuestionAskedBack",
            Event::RetryRequested(_) => "v10.RetryRequested",
            Event::RoleWakeFailed(_) => "v10.RoleWakeFailed",
            Event::RoleWakeFailureEnded(_) => "v10.RoleWakeFailureEnded",
            Event::SessionClosed(_) => "v10.SessionClosed",
            Event::SessionHibernated(_) => "v10.SessionHibernated",
            Event::SessionKeptOpen(_) => "v10.SessionKeptOpen",
            Event::SessionResumed(_) => "v10.SessionResumed",
            Event::SessionWentIdle(_) => "v10.SessionWentIdle",
            Event::SetupStepFinished(_) => "v10.SetupStepFinished",
            Event::V10StageEnded(_) => "v10.StageEnded",
            Event::StageEntered(_) => "v10.StageEntered",
            Event::StageRecovered(_) => "v10.StageRecovered",
            Event::StageSessionAdded(_) => "v10.StageSessionAdded",
            Event::StageStartDelayEnded(_) => "v10.StageStartDelayEnded",
            Event::StageStartDelayed(_) => "v10.StageStartDelayed",
            Event::StageStartRefused(_) => "v10.StageStartRefused",
            Event::V10StageStarted(_) => "v10.StageStarted",
            Event::StageStopped(_) => "v10.StageStopped",
            Event::StageStuck(_) => "v10.StageStuck",
            Event::StageTimeLimitPassed(_) => "v10.StageTimeLimitPassed",
            Event::StartSettingsDiffered(_) => "v10.StartSettingsDiffered",
            Event::StopRequested(_) => "v10.StopRequested",
            Event::SubmissionBlocked(_) => "v10.SubmissionBlocked",
            Event::SubmissionEnded(_) => "v10.SubmissionEnded",
            Event::SubmissionQueued(_) => "v10.SubmissionQueued",
            Event::TransitionApplied(_) => "v10.TransitionApplied",
            Event::WaitChanged(_) => "v10.WaitChanged",
            Event::WaitEnded(_) => "v10.WaitEnded",
            Event::WaitOverdue(_) => "v10.WaitOverdue",
            Event::WaitStarted(_) => "v10.WaitStarted",
            Event::WorkBecameReadyToSubmit(_) => "v10.WorkBecameReadyToSubmit",
            Event::WorkSentBack(_) => "v10.WorkSentBack",
            Event::WorktreeCreated(_) => "v10.WorktreeCreated",
            Event::WorktreeRemoved(_) => "v10.WorktreeRemoved",
        }
    }
    /// The number of the event's version.
    pub fn version(&self) -> u32 {
        match self {
            Event::LaunchOffered(_) => 1,
            Event::LeaseTaken(_) => 1,
            Event::LiveControlAnswered(_) => 1,
            Event::LiveControlAsked(_) => 1,
            Event::MoveAnswered(_) => 1,
            Event::MoveMade(_) => 1,
            Event::PlaceEnded(_) => 1,
            Event::PlaceLaunched(_) => 1,
            Event::QuestionAnswered(_) => 1,
            Event::QuestionAsked(_) => 1,
            Event::QuestionHeld(_) => 1,
            Event::QuestionHoldEnded(_) => 1,
            Event::QuestionMovesChanged(_) => 1,
            Event::QuestionWordsChanged(_) => 1,
            Event::StageEnded(_) => 1,
            Event::StageStarted(_) => 1,
            Event::V2StageEnded(_) => 2,
            Event::V3PlaceLaunched(_) => 3,
            Event::PlacePriorityChanged(_) => 3,
            Event::RoomWaitBegan(_) => 3,
            Event::RoomWaitEnded(_) => 3,
            Event::Confirmation(_) => 4,
            Event::Delivery(_) => 4,
            Event::Handover(_) => 4,
            Event::Known(_) => 4,
            Event::LaunchDeclined(_) => 5,
            Event::ReadingTaken(_) => 6,
            Event::V7LaunchOffered(_) => 7,
            Event::V8StageStarted(_) => 8,
            Event::V9Confirmation(_) => 9,
            Event::V9Delivery(_) => 9,
            Event::V9Handover(_) => 9,
            Event::V9Known(_) => 9,
            Event::V9LaunchOffered(_) => 9,
            Event::MergeCancelRequested(_) => 9,
            Event::MergeRequested(_) => 9,
            Event::MergeStatusChanged(_) => 9,
            Event::MoveSigned(_) => 9,
            Event::V9PlaceEnded(_) => 9,
            Event::V9PlaceLaunched(_) => 9,
            Event::AccountChanged(_) => 10,
            Event::AgentDialogClosed(_) => 10,
            Event::AgentDialogOpened(_) => 10,
            Event::AgentOpened(_) => 10,
            Event::AgentStarted(_) => 10,
            Event::AmendmentKept(_) => 10,
            Event::AmendmentReceived(_) => 10,
            Event::AnswerReceived(_) => 10,
            Event::BaseMergeEnded(_) => 10,
            Event::BaseMergeQueued(_) => 10,
            Event::BaseRevisionChanged(_) => 10,
            Event::BranchHeadMoved(_) => 10,
            Event::CheckoutAdded(_) => 10,
            Event::CheckoutMoveFailed(_) => 10,
            Event::CheckoutMoved(_) => 10,
            Event::ConversationCarryFailed(_) => 10,
            Event::DecisionAnswered(_) => 10,
            Event::ElaborationCloseRequested(_) => 10,
            Event::ExternalCallFinished(_) => 10,
            Event::ExternalCallStarted(_) => 10,
            Event::FinishRequested(_) => 10,
            Event::FixEnded(_) => 10,
            Event::FixLaunched(_) => 10,
            Event::LandingRefused(_) => 10,
            Event::V10LaunchDeclined(_) => 10,
            Event::V10LaunchOffered(_) => 10,
            Event::MemberMessageAnswered(_) => 10,
            Event::MemberMessageSent(_) => 10,
            Event::MergeForecastChanged(_) => 10,
            Event::MoveApplied(_) => 10,
            Event::MoveClaimed(_) => 10,
            Event::V10MoveMade(_) => 10,
            Event::PlaceCleanedUp(_) => 10,
            Event::V10PlaceEnded(_) => 10,
            Event::V10PlaceLaunched(_) => 10,
            Event::V10PlacePriorityChanged(_) => 10,
            Event::PlaceProblemFound(_) => 10,
            Event::PlaceStreamChanged(_) => 10,
            Event::PromptReceived(_) => 10,
            Event::PromptSent(_) => 10,
            Event::V10QuestionAnswered(_) => 10,
            Event::V10QuestionAsked(_) => 10,
            Event::QuestionAskedBack(_) => 10,
            Event::RetryRequested(_) => 10,
            Event::RoleWakeFailed(_) => 10,
            Event::RoleWakeFailureEnded(_) => 10,
            Event::SessionClosed(_) => 10,
            Event::SessionHibernated(_) => 10,
            Event::SessionKeptOpen(_) => 10,
            Event::SessionResumed(_) => 10,
            Event::SessionWentIdle(_) => 10,
            Event::SetupStepFinished(_) => 10,
            Event::V10StageEnded(_) => 10,
            Event::StageEntered(_) => 10,
            Event::StageRecovered(_) => 10,
            Event::StageSessionAdded(_) => 10,
            Event::StageStartDelayEnded(_) => 10,
            Event::StageStartDelayed(_) => 10,
            Event::StageStartRefused(_) => 10,
            Event::V10StageStarted(_) => 10,
            Event::StageStopped(_) => 10,
            Event::StageStuck(_) => 10,
            Event::StageTimeLimitPassed(_) => 10,
            Event::StartSettingsDiffered(_) => 10,
            Event::StopRequested(_) => 10,
            Event::SubmissionBlocked(_) => 10,
            Event::SubmissionEnded(_) => 10,
            Event::SubmissionQueued(_) => 10,
            Event::TransitionApplied(_) => 10,
            Event::WaitChanged(_) => 10,
            Event::WaitEnded(_) => 10,
            Event::WaitOverdue(_) => 10,
            Event::WaitStarted(_) => 10,
            Event::WorkBecameReadyToSubmit(_) => 10,
            Event::WorkSentBack(_) => 10,
            Event::WorktreeCreated(_) => 10,
            Event::WorktreeRemoved(_) => 10,
        }
    }
    /// The event's arguments, the JSON its type writes: null where
    /// its type could not write it, which its check refuses.
    pub fn args(&self) -> ::serde_json::Value {
        let written = match self {
            Event::LaunchOffered(event) => ::serde_json::to_value(event),
            Event::LeaseTaken(event) => ::serde_json::to_value(event),
            Event::LiveControlAnswered(event) => ::serde_json::to_value(event),
            Event::LiveControlAsked(event) => ::serde_json::to_value(event),
            Event::MoveAnswered(event) => ::serde_json::to_value(event),
            Event::MoveMade(event) => ::serde_json::to_value(event),
            Event::PlaceEnded(event) => ::serde_json::to_value(event),
            Event::PlaceLaunched(event) => ::serde_json::to_value(event),
            Event::QuestionAnswered(event) => ::serde_json::to_value(event),
            Event::QuestionAsked(event) => ::serde_json::to_value(event),
            Event::QuestionHeld(event) => ::serde_json::to_value(event),
            Event::QuestionHoldEnded(event) => ::serde_json::to_value(event),
            Event::QuestionMovesChanged(event) => ::serde_json::to_value(event),
            Event::QuestionWordsChanged(event) => ::serde_json::to_value(event),
            Event::StageEnded(event) => ::serde_json::to_value(event),
            Event::StageStarted(event) => ::serde_json::to_value(event),
            Event::V2StageEnded(event) => ::serde_json::to_value(event),
            Event::V3PlaceLaunched(event) => ::serde_json::to_value(event),
            Event::PlacePriorityChanged(event) => ::serde_json::to_value(event),
            Event::RoomWaitBegan(event) => ::serde_json::to_value(event),
            Event::RoomWaitEnded(event) => ::serde_json::to_value(event),
            Event::Confirmation(event) => ::serde_json::to_value(event),
            Event::Delivery(event) => ::serde_json::to_value(event),
            Event::Handover(event) => ::serde_json::to_value(event),
            Event::Known(event) => ::serde_json::to_value(event),
            Event::LaunchDeclined(event) => ::serde_json::to_value(event),
            Event::ReadingTaken(event) => ::serde_json::to_value(event),
            Event::V7LaunchOffered(event) => ::serde_json::to_value(event),
            Event::V8StageStarted(event) => ::serde_json::to_value(event),
            Event::V9Confirmation(event) => ::serde_json::to_value(event),
            Event::V9Delivery(event) => ::serde_json::to_value(event),
            Event::V9Handover(event) => ::serde_json::to_value(event),
            Event::V9Known(event) => ::serde_json::to_value(event),
            Event::V9LaunchOffered(event) => ::serde_json::to_value(event),
            Event::MergeCancelRequested(event) => ::serde_json::to_value(event),
            Event::MergeRequested(event) => ::serde_json::to_value(event),
            Event::MergeStatusChanged(event) => ::serde_json::to_value(event),
            Event::MoveSigned(event) => ::serde_json::to_value(event),
            Event::V9PlaceEnded(event) => ::serde_json::to_value(event),
            Event::V9PlaceLaunched(event) => ::serde_json::to_value(event),
            Event::AccountChanged(event) => ::serde_json::to_value(event),
            Event::AgentDialogClosed(event) => ::serde_json::to_value(event),
            Event::AgentDialogOpened(event) => ::serde_json::to_value(event),
            Event::AgentOpened(event) => ::serde_json::to_value(event),
            Event::AgentStarted(event) => ::serde_json::to_value(event),
            Event::AmendmentKept(event) => ::serde_json::to_value(event),
            Event::AmendmentReceived(event) => ::serde_json::to_value(event),
            Event::AnswerReceived(event) => ::serde_json::to_value(event),
            Event::BaseMergeEnded(event) => ::serde_json::to_value(event),
            Event::BaseMergeQueued(event) => ::serde_json::to_value(event),
            Event::BaseRevisionChanged(event) => ::serde_json::to_value(event),
            Event::BranchHeadMoved(event) => ::serde_json::to_value(event),
            Event::CheckoutAdded(event) => ::serde_json::to_value(event),
            Event::CheckoutMoveFailed(event) => ::serde_json::to_value(event),
            Event::CheckoutMoved(event) => ::serde_json::to_value(event),
            Event::ConversationCarryFailed(event) => ::serde_json::to_value(event),
            Event::DecisionAnswered(event) => ::serde_json::to_value(event),
            Event::ElaborationCloseRequested(event) => ::serde_json::to_value(event),
            Event::ExternalCallFinished(event) => ::serde_json::to_value(event),
            Event::ExternalCallStarted(event) => ::serde_json::to_value(event),
            Event::FinishRequested(event) => ::serde_json::to_value(event),
            Event::FixEnded(event) => ::serde_json::to_value(event),
            Event::FixLaunched(event) => ::serde_json::to_value(event),
            Event::LandingRefused(event) => ::serde_json::to_value(event),
            Event::V10LaunchDeclined(event) => ::serde_json::to_value(event),
            Event::V10LaunchOffered(event) => ::serde_json::to_value(event),
            Event::MemberMessageAnswered(event) => ::serde_json::to_value(event),
            Event::MemberMessageSent(event) => ::serde_json::to_value(event),
            Event::MergeForecastChanged(event) => ::serde_json::to_value(event),
            Event::MoveApplied(event) => ::serde_json::to_value(event),
            Event::MoveClaimed(event) => ::serde_json::to_value(event),
            Event::V10MoveMade(event) => ::serde_json::to_value(event),
            Event::PlaceCleanedUp(event) => ::serde_json::to_value(event),
            Event::V10PlaceEnded(event) => ::serde_json::to_value(event),
            Event::V10PlaceLaunched(event) => ::serde_json::to_value(event),
            Event::V10PlacePriorityChanged(event) => ::serde_json::to_value(event),
            Event::PlaceProblemFound(event) => ::serde_json::to_value(event),
            Event::PlaceStreamChanged(event) => ::serde_json::to_value(event),
            Event::PromptReceived(event) => ::serde_json::to_value(event),
            Event::PromptSent(event) => ::serde_json::to_value(event),
            Event::V10QuestionAnswered(event) => ::serde_json::to_value(event),
            Event::V10QuestionAsked(event) => ::serde_json::to_value(event),
            Event::QuestionAskedBack(event) => ::serde_json::to_value(event),
            Event::RetryRequested(event) => ::serde_json::to_value(event),
            Event::RoleWakeFailed(event) => ::serde_json::to_value(event),
            Event::RoleWakeFailureEnded(event) => ::serde_json::to_value(event),
            Event::SessionClosed(event) => ::serde_json::to_value(event),
            Event::SessionHibernated(event) => ::serde_json::to_value(event),
            Event::SessionKeptOpen(event) => ::serde_json::to_value(event),
            Event::SessionResumed(event) => ::serde_json::to_value(event),
            Event::SessionWentIdle(event) => ::serde_json::to_value(event),
            Event::SetupStepFinished(event) => ::serde_json::to_value(event),
            Event::V10StageEnded(event) => ::serde_json::to_value(event),
            Event::StageEntered(event) => ::serde_json::to_value(event),
            Event::StageRecovered(event) => ::serde_json::to_value(event),
            Event::StageSessionAdded(event) => ::serde_json::to_value(event),
            Event::StageStartDelayEnded(event) => ::serde_json::to_value(event),
            Event::StageStartDelayed(event) => ::serde_json::to_value(event),
            Event::StageStartRefused(event) => ::serde_json::to_value(event),
            Event::V10StageStarted(event) => ::serde_json::to_value(event),
            Event::StageStopped(event) => ::serde_json::to_value(event),
            Event::StageStuck(event) => ::serde_json::to_value(event),
            Event::StageTimeLimitPassed(event) => ::serde_json::to_value(event),
            Event::StartSettingsDiffered(event) => ::serde_json::to_value(event),
            Event::StopRequested(event) => ::serde_json::to_value(event),
            Event::SubmissionBlocked(event) => ::serde_json::to_value(event),
            Event::SubmissionEnded(event) => ::serde_json::to_value(event),
            Event::SubmissionQueued(event) => ::serde_json::to_value(event),
            Event::TransitionApplied(event) => ::serde_json::to_value(event),
            Event::WaitChanged(event) => ::serde_json::to_value(event),
            Event::WaitEnded(event) => ::serde_json::to_value(event),
            Event::WaitOverdue(event) => ::serde_json::to_value(event),
            Event::WaitStarted(event) => ::serde_json::to_value(event),
            Event::WorkBecameReadyToSubmit(event) => ::serde_json::to_value(event),
            Event::WorkSentBack(event) => ::serde_json::to_value(event),
            Event::WorktreeCreated(event) => ::serde_json::to_value(event),
            Event::WorktreeRemoved(event) => ::serde_json::to_value(event),
        };
        written.unwrap_or(::serde_json::Value::Null)
    }
    /// Holds the event's arguments to its version. A writer makes its
    /// event from JSON with `write`, which refuses a property that the
    /// version lacks and names its place. It builds a checker for
    /// this one event: for many events, call `check_by`.
    pub fn check(&self) -> ::std::result::Result<(), ::weir_instance::Refused> {
        self::check(self.name(), &self.args())
    }
    /// `check`, by the checker of the event's name that `checkers`
    /// hold.
    pub fn check_by(
        &self,
        checkers: &(impl ::weir_instance::Checkers + ?Sized),
    ) -> ::std::result::Result<(), ::weir_instance::Refused> {
        checkers.checker(self.name())?.check(&self.args())
    }
    /// Reads the event of `name`, which a store gave, from its
    /// arguments: leaves out each property that the event's version
    /// lacks, at any depth, and holds the rest to the version. A
    /// name of no event is refused, and so are arguments whose rest
    /// the check refuses, as it refuses it. A writer makes its event
    /// with `write`, which refuses a property that this read would
    /// leave out. It builds a checker for this one event: for many
    /// events, call `read_by`.
    pub fn read(
        name: &str,
        args: ::serde_json::Value,
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        let args = ::weir_instance::read(SCHEMA, name, args)?;
        Event::typed(name, args)
    }
    /// `read`, by the checker of `name` that `checkers` hold.
    pub fn read_by(
        name: &str,
        args: ::serde_json::Value,
        checkers: &(impl ::weir_instance::Checkers + ?Sized),
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        let args = checkers.checker(name)?.read(args)?;
        Event::typed(name, args)
    }
    /// Makes the event of `name`, which a tool means to write, from
    /// its arguments. It refuses a property that the event's version
    /// lacks, at any depth, naming the place of each, and then what
    /// the check refuses. It writes nothing. It builds a checker for
    /// this one event: for many events, call `write_by`.
    pub fn write(
        name: &str,
        args: ::serde_json::Value,
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        ::weir_instance::write(SCHEMA, name, &args)?;
        Event::typed(name, args)
    }
    /// `write`, by the checker of `name` that `checkers` hold.
    pub fn write_by(
        name: &str,
        args: ::serde_json::Value,
        checkers: &(impl ::weir_instance::Checkers + ?Sized),
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        checkers.checker(name)?.write(&args)?;
        Event::typed(name, args)
    }
    /// The event of `name` from arguments that its version takes.
    fn typed(
        name: &str,
        args: ::serde_json::Value,
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        let unread = || ::weir_instance::Refused::Unread {
            name: name.to_string(),
        };
        match name {
            "v1.LaunchOffered" => {
                ::serde_json::from_value(args)
                    .map(Event::LaunchOffered)
                    .map_err(|_| unread())
            }
            "v1.LeaseTaken" => {
                ::serde_json::from_value(args)
                    .map(Event::LeaseTaken)
                    .map_err(|_| unread())
            }
            "v1.LiveControlAnswered" => {
                ::serde_json::from_value(args)
                    .map(Event::LiveControlAnswered)
                    .map_err(|_| unread())
            }
            "v1.LiveControlAsked" => {
                ::serde_json::from_value(args)
                    .map(Event::LiveControlAsked)
                    .map_err(|_| unread())
            }
            "v1.MoveAnswered" => {
                ::serde_json::from_value(args)
                    .map(Event::MoveAnswered)
                    .map_err(|_| unread())
            }
            "v1.MoveMade" => {
                ::serde_json::from_value(args).map(Event::MoveMade).map_err(|_| unread())
            }
            "v1.PlaceEnded" => {
                ::serde_json::from_value(args)
                    .map(Event::PlaceEnded)
                    .map_err(|_| unread())
            }
            "v1.PlaceLaunched" => {
                ::serde_json::from_value(args)
                    .map(Event::PlaceLaunched)
                    .map_err(|_| unread())
            }
            "v1.QuestionAnswered" => {
                ::serde_json::from_value(args)
                    .map(Event::QuestionAnswered)
                    .map_err(|_| unread())
            }
            "v1.QuestionAsked" => {
                ::serde_json::from_value(args)
                    .map(Event::QuestionAsked)
                    .map_err(|_| unread())
            }
            "v1.QuestionHeld" => {
                ::serde_json::from_value(args)
                    .map(Event::QuestionHeld)
                    .map_err(|_| unread())
            }
            "v1.QuestionHoldEnded" => {
                ::serde_json::from_value(args)
                    .map(Event::QuestionHoldEnded)
                    .map_err(|_| unread())
            }
            "v1.QuestionMovesChanged" => {
                ::serde_json::from_value(args)
                    .map(Event::QuestionMovesChanged)
                    .map_err(|_| unread())
            }
            "v1.QuestionWordsChanged" => {
                ::serde_json::from_value(args)
                    .map(Event::QuestionWordsChanged)
                    .map_err(|_| unread())
            }
            "v1.StageEnded" => {
                ::serde_json::from_value(args)
                    .map(Event::StageEnded)
                    .map_err(|_| unread())
            }
            "v1.StageStarted" => {
                ::serde_json::from_value(args)
                    .map(Event::StageStarted)
                    .map_err(|_| unread())
            }
            "v2.StageEnded" => {
                ::serde_json::from_value(args)
                    .map(Event::V2StageEnded)
                    .map_err(|_| unread())
            }
            "v3.PlaceLaunched" => {
                ::serde_json::from_value(args)
                    .map(Event::V3PlaceLaunched)
                    .map_err(|_| unread())
            }
            "v3.PlacePriorityChanged" => {
                ::serde_json::from_value(args)
                    .map(Event::PlacePriorityChanged)
                    .map_err(|_| unread())
            }
            "v3.RoomWaitBegan" => {
                ::serde_json::from_value(args)
                    .map(Event::RoomWaitBegan)
                    .map_err(|_| unread())
            }
            "v3.RoomWaitEnded" => {
                ::serde_json::from_value(args)
                    .map(Event::RoomWaitEnded)
                    .map_err(|_| unread())
            }
            "v4.Confirmation" => {
                ::serde_json::from_value(args)
                    .map(Event::Confirmation)
                    .map_err(|_| unread())
            }
            "v4.Delivery" => {
                ::serde_json::from_value(args).map(Event::Delivery).map_err(|_| unread())
            }
            "v4.Handover" => {
                ::serde_json::from_value(args).map(Event::Handover).map_err(|_| unread())
            }
            "v4.Known" => {
                ::serde_json::from_value(args).map(Event::Known).map_err(|_| unread())
            }
            "v5.LaunchDeclined" => {
                ::serde_json::from_value(args)
                    .map(Event::LaunchDeclined)
                    .map_err(|_| unread())
            }
            "v6.ReadingTaken" => {
                ::serde_json::from_value(args)
                    .map(Event::ReadingTaken)
                    .map_err(|_| unread())
            }
            "v7.LaunchOffered" => {
                ::serde_json::from_value(args)
                    .map(Event::V7LaunchOffered)
                    .map_err(|_| unread())
            }
            "v8.StageStarted" => {
                ::serde_json::from_value(args)
                    .map(Event::V8StageStarted)
                    .map_err(|_| unread())
            }
            "v9.Confirmation" => {
                ::serde_json::from_value(args)
                    .map(Event::V9Confirmation)
                    .map_err(|_| unread())
            }
            "v9.Delivery" => {
                ::serde_json::from_value(args)
                    .map(Event::V9Delivery)
                    .map_err(|_| unread())
            }
            "v9.Handover" => {
                ::serde_json::from_value(args)
                    .map(Event::V9Handover)
                    .map_err(|_| unread())
            }
            "v9.Known" => {
                ::serde_json::from_value(args).map(Event::V9Known).map_err(|_| unread())
            }
            "v9.LaunchOffered" => {
                ::serde_json::from_value(args)
                    .map(Event::V9LaunchOffered)
                    .map_err(|_| unread())
            }
            "v9.MergeCancelRequested" => {
                ::serde_json::from_value(args)
                    .map(Event::MergeCancelRequested)
                    .map_err(|_| unread())
            }
            "v9.MergeRequested" => {
                ::serde_json::from_value(args)
                    .map(Event::MergeRequested)
                    .map_err(|_| unread())
            }
            "v9.MergeStatusChanged" => {
                ::serde_json::from_value(args)
                    .map(Event::MergeStatusChanged)
                    .map_err(|_| unread())
            }
            "v9.MoveSigned" => {
                ::serde_json::from_value(args)
                    .map(Event::MoveSigned)
                    .map_err(|_| unread())
            }
            "v9.PlaceEnded" => {
                ::serde_json::from_value(args)
                    .map(Event::V9PlaceEnded)
                    .map_err(|_| unread())
            }
            "v9.PlaceLaunched" => {
                ::serde_json::from_value(args)
                    .map(Event::V9PlaceLaunched)
                    .map_err(|_| unread())
            }
            "v10.AccountChanged" => {
                ::serde_json::from_value(args)
                    .map(Event::AccountChanged)
                    .map_err(|_| unread())
            }
            "v10.AgentDialogClosed" => {
                ::serde_json::from_value(args)
                    .map(Event::AgentDialogClosed)
                    .map_err(|_| unread())
            }
            "v10.AgentDialogOpened" => {
                ::serde_json::from_value(args)
                    .map(Event::AgentDialogOpened)
                    .map_err(|_| unread())
            }
            "v10.AgentOpened" => {
                ::serde_json::from_value(args)
                    .map(Event::AgentOpened)
                    .map_err(|_| unread())
            }
            "v10.AgentStarted" => {
                ::serde_json::from_value(args)
                    .map(Event::AgentStarted)
                    .map_err(|_| unread())
            }
            "v10.AmendmentKept" => {
                ::serde_json::from_value(args)
                    .map(Event::AmendmentKept)
                    .map_err(|_| unread())
            }
            "v10.AmendmentReceived" => {
                ::serde_json::from_value(args)
                    .map(Event::AmendmentReceived)
                    .map_err(|_| unread())
            }
            "v10.AnswerReceived" => {
                ::serde_json::from_value(args)
                    .map(Event::AnswerReceived)
                    .map_err(|_| unread())
            }
            "v10.BaseMergeEnded" => {
                ::serde_json::from_value(args)
                    .map(Event::BaseMergeEnded)
                    .map_err(|_| unread())
            }
            "v10.BaseMergeQueued" => {
                ::serde_json::from_value(args)
                    .map(Event::BaseMergeQueued)
                    .map_err(|_| unread())
            }
            "v10.BaseRevisionChanged" => {
                ::serde_json::from_value(args)
                    .map(Event::BaseRevisionChanged)
                    .map_err(|_| unread())
            }
            "v10.BranchHeadMoved" => {
                ::serde_json::from_value(args)
                    .map(Event::BranchHeadMoved)
                    .map_err(|_| unread())
            }
            "v10.CheckoutAdded" => {
                ::serde_json::from_value(args)
                    .map(Event::CheckoutAdded)
                    .map_err(|_| unread())
            }
            "v10.CheckoutMoveFailed" => {
                ::serde_json::from_value(args)
                    .map(Event::CheckoutMoveFailed)
                    .map_err(|_| unread())
            }
            "v10.CheckoutMoved" => {
                ::serde_json::from_value(args)
                    .map(Event::CheckoutMoved)
                    .map_err(|_| unread())
            }
            "v10.ConversationCarryFailed" => {
                ::serde_json::from_value(args)
                    .map(Event::ConversationCarryFailed)
                    .map_err(|_| unread())
            }
            "v10.DecisionAnswered" => {
                ::serde_json::from_value(args)
                    .map(Event::DecisionAnswered)
                    .map_err(|_| unread())
            }
            "v10.ElaborationCloseRequested" => {
                ::serde_json::from_value(args)
                    .map(Event::ElaborationCloseRequested)
                    .map_err(|_| unread())
            }
            "v10.ExternalCallFinished" => {
                ::serde_json::from_value(args)
                    .map(Event::ExternalCallFinished)
                    .map_err(|_| unread())
            }
            "v10.ExternalCallStarted" => {
                ::serde_json::from_value(args)
                    .map(Event::ExternalCallStarted)
                    .map_err(|_| unread())
            }
            "v10.FinishRequested" => {
                ::serde_json::from_value(args)
                    .map(Event::FinishRequested)
                    .map_err(|_| unread())
            }
            "v10.FixEnded" => {
                ::serde_json::from_value(args).map(Event::FixEnded).map_err(|_| unread())
            }
            "v10.FixLaunched" => {
                ::serde_json::from_value(args)
                    .map(Event::FixLaunched)
                    .map_err(|_| unread())
            }
            "v10.LandingRefused" => {
                ::serde_json::from_value(args)
                    .map(Event::LandingRefused)
                    .map_err(|_| unread())
            }
            "v10.LaunchDeclined" => {
                ::serde_json::from_value(args)
                    .map(Event::V10LaunchDeclined)
                    .map_err(|_| unread())
            }
            "v10.LaunchOffered" => {
                ::serde_json::from_value(args)
                    .map(Event::V10LaunchOffered)
                    .map_err(|_| unread())
            }
            "v10.MemberMessageAnswered" => {
                ::serde_json::from_value(args)
                    .map(Event::MemberMessageAnswered)
                    .map_err(|_| unread())
            }
            "v10.MemberMessageSent" => {
                ::serde_json::from_value(args)
                    .map(Event::MemberMessageSent)
                    .map_err(|_| unread())
            }
            "v10.MergeForecastChanged" => {
                ::serde_json::from_value(args)
                    .map(Event::MergeForecastChanged)
                    .map_err(|_| unread())
            }
            "v10.MoveApplied" => {
                ::serde_json::from_value(args)
                    .map(Event::MoveApplied)
                    .map_err(|_| unread())
            }
            "v10.MoveClaimed" => {
                ::serde_json::from_value(args)
                    .map(Event::MoveClaimed)
                    .map_err(|_| unread())
            }
            "v10.MoveMade" => {
                ::serde_json::from_value(args)
                    .map(Event::V10MoveMade)
                    .map_err(|_| unread())
            }
            "v10.PlaceCleanedUp" => {
                ::serde_json::from_value(args)
                    .map(Event::PlaceCleanedUp)
                    .map_err(|_| unread())
            }
            "v10.PlaceEnded" => {
                ::serde_json::from_value(args)
                    .map(Event::V10PlaceEnded)
                    .map_err(|_| unread())
            }
            "v10.PlaceLaunched" => {
                ::serde_json::from_value(args)
                    .map(Event::V10PlaceLaunched)
                    .map_err(|_| unread())
            }
            "v10.PlacePriorityChanged" => {
                ::serde_json::from_value(args)
                    .map(Event::V10PlacePriorityChanged)
                    .map_err(|_| unread())
            }
            "v10.PlaceProblemFound" => {
                ::serde_json::from_value(args)
                    .map(Event::PlaceProblemFound)
                    .map_err(|_| unread())
            }
            "v10.PlaceStreamChanged" => {
                ::serde_json::from_value(args)
                    .map(Event::PlaceStreamChanged)
                    .map_err(|_| unread())
            }
            "v10.PromptReceived" => {
                ::serde_json::from_value(args)
                    .map(Event::PromptReceived)
                    .map_err(|_| unread())
            }
            "v10.PromptSent" => {
                ::serde_json::from_value(args)
                    .map(Event::PromptSent)
                    .map_err(|_| unread())
            }
            "v10.QuestionAnswered" => {
                ::serde_json::from_value(args)
                    .map(Event::V10QuestionAnswered)
                    .map_err(|_| unread())
            }
            "v10.QuestionAsked" => {
                ::serde_json::from_value(args)
                    .map(Event::V10QuestionAsked)
                    .map_err(|_| unread())
            }
            "v10.QuestionAskedBack" => {
                ::serde_json::from_value(args)
                    .map(Event::QuestionAskedBack)
                    .map_err(|_| unread())
            }
            "v10.RetryRequested" => {
                ::serde_json::from_value(args)
                    .map(Event::RetryRequested)
                    .map_err(|_| unread())
            }
            "v10.RoleWakeFailed" => {
                ::serde_json::from_value(args)
                    .map(Event::RoleWakeFailed)
                    .map_err(|_| unread())
            }
            "v10.RoleWakeFailureEnded" => {
                ::serde_json::from_value(args)
                    .map(Event::RoleWakeFailureEnded)
                    .map_err(|_| unread())
            }
            "v10.SessionClosed" => {
                ::serde_json::from_value(args)
                    .map(Event::SessionClosed)
                    .map_err(|_| unread())
            }
            "v10.SessionHibernated" => {
                ::serde_json::from_value(args)
                    .map(Event::SessionHibernated)
                    .map_err(|_| unread())
            }
            "v10.SessionKeptOpen" => {
                ::serde_json::from_value(args)
                    .map(Event::SessionKeptOpen)
                    .map_err(|_| unread())
            }
            "v10.SessionResumed" => {
                ::serde_json::from_value(args)
                    .map(Event::SessionResumed)
                    .map_err(|_| unread())
            }
            "v10.SessionWentIdle" => {
                ::serde_json::from_value(args)
                    .map(Event::SessionWentIdle)
                    .map_err(|_| unread())
            }
            "v10.SetupStepFinished" => {
                ::serde_json::from_value(args)
                    .map(Event::SetupStepFinished)
                    .map_err(|_| unread())
            }
            "v10.StageEnded" => {
                ::serde_json::from_value(args)
                    .map(Event::V10StageEnded)
                    .map_err(|_| unread())
            }
            "v10.StageEntered" => {
                ::serde_json::from_value(args)
                    .map(Event::StageEntered)
                    .map_err(|_| unread())
            }
            "v10.StageRecovered" => {
                ::serde_json::from_value(args)
                    .map(Event::StageRecovered)
                    .map_err(|_| unread())
            }
            "v10.StageSessionAdded" => {
                ::serde_json::from_value(args)
                    .map(Event::StageSessionAdded)
                    .map_err(|_| unread())
            }
            "v10.StageStartDelayEnded" => {
                ::serde_json::from_value(args)
                    .map(Event::StageStartDelayEnded)
                    .map_err(|_| unread())
            }
            "v10.StageStartDelayed" => {
                ::serde_json::from_value(args)
                    .map(Event::StageStartDelayed)
                    .map_err(|_| unread())
            }
            "v10.StageStartRefused" => {
                ::serde_json::from_value(args)
                    .map(Event::StageStartRefused)
                    .map_err(|_| unread())
            }
            "v10.StageStarted" => {
                ::serde_json::from_value(args)
                    .map(Event::V10StageStarted)
                    .map_err(|_| unread())
            }
            "v10.StageStopped" => {
                ::serde_json::from_value(args)
                    .map(Event::StageStopped)
                    .map_err(|_| unread())
            }
            "v10.StageStuck" => {
                ::serde_json::from_value(args)
                    .map(Event::StageStuck)
                    .map_err(|_| unread())
            }
            "v10.StageTimeLimitPassed" => {
                ::serde_json::from_value(args)
                    .map(Event::StageTimeLimitPassed)
                    .map_err(|_| unread())
            }
            "v10.StartSettingsDiffered" => {
                ::serde_json::from_value(args)
                    .map(Event::StartSettingsDiffered)
                    .map_err(|_| unread())
            }
            "v10.StopRequested" => {
                ::serde_json::from_value(args)
                    .map(Event::StopRequested)
                    .map_err(|_| unread())
            }
            "v10.SubmissionBlocked" => {
                ::serde_json::from_value(args)
                    .map(Event::SubmissionBlocked)
                    .map_err(|_| unread())
            }
            "v10.SubmissionEnded" => {
                ::serde_json::from_value(args)
                    .map(Event::SubmissionEnded)
                    .map_err(|_| unread())
            }
            "v10.SubmissionQueued" => {
                ::serde_json::from_value(args)
                    .map(Event::SubmissionQueued)
                    .map_err(|_| unread())
            }
            "v10.TransitionApplied" => {
                ::serde_json::from_value(args)
                    .map(Event::TransitionApplied)
                    .map_err(|_| unread())
            }
            "v10.WaitChanged" => {
                ::serde_json::from_value(args)
                    .map(Event::WaitChanged)
                    .map_err(|_| unread())
            }
            "v10.WaitEnded" => {
                ::serde_json::from_value(args)
                    .map(Event::WaitEnded)
                    .map_err(|_| unread())
            }
            "v10.WaitOverdue" => {
                ::serde_json::from_value(args)
                    .map(Event::WaitOverdue)
                    .map_err(|_| unread())
            }
            "v10.WaitStarted" => {
                ::serde_json::from_value(args)
                    .map(Event::WaitStarted)
                    .map_err(|_| unread())
            }
            "v10.WorkBecameReadyToSubmit" => {
                ::serde_json::from_value(args)
                    .map(Event::WorkBecameReadyToSubmit)
                    .map_err(|_| unread())
            }
            "v10.WorkSentBack" => {
                ::serde_json::from_value(args)
                    .map(Event::WorkSentBack)
                    .map_err(|_| unread())
            }
            "v10.WorktreeCreated" => {
                ::serde_json::from_value(args)
                    .map(Event::WorktreeCreated)
                    .map_err(|_| unread())
            }
            "v10.WorktreeRemoved" => {
                ::serde_json::from_value(args)
                    .map(Event::WorktreeRemoved)
                    .map_err(|_| unread())
            }
            _ => {
                Err(::weir_instance::Refused::Unknown {
                    name: name.to_string(),
                })
            }
        }
    }
    /// LiveStore's input of the event, only once it passes its check.
    /// It builds a checker for this one event: for many events, call
    /// `input_by`.
    pub fn input(
        &self,
    ) -> ::std::result::Result<
        ::livestore_schema::EventInput,
        ::weir_instance::Refused,
    > {
        self.check()?;
        Ok(self.unchecked())
    }
    /// `input`, by the checker of the event's name that `checkers`
    /// hold.
    pub fn input_by(
        &self,
        checkers: &(impl ::weir_instance::Checkers + ?Sized),
    ) -> ::std::result::Result<
        ::livestore_schema::EventInput,
        ::weir_instance::Refused,
    > {
        self.check_by(checkers)?;
        Ok(self.unchecked())
    }
    /// LiveStore's input of the event, which passed its check.
    fn unchecked(&self) -> ::livestore_schema::EventInput {
        match self {
            Event::LaunchOffered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::LeaseTaken(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::LiveControlAnswered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::LiveControlAsked(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::MoveAnswered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::MoveMade(event) => ::livestore_schema::EventInput::from(event.clone()),
            Event::PlaceEnded(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::PlaceLaunched(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::QuestionAnswered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::QuestionAsked(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::QuestionHeld(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::QuestionHoldEnded(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::QuestionMovesChanged(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::QuestionWordsChanged(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::StageEnded(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::StageStarted(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V2StageEnded(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V3PlaceLaunched(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::PlacePriorityChanged(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::RoomWaitBegan(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::RoomWaitEnded(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::Confirmation(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::Delivery(event) => ::livestore_schema::EventInput::from(event.clone()),
            Event::Handover(event) => ::livestore_schema::EventInput::from(event.clone()),
            Event::Known(event) => ::livestore_schema::EventInput::from(event.clone()),
            Event::LaunchDeclined(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::ReadingTaken(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V7LaunchOffered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V8StageStarted(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V9Confirmation(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V9Delivery(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V9Handover(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V9Known(event) => ::livestore_schema::EventInput::from(event.clone()),
            Event::V9LaunchOffered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::MergeCancelRequested(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::MergeRequested(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::MergeStatusChanged(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::MoveSigned(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V9PlaceEnded(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V9PlaceLaunched(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::AccountChanged(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::AgentDialogClosed(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::AgentDialogOpened(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::AgentOpened(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::AgentStarted(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::AmendmentKept(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::AmendmentReceived(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::AnswerReceived(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::BaseMergeEnded(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::BaseMergeQueued(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::BaseRevisionChanged(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::BranchHeadMoved(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::CheckoutAdded(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::CheckoutMoveFailed(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::CheckoutMoved(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::ConversationCarryFailed(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::DecisionAnswered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::ElaborationCloseRequested(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::ExternalCallFinished(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::ExternalCallStarted(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::FinishRequested(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::FixEnded(event) => ::livestore_schema::EventInput::from(event.clone()),
            Event::FixLaunched(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::LandingRefused(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V10LaunchDeclined(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V10LaunchOffered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::MemberMessageAnswered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::MemberMessageSent(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::MergeForecastChanged(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::MoveApplied(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::MoveClaimed(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V10MoveMade(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::PlaceCleanedUp(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V10PlaceEnded(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V10PlaceLaunched(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V10PlacePriorityChanged(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::PlaceProblemFound(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::PlaceStreamChanged(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::PromptReceived(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::PromptSent(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V10QuestionAnswered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V10QuestionAsked(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::QuestionAskedBack(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::RetryRequested(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::RoleWakeFailed(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::RoleWakeFailureEnded(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::SessionClosed(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::SessionHibernated(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::SessionKeptOpen(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::SessionResumed(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::SessionWentIdle(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::SetupStepFinished(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V10StageEnded(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::StageEntered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::StageRecovered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::StageSessionAdded(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::StageStartDelayEnded(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::StageStartDelayed(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::StageStartRefused(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V10StageStarted(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::StageStopped(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::StageStuck(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::StageTimeLimitPassed(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::StartSettingsDiffered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::StopRequested(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::SubmissionBlocked(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::SubmissionEnded(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::SubmissionQueued(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::TransitionApplied(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::WaitChanged(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::WaitEnded(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::WaitOverdue(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::WaitStarted(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::WorkBecameReadyToSubmit(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::WorkSentBack(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::WorktreeCreated(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::WorktreeRemoved(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
        }
    }
}
impl ::std::cmp::PartialEq for Event {
    fn eq(&self, other: &Self) -> bool {
        self.name() == other.name() && self.args() == other.args()
    }
}
impl ::std::cmp::Eq for Event {}
impl ::serde::Serialize for Event {
    fn serialize<S: ::serde::Serializer>(
        &self,
        serializer: S,
    ) -> ::std::result::Result<S::Ok, S::Error> {
        use ::serde::ser::SerializeStruct;
        let mut form = serializer.serialize_struct("Event", 2)?;
        form.serialize_field("name", self.name())?;
        form.serialize_field("args", &self.args())?;
        form.end()
    }
}
impl<'de> ::serde::Deserialize<'de> for Event {
    fn deserialize<D: ::serde::Deserializer<'de>>(
        deserializer: D,
    ) -> ::std::result::Result<Self, D::Error> {
        #[derive(::serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Form {
            name: ::std::string::String,
            args: ::serde_json::Value,
        }
        let form = Form::deserialize(deserializer)?;
        Event::read(&form.name, form.args).map_err(::serde::de::Error::custom)
    }
}
