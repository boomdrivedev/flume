//! The one meaning of flume's events in Rust
//! (each-place-is-a-state-machine-built-from-its-events,
//! each-event-of-a-place-holds-its-own-facts). The module has three parts:
//!
//! - [`PlaceFacts`]: what flume's store gives of each place.
//! - [`Places::apply`]: the fold that makes those places from the store's
//!   events.
//! - [`Places::admit`]: the guard that checks the launches, ends, runs and
//!   ends of runs in a commit against the places that a store holds.
//!
//! [`Controls`] does the same for the live controls: [`ControlFacts`], the
//! fold of the asks and their answers, and the guard of a commit's answers
//! (a-live-control-is-the-clouds-on-every-host).

use crate::elaborations::{CloseFacts, SaidFacts};
use crate::{v1, v10, v2, v3, v8, Answers, Event, QuestionSet};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// The lease that a place runs under: its launch and the lease's number.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct LeaseFacts {
    pub launch: String,
    pub number: i64,
}

/// A place's launch, as `PlaceLaunched` gives it. It holds the place's name
/// and the kind's identity, as the kind's source spells it. It also holds
/// the repository, the branch, the base and `launched_at`, the launch's
/// time. A launch of version 3 or 10 also holds the place's stream and its
/// priority at the launch, and one of version 1 holds neither
/// (flumes-store-records-each-wait-for-room-and-each-priority).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaunchFacts {
    pub name: String,
    /// The kind's identity, `<source>/<name>@<version>`.
    pub kind: String,
    /// The repository's `owner/name`, when its clone has a forge origin.
    pub repository: Option<String>,
    pub branch: String,
    pub base: String,
    pub launched_at: String,
    /// The name of the stream that the launch gave the place's agents. A
    /// live control's move gives the place another stream, which
    /// [`PlaceFacts::stream`] holds, and this stays the launch's. It is
    /// none for a launch of version 1, and read as none from facts that
    /// lack it.
    #[serde(default)]
    pub stream: Option<String>,
    /// The place's priority at the launch. It is none for a launch of
    /// version 1, and read as none from facts that lack it.
    #[serde(default)]
    pub priority: Option<i64>,
    /// The id that the caller gave the launch, by which it finds the place
    /// and its end. Under a lease it is the lease's launch. It is none
    /// where the caller gave none, and left out then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub launch_id: Option<String>,
    /// The id of the elaboration that the place runs, which only a launch of
    /// version 10 gives. None for work that no elaboration started, and left
    /// out then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub elaboration: Option<String>,
}

/// The close of a place's elaboration, as the place's own `FinishRequested`
/// holds it: its two facts, who closed it and when. The first counts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClosedFacts {
    pub close: CloseFacts,
    pub by: Option<String>,
    pub at: String,
}

/// What a person asked back in place of an answer, as `QuestionAskedBack`
/// gives it. It ends the question with no answer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AskedBackFacts {
    pub words: String,
    /// What the person had picked till then, which is no answer.
    pub picked: Answers,
    pub by: Option<String>,
    pub at: String,
}

/// A place's end, as `PlaceEnded` gives it. It holds the outcome, the commit
/// that landed, and `ended_at`, the time when flume read or took the end.
/// Only an end of version 10 gives a reason and a head.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndedFacts {
    /// `landed`, `dropped`, `done` or `refused`.
    pub outcome: String,
    pub commit: Option<String>,
    pub ended_at: String,
    /// The id of the launch that ended, as [`LaunchFacts::launch_id`]
    /// gives it, so an end is read by its launch with no other event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub launch_id: Option<String>,
    /// Why the place ended, in flume's own words. None where the outcome
    /// says all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The commit at the head of the branch that flume keeps, from which a
    /// new launch can go on. None where flume keeps none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head: Option<String>,
}

/// A stage of a place, with each of its runs in order of number. The
/// stage's name is unique within its place.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageFacts {
    pub name: String,
    pub runs: Vec<RunFacts>,
}

/// What a run of a stage runs, as `v8.StageStarted` says it: its agent, or
/// its kind's command. The place's facts do not hold it, since nothing of
/// flume reads it back.
pub use crate::v8::StageStartedRuns as Runs;

/// A run of a stage, as `StageStarted` of any version gives it. It holds the run's id, its
/// number within the stage from 1, and the time when flume took its start.
/// It holds each end of the run in order of number.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunFacts {
    pub run_id: String,
    pub run: i64,
    pub started_at: String,
    pub ends: Vec<RunEndFacts>,
}

/// A wait for room of a stage of a place, as `RoomWaitBegan` and
/// `RoomWaitEnded` give it. It holds the stage's name, `began_at`, the time
/// flume first read the wait, and `ended_at`, the time flume read its end.
/// `ended_at` is none while the wait stands open. A stage that waits again
/// has a wait of its own.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomWaitFacts {
    pub stage: String,
    pub began_at: String,
    pub ended_at: Option<String>,
}

/// An end of a run, as `StageEnded` of any version gives it. It holds
/// the end's number within the run from 1, its outcome, and the time when
/// flume read it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunEndFacts {
    pub end: i64,
    /// `delivered`, `ended-short`, `finished`, `lost` or `never-begun` in
    /// version 1. Version 2 adds `failed`.
    pub outcome: String,
    pub ended_at: String,
}

/// The answer that flume took for a question: its words, who gave it and
/// when, and for a question asked as a set what was given for each part,
/// where it was answered so.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnswerFacts {
    pub words: String,
    pub by: Option<String>,
    pub at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answers: Option<Answers>,
}

/// A hold on a question that the place waits on. `QuestionHeld` gives its
/// words, who put the hold and when. `QuestionHoldEnded` gives `ended`, the
/// time when the hold stopped. `ended` is none while the hold stands.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HoldFacts {
    pub words: String,
    pub by: Option<String>,
    pub at: String,
    pub ended: Option<String>,
}

impl HoldFacts {
    /// Whether `other` is the same hold. Two holds are the same when their
    /// words, who put them and when are equal. Whether they ended does not
    /// count.
    pub fn same_put(&self, other: &HoldFacts) -> bool {
        (&self.words, &self.by, &self.at) == (&other.words, &other.by, &other.at)
    }
}

/// A question that waits on a place's caller
/// (each-wait-of-a-place-on-its-caller-is-one-question,
/// each-event-of-a-place-holds-its-own-facts). The fields are:
///
/// - `key`: the key of a stop-short's end, a decision's id `<region>#<n>`,
///   or `wait/<why>/<target>/<since>` for any other wait.
/// - `id`: a UUID version 7 that the question keeps.
/// - `stage`, `words` and `addressee`: as the question was asked.
/// - `asked_at`: when flume first read the question.
/// - `moves`: the moves that the question took as it was asked, or as its
///   last event of version 1 on them gives them, in the order `answer`,
///   `retry`, `hold`, `drop`. A question with an answer takes none of them.
/// - `set`: the parts of a question that was asked as a set, which `words`
///   say as one text.
/// - `hold`: the last hold put on the question, if any.
/// - `answer`: the answer that flume took for the question, if any.
/// - `asked_back`: what a person asked back in place of an answer, if they
///   did, which ends the question too.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionFacts {
    pub key: String,
    pub id: String,
    pub stage: Option<String>,
    pub words: Option<String>,
    pub addressee: Option<String>,
    pub asked_at: String,
    pub moves: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub set: Option<QuestionSet>,
    pub hold: Option<HoldFacts>,
    pub answer: Option<AnswerFacts>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked_back: Option<AskedBackFacts>,
}

impl QuestionFacts {
    /// Whether the question still waits: nobody answered it, and nobody
    /// asked something back on it.
    pub fn open(&self) -> bool {
        self.answer.is_none() && self.asked_back.is_none()
    }
}

/// flume's answer to a member's move, as `MoveAnswered` gives it. It says
/// whether flume did the move, why not, the host, and when.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoveAnswerFacts {
    pub done: bool,
    pub words: Option<String>,
    pub host: Option<String>,
    pub at: String,
}

