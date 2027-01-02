//! What a stage's agent starts with: the list that its kind gives as
//! `context`, whose order is the order of the standing prompt
//! (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name,
//! an-agents-standing-prompt-holds-the-goals-intent-standing-instructions-and-settings-in-that-order).
//!
//! An entry is a name, which stands for one text, or an ask of a source. A
//! text that the launch gives stands over a source of its name. A source is
//! what the repository's default branch names, a command or a file, and
//! flume hands a command the entry and the names of the work's rules and
//! reads neither itself, so it knows nothing of what a source keeps
//! (code-outside-a-profile-names-no-tool).

use crate::machine::asks::runs::ContextReadAgain;
use crate::parted::{Parted, KIND};
use crate::settings::{with_drive, Resolved};
use crate::{lock, ContextSourceStatus, Engine, RoomWanted};
use flume_seams::{
    rfc3339_of, Answered, ContextEntry, ContextGives, ContextRead, ContextSource, Given, HeldState,
    Kind, Layer, Phase, PlaceId, PlaceRecord, PromptPart, Seconds, Settings, Stage, TextFrom,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

/// The name that places a stage's own standing instructions in its list.
const INSTRUCTIONS: &str = "instructions";

/// A text that a launch can give, which an entry names.
#[derive(Clone, Copy, PartialEq, Eq)]
enum LaunchText {
    Goals,
    Intent,
    Brief,
}

impl LaunchText {
    /// The text that `name` stands for, none where a launch gives none of
    /// that name.
    fn named(name: &str) -> Option<LaunchText> {
        match name {
            "goals" => Some(LaunchText::Goals),
            "intent" => Some(LaunchText::Intent),
            "brief" => Some(LaunchText::Brief),
            _ => None,
        }
    }

    /// The text as `place` keeps it, with the layer that gave it.
    fn of(self, place: &PlaceRecord) -> Option<(Layer, &str)> {
        let given = match self {
            LaunchText::Goals => place.goals.as_ref(),
            LaunchText::Intent => place.intent_brief.as_ref(),
            LaunchText::Brief => {
                return place.brief.as_deref().map(|text| (Layer::Launch, text));
            }
        };
        given.map(|given| {
            let layer = match given.from {
                TextFrom::Repository => Layer::Repository,
                TextFrom::Launch | TextFrom::Claims => Layer::Launch,
            };
            (layer, given.text.as_str())
        })
    }
}

/// The name of the goals, which a launch reads once from the file of the
/// repository's source of that name, where its caller gives none
/// (the-goals-and-briefs-are-the-callers-or-the-repositorys-and-never-a-kinds).
pub(crate) const GOALS: &str = "goals";

/// The sources that a repository and its host name, by their names, each
/// with the layer that names it.
pub(crate) type Named = BTreeMap<String, (Layer, ContextSource)>;

/// What a stage waits on where the sources themselves cannot be read.
pub(crate) const SOURCES: &str = "[context]";

/// The sources, or why they could not be read.
pub(crate) type Sources = Result<Named, String>;

/// A stage: its place and its index there.
pub(crate) type StageOf = (PlaceId, usize);

/// What a start wants before its claim: its stage's context, each command
/// run in the place under `env`.
#[derive(Debug)]
pub(crate) struct ContextWanted {
    pub place: PlaceRecord,
    pub stage: Stage,
    pub sources: Sources,
    /// The stage's drive variables, each set to the place's drive, and no
    /// variable of an account
    /// (an-agents-settings-give-it-its-places-drive).
    pub env: BTreeMap<String, String>,
}

impl ContextWanted {
    /// What a start of `stage` wants in `place`, whose settings are
    /// `resolved`, of `sources`.
    pub(crate) fn of(
        place: &PlaceRecord,
        stage: &Stage,
        resolved: &Resolved,
        sources: Sources,
    ) -> Result<ContextWanted, String> {
        let mut env = BTreeMap::new();
        with_drive(&mut env, resolved, None, place, &stage.name)?;
        Ok(ContextWanted {
            place: place.clone(),
            stage: stage.clone(),
            sources,
            env,
        })
    }
}

/// The context that a start is given.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct StartContext {
    /// The parts of its standing prompt, in the list's order.
    parts: Vec<ContextPart>,
    /// What status says of each entry, by its place in the list: the entry,
    /// its size and where it came from, or that nobody gave it, and nothing
    /// of its text (status-gives-each-fact-of-each-place-with-where-it-came-from).
    pub given: BTreeMap<String, Given>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum ContextPart {
    Text(Parted),
    /// The stage's standing instructions, then those of its settings.
    Instructions,
}

/// The source of the instructions that a stage's settings give.
const SETTINGS: &str = "settings";

/// What a setting of a start's that says what its context held begins with.
pub(crate) const SETTING: &str = "context.";

impl StartContext {
    /// The standing prompt of an agent of `stage` that starts with
    /// `settings`: each entry's text as it was given, in the list's order,
    /// with the stage's standing instructions and the settings' where the
    /// list places them, else last. It holds nothing of flume's own, so
    /// agents whose lists begin alike share their beginning
    /// (an-agents-standing-prompt-holds-the-goals-intent-standing-instructions-and-settings-in-that-order,
    /// a-sessions-context-comes-in-layers-from-the-drive-to-the-piece-of-work).
    pub(crate) fn standing(
        &self,
        kind: &Kind,
        stage: &Stage,
        settings: &Settings,
    ) -> Option<Parted> {
        let version = kind.version.to_string();
        let of_stage = stage.standing.as_deref();
        let of_stage = of_stage.map(|text| Parted::of(KIND, Some(&version), text));
        let of_settings = settings.instructions.as_deref();
        let of_settings = of_settings.map(|text| Parted::of(SETTINGS, None, text));
        let instructions = [of_stage, of_settings];
        let mut layers: Vec<Parted> = vec![];
        for part in &self.parts {
            match part {
                ContextPart::Text(text) => layers.push(text.clone()),
                ContextPart::Instructions => layers.extend(instructions.iter().flatten().cloned()),
            }
        }
        if !self.parts.contains(&ContextPart::Instructions) {
            layers.extend(instructions.into_iter().flatten());
        }
        Parted::joined(layers, crate::prompt::LAYERS_APART)
    }
}

/// The source that could not be asked, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ContextUnread {
    pub source: String,
    pub why: String,
    /// The file that sets it, none where flume knows of none.
    pub set_in: Option<String>,
}

