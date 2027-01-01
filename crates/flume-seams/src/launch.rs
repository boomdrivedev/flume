//! A caller's launch: what the caller asks a new place to be
//! (a-launch-makes-one-place-whole-or-leaves-nothing, a-launch-fixes-what-its-place-runs).

use crate::{PriorityFrom, Revision, Seconds, Settings};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// One ask to start a piece of work. It names a repository, a kind, a name
/// and a base. It also carries what the caller decides for the place
/// (a-launch-carries-its-callers-settings-holds-recipients-and-mark).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Launch {
    pub repository: String,
    pub kind: String,
    pub name: String,
    pub base: String,
    pub brief: Option<String>,
    /// A declaration of a kind that the launch carries. The kinds seam reads
    /// it (a-kinds-name-resolves-to-exactly-one-kind-by-its-identity).
    pub declaration: Option<String>,
    /// The settings of each stage's agent, by stage name
    /// (an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order).
    pub settings: BTreeMap<String, Settings>,
    /// The settings of every stage's agent. A stage's own settings come
    /// first (an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order).
    #[serde(default)]
    pub every_stage: Settings,
    pub mark: Option<String>,
    /// The place's priority. A higher priority runs first. It is zero when
    /// the caller gives none.
    #[serde(default)]
    pub priority: i64,
    /// The recipients of the place's ends.
    #[serde(default)]
    pub recipients: Vec<String>,
    /// How long the place can wait on its caller before it is stalled. It is five minutes when the caller gives none
    /// (a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stall_after: Option<Seconds>,
    /// The stream that the place runs in. The host must declare it. It is
    /// none when the caller names none
    /// (each-place-runs-in-one-stream-that-the-host-declares).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stream: Option<String>,
    /// The name of the intent that the place serves. It is none when the
    /// caller names none, and the repository and base then give the intent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intent: Option<String>,
    /// The place that the launching command runs in, from the command's
    /// `FLUME_PLACE`. When that place is a role's run, and the launch names
    /// no recipient, the new place reports to the run's address
    /// (a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_place: Option<crate::PlaceId>,
    /// The id of the drive that the launch names. It is none when the
    /// caller names none. The place takes this drive when an attachment of
    /// the host names it, and the drive `local` when not
    /// (a-places-drive-is-the-one-its-launch-names).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drive: Option<String>,
    /// The launch's parameters, a text from the caller. flume keeps the
    /// text whole in the place's own folder and reads none of it. It is
    /// none when the caller gives none
    /// (a-launch-carries-parameters-that-flume-never-reads).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<String>,
    /// The head of the branch that the launch's kind and name give, which
    /// the launch takes up, whoever made the branch: a commit's full id,
    /// which matches only the branch's head now. It is none when the caller
    /// names none, and a launch over a branch that stands is then refused,
    /// naming the branch and its head
    /// (one-live-place-for-each-repository-kind-and-name).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub take_up: Option<Revision>,
    /// The title of the work: one line of 1 to 200 characters that a reader
    /// of the release notes understands, which the work lands under. It is
    /// none when the caller gives none, and the title is then the place's
    /// name in words
    /// (flume-lands-a-place-under-its-title-and-its-kinds-type).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The goals that the place's agents start with, a text from the
    /// caller, given as written. It is none when the caller gives none, and
    /// the goals are then those of the file that the repository names
    /// (the-goals-and-briefs-are-the-callers-or-the-repositorys-and-never-a-kinds).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goals: Option<String>,
    /// The words of the intent that `intent` names, given as written. It is
    /// none when the caller gives none, and the words are then those of the
    /// repository's claims store. A launch that gives words and names no
    /// intent is refused
    /// (an-agent-that-works-for-an-intent-starts-from-it-and-asks-for-it-again).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intent_brief: Option<String>,
    /// The rules that the work must keep, each as `<name>@<version>`, in
    /// the order that its agents get them. The caller names each one, and
    /// flume takes none from the brief's words
    /// (a-plan-and-a-brief-name-each-rule-that-their-work-must-keep).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rules: Vec<String>,
    /// The id that the caller gives the launch: 1 to 64 letters, digits,
    /// `_` and `-`. A launch starts once for its id, and an ask with the
    /// same id is answered with the work that stands. An offer's launch
    /// has the offer's own. It is none when the caller gives none, and
    /// each ask is then a launch of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Where the launch's priority came from, which only flume gives: an
    /// offer, the place a fix or a place for notes is launched for, or a
    /// role's entry; a caller's launch leaves it its own. No caller writes
    /// or reads it (status-gives-each-fact-of-each-place-with-where-it-came-from).
    #[serde(skip)]
    pub priority_from: PriorityFrom,
    /// The id of the elaboration that the launch runs, which an offer gives,
    /// or a tool that starts elaborations with no cloud; none for a launch of
    /// no elaboration
    /// (rollway-keeps-each-elaborations-life-and-the-place-that-runs-it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub elaboration: Option<String>,
}
