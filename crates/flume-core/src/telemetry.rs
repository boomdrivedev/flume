//! A place's trace, read from the writes of its held state. One write's
//! signals are what changed between the state it read and the state it
//! writes. Each span is named in the held state as it opens, and handed on
//! once, from the write that records its end. The signals name the place
//! by its facts, and none of its words or paths
//! (each-place-is-one-trace-and-no-telemetry-carries-words-or-paths).

use flume_seams::telemetry::{self as keys, Value};
use flume_seams::{
    Attributes, HeldState, HoldOn, HostReading, IntentKey, Observation, Over, Phase,
    PlacesStanding, Seconds, Signal, StageState, StartHeld, StopKind, StreamAgents, TraceHeld,
    Verdict, WaitHeld, WaitParty, Waits,
};

/// The resource attributes an agent of flume's is given: its place's
/// facts, its stage and its start, in this order.
const AGENTS_KEYS: [&str; 10] = [
    keys::REPOSITORY,
    keys::KIND,
    keys::KIND_VERSION,
    keys::PLACE,
    keys::BASE,
    keys::STREAM,
    keys::INTENT,
    keys::MARK,
    keys::STAGE,
    keys::START,
];

/// The variable an agent's telemetry reads its resource from, and the one
/// it reads its parent span from.
pub(crate) const RESOURCE_VARIABLE: &str = "OTEL_RESOURCE_ATTRIBUTES";
pub(crate) const PARENT_VARIABLE: &str = "TRACEPARENT";

impl crate::Engine {
    /// Gives the agent of the start under `identity`, whose command's
    /// environment is `env`, its place's facts in `OTEL_RESOURCE_ATTRIBUTES`
    /// after the pairs its environment, else the login environment, gives
    /// there, any pair of a key flume names taken out of those, and, while
    /// traces go, `TRACEPARENT` naming its start's span in its place's
    /// trace; nothing while flume sends nothing. Neither is in the start's
    /// record, so neither is compared with the agent's word that it
    /// started, and telemetry changes no act
    /// (flumes-telemetry-goes-only-where-the-hosts-managed-layer-says).
    pub(crate) fn give_telemetry(
        &self,
        id: &flume_seams::PlaceId,
        identity: &flume_seams::Identity,
        env: &mut std::collections::BTreeMap<String, String>,
    ) {
        let sends = self.telemetry.sends();
        if !sends.any() {
            return;
        }
        let Some(read) = self.store.read(id) else {
            return;
        };
        let held = read.state;
        let Some(start) = held
            .stages
            .iter()
            .filter_map(|stage| stage.start.as_ref())
            .find(|start| start.identity == *identity)
        else {
            return;
        };
        let given = env
            .get(RESOURCE_VARIABLE)
            .cloned()
            .or_else(|| self.host.login(RESOURCE_VARIABLE));
        let facts = stage_attributes(&place_attributes(&held), &identity.stage, start.n);
        env.insert(RESOURCE_VARIABLE.into(), resource(given.as_deref(), &facts));
        match (&held.trace, &start.span) {
            (Some(trace), Some(span)) if sends.traces => {
                env.insert(
                    PARENT_VARIABLE.into(),
                    format!("00-{}-{span}-01", trace.trace),
                );
            }
            _ => {}
        }
    }
}

impl crate::Engine {
    /// Writes `line`, flume's own words for what fails nothing, to the
    /// host's log, and hands it on as a warning, which the binary scrubs
    /// of each path and each value shaped as a credential
    /// (each-place-is-one-trace-and-no-telemetry-carries-words-or-paths).
    pub(crate) fn log(&self, line: &str) {
        self.host.log(line);
        self.telemetry.send(Signal::Warning {
            at: self.host.now(),
            words: line.to_string(),
        });
    }

    /// Hands on the host's reading at a settle of every place: the places
    /// standing, counted by kind, state in the list's words and whom they
    /// wait on, a tidied place's kept document none of them; and each
    /// stream's agents running and room, as status reads the room. One
    /// reading of the places gives it all.
    pub(crate) fn read_host(&self) {
        let mut counted: std::collections::BTreeMap<(String, String, Option<String>), u64> =
            std::collections::BTreeMap::new();
        let every = self.every_held();
        for held in &every {
            if matches!(held.phase, Phase::Tidied { .. }) {
                continue;
            }
            let (state, on) = self.state_of_place(&every, held);
            let on = on.map(|on| party_of(on).to_string());
            *counted
                .entry((held.place.kind.name.clone(), state, on))
                .or_default() += 1;
        }
        let places = counted
            .into_iter()
            .map(|((kind, state, on), count)| PlacesStanding {
                kind,
                state,
                on,
                count,
            })
            .collect();
        let streams = self
            .queue_seen(&every, &crate::observe::Seen::default())
            .streams
            .iter()
            .map(|(stream, room)| StreamAgents {
                stream: stream.clone(),
                running: room.running,
                room: room.room(),
            })
            .collect();
        self.telemetry.send(Signal::Host(HostReading {
            at: self.host.now(),
            places,
            streams,
        }));
    }
}

/// Whom a place waits on as a signal names it.
fn party_of(on: crate::WaitsOn) -> &'static str {
    match on {
        crate::WaitsOn::Caller => WaitParty::Caller.word(),
        crate::WaitsOn::Host => WaitParty::Host.word(),
        crate::WaitsOn::MergeQueue => WaitParty::MergeQueue.word(),
        crate::WaitsOn::Session => "session",
        crate::WaitsOn::Places => "places",
    }
}

/// `OTEL_RESOURCE_ATTRIBUTES` as an agent of flume's is given it: the
/// pairs `given` holds, each whose key flume names taken out, then the
/// place's `facts` in [`AGENTS_KEYS`]' order, each value percent-encoded
/// as OpenTelemetry's resource reads it.
fn resource(given: Option<&str>, facts: &Attributes) -> String {
    let mut pairs: Vec<String> = given
        .unwrap_or_default()
        .split(',')
        .filter(|pair| !pair.trim().is_empty())
        .filter(|pair| {
            let key = pair.split('=').next().unwrap_or_default().trim();
            !AGENTS_KEYS.contains(&key)
        })
        .map(str::to_string)
        .collect();
    for key in AGENTS_KEYS {
        if let Some(value) = facts.get(key) {
            pairs.push(format!("{key}={}", encode(&value.to_string())));
        }
    }
    pairs.join(",")
}

/// A resource attribute's value, percent-encoded where the variable's
/// own syntax would read it (W3C baggage octets).
fn encode(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        match byte {
            b',' | b'=' | b';' | b'%' | b'"' | b'\\' | 0..=0x20 | 0x7f.. => {
                encoded.push_str(&format!("%{byte:02X}"));
            }
            _ => encoded.push(byte as char),
        }
    }
    encoded
}

/// The hex digits of a trace's id and of a span's.
pub(crate) const TRACE_DIGITS: usize = 32;
pub(crate) const SPAN_DIGITS: usize = 16;

/// A wait a held state reads: whom it waits on, for which move, and on
/// which stage, none where it waits on the submission or the place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct WaitRead {
    pub on: WaitParty,
    pub for_move: String,
    pub stage: Option<String>,
}

impl WaitRead {
    fn is(&self, held: &WaitHeld) -> bool {
        self.on == held.on && self.for_move == held.for_move && self.stage == held.stage
    }
}

/// The waits `held` reads while it stands, in this order: its caller's
/// move, or a person's at a dialog its program shows; each stage waiting
/// for room on the host; the merge queue from a submission sent until it
/// is read landed or refused, or its landing held by the forge, and again
/// from its return to the queue; and a person while a live start's agent
/// was read asking. None once the place's work is over.
pub(crate) fn waits_of(held: &HeldState) -> Vec<WaitRead> {
    if !matches!(held.phase, Phase::Making { .. } | Phase::Live) {
        return vec![];
    }
    let mut waits = vec![];
    if let Some(waiting) = &held.waiting {
        let (on, for_move) = match waiting.on.why {
            Waits::Dialog => (WaitParty::Person, "dialog".to_string()),
            why => (WaitParty::Caller, word_of(why)),
        };
        waits.push(WaitRead {
            on,
            for_move,
            stage: waiting.on.stage.clone(),
        });
    }
    for stage in &held.stages {
        if stage.state == StageState::WaitingForRoom {
            waits.push(WaitRead {
                on: WaitParty::Host,
                for_move: "room".into(),
                stage: Some(stage.name.clone()),
            });
        }
    }
    if held.submission.in_merge_queue() {
        waits.push(WaitRead {
            on: WaitParty::MergeQueue,
            for_move: "landing".into(),
            stage: None,
        });
    }
    for stage in &held.stages {
        if let Some(start) = stage.start.as_ref().filter(|start| !start.exited()) {
            if start.asking_since.is_some() && stage.state.running() {
                waits.push(WaitRead {
                    on: WaitParty::Person,
                    for_move: "asking".into(),
                    stage: Some(stage.name.clone()),
                });
            }
        }
    }
    waits
}

/// How an agent exited, in its serde form's word.
fn exit_word(exit: &flume_seams::Exit) -> String {
    serde_json::to_value(exit)
        .ok()
        .and_then(|value| {
            value
                .get("why")
                .and_then(|why| why.as_str().map(str::to_string))
        })
        .unwrap_or_default()
}

/// Why a place waits on its caller, in its serde form.
fn word_of(why: Waits) -> String {
    serde_json::to_value(why)
        .ok()
        .and_then(|value| value.as_str().map(str::to_string))
        .unwrap_or_default()
}

/// What a write's signals are made with besides its two states: the
/// write's time, a new id of so many hex digits from the host's source
/// of secrets, and the conversation a start's agent runs as the agent
/// seam reads it.
pub(crate) struct Tracing<'a> {
    pub now: Seconds,
    pub id: &'a mut dyn FnMut(usize) -> String,
    pub conversation: &'a dyn Fn(&StartHeld) -> Option<String>,
}

