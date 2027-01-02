//! The agent profile for Claude Code: the command starts `claude` in the
//! place with flume's own plugin loaded by `--plugin-dir`, the plugin
//! written once per revision of flume and binary under
//! `$XDG_DATA_HOME/flume/plugins/claude/`, its manifest naming the
//! binary's revision as its version
//! (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`)
//! and its hooks naming the binary that wrote it by its absolute path
//! (each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up);
//! every reading reads the start's record in the place's own folder,
//! which the plugin's hooks write (`flume hook <event>`, [`hook`]), and
//! the session's transcript the started ack recorded, past the length it
//! held at that ack. Every fact of Claude Code read here is checked
//! against the release `devenv.nix` pins, 2.1.322: its hook events and
//! their inputs, its transcript's records, its folder-trust dialog and the
//! keys that answer it, the words of its usage limits, its permission
//! modes ([`mode`]), the efforts it takes and the variable it reads over
//! them ([`effort`]), where it keeps a session and how it resumes one
//! ([`carry`]), how it takes its own settings and which of them another
//! setting owns ([`settings`]), the inbox its session takes a notice by
//! ([`inbox`]), the usage windows its engine reports to
//! a plugin's module ([`windows`]), and the escape it puts on every
//! prompt's text ([`paste`]).

pub mod account;
pub mod carry;
pub mod effort;
pub mod found;
pub mod guard;
pub mod hook;
pub mod inbox;
pub mod limit;
pub mod listed;
pub mod live;
pub mod mode;
pub mod paste;
pub mod person;
pub mod plugins;
pub mod record;
pub mod settings;
pub mod status_line;
pub mod transcript;
pub mod windows;
pub mod withheld;
pub mod wrapper;

use crate::git::Reader;
use flume_seams::{
    Agent, AgentCommand, Carry, Contents, FolderTrust, Guarded, Held, Identity, Live, MemoriesWay,
    ModeEntry, OwnTask, Part, Parts, PerProgram, PlaceRef, Posted, PromptHeld, Reading, Received,
    Reserved, Seconds, Secret, Servers, SessionFiles, Settings, Spent, TrustForm, TurnRead,
    Unsettled, Unwritten, Windows,
};
use record::Record;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// The program the profile runs, and the name a repository's or a
/// host's settings bind it by.
pub const NAME: &str = "claude";

/// The program's kind, by which a terminal that starts a known agent
/// program names it.
pub const KIND: &str = "claude";

/// The option that names the file of the standing prompt, which 2.1.322
/// reads as it reads `--append-system-prompt`'s text, though its help
/// does not list it (claude-codes-standing-prompt-goes-by-a-file-of-the-starts-own).
pub const STANDING_PROMPT_FLAG: &str = "--append-system-prompt-file";

/// The option that has Claude Code put what differs between two places, the
/// folder and the state of git among it, after its standing prompt, in the
/// first message, so agents whose lists begin alike read that beginning from
/// one prompt cache
/// (an-agents-standing-prompt-holds-the-goals-intent-standing-instructions-and-settings-in-that-order).
pub const SHARED_START_FLAG: &str = "--exclude-dynamic-system-prompt-sections";

/// The option that keeps the browser of the person whose computer it runs
/// on from a session, and Claude Code's question about it from holding the
/// start up, since no stage lists that browser
/// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
pub const NO_BROWSER_FLAG: &str = "--no-chrome";

/// The revision of flume's binary, which the plugin it writes names as its
/// version, so an agent that loaded a plugin of another revision is
/// reported.
pub const REVISION: &str = crate::version::REVISION;

/// The plugin's manifest, whose version the binary writes.
const MANIFEST: &str = ".claude-plugin/plugin.json";

/// The plugin's hooks, and its hooks module.
const HOOKS: &str = "hooks/hooks.json";
const MODULE: &str = "hooks/flume.ts";

/// A line of the folder-trust dialog Claude Code 2.1.322 shows in a
/// folder new to it, with or without its warning that the folder's
/// `.claude/settings.json` pre-approves tools, and which 2.1.355 shows
/// too: its confirming choice. The dialog lists "No, exit" first and
/// focused, so the terminal moves the focus down until
/// the line of "Yes, I trust this folder" carries the focus mark, and
/// only then confirms, in herdr's key names
/// (flume-answers-for-an-agent-only-whether-it-may-work-in-the-place).
pub const TRUST_QUESTION: &str = "Yes, I trust this folder";

/// The confirming choice of the question 2.1.355 asks in a worktree of a
/// repository new to it, which names the repository and the folder it was
/// opened from.
pub const TRUST_REPOSITORY: &str = "Yes, I trust this repository";

/// Each form of the question flume answers, its lines whole: the folder's
/// as 2.1.322 and as 2.1.355 title it, and the repository's of 2.1.355.
/// Any other is a person's to answer, "Trust this repository and your home
/// folder?" and "Trust every worktree listed in this folder, now or
/// later?" among them, since a yes to either widens what the agent may do
/// (flume-answers-for-an-agent-only-whether-it-may-work-in-the-place).
pub fn trust_forms() -> Vec<TrustForm> {
    let form = |title: &str, choice: &str, opened: &str, wrapped: &str| TrustForm {
        title: title.into(),
        choice: choice.into(),
        opened: opened.into(),
        wrapped: wrapped.into(),
    };
    vec![
        form("Accessing workspace:", TRUST_QUESTION, "", ""),
        form(
            "Trust this folder?",
            TRUST_QUESTION,
            TRUST_OPENED,
            TRUST_WRAPPED,
        ),
        form(
            "Trust this repository?",
            TRUST_REPOSITORY,
            TRUST_OPENED,
            TRUST_WRAPPED,
        ),
    ]
}

/// The words 2.1.355 puts before the folder it was opened in.
const TRUST_OPENED: &str = "Opened from";

/// The mark 2.1.355 leads each row of a path with, where the pane is too
/// narrow for one row to hold it.
const TRUST_WRAPPED: &str = "\u{2502}";

