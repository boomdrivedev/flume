//! What a listed start of Claude Code holds: the options, settings and
//! views that load the skills, commands, sub-agents, tools and servers its
//! list names and no other, the hooks that guard the work and the start
//! refused without one, the person's instruction file, the program's own
//! notes as `memories` says, the consent to a mode with a dialog, what the
//! account's settings still give, and the program itself in place of a
//! host's script. Each is over a scratch home, a scratch repository and
//! plugin folders that the test writes
//! (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).

use super::agent_claude::{identity, survey_in, survey_under};
use crate::common::*;
use flume::profiles::agent::claude::{
    listed, plugins, settings, wrapper, Claude, NAME, NO_BROWSER_FLAG, PLUGIN, SHARED_START_FLAG,
    STANDING_PROMPT_FLAG,
};
use flume::profiles::terminal::herdr::{Herdr, Server};
use flume_core::{Answer, PlaceStatus, LAYERS_APART};
use flume_fakes::FakeTerminalRecords;
use flume_seams::*;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::ffi::CStr;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

/// Boom's hooks and Sluice's, as their plugins write them.
const BOOM: &str = r#"{"hooks": {
  "SessionStart": [{"hooks": [{"type": "command", "command": "boom hook session-start"}]}],
  "PreToolUse": [{"matcher": "Write|Edit|MultiEdit", "hooks": [{"type": "command", "command": "boom hook pre-tool-use"}]}]
}}"#;
const SLUICE: &str = r#"{"hooks": {
  "SessionStart": [{"hooks": [{"type": "command", "command": "\"${CLAUDE_PLUGIN_ROOT}/scripts/session-context.sh\""}]}],
  "PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": "\"${CLAUDE_PLUGIN_ROOT}/scripts/guard.sh\""}]}]
}}"#;

/// Writes `text` at `file`, its folders made.
fn write(file: &Path, text: &str) {
    fs::create_dir_all(file.parent().expect("a folder")).expect("the folder");
    fs::write(file, text).expect("the file");
}

/// Writes `text` at `file`, which the host may run.
fn write_program(file: &Path, text: &str) {
    write(file, text);
    fs::set_permissions(file, fs::Permissions::from_mode(0o755)).expect("a program");
}

/// Every file and link under `dir`, by its path, a link by its target.
fn tree(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut found = vec![];
    let mut left = vec![dir.to_path_buf()];
    while let Some(dir) = left.pop() {
        for entry in fs::read_dir(&dir).into_iter().flatten().flatten() {
            let path = entry.path();
            let kind = fs::symlink_metadata(&path).expect("the entry");
            if kind.is_symlink() {
                let target = fs::read_link(&path).expect("the link");
                found.push((path, target.to_string_lossy().into_owned().into_bytes()));
            } else if kind.is_dir() {
                left.push(path);
            } else {
                found.push((path.clone(), fs::read(&path).expect("the file")));
            }
        }
    }
    found.sort();
    found
}

/// Each of `names` as the kind names it.
fn named(names: &[&str]) -> Vec<Named> {
    names
        .iter()
        .map(|name| Named::new(*name, Layer::Kind))
        .collect()
}

/// A scratch host: its repository, its account's configuration home and its
/// plugins.
struct Host {
    scratch: Scratch,
    seam: Claude,
    env: BTreeMap<String, String>,
}

impl Host {
    fn new() -> Host {
        let scratch = Scratch::new("claude-session");
        for folder in ["state/fix--one", "repository", "home"] {
            fs::create_dir_all(scratch.path(folder)).expect("a folder");
        }
        let seam = Claude::new(&scratch.path("data"), Path::new("/opt/flume/bin/flume"));
        let home = scratch.path("home").to_string_lossy().into_owned();
        let env = BTreeMap::from([
            ("CLAUDE_CONFIG_DIR".to_string(), home),
            ("PATH".to_string(), "/nowhere".to_string()),
        ]);
        Host { scratch, seam, env }
    }

    /// Writes `text` at `path` of the scratch, `repository/…` or `home/…`.
    fn write(&self, path: &str, text: &str) {
        write(&self.scratch.path(path), text);
    }

    /// The account's settings file, holding `keys`.
    fn account(&self, keys: Value) {
        self.write("home/settings.json", &keys.to_string());
    }

    /// The plugin `name`, holding each of `files`.
    fn plugin(&self, name: &str, files: &[(&str, &str)]) -> PathBuf {
        let folder = self.scratch.path(&format!("plugins/{name}"));
        write(
            &folder.join(".claude-plugin/plugin.json"),
            &json!({ "name": name, "description": "a plugin" }).to_string(),
        );
        for (file, text) in files {
            write(&folder.join(file), text);
        }
        folder
    }

    /// A list of the tools of every stage that uses each of `plugins`.
    fn contents(&self, plugins: &[&str]) -> Contents {
        Contents {
            program: NAME.into(),
            tools: Tool::EVERY_STAGE
                .iter()
                .map(|tool| Named::new(tool.word(), Layer::Default))
                .collect(),
            plugins: named(plugins),
            folders: plugins
                .iter()
                .map(|name| {
                    let folder = self.scratch.path(&format!("plugins/{name}"));
                    (name.to_string(), folder.to_string_lossy().into_owned())
                })
                .collect(),
            ..Contents::default()
        }
    }

