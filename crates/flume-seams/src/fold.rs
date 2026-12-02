//! A place's state built from its events: [`HeldState::of`], the fold of a
//! place's events from none, and [`HeldState::apply`], the one meaning of
//! each event in Rust
//! (each-place-is-a-state-machine-built-from-its-events). The fold reads no
//! clock and no seam: every time it sets is its event's own `at`.
//!
//! Each event of a place holds its own facts alone, and [`crate::meaning`]
//! gives, by its name, the steps it takes on the place's state. A request
//! is kept by its id, a side effect is open from its `EffectBegun` until
//! its outcome, and the launch's request makes the place.

use crate::{
    ChartHeld, Effect, HeldState, Hold, OpenEffect, Phase, PlaceRecord, Readiness, Seconds,
    StageHeld, StageState, SubmissionHeld, TraceHeld,
};
use crate::{EndOf, Event, Forecast, ForecastHeld, Kept, MaterialSlot, StageEnd, Verdict};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

/// A moment in RFC 3339 in UTC, as an event's `at` writes it, from seconds
/// since the epoch.
pub fn rfc3339(at: Seconds) -> String {
    let at = i64::try_from(at).unwrap_or(i64::MAX);
    chrono::DateTime::from_timestamp(at, 0)
        .unwrap_or_default()
        .format("%Y-%m-%dT%H:%M:%SZ")
        .to_string()
}

/// Seconds since the epoch of a moment in RFC 3339; none where it is no
/// such moment, or before the epoch.
pub fn seconds_at(at: &str) -> Option<Seconds> {
    let moment = chrono::DateTime::parse_from_rfc3339(at).ok()?;
    Seconds::try_from(moment.timestamp()).ok()
}

/// The event `name` of the place whose id in flume's store is `place`, at
/// `at`, under no lease, with its own facts `fields`, each of flume's enums
/// among them in version 1's form ([`crate::forms`]); or why its JSON is
/// no such event.
pub fn place_event(
    name: &str,
    place: &str,
    at: Seconds,
    fields: serde_json::Map<String, Value>,
) -> Result<Event, String> {
    let mut json = fields;
    // Each of flume's enums the event holds, in version 1's form.
    for (key, value) in json.iter_mut() {
        crate::forms::to_event(name, key, value);
    }
    json.insert("place".into(), Value::String(place.to_string()));
    json.insert("lease".into(), Value::Null);
    json.insert("at".into(), Value::String(rfc3339(at)));
    Event::read(name, Value::Object(json))
}

/// What a launch's request names of the place.
#[derive(Deserialize)]
struct LaunchAsked {
    request: String,
    by: String,
    record: PlaceRecord,
    priority: i64,
    stall_after: Seconds,
    #[serde(default)]
    role: Option<String>,
    #[serde(default)]
    trace: Option<TraceHeld>,
    #[serde(default)]
    holds: Vec<Hold>,
    #[serde(default)]
    before: Option<String>,
    #[serde(default)]
    chart: Option<ChartHeld>,
}

/// The fields of an event that the fold reads beside its parts.
#[derive(Deserialize)]
struct Head {
    at: String,
    #[serde(default)]
    request: Option<String>,
    #[serde(default)]
    effect: Option<Value>,
}

/// Whether the event `name` is a side effect's outcome, which names its
/// effect's key and closes it: the one list the fold and each drive
/// store's profile read.
pub fn is_outcome(name: &str) -> bool {
    matches!(
        name,
        "v1.PlaceMade"
            | "v1.ReadinessRan"
            | "v1.AgentStarted"
            | "v1.AgentClosed"
            | "v1.WordsHanded"
            | "v1.Submitted"
            | "v1.OutcomeConfirmed"
            | "v1.FixLaunched"
            | "v1.CluesShown"
            | "v1.PromptSent"
            | "v1.TrustAnswered"
            | "v1.BranchOpened"
            | "v1.BranchClosed"
            | "v1.TidyEnded"
            | "v1.PlaceRemoved"
            | "v1.BatchHanded"
            | "v1.EffectFailed"
            | "v1.AgentNotOpened"
            | "v1.FixRefused"
    )
}

/// A place's fold kept between reads: the state after the events it took,
/// one at a time, as [`HeldState::of`] folds them all.
#[derive(Clone, Debug, Default)]
pub struct Folded {
    state: Option<HeldState>,
    launched: bool,
    taken: usize,
}

impl Folded {
    /// Takes `event`, the next of the place's events.
    pub fn take(&mut self, event: &Event) {
        self.state = HeldState::after(self.state.take(), event, &mut self.launched);
        self.taken += 1;
    }

