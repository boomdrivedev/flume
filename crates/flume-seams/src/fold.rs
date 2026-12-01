//! A place's state built from its events: [`HeldState::of`], the fold of a
//! place's events from none, and [`HeldState::apply`], the one meaning of
//! each event in Rust (each-place-is-a-state-machine-built-from-its-events;
//! design 1). The fold reads no clock and no seam: every time it sets is
//! its event's own `at`.
//!
//! Each event of a place names the parts of the place's state that it
//! sets, each whole, as [`Parts`]: a stage by its index, the submission,
//! an end by its key, the holds, the wait, and so on, and the parts it
//! sets to none in `cleared`. A request is kept by its id, a side effect
//! is open from its `EffectBegun` until its outcome, and the launch's
//! request makes the place.

use crate::{AccountMove, EndOf, Event, MaterialSlot, StageEnd};
use crate::{
    BaseFix, ChartHeld, CheckoutHeld, Effect, EndHeld, ForecastHeld, HeldState, Hold, OpenEffect,
    Phase, PlaceRecord, ProfileHeld, Readiness, Seconds, StageHeld, StageState, SubmissionHeld,
    TraceHeld, UncarriedStart, UnsettledStart, WaitHeld, Waiting,
};
use serde::{Deserialize, Serialize};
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
/// `at`, under no lease, with its own `fields` and the `parts` it sets; or
/// why its JSON is no such event (design 3).
pub fn place_event(
    name: &str,
    place: &str,
    at: Seconds,
    fields: serde_json::Map<String, Value>,
    parts: &Parts,
) -> Result<Event, String> {
    let mut json = parts.json();
    json.extend(fields);
    json.insert("place".into(), Value::String(place.to_string()));
    json.insert("lease".into(), Value::Null);
    json.insert("at".into(), Value::String(rfc3339(at)));
    Event::read(name, Value::Object(json))
}

/// A stage of the place by its index, as an event sets it whole.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageSet {
    pub index: usize,
    pub stage: StageHeld,
}

/// The parts of a place's state that one event sets, each whole, and the
/// parts it sets to none or to no item (design 3).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Parts {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stages: Option<Vec<StageSet>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phase: Option<Phase>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub readiness: Option<Readiness>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub submission: Option<SubmissionHeld>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failures: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shown: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ends: Option<Vec<EndHeld>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub holds: Option<Vec<Hold>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waiting: Option<Waiting>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unwoken: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moves: Option<Vec<AccountMove>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unsettled: Option<Vec<UnsettledStart>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uncarried: Option<Vec<UncarriedStart>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terminals: Option<Vec<ProfileHeld>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forecast: Option<ForecastHeld>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fixes: Option<Vec<BaseFix>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trace: Option<TraceHeld>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waits: Option<Vec<WaitHeld>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chart: Option<ChartHeld>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checkouts: Option<Vec<CheckoutHeld>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cleared: Vec<String>,
}

/// The names of the parts an event may set, as the schema names them.
const PART_NAMES: [&str; 22] = [
    "stages",
    "phase",
    "readiness",
    "current",
    "submission",
    "failures",
    "priority",
    "shown",
    "ends",
    "holds",
    "waiting",
    "unwoken",
    "moves",
    "unsettled",
    "uncarried",
    "terminals",
    "forecast",
    "fixes",
    "trace",
    "waits",
    "chart",
    "checkouts",
];

impl Parts {
    /// The parts `event` sets; or why its JSON does not read as them.
    pub fn of(event: &Event) -> Result<Parts, String> {
        let Value::Object(json) = event.json() else {
            return Err(format!("{} is no object", event.name()));
        };
        let mut parts = serde_json::Map::new();
        for name in PART_NAMES.iter().chain(&["cleared"]) {
            if let Some(value) = json.get(*name) {
                parts.insert((*name).to_string(), value.clone());
            }
        }
        serde_json::from_value(Value::Object(parts))
            .map_err(|error| format!("{}'s parts cannot be read: {error}", event.name()))
    }

