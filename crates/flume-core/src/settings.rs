//! An agent's settings, resolved at its start from eight layers in order
//! and from nothing else
//! (an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order):
//! the launch's, the host's for the repository, for its kind and then for
//! every kind, the host's for the kind, the host's for the place's
//! stream, the host's for every agent, the repository's, for a kind it
//! does not declare and then for every kind, the kind's declaration, and
//! flume's default. Within a layer a stage's own come before those for
//! every stage, and those before a repository's for every kind, and every
//! setting is taken whole. A program's own settings are taken key by key,
//! each top-level key whole from the first table that gives it, a table's
//! `settings` before its file, and only the agent's program's
//! (a-programs-own-settings-are-given-under-its-name-and-taken-whole-for-each-key).
//! The host's layers are read as they stand at the start, their own
//! settings checked then, every other layer as the launch read it. An
//! agent's environment is its account's alone, each value's `~` and
//! variables read against the host user's login environment. How long it
//! is kept open for an answer, `keep_open`, is taken whole as the model
//! is, flume's own hour, written `1h`, in the default layer, and how long
//! a conversation whose kind hibernates it may idle before it is
//! hibernated, `hibernate_after`, likewise, its own hour beside it. The
//! names of what a session holds, `skills`, `tools`, `subagents` and
//! `plugins`, are the kind's and the repository's added together, each name
//! with its layer
//! (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
//! The names of the variables set to the place's drive, `drive_variables`,
//! are taken whole from the host's layers alone, and none by default
//! (an-agents-settings-give-it-its-places-drive). Its
//! mode, where a layer gives one, is mapped by its agent profile to its
//! program's setting, or the stage refused naming the mode, the program,
//! the stage and the layer
//! (an-agents-mode-is-one-of-flumes-four-or-its-programs-own-mapped-exactly);
//! its model, where a layer gives one, its program's own name or a table
//! of programs taken whole, the agent's entry its program's, is asked of
//! its profile, or the stage refused naming the model as written, the
//! program, the stage and the layer, a table naming no entry for its
//! program refused so, and nothing is asked where no layer gives one; its
//! effort likewise, taken whole as the model is
//! (a-model-and-an-effort-are-the-programs-own-words-passed-as-written);
//! and its own settings are taken by its profile, or the stage refused
//! naming each key with its layer and its file. flume's default names the
//! program only for an agent with no pool: where no layer above it names
//! one and an account is chosen, the account's program stands in its
//! place, at the layer `account`, and its own settings are read for that
//! program.

use crate::own::{fold, Table};
use crate::{Engine, HIBERNATE_AFTER, KEEP_OPEN};
use flume_seams::{
    Account, Agent, Contents, Deliverable, Given, Held, HostSettings, Kind, KindSettings, Layer,
    Memories, Mode, ModeEntry, Named, OwnFile, Part, PerProgram, PlaceRecord, ProgramSettings,
    Servers, Settings, Stage, Terminal, Tool,
};
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::Arc;

/// One of the eight layers of a stage's settings: its tables, most
/// specific first, a stage's own, then the table for every stage, then,
/// in a repository's two layers, the table for every kind.
type Tables = (Layer, Vec<Settings>);

/// A stage's settings with each value as its layer wrote it, and the
/// layer of each, by `program`, `model`, `effort`, `mode`,
/// `instructions`, `keep_open`, `hibernate_after`, `drive_variables`, its
/// names as JSON text (an-agents-settings-give-it-its-places-drive), or
/// `programs.<program>.settings.<key>`, an own setting's with its file;
/// the agent's program's own settings; and the layers they were folded
/// from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Resolved {
    pub settings: Settings,
    pub from: BTreeMap<String, Given>,
    /// The agent's program's own settings, none where no layer gives its
    /// program an entry.
    pub own: Option<Own>,
    /// What its session holds, as the kind and the repository name it.
    pub contents: Contents,
    layers: Vec<Tables>,
}

/// A program's own settings as the layers resolved them: each key whole,
/// its value as written, with its layer and its file where it came from
/// one, and each file a layer named for the program, most specific first
/// (a-programs-own-settings-are-given-under-its-name-and-taken-whole-for-each-key).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Own {
    pub keys: BTreeMap<String, Value>,
    pub from: BTreeMap<String, Given>,
    pub files: Vec<OwnFile>,
}

impl Resolved {
    /// Where the setting `key` came from, as a refusal names it.
    fn layer_of(&self, key: &str) -> Layer {
        self.from
            .get(key)
            .map_or(Layer::Default, |given| given.layer)
    }

    /// The names of the kind's and of the repository's tables added
    /// together, the kind's first, to the tools that every stage has. No
    /// other layer gives one. None is given where `servers` says that the
    /// session starts with its person's own setup.
    fn named(&self, servers: Servers) -> Contents {
        let mut contents = Contents {
            servers,
            ..Contents::default()
        };
        if servers == Servers::Account {
            return contents;
        }
        let every = Tool::EVERY_STAGE.map(|tool| tool.word().to_string());
        Named::join(&mut contents.tools, &every, Layer::Default);
        for (layer, tables) in self.layers.iter().rev() {
            if !matches!(layer, Layer::Kind | Layer::Repository) {
                continue;
            }
            for table in tables.iter().rev() {
                for (held, names) in [
                    (&mut contents.skills, &table.skills),
                    (&mut contents.tools, &table.tools),
                    (&mut contents.subagents, &table.subagents),
                    (&mut contents.plugins, &table.plugins),
                ] {
                    Named::join(held, names.as_deref().unwrap_or_default(), *layer);
                }
            }
        }
        contents
    }

