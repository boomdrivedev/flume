//! A session of Claude Code that holds what its start lists and no more:
//! what the profile finds of the list before anything opens, and the
//! options, the settings and the files that hold the session to it
//! (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name,
//! flume-gives-each-agent-only-the-servers-it-lists).
//!
//! `--setting-sources project` drops the person's settings, with their
//! skills, plugins, hooks and servers, and keeps the repository's;
//! `--strict-mcp-config` loads the servers of the start's file alone; and
//! `--tools` gives those tools alone. `--tools` and `--mcp-config` read on
//! until the next option, so neither stands last. Every
//! word of the release this rests on is in [`fragments`], which a test of
//! the check-tools layer finds in the release the tree pins.

use super::account::{Account, CONSENTS};
use super::found::Found;
use super::{plugins, settings, PLUGIN};
use flume_seams::{Contents, Held, Layer, Missing, Named, PluginHeld, Servers, Tool, What, Why};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const SOURCES_FLAG: &str = "--setting-sources";
pub const SOURCES: &str = "project";
pub const STRICT_FLAG: &str = "--strict-mcp-config";
pub const SERVERS_FLAG: &str = "--mcp-config";
pub const TOOLS_FLAG: &str = "--tools";

/// The keys of the start's settings that turn the unnamed off.
pub const NO_BUNDLED: &str = "disableBundledSkills";
pub const OVERRIDES: &str = "skillOverrides";
pub const PLUGINS_ON: &str = "enabledPlugins";

/// The skills of the program's own that [`NO_BUNDLED`] leaves.
pub const OWN_SKILLS: [&str; 2] = ["doctor", "plugin-authoring"];

/// The plugin of the program's own that holds a skill.
pub const OWN_PLUGIN: &str = "cc-plugin-plugin-authoring@builtin";

/// The program's own sub-agents.
pub const OWN_SUBAGENTS: [&str; 7] = [
    "claude",
    "claude-code-guide",
    "Explore",
    "general-purpose",
    "Plan",
    "statusline-setup",
    "web-fetch",
];

/// The tool that starts sub-agents, given where one is named.
pub const SUBAGENTS: &str = "Agent";

/// The tool that finds a server's tools, given with any server, so their
/// descriptions wait until they are asked for.
pub const FINDER: &str = "ToolSearch";

/// The file of servers, in a repository and in a start's own folder.
const REPOSITORYS_SERVERS: &str = ".mcp.json";
const SERVERS: &str = "servers.json";

/// The key both files give their servers under.
const SERVERS_KEY: &str = "mcpServers";

/// flume's own plugin and its server.
const FLUME: &str = "flume";

/// The release that [`TOOLS`] is made for, the one that the tree pins: a
/// tool that a later release has is on the list only once the list is made
/// again.
pub const TOOLS_OF: &str = "2.1.322";

/// Each tool that a table can name, by flume's word, with the program's
/// tools that the word means.
pub const TOOLS: [(Tool, &[&str]); 8] = [
    (Tool::Shell, &["Bash"]),
    (Tool::Wait, &["Monitor", "TaskStop"]),
    (Tool::Skill, &["Skill"]),
    (Tool::Read, &["Read"]),
    (Tool::Edit, &["Edit"]),
    (Tool::Write, &["Write"]),
    (Tool::Search, &["WebSearch"]),
    (Tool::Fetch, &["WebFetch"]),
];

/// What leads the name of a server's tool, `mcp__<server>__<tool>`.
const SERVERS_TOOL: &str = "mcp__";

/// The program's tools that `word` means, none where the list has no such
/// word.
fn tools(word: &str) -> Option<&'static [&'static str]> {
    TOOLS
        .iter()
        .find(|(tool, _)| tool.word() == word)
        .map(|(_, tools)| *tools)
}

/// Why a table cannot name the tool `name`, where [`TOOLS`] has no such
/// word: in words that give the closest one, or the word for a tool that is
/// named as the program names it, and the release that the list is for. A
/// server's tool is refused too, since no table lists a server
/// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
pub fn tool_listed(name: &str) -> Result<(), String> {
    if tools(name).is_some() {
        return Ok(());
    }
    if let Some((server, _)) = name
        .strip_prefix(SERVERS_TOOL)
        .and_then(|rest| rest.split_once("__"))
    {
        return Err(format!(
            "`{name}` is a tool of the server `{server}`, which the stage does not list; an agent has each tool of the servers that it is given, with none of them named here"
        ));
    }
    let words = TOOLS.map(|(tool, _)| tool.word());
    let meant = TOOLS
        .iter()
        .find(|(_, tools)| tools.contains(&name))
        .map(|(tool, _)| tool.word());
    let closest = meant
        .or_else(|| weir_policy::closest(name, words))
        .map(|word| format!("; the closest is `{word}`"))
        .unwrap_or_default();
    let words = words.map(|word| format!("`{word}`")).join(", ");
    Err(format!(
        "`{name}` is no tool on flume's list for Claude Code {TOOLS_OF}{closest}; the list has {words}"
    ))
}

