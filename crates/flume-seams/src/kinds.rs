//! A kind as read-kinds gives it, the declaration it came from, and the
//! repository's binding. Also a kind's identity and name, a package, a
//! source's listing, a lock, and where a place's kind came from. The
//! fields are flume's own vocabulary, never the kind format's: a kinds
//! profile maps the format onto them
//! (flume-defines-no-field-of-the-kind-format).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A named list of stages in order, at a version
/// (a-kind-is-a-simple-kind-or-a-statechart-kind).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kind {
    pub name: String,
    pub version: u32,
    /// The prefix of its places' branches, `<prefix>/<name>`.
    pub branch_prefix: String,
    /// Whether its first stage starts in a place that could not be made
    /// ready (a-failed-readiness-holds-the-first-stage-unless-its-kind-goes-on).
    pub starts_unready: bool,
    pub lands: bool,
    /// The type that its places' work lands as, one word such as `feat`, as
    /// the kind's reader gives it. None when it gives none, as for a kind
    /// kept before flume read it
    /// (flume-lands-a-place-under-its-title-and-its-kinds-type).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lands_as: Option<String>,
    /// Settings its declaration gives every stage's agent and the stages
    /// it names. A stage's own settings come before those for every stage
    /// (an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order).
    #[serde(default)]
    pub agents: KindSettings,
    pub stages: Vec<Stage>,
    /// The label its declaration gives its places, which the host's
    /// configuration may replace. None when it gives none
    /// (a-label-is-a-share-of-its-streams-agents-and-nothing-more).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// For a kind that lands with no stages, its landing fix: the kind its
    /// fixes run as, as the kind's reader gives it. weir's format gives it
    /// as that kind's identity with its version
    /// (a-kind-that-lands-names-its-landing-fix-by-identity-in-both-formats).
    /// Its place's launch resolves it as a launch's name resolves. None
    /// when it names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fix: Option<String>,
    /// How many landing fixes such a kind runs before its place waits on
    /// its caller, as the kind's reader gives it. weir's format gives it as
    /// `max_landing_fixes`. None when it gives none, and then flume's
    /// default for a stage's bound holds
    /// (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fix_limit: Option<u32>,
    /// For a statechart kind, its statechart. Its `stages` are then empty,
    /// and its own fields are the statechart kind's. None for a simple
    /// kind
    /// (flume-reads-and-runs-both-kind-formats-side-by-side).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub statechart: Option<KindStatechart>,
}

impl Kind {
    /// Whether it is a statechart kind, run on the family's engine and never
    /// by a simple kind's stages
    /// (flume-runs-a-statechart-kind-on-the-familys-engine-and-decides-no-transition).
    pub fn is_statechart(&self) -> bool {
        self.statechart.is_some()
    }
}

/// A statechart kind as its kinds profile read it: its title, its table
/// spelled as a declaration of it alone, and the stage template's
/// parameters of each state that gives them, by the state's path. The
/// kinds seam reads the table back into the engine's types at each
/// settle. Its fields are flume's, never the format's: the engine's
/// statechart is read only from `text`
/// (flume-defines-no-field-of-the-kind-format).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KindStatechart {
    /// The words a person reads for the kind.
    pub title: String,
    /// The kind's table spelled as a declaration of it alone, as the kinds
    /// profile read it at the launch
    /// (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them).
    pub text: String,
    /// Each state that gives stage parameters, by its path: its regions'
    /// names and its own joined by `.`, as `stages.test`.
    #[serde(default)]
    pub stages: BTreeMap<String, ChartStage>,
}

/// The parameters a state of the stage template or the command template
/// gives (a-statechart-kind-composes-the-templates-rules-and-atoms-flume-binds).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChartStage {
    /// The agents it runs its sessions as: entries it lists, or a rule
    /// read against the place.
    pub agents: ChartAgents,
    /// How its sessions join: all where it names none.
    #[serde(default)]
    pub join: Join,
    /// What each session delivers, each one of the deliverable forms, a
    /// path naming `{{session}}` or `{{file}}` filled for each.
    #[serde(default)]
    pub deliverables: Vec<Deliverable>,
    /// Its sessions' prompt's text, read beside the declaration, with its
    /// parts unfilled. None when it names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    /// The state of its own region a send-back returns to, as written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_fail: Option<String>,
    /// How many times it is sent back before the place waits on its
    /// caller, or for a command stage how many of its failures its kind
    /// takes on. None when it names none, and then flume's default holds
    /// (a-command-stages-failure-goes-on-only-where-its-kind-reads-it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub send_back_limit: Option<u32>,
    /// For a command stage, the command it runs in place of an agent, as
    /// the kinds profile found its program, its words unfilled. None when
    /// the state names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<StageCommand>,
    /// The text of the standing instructions of its sessions' agents, read
    /// beside the declaration as its prompt is, and never filled. None when
    /// it names none
    /// (an-agents-standing-prompt-holds-the-goals-intent-standing-instructions-and-settings-in-that-order).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub standing: Option<String>,
    /// What its agent starts with, in the order of its standing prompt; none
    /// where the stage lists no context, which gives it as little as an
    /// empty list does
    /// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<Vec<ContextEntry>>,
    /// Who ends the stage (a-stages-end-takes-the-policy-auto-or-manual): a
    /// manual one passes on its caller's word, and where it is the last that a
    /// region ran, the place waits for that word at its end.
    #[serde(default, skip_serializing_if = "Policy::is_auto")]
    pub policy: Policy,
}

