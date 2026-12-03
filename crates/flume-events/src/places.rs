//! What flume's store gives of each place, [`PlaceFacts`], the fold that
//! makes them from the store's events, [`Places::apply`], and the guard
//! that holds a commit's launches, ends, runs and ends of runs against the
//! places a store holds, [`Places::admit`]: the one meaning of the events
//! in Rust
//! (each-place-is-a-state-machine-built-from-its-events,
//! each-event-of-a-place-holds-its-own-facts).

use crate::{v1, Event};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// The lease a place runs under: its launch and the lease's number.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct LeaseFacts {
    pub launch: String,
    pub number: i64,
}

/// A place's launch, as `PlaceLaunched` gives it: its name, its kind's
/// identity as its source spells it, its repository, its branch and base,
/// and the launch's time, `launched_at`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaunchFacts {
    pub name: String,
    /// The kind's identity, `<source>/<name>@<version>`.
    pub kind: String,
    /// The repository's `owner/name`, where its clone has a forge origin.
    pub repository: Option<String>,
    pub branch: String,
    pub base: String,
    pub launched_at: String,
}

/// A place's end, as `PlaceEnded` gives it: its outcome, the commit that
/// landed, and when flume read or took it, `ended_at`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndedFacts {
    /// `landed`, `dropped`, `done` or `refused`.
    pub outcome: String,
    pub commit: Option<String>,
    pub ended_at: String,
}

/// A stage of a place, by its name, unique within its place, with each of
/// its runs in order of their numbers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageFacts {
    pub name: String,
    pub runs: Vec<RunFacts>,
}

/// A run of a stage, as `StageStarted` gives it: its id, its number within
/// its stage from 1, when flume took its start, and each of its ends in
/// order of their numbers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunFacts {
    pub run_id: String,
    pub run: i64,
    pub started_at: String,
    pub ends: Vec<RunEndFacts>,
}

/// An end of a run, as `StageEnded` gives it: its number within its run
/// from 1, its outcome, and when flume read it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunEndFacts {
    pub end: i64,
    /// `delivered`, `ended-short`, `finished`, `lost` or `never-begun`.
    pub outcome: String,
    pub ended_at: String,
}

/// The answer flume took for a question: its words, who gave it and when.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnswerFacts {
    pub words: String,
    pub by: Option<String>,
    pub at: String,
}

/// A question that waits on a person, by its key: a stop-short's end's
/// key, or a decision's id `<region>#<n>`; its stage, its words, whom it
/// names, and the answer flume took for it, once it took one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionFacts {
    pub key: String,
    pub stage: Option<String>,
    pub words: Option<String>,
    pub addressee: Option<String>,
    pub answer: Option<AnswerFacts>,
}

/// What flume's store gives of a place: its id, its lease, its launch,
/// its end once it ended, each stage with its runs in order of their
/// names, and each question with its answer in order of its key. The
/// store keeps a place once it is launched, its end with it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaceFacts {
    pub id: String,
    pub lease: Option<LeaseFacts>,
    pub launch: LaunchFacts,
    pub ended: Option<EndedFacts>,
    pub stages: Vec<StageFacts>,
    pub questions: Vec<QuestionFacts>,
}

impl PlaceFacts {
    /// A place as its `PlaceLaunched` alone makes it: not ended, with no
    /// stage, and nothing asked.
    pub fn launched(id: &str, lease: Option<LeaseFacts>, launch: LaunchFacts) -> PlaceFacts {
        PlaceFacts {
            id: id.to_string(),
            lease,
            launch,
            ended: None,
            stages: vec![],
            questions: vec![],
        }
    }

    /// The stage of the name, where the place holds a run of it.
    pub fn stage(&self, name: &str) -> Option<&StageFacts> {
        self.stages.iter().find(|stage| stage.name == name)
    }

    /// The run of the stage `stage` numbered `run`, where the place holds
    /// it.
    pub fn run(&self, stage: &str, run: i64) -> Option<&RunFacts> {
        self.stage(stage)?.runs.iter().find(|held| held.run == run)
    }
}

/// The events that say a place's facts, each of version 1: each builds the
/// event of one fact of the place as it stands, so that the fold of the
/// event gives that fact.
impl PlaceFacts {
    /// `PlaceLaunched` of the place's launch and its lease.
    pub fn launched_event(&self) -> Event {
        let launch = &self.launch;
        self.event(
            "v1.PlaceLaunched",
            json!({
                "name": launch.name,
                "kind": launch.kind,
                "repository": launch.repository,
                "branch": launch.branch,
                "base": launch.base,
                "launched_at": launch.launched_at,
            }),
        )
    }

