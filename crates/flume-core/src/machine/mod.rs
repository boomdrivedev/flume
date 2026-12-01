//! Each place as a state machine built from its events
//! (each-place-is-a-state-machine-built-from-its-events; design 4): a
//! request of a caller or an agent decided against the place's state,
//! refused where no transition takes it and committed before anything
//! acts on it; the reaction to the place's state, which commits what it
//! reads of the world and begins each side effect the state calls for; a
//! side effect run again where flume stopped before its outcome; and the
//! answer of a request once its state stands.
//!
//! The machine's decisions are synchronous and read no seam: [`decide`]
//! is the guard of a request against the place's state. The engine's step
//! functions run them over the seams: [`Engine::ask`], [`Engine::react`],
//! [`Engine::run_effect`] and [`Engine::conclude`], each committing through
//! the drive store seam. flume host runs each in the place's own task, one
//! at a time (flume-host-decides-each-places-events-in-turn).

use crate::acts::{Answering, Retry};
use crate::{lock, Answer, Commit, Engine};
use flume_seams::{
    place_event, Act, EffectAct, Event, HeldState, HoldOn, Launch, OpenEffect, Over, Parts, Phase,
    PlaceId, Seconds, StageState, StopKind,
};
use serde_json::{json, Map, Value};

pub use flume_seams::Effect;

/// A request of a caller or an agent, as its command asks it (design 4).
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
/// system's random source (design 4, 8).
#[derive(Clone, Debug)]
pub struct Asked {
    pub id: String,
    pub request: Request,
}

/// Why a request is refused: the words naming the place's state, and no
/// event committed (design 4).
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

    /// The name of the request's event and its own fields (design 3).
    fn event(&self, state: &HeldState) -> (&'static str, Map<String, Value>) {
        let stage = |index: Option<usize>| {
            index
                .and_then(|index| state.stages.get(index))
                .map(|stage| stage.name.clone())
        };
        let fields = |value: Value| match value {
            Value::Object(fields) => fields,
            _ => Map::new(),
        };
        match self {
            Request::Retry { target, words, .. } => {
                let index = match target {
                    Retry::Current => Some(state.current.unwrap_or(0)),
                    Retry::Stage(name) => state.stages.iter().position(|stage| &stage.name == name),
                    Retry::Submission => None,
                };
                (
                    "v1.RetryAsked",
                    fields(json!({"stage": stage(index), "words": words})),
                )
            }
            Request::Stop { .. } => (
                "v1.StopAsked",
                fields(json!({"stage": stage(state.current)})),
            ),
            Request::Finish { .. } => (
                "v1.FinishAsked",
                fields(json!({"stage": stage(state.current)})),
            ),
            Request::Drop { .. } => ("v1.DropAsked", Map::new()),
            Request::Done { .. } => ("v1.DoneAsked", Map::new()),
            Request::Hibernate { force, .. } => (
                "v1.HibernateAsked",
                fields(json!({"stage": stage(state.current), "force": force})),
            ),
            Request::Resume { .. } => (
                "v1.ResumeAsked",
                fields(json!({"stage": stage(state.current), "words": null})),
            ),
            Request::Tidy { .. } => ("v1.TidyAsked", Map::new()),
            Request::Answer {
                region, answer, by, ..
            } => (
                "v1.AnswerGiven",
                fields(json!({"question": region, "words": answer, "by": by})),
            ),
            Request::Message {
                words, answering, ..
            } => (
                "v1.MessageAsked",
                fields(json!({"words": words, "by": answering.by})),
            ),
            Request::Hold {
                on, words, bound, ..
            } => (
                "v1.HoldAsked",
                fields(json!({
                    "on": match on {
                        HoldOn::Stage { stage } => stage.clone(),
                        HoldOn::Submission => "submission".into(),
                        HoldOn::Waiting => "waiting".into(),
                    },
                    "put": true,
                    "words": words,
                    "bound": bound,
                })),
            ),
            Request::Priority { priority, .. } => {
                ("v1.PriorityAsked", fields(json!({"given": priority})))
            }
            Request::Launch(_) | Request::Needs { .. } => ("v1.LaunchAsked", Map::new()),
        }
    }
}

/// The request `asked` decided against the place's state `state`, as its
/// events give it, at `now`: no event where the place holds the request's
/// id, or the transition it asks is already taken, so it answers as the
/// first did; refused, naming the place's state, where no transition takes
/// it; and otherwise its event, committed before anything acts on it
/// (every-act-of-flume-is-safe-to-repeat; design 4).
pub fn decide(state: &HeldState, asked: &Asked, now: Seconds) -> Result<Vec<Event>, Refused> {
    if state.holds_request(&asked.id) {
        return Ok(vec![]);
    }
    let place = state
        .store_id()
        .map(str::to_string)
        .ok_or_else(|| Refused("the place names no trace in flume's store".into()))?;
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
        // The work already over: the drop or the done answers as the first
        // did, committing nothing.
        Request::Drop { .. } | Request::Done { .. } if over(state) => return Ok(vec![]),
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
        Request::Stop { .. }
            if !state.stages.iter().any(|stage| {
                stage.start.as_ref().is_some_and(|start| start.live)
                    || stage.state == StageState::Hibernating
            }) =>
        {
            return Err(Refused(format!(
                "the place {} has no live agent",
                state.place.id
            )))
        }
        _ => {}
    }
    let (name, mut fields) = asked.request.event(state);
    fields.insert("request".into(), json!(asked.id));
    let event = place_event(name, &place, now, fields, &Parts::default()).map_err(Refused)?;
    Ok(vec![event])
}

