//! The files of flume's store's schema, built in, and the check that
//! holds an event to its version's JSON Schema with nothing read from
//! disk.

/// One file of the schema: its version, its name in its version's folder,
/// and its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SchemaFile {
    pub version: u32,
    pub file: &'static str,
    pub text: &'static str,
}

/// The file of the definitions a version's events share.
pub const SHARED: &str = "shared.schema.json";

macro_rules! files {
    ($($version:literal: [$($file:literal),+ $(,)?]),+ $(,)?) => {
        /// Every file of every version of the schema.
        pub const FILES: &[SchemaFile] = &[
            $($(SchemaFile {
                version: $version,
                file: $file,
                text: include_str!(concat!("../schema/v", $version, "/", $file)),
            },)+)+
        ];
    };
}

files! {
    1: [
        "shared.schema.json",
        "AccountMoved.schema.json",
        "AgentAnswered.schema.json",
        "AgentAsking.schema.json",
        "AgentClosed.schema.json",
        "AgentDialog.schema.json",
        "AgentGone.schema.json",
        "AgentHibernated.schema.json",
        "AgentHibernating.schema.json",
        "AgentLost.schema.json",
        "AgentNeverBegun.schema.json",
        "AgentNotOpened.schema.json",
        "AgentPastLimit.schema.json",
        "AgentQuiet.schema.json",
        "AgentReady.schema.json",
        "AgentStarted.schema.json",
        "AnswerClaimLet.schema.json",
        "AnswerClaimed.schema.json",
        "AnswerGiven.schema.json",
        "AnswerTaken.schema.json",
        "BranchClosed.schema.json",
        "BranchOpened.schema.json",
        "ChartTicked.schema.json",
        "ChartWordsRead.schema.json",
        "CheckoutsMoved.schema.json",
        "CluesShown.schema.json",
        "DoneAsked.schema.json",
        "DropAsked.schema.json",
        "EffectBegun.schema.json",
        "EffectFailed.schema.json",
        "EndRecorded.schema.json",
        "FailureRead.schema.json",
        "FinishAsked.schema.json",
        "FixEnded.schema.json",
        "FixLaunched.schema.json",
        "FixRefused.schema.json",
        "ForecastRead.schema.json",
        "HandingMarked.schema.json",
        "HeadMoved.schema.json",
        "HibernateAsked.schema.json",
        "HibernationRefused.schema.json",
        "HibernationStopped.schema.json",
        "HoldAsked.schema.json",
        "HoldLifted.schema.json",
        "LandingRefused.schema.json",
        "LandingRetaken.schema.json",
        "LaunchAsked.schema.json",
        "LaunchDeclined.schema.json",
        "LaunchOffered.schema.json",
        "LeaseTaken.schema.json",
        "LiveControlAnswered.schema.json",
        "LiveControlAsked.schema.json",
        "MessageAsked.schema.json",
        "MessageOffered.schema.json",
        "MessageTaken.schema.json",
        "MessageTakenBack.schema.json",
        "MessageUntaken.schema.json",
        "NeedsSaid.schema.json",
        "OutcomeConfirmed.schema.json",
        "PlaceGone.schema.json",
        "PlaceKept.schema.json",
        "PlaceMade.schema.json",
        "PlaceRemoved.schema.json",
        "PlaceStalled.schema.json",
        "PlaceTidied.schema.json",
        "TidyEnded.schema.json",
        "PriorityAsked.schema.json",
        "PromptReceived.schema.json",
        "PromptSent.schema.json",
        "TrustAnswered.schema.json",
        "BatchHanded.schema.json",
        "ReadinessRan.schema.json",
        "ResumeAsked.schema.json",
        "RetryAsked.schema.json",
        "RoleUnwoken.schema.json",
        "RoomAwaited.schema.json",
        "RoomCarryCleared.schema.json",
        "RoomRead.schema.json",
        "SentBack.schema.json",
        "SessionEnded.schema.json",
        "SessionLeftInPane.schema.json",
        "SessionLetGo.schema.json",
        "StageEndRead.schema.json",
        "StageEnded.schema.json",
        "StageOnHold.schema.json",
        "StageRequeued.schema.json",
        "StageStopped.schema.json",
        "StageStuck.schema.json",
        "StagesUnreached.schema.json",
        "StartRefused.schema.json",
        "StartUncarried.schema.json",
        "StartUnsettled.schema.json",
        "StopAsked.schema.json",
        "SubmissionDecided.schema.json",
        "SubmissionDue.schema.json",
        "SubmissionRead.schema.json",
        "SubmissionTaken.schema.json",
        "SubmissionUnread.schema.json",
        "SubmissionWaits.schema.json",
        "Submitted.schema.json",
        "TidiedPending.schema.json",
        "TidyAsked.schema.json",
        "TraceEnded.schema.json",
        "WaitEnded.schema.json",
        "WaitMarked.schema.json",
        "WaitOpened.schema.json",
        "WaitingRead.schema.json",
        "WordsHanded.schema.json",
        "WorkOver.schema.json",
    ],
}

