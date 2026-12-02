//! Each place as a state machine built from its events
//! (each-place-is-a-state-machine-built-from-its-events): a request of a
//! caller or an agent decided against the place's state, refused where no
//! transition takes it and committed before anything acts on it; the
//! reaction to the place's state, which commits what it reads of the world
//! and begins each side effect the state calls for; a side effect run again
//! where flume stopped before its outcome; and the answer of a request once
//! its state stands.
//!
//! The machine's decisions are synchronous and read no seam: [`decide`]
//! is the guard of a request against the place's state. The engine's step
//! functions run them over the seams: [`Engine::ask`], [`Engine::react`],
//! [`Engine::run_effect`] and [`Engine::conclude`], each committing through
//! the drive store seam. flume host runs each in the place's own task, one
//! at a time (flume-host-decides-each-places-events-in-turn).

use crate::acts::{Answering, Retry};
use crate::start::Starts as _;
use crate::{lock, Answer, Commit, Engine};
use flume_seams::Handed;
use flume_seams::{
    Act, EffectAct, HeldState, HoldOn, Launch, OpenEffect, Over, Phase, PlaceId, Seconds, StopKind,
};
use serde_json::Value;

pub use flume_seams::Effect;
pub use requests::{Readings, StopShortRead};

pub(crate) mod requests;

/// A request of a caller or an agent, as its command asks it.
#[derive(Clone, Debug)]
pub enum Request {
    Launch(Box<Launch>),
    Retry {
        place: PlaceId,
        target: Retry,
        words: Option<String>,
        force: bool,
        answering: Answering,
    },
    Stop {
        place: PlaceId,
        force: bool,
    },
    Finish {
        place: PlaceId,
        force: bool,
    },
    Drop {
        place: PlaceId,
        force: bool,
    },
    Done {
        place: PlaceId,
        force: bool,
    },
    Hibernate {
        place: PlaceId,
        force: bool,
    },
    Resume {
        place: PlaceId,
    },
    Tidy {
        place: Option<PlaceId>,
    },
    Answer {
        place: PlaceId,
        region: String,
        answer: String,
        by: String,
    },
    Message {
        place: PlaceId,
        words: String,
        bound: Option<Seconds>,
        answering: Answering,
    },
    Hold {
        place: PlaceId,
        on: HoldOn,
        words: String,
        bound: Option<Seconds>,
    },
    Priority {
        place: PlaceId,
        priority: i64,
    },
    Needs {
        identity: String,
        secret: String,
        words: String,
        kind: StopKind,
        to: Option<String>,
    },
}

/// A request with the id its command made, 32 hexadecimal digits from the
/// system's random source.
#[derive(Clone, Debug)]
pub struct Asked {
    pub id: String,
    pub request: Request,
}

/// Why a request is refused: the words naming the place's state, and no
/// event committed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused(pub String);

impl Request {
    /// The place the request is of, where it names one.
    pub fn place(&self) -> Option<&PlaceId> {
        match self {
            Request::Retry { place, .. }
            | Request::Stop { place, .. }
            | Request::Finish { place, .. }
            | Request::Drop { place, .. }
            | Request::Done { place, .. }
            | Request::Hibernate { place, .. }
            | Request::Resume { place }
            | Request::Answer { place, .. }
            | Request::Message { place, .. }
            | Request::Hold { place, .. }
            | Request::Priority { place, .. } => Some(place),
            Request::Tidy { place } => place.as_ref(),
            Request::Launch(_) | Request::Needs { .. } => None,
        }
    }

    /// The caller's act the request is.
    pub fn act(&self) -> Act {
        match self {
            Request::Launch(_) | Request::Retry { .. } => Act::Retry,
            Request::Stop { .. } => Act::Stop,
            Request::Finish { .. } => Act::Finish,
            Request::Drop { .. } | Request::Tidy { .. } => Act::Drop,
            Request::Done { .. } => Act::Done,
            Request::Hibernate { .. } => Act::Hibernate,
            Request::Resume { .. } => Act::Resume,
            Request::Answer { .. } => Act::Decide,
            Request::Message { .. } => Act::Message,
            Request::Hold { .. } => Act::Hold,
            Request::Priority { .. } => Act::Priority,
            Request::Needs { .. } => Act::Needs,
        }
    }

