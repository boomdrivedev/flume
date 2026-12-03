//! flume host doing a member's moves: each move that flume's store holds
//! with no answer, read in order of its id, done once through the act
//! that flume's own command runs, only while its question takes it, and
//! answered once in the store
//! (a-members-move-on-a-places-question-is-an-event-in-flumes-store,
//! flume-host-does-a-members-move-once-while-its-question-takes-it,
//! an-act-is-done-only-after-its-event-is-committed).

use crate::drive::{facts_of_held, phase_rank};
use crate::launch::and_list;
use crate::{Answer, Answering, Engine, Retry, Step};
use flume_seams::*;

/// One run of the moves with no answer: each move answered, by its id,
/// with its answer; the words of each answer the store refused; and the id
/// of each move left for the host that holds its place.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MovesDone {
    pub answered: Vec<(String, MoveAnswerFacts)>,
    pub refused: Vec<String>,
    pub left: Vec<String>,
}

/// What flume host makes of one move: it leaves it for the host that holds
/// its place, or answers it, done or not with the reason.
enum Outcome {
    Left,
    Answered { done: bool, words: Option<String> },
}

fn not_done(words: String) -> Outcome {
    Outcome::Answered {
        done: false,
        words: Some(words),
    }
}

/// What a question of a place is, by its key, as its held state gives it.
enum Asked {
    /// A stop-short that needs an answer, of the stage, by its end's key.
    StopShort { stage: String, key: EndKey },
    /// A decision of a statechart place, at the region.
    Decision { region: String },
    /// Any other wait on the place's caller.
    Wait,
}

/// What the question `key` of `held` is.
fn asked_of(held: &HeldState, key: &str) -> Asked {
    for end in &held.ends {
        let end_key = end.of.end_key();
        if end_key.to_string() == key {
            if let EndOf::Stage { stage, .. } = &end.of {
                return Asked::StopShort {
                    stage: stage.clone(),
                    key: end_key,
                };
            }
        }
    }
    if let (Some(chart), Some((region, _))) = (&held.chart, key.rsplit_once('#')) {
        if chart
            .decisions
            .iter()
            .any(|decision| decision.region == region)
            || chart.answers.iter().any(|given| given.id == key)
        {
            return Asked::Decision {
                region: region.to_string(),
            };
        }
    }
    Asked::Wait
}