    fn place(&self) -> PlaceRef {
        let repository = self.scratch.path("repository");
        PlaceRef {
            repository: repository.to_string_lossy().into(),
            location: repository.to_string_lossy().into(),
            branch: "fix/one".into(),
            base: "main".into(),
            drive: "local".into(),
        }
    }

    fn holds(&self, contents: &Contents) -> Result<Held, String> {
        self.seam.holds(&self.place(), &self.env, contents)
    }

    /// The start of `contents` under `settings`, each layer's own keys
    /// `own`, in `mode`.
    fn start_as(
        &self,
        contents: &Contents,
        settings: &Settings,
        own: Value,
        mode: Option<&str>,
    ) -> Start {
        let contents = Contents {
            mode: mode.map(str::to_string),
            ..contents.clone()
        };
        let held = self.holds(&contents).expect("the start's list found");
        let own: BTreeMap<String, Value> = serde_json::from_value(own).expect("keys");
        let command = self.seam.command(
            &self.scratch.path("state/fix--one").to_string_lossy(),
            settings,
            None,
            mode,
            &own,
            &held,
            None,
            &self.env,
            &self.place(),
            &identity("code"),
            &Secret("s".into()),
            "fix the parser",
        );
        Start { held, command }
    }

    fn start(&self, contents: &Contents) -> Start {
        self.start_as(contents, &Settings::default(), json!({}), None)
    }
}

/// One start: what it holds, and its command.
struct Start {
    held: Held,
    command: AgentCommand,
}

impl Start {
    /// The value after each `flag`.
    fn given(&self, flag: &str) -> Vec<String> {
        self.command
            .args
            .windows(2)
            .filter(|pair| pair[0] == flag)
            .map(|pair| pair[1].clone())
            .collect()
    }

    /// Its `--settings` file, as the release reads it.
    fn settings(&self) -> Value {
        let file = &self.given(settings::FLAG)[0];
        serde_json::from_str(&self.command.files[file]).expect("the settings as JSON")
    }

    fn tools(&self) -> Vec<String> {
        self.given(listed::TOOLS_FLAG)[0]
            .split(',')
            .map(str::to_string)
            .collect()
    }

    /// Its file of servers.
    fn servers(&self) -> Value {
        let file = &self.given(listed::SERVERS_FLAG)[0];
        serde_json::from_str(&self.command.session.files[file]).expect("the servers as JSON")
    }

    /// Lays its files and links on disk, as the core does before it opens.
    fn lay(&self) {
        for (file, text) in &self.command.session.files {
            write(Path::new(file), text);
        }
        for (link, target) in &self.command.session.links {
            let link = Path::new(link);
            fs::create_dir_all(link.parent().expect("a folder")).expect("the folder");
            std::os::unix::fs::symlink(target, link).expect("the link");
        }
    }

    /// The folder it loads for the plugin `name`.
    fn view(&self, name: &str) -> PathBuf {
        self.given(plugins::FLAG)
            .into_iter()
            .map(PathBuf::from)
            .find(|folder| folder.ends_with(format!("plugins/{name}")))
            .unwrap_or_else(|| panic!("no view of {name}: {:?}", self.command.args))
    }

    /// The hooks of the plugin `name` that it loads.
    fn hooks(&self, name: &str) -> Value {
        let text = fs::read_to_string(self.view(name).join("hooks/hooks.json")).expect("hooks");
        serde_json::from_str(&text).expect("the hooks as JSON")
    }
}

/// The names in `folder`, none where it is not there.
fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// The refusal of a start holds each of `words`.
fn refused_naming(answer: Result<Held, String>, words: &[&str]) {
    let refusal = answer.expect_err("a refusal");
    for word in words {
        assert!(refusal.contains(word), "names not {word}: {refusal}");
    }
}