/// A command stage's command: its program, as the kinds profile found it
/// beside the declaration, and then its arguments as written, their parts
/// unfilled (a-command-stage-runs-one-declared-command-in-place-of-an-agent).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageCommand {
    pub program: CommandProgram,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub arguments: Vec<String>,
}

impl StageCommand {
    /// Each word of the command as written: its program's and then its
    /// arguments.
    pub fn words(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.program.word()).chain(self.arguments.iter().map(String::as_str))
    }
}

/// Where a command stage's program is: a file of the repository by its
/// path from the repository's root, for a repository's declaration; a
/// file of the host by its absolute path, for a launch's file or a
/// package; or a program the host user's login environment finds by its
/// name, for a word that holds no `/`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CommandProgram {
    Repository(String),
    Host(String),
    Named(String),
}

impl CommandProgram {
    /// The program's word: its path or its name.
    pub fn word(&self) -> &str {
        match self {
            CommandProgram::Repository(word)
            | CommandProgram::Host(word)
            | CommandProgram::Named(word) => word,
        }
    }
}

/// A statechart kind read back into the engine's types: its statechart,
/// and the templates its states run by the name a state's `machine` gives
/// them, the stage template's and the command template's among them
/// (flume-runs-a-statechart-kind-on-the-familys-engine-and-decides-no-transition).
#[derive(Clone, Debug, PartialEq)]
pub struct Charts {
    pub chart: weir_engine::Statechart,
    pub templates: BTreeMap<String, weir_engine::Statechart>,
}

/// A stage's agents: entries, one session each with its settings, or a
/// rule read against the place with its pattern.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChartAgents {
    Entries(Vec<Settings>),
    Rule {
        rule: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pattern: Option<String>,
        /// What the stage names for the sessions that the rule gives it,
        /// and no other setting.
        #[serde(default, skip_serializing_if = "gives_nothing")]
        names: Box<Settings>,
    },
}

fn gives_nothing(names: &Settings) -> bool {
    *names == Settings::default()
}

/// How a stage's sessions join: every one, any one, or a count.
/// Its [`Display`](std::fmt::Display) is its spelling, `all`, `any` or
/// `count:<n>`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Join {
    #[default]
    All,
    Any,
    Count(u32),
}

impl Join {
    /// How many sessions that delivered meet it, of `sessions`.
    pub fn needs(self, sessions: usize) -> usize {
        match self {
            Join::All => sessions,
            Join::Any => 1.min(sessions),
            Join::Count(n) => n as usize,
        }
    }
}

impl std::fmt::Display for Join {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Join::All => f.write_str("all"),
            Join::Any => f.write_str("any"),
            Join::Count(n) => write!(f, "count:{n}"),
        }
    }
}

/// One step of a kind, as declared. Every agent and every deliverable it
/// names is kept, so the core can refuse a stage that asks for more than
/// flume runs (flume-refuses-a-launch-that-asks-for-more-than-it-runs).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stage {
    pub name: String,
    /// The prompt's text, with its parts unfilled.
    pub prompt: String,
    /// Who ends it: `auto`, once its deliverable exists, or `manual`, which
    /// also waits for a person's word
    /// (a-stages-end-takes-the-policy-auto-or-manual).
    pub policy: Policy,
    pub deliverables: Vec<Deliverable>,
    pub agents: Vec<Settings>,
    /// How long its agent may be quiet before the stage is stuck.
    pub quiet_limit: Option<u64>,
    /// On a kind's last stage, the stage a failed submission sends its
    /// place back to.
    pub send_back_to: Option<String>,
    /// On a kind's last stage, how many times a place may go back before
    /// it waits on its caller
    /// (a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound).
    pub send_back_limit: Option<u32>,
    /// What the stage makes besides its deliverable, each by the name its
    /// declaration gives it. None when it declares nothing
    /// (a-stage-records-what-it-makes-and-flume-carries-it-as-written).
    #[serde(default)]
    pub makes: Vec<String>,
    /// Whether the stage repeats per task group: a fresh agent for each
    /// group of its change's tasks in turn, in the same place
    /// (a-repeating-stage-works-one-task-group-at-a-time). False when it
    /// declares nothing.
    #[serde(default)]
    pub repeats: bool,
    /// Whether its kind hibernates the stage. A conversation's agent is
    /// ended once idle past its hibernate time. Any such stage's agent is
    /// ended at its caller's word or at the end of its keep-open wait. Its
    /// session is kept for a resume
    /// (a-stage-that-hibernates-ends-its-agent-and-keeps-its-session-for-a-resume).
    /// Read from weir's `Stage` alone, never from its sections
    /// (flume-defines-no-field-of-the-kind-format). False when the kind
    /// declares nothing.
    #[serde(default)]
    pub hibernates: bool,
    /// The text of its agent's standing instructions, read beside the
    /// declaration as its prompt is, and never filled. None when it names
    /// none
    /// (an-agents-standing-prompt-holds-the-goals-intent-standing-instructions-and-settings-in-that-order).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub standing: Option<String>,
    /// What its agent starts with, in the order of its standing prompt; none
    /// where the stage lists no context, which gives it as little as an
    /// empty list does
    /// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<Vec<ContextEntry>>,
}

/// Who ends a stage (a-stages-end-takes-the-policy-auto-or-manual).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Policy {
    /// The stage ends once its deliverable exists and its agent is quiet.
    #[default]
    Auto,
    /// The stage also waits for a person's word.
    Manual,
}

impl Policy {
    fn is_auto(&self) -> bool {
        *self == Policy::Auto
    }
}