/// Why a move's words do not fit it: `answer` and `hold` take words, and
/// `retry` and `drop` take none; none where they fit.
fn unfit(made: &MoveFacts) -> Option<String> {
    let takes_words = matches!(made.r#move.as_str(), "answer" | "hold");
    match (takes_words, made.words.is_some()) {
        (true, false) => Some(format!(
            "a move {} takes words, and the move {} gives none",
            made.r#move, made.id
        )),
        (false, true) => Some(format!(
            "a move {} takes no words, and the move {} gives some",
            made.r#move, made.id
        )),
        _ => None,
    }
}

impl Engine {
    /// The document this host holds of the place whose id in flume's store
    /// is `id`: of two that name it, the one furthest on; none where this
    /// host holds none.
    fn held_of_store_id(&self, id: &str) -> Option<HeldState> {
        self.store
            .read_every()
            .into_iter()
            .map(|read| read.state)
            .filter(|held| held.trace.as_ref().is_some_and(|trace| trace.trace == id))
            .max_by_key(|held| phase_rank(&held.phase))
    }

    /// The document of this host that records the move `id` done, by its
    /// id; none where none records it.
    fn recording(&self, id: &str) -> Option<PlaceId> {
        self.store
            .read_every()
            .into_iter()
            .find(|read| read.state.done_moves.iter().any(|done| done == id))
            .map(|read| read.state.place.id)
    }

    /// Lets go of each record of a move done on the place `place` that
    /// `keep` does not keep; a place whose work is over, its records gone,
    /// is settled, so its tidy, which kept its document for them, goes on.
    fn let_go_of_moves(&self, place: &PlaceId, keep: &dyn Fn(&str) -> bool) {
        let changed = self.update(place, |held| {
            let before = held.done_moves.len();
            held.done_moves.retain(|done| keep(done));
            if held.done_moves.len() == before {
                return Step::Keep(None);
            }
            Step::Write(Some((held.done_moves.is_empty(), held.phase.clone())))
        });
        if let Some(Some((true, phase))) = changed {
            if phase != Phase::Live {
                self.settle_place(place);
            }
        }
    }

    /// Does each move that flume's store holds with no answer, one at a
    /// time, in order of its id: a move that a document of this host
    /// records done is answered done, and its act runs no more; a move of a
    /// place that the store holds live and of which this host holds no
    /// document is left for the host that holds it; any other is answered
    /// once with `MoveAnswered`, done or not with the reason, under the
    /// host's id `host`, after its act and after the store is brought into
    /// line with what the act did. The record of a move is let go of once
    /// the store holds its answer, and before an answer not done of an act
    /// that refused after it wrote the record. It answers each move
    /// answered, each answer the store refused, and each move left; or why
    /// the store's moves cannot be read
    /// (flume-host-does-a-members-move-once-while-its-question-takes-it).
    pub fn answer_moves(&self, host: Option<&str>) -> Result<MovesDone, String> {
        let drive = &*self.drive;
        let moves = drive
            .unanswered()
            .map_err(|why| format!("flume's store {} cannot be read: {why}", drive.id()))?;
        // Each record of a move whose answer the store holds goes.
        let unanswered: Vec<&str> = moves.iter().map(|made| made.id.as_str()).collect();
        for read in self.store.read_every() {
            let gone = |done: &String| !unanswered.contains(&done.as_str());
            if read.state.done_moves.iter().any(gone) {
                self.let_go_of_moves(&read.state.place.id, &|done| unanswered.contains(&done));
            }
        }
        let mut done = MovesDone::default();
        for made in moves {
            // A move recorded done is answered done: its act ran, and its
            // answer was not committed (a restart, or the store's refusal).
            let outcome = match self.recording(&made.id) {
                Some(_) => Outcome::Answered {
                    done: true,
                    words: None,
                },
                None => self.move_outcome(&made)?,
            };
            let (done_it, words) = match outcome {
                Outcome::Left => {
                    done.left.push(made.id);
                    continue;
                }
                Outcome::Answered { done, words } => (done, words),
            };
            // The store brought into line with what the act did before
            // the answer, so a reader that sees the answer sees the
            // question's new moves; a refusal of the question's events
            // holds back no answer.
            let _ = self.keep_drive();
            let answer = MoveAnswerFacts {
                done: done_it,
                words,
                host: host.map(str::to_string),
                at: rfc3339_of(self.host.now()),
            };
            let place = drive
                .place(&made.place)
                .map_err(|why| format!("flume's store {} cannot be read: {why}", drive.id()))?
                .unwrap_or_else(|| {
                    PlaceFacts::launched(
                        &made.place,
                        None,
                        LaunchFacts {
                            name: String::new(),
                            kind: String::new(),
                            repository: None,
                            branch: String::new(),
                            base: String::new(),
                            launched_at: String::new(),
                        },
                    )
                });
            // An act that refused after it wrote its record keeps none, so
            // the answer and the record say one thing.
            let recording = self.recording(&made.id);
            if let (false, Some(place)) = (done_it, &recording) {
                self.let_go_of_moves(place, &|done| done != made.id);
            }
            match drive.commit(&[place.move_answered_event(&made.id, &answer)]) {
                Ok(_) => {
                    if let (true, Some(place)) = (done_it, &recording) {
                        self.let_go_of_moves(place, &|done| done != made.id);
                    }
                    done.answered.push((made.id, answer));
                }
                Err(why) => done.refused.push(format!(
                    "flume's store {} refused the answer of the move {}: {why}",
                    drive.id(),
                    made.id
                )),
            }
        }
        Ok(done)
    }

    /// What flume host makes of the move `made`: read its place, its
    /// question, its words and the moves its question takes now, in turn,
    /// and do it through the act its own command runs only where each
    /// allows it; or why the store cannot be read.
    fn move_outcome(&self, made: &MoveFacts) -> Result<Outcome, String> {
        let drive = &*self.drive;
        let place = made.place.as_str();
        let stored = drive
            .place(place)
            .map_err(|why| format!("flume's store {} cannot be read: {why}", drive.id()))?;
        let Some(stored) = stored else {
            return Ok(not_done(format!("no place {place} is in flume's store")));
        };
        if stored.ended.is_some() {
            return Ok(not_done(format!("the work of the place {place} is over")));
        }
        let Some(held) = self.held_of_store_id(place) else {
            return Ok(Outcome::Left);
        };
        let Some(question) = stored.question_of_id(&made.question) else {
            return Ok(not_done(format!(
                "the place {place} holds no question {}",
                made.question
            )));
        };
        if let Some(words) = unfit(made) {
            return Ok(not_done(words));
        }
        let now: Vec<String> = facts_of_held(&held)
            .and_then(|facts| {
                facts
                    .questions
                    .into_iter()
                    .find(|asked| asked.key == question.key)
            })
            .map(|asked| asked.moves)
            .unwrap_or_default();
        if !now.contains(&made.r#move) {
            return Ok(not_done(if now.is_empty() {
                format!(
                    "the question {} takes no move now, so it takes no {}",
                    question.key, made.r#move
                )
            } else {
                format!(
                    "the question {} takes {} now, and no {}",
                    question.key,
                    and_list(now),
                    made.r#move
                )
            }));
        }
        let answer = self.act_of_move(&held, &question.key, made);
        Ok(match answer.refusal() {
            None => Outcome::Answered {
                done: true,
                words: None,
            },
            Some(words) => not_done(words.to_string()),
        })
    }

    /// The act that flume's own command runs for the move `made` on the
    /// question `key` of `held`, given by the move's member: an answer to
    /// a stop-short as `flume retry --words --answers`, an answer to a
    /// decision as `flume answer`, a retry of the waiting move's stage or
    /// submission as `flume retry`, a hold of the waiting move as `flume
    /// hold --waiting`, and a drop as `flume drop`, unforced.
    fn act_of_move(&self, held: &HeldState, key: &str, made: &MoveFacts) -> Answer {
        let place = &held.place.id;
        let words = made.words.clone().unwrap_or_default();
        match made.r#move.as_str() {
            "answer" => match asked_of(held, key) {
                Asked::StopShort { stage, key } => self.retry_answering(
                    place,
                    Retry::Stage(stage),
                    Some(words),
                    false,
                    &Answering {
                        key: Some(key),
                        by: Some(made.by.clone()),
                        made: Some(made.id.clone()),
                    },
                ),
                Asked::Decision { region } => {
                    self.answer_decision_made(place, &region, &words, &made.by, Some(&made.id))
                }
                Asked::Wait => Answer::refused(format!("the question {key} takes no answer")),
            },
            "retry" => {
                let target = match held.waiting.as_ref().and_then(|waiting| {
                    waiting
                        .on
                        .stage
                        .clone()
                        .filter(|_| waiting.on.act == Act::Retry)
                }) {
                    Some(stage) => Retry::Stage(stage),
                    None => Retry::Submission,
                };
                self.retry_answering(
                    place,
                    target,
                    None,
                    false,
                    &Answering {
                        made: Some(made.id.clone()),
                        ..Answering::default()
                    },
                )
            }
            "hold" => self.hold_made(
                place,
                HoldOn::Waiting,
                &words,
                None,
                Some(&made.by),
                Some(&made.id),
            ),
            "drop" => self.drop_made(place, false, Some(&made.id)),
            other => Answer::refused(format!("flume takes no move {other}")),
        }
    }
}