    /// How many of the place's events it took.
    pub fn taken(&self) -> usize {
        self.taken
    }

    /// The place's state after the events it took.
    pub fn state(&self) -> Option<&HeldState> {
        self.state.as_ref()
    }
}

impl HeldState {
    /// Each material the place's state names, in turn: its launch's, its
    /// checkouts', each start's and each end's, its sessions', its fixes'
    /// and its statechart's template.
    pub fn each_material(&mut self, visit: &mut dyn FnMut(&mut dyn MaterialSlot)) {
        fn end(end: &mut StageEnd, visit: &mut dyn FnMut(&mut dyn MaterialSlot)) {
            if let Some(report) = &mut end.report {
                visit(report);
            }
            if let Some(words) = &mut end.last_words {
                visit(words);
            }
            if let Some(screen) = &mut end.screen {
                visit(screen);
            }
            visit(&mut end.made);
            if let Some(group) = &mut end.group {
                visit(group);
            }
        }
        visit(&mut self.place.materials);
        if let Some(fix_of) = &mut self.place.fix_of {
            visit(&mut fix_of.place);
        }
        for checkout in &mut self.place.checkouts {
            visit(&mut checkout.repository);
            visit(&mut checkout.binding);
        }
        for stage in &mut self.stages {
            if let Some(start) = &mut stage.start {
                visit(&mut start.secret);
                visit(&mut start.settings);
                visit(&mut start.from);
                visit(&mut start.prompt.text);
                if let Some(printed) = &mut start.printed {
                    visit(printed);
                }
                if let Some(group) = &mut start.group {
                    visit(group);
                }
                if let Some(own) = &mut start.own {
                    visit(own);
                }
            }
            if let Some(stage_end) = &mut stage.end {
                end(stage_end, visit);
            }
            if let Some(session) = &mut stage.session {
                if let Some(file) = &mut session.file {
                    visit(file);
                }
                visit(&mut session.declared);
            }
        }
        for held in &mut self.ends {
            match &mut held.of {
                EndOf::Stage { end: stage_end, .. } => end(stage_end, visit),
                EndOf::Submission {
                    verdict: Verdict::Conflict { files, .. },
                    ..
                } => visit(files),
                _ => {}
            }
        }
        if let Some(Verdict::Conflict { files, .. }) = &mut self.submission.verdict {
            visit(files);
        }
        if let Some(ForecastHeld {
            forecast: Forecast::Conflict { files, .. },
            ..
        }) = &mut self.forecast
        {
            visit(files);
        }
        if let Phase::Over {
            kept: Some(Kept::Holds { holds }),
            ..
        } = &mut self.phase
        {
            visit(holds);
        }
        for fix in &mut self.fixes {
            visit(&mut fix.place);
        }
        if let Some(chart) = &mut self.chart {
            visit(&mut chart.template);
        }
    }
}