impl Stage {
    /// Whether the stage is a talk: a manual stage with no deliverable, which
    /// ends on its caller's finish alone
    /// (a-conversation-ends-only-on-its-callers-finish).
    pub fn talk(&self) -> bool {
        self.policy == Policy::Manual && self.deliverables.is_empty()
    }

    /// Whether the stage delivers claims, whose word at its end is the
    /// person's round on them
    /// (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
    pub fn proposes(&self) -> bool {
        self.deliverables.contains(&Deliverable::Claims)
    }

    /// Whether the place waits, once the stage delivered, on its caller's
    /// word before it goes on: a manual stage whose deliverable a person
    /// reads. Claims have their round for that word.
    pub fn waits_for_word(&self) -> bool {
        self.policy == Policy::Manual && !self.talk() && !self.proposes()
    }
}

/// What must exist for a stage to end, in one of the seven forms below, or
/// a form flume cannot read, which refuses the kind
/// (flume-refuses-a-launch-that-asks-for-more-than-it-runs).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Deliverable {
    Commits,
    ChangeWritten,
    TasksTicked,
    ChangeArchived,
    /// A file at the path under `{{state}}`, the place's own folder beside
    /// its held state, where no gate reads it; a place held from before
    /// that rule may name one relative to the place, read inside it
    /// (a-report-kept-beside-the-held-state-goes-with-the-place,
    /// a-steps-report-is-written-where-no-gate-reads).
    Report {
        path: String,
    },
    /// A file inside the place at the path, in a commit.
    CommittedReport {
        path: String,
    },
    /// Claims proposed under the place's origin.
    Claims,
    Unreadable {
        spelled: String,
    },
}

/// What an agent starts with beyond its prompt and the environment its
/// account gives
/// (an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    pub program: Option<String>,
    /// The agent's model, its program's own name or a table of programs
    /// as its layer wrote it, the agent's entry its program's, which its
    /// profile takes or refuses
    /// (a-model-and-an-effort-are-the-programs-own-words-passed-as-written).
    pub model: Option<PerProgram>,
    /// How hard the agent's model works on each turn, its program's own
    /// word or a table of programs as its layer wrote it, the agent's
    /// entry its program's, which its profile takes or refuses
    /// (a-model-and-an-effort-are-the-programs-own-words-passed-as-written).
    /// None when the layer gives none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effort: Option<PerProgram>,
    pub instructions: Option<String>,
    /// The pane the agent opens beside, named by the launch's settings.
    pub beside: Option<String>,
    /// How far the agent may act without asking a person, as its layer
    /// gave it (an-agents-mode-is-one-of-flumes-four-or-its-programs-own-mapped-exactly).
    /// None when the layer gives none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<ModeSetting>,
    /// The terminal session the agent opens in, named by the launch's
    /// settings alone
    /// (an-agent-runs-in-its-streams-session-unless-its-settings-name-another-place).
    /// None when they name none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    /// Each program's own settings as the layer gave them, by the
    /// program's name. The agent takes only its own program's
    /// (a-programs-own-settings-are-given-under-its-name-and-taken-whole-for-each-key).
    /// None when the layer gives none.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub programs: BTreeMap<String, ProgramSettings>,
    /// How long the agent is kept open for an answer once it stops short,
    /// as its layer wrote it: `<n>`, `<n>s`, `<n>m` or `<n>h`. It is
    /// flume's own time, passed to no program
    /// (an-agent-that-needs-an-answer-is-kept-open-for-a-time). None when
    /// the layer gives none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keep_open: Option<String>,
    /// How long a conversation of a stage whose kind hibernates it may be
    /// quiet before it is hibernated, as its layer wrote it, in the forms
    /// `keep_open` takes. It is flume's own time, passed to no program, and
    /// only the launch's settings and the host's give it. None when the
    /// layer gives none
    /// (a-stage-that-hibernates-ends-its-agent-and-keeps-its-session-for-a-resume).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hibernate_after: Option<String>,
    /// The names of the variables of the agent's environment that flume
    /// sets, each, to the id of its place's drive, so a tool the agent
    /// runs reads that drive's records, in the order its layer wrote
    /// them. Only the host's agents tables give them, and an empty list
    /// gives none over a farther layer's
    /// (an-agents-settings-give-it-its-places-drive). None when the layer
    /// gives none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drive_variables: Option<Vec<String>>,
    /// What the agent's session remembers of earlier ones, taken whole from
    /// the first layer that gives it
    /// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
    /// None when the layer gives none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memories: Option<crate::Memories>,
    /// The skills that the agent's session holds, each by its name, one of
    /// a plugin's as `<plugin>:<name>`. A kind and a repository give it, and
    /// flume adds their names together, as it does those of the three below
    /// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
    /// None when the layer gives none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skills: Option<Vec<String>>,
    /// The tools that it holds beside the six of every stage, each by
    /// flume's own word ([`crate::Tool`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<String>>,
    /// The sub-agents that it may start, each by its name, one of a plugin's
    /// as `<plugin>:<name>`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subagents: Option<Vec<String>>,
    /// The plugins that it is given beside those of the tools that its
    /// repository uses, each by its name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugins: Option<Vec<String>>,
}

/// One program's own settings as one table of a layer gives them, each
/// key in the program's own words and never flume's: a settings file the
/// table names, and keys it gives inline, which come before the file's
/// (a-programs-own-settings-are-given-under-its-name-and-taken-whole-for-each-key).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgramSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<NamedFile>,
    /// The keys given inline, each a top-level key of the program's
    /// settings with its value as written.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub settings: BTreeMap<String, serde_json::Value>,
}