    /// Whether a layer above flume's default names the agent's program, so
    /// no account's program stands in for it.
    pub(crate) fn names_program(&self) -> bool {
        self.from
            .get("program")
            .is_some_and(|given| !matches!(given.layer, Layer::Default | Layer::Account))
    }

    /// `program`'s own settings as the layers give them, by its name, key
    /// by key from the most general table to the most specific; none
    /// where no table gives it an entry.
    pub(crate) fn own_for(&self, program: &str) -> Option<Own> {
        let program = program_name(program);
        let mut own: Option<Own> = None;
        for (layer, tables) in self.layers.iter().rev() {
            for table in tables.iter().rev() {
                let Some(entry) = table.programs.get(program) else {
                    continue;
                };
                let own = own.get_or_insert_with(Own::default);
                if let Some(file) = &entry.file {
                    own.files.insert(
                        0,
                        OwnFile {
                            layer: *layer,
                            written: file.written.clone(),
                            read: file.read.clone(),
                            left_out: file.left_out.clone(),
                        },
                    );
                }
                for (key, folded) in fold(entry) {
                    own.keys.insert(key.to_string(), folded.value.clone());
                    own.from.insert(
                        format!("programs.{program}.settings.{key}"),
                        Given {
                            layer: *layer,
                            value: folded.value.to_string(),
                            file: folded.file.map(|file| file.read.clone()),
                        },
                    );
                }
            }
        }
        own
    }
}

/// A stage's agent at its start: its settings as written with their
/// layers, the agent profile that runs its program, the value that
/// profile passes for its mode, and its entries of its model and its
/// effort, which that profile took, each none where no layer gives one.
pub(crate) struct Resolution {
    pub resolved: Resolved,
    pub agent: Arc<dyn Agent>,
    pub mode: Option<String>,
    pub model: Option<String>,
    pub effort: Option<String>,
}

impl Resolution {
    /// The settings the agent's command is given: those resolved, with
    /// the model and the effort each the agent's entry, given whole, so a
    /// profile reads one name and one word and never a table.
    pub(crate) fn command_settings(&self) -> Settings {
        Settings {
            model: self.model.clone().map(PerProgram::One),
            effort: self.effort.clone().map(PerProgram::One),
            ..self.resolved.settings.clone()
        }
    }

    /// The agent's program's own settings as the layers resolved them,
    /// which its profile takes; none where they give none.
    pub(crate) fn own_keys(&self) -> BTreeMap<String, Value> {
        self.resolved
            .own
            .as_ref()
            .map(|own| own.keys.clone())
            .unwrap_or_default()
    }
}

/// Why `agent` refuses `stage`'s own settings for `program` as `own`
/// resolved them, each key named with its layer and its file where it
/// came from one, in the profile's words; none where it takes them or
/// they are empty.
pub(crate) fn own_refused(
    agent: &dyn Agent,
    stage: &str,
    program: &str,
    own: &Own,
) -> Option<String> {
    if own.keys.is_empty() {
        return None;
    }
    let words = agent.own(&own.keys).err()?;
    let keys = own
        .keys
        .keys()
        .map(|key| {
            let given = own.from.get(&format!("programs.{program}.settings.{key}"));
            let layer = given.map_or(Layer::Default, |given| given.layer);
            let file = given
                .and_then(|given| given.file.as_ref())
                .map_or(String::new(), |file| format!(" by the file {file}"));
            format!("`{key}` from the layer `{layer}`{file}")
        })
        .collect::<Vec<_>>()
        .join(", ");
    Some(format!(
        "the stage `{stage}`'s own settings for `{program}`, {keys}, are refused: {words}"
    ))
}

/// What refuses instructions given for a program whose profile does not
/// build the instructions' part.
pub(crate) const NO_INSTRUCTIONS: &str = "its agent profile passes no instructions to its program";

/// Why `agent` refuses `stage`'s instructions as `resolved` gives them,
/// naming the program, the stage and the layer in the words that refuse
/// own settings, where its profile does not build the instructions' part
/// (flume-refuses-a-launch-that-asks-for-more-than-it-runs); none where it
/// builds it or no layer gives any.
fn instructions_refused(resolved: &Resolved, agent: &dyn Agent, stage: &str) -> Option<String> {
    resolved.settings.instructions.as_ref()?;
    if agent.parts().builds(Part::Instructions) {
        return None;
    }
    let layer = resolved.layer_of("instructions");
    let program = program_name(resolved.settings.program.as_deref().unwrap_or_default());
    Some(format!(
        "the stage `{stage}`'s instructions for `{program}`, from the layer `{layer}`, are refused: {NO_INSTRUCTIONS}"
    ))
}