/// The paths the question may name for `place`: its folder, and the
/// repository it was cut from, by the path flume holds and as Claude Code
/// names it, the folder that holds its common `.git`, or a bare clone's own
/// git directory. The repository is read where flume holds it and never
/// through the place's own files, which its agent writes.
fn trust_folders(place: &PlaceRef) -> Vec<String> {
    let mut folders = vec![place.location.clone(), place.repository.clone()];
    if let Ok(common) = Reader::at(&place.repository).common_dir() {
        folders.push(match common.strip_suffix("/.git") {
            Some(top) => top.into(),
            None => common,
        });
    }
    folders.retain(|folder| !folder.is_empty());
    folders.dedup();
    folders
}

/// The mark on the line of the dialog's choice in focus.
pub const TRUST_FOCUS: &str = "\u{276f}";

/// The key that moves the dialog's focus to the next choice.
pub const TRUST_NEXT: &str = "down";

/// The key that confirms the dialog's choice in focus.
pub const TRUST_CONFIRM: &str = "enter";

/// The source fragments of the pinned release the command rests on, each
/// named and as the release's program holds it: `--plugin-dir`, which
/// loads flume's plugin for the session alone; `--model`;
/// [`NO_BROWSER_FLAG`]; and the file
/// [`STANDING_PROMPT_FLAG`] names read as `--append-system-prompt`'s text
/// is, its words where no such file is. The settings', the resume's, the
/// effort's and the mode's options are their own modules' fragments.
pub fn command_fragments() -> Vec<(&'static str, String)> {
    vec![
        (
            "the option that loads a plugin for the session alone",
            "\"--plugin-dir <path>\",\"Load a plugin from a directory or .zip for this session only; a folder of plugins loads each child (repeatable: --plugin-dir A --plugin-dir B.zip)\"".into(),
        ),
        (
            "the option that names the session's model",
            "\"--model <model>\",\"Model for the current session.".into(),
        ),
        (
            "the option that keeps the person's browser from the session",
            format!("\"{NO_BROWSER_FLAG}\",\"Disable Claude in Chrome integration\""),
        ),
        (
            "the option that puts what differs between two places after the standing prompt",
            "(\"--exclude-dynamic-system-prompt-sections\",\"Move per-machine sections (cwd, env info, memory paths, git status) from the system prompt into the first user message.".into(),
        ),
        (
            "the standing prompt's file read as --append-system-prompt's text, and its words where none is",
            "{let s=no(o.appendSystemPromptFile);zo=Br(Bus(await xl(s)),o.appendSystemPrompt)}catch(s){if(E(s)===\"ENOENT\")return En(`Error: Append system prompt file not found: ${no(o.appendSystemPromptFile)}`)".into(),
        ),
    ]
}

/// The source fragments of the pinned release its folder-trust dialog
/// rests on, each named and as the release's program holds it: its
/// refusal listed first and in focus, [`TRUST_QUESTION`] its confirming
/// choice, and [`TRUST_FOCUS`] the mark of the choice in focus.
pub fn trust_fragments() -> Vec<(&'static str, String)> {
    vec![
        (
            "the dialog's choices, the refusal first and in focus",
            format!("cancelFirst:!0,focus:\"cancel\",confirmLabel:\"{TRUST_QUESTION}\",cancelLabel:p?\"No, continue without these permissions\":\"No, exit\""),
        ),
        (
            "the mark of the choice in focus",
            format!("pointer:\"\\u{:04X}\"", u32::from(TRUST_FOCUS.chars().next().expect("a mark"))),
        ),
    ]
}

/// The variables the command gives the agent, which the plugin's hooks
/// read (each-agent-carries-an-identity-that-no-other-live-agent-carries).
pub const AGENT: &str = "FLUME_AGENT";
pub const SECRET: &str = "FLUME_SECRET";
pub const PLACE: &str = "FLUME_PLACE";
pub const STAGE: &str = "FLUME_STAGE";

/// The variable naming the place's branch, set only where the place has
/// one: the PreToolUse guard acts only in a session whose start names it,
/// a place's own, and never in a standing role's, whose place has no
/// branch (a-worktree-names-its-one-submitter).
pub const BRANCH: &str = "FLUME_BRANCH";

/// The plugin's files, as `plugins/claude` holds them, by their path in
/// the plugin: its manifests, its hooks, its one hooks module, which pins
/// the place's line under the prompt, and the one it registers, which passes the account's usage windows to `flume
/// hook usage`, the /launch command, and the setting-up-flume skill,
/// which binds a repository's profiles.
pub const PLUGIN: [(&str, &str); 7] = [
    (
        ".claude-plugin/plugin.json",
        include_str!("../../../../../../plugins/claude/.claude-plugin/plugin.json"),
    ),
    (
        "hooks/hooks.json",
        include_str!("../../../../../../plugins/claude/hooks/hooks.json"),
    ),
    (
        "hooks/flume.ts",
        include_str!("../../../../../../plugins/claude/hooks/flume.ts"),
    ),
    (
        "hooks/usage.ts",
        include_str!("../../../../../../plugins/claude/hooks/usage.ts"),
    ),
    (
        ".mcp.json",
        include_str!("../../../../../../plugins/claude/.mcp.json"),
    ),
    (
        "commands/launch.md",
        include_str!("../../../../../../plugins/claude/commands/launch.md"),
    ),
    (
        "skills/setting-up-flume/SKILL.md",
        include_str!("../../../../../../plugins/claude/skills/setting-up-flume/SKILL.md"),
    ),
];

/// The file at `path` of the plugin, `text` in `plugins/claude`, as the
/// binary writes it for the agents it starts: each command naming
/// `flume`, a hook's or a module's, names the binary by its absolute path
/// instead
/// (each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up),
/// and the manifest, which names no version in `plugins/claude`, names
/// the binary's revision as its version
/// (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).
pub fn written(path: &str, text: &str, binary: &Path) -> String {
    if path == MANIFEST {
        if let Ok(serde_json::Value::Object(mut manifest)) = serde_json::from_str(text) {
            manifest.insert("version".into(), REVISION.into());
            let text = serde_json::to_string_pretty(&manifest).expect("a manifest as JSON");
            return format!("{text}\n");
        }
    }
    let binary = serde_json::to_string(&binary.to_string_lossy()).expect("a path as JSON");
    text.replace("\"command\": \"flume\"", &format!("\"command\": {binary}"))
        .replace(MODULE_FLUME, &format!("const FLUME = {binary};"))
}