impl ProgramSettings {
    /// Whether the table gives the program nothing, no file and no key.
    pub fn is_empty(&self) -> bool {
        self.file.is_none() && self.settings.is_empty()
    }
}

/// A settings file a layer names for a program, as read where its layer
/// lives: its path as the layer wrote it and as it was read, its
/// top-level keys as read, and the keys the program's profile reserves,
/// left out of them unread, each by its path alone.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamedFile {
    /// The path as its layer wrote it, `~/` or relative among them.
    pub written: String,
    /// The path it was read at.
    pub read: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub keys: BTreeMap<String, serde_json::Value>,
    /// Each reserved key left out of `keys`, a nested one by its path,
    /// `permissions.defaultMode`, and never its value.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub left_out: Vec<String>,
}

/// flume's four modes, which mean the same on every program
/// (an-agents-mode-is-one-of-flumes-four-or-its-programs-own-mapped-exactly).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Plan,
    Ask,
    Edits,
    Full,
}

impl Mode {
    /// The four, in order.
    pub const ALL: [Mode; 4] = [Mode::Plan, Mode::Ask, Mode::Edits, Mode::Full];

    /// The mode as a layer writes it.
    pub fn word(self) -> &'static str {
        match self {
            Mode::Plan => "plan",
            Mode::Ask => "ask",
            Mode::Edits => "edits",
            Mode::Full => "full",
        }
    }

    /// The mode `word` spells, none where it spells none of the four.
    pub fn from_word(word: &str) -> Option<Mode> {
        Mode::ALL.into_iter().find(|mode| mode.word() == word)
    }
}

impl std::fmt::Display for Mode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.word())
    }
}

/// A mode as a layer gives it: one of flume's four, or a table of
/// programs, each entry as written, the agent's taken by its program's
/// name. It is written as the word or as an object, and read
/// through [`ModeSetting::from_word`] and [`ModeSetting::from_programs`],
/// so held state, the launch's JSON form and every reader spell it alike.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "WrittenMode", into = "WrittenMode")]
pub enum ModeSetting {
    Flume(Mode),
    Programs(BTreeMap<String, String>),
}

/// A mode as JSON spells it, before it is read.
#[derive(Clone, Serialize, Deserialize)]
#[serde(untagged)]
enum WrittenMode {
    Word(String),
    Programs(BTreeMap<String, String>),
}

impl TryFrom<WrittenMode> for ModeSetting {
    type Error = String;

    fn try_from(written: WrittenMode) -> Result<ModeSetting, String> {
        match written {
            WrittenMode::Word(word) => ModeSetting::from_word(&word),
            WrittenMode::Programs(programs) => ModeSetting::from_programs(programs),
        }
    }
}

impl From<ModeSetting> for WrittenMode {
    fn from(setting: ModeSetting) -> WrittenMode {
        match setting {
            ModeSetting::Flume(mode) => WrittenMode::Word(mode.word().to_string()),
            ModeSetting::Programs(programs) => WrittenMode::Programs(programs),
        }
    }
}

impl ModeSetting {
    /// One of flume's four, given bare. Any other word is refused, naming
    /// it, since a program's own value goes under its program's name.
    pub fn from_word(word: &str) -> Result<ModeSetting, String> {
        Mode::from_word(word)
            .map(ModeSetting::Flume)
            .ok_or_else(|| {
                format!(
                    "the mode `{word}` is none of flume's four, plan, ask, edits and full: \
                 a program's own value goes under its program's name, as \
                 mode = {{ <program> = \"{word}\" }}"
                )
            })
    }

    /// A table of programs, each entry as written. A table that names no
    /// program is refused.
    pub fn from_programs(programs: BTreeMap<String, String>) -> Result<ModeSetting, String> {
        if programs.is_empty() {
            return Err("the mode's table of programs names no program".into());
        }
        Ok(ModeSetting::Programs(programs))
    }

    /// The mode as a layer would write it, `edits` or `{ agent =
    /// "careful", other = "edits" }`, its programs in order.
    pub fn written(&self) -> String {
        match self {
            ModeSetting::Flume(mode) => mode.word().to_string(),
            ModeSetting::Programs(programs) => {
                let entries: Vec<String> = programs
                    .iter()
                    .map(|(program, value)| format!("{program} = {value:?}"))
                    .collect();
                format!("{{ {} }}", entries.join(", "))
            }
        }
    }

    /// The entry of the agent whose program is named `program`: one of the
    /// four given whole, or the table's entry for it. None when the table
    /// names no entry for it, since the table is taken whole.
    pub fn entry(&self, program: &str) -> Option<ModeEntry> {
        match self {
            ModeSetting::Flume(mode) => Some(ModeEntry::Flume(*mode)),
            ModeSetting::Programs(programs) => programs.get(program).map(|value| {
                Mode::from_word(value)
                    .map_or_else(|| ModeEntry::Own(value.clone()), ModeEntry::Flume)
            }),
        }
    }
}

/// An agent's entry of a mode: one of flume's four, or a value of its
/// program's own, as written, which its profile maps or refuses.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModeEntry {
    Flume(Mode),
    Own(String),
}

impl std::fmt::Display for ModeEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModeEntry::Flume(mode) => f.write_str(mode.word()),
            ModeEntry::Own(value) => f.write_str(value),
        }
    }
}

/// A setting as a layer gives it: one value for every program, or a
/// table of programs, each entry as written, the agent's taken by its
/// program's name. It is written as the string or the object it was
/// written as, and read through [`PerProgram::from_programs`], so a table
/// naming no program is refused where it is read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "WrittenPerProgram", into = "WrittenPerProgram")]
pub enum PerProgram {
    One(String),
    Programs(BTreeMap<String, String>),
}