/// The agent-profile spec's four scenarios of "Claude Code loads what its
/// start lists and no other".
#[test]
fn a_listed_start_loads_what_is_named() {
    let host = Host::new();
    for file in [
        "skills/one/SKILL.md",
        "skills/two/SKILL.md",
        "commands/go.md",
    ] {
        host.write(&format!("repository/.claude/{file}"), "words");
    }
    host.write("repository/.claude/agents/reader.md", "reads");
    host.plugin(
        "extra",
        &[
            ("agents/helper.md", "helps"),
            ("skills/deep/SKILL.md", "deep"),
        ],
    );

    // The command of a listed start.
    let mut contents = host.contents(&["extra"]);
    contents.skills = named(&["one", "extra:deep", "absent"]);
    contents.tools.push(Named::new("search", Layer::Kind));
    let start = host.start(&contents);
    assert_eq!(start.held.skills, named(&["one", "extra:deep"]));
    let missing: Vec<&str> = start
        .held
        .missing
        .iter()
        .map(|missing| missing.named.name.as_str())
        .collect();
    assert_eq!(missing, ["absent"]);
    assert_eq!(start.given(listed::SOURCES_FLAG), ["project"]);
    assert!(start.command.args.contains(&listed::STRICT_FLAG.into()));
    assert!(start.given(listed::SERVERS_FLAG)[0]
        .starts_with(&*host.scratch.path("state/fix--one").to_string_lossy()));
    assert_eq!(
        start.tools(),
        [
            "Bash",
            "Monitor",
            "TaskStop",
            "Skill",
            "Read",
            "Edit",
            "Write",
            "WebSearch",
            "ToolSearch"
        ]
    );
    assert_eq!(start.given(plugins::FLAG).len(), 2, "flume's and extra");
    let keys = start.settings();
    assert_eq!(keys["disableBundledSkills"], true);
    assert_eq!(
        keys["skillOverrides"],
        json!({ "two": "off", "go": "off", "doctor": "off", "plugin-authoring": "off" })
    );
    assert_eq!(
        keys["enabledPlugins"],
        json!({ "cc-plugin-plugin-authoring@builtin": false })
    );
    assert_eq!(keys.get("permissions"), None, "nothing to deny");
    assert_eq!(start.command.env["CLAUDE_CODE_PLUGIN_DIRS"], "");

    // A prompt after a list: the last option before it takes one value.
    let last = start
        .command
        .args
        .iter()
        .rfind(|arg| arg.starts_with("--"))
        .expect("an option");
    for list in ["--tools", "--mcp-config"] {
        assert!(start.command.args.contains(&list.into()), "{list} given");
        assert_ne!(last, list, "right before the prompt");
    }

    // A sub-agent named.
    contents.subagents = named(&["Explore", "nobody"]);
    let start = host.start(&contents);
    assert!(start.tools().contains(&"Agent".into()));
    assert_eq!(start.held.subagents, named(&["Explore"]));
    let keys = start.settings();
    let denied: Vec<&str> = keys["permissions"]["deny"]
        .as_array()
        .expect("denied")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    for name in listed::OWN_SUBAGENTS
        .iter()
        .filter(|name| **name != "Explore")
        .chain(&["reader", "extra:helper"])
    {
        assert!(
            denied.contains(&&*format!("Agent({name})")),
            "{name} not denied: {denied:?}"
        );
    }
    assert!(!denied.contains(&"Agent(Explore)"), "{denied:?}");

    // A host that keeps the person's setup.
    contents.servers = Servers::Account;
    let start = host.start(&contents);
    let own = host.seam.plugin_dir().to_string_lossy().into_owned();
    // flume's plugin, its settings file and the two options of every start alone:
    // no option of a list.
    let args = &start.command.args;
    assert_eq!(args.len(), 6, "{args:?}");
    assert_eq!(args[2], settings::FLAG, "{args:?}");
    assert_eq!(args[4], NO_BROWSER_FLAG, "{args:?}");
    assert_eq!(args[5], SHARED_START_FLAG, "{args:?}");
    assert_eq!(start.given(plugins::FLAG), [own]);
    assert_eq!(
        start.settings(),
        json!({
            "autoMemoryEnabled": false,
            "crossSessionInbound": "accept",
            "env": { "CLAUDE_CODE_DISABLE_AUTO_MEMORY": "1" },
        })
    );
    assert!(start.command.session.is_empty());
    assert!(!start.command.env.contains_key("CLAUDE_CODE_PLUGIN_DIRS"));
}

/// The place of a launch that opened.
fn launched(answer: &Answer) -> &PlaceStatus {
    match answer {
        Answer::Launched { place } => place,
        other => panic!("the launch answered otherwise: {other:?}"),
    }
}

/// The agent-profile spec's scenarios of "The servers of a start are written
/// whole", and the place-status spec's "A server dropped".
#[test]
fn a_starts_servers_are_written_whole() {
    let host = Host::new();
    host.write(
        "repository/.mcp.json",
        r#"{"mcpServers": {"docs": {"command": "docs"}, "flume": {"command": "another"}}}"#,
    );
    let start = host.start(&host.contents(&[]));
    assert_eq!(
        start.servers(),
        json!({ "mcpServers": {
            "docs": { "command": "docs" },
            "flume": { "command": "/opt/flume/bin/flume", "args": ["mcp"] },
        } })
    );
    assert!(start.tools().contains(&"ToolSearch".into()));
    assert_eq!(
        start.held.servers,
        [
            Named::new("flume", Layer::Default),
            Named::new("docs", Layer::Repository)
        ]
    );

    host.write("repository/.mcp.json", "{ not json");
    refused_naming(
        host.holds(&host.contents(&[])),
        &[".mcp.json", "line 1 column 3"],
    );

    // Through the core, status names the one dropped.
    let repository = Repository::new("servers-dropped");
    repository.write(
        ".mcp.json",
        r#"{"mcpServers": {"flume": {"command": "x"}}}"#,
    );
    repository.commit("a server");
    let answer = survey_in(&repository, "", &[]);
    let agent = launched(&answer).agent.as_ref().expect("the agent");
    let held = agent.session_contents.as_ref().expect("its contents");
    assert_eq!(held.servers, [Named::new("flume", Layer::Default)]);
    assert_eq!(
        held.missing,
        [Missing {
            what: What::Server,
            named: Named::new("flume", Layer::Repository),
            why: Why::Dropped,
        }]
    );
}