impl ContextUnread {
    /// What the stage that asked it waits on, as the queue gives it.
    pub(crate) fn wanted(&self) -> RoomWanted {
        RoomWanted::Context {
            source: self.source.clone(),
            why: self.why.clone(),
            set_in: self.set_in.clone(),
        }
    }

    /// The words that the place's caller reads.
    pub(crate) fn words(&self) -> String {
        self.wanted().unread().unwrap_or_default()
    }
}

/// What `entry` stands for.
enum Stands<'a> {
    Instructions,
    Text {
        layer: Layer,
        text: &'a str,
    },
    Source(Layer, &'a ContextSource),
    /// Nobody gives it, for this.
    Nobody(String),
}

fn stands<'a>(entry: &ContextEntry, place: &'a PlaceRecord, sources: &'a Named) -> Stands<'a> {
    let name = entry.of();
    if let ContextEntry::Name(name) = entry {
        if name == INSTRUCTIONS {
            return Stands::Instructions;
        }
        if let Some((layer, text)) = LaunchText::named(name).and_then(|text| text.of(place)) {
            return Stands::Text { layer, text };
        }
    }
    match (sources.get(name), entry) {
        // The place's launch read this file, and no later stage reads it: a
        // place that keeps no goals of it has none
        // (the-goals-and-briefs-are-the-callers-or-the-repositorys-and-never-a-kinds).
        (
            Some((
                Layer::Repository,
                ContextSource {
                    gives: ContextGives::File { .. },
                    ..
                },
            )),
            ContextEntry::Name(name),
        ) if name == GOALS => Stands::Nobody("its launch read none".into()),
        (Some((layer, source)), _) => Stands::Source(*layer, source),
        (None, ContextEntry::Name(_)) => Stands::Nobody("nobody gives it".into()),
        (None, ContextEntry::Asks(_)) => Stands::Nobody(format!("nobody names the source {name}")),
    }
}

/// The version of the launch's text that `entry` names, which the words of an
/// intent alone have.
fn version_of<'a>(entry: &ContextEntry, place: &'a PlaceRecord) -> Option<&'a str> {
    let given = match LaunchText::named(entry.of())? {
        LaunchText::Goals => place.goals.as_ref(),
        LaunchText::Intent => place.intent_brief.as_ref(),
        LaunchText::Brief => None,
    };
    given.and_then(|given| given.version.as_deref())
}

/// The entries of `stage`, none where it lists no context.
fn entries(stage: &Stage) -> &[ContextEntry] {
    stage.context.as_deref().unwrap_or_default()
}

