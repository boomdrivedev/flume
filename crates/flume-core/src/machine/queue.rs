//! One turn of a place, apart from the stores: what it is decided on, and
//! what the decision writes. flume host's queue of the place and an engine
//! with no queue take the same turn
//! (the-state-of-each-thing-comes-from-its-events-and-one-function-decides-it).

use super::asks::requests;
use super::closing::Closing;
use super::decide::{Ask, Step, Told};
use super::going::Going;
use super::materials::Material;
use super::state::OpenAct;
use super::turn::Turn;
use crate::deliveries::{owed_deliveries, StoreEvents};
use crate::held::{record_ends, refresh_waiting, room_waits};
use crate::joined::{At, Changed, HeldStates, SharedState, Writes};
use flume_events::v10::CallOutcome;
use flume_seams::{host_store, HeldState, Phase, Seconds};
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use weir_decide::{Act, Decide, Decision, End, Message};

/// What a turn of a place is decided on: the place as its events stand, and
/// what flume read around it.
pub struct Standing {
    pub(crate) at: At,
    /// The one time of the turn, which each of its events names.
    pub(crate) now: Seconds,
    /// A secret text that the host drew for the turn.
    pub(crate) random: String,
    /// What no event names of this computer.
    pub(crate) known: crate::machine::words::Known,
    /// The open acts of the place that this process began.
    pub(crate) begun: BTreeSet<String>,
    /// How many places are being made or live on a base place's branch.
    pub(crate) on_branch: Option<usize>,
    /// The deliveries of the drive's store, and how long one for a new end
    /// stands. None where the store takes no deliveries.
    pub(crate) deliveries: Option<(Arc<StoreEvents>, Seconds)>,
}

/// What a turn decided.
pub(crate) struct Decided<T> {
    pub told: T,
    /// None where nothing of the place changes.
    pub change: Option<Change>,
}

pub(crate) struct Change {
    pub changed: Changed,
    /// The deliveries of the new ends, which go to the drive's store in the
    /// same write.
    pub with: Vec<flume_seams::Event>,
    /// The key of each of them.
    pub keys: Vec<String>,
    /// Why an end has no delivery, for flume's log.
    pub refused: Vec<String>,
}

/// What is asked of a place: a change of its state, or a step of its going.
#[derive(Clone, Debug)]
pub(crate) enum Asks {
    Of(Ask),
    Going(Going),
    Closing(Closing),
    /// The setup that a stop cut off goes on.
    SetupGoesOn,
}

impl Standing {
    /// Decides `ask` for `cause`. Or why the place does not take it: nothing
    /// but its going is asked of a place whose launch was refused, no setup
    /// begins once the place's work is over, and nothing starts or is retried
    /// while its setup runs.
    pub(crate) fn asked(&self, cause: &str, ask: &Asks) -> Result<Decided<Told>, String> {
        let step = |changed: Option<Changed>| Decided {
            told: Box::new(()) as Told,
            change: changed.map(|changed| Change {
                changed,
                with: vec![],
                keys: vec![],
                refused: vec![],
            }),
        };
        let state = self.at.state();
        let place = &state.held.place.id;
        let ask = match ask {
            Asks::Going(going) => return Ok(step(self.going(cause, going)?)),
            _ if state.refused => {
                return Err(format!("the launch of the place {place} was refused"));
            }
            Asks::Closing(closing) => return Ok(step(self.closing(cause, closing))),
            Asks::SetupGoesOn => return self.setup_goes_on(cause),
            Asks::Of(ask) => ask,
        };
        let setup = matches!(ask, Ask::Requests(requests::Ask::SetupBegins(_)));
        if setup && !matches!(state.held.phase, Phase::Making { .. } | Phase::Live) {
            return Err(format!("the work of the place {place} is over"));
        }
        self.beside_setup(ask)?;
        self.decided(cause, |held, now| super::decide::decide(held, ask, now))
    }