/// The agent-profile spec's "One skill of three" and the claude-code-plugin
/// spec's "The plugin of a launched agent".
#[test]
fn a_plugin_gives_its_hooks_and_its_named_skills() {
    let host = Host::new();
    let plugin = host.plugin(
        "trio",
        &[
            ("skills/a/SKILL.md", "a"),
            ("skills/b/SKILL.md", "b"),
            ("skills/b/more.md", "more of b"),
            ("skills/c/SKILL.md", "c"),
            ("commands/go.md", "go"),
            (".mcp.json", "{}"),
            (
                "hooks/hooks.json",
                r#"{"hooks": {"Stop": [{"hooks": [{"type": "command", "command": "\"${CLAUDE_PLUGIN_ROOT}/scripts/run.sh\""}]}]}}"#,
            ),
            ("scripts/run.sh", "echo run"),
        ],
    );
    let before = tree(&plugin);
    let mut contents = host.contents(&["trio"]);
    contents.skills = named(&["trio:b"]);
    let start = host.start(&contents);
    start.lay();
    let view = start.view("trio");
    assert_eq!(names(&view.join("skills")), ["b"]);
    let more = fs::read_to_string(view.join("skills/b/more.md")).expect("the skill whole");
    assert_eq!(more, "more of b");
    assert!(start.hooks("trio")["hooks"]["Stop"].is_array());
    let run = fs::read_to_string(view.join("scripts/run.sh")).expect("what the hook runs");
    assert_eq!(run, "echo run");
    assert_eq!(
        names(&view),
        [".claude-plugin", "hooks", "scripts", "skills"],
        "no command and no server"
    );
    let manifest = fs::read_to_string(view.join(".claude-plugin/plugin.json")).expect("manifest");
    let manifest: Value = serde_json::from_str(&manifest).expect("JSON");
    assert_eq!(manifest["name"], "trio");
    assert_eq!(tree(&plugin), before, "the plugin's own folder changed");

    let own = start.view("flume");
    assert_eq!(names(&own), [".claude-plugin", "hooks"]);
    assert_eq!(
        names(&own.join("hooks")),
        ["flume.ts", "hooks.json", "usage.ts"]
    );
    contents.skills = named(&["flume:setting-up-flume"]);
    assert_eq!(
        host.start(&contents).held.skills.len(),
        1,
        "one that is named"
    );
}

/// Whether `hooks` runs `command` at `event`, for `tool` where one is given.
fn runs(hooks: &Value, event: &str, tool: Option<&str>, command: &str) -> bool {
    hooks["hooks"][event]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|entry| {
            tool.is_none_or(|tool| {
                entry["matcher"]
                    .as_str()
                    .is_some_and(|names| names.split('|').any(|name| name == tool))
            })
        })
        .flat_map(|entry| entry["hooks"].as_array().into_iter().flatten())
        .any(|hook| {
            hook["command"]
                .as_str()
                .is_some_and(|run| run.contains(command))
        })
}

/// Boom's plugin with the hooks `hooks`.
fn boom(host: &Host, hooks: &str) {
    host.plugin("boom", &[("hooks/hooks.json", hooks)]);
}

/// The agent-profile spec's "Boom at the session's start".
#[test]
fn hook_of_boom_at_the_start() {
    let host = Host::new();
    boom(&host, BOOM);
    let start = host.start(&host.contents(&["boom"]));
    start.lay();
    assert!(runs(
        &start.hooks("boom"),
        "SessionStart",
        None,
        "boom hook session-start"
    ));
    boom(&host, &BOOM.replace("SessionStart", "SessionEnd"));
    refused_naming(
        host.holds(&host.contents(&["boom"])),
        &["`boom`", "`SessionStart`", "boom hook session-start"],
    );
}

/// The agent-profile spec's "Boom before an edit".
#[test]
fn hook_of_boom_before_an_edit() {
    let host = Host::new();
    boom(&host, BOOM);
    let start = host.start(&host.contents(&["boom"]));
    start.lay();
    for tool in ["Edit", "Write"] {
        let hooks = start.hooks("boom");
        assert!(runs(
            &hooks,
            "PreToolUse",
            Some(tool),
            "boom hook pre-tool-use"
        ));
    }
    boom(&host, &BOOM.replace("Write|Edit|MultiEdit", "Write"));
    refused_naming(
        host.holds(&host.contents(&["boom"])),
        &["`boom`", "before an edit", "`PreToolUse`", "`Edit`"],
    );
}