/// The program's name, the last component of the program its settings
/// name, by which its agent profile is bound and its entry of a mode's
/// table of programs taken.
pub(crate) fn program_name(program: &str) -> &str {
    std::path::Path::new(program)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(program)
}

/// A deliverable as a refusal names it.
fn deliverable_words(deliverable: &Deliverable) -> String {
    match deliverable {
        Deliverable::Claims => "claims".into(),
        Deliverable::Commits => "commits".into(),
        Deliverable::ChangeWritten => "a change written".into(),
        Deliverable::TasksTicked => "a change's tasks ticked".into(),
        Deliverable::ChangeArchived => "a change archived".into(),
        Deliverable::Report { path } => format!("a report at {path}"),
        Deliverable::CommittedReport { path } => format!("a committed report at {path}"),
        Deliverable::Unreadable { spelled } => spelled.clone(),
    }
}

/// The value `agent` passes for `stage`'s mode as `resolved` gives it,
/// none where no layer gives one, so nothing is mapped; or why the stage
/// cannot run in it, naming the mode as written, the program, the stage
/// and the layer: a table of programs naming no entry for its program,
/// which no later layer's mode stands in for, `plan` on a stage that is
/// no conversation, or a mode its profile refuses
/// (an-agents-mode-is-one-of-flumes-four-or-its-programs-own-mapped-exactly).
fn mode_for(
    resolved: &Resolved,
    agent: &dyn Agent,
    stage: &Stage,
) -> Result<Option<String>, String> {
    let Some(mode) = &resolved.settings.mode else {
        return Ok(None);
    };
    let written = mode.written();
    let layer = resolved.layer_of("mode");
    let program = program_name(resolved.settings.program.as_deref().unwrap_or_default());
    let name = &stage.name;
    let entry = mode.entry(program).ok_or_else(|| {
        format!(
            "the stage `{name}`'s mode `{written}`, from the layer `{layer}`, names no entry for `{program}`"
        )
    })?;
    let plan = ModeEntry::Flume(Mode::Plan);
    let planning = entry == plan
        || matches!(&entry, ModeEntry::Own(value) if agent.mode(&plan).as_ref() == Ok(value));
    if planning && !stage.talk() {
        let delivers = stage
            .deliverables
            .iter()
            .map(deliverable_words)
            .collect::<Vec<_>>()
            .join(", ");
        return Err(format!(
            "the stage `{name}` delivers {delivers}, which an agent in plan mode cannot write, and its mode `{written}`, from the layer `{layer}`, is plan"
        ));
    }
    agent.mode(&entry).map(Some).map_err(|words| {
        format!(
            "the stage `{name}`'s mode `{written}`, from the layer `{layer}`, cannot run on `{program}`: {words}"
        )
    })
}

/// The agent's entry of `stage`'s `key`, its model or its effort, as
/// `resolved` gives it, which `ask` took of its profile, none where no
/// layer gives one, so nothing is asked; or why the stage cannot run on
/// it, naming the setting as written, the program, the stage and the
/// layer: a table of programs naming no entry for its program, which no
/// later layer's stands in for, or an entry its profile refuses, with the
/// profile's words
/// (a-model-and-an-effort-are-the-programs-own-words-passed-as-written).
fn entry_taken(
    resolved: &Resolved,
    key: &str,
    setting: Option<&PerProgram>,
    stage: &str,
    ask: impl FnOnce(&str) -> Result<(), String>,
) -> Result<Option<String>, String> {
    let Some(setting) = setting else {
        return Ok(None);
    };
    let written = setting.written();
    let layer = resolved.layer_of(key);
    let program = program_name(resolved.settings.program.as_deref().unwrap_or_default());
    let entry = setting.entry(program).ok_or_else(|| {
        format!(
            "the stage `{stage}`'s {key} `{written}`, from the layer `{layer}`, names no entry for `{program}`"
        )
    })?;
    ask(entry).map(|()| Some(entry.to_string())).map_err(|words| {
        format!(
            "the stage `{stage}`'s {key} `{written}`, from the layer `{layer}`, cannot run on `{program}`: {words}"
        )
    })
}

/// The agent's entry of `stage`'s model, which `agent` took; see
/// [`entry_taken`].
fn model_taken(
    resolved: &Resolved,
    agent: &dyn Agent,
    stage: &str,
) -> Result<Option<String>, String> {
    entry_taken(
        resolved,
        "model",
        resolved.settings.model.as_ref(),
        stage,
        |name| agent.model(name),
    )
}

/// The agent's entry of `stage`'s effort, which `agent` took; see
/// [`entry_taken`].
fn effort_taken(
    resolved: &Resolved,
    agent: &dyn Agent,
    stage: &str,
) -> Result<Option<String>, String> {
    entry_taken(
        resolved,
        "effort",
        resolved.settings.effort.as_ref(),
        stage,
        |word| agent.effort(word),
    )
}

