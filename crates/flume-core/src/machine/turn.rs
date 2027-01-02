//! One turn of a place: a message is decided on the place's state, and each
//! change is the event that a method of [`Turn`] writes. The method applies
//! the event at once ([`PlaceState::apply`]), so what is decided next in the
//! turn reads it. The state can be changed in no other way
//! (each-place-is-a-state-machine-built-from-its-events).
//!
//! A turn makes no call and reads no clock: its time, its cause and its new
//! ids come with its message.

use super::files::{Declaration, Passed, ResumeFile, Sent, StartFile};
use super::materials::{fingerprint, Material, Text};
use super::state::{enumed, spelled, Look, PlaceState, Reads, StandingRead, Work};
use super::words::{check_name, clean, given, holds_secret, name, Cleaned, Known};
use flume_events::{host, v10, Event};
use flume_seams::*;
use serde::Serialize;
use std::collections::BTreeMap;

/// What a turn is given beside the state and its message.
pub struct Given<'a> {
    pub now: Seconds,
    /// The id of the request, the act or the look that the turn comes from.
    pub cause: String,
    /// The folders and the secrets that no event's words may hold.
    pub known: Known,
    pub reads: &'a dyn Reads,
    /// The id of the place that a launch fixes, or whose notes it is made
    /// from.
    pub of_place: Option<String>,
    /// A secret text that the host drew for this message. The turn makes
    /// each new id from it and a count, so one message and one state give
    /// one answer.
    pub random: String,
}

pub struct Turn<'a> {
    state: PlaceState,
    given: Given<'a>,
    /// The time of the place's newest event before the turn, zero before its
    /// launch.
    last_event: Seconds,
    /// The events for the store of the place's drive.
    events: Vec<Event>,
    /// The events for the host's own store.
    local: Vec<host::Event>,
    materials: BTreeMap<String, String>,
    drawn: u32,
    /// Whether the turn takes a member's move, so that an answer or an asking
    /// back in it is the one that the member signed.
    signed: bool,
}

/// The most claims of a round that an event names, the first of them.
pub(super) const CLAIMS: usize = 500;

/// What a turn decided.
#[derive(Debug, Default)]
pub struct Written {
    pub events: Vec<Event>,
    pub local: Vec<host::Event>,
    pub materials: Vec<Material>,
}

impl std::ops::Deref for Turn<'_> {
    type Target = PlaceState;

    fn deref(&self) -> &PlaceState {
        &self.state
    }
}

/// The materials that the turn made, before those that stand.
struct With<'a> {
    made: &'a BTreeMap<String, String>,
    reads: &'a dyn Reads,
}

impl Reads for With<'_> {
    fn file(&self, fingerprint: &str) -> Option<String> {
        self.made
            .get(fingerprint)
            .cloned()
            .map(super::materials::shown)
            .or_else(|| self.reads.file(fingerprint))
    }

    fn standing(&self, kind: &Kind, chart: &ChartHeld) -> Option<StandingRead> {
        self.reads.standing(kind, chart)
    }
}

/// Writes the event `$name` of version 10, its time, its cause, its launch,
/// the number of its lease and its place filled.
macro_rules! drive {
    ($turn:ident, $name:ident { $($field:ident: $value:expr),* $(,)? }) => {{
        // One match, so no value's words mean a field already read.
        let event = match ($($value,)*) { ($($field,)*) => v10::$name {
            at: rfc3339_of($turn.given.now).into(),
            cause: $turn.given.cause.clone().into(),
            launch_id: $turn.state.launch_id().into(),
            lease_number: $turn.state.lease.as_ref().map(|lease| lease.number).into(),
            place_id: $turn.state.id.clone().into(),
            $($field: $field.into(),)*
        }};
        $turn.write(event.into())
    }};
}

/// Writes the event `$name` of the host's own store, its time, its cause and
/// its place filled.
macro_rules! local {
    ($turn:ident, $name:ident { $($field:ident: $value:expr),* $(,)? }) => {{
        let event = match ($($value,)*) { ($($field,)*) => host::v1::$name {
            at: rfc3339_of($turn.given.now).into(),
            cause: $turn.given.cause.clone().into(),
            place: $turn.state.id.clone().into(),
            $($field: $field.into(),)*
        }};
        $turn.write_local(event.into())
    }};
}

fn whole(n: usize) -> i64 {
    i64::try_from(n).unwrap_or(i64::MAX)
}

fn big(n: u64) -> i64 {
    i64::try_from(n).unwrap_or(i64::MAX)
}

fn time(at: Seconds) -> String {
    rfc3339_of(at)
}

fn time_or(at: Option<Seconds>) -> Option<String> {
    at.map(rfc3339_of)
}

fn revision_or(of: Option<&Revision>) -> Option<String> {
    of.filter(|of| !of.is_unread()).map(|of| of.0.clone())
}

fn entries(of: &[Contester]) -> Vec<v10::Entry> {
    of.iter()
        .map(|entry| v10::Entry {
            branch: Some(entry.from.clone())
                .filter(|from| !from.is_empty())
                .into(),
            id: entry.id.clone().into(),
        })
        .collect()
}

pub fn fix_cause(of: &FixCause) -> v10::FixCause {
    let (kind, head, onto, entry) = match of {
        FixCause::Forecast { head, onto } => (
            v10::FixCauseKind::Forecast,
            Some(head.0.clone()),
            Some(onto.0.clone()),
            None,
        ),
        FixCause::Failed { submission } => (
            v10::FixCauseKind::SubmissionFailed,
            None,
            None,
            Some(submission),
        ),
        FixCause::Conflicted { submission } => (
            v10::FixCauseKind::SubmissionConflicted,
            None,
            None,
            Some(submission),
        ),
        FixCause::TakeConflicted { submission } => (
            v10::FixCauseKind::BaseMergeConflicted,
            None,
            None,
            Some(submission),
        ),
        FixCause::TakeFailed { submission } => (
            v10::FixCauseKind::BaseMergeFailed,
            None,
            None,
            Some(submission),
        ),
    };
    v10::FixCause {
        merge_queue_number: entry.cloned().filter(|entry| !entry.is_empty()).into(),
        branch_head: head.into(),
        kind,
        base_revision: onto.into(),
    }
}

pub fn work(of: &Work) -> v10::Work {
    v10::Work {
        channel: of.channel.clone().into(),
        installation: of.installation.clone().into(),
        name: of.name.clone().into(),
        place_id: of.place.clone().into(),
        repository: of.repository.clone().into(),
        soak_time: of.soak_time.clone().into(),
    }
}

/// A verdict's parts, as the end of a submission and of a take say it.
struct Ending {
    outcome: v10::Verdict,
    commit: Option<String>,
    words: Option<String>,
    files: Vec<String>,
    place_removed: bool,
    branch_removed: bool,
}

fn ending(verdict: &Verdict) -> Ending {
    let mut of = Ending {
        outcome: v10::Verdict::Withdrawn,
        commit: None,
        words: None,
        files: vec![],
        place_removed: false,
        branch_removed: false,
    };
    match verdict {
        Verdict::Landed {
            commit,
            place_removed,
            branch_removed,
        } => {
            of.outcome = v10::Verdict::Landed;
            of.commit = Some(commit.0.clone());
            (of.place_removed, of.branch_removed) = (*place_removed, *branch_removed);
        }
        Verdict::Failed { words } => {
            of.outcome = v10::Verdict::Failed;
            of.words = Some(words.clone());
        }
        Verdict::Conflict { files, words } => {
            of.outcome = v10::Verdict::Conflict;
            of.words = Some(words.clone());
            of.files = files.clone();
        }
        Verdict::Withdrawn => {}
        Verdict::Refused { reason } => {
            of.outcome = v10::Verdict::Refused;
            of.words = Some(reason.clone());
        }
    }
    of
}

fn difference(of: &Unsettled) -> v10::SettingsDifference {
    let names = |of: &[String]| of.iter().map(|of| name(of).into()).collect();
    v10::SettingsDifference {
        differing_variables: names(&of.different),
        missing_variables: names(&of.missing),
        actual_mode: of
            .mode
            .as_ref()
            .map(|mode| {
                mode.began
                    .clone()
                    .unwrap_or(super::state::NO_MODE.to_string())
            })
            .into(),
        process_differs: of.process.into(),
        program_differs: of.program.into(),
        session_differs: of.session.into(),
    }
}

/// The texts that a launch's event names, as a turn makes them.
struct Texts {
    known: Known,
    random: String,
    materials: BTreeMap<String, String>,
    drawn: u32,
}

impl Texts {
    fn material(&mut self, text: &str) -> String {
        let fingerprint = fingerprint(text);
        self.materials.insert(fingerprint.clone(), text.to_string());
        fingerprint
    }

    fn hidden(&mut self, text: &str) -> String {
        self.drawn += 1;
        let random = fingerprint(&format!("{} {}", self.random, self.drawn));
        self.material(&super::materials::hidden(text, &random))
    }

    fn json(&mut self, of: &impl Serialize) -> String {
        self.hidden(&serde_json::to_string(of).unwrap_or_default())
    }

    fn text(&mut self, words: &str) -> v10::TextOrNoneInner {
        let cleaned = clean(words, &self.known);
        let file = cleaned.differs.then(|| self.hidden(words));
        v10::TextOrNoneInner {
            full_text_file: file.into(),
            text: cleaned.words.into(),
        }
    }
}

fn binding(of: &Binding) -> v10::Binding {
    v10::Binding {
        change: of.change.clone().into(),
        claims: of.claims.clone().into(),
        merge_queue: of.merge_queue.clone().into(),
        place: of.place.clone().into(),
    }
}

/// `of` where it is a fingerprint, or its own fingerprint.
fn digest(of: &str) -> String {
    let plain = of.len() == 64
        && of
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'));
    match plain {
        true => of.to_string(),
        false => fingerprint(of),
    }
}

