//! The plugins of a listed start: where each is found, the hooks that must
//! stand in it, and the view of it that the start loads in its place, a
//! folder of the start's own that holds the plugin's manifest, its hooks and
//! what they run, and the named skills and sub-agents alone. No setting of
//! the program's hides one skill of a plugin that `--plugin-dir` loads.
//! Nothing in the plugin's own folder is changed
//! (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).

use super::found::Found;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// The option that loads one plugin.
pub const FLAG: &str = "--plugin-dir";

/// The account's own list of plugin folders, joined as `PATH` is. The
/// program loads each whole, so a listed start gives it empty.
pub const DIRS: &str = "CLAUDE_CODE_PLUGIN_DIRS";

/// The folder of a plugin's manifest, and the manifest in it.
const MANIFEST_DIR: &str = ".claude-plugin";
const MANIFEST: &str = "plugin.json";

/// The hooks of a plugin whose manifest names no other file.
const HOOKS: &str = "hooks/hooks.json";

/// What a view leaves out of a plugin: its folder of the manifest, which the
/// view writes, and each thing that would put a skill, a command, a
/// sub-agent or a server in the session unnamed.
const LEFT_OUT: [&str; 6] = [
    MANIFEST_DIR,
    "skills",
    "commands",
    "agents",
    ".mcp.json",
    "SKILL.md",
];

/// The keys of a manifest that name such things.
const KEYS_LEFT_OUT: [&str; 4] = ["skills", "commands", "agents", "mcpServers"];

/// A hook that must stand in a plugin, since it guards the work.
struct Guard {
    plugin: &'static str,
    event: &'static str,
    /// Each tool that its matcher must take, none for an event with none.
    tools: &'static [&'static str],
    /// When it runs, as a person reads it.
    when: &'static str,
    /// What its command holds.
    runs: &'static str,
    /// Whether `runs` is a file of the plugin's.
    file: bool,
}

/// Each hook that must stand in the plugin of a tool of the family.
const GUARDS: [Guard; 4] = [
    Guard {
        plugin: "boom",
        event: "SessionStart",
        tools: &[],
        when: "at the session's start",
        runs: "boom hook session-start",
        file: false,
    },
    Guard {
        plugin: "boom",
        event: "PreToolUse",
        tools: &["Edit", "Write"],
        when: "before an edit",
        runs: "boom hook pre-tool-use",
        file: false,
    },
    Guard {
        plugin: "sluice",
        event: "SessionStart",
        tools: &[],
        when: "at the session's start",
        runs: "scripts/session-context.sh",
        file: true,
    },
    Guard {
        plugin: "sluice",
        event: "PreToolUse",
        tools: &["Bash"],
        when: "before a shell command",
        runs: "scripts/guard.sh",
        file: true,
    },
];

/// The manifest of the plugin at `folder`; none where there is none that
/// reads.
fn manifest(folder: &Path) -> Option<serde_json::Map<String, Value>> {
    let text = fs::read_to_string(folder.join(MANIFEST_DIR).join(MANIFEST)).ok()?;
    match serde_json::from_str(&text) {
        Ok(Value::Object(manifest)) => Some(manifest),
        _ => None,
    }
}

/// Whether the plugin at `folder` is named `name` in its manifest.
fn is(folder: &Path, name: &str) -> bool {
    manifest(folder).is_some_and(|manifest| manifest.get("name") == Some(&name.into()))
}

/// The folder of the plugin `name`: the one that the host gives in
/// `folders`, else the one of that name among the account's own, `listed`.
/// Or why the start is refused, naming the plugin and `[plugins]`.
pub fn found(
    name: &str,
    folders: &BTreeMap<String, String>,
    listed: Option<&String>,
) -> Result<PathBuf, String> {
    if let Some(folder) = folders.get(name) {
        let folder = PathBuf::from(folder);
        return if is(&folder, name) {
            Ok(folder)
        } else {
            Err(format!(
                "it uses the plugin `{name}`, and {}, which the host's `[plugins]` gives for it, holds no plugin of that name",
                folder.display()
            ))
        };
    }
    listed
        .into_iter()
        .flat_map(std::env::split_paths)
        .find(|folder| is(folder, name))
        .ok_or_else(|| flume_seams::no_plugin(name))
}

/// The hooks of the plugin at `folder`, each event's list as its file
/// gives it; none where no file reads.
fn hooks(folder: &Path) -> Option<Value> {
    let named = manifest(folder).and_then(|manifest| {
        let named = manifest.get("hooks")?;
        match named {
            Value::Object(_) => Some(Ok(named.clone())),
            Value::String(file) => Some(Err(file.clone())),
            _ => None,
        }
    });
    let read = |file: &str| {
        let text = fs::read_to_string(folder.join(file)).ok()?;
        serde_json::from_str::<Value>(&text).ok()
    };
    let own = read(HOOKS);
    let whole = match named {
        Some(Ok(inline)) => Some(inline),
        Some(Err(file)) => read(&file).or(own),
        None => own,
    }?;
    Some(whole.get("hooks").cloned().unwrap_or(whole))
}