/// Whether `terminal` starts the kind of `resolution`'s agent's program
/// under the login environment with `env` over it, asked only where its
/// profile names a kind; or why not, naming the stage and the program,
/// with the terminal's words
/// (flume-refuses-a-launch-that-asks-for-more-than-it-runs).
pub(crate) fn kind_started(
    terminal: &dyn Terminal,
    resolution: &Resolution,
    stage: &str,
    env: &BTreeMap<String, String>,
) -> Result<(), String> {
    let Some(kind) = resolution.agent.kind() else {
        return Ok(());
    };
    let program = program_name(
        resolution
            .resolved
            .settings
            .program
            .as_deref()
            .unwrap_or_default(),
    );
    terminal.starts(kind, env).map_err(|words| {
        format!("the stage `{stage}`'s program `{program}` cannot start in its terminal: {words}")
    })
}

/// Settings with `beside` and `session` taken away, for a layer that does
/// not say where in the terminal an agent runs.
fn placeless(mut settings: Settings) -> Settings {
    settings.beside = None;
    sessionless(settings)
}

/// Settings with `session` taken away, for every layer but the launch's:
/// a kind names nothing a host owns, and a host's agents table names no
/// session (a-kind-names-nothing-a-host-owns).
fn sessionless(mut settings: Settings) -> Settings {
    settings.session = None;
    settings
}

/// `env`, the chosen account's variables, or none under no pool, with
/// each of `resolved`'s drive variables set to the id of `place`'s
/// drive, so a tool its agent runs reads that drive's records; or why
/// the stage is refused: the account, `account`, gives a variable of
/// the same name, named with the account, the stage and the layer that
/// gave `drive_variables`, as a variable the login environment lacks
/// is (an-agents-settings-give-it-its-places-drive;
/// a-places-drive-is-the-one-its-launch-names).
pub(crate) fn with_drive(
    env: &mut BTreeMap<String, String>,
    resolved: &Resolved,
    account: Option<&str>,
    place: &PlaceRecord,
    stage: &str,
) -> Result<(), String> {
    let names = resolved
        .settings
        .drive_variables
        .as_deref()
        .unwrap_or_default();
    if let Some(name) = names.iter().find(|name| env.contains_key(*name)) {
        return Err(format!(
            "the stage {stage}'s account {}'s env.{name} gives a variable that drive_variables, from the layer {}, sets to the place's drive",
            account.unwrap_or_default(),
            resolved.layer_of("drive_variables"),
        ));
    }
    let drive = crate::drive::drive_of(place);
    for name in names {
        env.insert(name.clone(), drive.to_string());
    }
    Ok(())
}

/// The words for an account's `env.<name>` naming `$<variable>`, which
/// the host user's login environment lacks, naming no value.
fn lacks(name: &str, variable: &str) -> String {
    format!("env.{name} names ${variable}, which the host user's login environment lacks")
}

/// `value` with a leading `~` read as the home and each `$VAR` or
/// `${VAR}` as `login` gives it, or the first variable `login` lacks.
pub(crate) fn expand(
    value: &str,
    login: impl Fn(&str) -> Option<String>,
) -> Result<String, String> {
    let mut out = String::new();
    let mut rest = value;
    if rest == "~" || rest.starts_with("~/") {
        out.push_str(&login("HOME").ok_or("HOME")?);
        rest = &rest[1..];
    }
    let named = |c: char| c.is_ascii_alphanumeric() || c == '_';
    while let Some(at) = rest.find('$') {
        out.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        let (name, next) = match after.strip_prefix('{') {
            Some(braced) => match braced.find('}') {
                Some(close) => (&braced[..close], &braced[close + 1..]),
                None => ("", after),
            },
            None => {
                let end = after.find(|c: char| !named(c)).unwrap_or(after.len());
                (&after[..end], &after[end..])
            }
        };
        if name.is_empty()
            || name.starts_with(|c: char| c.is_ascii_digit())
            || !name.chars().all(named)
        {
            out.push('$');
            rest = after;
            continue;
        }
        out.push_str(&login(name).ok_or_else(|| name.to_string())?);
        rest = next;
    }
    out.push_str(rest);
    Ok(out)
}

impl Engine {
    /// What `stage`'s session in `place` starts with under `env`, as the
    /// profile of its agent finds it, or why the stage is refused, naming it.
    /// Where the `sources` cannot be read they are the start whose
    /// conversation this one goes on with, if any, and it keeps that start's
    /// plugins, so it never opens without a guard that its session had
    /// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
    pub(crate) fn held_of(
        &self,
        place: &PlaceRecord,
        resolution: &Resolution,
        terminal: &dyn Terminal,
        stage: &Stage,
        sources: Result<&crate::context::Named, Option<&Held>>,
        env: &BTreeMap<String, String>,
    ) -> Result<Held, String> {
        let refused = |words: String| format!("the stage `{}` cannot start: {words}", stage.name);
        let settings = &resolution.resolved.settings;
        let mut contents = Contents {
            program: settings.program.clone().unwrap_or_default(),
            mode: resolution.mode.clone(),
            ..resolution.resolved.contents.clone()
        };
        if contents.servers == Servers::Listed {
            // Each tool that the repository binds brings its own plugin,
            // before those that a list names.
            let bound = self.bound(place).map_err(refused)?;
            let tools: Vec<String> = [
                bound.merge_queue.as_ref().and_then(|queue| queue.plugin()),
                bound.claims.as_ref().and_then(|claims| claims.plugin()),
            ]
            .into_iter()
            .flatten()
            .map(str::to_string)
            .collect();
            let named = std::mem::take(&mut contents.plugins);
            Named::join(&mut contents.plugins, &tools, Layer::Repository);
            for plugin in named {
                Named::join(&mut contents.plugins, &[plugin.name], plugin.from);
            }
            // The plugin that comes with a source goes to a stage that asks
            // the source, and to no other, whoever named it.
            match sources {
                Ok(sources) => {
                    let (with, without) = crate::context::plugins(stage, sources);
                    for (plugin, layer) in with {
                        Named::join(&mut contents.plugins, &[plugin], layer);
                    }
                    contents
                        .plugins
                        .retain(|plugin| !without.contains(&plugin.name));
                }
                Err(Some(earlier)) if earlier.from == Servers::Listed => {
                    contents.plugins = earlier
                        .plugins
                        .iter()
                        .map(|plugin| plugin.named.clone())
                        .collect();
                }
                Err(_) => {}
            }
            contents.session_hook = match resolution.agent.kind() {
                Some(kind) => terminal.session_hook(kind, env).map_err(refused)?,
                None => None,
            };
        }
        let held = resolution
            .agent
            .holds(&place.place_ref(), env, &contents)
            .map_err(refused)?;
        Ok(Held {
            memories: Some(resolution.agent.memories()),
            ..held
        })
    }