/// Where the launch took its recipients from. The drive's form has no word
/// for the address of the place that the launch was asked in: it is the
/// caller's environment there, and the settings' file says which.
fn recipients_source(of: Option<&RecipientsFrom>) -> v10::RecipientsSource {
    let named = |from, agent: Option<&String>, source: Option<&String>| v10::RecipientsSource {
        standing_agent: agent.map(|agent| name(agent)).into(),
        source_kind: from,
        address_source: source.map(|source| name(source)).into(),
    };
    match of {
        None | Some(RecipientsFrom::Launch) => named(v10::RecipientsFrom::Launch, None, None),
        Some(RecipientsFrom::Environment) => named(v10::RecipientsFrom::Environment, None, None),
        Some(RecipientsFrom::PlaceAgent) => named(v10::RecipientsFrom::PlaceAgent, None, None),
        Some(RecipientsFrom::Session) => named(v10::RecipientsFrom::Session, None, None),
        Some(RecipientsFrom::Answerer { source }) => {
            named(v10::RecipientsFrom::Answerer, None, Some(source))
        }
        Some(RecipientsFrom::Standing { agent, source }) => {
            named(v10::RecipientsFrom::Standing, Some(agent), Some(source))
        }
        Some(RecipientsFrom::BasePlace) => named(v10::RecipientsFrom::BasePlace, None, None),
        Some(RecipientsFrom::RoleRun) => named(v10::RecipientsFrom::RoleRun, None, None),
    }
}

/// The launch of the place `next`, whose id in the stores is `id`.
fn launch_event(
    next: &HeldState,
    id: &str,
    lease: Option<&LeaseFacts>,
    params: Option<&str>,
    base_from: BaseFrom,
    given: &Given,
    texts: &mut Texts,
) -> v10::PlaceLaunched {
    let place = &next.place;
    let from = place.kind_from.as_ref();
    let settings = super::files::SettingsFile {
        settings: place.settings.clone(),
        every_stage: place.every_stage.clone(),
        repository_settings: place.repository_settings.clone(),
        repository_agents: place.repository_agents.clone(),
        recipients_from: place.recipients_from.clone(),
        selector: place.stream.selector.clone(),
        intent: Some(place.intent.clone()),
        fixes_as: place.fixes_as.clone(),
        of_place: place
            .fix_of
            .as_ref()
            .map(|of| of.place.clone())
            .or_else(|| place.notes_of.as_ref().map(|of| of.place.clone())),
        params: place.params.clone(),
        before: next.submission.before.clone(),
        kind_from: place.kind_from.clone(),
        base_from: place.base_from,
        take_up: place.take_up.clone(),
        title: place.title.clone(),
        goals: place.goals.clone(),
        intent_brief: place.intent_brief.clone(),
        rules: place.rules.clone(),
    };
    let known = |of: &Option<String>| of.as_deref().map(digest);
    v10::PlaceLaunched {
        at: rfc3339_of(next.trace.as_ref().map_or(given.now, |trace| trace.from)).into(),
        base_branch: place.base.clone().into(),
        base_revision: place.base_revision.0.clone().into(),
        base_source: enumed(&base_from),
        binding: binding(&place.binding),
        branch: place.branch.clone().into(),
        brief: place.brief.as_deref().map(|brief| texts.text(brief)).into(),
        cause: given.cause.clone().into(),
        claims_origin: place.claims_origin.clone().into(),
        declared_by: enumed(&place.declared),
        fix_kind: place
            .fixes_as
            .as_ref()
            .map(|of| name(&of.identity.spelled))
            .into(),
        fix_reference: place
            .fix_of
            .as_ref()
            .map(|of| v10::FixRefOrNoneInner {
                cause: fix_cause(&of.cause),
                fix_number: i64::from(of.number).into(),
                place_id: given
                    .of_place
                    .clone()
                    .unwrap_or_else(|| given_id(&of.place))
                    .into(),
            })
            .into(),
        merges_base_after_landing: next.take.follows.into(),
        // The document of an intent is its words, where the place holds
        // them: a launch can give an intent by its name alone.
        intent: match &place.intent {
            IntentKey::Launch { name: intent, .. } => Some(v10::IntentOrNoneInner {
                digest: place
                    .intent_brief
                    .as_ref()
                    .map(|words| texts.material(&words.text))
                    .into(),
                name: name(intent).into(),
            }),
            IntentKey::Base { .. } => None,
        }
        .into(),
        kind: name(&place.kind.name).into(),
        kind_file: texts
            .json(&super::files::KindFile {
                kind: place.kind.clone(),
                from: place.kind_from.clone(),
            })
            .into(),
        kind_source: v10::KindSource {
            hash: from.and_then(|from| known(&from.hash)).into(),
            identity: crate::drive::kind_identity(place).into(),
            revision: from
                .and_then(|from| from.revision.as_ref())
                .map(|revision| revision.0.clone())
                .into(),
            source: name(from.map_or(place.kind.name.as_str(), |from| &from.source)).into(),
        },
        uses_merge_queue: place.kind.lands.into(),
        launch_id: lease
            .map(|lease| lease.launch.clone())
            .or_else(|| place.launch_id.clone())
            .into(),
        elaboration: place.elaboration.clone(),
        closes_itself: false.into(),
        lease_number: lease.map(|lease| lease.number).into(),
        caller_reference: place.mark.as_deref().map(name).into(),
        place_name: name(&place.name).into(),
        notes_reference: place
            .notes_of
            .as_ref()
            .map(|of| v10::NotesRefOrNoneInner {
                entry: big(of.entry).into(),
                note_count: big(of.notes).into(),
                claims_origin: name(&of.origin).into(),
                place_id: given
                    .of_place
                    .clone()
                    .unwrap_or_else(|| given_id(&of.place))
                    .into(),
                place_name_stem: name(&of.stem).into(),
            })
            .into(),
        params_file: params.map(fingerprint).into(),
        place_id: id.to_string().into(),
        planned_work: None.into(),
        priority: next.priority.into(),
        priority_control_id: next.priority_from.control.clone().into(),
        priority_source: enumed(&next.priority_from.from),
        promotion_policy: v10::PromotionPolicy::Auto,
        recipients: place
            .recipients
            .iter()
            .map(|to| to.clone().into())
            .collect(),
        recipients_source: recipients_source(place.recipients_from.as_ref()),
        repository: place.address.clone().into(),
        role: next.role.clone().into(),
        settings_file: texts.json(&settings).into(),
        stages: next
            .stages
            .iter()
            .map(|stage| stage.name.clone().into())
            .collect(),
        stall_after_seconds: big(next.stall_after).into(),
        stream: place.stream.name.clone().into(),
        stream_control_id: place.stream.control.clone().into(),
        stream_selector: place
            .stream
            .selector
            .as_ref()
            .map(|of| v10::SelectorOrNoneInner {
                kind: of.kind.clone().into(),
                // The settings' file holds the folder that it names.
                repository: of
                    .repository
                    .as_ref()
                    .map(|path| place.address.clone().unwrap_or_else(|| name(path)))
                    .into(),
            })
            .into(),
        stream_source: enumed(&place.stream.from),
        template_file: next
            .chart
            .as_ref()
            .map(|chart| texts.material(&chart.template))
            .into(),
        delivery_key_random_part: place.token.clone().unwrap_or_default().into(),
    }
}

/// The id of the place that is fix `number` of the base place `base`, which
/// the base's record of the fix names before the fix is launched.
pub fn fix_place(base: &str, number: u32) -> String {
    let mut id = fingerprint(&format!("{base} fix {number}"));
    id.truncate(32);
    id
}

/// An id for the place at `of`, which this computer registers no more.
fn given_id(of: &PlaceId) -> String {
    let mut id = fingerprint(&of.0);
    id.truncate(32);
    id
}

/// What a wait of the place is on, as its begin says it.
#[derive(Clone, Debug, Default)]
pub struct Wait {
    pub on: &'static str,
    pub stage: Option<String>,
    pub run_id: Option<String>,
    pub question: Option<String>,
    pub on_move: Option<&'static str>,
    pub since: Seconds,
    pub words: Option<String>,
    pub tasks: Vec<OwnTask>,
    pub entries: Vec<Contester>,
    pub contest: Option<ContestedHeld>,
    /// The branch that the merge queue holds, its check and its file.
    pub blocked: Option<(String, String, String)>,
    /// The entry of Boom's log that the person's round began at.
    pub round_from: Option<u64>,
    pub origin: Option<String>,
    pub work: Option<Work>,
}

/// A run's start, as its event says it.
pub struct Start {
    pub stage: usize,
    pub run: u32,
    pub command: bool,
    pub program: String,
    pub account: Option<AccountHeld>,
    pub head: Revision,
    pub made_from: usize,
    pub counts: Option<Counted>,
    pub words: Option<String>,
    pub may_name: Vec<String>,
    pub conversation: Option<Conversation>,
    pub session: Option<SessionHeld>,
    pub stream: String,
    pub file: StartFile,
}

impl<'a> Turn<'a> {
    pub fn new(state: PlaceState, given: Given<'a>) -> Turn<'a> {
        Turn {
            last_event: state.last,
            state,
            given,
            events: vec![],
            local: vec![],
            materials: BTreeMap::new(),
            drawn: 0,
            signed: false,
        }
    }

    /// The turn that launches the place `next`, its launch written: under
    /// `lease` where it is given, with the parameters `params`.
    pub fn launching(
        next: &HeldState,
        lease: Option<&LeaseFacts>,
        params: Option<&str>,
        given: Given<'a>,
    ) -> Result<Turn<'a>, String> {
        let place = &next.place;
        let id = crate::drive::store_id(next.trace.as_ref())
            .ok_or_else(|| format!("the launch of {} named no trace", place.id))?;
        let mut texts = Texts {
            known: given.known.clone(),
            random: given.random.clone(),
            materials: BTreeMap::new(),
            drawn: 0,
        };
        let unnamed = |what: &str| format!("the launch of {} does not say {what}", place.id);
        let base_from = place
            .base_from
            .ok_or_else(|| unnamed("where its base was read"))?;
        if place.recipients_from.is_none() && !place.recipients.is_empty() {
            return Err(unnamed("where its recipients come from"));
        }
        let launched = launch_event(next, &id, lease, params, base_from, &given, &mut texts);
        let event = Event::from(launched);
        let with = With {
            made: &texts.materials,
            reads: given.reads,
        };
        let state = PlaceState::build(&place.drive, [&event], [], &with)
            .ok_or_else(|| format!("the launch of {} makes no place", place.id))?;
        Ok(Turn {
            last_event: 0,
            state,
            events: vec![event],
            local: vec![],
            materials: texts.materials,
            drawn: texts.drawn,
            signed: false,
            given,
        })
    }