    /// The name of the request's event and its own fields.
    fn event(&self, state: &HeldState) -> Option<Commit> {
        let stage = |index: Option<usize>| {
            index
                .and_then(|index| state.stages.get(index))
                .map(|stage| stage.name.clone())
        };
        Some(match self {
            Request::Retry {
                target,
                words,
                answering,
                ..
            } => {
                // A stage named by the retry is its own, a statechart stage
                // named by its path among them.
                let named = match target {
                    Retry::Current => stage(Some(state.current.unwrap_or(0))),
                    Retry::Stage(name) => Some(name.clone()),
                    Retry::Submission => None,
                };
                Commit::of("v1.RetryAsked")
                    .with("stage", named)
                    .with("words", words)
                    .with("by", &answering.by)
                    .with("key", answering.key.as_ref().map(ToString::to_string))
            }
            Request::Stop { .. } => Commit::of("v1.StopAsked").with("stage", stage(state.current)),
            Request::Finish { .. } => {
                Commit::of("v1.FinishAsked").with("stage", stage(state.current))
            }
            Request::Drop { .. } => Commit::of("v1.DropAsked"),
            Request::Done { .. } => Commit::of("v1.DoneAsked"),
            Request::Hibernate { force, .. } => Commit::of("v1.HibernateAsked")
                .with("stage", stage(state.current))
                .with("force", force),
            Request::Resume { .. } => Commit::of("v1.ResumeAsked")
                .with("stage", stage(state.current))
                .with("words", Value::Null),
            Request::Tidy { .. } => Commit::of("v1.TidyAsked"),
            Request::Message {
                words, answering, ..
            } => Commit::of("v1.MessageAsked")
                .with("words", words)
                .with("by", &answering.by)
                .with("key", answering.key.as_ref().map(ToString::to_string)),
            // A hold, a priority, a decision's answer, a stop-short and a
            // launch are decided from what their acts read
            // (`requests`).
            Request::Answer { .. }
            | Request::Hold { .. }
            | Request::Priority { .. }
            | Request::Launch(_)
            | Request::Needs { .. } => return None,
        })
    }
}

/// What a request comes to against its place's state.
pub enum Decided {
    /// The place holds the request's id, or the transition it asks is
    /// already taken: it answers as the first did, committing nothing.
    Taken,
    /// Its event, committed before anything acts on it.
    Commit(Commit),
    /// Its act commits its event, with every fact of it, once its guards
    /// take it.
    Act,
}

