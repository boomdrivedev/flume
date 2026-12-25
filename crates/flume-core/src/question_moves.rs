//! flume host doing a member's moves: each move that flume's store holds
//! with no answer, read in order of its id, done once through the act
//! that flume's own command runs, only while its question takes it, and
//! answered once in the store. The act claims the move in its own
//! compare-and-set write, and that record decides the move's answer
//! (a-members-move-on-a-places-question-is-an-event-in-flumes-store,
//! flume-host-does-a-members-move-once-while-its-question-takes-it,
//! an-act-is-done-only-after-its-event-is-committed).

use crate::drive::{facts_between, facts_of_held, held_questions, phase_rank, Asked, HeldQuestion};
use crate::joined::SharedState;
use crate::launch::and_list;
use crate::{Answer, Answering, Engine, Retry, Step};
use flume_seams::*;
use std::collections::BTreeMap;

/// A member's move that an act runs: its id, the key of the question it
/// is made on, and the move.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemberMove {
    pub id: String,
    pub question: String,
    pub r#move: String,
}

/// One run of the moves with no answer: each move answered, by its id,
/// with its answer; the words of each answer the store refused, and of
/// each place it could not bring into line or read; each move of a place
/// the store does not hold, the store's error, by its id with its words,
/// which flume host says once while it stands; and the id of each move
/// left for the host that holds its place.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MovesDone {
    pub answered: Vec<(String, MoveAnswerFacts)>,
    pub refused: Vec<String>,
    pub strays: Vec<(String, String)>,
    pub left: Vec<String>,
}

/// What flume host makes of one move: it leaves it for the host that holds
/// its place, or answers it, done or not, with what flume says of it.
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

/// Why a move cannot be made whatever its question takes: a `hold`, since
/// work has no hold (each-wait-names-whom-or-what-it-waits-on), or words that
/// do not fit it. `answer` takes words, and `retry` and `drop` take none.
fn unfit(made: &MoveFacts) -> Option<String> {
    if made.r#move == "hold" {
        return Some(format!(
            "work has no hold, so the move {} is not done: answer the question, retry it or drop the place",
            made.id
        ));
    }
    let takes_words = made.r#move == "answer";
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

/// The question `key` of `held`, where it takes the move `made` now; or
/// why not, naming the moves it takes now, or that it takes none
/// (flume-host-does-a-members-move-once-while-its-question-takes-it).
pub(crate) fn taking(held: &HeldState, key: &str, made: &str) -> Result<HeldQuestion, String> {
    let asked = held_questions(held)
        .into_iter()
        .find(|asked| asked.facts.key == key);
    match asked {
        Some(asked) if asked.facts.moves.iter().any(|takes| takes == made) => Ok(asked),
        Some(asked) if !asked.facts.moves.is_empty() => Err(format!(
            "the question {key} takes {} now, and no {made}",
            and_list(asked.facts.moves)
        )),
        _ => Err(format!(
            "the question {key} takes no move now, so it takes no {made}"
        )),
    }
}