    /// `PlaceEnded` of the place's end, where it ended.
    pub fn ended_event(&self) -> Option<Event> {
        let ended = self.ended.as_ref()?;
        Some(self.event(
            "v1.PlaceEnded",
            json!({
                "outcome": ended.outcome,
                "commit": ended.commit,
                "ended_at": ended.ended_at,
            }),
        ))
    }

    /// `StageStarted` of `run`, a run of the place's stage `stage`.
    pub fn started_event(&self, stage: &str, run: &RunFacts) -> Event {
        self.event(
            "v1.StageStarted",
            json!({
                "run_id": run.run_id,
                "stage": stage,
                "run": run.run,
                "started_at": run.started_at,
            }),
        )
    }

    /// `StageEnded` of `end`, an end of the place's run `run`, which names
    /// its place only through its run.
    pub fn run_ended_event(&self, run: &RunFacts, end: &RunEndFacts) -> Event {
        let mut fields = json!({
            "run_id": run.run_id,
            "end": end.end,
            "outcome": end.outcome,
            "ended_at": end.ended_at,
        });
        fields["lease"] = self.lease_json();
        Event::read("v1.StageEnded", fields)
            .unwrap_or_else(|why| panic!("a run's facts make v1.StageEnded: {why}"))
    }

    /// `QuestionAsked` of `question`.
    pub fn asked_event(&self, question: &QuestionFacts) -> Event {
        self.event(
            "v1.QuestionAsked",
            json!({
                "question": question.key,
                "stage": question.stage,
                "words": question.words,
                "addressee": question.addressee,
            }),
        )
    }

    /// `QuestionAnswered` of `question`'s answer, where it has one.
    pub fn answered_event(&self, question: &QuestionFacts) -> Option<Event> {
        let answer = question.answer.as_ref()?;
        Some(self.event(
            "v1.QuestionAnswered",
            json!({
                "question": question.key,
                "words": answer.words,
                "by": answer.by,
                "at": answer.at,
            }),
        ))
    }

    /// The event `name` of the place, its id and its lease with `fields`.
    fn event(&self, name: &str, mut fields: Value) -> Event {
        fields["place"] = json!(self.id);
        fields["lease"] = self.lease_json();
        Event::read(name, fields).unwrap_or_else(|why| panic!("a place's facts make {name}: {why}"))
    }

    /// The place's lease as an event writes it, null for none.
    fn lease_json(&self) -> Value {
        match &self.lease {
            Some(lease) => json!({ "launch": lease.launch, "number": lease.number }),
            None => Value::Null,
        }
    }
}

/// The places a list of events makes, by their ids, and the place and
/// stage of each run they hold, by the run's id.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Places {
    places: BTreeMap<String, PlaceFacts>,
    runs: BTreeMap<String, (String, String)>,
}

impl Places {
    /// The places `held` stand as, each run found by its id.
    pub fn holding(held: &[PlaceFacts]) -> Places {
        let mut places = Places::default();
        for place in held {
            for stage in &place.stages {
                for run in &stage.runs {
                    places
                        .runs
                        .insert(run.run_id.clone(), (place.id.clone(), stage.name.clone()));
                }
            }
            places.places.insert(place.id.clone(), place.clone());
        }
        places
    }