/// flume's own servers, as its plugin gives them for `binary`.
fn own_servers(binary: &Path) -> Map<String, Value> {
    let (path, text) = PLUGIN
        .iter()
        .find(|(path, _)| *path == REPOSITORYS_SERVERS)
        .expect("the plugin's servers");
    match serde_json::from_str::<Value>(&super::written(path, text, binary)) {
        Ok(mut file) => match file[SERVERS_KEY].take() {
            Value::Object(servers) => servers,
            _ => Map::new(),
        },
        Err(_) => Map::new(),
    }
}

/// The servers of the repository's file at `location`, none where it has
/// none; or why the start is refused, naming the file and its fault.
fn repositorys_servers(location: &Path) -> Result<Map<String, Value>, String> {
    let file = location.join(REPOSITORYS_SERVERS);
    let refused = |why: String| {
        Err(format!(
            "the repository's servers, {}, do not read: {why}",
            file.display()
        ))
    };
    let text = match std::fs::read_to_string(&file) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Map::new()),
        Err(error) => return refused(error.to_string()),
    };
    match serde_json::from_str::<Value>(&text) {
        Ok(Value::Object(mut keys)) => match keys.remove(SERVERS_KEY) {
            None => Ok(Map::new()),
            Some(Value::Object(servers)) => Ok(servers),
            Some(_) => refused(format!("its `{SERVERS_KEY}` is no JSON object")),
        },
        Ok(_) => refused("it is no JSON object".into()),
        Err(error) => refused(error.to_string()),
    }
}

/// The name of `named` within the plugin `plugin`, written
/// `<plugin>:<name>`.
fn within<'a>(named: &'a str, plugin: &str) -> Option<&'a str> {
    named.strip_prefix(plugin)?.strip_prefix(':')
}

/// Each of `names` that is the plugin `plugin`'s, by its name within it.
fn each_within<'a>(names: &'a [Named], plugin: &str) -> Vec<&'a str> {
    names
        .iter()
        .filter_map(|named| within(&named.name, plugin))
        .collect()
}

/// Where the profile looks for what a list names.
struct Places {
    /// The repository's own.
    repository: Found,
    /// Each plugin of the start, by its name.
    plugins: Vec<(String, Found)>,
}

impl Places {
    fn of(location: &Path, plugins: &[(String, PathBuf)]) -> Places {
        Places {
            repository: Found::under(&location.join(".claude")),
            plugins: plugins
                .iter()
                .map(|(name, folder)| (name.clone(), Found::under(folder)))
                .collect(),
        }
    }

    /// Whether `name` is there by `has`, in the repository or in the plugin
    /// that leads it.
    fn has(&self, name: &str, has: impl Fn(&Found, &str) -> bool) -> bool {
        has(&self.repository, name)
            || self
                .plugins
                .iter()
                .any(|(plugin, found)| within(name, plugin).is_some_and(|own| has(found, own)))
    }

    /// Where a name was looked for, as a person reads it.
    fn looked_in(&self) -> Vec<String> {
        std::iter::once("the repository's .claude".to_string())
            .chain(
                self.plugins
                    .iter()
                    .map(|(plugin, _)| format!("the plugin {plugin}")),
            )
            .collect()
    }
}

/// What the start in the place at `location` holds of `contents`, under the
/// account whose settings are `account` and whose plugin folders are
/// `listed`, with flume's own plugin at `own` for `binary`: each named thing
/// that is there, and each that is not. Or why the start is refused before
/// anything opens: a plugin, a hook, a consent or a file that must be there.
pub fn holds(
    location: &Path,
    own: &Path,
    binary: &Path,
    account: &Account,
    listed: Option<&String>,
    contents: &Contents,
) -> Result<Held, String> {
    account.consent(contents.mode.as_deref())?;
    let (_, hooks) = PLUGIN
        .iter()
        .find(|(path, _)| *path == super::HOOKS)
        .expect("flume's hooks");
    plugins::own_guarded(own, hooks, super::MODULE)?;
    let mut held = Held {
        from: Servers::Listed,
        tools: contents.tools.clone(),
        session_hook: contents.session_hook.clone(),
        ..Held::default()
    };
    let mut folders = vec![(FLUME.to_string(), own.to_path_buf())];
    for named in &contents.plugins {
        if named.name == FLUME {
            continue;
        }
        let folder = plugins::found(&named.name, &contents.folders, listed)?;
        plugins::guarded(&named.name, &folder)?;
        held.plugins.push(PluginHeld {
            named: named.clone(),
            folder: folder.to_string_lossy().into_owned(),
        });
        folders.push((named.name.clone(), folder));
    }
    let places = Places::of(location, &folders);
    for named in &contents.skills {
        if places.has(&named.name, Found::skill) {
            held.skills.push(named.clone());
        } else {
            held.missing.push(not_found(What::Skill, named, &places));
        }
    }
    for named in &contents.subagents {
        if OWN_SUBAGENTS.contains(&named.name.as_str())
            || places.has(&named.name, |found, name| found.agents.contains_key(name))
        {
            held.subagents.push(named.clone());
        } else {
            let mut missing = not_found(What::Subagent, named, &places);
            if let Why::NotFound { looked_in } = &mut missing.why {
                looked_in.push(format!("{}'s own", super::NAME));
            }
            held.missing.push(missing);
        }
    }
    let flumes = own_servers(binary);
    held.servers
        .extend(flumes.keys().map(|name| Named::new(name, Layer::Default)));
    for name in repositorys_servers(location)?.keys() {
        let named = Named::new(name, Layer::Repository);
        if flumes.contains_key(name) {
            held.missing.push(Missing {
                what: What::Server,
                named,
                why: Why::Dropped,
            });
        } else {
            held.servers.push(named);
        }
    }
    Ok(held)
}