/// Sluice's plugin with the hooks `hooks` and each of `scripts`.
fn sluice(host: &Host, hooks: &str, scripts: &[&str]) {
    let _ = fs::remove_dir_all(host.scratch.path("plugins/sluice"));
    let mut files = vec![("hooks/hooks.json", hooks)];
    files.extend(scripts.iter().map(|script| (*script, "exit 0")));
    host.plugin("sluice", &files);
}

const CONTEXT: &str = "scripts/session-context.sh";
const GUARD: &str = "scripts/guard.sh";

/// The agent-profile spec's "Sluice at the session's start".
#[test]
fn hook_of_sluice_at_the_start() {
    let host = Host::new();
    sluice(&host, SLUICE, &[CONTEXT, GUARD]);
    let contents = host.contents(&["sluice"]);
    let start = host.start(&contents);
    start.lay();
    assert!(runs(&start.hooks("sluice"), "SessionStart", None, CONTEXT));
    assert!(start.view("sluice").join(CONTEXT).is_file());

    let words = [
        "`sluice`",
        "at the session's start",
        "`SessionStart`",
        CONTEXT,
    ];
    sluice(&host, SLUICE, &[GUARD]);
    refused_naming(host.holds(&contents), &words);
    let without = SLUICE.replace("SessionStart", "SessionEnd");
    sluice(&host, &without, &[CONTEXT, GUARD]);
    refused_naming(host.holds(&contents), &words);
}

/// The agent-profile spec's "Sluice before a shell command".
#[test]
fn hook_of_sluice_before_a_shell_command() {
    let host = Host::new();
    sluice(&host, SLUICE, &[CONTEXT, GUARD]);
    let contents = host.contents(&["sluice"]);
    let start = host.start(&contents);
    start.lay();
    assert!(runs(
        &start.hooks("sluice"),
        "PreToolUse",
        Some("Bash"),
        GUARD
    ));
    assert!(start.view("sluice").join(GUARD).is_file());

    let words = ["`sluice`", "before a shell command", "`PreToolUse`", GUARD];
    sluice(&host, SLUICE, &[CONTEXT]);
    refused_naming(host.holds(&contents), &words);
    let without = SLUICE.replace("\"Bash\"", "\"Read\"");
    sluice(&host, &without, &[CONTEXT, GUARD]);
    refused_naming(host.holds(&contents), &words);
}

/// The agent-profile spec's "flume's own".
#[test]
fn hook_of_flumes_own() {
    let host = Host::new();
    let start = host.start(&host.contents(&[]));
    start.lay();
    let (_, own) = PLUGIN
        .iter()
        .find(|(file, _)| *file == "hooks/hooks.json")
        .expect("the plugin's hooks");
    let own: Value = serde_json::from_str(own).expect("JSON");
    let given = start.hooks("flume");
    for (event, _) in own["hooks"].as_object().expect("events") {
        assert!(
            runs(&given, event, None, "/opt/flume/bin/flume"),
            "{event}: {given}"
        );
    }
    assert_eq!(given["modules"], own["modules"]);
    assert!(start.view("flume").join("hooks/flume.ts").is_file());
}

/// The agent-profile spec's "The terminal's", and the start whose terminal
/// has a hook that is not there.
#[test]
fn hook_of_the_terminal() {
    let host = Host::new();
    let herdr = Herdr::new(
        Server::Session("work".into()),
        host.scratch.path("herdr"),
        Arc::new(FakeTerminalRecords::default()),
    )
    .with_program(host.scratch.path("no-herdr"))
    .with_login(&[]);
    let refusal = herdr
        .session_hook("claude", &host.env)
        .expect_err("a hook that is not there");
    assert!(refusal.contains("herdr's hook"), "{refusal}");

    host.write("home/hooks/herdr-agent-state.sh", "exit 0");
    let hook = herdr
        .session_hook("claude", &host.env)
        .expect("the hook stands");
    assert!(hook.is_some());
    let contents = Contents {
        session_hook: hook.clone(),
        ..host.contents(&[])
    };
    let layers = json!({ "type": "command", "command": "a layer's" });
    let start = host.start_as(
        &contents,
        &Settings::default(),
        json!({ "hooks": { "SessionStart": [{ "hooks": [layers] }] } }),
        None,
    );
    let hooks = json!({ "hooks": start.settings()["hooks"] });
    for command in ["a layer's", &hook.expect("herdr has one")] {
        assert!(runs(&hooks, "SessionStart", None, command), "{hooks}");
    }
}