    /// The eight layers of `stage`'s settings in `place`, most specific
    /// first, each its tables most specific first. The host's
    /// configuration is read here, at each start, and nowhere else, its
    /// own settings checked as they stand, or the refusal.
    fn layers(
        &self,
        place: &PlaceRecord,
        stage: &Stage,
        host: &HostSettings,
    ) -> Result<Vec<Tables>, String> {
        let name = &stage.name;
        let own_of =
            |settings: &KindSettings| settings.stages.get(name).cloned().unwrap_or_default();
        let checked = |settings: &Settings, table: Table| -> Result<Settings, String> {
            self.own_checked(settings, &table).map(placeless)
        };
        let for_kind = |settings: &KindSettings, layer: Layer| -> Result<Vec<Settings>, String> {
            Ok(vec![
                checked(&own_of(settings), Table::stage(layer, name))?,
                checked(&settings.every_stage, Table::every_stage(layer))?,
            ])
        };
        let mut host_repository = for_kind(&host.repository, Layer::HostRepository)?;
        host_repository.push(checked(
            &host.every_kind,
            Table::new(Layer::HostRepository, "for every kind"),
        )?);
        let stream = Table::new(
            Layer::HostStream,
            format!("for the stream `{}`", place.stream.name),
        );
        let repository = &place.repository_settings;
        let declared = &place.kind.agents;
        Ok(vec![
            (
                Layer::Launch,
                vec![
                    place.settings.get(name).cloned().unwrap_or_default(),
                    place.every_stage.clone(),
                ],
            ),
            (Layer::HostRepository, host_repository),
            (Layer::HostKind, for_kind(&host.kind, Layer::HostKind)?),
            (Layer::HostStream, vec![checked(&host.stream, stream)?]),
            (
                Layer::Host,
                vec![checked(
                    &host.every_agent,
                    Table::new(Layer::Host, "for every agent"),
                )?],
            ),
            (
                Layer::Repository,
                vec![
                    placeless(own_of(repository)),
                    placeless(repository.every_stage.clone()),
                    placeless(place.repository_agents.clone()),
                ],
            ),
            (
                Layer::Kind,
                vec![
                    sessionless(stage.agents.first().cloned().unwrap_or_default()),
                    sessionless(own_of(declared)),
                    sessionless(declared.every_stage.clone()),
                ],
            ),
            (
                Layer::Default,
                vec![self.defaults.settings.clone(), flumes_own()],
            ),
        ])
    }

