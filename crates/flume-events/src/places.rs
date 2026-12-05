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

/// An end of a run, as `StageEnded` of either version gives it: its number
/// within its run from 1, its outcome, and when flume read it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunEndFacts {
    pub end: i64,
    /// `delivered`, `ended-short`, `finished`, `lost` or `never-begun`, as
    /// version 1 gives them, or `failed`, as version 2 gives it.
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

/// A hold on a question the place waits on, as `QuestionHeld` gives it:
/// its words, who held it and when; and when it stood no more, as
/// `QuestionHoldEnded` gives it, none while it stands.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HoldFacts {
    pub words: String,
    pub by: Option<String>,
    pub at: String,
    pub ended: Option<String>,
}

impl HoldFacts {
    /// Whether `other` is the same hold put: its words, who held it and
    /// when, whether it ended or not.
    pub fn same_put(&self, other: &HoldFacts) -> bool {
        (&self.words, &self.by, &self.at) == (&other.words, &other.by, &other.at)
    }
}

/// A question that waits on a place's caller, by its key: a stop-short's
/// end's key, a decision's id `<region>#<n>`, or any other wait's
/// `wait/<why>/<target>/<since>`; its id, a UUID version 7 kept for it; its
/// stage, its words and whom it names, as it was asked; when flume first
/// read it; the moves it takes now, in the order `answer`, `retry`,
/// `hold`, `drop`; the last hold put on it, once one was; and the answer
/// flume took for it, once it took one
/// (each-wait-of-a-place-on-its-caller-is-one-question,
/// each-event-of-a-place-holds-its-own-facts).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionFacts {
    pub key: String,
    pub id: String,
    pub stage: Option<String>,
    pub words: Option<String>,
    pub addressee: Option<String>,
    pub asked_at: String,
    pub moves: Vec<String>,
    pub hold: Option<HoldFacts>,
    pub answer: Option<AnswerFacts>,
}

/// flume's answer to a member's move, as `MoveAnswered` gives it: whether
/// flume did it, why not, the host, and when.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoveAnswerFacts {
    pub done: bool,
    pub words: Option<String>,
    pub host: Option<String>,
    pub at: String,
}

/// A member's move on a question of a place, as `MoveMade` gives it: its
/// id, its place, its question's id, the move, its words, the member who
/// made it and when, and flume's answer to it, once flume answered
/// (a-members-move-on-a-places-question-is-an-event-in-flumes-store).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoveFacts {
    pub id: String,
    pub place: String,
    pub question: String,
    /// `answer`, `retry`, `hold` or `drop`.
    pub r#move: String,
    pub words: Option<String>,
    pub by: String,
    pub made_at: String,
    pub answer: Option<MoveAnswerFacts>,
}