    pub fn now(&self) -> Seconds {
        self.given.now
    }

    /// What `write` writes, at the time `since`, or now where it is none: a
    /// wait that began before the turn has its own time.
    pub(super) fn begun_at(&mut self, since: Option<Seconds>, write: impl FnOnce(&mut Self)) {
        let now = self.given.now;
        self.given.now = since.unwrap_or(now);
        write(self);
        self.given.now = now;
    }

    /// Reads from `next` whether the turn takes a member's move: one that the
    /// place did not hold as taken, or one that the turn answers.
    pub(super) fn reads_signed(&mut self, next: &HeldState) {
        let was = &self.state.held.done_moves;
        let taken = |id: &String| was.iter().any(|done| done.taken && done.id == *id);
        let takes = next
            .done_moves
            .iter()
            .any(|done| done.taken && !taken(&done.id));
        let answers = next
            .asks
            .iter()
            .any(|ask| matches!(ask, CallerAsk::MoveAnswered { answer, .. } if answer.done));
        self.signed = takes || answers;
    }

    pub(super) fn last_event(&self) -> Seconds {
        self.last_event
    }

    pub fn state(&self) -> &PlaceState {
        &self.state
    }

    /// Whether the turn wrote any event.
    pub fn wrote(&self) -> bool {
        !self.events.is_empty() || !self.local.is_empty()
    }

    /// The turn's state and what it wrote.
    pub fn done(self) -> (PlaceState, Written) {
        let materials = self
            .materials
            .into_iter()
            .map(|(fingerprint, text)| Material { fingerprint, text })
            .collect();
        let written = Written {
            events: self.events,
            local: self.local,
            materials,
        };
        (self.state, written)
    }

    fn write(&mut self, event: Event) {
        let with = With {
            made: &self.materials,
            reads: self.given.reads,
        };
        self.state.apply(&event, &with);
        self.events.push(event);
    }

    fn write_local(&mut self, event: host::Event) {
        let with = With {
            made: &self.materials,
            reads: self.given.reads,
        };
        self.state.apply_local(&event, &with);
        self.local.push(event);
    }

    /// A new id, a UUID version 7 of the turn's time.
    pub fn new_id(&mut self) -> String {
        self.drawn += 1;
        let drawn = format!("{} {}", self.given.random, self.drawn);
        crate::drive::run_id_of(&drawn, self.given.now)
    }

    /// The fingerprint of `text`, which the turn's materials take.
    pub fn material(&mut self, text: &str) -> String {
        let fingerprint = fingerprint(text);
        self.materials.insert(fingerprint.clone(), text.to_string());
        fingerprint
    }

    /// The fingerprint of `text`, a secret or a text that holds one. The
    /// material opens with random characters, so its name tells nothing of a
    /// short text.
    pub fn hidden(&mut self, text: &str) -> String {
        self.drawn += 1;
        let random = fingerprint(&format!("{} {}", self.given.random, self.drawn));
        let text = super::materials::hidden(text, &random);
        self.material(&text)
    }

    fn json(&mut self, of: &impl Serialize) -> String {
        let text = serde_json::to_string(of).unwrap_or_default();
        self.material(&text)
    }

    fn lines(&mut self, of: &[String]) -> Option<String> {
        (!of.is_empty()).then(|| self.json(&of))
    }

    /// `words` as an event holds them, the whole text a material where the
    /// two differ.
    fn cleaned(&mut self, words: &str) -> Text {
        let cleaned = clean(words, &self.given.known);
        self.beside(words, cleaned)
    }

    /// The `words` of an answer or an asking back, as an event holds them:
    /// those of a member's move as [`given`] gives them, which a look stood
    /// before, and any other, as a command's, cleaned as every other word.
    fn answer_words(&mut self, words: &str) -> v10::Text {
        if !self.signed {
            return self.text(words);
        }
        let stands = given(words, &self.given.known);
        let text = self.beside(words, stands);
        v10::Text {
            full_text_file: text.file.into(),
            text: text.words.into(),
        }
    }

    /// `cleaned`, which an event holds of `words`, with the whole a material
    /// where the two differ.
    fn beside(&mut self, words: &str, cleaned: Cleaned) -> Text {
        let file = cleaned
            .differs
            .then(|| match holds_secret(words, &self.given.known) {
                true => self.hidden(words),
                false => self.material(words),
            });
        Text {
            words: cleaned.words,
            file,
        }
    }

    fn text(&mut self, words: &str) -> v10::Text {
        let text = self.cleaned(words);
        v10::Text {
            full_text_file: text.file.into(),
            text: text.words.into(),
        }
    }

    fn text_or(&mut self, words: Option<&str>) -> v10::TextOrNone {
        words
            .map(|words| {
                let text = self.cleaned(words);
                v10::TextOrNoneInner {
                    full_text_file: text.file.into(),
                    text: text.words.into(),
                }
            })
            .into()
    }

    /// The start that a stage's deliverable counts from, as an event says it.
    fn counted(&mut self, of: &Counted) -> v10::CountedOrNoneInner {
        v10::CountedOrNoneInner {
            started_at: time(of.at).into(),
            boom_entry: read_entry(of.boom.as_ref()).into(),
            boom_entry_unread_reason: self.text_or(unread_entry(of.boom.as_ref())),
            branch_head: revision_or(Some(&of.head)).into(),
            recorded_item_count: whole(of.made_from).into(),
            run_number: i64::from(of.start.max(1)).into(),
        }
    }

    fn stage_name(&self, index: usize) -> String {
        self.state.held.stages[index].name.clone()
    }

    fn run(&self, index: usize) -> String {
        self.state
            .current_run(index)
            .expect("a stage that runs has the run of its start")
            .to_string()
    }

    fn resume(&self, index: usize) -> i64 {
        self.state.held.stages[index]
            .start
            .as_ref()
            .map_or(0, |start| i64::from(start.identity.resume))
    }

    // The acts.

    /// Begins an act of `kind`, and answers its id.
    pub fn act_started(
        &mut self,
        kind: v10::CallType,
        stage: Option<usize>,
        limit: Seconds,
    ) -> String {
        self.act_given(kind, stage, limit, None::<&()>)
    }

    /// Begins an act, with what it was given, by which a restart carries it
    /// on.
    pub fn act_given(
        &mut self,
        kind: v10::CallType,
        stage: Option<usize>,
        limit: Seconds,
        given: Option<&impl Serialize>,
    ) -> String {
        let act = self.new_id();
        let named = stage.map(|index| self.stage_name(index));
        let run_id = stage.and_then(|index| self.state.current_run(index).map(str::to_string));
        let given = given.map(|of| self.hidden(&serde_json::to_string(of).unwrap_or_default()));
        drive!(
            self,
            ExternalCallStarted {
                call_id: act.clone(),
                call_type: kind,
                stage: named,
                run_id: run_id,
                input_file: given,
                limit_seconds: big(limit),
            }
        );
        act
    }

    /// The act of the kind `named` that runs, of the stage at `stage` where
    /// it is given, or one begun now.
    pub fn act_of(
        &mut self,
        named: &str,
        stage: Option<usize>,
        kind: v10::CallType,
        limit: Seconds,
    ) -> String {
        let run_id = stage.and_then(|index| self.state.current_run(index));
        match self.state.open_act(named, run_id) {
            Some(act) => act.id.clone(),
            None => self.act_started(kind, stage, limit),
        }
    }

    /// The act `act` of the place as a whole: the one that runs, or one that
    /// begins.
    pub fn place_act(&mut self, act: PlaceAct) -> String {
        let limit = 60 * 60;
        match act {
            PlaceAct::Setup => self.act_of("run_setup", None, v10::CallType::RunSetup, limit),
            PlaceAct::Remove => self.act_of(
                "remove_worktree",
                None,
                v10::CallType::RemoveWorktree,
                limit,
            ),
            PlaceAct::Withdraw => self.act_of("withdraw", None, v10::CallType::Withdraw, limit),
        }
    }

    /// The act of the kind `named` that runs for the current run of the
    /// stage at `index`.
    pub fn open(&self, index: usize, named: &str) -> Option<String> {
        let run_id = self.state.current_run(index)?;
        let mut acts = self.state.acts.iter();
        let act = acts
            .find(|act| act.kind == named && !act.given && act.run_id.as_deref() == Some(run_id))?;
        Some(act.id.clone())
    }

    /// [`Turn::open`] of an act that was given something, of the run
    /// `run_id`.
    pub fn open_given(&self, run_id: &str, named: &str) -> Option<String> {
        let mut acts = self.state.acts.iter();
        let act = acts.find(|act| {
            let of = act.kind == named && act.given && !act.prompt;
            of && act.run_id.as_deref() == Some(run_id)
        })?;
        Some(act.id.clone())
    }

    /// The acts that hand a start its prompt and have no end, each with the
    /// run that it is of.
    pub fn prompts_open(&self) -> Vec<(String, Option<String>)> {
        let acts = self.state.acts.iter().filter(|act| act.prompt);
        acts.map(|act| (act.id.clone(), act.run_id.clone()))
            .collect()
    }

    pub fn act_ended(&mut self, act: &str, result: v10::CallOutcome, words: Option<&str>) {
        let words = self.text_or(words);
        drive!(
            self,
            ExternalCallFinished {
                call_id: act.to_string(),
                outcome: result,
                external_message: words,
                result_file: None,
            }
        );
    }

    /// The end of the open submit `act`, which the merge queue took, `sent`
    /// the commit that the submission holds.
    pub fn submit_taken(&mut self, act: &str, sent: Option<&Revision>) {
        let file = sent.map(|sent| self.json(&Sent { sent: sent.clone() }));
        drive!(
            self,
            ExternalCallFinished {
                call_id: act.to_string(),
                outcome: v10::CallOutcome::Done,
                external_message: None,
                result_file: file,
            }
        );
    }