/// The signals one write makes, from `was`, the state it read, none for
/// a launch's first write, to `next`, the state it writes, which it
/// changes as it names them: the place's trace where it has none, from
/// the write's time; a span for each start that runs and has none, with
/// a `start` record; each start whose stage left running, or that a fresh
/// start took over, its span ended with an `end` record; a `stuck` record
/// for a stage that became stuck; a `hold` record for each hold put and
/// `hold.ended` for each gone; each wait read gone ended, with its span
/// and a `wait.ended` record, and each read new opened with a span and a
/// `wait.begun` record; a `stall` record once the place is read stalled;
/// and the place's span once its work is over. Nothing goes once the
/// place's span went
/// (each-place-is-one-trace-and-no-telemetry-carries-words-or-paths).
pub(crate) fn signals_between(
    was: Option<&HeldState>,
    next: &mut HeldState,
    tracing: Tracing<'_>,
) -> Vec<Signal> {
    let Tracing {
        now,
        id,
        conversation,
    } = tracing;
    if next
        .trace
        .as_ref()
        .is_some_and(|trace| trace.ended.is_some())
    {
        return vec![];
    }
    let trace = next
        .trace
        .get_or_insert_with(|| TraceHeld {
            trace: id(TRACE_DIGITS),
            span: id(SPAN_DIGITS),
            from: now,
            ended: None,
        })
        .clone();
    let place = place_attributes(next);
    let mut signals = vec![];
    let record = |span: &str, event: &str, mut attributes: Attributes| {
        attributes.insert(keys::EVENT_NAME.into(), event.into());
        Signal::Record {
            trace: trace.trace.clone(),
            span: span.to_string(),
            at: now,
            event: event.to_string(),
            attributes,
        }
    };
    let span = |span: &str, name: &str, from: Seconds, attributes: Attributes| Signal::Span {
        trace: trace.trace.clone(),
        span: span.to_string(),
        parent: Some(trace.span.clone()),
        name: name.to_string(),
        from,
        to: now,
        attributes,
    };
    let over = place_over(&next.phase);

    for index in 0..next.stages.len() {
        let was_stage = was.and_then(|was| was.stages.get(index));
        let was_start = was_stage.and_then(|stage| stage.start.as_ref());
        let was_running = was_stage.is_some_and(|stage| stage.state.running());
        let stage = &mut next.stages[index];
        let same = match (was_start, stage.start.as_ref()) {
            (Some(was), Some(now)) => was.n == now.n && was.identity == now.identity,
            _ => false,
        };
        if was_running && !same {
            if let Some(was_start) = was_start {
                let span_id = was_start.span.clone().unwrap_or_else(|| id(SPAN_DIGITS));
                let attributes = start_attributes(&place, &stage.name, was_start, conversation)
                    .with(keys::START_END, "replaced");
                signals.push(span(
                    &span_id,
                    &stage.name,
                    was_start.started_at,
                    attributes,
                ));
                signals.push(record(
                    &span_id,
                    "end",
                    stage_attributes(&place, &stage.name, was_start.n)
                        .with(keys::START_END, "replaced"),
                ));
            }
        }
        let state = stage.state;
        let name = stage.name.clone();
        let end = stage.end.as_ref().and_then(|end| end.needs);
        let Some(start) = stage.start.as_mut() else {
            continue;
        };
        let live_now = state.running() && !over;
        if start.span.is_none() && (state.running() || (was_running && same)) {
            let named = id(SPAN_DIGITS);
            start.span = Some(named.clone());
            signals.push(record(
                &named,
                "start",
                stage_attributes(&place, &name, start.n),
            ));
        }
        let Some(start_span) = start.span.clone() else {
            continue;
        };
        if ((was_running && same) || (!same && state.running())) && !live_now {
            let (end_word, needs) = end_of(state, end);
            let mut attributes = start_attributes(&place, &name, start, conversation)
                .with(keys::START_END, end_word);
            let mut ended =
                stage_attributes(&place, &name, start.n).with(keys::START_END, end_word);
            if let Some(needs) = needs {
                attributes = attributes.with(keys::START_NEEDS, needs);
                ended = ended.with(keys::START_NEEDS, needs);
            }
            signals.push(span(&start_span, &name, start.started_at, attributes));
            signals.push(record(&start_span, "end", ended));
        }
        let was_stuck = was_stage.is_some_and(|stage| stage.state == StageState::Stuck);
        if state == StageState::Stuck && !was_stuck && same {
            signals.push(record(
                &start_span,
                "stuck",
                stage_attributes(&place, &name, start.n),
            ));
        }
        // The first write of a start's agent read unknown, and the write of
        // its exit, each one record under the start's span; the unknown's
        // words go as a warning, so no record carries them
        // (one-observation-says-whether-a-starts-agent-lives,
        // each-place-is-one-trace-and-no-telemetry-carries-words-or-paths).
        let was_observed = was_start
            .filter(|_| same)
            .and_then(|was| was.observed.as_ref())
            .map(|observed| &observed.observation);
        match start
            .observed
            .as_ref()
            .map(|observed| &observed.observation)
        {
            Some(Observation::Unknown { .. })
                if same && !matches!(was_observed, Some(Observation::Unknown { .. })) =>
            {
                signals.push(record(
                    &start_span,
                    "agent unknown",
                    room_attributes(&place, &name, start),
                ));
            }
            Some(Observation::Exited { exit })
                if same && !was_observed.is_some_and(Observation::exited) =>
            {
                signals.push(record(
                    &start_span,
                    "agent exited",
                    stage_attributes(&place, &name, start.n)
                        .with(keys::AGENT_EXIT, exit_word(exit)),
                ));
            }
            _ => {}
        }
        // The write that first records the agent of a start closed never
        // begun not quiet sends one record under the start's span, naming
        // the room it holds: the place's stream, the start's account and
        // its label (a-start-holds-room-only-while-its-agent-lives).
        let was_outliving = was_start
            .filter(|_| same)
            .is_some_and(|was| was.outlives_since.is_some());
        if start.outlives_since.is_some() && !was_outliving {
            signals.push(record(
                &start_span,
                "agent holds room",
                room_attributes(&place, &name, start),
            ));
        }
    }

    let was_holds = was.map(|was| was.holds.as_slice()).unwrap_or_default();
    let same_hold =
        |a: &flume_seams::Hold, b: &flume_seams::Hold| a.on == b.on && a.since == b.since;
    for hold in &next.holds {
        if !was_holds.iter().any(|was| same_hold(was, hold)) {
            signals.push(record(
                &trace.span,
                "hold",
                hold_attributes(&place, &hold.on),
            ));
        }
    }
    for hold in was_holds {
        if !next.holds.iter().any(|now| same_hold(now, hold)) {
            signals.push(record(
                &trace.span,
                "hold.ended",
                hold_attributes(&place, &hold.on),
            ));
        }
    }

    let read = waits_of(next);
    let outcome = outcome_of(next);
    let mut open = vec![];
    for wait in std::mem::take(&mut next.waits) {
        if read.iter().any(|read| read.is(&wait)) {
            open.push(wait);
            continue;
        }
        let mut attributes = wait_attributes(&place, &wait);
        if wait.on == WaitParty::MergeQueue {
            if let Some(outcome) = outcome {
                attributes = attributes.with(keys::WAIT_OUTCOME, outcome);
            }
        }
        let name = format!("wait on {}", wait.on.word());
        signals.push(span(&wait.span, &name, wait.since, attributes));
        signals.push(record(&wait.span, "wait.ended", wait_named(&place, &wait)));
    }
    for wait in &read {
        if open.iter().any(|open| wait.is(open)) {
            continue;
        }
        let opened = WaitHeld {
            span: id(SPAN_DIGITS),
            on: wait.on,
            for_move: wait.for_move.clone(),
            stage: wait.stage.clone(),
            since: now,
            held: false,
            stalled: false,
        };
        signals.push(record(
            &opened.span,
            "wait.begun",
            wait_named(&place, &opened),
        ));
        open.push(opened);
    }
    let stalled = next.waiting.as_ref().is_some_and(|waiting| waiting.stalled);
    for wait in &mut open {
        wait.held |= held_over(next, wait);
        wait.stalled |= stalled && wait.on == WaitParty::Caller;
    }
    let was_stalled = was
        .and_then(|was| was.waiting.as_ref())
        .is_some_and(|waiting| waiting.stalled);
    if stalled && !was_stalled {
        let under = open
            .iter()
            .find(|wait| wait.on == WaitParty::Caller)
            .map_or(trace.span.clone(), |wait| wait.span.clone());
        let mut attributes = place.clone();
        if let Some(stage) = next.waiting.as_ref().and_then(|w| w.on.stage.clone()) {
            attributes = attributes.with(keys::STAGE, stage);
        }
        signals.push(record(&under, "stall", attributes));
    }
    next.waits = open;

    if over {
        let to = now;
        if let Some(held) = next.trace.as_mut() {
            held.ended = Some(to);
        }
        signals.push(Signal::Span {
            trace: trace.trace.clone(),
            span: trace.span.clone(),
            parent: None,
            name: "place".into(),
            from: trace.from,
            to,
            attributes: place.clone(),
        });
    }
    signals
}

/// Whether the place's work is over as its span reads it: dropped or
/// done, or, for one that landed, removed or tidied.
fn place_over(phase: &Phase) -> bool {
    matches!(
        phase,
        Phase::Over {
            over: Over::Dropped | Over::Done,
            ..
        } | Phase::Gone { .. }
            | Phase::Tidied { .. }
    )
}

/// How a start whose stage now stands in `state` ended, and whether one
/// ended short needs an answer or found work. A start whose prompt was
/// never begun ends `never-begun`, and one whose stage waits for room for
/// a fresh start ends `replaced`.
fn end_of(state: StageState, needs: Option<StopKind>) -> (&'static str, Option<&'static str>) {
    match state {
        StageState::Delivered | StageState::Repeating => ("delivered", None),
        StageState::EndedShort => (
            "short",
            Some(match needs.unwrap_or_default() {
                StopKind::NeedsAnswer => "answer",
                StopKind::FoundWork => "found",
            }),
        ),
        StageState::Finished => ("finished", None),
        StageState::Lost => ("lost", None),
        StageState::NeverBegun => ("never-begun", None),
        StageState::WaitingForRoom => ("replaced", None),
        _ => ("stopped", None),
    }
}