/// A per-program setting as JSON spells it, before it is read.
#[derive(Clone, Serialize, Deserialize)]
#[serde(untagged)]
enum WrittenPerProgram {
    One(String),
    Programs(BTreeMap<String, String>),
}

impl TryFrom<WrittenPerProgram> for PerProgram {
    type Error = String;

    fn try_from(written: WrittenPerProgram) -> Result<PerProgram, String> {
        match written {
            WrittenPerProgram::One(value) => Ok(PerProgram::One(value)),
            WrittenPerProgram::Programs(programs) => PerProgram::from_programs(programs),
        }
    }
}

impl From<PerProgram> for WrittenPerProgram {
    fn from(setting: PerProgram) -> WrittenPerProgram {
        match setting {
            PerProgram::One(value) => WrittenPerProgram::One(value),
            PerProgram::Programs(programs) => WrittenPerProgram::Programs(programs),
        }
    }
}

impl From<&str> for PerProgram {
    fn from(value: &str) -> PerProgram {
        PerProgram::One(value.to_string())
    }
}

impl From<String> for PerProgram {
    fn from(value: String) -> PerProgram {
        PerProgram::One(value)
    }
}

impl PerProgram {
    /// A table of programs, each entry as written; one that names no
    /// program refused.
    pub fn from_programs(programs: BTreeMap<String, String>) -> Result<PerProgram, String> {
        if programs.is_empty() {
            return Err("the table of programs names no program".into());
        }
        Ok(PerProgram::Programs(programs))
    }

    /// The entry of the agent whose program is named `program`: the value
    /// given whole, or the table's entry for it; none where the table
    /// names no entry for it, since the table is taken whole.
    pub fn entry(&self, program: &str) -> Option<&str> {
        match self {
            PerProgram::One(value) => Some(value),
            PerProgram::Programs(programs) => programs.get(program).map(String::as_str),
        }
    }

    /// The value given whole, as a profile's command passes it; none for
    /// a table of programs, whose entry the core hands it whole.
    pub fn one(&self) -> Option<&str> {
        match self {
            PerProgram::One(value) => Some(value),
            PerProgram::Programs(_) => None,
        }
    }

    /// Whether it is a table of programs, whose entry status names.
    pub fn is_table(&self) -> bool {
        matches!(self, PerProgram::Programs(_))
    }

    /// The setting as a layer would write it, `opus` or `{ agent =
    /// "opus", other = "gpt-5.5" }`, its programs in order, as
    /// [`ModeSetting::written`] writes a mode's.
    pub fn written(&self) -> String {
        match self {
            PerProgram::One(value) => value.clone(),
            PerProgram::Programs(programs) => {
                let entries: Vec<String> = programs
                    .iter()
                    .map(|(program, value)| format!("{program} = {value:?}"))
                    .collect();
                format!("{{ {} }}", entries.join(", "))
            }
        }
    }
}

/// What stands in a record or an answer for an environment variable's
/// value: a value may be a secret, a token or a password, so no status,
/// log line, refusal or record of a start holds one, only that the
/// variable is set.
pub const SET: &str = "<set>";

impl Settings {
    /// These settings with `over`'s fields set over them, field by field,
    /// each taken whole but the four lists of names, `skills`, `tools`,
    /// `subagents` and `plugins`, which are added together, these first: a model's, an effort's or a mode's table of
    /// programs is never merged with another's. Own settings are taken
    /// whole too, `over`'s when they give any. Folding them key by key, each
    /// table's file kept beneath its own keys, is the core's work
    /// (an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order).
    pub fn under(&self, over: &Settings) -> Settings {
        Settings {
            program: over.program.clone().or_else(|| self.program.clone()),
            model: over.model.clone().or_else(|| self.model.clone()),
            effort: over.effort.clone().or_else(|| self.effort.clone()),
            instructions: over
                .instructions
                .clone()
                .or_else(|| self.instructions.clone()),
            beside: over.beside.clone().or_else(|| self.beside.clone()),
            mode: over.mode.clone().or_else(|| self.mode.clone()),
            session: over.session.clone().or_else(|| self.session.clone()),
            programs: if over.programs.is_empty() {
                self.programs.clone()
            } else {
                over.programs.clone()
            },
            keep_open: over.keep_open.clone().or_else(|| self.keep_open.clone()),
            hibernate_after: over
                .hibernate_after
                .clone()
                .or_else(|| self.hibernate_after.clone()),
            drive_variables: over
                .drive_variables
                .clone()
                .or_else(|| self.drive_variables.clone()),
            memories: over.memories.or(self.memories),
            skills: joined(&self.skills, &over.skills),
            tools: joined(&self.tools, &over.tools),
            subagents: joined(&self.subagents, &over.subagents),
            plugins: joined(&self.plugins, &over.plugins),
        }
    }
}

/// Two lists of names added together, `first`'s first and each name once;
/// none where neither is given.
fn joined(first: &Option<Vec<String>>, then: &Option<Vec<String>>) -> Option<Vec<String>> {
    if first.is_none() && then.is_none() {
        return None;
    }
    let mut names: Vec<String> = Vec::new();
    for name in first.iter().chain(then).flatten() {
        if !names.contains(name) {
            names.push(name.clone());
        }
    }
    Some(names)
}

/// Settings given for a kind's agents: for every stage, and for each
/// stage named, which come before those for every stage.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KindSettings {
    pub every_stage: Settings,
    pub stages: BTreeMap<String, Settings>,
}