    /// The end of the open `act`, whose command passed its program's own
    /// settings as `passed` says.
    pub fn agent_open_ended(&mut self, act: &str, result: v10::CallOutcome, passed: &str) {
        let file = self.json(&Passed {
            passed: passed.to_string(),
        });
        drive!(
            self,
            ExternalCallFinished {
                call_id: act.to_string(),
                outcome: result,
                external_message: None,
                result_file: Some(file),
            }
        );
    }

    /// The end of the act `act` that a tidy ran, which something keeps from
    /// its end.
    pub fn act_kept(&mut self, act: &str, kept: &Kept, words: &str) {
        let file = self.json(kept);
        let words = self.text(words);
        drive!(
            self,
            ExternalCallFinished {
                call_id: act.to_string(),
                outcome: v10::CallOutcome::Failed,
                external_message: Some(v10::TextOrNoneInner {
                    full_text_file: words.full_text_file,
                    text: words.text,
                }),
                result_file: Some(file),
            }
        );
    }

    /// Something of the place's work failed, which its status shows.
    pub fn problem_found(&mut self, words: &str) {
        let words = self.text_or(Some(words));
        drive!(self, PlaceProblemFound { error_text: words });
    }

    pub fn readiness_step(&mut self, act: &str, step: &ReadyStep) {
        let output = (!step.words.is_empty()).then(|| self.hidden(&step.words));
        drive!(
            self,
            SetupStepFinished {
                call_id: act.to_string(),
                step: name(&step.step),
                passed: step.passed,
                output_file: output,
            }
        );
    }

    // The place's life.

    /// What the place stands on is made: the act that made it ends done,
    /// once. The act's id.
    pub fn made(&mut self) -> String {
        if let Some(act) = &self.state.made {
            return act.clone();
        }
        let limit = super::changes::MAKES;
        let act = self.act_of(
            "create_worktree",
            None,
            v10::CallType::CreateWorktree,
            limit,
        );
        self.act_ended(&act, v10::CallOutcome::Done, None);
        act
    }

    /// The place's worktree was made at `revision`: at its base, or at the
    /// head of the branch that it took up.
    pub fn created(&mut self, act: &str, revision: &Revision) {
        drive!(
            self,
            WorktreeCreated {
                call_id: act.to_string(),
                revision: revision.0.clone(),
            }
        );
    }

    /// The end of the place's work, with the branch's `head` where one was
    /// read. With `nothing` to land the place ended by itself, and any other
    /// end names the head of the branch that flume keeps.
    pub fn ended(
        &mut self,
        over: &Over,
        words: Option<&str>,
        head: Option<&Revision>,
        nothing: bool,
    ) {
        let (outcome, commit) = match over {
            Over::Landed { commit } => (v10::Ended::Landed, Some(commit.0.clone())),
            Over::Dropped => (v10::Ended::Dropped, None),
            Over::Done => (v10::Ended::Done, None),
        };
        self.end_as(outcome, commit, words, head, nothing);
    }

    /// The end of a launch that made no place, for `why`, with `head`, that
    /// of the branch that flume keeps.
    pub fn refuse(&mut self, why: &str, head: Option<&Revision>) {
        self.end_as(v10::Ended::Refused, None, Some(why), head, false);
    }

    fn end_as(
        &mut self,
        outcome: v10::Ended,
        commit: Option<String>,
        words: Option<&str>,
        head: Option<&Revision>,
        nothing: bool,
    ) {
        let words = self.text_or(words);
        drive!(
            self,
            PlaceEnded {
                landed_revision: commit,
                branch_head: revision_or(head),
                is_branch_kept: head.is_some() && !nothing,
                had_nothing_to_land: nothing,
                outcome: outcome,
                reason: words,
            }
        );
    }

    pub fn removed(&mut self, act: &str) {
        drive!(
            self,
            WorktreeRemoved {
                call_id: act.to_string()
            }
        );
    }

    pub fn tidied(&mut self) {
        drive!(self, PlaceCleanedUp {});
    }

    pub fn priority_changed(&mut self, priority: i64, from: &PriorityHeld) {
        drive!(
            self,
            PlacePriorityChanged {
                priority: priority,
                priority_source: enumed::<v10::PrioritySource>(&from.from),
                control_id: from.control.clone(),
            }
        );
    }

    pub fn amendment_kept(&mut self, amendment: &Amendment) {
        drive!(
            self,
            AmendmentKept {
                amendment: v10::UnitAmendment::from(amendment)
            }
        );
    }

    /// The agent of the run `start` of the stage at `index` has the
    /// amendment `id`.
    pub fn amendment_received(&mut self, index: usize, start: u32, id: &str, by: AmendmentBy) {
        let Some(run_id) = self.state.run_id(index, start).map(str::to_string) else {
            return;
        };
        let by = match by {
            AmendmentBy::Message => v10::AmendmentReceivedBy::Message,
            AmendmentBy::Prompt => v10::AmendmentReceivedBy::Prompt,
        };
        drive!(
            self,
            AmendmentReceived {
                run_id: run_id,
                amendment_id: id.to_string(),
                by: by,
            }
        );
    }

    pub fn stream_changed(&mut self, stream: &StreamHeld) {
        let selector = stream.selector.as_ref().map(|of| v10::SelectorOrNoneInner {
            kind: of.kind.clone().into(),
            repository: of.repository.clone().into(),
        });
        drive!(
            self,
            PlaceStreamChanged {
                stream: stream.name.clone(),
                stream_source: enumed::<v10::StreamSource>(&stream.from),
                stream_selector: selector,
                control_id: stream.control.clone(),
            }
        );
    }

    pub fn base_changed(&mut self, revision: &Revision, from: BaseFrom) {
        drive!(
            self,
            BaseRevisionChanged {
                revision: revision.0.clone(),
                source: enumed::<v10::BaseSource>(&from),
            }
        );
    }

    pub fn checkout_added(&mut self, at: usize, checkout: &CheckoutHeld, from: BaseFrom) {
        drive!(
            self,
            CheckoutAdded {
                repository: checkout.address.clone(),
                base_branch: checkout.base.clone(),
                binding: binding(&checkout.binding),
                checkout_number: whole(at),
                revision: checkout.revision.0.clone(),
                source: enumed::<v10::BaseSource>(&from),
            }
        );
    }

    pub fn checkout_moved(&mut self, checkout: usize, revision: &Revision, from: BaseFrom) {
        drive!(
            self,
            CheckoutMoved {
                checkout_number: whole(checkout),
                revision: revision.0.clone(),
                source: enumed::<v10::BaseSource>(&from),
            }
        );
    }

    pub fn checkout_unmoved(&mut self, checkout: usize, tip: Option<&Revision>, why: &str) {
        let words = self.text(why);
        drive!(
            self,
            CheckoutMoveFailed {
                checkout_number: whole(checkout),
                target_revision: revision_or(tip),
                reason: words,
            }
        );
    }

    // A statechart.

    pub fn transition(&mut self, id: &str, next: &ObjectHeld) {
        let regions: Vec<v10::RegionState> = next
            .regions
            .iter()
            .map(|(region, state)| v10::RegionState {
                entered_at: time(next.entered_at.get(region).copied().unwrap_or_default()).into(),
                region: region.clone().into(),
                state: state.clone().into(),
            })
            .collect();
        let counters: Vec<v10::Counter> = next
            .counters
            .iter()
            .map(|(name, value)| v10::Counter {
                name: name.clone().into(),
                value: big(*value).into(),
            })
            .collect();
        let set_aside: Vec<v10::SetAside> = next
            .set_aside
            .iter()
            .flat_map(|(region, inner)| {
                inner.iter().map(|(inner, state)| v10::SetAside {
                    inner: inner.clone().into(),
                    region: region.clone().into(),
                    state: state.clone().into(),
                })
            })
            .collect();
        drive!(
            self,
            TransitionApplied {
                transition: id.to_string(),
                regions: regions,
                counters: counters,
                returnable_states: set_aside,
            }
        );
    }

    pub fn stage_entered(&mut self, stage: &str, entry: u32) {
        drive!(
            self,
            StageEntered {
                stage_path: stage.to_string(),
                entry_number: i64::from(entry),
            }
        );
    }

    pub fn session_added(&mut self, session: &ChartSession, sent_back: Option<String>) {
        let file = self.json(&Declaration {
            name: session.name(),
            file: session.file.clone(),
            declared: session.declared.clone(),
            command: session.command.clone(),
            sent_back,
        });
        drive!(
            self,
            StageSessionAdded {
                stage_path: session.stage.clone(),
                entry_number: i64::from(session.entry),
                session_number: i64::from(session.n),
                declaration_file: file,
            }
        );
    }

    pub fn decision_answered(&mut self, given: &AnswerGiven, waits: &[Work]) {
        drive!(
            self,
            DecisionAnswered {
                answer: given.answer.clone(),
                answer_id: given.id.clone(),
                answered_by: Some(given.by.clone()).filter(|by| by != UNNAMED),
                region: given.region.clone(),
                prerequisites: waits.iter().map(work).collect::<Vec<_>>(),
            }
        );
    }

    pub fn sent_back(
        &mut self,
        source: v10::SentBackSource,
        stage: Option<&str>,
        count: u32,
        words: Option<&str>,
    ) {
        let words = self.text_or(words);
        drive!(
            self,
            WorkSentBack {
                stage: stage.map(str::to_string),
                sent_back_by: source,
                sent_back_count: i64::from(count),
                correction_needed: words,
            }
        );
    }

    // Waits.