/// Claims the member's move `made`, where an act runs one, in a write of
/// `held`: only while its question takes it, as that write reads the place,
/// and once, recorded `taken` where the write is the act's first change of
/// the place, and reserved where the act changes it later; or why not, so
/// the write is not made
/// (flume-host-does-a-members-move-once-while-its-question-takes-it).
fn claim(held: &mut HeldState, made: Option<&MemberMove>, taken: bool) -> Result<(), String> {
    let Some(made) = made else {
        return Ok(());
    };
    if held.done_moves.iter().any(|done| done.id == made.id) {
        return Ok(());
    }
    taking(held, &made.question, &made.r#move)?;
    held.done_moves.push(MoveDone {
        id: made.id.clone(),
        taken,
        words: None,
    });
    Ok(())
}

/// Claims and takes the member's move `made` in the act's one write that
/// changes the place, as the answer to a decision makes it.
pub(crate) fn record_move(held: &mut HeldState, made: Option<&MemberMove>) -> Result<(), String> {
    claim(held, made, true)
}

/// Marks the member's move `made`, which the act claimed before, taken, in
/// the act's first write that changes the place: a retry's write that ends
/// its holds and records its answer, an answer recorded on the agent kept
/// open for it or on the agent hibernated, a statechart stage's retry, and
/// the write after a drop commits its end. Nothing for a command's act.
pub(crate) fn take_move(held: &mut HeldState, made: Option<&MemberMove>) {
    let Some(made) = made else {
        return;
    };
    for done in held.done_moves.iter_mut().filter(|done| done.id == made.id) {
        done.taken = true;
    }
}

/// A document of this host: where it is, and how far on its place is.
pub(crate) struct Document {
    pub(crate) place: PlaceId,
    rank: u8,
}

impl Engine {
    /// Claims the member's move `made` on the place, in a write of its own
    /// before the act changes anything else: reserved only while its
    /// question takes it, as that write reads the place, and taken by the
    /// act's first write that changes the place; or why not. Nothing for a
    /// command's act.
    pub(crate) fn claim_move(
        &self,
        place: &PlaceId,
        made: Option<&MemberMove>,
    ) -> Result<(), String> {
        if made.is_none() {
            return Ok(());
        }
        let claimed = self.update(place, |held| match claim(held, made, false) {
            Ok(()) => Step::Write(None),
            Err(why) => Step::Keep(Some(why)),
        });
        match claimed {
            None => Err(format!("no place {place} stands on this host")),
            Some(Some(why)) => Err(why),
            Some(None) => Ok(()),
        }
    }

    /// This host's documents of places of the drive `drive`, read once, by
    /// the id of their places in its store: of two that name one id, the
    /// one furthest on.
    pub(crate) fn documents_by_store_id(&self, drive: &str) -> BTreeMap<String, Document> {
        let mut documents: BTreeMap<String, Document> = BTreeMap::new();
        for read in self.store.read_every() {
            let Some(trace) = &read.state.trace else {
                continue;
            };
            if crate::drive::drive_of(&read.state.place) != drive {
                continue;
            }
            let rank = phase_rank(&read.state.phase);
            if documents
                .get(&trace.trace)
                .is_none_or(|held| held.rank < rank)
            {
                documents.insert(
                    trace.trace.clone(),
                    Document {
                        place: read.state.place.id.clone(),
                        rank,
                    },
                );
            }
        }
        documents
    }

    /// The document of the place whose id in flume's store is `id`, which
    /// stood at `known` when the run read it; read again by its id where
    /// an act moved it, as a tidy that keeps it does.
    pub(crate) fn document_of(&self, id: &str, known: &PlaceId) -> Option<SharedState> {
        if let Some(read) = self.store.read(known) {
            return Some(read.state);
        }
        self.store
            .read_every()
            .into_iter()
            .map(|read| read.state)
            .filter(|held| held.trace.as_ref().is_some_and(|trace| trace.trace == id))
            .max_by_key(|held| phase_rank(&held.phase))
    }

    /// Changes the record of the move `id` on `held`'s place: its words
    /// set to `words`, or, with none, the record let go of. A place whose
    /// work is over, its records gone, is settled, so its tidy, or the
    /// document a tidy kept, goes on.
    fn change_record(&self, held: &HeldState, id: &str, words: Option<Option<String>>) {
        let place = &held.place.id;
        let changed = self.update(place, |held| {
            let before = held.done_moves.clone();
            match &words {
                Some(words) => {
                    for done in held.done_moves.iter_mut().filter(|done| done.id == id) {
                        done.words.clone_from(words);
                    }
                }
                None => held.done_moves.retain(|done| done.id != id),
            }
            if held.done_moves == before {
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

    /// Brings the place of `held` alone into line in flume's store: the
    /// events of its questions that the store lacks, committed; or why
    /// not (flume-host-brings-flumes-store-into-line-with-the-held-state).
    pub(crate) fn keep_place(&self, held: &HeldState) -> Result<(), String> {
        let drive = &*self.drive_of(&held.place);
        let Some(facts) = facts_of_held(held) else {
            return Ok(());
        };
        let Some(stored) = drive
            .place(&facts.id)
            .map_err(|why| format!("flume's store {} cannot be read: {why}", drive.id()))?
        else {
            return Ok(());
        };
        let events = facts_between(&stored, &facts, &rfc3339_of(self.host.now()));
        if events.is_empty() {
            return Ok(());
        }
        crate::machine::writer::write(drive, &events)
            .map(|_| ())
            .map_err(|why| {
                format!(
                    "flume's store {} refused the events of the place {}: {why}",
                    drive.id(),
                    facts.id
                )
            })
    }

    /// Does each move that flume's store of the drive `of` holds with no
    /// answer, one at a time, in order of its id, this host's documents of
    /// that drive's places read once for the run. A move that a document records is answered done, with the
    /// words of its record, and its act runs no more; a move of a place
    /// that the store holds live and of which this host holds no document
    /// is left for the host that holds it; any other is answered once with
    /// `MoveAnswered` under the host's id `host`: done where its act
    /// recorded it, with the act's words where it refused after that, and
    /// not done, with the reason, where it did not. Before the answer, the
    /// move's place alone is brought into line with what the act did. A
    /// record goes once the store holds its move's answer. It answers each
    /// move answered, the words of each answer the store refused and of
    /// each place it could not read or bring into line, and each move left;
    /// or why the store's moves cannot be read
    /// (flume-host-does-a-members-move-once-while-its-question-takes-it).
    pub fn answer_moves(&self, of: &str, host: Option<&str>) -> Result<MovesDone, String> {
        let drive = &*self.drives.store(of);
        let read = |why: String| format!("flume's store {} cannot be read: {why}", drive.id());
        let moves = drive.unanswered().map_err(read)?;
        let documents = self.documents_by_store_id(of);
        let mut done = MovesDone::default();
        // Each record whose move's answer the store holds goes.
        for (id, document) in &documents {
            let Some(held) = self.store.read(&document.place).map(|read| read.state) else {
                continue;
            };
            if held.done_moves.is_empty() {
                continue;
            }
            let stored = match drive.place(id) {
                Ok(stored) => stored,
                Err(why) => {
                    done.refused.push(read(why));
                    continue;
                }
            };
            for record in &held.done_moves {
                let answered = stored
                    .as_ref()
                    .and_then(|stored| stored.move_of(&record.id))
                    .is_some_and(|made| made.answer.is_some());
                if answered {
                    self.change_record(&held, &record.id, None);
                }
            }
        }
        for made in moves {
            let stored = match drive.place(&made.place) {
                Ok(Some(stored)) => stored,
                Ok(None) => {
                    let words = format!(
                        "flume's store {} gives the move {} of the place {}, and holds no such place",
                        drive.id(),
                        made.id,
                        made.place
                    );
                    done.strays.push((made.id, words));
                    continue;
                }
                Err(why) => {
                    done.refused.push(read(why));
                    continue;
                }
            };
            let document = documents.get(&made.place);
            let (done_it, words) = match self.move_outcome(&made, &stored, document) {
                Outcome::Left => {
                    done.left.push(made.id);
                    continue;
                }
                Outcome::Answered { done, words } => (done, words),
            };
            // The move's place brought into line with what the act did
            // before the answer, so a reader that sees the answer sees the
            // question's new moves; a refusal of the question's events
            // holds back no answer.
            let held = document.and_then(|document| self.document_of(&made.place, &document.place));
            if let Some(held) = &held {
                if let Err(why) = self.keep_place(held) {
                    done.refused.push(why);
                }
            }
            let answer = MoveAnswerFacts {
                done: done_it,
                words,
                host: host.map(str::to_string),
                at: rfc3339_of(self.host.now()),
            };
            match crate::machine::writer::write(
                drive,
                &[stored.move_answered_event(&made.id, &answer)],
            ) {
                Ok(_) => {
                    if let Some(held) = held.filter(|_| done_it) {
                        self.change_record(&held, &made.id, None);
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

    /// What flume host makes of the move `made` on the place `stored`, of
    /// which this host holds `document`: a move its document records taken
    /// is done, with the record's words, and a claim its act never took,
    /// which changed nothing, is let go of and the move read again.
    /// Otherwise its place, its question, its words and the moves its
    /// question takes now are read in turn, and the act its own command
    /// runs is done only where each allows it. The record that act writes
    /// decides the answer: done, with the act's words where it refused
    /// after it took the move; or not done, with the act's words, where it
    /// claimed the move and took it in no change of the place, or claimed
    /// none.
    fn move_outcome(
        &self,
        made: &MoveFacts,
        stored: &PlaceFacts,
        document: Option<&Document>,
    ) -> Outcome {
        let place = made.place.as_str();
        let recorded = |held: &HeldState| {
            held.done_moves
                .iter()
                .find(|done| done.id == made.id)
                .cloned()
        };
        let mut held = document.and_then(|document| self.document_of(place, &document.place));
        if let Some((before, record)) = held
            .as_ref()
            .and_then(|held| recorded(held).map(|record| (held, record)))
        {
            if record.taken {
                return Outcome::Answered {
                    done: true,
                    words: record.words,
                };
            }
            // A claim its act never took, as a restart before the act's
            // first change leaves it: let go of, and the move read again.
            self.change_record(before, &made.id, None);
            held = document.and_then(|document| self.document_of(place, &document.place));
        }
        if stored.ended.is_some() {
            return not_done(format!("the work of the place {place} is over"));
        }
        let Some(held) = held else {
            return Outcome::Left;
        };
        let Some(question) = stored.question_of_id(&made.question) else {
            return not_done(format!(
                "the place {place} holds no question {}",
                made.question
            ));
        };
        if let Some(words) = unfit(made) {
            return not_done(words);
        }
        let asked = match taking(&held, &question.key, &made.r#move) {
            Ok(asked) => asked,
            Err(words) => return not_done(words),
        };
        let claim = MemberMove {
            id: made.id.clone(),
            question: question.key.clone(),
            r#move: made.r#move.clone(),
        };
        let answer = self.act_of_move(&held, &asked, made, &claim);
        let refusal = answer.refusal().map(str::to_string);
        let after = self.document_of(place, &held.place.id);
        let untaken = || {
            refusal.clone().unwrap_or_else(|| {
                format!(
                    "the question {} took no {} of the place {place}",
                    question.key, made.r#move
                )
            })
        };
        match (&after, after.as_deref().and_then(recorded)) {
            (Some(after), Some(record)) if record.taken => {
                // The words the act refused with after it took the move,
                // kept with the record, so a restart answers alike.
                if refusal.is_some() {
                    self.change_record(after, &made.id, Some(refusal.clone()));
                }
                Outcome::Answered {
                    done: true,
                    words: refusal,
                }
            }
            // The act claimed the move and refused before it changed the
            // place: the claim goes, and the move is not done.
            (Some(after), Some(_)) => {
                self.change_record(after, &made.id, None);
                not_done(untaken())
            }
            _ => not_done(untaken()),
        }
    }

    /// The act that flume's own command runs for the move `made` on the
    /// question `asked` of `held`, claimed as `claim`, given by the move's
    /// member: an answer to a stop-short as `flume retry --words
    /// --answers`, an answer to a decision as `flume answer`, a retry of
    /// the waiting move's stage or submission as `flume retry`, and a drop as `flume
    /// drop`, unforced.
    fn act_of_move(
        &self,
        held: &HeldState,
        asked: &HeldQuestion,
        made: &MoveFacts,
        claim: &MemberMove,
    ) -> Answer {
        let place = &held.place.id;
        let words = made.words.clone().unwrap_or_default();
        match made.r#move.as_str() {
            "answer" => match &asked.asked {
                Asked::StopShort { stage, key } => self.retry_answering(
                    place,
                    Retry::Stage(stage.clone()),
                    Some(words),
                    false,
                    &Answering {
                        key: Some(key.clone()),
                        by: Some(made.by.clone()),
                        made: Some(claim.clone()),
                    },
                ),
                Asked::Decision { region } => {
                    self.answer_decision_made(place, region, &words, &made.by, Some(claim))
                }
                Asked::Wait => {
                    Answer::refused(format!("the question {} takes no answer", asked.facts.key))
                }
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
                        made: Some(claim.clone()),
                        ..Answering::default()
                    },
                )
            }
            "drop" => self.drop_made(place, false, Some(claim)),
            other => Answer::refused(format!("flume takes no move {other}")),
        }
    }
}