impl MoveAnswerFacts {
    /// `MoveAnswered` of the move `id` of the place `place`, which runs under
    /// `lease`.
    pub fn event(&self, place: &str, lease: Option<&LeaseFacts>, id: &str) -> Event {
        made::<v1::MoveAnswered>(json!({
            "id": id,
            "place": place,
            "lease": lease_json(lease),
            "done": self.done,
            "words": self.words,
            "host": self.host,
            "at": self.at,
        }))
    }
}

/// `QuestionWordsChanged` of the question `question` of the place `place`,
/// which runs under `lease`: it waits on `words` now, read at `at`
/// (each-wait-of-a-place-on-its-caller-is-one-question).
pub fn question_words_changed(
    place: &str,
    lease: Option<&LeaseFacts>,
    question: &str,
    words: &str,
    at: &str,
) -> Event {
    made::<v1::QuestionWordsChanged>(json!({
        "place": place,
        "lease": lease_json(lease),
        "question": question,
        "words": words,
        "at": at,
    }))
}

/// A member's move on a question of a place, as `MoveMade` gives it
/// (a-members-move-on-a-places-question-is-an-event-in-flumes-store). It
/// holds the move's id, the place, the question's id, the move, its words or
/// the answers that it gives for each part of a set, and the member who made it and when. It holds flume's answer once flume
/// answers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoveFacts {
    pub id: String,
    pub place: String,
    pub question: String,
    /// `answer`, `retry`, `drop` or `ask`, or `hold`, which only version 1
    /// has.
    pub r#move: String,
    pub words: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answers: Option<Answers>,
    /// For an `ask`, what the member had picked till then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picked: Option<Answers>,
    /// The new words that go to the agent with the move.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub said: Vec<SaidFacts>,
    pub by: String,
    pub made_at: String,
    pub answer: Option<MoveAnswerFacts>,
}

/// An amendment of a unit's words, whole: the published `unit_amendment`,
/// which the store, the socket, status and the command all give alike.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Amendment {
    pub id: String,
    /// The amendment before it, by its id; none for the first.
    pub follows: Option<String>,
    /// The planning run that made it, by its place's id in flume's store;
    /// none for a person's own.
    pub made_by: Option<String>,
    pub claims: Vec<AmendedClaim>,
    /// The unit's new words, whole.
    pub words: String,
    /// What to change in the work.
    pub change: String,
}

/// A claim's newer version, with the version that it replaces.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AmendedClaim {
    pub claim: String,
    pub replaces: String,
}

impl From<&v10::UnitAmendment> for Amendment {
    fn from(of: &v10::UnitAmendment) -> Amendment {
        Amendment {
            id: of.id.clone(),
            follows: of.follows.clone(),
            made_by: of.made_by.clone(),
            claims: of
                .claims
                .iter()
                .map(|of| AmendedClaim {
                    claim: of.claim.clone(),
                    replaces: of.replaces.clone(),
                })
                .collect(),
            words: of.words.clone(),
            change: of.change.clone(),
        }
    }
}

impl From<&Amendment> for v10::UnitAmendment {
    fn from(of: &Amendment) -> v10::UnitAmendment {
        v10::UnitAmendment {
            id: of.id.clone(),
            follows: of.follows.clone(),
            made_by: of.made_by.clone(),
            claims: of
                .claims
                .iter()
                .map(|of| v10::UnitAmendmentClaimsItem {
                    claim: of.claim.clone(),
                    replaces: of.replaces.clone(),
                })
                .collect(),
            words: of.words.clone(),
            change: of.change.clone(),
        }
    }
}

/// What flume's store gives of a place. It holds the place's id, lease and
/// launch, and its end once it ended. It holds its stream and its priority
/// now. It holds
/// each stage with its runs, in order of the stage's name. It holds each
/// question with its answer, in order of key. It holds each move made on
/// the questions with its answer, in order of id. It holds each wait for
/// room of its stages, in order of stage and then of its begin. It holds
/// each amendment of the place whole, in the store's order. The store
/// keeps a place from its launch on, and keeps its end too.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaceFacts {
    pub id: String,
    pub lease: Option<LeaseFacts>,
    pub launch: LaunchFacts,
    pub ended: Option<EndedFacts>,
    pub stages: Vec<StageFacts>,
    pub questions: Vec<QuestionFacts>,
    pub moves: Vec<MoveFacts>,
    /// The place's stream now: the stream of its newest live control's move
    /// that a host answered done, else its launch's. It is none for a
    /// launch of version 1 that no move gave a stream, and read as none
    /// from facts that lack it
    /// (a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents).
    #[serde(default)]
    pub stream: Option<String>,
    /// The place's priority now: its newest change's, else its launch's. It
    /// is none for a launch of version 1 whose priority never changed, and
    /// read as none from facts that lack it.
    #[serde(default)]
    pub priority: Option<i64>,
    /// Each wait for room of the place's stages, in order of stage and then
    /// of `began_at`, read as none from facts that lack them.
    #[serde(default)]
    pub waits: Vec<RoomWaitFacts>,
    /// Each amendment that flume keeps with the place, in the order kept,
    /// read as none from facts that lack them.
    #[serde(default)]
    pub amendments: Vec<Amendment>,
    /// The close of the elaboration that the place runs, once the place
    /// holds one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed: Option<ClosedFacts>,
}

impl PlaceFacts {
    /// A place as its `PlaceLaunched` alone makes it. It has no end, no
    /// stage, no question, no wait and no amendment, and its stream and its priority are
    /// its launch's.
    pub fn launched(id: &str, lease: Option<LeaseFacts>, launch: LaunchFacts) -> PlaceFacts {
        PlaceFacts {
            id: id.to_string(),
            lease,
            stream: launch.stream.clone(),
            priority: launch.priority,
            launch,
            ended: None,
            stages: vec![],
            questions: vec![],
            moves: vec![],
            waits: vec![],
            amendments: vec![],
            closed: None,
        }
    }

    /// Whether `launch` under `lease` repeats the place's launch, whatever
    /// its time. The guard refuses a launch that differs, naming the place,
    /// since a place launches once.
    fn launched_again(
        &self,
        mut launch: LaunchFacts,
        lease: Option<LeaseFacts>,
    ) -> Result<bool, String> {
        launch.launched_at.clone_from(&self.launch.launched_at);
        if self.launch == launch && self.lease == lease {
            return Ok(true);
        }
        Err(format!(
            "the place {} was launched as {} on {} from {}, and launches once",
            self.id, self.launch.name, self.launch.branch, self.launch.base
        ))
    }

    /// The wait for room of the stage `stage` that stands open, when the
    /// place holds one.
    pub fn open_wait(&self, stage: &str) -> Option<&RoomWaitFacts> {
        self.waits
            .iter()
            .find(|wait| wait.stage == stage && wait.ended_at.is_none())
    }

    /// The stage called `name`, when the place holds a run of it.
    pub fn stage(&self, name: &str) -> Option<&StageFacts> {
        self.stages.iter().find(|stage| stage.name == name)
    }

    /// The question whose id is `id`, when the place holds it.
    pub fn question_of_id(&self, id: &str) -> Option<&QuestionFacts> {
        self.questions.iter().find(|question| question.id == id)
    }

    /// The move whose id is `id`, when the place holds it.
    pub fn move_of(&self, id: &str) -> Option<&MoveFacts> {
        self.moves.iter().find(|made| made.id == id)
    }

    /// The run numbered `run` of the stage `stage`, when the place holds
    /// it.
    pub fn run(&self, stage: &str, run: i64) -> Option<&RunFacts> {
        self.stage(stage)?.runs.iter().find(|held| held.run == run)
    }
}

