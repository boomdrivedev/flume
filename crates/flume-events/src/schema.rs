//! The files of flume's store's schema, built in, so a reader holds an
//! event to its version's JSON Schema with nothing read from disk.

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
        "EndRecorded.schema.json",
        "LaunchOffered.schema.json",
        "LeaseTaken.schema.json",
        "LiveControlAnswered.schema.json",
        "LiveControlAsked.schema.json",
        "PlaceLaunched.schema.json",
        "PlacePhaseChanged.schema.json",
        "PlaceRemoved.schema.json",
        "QuestionAnswered.schema.json",
        "QuestionAsked.schema.json",
        "StageChanged.schema.json",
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

/// The shared definitions of version `version`, where it has them.
pub fn shared(version: u32) -> Option<&'static SchemaFile> {
    FILES
        .iter()
        .find(|held| held.version == version && held.file == SHARED)
}
