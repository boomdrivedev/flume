//! Claude Code's own settings
//! (a-programs-own-settings-are-given-under-its-name-and-taken-whole-for-each-key):
//! the keys of 2.1.322's settings another of flume's settings, the
//! account or a person owns, each by its path with its owner, which the core refuses
//! where a table's `settings` gives one and leaves out of a named file;
//! and the file the command lists the agent's resolved keys in, one JSON
//! object at `own-settings.json` beside the start's record, which
//! `--settings` names and the release lays over the user's, the
//! project's and the local settings. Every other key is taken as written,
//! `attribution` among them: nothing of flume's is added to a value or
//! read in it. The keys of flume's own for every start are what lets its
//! notices into the session ([`inbox`]) and what turns the program's own
//! notes on or off as `memories` says; a listed start adds those that hold
//! it to its list ([`listed`]). Every fragment of the release this rests on is in
//! [`fragments`], which a test of the check-tools layer finds byte for
//! byte in the release the tree pins.

use super::record::Record;
use super::{inbox, listed};
use flume_seams::{Identity, Memories, Reserved};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// The option that names the file the resolved keys are written in.
pub const FLAG: &str = "--settings";

/// The file's name, in the start's record's folder.
pub const FILE: &str = "own-settings.json";

/// The account's environment, which is an agent's whole environment
/// (an-agent-gets-only-its-prompts-settings-identity-and-place-in-its-login-environment).
const ACCOUNT: &str = "the account's `env`";

/// The account's sign-in, which its configuration home holds.
const SIGN_IN: &str = "the account's sign-in";

/// A person's acceptance of a warning before a mode that widens what an
/// agent may do, which flume never gives
/// (flume-answers-for-an-agent-only-whether-it-may-work-in-the-place).
const PERSON: &str = "a person, who alone accepts the warning it records";

/// Each key 2.1.322's settings hold that the profile reserves, by its
/// path, with its owner and its declaration in the release's settings
/// schema past its name, through the opening of its description: the
/// account's environment, flume's model, effort and mode, the account's
/// credential helpers and sign-in, the hooks of flume's plugin, which the
/// start's ack, the guard and the stop check are read from, the two
/// acceptances of a person's, what a session does with a line that
/// reaches its inbox, which every start gives as [`inbox::ACCEPT`], what
/// the list of a session decides, and the program's own notes.
const RESERVED: [(&str, &str, &str); 24] = [
    (
        "env",
        ACCOUNT,
        "()=>Ke(()=>d_()).describe(\"Environment variables to set for Claude Code sessions\")",
    ),
    (
        "model",
        "flume's `model`",
        "()=>o().optional().describe(\"Override the default model used by Claude Code\")",
    ),
    (
        "effortLevel",
        "flume's `effort`",
        "()=>B([\"low\",\"medium\",\"high\",\"xhigh\"]).optional().catch(void 0).describe(\"Persisted effort level for supported models.\")",
    ),
    (
        "permissions.defaultMode",
        "flume's `mode`",
        "sl(ZS,B([...eN,...Nr(e)])).optional().describe(\"Default permission mode when Claude Code needs access",
    ),
    (
        "apiKeyHelper",
        SIGN_IN,
        "()=>o().optional().describe(\"Path to a script that outputs authentication values\")",
    ),
    (
        "awsAuthRefresh",
        SIGN_IN,
        "()=>o().optional().describe(\"Path to a script that refreshes AWS authentication\")",
    ),
    (
        "awsCredentialExport",
        SIGN_IN,
        "()=>o().optional().describe(\"Path to a script that exports AWS credentials\")",
    ),
    (
        "gcpAuthRefresh",
        SIGN_IN,
        "()=>o().optional().describe(\"Command to refresh GCP authentication",
    ),
    (
        "otelHeadersHelper",
        SIGN_IN,
        "()=>o().optional().describe(\"Path to a script that outputs OpenTelemetry headers\")",
    ),
    (
        "forceLoginMethod",
        SIGN_IN,
        "()=>B([\"claudeai\",\"console\",\"gateway\"]).optional().catch(void 0).describe('Force a specific login method",
    ),
    (
        "forceLoginOrgUUID",
        SIGN_IN,
        "()=>Ue([o(),A(o())]).optional().describe(\"Organization UUID to require for OAuth login.",
    ),
    (
        "disableAllHooks",
        "flume's plugin",
        "()=>I().optional().describe(\"Disable all hooks and statusLine execution",
    ),
    (
        "skipDangerousModePermissionPrompt",
        PERSON,
        "()=>I().optional().describe(\"Whether the user has accepted the bypass permissions mode dialog\")",
    ),
    (
        "skipAutoPermissionPrompt",
        PERSON,
        "I().optional().describe(\"Whether the user has accepted the auto mode opt-in dialog\")",
    ),
    (inbox::SETTING, NOTICES, INBOUND),
    (
        "enableAllProjectMcpServers",
        LIST,
        "()=>I().optional().describe(\"Whether to automatically approve all MCP servers in the project\")",
    ),
    (
        "enabledMcpjsonServers",
        LIST,
        "()=>A(o()).optional().describe(\"List of approved MCP servers from .mcp.json\")",
    ),
    (
        "disabledMcpjsonServers",
        LIST,
        "()=>A(o()).optional().describe(\"List of rejected MCP servers from .mcp.json\")",
    ),
    (
        "allowedMcpServers",
        LIST,
        "()=>Ke(()=>A(lo())).describe(\"Enterprise allowlist of the MCP servers users may use.",
    ),
    (
        "deniedMcpServers",
        LIST,
        "()=>Ke(()=>A(co())).describe(\"Enterprise denylist of MCP servers that are explicitly blocked.",
    ),
    (
        listed::OVERRIDES,
        LIST,
        "()=>me(o(),B([\"on\",\"name-only\",\"user-invocable-only\",\"off\"])).optional().describe('Per-skill listing overrides keyed by skill name.",
    ),
    (
        listed::NO_BUNDLED,
        LIST,
        "()=>I().optional().describe(\"Disable the skills and workflows that ship with Claude Code:",
    ),
    (
        listed::PLUGINS_ON,
        LIST,
        "()=>me(o(),Kd()).optional().describe('Enabled plugins using plugin-id@marketplace-id format.",
    ),
    (
        AUTO_MEMORY,
        MEMORIES,
        "()=>I().optional().describe(\"Enable auto-memory for this project.",
    ),
];