    /// The parts as an event writes them: each list or map with no item
    /// set to none by `cleared`, since the schema's types write no empty
    /// one.
    pub fn written(mut self) -> Parts {
        fn clear<T>(part: &mut Option<Vec<T>>, name: &str, cleared: &mut Vec<String>) {
            if part.as_ref().is_some_and(Vec::is_empty) {
                *part = None;
                cleared.push(name.to_string());
            }
        }
        let cleared = &mut self.cleared;
        clear(&mut self.failures, "failures", cleared);
        clear(&mut self.holds, "holds", cleared);
        clear(&mut self.moves, "moves", cleared);
        clear(&mut self.unsettled, "unsettled", cleared);
        clear(&mut self.uncarried, "uncarried", cleared);
        clear(&mut self.terminals, "terminals", cleared);
        clear(&mut self.fixes, "fixes", cleared);
        clear(&mut self.waits, "waits", cleared);
        clear(&mut self.checkouts, "checkouts", cleared);
        if self.unwoken.as_ref().is_some_and(BTreeMap::is_empty) {
            self.unwoken = None;
            self.cleared.push("unwoken".into());
        }
        if self.ends.as_ref().is_some_and(Vec::is_empty) {
            self.ends = None;
        }
        if self.stages.as_ref().is_some_and(Vec::is_empty) {
            self.stages = None;
        }
        self.cleared.sort();
        self.cleared.dedup();
        self
    }

    /// Whether the parts set nothing.
    pub fn is_empty(&self) -> bool {
        *self == Parts::default()
    }

    /// The parts as the JSON an event's fields hold, beside its own.
    pub fn json(&self) -> serde_json::Map<String, Value> {
        match serde_json::to_value(self.clone().written()) {
            Ok(Value::Object(fields)) => fields,
            _ => serde_json::Map::new(),
        }
    }

    /// Sets each part on `held`, `at` being when, so a stage whose state
    /// changes stands in it since `at`, and the submission waits since `at`
    /// where what it waits for changes.
    pub fn set(self, held: &mut HeldState, at: Seconds) {
        if let Some(stages) = self.stages {
            for StageSet { index, mut stage } in stages {
                let count = held.stages.len();
                match held.stages.get_mut(index) {
                    Some(was) => {
                        if was.state != stage.state {
                            stage.since = Some(at);
                        }
                        *was = stage;
                    }
                    None if index == count => {
                        stage.since = Some(at);
                        held.stages.push(stage);
                    }
                    None => {}
                }
            }
        }
        if let Some(phase) = self.phase {
            held.phase = phase;
        }
        if let Some(readiness) = self.readiness {
            held.readiness = readiness;
        }
        if let Some(current) = self.current {
            held.current = Some(current);
        }
        if let Some(mut submission) = self.submission {
            submission.waiting_since = match (&submission.waiting, &held.submission.waiting) {
                (None, _) => None,
                (Some(now), Some(was)) if now == was => submission.waiting_since,
                (Some(_), _) => Some(at),
            };
            held.submission = submission;
        }
        if let Some(failures) = self.failures {
            held.failures = failures;
        }
        if let Some(priority) = self.priority {
            held.priority = priority;
        }
        if let Some(shown) = self.shown {
            held.shown = Some(shown);
        }
        if let Some(ends) = self.ends {
            for end in ends {
                match held.ends.iter_mut().find(|held| held.same(&end.of)) {
                    Some(held) => *held = end,
                    None => held.ends.push(end),
                }
            }
        }
        if let Some(holds) = self.holds {
            held.holds = holds;
        }
        if let Some(waiting) = self.waiting {
            held.waiting = Some(waiting);
        }
        if let Some(unwoken) = self.unwoken {
            held.unwoken = unwoken;
        }
        if let Some(moves) = self.moves {
            held.moves = moves;
        }
        if let Some(unsettled) = self.unsettled {
            held.unsettled = unsettled;
        }
        if let Some(uncarried) = self.uncarried {
            held.uncarried = uncarried;
        }
        if let Some(terminals) = self.terminals {
            held.terminals = terminals;
        }
        if let Some(forecast) = self.forecast {
            held.forecast = Some(forecast);
        }
        if let Some(fixes) = self.fixes {
            held.fixes = fixes;
        }
        if let Some(trace) = self.trace {
            held.trace = Some(trace);
        }
        if let Some(waits) = self.waits {
            held.waits = waits;
        }
        if let Some(chart) = self.chart {
            held.chart = Some(chart);
        }
        if let Some(checkouts) = self.checkouts {
            held.place.checkouts = checkouts;
        }
        for name in &self.cleared {
            match name.as_str() {
                "current" => held.current = None,
                "shown" => held.shown = None,
                "waiting" => held.waiting = None,
                "forecast" => held.forecast = None,
                "trace" => held.trace = None,
                "chart" => held.chart = None,
                "failures" => held.failures.clear(),
                "holds" => held.holds.clear(),
                "unwoken" => held.unwoken.clear(),
                "moves" => held.moves.clear(),
                "unsettled" => held.unsettled.clear(),
                "uncarried" => held.uncarried.clear(),
                "terminals" => held.terminals.clear(),
                "fixes" => held.fixes.clear(),
                "waits" => held.waits.clear(),
                "checkouts" => held.place.checkouts.clear(),
                _ => {}
            }
        }
    }
}