/// The text of the file of the event named `v<N>.<Name>`, where the schema
/// holds it.
pub fn event_schema(name: &str) -> Option<&'static SchemaFile> {
    let (version, event) = name.strip_prefix('v')?.split_once('.')?;
    let version: u32 = version.parse().ok()?;
    let file = format!("{event}.schema.json");
    FILES
        .iter()
        .find(|held| held.version == version && held.file == file)
}

/// The examples the file of the event named `v<N>.<Name>` gives, each its
/// JSON; none where the schema holds no such event.
pub fn examples(name: &str) -> Vec<serde_json::Value> {
    event_schema(name)
        .and_then(|file| serde_json::from_str::<serde_json::Value>(file.text).ok())
        .and_then(|schema| schema.get("examples").and_then(|e| e.as_array()).cloned())
        .unwrap_or_default()
}

/// The shared definitions of version `version`, where it has them.
pub fn shared(version: u32) -> Option<&'static SchemaFile> {
    FILES
        .iter()
        .find(|held| held.version == version && held.file == SHARED)
}

/// Gives a version's shared definitions for the references to them.
struct Shared(serde_json::Value);

impl jsonschema::Retrieve for Shared {
    fn retrieve(
        &self,
        uri: &jsonschema::Uri<String>,
    ) -> Result<serde_json::Value, Box<dyn std::error::Error + Send + Sync>> {
        if uri.path().as_str().ends_with(&format!("/{SHARED}")) {
            Ok(self.0.clone())
        } else {
            Err(format!("{uri} is no file of the version").into())
        }
    }
}

/// The validator of the event named `name`, its formats checked; or why
/// there is none.
fn validator(name: &str) -> Result<jsonschema::Validator, String> {
    let file = event_schema(name).ok_or_else(|| format!("{name} has no file in the schema"))?;
    let schema: serde_json::Value = serde_json::from_str(file.text)
        .map_err(|error| format!("{}'s schema: {error}", file.file))?;
    let mut options = jsonschema::options()
        .with_draft(jsonschema::Draft::Draft202012)
        .should_validate_formats(true);
    if let Some(shared) = shared(file.version) {
        let shared: serde_json::Value = serde_json::from_str(shared.text)
            .map_err(|error| format!("{}'s shared definitions: {error}", file.version))?;
        options = options.with_retriever(Shared(shared));
    }
    options
        .build(&schema)
        .map_err(|error| format!("{name}'s schema: {error}"))
}

/// The validator of each event, by its name, built once.
fn validators(
) -> &'static std::collections::BTreeMap<&'static str, Result<jsonschema::Validator, String>> {
    static BUILT: std::sync::OnceLock<
        std::collections::BTreeMap<&'static str, Result<jsonschema::Validator, String>>,
    > = std::sync::OnceLock::new();
    BUILT.get_or_init(|| {
        crate::Event::NAMES
            .iter()
            .map(|name| (*name, validator(name)))
            .collect()
    })
}

/// Holds `event` to its version's JSON Schema, as each end does before it
/// reads it: why it fails, naming the event, its place where it has one,
/// and the JSON Pointer of each place it fails at
/// (each-stores-schema-is-closed-json-schema-one-folder-per-version).
pub fn check(event: &crate::Event) -> Result<(), String> {
    let name = event.name();
    let validator = match validators().get(name) {
        Some(Ok(validator)) => validator,
        Some(Err(why)) => return Err(why.clone()),
        None => return Err(format!("{name} has no file in the schema")),
    };
    let json = event.json();
    let failures: Vec<String> = validator
        .iter_errors(&json)
        .map(|error| {
            let at = error.instance_path().as_str().to_string();
            format!("at {} {error}", if at.is_empty() { "/" } else { &at })
        })
        .collect();
    if failures.is_empty() {
        return Ok(());
    }
    let of = event
        .place()
        .map(|place| format!(" of the place {place}"))
        .unwrap_or_default();
    Err(format!(
        "{name}{of} fails its schema: {}",
        failures.join("; ")
    ))
}