/// Whether `matcher` takes `tool`: none, an empty one and `*` take each
/// tool, and names joined by `|` those tools alone.
fn takes(matcher: Option<&str>, tool: &str) -> bool {
    match matcher {
        None | Some("" | "*" | ".*") => true,
        Some(names) => names.split('|').any(|name| name.trim() == tool),
    }
}

/// Whether `hooks` holds, at `event`, a command with `runs` for `tool`.
fn runs(hooks: &Value, event: &str, tool: Option<&str>, runs: &str) -> bool {
    hooks[event].as_array().into_iter().flatten().any(|entry| {
        tool.is_none_or(|tool| takes(entry["matcher"].as_str(), tool))
            && entry["hooks"].as_array().into_iter().flatten().any(|hook| {
                hook["command"]
                    .as_str()
                    .is_some_and(|run| run.contains(runs))
            })
    })
}

/// Whether each hook that must stand in the plugin `name` stands at
/// `folder`, or why the start is refused, naming the plugin, the event and
/// the hook.
pub fn guarded(name: &str, folder: &Path) -> Result<(), String> {
    let hooks = hooks(folder).unwrap_or_default();
    for guard in GUARDS.iter().filter(|guard| guard.plugin == name) {
        let missing = |what: String| {
            Err(format!(
                "the plugin `{name}` at {} does not hold its hook {}, `{}` at `{}`: {what}",
                folder.display(),
                guard.when,
                guard.runs,
                guard.event,
            ))
        };
        let tools: Vec<Option<&str>> = match guard.tools {
            [] => vec![None],
            tools => tools.iter().copied().map(Some).collect(),
        };
        for tool in tools {
            if !runs(&hooks, guard.event, tool, guard.runs) {
                return missing(match tool {
                    Some(tool) => format!("its {HOOKS} runs none for `{tool}`"),
                    None => format!("its {HOOKS} runs none"),
                });
            }
        }
        if guard.file && !folder.join(guard.runs).is_file() {
            return missing("the file is not there".into());
        }
    }
    Ok(())
}

/// Whether flume's own plugin at `folder` gives each event that `own`, the
/// hooks the binary holds, gives, and its `module`; or why the start is
/// refused.
pub fn own_guarded(folder: &Path, own: &str, module: &str) -> Result<(), String> {
    let held = hooks(folder).unwrap_or_default();
    let own: Value = serde_json::from_str(own).expect("flume's hooks as JSON");
    for event in own["hooks"].as_object().into_iter().flatten() {
        if held[event.0].as_array().is_none_or(Vec::is_empty) {
            return Err(format!(
                "flume's own plugin at {} does not hold its hook at `{}`",
                folder.display(),
                event.0
            ));
        }
    }
    if !folder.join(module).is_file() {
        return Err(format!(
            "flume's own plugin at {} does not hold its hooks module, {module}",
            folder.display()
        ));
    }
    Ok(())
}

/// A folder that a start loads in place of a plugin's: each file it holds
/// with its text, and each link with what it leads to, by absolute paths.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct View {
    pub folder: PathBuf,
    pub files: BTreeMap<String, String>,
    pub links: BTreeMap<String, String>,
}

/// The view under a start's own `dir` of the plugin `name` at `folder`, with
/// the `skills`, its commands among them, and the `subagents` named of it,
/// each by its name there.
pub fn view(dir: &Path, name: &str, folder: &Path, skills: &[&str], subagents: &[&str]) -> View {
    let mut view = View {
        folder: dir.join("plugins").join(name),
        ..View::default()
    };
    let text = |path: &Path| path.to_string_lossy().into_owned();
    let mut manifest = manifest(folder).unwrap_or_default();
    manifest.retain(|key, _| !KEYS_LEFT_OUT.contains(&key.as_str()));
    let manifest = serde_json::to_string_pretty(&manifest).expect("a manifest as JSON");
    view.files.insert(
        text(&view.folder.join(MANIFEST_DIR).join(MANIFEST)),
        format!("{manifest}\n"),
    );
    let mut link = |file: &Path| {
        view.links
            .insert(text(&view.folder.join(file)), text(&folder.join(file)));
    };
    for entry in entries(folder) {
        if !LEFT_OUT.contains(&entry.as_str()) {
            link(Path::new(&entry));
        }
    }
    for entry in entries(&folder.join(MANIFEST_DIR)) {
        if entry != MANIFEST {
            link(&Path::new(MANIFEST_DIR).join(entry));
        }
    }
    let found = Found::under(folder);
    for file in skills.iter().flat_map(|name| found.skill_files(name)) {
        link(file);
    }
    for file in subagents.iter().filter_map(|name| found.agents.get(*name)) {
        link(file);
    }
    view
}

/// The names in `folder`, in order.
fn entries(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}
