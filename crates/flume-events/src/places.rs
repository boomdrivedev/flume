//! What flume's store gives of each place, [`PlaceFacts`], and the fold
//! that makes them from the store's events, [`Places::apply`]: the one
//! meaning of the events in Rust
//! (flume-host-brings-flumes-store-into-line-with-the-held-state).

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

/// What a place was launched with, as `PlaceLaunched` gives it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaunchFacts {
    pub name: String,
    pub kind: String,
    pub version: i64,
    /// The kind's identity, `<source>/<name>@<version>`, where the launch
    /// kept one.
    pub identity: Option<String>,
    /// The repository's `owner/name`, where its clone has a forge origin.
    pub repository: Option<String>,
    pub branch: String,
    pub base: String,
    pub lands: bool,
    pub stream: String,
    pub mark: Option<String>,
    /// The kind's stages by name, in order.
    pub stages: Vec<String>,
    pub launched_at: Option<String>,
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

/// What flume's store gives of a place: its id, its lease, the facts it
/// was launched with, its phase with why its work is over, the commit that
/// landed and when its phase took its time, each stage by its index, and
/// each question with its answer and each end, in order of its key.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaceFacts {
    pub id: String,
    pub lease: Option<LeaseFacts>,
    pub launch: LaunchFacts,
    /// `making`, `live`, `over`, `gone` or `tidied`.
    pub phase: String,
    /// `landed`, `dropped` or `done`, where its work is over.
    pub over: Option<String>,
    pub commit: Option<String>,
    pub phase_at: Option<String>,
    pub stages: Vec<StageFacts>,
    pub questions: Vec<QuestionFacts>,
    pub ends: Vec<EndFacts>,
}

/// The state a stage stands in before it is reached.
pub const NOT_REACHED: &str = "not-reached";

/// The phase a place stands in from its launch until a phase is given it.
pub const MAKING: &str = "making";

impl PlaceFacts {
    /// A place as its `PlaceLaunched` alone makes it: its kind's stages not
    /// reached and never started, its phase `making`, and nothing asked or
    /// ended.
    pub fn launched(id: &str, lease: Option<LeaseFacts>, launch: LaunchFacts) -> PlaceFacts {
        let stages = launch
            .stages
            .iter()
            .map(|name| StageFacts {
                name: name.clone(),
                state: NOT_REACHED.to_string(),
                starts: 0,
                since: None,
            })
            .collect();
        PlaceFacts {
            id: id.to_string(),
            lease,
            launch,
            phase: MAKING.to_string(),
            over: None,
            commit: None,
            phase_at: None,
            stages,
            questions: vec![],
            ends: vec![],
        }
    }
}

/// The events that say a place's facts, each of version 1: each builds the
/// event of one fact of the place as it stands, so that the fold of the
/// event gives that fact.
impl PlaceFacts {
    /// `PlaceLaunched` of the place's launch facts and its lease.
    pub fn launched_event(&self) -> Event {
        let launch = &self.launch;
        self.event(
            "v1.PlaceLaunched",
            json!({
                "name": launch.name,
                "kind": launch.kind,
                "version": launch.version,
                "identity": launch.identity,
                "repository": launch.repository,
                "branch": launch.branch,
                "base": launch.base,
                "lands": launch.lands,
                "stream": launch.stream,
                "mark": launch.mark,
                "stages": launch.stages,
                "launched_at": launch.launched_at,
            }),
        )
    }

    /// `PlacePhaseChanged` of the place's phase.
    pub fn phase_event(&self) -> Event {
        let mut fields = json!({
            "phase": self.phase,
            "commit": self.commit,
            "at": self.phase_at,
        });
        if let Some(over) = &self.over {
            fields["over"] = json!(over);
        }
        self.event("v1.PlacePhaseChanged", fields)
    }

    /// `PlaceRemoved` of the place, at `at`.
    pub fn removed_event(&self, at: &str) -> Event {
        self.event("v1.PlaceRemoved", json!({ "at": at }))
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

    /// The fold of one event: `PlaceLaunched` makes a place or replaces its
    /// launch facts and its lease, keeping what else it holds;
    /// `PlacePhaseChanged`, `StageChanged`, `QuestionAsked`,
    /// `QuestionAnswered` and `EndRecorded` change what they name of a
    /// place that stands, and nothing of one that does not; `PlaceRemoved`
    /// takes the place out; an offer, a lease and a live control change no
    /// place.
    pub fn apply(&mut self, event: &Event) {
        match event {
            Event::PlaceLaunched(launched) => {
                let lease = lease_of(&launched.lease);
                let launch = launch_of(launched);
                match self.places.get_mut(launched.place.as_str()) {
                    Some(place) => {
                        place.lease = lease;
                        place.launch = launch;
                    }
                    None => {
                        let place = PlaceFacts::launched(&launched.place, lease, launch);
                        self.places.insert(place.id.clone(), place);
                    }
                }
            }
            Event::PlacePhaseChanged(changed) => {
                if let Some(place) = self.places.get_mut(changed.place.as_str()) {
                    place.phase = word(&changed.phase);
                    place.over = changed.over.as_ref().map(word);
                    place.commit = changed.commit.clone();
                    place.phase_at = changed.at.clone();
                }
            }
            Event::PlaceRemoved(removed) => {
                self.places.remove(removed.place.as_str());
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
        version: launched.version,
        identity: launched.identity.clone(),
        repository: launched.repository.clone(),
        branch: launched.branch.clone(),
        base: launched.base.clone(),
        lands: launched.lands,
        stream: launched.stream.clone(),
        mark: launched.mark.clone(),
        stages: launched.stages.clone(),
        launched_at: launched.launched_at.clone(),
    }
}