    /// The places `events` make, applied in order.
    pub fn of<'a>(events: impl IntoIterator<Item = &'a Event>) -> Places {
        let mut places = Places::default();
        for event in events {
            places.apply(event);
        }
        places
    }

    /// The places, in order of their ids.
    pub fn places(&self) -> Vec<PlaceFacts> {
        self.places.values().cloned().collect()
    }

    /// The place of the id, where one stands.
    pub fn get(&self, id: &str) -> Option<&PlaceFacts> {
        self.places.get(id)
    }

    /// The run of the id, with its place and the name of its stage, where
    /// one stands.
    pub fn run(&self, run_id: &str) -> Option<(&PlaceFacts, &str, &RunFacts)> {
        let (place, stage) = self.runs.get(run_id)?;
        let place = self.places.get(place)?;
        let run = place
            .stage(stage)?
            .runs
            .iter()
            .find(|run| run.run_id == run_id)?;
        Some((place, stage, run))
    }

    /// The guard of a commit: of `events`, the batch a commit gives, those
    /// the store takes, held against `held`, the places the store holds of
    /// the places the batch names and of the runs its ends of runs name,
    /// and against the batch's own events before each. A `PlaceLaunched` of
    /// a place held with the same lease and launch, its time aside, a
    /// `PlaceEnded` of a place ended with the same outcome and commit, a
    /// `StageStarted` of a run held by its place, stage and number, and a
    /// `StageEnded` of an end held by its run and number, are repeats, and
    /// drop out, whatever their times, ids or outcomes. A `PlaceLaunched`
    /// that differs from the launch held, a `PlaceEnded` that differs from
    /// the end held, a `PlaceEnded` or a `StageStarted` of a place not
    /// held, a run or an end that is not one past the last, a run under an
    /// id held of another run, and an end of a run not held, refuse the
    /// batch, naming the place, the stage and the run, or the run. Every
    /// other event passes (every-act-of-flume-is-safe-to-repeat,
    /// each-leased-event-names-its-lease-and-each-act-runs-once).
    pub fn admit(events: &[Event], held: &[PlaceFacts]) -> Result<Vec<Event>, String> {
        let mut working = Places::holding(held);
        let mut taken = vec![];
        for event in events {
            match event {
                Event::PlaceLaunched(launched) => {
                    if let Some(place) = working.get(&launched.place) {
                        let mut again = launch_of(launched);
                        again.launched_at.clone_from(&place.launch.launched_at);
                        if place.launch == again && place.lease == lease_of(&launched.lease) {
                            continue;
                        }
                        return Err(format!(
                            "the place {} was launched as {} on {} from {}, and launches once",
                            place.id, place.launch.name, place.launch.branch, place.launch.base
                        ));
                    }
                }
                Event::PlaceEnded(ended) => {
                    let id = ended.place.as_str();
                    let Some(place) = working.get(id) else {
                        return Err(format!(
                            "the place {id} is not launched in flume's store, so it cannot end"
                        ));
                    };
                    if let Some(held) = &place.ended {
                        let again = ended_of(ended);
                        if (&held.outcome, &held.commit) == (&again.outcome, &again.commit) {
                            continue;
                        }
                        return Err(format!(
                            "the place {id} ended {}, and ends once: it cannot end {}",
                            held.outcome, again.outcome
                        ));
                    }
                }
                Event::StageStarted(started) if working.started_again(started)? => continue,
                Event::StageEnded(ended) if working.ended_again(ended)? => continue,
                _ => {}
            }
            working.apply(event);
            taken.push(event.clone());
        }
        Ok(taken)
    }

    /// Whether `started` repeats a run the places hold, by its place, stage
    /// and number; or why the guard refuses it: its place is not held, its
    /// number is not one past the stage's last, or its id is held of
    /// another run.
    fn started_again(&self, started: &v1::StageStarted) -> Result<bool, String> {
        let (id, stage, run) = (started.place.as_str(), &started.stage, started.run);
        let Some(place) = self.get(id) else {
            return Err(format!(
                "the place {id} is not launched in flume's store, so its stage {stage} cannot start run {run}"
            ));
        };
        if place.run(stage, run).is_some() {
            return Ok(true);
        }
        let last = place
            .stage(stage)
            .and_then(|held| held.runs.last())
            .map_or(0, |held| held.run);
        if run != last + 1 {
            return Err(format!(
                "the place {id}'s stage {stage} holds {last} runs, so it cannot start run {run}"
            ));
        }
        if self.runs.contains_key(started.run_id.as_str()) {
            return Err(format!(
                "the place {id}'s stage {stage} cannot start run {run} as {}, the id of another run",
                *started.run_id
            ));
        }
        Ok(false)
    }

    /// Whether `ended` repeats an end the places hold, by its run and
    /// number; or why the guard refuses it: its run is not held, or its
    /// number is not one past the run's last.
    fn ended_again(&self, ended: &v1::StageEnded) -> Result<bool, String> {
        let run_id = ended.run_id.as_str();
        let Some((_, _, run)) = self.run(run_id) else {
            return Err(format!(
                "the run {run_id} is not started in flume's store, so it cannot end"
            ));
        };
        if run.ends.iter().any(|held| held.end == ended.end) {
            return Ok(true);
        }
        let last = run.ends.last().map_or(0, |held| held.end);
        if ended.end != last + 1 {
            return Err(format!(
                "the run {run_id} holds {last} ends, so it cannot take end {}",
                ended.end
            ));
        }
        Ok(false)
    }

    /// The fold of one event: the first `PlaceLaunched` of a place makes
    /// it, and the store keeps it; the first `PlaceEnded` of a place that
    /// stands sets its end; a `StageStarted` of a place that stands pushes
    /// its run, and makes its stage, where its number is one past the
    /// stage's last and its id names no run held; a `StageEnded` pushes its
    /// end to the run its id names, where its number is one past the run's
    /// last; `QuestionAsked` and `QuestionAnswered` change what they name of
    /// a place that stands; and any other run, end or event of a place
    /// that does not stand changes nothing. An offer, a lease and a live
    /// control change no place. A place launches once and ends once, so a
    /// launch or an end again changes nothing.
    pub fn apply(&mut self, event: &Event) {
        match event {
            Event::PlaceLaunched(launched) => {
                if !self.places.contains_key(launched.place.as_str()) {
                    let place = PlaceFacts::launched(
                        &launched.place,
                        lease_of(&launched.lease),
                        launch_of(launched),
                    );
                    self.places.insert(place.id.clone(), place);
                }
            }
            Event::PlaceEnded(ended) => {
                if let Some(place) = self.places.get_mut(ended.place.as_str()) {
                    place.ended.get_or_insert_with(|| ended_of(ended));
                }
            }
            Event::StageStarted(started) => {
                let run_id = started.run_id.as_str();
                if self.runs.contains_key(run_id) {
                    return;
                }
                let Some(place) = self.places.get_mut(started.place.as_str()) else {
                    return;
                };
                let at = match place
                    .stages
                    .binary_search_by(|held| held.name.cmp(&started.stage))
                {
                    Ok(at) => at,
                    Err(at) if started.run == 1 => {
                        place.stages.insert(
                            at,
                            StageFacts {
                                name: started.stage.clone(),
                                runs: vec![],
                            },
                        );
                        at
                    }
                    Err(_) => return,
                };
                let stage = &mut place.stages[at];
                let last = stage.runs.last().map_or(0, |held| held.run);
                if started.run == last + 1 {
                    stage.runs.push(RunFacts {
                        run_id: run_id.to_string(),
                        run: started.run,
                        started_at: started.started_at.0.clone(),
                        ends: vec![],
                    });
                    self.runs.insert(
                        run_id.to_string(),
                        (place.id.clone(), started.stage.clone()),
                    );
                }
            }
            Event::StageEnded(ended) => {
                let run_id = ended.run_id.as_str();
                let Some((place, stage)) = self.runs.get(run_id) else {
                    return;
                };
                let Some(run) = self
                    .places
                    .get_mut(place)
                    .and_then(|place| place.stages.iter_mut().find(|held| &held.name == stage))
                    .and_then(|stage| stage.runs.iter_mut().find(|run| run.run_id == run_id))
                else {
                    return;
                };
                let last = run.ends.last().map_or(0, |held| held.end);
                if ended.end == last + 1 {
                    run.ends.push(RunEndFacts {
                        end: ended.end,
                        outcome: word(&ended.outcome),
                        ended_at: ended.ended_at.0.clone(),
                    });
                }
            }
            Event::QuestionAsked(asked) => {
                let Some(place) = self.places.get_mut(asked.place.as_str()) else {
                    return;
                };
                let question = question(place, &asked.question);
                question.stage = asked.stage.clone();
                question.words = asked.words.clone();
                question.addressee = asked.addressee.clone();
            }
            Event::QuestionAnswered(answered) => {
                let Some(place) = self.places.get_mut(answered.place.as_str()) else {
                    return;
                };
                question(place, &answered.question).answer = Some(AnswerFacts {
                    words: answered.words.clone(),
                    by: answered.by.clone(),
                    at: answered.at.0.clone(),
                });
            }
            Event::LaunchOffered(_)
            | Event::LeaseTaken(_)
            | Event::LiveControlAsked(_)
            | Event::LiveControlAnswered(_)
            | Event::MoveMade(_)
            | Event::MoveAnswered(_) => {}
        }
    }
}

