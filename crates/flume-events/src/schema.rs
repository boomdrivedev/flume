//! The files of flume's store's schema, built into the binary. The module
//! also checks an event against its version's JSON Schema. The check reads
//! nothing from disk.

/// One file of the schema: its version, its file name in the version's
/// folder, and its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SchemaFile {
    pub version: u32,
    pub file: &'static str,
    pub text: &'static str,
}

/// The file of the definitions that the events of one version share.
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
        "LaunchOffered.schema.json",
        "LeaseTaken.schema.json",
        "LiveControlAnswered.schema.json",
        "LiveControlAsked.schema.json",
        "MoveAnswered.schema.json",
        "MoveMade.schema.json",
        "PlaceEnded.schema.json",
        "PlaceLaunched.schema.json",
        "QuestionAnswered.schema.json",
        "QuestionAsked.schema.json",
        "QuestionHeld.schema.json",
        "QuestionHoldEnded.schema.json",
        "QuestionMovesChanged.schema.json",
        "QuestionWordsChanged.schema.json",
        "StageEnded.schema.json",
        "StageStarted.schema.json",
    ],
    2: [
        "shared.schema.json",
        "StageEnded.schema.json",
    ],
}

/// The schema file of the event called `v<N>.<Name>`. It is none when the
/// schema holds no such file.
pub fn event_schema(name: &str) -> Option<&'static SchemaFile> {
    let (version, event) = name.strip_prefix('v')?.split_once('.')?;
    let version: u32 = version.parse().ok()?;
    let file = format!("{event}.schema.json");
    FILES
        .iter()
        .find(|held| held.version == version && held.file == file)
}

/// The file of shared definitions of version `version`. It is none when
/// the version has no such file.
pub fn shared(version: u32) -> Option<&'static SchemaFile> {
    FILES
        .iter()
        .find(|held| held.version == version && held.file == SHARED)
}

/// Gives the shared definitions of a version to the references that point
/// at them.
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

/// Builds the validator of the event called `name`. The validator also
/// checks formats. The error says why no validator can be built.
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

/// The validator of each event, by the event's name. It is built once.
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

/// Checks `event` against the JSON Schema of its version. Each end checks an
/// event this way before it reads it
/// (each-stores-schema-is-closed-json-schema-one-folder-per-version). The
/// error names the event and the event's place, if it has one. It gives the
/// JSON Pointer of each location that fails.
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