    /// Decides by `decide` what becomes of the place, for `cause`. Or why its
    /// events cannot say it. Nothing is written.
    pub(crate) fn decided<T>(
        &self,
        cause: &str,
        decide: impl FnOnce(&mut HeldState, Seconds) -> Step<T>,
    ) -> Result<Decided<T>, String> {
        let was = self.at.held();
        let mut next = was.clone();
        let told = match decide(&mut next, self.now) {
            Step::Keep(told) => return Ok(Decided { told, change: None }),
            Step::Write(told) => told,
        };
        let owes = self.deliveries.is_some() && crate::deliveries::owes(&next);
        if next == *was && !owes {
            return Ok(Decided { told, change: None });
        }
        self.stamp(was, &mut next);
        let (mut with, mut keys, mut refused) = (vec![], vec![], vec![]);
        if let Some((events, span)) = &self.deliveries {
            let known = crate::joined::known(&next, &self.known);
            let owed = owed_deliveries(&next, events, *span, &known);
            refused = owed.refused;
            for record in owed.records {
                next.ends[record.at].delivery_recorded = true;
                if let Some(delivery) = record.delivery {
                    let event = flume_seams::event_of_delivery(&delivery.into())?;
                    with.push(event);
                    keys.push(record.key);
                }
            }
        }
        let changed = self.at.changed(&next, &self.writes(cause))?;
        Ok(Decided {
            told,
            change: Some(Change {
                changed,
                with,
                keys,
                refused,
            }),
        })
    }

    /// Ends `act`, which an earlier run of flume host began and nobody saw
    /// end, or leaves it to the place's settle: that looks for an answer's
    /// words in the agent, and for the exit of an agent that is closed, and
    /// ends these two itself.
    pub(crate) fn left(&self, act: &OpenAct, cause: &str, words: &str) -> Option<Changed> {
        self.found(act, cause, false, words)
    }

    /// Ends `act`, which an earlier run of flume host began, as a look at
    /// what it changes found it: `done`, or not. It leaves the same acts to
    /// the place's settle as [`Standing::left`].
    fn found(&self, act: &OpenAct, cause: &str, done: bool, words: &str) -> Option<Changed> {
        let settled = matches!(act.kind.as_str(), "send_message" | "close_agent");
        let result = match done {
            true => CallOutcome::Done,
            false => CallOutcome::Failed,
        };
        (!(settled && act.given) || act.prompt)
            .then(|| self.act_ended(cause, &act.id, result, words))
    }

    /// Ends `act`, which has no end `after` its limit, or writes nothing
    /// where its end would change the place under whoever still does it: an
    /// agent that opens or closes, and words that are handed to one. Each of
    /// their calls has a bound of its own, and its asker or the place's
    /// settle ends the act.
    fn past_limit(&self, act: &OpenAct, after: Duration) -> Option<Changed> {
        let goes_on = matches!(
            act.kind.as_str(),
            "open_agent" | "close_agent" | "send_message"
        );
        (!goes_on || act.prompt).then(|| {
            let words = format!("it took more than {} s", after.as_secs());
            self.act_ended(&act.id, &act.id, CallOutcome::TimedOut, &words)
        })
    }

    /// Ends the act `id`, which nobody of this run told the end of, with
    /// `result` and `words`. Its state is then what the next settle of the
    /// place reads the truth of
    /// (an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated).
    fn act_ended(&self, cause: &str, id: &str, result: CallOutcome, words: &str) -> Changed {
        self.turned(cause, |turn| turn.act_ended(id, result, Some(words)))
    }

    /// What `turn` writes of the place for `cause`.
    pub(crate) fn turned(&self, cause: &str, turn: impl FnOnce(&mut Turn)) -> Changed {
        self.at.turned(&self.writes(cause), turn)
    }

    fn writes(&self, cause: &str) -> Writes {
        Writes {
            now: self.now,
            cause: cause.to_string(),
            random: self.random.clone(),
            known: self.known.clone(),
            with: vec![],
        }
    }