fn not_found(what: What, named: &Named, places: &Places) -> Missing {
    Missing {
        what,
        named: named.clone(),
        why: Why::NotFound {
            looked_in: places.looked_in(),
        },
    }
}

/// How a listed start's command holds its session to its list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Listed {
    /// The options before those of every start, none last that reads on.
    pub args: Vec<String>,
    pub files: BTreeMap<String, String>,
    pub links: BTreeMap<String, String>,
    pub env: BTreeMap<String, String>,
}

/// The options, files and links of a start that `holds` its list, in the
/// place at `location`, its own folder `dir`, flume's plugin at `own` for
/// `binary`.
pub fn given(holds: &Held, location: &Path, dir: &Path, own: &Path, binary: &Path) -> Listed {
    let text = |path: &Path| path.to_string_lossy().into_owned();
    let mut listed = Listed::default();

    let mut servers = own_servers(binary);
    for (name, server) in repositorys_servers(location).unwrap_or_default() {
        servers.entry(name).or_insert(server);
    }
    let mut names: Vec<&str> = holds
        .tools
        .iter()
        .filter_map(|named| tools(&named.name))
        .flatten()
        .copied()
        .collect();
    if !holds.subagents.is_empty() {
        names.push(SUBAGENTS);
    }
    if !servers.is_empty() {
        names.push(FINDER);
    }
    let file = text(&dir.join(SERVERS));
    let words = json!({ SERVERS_KEY: servers });
    listed.files.insert(file.clone(), format!("{words}\n"));
    listed.args = vec![
        SOURCES_FLAG.into(),
        SOURCES.into(),
        STRICT_FLAG.into(),
        SERVERS_FLAG.into(),
        file,
        TOOLS_FLAG.into(),
        names.join(","),
    ];
    // The account's own plugins are the person's, which no option leaves
    // out.
    listed.env.insert(plugins::DIRS.into(), String::new());

    let folders = std::iter::once((FLUME, own)).chain(
        holds
            .plugins
            .iter()
            .map(|plugin| (plugin.named.name.as_str(), Path::new(&plugin.folder))),
    );
    for (name, folder) in folders {
        let view = plugins::view(
            dir,
            name,
            folder,
            &each_within(&holds.skills, name),
            &each_within(&holds.subagents, name),
        );
        listed
            .args
            .extend([plugins::FLAG.into(), text(&view.folder)]);
        listed.files.extend(view.files);
        listed.links.extend(view.links);
    }
    listed
}

/// Adds to `own`, the layers' keys, what holds the session to its list: the
/// program's own skills and each skill and command of the repository that is
/// not named turned off, each sub-agent that is not named denied where any
/// is, and the terminal's hook after those that a layer gives at the
/// session's start.
pub fn settled(own: &mut BTreeMap<String, Value>, holds: &Held, location: &Path) {
    let named = |names: &[Named], name: &str| names.iter().any(|named| named.name == name);
    let repository = Found::under(&location.join(".claude"));
    let off: Map<String, Value> = repository
        .skills
        .keys()
        .chain(repository.commands.keys())
        .filter(|name| !named(&holds.skills, name))
        .map(String::as_str)
        .chain(OWN_SKILLS)
        .map(|name| (name.to_string(), "off".into()))
        .collect();
    own.insert(NO_BUNDLED.into(), true.into());
    own.insert(OVERRIDES.into(), Value::Object(off));
    own.insert(PLUGINS_ON.into(), json!({ OWN_PLUGIN: false }));

    if !holds.subagents.is_empty() {
        let plugins = holds.plugins.iter().flat_map(|plugin| {
            Found::under(Path::new(&plugin.folder))
                .agents
                .into_keys()
                .map(|name| format!("{}:{name}", plugin.named.name))
        });
        let denied: Vec<Value> = OWN_SUBAGENTS
            .iter()
            .map(|name| name.to_string())
            .chain(repository.agents.keys().cloned())
            .chain(plugins)
            .filter(|name| !named(&holds.subagents, name))
            .map(|name| format!("{SUBAGENTS}({name})").into())
            .collect();
        joined(own, "permissions", "deny", denied);
    }
    if let Some(hook) = &holds.session_hook {
        let entry = json!({ "hooks": [{ "type": "command", "command": hook }] });
        joined(own, "hooks", "SessionStart", vec![entry]);
    }
}