impl HeldState {
    /// The state a place's events give, in order, from none: none where
    /// they hold no launch's request, or the place was removed.
    pub fn of<'a>(events: impl IntoIterator<Item = &'a Event>) -> Option<HeldState> {
        let mut folded = Folded::default();
        for event in events {
            folded.take(event);
        }
        folded.state
    }

    /// The state after `event`, from `state`: a launch's request makes the
    /// place where none was launched, a removal ends it, and every other
    /// event of a place is applied to it.
    fn after(state: Option<HeldState>, event: &Event, launched: &mut bool) -> Option<HeldState> {
        match (state, event) {
            (None, Event::LaunchAsked(_)) if !*launched => {
                *launched = true;
                HeldState::launched(event)
            }
            (Some(_), Event::PlaceRemoved(_)) => None,
            (Some(mut held), _) => {
                held.apply(event);
                Some(held)
            }
            (None, _) => None,
        }
    }

    /// The state a launch's request makes: the place making, by the command
    /// named, with its record, its priority, its bound on a stall and its
    /// role, each stage of its kind not reached, then each part the request
    /// sets.
    pub fn launched(event: &Event) -> Option<HeldState> {
        let Event::LaunchAsked(_) = event else {
            return None;
        };
        let mut json = event.json();
        crate::forms::event_to_held(event.name(), &mut json);
        let asked: LaunchAsked = serde_json::from_value(json).ok()?;
        let head: Head = serde_json::from_value(event.json()).ok()?;
        seconds_at(&head.at)?;
        let stages = asked
            .record
            .kind
            .stages
            .iter()
            .map(|name| StageHeld::not_reached(name))
            .collect();
        let held = HeldState {
            place: asked.record,
            phase: Phase::Making { by: asked.by },
            readiness: Readiness::default(),
            stages,
            current: None,
            submission: SubmissionHeld {
                before: asked.before,
                ..SubmissionHeld::default()
            },
            failures: vec![],
            priority: asked.priority,
            shown: None,
            ends: vec![],
            role: asked.role,
            holds: asked.holds,
            waiting: None,
            stall_after: asked.stall_after,
            unwoken: BTreeMap::new(),
            moves: vec![],
            unsettled: vec![],
            uncarried: vec![],
            terminals: vec![],
            forecast: None,
            fixes: vec![],
            trace: asked.trace,
            waits: vec![],
            chart: asked.chart,
            effects: BTreeMap::new(),
            requests: BTreeMap::from([(asked.request, event.name().to_string())]),
            asked: vec![],
        };
        Some(held)
    }

    /// Applies `event`, one event of this place after its launch, as the
    /// one meaning of it: a second launch's request, a request whose id the
    /// place holds, a side effect begun whose key is open and an outcome
    /// whose key is not change nothing; a request is kept by its id, an
    /// effect opened by its `EffectBegun` and closed by its outcome, an end
    /// recorded by its key, and each other part takes the steps the
    /// event's meaning gives. An
    /// event of another place, an offer, a lease or a live control changes
    /// nothing.
    pub fn apply(&mut self, event: &Event) {
        let name = event.name();
        if matches!(event, Event::LaunchAsked(_) | Event::PlaceRemoved(_))
            || event.place().is_none()
        {
            return;
        }
        let Ok(head) = serde_json::from_value::<Head>(event.json()) else {
            return;
        };
        let Some(at) = seconds_at(&head.at) else {
            return;
        };
        if let Some(request) = &head.request {
            if self.requests.contains_key(request) {
                return;
            }
            self.requests.insert(request.clone(), name.to_string());
        }
        match (name, &head.effect) {
            ("v1.EffectBegun", Some(effect)) => {
                let Ok(effect) = serde_json::from_value::<Effect>(effect.clone()) else {
                    return;
                };
                if self.effects.contains_key(&effect.key) {
                    return;
                }
                self.effects.insert(
                    effect.key,
                    OpenEffect {
                        act: effect.act,
                        begun: at,
                    },
                );
            }
            (name, Some(Value::String(key)))
                if is_outcome(name) && !self.effects.contains_key(key) =>
            {
                return;
            }
            (name, Some(Value::String(key))) if is_outcome(name) => {
                self.effects.remove(key);
            }
            _ => {}
        }
        self.take(&crate::meaning(event, at), at);
    }

    /// Whether the fold reads `event` whole: its head and its parts as
    /// flume's types read them; or why not, so an event whose meaning the
    /// fold would miss is never committed.
    pub fn reads(event: &Event) -> Result<(), String> {
        if event.place().is_none() {
            return Ok(());
        }
        serde_json::from_value::<Head>(event.json())
            .map_err(|error| format!("{} cannot be read by the fold: {error}", event.name()))?;
        if let Event::LaunchAsked(_) = event {
            let mut json = event.json();
            crate::forms::event_to_held(event.name(), &mut json);
            serde_json::from_value::<LaunchAsked>(json)
                .map_err(|error| format!("{} cannot be read by the fold: {error}", event.name()))?;
        }
        if let Value::Object(fields) = event.json() {
            if let Some(effect) = fields.get("effect").filter(|effect| effect.is_object()) {
                serde_json::from_value::<Effect>(effect.clone()).map_err(|error| {
                    format!(
                        "{}'s effect cannot be read by the fold: {error}",
                        event.name()
                    )
                })?;
            }
        }
        Ok(())
    }

    /// Whether the place holds the request `id`, committed once.
    pub fn holds_request(&self, id: &str) -> bool {
        self.requests.contains_key(id)
    }

    /// The place's id in flume's store, its trace's (a-place-is-named-in-
    /// flumes-store-by-its-trace); none before its launch named one.
    pub fn store_id(&self) -> Option<&str> {
        self.trace.as_ref().map(|trace| trace.trace.as_str())
    }
}

impl StageHeld {
    /// A stage of the kind's not yet reached, named `name`.
    pub fn not_reached(name: &str) -> StageHeld {
        StageHeld {
            name: name.to_string(),
            state: StageState::NotReached,
            starts: 0,
            refused_part: None,
            refused_setting: None,
            end: None,
            start: None,
            since: None,
            room: None,
            counts: None,
            session: None,
        }
    }
}