    pub fn room_wait(&mut self, index: usize, room: &RoomWait, counts: Option<&Counted>) {
        let stage = self.stage_name(index);
        let words = self.text_or(room.words.as_deref());
        let carry = room.carry.as_ref().and_then(|carry| {
            let run_id = self.state.run_id(index, carry.start.start)?.to_string();
            Some((carry.clone(), run_id))
        });
        let carry = carry.map(|(carry, run_id)| {
            let words = self.text_or(carry.why.as_deref());
            v10::CarryOrNoneInner {
                conversation_carried: carry.carry.into(),
                reason: enumed(&carry.cause),
                resume_number: i64::from(carry.start.resume).into(),
                resumed_by: carry
                    .resumed_by
                    .map(|by| spelled(&enumed::<v10::ResumedBy>(&by)))
                    .into(),
                run_id: run_id.into(),
                carry_failure_reason: words,
            }
        });
        let counted = counts.map(|of| self.counted(of));
        drive!(
            self,
            StageStartDelayed {
                stage: stage.clone(),
                deliverable_baseline: counted,
                instructions: words,
                earlier_conversation: carry,
            }
        );
        local!(
            self,
            StageOrdered {
                stage: stage,
                order: big(room.order),
            }
        );
        self.waits_beside(index, room);
    }

    /// What a look read of what the stage at `index` waits beside.
    pub fn waits_beside(&mut self, index: usize, room: &RoomWait) {
        self.conversation_processes(index, &room.live, room.live_unread.as_deref());
    }

    pub fn room_wait_ended(&mut self, index: usize) {
        let stage = self.stage_name(index);
        drive!(self, StageStartDelayEnded { stage: stage });
    }

    /// Begins a wait, and answers its id.
    pub fn wait(&mut self, wait: Wait) -> String {
        let id = self.new_id();
        let words = self.text_or(wait.words.as_deref());
        let contest = wait.contest.as_ref().map(|contest| {
            let files = self.lines(&contest.files);
            v10::MergeProblemOrNoneInner {
                cause: fix_cause(&contest.cause),
                conflicting_paths_file: files.into(),
                base_revision: revision_or(contest.onto.as_ref()).into(),
                queue_branch: contest.queue.clone().into(),
            }
        });
        let blocked = wait.blocked.map(|(branch, check, path)| {
            let path = self.text(&path);
            v10::BlockedBranchOrNoneInner {
                branch: branch.into(),
                check: check_name(&check),
                path,
            }
        });
        let tasks: Vec<v10::OwnTask> = wait
            .tasks
            .iter()
            .map(|task| v10::OwnTask {
                id: name(&task.id).into(),
                running_since_at: time_or(task.since).into(),
            })
            .collect();
        let on: v10::WaitOn = enumed(&wait.on);
        let named = wait.work.as_ref().map(|of| v10::WorkOrNoneInner {
            channel: of.channel.clone().into(),
            installation: of.installation.clone().into(),
            name: of.name.clone().into(),
            place_id: of.place.clone().into(),
            repository: of.repository.clone().into(),
            soak_time: of.soak_time.clone().into(),
        });
        drive!(
            self,
            WaitStarted {
                wait_id: id.clone(),
                waiting_on: on,
                prerequisite: named,
                question_id: wait.question,
                stage: wait.stage,
                run_id: wait.run_id,
                awaited_move: wait.on_move.map(str::to_string),
                waiting_since_at: time(wait.since),
                reason: words,
                agent_tasks: tasks,
                conflicting_submissions: entries(&wait.entries),
                merge_problem: contest,
                blocked_branch: blocked,
                review_start_boom_entry: wait.round_from.map(big),
                claims_origin: wait.origin,
            }
        );
        id
    }

    /// What a look read of the round that the wait is on: its `claims` that
    /// still wait for an answer, none where they could not be read.
    pub fn wait_changed(&mut self, wait: &str, words: Option<&str>, claims: Option<&[String]>) {
        let words = self.text_or(words);
        let first = claims.unwrap_or_default().iter().take(CLAIMS);
        drive!(
            self,
            WaitChanged {
                wait_id: wait.to_string(),
                reason: words,
                unanswered_claim_count: claims.map(|claims| whole(claims.len())),
                unanswered_claims: first.cloned().collect::<Vec<_>>(),
            }
        );
    }

    pub fn wait_ended(&mut self, wait: &str, taken: Option<u64>) {
        self.wait_over(wait, taken, None);
    }

    /// The end of a wait on work, with how the work ended.
    pub fn work_ended(&mut self, wait: &str, end: v10::WorkEndOrNoneInner) {
        self.wait_over(wait, None, Some(end));
    }

    fn wait_over(&mut self, wait: &str, taken: Option<u64>, end: Option<v10::WorkEndOrNoneInner>) {
        drive!(
            self,
            WaitEnded {
                wait_id: wait.to_string(),
                prerequisite_end: end,
                review_end_boom_entry: taken.map(big),
            }
        );
    }

    /// The wait `wait` went past its time. `question`, `answerer` and
    /// `unread` say more of a wait on the place's caller alone.
    pub fn wait_overdue(
        &mut self,
        wait: &str,
        question: Option<String>,
        answerer: Option<String>,
        unread: Option<&str>,
    ) {
        let words = self.text_or(unread);
        drive!(
            self,
            WaitOverdue {
                wait_id: wait.to_string(),
                question_id: question,
                answerer: answerer,
                answerer_unknown_reason: words,
            }
        );
    }

    // A stage's runs.

    pub fn stage_refused(
        &mut self,
        index: usize,
        part: Option<&str>,
        setting: Option<&str>,
        words: &str,
    ) {
        let stage = self.stage_name(index);
        let words = self.text(words);
        drive!(
            self,
            StageStartRefused {
                stage: stage,
                unfilled_part: part.map(name),
                is_setting_missing: setting.is_some(),
                reason: words,
            }
        );
    }

    /// Writes the start of a run, and answers its id.
    pub fn stage_started(&mut self, start: Start) -> String {
        let run_id = self.new_id();
        let stage = self.stage_name(start.stage);
        let words = self.text_or(start.words.as_deref());
        let file = match serde_json::to_string(&start.file) {
            Ok(text) => self.hidden(&text),
            Err(_) => self.material("{}"),
        };
        let carried = start.conversation.as_ref().map(|of| {
            let words = self.text_or(of.why.as_deref());
            v10::ConversationOrNoneInner {
                conversation_carried: of.carried.into(),
                reason: enumed(&of.cause),
                run_number: i64::from(of.from).into(),
                carry_failure_reason: words,
            }
        });
        let counted = start.counts.as_ref().map(|of| self.counted(of));
        let unread = self.text_or(unread_entry(start.file.boom.as_ref()));
        let group = start
            .file
            .group
            .as_ref()
            .map(|of| v10::TaskGroupOrNoneInner {
                index: whole(of.index).into(),
                written_number: of.number.clone().into(),
                task_count: whole(of.tasks.len()).into(),
            });
        let settings_from: Vec<v10::SettingSource> = start
            .file
            .from
            .iter()
            .map(|(setting, given)| v10::SettingSource {
                setting: name(setting).into(),
                source: spelled(&given.layer).into(),
            })
            .collect();
        let own = match &start.file.own {
            None => v10::OwnSettings::None,
            // Also where flume left out a key that it sets itself: the
            // program took the rest. One that refuses them starts no agent.
            Some(_) => v10::OwnSettings::Passed,
        };
        // A command is named by its file, whose folder is of this computer.
        let program = match (start.command, start.program.rsplit_once('/')) {
            (true, Some((_, file))) => file,
            _ => start.program.as_str(),
        };
        let account = start.account.as_ref();
        let session = start.session.as_ref();
        let label = start.file.label.as_ref();
        drive!(
            self,
            StageStarted {
                run_id: run_id.clone(),
                stage: stage,
                run_number: i64::from(start.run),
                runs_command: start.command,
                program: name(program),
                setting_sources: settings_from,
                start_file: file,
                pool: account.map(|of| of.pool.clone()),
                account: account.map(|of| of.name.clone()),
                account_source: account.map(|of| spelled(&of.from)),
                branch_head: revision_or(Some(&start.head)),
                recorded_item_count: whole(start.made_from),
                deliverable_baseline: counted,
                boom_entry: read_entry(start.file.boom.as_ref()),
                boom_entry_unread_reason: unread,
                instructions: words,
                task_group: group,
                allowed_addressees: start
                    .may_name
                    .iter()
                    .map(|of| of.clone().into())
                    .collect::<Vec<_>>(),
                earlier_conversation: carried,
                session_name: session.and_then(|of| of.name.clone()),
                session_source: session.map(|of| spelled(&of.from).replace('-', "_")),
                label: label.map(|of| of.name.clone()),
                label_source: label.map(|of| spelled(&of.from).replace('-', "_")),
                stream: start.stream,
                program_settings_status: own,
            }
        );
        run_id
    }

    pub fn agent_opened(&mut self, act: &str, index: usize) {
        let (run_id, resume) = (self.run(index), self.resume(index));
        drive!(
            self,
            AgentOpened {
                call_id: act.to_string(),
                run_id: run_id,
                resume_number: resume,
            }
        );
    }

    pub fn prompt_sent(&mut self, index: usize, text: &str, attempt: usize, carried: bool) {
        let (run_id, resume) = (self.run(index), self.resume(index));
        let file = self.hidden(text);
        drive!(
            self,
            PromptSent {
                run_id: run_id,
                resume_number: resume,
                attempt: whole(attempt),
                prompt_file: file,
                conversation_carried: carried,
            }
        );
    }

    pub fn prompt_received(&mut self, index: usize) {
        let (run_id, resume) = (self.run(index), self.resume(index));
        drive!(
            self,
            PromptReceived {
                run_id: run_id,
                resume_number: resume
            }
        );
    }

    /// The agent of the stage at `index` began, its session with an `inbox`
    /// or none; not said for a command's run.
    pub fn agent_started(&mut self, index: usize, inbox: Option<bool>) {
        let (run_id, resume) = (self.run(index), self.resume(index));
        drive!(
            self,
            AgentStarted {
                run_id: run_id,
                resume_number: resume,
                inbox: inbox
            }
        );
    }

    pub fn head_moved(&mut self, index: usize, head: &Revision) {
        let run_id = self.run(index);
        drive!(
            self,
            BranchHeadMoved {
                run_id: run_id,
                branch_head: head.0.clone()
            }
        );
    }

    pub fn dialog_opened(&mut self, index: usize, words: &str) {
        let run_id = self.run(index);
        let file = self.hidden(words);
        drive!(
            self,
            AgentDialogOpened {
                run_id: run_id,
                dialog_file: file
            }
        );
    }