/// How the module names the binary in `plugins/claude`, as a JavaScript
/// string, which a JSON string is too.
const MODULE_FLUME: &str = "const FLUME = \"flume\";";

/// The hex digest of `text`'s SHA-256.
pub fn digest(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// `text` with every run of whitespace one space and none at its ends.
pub fn collapsed(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The name of the tags Claude Code 2.1.322 wraps pasted text in, where
/// the account's features turn them on: `<pasted_content id="fad0">`
/// before the paste and `</pasted_content id="fad0">` after it, the id
/// four lowercase hex digits. A terminal sends a prompt as a paste, so the
/// prompt Claude Code submits, which its UserPromptSubmit hook and its
/// transcript hold, is the prompt sent inside these tags.
pub const PASTE_TAG: &str = "pasted_content";

/// The length of the paste tag `text` starts with, opening or closing;
/// none where it starts with no such tag.
fn paste_tag(text: &str) -> Option<usize> {
    let rest = text.strip_prefix("</").or_else(|| text.strip_prefix('<'))?;
    let rest = rest.strip_prefix(PASTE_TAG)?.strip_prefix(" id=\"")?;
    let id = rest.get(..4)?;
    if !id
        .bytes()
        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return None;
    }
    let rest = rest[4..].strip_prefix("\">")?;
    Some(text.len() - rest.len())
}

/// `text`, a prompt Claude Code submitted, with each paste tag it wrapped
/// around pasted text taken off, every run of whitespace then one space
/// and none at its ends: what the agent received, as it is compared with
/// the prompt sent ([`as_sent`]).
pub fn as_received(text: &str) -> String {
    collapsed(&bare_of(text, " "))
}

/// `text`, a prompt Claude Code submitted, with each paste tag it wrapped
/// around pasted text taken off, and all else as it was typed.
pub fn untagged(text: &str) -> String {
    bare_of(text, "")
}

/// `text` with `instead` in place of each paste tag.
fn bare_of(text: &str, instead: &str) -> String {
    let mut bare = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('<') {
        bare.push_str(&rest[..at]);
        let from = &rest[at..];
        match paste_tag(from) {
            Some(length) => {
                bare.push_str(instead);
                rest = &from[length..];
            }
            None => {
                bare.push('<');
                rest = &from[1..];
            }
        }
    }
    bare.push_str(rest);
    bare
}

/// `text`, a prompt flume sends, as Claude Code delivers it to the agent,
/// read as [`as_received`] reads what the agent received: the escape the
/// release puts on every prompt's text applied ([`paste::escaped`]), so a
/// prompt that quotes a paste tag reads as the agent read it, and its
/// whitespace collapsed. The escape cannot be undone, so the sent prompt
/// is read forward and the received text is never read back.
pub fn as_sent(text: &str) -> String {
    as_received(&paste::escaped(text))
}

/// Claude Code with flume's plugin.
#[derive(Clone, Debug)]
pub struct Claude {
    /// Where the plugin's versions are written.
    plugins: PathBuf,
    /// The binary the plugin's hooks call.
    binary: PathBuf,
}

impl Claude {
    /// The plugin under `$XDG_DATA_HOME/flume/plugins/claude`, its hooks
    /// calling the binary that runs.
    pub fn of_host() -> Claude {
        let data = std::env::var_os("XDG_DATA_HOME")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/share")
            });
        let binary = std::env::current_exe()
            .and_then(fs::canonicalize)
            .unwrap_or_else(|_| PathBuf::from("flume"));
        Claude::new(&data, &binary)
    }

    /// The plugin under `<data>/flume/plugins/claude`, its hooks calling
    /// `binary`.
    pub fn new(data: &Path, binary: &Path) -> Claude {
        Claude {
            plugins: data.join("flume/plugins/claude"),
            binary: binary.to_path_buf(),
        }
    }

    /// The plugin's directory for this revision of flume and this binary:
    /// the revision, then a digest of the binary's path and the files, so
    /// two binaries of one revision never share a plugin whose hooks name
    /// the other.
    pub fn plugin_dir(&self) -> PathBuf {
        let mut text = self.binary.to_string_lossy().into_owned();
        for (path, file) in PLUGIN {
            text.push('\0');
            text.push_str(path);
            text.push('\0');
            text.push_str(file);
        }
        self.plugins
            .join(format!("{REVISION}-{}", &digest(&text)[..12]))
    }

    /// The plugin, written once for this revision and binary: a directory
    /// already written is kept as it is, and one is written whole beside
    /// it and moved into place, so no agent loads half a plugin.
    pub fn plugin(&self) -> Result<PathBuf, String> {
        let dir = self.plugin_dir();
        if dir.join(PLUGIN[0].0).is_file() {
            return Ok(dir);
        }
        let partial = dir.with_extension(format!("partial-{}", std::process::id()));
        let write = || -> std::io::Result<()> {
            for (path, text) in PLUGIN {
                let file = partial.join(path);
                if let Some(parent) = file.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::write(file, written(path, text, &self.binary))?;
            }
            Ok(())
        };
        let outcome = write().and_then(|()| fs::rename(&partial, &dir));
        let _ = fs::remove_dir_all(&partial);
        match outcome {
            Ok(()) => Ok(dir),
            Err(_) if dir.join(PLUGIN[0].0).is_file() => Ok(dir),
            Err(error) => Err(format!("the plugin at {}: {error}", dir.display())),
        }
    }
}

/// The host user's home, its `HOME`.
fn login() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .map(PathBuf::from)
}