/// How the submission a merge queue's wait waited on ended, as the
/// state that ends the wait reads it, `held` where the forge refused its
/// landing.
fn outcome_of(held: &HeldState) -> Option<&'static str> {
    if held.submission.verdict.is_none() && held.submission.landing_refused {
        return Some("held");
    }
    match &held.submission.verdict {
        Some(Verdict::Landed { .. }) => Some("landed"),
        Some(Verdict::Failed { .. }) => Some("failed"),
        Some(Verdict::Conflict { .. }) => Some("conflict"),
        Some(Verdict::Withdrawn) => Some("withdrawn"),
        Some(Verdict::Refused { .. }) => Some("refused"),
        None => match &held.phase {
            Phase::Over {
                over: Over::Landed { .. },
                ..
            } => Some("landed"),
            _ => None,
        },
    }
}

/// Whether a hold stands over `wait`'s move: a hold on its stage, the
/// submission's over the merge queue's, and a hold on its caller's move
/// or the stage its caller's move is on hold for.
fn held_over(held: &HeldState, wait: &WaitHeld) -> bool {
    match wait.on {
        WaitParty::Caller => {
            held.waiting_hold().is_some()
                || held
                    .waiting
                    .as_ref()
                    .is_some_and(|waiting| waiting.on.why == Waits::OnHold)
        }
        WaitParty::MergeQueue => held.holds.iter().any(|hold| hold.on == HoldOn::Submission),
        WaitParty::Host | WaitParty::Person => wait
            .stage
            .as_deref()
            .is_some_and(|stage| held.hold_on(stage).is_some()),
    }
}

/// An attribute set gaining one more.
trait With {
    fn with(self, key: &str, value: impl Into<Value>) -> Self;
}

impl With for Attributes {
    fn with(mut self, key: &str, value: impl Into<Value>) -> Attributes {
        self.insert(key.to_string(), value.into());
        self
    }
}

/// The repository as a signal names it: its address, else its folder's
/// last name, never its path
/// (each-place-is-one-trace-and-no-telemetry-carries-words-or-paths).
pub(crate) fn repository_named(held: &HeldState) -> String {
    held.place.address.clone().unwrap_or_else(|| {
        held.place
            .repository
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or_default()
            .to_string()
    })
}

/// What every span and record names of its place: its repository, kind
/// and version, name, base, stream, intent and mark.
pub(crate) fn place_attributes(held: &HeldState) -> Attributes {
    let place = &held.place;
    let repository = repository_named(held);
    let intent = match &place.intent {
        IntentKey::Launch { name, .. } => name.clone(),
        IntentKey::Base { base, .. } => format!("base:{repository}:{base}"),
    };
    let mut attributes = Attributes::new()
        .with(keys::REPOSITORY, repository)
        .with(keys::KIND, place.kind.name.clone())
        .with(keys::KIND_VERSION, place.kind.version)
        .with(keys::PLACE, place.name.clone())
        .with(keys::BASE, place.base.clone())
        .with(keys::STREAM, place.stream.name.clone())
        .with(keys::INTENT, intent);
    if let Some(mark) = &place.mark {
        attributes = attributes.with(keys::MARK, mark.clone());
    }
    attributes
}

/// The place's facts with the stage and start a signal concerns.
fn stage_attributes(place: &Attributes, stage: &str, start: u32) -> Attributes {
    place
        .clone()
        .with(keys::STAGE, stage)
        .with(keys::START, start)
}

/// What a record of the room a start's agent holds names: the place's
/// facts, its stream among them, the stage and start, and the account and
/// label the start runs under, where it runs under one.
fn room_attributes(place: &Attributes, stage: &str, start: &StartHeld) -> Attributes {
    let mut attributes = stage_attributes(place, stage, start.n);
    if let Some(account) = &start.account {
        attributes = attributes.with(keys::ACCOUNT, format!("{}/{}", account.pool, account.name));
    }
    if let Some(label) = &start.label {
        attributes = attributes.with(keys::LABEL, label.name.clone());
    }
    attributes
}

/// What a start's span names: its stage and number, its repetition where
/// its stage repeats, its program, the conversation its agent runs and
/// the account it runs under.
fn start_attributes(
    place: &Attributes,
    stage: &str,
    start: &StartHeld,
    conversation: &dyn Fn(&StartHeld) -> Option<String>,
) -> Attributes {
    let mut attributes =
        stage_attributes(place, stage, start.n).with(keys::PROGRAM, start.program.clone());
    if let Some(group) = &start.group {
        let repetition = group
            .number
            .clone()
            .unwrap_or_else(|| (group.index + 1).to_string());
        attributes = attributes.with(keys::REPETITION, repetition);
    }
    if let Some(session) = conversation(start) {
        attributes = attributes.with(keys::SESSION_ID, session);
    }
    if let Some(account) = &start.account {
        attributes = attributes.with(keys::ACCOUNT, format!("{}/{}", account.pool, account.name));
    }
    attributes
}

/// What a wait's records name: the place, whom it waits on and for which
/// move, and its stage where it is on one.
fn wait_named(place: &Attributes, wait: &WaitHeld) -> Attributes {
    let mut attributes = place
        .clone()
        .with(keys::WAIT_ON, wait.on.word())
        .with(keys::WAIT_MOVE, wait.for_move.clone());
    if let Some(stage) = &wait.stage {
        attributes = attributes.with(keys::STAGE, stage.clone());
    }
    attributes
}

/// What a wait's span names: its records' facts, and whether a hold
/// stood over it and whether it stalled.
fn wait_attributes(place: &Attributes, wait: &WaitHeld) -> Attributes {
    wait_named(place, wait)
        .with(keys::WAIT_HELD, wait.held)
        .with(keys::WAIT_STALLED, wait.stalled)
}