/// The question of the key, made with nothing asked where the place holds
/// none, the questions kept in order of their keys.
fn question<'a>(place: &'a mut PlaceFacts, key: &str) -> &'a mut QuestionFacts {
    let at = match place
        .questions
        .binary_search_by(|held| held.key.as_str().cmp(key))
    {
        Ok(at) => at,
        Err(at) => {
            place.questions.insert(
                at,
                QuestionFacts {
                    key: key.to_string(),
                    stage: None,
                    words: None,
                    addressee: None,
                    answer: None,
                },
            );
            at
        }
    };
    &mut place.questions[at]
}

/// The word a generated value of text is written as.
fn word<T: Serialize>(value: &T) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(word)) => word,
        other => panic!("a word of the schema writes as text, not {other:?}"),
    }
}

fn lease_of(lease: &v1::Lease) -> Option<LeaseFacts> {
    lease.0.as_ref().map(|lease| LeaseFacts {
        launch: lease.launch.0.clone(),
        number: lease.number,
    })
}

fn launch_of(launched: &v1::PlaceLaunched) -> LaunchFacts {
    LaunchFacts {
        name: launched.name.clone(),
        kind: launched.kind.clone(),
        repository: launched.repository.clone(),
        branch: launched.branch.clone(),
        base: launched.base.clone(),
        launched_at: launched.launched_at.0.clone(),
    }
}

fn ended_of(ended: &v1::PlaceEnded) -> EndedFacts {
    EndedFacts {
        outcome: word(&ended.outcome),
        commit: ended.commit.clone(),
        ended_at: ended.ended_at.0.clone(),
    }
}