/// The `PATH` that a start under `env` finds its program on.
fn path_of(env: &BTreeMap<String, String>) -> String {
    env.get("PATH")
        .cloned()
        .or_else(|| std::env::var("PATH").ok())
        .unwrap_or_default()
}

impl Agent for Claude {
    /// What the start holds of its list, each thing found in the place's
    /// repository, in flume's own plugin or in one that the start uses; or
    /// why it is refused before anything opens ([`listed::holds`]): a
    /// plugin, a hook that guards the work, a consent of the person's or the
    /// program itself that is not there, or a file that does not read. A
    /// start that keeps its person's own setup is given no list.
    fn holds(
        &self,
        place: &PlaceRef,
        env: &BTreeMap<String, String>,
        contents: &Contents,
    ) -> Result<Held, String> {
        if contents.servers == Servers::Account {
            return Ok(Held {
                from: Servers::Account,
                ..Held::default()
            });
        }
        let program = match contents.program.as_str() {
            "" => NAME,
            program => program,
        };
        wrapper::itself(program, &path_of(env))?;
        let login = login();
        let home = carry::home(env, login.as_deref());
        let instructions = person::text(home.as_deref())?;
        let mut held = listed::holds(
            Path::new(&place.location),
            &self.plugin()?,
            &self.binary,
            &account::Account::of(env, login.as_deref())?,
            env.get(plugins::DIRS),
            contents,
        )?;
        if let (Some(text), Some(home)) = (instructions, home) {
            held.missing
                .extend(person::left_out(&text, &home, login.as_deref()));
        }
        Ok(held)
    }

    /// By its key and by the variable that outranks it ([`settings::text`]).
    fn memories(&self) -> MemoriesWay {
        MemoriesWay::Switched
    }

    fn instead(&self, key: &str, value: &serde_json::Value) -> Option<String> {
        settings::instead(key, value)
    }

    /// `claude [<the options of its list>] --plugin-dir <plugin> --settings <file> [--resume
    /// <session>] [--model <m>] [--effort <word>] [--permission-mode
    /// <mode>] --no-chrome --exclude-dynamic-system-prompt-sections
    /// [--append-system-prompt-file <file>]` in the place. The
    /// agent's resolved own settings are written as one JSON object to the
    /// file it lists beside the start's record and named by `--settings`,
    /// with flume's own keys, and never a file a layer named ([`settings`];
    /// a-programs-own-settings-are-given-under-its-name-and-taken-whole-for-each-key).
    /// A start with a list is held to it by the options, the settings and
    /// the views of its plugins that [`listed`] gives, and by what its
    /// account's settings file carries ([`account`]); one that keeps its
    /// person's setup gets none of them.
    /// The session is resumed where the start carries one. The effort is
    /// passed as written where one is given and none where it is none
    /// ([`effort`]). The mode is passed where one is given and none where
    /// it is none. The standing prompt goes in the start's own file beside
    /// its record, in place of the settings' instructions, which it holds, since herdr 0.9.5 types no argument holding a newline
    /// (claude-codes-standing-prompt-goes-by-a-file-of-the-starts-own). A
    /// listed start has its person's own instruction file ahead of it in that
    /// file ([`person`]). It
    /// runs the program the settings name by name or path, or the program
    /// it runs where it is a nix wrapper, with the variables the wrapper
    /// sets ([`wrapper`]), its account's environment and the four `FLUME_*`
    /// words, the prompt as its argument where the terminal cannot send it,
    /// and nothing of the caller's session
    /// (an-agent-gets-only-its-prompts-settings-identity-and-place-in-its-login-environment).
    /// The host user's login environment is the terminal's to give, set on
    /// the pane under herdr and the person's shell's under the printed
    /// command.
    fn command(
        &self,
        folder: &str,
        settings: &Settings,
        standing: Option<&str>,
        mode: Option<&str>,
        own: &BTreeMap<String, serde_json::Value>,
        holds: &Held,
        resume: Option<&str>,
        env: &BTreeMap<String, String>,
        place: &PlaceRef,
        identity: &Identity,
        secret: &Secret,
        prompt: &str,
    ) -> AgentCommand {
        let plugin = self.plugin().unwrap_or_else(|_| self.plugin_dir());
        let mut env: BTreeMap<String, String> = env.clone();
        let mut own = own.clone();
        let memories = settings.memories.unwrap_or_default();
        let mut session = SessionFiles::default();
        let mut unwritten = None;
        let listed = holds.from == Servers::Listed;
        let mut instructions = None;
        let mut args = if listed {
            let login = login();
            let location = Path::new(&place.location);
            let given = listed::given(
                holds,
                location,
                Record::at(folder, identity).dir(),
                &plugin,
                &self.binary,
            );
            session.files = given.files;
            session.links = given.links;
            // What does not read refused the start before it was claimed.
            instructions = person::text(carry::home(&env, login.as_deref()).as_deref())
                .ok()
                .flatten();
            let account = account::Account::of(&env, login.as_deref()).unwrap_or_default();
            account.carried(&mut own, mode, memories);
            listed::settled(&mut own, holds, location);
            let variables = account.variables(&env);
            if !variables.is_empty() {
                let names: Vec<&str> = variables.keys().map(String::as_str).collect();
                unwritten = Some(Unwritten {
                    names: variables.keys().cloned().collect(),
                    giver: vec![
                        self.binary.to_string_lossy().into_owned(),
                        "ack".into(),
                        "given".into(),
                        "--settings".into(),
                        account.file().to_string_lossy().into_owned(),
                        "--names".into(),
                        names.join(","),
                        "--".into(),
                    ],
                });
            }
            env.extend(variables);
            env.extend(given.env);
            given.args
        } else {
            vec![
                plugins::FLAG.to_string(),
                plugin.to_string_lossy().into_owned(),
            ]
        };
        let mut files = BTreeMap::new();
        let file = settings::file(folder, identity)
            .to_string_lossy()
            .into_owned();
        args.extend([settings::FLAG.to_string(), file.clone()]);
        files.insert(file, settings::text(&own, memories));
        if let Some(session) = resume {
            args.extend([carry::FLAG.to_string(), session.to_string()]);
        }
        if let Some(model) = settings.model.as_ref().and_then(PerProgram::one) {
            args.extend(["--model".to_string(), model.to_string()]);
        }
        if let Some(word) = settings.effort.as_ref().and_then(PerProgram::one) {
            args.extend([effort::FLAG.to_string(), word.to_string()]);
        }
        if let Some(mode) = mode {
            args.extend([mode::FLAG.to_string(), mode.to_string()]);
        }
        args.extend([NO_BROWSER_FLAG, SHARED_START_FLAG].map(String::from));
        if let Some(standing) = flume_core::standing_prompt([instructions.as_deref(), standing]) {
            // A file that cannot be written is named all the same, as the
            // plugin is: Claude Code's words that it is missing are the
            // screen of the start that never came up.
            let record = Record::at(folder, identity);
            let _ = record.set_standing_prompt(&standing);
            args.extend([
                STANDING_PROMPT_FLAG.to_string(),
                record.standing_prompt().to_string_lossy().into_owned(),
            ]);
        }
        let mut program = settings.program.clone().unwrap_or_else(|| NAME.into());
        let path = path_of(&env);
        let first = wrapper::located(&program, &path);
        let itself = if listed {
            wrapper::itself(&program, &path).ok().flatten()
        } else {
            None
        };
        // A host's script passed over is one that the program's name would
        // still run.
        if itself.is_some() && itself != first {
            program = itself
                .as_ref()
                .map_or(program, |file| file.to_string_lossy().into_owned());
        }
        if let Some(wrapped) = itself.or(first).and_then(|file| wrapper::unwrapped(&file)) {
            program = wrapped.program.to_string_lossy().into_owned();
            wrapped.environment(&mut env);
        }
        env.insert(AGENT.into(), identity.to_string());
        env.insert(SECRET.into(), secret.0.clone());
        env.insert(PLACE.into(), place.location.clone());
        env.insert(STAGE.into(), identity.stage.clone());
        // The guard acts only where the place has a branch of its own; a
        // standing role's place has none (a-worktree-names-its-one-submitter).
        if !place.branch.is_empty() {
            env.insert(BRANCH.into(), place.branch.clone());
        }
        AgentCommand {
            program,
            args,
            env,
            prompt_args: vec![prompt.to_string()],
            folder_trust: Some(FolderTrust {
                forms: trust_forms(),
                folders: trust_folders(place),
                focus: TRUST_FOCUS.into(),
                next: TRUST_NEXT.into(),
                confirm: TRUST_CONFIRM.into(),
            }),
            kind: Some(KIND.into()),
            files,
            session,
            unwritten,
            launcher: vec![],
            hold: vec![],
        }
    }