impl KindSettings {
    /// The settings for `stage`'s agent: the stage's own over those for
    /// every stage.
    pub fn for_stage(&self, stage: &str) -> Settings {
        match self.stages.get(stage) {
            Some(own) => self.every_stage.under(own),
            None => self.every_stage.clone(),
        }
    }

    /// Whether they give no setting, for every stage or for any.
    pub fn is_empty(&self) -> bool {
        self.every_stage == Settings::default() && self.stages.is_empty()
    }
}

/// Where a setting an agent started with came from: the first of the
/// eight layers that gave it, or for an environment variable its account
/// (an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Layer {
    /// The launch's settings.
    Launch,
    /// The host's configuration for the place's repository: for its
    /// kind, and for every kind.
    HostRepository,
    /// The host's configuration for the kind.
    HostKind,
    /// The host's configuration for the place's stream.
    HostStream,
    /// The host's configuration for every agent.
    Host,
    /// The repository's settings: for a kind it does not declare, and for
    /// every kind.
    Repository,
    /// The kind's declaration.
    Kind,
    /// flume's own default.
    Default,
    /// The account the agent runs under, which alone gives its
    /// environment (accounts-exist-only-in-the-hosts-pools-and-no-kind-names-one).
    Account,
}

impl Layer {
    /// The layer as status names it.
    pub fn name(self) -> &'static str {
        match self {
            Layer::Launch => "launch",
            Layer::HostRepository => "host-repository",
            Layer::HostKind => "host-kind",
            Layer::HostStream => "host-stream",
            Layer::Host => "host",
            Layer::Repository => "repository",
            Layer::Kind => "kind",
            Layer::Default => "default",
            Layer::Account => "account",
        }
    }
}

impl std::fmt::Display for Layer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// One setting's layer and its value as that layer wrote it, before an
/// account value's `~` and variables are read, an own setting's as JSON
/// (status-gives-each-fact-of-each-place-with-where-it-came-from).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Given {
    pub layer: Layer,
    pub value: String,
    /// For an own setting a layer's named file gave, the file as it was
    /// read. None for every other setting.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
}

/// A settings file a layer named for an agent's program, as its start
/// took it: its layer, its path as the layer wrote it and as it was read,
/// and each key its program's profile reserves, left out of it unread,
/// by its path alone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnFile {
    pub layer: Layer,
    pub written: String,
    pub read: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub left_out: Vec<String>,
}

/// `from` with the value of every environment variable, `env.<NAME>`,
/// given as [`SET`], so the layers stand and no value does.
pub fn unvalued_from(from: &BTreeMap<String, Given>) -> BTreeMap<String, Given> {
    from.iter()
        .map(|(key, given)| {
            let value = if key.starts_with("env.") {
                SET.to_string()
            } else {
                given.value.clone()
            };
            (
                key.clone(),
                Given {
                    layer: given.layer,
                    value,
                    file: given.file.clone(),
                },
            )
        })
        .collect()
}

/// The declaration a kind resolved to, or the host's source whose package
/// it is (a-kinds-name-resolves-to-exactly-one-kind-by-its-identity).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Declared {
    Launch,
    Repository,
    Flume,
    Host,
}

/// The sources a kind's identity names that no host declares: flume's own
/// kinds', the repository's and a launch's declaration's. Every other
/// source a launch names is one the host declares
/// (a-hosts-sources-declare-where-its-packages-lie-and-holding-one-runs-nothing).
pub const OWN_SOURCE: &str = "flume";
pub const REPO_SOURCE: &str = "repo";
pub const LAUNCH_SOURCE: &str = "launch";

/// A kind's identity, `<source>/<name>@<version>`
/// (a-kinds-identity-is-its-source-name-and-version): its parts and its
/// spelling as the kinds profile's reader gave them. The core carries them
/// as given and never parses or spells them
/// (flume-defines-no-field-of-the-kind-format). It is named apart from an
/// agent's [`Identity`](crate::Identity).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct KindIdentity {
    pub source: String,
    pub name: String,
    pub version: u32,
    pub spelled: String,
}

impl std::fmt::Display for KindIdentity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.spelled)
    }
}

/// A kind as a launch or a role names it, read by read-named: `review`,
/// `review@2`, `acme/review` or `acme/review@2`, its source and its
/// version each where given, and the text as written.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KindNamed {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<u32>,
    pub spelled: String,
}

/// A package: the one kind it declares, the identity it lies at, and its
/// content's hash, `sha256:` and its hex, as the kinds profile's reader
/// computed it (a-package-holds-one-kind-whole-and-refers-to-nothing-outside-itself,
/// a-packages-content-hash-is-one-function).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Packaged {
    pub identity: KindIdentity,
    pub kind: Kind,
    pub hash: String,
    /// The package's directory as read. None for one built into flume.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dir: Option<String>,
}

/// read-package: the package at an identity in a source's directory, or
/// why it could not be read, naming the package and each field that
/// fails it (a-package-holds-one-kind-whole-and-refers-to-nothing-outside-itself,
/// a-kind-names-nothing-a-host-owns).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PackageRead {
    Read { package: Box<Packaged> },
    CouldNotRead { reason: String },
}

/// read-source: the identity of every package a source's directory holds,
/// or why the directory could not be read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceRead {
    Read { kinds: Vec<KindIdentity> },
    CouldNotRead { reason: String },
}

/// What a lock records of one identity: its content's hash
/// (a-lock-of-kinds-records-each-identity-once-with-its-hash).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LockEntry {
    pub kind: KindIdentity,
    pub hash: String,
}