    pub fn dialog_closed(&mut self, index: usize) {
        let run_id = self.run(index);
        drive!(self, AgentDialogClosed { run_id: run_id });
    }

    /// Whether the run at the stage was told as past its limit.
    pub fn limit_told(&self, index: usize) -> bool {
        self.state
            .current_run(index)
            .is_some_and(|run| self.state.limits_told.contains(run))
    }

    pub fn limit_passed(&mut self, index: usize, limit: Seconds) {
        let run_id = self.run(index);
        drive!(
            self,
            StageTimeLimitPassed {
                run_id: run_id,
                limit_seconds: big(limit)
            }
        );
    }

    pub fn stage_stuck(&mut self, index: usize, quiet_since: Seconds, words: Option<&str>) {
        let run_id = self.run(index);
        let words = words.map(|words| self.hidden(words));
        drive!(
            self,
            StageStuck {
                run_id: run_id,
                quiet_since_at: time(quiet_since),
                last_words_file: words,
            }
        );
    }

    pub fn stage_recovered(&mut self, index: usize) {
        let run_id = self.run(index);
        drive!(self, StageRecovered { run_id: run_id });
    }

    pub fn stage_stopped(&mut self, index: usize) {
        let run_id = self.run(index);
        drive!(self, StageStopped { run_id: run_id });
    }

    /// The end `end` of the current run of the stage at `index`, as
    /// `state`, one of the states that end a run. `last_words` are the
    /// agent's at a good end, which closes with them; any other end closes
    /// with its own words. `answers` is how many answers the run took.
    pub fn stage_ended(
        &mut self,
        index: usize,
        state: StageState,
        end: &StageEnd,
        last_words: Option<&str>,
        answers: usize,
    ) {
        let run_id = self.run(index);
        let stage = self.stage_name(index);
        let start = self.state.held.stages[index].start.as_ref();
        let n = start.map_or(0, |start| start.n);
        let before = self
            .state
            .held
            .ends
            .iter()
            .filter(|held| {
                matches!(&held.of, EndOf::Stage { stage: of, start, state, .. }
                    if *of == stage && *start == n && state.ends_a_run())
            })
            .count();
        let outcome = match state {
            StageState::Delivered | StageState::Repeating => v10::Outcome::Delivered,
            StageState::EndedShort => v10::Outcome::EndedShort,
            StageState::Finished => v10::Outcome::Finished,
            StageState::Lost => v10::Outcome::Lost,
            StageState::NeverBegun => v10::Outcome::NeverBegun,
            _ => v10::Outcome::Failed,
        };
        let words = self.text_or(end.words.as_deref().or(last_words));
        let report = end.report.as_deref().map(|text| self.hidden(text));
        let last_words = end.last_words.as_deref().map(|text| self.hidden(text));
        let made = (!end.made.is_empty()).then(|| {
            let text = serde_json::to_string(&end.made).unwrap_or_default();
            self.hidden(&text)
        });
        let output = end.ran.as_ref().map(|ran| self.hidden(&ran.output));
        let missing = end.unsettled.as_ref().map(|of| {
            let of = difference(of);
            v10::SettingsDifferenceOrNoneInner {
                differing_variables: of.differing_variables,
                missing_variables: of.missing_variables,
                actual_mode: of.actual_mode,
                process_differs: of.process_differs,
                program_differs: of.program_differs,
                session_differs: of.session_differs,
            }
        });
        let group = end.group.as_ref().map(|of| v10::TaskGroupOrNoneInner {
            index: whole(of.index).into(),
            written_number: of.number.clone().into(),
            task_count: whole(of.tasks.len()).into(),
        });
        drive!(
            self,
            StageEnded {
                runs_again: state == StageState::Repeating,
                run_id: run_id,
                stage: stage,
                end_number: whole(before + 1),
                outcome: outcome,
                branch_head: revision_or(end.head.as_ref()),
                report_file: report,
                closing_message: words,
                stop_short_reason: end.needs.map(|needs| spelled(&needs)),
                addressee: end.addressee.clone(),
                last_words_file: last_words,
                undelivered_commits: end
                    .commits
                    .iter()
                    .map(|of| of.0.clone().into())
                    .collect::<Vec<_>>(),
                undelivered_commit_count: i64::from(end.commit_count),
                recorded_items_file: made,
                task_group: group,
                exit_code: end.ran.as_ref().and_then(|ran| ran.exit).map(i64::from),
                output_file: output,
                settings_difference: missing,
                answer_count: whole(answers),
                claims_origin_without_review: end.no_round_on.clone(),
            }
        );
    }

    pub fn settings_differed(&mut self, index: usize, of: &Unsettled) {
        let run_id = self.run(index);
        drive!(
            self,
            StartSettingsDiffered {
                run_id: run_id,
                settings_difference: difference(of)
            }
        );
    }

    pub fn carry_failed(&mut self, index: usize, start: u32, words: &str) {
        let Some(run_id) = self.state.run_id(index, start).map(str::to_string) else {
            return;
        };
        let words = self.text(words);
        drive!(
            self,
            ConversationCarryFailed {
                run_id: run_id,
                reason: words
            }
        );
    }

    pub fn account_changed(&mut self, pool: &str, of: &AccountMove) {
        let MoveOn::Stage { stage } = &of.on;
        drive!(
            self,
            AccountChanged {
                stage: Some(stage.clone()),
                pool: pool.to_string(),
                from_account: of.from.clone(),
                to_account: of.to.clone(),
                reason: enumed::<v10::AccountWhy>(&of.why),
                conversation_carried: of.carried,
                usage_window: of.window.clone(),
                account_full_until_at: time_or(of.until),
            }
        );
    }

    // A session after its run's end.

    pub fn kept_open(&mut self, index: usize, until: Seconds) {
        let run_id = self.run(index);
        drive!(
            self,
            SessionKeptOpen {
                run_id: run_id,
                until_at: time(until)
            }
        );
    }

    pub fn session_idled(&mut self, index: usize, since: Seconds) {
        let run_id = self.run(index);
        drive!(
            self,
            SessionWentIdle {
                run_id: run_id,
                quiet_since_at: time(since)
            }
        );
    }

    pub fn session_closed(&mut self, index: usize, by: ClosedBy, why: Option<HibernatedBy>) {
        let run_id = self.run(index);
        drive!(
            self,
            SessionClosed {
                run_id: run_id,
                reason: enumed::<v10::ClosedBy>(&by),
                hibernation_reason: why.map(|why| spelled(&enumed::<v10::HibernatedBy>(&why))),
            }
        );
    }

    pub fn hibernated(&mut self, index: usize, why: HibernatedBy) {
        let run_id = self.run(index);
        drive!(
            self,
            SessionHibernated {
                run_id: run_id,
                reason: enumed::<v10::HibernatedBy>(&why)
            }
        );
    }

    pub fn resumed(&mut self, index: usize, by: ResumedBy, made: &ResumeFile) {
        let (run_id, resume) = (self.run(index), self.resume(index) + 1);
        let file = self.hidden(&serde_json::to_string(made).unwrap_or_default());
        drive!(
            self,
            SessionResumed {
                run_id: run_id,
                resume_number: resume,
                resumed_by: enumed::<v10::ResumedBy>(&by),
                start_file: file,
            }
        );
    }

    // Questions and answers.

    /// Asks the question `id`: of a stage, of a `region` of the statechart in
    /// a state, or of the whole place. It names who answers where its
    /// addressee does, a role or an agent. One asked as a `set` has its words
    /// beside it, for whoever knows only the text.
    #[allow(clippy::too_many_arguments)]
    pub fn asked(
        &mut self,
        id: &str,
        key: &str,
        stage: Option<String>,
        region: Option<v10::RegionStateOrNoneInner>,
        words: Option<&str>,
        addressee: Option<String>,
        moves: Vec<v10::Move>,
        set: Option<&QuestionSet>,
    ) {
        let words = self.text_or(words);
        drive!(
            self,
            QuestionAsked {
                question_id: id.to_string(),
                question_key: key.to_string(),
                stage: stage,
                region_state: region,
                question_text: words,
                addressee: addressee,
                allowed_moves: moves,
                question_set: set.map(v10::Set::from),
            }
        );
    }

    pub fn answered(&mut self, question: &str, answer: AnswerFacts, waits: &[Work]) {
        let words = self.answer_words(&answer.words);
        drive!(
            self,
            QuestionAnswered {
                question_id: question.to_string(),
                answer_text: words,
                prerequisites: waits.iter().map(work).collect::<Vec<_>>(),
                answered_by: answer.by.filter(|by| by != UNNAMED),
                answers: answer.answers.as_ref().map(v10::Answers::from),
            }
        );
    }

    /// The answer that the run of the stage at `index` took for its end
    /// `of`, with what its agent is counted from where it took the answer in
    /// its session.
    pub fn answer_taken(
        &mut self,
        index: usize,
        of: &EndOf,
        answer: &AnswerHeld,
        ask: Option<&Ask>,
    ) {
        let key = answer.key.as_ref().map(ToString::to_string);
        let question = self.question(&of.end_key().to_string());
        let run_id = self.run(index);
        let n = self.state.held.stages[index]
            .start
            .as_ref()
            .map_or(1, |start| start.n.max(1));
        let words = self.answer_words(&answer.words);
        let typed = answer.typed.as_ref().map(|typed| self.typed(typed));
        let act = match answer.act {
            Act::Retry => v10::AnswerAct::Retry,
            _ => v10::AnswerAct::Message,
        };
        let counted = ask.map(|ask| {
            self.counted(&Counted {
                start: n,
                at: ask.at,
                head: ask.head.clone(),
                made_from: ask.made_from,
                boom: ask.boom.clone(),
            })
        });
        drive!(
            self,
            AnswerReceived {
                question_id: question,
                run_id: run_id,
                delivery_method: act,
                end_key: key,
                answer_text: words,
                prerequisites: Vec::<v10::Work>::new(),
                answered_by: answer.by.clone(),
                answers: answer.answers.as_ref().map(v10::Answers::from),
                typed: typed,
                sent_at: time_or(answer.session.as_ref().map(|session| session.sent_at)),
                deliverable_baseline: counted,
            }
        );
    }