    /// The start's started ack.
    fn started(&self, folder: &str, agent: &Identity) -> Reading {
        let record = Record::at(folder, agent);
        if !record.readable() {
            return Reading::Unknown;
        }
        match record.started() {
            Some(_) => Reading::Yes,
            None => Reading::No,
        }
    }

    /// The session its started ack names, none before it said it started.
    fn conversation(&self, folder: &str, agent: &Identity) -> Option<String> {
        Record::at(folder, agent)
            .started()
            .map(|started| started.session_id)
            .filter(|session| !session.is_empty())
    }

    /// The start's received ack, the prompt's digest matched; where none
    /// came, the transcript's user turn or queued record holding the
    /// prompt, a slash command by its name and arguments; each compared
    /// with the prompt as Claude Code delivers it ([`as_sent`]), the
    /// received text with its paste tags taken off ([`as_received`]), and
    /// both with their whitespace collapsed; a transcript not yet written
    /// reads not received (flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt).
    fn received(&self, folder: &str, agent: &Identity, text: &str) -> Received {
        let record = Record::at(folder, agent);
        if !record.readable() {
            return Received::Unknown;
        }
        match record.received(&digest(&as_sent(text))) {
            Some(true) => {
                return Received::Received {
                    record: record.received_path().to_string_lossy().into_owned(),
                }
            }
            Some(false) => {}
            None => return Received::Unknown,
        }
        let Some(started) = record.started() else {
            return Received::NotReceived {
                record: record.dir().to_string_lossy().into_owned(),
            };
        };
        // With the plugin's hooks in force every prompt Claude Code submits
        // is acked, a queued one when it is submitted; a slash command
        // Claude Code runs itself fires no UserPromptSubmit, and only its
        // transcript can say it was received.
        if !as_sent(text).starts_with('/') {
            return Received::NotReceived {
                record: record.received_path().to_string_lossy().into_owned(),
            };
        }
        let path = started.transcript_path.clone();
        match transcript::Transcript::read_from(Path::new(&path), started.from) {
            transcript::Read::Read(transcript) if transcript.holds_prompt(text) => {
                Received::Received { record: path }
            }
            transcript::Read::Read(_) | transcript::Read::NotWritten => {
                Received::NotReceived { record: path }
            }
            transcript::Read::Unreadable => Received::Unknown,
        }
    }

    /// The mark the plugin leaves on a question, a plan or a permission
    /// prompt for a person, until the start's own part of the transcript
    /// holds its answer.
    fn asking(&self, folder: &str, agent: &Identity) -> Reading {
        let record = Record::at(folder, agent);
        if !record.readable() {
            return Reading::Unknown;
        }
        let Some(mark) = record.asking() else {
            return Reading::No;
        };
        let answered = record.started().is_some_and(|started| {
            matches!(
                transcript::Transcript::read_from(
                    Path::new(&started.transcript_path),
                    started.from
                ),
                transcript::Read::Read(transcript) if transcript.answered(&mark)
            )
        });
        if answered {
            Reading::No
        } else {
            Reading::Yes
        }
    }