/// The request `asked` decided against the place's state `state`: taken
/// where the place holds the request's id, or the transition it asks is
/// already taken, so it answers as the first did; refused, naming the
/// place's state, where no transition takes it; and otherwise its event,
/// committed before anything acts on it
/// (every-act-of-flume-is-safe-to-repeat).
pub fn decide(state: &HeldState, asked: &Asked, readings: &Readings) -> Result<Decided, Refused> {
    if state.holds_request(&asked.id) {
        return Ok(Decided::Taken);
    }
    if state.store_id().is_none() {
        return Err(Refused("the place names no trace in flume's store".into()));
    }
    let over = |state: &HeldState| {
        matches!(
            state.phase,
            Phase::Over { .. } | Phase::Gone { .. } | Phase::Tidied { .. }
        )
    };
    match &asked.request {
        Request::Done { .. } if state.place.materials.kind.lands => {
            return Err(Refused(format!(
                "the place {}'s kind lands, so it is never done; drop it instead",
                state.place.id
            )))
        }
        // A drop of a tidied place is its act's: it removes the place once
        // no end of it stands pending, and is refused, committing nothing,
        // while one does.
        Request::Drop { .. } if matches!(state.phase, Phase::Tidied { .. }) => {
            return Ok(Decided::Act)
        }
        // The work already over: the drop or the done answers as the first
        // did, committing nothing.
        Request::Drop { .. } | Request::Done { .. } if over(state) => return Ok(Decided::Taken),
        // A tidy of a place whose work is not over takes no transition: its
        // act names the place not over, and nothing is committed.
        Request::Tidy { .. } if !over(state) => return Ok(Decided::Act),
        Request::Retry { .. }
        | Request::Hold { .. }
        | Request::Answer { .. }
        | Request::Hibernate { .. }
            if state.phase != Phase::Live =>
        {
            return Err(Refused(format!(
                "the work of the place {} is over",
                state.place.id
            )))
        }
        // A statechart kind's stage is named by its path too, as the act
        // takes it.
        Request::Retry {
            target: Retry::Stage(name),
            ..
        } if !state.stages.iter().any(|stage| &stage.name == name)
            && !crate::chart::is_chart_stage(state, name) =>
        {
            return Err(Refused(format!(
                "the place {} has no stage {name}",
                state.place.id
            )))
        }
        // A stop takes a live agent, a hibernating stage, and an agent kept
        // open that hibernated while it waited on its answer, as the act
        // takes them.
        Request::Stop { .. }
            if state.live_start().is_none()
                && crate::hibernate::hibernating(state).is_none()
                && crate::hibernate::hibernated_waiting(state).is_none() =>
        {
            return Err(Refused(format!(
                "the place {} has no live agent",
                state.place.id
            )))
        }
        _ => {}
    }
    // The requests whose acts read the world first take what they read.
    let event = match &asked.request {
        Request::Hold {
            on, words, bound, ..
        } => Some(requests::hold(state, on, words, *bound, readings)?),
        Request::Priority { priority, .. } => match requests::priority(state, *priority)? {
            Some(event) => Some(event),
            None => return Ok(Decided::Taken),
        },
        Request::Answer {
            region, answer, by, ..
        } => Some(requests::answer(state, region, answer, by)?),
        Request::Needs {
            identity,
            secret,
            words,
            kind,
            to,
        } => match (&readings.stop_short, live_index(state, identity)) {
            (Some(read), Some(index)) => {
                let said = requests::Said {
                    identity,
                    secret,
                    words,
                    kind: *kind,
                    to: to.as_deref(),
                };
                Some(requests::stop_short(state, index, &said, read)?)
            }
            _ => None,
        },
        Request::Launch(_) => Some(requests::launch(state, &asked.id)),
        _ => asked.request.event(state),
    };
    Ok(match event {
        Some(event) => Decided::Commit(event.with("request", &asked.id)),
        None => Decided::Act,
    })
}

/// The index of the stage whose live start's agent is `identity`.
fn live_index(state: &HeldState, identity: &str) -> Option<usize> {
    state.stages.iter().position(|stage| {
        stage
            .start
            .as_ref()
            .is_some_and(|start| start.live && start.identity.to_string() == identity)
    })
}

/// A side effect run once more, or run where its beginning stands: its key,
/// and its outcome's event with its own facts, its failure's words where it
/// failed; or a step of it, which leaves it open to run again.
pub struct Outcome {
    pub key: String,
    pub commit: Commit,
    /// A failure that stands only while the words its effect offered
    /// stand untaken.
    pub only_untaken: bool,
    /// When the words its effect handed were sent, and read received.
    received: Option<Handed>,
    /// The events committed beside its outcome, as a make that failed
    /// leaves its place gone.
    facts: Vec<Commit>,
}

impl Outcome {
    /// The effect `key` ended with `commit`.
    pub(crate) fn of(key: &str, commit: Commit) -> Outcome {
        Outcome {
            key: key.to_string(),
            commit,
            only_untaken: false,
            received: None,
            facts: vec![],
        }
    }

    /// The outcome, `fact` committed beside it.
    pub(crate) fn with_fact(mut self, fact: Commit) -> Outcome {
        self.facts.push(fact);
        self
    }

    /// The effect `key` failed in `words`.
    pub(crate) fn failed(key: &str, words: String) -> Outcome {
        Outcome::of(key, Commit::of("v1.EffectFailed").with("words", words))
    }

