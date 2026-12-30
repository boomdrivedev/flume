//! What an event of flume's store means, beside the [`Event`] that weir's
//! generator writes with its name, its version, its arguments, its check
//! and its reader (each-stores-events-have-one-schema-and-one-generator):
//! the place that it names, and the words of its refusal.

use crate::Event;

impl Event {
    /// The id of the place that the event names. Events of a place, of its
    /// questions, and of a member's move and its answer name a place. It is
    /// none for the end of a run, because that event names its place only
    /// through its run. It is also none for an offer, a lease and a live
    /// control, for a delivery's four events of version 4, which name
    /// their place, if any, through a delivery's key alone
    /// (weir-delivery-alone-spells-a-deliverys-records), for version 9's
    /// four, for a host's decline of versions 5 and 10, which names a launch
    /// and no place, for an account's reading of version 6, and for an offer
    /// of versions 7 and 10.
    pub fn place(&self) -> Option<&str> {
        match self {
            Event::PlaceLaunched(event) => Some(&event.place),
            Event::V3PlaceLaunched(event) => Some(&event.place),
            Event::PlacePriorityChanged(event) => Some(&event.place),
            Event::RoomWaitBegan(event) => Some(&event.place),
            Event::RoomWaitEnded(event) => Some(&event.place),
            Event::PlaceEnded(event) => Some(&event.place),
            Event::StageStarted(event) => Some(&event.place),
            Event::V8StageStarted(event) => Some(&event.place),
            Event::QuestionAsked(event) => Some(&event.place),
            Event::QuestionAnswered(event) => Some(&event.place),
            Event::QuestionHeld(event) => Some(&event.place),
            Event::QuestionHoldEnded(event) => Some(&event.place),
            Event::QuestionMovesChanged(event) => Some(&event.place),
            Event::QuestionWordsChanged(event) => Some(&event.place),
            Event::MoveMade(event) => Some(&event.place),
            Event::MoveAnswered(event) => Some(&event.place),
            Event::MoveSigned(event) => Some(&event.place),
            Event::MergeStatusChanged(event) => event.place.as_deref(),
            Event::V9PlaceEnded(event) => Some(&event.place),
            Event::V9PlaceLaunched(event) => Some(&event.place),
            Event::AccountChanged(event) => Some(&event.place_id),
            Event::ExternalCallFinished(event) => Some(&event.place_id),
            Event::ExternalCallStarted(event) => Some(&event.place_id),
            Event::AgentDialogClosed(event) => Some(&event.place_id),
            Event::AgentDialogOpened(event) => Some(&event.place_id),
            Event::AmendmentKept(event) => Some(&event.place_id),
            Event::AmendmentReceived(event) => Some(&event.place_id),
            Event::BranchHeadMoved(event) => Some(&event.place_id),
            Event::AgentOpened(event) => Some(&event.place_id),
            Event::AgentStarted(event) => Some(&event.place_id),
            Event::AnswerReceived(event) => Some(&event.place_id),
            Event::BaseRevisionChanged(event) => Some(&event.place_id),
            Event::CheckoutAdded(event) => Some(&event.place_id),
            Event::CheckoutMoveFailed(event) => Some(&event.place_id),
            Event::CheckoutMoved(event) => Some(&event.place_id),
            Event::ConversationCarryFailed(event) => Some(&event.place_id),
            Event::DecisionAnswered(event) => Some(&event.place_id),
            Event::FinishRequested(event) => Some(&event.place_id),
            Event::FixEnded(event) => Some(&event.place_id),
            Event::FixLaunched(event) => Some(&event.place_id),
            Event::MergeForecastChanged(event) => Some(&event.place_id),
            Event::LandingRefused(event) => Some(&event.place_id),
            Event::MoveClaimed(event) => Some(&event.place_id),
            Event::MoveApplied(event) => Some(&event.place_id),
            Event::WorktreeCreated(event) => Some(&event.place_id),
            Event::V10PlaceEnded(event) => Some(&event.place_id),
            Event::V10PlaceLaunched(event) => Some(&event.place_id),
            Event::V10PlacePriorityChanged(event) => Some(&event.place_id),
            Event::WorktreeRemoved(event) => Some(&event.place_id),
            Event::PlaceProblemFound(event) => Some(&event.place_id),
            Event::PlaceStreamChanged(event) => Some(&event.place_id),
            Event::PlaceCleanedUp(event) => Some(&event.place_id),
            Event::PromptReceived(event) => Some(&event.place_id),
            Event::PromptSent(event) => Some(&event.place_id),
            Event::V10QuestionAnswered(event) => Some(&event.place_id),
            Event::V10QuestionAsked(event) => Some(&event.place_id),
            Event::QuestionAskedBack(event) => Some(&event.place_id),
            Event::V10MoveMade(event) => Some(&event.place_id),
            Event::SetupStepFinished(event) => Some(&event.place_id),
            Event::RetryRequested(event) => Some(&event.place_id),
            Event::RoleWakeFailed(event) => Some(&event.place_id),
            Event::RoleWakeFailureEnded(event) => Some(&event.place_id),
            Event::StageStartDelayed(event) => Some(&event.place_id),
            Event::StageStartDelayEnded(event) => Some(&event.place_id),
            Event::StageSessionAdded(event) => Some(&event.place_id),
            Event::SessionClosed(event) => Some(&event.place_id),
            Event::SessionWentIdle(event) => Some(&event.place_id),
            Event::SessionKeptOpen(event) => Some(&event.place_id),
            Event::V10StageEnded(event) => Some(&event.place_id),
            Event::StageEntered(event) => Some(&event.place_id),
            Event::SessionHibernated(event) => Some(&event.place_id),
            Event::StageTimeLimitPassed(event) => Some(&event.place_id),
            Event::StageRecovered(event) => Some(&event.place_id),
            Event::StageStartRefused(event) => Some(&event.place_id),
            Event::SessionResumed(event) => Some(&event.place_id),
            Event::V10StageStarted(event) => Some(&event.place_id),
            Event::StageStopped(event) => Some(&event.place_id),
            Event::StageStuck(event) => Some(&event.place_id),
            Event::StartSettingsDiffered(event) => Some(&event.place_id),
            Event::StopRequested(event) => Some(&event.place_id),
            Event::SubmissionBlocked(event) => Some(&event.place_id),
            Event::SubmissionEnded(event) => Some(&event.place_id),
            Event::SubmissionQueued(event) => Some(&event.place_id),
            Event::WorkBecameReadyToSubmit(event) => Some(&event.place_id),
            Event::BaseMergeEnded(event) => Some(&event.place_id),
            Event::BaseMergeQueued(event) => Some(&event.place_id),
            Event::TransitionApplied(event) => Some(&event.place_id),
            Event::WaitStarted(event) => Some(&event.place_id),
            Event::WaitChanged(event) => Some(&event.place_id),
            Event::WaitEnded(event) => Some(&event.place_id),
            Event::WaitOverdue(event) => Some(&event.place_id),
            Event::WorkSentBack(event) => Some(&event.place_id),
            Event::StageEnded(_)
            | Event::V2StageEnded(_)
            | Event::LaunchOffered(_)
            | Event::LeaseTaken(_)
            | Event::LiveControlAsked(_)
            | Event::LiveControlAnswered(_)
            | Event::Delivery(_)
            | Event::Handover(_)
            | Event::Confirmation(_)
            | Event::Known(_)
            | Event::LaunchDeclined(_)
            | Event::ReadingTaken(_)
            | Event::V7LaunchOffered(_)
            | Event::V9Delivery(_)
            | Event::V9Handover(_)
            | Event::V9Confirmation(_)
            | Event::V9Known(_)
            | Event::V9LaunchOffered(_)
            | Event::V10LaunchOffered(_)
            | Event::V10LaunchDeclined(_)
            | Event::ElaborationCloseRequested(_)
            | Event::MemberMessageAnswered(_)
            | Event::MemberMessageSent(_)
            | Event::MergeCancelRequested(_)
            | Event::MergeRequested(_) => None,
        }
    }