    /// What a person asked back, as `answer` holds it, on the question that
    /// the run ended `of` with. The question ends with no answer
    /// (a-question-has-one-form-in-each-store-and-on-each-page).
    pub fn asked_back(&mut self, of: &EndOf, answer: &AnswerHeld) {
        let question = self.question(&of.end_key().to_string());
        let words = self.answer_words(&answer.words);
        let picked = answer.answers.clone().unwrap_or_else(Answers::none);
        drive!(
            self,
            QuestionAskedBack {
                question_id: question,
                words: words,
                picked: v10::Answers::from(&picked),
                asked_by: answer.by.clone(),
            }
        );
    }

    /// Where an answer was typed, its prompts cleaned: nobody looked at them
    /// before they were typed.
    fn typed(&mut self, typed: &TypedHeld) -> v10::TypedAnswer {
        let prompts = typed.prompts.iter().map(|prompt| v10::TypedPrompt {
            text: self.text(&prompt.words),
            typed_at: time(prompt.at).into(),
        });
        v10::TypedAnswer {
            prompts: prompts.collect(),
            host: typed.host.clone().into(),
        }
    }

    /// The id of the question `key`, as it was asked, or as it would be.
    fn question(&self, key: &str) -> String {
        match self.state.questions.get(key) {
            Some(question) => question.id.clone(),
            None => crate::drive::question_id_of(&self.state.id, key, self.given.now),
        }
    }

    pub fn move_claimed(&mut self, made: &str, taken: bool) {
        drive!(
            self,
            MoveClaimed {
                move_id: made.to_string(),
                is_applied: taken
            }
        );
    }

    pub fn move_taken(&mut self, made: &str) {
        drive!(
            self,
            MoveApplied {
                move_id: made.to_string()
            }
        );
    }

    /// The answer of the member's move `made`. One done in the turn that
    /// takes the move says first that it was taken.
    pub fn move_answered(&mut self, made: &str, answer: &MoveAnswerFacts) {
        if answer.done {
            let mut claims = self.state.held.done_moves.iter();
            match claims.find(|done| done.id == made).map(|done| done.taken) {
                None => self.move_claimed(made, true),
                Some(false) => self.move_taken(made),
                Some(true) => {}
            }
        }
        let lease = self.lease_facts();
        self.write(answer.event(&self.state.id, lease.as_ref(), made));
    }

    /// The question `question` waits on `words` now
    /// (each-wait-of-a-place-on-its-caller-is-one-question).
    pub fn question_words_changed(&mut self, question: &str, words: &str) {
        let lease = self.lease_facts();
        let at = rfc3339_of(self.given.now);
        let place = &self.state.id;
        let event =
            flume_events::question_words_changed(place, lease.as_ref(), question, words, &at);
        self.write(event);
    }

    /// The lease that the place runs under, as an event of version 1 names it.
    fn lease_facts(&self) -> Option<LeaseFacts> {
        self.state.lease.as_ref().map(|lease| LeaseFacts {
            launch: lease.launch.clone(),
            number: lease.number,
        })
    }

    // What a caller asked.

    /// What a caller asked, as its event says it.
    pub fn caller_asked(&mut self, ask: &CallerAsk) {
        match ask {
            CallerAsk::Retry {
                stage,
                words,
                by,
                forced,
            } => {
                let target = match stage {
                    Some(_) => v10::RetryTarget::Stage,
                    None => v10::RetryTarget::Submission,
                };
                let named = stage.map(|index| self.stage_name(index));
                self.retry_asked(
                    target,
                    named.as_deref(),
                    words.as_deref(),
                    by.clone(),
                    *forced,
                );
            }
            CallerAsk::Stop { stage, by, forced } => self.stop_asked(*stage, by.clone(), *forced),
            CallerAsk::Finish {
                stage,
                words,
                by,
                forced,
                close,
                head,
            } => {
                // The word holds for the head that the run stands at, so that
                // is said first.
                let word = crate::machine::asks::runs::waits_for_word(&self.state.held);
                let stands = stage.filter(|_| close.is_none()).or(word);
                let at = stands.and_then(|index| self.state.held.stages[index].start.as_ref());
                let moved = head
                    .as_ref()
                    .filter(|head| at.is_some_and(|at| at.last_head != **head));
                if let Some((index, head)) = stands.zip(moved) {
                    self.head_moved(index, head);
                }
                self.finish_asked(*stage, words.as_deref(), by.clone(), *forced, *close);
            }
            CallerAsk::Begins(act) => {
                // One of an earlier run of flume host, or whose end the store
                // refused: nobody runs it any more.
                let named = match act {
                    PlaceAct::Setup => "run_setup",
                    PlaceAct::Remove => "remove_worktree",
                    PlaceAct::Withdraw => "withdraw",
                };
                while let Some(open) = self.state.open_act(named, None) {
                    let (open, words) = (open.id.clone(), "nobody was left to say how it ended");
                    self.act_ended(&open, v10::CallOutcome::Failed, Some(words));
                }
                self.place_act(*act);
            }
            // What the turn holds of it says how it ended.
            CallerAsk::Ended(_)
            | CallerAsk::LastWords { .. }
            | CallerAsk::NoRecord(_)
            | CallerAsk::BranchKept(_)
            | CallerAsk::SentBack { .. }
            | CallerAsk::EarlierSent { .. }
            | CallerAsk::Entries(_) => {}
            CallerAsk::MoveAnswered { id, answer } => self.move_answered(id, answer),
            CallerAsk::ControlAnswered { id, answer } => self.write(answer.event(id)),
            CallerAsk::MergeStatus {
                launch,
                request_number,
                status,
            } => self.write(status.event(launch, *request_number)),
        }
    }

    pub fn retry_asked(
        &mut self,
        target: v10::RetryTarget,
        stage: Option<&str>,
        words: Option<&str>,
        by: Option<String>,
        forced: bool,
    ) {
        let words = self.text_or(words);
        drive!(
            self,
            RetryRequested {
                retry_target: target,
                stage: stage.map(str::to_string),
                instructions: words,
                prerequisites: Vec::<v10::Work>::new(),
                requested_by: by,
                forced: forced,
            }
        );
    }

    pub fn stop_asked(&mut self, index: Option<usize>, by: Option<String>, forced: bool) {
        let run_id = index.and_then(|index| self.state.current_run(index).map(str::to_string));
        drive!(
            self,
            StopRequested {
                run_id: run_id,
                requested_by: by,
                forced: forced,
            }
        );
    }

    pub fn finish_asked(
        &mut self,
        index: Option<usize>,
        words: Option<&str>,
        by: Option<String>,
        forced: bool,
        close: Option<CloseFacts>,
    ) {
        let run_id = index.and_then(|index| self.state.current_run(index).map(str::to_string));
        let words = self.text_or(words);
        let close = close.map(|close| v10::FinishRequestedClose {
            runs_later_stages: close.runs_later_stages.into(),
            boom_entry: close.boom_entry,
        });
        drive!(
            self,
            FinishRequested {
                run_id: run_id,
                instructions: words,
                requested_by: by,
                forced: forced,
                close: close,
            }
        );
    }

    // Merges and fixes.

    pub fn submission_asked(&mut self) {
        drive!(self, WorkBecameReadyToSubmit {});
    }

    pub fn submission_queued(
        &mut self,
        act: &str,
        submission: u32,
        entry: Option<String>,
        request: Option<String>,
        before: Option<String>,
    ) {
        drive!(
            self,
            SubmissionQueued {
                call_id: act.to_string(),
                submission_number: i64::from(submission),
                merge_queue_number: entry,
                queue_request_id: request,
                previous_merge_queue_number: before,
            }
        );
    }

    pub fn submission_blocked(&mut self, words: &str) {
        let words = self.text(words);
        drive!(self, SubmissionBlocked { reason: words });
    }

    pub fn landing_refused(&mut self, of: v10::LandingOf, words: &str) {
        let words = self.text(words);
        drive!(
            self,
            LandingRefused {
                refused_operation: of,
                reason: words
            }
        );
    }

    pub fn submission_ended(
        &mut self,
        submission: u32,
        verdict: &Verdict,
        onto: Option<&Revision>,
        with: &[Contester],
    ) {
        let of = ending(verdict);
        let words = self.text_or(of.words.as_deref());
        let files = self.lines(&of.files);
        drive!(
            self,
            SubmissionEnded {
                submission_number: i64::from(submission),
                outcome: of.outcome,
                base_revision: revision_or(onto),
                landed_revision: of.commit,
                merge_queue_message: words,
                conflicting_paths_file: files,
                conflicting_submissions: entries(with),
                worktree_removed: of.place_removed,
                branch_removed: of.branch_removed,
            }
        );
    }

    /// The end of the earlier submission `submission`, of which the merge
    /// queue holds no record any more.
    pub fn submission_unrecorded(&mut self, submission: u32) {
        drive!(
            self,
            SubmissionEnded {
                submission_number: i64::from(submission),
                outcome: v10::Verdict::NoRecord,
                base_revision: None,
                landed_revision: None,
                merge_queue_message: None,
                conflicting_paths_file: None,
                conflicting_submissions: Vec::<v10::Entry>::new(),
                worktree_removed: false,
                branch_removed: false,
            }
        );
    }

    pub fn take_queued(
        &mut self,
        act: &str,
        take: u32,
        entry: Option<String>,
        request: Option<String>,
        before: Option<String>,
        revision: Option<&Revision>,
    ) {
        drive!(
            self,
            BaseMergeQueued {
                call_id: act.to_string(),
                base_merge_number: i64::from(take),
                merge_queue_number: entry,
                queue_request_id: request,
                previous_merge_queue_number: before,
                base_revision: revision_or(revision),
            }
        );
    }

