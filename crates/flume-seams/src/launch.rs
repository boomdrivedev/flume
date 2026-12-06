//! A caller's launch (2, 7, 8).

use crate::{Seconds, Settings};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// One ask to start a piece of work: a repository, a kind, a name, a
/// base, and the caller's brief, settings, stages on hold with their
/// words, submission's hold, mark, priority, recipients, stall bound,
/// stream and intent (2, 7, 8, 70, 130, 143, 147).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Launch {
    pub repository: String,
    pub kind: String,
    pub name: String,
    pub base: String,
    pub brief: Option<String>,
    /// A declaration the launch carries, as the kinds seam reads it (19).
    pub declaration: Option<String>,
    /// Settings for each stage's agent, by stage name (32).
    pub settings: BTreeMap<String, Settings>,
    /// Settings for every stage's agent, which a stage's own come before
    /// (7, 32).
    #[serde(default)]
    pub every_stage: Settings,
    /// The stages it puts on hold (47).
    pub hold: Vec<String>,
    pub hold_submission: bool,
    pub mark: Option<String>,
    /// The words of each hold, by stage name: why the stage waits on its
    /// caller (7, 130).
    #[serde(default)]
    pub hold_words: BTreeMap<String, String>,
    /// The place's priority, higher first, zero where the caller gives
    /// none (7, 70).
    #[serde(default)]
    pub priority: i64,
    /// The recipients of the place's ends (7, 43).
    #[serde(default)]
    pub recipients: Vec<String>,
    /// How long the place may wait on its caller under no hold's words
    /// before it is stalled; five minutes where none is given (130).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stall_after: Option<Seconds>,
    /// The stream the place runs in, which the host must declare; none
    /// where the caller names none (7, 143).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stream: Option<String>,
    /// The intent the place serves, by its name; none where the caller
    /// names none, and its repository and base give it (7, 147).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intent: Option<String>,
    /// The place the launching command runs in, as its environment's
    /// `FLUME_PLACE` names it: where that place is a role's run, a launch
    /// naming no recipient reports to the run's address (7, 132, 214).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_place: Option<crate::PlaceId>,
    /// The drive the launch names, by its id; none where the caller names
    /// none. The place takes it where an attachment of the host names it,
    /// and the drive `local` otherwise
    /// (a-places-drive-is-the-one-its-launch-names).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drive: Option<String>,
    /// The launch's parameters, a caller's text, which flume keeps whole
    /// in the place's own folder and reads no word of; none where the
    /// caller gives none
    /// (a-launch-carries-parameters-that-flume-never-reads).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<String>,
}