/// A lock read: none when no lock lies there, which records nothing;
/// every entry it records; or why it could not be read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LockRead {
    None,
    Read { entries: Vec<LockEntry> },
    CouldNotRead { reason: String },
}

/// Where a place's kind came from, as its launch read it: its identity
/// and source, and each of the rest only where it applies. A host's
/// source gives its file and the package's directory. The repository's
/// declaration gives its file and the base's revision. A launch's gives
/// its file. Any package gives its hash, with the lock that recorded it:
/// the repository's when it does, else the host's, none when neither
/// does. Status names each of them
/// (a-kinds-name-resolves-to-exactly-one-kind-by-its-identity).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KindFrom {
    pub identity: KindIdentity,
    pub source: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_file: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind_dir: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declaration_file: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<crate::Revision>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hash: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lock_file: Option<String>,
}

/// read-kinds: every kind a declaration holds, or why it could not be
/// read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(
    clippy::large_enum_variant,
    reason = "one answer read at a launch and taken apart at once, never held in bulk, so boxing its settings would buy nothing"
)]
pub enum KindsRead {
    Read {
        kinds: Vec<Kind>,
        /// The settings the declaration gives kinds it does not declare,
        /// by the kind's name.
        #[serde(default)]
        settings: BTreeMap<String, KindSettings>,
        /// The settings the repository gives every kind run in it, its
        /// own among them, by its `[agents]`. None when it gives none.
        /// Boxed, so a read stays small beside a refusal.
        #[serde(default)]
        agents: Box<Settings>,
    },
    CouldNotRead {
        reason: String,
    },
}

/// A repository's binding: the profile it names for each of the place,
/// change and merge-queue seams and the claim store, or none
/// (each-seam-is-bound-by-naming-one-profile-and-none-is-guessed).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Binding {
    pub place: Option<String>,
    pub change: Option<String>,
    pub merge_queue: Option<String>,
    /// The claims profile its stages that propose propose through, none
    /// where it names none
    /// (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claims: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BindingRead {
    Read { binding: Binding },
    CouldNotRead { reason: String },
}

/// One entry of a stage's `context`
/// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ContextEntry {
    /// One text by its name.
    Name(String),
    /// What a source is asked: `from` names the source, and the other words
    /// are the source's own, which flume hands it and never reads.
    Asks(BTreeMap<String, serde_json::Value>),
}

/// The word of an entry that names its source, the one word that flume
/// reads.
pub const CONTEXT_FROM: &str = "from";

impl ContextEntry {
    /// The name of its text, or of the source that it asks.
    pub fn of(&self) -> &str {
        match self {
            ContextEntry::Name(name) => name,
            ContextEntry::Asks(words) => words
                .get(CONTEXT_FROM)
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default(),
        }
    }
}

/// A name as it stands; an ask as its source's name and its other words.
impl std::fmt::Display for ContextEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.of())?;
        if let ContextEntry::Asks(words) = self {
            let others: BTreeMap<_, _> = words
                .iter()
                .filter(|(word, _)| *word != CONTEXT_FROM)
                .collect();
            if let (false, Ok(others)) = (others.is_empty(), serde_json::to_string(&others)) {
                write!(f, " {others}")?;
            }
        }
        Ok(())
    }
}

/// A source of context, `[context.<name>]` of a repository.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextSource {
    pub gives: ContextGives,
    /// The plugin that it comes with, which a stage that asks it starts
    /// with, and a stage that does not ask it starts without.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugin: Option<String>,
    /// The file that sets it: the repository's declaration by its path there,
    /// or the host's file by its whole path; none where it is not known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub set_in: Option<String>,
}

/// What gives the text of a source.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContextGives {
    /// A command by its words, which prints it.
    Command { run: Vec<String> },
    /// A file, with its text at the revision that the source was read at.
    File { path: String, text: String },
}

/// The sources that a repository names, by their names; or why they could
/// not be read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContextRead {
    Read {
        sources: BTreeMap<String, ContextSource>,
    },
    CouldNotRead {
        reason: String,
    },
}

/// Where a binding held by the repository was read: its default branch
/// as its remote `origin` was last fetched, or its own branch when it has
/// no `origin` or holds no copy of origin's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HeldFrom {
    /// `origin/<branch>` as the last fetch left it.
    Origin,
    /// The repository's own branch.
    Local,
}

/// read-binding-held: the repository's binding as it holds its default
/// branch, read with no fetch, so a read changes nothing
/// (status-reads-a-repositorys-binding-as-it-holds-its-default-branch-and-fetches-nothing).
/// It gives the branch and its revision, where it was read, the
/// declaration's path when that revision holds one, and the binding it
/// names; or why it could not be read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BindingHeld {
    Read {
        branch: String,
        revision: crate::Revision,
        from: HeldFrom,
        /// The declaration's path within the tree, none where the
        /// revision holds no declaration.
        declaration: Option<String>,
        binding: Binding,
    },
    CouldNotRead {
        reason: String,
    },
}

/// The kinds seam. The same revision always gives the same kinds, reading
/// changes nothing, and a launch's declaration is read the same way. The
/// same input gives the same name, source, package and lock, and reading
/// any changes nothing
/// (the-kinds-seam-gives-the-same-kinds-for-the-same-revision-and-changes-nothing).
/// Each operation on a name, a source, a package or a lock refuses by
/// default, so a profile that builds none answers that it reads none.
pub trait Kinds: Send + Sync {
    /// Every kind the repository declares at `revision`, and the settings
    /// it gives kinds it does not declare
    /// (a-repositorys-kinds-are-read-at-its-bases-revision-and-its-binding-at-its-default-branch).
    fn read_kinds(&self, repository: &str, revision: &crate::Revision) -> KindsRead;