    pub fn take_ended(
        &mut self,
        take: u32,
        verdict: &Verdict,
        onto: Option<&Revision>,
        with: &[Contester],
        branch: Option<&Revision>,
    ) {
        let of = ending(verdict);
        let unrecorded = of.words.as_deref() == Some(super::asks::merges::GONE);
        let words = of.words.filter(|_| !unrecorded);
        let words = self.text_or(words.as_deref());
        let files = self.lines(&of.files);
        let outcome = match unrecorded {
            true => v10::Verdict::NoRecord,
            false => of.outcome,
        };
        drive!(
            self,
            BaseMergeEnded {
                branch_head: revision_or(branch),
                base_merge_number: i64::from(take),
                outcome: outcome,
                base_revision: revision_or(onto),
                landed_revision: of.commit,
                merge_queue_message: words,
                conflicting_paths_file: files,
                conflicting_submissions: entries(with),
            }
        );
    }

    /// The forecast that a look read. One that could not be read is no
    /// event: the next look reads it again.
    pub fn forecast(&mut self, forecast: &Forecast) {
        let (head, onto, result, files, with, words) = match forecast {
            Forecast::Clear { head, onto } => {
                (head, onto, v10::Forecast::Clear, vec![], vec![], None)
            }
            Forecast::Conflict {
                head,
                onto,
                files,
                words,
                entries,
                ..
            } => (
                head,
                onto,
                v10::Forecast::Conflict,
                files.clone(),
                entries.clone(),
                Some(words.clone()),
            ),
            Forecast::CouldNotRead { .. } => return,
        };
        let files = self.lines(&files);
        let words = self.text_or(words.as_deref());
        drive!(
            self,
            MergeForecastChanged {
                branch_head: head.0.clone(),
                base_revision: onto.0.clone(),
                forecast: result,
                conflicting_paths_file: files,
                conflicting_submissions: entries(&with),
                merge_queue_message: words,
            }
        );
    }

    pub fn fix_launched(&mut self, fix: &BaseFix) {
        let id = fix_place(&self.state.id, fix.number);
        drive!(
            self,
            FixLaunched {
                fix_number: i64::from(fix.number),
                fix_place_name: fix.name.clone(),
                fix_place_id: id,
                fix_cause: fix_cause(&fix.cause),
                base_revision: revision_or(fix.onto.as_ref()),
            }
        );
    }

    pub fn fix_ended(&mut self, fix: u32, ended: &FixEnded) {
        let (outcome, commit, words) = match ended {
            FixEnded::Live => return,
            FixEnded::Landed { commit } => (v10::FixOutcome::Landed, Some(commit), None),
            FixEnded::Dropped => (v10::FixOutcome::Dropped, None, None),
            FixEnded::Refused { reason } => (v10::FixOutcome::Refused, None, Some(reason)),
        };
        let words = self.text_or(words.map(String::as_str));
        drive!(
            self,
            FixEnded {
                fix_number: i64::from(fix),
                outcome: outcome,
                landed_revision: revision_or(commit),
                reason: words,
            }
        );
    }

    pub fn role_wake_failed(&mut self, role: &str, why: &str) {
        let words = self.text(why);
        drive!(
            self,
            RoleWakeFailed {
                role: role.to_string(),
                reason: words
            }
        );
    }

    pub fn role_wake_over(&mut self, role: &str) {
        drive!(
            self,
            RoleWakeFailureEnded {
                role: role.to_string()
            }
        );
    }

    // What is so on this computer alone.

    pub fn registered(&mut self, place: &PlaceId, repository: &str, location: &str) {
        let drive = self.state.held.place.drive.clone();
        local!(
            self,
            PlaceRegistered {
                drive_id: drive,
                location_path: location.to_string(),
                path: place.0.clone(),
                repository_path: repository.to_string(),
            }
        );
    }

    /// This computer lets go of the place.
    pub fn unregistered(&mut self) {
        local!(self, PlaceUnregistered {});
    }

    pub fn checkout_registered(&mut self, checkout: usize, repository: &str, folder: &str) {
        local!(
            self,
            CheckoutRegistered {
                checkout: whole(checkout),
                folder_path: format!("{}/{folder}", self.state.held.place.location),
                repository_path: repository.to_string(),
            }
        );
    }

    pub fn clues_shown(&mut self, clues: &str) {
        let clues = clean(clues, &self.given.known).words;
        local!(self, CluesShown { clues: clues });
    }

    pub fn terminal_used(&mut self, terminal: &str) {
        local!(
            self,
            TerminalUsed {
                terminal: terminal.to_string()
            }
        );
    }

    pub fn agent_registered(
        &mut self,
        index: usize,
        secret: &Secret,
        terminal: Option<&str>,
        printed: Option<&str>,
    ) {
        let (run_id, resume) = (self.run(index), self.resume(index));
        let secret_file = self.hidden(&secret.0);
        let printed = printed.map(|printed| self.hidden(printed));
        local!(
            self,
            AgentRegistered {
                printed_file: printed,
                resume: resume,
                run_id: run_id,
                secret_file: secret_file,
                terminal: terminal.map(str::to_string),
            }
        );
    }

    pub fn record_found(&mut self, index: usize, record: &str) {
        let (run_id, resume) = (self.run(index), self.resume(index));
        local!(
            self,
            AgentRecordFound {
                record_path: record.to_string(),
                resume: resume,
                run_id: run_id,
            }
        );
    }

    pub fn session_named(&mut self, index: usize) {
        let (run_id, resume) = (self.run(index), self.resume(index));
        local!(
            self,
            SessionNamed {
                resume: resume,
                run_id: run_id
            }
        );
    }

    pub fn tracking_started(&mut self, hold: &HoldHeld) {
        let of = &hold.identity;
        let Some(run_id) = self.run_of(of) else {
            return;
        };
        let resume = i64::from(of.resume);
        let secret_file = self.hidden(&hold.secret.0);
        local!(
            self,
            ProcessTrackingStarted {
                resume: resume,
                run_id: run_id,
                scope: hold.scope.clone(),
                secret_file: secret_file,
                unscoped_words: hold.unscoped.clone(),
            }
        );
    }

    /// The id of the run that `identity` names.
    fn run_of(&self, identity: &Identity) -> Option<String> {
        let mut stages = self.state.held.stages.iter();
        let index = stages.position(|stage| stage.name == identity.stage)?;
        self.state.run_id(index, identity.start).map(str::to_string)
    }

    /// The end of the hold of `identity`'s processes.
    pub fn tracking_ended(&mut self, identity: &Identity) {
        let Some(run_id) = self.run_of(identity) else {
            return;
        };
        local!(
            self,
            ProcessTrackingEnded {
                resume: i64::from(identity.resume),
                run_id: run_id,
            }
        );
    }

    /// What a look read of the agent of the stage at `index`, written only
    /// where it differs from what the last look left.
    pub fn agent_read(&mut self, index: usize, read: &StartHeld) {
        let looked = self.state.looked(index);
        if looked == Look::of(read, &looked, self.given.now) {
            return;
        }
        let exited = read.observed.as_ref().and_then(|observed| {
            let Observation::Exited { exit } = &observed.observation else {
                return None;
            };
            Some(host::v1::ExitOrNoneInner {
                at: time(observed.at).into(),
                code: match exit {
                    Exit::Code { code } => u32::try_from(*code).ok().map(i64::from),
                    _ => None,
                }
                .into(),
                kind: enumed::<host::v1::ExitKind>(&exit_kind(exit)),
                signal: None.into(),
            })
        });
        let (run_id, resume) = (self.run(index), self.resume(index));
        let unanswered = read
            .unanswered
            .as_ref()
            .map(|_| time(looked.unanswered.unwrap_or(self.given.now)));
        local!(
            self,
            AgentRead {
                asking_since_at: time_or(read.asking_since),
                ended_quiet_at: time_or(read.ended_quiet_at),
                exited: exited,
                outlives_since_at: time_or(read.outlives_since),
                own_work_since_at: time_or(read.own_work_since),
                quiet_since_at: time_or(read.first_quiet),
                resume: resume,
                run_id: run_id,
                unanswered_since_at: unanswered,
                unread_since_at: time_or(read.unread_since),
                waiting_since_at: time_or(read.waiting_read.as_ref().map(|read| read.since)),
            }
        );
    }

    /// Reads again what the place waits on its caller for, as its stages
    /// and its submission stand now.
    pub fn reads_waiting(&mut self) {
        self.state.read_waiting();
    }

    pub fn conversation_processes(
        &mut self,
        index: usize,
        live: &[LiveProcess],
        unread: Option<&str>,
    ) {
        let process = |of: &LiveProcess| host::v1::Process {
            pid: i64::from(of.pid).into(),
            started_at: time(of.started).into(),
        };
        let stage = self.stage_name(index);
        local!(
            self,
            ConversationProcessesRead {
                processes: live.iter().map(process).collect::<Vec<_>>(),
                stage: stage,
                unread_words: unread.map(str::to_string),
            }
        );
    }

    pub fn screen_read(&mut self, index: usize, screen: &str) {
        let run_id = self.run(index);
        let file = self.hidden(screen);
        let end = self.state.newest_end(index);
        local!(
            self,
            ScreenRead {
                run_id: run_id,
                end: end,
                screen_file: file
            }
        );
    }

    pub fn agent_left(&mut self, index: usize) {
        let (run_id, end) = (self.run(index), self.state.newest_end(index));
        local!(
            self,
            AgentLeft {
                end: end,
                run_id: run_id,
            }
        );
    }
}

/// Boom's entry where it was read.
fn read_entry(of: Option<&BoomEntry>) -> Option<i64> {
    match of {
        Some(BoomEntry::Read { entry }) => Some(big(*entry)),
        _ => None,
    }
}

/// Why Boom's entry could not be read, where it could not.
fn unread_entry(of: Option<&BoomEntry>) -> Option<&str> {
    match of {
        Some(BoomEntry::Unread { reason }) => Some(reason),
        _ => None,
    }
}

/// How a program ended, in the host's store's word.
fn exit_kind(exit: &Exit) -> &'static str {
    match exit {
        Exit::Code { .. } => "code",
        Exit::Ended => "ended",
        Exit::Gone => "gone",
        Exit::Lapsed => "lapsed",
        Exit::NeverOpened => "never_opened",
        Exit::NeverRenewed => "never_renewed",
        Exit::Rebooted => "rebooted",
    }
}