/// Whether a start of `stage` in `place` asks a command of `sources`, or
/// cannot tell since they could not be read.
pub(crate) fn asks_a_command(place: &PlaceRecord, stage: &Stage, sources: &Sources) -> bool {
    match sources {
        Err(_) => !entries(stage).is_empty(),
        Ok(sources) => entries(stage).iter().any(|entry| {
            matches!(
                stands(entry, place, sources),
                Stands::Source(
                    _,
                    ContextSource {
                        gives: ContextGives::Command { .. },
                        ..
                    }
                )
            )
        }),
    }
}

/// Whether an agent of `stage` in `place` starts with the words of the
/// place's intent.
pub(crate) fn holds_the_intent(place: &PlaceRecord, stage: &Stage) -> bool {
    place.intent_brief.is_some()
        && entries(stage).iter().any(|entry| {
            matches!(entry, ContextEntry::Name(name)
                if LaunchText::named(name) == Some(LaunchText::Intent))
        })
}

/// The plugins that come with the sources that `stage` asks, each with the
/// layer that names its source, and those that come only with sources that
/// it does not ask.
pub(crate) fn plugins(
    stage: &Stage,
    sources: &Named,
) -> (BTreeMap<String, Layer>, BTreeSet<String>) {
    let asked: BTreeSet<&str> = entries(stage).iter().map(ContextEntry::of).collect();
    let mut with = BTreeMap::new();
    let mut without = BTreeSet::new();
    for (name, (layer, source)) in sources {
        let Some(plugin) = &source.plugin else {
            continue;
        };
        if asked.contains(name.as_str()) {
            with.entry(plugin.clone()).or_insert(*layer);
        } else {
            without.insert(plugin.clone());
        }
    }
    without.retain(|plugin| !with.contains_key(plugin));
    (with, without)
}

/// Why the list of the stage `name`, whose prompt is `prompt`, starts no
/// agent, none where it can: an entry listed twice, a name that stands for
/// nothing, or a prompt that asks for the brief, which the list alone gives.
pub(crate) fn refused(
    name: &str,
    list: Option<&[ContextEntry]>,
    prompt: &str,
    sources: &Named,
) -> Option<String> {
    let list = list?;
    if crate::prompt::asks(prompt, PromptPart::Brief) {
        return Some(format!(
            "its stage {name} lists its context, and its prompt asks for {{{{brief}}}}: a stage with a `context` gets the brief by the entry \"brief\" of the list alone"
        ));
    }
    list.iter().enumerate().find_map(|(at, entry)| {
        if list[..at].contains(entry) {
            return Some(format!("its stage {name} lists {entry} twice in its context"));
        }
        let ContextEntry::Name(of) = entry else {
            return None;
        };
        let known =
            of == INSTRUCTIONS || LaunchText::named(of).is_some() || sources.contains_key(of);
        (!known).then(|| {
            format!(
                "its stage {name} lists \"{of}\" in its context, which stands for nothing: it is no text that a launch gives, and neither the repository's default branch nor its host names a [context.{of}]"
            )
        })
    })
}

/// Each entry of `list`, the context of the stage `name`, that a start in
/// `place` would go on without, with why.
fn left_out(
    place: &PlaceRecord,
    name: &str,
    list: &[ContextEntry],
    sources: &Named,
) -> Vec<String> {
    list.iter()
        .filter_map(|entry| match stands(entry, place, sources) {
            Stands::Nobody(why) => Some(format!("{name}: {entry}, since {why}")),
            _ => None,
        })
        .collect()
}

/// What status says of a text of `entry`.
fn sized(entry: &ContextEntry, from: &str, text: &str) -> String {
    format!(
        "{entry}{from}, {} characters, sha256:{}",
        text.chars().count(),
        crate::launch::sha256(text)
    )
}

/// The most rules that one launch names.
const MOST: usize = 100;

/// The most characters of a rule's name, and of its version.
const LONGEST: usize = 200;

/// How long after an ask that failed a stage's sources are not asked again.
const AGAIN: Seconds = 60;

/// Each stage that waits since a source of its context could not be read, and
/// each whose context is read now: flume host's one memory, which it gives
/// every engine it builds, since an engine lives one settle. No event holds
/// it, so after a restart the next settle asks the sources again.
#[derive(Debug, Default)]
pub struct ContextsUnread(Mutex<Remembered>);

#[derive(Debug, Default)]
struct Remembered {
    waits: BTreeMap<StageOf, ContextWait>,
    reads: BTreeMap<StageOf, Asking>,
    /// When flume host's clock last rang.
    rung: Option<Seconds>,
}