/// What flume's store gives of a place: its id, its lease, its launch,
/// its end once it ended, each stage with its runs in order of their
/// names, each question with its answer in order of its key, and each
/// move made on its questions with its answer in order of its id. The
/// store keeps a place once it is launched, its end with it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaceFacts {
    pub id: String,
    pub lease: Option<LeaseFacts>,
    pub launch: LaunchFacts,
    pub ended: Option<EndedFacts>,
    pub stages: Vec<StageFacts>,
    pub questions: Vec<QuestionFacts>,
    pub moves: Vec<MoveFacts>,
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
            moves: vec![],
        }
    }

    /// The stage of the name, where the place holds a run of it.
    pub fn stage(&self, name: &str) -> Option<&StageFacts> {
        self.stages.iter().find(|stage| stage.name == name)
    }

    /// The question of the id, where the place holds it.
    pub fn question_of_id(&self, id: &str) -> Option<&QuestionFacts> {
        self.questions.iter().find(|question| question.id == id)
    }

    /// The move of the id, where the place holds it.
    pub fn move_of(&self, id: &str) -> Option<&MoveFacts> {
        self.moves.iter().find(|made| made.id == id)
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
    /// its place only through its run: `v2.StageEnded` for an end `failed`,
    /// which version 2 alone holds, and `v1.StageEnded` for every other.
    pub fn run_ended_event(&self, run: &RunFacts, end: &RunEndFacts) -> Event {
        let mut fields = json!({
            "run_id": run.run_id,
            "end": end.end,
            "outcome": end.outcome,
            "ended_at": end.ended_at,
        });
        fields["lease"] = self.lease_json();
        let name = if end.outcome == FAILED {
            "v2.StageEnded"
        } else {
            "v1.StageEnded"
        };
        Event::read(name, fields).unwrap_or_else(|why| panic!("a run's facts make {name}: {why}"))
    }

    /// `QuestionAsked` of `question`.
    pub fn asked_event(&self, question: &QuestionFacts) -> Event {
        self.event(
            "v1.QuestionAsked",
            json!({
                "id": question.id,
                "question": question.key,
                "stage": question.stage,
                "words": question.words,
                "addressee": question.addressee,
                "asked_at": question.asked_at,
                "moves": question.moves,
            }),
        )
    }

    /// `QuestionAnswered` of `question`'s answer, by the question's id,
    /// where it has one.
    pub fn answered_event(&self, question: &QuestionFacts) -> Option<Event> {
        let answer = question.answer.as_ref()?;
        Some(self.event(
            "v1.QuestionAnswered",
            json!({
                "question": question.id,
                "words": answer.words,
                "by": answer.by,
                "at": answer.at,
            }),
        ))
    }

    /// `QuestionHeld` of `question`'s hold, by its id, where it has one.
    pub fn held_event(&self, question: &QuestionFacts) -> Option<Event> {
        let hold = question.hold.as_ref()?;
        Some(self.event(
            "v1.QuestionHeld",
            json!({
                "question": question.id,
                "words": hold.words,
                "by": hold.by,
                "at": hold.at,
            }),
        ))
    }

    /// `QuestionHoldEnded` of `question`, by its id: its hold stands no
    /// more, read so at `at`.
    pub fn hold_ended_event(&self, question: &QuestionFacts, at: &str) -> Event {
        self.event(
            "v1.QuestionHoldEnded",
            json!({
                "question": question.id,
                "at": at,
            }),
        )
    }

    /// `QuestionWordsChanged` of `question`, by its id: its words now, read
    /// at `at`, where it has words.
    pub fn words_changed_event(&self, question: &QuestionFacts, at: &str) -> Option<Event> {
        let words = question.words.as_ref()?;
        Some(self.event(
            "v1.QuestionWordsChanged",
            json!({
                "question": question.id,
                "words": words,
                "at": at,
            }),
        ))
    }

    /// `QuestionMovesChanged` of `question`, by its id: the moves it takes
    /// now, read at `at`.
    pub fn moves_changed_event(&self, question: &QuestionFacts, at: &str) -> Event {
        self.event(
            "v1.QuestionMovesChanged",
            json!({
                "question": question.id,
                "moves": question.moves,
                "at": at,
            }),
        )
    }

    /// `MoveMade` of `made`, a member's move on a question of the place.
    pub fn made_event(&self, made: &MoveFacts) -> Event {
        self.event(
            "v1.MoveMade",
            json!({
                "id": made.id,
                "question": made.question,
                "move": made.r#move,
                "words": made.words,
                "by": made.by,
                "made_at": made.made_at,
            }),
        )
    }

    /// `MoveAnswered` of the move `id` of the place, with `answer`.
    pub fn move_answered_event(&self, id: &str, answer: &MoveAnswerFacts) -> Event {
        self.event(
            "v1.MoveAnswered",
            json!({
                "id": id,
                "done": answer.done,
                "words": answer.words,
                "host": answer.host,
                "at": answer.at,
            }),
        )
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

/// Each move of `places` that holds no answer, in order of its id
/// (a-members-move-on-a-places-question-is-an-event-in-flumes-store).
pub fn unanswered_of(places: &[PlaceFacts]) -> Vec<MoveFacts> {
    let mut moves: Vec<MoveFacts> = places
        .iter()
        .flat_map(|place| &place.moves)
        .filter(|made| made.answer.is_none())
        .cloned()
        .collect();
    moves.sort_by(|a, b| a.id.cmp(&b.id));
    moves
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

    /// The question of the id `id` of the place `place`, where both stand.
    fn question_mut(&mut self, place: &str, id: &str) -> Option<&mut QuestionFacts> {
        self.places
            .get_mut(place)?
            .questions
            .iter_mut()
            .find(|question| question.id == id)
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
    /// drop out, whatever their times, ids or outcomes; so do a
    /// `QuestionAsked` of a question held by its key and id, a
    /// `QuestionAnswered` of a question held answered, whatever its words
    /// and time, a `QuestionHeld` of the hold a question holds, ended or
    /// not, a `QuestionHoldEnded` of a hold held ended, a
    /// `QuestionWordsChanged` of a question held with the same words, and a
    /// `QuestionMovesChanged` of a question held with the same moves,
    /// whatever its time, a `MoveMade` of a move its place holds, and a
    /// `MoveAnswered` of a move held answered, whatever its words. A
    /// `PlaceLaunched` that differs from the launch held, a `PlaceEnded`
    /// that differs from the end held, a `PlaceEnded` or a `StageStarted`
    /// of a place not held, a run or an end that is not one past the last,
    /// a run under an id held of another run, an end of a run not held, a
    /// `QuestionAsked` of a key held under another id or under an id held
    /// of another question, a `QuestionAnswered`, a `QuestionHeld`, a
    /// `QuestionHoldEnded`, a `QuestionWordsChanged` or a
    /// `QuestionMovesChanged` of a question not held, a `QuestionHoldEnded`
    /// of a question that holds no hold, a `MoveMade` under an
    /// id held of another place's move, and a `MoveAnswered` of a move not
    /// held, refuse the batch, naming the place, the stage
    /// and the run, the run, the question or the move. Every other event
    /// passes
    /// (every-act-of-flume-is-safe-to-repeat,
    /// each-leased-event-names-its-lease-and-each-act-runs-once,
    /// a-rail-item-is-ordered-by-its-questions-time-ordered-id,
    /// each-event-of-a-place-holds-its-own-facts).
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
                Event::StageEnded(_) | Event::V2StageEnded(_)
                    if working.ended_again(&run_end_of(event).expect("a run's end"))? =>
                {
                    continue
                }
                Event::QuestionAsked(asked) if working.asked_again(asked)? => continue,
                Event::QuestionAnswered(answered) => {
                    let held = working.asked(&answered.place, &answered.question)?;
                    if held.answer.is_some() {
                        continue;
                    }
                }
                Event::QuestionHeld(held_on) => {
                    let held = working.asked(&held_on.place, &held_on.question)?;
                    let put = hold_of(held_on);
                    if held.hold.as_ref().is_some_and(|hold| hold.same_put(&put)) {
                        continue;
                    }
                }
                Event::QuestionHoldEnded(ended) => {
                    let held = working.asked(&ended.place, &ended.question)?;
                    let Some(hold) = &held.hold else {
                        return Err(format!(
                            "the question {} of the place {} holds no hold, so no hold of it can end",
                            *ended.question, *ended.place
                        ));
                    };
                    if hold.ended.is_some() {
                        continue;
                    }
                }
                Event::QuestionWordsChanged(changed) => {
                    let held = working.asked(&changed.place, &changed.question)?;
                    if held.words.as_deref() == Some(changed.words.as_str()) {
                        continue;
                    }
                }
                Event::QuestionMovesChanged(changed) => {
                    let held = working.asked(&changed.place, &changed.question)?;
                    let moves: Vec<String> = changed.moves.iter().map(word).collect();
                    if held.moves == moves {
                        continue;
                    }
                }
                Event::MoveMade(made) if working.made_again(made)? => continue,
                Event::MoveAnswered(answered) => {
                    let id = answered.id.as_str();
                    let Some(made) = working
                        .get(answered.place.as_str())
                        .and_then(|place| place.move_of(id))
                    else {
                        return Err(format!(
                            "the move {id} of the place {} is not made in flume's store, so it cannot be answered",
                            *answered.place
                        ));
                    };
                    if made.answer.is_some() {
                        continue;
                    }
                }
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

    /// Whether `asked` repeats a question the places hold, by its key and
    /// id; or why the guard refuses it: the question of its key is held
    /// under another id, or its id is held of another question.
    fn asked_again(&self, asked: &v1::QuestionAsked) -> Result<bool, String> {
        let (place, key, id) = (asked.place.as_str(), &asked.question, asked.id.as_str());
        if let Some(held) = self
            .get(place)
            .and_then(|held| held.questions.iter().find(|question| &question.key == key))
        {
            if held.id != id {
                return Err(format!(
                    "the question {key} of the place {place} is asked under the id {}, and keeps one id: it cannot be asked under {id}",
                    held.id
                ));
            }
            return Ok(true);
        }
        for held in self.places.values() {
            if let Some(other) = held.question_of_id(id) {
                return Err(format!(
                    "the id {id} names the question {} of the place {}, so the question {key} of the place {place} cannot be asked under it",
                    other.key, held.id
                ));
            }
        }
        Ok(false)
    }

    /// Whether `made` repeats a move the places hold, by its place and id;
    /// or why the guard refuses it: its id is held of another place's move.
    fn made_again(&self, made: &v1::MoveMade) -> Result<bool, String> {
        let (place, id) = (made.place.as_str(), made.id.as_str());
        for held in self.places.values() {
            if held.move_of(id).is_some() {
                if held.id == place {
                    return Ok(true);
                }
                return Err(format!(
                    "the id {id} names a move of the place {}, so it cannot name a move of the place {place}",
                    held.id
                ));
            }
        }
        Ok(false)
    }

    /// The question of the id `id` of the place `place`; or why the guard
    /// refuses an event of it: the place holds no such question.
    fn asked(&self, place: &str, id: &str) -> Result<&QuestionFacts, String> {
        self.get(place)
            .and_then(|held| held.question_of_id(id))
            .ok_or_else(|| {
                format!("the question {id} of the place {place} is not asked in flume's store")
            })
    }

    /// Whether `ended` repeats an end the places hold, by its run and
    /// number; or why the guard refuses it: its run is not held, or its
    /// number is not one past the run's last.
    fn ended_again(&self, ended: &RunEnd<'_>) -> Result<bool, String> {
        let run_id = ended.run_id;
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
    /// stage's last and its id names no run held; a `StageEnded` of either version pushes its
    /// end to the run its id names, where its number is one past the run's
    /// last; the first `QuestionAsked` of a key of a place that stands makes
    /// its question; a `QuestionAnswered` sets the first answer of the
    /// question its id names, a `QuestionHeld` its hold, in place of any
    /// before, a `QuestionHoldEnded` the end of a hold that stands, a
    /// `QuestionWordsChanged` its words, and a `QuestionMovesChanged` its
    /// moves; a
    /// `MoveMade` of a place that stands pushes its move once
    /// by its id; a `MoveAnswered` sets the first answer of the move its id
    /// names; and any other run, end or event of a place that does not
    /// stand changes nothing. An offer, a lease and a live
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
            Event::StageEnded(_) | Event::V2StageEnded(_) => {
                let ended = run_end_of(event).expect("a run's end");
                let run_id = ended.run_id;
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
                        outcome: ended.outcome,
                        ended_at: ended.ended_at.to_string(),
                    });
                }
            }
            Event::QuestionAsked(asked) => {
                let Some(place) = self.places.get_mut(asked.place.as_str()) else {
                    return;
                };
                if let Err(at) = place
                    .questions
                    .binary_search_by(|held| held.key.as_str().cmp(&asked.question))
                {
                    place.questions.insert(
                        at,
                        QuestionFacts {
                            key: asked.question.clone(),
                            id: asked.id.0.clone(),
                            stage: asked.stage.clone(),
                            words: asked.words.clone(),
                            addressee: asked.addressee.clone(),
                            asked_at: asked.asked_at.0.clone(),
                            moves: asked.moves.iter().map(word).collect(),
                            hold: None,
                            answer: None,
                        },
                    );
                }
            }
            Event::QuestionAnswered(answered) => {
                if let Some(question) = self.question_mut(&answered.place, &answered.question) {
                    question.answer.get_or_insert_with(|| AnswerFacts {
                        words: answered.words.clone(),
                        by: answered.by.clone(),
                        at: answered.at.0.clone(),
                    });
                }
            }
            Event::QuestionHeld(held_on) => {
                if let Some(question) = self.question_mut(&held_on.place, &held_on.question) {
                    question.hold = Some(hold_of(held_on));
                }
            }
            Event::QuestionHoldEnded(ended) => {
                if let Some(hold) = self
                    .question_mut(&ended.place, &ended.question)
                    .and_then(|question| question.hold.as_mut())
                {
                    hold.ended.get_or_insert_with(|| ended.at.0.clone());
                }
            }
            Event::QuestionWordsChanged(changed) => {
                if let Some(question) = self.question_mut(&changed.place, &changed.question) {
                    question.words = Some(changed.words.clone());
                }
            }
            Event::QuestionMovesChanged(changed) => {
                if let Some(question) = self.question_mut(&changed.place, &changed.question) {
                    question.moves = changed.moves.iter().map(word).collect();
                }
            }
            Event::LaunchOffered(_)
            | Event::LeaseTaken(_)
            | Event::LiveControlAsked(_)
            | Event::LiveControlAnswered(_) => {}
            Event::MoveMade(made) => {
                let Some(place) = self.places.get_mut(made.place.as_str()) else {
                    return;
                };
                if let Err(at) = place
                    .moves
                    .binary_search_by(|held| held.id.as_str().cmp(&made.id))
                {
                    place.moves.insert(
                        at,
                        MoveFacts {
                            id: made.id.0.clone(),
                            place: made.place.0.clone(),
                            question: made.question.0.clone(),
                            r#move: word(&made.move_),
                            words: made.words.clone(),
                            by: made.by.clone(),
                            made_at: made.made_at.0.clone(),
                            answer: None,
                        },
                    );
                }
            }
            Event::MoveAnswered(answered) => {
                let Some(made) = self
                    .places
                    .get_mut(answered.place.as_str())
                    .and_then(|place| place.moves.iter_mut().find(|held| held.id == *answered.id))
                else {
                    return;
                };
                made.answer.get_or_insert_with(|| MoveAnswerFacts {
                    done: answered.done,
                    words: answered.words.clone(),
                    host: answered.host.clone(),
                    at: answered.at.0.clone(),
                });
            }
        }
    }
}