/// Adds `more` to the list `name` of the table `key` of `own`, after what
/// stands there.
fn joined(own: &mut BTreeMap<String, Value>, key: &str, name: &str, more: Vec<Value>) {
    let table = own
        .entry(key.into())
        .or_insert_with(|| Value::Object(Map::new()));
    if !table.is_object() {
        *table = Value::Object(Map::new());
    }
    match &mut table[name] {
        Value::Array(list) => list.extend(more),
        other => *other = Value::Array(more),
    }
}

/// The words of the pinned release that hold a listed start to its list,
/// each named and as the release's program holds it: each option, each
/// variable, each key of the start's settings, each tool and each sub-agent.
pub fn fragments() -> Vec<(String, String)> {
    let options = [
        "\"--setting-sources <sources>\",\"Comma-separated list of setting sources to load (user, project, local).\"",
        "\"--strict-mcp-config\"",
        "\"--mcp-config <configs...>\",\"Load MCP servers from JSON files or strings (space-separated)\"",
        "\"--tools <tools...>\",'Specify the list of available tools from the built-in set.",
    ];
    let keys = [
        NO_BUNDLED,
        OVERRIDES,
        PLUGINS_ON,
        settings::AUTO_MEMORY,
        settings::NOTES_FOLDER,
    ]
    .into_iter()
    .chain(CONSENTS.iter().map(|(_, key)| *key));
    let variables = [plugins::DIRS, settings::NO_AUTO_MEMORY];
    let tools = TOOLS
        .iter()
        .flat_map(|(_, tools)| *tools)
        .copied()
        .chain([SUBAGENTS, FINDER]);
    let parts = [
        ("a skill turned off", "\"user-invocable-only\",\"off\"]"),
        ("a skill that stays", "name:\"doctor\""),
        ("a skill that stays", "\"plugin-authoring\""),
        ("the plugin that holds one", "cc-plugin-plugin-authoring"),
    ];
    options
        .into_iter()
        .map(|option| ("an option".to_string(), option.to_string()))
        .chain(keys.map(|key| (format!("the key {key}"), format!("{key}:"))))
        .chain(variables.map(|name| (format!("the variable {name}"), name.to_string())))
        .chain(tools.map(|name| (format!("the tool {name}"), format!("=\"{name}\""))))
        .chain(
            OWN_SUBAGENTS
                .iter()
                .map(|name| (format!("the sub-agent {name}"), name.to_string())),
        )
        .chain(
            parts
                .into_iter()
                .map(|(what, words)| (what.to_string(), words.to_string())),
        )
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// session-contents' "A tool is named by flume's own word": the list has
    /// each of flume's words and no other.
    #[test]
    fn each_of_flumes_words_is_on_the_list_of_tools() {
        assert_eq!(TOOLS.map(|(tool, _)| tool), Tool::ALL);
        for tool in Tool::ALL {
            assert_eq!(tool_listed(tool.word()), Ok(()));
        }
    }

    /// session-contents' "A misspelled tool", "No word of flume's", "A tool
    /// that a later release has" and "A server's tool".
    #[test]
    fn a_tool_that_is_not_on_the_list_is_refused() {
        let list =
            "; the list has `shell`, `wait`, `skill`, `read`, `edit`, `write`, `search`, `fetch`";
        for (name, closest) in [
            ("serch", "; the closest is `search`"),
            ("Search", "; the closest is `search`"),
            ("Bash", "; the closest is `shell`"),
            ("TaskStop", "; the closest is `wait`"),
            ("NotebookEdit", ""),
            ("mcp__docs", ""),
        ] {
            assert_eq!(
                tool_listed(name),
                Err(format!(
                    "`{name}` is no tool on flume's list for Claude Code {TOOLS_OF}{closest}{list}"
                )),
            );
        }
        assert_eq!(
            tool_listed("mcp__docs__find"),
            Err("`mcp__docs__find` is a tool of the server `docs`, which the stage does not list; an agent has each tool of the servers that it is given, with none of them named here".into()),
        );
    }
}