impl Remembered {
    /// When each source may be asked again that the clock did not ring for.
    fn to_come(&self) -> impl Iterator<Item = Seconds> + '_ {
        let times = self.waits.values().map(|wait| wait.at + AGAIN);
        times.filter(|at| self.rung.is_none_or(|rung| *at > rung))
    }
}

/// A stage's wait on a source of its context, since the ask that failed
/// `at`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ContextWait {
    pub unread: ContextUnread,
    pub at: Seconds,
    /// The place's repository, and the sources as the ask read them: where
    /// they are others now, the ask may go another way.
    pub repository: String,
    pub sources: Sources,
}

impl ContextWait {
    /// Whether its stage's sources may be asked again at `now`.
    pub(crate) fn due(&self, now: Seconds) -> bool {
        now >= self.at + AGAIN
    }
}

/// What the start of a stage asks another tool for now, since `at`.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Asking {
    /// The sources of its context, or the claim store, by their names.
    source: String,
    at: Seconds,
}

/// A read of what a stage's start is given that runs, over once this is dropped.
pub(crate) struct ReadingContext<'a> {
    memory: &'a ContextsUnread,
    of: StageOf,
}

impl Drop for ReadingContext<'_> {
    fn drop(&mut self) {
        lock(&self.memory.0).reads.remove(&self.of);
    }
}

impl ContextsUnread {
    /// Begins at `at` a read of what `source` gives the start of the stage
    /// `of`; none where one runs, so a command that hangs holds one worker of
    /// flume host.
    pub(crate) fn begin(
        &self,
        of: &StageOf,
        source: String,
        at: Seconds,
    ) -> Option<ReadingContext<'_>> {
        let reads = &mut lock(&self.0).reads;
        if reads.contains_key(of) {
            return None;
        }
        reads.insert(of.clone(), Asking { source, at });
        Some(ReadingContext {
            memory: self,
            of: of.clone(),
        })
    }

    /// Whether what the start of the stage `of` is given is read now.
    pub(crate) fn reads(&self, of: &StageOf) -> bool {
        lock(&self.0).reads.contains_key(of)
    }

    /// What holds the start of the stage `of` while another tool is asked for
    /// it, none where none is
    /// (each-wait-names-whom-or-what-it-waits-on).
    pub(crate) fn asking(&self, of: &StageOf) -> Option<(RoomWanted, Seconds)> {
        let Asking { source, at } = lock(&self.0).reads.get(of)?.clone();
        let why = format!(
            "it was asked at {} and has not answered yet",
            rfc3339_of(at)
        );
        let set_in = None;
        Some((
            RoomWanted::Context {
                source,
                why,
                set_in,
            },
            at,
        ))
    }

    /// The wait of the stage `of` on a source, none where each answered.
    pub(crate) fn wait_of(&self, of: &StageOf) -> Option<ContextWait> {
        lock(&self.0).waits.get(of).cloned()
    }

    /// Keeps `wait` of the stage `of`, or lets go of the one kept.
    pub(crate) fn keep(&self, of: &StageOf, wait: Option<ContextWait>) {
        let waits = &mut lock(&self.0).waits;
        match wait {
            Some(wait) => waits.insert(of.clone(), wait),
            None => waits.remove(of),
        };
    }

    /// Has the sources that the stages of `place` wait on be asked again at
    /// the next wake of the seats: something came that could mend them.
    /// Whether any stage of it waits so.
    pub(crate) fn ask_again(&self, place: &PlaceId) -> bool {
        self.now_due(|of, _| &of.0 == place)
    }

    /// Has each wait that `of` holds for be due, whenever its ask failed.
    fn now_due(&self, of: impl Fn(&StageOf, &ContextWait) -> bool) -> bool {
        let mut any = false;
        for (stage, wait) in &mut lock(&self.0).waits {
            if of(stage, wait) {
                wait.at = 0;
                any = true;
            }
        }
        any
    }

    /// Has each wait be due whose repository's sources, as `now_of` reads
    /// them once for each repository, are others than those that it was asked
    /// by.
    pub(crate) fn sources_moved(&self, now: Seconds, now_of: impl Fn(&str) -> Sources) {
        let repositories: BTreeSet<String> = {
            let memory = lock(&self.0);
            let waits = memory.waits.values().filter(|wait| !wait.due(now));
            waits.map(|wait| wait.repository.clone()).collect()
        };
        for repository in repositories {
            let sources = now_of(&repository);
            self.now_due(|_, wait| wait.repository == repository && wait.sources != sources);
        }
    }

    /// Lets go of the wait of each stage that is not among `waiting`. One
    /// whose start is made now comes to wait only after its read, so its
    /// wait stays.
    pub(crate) fn keep_only(&self, waiting: &BTreeSet<StageOf>) {
        let Remembered { waits, reads, .. } = &mut *lock(&self.0);
        waits.retain(|of, _| waiting.contains(of) || reads.contains_key(of));
    }

    /// How long after `now` the soonest source may be asked again; none for a
    /// moment that the clock rang for ([`ContextsUnread::rings`]), so a stage
    /// short of room makes no loop.
    pub(crate) fn next(&self, now: Seconds) -> Option<Seconds> {
        let memory = lock(&self.0);
        memory.to_come().min().map(|at| at.saturating_sub(now))
    }

    /// The clock rings at `now`: whether a source may be asked again since it
    /// last rang.
    pub(crate) fn rings(&self, now: Seconds) -> bool {
        let mut memory = lock(&self.0);
        let due = memory.to_come().any(|at| at <= now);
        memory.rung = Some(now);
        due
    }
}