/// The agent-profile spec's scenarios of "A person's instruction file comes
/// whole".
#[test]
fn the_persons_file_comes_whole() {
    const PERSONS: &str = "# Mine\n\nWrite in Plain.\n";
    let host = Host::new();
    let contents = host.contents(&[]);
    // The words of the file that `standing` goes by, none where no file is
    // named, and no folder is ever added to the session.
    let given = |standing: Option<&str>| {
        let command = host.seam.command(
            &host.scratch.path("state/fix--one").to_string_lossy(),
            &Settings::default(),
            standing,
            None,
            &BTreeMap::new(),
            &host.holds(&contents).expect("the start's list found"),
            None,
            &host.env,
            &host.place(),
            &identity("code"),
            &Secret("s".into()),
            "fix the parser",
        );
        assert!(!command.args.iter().any(|arg| arg == "--add-dir"));
        assert!(!command
            .env
            .contains_key("CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD"));
        let at = command
            .args
            .iter()
            .position(|arg| arg == STANDING_PROMPT_FLAG)?;
        Some(fs::read_to_string(&command.args[at + 1]).expect("the standing prompt's file"))
    };

    host.write("home/other.md", "the home's own");
    assert_eq!(given(None), None);
    assert_eq!(given(Some("the goals")).as_deref(), Some("the goals"));

    host.write("home/CLAUDE.md", PERSONS);
    assert_eq!(given(None).as_deref(), Some(PERSONS));
    let text = given(Some("the goals")).expect("a standing prompt");
    assert_eq!(text, format!("{PERSONS}{LAYERS_APART}the goals"));
    assert_eq!(text.matches(PERSONS).count(), 1);
}

/// The agent-profile spec's "An import of the person's file" and "A person's
/// file that does not read".
#[test]
fn an_import_of_the_persons_file_is_named() {
    let host = Host::new();
    host.write("home/style.md", "short words");
    host.write("home/code.md", "code");
    host.write(
        "home/CLAUDE.md",
        "Keep @style.md and @style.md.\nAsk @someone or me@style.md, `@code.md`.\n```\n@code.md\n```\n",
    );
    let held = host.holds(&host.contents(&[])).expect("the start's list");
    assert_eq!(
        held.missing,
        [Missing {
            what: What::Import,
            named: Named::new("@style.md", Layer::Account),
            why: Why::NotTakenIn,
        }]
    );

    fs::write(host.scratch.path("home/CLAUDE.md"), [0xff, 0xfe]).expect("the file");
    refused_naming(
        host.holds(&host.contents(&[])),
        &["the person's instructions", "CLAUDE.md"],
    );
}

/// The agent-profile spec's scenarios of "Claude Code's auto memory follows
/// memories", for a start with a list and for one with its person's setup.
#[test]
fn auto_memory_follows_memories() {
    const VARIABLE: &str = "CLAUDE_CODE_DISABLE_AUTO_MEMORY";
    for servers in [Servers::Listed, Servers::Account] {
        let mut host = Host::new();
        host.write("home/projects/x/memory/notes.md", "notes");
        let notes = tree(&host.scratch.path("home/projects"));
        let contents = Contents {
            servers,
            ..host.contents(&[])
        };

        // Off over an account that has it on.
        host.env.insert(VARIABLE.into(), "0".into());
        host.account(json!({ "autoMemoryEnabled": true, "env": { VARIABLE: "0" } }));
        let keys = host.start(&contents).settings();
        assert_eq!(keys["autoMemoryEnabled"], false, "{servers:?}");
        assert_eq!(keys["env"], json!({ VARIABLE: "1" }), "{servers:?}");
        assert_eq!(keys.get("autoMemoryDirectory"), None);

        // On over an account that has it off.
        host.env.insert(VARIABLE.into(), "1".into());
        let folder = json!("/notes of the account");
        host.account(json!({ "autoMemoryEnabled": false, "autoMemoryDirectory": folder }));
        let on = Settings {
            memories: Some(Memories::Program),
            ..Settings::default()
        };
        let keys = host.start_as(&contents, &on, json!({}), None).settings();
        assert_eq!(keys["autoMemoryEnabled"], true, "{servers:?}");
        assert_eq!(keys["env"], json!({ VARIABLE: "0" }), "{servers:?}");
        // The program reads the account's settings itself where the start
        // keeps its person's setup.
        let carried = (servers == Servers::Listed).then_some(&folder);
        assert_eq!(keys.get("autoMemoryDirectory"), carried);
        assert_eq!(tree(&host.scratch.path("home/projects")), notes);
    }
}

/// The agent-profile spec's scenarios of "A layer that writes
/// autoMemoryEnabled is told of memories".
#[test]
fn auto_memory_enabled_names_memories() {
    for (value, word) in [("false", "off"), ("true", "program")] {
        let config = format!("[agents.programs.claude.settings]\nautoMemoryEnabled = {value}\n");
        let (_repository, answer) = survey_under("auto-memory-table", &config, &[]);
        let refusal = answer.refusal().expect("a refusal");
        for words in [
            "autoMemoryEnabled",
            &format!("write `memories = \"{word}\"` in `[agents]` in its place"),
        ] {
            assert!(refusal.contains(words), "names not {words}: {refusal}");
        }
    }

    let (repository, answer) = survey_under(
        "auto-memory-file",
        "[agents.programs.claude]\nfile = \"people.json\"\n",
        &[("people.json", json!({ "autoMemoryEnabled": true }))],
    );
    let agent = launched(&answer).agent.as_ref().expect("the agent");
    let own = agent.own.as_ref().expect("own settings in status");
    assert_eq!(own.files[0].left_out[0].key, "autoMemoryEnabled");
    let texts = started_files(&repository);
    let settings = texts
        .iter()
        .find(|(file, _)| file.ends_with("own-settings.json"))
        .expect("the start's settings");
    assert!(settings.1.contains("\"autoMemoryEnabled\":false"));
}