/// A side effect run once more, or run where its beginning stands: its
/// key, the outcome's event, the words of its failure where it failed,
/// and what it sets of the place (design 5).
pub struct Outcome {
    pub key: String,
    pub name: &'static str,
    pub words: Option<String>,
    pub set: Box<dyn FnOnce(&mut HeldState) + Send>,
}

impl Outcome {
    /// The effect `key` ended with `name`, setting nothing more.
    fn of(key: &str, name: &'static str) -> Outcome {
        Outcome {
            key: key.to_string(),
            name,
            words: None,
            set: Box::new(|_| {}),
        }
    }

    /// The effect `key` failed in `words`.
    fn failed(key: &str, words: String) -> Outcome {
        Outcome {
            key: key.to_string(),
            name: "v1.EffectFailed",
            words: Some(words),
            set: Box::new(|_| {}),
        }
    }
}

impl Engine {
    /// Asks the request `asked` of the core: decided against its place's
    /// events, committed before anything acts on it, then acted on; a
    /// request whose id the place holds, or whose transition is taken,
    /// answers as the first did with no event; a refused commit refuses
    /// it, naming the store's words (design 4, 8).
    pub fn ask(&self, asked: &Asked) -> Answer {
        if let Some(place) = asked.request.place() {
            let tidied = || {
                let tidied = self.tidied_of(place).pop()?;
                self.held(&tidied)
            };
            if let Some(state) = self.held(place).or_else(tidied) {
                match decide(&state, asked, self.host.now()) {
                    Err(Refused(why)) => return Answer::refused(why),
                    Ok(events) if events.is_empty() => return self.answer_of(&asked.request),
                    Ok(events) => {
                        if let Err(why) = self.drive.commit(&events) {
                            return Answer::refused(why);
                        }
                    }
                }
            }
        }
        *lock(&self.asking) = Some(asked.id.clone());
        let answer = self.act(&asked.request);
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

    /// The answer of a request as its place's state stands now: what its
    /// act answers once taken (design 4).
    pub fn answer_of(&self, request: &Request) -> Answer {
        match request.place() {
            Some(place) => match self.held(place) {
                Some(state) if matches!(request, Request::Drop { .. } | Request::Done { .. }) => {
                    Answer::Acted {
                        act: request.act(),
                        place: place.clone(),
                        status: Some(self.place_status(&state)),
                        tidy: Some(crate::Tidied::default()),
                    }
                }
                _ => self.acted(request.act(), place),
            },
            None => Answer::refused("the request names no place"),
        }
    }

    /// The reaction to the place's state: a settle of the place, which
    /// commits what it reads of the world and begins and runs each side
    /// effect the state calls for; the keys of the effects left open, which
    /// [`Engine::run_effect`] runs again (design 4, 7).
    pub fn react(&self, place: &PlaceId) -> Vec<String> {
        self.settle_place(place);
        self.open_effects(place)
    }

    /// The keys of the place's effects begun and not ended, in order.
    pub fn open_effects(&self, place: &PlaceId) -> Vec<String> {
        self.held(place)
            .map(|state| state.effects.keys().cloned().collect())
            .unwrap_or_default()
    }

    /// Runs the open effect `key` of the place again, after a restart,
    /// through its seam, taking what its first run did: a make that finds
    /// its worktree, a start whose agent the terminal holds under its
    /// identity, a submission the merge queue holds; its outcome, which
    /// [`Engine::conclude`] commits, or none where the effect is not open
    /// (every-act-of-flume-is-safe-to-repeat; design 5).
    pub fn run_effect(&self, place: &PlaceId, key: &str) -> Option<Outcome> {
        let state = self.held(place)?;
        let OpenEffect { act, .. } = state.effects.get(key)?.clone();
        Some(match act {
            EffectAct::Make => {
                let _ = self.make_effect(place, key);
                return None;
            }
            EffectAct::Start { identity, .. } => {
                let start = state
                    .stages
                    .iter()
                    .filter_map(|stage| stage.start.as_ref())
                    .find(|start| start.identity == identity)?
                    .clone();
                let opened =
                    self.read_agent(place, &start).state != flume_seams::AgentState::Stopped;
                if opened {
                    Outcome {
                        set: Box::new(move |held: &mut HeldState| {
                            if let Some(start) = held
                                .stages
                                .iter_mut()
                                .filter_map(|stage| stage.start.as_mut())
                                .find(|start| start.identity == identity)
                            {
                                start.opening = None;
                            }
                        }),
                        ..Outcome::of(key, "v1.AgentStarted")
                    }
                } else {
                    Outcome::failed(
                        key,
                        format!("flume stopped before the agent {identity} was opened"),
                    )
                }
            }
            EffectAct::LaunchFix { number, .. } => {
                self.launch_fix(place, number, None);
                return None;
            }
            EffectAct::Tidy => {
                let mut tidied = crate::Tidied::default();
                self.tidy_place(place, &mut tidied);
                return None;
            }
            other => Outcome::failed(
                key,
                format!(
                    "flume stopped before its {} ended, and runs it again at no restart",
                    other.word()
                ),
            ),
        })
    }

    /// Commits the outcome of an effect, decided against the place's
    /// state: nothing where the effect is not open, so an outcome is
    /// committed once (design 4, 5).
    pub fn conclude(&self, place: &PlaceId, outcome: Outcome) -> bool {
        let Outcome {
            key,
            name,
            words,
            set,
        } = outcome;
        let mut set = Some(set);
        let mut commit = Commit::of(name);
        if let Some(words) = words {
            commit = commit.with("words", words);
        }
        self.end_effect(place, &key, commit, |held| {
            if let Some(set) = set.take() {
                set(held);
            }
        })
        .is_some()
    }
}

/// The answer of `request` once its state stands, as the engine reads it
/// (design 4).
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