/// Why `rules` are no rules of a launch, naming the one at fault and what is
/// wrong with it; none where each can stand. A rule starts with a letter or
/// a digit, so the command that prints it never reads one as an option.
pub(crate) fn refused_rules(rules: &[String]) -> Option<String> {
    if rules.len() > MOST {
        return Some(format!(
            "the launch names {} rules, from {:?} on past the {MOST} that one launch may name",
            rules.len(),
            rules[MOST]
        ));
    }
    let mut names = BTreeSet::new();
    rules.iter().find_map(|rule| {
        let wrong = match rule.split_once('@') {
            None => "names no version".to_string(),
            Some((name, version)) => match wrong_part("name", name)
                .or_else(|| wrong_part("version", version))
            {
                Some(wrong) => wrong,
                None if !names.insert(name) => {
                    format!("is the second rule of the name {name}")
                }
                None => return None,
            },
        };
        Some(format!(
            "the launch's rule {rule:?} {wrong}: a rule is <name>@<version>, and a launch names each once"
        ))
    })
}

/// What is wrong with `part` as the `what` of a rule, none where nothing is.
fn wrong_part(what: &str, part: &str) -> Option<String> {
    let length = part.chars().count();
    let other = part
        .chars()
        .find(|of| !of.is_ascii_alphanumeric() && !"-_.:/".contains(*of));
    if length == 0 {
        Some(format!("has an empty {what}"))
    } else if let Some(other) = other {
        Some(format!("has {other:?} in its {what}"))
    } else if !part.starts_with(|of: char| of.is_ascii_alphanumeric()) {
        Some(format!("has a {what} that starts with no letter or digit"))
    } else if length > LONGEST {
        Some(format!(
            "has a {what} of {length} characters, over {LONGEST}"
        ))
    } else {
        None
    }
}

/// Each stage of `held`'s place that lists an entry, with its list, none
/// where the place's work is over.
fn listing(held: &HeldState) -> Vec<(&str, &[ContextEntry])> {
    if !matches!(held.phase, Phase::Making { .. } | Phase::Live) {
        return vec![];
    }
    crate::launch::contexts(&held.place.kind)
        .filter_map(|(name, list, _)| Some((name, list?)))
        .filter(|(_, list)| !list.is_empty())
        .collect()
}

/// Whether what a status says of `held`'s place needs its repository's
/// sources: a stage of it lists an entry and its work is not over.
pub(crate) fn lists_an_entry(held: &HeldState) -> bool {
    !listing(held).is_empty()
}

/// Each entry that a stage of `held`'s place lists and that its next start
/// would go on without, with why, by the `sources` read for its repository;
/// or why those could not be read.
pub(crate) fn left_out_of(held: &HeldState, sources: &Sources) -> Vec<String> {
    match sources {
        Ok(sources) => listing(held)
            .into_iter()
            .flat_map(|(name, list)| left_out(&held.place, name, list, sources))
            .collect(),
        Err(why) => vec![format!("the sources of context could not be read: {why}")],
    }
}

/// The names of the sources that the stages of `held`'s place ask.
fn asked_by<'a>(held: &'a HeldState, sources: &Named) -> BTreeSet<&'a str> {
    let entries = listing(held).into_iter().flat_map(|(_, list)| list);
    entries
        .filter(|entry| matches!(stands(entry, &held.place, sources), Stands::Source(..)))
        .map(ContextEntry::of)
        .collect()
}