    /// The effect `key` handed its words, sent at `sent_at` and read
    /// received at `received_at`.
    pub(crate) fn handed(key: &str, sent_at: Seconds, received_at: Seconds) -> Outcome {
        Outcome {
            received: Some(Handed {
                sent_at,
                received_at,
            }),
            ..Outcome::of(
                key,
                Commit::of("v1.WordsHanded")
                    .with("sent_at", sent_at)
                    .with("received_at", received_at),
            )
        }
    }

    /// A step of the effect `key`, `commit`, after which it stays open.
    pub(crate) fn step(key: &str, commit: Commit) -> Outcome {
        Outcome::of(key, commit)
    }

    /// The failure, standing only while its offered words stand untaken.
    pub(crate) fn only_untaken(self) -> Outcome {
        Outcome {
            only_untaken: true,
            ..self
        }
    }

    /// The name of the outcome's event.
    pub fn name(&self) -> &'static str {
        self.commit.name()
    }

    /// The words of its failure, where it failed.
    pub(crate) fn failure(&self) -> Option<String> {
        (self.name() == "v1.EffectFailed").then(|| {
            self.commit
                .field("words")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_string()
        })
    }

    /// When its words were sent and read received, where it handed them.
    pub(crate) fn received(&self) -> Option<Handed> {
        self.received
    }

    /// Its event.
    pub(crate) fn into_commit(self) -> Commit {
        self.commit
    }

    /// Its event and the events beside it.
    pub(crate) fn into_parts(self) -> (Commit, Vec<Commit>) {
        (self.commit, self.facts)
    }
}

impl Engine {
    /// Asks the request `asked` of the core: decided against its place's
    /// events, committed before anything acts on it, then acted on; a
    /// request whose id the place holds, or whose transition is taken,
    /// answers as the first did with no event; a refused commit refuses it,
    /// naming the store's words.
    pub fn ask(&self, asked: &Asked) -> Answer {
        // A launch and a stop-short name no place before their acts resolve
        // one: asked again, the place whose events hold the request's id is
        // the one they were asked of.
        let state = match asked.request.place() {
            Some(place) => {
                let tidied = || {
                    let tidied = self.tidied_of(place).pop()?;
                    self.held(&tidied)
                };
                // A place removed since its request was asked is found by
                // the request's id in its events.
                self.held(place)
                    .or_else(tidied)
                    .or_else(|| self.holding(&asked.id))
            }
            None if matches!(asked.request, Request::Launch(_) | Request::Needs { .. }) => {
                self.holding(&asked.id)
            }
            None => None,
        };
        if let Some(state) = state {
            let readings = Readings {
                now: self.host.now(),
                on_branch: self.on_branch_count(&state),
                ..Readings::default()
            };
            match decide(&state, asked, &readings) {
                Err(Refused(why)) => return Answer::refused(why),
                Ok(Decided::Taken) => return self.answer_again(&asked.request, &state),
                // Its event is carried by the act's first commit of the
                // place, so a request the act refuses before it commits
                // commits nothing.
                Ok(Decided::Commit(event)) => {
                    if let Some(id) = state.store_id() {
                        self.pend(id, event);
                    }
                }
                Ok(Decided::Act) => {}
            }
        }
        *lock(&self.asking) = Some(asked.id.clone());
        let answer = self.act(&asked.request);
        if let Some(why) = lock(&self.halted).take() {
            *lock(&self.pending) = None;
            *lock(&self.asking) = None;
            return Answer::refused(why);
        }
        // Taken with nothing committed of its place, its event alone.
        let pending = lock(&self.pending).take();
        if let (Some((id, event)), None) = (pending, answer.refusal()) {
            if let Some(state) = self.drive.place(&id).ok().flatten() {
                let mut state = state;
                self.hydrate(&mut state);
                if let Err(why) = self.commit_facts(&state, vec![event]) {
                    *lock(&self.asking) = None;
                    return Answer::refused(why);
                }
            }
        }
        *lock(&self.asking) = None;
        match self.take_refusal() {
            Some(why) if answer.refusal().is_none() && self.refused_whole(&asked.request) => {
                Answer::refused(why)
            }
            _ => answer,
        }
    }