    /// Every kind a declaration a launch carries holds.
    fn read_declaration(&self, declaration: &str) -> KindsRead;

    /// flume's own kinds, each a package with its identity and its
    /// content's hash: fix, chore and change, each version in a directory
    /// of its own.
    fn flumes_own(&self) -> Vec<Packaged>;

    /// The repository's binding, read at its default branch as the host's
    /// copy holds it, with no call to a remote
    /// (a-repositorys-kinds-are-read-at-its-bases-revision-and-its-binding-at-its-default-branch,
    /// a-host-fetches-only-for-an-act-even-under-load).
    fn read_binding(&self, repository: &str) -> BindingRead;

    /// The repository's binding read at `branch` as the host's copy holds
    /// it, `origin/<branch>` as the last fetch left it, else the
    /// repository's own branch, with no call to a remote: what an offer's
    /// decision reads where the copy names no default branch
    /// (flumes-reads-start-no-git-process). A profile that reads none
    /// refuses.
    fn read_binding_on(&self, _repository: &str, branch: &str) -> BindingRead {
        BindingRead::CouldNotRead {
            reason: format!("its kinds profile reads no binding at a branch, {branch} among them"),
        }
    }

    /// The repository's binding as it holds its default branch, fetching
    /// nothing
    /// (status-reads-a-repositorys-binding-as-it-holds-its-default-branch-and-fetches-nothing).
    /// A profile that reads none refuses.
    fn read_binding_held(&self, _repository: &str) -> BindingHeld {
        BindingHeld::CouldNotRead {
            reason: "its kinds profile reads no binding the repository holds".into(),
        }
    }

    /// The sources of context that the repository names, each file with its
    /// text, read where and as [`Kinds::read_binding`] reads its binding,
    /// with no call to a remote, so no work in a place changes what the
    /// next agent starts with. A profile that reads none refuses.
    fn read_context(&self, _repository: &str) -> ContextRead {
        ContextRead::CouldNotRead {
            reason: "its kinds profile reads no source of context".into(),
        }
    }

    /// A held statechart kind's text and the text of the templates flume
    /// binds read back into the engine's statechart and templates, each
    /// statechart kind of the templates' text a template by its name, the
    /// same texts always giving the same statechart and templates; refused
    /// naming why where either cannot be read. A profile that reads no
    /// statechart kind refuses every one, naming it
    /// (the-kinds-seam-gives-the-same-kinds-for-the-same-revision-and-changes-nothing).
    fn read_statechart(&self, kind: &KindStatechart, _template: &str) -> Result<Charts, String> {
        Err(format!(
            "its kinds profile reads no statechart kind, \"{}\" among them",
            kind.title
        ))
    }

    /// read-named: the parts of `text`, a kind as a launch or a role
    /// writes it, or why it names no kind
    /// (a-kinds-name-resolves-to-exactly-one-kind-by-its-identity).
    fn read_named(&self, text: &str) -> Result<KindNamed, String> {
        Err(format!(
            "its kinds profile reads no kind's name, `{text}` among them"
        ))
    }

    /// The identity of `<name>@<version>` of `source`, as the profile's
    /// reader spells it, for a kind no package gives one: the
    /// repository's or a launch's. Or why it names none
    /// (a-kinds-identity-is-its-source-name-and-version).
    fn identity_of(&self, source: &str, name: &str, version: u32) -> Result<KindIdentity, String> {
        Err(format!(
            "its kinds profile spells no identity, {name}@{version} of {source} among them"
        ))
    }

    /// Where a repository's declaration lies within its tree, as the
    /// profile reads it at a revision. None when it reads none.
    fn declaration_path(&self) -> Option<String> {
        None
    }

    /// Where a repository's lock lies within its tree and a working copy.
    /// None when the profile reads no lock.
    fn lock_path(&self) -> Option<String> {
        None
    }

    /// read-source: the identity of every package `kinds_dir`, the
    /// directory of the host's source `source`, holds, or why it could not
    /// be read.
    fn read_source(&self, _source: &str, _kinds_dir: &str) -> SourceRead {
        SourceRead::CouldNotRead {
            reason: "its kinds profile reads no source".into(),
        }
    }

    /// read-package: the package `<name>@<version>` in `kinds_dir`, the
    /// directory of the host's source `source`, or why it could not be
    /// read.
    fn read_package(
        &self,
        _source: &str,
        _kinds_dir: &str,
        name: &str,
        version: u32,
    ) -> PackageRead {
        PackageRead::CouldNotRead {
            reason: format!("its kinds profile reads no package, {name}@{version} among them"),
        }
    }

    /// The repository's lock at `revision`, read as git gives it. None
    /// when the revision holds none (nothing-from-outside-runs-unlocked).
    fn read_lock_at(&self, _repository: &str, _revision: &crate::Revision) -> LockRead {
        LockRead::CouldNotRead {
            reason: "its kinds profile reads no lock".into(),
        }
    }

    /// A lock on disk at `path`, the host's or a working copy's. None when
    /// no file lies there.
    fn read_lock_file(&self, _path: &str) -> LockRead {
        LockRead::CouldNotRead {
            reason: "its kinds profile reads no lock".into(),
        }
    }

    /// A lock written whole at `path`, recording `entries` and nothing
    /// else; or why it could not be, the file left as it was.
    fn write_lock(&self, _path: &str, _entries: &[LockEntry]) -> Result<(), String> {
        Err("its kinds profile writes no lock".into())
    }
}