impl Engine {
    /// Each source that the stages of `held`'s place ask of `sources`, as it
    /// is set now; none where those could not be read, which
    /// [`left_out_of`] says.
    pub(crate) fn sources_asked(
        &self,
        held: &HeldState,
        sources: &Sources,
    ) -> Vec<ContextSourceStatus> {
        let Ok(sources) = sources else {
            return vec![];
        };
        let asked = asked_by(held, sources);
        let mut each = self.sources_shown(sources);
        each.retain(|source| asked.contains(source.name.as_str()));
        each
    }

    /// Each of `sources` as it is set: by which file, and which program its
    /// command's name finds now.
    pub(crate) fn sources_shown(&self, sources: &Named) -> Vec<ContextSourceStatus> {
        let hosts = self.host.context_sources();
        let shown = |(name, (layer, source)): (&String, &(Layer, ContextSource))| {
            let (run, file) = match &source.gives {
                ContextGives::Command { run } => (run.clone(), None),
                ContextGives::File { path, .. } => (vec![], Some(path.clone())),
            };
            let over = hosts.get(name).filter(|_| *layer == Layer::Repository);
            ContextSourceStatus {
                name: name.clone(),
                program: run.first().and_then(|program| self.host.program(program)),
                run,
                file,
                from: *layer,
                set_in: source.set_in.clone(),
                over: over.and_then(|host| host.set_in.clone()),
            }
        };
        sources.iter().map(shown).collect()
    }

    /// The sources of context that `repository` names at its default branch
    /// now, over those that its host names.
    pub(crate) fn sources_of(&self, repository: &str) -> Sources {
        let host = self.host.context_sources();
        let read = match self.resolver.kinds().read_context(repository) {
            ContextRead::Read { sources } => sources,
            ContextRead::CouldNotRead { reason } => return Err(reason),
        };
        let of = |layer: Layer| move |(name, source)| (name, (layer, source));
        let mut sources: Named = host.into_iter().map(of(Layer::Host)).collect();
        sources.extend(read.into_iter().map(of(Layer::Repository)));
        Ok(sources)
    }

    /// The context of the stage `of` as [`Engine::read_context`] reads it.
    /// The source that could not be asked is kept in flume host's memory, by
    /// which the queue says what the stage waits on
    /// (each-wait-names-whom-or-what-it-waits-on).
    pub(crate) fn context_of(
        &self,
        of: &StageOf,
        wanted: &ContextWanted,
    ) -> Result<StartContext, ContextUnread> {
        let read = self.read_context(wanted);
        let wait = read.as_ref().err().map(|unread| ContextWait {
            unread: unread.clone(),
            at: self.host.now(),
            repository: wanted.place.repository.clone(),
            sources: wanted.sources.clone(),
        });
        self.unread_contexts.keep(of, wait);
        read
    }

    /// [`Engine::context_of`] for a stage that waits to start: whom it waits on
    /// is written, and its caller is told of it as of each wait on them.
    pub(crate) fn context_again(
        &self,
        of: &StageOf,
        wanted: &ContextWanted,
    ) -> Result<StartContext, ContextUnread> {
        let read = self.context_of(of, wanted);
        let unread = read.as_ref().err().map(ContextUnread::words);
        let index = of.1;
        self.ask(&of.0, ContextReadAgain { index, unread });
        read
    }