/// The list of what a session holds
/// (flume-gives-each-agent-only-the-servers-it-lists).
const LIST: &str = "the list of what a session holds";

/// flume's `memories`, which says whether the program's own notes are read
/// and saved.
const MEMORIES: &str = "flume's `memories`";

/// The key that turns the program's own notes on and off.
pub const AUTO_MEMORY: &str = "autoMemoryEnabled";

/// The variable that outranks [`AUTO_MEMORY`], in both directions: `1` for
/// off and `0` for on.
pub const NO_AUTO_MEMORY: &str = "CLAUDE_CODE_DISABLE_AUTO_MEMORY";

/// The key of the folder of those notes, which a repository's settings may
/// not give.
pub const NOTES_FOLDER: &str = "autoMemoryDirectory";

/// The keys of the account's sign-in.
pub fn sign_in() -> impl Iterator<Item = &'static str> {
    RESERVED
        .iter()
        .filter(|(_, owner, _)| *owner == SIGN_IN)
        .map(|(key, _, _)| *key)
}

/// What to write in the place of `key`, given as `value`: `memories` for
/// [`AUTO_MEMORY`], in the word that means the value.
pub fn instead(key: &str, value: &Value) -> Option<String> {
    let memories = match (key, value) {
        (AUTO_MEMORY, Value::Bool(true)) => Memories::Program,
        (AUTO_MEMORY, _) => Memories::Off,
        _ => return None,
    };
    Some(format!(
        "`memories = \"{}\"` in `[agents]` in its place",
        memories.word()
    ))
}

/// flume's notices, which reach a session by its inbox
/// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
const NOTICES: &str = "flume's notices";

/// The declaration of [`inbox::SETTING`] in the release's settings schema,
/// past its name, through the opening of its description.
pub(super) const INBOUND: &str =
    "()=>B($un).optional().catch(void 0).describe(\"Inbound cross-session peer messages";