/// What a launch's request names of the place beside its parts.
#[derive(Deserialize)]
struct LaunchAsked {
    request: String,
    by: String,
    record: PlaceRecord,
    priority: i64,
    stall_after: Seconds,
    #[serde(default)]
    role: Option<String>,
}

/// The fields of an event that the fold reads beside its parts.
#[derive(Deserialize)]
struct Head {
    at: String,
    #[serde(default)]
    request: Option<String>,
    #[serde(default)]
    effect: Option<Value>,
    #[serde(default)]
    end: Option<EndHeld>,
}

/// Whether the event `name` is a side effect's outcome, which names its
/// effect's key.
fn outcome(name: &str) -> bool {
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
            | "v1.EndDelivered"
            | "v1.EndNoticed"
            | "v1.RoleWoken"
            | "v1.CluesShown"
            | "v1.BranchOpened"
            | "v1.BranchClosed"
            | "v1.BaseTakenIn"
            | "v1.PlaceTidied"
            | "v1.EffectFailed"
    )
}

impl Parts {
    /// Every part of `held`, each whole, and each that is none set to
    /// none: what an act that read the place and decided it sets.
    pub fn whole(held: &HeldState) -> Parts {
        let mut cleared = vec![];
        let mut some = |name: &str, is: bool| {
            if !is {
                cleared.push(name.to_string());
            }
        };
        some("current", held.current.is_some());
        some("shown", held.shown.is_some());
        some("waiting", held.waiting.is_some());
        some("forecast", held.forecast.is_some());
        some("trace", held.trace.is_some());
        some("chart", held.chart.is_some());
        Parts {
            stages: Some(
                held.stages
                    .iter()
                    .enumerate()
                    .map(|(index, stage)| StageSet {
                        index,
                        stage: stage.clone(),
                    })
                    .collect(),
            ),
            phase: Some(held.phase.clone()),
            readiness: Some(held.readiness.clone()),
            current: held.current,
            submission: Some(held.submission.clone()),
            failures: Some(held.failures.clone()),
            priority: Some(held.priority),
            shown: held.shown.clone(),
            ends: Some(held.ends.clone()),
            holds: Some(held.holds.clone()),
            waiting: held.waiting.clone(),
            unwoken: Some(held.unwoken.clone()),
            moves: Some(held.moves.clone()),
            unsettled: Some(held.unsettled.clone()),
            uncarried: Some(held.uncarried.clone()),
            terminals: Some(held.terminals.clone()),
            forecast: held.forecast.clone(),
            fixes: Some(held.fixes.clone()),
            trace: held.trace.clone(),
            waits: Some(held.waits.clone()),
            chart: held.chart.clone(),
            checkouts: Some(held.place.checkouts.clone()),
            cleared,
        }
        .written()
    }
}