    /// Whether the request committed nothing of its own, so a refused
    /// commit refuses it.
    fn refused_whole(&self, request: &Request) -> bool {
        request.place().is_some_and(|place| {
            self.held(place).is_none_or(|state| {
                !state
                    .requests
                    .keys()
                    .any(|id| self.asked_id().as_ref() == Some(id))
            })
        })
    }

    /// The request's act, as its command runs it.
    fn act(&self, request: &Request) -> Answer {
        match request {
            Request::Launch(launch) => self.launch(launch),
            Request::Retry {
                place,
                target,
                words,
                force,
                answering,
            } => self.retry_answering(place, target.clone(), words.clone(), *force, answering),
            Request::Stop { place, force } => self.stop(place, *force),
            Request::Finish { place, force } => self.finish(place, *force),
            Request::Drop { place, force } => self.drop_place(place, *force),
            Request::Done { place, force } => self.done(place, *force),
            Request::Hibernate { place, force } => self.hibernate(place, *force),
            Request::Resume { place } => self.resume(place),
            Request::Tidy { place } => self.tidy(place.as_ref()),
            Request::Answer {
                place,
                region,
                answer,
                by,
            } => self.answer_decision(place, region, answer, by),
            Request::Message {
                place,
                words,
                bound,
                answering,
            } => self.message_answering(place, words, *bound, answering),
            Request::Hold {
                place,
                on,
                words,
                bound,
            } => self.hold(place, on.clone(), words, *bound),
            Request::Priority { place, priority } => self.priority(place, *priority),
            Request::Needs {
                identity,
                secret,
                words,
                kind,
                to,
            } => self.needs_to(identity, secret, words, *kind, to.as_deref()),
        }
    }

    /// The answer of a request asked again of the place `state`, whose
    /// events hold its id or whose transition is taken: what its act
    /// answered, read from the outcomes its events hold, with the place as
    /// it stands now, or as it stood before its removal.
    fn answer_again(&self, request: &Request, state: &HeldState) -> Answer {
        match request {
            // A launch whose make failed was refused in its failure's words.
            Request::Launch(launch) => match state
                .store_id()
                .and_then(|id| self.first_failure_of(id, crate::effects::First::Make))
            {
                Some(words) => {
                    let place = self
                        .launch_location(launch)
                        .map_or_else(|_| state.place.id.clone(), PlaceId::new);
                    Answer::refused(crate::hand::not_made(&place, &words))
                }
                None => match self.held(&state.place.id) {
                    Some(_) => self.launched(&state.place.id),
                    None => {
                        let mut removed = state.clone();
                        if let Ok(location) = self.launch_location(launch) {
                            removed.place.id = PlaceId::new(&location);
                        }
                        Answer::Launched {
                            place: self.place_status(&removed),
                        }
                    }
                },
            },
            Request::Needs { .. } => crate::agent_acts::stopped_short(&state.place.id),
            // A drop, a done or a tidy is answered from its tidy's outcome,
            // as the first was, the place tidied or removed since.
            Request::Drop { place, .. } | Request::Done { place, .. } => self
                .tidied_answer(place, state, request.act())
                .unwrap_or_else(|| self.answer_of(request)),
            Request::Tidy { place: Some(place) } => self
                .tidied_answer(place, state, Act::Tidy)
                .unwrap_or_else(|| self.answer_of(request)),
            _ => self.answer_of(request),
        }
    }

    /// The answer of the act `act` of the place `place`, `state` as its
    /// events give it, read from the outcome of the last tidy its events
    /// begin; none where none was begun or it runs.
    fn tidied_answer(&self, place: &PlaceId, state: &HeldState, act: Act) -> Option<Answer> {
        let store = state.store_id()?;
        let events = self.drive.events(store).ok()?;
        let tidy = events.iter().rev().find_map(|event| {
            let effect = &event.json()["effect"];
            (event.name() == "v1.EffectBegun" && effect["act"] == "tidy")
                .then(|| effect["key"].as_str().map(str::to_string))
                .flatten()
        })?;
        self.awaited_in(place, &tidy, act, Some(store))
    }