    /// Background shells and tasks the start's own part of the transcript
    /// shows started and not finished, the transcript the started ack named
    /// or, for an agent begun otherwise than its start recorded, the one
    /// its word named, each past the length it held then; a transcript not
    /// yet written shows none, since 2.1.322 writes it at the session's
    /// first message and own work starts only in a turn.
    fn own_work(&self, folder: &str, agent: &Identity) -> Reading {
        let record = Record::at(folder, agent);
        let Some((transcript, from)) = record.readable().then(|| record.transcript()).flatten()
        else {
            return Reading::Unknown;
        };
        match transcript::Transcript::read_from(Path::new(&transcript), from) {
            transcript::Read::Read(transcript) => {
                if transcript.background_running().is_empty() {
                    Reading::No
                } else {
                    Reading::Yes
                }
            }
            transcript::Read::NotWritten => Reading::No,
            transcript::Read::Unreadable => Reading::Unknown,
        }
    }

    /// Each background shell and task that [`Claude::own_work`] reads
    /// running, from the same part of the same transcript, by its task's
    /// id, with the description and time of the call that started it; none
    /// where the record or the transcript cannot be read.
    fn own_tasks(&self, folder: &str, agent: &Identity) -> Vec<OwnTask> {
        let record = Record::at(folder, agent);
        let Some((transcript, from)) = record.readable().then(|| record.transcript()).flatten()
        else {
            return vec![];
        };
        match transcript::Transcript::read_from(Path::new(&transcript), from) {
            transcript::Read::Read(transcript) => transcript.background_tasks(),
            transcript::Read::NotWritten | transcript::Read::Unreadable => vec![],
        }
    }

    /// The reason the StopFailure hook recorded, until the agent took
    /// another prompt and wrote a message after the turn that failed; then
    /// the last such message. The last message of the start's own part of
    /// the transcript where no turn failed. A reason that an earlier flume
    /// recorded, with no word of where the transcript stood, stands.
    fn last_words(&self, folder: &str, agent: &Identity) -> Option<String> {
        let record = Record::at(folder, agent);
        if !record.readable() {
            return None;
        }
        let reason = record.last_words();
        let after = record.last_words_after();
        if reason.is_some() && (record.failure().is_some() || after.is_none()) {
            return reason;
        }
        let said = record.started().and_then(|started| {
            let path = Path::new(&started.transcript_path);
            let from = match reason {
                Some(_) => after.map_or(started.from, |after| after.max(started.from)),
                None => started.from,
            };
            match transcript::Transcript::read_from(path, from) {
                transcript::Read::Read(transcript) => transcript.last_message(),
                _ => None,
            }
        });
        said.or(reason)
    }

    /// A usage limit, where the StopFailure hook recorded `rate_limit` with
    /// words that open as 2.1.322's usage-limit messages do, with the
    /// reset they name read from when the hook ran ([`limit`]); a failure
    /// of other words, or none, is no usage limit, and the received ack of
    /// the next prompt takes the failure out of the record, so it is the
    /// latest turn's alone
    /// (a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another).
    fn spent(&self, folder: &str, agent: &Identity) -> Spent {
        let record = Record::at(folder, agent);
        if !record.readable() {
            return Spent::Unknown;
        }
        match record.failure() {
            Some(failure) if limit::usage_limit(&failure.error, &failure.words) => Spent::Yes {
                until: limit::reset(&failure.words, failure.at),
                words: failure.words,
            },
            _ => Spent::No,
        }
    }

    /// Broken off where the StopFailure hook recorded the latest turn's
    /// failure; else as the start's own part of the transcript shows it
    /// ([`transcript::Transcript::turn`]), and unknown where that is not
    /// written or cannot be read.
    fn turn(&self, folder: &str, agent: &Identity) -> TurnRead {
        let record = Record::at(folder, agent);
        if !record.readable() {
            return TurnRead::Unknown;
        }
        if record.failure().is_some() {
            return TurnRead::BrokenOff;
        }
        let Some((transcript, from)) = record.transcript() else {
            return TurnRead::Unknown;
        };
        match transcript::Transcript::read_from(Path::new(&transcript), from) {
            transcript::Read::Read(transcript) => transcript.turn(),
            transcript::Read::NotWritten | transcript::Read::Unreadable => TurnRead::Unknown,
        }
    }

    /// Every part, each from Claude Code's own record or its plugin's
    /// hooks, named in turn so a part added later is built here only by
    /// the change that builds it
    /// (flume-runs-every-program-its-terminal-can-start-under-a-profile):
    /// the plugin's module passes each report of the windows to `flume hook
    /// usage`, and the start's first prompt's UserPromptSubmit input names
    /// the mode the session runs in.
    fn parts(&self) -> Parts {
        Parts::of(&[
            Part::Started,
            Part::Received,
            Part::Asking,
            Part::OwnWork,
            Part::LastWords,
            Part::Spent,
            Part::Windows,
            Part::SendBack,
            Part::Guard,
            Part::OnQuiet,
            Part::Mode,
            Part::Instructions,
            Part::Carry,
            Part::OwnSettings,
            Part::Notice,
        ])
    }

    /// The notice written to the inbox the start's session last reported
    /// ([`inbox`]).
    fn post(&self, folder: &str, agent: &Identity, line: &str) -> Posted {
        inbox::post(&Record::at(folder, agent), line)
    }

    /// Whether the start's session reported an inbox ([`inbox`]).
    fn posts(&self, folder: &str, agent: &Identity) -> bool {
        Record::at(folder, agent).inbox().is_some()
    }

    /// The transcript's turn or queued record that holds the line posted to
    /// the session's inbox.
    fn took(&self, folder: &str, agent: &Identity, text: &str, since: Seconds) -> Received {
        let record = Record::at(folder, agent);
        let Some(started) = record.started() else {
            return Received::Unknown;
        };
        let path = started.transcript_path;
        match transcript::Transcript::read_from(Path::new(&path), started.from) {
            transcript::Read::Read(transcript) if transcript.took_line(text, since) => {
                Received::Received { record: path }
            }
            transcript::Read::Read(_) | transcript::Read::NotWritten => {
                Received::NotReceived { record: path }
            }
            transcript::Read::Unreadable => Received::Unknown,
        }
    }

    /// The digest that the received ack of `text`, typed as a prompt, has.
    fn prompt_key(&self, text: &str) -> Option<String> {
        Some(digest(&as_sent(text)))
    }