    /// `stage`'s settings in `place` as each layer wrote them, folded
    /// from the most general layer to the most specific, keeping the
    /// layer of every setting and every variable, and its program's own
    /// settings key by key. `account` is the program the account chosen
    /// names, none where none is chosen: where no layer above flume's
    /// default names a program, it stands in the default's place, at the
    /// layer `account`, and the own settings are read for it; where one
    /// does, it is ignored.
    pub(crate) fn resolve(
        &self,
        place: &PlaceRecord,
        stage: &Stage,
        account: Option<&str>,
    ) -> Result<Resolved, String> {
        let host = self.host.settings(
            &place.repository_name(),
            &place.kind.name,
            &place.stream.name,
        );
        let mut resolved = Resolved {
            layers: self.layers(place, stage, &host)?,
            ..Resolved::default()
        };
        for (layer, tables) in resolved.layers.iter().rev() {
            let layer = *layer;
            let given = tables
                .iter()
                .rev()
                .fold(Settings::default(), |under, table| under.under(table));
            let whole = [
                ("program", &given.program),
                ("model", &given.model.as_ref().map(PerProgram::written)),
                ("effort", &given.effort.as_ref().map(PerProgram::written)),
                ("instructions", &given.instructions),
                ("keep_open", &given.keep_open),
                ("hibernate_after", &given.hibernate_after),
                (
                    "memories",
                    &given.memories.map(|memories| memories.word().to_string()),
                ),
            ];
            for (key, value) in whole {
                if let Some(value) = value {
                    resolved.from.insert(
                        key.into(),
                        Given {
                            layer,
                            value: value.clone(),
                            file: None,
                        },
                    );
                }
            }
            if let Some(names) = &given.drive_variables {
                resolved.from.insert(
                    "drive_variables".into(),
                    Given {
                        layer,
                        value: serde_json::to_string(names)
                            .expect("a list of names is written as JSON"),
                        file: None,
                    },
                );
            }
            if let Some(mode) = &given.mode {
                resolved.from.insert(
                    "mode".into(),
                    Given {
                        layer,
                        value: mode.written(),
                        file: None,
                    },
                );
            }
            resolved.settings = resolved.settings.under(&given);
        }
        if let Some(program) = account.filter(|_| !resolved.names_program()) {
            resolved.settings.program = Some(program.to_string());
            resolved.from.insert(
                "program".into(),
                Given {
                    layer: Layer::Account,
                    value: program.to_string(),
                    file: None,
                },
            );
        }
        let program = resolved.settings.program.clone().unwrap_or_default();
        resolved.own = resolved.own_for(&program);
        resolved.settings.programs = BTreeMap::new();
        if let Some(own) = &resolved.own {
            resolved.from.extend(own.from.clone());
            if !own.keys.is_empty() {
                resolved.settings.programs.insert(
                    program_name(&program).to_string(),
                    ProgramSettings {
                        file: None,
                        settings: own.keys.clone(),
                    },
                );
            }
        }
        resolved.contents = Contents {
            folders: host.plugins,
            ..resolved.named(host.servers)
        };
        Ok(resolved)
    }

    /// The agent profile `resolved`'s program names, or why there is
    /// none, naming the program, the stage and its layer.
    pub(crate) fn agent_for(
        &self,
        resolved: &Resolved,
        stage: &str,
    ) -> Result<Arc<dyn Agent>, String> {
        let layer = resolved.layer_of("program");
        let Some(program) = &resolved.settings.program else {
            return Err(format!("no agent program is named for the stage {stage}"));
        };
        self.agent(program).ok_or_else(|| match layer {
            Layer::Account => format!(
                "no agent profile runs the program {program} its account names for the stage {stage}"
            ),
            _ => format!(
                "no agent profile runs the program {program} the stage {stage} names, from the layer {layer}"
            ),
        })
    }

    /// `account`'s environment with each value's `~` and variables read
    /// against the host user's login environment, or the variable it
    /// lacks, naming it and the account
    /// (an-agent-gets-only-its-prompts-settings-identity-and-place-in-its-login-environment).
    pub(crate) fn account_env(
        &self,
        account: &Account,
        stage: &str,
    ) -> Result<BTreeMap<String, String>, String> {
        account
            .env
            .iter()
            .map(|(name, value)| {
                expand(value, |variable| self.host.login(variable))
                    .map(|read| (name.clone(), read))
                    .map_err(|variable| {
                        format!(
                            "the stage {stage}'s account {}'s {}",
                            account.name,
                            lacks(name, &variable)
                        )
                    })
            })
            .collect()
    }

    /// `account`'s configuration home and why it cannot be read: the
    /// value of the variable its program's profile names in its
    /// environment, its `~` and variables read against the host user's
    /// login environment as [`Engine::account_env`] reads it at a start;
    /// none where no profile runs its program, the profile names no
    /// variable or the environment gives none or an empty one; and none
    /// with words naming the variable and the one the login environment
    /// lacks, never the value, where it lacks one. The account's other
    /// variables are left unread
    /// (status-names-each-accounts-configuration-home).
    pub(crate) fn account_home(&self, account: &Account) -> (Option<String>, Option<String>) {
        let Some(variable) = self
            .agent(&account.program)
            .and_then(|agent| agent.home_variable())
        else {
            return (None, None);
        };
        let Some(value) = account.env.get(variable).filter(|value| !value.is_empty()) else {
            return (None, None);
        };
        match expand(value, |name| self.host.login(name)) {
            Ok(home) if home.is_empty() => (None, None),
            Ok(home) => (Some(home), None),
            Err(lacking) => (None, Some(lacks(variable, &lacking))),
        }
    }

    /// The stage's agent at a start: its settings resolved, the agent
    /// profile that runs its program, the value it passes for its mode,
    /// its model and its effort, which the profile takes, its
    /// instructions, which the profile passes, and its program's own
    /// settings, which the profile takes; or why the stage is refused.
    pub(crate) fn resolution(
        &self,
        place: &PlaceRecord,
        stage: &Stage,
        account: Option<&str>,
    ) -> Result<Resolution, String> {
        self.checked(self.resolve(place, stage, account)?, stage)
    }