/// The keys the profile reserves, by their paths, each with its owner
/// (a-programs-own-settings-are-given-under-its-name-and-taken-whole-for-each-key).
pub fn reserved() -> Vec<Reserved> {
    RESERVED
        .iter()
        .map(|(key, owner, _)| Reserved {
            key: key.to_string(),
            owner: owner.to_string(),
        })
        .collect()
}

/// The file the start `identity` names in `folder` is given its resolved
/// keys by: `<folder>/claude/<identity>/own-settings.json`, beside its
/// record.
pub fn file(folder: &str, identity: &Identity) -> PathBuf {
    Record::at(folder, identity).dir().join(FILE)
}

/// The file's text: `own`, the start's keys, as one JSON object, its keys
/// in order and each value as it was given, with what flume gives every
/// start: [`inbox::SETTING`] as [`inbox::ACCEPT`], so a notice needs no
/// approval (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice),
/// and the program's own notes on or off as `memories` says, by the key and
/// by the variable that outranks it, over what the account's settings and
/// environment say. The `env` here holds that one variable alone, no
/// secret.
pub fn text(own: &BTreeMap<String, Value>, memories: Memories) -> String {
    let on = memories == Memories::Program;
    let mut given = own.clone();
    given.insert(inbox::SETTING.into(), inbox::ACCEPT.into());
    given.insert(AUTO_MEMORY.into(), on.into());
    given.insert(
        "env".into(),
        serde_json::json!({ NO_AUTO_MEMORY: if on { "0" } else { "1" } }),
    );
    let mut text = serde_json::to_string(&given).expect("own settings as JSON");
    text.push('\n');
    text
}