    /// Prepares `next` for its write:
    ///
    /// - Each stage is stamped with since when it is in its state, and the
    ///   place with since when it waits on its caller, where the decision
    ///   changed them, so status says it
    ///   (a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes).
    /// - A base place's wait is read from the live places on its branch.
    /// - Each end that the state shows is recorded.
    fn stamp(&self, was: &HeldState, next: &mut HeldState) {
        let now = self.now;
        // Nothing of a place whose work is over waits for room.
        let open = matches!(next.phase, Phase::Making { .. } | Phase::Live);
        for (index, stage) in next.stages.iter_mut().enumerate() {
            if !open {
                crate::start::end_wait(stage);
            }
            if was.stages.get(index).map(|was| was.state) != Some(stage.state) {
                stage.since = Some(now);
            }
        }
        let submission = &mut next.submission;
        if submission.waiting.is_none() {
            submission.waiting_since = None;
        } else if submission.waiting != was.submission.waiting {
            submission.waiting_since = Some(now);
        }
        refresh_waiting(next, now, self.on_branch);
        record_ends(next, now);
        room_waits(next, now);
    }
}

/// What asks a turn of a place, and what its asker is told.
pub struct Asked {
    ask: Asks,
    told: Mutex<Option<Answered>>,
}

/// What a turn answered its asker.
pub(crate) struct Answered {
    pub told: Told,
    /// The place as the turn found it.
    pub was: SharedState,
    /// Whether the turn changed the place, and the keys of the deliveries
    /// that it wrote.
    pub wrote: Option<Vec<String>>,
    pub refused: Vec<String>,
}

impl Asked {
    pub(crate) fn new(ask: Asks) -> Arc<Asked> {
        Arc::new(Asked {
            ask,
            told: Mutex::default(),
        })
    }

    /// What the last turn that decided the ask answered.
    pub(crate) fn answered(&self) -> Option<Answered> {
        self.told
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
    }
}

/// Where flume host gives each place its turns: the queues of its places. An
/// engine with none takes each turn itself.
pub trait Turns: Send + Sync {
    /// Has the queue of the place `id`, whose events the store of `drive`
    /// holds, decide `asked` for `cause`, and returns once what it wrote
    /// stands. Or why there is no answer, and nothing is known to be written.
    fn turn(&self, drive: &str, id: &str, cause: &str, asked: Arc<Asked>) -> Result<(), String>;

    /// Has the queue of the place `id` take up the acts that its launch
    /// began in the store of `drive`, so their limits count from now on.
    fn launched(&self, drive: &str, id: &str);
}

/// An event of a place as its queue writes it: one for the store of the
/// place's drive, or one for the computer's own.
#[derive(Clone, Debug)]
pub struct PlaceEvent {
    pub event: Stored,
    /// The id of the request or the act that it comes from.
    pub cause: Option<String>,
    /// The texts that the events of its turn name, which are written before
    /// any of them.
    pub materials: Arc<[Material]>,
}

impl PlaceEvent {
    /// The place that it is of, by its id in the stores.
    pub fn place(&self) -> Option<&str> {
        match &self.event {
            Stored::Drive(event) => event.place(),
            Stored::Host(event) => event.place(),
        }
    }
}

#[derive(Clone, Debug)]
#[allow(clippy::large_enum_variant)] // A turn holds a few of them.
pub enum Stored {
    Drive(flume_seams::Event),
    Host(host_store::Event),
}

/// flume's one function on the queues of its places. It keeps in `states`
/// what the process remembers of a place and no event says.
pub struct Places {
    pub states: Arc<HeldStates>,
}

/// How an act came to its end, as the queue hears it: the turn of whoever ran
/// it recorded what became of it, or the look at it after a restart found
/// these words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActCame {
    Recorded,
    /// What the act changes shows that it was `done`, or that it was not.
    Found {
        done: bool,
        words: String,
    },
    NotKnown(String),
}

/// The act `of` for weir: its limit is the one that its event names.
pub fn act_of(of: &OpenAct) -> Act<OpenAct> {
    Act::new(of.id.clone(), Duration::from_secs(of.limit), of.clone())
}