    /// The context that `wanted` asks for, each command run in the place, or
    /// the first source that could not be asked. A stage that lists no entry
    /// asks no source, so it waits on none, whatever could not be read
    /// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
    /// It is called under no lock of the host's room, since a command may
    /// take its whole bound.
    pub(crate) fn read_context(
        &self,
        wanted: &ContextWanted,
    ) -> Result<StartContext, ContextUnread> {
        let place = &wanted.place;
        if entries(&wanted.stage).is_empty() {
            return Ok(StartContext::default());
        }
        let sources = wanted.sources.as_ref().map_err(|why| ContextUnread {
            source: SOURCES.into(),
            why: why.clone(),
            set_in: None,
        })?;
        let mut read = StartContext::default();
        for (at, entry) in entries(&wanted.stage).iter().enumerate() {
            let unread = |why: String| ContextUnread {
                source: entry.of().to_string(),
                why,
                set_in: (sources.get(entry.of())).and_then(|(_, source)| source.set_in.clone()),
            };
            let (layer, value) = match stands(entry, place, sources) {
                Stands::Instructions => {
                    read.parts.push(ContextPart::Instructions);
                    let value = match &wanted.stage.standing {
                        Some(text) => sized(entry, "", text),
                        None => format!("{entry}: left out, since the stage gives none"),
                    };
                    (Layer::Kind, value)
                }
                Stands::Text { layer, text } => {
                    let version = version_of(entry, place);
                    let text_of = Parted::of(entry.of(), version, text);
                    read.parts.push(ContextPart::Text(text_of));
                    (layer, sized(entry, "", text))
                }
                Stands::Source(layer, source) => match &source.gives {
                    ContextGives::File { path, text } => {
                        let text_of = Parted::of(entry.of(), None, text.as_str());
                        read.parts.push(ContextPart::Text(text_of));
                        (layer, sized(entry, &format!(": {path}"), text))
                    }
                    ContextGives::Command { run } => {
                        let text = self.asked(wanted, entry, run).map_err(unread)?;
                        // A source that has nothing for the entry says so by
                        // printing nothing, and no start waits on that.
                        if text.trim().is_empty() {
                            let left =
                                format!("{entry}: left out, since its command printed nothing");
                            (layer, left)
                        } else {
                            let value = sized(entry, &format!(": {}", run.join(" ")), &text);
                            let text_of = Parted::of(entry.of(), None, text);
                            read.parts.push(ContextPart::Text(text_of));
                            (layer, value)
                        }
                    }
                },
                Stands::Nobody(why) => (Layer::Default, format!("{entry}: left out, since {why}")),
            };
            let given = Given {
                layer,
                value,
                file: None,
            };
            read.given.insert(format!("{SETTING}{}", at + 1), given);
        }
        Ok(read)
    }