/// The events that state a place's facts. Each method builds the event of
/// one fact of the place as it stands now. The fold of that event gives the
/// same fact back. Each event is of version 1, except a failed run's end,
/// which is of version 2, a launch, a change of priority and a wait for
/// room's begin and end, which are of version 3, and a run's start, which is
/// of version 8
/// (version-three-of-flumes-store-holds-each-places-stream-priority-and-waits).
impl PlaceFacts {
    /// `v3.PlaceLaunched` of the place's launch and lease. It is none when
    /// the launch holds no stream or no priority, as one that the store
    /// holds in version 1.
    pub fn launched_event(&self) -> Option<Event> {
        let launch = &self.launch;
        let (stream, priority) = (launch.stream.as_ref()?, launch.priority?);
        Some(self.event::<v3::PlaceLaunched>(json!({
            "name": launch.name,
            "kind": launch.kind,
            "repository": launch.repository,
            "branch": launch.branch,
            "base": launch.base,
            "launched_at": launch.launched_at,
            "stream": stream,
            "priority": priority,
        })))
    }

    /// `PlacePriorityChanged` of the place to `priority`, which flume took
    /// at `at`.
    pub fn priority_changed_event(&self, priority: i64, at: &str) -> Event {
        self.event::<v3::PlacePriorityChanged>(json!({
            "priority": priority,
            "changed_at": at,
        }))
    }

    /// `RoomWaitBegan` of the place's stage `stage`, whose wait flume first
    /// read at `at`.
    pub fn wait_began_event(&self, stage: &str, at: &str) -> Event {
        self.event::<v3::RoomWaitBegan>(json!({
            "stage": stage,
            "began_at": at,
        }))
    }

    /// `RoomWaitEnded` of the place's stage `stage`, whose wait's end flume
    /// read at `at`.
    pub fn wait_ended_event(&self, stage: &str, at: &str) -> Event {
        self.event::<v3::RoomWaitEnded>(json!({
            "stage": stage,
            "ended_at": at,
        }))
    }

    /// `PlaceEnded` of the place's end. It is none when the place did not
    /// end.
    pub fn ended_event(&self) -> Option<Event> {
        let ended = self.ended.as_ref()?;
        Some(self.event::<v1::PlaceEnded>(json!({
            "outcome": ended.outcome,
            "commit": ended.commit,
            "ended_at": ended.ended_at,
        })))
    }

    /// `v8.StageStarted` of `run`, a run of the place's stage `stage` which
    /// runs `runs`.
    pub fn started_event(&self, stage: &str, run: &RunFacts, runs: Runs) -> Event {
        self.event::<v8::StageStarted>(json!({
            "run_id": run.run_id,
            "stage": stage,
            "run": run.run,
            "started_at": run.started_at,
            "runs": runs,
        }))
    }

    /// `StageEnded` of `end`, an end of the place's run `run`. The event
    /// names its place only through its run. An end `failed` takes
    /// `v2.StageEnded`, because only version 2 holds it. Every other end
    /// takes `v1.StageEnded`.
    pub fn run_ended_event(&self, run: &RunFacts, end: &RunEndFacts) -> Event {
        let mut fields = json!({
            "run_id": run.run_id,
            "end": end.end,
            "outcome": end.outcome,
            "ended_at": end.ended_at,
        });
        fields["lease"] = self.lease_json();
        if end.outcome == FAILED {
            made::<v2::StageEnded>(fields)
        } else {
            made::<v1::StageEnded>(fields)
        }
    }

    /// `QuestionAsked` of `question`.
    pub fn asked_event(&self, question: &QuestionFacts) -> Event {
        self.event::<v1::QuestionAsked>(json!({
            "id": question.id,
            "question": question.key,
            "stage": question.stage,
            "words": question.words,
            "addressee": question.addressee,
            "asked_at": question.asked_at,
            "moves": question.moves,
        }))
    }

    /// `QuestionAnswered` of the answer of `question`, by the question's
    /// id. It is none when the question has no answer.
    pub fn answered_event(&self, question: &QuestionFacts) -> Option<Event> {
        let answer = question.answer.as_ref()?;
        Some(self.event::<v1::QuestionAnswered>(json!({
            "question": question.id,
            "words": answer.words,
            "by": answer.by,
            "at": answer.at,
        })))
    }

    /// `QuestionWordsChanged` of `question`, by the question's id. It gives
    /// the words now, read at `at`. It is none when the question has no
    /// words.
    pub fn words_changed_event(&self, question: &QuestionFacts, at: &str) -> Option<Event> {
        let words = question.words.as_ref()?;
        Some(self.event::<v1::QuestionWordsChanged>(json!({
            "question": question.id,
            "words": words,
            "at": at,
        })))
    }

    /// `QuestionMovesChanged` of `question`, by the question's id. It gives
    /// the moves that the question takes now, read at `at`.
    pub fn moves_changed_event(&self, question: &QuestionFacts, at: &str) -> Event {
        self.event::<v1::QuestionMovesChanged>(json!({
            "question": question.id,
            "moves": question.moves,
            "at": at,
        }))
    }

    /// `MoveMade` of `made`, a member's move on a question of the place: of
    /// version 10 where it holds what version 1 cannot, an `ask`, what was
    /// picked or new words, and else of version 1.
    pub fn made_event(&self, made: &MoveFacts) -> Event {
        if made.r#move == "ask" || made.picked.is_some() || !made.said.is_empty() {
            return self.made_event_v10(made);
        }
        let mut fields = json!({
            "id": made.id,
            "question": made.question,
            "move": made.r#move,
            "words": made.words,
            "by": made.by,
            "made_at": made.made_at,
        });
        if let Some(answers) = &made.answers {
            fields["answers"] = json!(answers);
        }
        self.event::<v1::MoveMade>(fields)
    }

    /// `v10.MoveMade` of `made`, a member's move on a question of the place.
    pub fn made_event_v10(&self, made: &MoveFacts) -> Event {
        self::made::<v10::MoveMade>(json!({
            "move_id": made.id,
            "place_id": self.id,
            "launch_id": self.launch.launch_id,
            "lease_number": self.lease.as_ref().map(|lease| lease.number),
            "question_id": made.question,
            "move": made.r#move,
            "words": made.words,
            "answers": made.answers,
            "picked": made.picked,
            "said": made.said,
            "by": made.by,
            "made_at": made.made_at,
        }))
    }

    /// `MoveAnswered` of the move `id` of the place, with `answer`.
    pub fn move_answered_event(&self, id: &str, answer: &MoveAnswerFacts) -> Event {
        answer.event(&self.id, self.lease.as_ref(), id)
    }

    /// The event of the type `T` of the place: `fields` with the place's id
    /// and lease added, made as [`made`] makes it.
    fn event<T: livestore_schema::Event + Into<Event>>(&self, mut fields: Value) -> Event {
        fields["place"] = json!(self.id);
        fields["lease"] = self.lease_json();
        made::<T>(fields)
    }

    /// The place's lease as an event writes it. It is null when the place
    /// has no lease.
    fn lease_json(&self) -> Value {
        lease_json(self.lease.as_ref())
    }
}

fn lease_json(lease: Option<&LeaseFacts>) -> Value {
    match lease {
        Some(lease) => json!({ "launch": lease.launch, "number": lease.number }),
        None => Value::Null,
    }
}

/// The event of the type `T`, its version's type, read from `fields` and
/// made with no check, so that an event past a limit of its schema is made
/// here and refused at its commit, in words that hold none of its values.
/// It panics only where the facts do not read into the type, a fault of
/// flume's own.
fn made<T: livestore_schema::Event + Into<Event>>(fields: Value) -> Event {
    serde_json::from_value::<T>(fields)
        .map(Into::into)
        .unwrap_or_else(|why| panic!("a place's facts make no {}: {why}", T::NAME))
}

/// Each move of `places` that has no answer, in order of id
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

/// The places that a list of events makes, by id. It also keeps the place
/// and stage of each run, by the run's id, and each live control's move
/// that the events ask, by the control's id.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Places {
    places: BTreeMap<String, PlaceFacts>,
    runs: BTreeMap<String, (String, String)>,
    moves: BTreeMap<String, AskedMove>,
}