    /// `stage`'s agent with `resolved` as its settings: the agent profile
    /// that runs its program, the value it passes for its mode, its model
    /// and its effort, its instructions and its own settings, which the
    /// profile takes; or why the stage is refused.
    pub(crate) fn checked(&self, resolved: Resolved, stage: &Stage) -> Result<Resolution, String> {
        let agent = self.agent_for(&resolved, &stage.name)?;
        let model = model_taken(&resolved, agent.as_ref(), &stage.name)?;
        let mode = mode_for(&resolved, agent.as_ref(), stage)?;
        let effort = effort_taken(&resolved, agent.as_ref(), &stage.name)?;
        if let Some(refused) = instructions_refused(&resolved, agent.as_ref(), &stage.name) {
            return Err(refused);
        }
        if let Some(own) = &resolved.own {
            let program = program_name(resolved.settings.program.as_deref().unwrap_or_default());
            if let Some(refused) = own_refused(agent.as_ref(), &stage.name, program, own) {
                return Err(refused);
            }
        }
        Ok(Resolution {
            resolved,
            agent,
            mode,
            model,
            effort,
        })
    }
}

/// Each program a stage whose layers name none may run on, in the order
/// given, with its resolution, or the words that refuse it.
pub(crate) type RunsOn = Vec<(String, Result<Resolution, String>)>;

impl Engine {
    /// For each distinct program of `programs`, in order, `stage`'s agent
    /// in `place` resolved with that program as its account's, or the
    /// words that refuse it: a program no profile binds, or whose profile
    /// maps not the stage's mode or takes not its model, its effort, its
    /// instructions or its own settings, refused as a start refuses it, so
    /// one reading serves the choice, the wait, the refusal and the start
    /// (flume-chooses-an-account-at-each-start-under-the-room-lock).
    pub(crate) fn runs_on<'a>(
        &self,
        place: &PlaceRecord,
        stage: &Stage,
        programs: impl IntoIterator<Item = &'a str>,
    ) -> RunsOn {
        let mut read: RunsOn = Vec::new();
        for program in programs {
            if read.iter().any(|(seen, _)| seen == program) {
                continue;
            }
            let resolution = self.resolution(place, stage, Some(program));
            read.push((program.to_string(), resolution));
        }
        read
    }
}

/// The programs of `runs` that cannot run the stage, each with the words
/// that refuse it, in order.
pub(crate) fn refused(runs: &RunsOn) -> Vec<(String, String)> {
    runs.iter()
        .filter_map(|(program, resolution)| {
            resolution
                .as_ref()
                .err()
                .map(|words| (program.clone(), words.clone()))
        })
        .collect()
}

/// Why the stage `stage`, whose layers name no program, cannot start on
/// the pool `pool`, none of whose accounts' programs can run it: the
/// words a launch and a start refuse it in, naming the stage, the pool
/// and each program with the words that refuse it
/// (flume-refuses-a-launch-that-asks-for-more-than-it-runs).
pub(crate) fn cannot_run(stage: &str, pool: &str, refused: &[(String, String)]) -> String {
    let why = if refused.is_empty() {
        "it holds no account".to_string()
    } else {
        refused
            .iter()
            .map(|(program, words)| format!("`{program}` cannot, as {words}"))
            .collect::<Vec<_>>()
            .join("; ")
    };
    format!(
        "the stage `{stage}` names no program, and no account of the pool `{pool}` can run it: {why}; so no room it gives could start it"
    )
}

/// flume's own table of the default layer: its one hour kept open for an
/// answer and its one hour a conversation may idle before it hibernates,
/// each written as a layer writes it, `1h`, and that its session remembers
/// nothing of earlier ones, so status gives them as it gives every setting.
fn flumes_own() -> Settings {
    Settings {
        keep_open: Some(format!("{}h", KEEP_OPEN / (60 * 60))),
        hibernate_after: Some(format!("{}h", HIBERNATE_AFTER / (60 * 60))),
        memories: Some(Memories::Off),
        ..Settings::default()
    }
}