/// The outcome of a run's end that version 2 alone holds: a command stage's
/// run that failed.
const FAILED: &str = "failed";

/// A run's end as `StageEnded` of either version gives it.
struct RunEnd<'a> {
    run_id: &'a str,
    end: i64,
    outcome: String,
    ended_at: &'a str,
}

/// The run's end `event` gives, where it is `StageEnded` of a version.
fn run_end_of(event: &Event) -> Option<RunEnd<'_>> {
    match event {
        Event::StageEnded(ended) => Some(RunEnd {
            run_id: &ended.run_id,
            end: ended.end,
            outcome: word(&ended.outcome),
            ended_at: &ended.ended_at,
        }),
        Event::V2StageEnded(ended) => Some(RunEnd {
            run_id: &ended.run_id,
            end: ended.end,
            outcome: word(&ended.outcome),
            ended_at: &ended.ended_at,
        }),
        _ => None,
    }
}

/// The word a generated value of text is written as.
fn word<T: Serialize>(value: &T) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(word)) => word,
        other => panic!("a word of the schema writes as text, not {other:?}"),
    }
}

fn hold_of(held: &v1::QuestionHeld) -> HoldFacts {
    HoldFacts {
        words: held.words.clone(),
        by: held.by.clone(),
        at: held.at.0.clone(),
        ended: None,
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