/// A live control's move that `LiveControlAsked` asks: the place and the
/// stream it names, and whether the fold has taken an answer of it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct AskedMove {
    place: String,
    stream: String,
    answered: bool,
}

impl Places {
    /// The places as `held` gives them, with each run indexed by its id.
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

    /// The places that `events` make, applied in order.
    pub fn of<'a>(events: impl IntoIterator<Item = &'a Event>) -> Places {
        let mut places = Places::default();
        for event in events {
            places.apply(event);
        }
        places
    }

    /// The question `id` of the place `place`, when both exist.
    fn question_mut(&mut self, place: &str, id: &str) -> Option<&mut QuestionFacts> {
        self.places
            .get_mut(place)?
            .questions
            .iter_mut()
            .find(|question| question.id == id)
    }

    /// The end of a place that stands: its first, which ends each open wait
    /// of the place too.
    fn place_ended(&mut self, place: &str, end: EndedFacts) {
        let place = self.places.get_mut(place);
        let Some(place) = place.filter(|place| place.ended.is_none()) else {
            return;
        };
        for wait in &mut place.waits {
            wait.ended_at.get_or_insert_with(|| end.ended_at.clone());
        }
        place.ended = Some(end);
    }

    /// A move of a place that exists, once by its id.
    fn move_made(&mut self, made: MoveFacts) {
        let Some(place) = self.places.get_mut(&made.place) else {
            return;
        };
        let at = place.moves.binary_search_by(|held| held.id.cmp(&made.id));
        if let Err(at) = at {
            place.moves.insert(at, made);
        }
    }

    fn wait_began(&mut self, place: &str, stage: &str, at: &str) {
        let Some(place) = self.places.get_mut(place) else {
            return;
        };
        if place.ended.is_some() || place.open_wait(stage).is_some() {
            return;
        }
        let wait = RoomWaitFacts {
            stage: stage.to_string(),
            began_at: at.to_string(),
            ended_at: None,
        };
        let at = place
            .waits
            .partition_point(|held| (&held.stage, &held.began_at) <= (&wait.stage, &wait.began_at));
        place.waits.insert(at, wait);
    }

    fn wait_ended(&mut self, place: &str, stage: &str, at: &str) {
        let waits = self
            .places
            .get_mut(place)
            .map(|place| place.waits.iter_mut());
        let mut open = waits
            .into_iter()
            .flatten()
            .filter(|wait| wait.ended_at.is_none());
        if let Some(wait) = open.find(|wait| wait.stage == stage) {
            wait.ended_at = Some(at.to_string());
        }
    }

    /// The places, in order of id.
    pub fn places(&self) -> Vec<PlaceFacts> {
        self.places.values().cloned().collect()
    }

    /// The place whose id is `id`, when it exists.
    pub fn get(&self, id: &str) -> Option<&PlaceFacts> {
        self.places.get(id)
    }

    /// The run whose id is `run_id`, with its place and the name of its
    /// stage, when the run exists.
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

    /// The guard of a commit. It answers which of `events` the store takes
    /// (every-act-of-flume-is-safe-to-repeat,
    /// each-leased-event-names-its-lease-and-each-act-runs-once,
    /// a-rail-item-is-ordered-by-its-questions-time-ordered-id,
    /// each-event-of-a-place-holds-its-own-facts). `events` is the batch
    /// that a commit gives. `held` is what the store holds of the places
    /// that the batch names, and of the runs that its ends of runs name.
    /// The guard checks each event against `held` and against the earlier
    /// events of the batch.
    ///
    /// These events are repeats, and the guard drops them:
    ///
    /// - `PlaceLaunched` of a place held with the same lease and launch,
    ///   whatever its time.
    /// - `PlaceEnded` of a place that ended with the same outcome and
    ///   commit, whatever its time.
    /// - `StageStarted` of a run that the place holds by stage and number,
    ///   whatever its id and time.
    /// - `StageEnded` of an end that the run holds by number, whatever its
    ///   outcome and time.
    /// - `QuestionAsked` of a question held by its key and id.
    /// - `QuestionAnswered` of a question that has an answer, whatever its
    ///   words and time.
    /// - `QuestionHeld` of the hold that the question holds, ended or not.
    /// - `QuestionHoldEnded` of a hold that ended.
    /// - `QuestionWordsChanged` of a question held with the same words.
    /// - `QuestionMovesChanged` of a question held with the same moves,
    ///   whatever its time.
    /// - `MoveMade` of a move that its place holds.
    /// - `MoveAnswered` of a move that has an answer, whatever its words.
    /// - `v3.PlaceLaunched` of a place held with the same lease and launch,
    ///   its stream and priority among it, whatever its time.
    /// - `PlacePriorityChanged` of the priority that its place holds now,
    ///   whatever its time.
    /// - `RoomWaitBegan` of a stage whose wait stands open, whatever its
    ///   time. A write that reads again after a moved version stamps a later
    ///   time, and must not be refused.
    /// - `RoomWaitEnded` of a stage with no wait open.
    ///
    /// These events refuse the whole batch:
    ///
    /// - `PlaceLaunched` that differs from the launch held.
    /// - `PlaceEnded` that differs from the end held.
    /// - `PlaceEnded` or `StageStarted` of a place that is not held.
    /// - A run or an end whose number is not one past the last.
    /// - A run under an id that another run holds.
    /// - An end of a run that is not held.
    /// - `QuestionAsked` of a key held under another id, or under an id
    ///   that another question holds.
    /// - `QuestionAnswered`, `QuestionHeld`, `QuestionHoldEnded`,
    ///   `QuestionWordsChanged` or `QuestionMovesChanged` of a question
    ///   that is not held.
    /// - `QuestionHoldEnded` of a question with no hold.
    /// - `MoveMade` under an id that a move of another place holds.
    /// - `MoveAnswered` of a move that is not held.
    /// - `v3.PlaceLaunched` of a held place with another stream or priority,
    ///   as any launch that differs from the launch held.
    /// - `RoomWaitBegan` of a place that is not held, or that ended.
    /// - `RoomWaitEnded` or `PlacePriorityChanged` of a place that is not
    ///   held.
    ///
    /// The error names the place, the stage and run, the run, the question
    /// or the move. Every other event passes: an event of version 10, which
    /// the turn of its place decides on the place's own state, a delivery's event of
    /// version 4 or 9, a host's decline of version 5, an account's reading of
    /// version 6, an offer of version 7, a member's signed claim of a move
    /// and the live controls among them, since [`Controls::admit`] guards a control's answers. A move's
    /// done answer alone, of the live controls, changes a place.
    pub fn admit(events: &[Event], held: &[PlaceFacts]) -> Result<Vec<Event>, String> {
        let mut working = Places::holding(held);
        let mut taken = vec![];
        for event in events {
            match event {
                Event::PlaceLaunched(launched) => {
                    if let Some(place) = working.get(&launched.place) {
                        if place.launched_again(launch_of(launched), lease_of(&launched.lease))? {
                            continue;
                        }
                    }
                }
                Event::V3PlaceLaunched(launched) => {
                    if let Some(place) = working.get(&launched.place) {
                        if place
                            .launched_again(launch_of_v3(launched), lease_of_v3(&launched.lease))?
                        {
                            continue;
                        }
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
                Event::StageStarted(_) | Event::V8StageStarted(_)
                    if working.started_again(&run_start_of(event).expect("a run's start"))? =>
                {
                    continue
                }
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
                Event::PlacePriorityChanged(changed) => {
                    let id = changed.place.as_str();
                    let Some(place) = working.get(id) else {
                        return Err(format!(
                            "the place {id} is not launched in flume's store, so its priority cannot change"
                        ));
                    };
                    if place.priority == Some(changed.priority) {
                        continue;
                    }
                }
                Event::RoomWaitBegan(began) => {
                    let (id, stage) = (began.place.as_str(), &began.stage);
                    let Some(place) = working.get(id) else {
                        return Err(format!(
                            "the place {id} is not launched in flume's store, so its stage {stage} cannot wait for room"
                        ));
                    };
                    if let Some(ended) = &place.ended {
                        return Err(format!(
                            "the place {id} ended {}, so its stage {stage} cannot wait for room",
                            ended.outcome
                        ));
                    }
                    if place.open_wait(stage).is_some() {
                        continue;
                    }
                }
                Event::RoomWaitEnded(ended) => {
                    let (id, stage) = (ended.place.as_str(), &ended.stage);
                    let Some(place) = working.get(id) else {
                        return Err(format!(
                            "the place {id} is not launched in flume's store, so no wait of its stage {stage} can end"
                        ));
                    };
                    if place.open_wait(stage).is_none() {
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

    /// Whether `started` repeats a run that the places hold, by its place,
    /// stage and number. The guard refuses `started` when its place is not
    /// held, or its number is not one past the stage's last. It also
    /// refuses `started` when another run holds its id. The error says
    /// which.
    fn started_again(&self, started: &RunStart<'_>) -> Result<bool, String> {
        let (id, stage, run) = (started.place, started.stage, started.run);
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
        if self.runs.contains_key(started.run_id) {
            return Err(format!(
                "the place {id}'s stage {stage} cannot start run {run} as {}, the id of another run",
                started.run_id
            ));
        }
        Ok(false)
    }

    /// Whether `asked` repeats a question that the places hold, by its key
    /// and id. The guard refuses `asked` when the question of its key has
    /// another id, or when another question has its id. The error says
    /// which.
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

    /// Whether `made` repeats a move that the places hold, by its place and
    /// id. The guard refuses `made` when a move of another place has its
    /// id.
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

    /// The question `id` of the place `place`. The guard refuses an event
    /// of the question when the place holds no such question.
    fn asked(&self, place: &str, id: &str) -> Result<&QuestionFacts, String> {
        self.get(place)
            .and_then(|held| held.question_of_id(id))
            .ok_or_else(|| {
                format!("the question {id} of the place {place} is not asked in flume's store")
            })
    }

    /// Whether `ended` repeats an end that the places hold, by its run and
    /// number. The guard refuses `ended` when its run is not held, or when
    /// its number is not one past the run's last. The error says which.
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

    /// The fold of one event:
    ///
    /// - The first `PlaceLaunched` of a place makes the place, and the
    ///   store keeps it.
    /// - The first `PlaceEnded` of a place that exists sets its end.
    /// - `StageStarted` of either version, of a place that exists, pushes its run, and makes a
    ///   new stage. The run's number must be one past the stage's last, and
    ///   its id must name no run held.
    /// - `StageEnded` of either version pushes its end to the run that its
    ///   id names. The end's number must be one past the run's last.
    /// - The first `QuestionAsked` of a key of a place that exists makes the
    ///   question.
    /// - `QuestionAnswered` sets the first answer of the question that its
    ///   id names.
    /// - `QuestionHeld` sets the question's hold, in place of any earlier
    ///   hold.
    /// - `QuestionHoldEnded` sets the end of a hold that stands.
    /// - `QuestionWordsChanged` sets the question's words.
    /// - `QuestionMovesChanged` sets the question's moves.
    /// - `MoveMade` of a place that exists pushes its move once, by its id.
    /// - `MoveAnswered` sets the first answer of the move that its id names.
    /// - `v3.PlaceLaunched` makes the place as version 1's does, with its
    ///   stream and its priority.
    /// - `PlacePriorityChanged` sets the place's priority.
    /// - `RoomWaitBegan` opens a wait of its stage, where the place stands
    ///   with no end and the stage has no wait open.
    /// - `RoomWaitEnded` ends the stage's open wait at its time.
    /// - The first `PlaceEnded` also ends each open wait of its place at the
    ///   end's time, so no wait outlives its place
    ///   (flumes-store-records-each-wait-for-room-and-each-priority).
    /// - The first `LiveControlAsked` of an id that asks a move is kept, with
    ///   its place and its stream.
    /// - The first `LiveControlAnswered` of a move kept, where done and its
    ///   place exists, sets the place's stream to the move's. Every later
    ///   answer of the move changes nothing, as [`Controls::admit`] takes
    ///   none
    ///   (a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents).
    /// - Each event of version 10 of a launch, an end, a priority, a wait for
    ///   room, a run, its end, a question or its answer does as the older
    ///   event of the same fact does. `PlaceStreamChanged` sets the place's
    ///   stream (each-place-is-a-state-machine-built-from-its-events).
    /// - `AmendmentKept` adds the amendment to the place's, where it holds
    ///   none of that id: the first record of an id stands.
    ///   `AmendmentReceived` changes nothing here.
    /// - `v10.MoveMade` pushes its move as version 1's does.
    /// - The first `QuestionAskedBack` of a question ends it with no answer.
    /// - The first `FinishRequested` that holds a close closes the place's
    ///   elaboration. Any other changes nothing here.
    /// - `LeaseTaken` of the launch of a place's own lease, by that place,
    ///   gives the place the greater number of the two.
    ///
    /// Any other run or end, and any event of a place that does not exist,
    /// changes nothing. An offer and every other live control and
    /// answer change no place: a move's done answer alone changes one. Nor
    /// does a delivery's event of
    /// version 4, which names no place
    /// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it),
    /// nor a host's decline of version 5, which names a launch alone, nor
    /// any event of versions 6, 7 and 9: a member's signed claim of a move,
    /// `v9.MoveSigned`, names its place, and flume does the move from its
    /// `v1.MoveMade`.
    /// A place launches once and ends once, so a second launch or end
    /// changes nothing.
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
            Event::V3PlaceLaunched(launched) => {
                if !self.places.contains_key(launched.place.as_str()) {
                    let place = PlaceFacts::launched(
                        &launched.place,
                        lease_of_v3(&launched.lease),
                        launch_of_v3(launched),
                    );
                    self.places.insert(place.id.clone(), place);
                }
            }
            Event::V10PlaceLaunched(launched) => {
                if !self.places.contains_key(launched.place_id.as_str()) {
                    let lease = lease_of_v10(launched);
                    let place =
                        PlaceFacts::launched(&launched.place_id, lease, launch_of_v10(launched));
                    self.places.insert(place.id.clone(), place);
                }
            }
            Event::AmendmentKept(kept) => {
                if let Some(place) = self.places.get_mut(kept.place_id.as_str()) {
                    if !place.amendments.iter().any(|of| of.id == kept.amendment.id) {
                        place.amendments.push((&kept.amendment).into());
                    }
                }
            }
            Event::PlaceEnded(ended) => self.place_ended(&ended.place, ended_of(ended)),
            Event::V10PlaceEnded(ended) => self.place_ended(&ended.place_id, ended_of_v10(ended)),
            Event::V10PlacePriorityChanged(changed) => {
                if let Some(place) = self.places.get_mut(changed.place_id.as_str()) {
                    place.priority = Some(*changed.priority);
                }
            }
            Event::PlaceStreamChanged(changed) => {
                if let Some(place) = self.places.get_mut(changed.place_id.as_str()) {
                    place.stream = Some(changed.stream.0.clone());
                }
            }
            Event::PlacePriorityChanged(changed) => {
                if let Some(place) = self.places.get_mut(changed.place.as_str()) {
                    place.priority = Some(changed.priority);
                }
            }
            Event::RoomWaitBegan(began) => {
                self.wait_began(&began.place, &began.stage, &began.began_at);
            }
            Event::StageStartDelayed(began) => {
                self.wait_began(&began.place_id, &began.stage, &began.at);
            }
            Event::RoomWaitEnded(ended) => {
                self.wait_ended(&ended.place, &ended.stage, &ended.ended_at);
            }
            Event::StageStartDelayEnded(ended) => {
                self.wait_ended(&ended.place_id, &ended.stage, &ended.at);
            }
            Event::StageStarted(_) | Event::V8StageStarted(_) | Event::V10StageStarted(_) => {
                let started = run_start_of(event).expect("a run's start");
                let run_id = started.run_id;
                if self.runs.contains_key(run_id) {
                    return;
                }
                let Some(place) = self.places.get_mut(started.place) else {
                    return;
                };
                let at = match place
                    .stages
                    .binary_search_by(|held| held.name.as_str().cmp(started.stage))
                {
                    Ok(at) => at,
                    Err(at) if started.run == 1 => {
                        place.stages.insert(
                            at,
                            StageFacts {
                                name: started.stage.to_string(),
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
                        started_at: started.started_at.to_string(),
                        ends: vec![],
                    });
                    self.runs.insert(
                        run_id.to_string(),
                        (place.id.clone(), started.stage.to_string()),
                    );
                }
            }
            Event::StageEnded(_) | Event::V2StageEnded(_) | Event::V10StageEnded(_) => {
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
                            set: None,
                            hold: None,
                            answer: None,
                            asked_back: None,
                        },
                    );
                }
            }
            Event::V10QuestionAsked(asked) => {
                let Some(place) = self.places.get_mut(asked.place_id.as_str()) else {
                    return;
                };
                let held = place
                    .questions
                    .binary_search_by(|held| held.key.as_str().cmp(&asked.question_key));
                if let Err(at) = held {
                    let question = QuestionFacts {
                        key: asked.question_key.to_string(),
                        id: asked.question_id.0.clone(),
                        // A decision's is the state that carries it.
                        stage: asked.stage.0.clone().or_else(|| {
                            let region = asked.region_state.0.as_ref();
                            region.map(|region| region.state.to_string())
                        }),
                        words: asked
                            .question_text
                            .0
                            .as_ref()
                            .map(|words| words.text.to_string()),
                        addressee: asked.addressee.0.clone(),
                        asked_at: asked.at.0.clone(),
                        moves: asked.allowed_moves.iter().map(word).collect(),
                        set: asked.question_set.as_ref().map(QuestionSet::from),
                        hold: None,
                        answer: None,
                        asked_back: None,
                    };
                    place.questions.insert(at, question);
                }
            }
            // A stop-short's answer is said by its agent's event alone.
            Event::AnswerReceived(answered) => {
                if let Some(question) = self.question_mut(&answered.place_id, &answered.question_id)
                {
                    question.answer.get_or_insert_with(|| AnswerFacts {
                        words: answered.answer_text.text.to_string(),
                        by: answered.answered_by.0.clone(),
                        at: answered.at.0.clone(),
                        answers: answered.answers.as_ref().map(Answers::from),
                    });
                }
            }
            Event::V10QuestionAnswered(answered) => {
                if let Some(question) = self.question_mut(&answered.place_id, &answered.question_id)
                {
                    question.answer.get_or_insert_with(|| AnswerFacts {
                        words: answered.answer_text.text.to_string(),
                        by: answered.answered_by.0.clone(),
                        at: answered.at.0.clone(),
                        answers: answered.answers.as_ref().map(Answers::from),
                    });
                }
            }
            Event::QuestionAskedBack(asked) => {
                if let Some(question) = self.question_mut(&asked.place_id, &asked.question_id) {
                    question.asked_back.get_or_insert_with(|| AskedBackFacts {
                        words: asked.words.text.to_string(),
                        picked: Answers::from(&asked.picked),
                        by: asked.asked_by.0.clone(),
                        at: asked.at.0.clone(),
                    });
                }
            }
            Event::FinishRequested(asked) => {
                let place = self.places.get_mut(asked.place_id.as_str());
                if let (Some(place), Some(close)) = (place, &asked.close) {
                    place.closed.get_or_insert_with(|| ClosedFacts {
                        close: close.into(),
                        by: asked.requested_by.0.clone(),
                        at: asked.at.0.clone(),
                    });
                }
            }
            // A newer lease of the place's own launch, which its host took in
            // the place's id: the place goes on under it
            // (a-lease-replaced-drops-its-old-place).
            Event::LeaseTaken(taken) => {
                let place = self.places.get_mut(taken.place.as_str());
                let lease = place.and_then(|place| place.lease.as_mut());
                if let Some(lease) = lease.filter(|lease| lease.launch == *taken.launch) {
                    lease.number = lease.number.max(taken.lease);
                }
            }
            Event::QuestionAnswered(answered) => {
                if let Some(question) = self.question_mut(&answered.place, &answered.question) {
                    question.answer.get_or_insert_with(|| AnswerFacts {
                        words: answered.words.clone(),
                        by: answered.by.clone(),
                        at: answered.at.0.clone(),
                        answers: None,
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
            Event::LiveControlAsked(asked) => {
                if let v1::ControlAct::Move { place, stream } = &asked.control {
                    self.moves
                        .entry(asked.id.0.clone())
                        .or_insert_with(|| AskedMove {
                            place: place.0.clone(),
                            stream: stream.clone(),
                            answered: false,
                        });
                }
            }
            Event::LiveControlAnswered(answered) => {
                let Some(asked) = self.moves.get_mut(answered.id.as_str()) else {
                    return;
                };
                if std::mem::replace(&mut asked.answered, true) || !answered.done {
                    return;
                }
                if let Some(place) = self.places.get_mut(&asked.place) {
                    place.stream = Some(asked.stream.clone());
                }
            }
            Event::LaunchOffered(_)
            | Event::Delivery(_)
            | Event::Handover(_)
            | Event::Confirmation(_)
            | Event::Known(_)
            | Event::LaunchDeclined(_)
            | Event::ReadingTaken(_)
            | Event::V7LaunchOffered(_)
            | Event::V9Delivery(_)
            | Event::V9Handover(_)
            | Event::V9Confirmation(_)
            | Event::V9Known(_)
            | Event::MoveSigned(_)
            | Event::V9LaunchOffered(_)
            | Event::V10LaunchOffered(_)
            | Event::V10LaunchDeclined(_)
            | Event::ElaborationCloseRequested(_)
            | Event::MemberMessageAnswered(_)
            | Event::MemberMessageSent(_)
            | Event::MergeCancelRequested(_)
            | Event::MergeRequested(_)
            | Event::MergeStatusChanged(_)
            | Event::V9PlaceEnded(_)
            | Event::V9PlaceLaunched(_)
            | Event::AccountChanged(_)
            | Event::ExternalCallFinished(_)
            | Event::ExternalCallStarted(_)
            | Event::AgentDialogClosed(_)
            | Event::AgentDialogOpened(_)
            | Event::AmendmentReceived(_)
            | Event::BranchHeadMoved(_)
            | Event::AgentOpened(_)
            | Event::AgentStarted(_)
            | Event::BaseRevisionChanged(_)
            | Event::CheckoutAdded(_)
            | Event::CheckoutMoveFailed(_)
            | Event::CheckoutMoved(_)
            | Event::ConversationCarryFailed(_)
            | Event::DecisionAnswered(_)
            | Event::FixEnded(_)
            | Event::FixLaunched(_)
            | Event::MergeForecastChanged(_)
            | Event::LandingRefused(_)
            | Event::MoveClaimed(_)
            | Event::MoveApplied(_)
            | Event::WorktreeCreated(_)
            | Event::WorktreeRemoved(_)
            | Event::PlaceProblemFound(_)
            | Event::PlaceCleanedUp(_)
            | Event::PromptReceived(_)
            | Event::PromptSent(_)
            | Event::SetupStepFinished(_)
            | Event::RetryRequested(_)
            | Event::RoleWakeFailed(_)
            | Event::RoleWakeFailureEnded(_)
            | Event::StageSessionAdded(_)
            | Event::SessionClosed(_)
            | Event::SessionWentIdle(_)
            | Event::SessionKeptOpen(_)
            | Event::StageEntered(_)
            | Event::SessionHibernated(_)
            | Event::StageTimeLimitPassed(_)
            | Event::StageRecovered(_)
            | Event::StageStartRefused(_)
            | Event::SessionResumed(_)
            | Event::StageStopped(_)
            | Event::StageStuck(_)
            | Event::StartSettingsDiffered(_)
            | Event::StopRequested(_)
            | Event::SubmissionBlocked(_)
            | Event::SubmissionEnded(_)
            | Event::SubmissionQueued(_)
            | Event::WorkBecameReadyToSubmit(_)
            | Event::BaseMergeEnded(_)
            | Event::BaseMergeQueued(_)
            | Event::TransitionApplied(_)
            | Event::WaitStarted(_)
            | Event::WaitChanged(_)
            | Event::WaitEnded(_)
            | Event::WaitOverdue(_)
            | Event::WorkSentBack(_) => {}
            Event::MoveMade(made) => self.move_made(MoveFacts {
                id: made.id.0.clone(),
                place: made.place.0.clone(),
                question: made.question.0.clone(),
                r#move: word(&made.move_),
                words: made.words.clone(),
                answers: made.answers.as_ref().map(Answers::from),
                picked: None,
                said: vec![],
                by: made.by.clone(),
                made_at: made.made_at.0.clone(),
                answer: None,
            }),
            Event::V10MoveMade(made) => {
                let answers =
                    |of: &Option<_>| of.clone().map(|of| Answers::from(&v10::Answers(of)));
                self.move_made(MoveFacts {
                    id: made.move_id.0.clone(),
                    place: made.place_id.0.clone(),
                    question: made.question_id.0.clone(),
                    r#move: word(&made.move_),
                    words: made.words.clone(),
                    answers: answers(&made.answers),
                    picked: answers(&made.picked),
                    said: made.said.iter().map(SaidFacts::from).collect(),
                    by: made.by.clone(),
                    made_at: made.made_at.0.clone(),
                    answer: None,
                });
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

/// A live control's act, as `LiveControlAsked` gives it: pause, resume or
/// drain a stream, give a place a priority, or move a place to a stream
/// (a-live-control-is-the-clouds-on-every-host). Its JSON is the event's,
/// tagged by `act`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "act", rename_all = "lowercase")]
pub enum ControlActFacts {
    Pause { stream: String },
    Resume { stream: String },
    Drain { stream: String },
    Reprioritise { place: String, priority: i64 },
    Move { place: String, stream: String },
}

impl ControlActFacts {
    /// The act's word: `pause`, `resume`, `drain`, `reprioritise` or
    /// `move`.
    pub fn word(&self) -> &'static str {
        match self {
            ControlActFacts::Pause { .. } => "pause",
            ControlActFacts::Resume { .. } => "resume",
            ControlActFacts::Drain { .. } => "drain",
            ControlActFacts::Reprioritise { .. } => "reprioritise",
            ControlActFacts::Move { .. } => "move",
        }
    }

    /// The stream that the act names: a stream's control's, or a move's.
    /// It is none for a reprioritise.
    pub fn stream(&self) -> Option<&str> {
        match self {
            ControlActFacts::Pause { stream }
            | ControlActFacts::Resume { stream }
            | ControlActFacts::Drain { stream }
            | ControlActFacts::Move { stream, .. } => Some(stream),
            ControlActFacts::Reprioritise { .. } => None,
        }
    }

    /// The place that the act names, for a control of a place: a
    /// reprioritise or a move. It is none for a stream's control.
    pub fn place(&self) -> Option<&str> {
        match self {
            ControlActFacts::Reprioritise { place, .. } | ControlActFacts::Move { place, .. } => {
                Some(place)
            }
            _ => None,
        }
    }

    /// The priority that a reprioritise asks, else none.
    pub fn priority(&self) -> Option<i64> {
        match self {
            ControlActFacts::Reprioritise { priority, .. } => Some(*priority),
            _ => None,
        }
    }

    fn of(act: &v1::ControlAct) -> ControlActFacts {
        match act {
            v1::ControlAct::Pause { stream } => ControlActFacts::Pause {
                stream: stream.clone(),
            },
            v1::ControlAct::Resume { stream } => ControlActFacts::Resume {
                stream: stream.clone(),
            },
            v1::ControlAct::Drain { stream } => ControlActFacts::Drain {
                stream: stream.clone(),
            },
            v1::ControlAct::Reprioritise { place, priority } => ControlActFacts::Reprioritise {
                place: place.0.clone(),
                priority: *priority,
            },
            v1::ControlAct::Move { place, stream } => ControlActFacts::Move {
                place: place.0.clone(),
                stream: stream.clone(),
            },
        }
    }
}

/// A host's answer of a live control, as `LiveControlAnswered` gives it:
/// whether the host did it, its words, the host's id for the store's drive
/// or none, and when.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControlAnswerFacts {
    pub done: bool,
    pub words: Option<String>,
    pub host: Option<String>,
    pub at: String,
}

impl ControlAnswerFacts {
    /// `LiveControlAnswered` of the control `id`.
    pub fn event(&self, id: &str) -> Event {
        made::<v1::LiveControlAnswered>(json!({
            "id": id,
            "done": self.done,
            "words": self.words,
            "host": self.host,
            "at": self.at,
        }))
    }
}

/// A live control that flume's store holds: its id, its act and its time,
/// as `LiveControlAsked` gives them, and each host's first answer of it, in
/// the order the store took them
/// (flume-host-does-each-live-control-and-each-host-answers-it).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControlFacts {
    pub id: String,
    pub act: ControlActFacts,
    pub at: String,
    pub answers: Vec<ControlAnswerFacts>,
}

impl ControlFacts {
    /// The answer of the host `host`, by its id or none, when the control
    /// holds one.
    pub fn answer_of(&self, host: Option<&str>) -> Option<&ControlAnswerFacts> {
        self.answers
            .iter()
            .find(|answer| answer.host.as_deref() == host)
    }

    /// Whether the store holds the answer that the host `host` owes the
    /// control: of a stream's control, the host's own; of a place's
    /// control, any host's
    /// (flume-host-does-each-live-control-and-each-host-answers-it).
    pub fn answered_for(&self, host: Option<&str>) -> bool {
        if self.act.place().is_some() {
            !self.answers.is_empty()
        } else {
            self.answer_of(host).is_some()
        }
    }

    /// `LiveControlAsked` of the control.
    pub fn asked_event(&self) -> Event {
        let mut fields = json!({ "id": self.id, "at": self.at });
        fields["control"] = serde_json::to_value(&self.act).expect("an act writes as JSON");
        made::<v1::LiveControlAsked>(fields)
    }

    /// `LiveControlAnswered` of the control with `answer`.
    pub fn answered_event(&self, answer: &ControlAnswerFacts) -> Event {
        answer.event(&self.id)
    }
}

/// The live controls that the store's events make, in the order of their
/// asks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Controls {
    controls: Vec<ControlFacts>,
}

impl Controls {
    /// The controls as `held` gives them.
    pub fn holding(held: &[ControlFacts]) -> Controls {
        Controls {
            controls: held.to_vec(),
        }
    }

    /// The controls that `asks` and `answers` make: each `LiveControlAsked`
    /// of `asks`, in order, and then each `LiveControlAnswered` of
    /// `answers`, in order. Every other event of either changes nothing, so
    /// one log can be given as both.
    pub fn of<'a>(
        asks: impl IntoIterator<Item = &'a Event>,
        answers: impl IntoIterator<Item = &'a Event>,
    ) -> Controls {
        let mut controls = Controls::default();
        for event in asks {
            if let Event::LiveControlAsked(_) = event {
                controls.apply(event);
            }
        }
        for event in answers {
            if let Event::LiveControlAnswered(_) = event {
                controls.apply(event);
            }
        }
        controls
    }

    /// The controls, in the order of their asks.
    pub fn controls(&self) -> Vec<ControlFacts> {
        self.controls.clone()
    }

    /// The control whose id is `id`, when it is asked.
    pub fn get(&self, id: &str) -> Option<&ControlFacts> {
        self.controls.iter().find(|control| control.id == id)
    }

    /// The fold of one event:
    ///
    /// - The first `LiveControlAsked` of an id makes the control, after
    ///   each control asked before it.
    /// - `LiveControlAnswered` of a control asked adds its answer, the
    ///   first of its host alone, the host as its id or none.
    ///
    /// Every other event, an answer of a control not asked among them,
    /// changes nothing.
    pub fn apply(&mut self, event: &Event) {
        match event {
            Event::LiveControlAsked(asked) => {
                if self.get(&asked.id).is_none() {
                    self.controls.push(ControlFacts {
                        id: asked.id.0.clone(),
                        act: ControlActFacts::of(&asked.control),
                        at: asked.at.0.clone(),
                        answers: vec![],
                    });
                }
            }
            Event::LiveControlAnswered(answered) => {
                let Some(control) = self
                    .controls
                    .iter_mut()
                    .find(|control| control.id == *answered.id)
                else {
                    return;
                };
                if control.answer_of(answered.host.as_deref()).is_none() {
                    control.answers.push(ControlAnswerFacts {
                        done: answered.done,
                        words: answered.words.clone(),
                        host: answered.host.clone(),
                        at: answered.at.0.clone(),
                    });
                }
            }
            _ => {}
        }
    }

    /// The guard of a commit's answers. It answers which of `events` the
    /// store takes, against `held`, the controls of the store's whole log,
    /// and the earlier events of the batch
    /// (every-act-of-flume-is-safe-to-repeat,
    /// flume-host-does-each-live-control-and-each-host-answers-it):
    ///
    /// - `LiveControlAnswered` of a stream's control that its host
    ///   answered, and of a place's control that any host answered, is a
    ///   repeat, and the guard drops it.
    /// - `LiveControlAnswered` of a control that is not asked refuses the
    ///   whole batch, naming the control.
    ///
    /// Every other event passes.
    pub fn admit(events: &[Event], held: &[ControlFacts]) -> Result<Vec<Event>, String> {
        let mut working = Controls::holding(held);
        let mut taken = vec![];
        for event in events {
            if let Event::LiveControlAnswered(answered) = event {
                let id = answered.id.as_str();
                let Some(control) = working.get(id) else {
                    return Err(format!(
                        "the live control {id} is not asked in flume's store, so it cannot be answered"
                    ));
                };
                if control.answered_for(answered.host.as_deref()) {
                    continue;
                }
            }
            working.apply(event);
            taken.push(event.clone());
        }
        Ok(taken)
    }
}

/// The outcome of a run's end that only version 2 holds: a run of a command
/// stage that failed.
const FAILED: &str = "failed";

/// The start of a run, as `StageStarted` of either version gives it.
struct RunStart<'a> {
    run_id: &'a str,
    place: &'a str,
    stage: &'a str,
    run: i64,
    started_at: &'a str,
}

/// The start of a run that `event` gives, when `event` is `StageStarted` of
/// version 1 or 8. A store's log holds each start of the version it was
/// made in, so a stage's runs count on across the two.
fn run_start_of(event: &Event) -> Option<RunStart<'_>> {
    match event {
        Event::StageStarted(started) => Some(RunStart {
            run_id: &started.run_id,
            place: &started.place,
            stage: &started.stage,
            run: started.run,
            started_at: &started.started_at,
        }),
        Event::V8StageStarted(started) => Some(RunStart {
            run_id: &started.run_id,
            place: &started.place,
            stage: &started.stage,
            run: started.run,
            started_at: &started.started_at,
        }),
        Event::V10StageStarted(started) => Some(RunStart {
            run_id: &started.run_id,
            place: &started.place_id,
            stage: &started.stage,
            run: *started.run_number,
            started_at: &started.at,
        }),
        _ => None,
    }
}

/// The end of a run, as `StageEnded` of either version gives it.
struct RunEnd<'a> {
    run_id: &'a str,
    end: i64,
    outcome: String,
    ended_at: &'a str,
}

/// The end of a run that `event` gives, when `event` is `StageEnded` of
/// either version.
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
        Event::V10StageEnded(ended) => Some(RunEnd {
            run_id: &ended.run_id,
            end: *ended.end_number,
            // A place's facts hold one word for an outcome, as the versions
            // before version 10 spell it.
            outcome: word(&ended.outcome).replace('_', "-"),
            ended_at: &ended.at,
        }),
        _ => None,
    }
}