impl HeldState {
    /// Each material the place's state names, in turn: its launch's, its
    /// checkouts', each start's and each end's, its sessions', its fixes'
    /// and its statechart's template (design 2).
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
            if let EndOf::Stage { end: stage_end, .. } = &mut held.of {
                end(stage_end, visit);
            }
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
    /// they hold no launch's request, or the place was removed (design 1).
    pub fn of<'a>(events: impl IntoIterator<Item = &'a Event>) -> Option<HeldState> {
        let mut state = None;
        let mut launched = false;
        for event in events {
            state = HeldState::after(state, event, &mut launched);
        }
        state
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

    /// The state a launch's request makes: the place making, by the
    /// command named, with its record, its priority, its bound on a stall
    /// and its role, each stage of its kind not reached, then each part
    /// the request sets (design 1).
    pub fn launched(event: &Event) -> Option<HeldState> {
        let Event::LaunchAsked(_) = event else {
            return None;
        };
        let asked: LaunchAsked = serde_json::from_value(event.json()).ok()?;
        let head: Head = serde_json::from_value(event.json()).ok()?;
        let at = seconds_at(&head.at)?;
        let stages = asked
            .record
            .kind
            .stages
            .iter()
            .map(|name| StageHeld::not_reached(name))
            .collect();
        let mut held = HeldState {
            place: asked.record,
            phase: Phase::Making { by: asked.by },
            readiness: Readiness::default(),
            stages,
            current: None,
            submission: SubmissionHeld::default(),
            failures: vec![],
            priority: asked.priority,
            shown: None,
            ends: vec![],
            role: asked.role,
            holds: vec![],
            waiting: None,
            stall_after: asked.stall_after,
            unwoken: BTreeMap::new(),
            moves: vec![],
            unsettled: vec![],
            uncarried: vec![],
            terminals: vec![],
            forecast: None,
            fixes: vec![],
            trace: None,
            waits: vec![],
            chart: None,
            effects: BTreeMap::new(),
            requests: BTreeMap::from([(asked.request, event.name().to_string())]),
        };
        if let Ok(mut parts) = Parts::of(event) {
            // The launch's request sets its stages as it gives them, each
            // since when it says.
            if let Some(stages) = parts.stages.take() {
                for StageSet { index, stage } in stages {
                    if index < held.stages.len() {
                        held.stages[index] = stage;
                    } else if index == held.stages.len() {
                        held.stages.push(stage);
                    }
                }
            }
            parts.set(&mut held, at);
        }
        Some(held)
    }

    /// Applies `event`, one event of this place after its launch, as the
    /// one meaning of it (design 1, 3, 5): a second launch's request, a
    /// request whose id the place holds, a side effect begun whose key is
    /// open and an outcome whose key is not change nothing; a request is
    /// kept by its id, an effect opened by its `EffectBegun` and closed by
    /// its outcome, an end recorded by its key, and each part the event
    /// names set whole. An event of another place, an offer, a lease or a
    /// live control changes nothing.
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
                if outcome(name) && !self.effects.contains_key(key) =>
            {
                return;
            }
            (name, Some(Value::String(key))) if outcome(name) => {
                self.effects.remove(key);
            }
            _ => {}
        }
        if let Some(end) = head.end {
            match self.ends.iter_mut().find(|held| held.same(&end.of)) {
                Some(held) => *held = end,
                None => self.ends.push(end),
            }
        }
        if let Ok(parts) = Parts::of(event) {
            parts.set(self, at);
        }
    }

    /// Whether the fold reads `event` whole: its head and its parts as
    /// flume's types read them; or why not, so an event whose meaning the
    /// fold would miss is never committed (design 1).
    pub fn reads(event: &Event) -> Result<(), String> {
        if event.place().is_none() {
            return Ok(());
        }
        serde_json::from_value::<Head>(event.json())
            .map_err(|error| format!("{} cannot be read by the fold: {error}", event.name()))?;
        if let Event::LaunchAsked(_) = event {
            serde_json::from_value::<LaunchAsked>(event.json())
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
        Parts::of(event).map(|_| ())
    }

    /// Whether the place holds the request `id`, committed once (design 4).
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
            made_from: None,
            counts: None,
            session: None,
        }
    }
}
