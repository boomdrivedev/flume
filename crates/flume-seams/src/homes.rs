//! Where each fact of a place's state lives: one table, which the held
//! document's strip at a write and its fill at a read both read
//! ([`crate::HeldDocument`]). A fact that has not moved lives in the
//! document. One that has moved lives where its row says, and the document
//! leaves it out, so no fact is read from two homes
//! (each-event-of-a-place-holds-its-own-facts).

use serde_json::{Map, Value};

/// The home a fact moves to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Home {
    /// An event of the store of the place's drive.
    Drive,
    /// An event of the store of the host.
    Host,
    /// A material, named by its fingerprint.
    Material,
    /// No record: worked out at the read.
    WorkedOut,
}

/// Whether a fact has moved to its home, or lives in the document still.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moved {
    /// The document holds it.
    No,
    /// It is in its home alone.
    Whole,
    /// The part of it at this path is in its home alone, and the document
    /// holds the rest.
    Part(&'static [&'static str]),
    /// It is in its home alone for an end of a run, and the document holds
    /// any other end's.
    OfARun,
    /// It is in its home, and the document names it, since a read finds the
    /// store's rows by it.
    Names,
    /// It is in its home from the first day: no document ever holds it, and
    /// no state before the change that first writes it.
    ToCome,
}

/// A fact of a place's state and where it lives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fact {
    /// Its number, which no other fact takes.
    pub number: u32,
    /// The type that holds it, a variant after its enum's name.
    pub of: &'static str,
    /// Its field of that type.
    pub field: &'static str,
    pub home: Home,
    pub moved: Moved,
    /// What gives it in its home: the event's fields, or what it is worked
    /// out from.
    pub given_by: &'static str,
    /// The change that moves it, by its number in the design of
    /// `flume-decides-each-change-of-a-place-in-one-function`; empty for one
    /// that moved before them.
    pub moved_by: &'static str,
    /// The test that reads it back from its home.
    pub test: &'static str,
}

impl Fact {
    /// Its name, the type's and the field's.
    pub fn name(&self) -> String {
        format!("{}.{}", self.of, self.field)
    }

    /// Its field as the document spells it.
    pub fn key(&self) -> &'static str {
        match (self.of, self.field) {
            ("WaitHeld", "for_move") => "move",
            (_, field) => field,
        }
    }
}

/// Where the document holds each value of a type: the fields that lead to
/// it, `*` for each entry of a list or a map, and the end or the phase that
/// it is, where only one of them holds it. None for a type that no place's
/// state holds.
fn held_at(of: &str) -> Option<(&'static str, Option<&'static str>)> {
    let path = match of {
        "HeldState" => "",
        "PlaceRecord" => "place",
        "CheckoutHeld" => "place/checkouts/*",
        "StageHeld" => "stages/*",
        "StartHeld" => "stages/*/start",
        "RoomWait" => "stages/*/room",
        "CarryFrom" => "stages/*/room/carry",
        "RoundHeld" => "stages/*/round",
        "StageEnd" => "stages/*/end",
        "ChartSession" => "stages/*/session",
        "SubmissionHeld" => "submission",
        "TakeHeld" => "take",
        "ChartHeld" => "chart",
        "ObjectHeld" => "chart/state",
        "AnswerGiven" => "chart/answers/*",
        "ChartStageHeld" => "chart/stages/*",
        "DecisionHeld" => "chart/decisions/*",
        "TraceHeld" => "trace",
        "WaitHeld" => "waits/*",
        "Waiting" | "WaitingOn" => "waiting",
        "EndHeld" => "ends/*",
        "EndOf.Stage" => return Some(("ends/*", Some("stage"))),
        "EndOf.Submission" => return Some(("ends/*", Some("submission"))),
        "EndOf.Take" => return Some(("ends/*", Some("take"))),
        "EndOf.Stall" => return Some(("ends/*", Some("stall"))),
        "EndOf.Unread" => return Some(("ends/*", Some("unread"))),
        "EndOf.OwnWork" => return Some(("ends/*", Some("own_work"))),
        "EndOf.Outlives" => return Some(("ends/*", Some("outlives"))),
        "EndOf.BranchHeld" => return Some(("ends/*", Some("branch_held"))),
        "EndOf.Over" => return Some(("ends/*", Some("over"))),
        "EndOf.Nothing" => return Some(("ends/*", Some("nothing"))),
        "Phase.Making" => "phase/making",
        "Phase.Over" => "phase/over",
        "Phase.Gone" => "phase/gone",
        "Phase.Tidied" => "phase/tidied",
        "HoldHeld" => "start_holds/*",
        "ForecastHeld" => "forecast",
        "BaseFix" => "fixes/*",
        "ContestedHeld" => "contested",
        "AccountMove" => "moves/*",
        "UnsettledStart" => "unsettled/*",
        "UncarriedStart" => "uncarried/*",
        "MoveDone" => "done_moves/*",
        _ => return None,
    };
    Some((path, None))
}

/// The fields of each value of the type `of` that `document` holds, in the
/// document's order.
pub(crate) fn holders<'a>(document: &'a mut Value, of: &str) -> Vec<&'a mut Map<String, Value>> {
    let Some((path, end)) = held_at(of) else {
        return vec![];
    };
    let mut held = vec![document];
    for step in path.split('/').filter(|step| !step.is_empty()) {
        held = held
            .into_iter()
            .flat_map(|value| -> Vec<&mut Value> {
                match value {
                    Value::Array(every) if step == "*" => every.iter_mut().collect(),
                    Value::Object(every) => every
                        .iter_mut()
                        .filter(|(name, _)| step == "*" || name.as_str() == step)
                        .map(|(_, value)| value)
                        .collect(),
                    _ => vec![],
                }
            })
            .collect();
    }
    held.into_iter()
        .filter_map(Value::as_object_mut)
        .filter(|fields| end.is_none() || fields.get("of").and_then(Value::as_str) == end)
        .collect()
}

/// The facts that are in their home alone, whole or in part, in the
/// table's order.
pub(crate) fn moved() -> impl Iterator<Item = &'static Fact> {
    HOMES
        .iter()
        .filter(|fact| !matches!(fact.moved, Moved::No | Moved::Names | Moved::ToCome))
}

#[allow(clippy::too_many_arguments)] // One row of the table, a column each.
const fn row(
    number: u32,
    of: &'static str,
    field: &'static str,
    home: Home,
    moved: Moved,
    given_by: &'static str,
    moved_by: &'static str,
    test: &'static str,
) -> Fact {
    Fact {
        number,
        of,
        field,
        home,
        moved,
        given_by,
        moved_by,
        test,
    }
}