    /// Each prompt of the session's whole transcript, one from before a
    /// resume among them, as Claude Code records it
    /// ([`transcript::Transcript::prompts_held`]).
    fn prompts(&self, folder: &str, agent: &Identity) -> Option<Vec<PromptHeld>> {
        let started = Record::at(folder, agent).started()?;
        match transcript::Transcript::read(Path::new(&started.transcript_path)) {
            transcript::Read::Read(transcript) => Some(transcript.prompts_held()),
            _ => None,
        }
    }

    /// The windows `flume hook usage` kept beside the start's record, with
    /// the session its started ack names; none yet where the record holds
    /// none; unknown where it cannot be read ([`windows`];
    /// an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).
    fn windows(&self, folder: &str, agent: &Identity) -> Windows {
        windows::windows(folder, agent)
    }

    /// Yes with the stopped start's session where the chosen account's
    /// configuration home reaches its transcript, the very file, and no
    /// otherwise, naming `CLAUDE_CONFIG_DIR` and no path; read only, the
    /// host user's home its `HOME` ([`carry`]).
    fn carry(&self, folder: &str, earlier: &Identity, env: &BTreeMap<String, String>) -> Carry {
        carry::carry(&Record::at(folder, earlier), env, login().as_deref())
    }

    /// Runs with each process whose record under a given account's
    /// configuration home names the start's session and runs as recorded,
    /// or whose arguments resume it under any home; none where none does;
    /// unknown naming `CLAUDE_CONFIG_DIR` or the host's processes and no
    /// path where they cannot be read; read only, the host user's home its
    /// `HOME` ([`live`]).
    fn live(&self, folder: &str, start: &Identity, envs: &[BTreeMap<String, String>]) -> Live {
        live::live(
            &Record::at(folder, start),
            envs,
            login().as_deref(),
            live::processes,
        )
    }

    /// The credentials 2.1.322 keeps from every process it starts, its
    /// hooks among them ([`withheld::WITHHELD`]), and the account's list of
    /// plugin folders, which a listed start gives the program empty.
    fn withheld(&self) -> Vec<String> {
        withheld::WITHHELD
            .iter()
            .chain([&plugins::DIRS])
            .map(|name| name.to_string())
            .collect()
    }

    /// The choice of 2.1.322's own that the entry means, or its own value
    /// as written where it is one of that release's ([`mode`];
    /// an-agents-mode-is-one-of-flumes-four-or-its-programs-own-mapped-exactly).
    fn mode(&self, entry: &ModeEntry) -> Result<String, String> {
        mode::map(entry).map(str::to_string)
    }

    /// Each of 2.1.322's five `--effort` words, and any other refused
    /// naming it, `claude` and the five ([`effort`];
    /// a-model-and-an-effort-are-the-programs-own-words-passed-as-written).
    fn effort(&self, word: &str) -> Result<(), String> {
        effort::take(word)
    }

    /// Every name, since the pinned release's model names are open: its
    /// aliases such as `opus` and its full names alike, passed by
    /// `--model` as written
    /// (a-model-and-an-effort-are-the-programs-own-words-passed-as-written).
    fn model(&self, _name: &str) -> Result<(), String> {
        Ok(())
    }

    /// [`KIND`], by which herdr names Claude Code.
    fn kind(&self) -> Option<&str> {
        Some(KIND)
    }