/// The source fragments of 2.1.322 the way rests on, each named and as
/// the release's program holds it: the option of one value that names a
/// settings file or JSON, its sources' order with the flag's after the
/// user's, the project's and the local settings, the merge that joins a
/// source's lists with those beneath it and takes the later source's
/// value otherwise, each reserved key as its settings schema declares it,
/// and the `attribution` schema's commit and pull request texts, each
/// saying an empty string hides attribution. `attribution` is no reserved
/// key: its texts pin the docs' worked example, not a key the profile
/// treats apart.
pub fn fragments() -> Vec<(&'static str, String)> {
    let mut fragments = vec![
        (
            "the option that names the settings",
            format!("\"{FLAG} <file-or-json>\",\"Path to a settings JSON file or a JSON string to load additional settings from\""),
        ),
        (
            "the sources' order, the flag's after the user's, the project's and the local",
            "return[\"userSettings\",\"projectSettings\",\"localSettings\",\"flagSettings\",\"policySettings\"]".into(),
        ),
        (
            "the merge joining a source's lists with those beneath it",
            "if(Array.isArray(e)&&Array.isArray(n)){if(r===\"fallbackModel\")return n;return L([...e,...n])}".into(),
        ),
    ];
    fragments.extend(RESERVED.iter().map(|(key, _, schema)| {
        let name = key.rsplit('.').next().expect("a key");
        (
            "a reserved key as the settings schema declares it",
            format!("{name}:{schema}"),
        )
    }));
    fragments.extend([
        (
            "the attribution of a commit",
            "Attribution text for git commits, including any trailers. Empty string hides attribution.".to_string(),
        ),
        (
            "the attribution of a pull request",
            "Attribution text for pull request descriptions. Empty string hides attribution.".into(),
        ),
    ]);
    fragments
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_fragments_are_written_as_the_release_writes_them() {
        let fragments: Vec<String> = fragments().into_iter().map(|(_, text)| text).collect();
        assert_eq!(
            fragments,
            [
                r#""--settings <file-or-json>","Path to a settings JSON file or a JSON string to load additional settings from""#,
                r#"return["userSettings","projectSettings","localSettings","flagSettings","policySettings"]"#,
                r#"if(Array.isArray(e)&&Array.isArray(n)){if(r==="fallbackModel")return n;return L([...e,...n])}"#,
                r#"env:()=>Ke(()=>d_()).describe("Environment variables to set for Claude Code sessions")"#,
                r#"model:()=>o().optional().describe("Override the default model used by Claude Code")"#,
                r#"effortLevel:()=>B(["low","medium","high","xhigh"]).optional().catch(void 0).describe("Persisted effort level for supported models.")"#,
                r#"defaultMode:sl(ZS,B([...eN,...Nr(e)])).optional().describe("Default permission mode when Claude Code needs access"#,
                r#"apiKeyHelper:()=>o().optional().describe("Path to a script that outputs authentication values")"#,
                r#"awsAuthRefresh:()=>o().optional().describe("Path to a script that refreshes AWS authentication")"#,
                r#"awsCredentialExport:()=>o().optional().describe("Path to a script that exports AWS credentials")"#,
                r#"gcpAuthRefresh:()=>o().optional().describe("Command to refresh GCP authentication"#,
                r#"otelHeadersHelper:()=>o().optional().describe("Path to a script that outputs OpenTelemetry headers")"#,
                r#"forceLoginMethod:()=>B(["claudeai","console","gateway"]).optional().catch(void 0).describe('Force a specific login method"#,
                r#"forceLoginOrgUUID:()=>Ue([o(),A(o())]).optional().describe("Organization UUID to require for OAuth login."#,
                r#"disableAllHooks:()=>I().optional().describe("Disable all hooks and statusLine execution"#,
                r#"skipDangerousModePermissionPrompt:()=>I().optional().describe("Whether the user has accepted the bypass permissions mode dialog")"#,
                r#"skipAutoPermissionPrompt:I().optional().describe("Whether the user has accepted the auto mode opt-in dialog")"#,
                r#"crossSessionInbound:()=>B($un).optional().catch(void 0).describe("Inbound cross-session peer messages"#,
                r#"enableAllProjectMcpServers:()=>I().optional().describe("Whether to automatically approve all MCP servers in the project")"#,
                r#"enabledMcpjsonServers:()=>A(o()).optional().describe("List of approved MCP servers from .mcp.json")"#,
                r#"disabledMcpjsonServers:()=>A(o()).optional().describe("List of rejected MCP servers from .mcp.json")"#,
                r#"allowedMcpServers:()=>Ke(()=>A(lo())).describe("Enterprise allowlist of the MCP servers users may use."#,
                r#"deniedMcpServers:()=>Ke(()=>A(co())).describe("Enterprise denylist of MCP servers that are explicitly blocked."#,
                r#"skillOverrides:()=>me(o(),B(["on","name-only","user-invocable-only","off"])).optional().describe('Per-skill listing overrides keyed by skill name."#,
                r#"disableBundledSkills:()=>I().optional().describe("Disable the skills and workflows that ship with Claude Code:"#,
                r#"enabledPlugins:()=>me(o(),Kd()).optional().describe('Enabled plugins using plugin-id@marketplace-id format."#,
                r#"autoMemoryEnabled:()=>I().optional().describe("Enable auto-memory for this project."#,
                "Attribution text for git commits, including any trailers. Empty string hides attribution.",
                "Attribution text for pull request descriptions. Empty string hides attribution.",
            ]
        );
    }

    #[test]
    fn the_file_is_beside_the_starts_record() {
        let identity = Identity {
            repository: "/repository".into(),
            place: "fix--one".into(),
            stage: "code".into(),
            start: 2,
            resume: 0,
        };
        assert_eq!(
            file("/state/places/fix--one", &identity),
            Record::at("/state/places/fix--one", &identity)
                .dir()
                .join("own-settings.json")
        );
    }

    #[test]
    fn the_text_is_one_json_object_of_the_keys_as_given_and_flumes_own() {
        let own = BTreeMap::from([
            ("tui".to_string(), json!("fullscreen")),
            (
                "attribution".to_string(),
                json!({ "commit": "", "pr": "", "sessionUrl": false }),
            ),
        ]);
        assert_eq!(
            text(&own, Memories::Off),
            "{\"attribution\":{\"commit\":\"\",\"pr\":\"\",\"sessionUrl\":false},\"autoMemoryEnabled\":false,\"crossSessionInbound\":\"accept\",\"env\":{\"CLAUDE_CODE_DISABLE_AUTO_MEMORY\":\"1\"},\"tui\":\"fullscreen\"}\n"
        );
        assert_eq!(
            text(&BTreeMap::new(), Memories::Program),
            "{\"autoMemoryEnabled\":true,\"crossSessionInbound\":\"accept\",\"env\":{\"CLAUDE_CODE_DISABLE_AUTO_MEMORY\":\"0\"}}\n"
        );
    }
}