impl Decide for Places {
    /// A place, by its id in the stores.
    type Thing = String;
    /// None where the stores hold no such place.
    type State = Option<Standing>;
    type Request = Arc<Asked>;
    type Refusal = String;
    type Event = PlaceEvent;
    type Job = OpenAct;
    type Outcome = ActCame;

    fn decide(
        &self,
        id: &String,
        standing: &Option<Standing>,
        message: &Message<Self>,
    ) -> Result<Decision<Self>, String> {
        let Some(standing) = standing else {
            return Ok(Decision::new());
        };
        match message {
            Message::Request { id: cause, request } => {
                let decided = standing.asked(cause, &request.ask)?;
                let mut answered = Answered {
                    told: decided.told,
                    was: standing.at.held().clone(),
                    wrote: None,
                    refused: vec![],
                };
                let mut decision = Decision::new();
                if let Some(change) = decided.change {
                    answered.wrote = Some(change.keys);
                    answered.refused = change.refused;
                    decision = self.writes(id, cause, standing, change.changed, change.with);
                }
                let mut told = request.told.lock().unwrap_or_else(PoisonError::into_inner);
                *told = Some(answered);
                Ok(decision)
            }
            Message::Unfinished(act) => Ok(Decision::new().retry(act.clone())),
            Message::Ended { act, end } => {
                let mut acts = standing.at.state().acts.iter();
                let Some(open) = acts.find(|open| open.id == act.id()) else {
                    return Ok(Decision::new());
                };
                let changed = match end {
                    End::Done(ActCame::Recorded) => None,
                    End::Done(ActCame::Found { done, words }) => {
                        standing.found(open, act.id(), *done, words)
                    }
                    End::Done(ActCame::NotKnown(words))
                    | End::Unknown(words)
                    | End::Panicked(words) => standing.left(open, act.id(), words),
                    End::TimedOut { after, .. } => standing.past_limit(open, *after),
                };
                let Some(changed) = changed else {
                    return Ok(Decision::new());
                };
                Ok(self.writes(id, act.id(), standing, changed, vec![]))
            }
            Message::Stored(_) | Message::News | Message::EventsConfirmed => Ok(Decision::new()),
        }
    }

    fn unfinished(&self, standing: &Option<Standing>) -> Vec<Act<OpenAct>> {
        let acts = standing
            .iter()
            .flat_map(|standing| &standing.at.state().acts);
        acts.map(act_of).collect()
    }
}

impl Places {
    /// The decision that writes `changed`, and then `with` to the drive's
    /// store. Each act that it begins runs once its event stands.
    fn writes(
        &self,
        id: &str,
        cause: &str,
        standing: &Standing,
        changed: Changed,
        with: Vec<flume_seams::Event>,
    ) -> Decision<Places> {
        let materials: Arc<[Material]> = changed.written.materials.into();
        let event = |event: Stored| PlaceEvent {
            event,
            cause: Some(cause.to_string()),
            materials: materials.clone(),
        };
        let begun = |event: &flume_seams::Event| {
            let flume_seams::Event::ExternalCallStarted(of) = event else {
                return None;
            };
            let mut open = changed.state.acts.iter();
            open.find(|open| open.id == *of.call_id).map(act_of)
        };
        let mut decision = Decision::new();
        let mut acts = vec![];
        for of in changed.written.local {
            decision = decision.write_on_host(event(Stored::Host(of)));
        }
        for of in changed.written.events.into_iter().chain(with) {
            decision = match begun(&of) {
                Some(act) => {
                    acts.push(act.id().to_string());
                    decision.begin(event(Stored::Drive(of)), act)
                }
                None => decision.write(event(Stored::Drive(of))),
            };
        }
        // An act that ends here counts as this process's own until its end
        // stands, which the place's next turn finds.
        let mut open = changed.state.acts.clone();
        open.extend(standing.at.state().acts.iter().cloned());
        self.states.begin(id, acts, &open);
        self.states.expect(id, standing.at.version(), changed.state);
        decision
    }
}

#[cfg(test)]
#[path = "../tests/queue.rs"]
mod tests;