/// The word that a generated text value writes as.
pub(crate) fn word<T: Serialize>(value: &T) -> String {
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

impl Event {
    /// The launch that the event holds, as a place's facts hold it: a
    /// `PlaceLaunched` of version 1, 3 or 10; none for any other event. It joins
    /// nothing to the event's own facts
    /// (each-event-of-a-place-holds-its-own-facts).
    pub fn launch(&self) -> Option<LaunchFacts> {
        match self {
            Event::PlaceLaunched(launched) => Some(launch_of(launched)),
            Event::V3PlaceLaunched(launched) => Some(launch_of_v3(launched)),
            Event::V10PlaceLaunched(launched) => Some(launch_of_v10(launched)),
            _ => None,
        }
    }

    /// The end that the event holds, as a place's facts hold it: a
    /// `PlaceEnded` of version 1 or 10; none for any other event.
    pub fn end(&self) -> Option<EndedFacts> {
        match self {
            Event::PlaceEnded(ended) => Some(ended_of(ended)),
            Event::V10PlaceEnded(ended) => Some(ended_of_v10(ended)),
            _ => None,
        }
    }
}

fn lease_of(lease: &v1::Lease) -> Option<LeaseFacts> {
    lease.0.as_ref().map(|lease| LeaseFacts {
        launch: lease.launch.0.clone(),
        number: lease.number,
    })
}

fn lease_of_v3(lease: &v3::Lease) -> Option<LeaseFacts> {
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
        stream: None,
        priority: None,
        launch_id: launched.lease.as_ref().map(|lease| lease.launch.0.clone()),
        elaboration: None,
    }
}