    /// Begins the read of the context `wanted` of the stage `of`, as
    /// [`ContextsUnread::begin`] does, named by the sources that it asks.
    pub(crate) fn begins_context(
        &self,
        of: &StageOf,
        wanted: &ContextWanted,
    ) -> Option<ReadingContext<'_>> {
        let source = match &wanted.sources {
            Err(_) => SOURCES.to_string(),
            Ok(sources) => {
                let mut asked: Vec<&str> = vec![];
                for entry in entries(&wanted.stage) {
                    let stands = stands(entry, &wanted.place, sources);
                    let command = matches!(
                        stands,
                        Stands::Source(_, source)
                            if matches!(source.gives, ContextGives::Command { .. })
                    );
                    if command && !asked.contains(&entry.of()) {
                        asked.push(entry.of());
                    }
                }
                asked.join(", ")
            }
        };
        self.unread_contexts.begin(of, source, self.host.now())
    }

    /// What the command `run` prints for `entry` in `wanted`'s place, or why
    /// it answered nothing. It is handed the entry as its kind wrote it and
    /// the names of the work's rules, as the launch gave them.
    fn asked(
        &self,
        wanted: &ContextWanted,
        entry: &ContextEntry,
        run: &[String],
    ) -> Result<String, String> {
        let place = &wanted.place;
        let seam = self.bound(place)?.place;
        // A standing role's place is no repository itself: its first
        // checkout is the one of the place's own repository.
        let at = match place.checkouts.first() {
            Some(checkout) => checkout.place_ref(&place.location),
            None => place.place_ref(),
        };
        let input = serde_json::json!({ "entry": entry, "rules": place.rules }).to_string();
        match seam.answer(&at, run, &input, &wanted.env) {
            Answered::Printed { text } => Ok(text),
            Answered::Not { why } => Err(why),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// stage-context's "When the source is asked again": the time left to the
    /// minute's end, for which the clock rings once.
    #[test]
    fn a_wait_on_a_source_is_due_a_minute_after_its_read() {
        let memory = ContextsUnread::default();
        assert_eq!(memory.next(1000), None, "no wait");
        let of = (PlaceId::new("/r/places/fix--one"), 0);
        let wait = ContextWait {
            unread: ContextUnread {
                source: "boom".into(),
                why: "no store".into(),
                set_in: None,
            },
            at: 1000,
            repository: "/r".into(),
            sources: Ok(Named::new()),
        };
        memory.keep(&of, Some(wait.clone()));
        assert_eq!(memory.next(1045), Some(15), "45 seconds after");
        assert!(!wait.due(1045));
        assert!(!memory.rings(1045), "nothing is due");
        assert_eq!(memory.next(1075), Some(0), "75 seconds after");
        assert!(wait.due(1075));
        assert!(memory.rings(1075), "the clock rings for it");
        assert!(!memory.rings(1075), "once");
        assert_eq!(memory.next(1075), None, "no loop for a stage short of room");
        let later = (PlaceId::new("/r/places/fix--two"), 0);
        memory.keep(&later, Some(ContextWait { at: 1040, ..wait }));
        assert_eq!(memory.next(1075), Some(25), "the one still to come");
        memory.keep_only(&BTreeSet::from([of]));
        assert_eq!(memory.next(1075), None, "a stage that waits no longer");
    }

    /// stage-context's "What could mend a source".
    #[test]
    fn a_source_is_due_at_once_where_something_could_mend_it() {
        let memory = ContextsUnread::default();
        let of = |name: &str| (PlaceId::new(format!("/r/places/{name}")), 0);
        let wait = |repository: &str| ContextWait {
            unread: ContextUnread {
                source: "boom".into(),
                why: "no store".into(),
                set_in: None,
            },
            at: 1000,
            repository: repository.into(),
            sources: Ok(Named::new()),
        };
        let due = |name: &str| memory.wait_of(&of(name)).is_some_and(|wait| wait.due(1010));
        memory.keep(&of("fix--one"), Some(wait("/r")));
        memory.keep(&of("fix--two"), Some(wait("/s")));
        memory.sources_moved(1010, |_| Ok(Named::new()));
        assert!(!due("fix--one") && !due("fix--two"), "nothing changed");
        memory.sources_moved(1010, |repository| match repository {
            "/s" => Err("no table".into()),
            _ => Ok(Named::new()),
        });
        assert!(!due("fix--one") && due("fix--two"), "the settings of /s");
        assert!(memory.ask_again(&of("fix--one").0), "a message to one");
        assert!(due("fix--one"));
        assert!(!memory.ask_again(&of("fix--three").0), "none waits there");
    }

    /// stage-context's "A list that cannot stand", for each form of it.
    #[test]
    fn a_list_that_cannot_stand_says_why() {
        let name = |of: &str| ContextEntry::Name(of.into());
        let asks = |of: &str| {
            ContextEntry::Asks(BTreeMap::from([
                ("from".to_string(), "boom".into()),
                ("of".to_string(), of.into()),
            ]))
        };
        let style = ContextSource {
            gives: ContextGives::Command {
                run: vec!["style".into()],
            },
            plugin: None,
            set_in: None,
        };
        let sources = Named::from([("style".to_string(), (Layer::Repository, style))]);
        let refused = |list: Option<&[ContextEntry]>, prompt: &str| {
            super::refused("code", list, prompt, &sources)
        };
        let stands = [
            name("goals"),
            name("intent"),
            name("instructions"),
            name("brief"),
            name("style"),
            asks("work"),
            asks("repository"),
        ];
        assert_eq!(refused(Some(&stands), "Work."), None);
        assert_eq!(refused(None, "{{brief}}"), None, "no list");
        for (list, prompt, says) in [
            (vec![], "Do {{brief}}.", "{{brief}}"),
            (vec![name("brief"), name("brief")], "", "lists brief twice"),
            (vec![asks("work"), asks("work")], "", "lists boom {"),
            (vec![name("claims")], "", "[context.claims]"),
        ] {
            let why = refused(Some(&list), prompt).unwrap_or_default();
            assert!(why.contains(says) && why.contains("code"), "{says}: {why}");
        }
    }

    /// session-contents' "The plugin of a source goes to a stage that asks
    /// the source".
    #[test]
    fn a_plugin_goes_with_the_source_that_is_asked() {
        let source = |layer: Layer, plugin: &str| {
            let gives = ContextGives::Command {
                run: vec!["print".into()],
            };
            let plugin = Some(plugin.to_string());
            let set_in = None;
            (
                layer,
                ContextSource {
                    gives,
                    plugin,
                    set_in,
                },
            )
        };
        let sources = Named::from([
            ("one".to_string(), source(Layer::Host, "a")),
            ("two".to_string(), source(Layer::Repository, "b")),
            ("three".to_string(), source(Layer::Repository, "a")),
        ]);
        let mut stage = crate::telemetry::tests::held().place.kind.stages[0].clone();
        stage.context = Some(vec![ContextEntry::Name("one".into())]);
        let set = |names: &[&str]| names.iter().map(|name| name.to_string()).collect();
        let with = BTreeMap::from([("a".to_string(), Layer::Host)]);
        assert_eq!(plugins(&stage, &sources), (with, set(&["b"])));
        stage.context = None;
        let none = BTreeMap::new();
        assert_eq!(plugins(&stage, &sources), (none, set(&["a", "b"])));
    }
}