/// What a hold's record names: the place and the move held, a stage by
/// its name, never the hold's words
/// (each-place-is-one-trace-and-no-telemetry-carries-words-or-paths).
fn hold_attributes(place: &Attributes, on: &HoldOn) -> Attributes {
    match on {
        HoldOn::Stage { stage } => place
            .clone()
            .with(keys::WAIT_MOVE, "stage")
            .with(keys::STAGE, stage.clone()),
        HoldOn::Submission => place.clone().with(keys::WAIT_MOVE, "submission"),
        HoldOn::Waiting => place.clone().with(keys::WAIT_MOVE, "waiting"),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::Step;
    use flume_seams::{
        AccountFrom, AccountHeld, Act, Binding, Dialog, Hold, Host, Identity, Prompt, Readiness,
        Revision, Secret, Settings, StageEnd, StageHeld, StartRecord, SubmissionHeld, Waiting,
        WaitingOn, STALL_AFTER,
    };
    use std::collections::BTreeMap;

    /// A phrase no signal holds, which the place's words carry.
    pub(crate) const PHRASE: &str = "a distinctive heron-blue phrase";

    /// The place `fix--one` of `/home/someone/r`, live, with one stage,
    /// `code`, not yet reached, its brief holding [`PHRASE`] and a path.
    pub(crate) fn held() -> HeldState {
        let mut place = crate::tests::record(Binding::default());
        place.repository = "/home/someone/r".into();
        place.location = "/home/someone/r/places/fix--one".into();
        place.brief = Some(format!("mend it: {PHRASE} in /home/someone/r/src"));
        place.mark = Some("FL-7".into());
        place.kind.stages = vec![code_stage()];
        HeldState {
            place,
            phase: Phase::Live,
            readiness: Readiness::default(),
            stages: vec![StageHeld {
                name: "code".into(),
                state: StageState::NotReached,
                starts: 0,
                refused_part: None,
                refused_setting: None,
                end: None,
                start: None,
                since: None,
                room: None,
                wait_recorded: None,
                made_from: None,
                counts: None,
                session: None,
                round: None,
                sent_back: None,
                untaken: None,
            }],
            current: Some(0),
            submission: SubmissionHeld::default(),
            failures: vec![],
            priority: 0,
            priority_from: flume_seams::PriorityHeld::default(),
            shown: None,
            ends: vec![],
            role: None,
            holds: vec![],
            waiting: None,
            stall_after: STALL_AFTER,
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
            done_moves: vec![],
            done_controls: vec![],
            take: flume_seams::TakeHeld::default(),
            start_holds: vec![],
            contested: None,
        }
    }

    /// The stage `code`, delivering commits.
    fn code_stage() -> flume_seams::Stage {
        flume_seams::Stage {
            name: "code".into(),
            prompt: "{{brief}}{{needs}}".into(),
            conversation: false,
            deliverables: vec![flume_seams::Deliverable::Commits],
            agents: vec![Settings::default()],
            waits: false,
            quiet_limit: None,
            send_back_to: None,
            send_back_limit: None,
            makes: vec![],
            repeats: false,
            hibernates: false,
            proposes: vec![],
        }
    }

    /// Start `n` of `code`, made at `at`, its words and prompt holding
    /// [`PHRASE`] and a path, under the account `work/work-1`.
    pub(crate) fn start(n: u32, at: Seconds) -> StartHeld {
        StartHeld {
            command: false,
            n,
            started_at: at,
            start_head: Revision::new("c1"),
            made_from: 0,
            words: Some(format!("{PHRASE}: see /home/someone/notes")),
            identity: Identity {
                repository: "0a1b2c3d4e5f".into(),
                place: "fix--one".into(),
                stage: "code".into(),
                start: n,
                resume: 0,
            },
            secret: Secret(format!("secret-{n}")),
            program: "agent".into(),
            settings: Settings::default(),
            from: BTreeMap::new(),
            account: Some(AccountHeld {
                pool: "work".into(),
                name: "work-1".into(),
                from: AccountFrom::Strategy,
                pool_from: Some(flume_seams::PoolFrom::Stream),
            }),
            start_record: StartRecord::default(),
            record: None,
            prompt: Prompt {
                text: format!("the brief: {PHRASE}"),
                ..Prompt::default()
            },
            begun_at: Some(at),
            first_quiet: None,
            last_head: Revision::new("c1"),
            last_head_move: at,
            past_limit: false,
            printed: None,
            group: None,
            may_name: vec![],
            opening: None,
            dialog: None,
            conversation: None,
            session: None,
            label: None,
            terminal: None,
            stream: None,
            own: None,
            answered: 0,
            hibernated: None,
            resumes: vec![],
            handing: None,
            messages: vec![],
            counts: None,
            boom: None,
            asked: None,
            span: None,
            asking_since: None,
            waiting_read: None,
            unread_since: None,
            own_work_since: None,
            named: false,
            unanswered: None,
            observed: None,
            outlives_since: None,
            ended_quiet_at: None,
        }
    }

    /// `held` with its stage in `state` under start `n`, made at `at`.
    fn running(mut held: HeldState, state: StageState, n: u32, at: Seconds) -> HeldState {
        let stage = &mut held.stages[0];
        stage.state = state;
        stage.starts = n;
        let keep = stage.start.as_ref().filter(|start| start.n == n).cloned();
        stage.start = Some(keep.unwrap_or_else(|| start(n, at)));
        held
    }

    /// `held` waiting on its caller for `why` on `code` since `at`.
    fn waiting(mut held: HeldState, why: Waits, at: Seconds) -> HeldState {
        held.waiting = Some(Waiting {
            on: WaitingOn {
                act: if why == Waits::Dialog {
                    Act::Answer
                } else {
                    Act::Retry
                },
                stage: Some("code".into()),
                why,
                since: Some(at),
                words: Some(format!("{PHRASE} at /home/someone/r")),
                open_until: None,
                closed: None,
            },
            stalled: false,
        });
        held
    }

    /// Ids counted from one, each of `digits` hex digits.
    pub(crate) fn counted() -> impl FnMut(usize) -> String {
        let mut n = 0u64;
        move |digits| {
            n += 1;
            format!("{n:0digits$x}")
        }
    }

    /// The signals of one write from `was` to `next` at `now`, the
    /// conversation `s-<n>` for start `n`; `next` as it is written.
    fn write(
        was: Option<&HeldState>,
        next: &mut HeldState,
        now: Seconds,
        id: &mut dyn FnMut(usize) -> String,
    ) -> Vec<Signal> {
        let conversation = |start: &StartHeld| Some(format!("s-{}", start.n));
        signals_between(
            was,
            next,
            Tracing {
                now,
                id,
                conversation: &conversation,
            },
        )
    }

    /// Each signal's event, or `span <name>` for a span.
    fn named(signals: &[Signal]) -> Vec<String> {
        signals
            .iter()
            .map(|signal| match signal {
                Signal::Span { name, .. } => format!("span {name}"),
                Signal::Record { event, .. } => event.clone(),
                Signal::Host(_) => "host".into(),
                Signal::Warning { .. } => "warning".into(),
            })
            .collect()
    }

    /// The span named `name` among `signals`: its parent, times and
    /// attributes.
    fn span_named<'a>(
        signals: &'a [Signal],
        name: &str,
    ) -> (&'a Option<String>, Seconds, Seconds, &'a Attributes) {
        signals
            .iter()
            .find_map(|signal| match signal {
                Signal::Span {
                    name: found,
                    parent,
                    from,
                    to,
                    attributes,
                    ..
                } if found == name => Some((parent, *from, *to, attributes)),
                _ => None,
            })
            .unwrap_or_else(|| panic!("no span {name}: {signals:?}"))
    }

    fn text(value: &str) -> Value {
        Value::Text(value.into())
    }

    #[test]
    fn the_waits_a_state_reads() {
        // A state reads a wait on the caller's move, on a person at a
        // dialog, on the host for room, on the merge queue from a
        // submission to its outcome, and on a person while a live start's
        // agent asks; none once the place's work is over.
        let wait = |on, for_move: &str, stage: Option<&str>| WaitRead {
            on,
            for_move: for_move.into(),
            stage: stage.map(str::to_string),
        };
        assert_eq!(waits_of(&held()), vec![]);
        for (why, word) in [
            (Waits::Answer, "answer"),
            (Waits::OnHold, "on_hold"),
            (Waits::Lost, "lost"),
            (Waits::NeverBegun, "never_begun"),
            (Waits::Unready, "unready"),
            (Waits::Refused, "refused"),
            (Waits::Stopped, "stopped"),
            (Waits::PastBound, "past_bound"),
            (Waits::Submission, "submission"),
            (Waits::Delivered, "delivered"),
            (Waits::Unsubmitted, "unsubmitted"),
            (Waits::ForgeRefused, "forge_refused"),
        ] {
            assert_eq!(
                waits_of(&waiting(held(), why, 10)),
                vec![wait(WaitParty::Caller, word, Some("code"))],
                "{why:?}"
            );
        }
        let mut dialog = waiting(held(), Waits::Dialog, 10);
        dialog = running(dialog, StageState::Starting, 1, 5);
        dialog.stages[0].start.as_mut().unwrap().dialog = Some(Dialog {
            words: "Trust this folder?".into(),
            since: 10,
        });
        assert_eq!(
            waits_of(&dialog),
            vec![wait(WaitParty::Person, "dialog", Some("code"))]
        );
        let mut room = held();
        room.stages[0].state = StageState::WaitingForRoom;
        assert_eq!(
            waits_of(&room),
            vec![wait(WaitParty::Host, "room", Some("code"))]
        );
        let mut queued = held();
        queued.submission.submits = 1;
        assert_eq!(
            waits_of(&queued),
            vec![wait(WaitParty::MergeQueue, "landing", None)]
        );
        queued.submission.due = true;
        assert_eq!(waits_of(&queued), vec![], "due and not yet sent");
        queued.submission.due = false;
        queued.submission.verdict = Some(Verdict::Failed {
            words: "a check failed".into(),
        });
        assert_eq!(waits_of(&queued), vec![], "read refused");
        let mut asking = running(held(), StageState::Begun, 1, 5);
        asking.stages[0].start.as_mut().unwrap().asking_since = Some(20);
        assert_eq!(
            waits_of(&asking),
            vec![wait(WaitParty::Person, "asking", Some("code"))]
        );
        asking.phase = Phase::Over {
            over: Over::Dropped,
            kept: None,
        };
        assert_eq!(waits_of(&asking), vec![], "the work is over");
    }

    #[test]
    fn a_landing_the_forge_refused_ends_the_merge_queues_wait() {
        // The merge queue's wait ends at the settle that reads the landing
        // held, naming it held. The caller's wait for forge_refused runs
        // from there to the settle that reads the submission back in the
        // queue, and a merge queue's wait begins there again. No span or
        // record holds the forge's words
        // (each-place-is-one-trace-and-no-telemetry-carries-words-or-paths).
        let mut ids = counted();
        let mut submitted = held();
        write(None, &mut submitted, 100, &mut ids);
        let mut queued = running(submitted.clone(), StageState::Delivered, 1, 100);
        queued.submission.submits = 1;
        let signals = write(Some(&submitted), &mut queued, 1000, &mut ids);
        assert_eq!(named(&signals), ["wait.begun"]);
        let forge = "push declined: a secret in src/config.rs";
        let mut refused = queued.clone();
        refused.submission.waiting = Some(format!(
            "the forge refused the submission's landing: {forge}"
        ));
        refused.submission.landing_refused = true;
        refused = waiting(refused, Waits::ForgeRefused, 2000);
        let signals = write(Some(&queued), &mut refused, 2000, &mut ids);
        assert_eq!(
            named(&signals),
            ["span wait on merge-queue", "wait.ended", "wait.begun"]
        );
        let (_, from, to, attributes) = span_named(&signals, "wait on merge-queue");
        assert_eq!((from, to), (1000, 2000));
        assert_eq!(attributes[keys::WAIT_OUTCOME], text("held"));
        assert_eq!(refused.waits.len(), 1, "the caller's wait alone");
        assert_eq!(
            (refused.waits[0].on, refused.waits[0].for_move.as_str()),
            (WaitParty::Caller, "forge_refused")
        );
        assert!(
            !format!("{signals:?}").contains(forge),
            "the forge's words in a signal: {signals:?}"
        );
        let mut back = refused.clone();
        back.submission.waiting = None;
        back.submission.landing_refused = false;
        back.waiting = None;
        let signals = write(Some(&refused), &mut back, 3000, &mut ids);
        assert_eq!(
            named(&signals),
            ["span wait on caller", "wait.ended", "wait.begun"]
        );
        let (_, from, to, attributes) = span_named(&signals, "wait on caller");
        assert_eq!((from, to), (2000, 3000));
        assert_eq!(attributes[keys::WAIT_MOVE], text("forge_refused"));
        assert_eq!(back.waits.len(), 1);
        assert_eq!(
            (back.waits[0].on, back.waits[0].since),
            (WaitParty::MergeQueue, 3000)
        );
    }

    /// telemetry's "The wait passes to the caller".
    #[test]
    fn a_wait_on_the_merge_queue_ends_where_it_holds_nothing() {
        let mut ids = counted();
        let mut submitted = held();
        write(None, &mut submitted, 100, &mut ids);
        let mut queued = running(submitted.clone(), StageState::Delivered, 1, 100);
        queued.submission.submits = 1;
        write(Some(&submitted), &mut queued, 1000, &mut ids);
        let mut unheld = queued.clone();
        unheld.submission.waiting = Some("the merge queue holds nothing of its submission".into());
        unheld = waiting(unheld, Waits::Submission, 2000);
        let signals = write(Some(&queued), &mut unheld, 2000, &mut ids);
        assert_eq!(
            named(&signals),
            ["span wait on merge-queue", "wait.ended", "wait.begun"]
        );
        let (_, from, to, _) = span_named(&signals, "wait on merge-queue");
        assert_eq!((from, to), (1000, 2000));
        assert_eq!(unheld.waits.len(), 1, "the caller's wait alone");
        assert_eq!(
            (unheld.waits[0].on, unheld.waits[0].since),
            (WaitParty::Caller, 2000)
        );
    }

    #[test]
    fn an_agent_that_holds_room_past_its_close_goes_once_under_its_start() {
        // The write that first records a never-begun start's agent not
        // quiet sends one record under the start's span, naming its stream,
        // account and label; a write that keeps it sends none
        // (a-start-holds-room-only-while-its-agent-lives).
        let mut ids = counted();
        let launched = held();
        let mut first = launched.clone();
        write(None, &mut first, 100, &mut ids);
        let mut started = running(first.clone(), StageState::Started, 1, 160);
        write(Some(&first), &mut started, 160, &mut ids);
        let span = started.stages[0].start.as_ref().unwrap().span.clone();
        let mut never = started.clone();
        never.stages[0].state = StageState::NeverBegun;
        write(Some(&started), &mut never, 400, &mut ids);
        let mut outlives = never.clone();
        let start = outlives.stages[0].start.as_mut().unwrap();
        start.outlives_since = Some(460);
        start.label = Some(flume_seams::LabelHeld {
            name: "operation".into(),
            from: flume_seams::LabelFrom::Kind,
            selector: None,
        });
        let signals = write(Some(&never), &mut outlives, 460, &mut ids);
        let holds: Vec<_> = signals
            .iter()
            .filter_map(|signal| match signal {
                Signal::Record {
                    event,
                    span: under,
                    attributes,
                    ..
                } if event == "agent holds room" => Some((under.clone(), attributes.clone())),
                _ => None,
            })
            .collect();
        assert_eq!(holds.len(), 1, "{:?}", named(&signals));
        let (under, attributes) = &holds[0];
        assert_eq!(Some(under), span.as_ref(), "under the start's span");
        assert_eq!(attributes[keys::STREAM], text("default"));
        assert_eq!(attributes[keys::ACCOUNT], text("work/work-1"));
        assert_eq!(attributes[keys::LABEL], text("operation"));
        let mut again = outlives.clone();
        again.stages[0].start.as_mut().unwrap().outlives_since = Some(460);
        again.priority = 3;
        let signals = write(Some(&outlives), &mut again, 520, &mut ids);
        assert!(
            !named(&signals)
                .iter()
                .any(|event| event == "agent holds room"),
            "said once: {:?}",
            named(&signals)
        );
    }

    #[test]
    fn a_start_its_end_and_its_wait() {
        // A first start runs and stops short needing an answer, the place
        // waits forty minutes on its caller, and the retry's start
        // delivers. Each start is a span beneath the place's, and the wait
        // is a span of its own
        // (each-place-is-one-trace-and-no-telemetry-carries-words-or-paths).
        let mut ids = counted();
        let launched = held();
        let mut first = launched.clone();
        let made = write(None, &mut first, 100, &mut ids);
        assert_eq!(named(&made), Vec::<String>::new());
        let trace = first.trace.clone().expect("the launch names the trace");
        assert_eq!((trace.trace.len(), trace.span.len()), (32, 16));
        assert_eq!((trace.from, trace.ended), (100, None));

        let mut started = running(first.clone(), StageState::Started, 1, 160);
        let signals = write(Some(&first), &mut started, 160, &mut ids);
        assert_eq!(named(&signals), ["start"]);
        let span = started.stages[0].start.as_ref().unwrap().span.clone();
        assert_eq!(span.as_ref().map(String::len), Some(16));

        let mut short = running(started.clone(), StageState::EndedShort, 1, 160);
        short.stages[0].end = Some(StageEnd {
            needs: Some(StopKind::NeedsAnswer),
            words: Some(format!("{PHRASE}: which way?")),
            ..StageEnd::default()
        });
        short = waiting(short, Waits::Answer, 3760);
        let signals = write(Some(&started), &mut short, 3760, &mut ids);
        assert_eq!(named(&signals), ["span code", "end", "wait.begun"]);
        let (parent, from, to, attributes) = span_named(&signals, "code");
        assert_eq!(parent.as_deref(), Some(trace.span.as_str()));
        assert_eq!((from, to), (160, 3760));
        assert_eq!(attributes[keys::START_END], text("short"));
        assert_eq!(attributes[keys::START_NEEDS], text("answer"));
        assert_eq!(attributes[keys::START], Value::Number(1));
        assert_eq!(attributes[keys::STAGE], text("code"));
        assert_eq!(attributes[keys::PROGRAM], text("agent"));
        assert_eq!(attributes[keys::SESSION_ID], text("s-1"));
        assert_eq!(attributes[keys::ACCOUNT], text("work/work-1"));
        assert_eq!(short.waits.len(), 1);
        assert_eq!(
            (short.waits[0].on, short.waits[0].since),
            (WaitParty::Caller, 3760)
        );

        let mut kept = short.clone();
        kept.priority = 3;
        assert_eq!(
            named(&write(Some(&short), &mut kept, 4000, &mut ids)),
            Vec::<String>::new(),
            "a write that changes no wait or start sends nothing"
        );

        let mut retried = running(kept.clone(), StageState::Started, 2, 6160);
        retried.waiting = None;
        retried.stages[0].end = None;
        let signals = write(Some(&kept), &mut retried, 6160, &mut ids);
        assert_eq!(
            named(&signals),
            ["start", "span wait on caller", "wait.ended"]
        );
        let (parent, from, to, attributes) = span_named(&signals, "wait on caller");
        assert_eq!(parent.as_deref(), Some(trace.span.as_str()));
        assert_eq!(to - from, 40 * 60, "forty minutes on the caller");
        assert_eq!(attributes[keys::WAIT_MOVE], text("answer"));
        assert_eq!(attributes[keys::WAIT_HELD], Value::Flag(false));
        assert!(retried.waits.is_empty());

        let mut delivered = running(retried.clone(), StageState::Delivered, 2, 6160);
        delivered.stages[0].start.as_mut().unwrap().observed = Some(flume_seams::Observed {
            observation: flume_seams::Observation::Exited {
                exit: flume_seams::Exit::Ended,
            },
            at: 0,
        });
        let signals = write(Some(&retried), &mut delivered, 9760, &mut ids);
        assert_eq!(
            named(&signals),
            ["span code", "end", "agent exited"],
            "its agent's exit written with its close"
        );
        let (_, from, to, attributes) = span_named(&signals, "code");
        assert_eq!((from, to), (6160, 9760));
        assert_eq!(attributes[keys::START], Value::Number(2));
        assert_eq!(attributes[keys::START_END], text("delivered"));
        assert!(!attributes.contains_key(keys::START_NEEDS));
    }

    #[test]
    fn a_wait_whose_move_changes_ends_and_another_begins() {
        // A wait whose move changes is a new one: the first ends and the
        // next begins at the write that read the change; a hold over it
        // and its stall are named on its span.
        let mut ids = counted();
        let mut answer = waiting(held(), Waits::Answer, 100);
        write(None, &mut answer, 100, &mut ids);
        let mut stalled = answer.clone();
        stalled.waiting.as_mut().unwrap().stalled = true;
        let signals = write(Some(&answer), &mut stalled, 400, &mut ids);
        assert_eq!(named(&signals), ["stall"]);
        let Signal::Record { span, .. } = &signals[0] else {
            panic!("a record");
        };
        assert_eq!(span, &stalled.waits[0].span, "the stall under its wait");
        assert!(stalled.waits[0].stalled);

        let mut lost = waiting(stalled.clone(), Waits::Lost, 500);
        let signals = write(Some(&stalled), &mut lost, 500, &mut ids);
        assert_eq!(
            named(&signals),
            ["span wait on caller", "wait.ended", "wait.begun"]
        );
        let (_, from, to, attributes) = span_named(&signals, "wait on caller");
        assert_eq!((from, to), (100, 500));
        assert_eq!(attributes[keys::WAIT_MOVE], text("answer"));
        assert_eq!(attributes[keys::WAIT_STALLED], Value::Flag(true));
        assert_eq!(lost.waits.len(), 1);
        assert_eq!(
            (lost.waits[0].for_move.as_str(), lost.waits[0].since),
            ("lost", 500)
        );
        assert!(!lost.waits[0].stalled);

        let mut held_on = lost.clone();
        held_on.holds.push(Hold {
            on: HoldOn::Waiting,
            words: Some(format!("{PHRASE} first")),
            since: 600,
            bound: None,
            lapsed: None,
            by: None,
        });
        let signals = write(Some(&lost), &mut held_on, 600, &mut ids);
        assert_eq!(named(&signals), ["hold"]);
        let Signal::Record { attributes, .. } = &signals[0] else {
            panic!("a record");
        };
        assert_eq!(attributes[keys::WAIT_MOVE], text("waiting"));
        assert!(held_on.waits[0].held);

        let mut roomless = held_on.clone();
        roomless.waiting = None;
        roomless.holds.clear();
        roomless.stages[0].state = StageState::WaitingForRoom;
        let signals = write(Some(&held_on), &mut roomless, 700, &mut ids);
        assert_eq!(
            named(&signals),
            [
                "hold.ended",
                "span wait on caller",
                "wait.ended",
                "wait.begun"
            ]
        );
        let (_, _, _, attributes) = span_named(&signals, "wait on caller");
        assert_eq!(attributes[keys::WAIT_HELD], Value::Flag(true));
        assert_eq!(roomless.waits[0].on, WaitParty::Host);
    }

    #[test]
    fn the_places_span_ends_at_a_drop_and_at_a_landings_tidy() {
        // The place's span, with no parent, from its launch to its drop,
        // its working start's ended stopped at the drop; and from its
        // launch to its tidy for one that landed, its merge queue's wait
        // ended landed at the settle that read the landing. Nothing goes
        // after.
        let mut ids = counted();
        let mut launched = held();
        write(None, &mut launched, 100, &mut ids);
        let trace = launched.trace.clone().unwrap();
        let mut working = running(launched.clone(), StageState::Begun, 1, 200);
        write(Some(&launched), &mut working, 200, &mut ids);
        let mut dropped = running(working.clone(), StageState::Stopped, 1, 200);
        dropped.phase = Phase::Over {
            over: Over::Dropped,
            kept: None,
        };
        let signals = write(Some(&working), &mut dropped, 900, &mut ids);
        assert_eq!(named(&signals), ["span code", "end", "span place"]);
        let (_, from, to, attributes) = span_named(&signals, "code");
        assert_eq!((from, to), (200, 900));
        assert_eq!(attributes[keys::START_END], text("stopped"));
        let (parent, from, to, _) = span_named(&signals, "place");
        assert_eq!((parent, from, to), (&None, 100, 900));
        assert_eq!(dropped.trace.as_ref().unwrap().ended, Some(900));
        assert!(matches!(
            &signals[2],
            Signal::Span { span, .. } if *span == trace.span
        ));
        let mut gone = dropped.clone();
        gone.phase = Phase::Gone {
            over: Over::Dropped,
            at: Some(950),
        };
        assert!(write(Some(&dropped), &mut gone, 950, &mut ids).is_empty());

        let mut ids = counted();
        let mut submitted = held();
        write(None, &mut submitted, 100, &mut ids);
        let mut queued = running(submitted.clone(), StageState::Delivered, 1, 100);
        queued.submission.submits = 1;
        let signals = write(Some(&submitted), &mut queued, 1000, &mut ids);
        assert_eq!(named(&signals), ["wait.begun"]);
        let mut landed = queued.clone();
        landed.submission.verdict = Some(Verdict::Landed {
            commit: Revision::new("c9"),
            place_removed: false,
            branch_removed: false,
        });
        landed.phase = Phase::Over {
            over: Over::Landed {
                commit: Revision::new("c9"),
            },
            kept: None,
        };
        let signals = write(Some(&queued), &mut landed, 4000, &mut ids);
        assert_eq!(named(&signals), ["span wait on merge-queue", "wait.ended"]);
        let (_, from, to, attributes) = span_named(&signals, "wait on merge-queue");
        assert_eq!((from, to), (1000, 4000), "fifty minutes on the merge queue");
        assert_eq!(attributes[keys::WAIT_OUTCOME], text("landed"));
        let mut tidied = landed.clone();
        tidied.phase = Phase::Gone {
            over: Over::Landed {
                commit: Revision::new("c9"),
            },
            at: Some(4100),
        };
        let signals = write(Some(&landed), &mut tidied, 4100, &mut ids);
        assert_eq!(named(&signals), ["span place"]);
        let (parent, from, to, _) = span_named(&signals, "place");
        assert_eq!((parent, from, to), (&None, 100, 4100));
    }

    #[test]
    fn no_signal_holds_words_or_a_path() {
        // Every span and record names the place's repository, kind and
        // version, name, base, stream, intent and mark; none holds a word
        // of a brief, a start's words, a wait's, a hold's or a dialog's,
        // or a path
        // (each-place-is-one-trace-and-no-telemetry-carries-words-or-paths).
        let mut ids = counted();
        let mut signals = vec![];
        let mut was = held();
        signals.extend(write(None, &mut was, 100, &mut ids));
        let mut steps = vec![];
        let mut dialog = waiting(
            running(was.clone(), StageState::Starting, 1, 110),
            Waits::Dialog,
            110,
        );
        dialog.stages[0].start.as_mut().unwrap().dialog = Some(Dialog {
            words: format!("{PHRASE} in /home/someone"),
            since: 110,
        });
        steps.push(dialog);
        let mut short = running(held(), StageState::EndedShort, 1, 110);
        short.stages[0].end = Some(StageEnd {
            words: Some(format!("{PHRASE} at /home/someone/r/src/lib.rs")),
            needs: Some(StopKind::FoundWork),
            ..StageEnd::default()
        });
        short = waiting(short, Waits::Answer, 200);
        short.holds.push(Hold {
            on: HoldOn::Submission,
            words: Some(format!("{PHRASE} until /home/someone/ok")),
            since: 200,
            bound: None,
            lapsed: None,
            by: None,
        });
        steps.push(short);
        let mut dropped = steps.last().unwrap().clone();
        dropped.phase = Phase::Over {
            over: Over::Dropped,
            kept: None,
        };
        steps.push(dropped);
        for (n, mut next) in steps.into_iter().enumerate() {
            next.trace = was.trace.clone();
            next.waits = was.waits.clone();
            if let (Some(start), Some(span)) = (
                next.stages[0].start.as_mut(),
                was.stages[0]
                    .start
                    .as_ref()
                    .and_then(|start| start.span.clone()),
            ) {
                start.span = Some(span);
            }
            signals.extend(write(Some(&was), &mut next, 200 + n as u64, &mut ids));
            was = next;
        }
        assert!(signals.len() >= 8, "{signals:?}");
        for signal in &signals {
            let shown = format!("{signal:?}");
            assert!(!shown.contains("heron"), "{shown}");
            assert!(!shown.contains("/home"), "{shown}");
            assert!(!shown.contains("Trust"), "{shown}");
            let attributes = match signal {
                Signal::Span { attributes, .. } | Signal::Record { attributes, .. } => attributes,
                other => panic!("{other:?}"),
            };
            for (key, value) in [
                (keys::REPOSITORY, text("r")),
                (keys::KIND, text("fix")),
                (keys::KIND_VERSION, Value::Number(1)),
                (keys::PLACE, text("one")),
                (keys::BASE, text("main")),
                (keys::STREAM, text("default")),
                (keys::INTENT, text("one")),
                (keys::MARK, text("FL-7")),
            ] {
                assert_eq!(attributes.get(key), Some(&value), "{key} of {shown}");
            }
        }
    }

    #[test]
    fn an_intent_by_its_base_and_a_repository_by_its_address() {
        // A launch that named no intent is `base:<repository>:<base>`, and
        // a repository with an address is named by it.
        let mut by_base = held();
        by_base.place.intent = IntentKey::Base {
            repository: "0a1b2c3d4e5f".into(),
            base: "main".into(),
            digest: "d".into(),
        };
        assert_eq!(
            place_attributes(&by_base)[keys::INTENT],
            text("base:r:main")
        );
        by_base.place.address = Some("acme/widgets".into());
        let attributes = place_attributes(&by_base);
        assert_eq!(attributes[keys::REPOSITORY], text("acme/widgets"));
        assert_eq!(attributes[keys::INTENT], text("base:acme/widgets:main"));
    }
    /// The repository the fakes' world binds.
    pub(crate) const REPOSITORY: &str = "/home/someone/r";

    /// The fakes an engine runs over here, for one repository on `main`
    /// whose kind `fix` has the one stage `code`, delivering commits, its
    /// agents the fake agent's, and the telemetry that keeps every signal.
    #[allow(dead_code)]
    pub(crate) struct World {
        pub git: std::sync::Arc<flume_fakes::FakeGit>,
        pub queue: std::sync::Arc<flume_fakes::FakeMergeQueue>,
        pub host: std::sync::Arc<flume_fakes::FakeHost>,
        pub store: std::sync::Arc<flume_fakes::FakeStore>,
        pub drive: std::sync::Arc<flume_fakes::FakeDriveStore>,
        pub agent: std::sync::Arc<flume_fakes::FakeAgent>,
        pub terminal: std::sync::Arc<flume_fakes::FakeTerminal>,
        pub telemetry: std::sync::Arc<flume_fakes::FakeTelemetry>,
        pub kinds: std::sync::Arc<flume_fakes::FakeKinds>,
        resolver: std::sync::Arc<flume_fakes::FakeResolver>,
        history: std::sync::Arc<flume_fakes::FakeHistory>,
        /// The host's fetcher each engine of the world reads each act's
        /// base through, over the fake git on the fake host's clock
        /// (flume-reads-whether-a-host-runs-sluice-from-one-fact).
        pub fetcher: std::sync::Arc<flume_fakes::FakeFetcher>,
    }

    impl World {
        pub(crate) fn new() -> World {
            use flume_fakes::*;
            use flume_seams::{Kind, KindSettings};
            use std::sync::Arc;
            let git = FakeGit::new();
            git.init(REPOSITORY, "main");
            let host = Arc::new(FakeHost::default());
            host.set_recipient(Some("caller"));
            let place = Arc::new(FakePlace::new(git.clone()));
            let kinds = Arc::new(FakeKinds::default());
            kinds.set_kinds(
                REPOSITORY,
                vec![Kind {
                    name: "fix".into(),
                    version: 1,
                    branch_prefix: "fix".into(),
                    starts_unready: true,
                    lands: true,
                    agents: KindSettings::default(),
                    label: None,
                    stages: vec![code_stage()],
                    fix: None,
                    fix_limit: None,
                    statechart: None,
                }],
            );
            kinds.set_binding(
                REPOSITORY,
                Binding {
                    place: Some("trees".into()),
                    change: None,
                    merge_queue: Some("queue".into()),
                    claims: None,
                },
            );
            let queue = Arc::new(FakeMergeQueue::new(git.clone()));
            let terminal = Arc::new(FakeTerminal::new(host.clone()));
            let agent = Arc::new(FakeAgent::new(terminal.clone()));
            let resolver = Arc::new(FakeResolver::new(kinds.clone()));
            resolver.bind_no_tool_place(place.clone());
            resolver.bind_place("trees", place);
            resolver.bind_merge_queue("queue", queue.clone());
            resolver.bind_agent("agent", agent.clone());
            resolver.with_terminal("fake", terminal.clone());
            World {
                history: Arc::new(FakeHistory::new(git.clone())),
                fetcher: Arc::new(FakeFetcher::new(git.clone(), host.clone())),
                git,
                queue,
                host,
                store: Arc::new(FakeStore::default()),
                drive: Arc::new(FakeDriveStore::default()),
                agent,
                terminal,
                telemetry: Arc::new(FakeTelemetry::default()),
                kinds,
                resolver,
            }
        }

        /// An engine over the fakes, as a command builds one, handing its
        /// signals to the world's telemetry.
        pub(crate) fn engine(&self) -> crate::Engine {
            crate::Engine::new(
                self.resolver.clone(),
                self.terminal.clone(),
                self.store.clone(),
                std::sync::Arc::new(flume_fakes::FakeDriveStores::with_local(self.drive.clone())),
                self.history.clone(),
                self.host.clone(),
                crate::Defaults {
                    settings: Settings {
                        program: Some("agent".into()),
                        ..Settings::default()
                    },
                    send_backs: 2,
                },
            )
            .with_fetcher(self.fetcher.clone())
            .with_telemetry(self.telemetry.clone())
        }

        /// The place `fix--<name>` launched with a brief holding
        /// [`PHRASE`], its id.
        pub(crate) fn launch(&self, name: &str) -> flume_seams::PlaceId {
            let answer = self.engine().launch(&flume_seams::Launch {
                repository: REPOSITORY.into(),
                kind: "fix".into(),
                name: name.into(),
                base: "main".into(),
                brief: Some(format!("mend it: {PHRASE}")),
                ..flume_seams::Launch::default()
            });
            assert!(
                matches!(answer, crate::Answer::Launched { .. }),
                "{answer:?}"
            );
            flume_seams::PlaceId::new(flume_fakes::place_location(
                REPOSITORY,
                &format!("fix--{name}"),
            ))
        }
    }

    #[test]
    fn a_launch_names_its_trace_before_any_start() {
        // The place's first document names its trace, its place's span and
        // the launch's time, before its stage starts; the start's span is
        // named as its claim is written, and its record goes under it in
        // the place's trace.
        let world = World::new();
        let first: std::sync::Arc<std::sync::Mutex<Option<HeldState>>> = Default::default();
        let (store, kept) = (world.store.clone(), first.clone());
        world.store.before_next_write(move || {
            let (store, kept) = (store.clone(), kept.clone());
            store.clone().before_next_write(move || {
                let created = store.places().first().and_then(|id| store.held(id));
                *kept.lock().unwrap() = created;
            });
        });
        let launched_at = world.host.now();
        let id = world.launch("one");
        let created = first.lock().unwrap().clone().expect("the first document");
        let trace = created.trace.clone().expect("named at the launch");
        assert_eq!((trace.trace.len(), trace.span.len()), (32, 16));
        assert!(trace.trace.chars().all(|c| c.is_ascii_hexdigit()));
        assert_eq!((trace.from, trace.ended), (launched_at, None));
        assert!(created.stages.iter().all(|stage| stage.start.is_none()));

        let held = world.store.held(&id).expect("the place");
        assert_eq!(
            held.trace,
            Some(trace.clone()),
            "every later write keeps it"
        );
        let span = held.stages[0]
            .start
            .as_ref()
            .and_then(|start| start.span.clone())
            .expect("the start's span");
        let started: Vec<Signal> = world
            .telemetry
            .signals()
            .into_iter()
            .filter(|signal| matches!(signal, Signal::Record { event, .. } if event == "start"))
            .collect();
        assert_eq!(started.len(), 1, "{:?}", world.telemetry.signals());
        let Signal::Record {
            trace: of,
            span: under,
            ..
        } = &started[0]
        else {
            unreachable!()
        };
        assert_eq!((of, under), (&trace.trace, &span));
    }

    #[test]
    fn a_write_refused_for_its_version_sends_nothing() {
        // Two settles read one change at once: the one whose write lands
        // sends its signals, and the one refused for its version sends
        // none and, reading again, finds nothing more to send
        // (every-act-of-flume-is-safe-to-repeat).
        let world = World::new();
        let id = world.launch("one");
        world.telemetry.clear();
        let engine = world.engine();
        let (place, racing) = (id.clone(), world.engine());
        world.store.before_next_write(move || {
            racing.update(&place, |held| {
                held.stages[0].state = StageState::Stuck;
                Step::Write(())
            });
        });
        let mut decided = 0;
        engine.update(&id, |held| {
            decided += 1;
            held.stages[0].state = StageState::Stuck;
            Step::Write(())
        });
        assert_eq!(decided, 2, "read again after the refused write");
        let events = world.telemetry.events();
        assert_eq!(
            events.iter().filter(|event| *event == "stuck").count(),
            1,
            "{events:?}"
        );

        world.telemetry.clear();
        world.store.refuse_next_write_of(&id);
        let mut decided = 0;
        engine.update(&id, |held| {
            decided += 1;
            held.priority = 9;
            held.holds.push(flume_seams::Hold {
                on: HoldOn::Submission,
                words: None,
                since: 1,
                bound: None,
                lapsed: None,
                by: None,
            });
            Step::Write(())
        });
        assert_eq!(decided, 2);
        assert_eq!(
            world.telemetry.events(),
            ["hold"],
            "once, from the write that landed"
        );
    }
    /// The place `fix--<name>` launched and settled until its stage
    /// began, its id and its start's identity.
    fn begun(world: &World, name: &str) -> (flume_seams::PlaceId, Identity) {
        let id = world.launch(name);
        world.engine().settle(Some(&id));
        let held = world.store.held(&id).expect("the place");
        assert_eq!(held.stages[0].state, StageState::Begun, "{held:?}");
        let identity = held.stages[0].start.as_ref().unwrap().identity.clone();
        (id, identity)
    }

    #[test]
    fn an_agents_unknown_and_its_exit_each_go_once_under_its_start() {
        // The first settle that writes a start's agent unknown sends one
        // record of it, its words a warning, and the settles after it none;
        // the settle that writes its exit sends one record naming how
        // (one-observation-says-whether-a-starts-agent-lives).
        let world = World::new();
        let (id, identity) = begun(&world, "one");
        world.engine().update(&id, |held| {
            let start = held.stages[0].start.as_mut().unwrap();
            start.account = Some(AccountHeld {
                pool: "work".into(),
                name: "work-1".into(),
                from: AccountFrom::Strategy,
                pool_from: None,
            });
            start.label = Some(flume_seams::LabelHeld {
                name: "operation".into(),
                from: flume_seams::LabelFrom::Kind,
                selector: None,
            });
            Step::Write(())
        });
        world.telemetry.clear();
        world.terminal.lose(&identity);
        for _ in 0..3 {
            world.host.advance(60);
            world.engine().settle(Some(&id));
        }
        let span = world.store.held(&id).unwrap().stages[0]
            .start
            .as_ref()
            .unwrap()
            .span
            .clone();
        let records = |event: &str| -> Vec<flume_seams::Attributes> {
            world
                .telemetry
                .signals()
                .into_iter()
                .filter_map(|signal| match signal {
                    Signal::Record {
                        event: named,
                        span: under,
                        attributes,
                        ..
                    } if named == event => {
                        assert_eq!(Some(under), span, "{event} under the start's span");
                        Some(attributes)
                    }
                    _ => None,
                })
                .collect()
        };
        let unknown = records("agent unknown");
        assert_eq!(unknown.len(), 1, "said once");
        assert_eq!(
            (
                unknown[0].get(keys::ACCOUNT).map(ToString::to_string),
                unknown[0].get(keys::LABEL).map(ToString::to_string)
            ),
            (Some("work/work-1".into()), Some("operation".into())),
            "the room the unknown names"
        );
        let warned = world
            .telemetry
            .signals()
            .into_iter()
            .filter(|signal| {
                matches!(signal, Signal::Warning { words, .. } if words.contains(flume_fakes::FAKE_LOST))
            })
            .count();
        assert_eq!(warned, 1, "its words, once");
        assert!(records("agent exited").is_empty());
        world.terminal.reach(&identity);
        world.terminal.kill(&identity);
        world.engine().settle(Some(&id));
        let exited = records("agent exited");
        assert_eq!(exited.len(), 1, "{:?}", world.telemetry.events());
        assert_eq!(
            exited[0].get(keys::AGENT_EXIT).map(ToString::to_string),
            Some("gone".to_string())
        );
        world.engine().settle(Some(&id));
        assert_eq!(records("agent exited").len(), 1, "its exit, once");
    }

    #[test]
    fn a_persons_wait_opens_and_ends_at_the_settles_that_read_it() {
        // A settle that reads the agent asking a person writes since when,
        // which opens the place's wait on a person; the settle that reads
        // it working again clears it, which ends the wait.
        let world = World::new();
        let (id, identity) = begun(&world, "one");
        world.telemetry.clear();
        world.host.advance(60);
        let asked = world.host.now();
        world.agent.set_asking(&identity, flume_seams::Reading::Yes);
        world.engine().settle(Some(&id));
        let held = world.store.held(&id).unwrap();
        let start = held.stages[0].start.as_ref().unwrap();
        assert_eq!(start.asking_since, Some(asked));
        assert_eq!(held.waits.len(), 1, "{:?}", held.waits);
        assert_eq!(
            (held.waits[0].on, held.waits[0].for_move.as_str()),
            (WaitParty::Person, "asking")
        );
        assert_eq!(world.telemetry.events(), ["wait.begun"]);

        world.host.advance(120);
        world.engine().settle(Some(&id));
        assert_eq!(
            world.store.held(&id).unwrap().stages[0]
                .start
                .as_ref()
                .unwrap()
                .asking_since,
            Some(asked),
            "a settle that reads it asking again keeps since when"
        );
        world.host.advance(600);
        let answered = world.host.now();
        world.agent.set_asking(&identity, flume_seams::Reading::No);
        world.engine().settle(Some(&id));
        let held = world.store.held(&id).unwrap();
        assert_eq!(held.stages[0].start.as_ref().unwrap().asking_since, None);
        assert!(held.waits.is_empty());
        let spans = world.telemetry.spans();
        let (_, from, to, attributes) = span_named(&spans, "wait on person");
        assert_eq!((from, to), (asked, answered));
        assert_eq!(attributes[keys::WAIT_MOVE], text("asking"));
        assert_eq!(attributes[keys::STAGE], text("code"));
    }
    #[test]
    fn the_agents_resource_keeps_its_own_pairs_before_the_places() {
        // While flume sends, the agent is given its account's pairs, any of
        // a key flume names taken out, then its place's facts with its
        // stage and start, once each, and, while traces go, a TRACEPARENT
        // naming its start's span in its place's trace; neither is in its
        // start's record. With traces off, no TRACEPARENT; sending
        // nothing, neither.
        use flume_seams::{Account, Pool, Sends, Strategy};
        let world = World::new();
        world.telemetry.set_sends(Sends::ALL);
        world.host.set_pool(
            "work",
            Some(Pool {
                strategy: Strategy::FillFirst,
                threshold: None,
                accounts: vec![Account {
                    name: "work-1".into(),
                    program: "agent".into(),
                    env: BTreeMap::from([(
                        RESOURCE_VARIABLE.to_string(),
                        "team=ops,flume.stage=x".to_string(),
                    )]),
                    agents: None,
                    usage: None,
                }],
            }),
        );
        world.host.set_host_pool(Some("work"));
        let id = world.launch("one");
        let held = world.store.held(&id).unwrap();
        let start = held.stages[0].start.clone().unwrap();
        let (command, _) = world.terminal.opened(&start.identity).expect("opened");
        assert_eq!(
            command.env[RESOURCE_VARIABLE],
            "team=ops,flume.repository=r,flume.kind=fix,flume.kind.version=1,\
             flume.place=one,flume.base=main,flume.stream=default,flume.intent=base:r:main,\
             flume.stage=code,flume.start=1"
        );
        let trace = held.trace.clone().unwrap();
        assert_eq!(
            command.env[PARENT_VARIABLE],
            format!("00-{}-{}-01", trace.trace, start.span.clone().unwrap())
        );
        for name in [RESOURCE_VARIABLE, PARENT_VARIABLE] {
            assert!(!start.start_record.env.contains_key(name), "{name}");
        }
        assert!(
            start.from.contains_key(&format!("env.{RESOURCE_VARIABLE}")),
            "the account's variable named with its layer: {:?}",
            start.from
        );

        let world = World::new();
        world.telemetry.set_sends(Sends {
            traces: false,
            ..Sends::ALL
        });
        world
            .host
            .set_login(RESOURCE_VARIABLE, Some("team=ops,flume.place=other"));
        let id = world.launch("two");
        let start = world.store.held(&id).unwrap().stages[0]
            .start
            .clone()
            .unwrap();
        let (command, _) = world.terminal.opened(&start.identity).unwrap();
        assert!(
            command.env[RESOURCE_VARIABLE].starts_with("team=ops,flume.repository=r,"),
            "the login environment's pairs first: {}",
            command.env[RESOURCE_VARIABLE]
        );
        assert_eq!(
            command.env[RESOURCE_VARIABLE]
                .matches("flume.place=")
                .count(),
            1
        );
        assert!(!command.env.contains_key(PARENT_VARIABLE));

        let world = World::new();
        let id = world.launch("three");
        let start = world.store.held(&id).unwrap().stages[0]
            .start
            .clone()
            .unwrap();
        let (command, _) = world.terminal.opened(&start.identity).unwrap();
        assert!(!command.env.contains_key(RESOURCE_VARIABLE));
        assert!(!command.env.contains_key(PARENT_VARIABLE));
    }

    #[test]
    fn a_value_is_encoded_where_the_variables_syntax_would_read_it() {
        assert_eq!(encode("fix/one"), "fix/one");
        assert_eq!(encode("a,b=c d"), "a%2Cb%3Dc%20d");
    }

    #[test]
    fn the_hosts_reading_and_the_list_read_the_places_once() {
        // 20 base places, each with one live place on its branch.
        let world = World::new();
        for n in 0..20 {
            let branch = format!("train/{n}");
            let mut base = held();
            base.place.id = flume_seams::PlaceId::new(format!("/data/places/x/train--{n}"));
            base.place.name = n.to_string();
            base.place.branch = branch.clone();
            base.place.kind.name = "train".into();
            base.place.kind.lands = true;
            base.place.kind.stages = vec![];
            base.stages = vec![];
            base.current = None;
            let mut on_it = held();
            on_it.place.id = flume_seams::PlaceId::new(format!("/data/places/x/fix--{n}"));
            on_it.place.name = n.to_string();
            on_it.place.branch = format!("fix/{n}");
            on_it.place.base = branch;
            for state in [base, on_it] {
                let state = crate::tests::seeded(&world.drive, state);
                world.store.put(&state.place.id.clone(), state);
            }
        }
        let engine = world.engine();
        let read_once = |by: &str| {
            assert_eq!(
                (
                    world.store.log.count("read_every"),
                    world.drive.log.count("places_of"),
                    world.drive.log.count("places"),
                ),
                (1, 1, 0),
                "the readings of the places by {by}"
            );
            world.store.log.clear();
            world.drive.log.clear();
        };
        world.store.log.clear();
        world.drive.log.clear();
        world.telemetry.clear();
        engine.read_host();
        read_once("the host's reading");
        let signals = world.telemetry.signals();
        let [Signal::Host(reading)] = signals.as_slice() else {
            panic!("no one reading of the host: {signals:?}");
        };
        let on_places: Vec<_> = reading
            .places
            .iter()
            .filter(|standing| standing.kind == "train")
            .map(|standing| (standing.on.as_deref(), standing.count))
            .collect();
        assert_eq!(on_places, [(Some("places"), 20)]);

        let crate::Answer::List { places, .. } = engine.list(false) else {
            panic!("the list answered otherwise");
        };
        read_once("the list");
        assert_eq!(places.len(), 40);
        for base in places
            .iter()
            .filter(|place| place.name.starts_with("train"))
        {
            assert!(base.line.contains("1 on its branch"), "{}", base.line);
        }
    }

    #[test]
    fn the_hosts_reading_names_no_place() {
        // A settle of the watch's hands on one reading of the host: the
        // places standing by kind, state and whom they wait on, those
        // with nothing pending among them, and each stream's agents
        // running and room; a settle of one place, a settle of every place
        // a caller asks with no bound and the settle an acting command
        // runs first where none keeps watch none.
        use flume_seams::{PlaceId, Stream};
        let world = World::new();
        world.host.set_stream(
            "work",
            Some(Stream {
                agents: Some(4),
                ..Stream::default()
            }),
        );
        let (id, _) = begun(&world, "alder");
        for name in ["birch", "cedar"] {
            let mut waits = waiting(held(), Waits::Answer, world.host.now());
            waits.place.id = PlaceId::new(format!("/data/places/x/fix--{name}"));
            waits.place.name = name.into();
            waits.place.stream.name = "work".into();
            waits.stages[0].state = StageState::EndedShort;
            let waits = crate::tests::seeded(&world.drive, waits);
            world.store.put(&waits.place.id.clone(), waits);
        }
        world.telemetry.clear();
        world.engine().settle(Some(&id));
        let hosts = |world: &World| -> Vec<HostReading> {
            world
                .telemetry
                .signals()
                .into_iter()
                .filter_map(|signal| match signal {
                    Signal::Host(reading) => Some(reading),
                    _ => None,
                })
                .collect()
        };
        assert!(
            hosts(&world).is_empty(),
            "a settle of one place reads no host"
        );
        world.telemetry.clear();
        world.engine().settle(None);
        assert!(
            hosts(&world).is_empty(),
            "a settle of every place reads no host"
        );
        world.engine().settle_attended();
        assert!(
            hosts(&world).is_empty(),
            "an acting command's settle where none keeps watch reads no host"
        );
        let settled = world.engine().settle_every(60);
        assert!(
            matches!(&settled, crate::Answer::Settled { places, .. } if *places == [id.clone()]),
            "the watch settled the places where something is pending: {settled:?}"
        );
        let read = hosts(&world);
        assert_eq!(read.len(), 1, "{:?}", world.telemetry.signals());
        assert_eq!(
            read[0].places,
            vec![
                PlacesStanding {
                    kind: "fix".into(),
                    state: "waiting on an answer".into(),
                    on: Some("caller".into()),
                    count: 2,
                },
                PlacesStanding {
                    kind: "fix".into(),
                    state: "working".into(),
                    on: None,
                    count: 1,
                },
            ]
        );
        assert_eq!(
            read[0].streams,
            vec![
                StreamAgents {
                    stream: "default".into(),
                    running: 1,
                    room: None,
                },
                StreamAgents {
                    stream: "work".into(),
                    running: 0,
                    room: Some(4),
                },
            ]
        );
        let shown = format!("{read:?}");
        for word in [
            "alder", "birch", "cedar", "/data", REPOSITORY, "work-1", "FL-7",
        ] {
            assert!(!shown.contains(word), "{word} in {shown}");
        }
    }
    #[test]
    fn a_log_line_goes_as_a_warning() {
        // Each line flume writes to the host's log, in its own words, goes
        // as a warning too, at the time it was written.
        let world = World::new();
        let id = world.launch("one");
        world.telemetry.clear();
        world.engine().log(&format!(
            "the place {id} was not tidied in a terminal: gone"
        ));
        assert_eq!(
            world.host.logged.calls(),
            [format!("the place {id} was not tidied in a terminal: gone")]
        );
        assert_eq!(
            world.telemetry.signals(),
            [Signal::Warning {
                at: world.host.now(),
                words: format!("the place {id} was not tidied in a terminal: gone"),
            }]
        );
        world.telemetry.clear();
        world.store.refuse_host_writes(true);
        world.engine().settle_every(60);
        let warnings: Vec<String> = world
            .telemetry
            .signals()
            .into_iter()
            .filter_map(|signal| match signal {
                Signal::Warning { words, .. } => Some(words),
                _ => None,
            })
            .collect();
        assert_eq!(warnings, world.host.logged.calls()[1..], "every line goes");
        assert!(
            warnings
                .iter()
                .any(|line| line.starts_with("the host's watch was not written")),
            "{warnings:?}"
        );
    }
    #[test]
    fn a_clue_that_does_not_show_goes_as_a_warning() {
        // A settle whose clues the terminal refuses writes that line to
        // the host's log and hands it on as a warning, as every line of
        // flume's log goes.
        let world = World::new();
        world.terminal.shows_fail(true);
        let id = world.launch("one");
        world.telemetry.clear();
        let logged = world.host.logged.calls().len();
        world.engine().settle(Some(&id));
        let line = format!("the clues of {id} did not show: the terminal refused the clues");
        assert_eq!(
            &world.host.logged.calls()[logged..],
            std::slice::from_ref(&line)
        );
        let warnings: Vec<String> = world
            .telemetry
            .signals()
            .into_iter()
            .filter_map(|signal| match signal {
                Signal::Warning { words, .. } => Some(words),
                _ => None,
            })
            .collect();
        assert_eq!(warnings, [line]);
    }
}