    /// Holds the event to its version's file through the generated check.
    /// The refusal is in weir's words, which name the event and each place
    /// and keyword that fails, followed by the event's place where it names
    /// one, and holds no value of the event's
    /// (each-stores-schema-is-closed-json-schema-one-folder-per-version).
    /// The drive store's profile and the fake drive store refuse a commit in
    /// these words, so the two refuse alike.
    pub fn fits(&self) -> Result<(), String> {
        self.check().map_err(|refused| self.unfit(&refused))
    }

    /// [`Event::fits`], by the checker of the event's name that `checkers`
    /// hold.
    pub fn fits_by(&self, checkers: &(impl crate::Checkers + ?Sized)) -> Result<(), String> {
        self.check_by(checkers)
            .map_err(|refused| self.unfit(&refused))
    }

    fn unfit(&self, refused: &crate::Refused) -> String {
        match self.place() {
            Some(place) => format!("{refused}, in an event of the place {place}"),
            None => refused.to_string(),
        }
    }
}

impl crate::host::Event {
    /// The id of the place that an event of the computer's own store names,
    /// none for one of an account, a kept branch, a stream or a terminal.
    pub fn place(&self) -> Option<&str> {
        use crate::host::Event::*;
        match self {
            AgentLeft(event) => Some(&event.place),
            AgentRead(event) => Some(&event.place),
            AgentRecordFound(event) => Some(&event.place),
            AgentRegistered(event) => Some(&event.place),
            CheckoutRegistered(event) => Some(&event.place),
            CluesShown(event) => Some(&event.place),
            ConversationProcessesRead(event) => Some(&event.place),
            PlaceRegistered(event) => Some(&event.place),
            PlaceUnregistered(event) => Some(&event.place),
            ProcessTrackingEnded(event) => Some(&event.place),
            ProcessTrackingStarted(event) => Some(&event.place),
            ScreenRead(event) => Some(&event.place),
            SessionNamed(event) => Some(&event.place),
            StageOrdered(event) => Some(&event.place),
            TerminalUsed(event) => Some(&event.place),
            AccountRead(_)
            | AccountSpent(_)
            | BranchKept(_)
            | BranchReleased(_)
            | NotesLaunchEnded(_)
            | NotesLaunchOwed(_)
            | NotesRead(_)
            | OriginAdded(_)
            | RepositoriesChanged(_)
            | StreamDrained(_)
            | StreamPaused(_)
            | StreamResumed(_)
            | TerminalRecordChanged(_)
            | TerminalRecordRemoved(_)
            | WatchFinished(_)
            | WatchStarted(_) => None,
        }
    }
}