/// Refuses settings for a stage the kind does not hold, naming the stage
/// and the layer that gave them; the host's are ignored, never refused.
pub(crate) fn no_stage_lacking(
    kind: &Kind,
    launched: &BTreeMap<String, Settings>,
    repository: &KindSettings,
) -> Result<(), String> {
    let named = [
        (Layer::Launch, launched.keys().collect::<Vec<_>>()),
        (Layer::Repository, repository.stages.keys().collect()),
        (Layer::Kind, kind.agents.stages.keys().collect()),
    ];
    for (layer, stages) in named {
        if let Some(stage) = stages
            .into_iter()
            .find(|stage| !kind.stages.iter().any(|held| &&held.name == stage))
        {
            return Err(format!(
                "settings from the layer {layer} name the stage {stage}, which the kind {}@{} does not hold",
                kind.name, kind.version
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Defaults;
    use flume_fakes::*;
    use flume_seams::Binding;
    use serde_json::json;

    /// An engine over fresh fakes whose default program is `agent`, its
    /// resolver binding a fake agent to `agent` and another to `other`.
    fn engine() -> (Engine, Arc<FakeAgent>, Arc<FakeAgent>) {
        let host = Arc::new(FakeHost::default());
        let terminal = Arc::new(FakeTerminal::new(host.clone()));
        let resolver = FakeResolver::new(Arc::new(FakeKinds::default()));
        let agent = Arc::new(FakeAgent::new(terminal.clone()));
        let other = Arc::new(FakeAgent::new(terminal.clone()));
        resolver.bind_agent("agent", agent.clone());
        resolver.bind_agent("other", other.clone());
        let engine = Engine::new(
            Arc::new(resolver),
            terminal,
            Arc::new(FakeStore::default()),
            Arc::new(FakeDriveStores::with_local(Arc::new(
                FakeDriveStore::default(),
            ))),
            Arc::new(FakeHistory::new(FakeGit::new())),
            host,
            Defaults {
                settings: Settings {
                    program: Some("agent".into()),
                    ..Settings::default()
                },
                send_backs: 2,
            },
        );
        (engine, agent, other)
    }

    /// The stage `review`, delivering commits, its declaration's agent
    /// `agents`.
    fn stage(agents: Settings) -> Stage {
        let mut stage: Stage = serde_json::from_value(json!({
            "name": "review",
            "prompt": "Review the work.",
            "policy": "auto",
            "deliverables": ["commits"],
            "agents": [],
            "waits": false,
        }))
        .expect("a stage");
        stage.agents = vec![agents];
        stage
    }

    /// Over the fakes, a stage that names no program read on a pool of
    /// `agent` and `other` accounts, `other`'s profile taking no model:
    /// each program resolved with its account's program at the layer
    /// `account`, a model given refusing `other` alone, a program no
    /// profile binds refused naming it, each read once in order; and a
    /// stage that names `agent` keeping it over any account's.
    #[test]
    fn a_pools_programs_are_each_resolved_or_refused() {
        let (engine, _, other) = engine();
        other.take_no_model();
        let place = crate::tests::record(Binding::default());
        let none = stage(Settings::default());
        let runs = engine.runs_on(&place, &none, ["agent", "other", "agent"]);
        let programs: Vec<&str> = runs.iter().map(|(program, _)| program.as_str()).collect();
        assert_eq!(programs, ["agent", "other"]);
        for (program, resolution) in &runs {
            let resolution = resolution
                .as_ref()
                .unwrap_or_else(|words| panic!("{program}: {words}"));
            assert_eq!(
                resolution.resolved.settings.program.as_deref(),
                Some(program.as_str())
            );
            assert_eq!(resolution.resolved.from["program"].layer, Layer::Account);
            assert!(!resolution.resolved.names_program());
        }
        assert!(refused(&runs).is_empty());

        let modelled = stage(Settings {
            model: Some("large".into()),
            ..Settings::default()
        });
        let runs = engine.runs_on(&place, &modelled, ["agent", "other", "nothing-here"]);
        assert!(runs[0].1.is_ok(), "agent takes the model");
        let refused = refused(&runs);
        assert_eq!(refused.len(), 2, "{refused:?}");
        assert_eq!(refused[0].0, "other");
        assert!(
            refused[0].1.contains("`large`") && refused[0].1.contains("`other`"),
            "{}",
            refused[0].1
        );
        assert_eq!(
            refused[1],
            (
                "nothing-here".to_string(),
                "no agent profile runs the program nothing-here its account names for the stage review".to_string()
            )
        );
        let words = cannot_run("review", "work", &refused);
        assert!(
            words.starts_with("the stage `review` names no program, and no account of the pool `work` can run it: `other` cannot, as"),
            "{words}"
        );

        let named = stage(Settings {
            program: Some("agent".into()),
            ..Settings::default()
        });
        let resolved = engine
            .resolve(&place, &named, Some("other"))
            .expect("resolved");
        assert_eq!(resolved.settings.program.as_deref(), Some("agent"));
        assert_eq!(resolved.from["program"].layer, Layer::Kind);
        assert!(resolved.names_program());
        let alone = engine.resolve(&place, &none, None).expect("resolved");
        assert_eq!(alone.from["program"].layer, Layer::Default);
        assert!(!alone.names_program());
    }

    fn login(name: &str) -> Option<String> {
        match name {
            "HOME" => Some("/home/user".into()),
            "ACCOUNT" => Some("work".into()),
            _ => None,
        }
    }

    #[test]
    fn the_home_and_the_variables_are_read() {
        assert_eq!(
            expand("~/.agent-work", login),
            Ok("/home/user/.agent-work".into())
        );
        assert_eq!(expand("~", login), Ok("/home/user".into()));
        assert_eq!(expand("a~b", login), Ok("a~b".into()));
        assert_eq!(expand("~other", login), Ok("~other".into()));
        assert_eq!(expand("$ACCOUNT-x", login), Ok("work-x".into()));
        assert_eq!(expand("${ACCOUNT}x", login), Ok("workx".into()));
        assert_eq!(expand("~/$ACCOUNT", login), Ok("/home/user/work".into()));
    }

    #[test]
    fn a_dollar_naming_nothing_is_kept() {
        assert_eq!(expand("cost $5", login), Ok("cost $5".into()));
        assert_eq!(expand("a$", login), Ok("a$".into()));
        assert_eq!(expand("${unclosed", login), Ok("${unclosed".into()));
    }

    #[test]
    fn a_variable_the_login_environment_lacks_is_named() {
        assert_eq!(expand("$NOT_SET", login), Err("NOT_SET".into()));
        assert_eq!(expand("${NOT_SET}/x", login), Err("NOT_SET".into()));
        assert_eq!(expand("~", |_| None), Err("HOME".into()));
    }
}