fn launch_of_v3(launched: &v3::PlaceLaunched) -> LaunchFacts {
    LaunchFacts {
        name: launched.name.clone(),
        kind: launched.kind.clone(),
        repository: launched.repository.clone(),
        branch: launched.branch.clone(),
        base: launched.base.clone(),
        launched_at: launched.launched_at.0.clone(),
        stream: Some(launched.stream.clone()),
        priority: Some(launched.priority),
        launch_id: launched.lease.as_ref().map(|lease| lease.launch.0.clone()),
        elaboration: None,
    }
}

fn ended_of(ended: &v1::PlaceEnded) -> EndedFacts {
    EndedFacts {
        outcome: word(&ended.outcome),
        commit: ended.commit.clone(),
        ended_at: ended.ended_at.0.clone(),
        launch_id: ended.lease.as_ref().map(|lease| lease.launch.0.clone()),
        reason: None,
        head: None,
    }
}

/// The lease that gave the place, or none. A launch has an id without a lease
/// too, so its number alone says whether one did.
fn lease_of_v10(launched: &v10::PlaceLaunched) -> Option<LeaseFacts> {
    let number = launched.lease_number.0?;
    let launch = launched.launch_id.0.clone()?;
    Some(LeaseFacts { launch, number })
}

fn launch_of_v10(launched: &v10::PlaceLaunched) -> LaunchFacts {
    LaunchFacts {
        name: launched.place_name.to_string(),
        kind: launched.kind_source.identity.to_string(),
        repository: launched.repository.0.clone(),
        branch: launched.branch.to_string(),
        base: launched.base_branch.to_string(),
        launched_at: launched.at.0.clone(),
        stream: Some(launched.stream.to_string()),
        priority: Some(*launched.priority),
        launch_id: launched.launch_id.0.clone(),
        elaboration: launched.elaboration.clone(),
    }
}

fn ended_of_v10(ended: &v10::PlaceEnded) -> EndedFacts {
    EndedFacts {
        outcome: word(&ended.outcome),
        commit: ended.landed_revision.0.clone(),
        ended_at: ended.at.0.clone(),
        launch_id: ended.launch_id.0.clone(),
        reason: ended.reason.as_ref().map(|of| of.text.to_string()),
        head: ended.branch_head.0.clone(),
    }
}