/// Each fact of a place's state, with its home. The last eight are in
/// their home from the first day, and no document ever holds them.
#[rustfmt::skip]
pub const HOMES: &[Fact] = &[
    row(1, "HeldState", "phase", Home::Drive, Moved::No, "PlaceCreated.act; PlaceEnded.outcome; PlaceRemoved.act; PlaceTidied", "1", "reads_back_place_created"),
    row(2, "HeldState", "readiness", Home::Drive, Moved::No, "ReadinessStepFinished.step, .passed; the output in .output_file", "1b", "reads_back_readiness_step_finished"),
    row(3, "HeldState", "current", Home::WorkedOut, Moved::No, "the stage of the newest StageStarted or open RoomWaitBegan", "2", "works_out_held_state_current"),
    row(4, "HeldState", "failures", Home::Drive, Moved::No, "ActEnded.result, .words of a close", "1b", "reads_back_act_ended"),
    row(5, "HeldState", "priority", Home::Drive, Moved::No, "PlaceLaunched.priority; PlacePriorityChanged.priority", "2", "reads_back_place_launched"),
    row(6, "HeldState", "priority_from", Home::Drive, Moved::No, "PlaceLaunched.priority_source, .priority_control; PlacePriorityChanged.source, .control", "2", "reads_back_place_launched"),
    row(7, "HeldState", "shown", Home::Host, Moved::No, "CluesShown.clues", "5", "reads_back_clues_shown"),
    row(8, "HeldState", "role", Home::Drive, Moved::No, "PlaceLaunched.role", "2", "reads_back_place_launched"),
    row(10, "HeldState", "waiting", Home::Drive, Moved::No, "WaitBegan.wait, .on (person); WaitEnded.wait", "6", "reads_back_wait_began"),
    row(11, "HeldState", "stall_after", Home::Drive, Moved::No, "PlaceLaunched.stall_after_seconds", "2", "reads_back_place_launched"),
    row(12, "HeldState", "unwoken", Home::Drive, Moved::No, "RoleWakeFailed.role, .words; RoleWoken.role", "6", "reads_back_role_wake_failed"),
    row(13, "HeldState", "moves", Home::Drive, Moved::No, "AccountChanged.stage", "2", "reads_back_account_changed"),
    row(14, "HeldState", "unsettled", Home::Drive, Moved::No, "StartSettingsDiffered.run_id", "2", "reads_back_start_settings_differed"),
    row(15, "HeldState", "uncarried", Home::Drive, Moved::No, "ConversationCarryFailed.run_id", "2", "reads_back_conversation_carry_failed"),
    row(16, "HeldState", "terminals", Home::Host, Moved::No, "TerminalUsed.terminal", "5", "reads_back_terminal_used"),
    row(17, "HeldState", "forecast", Home::Drive, Moved::No, "ForecastChanged.result", "4", "reads_back_forecast_changed"),
    row(18, "HeldState", "fixes", Home::Drive, Moved::No, "FixLaunched.fix; FixEnded.fix", "4", "reads_back_fix_launched"),
    row(19, "HeldState", "contested", Home::Drive, Moved::No, "WaitBegan.contest; WaitEnded.wait", "6", "reads_back_wait_began"),
    row(20, "HeldState", "done_moves", Home::Drive, Moved::No, "MoveClaimed.made", "1", "reads_back_move_claimed"),
    row(21, "HeldState", "done_controls", Home::Drive, Moved::No, "v1.LiveControlAnswered.id, .words", "1", "reads_back_live_control_answered"),
    row(22, "PlaceRecord", "id", Home::Host, Moved::No, "PlaceRegistered.path", "5", "reads_back_place_registered"),
    row(23, "PlaceRecord", "repository", Home::Host, Moved::No, "PlaceRegistered.repository_path", "5", "reads_back_place_registered"),
    row(24, "PlaceRecord", "location", Home::Host, Moved::No, "PlaceRegistered.location_path", "5", "reads_back_place_registered"),
    row(25, "PlaceRecord", "address", Home::Drive, Moved::Whole, "v1.PlaceLaunched.repository", "", "a_read_joins_the_document_with_the_store"),
    row(26, "PlaceRecord", "name", Home::Drive, Moved::Whole, "v1.PlaceLaunched.name", "", "a_read_joins_the_document_with_the_store"),
    row(27, "PlaceRecord", "branch", Home::Drive, Moved::Whole, "v1.PlaceLaunched.branch", "", "a_read_joins_the_document_with_the_store"),
    row(28, "PlaceRecord", "base", Home::Drive, Moved::Whole, "v1.PlaceLaunched.base", "", "a_read_joins_the_document_with_the_store"),
    row(29, "PlaceRecord", "kind", Home::Material, Moved::No, "PlaceLaunched.kind_file; its .stages and .lands in the event", "2", "reads_back_the_file_of_place_launched"),
    row(30, "PlaceRecord", "declared", Home::Drive, Moved::No, "PlaceLaunched.declared_by", "2", "reads_back_place_launched"),
    row(31, "PlaceRecord", "kind_from", Home::Drive, Moved::Part(&["identity", "spelled"]), "PlaceLaunched.kind_source", "2", "reads_back_place_launched"),
    row(32, "PlaceRecord", "base_revision", Home::Drive, Moved::No, "PlaceLaunched.base_revision; BaseRevisionChanged.revision", "2", "reads_back_place_launched"),
    row(33, "PlaceRecord", "base_from", Home::Drive, Moved::No, "PlaceLaunched.base_source; BaseRevisionChanged.source", "2", "reads_back_place_launched"),
    row(34, "PlaceRecord", "binding", Home::Drive, Moved::No, "PlaceLaunched.binding", "2", "reads_back_place_launched"),
    row(35, "PlaceRecord", "brief", Home::Drive, Moved::No, "PlaceLaunched.brief", "2", "reads_back_place_launched"),
    row(36, "PlaceRecord", "mark", Home::Drive, Moved::No, "PlaceLaunched.mark", "2", "reads_back_place_launched"),
    row(37, "PlaceRecord", "settings", Home::Material, Moved::No, "PlaceLaunched.settings_file; the variables' names in .variables", "2", "reads_back_the_file_of_place_launched"),
    row(38, "PlaceRecord", "every_stage", Home::Material, Moved::No, "PlaceLaunched.settings_file; the variables' names in .variables", "2", "reads_back_the_file_of_place_launched"),
    row(39, "PlaceRecord", "repository_settings", Home::Material, Moved::No, "PlaceLaunched.settings_file; the variables' names in .variables", "2", "reads_back_the_file_of_place_launched"),
    row(40, "PlaceRecord", "repository_agents", Home::Material, Moved::No, "PlaceLaunched.settings_file; the variables' names in .variables", "2", "reads_back_the_file_of_place_launched"),
    row(44, "PlaceRecord", "recipients", Home::Drive, Moved::No, "PlaceLaunched.recipients", "2", "reads_back_place_launched"),
    row(45, "PlaceRecord", "recipients_from", Home::Drive, Moved::No, "PlaceLaunched.recipients_source", "2", "reads_back_place_launched"),
    row(46, "PlaceRecord", "stream", Home::Drive, Moved::No, "PlaceLaunched.stream, .stream_source, .stream_selector, .stream_control; PlaceStreamChanged.stream", "2", "reads_back_place_launched"),
    row(47, "PlaceRecord", "intent", Home::Drive, Moved::No, "PlaceLaunched.intent, .launch", "3", "reads_back_place_launched"),
    row(48, "PlaceRecord", "fixes_as", Home::Drive, Moved::No, "PlaceLaunched.fix_kind", "2", "reads_back_place_launched"),
    row(49, "PlaceRecord", "fix_of", Home::Drive, Moved::No, "PlaceLaunched.fix_of", "2", "reads_back_place_launched"),
    row(50, "PlaceRecord", "notes_of", Home::Drive, Moved::No, "PlaceLaunched.notes_of", "2", "reads_back_place_launched"),
    row(51, "PlaceRecord", "token", Home::Drive, Moved::No, "PlaceLaunched.token", "2", "reads_back_place_launched"),
    row(52, "PlaceRecord", "drive", Home::WorkedOut, Moved::No, "the drive whose store holds the PlaceLaunched", "7", "works_out_place_record_drive"),
    row(53, "PlaceRecord", "params", Home::Material, Moved::No, "PlaceLaunched.params_file", "2", "reads_back_the_file_of_place_launched"),
    row(54, "PlaceRecord", "claims_origin", Home::Drive, Moved::No, "PlaceLaunched.claims_origin", "2", "reads_back_place_launched"),
    row(55, "CheckoutHeld", "repository", Home::Host, Moved::No, "CheckoutRegistered.repository_path", "5", "reads_back_checkout_registered"),
    row(56, "CheckoutHeld", "folder", Home::Host, Moved::No, "CheckoutRegistered.folder_path", "5", "reads_back_checkout_registered"),
    row(57, "CheckoutHeld", "address", Home::Drive, Moved::No, "CheckoutAdded.address", "2", "reads_back_checkout_added"),
    row(58, "CheckoutHeld", "base", Home::Drive, Moved::No, "CheckoutAdded.base", "2", "reads_back_checkout_added"),
    row(59, "CheckoutHeld", "binding", Home::Drive, Moved::No, "CheckoutAdded.binding", "2", "reads_back_checkout_added"),
    row(60, "CheckoutHeld", "revision", Home::Drive, Moved::No, "CheckoutAdded.revision; CheckoutMoved.revision", "2", "reads_back_checkout_added"),
    row(61, "CheckoutHeld", "base_from", Home::Drive, Moved::No, "CheckoutAdded.source; CheckoutMoved.source", "2", "reads_back_checkout_added"),
    row(62, "CheckoutHeld", "moved_at", Home::Drive, Moved::No, "CheckoutMoved.at", "2", "reads_back_checkout_moved"),
    row(63, "CheckoutHeld", "unmoved", Home::Drive, Moved::No, "CheckoutMoveFailed.tip, .words", "2", "reads_back_checkout_move_failed"),
    row(64, "StageHeld", "name", Home::Drive, Moved::No, "PlaceLaunched.stages", "2", "reads_back_place_launched"),
    row(65, "StageHeld", "state", Home::Drive, Moved::No, "StageStarted.stage; AgentOpened.run_id; AgentStarted.run_id; StageRefused.stage; StageStuck.run_id; StageRecovered.run_id; StageStopped.run_id; StageEnded.outcome; StageHibernated.run_id; StageResumed.run_id; RoomWaitBegan.stage", "2", "reads_back_stage_started"),
    row(66, "StageHeld", "starts", Home::Drive, Moved::Whole, "v1.StageStarted.run", "", "a_read_joins_a_stages_runs_from_the_store"),
    row(67, "StageHeld", "refused_part", Home::Drive, Moved::No, "StageRefused.part", "2", "reads_back_stage_refused"),
    row(68, "StageHeld", "refused_setting", Home::Drive, Moved::No, "StageRefused.setting", "2", "reads_back_stage_refused"),
    row(69, "StageHeld", "since", Home::Drive, Moved::No, "the .at of the event that gave the state: StageStarted.at and the others", "2", "reads_back_each_stage_state"),
    row(70, "StageHeld", "wait_recorded", Home::WorkedOut, Moved::No, "the stage's open RoomWaitBegan", "2", "works_out_stage_held_wait_recorded"),
    row(71, "StageHeld", "made_from", Home::Drive, Moved::No, "StageEntered.made_count", "2", "reads_back_stage_entered"),
    row(72, "StageHeld", "counts", Home::Drive, Moved::No, "StageStarted.counted", "2", "reads_back_stage_started"),
    row(73, "StageHeld", "room", Home::Drive, Moved::No, "RoomWaitBegan.stage; RoomWaitEnded.stage", "2", "reads_back_room_wait_began"),
    row(74, "StageHeld", "round", Home::Drive, Moved::No, "WaitBegan.wait, .on (round); WaitEnded.wait", "6", "reads_back_wait_began"),
    row(75, "StartHeld", "n", Home::Drive, Moved::Names, "v1.StageStarted.run", "", "a_read_joins_a_stages_runs_from_the_store"),
    row(76, "StartHeld", "started_at", Home::Drive, Moved::No, "v1.StageStarted.started_at; StageResumed.at of the newest resume", "2", "reads_back_stage_resumed"),
    row(77, "StartHeld", "command", Home::Drive, Moved::No, "StageStarted.command", "2", "reads_back_stage_started"),
    row(78, "StartHeld", "start_head", Home::Drive, Moved::No, "StageStarted.start_head", "2", "reads_back_stage_started"),
    row(79, "StartHeld", "made_from", Home::Drive, Moved::No, "StageStarted.made_count", "2", "reads_back_stage_started"),
    row(80, "StartHeld", "words", Home::Drive, Moved::No, "StageStarted.words", "2", "reads_back_stage_started"),
    row(81, "StartHeld", "identity", Home::Drive, Moved::No, "StageStarted.stage, .run; AgentOpened.resume", "2", "reads_back_stage_started"),
    row(82, "StartHeld", "secret", Home::Material, Moved::No, "AgentRegistered.secret_file", "5", "reads_back_the_file_of_agent_registered"),
    row(83, "StartHeld", "program", Home::Drive, Moved::No, "StageStarted.program", "2", "reads_back_stage_started"),
    row(84, "StartHeld", "settings", Home::Material, Moved::No, "StageStarted.start_file", "2", "reads_back_the_file_of_stage_started"),
    row(85, "StartHeld", "start_record", Home::Material, Moved::No, "StageStarted.start_file", "2", "reads_back_the_file_of_stage_started"),
    row(86, "StartHeld", "from", Home::Drive, Moved::No, "StageStarted.settings_from", "2", "reads_back_stage_started"),
    row(87, "StartHeld", "account", Home::Drive, Moved::No, "StageStarted.pool, .account, .account_source", "2", "reads_back_stage_started"),
    row(88, "StartHeld", "record", Home::Host, Moved::No, "AgentRecordFound.record_path", "5", "reads_back_agent_record_found"),
    row(89, "StartHeld", "prompt", Home::Drive, Moved::No, "PromptSent.prompt_file, .carried, .at; PromptReceived.at", "2", "reads_back_prompt_sent"),
    row(90, "StartHeld", "begun_at", Home::Drive, Moved::No, "AgentStarted.at", "2", "reads_back_agent_started"),
    row(91, "StartHeld", "first_quiet", Home::Host, Moved::No, "AgentRead.quiet_since_at", "5", "reads_back_agent_read"),
    row(92, "StartHeld", "last_head", Home::Drive, Moved::No, "AgentHeadMoved.head", "2", "reads_back_agent_head_moved"),
    row(93, "StartHeld", "last_head_move", Home::Drive, Moved::No, "AgentHeadMoved.at", "2", "reads_back_agent_head_moved"),
    row(94, "StartHeld", "past_limit", Home::Drive, Moved::No, "StageLimitPassed.at", "2", "reads_back_stage_limit_passed"),
    row(95, "StartHeld", "printed", Home::Host, Moved::No, "AgentRegistered.printed_file", "5", "reads_back_agent_registered"),
    row(96, "StartHeld", "opening", Home::WorkedOut, Moved::No, "the open ActStarted that opens the agent", "1b", "works_out_start_held_opening"),
    row(97, "StartHeld", "group", Home::Drive, Moved::No, "StageStarted.group", "2", "reads_back_stage_started"),
    row(98, "StartHeld", "may_name", Home::Drive, Moved::No, "StageStarted.may_name", "2", "reads_back_stage_started"),
    row(99, "StartHeld", "dialog", Home::Material, Moved::No, "AgentDialogOpened.dialog_file; AgentDialogClosed.run_id", "2", "reads_back_the_file_of_agent_dialog_opened"),
    row(100, "StartHeld", "conversation", Home::Drive, Moved::No, "StageStarted.conversation", "2", "reads_back_stage_started"),
    row(101, "StartHeld", "session", Home::Drive, Moved::No, "StageStarted.session_name, .session_source", "2", "reads_back_stage_started"),
    row(102, "StartHeld", "label", Home::Drive, Moved::No, "StageStarted.label, .label_source", "2", "reads_back_stage_started"),
    row(103, "StartHeld", "terminal", Home::Host, Moved::No, "AgentRegistered.terminal", "5", "reads_back_agent_registered"),
    row(104, "StartHeld", "stream", Home::Drive, Moved::No, "StageStarted.stream", "2", "reads_back_stage_started"),
    row(105, "StartHeld", "own", Home::Drive, Moved::No, "StageStarted.own_settings", "2", "reads_back_stage_started"),
    row(106, "StartHeld", "answered", Home::Drive, Moved::No, "AnswerReceived.run_id", "2", "reads_back_answer_received"),
    row(107, "StartHeld", "hibernated", Home::Drive, Moved::No, "StageHibernated.why, .at", "2", "reads_back_stage_hibernated"),
    row(108, "StartHeld", "resumes", Home::Drive, Moved::No, "StageResumed.resume, .by, .at", "2", "reads_back_stage_resumed"),
    row(109, "StartHeld", "handing", Home::WorkedOut, Moved::No, "the open ActStarted that hands words", "1b", "works_out_start_held_handing"),
    row(111, "StartHeld", "counts", Home::Drive, Moved::No, "StageStarted.counted", "2", "reads_back_stage_started"),
    row(112, "StartHeld", "boom", Home::Drive, Moved::No, "StageStarted.boom_entry", "2", "reads_back_stage_started"),
    row(113, "StartHeld", "asked", Home::Drive, Moved::No, "AnswerReceived.counted", "2", "reads_back_answer_received"),
    row(114, "StartHeld", "span", Home::WorkedOut, Moved::No, "the span id made from the StageStarted of its run", "5", "works_out_start_held_span"),
    row(115, "StartHeld", "asking_since", Home::Host, Moved::No, "AgentRead.asking_since_at", "5", "reads_back_agent_read"),
    row(116, "StartHeld", "waiting_read", Home::Host, Moved::No, "AgentRead.waiting_since_at", "5", "reads_back_agent_read"),
    row(117, "StartHeld", "unread_since", Home::Host, Moved::No, "AgentRead.unread_since_at", "5", "reads_back_agent_read"),
    row(118, "StartHeld", "own_work_since", Home::Host, Moved::No, "AgentRead.own_work_since_at", "5", "reads_back_agent_read"),
    row(119, "StartHeld", "unanswered", Home::Host, Moved::No, "AgentRead.unanswered_since_at", "5", "reads_back_agent_read"),
    row(120, "StartHeld", "observed", Home::Host, Moved::No, "AgentRead.exited", "5", "reads_back_agent_read"),
    row(121, "StartHeld", "outlives_since", Home::Host, Moved::No, "AgentRead.outlives_since_at", "5", "reads_back_agent_read"),
    row(122, "StartHeld", "ended_quiet_at", Home::Host, Moved::No, "AgentRead.ended_quiet_at", "5", "reads_back_agent_read"),
    row(123, "StartHeld", "named", Home::Host, Moved::No, "SessionNamed.run_id", "5", "reads_back_session_named"),
    row(124, "RoomWait", "order", Home::Host, Moved::No, "StageOrdered.order", "5", "reads_back_stage_ordered"),
    row(125, "RoomWait", "words", Home::Drive, Moved::No, "RoomWaitBegan.words", "2", "reads_back_room_wait_began"),
    row(126, "RoomWait", "carry", Home::Drive, Moved::No, "RoomWaitBegan.carry", "2", "reads_back_room_wait_began"),
    row(127, "RoomWait", "live", Home::Host, Moved::No, "ConversationProcessesRead.processes", "5", "reads_back_conversation_processes_read"),
    row(128, "RoomWait", "live_unread", Home::Host, Moved::No, "ConversationProcessesRead.unread_words", "5", "reads_back_conversation_processes_read"),
    row(129, "RoomWait", "left", Home::Host, Moved::No, "ConversationProcessesRead.left", "5", "reads_back_conversation_processes_read"),
    row(130, "CarryFrom", "start", Home::Drive, Moved::No, "RoomWaitBegan.carry (its run_id)", "2", "reads_back_room_wait_began"),
    row(131, "CarryFrom", "cause", Home::Drive, Moved::No, "RoomWaitBegan.carry (its cause)", "2", "reads_back_room_wait_began"),
    row(132, "CarryFrom", "carry", Home::Drive, Moved::No, "RoomWaitBegan.carry (its carried)", "2", "reads_back_room_wait_began"),
    row(133, "CarryFrom", "why", Home::Drive, Moved::No, "RoomWaitBegan.carry (its words)", "2", "reads_back_room_wait_began"),
    row(134, "CarryFrom", "resumed_by", Home::Drive, Moved::No, "RoomWaitBegan.carry (its resumed_by)", "2", "reads_back_room_wait_began"),
    row(135, "RoundHeld", "began", Home::Drive, Moved::No, "WaitBegan.round_from", "6", "reads_back_wait_began"),
    row(136, "RoundHeld", "since", Home::Drive, Moved::No, "WaitBegan.since_at", "6", "reads_back_wait_began"),
    row(137, "RoundHeld", "waiting", Home::Drive, Moved::No, "WaitChanged.waiting", "6", "reads_back_wait_changed"),
    row(138, "RoundHeld", "unread", Home::Drive, Moved::No, "WaitChanged.words", "6", "reads_back_wait_changed"),
    row(139, "RoundHeld", "taken", Home::Drive, Moved::No, "WaitEnded.taken", "6", "reads_back_wait_ended"),
    row(140, "StageEnd", "head", Home::Drive, Moved::No, "StageEnded.head", "2", "reads_back_stage_ended"),
    row(141, "StageEnd", "words", Home::Drive, Moved::No, "StageEnded.words", "2", "reads_back_stage_ended"),
    row(142, "StageEnd", "needs", Home::Drive, Moved::No, "StageEnded.needs", "2", "reads_back_stage_ended"),
    row(143, "StageEnd", "addressee", Home::Drive, Moved::No, "StageEnded.addressee", "2", "reads_back_stage_ended"),
    row(144, "StageEnd", "commits", Home::Drive, Moved::No, "StageEnded.commits", "2", "reads_back_stage_ended"),
    row(145, "StageEnd", "group", Home::Drive, Moved::No, "StageEnded.group", "2", "reads_back_stage_ended"),
    row(146, "StageEnd", "report", Home::Material, Moved::No, "StageEnded.report_file", "2", "reads_back_the_file_of_stage_ended"),
    row(147, "StageEnd", "last_words", Home::Material, Moved::No, "StageEnded.last_words_file", "2", "reads_back_the_file_of_stage_ended"),
    row(148, "StageEnd", "made", Home::Material, Moved::No, "StageEnded.made_file", "2", "reads_back_the_file_of_stage_ended"),
    row(149, "StageEnd", "ran", Home::Material, Moved::No, "StageEnded.output_file; the exit code in .exit_code", "2", "reads_back_the_file_of_stage_ended"),
    row(150, "StageEnd", "screen", Home::Material, Moved::No, "ScreenRead.screen_file", "5", "reads_back_the_file_of_screen_read"),
    row(151, "StageEnd", "unsettled", Home::Drive, Moved::No, "StageEnded.settings_missing", "2", "reads_back_stage_ended"),
    row(152, "StageEnd", "left_in_pane", Home::Host, Moved::No, "AgentLeft.process", "5", "reads_back_agent_left"),
    row(153, "StageEnd", "open_until", Home::Drive, Moved::No, "SessionKeptOpen.until_at", "2", "reads_back_session_kept_open"),
    row(154, "StageEnd", "closed", Home::Drive, Moved::No, "SessionClosed.by, .at", "2", "reads_back_session_closed"),
    row(155, "StageEnd", "idle_since", Home::Drive, Moved::No, "SessionIdled.at", "2", "reads_back_session_idled"),
    row(156, "StageEnd", "no_round_on", Home::Drive, Moved::No, "StageEnded.no_round_on", "2", "reads_back_stage_ended"),
    row(157, "SubmissionHeld", "due", Home::Drive, Moved::No, "SubmissionRequested.at", "4", "reads_back_submission_requested"),
    row(158, "SubmissionHeld", "submits", Home::Drive, Moved::No, "SubmissionQueued.submission", "4", "reads_back_submission_queued"),
    row(159, "SubmissionHeld", "id", Home::Drive, Moved::No, "SubmissionQueued.entry", "4", "reads_back_submission_queued"),
    row(160, "SubmissionHeld", "request", Home::Drive, Moved::No, "SubmissionQueued.request", "4", "reads_back_submission_queued"),
    row(161, "SubmissionHeld", "before", Home::Drive, Moved::No, "SubmissionQueued.previous_entry", "4", "reads_back_submission_queued"),
    row(162, "SubmissionHeld", "submitting", Home::WorkedOut, Moved::No, "the open ActStarted that submits", "1b", "works_out_submission_held_submitting"),
    row(163, "SubmissionHeld", "cut_off", Home::WorkedOut, Moved::No, "an open ActStarted that submits, of a run of flume host that ended", "1b", "works_out_submission_held_cut_off"),
    row(164, "SubmissionHeld", "send_backs", Home::Drive, Moved::No, "WorkSentBack.count", "4", "reads_back_work_sent_back"),
    row(165, "SubmissionHeld", "verdict", Home::Drive, Moved::No, "SubmissionEnded.outcome, .commit, .words, .files_file, .entries, .place_removed, .branch_removed", "4", "reads_back_submission_ended"),
    row(166, "SubmissionHeld", "onto", Home::Drive, Moved::No, "SubmissionEnded.onto", "4", "reads_back_submission_ended"),
    row(167, "SubmissionHeld", "waiting", Home::Drive, Moved::No, "SubmissionBlocked.words", "4", "reads_back_submission_blocked"),
    row(168, "SubmissionHeld", "waiting_since", Home::Drive, Moved::No, "SubmissionBlocked.at", "4", "reads_back_submission_blocked"),
    row(169, "SubmissionHeld", "unread", Home::Host, Moved::No, "SubmissionUnread.words", "5", "reads_back_submission_unread"),
    row(170, "SubmissionHeld", "passed_over", Home::Host, Moved::No, "EntryPassedOver.entry", "5", "reads_back_entry_passed_over"),
    row(171, "SubmissionHeld", "landing_refused", Home::Drive, Moved::No, "LandingRefused.of", "4", "reads_back_landing_refused"),
    row(172, "TakeHeld", "takes", Home::Drive, Moved::No, "TakeRequested.take", "4", "reads_back_take_requested"),
    row(173, "TakeHeld", "revision", Home::Drive, Moved::No, "TakeQueued.revision", "4", "reads_back_take_queued"),
    row(174, "TakeHeld", "asked", Home::Drive, Moved::No, "TakeRequested.at", "4", "reads_back_take_requested"),
    row(175, "TakeHeld", "id", Home::Drive, Moved::No, "TakeQueued.entry", "4", "reads_back_take_queued"),
    row(176, "TakeHeld", "request", Home::Drive, Moved::No, "TakeQueued.request", "4", "reads_back_take_queued"),
    row(177, "TakeHeld", "before", Home::Drive, Moved::No, "TakeQueued.previous_entry", "4", "reads_back_take_queued"),
    row(178, "TakeHeld", "verdict", Home::Drive, Moved::No, "TakeEnded.outcome, .commit, .words, .files_file, .entries", "4", "reads_back_take_ended"),
    row(179, "TakeHeld", "held", Home::Drive, Moved::No, "LandingRefused.words", "4", "reads_back_landing_refused"),
    row(180, "TakeHeld", "asking", Home::WorkedOut, Moved::No, "the open ActStarted that takes", "1b", "works_out_take_held_asking"),
    row(181, "TakeHeld", "cut_off", Home::WorkedOut, Moved::No, "an open ActStarted that takes, of a run of flume host that ended", "1b", "works_out_take_held_cut_off"),
    row(182, "TakeHeld", "follows", Home::Drive, Moved::No, "PlaceLaunched.follows_takes", "2", "reads_back_place_launched"),
    row(183, "TakeHeld", "fix_waits", Home::Drive, Moved::No, "WaitBegan.wait, .on (work)", "4", "reads_back_wait_began"),
    row(184, "TakeHeld", "failed_at", Home::Drive, Moved::No, "TakeEnded.at", "4", "reads_back_take_ended"),
    row(185, "ChartHeld", "template", Home::Material, Moved::No, "PlaceLaunched.template_file", "2", "reads_back_the_file_of_place_launched"),
    row(186, "ChartHeld", "words", Home::Drive, Moved::No, "WorkSentBack.words", "2", "reads_back_work_sent_back"),
    row(187, "ChartHeld", "over", Home::WorkedOut, Moved::No, "the statechart's state after the newest TransitionApplied", "2", "works_out_chart_held_over"),
    row(188, "ChartHeld", "decisions", Home::WorkedOut, Moved::No, "the statechart's state and its template", "2", "works_out_chart_held_decisions"),
    row(189, "ObjectHeld", "regions", Home::Drive, Moved::No, "TransitionApplied.regions", "2", "reads_back_transition_applied"),
    row(190, "ObjectHeld", "entered_at", Home::Drive, Moved::No, "TransitionApplied.at", "2", "reads_back_transition_applied"),
    row(191, "ObjectHeld", "counters", Home::Drive, Moved::No, "TransitionApplied.counters", "2", "reads_back_transition_applied"),
    row(192, "ObjectHeld", "applied", Home::Drive, Moved::No, "TransitionApplied.transition", "2", "reads_back_transition_applied"),
    row(193, "ObjectHeld", "set_aside", Home::Drive, Moved::No, "TransitionApplied.set_aside", "2", "reads_back_transition_applied"),
    row(194, "AnswerGiven", "id", Home::Drive, Moved::No, "DecisionAnswered.answer_id", "2", "reads_back_decision_answered"),
    row(195, "AnswerGiven", "region", Home::Drive, Moved::No, "DecisionAnswered.region", "2", "reads_back_decision_answered"),
    row(196, "AnswerGiven", "answer", Home::Drive, Moved::No, "DecisionAnswered.answer", "2", "reads_back_decision_answered"),
    row(197, "AnswerGiven", "by", Home::Drive, Moved::No, "DecisionAnswered.by", "2", "reads_back_decision_answered"),
    row(198, "AnswerGiven", "at", Home::Drive, Moved::No, "DecisionAnswered.at", "2", "reads_back_decision_answered"),
    row(199, "ChartStageHeld", "entry", Home::Drive, Moved::No, "StageEntered.entry", "2", "reads_back_stage_entered"),
    row(200, "ChartStageHeld", "send_backs", Home::Drive, Moved::No, "WorkSentBack.count", "2", "reads_back_work_sent_back"),
    row(201, "ChartSession", "stage", Home::Drive, Moved::No, "SessionAdded.stage", "2", "reads_back_session_added"),
    row(202, "ChartSession", "entry", Home::Drive, Moved::No, "SessionAdded.entry", "2", "reads_back_session_added"),
    row(203, "ChartSession", "n", Home::Drive, Moved::No, "SessionAdded.session", "2", "reads_back_session_added"),
    row(204, "ChartSession", "file", Home::Material, Moved::No, "SessionAdded.declaration_file", "2", "reads_back_the_file_of_session_added"),
    row(205, "ChartSession", "declared", Home::Material, Moved::No, "SessionAdded.declaration_file", "2", "reads_back_the_file_of_session_added"),
    row(206, "ChartSession", "command", Home::Material, Moved::No, "SessionAdded.declaration_file", "2", "reads_back_the_file_of_session_added"),
    row(207, "DecisionHeld", "region", Home::WorkedOut, Moved::No, "the statechart's state and its template", "2", "works_out_decision_held_region"),
    row(208, "DecisionHeld", "state", Home::WorkedOut, Moved::No, "the statechart's state and its template", "2", "works_out_decision_held_state"),
    row(209, "DecisionHeld", "kind", Home::WorkedOut, Moved::No, "the statechart's state and its template", "2", "works_out_decision_held_kind"),
    row(210, "DecisionHeld", "answers", Home::WorkedOut, Moved::No, "the statechart's state and its template", "2", "works_out_decision_held_answers"),
    row(211, "DecisionHeld", "shows", Home::WorkedOut, Moved::No, "the statechart's state and its template", "2", "works_out_decision_held_shows"),
    row(212, "DecisionHeld", "since", Home::WorkedOut, Moved::No, "the statechart's state and its template", "2", "works_out_decision_held_since"),
    row(213, "TraceHeld", "trace", Home::Drive, Moved::Names, "v1.PlaceLaunched.place", "", "a_read_joins_the_document_with_the_store"),
    row(214, "TraceHeld", "from", Home::Drive, Moved::Whole, "v1.PlaceLaunched.launched_at", "", "a_read_joins_the_document_with_the_store"),
    row(215, "TraceHeld", "span", Home::WorkedOut, Moved::No, "the span id made from its PlaceLaunched", "5", "works_out_trace_held_span"),
    row(216, "TraceHeld", "ended", Home::WorkedOut, Moved::No, "the time of the place's PlaceEnded", "5", "works_out_trace_held_ended"),
    row(217, "WaitHeld", "span", Home::WorkedOut, Moved::No, "the span id made from its WaitBegan or RoomWaitBegan", "6", "works_out_wait_held_span"),
    row(218, "WaitHeld", "stage", Home::WorkedOut, Moved::No, "WaitBegan.stage, RoomWaitBegan.stage", "6", "works_out_wait_held_stage"),
    row(219, "WaitHeld", "on", Home::WorkedOut, Moved::No, "WaitBegan.on; the host for a RoomWaitBegan", "6", "works_out_wait_held_on"),
    row(220, "WaitHeld", "for_move", Home::WorkedOut, Moved::No, "WaitBegan.move", "6", "works_out_wait_held_for_move"),
    row(221, "WaitHeld", "since", Home::WorkedOut, Moved::No, "the time of its WaitBegan or RoomWaitBegan", "6", "works_out_wait_held_since"),
    row(223, "WaitHeld", "stalled", Home::WorkedOut, Moved::No, "a WaitStalled of its wait", "6", "works_out_wait_held_stalled"),
    row(230, "Waiting", "on", Home::Drive, Moved::No, "WaitBegan.move", "6", "reads_back_wait_began"),
    row(231, "Waiting", "stalled", Home::Drive, Moved::No, "WaitStalled.at", "6", "reads_back_wait_stalled"),
    row(232, "WaitingOn", "act", Home::WorkedOut, Moved::No, "the place's stages, submission and questions, once each is an event", "6", "works_out_waiting_on_act"),
    row(233, "WaitingOn", "stage", Home::WorkedOut, Moved::No, "the place's stages, submission and questions, once each is an event", "6", "works_out_waiting_on_stage"),
    row(234, "WaitingOn", "why", Home::WorkedOut, Moved::No, "the place's stages, submission and questions, once each is an event", "6", "works_out_waiting_on_why"),
    row(235, "WaitingOn", "since", Home::WorkedOut, Moved::No, "the place's stages, submission and questions, once each is an event", "6", "works_out_waiting_on_since"),
    row(236, "WaitingOn", "words", Home::WorkedOut, Moved::No, "the place's stages, submission and questions, once each is an event", "6", "works_out_waiting_on_words"),
    row(237, "WaitingOn", "open_until", Home::WorkedOut, Moved::No, "the place's stages, submission and questions, once each is an event", "6", "works_out_waiting_on_open_until"),
    row(238, "WaitingOn", "closed", Home::WorkedOut, Moved::No, "the place's stages, submission and questions, once each is an event", "6", "works_out_waiting_on_closed"),
    row(239, "EndHeld", "read_at", Home::Drive, Moved::OfARun, "the .at of the end's event: StageStuck.at, SubmissionEnded.at, TakeEnded.at, WaitLimitPassed.at, WaitStalled.at, PlaceEnded.at", "6", "reads_back_each_end"),
    row(240, "EndHeld", "delivery_recorded", Home::WorkedOut, Moved::No, "the end's key among v4.Delivery", "7", "works_out_end_held_delivery_recorded"),
    row(241, "EndHeld", "answer", Home::Drive, Moved::No, "AnswerReceived.act, .key, .words, .by, .sent_at, .at", "2", "reads_back_answer_received"),
    row(242, "EndHeld", "claim", Home::WorkedOut, Moved::No, "the open ActStarted that hands an answer", "1b", "works_out_end_held_claim"),
    row(243, "EndOf.Stage", "stage", Home::Drive, Moved::Names, "v1.StageStarted.stage", "", "a_read_joins_a_stages_runs_from_the_store"),
    row(244, "EndOf.Stage", "start", Home::Drive, Moved::Names, "v1.StageStarted.run", "", "a_read_joins_a_stages_runs_from_the_store"),
    row(245, "EndOf.Stage", "state", Home::Drive, Moved::OfARun, "v1.StageEnded.outcome", "", "a_read_joins_a_stages_runs_from_the_store"),
    row(246, "EndOf.Stage", "quiet_from", Home::Drive, Moved::No, "StageStuck.quiet_since_at", "2", "reads_back_stage_stuck"),
    row(247, "EndOf.Stage", "answered", Home::Drive, Moved::No, "StageEnded.answers", "2", "reads_back_stage_ended"),
    row(248, "EndOf.Stage", "end", Home::Drive, Moved::No, "StageEnded.end and its other fields, as the rows of StageEnd give them", "2", "reads_back_stage_ended"),
    row(249, "EndOf.Submission", "submit", Home::Drive, Moved::No, "SubmissionEnded.submission", "4", "reads_back_submission_ended"),
    row(250, "EndOf.Submission", "verdict", Home::Drive, Moved::No, "SubmissionEnded.outcome", "4", "reads_back_submission_ended"),
    row(251, "EndOf.Take", "take", Home::Drive, Moved::No, "TakeEnded.take", "4", "reads_back_take_ended"),
    row(252, "EndOf.Take", "verdict", Home::Drive, Moved::No, "TakeEnded.outcome", "4", "reads_back_take_ended"),
    row(253, "EndOf.Stall", "since", Home::Drive, Moved::No, "WaitBegan.since_at", "6", "reads_back_wait_began"),
    row(254, "EndOf.Stall", "waiting", Home::Drive, Moved::No, "WaitBegan.move", "6", "reads_back_wait_began"),
    row(255, "EndOf.Stall", "answerer", Home::Drive, Moved::No, "WaitStalled.answerer", "6", "reads_back_wait_stalled"),
    row(256, "EndOf.Stall", "stop_short", Home::Drive, Moved::No, "WaitStalled.question", "6", "reads_back_wait_stalled"),
    row(257, "EndOf.Stall", "answerer_read", Home::Drive, Moved::No, "WaitStalled.answerer_words", "6", "reads_back_wait_stalled"),
    row(259, "EndOf.Unread", "stage", Home::Drive, Moved::No, "WaitBegan.stage", "6", "reads_back_wait_began"),
    row(260, "EndOf.Unread", "start", Home::Drive, Moved::No, "WaitBegan.run_id", "6", "reads_back_wait_began"),
    row(261, "EndOf.Unread", "since", Home::Drive, Moved::No, "WaitBegan.since_at", "6", "reads_back_wait_began"),
    row(262, "EndOf.Unread", "unread", Home::Drive, Moved::No, "WaitBegan.words", "6", "reads_back_wait_began"),
    row(263, "EndOf.OwnWork", "stage", Home::Drive, Moved::No, "WaitBegan.stage", "6", "reads_back_wait_began"),
    row(264, "EndOf.OwnWork", "start", Home::Drive, Moved::No, "WaitBegan.run_id", "6", "reads_back_wait_began"),
    row(265, "EndOf.OwnWork", "since", Home::Drive, Moved::No, "WaitBegan.since_at", "6", "reads_back_wait_began"),
    row(266, "EndOf.OwnWork", "tasks", Home::Drive, Moved::No, "WaitBegan.tasks", "6", "reads_back_wait_began"),
    row(267, "EndOf.Outlives", "stage", Home::Drive, Moved::No, "WaitBegan.stage", "6", "reads_back_wait_began"),
    row(268, "EndOf.Outlives", "start", Home::Drive, Moved::No, "WaitBegan.run_id", "6", "reads_back_wait_began"),
    row(269, "EndOf.Outlives", "since", Home::Drive, Moved::No, "WaitBegan.since_at", "6", "reads_back_wait_began"),
    row(270, "EndOf.Over", "over", Home::Drive, Moved::Whole, "v1.PlaceEnded.outcome, .commit", "", "a_read_joins_the_document_with_the_store"),
    row(271, "EndOf.Over", "words", Home::Drive, Moved::No, "PlaceEnded.words", "1", "reads_back_place_ended"),
    row(272, "EndOf.Nothing", "words", Home::Drive, Moved::No, "PlaceEnded.words", "1", "reads_back_place_ended"),
    row(273, "EndOf.Nothing", "head", Home::Drive, Moved::No, "PlaceEnded.head", "1", "reads_back_place_ended"),
    row(274, "Phase.Over", "over", Home::Drive, Moved::Whole, "v1.PlaceEnded.outcome, .commit", "", "a_read_joins_the_document_with_the_store"),
    row(275, "Phase.Gone", "over", Home::Drive, Moved::Whole, "v1.PlaceEnded.outcome, .commit", "", "a_read_joins_the_document_with_the_store"),
    row(276, "Phase.Tidied", "over", Home::Drive, Moved::Whole, "v1.PlaceEnded.outcome, .commit", "", "a_read_joins_the_document_with_the_store"),
    row(277, "Phase.Making", "by", Home::WorkedOut, Moved::No, "the open ActStarted that makes the place", "1", "works_out_phase_contents_making_by"),
    row(278, "Phase.Over", "kept", Home::WorkedOut, Moved::No, "the newest ActEnded of the tidy, and a fresh look at the place", "1", "works_out_phase_contents_over_kept"),
    row(279, "Phase.Gone", "at", Home::Drive, Moved::No, "PlaceRemoved.at", "1", "reads_back_place_removed"),
    row(280, "Phase.Tidied", "at", Home::Drive, Moved::No, "PlaceTidied.at", "1", "reads_back_place_tidied"),
    row(281, "Phase.Tidied", "pending_for", Home::WorkedOut, Moved::No, "each v4.Delivery with no v4.Confirmation", "1", "works_out_phase_contents_tidied_pending_for"),
    row(282, "HoldHeld", "identity", Home::Host, Moved::No, "ProcessTrackingStarted.run_id, .resume", "5", "reads_back_process_tracking_started"),
    row(283, "HoldHeld", "scope", Home::Host, Moved::No, "ProcessTrackingStarted.scope", "5", "reads_back_process_tracking_started"),
    row(284, "HoldHeld", "unscoped", Home::Host, Moved::No, "ProcessTrackingStarted.unscoped_words", "5", "reads_back_process_tracking_started"),
    row(285, "HoldHeld", "ended_at", Home::Host, Moved::No, "ProcessTrackingEnded.at", "5", "reads_back_process_tracking_ended"),
    row(286, "HoldHeld", "secret", Home::Material, Moved::No, "ProcessTrackingStarted.secret_file", "5", "reads_back_the_file_of_process_tracking_started"),
    row(287, "ForecastHeld", "at", Home::Drive, Moved::No, "ForecastChanged.at", "4", "reads_back_forecast_changed"),
    row(288, "ForecastHeld", "forecast", Home::Drive, Moved::No, "ForecastChanged.head, .onto, .result, .files_file, .entries, .words", "4", "reads_back_forecast_changed"),
    row(289, "BaseFix", "number", Home::Drive, Moved::No, "FixLaunched.fix", "4", "reads_back_fix_launched"),
    row(290, "BaseFix", "name", Home::Drive, Moved::No, "FixLaunched.name", "4", "reads_back_fix_launched"),
    row(291, "BaseFix", "place", Home::Drive, Moved::No, "FixLaunched.fix_place", "4", "reads_back_fix_launched"),
    row(292, "BaseFix", "cause", Home::Drive, Moved::No, "FixLaunched.fix_cause", "4", "reads_back_fix_launched"),
    row(293, "BaseFix", "launched", Home::Drive, Moved::No, "FixLaunched.at", "4", "reads_back_fix_launched"),
    row(294, "BaseFix", "onto", Home::Drive, Moved::No, "FixLaunched.onto", "4", "reads_back_fix_launched"),
    row(295, "BaseFix", "ended", Home::Drive, Moved::No, "FixEnded.outcome, .commit, .words", "4", "reads_back_fix_ended"),
    row(296, "ContestedHeld", "cause", Home::Drive, Moved::No, "WaitBegan.contest (its cause)", "6", "reads_back_wait_began"),
    row(297, "ContestedHeld", "queue", Home::Drive, Moved::No, "WaitBegan.contest (its queue)", "6", "reads_back_wait_began"),
    row(298, "ContestedHeld", "with", Home::Drive, Moved::No, "WaitBegan.entries", "6", "reads_back_wait_began"),
    row(299, "ContestedHeld", "onto", Home::Drive, Moved::No, "WaitBegan.contest (its onto)", "6", "reads_back_wait_began"),
    row(300, "ContestedHeld", "files", Home::Material, Moved::No, "WaitBegan.contest (its files_file)", "6", "reads_back_the_file_of_wait_began"),
    row(301, "ContestedHeld", "words", Home::Drive, Moved::No, "WaitBegan.words", "6", "reads_back_wait_began"),
    row(302, "ContestedHeld", "since", Home::Drive, Moved::No, "WaitBegan.since_at", "6", "reads_back_wait_began"),
    row(303, "AccountMove", "on", Home::Drive, Moved::No, "AccountChanged.on", "2", "reads_back_account_changed"),
    row(304, "AccountMove", "from", Home::Drive, Moved::No, "AccountChanged.from", "2", "reads_back_account_changed"),
    row(305, "AccountMove", "to", Home::Drive, Moved::No, "AccountChanged.to", "2", "reads_back_account_changed"),
    row(306, "AccountMove", "why", Home::Drive, Moved::No, "AccountChanged.why", "2", "reads_back_account_changed"),
    row(307, "AccountMove", "at", Home::Drive, Moved::No, "AccountChanged.at", "2", "reads_back_account_changed"),
    row(308, "AccountMove", "carried", Home::Drive, Moved::No, "AccountChanged.carried", "2", "reads_back_account_changed"),
    row(309, "AccountMove", "window", Home::Drive, Moved::No, "AccountChanged.window", "2", "reads_back_account_changed"),
    row(310, "AccountMove", "until", Home::Drive, Moved::No, "AccountChanged.until_at", "2", "reads_back_account_changed"),
    row(311, "UnsettledStart", "stage", Home::Drive, Moved::No, "StageStarted.stage of the run", "2", "reads_back_stage_started"),
    row(312, "UnsettledStart", "start", Home::Drive, Moved::No, "StartSettingsDiffered.run_id", "2", "reads_back_start_settings_differed"),
    row(313, "UnsettledStart", "at", Home::Drive, Moved::No, "StartSettingsDiffered.at", "2", "reads_back_start_settings_differed"),
    row(314, "UnsettledStart", "unsettled", Home::Drive, Moved::No, "StartSettingsDiffered.difference", "2", "reads_back_start_settings_differed"),
    row(315, "UncarriedStart", "stage", Home::Drive, Moved::No, "StageStarted.stage of the run", "2", "reads_back_stage_started"),
    row(316, "UncarriedStart", "start", Home::Drive, Moved::No, "ConversationCarryFailed.run_id", "2", "reads_back_conversation_carry_failed"),
    row(317, "UncarriedStart", "at", Home::Drive, Moved::No, "ConversationCarryFailed.at", "2", "reads_back_conversation_carry_failed"),
    row(318, "UncarriedStart", "words", Home::Drive, Moved::No, "ConversationCarryFailed.words", "2", "reads_back_conversation_carry_failed"),
    row(319, "MoveDone", "id", Home::Drive, Moved::No, "MoveClaimed.made", "1", "reads_back_move_claimed"),
    row(320, "MoveDone", "taken", Home::Drive, Moved::No, "MoveClaimed.taken; MoveTaken.made", "1", "reads_back_move_claimed"),
    row(321, "MoveDone", "words", Home::Drive, Moved::No, "v1.MoveAnswered.words", "1", "reads_back_move_answered"),
    row(322, "HeldState", "named_work", Home::Drive, Moved::ToCome, "WaitBegan.wait, .on (work); WaitEnded.wait", "6", "reads_back_a_wait_on_work"),
    row(323, "NamedWork", "work", Home::Drive, Moved::ToCome, "WaitBegan.work", "6", "reads_back_a_wait_on_work"),
    row(324, "NamedWork", "question", Home::Drive, Moved::ToCome, "WaitBegan.question", "6", "reads_back_a_wait_on_work"),
    row(325, "NamedWork", "since", Home::Drive, Moved::ToCome, "WaitBegan.since_at", "6", "reads_back_a_wait_on_work"),
    row(326, "NamedWork", "unread", Home::Drive, Moved::ToCome, "WaitChanged.words", "6", "reads_back_a_wait_on_work"),
    row(327, "NamedWork", "end", Home::Drive, Moved::ToCome, "WaitEnded.work_end", "6", "reads_back_a_wait_on_work"),
    row(328, "NamedWork", "answer", Home::Drive, Moved::ToCome, "QuestionAnswered.words, .waits, .by; for a retry RetryRequested.target, .stage", "6", "reads_back_question_answered"),
    row(329, "StageHeld", "stopped_by", Home::Drive, Moved::ToCome, "StopRequested.by", "1b", "reads_back_stop_requested"),
    row(330, "StageHeld", "sent_back", Home::Drive, Moved::No, "WorkSentBack.words", "2", "reads_back_work_sent_back"),
    row(331, "StageHeld", "untaken", Home::Drive, Moved::No, "RetryRequested.words; QuestionAsked.words; AgentStarted.run_id", "2", "reads_back_retry_requested"),
    row(332, "SubmissionHeld", "earlier", Home::Drive, Moved::No, "SubmissionQueued.submission, .entry; SubmissionEnded.submission", "4", "reads_back_submission_queued"),
    row(333, "SubmissionHeld", "request_read", Home::WorkedOut, Moved::No, "SubmissionQueued.at, and the time of the last look, which flume host keeps while it runs", "4", "works_out_submission_held_request_read"),
    row(334, "EndOf.Submission", "earlier", Home::WorkedOut, Moved::No, "a SubmissionQueued after the one that ended", "4", "works_out_end_of_submission_earlier"),
    row(335, "EndOf.BranchHeld", "branch", Home::Drive, Moved::No, "WaitBegan.blocked_branch (its branch)", "6", "reads_back_wait_began"),
    row(336, "EndOf.BranchHeld", "check", Home::Drive, Moved::No, "WaitBegan.blocked_branch (its check)", "6", "reads_back_wait_began"),
    row(337, "EndOf.BranchHeld", "file", Home::Drive, Moved::No, "WaitBegan.blocked_branch (its path)", "6", "reads_back_wait_began"),
    row(338, "EndOf.BranchHeld", "since", Home::Drive, Moved::No, "WaitBegan.since_at", "6", "reads_back_wait_began"),
];

#[cfg(test)]
#[path = "tests/homes.rs"]
mod tests;