    /// The answer of a request as its place's state stands now: what its
    /// act answers once taken.
    pub fn answer_of(&self, request: &Request) -> Answer {
        match request.place() {
            Some(place) => match self.held(place) {
                // A drop or a done of a place whose work is over answers as
                // the first did: its status, and why its tidy kept it.
                Some(state) if matches!(request, Request::Drop { .. } | Request::Done { .. }) => {
                    let kept = match &state.phase {
                        Phase::Over {
                            kept: Some(why), ..
                        } => vec![crate::KeptPlace {
                            place: place.clone(),
                            why: why.clone(),
                        }],
                        _ => vec![],
                    };
                    Answer::Acted {
                        act: request.act(),
                        place: place.clone(),
                        status: Some(self.place_status(&state)),
                        tidy: Some(crate::Tidied {
                            kept,
                            ..crate::Tidied::default()
                        }),
                    }
                }
                _ => self.acted(request.act(), place),
            },
            None => Answer::refused("the request names no place"),
        }
    }

    /// The reaction to the place's state: a settle of the place, which
    /// commits what it reads of the world and begins each side effect the
    /// state calls for, and drives no merge queue a round, which the
    /// watch's settles and a caller's do; the keys of the effects open,
    /// each begun now or left open by a restart, which
    /// [`Engine::run_effect`] runs beside the task, committing nothing, and
    /// [`Engine::conclude`] commits in it
    /// (`a-side-effect-that-commits-as-it-runs-runs-again-in-its-places-task`).
    pub fn react(&self, place: &PlaceId) -> Vec<String> {
        self.reacting
            .store(true, std::sync::atomic::Ordering::SeqCst);
        self.settle_place(place);
        self.reacting
            .store(false, std::sync::atomic::Ordering::SeqCst);
        let Some(state) = self.held(place) else {
            return vec![];
        };
        state
            .effects
            .iter()
            .filter(|(_, open)| !waits(&state, &open.act))
            .map(|(key, _)| key.clone())
            .collect()
    }

    /// Runs the open effect `key` of the place again, after a restart,
    /// through its seam, taking what its first run did: a make that finds
    /// its worktree, a start whose agent the terminal holds under its
    /// identity, a submission the merge queue holds; its outcome, which
    /// [`Engine::conclude`] commits, or none where the effect is not open,
    /// or where it waits on another place's commit, which the edge reacts
    /// the place again at (every-act-of-flume-is-safe-to-repeat).
    pub fn run_effect(&self, place: &PlaceId, key: &str) -> Option<Outcome> {
        let state = self.held(place)?;
        let OpenEffect { act, .. } = state.effects.get(key)?.clone();
        Some(match act {
            EffectAct::Tidy => self.run_tidy(&state, key),
            EffectAct::LaunchFix { number, .. } => return self.run_launch_fix(&state, key, number),
            EffectAct::Submit { .. } => self.run_submit(&state, key),
            EffectAct::Make => self.run_make(&state, key),
            EffectAct::Start { identity, .. } => {
                // A start another command still opens runs on there; it is
                // run again once that command has ended.
                let opener = state
                    .index_of(&identity)
                    .and_then(|index| state.stages[index].start.as_ref())
                    .and_then(|start| start.opening.clone());
                if opener.is_some_and(|by| by != self.host.command() && self.host.alive(&by)) {
                    return None;
                }
                self.run_start(&state, key, &identity)
            }
            EffectAct::Hand { .. } => {
                let hand = crate::hand::Hand::of(&act)?;
                self.run_hand(place, key, &hand)
            }
            EffectAct::Prompt { stage, start, .. } => self.run_prompt(&state, key, &stage, start),
            EffectAct::Trust { stage, start } => self.run_trust(&state, key, &stage, start),
            EffectAct::Remove { undo } => self.run_remove(&state, key, undo),
            EffectAct::Batch { .. } => self.run_batch(key, &act),
            EffectAct::Confirm { submission } => {
                match self
                    .bound(&state.place)
                    .ok()
                    .and_then(|bound| bound.merge_queue)
                {
                    Some(queue) => crate::effects::run_confirm(
                        queue.as_ref(),
                        &state.place.place_ref(),
                        &submission,
                        key,
                    ),
                    None => Outcome::failed(key, format!("{place} binds no merge queue")),
                }
            }
            EffectAct::CloseBranch { branch } => {
                let record = &state.place;
                match self.bound(record).ok().and_then(|bound| bound.merge_queue) {
                    Some(queue) => {
                        match queue.close(&record.materials.repository, &branch, &record.base) {
                            flume_seams::BranchClosed::Kept { reason } => {
                                Outcome::failed(key, reason)
                            }
                            _ => Outcome::of(key, Commit::of("v1.BranchClosed")),
                        }
                    }
                    None => Outcome::failed(key, format!("{place} binds no merge queue")),
                }
            }
            EffectAct::Ready { then } => {
                let bound = match self.bound(&state.place) {
                    Ok(bound) => bound,
                    Err(why) => return Some(Outcome::failed(key, why)),
                };
                let readiness = bound
                    .place
                    .ready(&state.place.place_ref(), &state.place.base_revision);
                Outcome::of(key, self.readiness_ran(&state, &readiness, then.as_ref()).0)
            }
            EffectAct::Close { stage, start, .. } => {
                let started = state
                    .stages
                    .iter()
                    .find(|held| held.name == stage)
                    .and_then(|held| held.start.clone())
                    .filter(|held| held.n == start);
                match started {
                    Some(started) => self.run_close(key, &started),
                    None => Outcome::failed(
                        key,
                        format!("the stage {stage} of {place} holds no start {start}"),
                    ),
                }
            }
            EffectAct::Show => self.run_show(&state, key),
            EffectAct::OpenBranch { branch } => self.run_open_branch(&state, key, &branch),
        })
    }