/// Each file that flume wrote for the launch over `repository`, with its
/// text.
fn started_files(repository: &Repository) -> Vec<(PathBuf, String)> {
    tree(&repository.scratch.path("state"))
        .into_iter()
        .map(|(file, bytes)| (file, String::from_utf8_lossy(&bytes).into_owned()))
        .collect()
}

const CONSENT: &str = "skipDangerousModePermissionPrompt";

/// A host's configuration whose one account of `claude` has its home at
/// `home`, with `more` in front.
fn one_account(more: &str, home: &Path) -> String {
    format!(
        "{more}\n[host]\npool = \"work\"\n\n[pools.work]\nstrategy = \"fill-first\"\naccounts = [{{ name = \"work-1\", program = \"claude\", env = {{ CLAUDE_CONFIG_DIR = \"{}\" }} }}]\n",
        home.display()
    )
}

/// The agent-profile spec's "The person consented".
#[test]
fn consent_given_opens_with_no_dialog() {
    let host = Host::new();
    host.account(json!({ CONSENT: true }));
    let start = host.start_as(
        &host.contents(&[]),
        &Settings::default(),
        json!({}),
        Some("bypassPermissions"),
    );
    assert_eq!(start.settings()[CONSENT], true);

    // The mode that decides for itself has its own key.
    let auto = Contents {
        mode: Some("auto".into()),
        ..host.contents(&[])
    };
    refused_naming(host.holds(&auto), &["`auto`", "skipAutoPermissionPrompt"]);
}

/// The agent-profile spec's "The person did not", through the core, with a
/// file that does not read.
#[test]
fn consent_not_given_refuses_the_start() {
    for (text, words) in [
        (Some("{\"theme\": \"dark\"}"), CONSENT),
        (None, CONSENT),
        (Some("{ no"), "do not read"),
    ] {
        let repository = Repository::new("consent-refused");
        let home = repository.scratch.path("account");
        fs::create_dir_all(&home).expect("the home");
        if let Some(text) = text {
            write(&home.join("settings.json"), text);
        }
        let before = tree(&home);
        let config = one_account("[agents]\nmode = \"full\"\n", &home);
        let answer = survey_in(&repository, &config, &[]);
        let said = answer.to_json();
        let file = home.join("settings.json").to_string_lossy().into_owned();
        for words in [words, &file] {
            assert!(said.contains(words), "names not {words}: {said}");
        }
        assert!(!said.contains("\"printed\""), "a start opened: {said}");
        assert_eq!(tree(&home), before, "flume wrote in the account's home");
    }
}

/// The agent-profile spec's "A mode with no such dialog".
#[test]
fn consent_is_not_asked_of_another_mode() {
    let host = Host::new();
    host.account(json!({ "theme": "dark" }));
    let start = host.start_as(
        &host.contents(&[]),
        &Settings::default(),
        json!({}),
        Some("acceptEdits"),
    );
    assert_eq!(start.settings().get(CONSENT), None);
}

/// The agent-profile spec's scenarios of "An account's settings still sign
/// it in and guard it". No file of the start, its record and status hold a
/// value of a variable.
#[test]
fn an_accounts_settings_still_sign_it_in() {
    const VALUE: &str = "a-value-that-no-file-holds";
    let keys = json!({
        "env": { "PROVIDER_KEY": VALUE, "FLUME_PLACE": "elsewhere" },
        "awsAuthRefresh": "refresh",
        "outputStyle": "Concise",
        "permissions": { "deny": ["Bash(rm:*)"], "defaultMode": "plan" },
        "theme": "dark",
    });
    let host = Host::new();
    host.account(keys.clone());
    let start = host.start_as(
        &host.contents(&[]),
        &Settings::default(),
        json!({ "permissions": { "deny": ["Bash(sudo:*)"] }, "outputStyle": "A layer's" }),
        None,
    );
    let given = start.settings();
    assert_eq!(given["awsAuthRefresh"], "refresh");
    assert_eq!(given["outputStyle"], "A layer's", "a layer's value first");
    assert_eq!(
        given["permissions"],
        json!({ "deny": ["Bash(sudo:*)", "Bash(rm:*)"] })
    );
    assert_eq!(given.get("theme"), None);
    let command = &start.command;
    assert_eq!(command.env["PROVIDER_KEY"], VALUE);
    assert_eq!(command.env["FLUME_PLACE"], host.place().location);
    for text in command.files.values().chain(command.session.files.values()) {
        assert!(!text.contains(VALUE), "{text}");
    }

    // A terminal that writes the environment to a file leaves the variables
    // to flume, which reads them as the program begins.
    let unwritten = command.unwritten.as_ref().expect("variables in no file");
    assert_eq!(Vec::from_iter(&unwritten.names), ["PROVIDER_KEY"]);
    let program = Command::new(env!("CARGO_BIN_EXE_flume"))
        .args(&unwritten.giver[1..])
        .args([
            "sh",
            "-c",
            "printf '%s %s' \"$PROVIDER_KEY\" \"$FLUME_PLACE\"",
        ])
        .env("FLUME_PLACE", "the place")
        .output()
        .expect("flume runs");
    assert_eq!(
        String::from_utf8_lossy(&program.stdout),
        format!("{VALUE} the place"),
        "{}",
        String::from_utf8_lossy(&program.stderr)
    );

    // Through the core: neither its files, its record nor status.
    let repository = Repository::new("account-settings");
    let home = repository.scratch.path("account");
    write(&home.join("settings.json"), &keys.to_string());
    let answer = survey_in(&repository, &one_account("", &home), &[]);
    let agent = launched(&answer).agent.as_ref().expect("the agent");
    let printed = agent.printed.as_ref().expect("the command printed");
    assert!(printed.contains("ack given"), "{printed}");
    assert!(!answer.to_json().contains(VALUE), "status holds the value");
    let files = started_files(&repository);
    assert!(files
        .iter()
        .any(|(file, text)| file.ends_with("own-settings.json") && text.contains("refresh")));
    for (file, text) in files {
        assert!(!text.contains(VALUE), "{} holds it", file.display());
    }
}

