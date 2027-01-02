//! What each material of a place holds as JSON, by the event that names it
//! ([`super::materials`]). An event says a fact, and its material what only
//! the computer that runs the place needs of it, such as the file that gave
//! it. A field that a file lacks reads as its type's default.

use flume_seams::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// `PlaceLaunched.kind_file`: the kind as the launch read it, and the files
/// that it came from.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KindFile {
    pub kind: Kind,
    #[serde(default)]
    pub from: Option<KindFrom>,
}

/// `PlaceLaunched.settings_file`: the settings that the launch and the
/// repository gave, and what else of the launch only this computer reads.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SettingsFile {
    pub settings: BTreeMap<String, Settings>,
    pub every_stage: Settings,
    pub repository_settings: KindSettings,
    pub repository_agents: Settings,
    /// The recipients' source with its file, whose path no event of a drive
    /// holds.
    pub recipients_from: Option<RecipientsFrom>,
    /// The host's selector that gave the stream, with the folder that it
    /// names.
    pub selector: Option<SelectorMatch>,
    /// The intent with the folder of a base's repository.
    pub intent: Option<IntentKey>,
    /// The kind that the place's fixes are launched as, with its files.
    pub fixes_as: Option<FixKind>,
    /// The folder of the place that this one is a fix of, or that its notes
    /// are of.
    pub of_place: Option<PlaceId>,
    /// The path of the file that holds the launch's parameters.
    pub params: Option<String>,
    /// The kind's source with its files.
    pub kind_from: Option<KindFrom>,
    /// Where the base's commit was read, none where the launch did not say.
    pub base_from: Option<BaseFrom>,
    /// The head of the branch that the launch takes up.
    pub take_up: Option<Revision>,
    /// The title that the launch gave the place's work.
    pub title: Option<String>,
    /// The goals that the place's agents start with.
    pub goals: Option<GivenText>,
    /// The words of the place's intent, with where they came from.
    pub intent_brief: Option<GivenText>,
    /// The rules that the launch named for the place's work.
    pub rules: Vec<String>,
    /// The newest entry of the branch that the merge queue held at the
    /// launch.
    pub before: Option<String>,
}

/// `StageStarted.start_file`: what the start's agent runs under.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StartFile {
    /// The id of the place's repository on this computer, which each
    /// identity of the place's agents names.
    pub repository: String,
    /// The program that the start runs, which can be a path that its event
    /// may not hold.
    pub program: String,
    pub settings: Settings,
    pub start_record: StartRecord,
    /// What the session is started with, none where a flume recorded
    /// nothing of it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holds: Option<Held>,
    /// The standing prompt that its conversation began with, none where a
    /// flume kept none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub standing: Option<StandingHeld>,
    /// The parts of both prompts, each a place in the text as it was sent,
    /// none where a flume kept none. A flume that knows nothing of them reads
    /// the file as it does one without.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<PartHeld>,
    pub from: BTreeMap<String, Given>,
    pub pool_from: Option<PoolFrom>,
    pub group: Option<GroupHeld>,
    pub label: Option<LabelHeld>,
    pub terminal: Option<ProfileHeld>,
    pub own: Option<OwnHeld>,
    /// Boom's entry at the start, with why where it was not read.
    pub boom: Option<BoomEntry>,
    /// The prompt as it was made for the start, before its first sending.
    pub prompt: String,
    pub carried: bool,
    /// The amendments that the prompt holds, by their ids.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub amendments: Vec<String>,
}

/// `ExternalCallStarted.given_file` of a `submit` and of a `take_base`: the newest
/// entry of the branch before the merge queue is asked, so a restart tells
/// the entry that the act makes from it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EntryBefore {
    pub before: Option<String>,
    /// The entry that the request of the submission before it was taken in
    /// as, where no event names it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own: Option<String>,
}

/// `ExternalCallFinished.result_file` of a `submit` that the merge queue
/// took: the commit that the submission holds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sent {
    pub sent: Revision,
}

/// The file of an `ExternalCallFinished` of an `open_agent` whose command passed its
/// program settings of its own: how it passed them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Passed {
    pub passed: String,
}

/// `ExternalCallStarted.given_file` of a `hand_words` that hands a start its prompt:
/// which sending of the prompt it is, from 1.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sending {
    pub sending: usize,
}

/// `ExternalCallStarted.given_file` of a `close_agent` that hibernates its stage: who
/// asked for it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hibernates {
    pub why: HibernatedBy,
}

/// `SessionResumed.start_file`: the start that the resume makes, which goes on
/// with the run's own number, head, group, answers and asks.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ResumeFile {
    pub start: StartFile,
    pub account: Option<AccountHeld>,
    pub session: Option<SessionHeld>,
    pub stream: Option<String>,
    pub may_name: Vec<String>,
    /// The words that the run now stands with.
    pub words: Option<String>,
    /// The words that the resume carries, and the conversation that it goes
    /// on with.
    pub with: Option<String>,
    pub conversation: Option<Conversation>,
    /// The commit that the branch's head stood at.
    pub head: Option<Revision>,
    /// What the run counts from, where it carries the stage's count.
    pub counts: Option<Counted>,
}

/// `StageSessionAdded.declaration_file`: one session of a statechart's stage.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Declaration {
    /// The stage's name as the place lists it.
    pub name: String,
    #[serde(default)]
    pub file: Option<String>,
    pub declared: Stage,
    #[serde(default)]
    pub command: Vec<String>,
    /// The words of the work that sent the place back to the stage.
    #[serde(default)]
    pub sent_back: Option<String>,
}