    /// Commits the outcome of an effect, decided against the place's state:
    /// nothing where the effect is not open, so an outcome is committed
    /// once.
    pub fn conclude(&self, place: &PlaceId, outcome: Outcome) -> bool {
        let act = self
            .held(place)
            .and_then(|state| state.effects.get(&outcome.key).map(|open| open.act.clone()));
        if let Some(hand) = act.as_ref().and_then(crate::hand::Hand::of) {
            let key = outcome.key.clone();
            return self.conclude_hand(place, &key, &hand, outcome);
        }
        if let Some(EffectAct::Remove { .. }) = act {
            return self.conclude_removal(place, outcome);
        }
        let key = outcome.key.clone();
        // A readiness an act began beside the task goes on, where it
        // passed, with what follows it, here in the place's task.
        let opened = matches!(act, Some(EffectAct::OpenBranch { .. }));
        let undone = matches!(act, Some(EffectAct::CloseBranch { .. }));
        let made = matches!(act, Some(EffectAct::Make));
        let closed = match &act {
            Some(EffectAct::Close {
                stage,
                start,
                serves,
            }) => Some((stage.clone(), *start, *serves)),
            _ => None,
        };
        let tidied = act.as_ref() == Some(&EffectAct::Tidy);
        let submitted = matches!(act, Some(EffectAct::Submit { .. }));
        let batched = match &act {
            Some(EffectAct::Batch {
                recipient,
                claimed,
                keys,
                ..
            }) => Some((recipient.clone(), *claimed, keys.clone())),
            _ => None,
        };
        let handed = outcome.commit.field("handed") == Some(&serde_json::Value::Bool(true));
        let handed_words = outcome
            .commit
            .field("words")
            .and_then(serde_json::Value::as_str)
            .map(str::to_string)
            .or_else(|| outcome.failure());
        let prompted = match &act {
            Some(EffectAct::Prompt { stage, start, .. }) => Some((stage.clone(), *start)),
            _ => None,
        };
        // A start whose agent opened is sent its prompt at once where it
        // said it started and waits, its receipt read by the settles after.
        let opened_agent = matches!(act, Some(EffectAct::Start { .. }))
            && outcome.commit.name() == "v1.AgentStarted"
            && outcome.commit.field("opened") == Some(&serde_json::Value::Bool(true));
        let removed = outcome.commit.field("removed") == Some(&serde_json::Value::Bool(true));
        let failure = outcome.failure();
        let then = match act {
            Some(EffectAct::Ready { then: Some(then) }) => Some(then),
            _ => None,
        };
        let failed = outcome.failure().is_some();
        let goes_on = !failed && outcome.commit.field("state").is_none();
        let (commit, facts) = outcome.into_parts();
        let ended = self.end_effect(place, &key, commit, facts).is_some();
        // A base place whose branch the merge queue would not open never
        // stood: it is removed.
        if ended && failed && opened {
            self.remove_place(place);
        }
        // An undo's close of a base place's branch, run again after a
        // restart, ends the undo: the place is removed once no effect of
        // it is open, closed or kept, as the undo that began it removes it.
        if ended
            && undone
            && self
                .held(place)
                .is_some_and(|state| state.effects.is_empty())
        {
            self.remove_place(place);
        }
        // A submit the merge queue decided at once acts on its outcome, read
        // from its `Submitted` in the place's state, and confirms it once
        // acted on.
        if ended && submitted {
            self.decided_outcome(place);
        }
        // A make goes on as its launch: a standing role's checkouts made
        // start its first stage, any other place's make its readiness; a
        // standing role's whose checkouts could not be made is removed.
        if ended && made {
            let role = self
                .held(place)
                .is_some_and(|state| state.place.standing_role());
            match (failed, role) {
                (true, true) => {
                    self.remove_place(place);
                }
                (true, false) => {}
                (false, true) => {
                    let _ = self.role_after_make(place);
                }
                (false, false) => {
                    let _ = self.ready_after_make(place);
                }
            }
        }
        if let (true, true, Some(then)) = (ended, goes_on, then) {
            self.ready_then(place, &then);
        }
        // A close goes on with the step for the request it served, or for
        // its failure, read from the place's state.
        if let (true, Some((stage, start, serves))) = (ended, closed) {
            match &failure {
                Some(words) => self.close_failed(place, &stage, start, &serves, words),
                None => self.after_close(place, &stage, start, &serves),
            }
        }
        if ended && opened_agent {
            self.deliver(place, None);
        }
        // A prompt the terminal would not send reads its start never
        // begun, the terminal's words a failure of the place's.
        if let (true, Some((stage, start)), Some(words)) = (ended, &prompted, &failure) {
            self.prompt_refused(place, stage, *start, words);
        }
        // A batch's send is recorded handed, or its claim let go of.
        if let (true, Some((recipient, claimed, keys))) = (ended, &batched) {
            self.batch_ended(recipient, *claimed, keys, handed, handed_words.as_deref());
        }
        // A tidy goes on, where it removed the place's worktree and branch,
        // with the place's removal from the tables.
        if ended && tidied && failure.is_none() {
            self.tidy_ended(place, removed);
        }
        ended
    }
}

/// Whether the effect `act` of the place `state` waits for another to end
/// before it runs: a close of an agent whose start is still opening it,
/// so no close runs before the open it ends.
fn waits(state: &HeldState, act: &EffectAct) -> bool {
    let EffectAct::Close { stage, start, .. } = act else {
        return false;
    };
    let identity = state
        .stages
        .iter()
        .find(|held| &held.name == stage)
        .and_then(|held| held.start.as_ref())
        .filter(|held| held.n == *start)
        .map(|held| &held.identity);
    state.effects.values().any(|open| {
        matches!(&open.act, EffectAct::Start { identity: opening, .. } if Some(opening) == identity)
    })
}

/// The answer of `request` once its state stands, as the engine reads it.
pub fn answer(engine: &Engine, request: &Request) -> Answer {
    engine.answer_of(request)
}

/// The work over by `over`, as a drop or a done leaves the place.
pub fn over_by(request: &Request) -> Option<Over> {
    match request {
        Request::Drop { .. } => Some(Over::Dropped),
        Request::Done { .. } => Some(Over::Done),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../tests/machine.rs"]
mod tests;