/// The agent-profile spec's scenarios of "flume starts the Claude Code
/// program itself".
#[test]
fn a_hosts_script_is_passed_over() {
    let mut host = Host::new();
    let script = host.scratch.path("first/claude");
    let program = host.scratch.path("second/claude");
    write_program(
        &script,
        "#!/usr/bin/env bash\nexec claude --plugin-dir /people/plugin \"$@\"\n",
    );
    write_program(&program, "\u{7f}ELF the program");
    let path = |files: &[&PathBuf]| {
        std::env::join_paths(files.iter().map(|file| file.parent().expect("a folder")))
            .expect("a PATH")
            .to_string_lossy()
            .into_owned()
    };
    host.env.insert("PATH".into(), path(&[&script, &program]));
    let start = host.start(&host.contents(&[]));
    assert_eq!(start.command.program, program.to_string_lossy());

    // The program first: it runs by its name, as it did.
    host.env.insert("PATH".into(), path(&[&program, &script]));
    assert_eq!(host.start(&host.contents(&[])).command.program, NAME);

    let words = [&*script.to_string_lossy(), "`program`"];
    host.env.insert("PATH".into(), path(&[&script]));
    refused_naming(host.holds(&host.contents(&[])), &words);
    let by_path = Contents {
        program: script.to_string_lossy().into_owned(),
        ..host.contents(&[])
    };
    refused_naming(host.holds(&by_path), &words);

    // A host that keeps its person's setup runs its script as today.
    let account = Contents {
        servers: Servers::Account,
        ..host.contents(&[])
    };
    assert_eq!(host.start(&account).command.program, NAME);
}

/// The login environment of the host's user, whose home no test's own stands
/// in for.
fn host_users_login() -> BTreeMap<String, String> {
    // SAFETY: `getpwuid` gives the entry of this process's user, or null,
    // and its strings are read here before any other call can change them.
    let (name, home, shell) = unsafe {
        let entry = libc::getpwuid(libc::getuid());
        assert!(!entry.is_null(), "this process's user");
        let text = |words| CStr::from_ptr(words).to_string_lossy().into_owned();
        (
            text((*entry).pw_name),
            text((*entry).pw_dir),
            text((*entry).pw_shell),
        )
    };
    let own = BTreeMap::from([
        ("USER".to_string(), name.clone()),
        ("LOGNAME".to_string(), name),
        ("HOME".to_string(), home),
        ("SHELL".to_string(), shell.clone()),
    ]);
    flume::host::login_environment_of(own, &shell)
}

/// What flume would start on the host that runs this test is no shell
/// script, whatever stands first on its login `PATH`. It prints the kind of
/// each file and no path.
#[test]
#[ignore = "reads the login environment of the host that runs it"]
fn a_hosts_script_is_not_what_this_host_starts() {
    let login = host_users_login();
    let path = login.get("PATH").expect("the login PATH");
    let kind = |file: &Path| {
        if wrapper::script(file) {
            "a shell script of the host's"
        } else if wrapper::unwrapped(file).is_some() {
            "a nix wrapper of the program"
        } else {
            "the program itself"
        }
    };
    let first = wrapper::located(NAME, path).expect("claude on the login PATH");
    println!("first on PATH: {}", kind(&first));
    match wrapper::itself(NAME, path) {
        Ok(taken) => {
            let taken = taken.expect("claude on the login PATH");
            let same = taken == first;
            println!("flume took: {}, the same file: {same}", kind(&taken));
            assert!(!wrapper::script(&taken));
        }
        // Nothing but a script is there, so flume starts nothing.
        Err(reason) => {
            println!("flume took: nothing, and refuses the start");
            assert!(wrapper::script(&first), "{reason}");
        }
    }
}
