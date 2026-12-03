//! What flume's store gives of each place, [`PlaceFacts`], the fold that
//! makes them from the store's events, [`Places::apply`], and the guard
//! that holds a commit's launches and ends against the places a store
//! holds, [`Places::admit`]: the one meaning of the events in Rust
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
/// and the launch's time.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaunchFacts {
    pub name: String,
    /// The kind's identity, `<source>/<name>@<version>`.
    pub kind: String,
    /// The repository's `owner/name`, where its clone has a forge origin.
    pub repository: Option<String>,
    pub branch: String,
    pub base: String,
    pub at: String,
}

/// A place's end, as `PlaceEnded` gives it: its word, the commit that
/// landed, and when flume read or took it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndedFacts {
    /// `landed`, `dropped`, `done` or `refused`.
    pub word: String,
    pub commit: Option<String>,
    pub at: String,
}

/// A stage of a place: its name, its state in status's word, how many
/// times it started, and since when it stands so.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageFacts {
    pub name: String,
    pub state: String,
    pub starts: i64,
    pub since: Option<String>,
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

/// An end of a place, by its key: what it is of, its stage and start where
/// it has them, its word, and when flume read it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndFacts {
    pub key: String,
    pub of: String,
    pub stage: Option<String>,
    pub start: Option<i64>,
    pub word: String,
    pub read_at: String,
}

/// What flume's store gives of a place: its id, its lease, its launch,
/// its end once it ended, each stage by its index, and each question with
/// its answer and each end, in order of its key. The store keeps a place
/// once it is launched, its end with it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaceFacts {
    pub id: String,
    pub lease: Option<LeaseFacts>,
    pub launch: LaunchFacts,
    pub ended: Option<EndedFacts>,
    pub stages: Vec<StageFacts>,
    pub questions: Vec<QuestionFacts>,
    pub ends: Vec<EndFacts>,
}

impl PlaceFacts {
    /// A place as its `PlaceLaunched` alone makes it: not ended, with no
    /// stage, and nothing asked or ended.
    pub fn launched(id: &str, lease: Option<LeaseFacts>, launch: LaunchFacts) -> PlaceFacts {
        PlaceFacts {
            id: id.to_string(),
            lease,
            launch,
            ended: None,
            stages: vec![],
            questions: vec![],
            ends: vec![],
        }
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
                "at": launch.at,
            }),
        )
    }

    /// `PlaceEnded` of the place's end, where it ended.
    pub fn ended_event(&self) -> Option<Event> {
        let ended = self.ended.as_ref()?;
        Some(self.event(
            "v1.PlaceEnded",
            json!({
                "word": ended.word,
                "commit": ended.commit,
                "at": ended.at,
            }),
        ))
    }

    /// `StageChanged` of the place's stage at `index`.
    pub fn stage_event(&self, index: usize) -> Event {
        let stage = &self.stages[index];
        self.event(
            "v1.StageChanged",
            json!({
                "index": index,
                "name": stage.name,
                "state": stage.state,
                "starts": stage.starts,
                "since": stage.since,
            }),
        )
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

    /// `EndRecorded` of `end`.
    pub fn end_event(&self, end: &EndFacts) -> Event {
        self.event(
            "v1.EndRecorded",
            json!({
                "key": end.key,
                "of": end.of,
                "stage": end.stage,
                "start": end.start,
                "word": end.word,
                "read_at": end.read_at,
            }),
        )
    }

    /// The event `name` of the place, its id and its lease with `fields`.
    fn event(&self, name: &str, mut fields: Value) -> Event {
        fields["place"] = json!(self.id);
        fields["lease"] = match &self.lease {
            Some(lease) => json!({ "launch": lease.launch, "number": lease.number }),
            None => Value::Null,
        };
        Event::read(name, fields).unwrap_or_else(|why| panic!("a place's facts make {name}: {why}"))
    }
}

/// The places a list of events makes, by their ids.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Places {
    places: BTreeMap<String, PlaceFacts>,
}

impl Places {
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

    /// The guard of a commit: of `events`, the batch a commit gives, those
    /// the store takes, held against `held`, the places the store holds of
    /// the places the batch names, and against the batch's own events
    /// before each. A `PlaceLaunched` of a place held with the same lease
    /// and launch, its time aside, and a `PlaceEnded` of a place ended with
    /// the same word and commit, are repeats, and drop out. A
    /// `PlaceLaunched` that differs from the launch held, a `PlaceEnded`
    /// that differs from the end held, and a `PlaceEnded` of a place not
    /// held refuse the batch, naming the place. Every other event passes
    /// (every-act-of-flume-is-safe-to-repeat,
    /// each-leased-event-names-its-lease-and-each-act-runs-once).
    pub fn admit(events: &[Event], held: &[PlaceFacts]) -> Result<Vec<Event>, String> {
        let mut working = Places {
            places: held
                .iter()
                .map(|place| (place.id.clone(), place.clone()))
                .collect(),
        };
        let mut taken = vec![];
        for event in events {
            match event {
                Event::PlaceLaunched(launched) => {
                    if let Some(place) = working.get(&launched.place) {
                        let mut again = launch_of(launched);
                        again.at.clone_from(&place.launch.at);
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
                        if (&held.word, &held.commit) == (&again.word, &again.commit) {
                            continue;
                        }
                        return Err(format!(
                            "the place {id} ended {}, and ends once: it cannot end {}",
                            held.word, again.word
                        ));
                    }
                }
                _ => {}
            }
            working.apply(event);
            taken.push(event.clone());
        }
        Ok(taken)
    }

    /// The fold of one event: the first `PlaceLaunched` of a place makes
    /// it, and the store keeps it; the first `PlaceEnded` of a place that
    /// stands sets its end; `StageChanged`, `QuestionAsked`,
    /// `QuestionAnswered` and `EndRecorded` change what they name of a
    /// place that stands, and nothing of one that does not; an offer, a
    /// lease and a live control change no place. A place launches once and
    /// ends once, so a launch or an end again changes nothing.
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
            Event::StageChanged(changed) => {
                let Some(place) = self.places.get_mut(changed.place.as_str()) else {
                    return;
                };
                let stage = StageFacts {
                    name: changed.name.clone(),
                    state: word(&changed.state),
                    starts: changed.starts,
                    since: changed.since.clone(),
                };
                // A stage past the last one held follows it at once: a
                // statechart place's stages come as they are entered.
                match usize::try_from(changed.index) {
                    Ok(index) if index < place.stages.len() => place.stages[index] = stage,
                    Ok(index) if index == place.stages.len() => place.stages.push(stage),
                    _ => {}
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
            Event::EndRecorded(recorded) => {
                let Some(place) = self.places.get_mut(recorded.place.as_str()) else {
                    return;
                };
                let end = EndFacts {
                    key: recorded.key.clone(),
                    of: word(&recorded.of),
                    stage: recorded.stage.clone(),
                    start: recorded.start,
                    word: recorded.word.clone(),
                    read_at: recorded.read_at.0.clone(),
                };
                match place.ends.binary_search_by(|held| held.key.cmp(&end.key)) {
                    Ok(at) => place.ends[at] = end,
                    Err(at) => place.ends.insert(at, end),
                }
            }
            Event::LaunchOffered(_)
            | Event::LeaseTaken(_)
            | Event::LiveControlAsked(_)
            | Event::LiveControlAnswered(_) => {}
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
        at: launched.at.0.clone(),
    }
}

fn ended_of(ended: &v1::PlaceEnded) -> EndedFacts {
    EndedFacts {
        word: word(&ended.word),
        commit: ended.commit.clone(),
        at: ended.at.0.clone(),
    }
}