    /// `CLAUDE_CODE_EFFORT_LEVEL`, which 2.1.322 reads over `--effort`
    /// ([`effort::VARIABLE`]).
    fn effort_variable(&self) -> Option<&'static str> {
        Some(effort::VARIABLE)
    }

    /// `CLAUDE_CONFIG_DIR`, the folder 2.1.322 keeps its settings and
    /// sign-in in under an account, an empty value none as
    /// [`carry::home`] reads it ([`carry::CONFIG_DIR`];
    /// status-names-each-accounts-configuration-home).
    fn home_variable(&self) -> Option<&'static str> {
        Some(carry::CONFIG_DIR)
    }

    /// 2.1.322's keys that another of flume's settings, the account or a
    /// person owns, each with its owner ([`settings::reserved`]).
    fn reserved(&self) -> Vec<Reserved> {
        settings::reserved()
    }

    /// Every entry, taken as written: `--settings` passes any keys of
    /// 2.1.322's settings, and the release reads them as it reads its own
    /// (a-programs-own-settings-are-given-under-its-name-and-taken-whole-for-each-key).
    fn own(&self, _given: &BTreeMap<String, serde_json::Value>) -> Result<(), String> {
        Ok(())
    }

    /// The hooks' word that the agent began otherwise than its start
    /// recorded: SessionStart's, written in place of the started ack, or
    /// UserPromptSubmit's at the start's first prompt, written in place of
    /// its received ack.
    fn started_without(&self, folder: &str, agent: &Identity) -> Option<Unsettled> {
        let record = Record::at(folder, agent);
        if !record.readable() {
            return None;
        }
        record.unsettled().map(|unsettled| unsettled.unsettled)
    }

    /// A plugin of another revision than this flume's, as the started ack
    /// named the version its manifest gives.
    fn notes(&self, folder: &str, agent: &Identity) -> Vec<String> {
        let record = Record::at(folder, agent);
        match record.started() {
            Some(started) if started.plugin_version != REVISION => vec![format!(
                "the agent runs flume's plugin of revision {}, and this flume is revision {REVISION}",
                if started.plugin_version.is_empty() {
                    "unknown"
                } else {
                    &started.plugin_version
                }
            )],
            _ => vec![],
        }
    }

    /// `flume needs "<words>"` and `flume needs --found "<words>"`, a
    /// found being work a stage before this one must do again: the same
    /// words for every start of every stage
    /// (each-prompt-gives-its-agent-the-one-way-to-stop-short).
    fn stop_short(&self, _agent: &Identity) -> String {
        "run `flume needs \"<words>\"` when you cannot go on without an answer, saying what you need, or `flume needs --found \"<words>\"` when you found work a stage before this one must do again, saying what you found; then stop. Where the answers to your question can be picked, or it has more than one part, ask it as a set in place of the words: `flume needs --set <file>`, or `--set -` for standard input, in the form that `flume needs --help` gives.".into()
    }

    /// `--to <name>` given to `flume needs`, the name as the prompt lists
    /// it (each-prompt-gives-its-agent-the-one-way-to-stop-short).
    fn stop_short_to(&self) -> String {
        "name it with `--to`, as `flume needs --to <name> \"<words>\"` or `flume needs --found --to <name> \"<words>\"`, the name written as listed here".into()
    }

    /// Each act the PreToolUse hook refused
    /// (an-agent-never-submits-merges-or-pushes-and-flume-refuses-each-try).
    fn guard(&self, folder: &str, agent: &Identity) -> Guarded {
        Guarded::Refused {
            acts: Record::at(folder, agent).refused(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A command built for a start of the profile `claude`, under a data
    /// directory of the test's own.
    fn command_of(claude: &Claude, folder: &Path) -> AgentCommand {
        command_in(
            claude,
            folder,
            &PlaceRef {
                repository: "/r".into(),
                location: "/r/places/fix--one".into(),
                branch: "fix/one".into(),
                base: "main".into(),
                drive: "local".into(),
            },
        )
    }

    /// A command built for a start of the profile `claude` in `place`,
    /// under a data directory of the test's own.
    fn command_in(claude: &Claude, folder: &Path, place: &PlaceRef) -> AgentCommand {
        let identity = Identity {
            repository: "0123456789ab".into(),
            place: "fix--one".into(),
            stage: "code".into(),
            start: 1,
            resume: 0,
        };
        claude.command(
            &folder.to_string_lossy(),
            &Settings::default(),
            None,
            None,
            &BTreeMap::new(),
            &flume_seams::Held::default(),
            None,
            &BTreeMap::new(),
            place,
            &identity,
            &Secret("s3cret".into()),
            "do the work",
        )
    }

    /// agent-profile's "The command names the branch only where the place
    /// has one": a fix's command names `FLUME_BRANCH` as `fix/one`, and a
    /// standing role's, whose place has no branch, names none
    /// (a-worktree-names-its-one-submitter).
    #[test]
    fn the_command_names_the_places_branch_only_where_it_has_one() {
        let dir = scratch("branch");
        let claude = Claude::new(&dir, Path::new("/opt/flume/bin/flume"));
        let fix = command_of(&claude, &dir);
        assert_eq!(
            fix.env.get(BRANCH).map(String::as_str),
            Some("fix/one"),
            "the fix's branch"
        );
        let standing = command_in(
            &claude,
            &dir,
            &PlaceRef {
                repository: "/r".into(),
                location: "/r/places/desk--east-ops".into(),
                branch: String::new(),
                base: "main".into(),
                drive: "local".into(),
            },
        );
        assert!(
            !standing.env.contains_key(BRANCH),
            "a standing role's command names a branch: {:?}",
            standing.env
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// A scratch directory of the test's own, named `name`.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("flume-claude-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("a scratch directory");
        dir
    }

    #[test]
    fn the_trust_fragments_are_written_as_the_release_writes_them() {
        let fragments: Vec<String> = trust_fragments()
            .into_iter()
            .map(|(_, text)| text)
            .collect();
        assert_eq!(
            fragments,
            [
                r#"cancelFirst:!0,focus:"cancel",confirmLabel:"Yes, I trust this folder",cancelLabel:p?"No, continue without these permissions":"No, exit""#,
                r#"pointer:"\u276F""#,
            ]
        );
    }

    #[test]
    fn the_plugin_written_carries_its_module_naming_the_binary() {
        // The plugin written for an agent: hooks.json names the one
        // module, flume.ts, which names the binary by its absolute path,
        // and no line.ts is written.
        let dir = scratch("written");
        let claude = Claude::new(&dir, Path::new("/opt/flume/bin/flume"));
        let plugin = claude.plugin().expect("the plugin written");
        let hooks = fs::read_to_string(plugin.join("hooks/hooks.json")).expect("the hooks");
        let hooks: serde_json::Value = serde_json::from_str(&hooks).expect("the hooks as JSON");
        assert_eq!(hooks["modules"], serde_json::json!(["./flume.ts"]));
        let module = fs::read_to_string(plugin.join("hooks/flume.ts")).expect("the module");
        assert!(
            module.contains("const FLUME = \"/opt/flume/bin/flume\";"),
            "{module}"
        );
        assert!(!module.contains("const FLUME = \"flume\";"), "{module}");
        assert!(!module.contains("\"deliver\""), "{module}");
        assert!(!plugin.join("hooks/line.ts").exists(), "a line.ts written");
        let _ = fs::remove_dir_all(&dir);
    }

    /// claude-code-plugin's "The plugin's files read": no file the binary
    /// writes into the plugin names a call to a remote, and the skill
    /// names the merge queue's refresh in its place
    /// (an-agent-in-a-place-calls-no-git-remote-where-sluice-runs).
    #[test]
    fn no_file_of_the_plugin_tells_an_agent_to_call_a_remote() {
        let dir = scratch("remote");
        let claude = Claude::new(&dir, Path::new("/opt/flume/bin/flume"));
        let plugin = claude.plugin().expect("the plugin written");
        for (path, _) in PLUGIN {
            let text = fs::read_to_string(plugin.join(path)).expect("a file of the plugin");
            // The calls as text, never an argument list, which the fence of
            // git's calls to a remote reads as a call
            // (a-host-fetches-only-for-an-act-even-under-load).
            for call in "git fetch\ngit pull\ngit ls-remote\ngit remote update".lines() {
                assert!(!text.contains(call), "{path} names {call}");
            }
        }
        let skill =
            fs::read_to_string(plugin.join("skills/setting-up-flume/SKILL.md")).expect("the skill");
        assert!(skill.contains("sluice refresh"), "{skill}");
        let _ = fs::remove_dir_all(&dir);
    }
}
