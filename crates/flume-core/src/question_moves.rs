//! flume host doing a member's moves: each move that flume's store holds
//! with no answer, read in order of its id, done once through the act
//! that flume's own command runs, only while its question takes it, and
//! answered once in the store. The act claims the move in its own
//! compare-and-set write, and that record decides the move's answer
//! (a-members-move-on-a-places-question-is-an-event-in-flumes-store,
//! flume-host-does-a-members-move-once-while-its-question-takes-it,
//! an-act-is-done-only-after-its-event-is-committed).

use crate::drive::{held_questions, Asked, HeldQuestion};
use crate::joined::SharedState;
use crate::launch::and_list;
use crate::machine::asks::requests::{MoveAnswered, MoveClaimed, MoveRefused};
use crate::machine::words::of_host;
use crate::{Answer, Answering, Engine, Retry};
use flume_seams::*;

/// A member's move that an act runs: its id, the key of the question it
/// is made on, the move, and the id that the host answers it under.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemberMove {
    pub id: String,
    pub question: String,
    pub r#move: String,
    pub host: Option<String>,
}

/// One run of the moves with no answer: each move answered, by its id,
/// with its answer; the words of each answer the store refused, of each
/// place that could not be read, and of each move that waits for the next
/// run; each move of a place the store does not hold, the store's error, by
/// its id with its words, which flume host says once while it stands; and
/// the id of each move left for the host that holds its place.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MovesDone {
    pub answered: Vec<(String, MoveAnswerFacts)>,
    pub refused: Vec<String>,
    pub strays: Vec<(String, String)>,
    pub left: Vec<String>,
}

/// What flume host makes of one move: it leaves it for the host that
/// registered its place, cannot read what it needs or do the move at this
/// moment, so the next run reads the move again, answers it, done or not,
/// with what flume says of it, or answered it in the turn that did it.
enum Outcome {
    Left,
    Unread(String),
    Answered { done: bool, words: Option<String> },
    InTurn(MoveAnswerFacts),
}

/// Whether the agent that asked the question `key` of `held` is being woken with
/// it open, so that it takes each of its moves again once that agent has begun.
fn wakes(held: &HeldState, key: &str) -> bool {
    (0..held.stages.len()).any(|index| crate::hibernate::wakes_on(held, index, key))
}

/// What flume host makes of the move `made` on the question `key` of `place`,
/// whose agent is being woken. A retry asks for that wake itself, so it is
/// answered at once, not done, since it changes nothing
/// (flume-host-does-a-members-move-once-while-its-question-takes-it). Any other
/// move waits until that agent has begun.
fn while_woken(place: &str, key: &str, made: &str) -> Outcome {
    if made == "retry" {
        return not_done(WOKEN_ALREADY.into());
    }
    Outcome::Unread(format!("the agent of the place {place} that asked the question {key} is being woken, and the question takes its moves again once that agent has begun"))
}

/// What a person reads of a second press on a question whose agent wakes.
const WOKEN_ALREADY: &str = "The agent that asked this is being woken already, and goes on where it was. The question stays open, and nothing more was started.";

fn not_done(words: String) -> Outcome {
    Outcome::Answered {
        done: false,
        words: Some(words),
    }
}

/// Why a move cannot be made whatever its question takes: a `hold`, since
/// work has no hold (each-wait-names-whom-or-what-it-waits-on), or words that
/// do not fit it. `answer` takes words or `answers`, one of the two, since an
/// answer is said once, `ask` takes words, with what was `picked` till then,
/// and `retry` and `drop` take neither.
fn unfit(made: &MoveFacts) -> Option<String> {
    if made.r#move == "hold" {
        return Some(format!(
            "work has no hold, so the move {} is not done: answer the question, retry it or drop the place",
            made.id
        ));
    }
    let asks = made.r#move == "ask";
    if made.picked.is_some() && !asks {
        return Some(format!(
            "a move {} says nothing of what was picked till an asking back, and the move {} does",
            made.r#move, made.id
        ));
    }
    if asks && made.answers.is_some() {
        return Some(format!(
            "a move ask answers nothing, and the move {} gives answers: what was picked is its `picked`",
            made.id
        ));
    }
    if !made.said.is_empty() && !matches!(made.r#move.as_str(), "answer" | "ask") {
        return Some(format!(
            "no agent would hear the new words that the move {} carries: a move {} has no agent go on in its session, so send them without it",
            made.id, made.r#move
        ));
    }
    let takes_words = made.r#move == "answer" || asks;
    let blank = |words: &String| words.trim().is_empty();
    if takes_words && made.answers.is_none() && made.words.as_ref().is_some_and(blank) {
        return Some(format!(
            "a move {} takes words, and the move {} gives only white space",
            made.r#move, made.id
        ));
    }
    match (takes_words, made.words.is_some(), made.answers.is_some()) {
        (true, false, false) => Some(format!(
            "a move {} takes words, and the move {} gives none",
            made.r#move, made.id
        )),
        (true, true, true) => Some(format!(
            "a move {} is said once, and the move {} gives words and answers",
            made.r#move, made.id
        )),
        (false, true, _) | (false, _, true) => Some(format!(
            "a move {} takes no words, and the move {} gives some",
            made.r#move, made.id
        )),
        _ => None,
    }
}

/// Why the question `asked` does not take the answers that `made` gives for
/// its parts, before anything is done of the move; none where they fit its
/// set, or the move gives none
/// (a-question-has-one-form-in-each-store-and-on-each-page).
fn unanswering(asked: &HeldQuestion, made: &MoveFacts) -> Option<String> {
    if !made.said.is_empty() && matches!(asked.asked, Asked::Decision { .. }) {
        return Some(format!(
            "no agent would hear the new words that the move {} carries: the question {} is a decision, which no agent asked, so send them without it",
            made.id, asked.facts.key
        ));
    }
    let answers = made.answers.as_ref()?;
    match &asked.facts.set {
        Some(set) => set.takes(answers).err(),
        None => Some(format!(
            "the question {} was asked in one text and has no parts, so it is answered in words",
            asked.facts.key
        )),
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
        _ => Err(match crate::acts::replaced_by(held, key) {
            Some(other) => format!(
                "the question {key} takes no {made}: its agent asked another question in its place, {other}, and nobody was given this one's {made}"
            ),
            None => format!("the question {key} takes no move now, so it takes no {made}"),
        }),
    }
}

/// Claims the member's move `made`, where an act runs one, in a write of
/// `held`: only while its question takes it, as that write reads the place,
/// and once, recorded `taken` where the write is the act's first change of
/// the place, and reserved where the act changes it later; or why not, so
/// the write is not made
/// (flume-host-does-a-members-move-once-while-its-question-takes-it).
pub(crate) fn claim(
    held: &mut HeldState,
    made: Option<&MemberMove>,
    taken: bool,
) -> Result<(), String> {
    let Some(made) = made else {
        return Ok(());
    };
    let claimed = held.done_moves.iter().find(|done| done.id == made.id);
    if claimed.is_some_and(|done| done.taken) {
        return Ok(());
    }
    let stands = claimed.is_some();
    taking(held, &made.question, &made.r#move)?;
    if stands {
        // A claim that its act never took, as a restart leaves it, serves
        // the act that is done now.
        return Ok(());
    }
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

/// Answers the member's move `id` in the turn that is being decided, which
/// ends its claim.
pub(crate) fn answer_move(held: &mut HeldState, id: &str, answer: MoveAnswerFacts) {
    held.done_moves.retain(|done| done.id != id);
    held.asks.push(CallerAsk::MoveAnswered {
        id: id.to_string(),
        answer,
    });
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
        let Some(made) = made else {
            return Ok(());
        };
        let claimed = self.ask_or_why(place, MoveClaimed { made: made.clone() })?;
        match claimed {
            None => Err(self.no_place(place)),
            Some(Some(why)) => Err(why),
            Some(None) => Ok(()),
        }
    }

    /// The state of the place whose id in the store of the drive `drive` is
    /// `id`, where this computer registers it, at the path that it has now:
    /// a tidy that keeps a place gives it another. None for a place of
    /// another host, and why where it cannot be read, which says nothing of
    /// whether it stands
    /// (a-document-flume-cannot-read-is-never-taken-as-absent-or-written-over).
    pub(crate) fn held_here(&self, drive: &str, id: &str) -> Result<Option<SharedState>, String> {
        let unread = |why: String| format!("the place {id} cannot be read on this host: {why}");
        let mut before = None;
        loop {
            let Some(place) = self.registered_at(drive, id).map_err(unread)? else {
                return Ok(None);
            };
            if let Some(read) = self.store.read_or_why(&place).map_err(unread)? {
                return Ok(Some(read.state));
            }
            // Another task's tidy can move the place between the two reads,
            // so it is read again where its path is another now.
            if before.as_ref() == Some(&place) {
                return Ok(None);
            }
            before = Some(place);
        }
    }

    /// The path at which this computer registers the place `id` of the
    /// drive `drive`, or why its own store cannot be read.
    fn registered_at(&self, drive: &str, id: &str) -> Result<Option<PlaceId>, String> {
        let here = self.store.registration_of(id)?;
        Ok(here.filter(|(of, _)| of == drive).map(|(_, place)| place))
    }

    /// Whether this computer's own store registered the place `id` of the
    /// drive `drive`, also where it let the place go since. Such a place is
    /// this host's to answer for, and no other host's.
    pub(crate) fn registered_here(&self, drive: &str, id: &str) -> Result<bool, String> {
        let records = self.drives.host_records().records_of(id)?;
        Ok(records.iter().any(|record| {
            matches!(record, host_store::Event::PlaceRegistered(of) if of.drive_id.as_str() == drive)
        }))
    }

    /// Settles the place `id` of the drive `drive`, whose move or live
    /// control flume's store holds the answer of now, where its work is over
    /// and it records no other: its tidy, or the document a tidy kept, goes
    /// on. Its record went with the answer.
    pub(crate) fn settle_answered(&self, drive: &str, id: &str) {
        match self.held_here(drive, id) {
            Ok(Some(held)) => {
                if held.phase != Phase::Live && held.done_moves.is_empty() {
                    self.settle_place(&held.place.id);
                }
            }
            Ok(None) => {}
            Err(why) => self.log(&why),
        }
    }

    /// Does each move that flume's store of the drive `of` holds with no
    /// answer, one at a time, in order of its id. A move that its place
    /// records is answered done, with the words of its record, and its act
    /// runs no more; a move of a place that this computer never registered is
    /// left for the host that did, also once its work is over;
    /// any other is answered once with `MoveAnswered` under the host's id
    /// `host`: done where its act recorded it, with the act's words where it
    /// refused after that, and not done, with the reason, in the run that
    /// finds it so. While the place stands, its queue decides the answer: in
    /// the turn that does the move where the act ends with that turn, as an
    /// answer to a decision does, else in a turn of its own, since only the
    /// act's end gives the answer's words. The record goes with the answer. A
    /// place that cannot be read answers no move of it, and the next run
    /// reads the move again. It answers each move answered, the words of
    /// each answer the store refused and of each place it could not read,
    /// and each move left; or why the store's moves cannot be read
    /// (flume-host-does-a-members-move-once-while-its-question-takes-it).
    pub fn answer_moves(&self, of: &str, host: Option<&str>) -> Result<MovesDone, String> {
        let drive = &*self.drives.store(of);
        let read = |why: String| format!("flume's store {} cannot be read: {why}", drive.id());
        let moves = drive.unanswered().map_err(read)?;
        let mut done = MovesDone::default();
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
            let (done_it, words) = match self.move_outcome(of, &made, &stored, host) {
                Outcome::InTurn(answer) => {
                    self.settle_answered(of, &made.place);
                    done.answered.push((made.id, answer));
                    continue;
                }
                Outcome::Left => {
                    done.left.push(made.id);
                    continue;
                }
                Outcome::Unread(words) => {
                    done.refused.push(format!(
                        "the move {} waits for the next run: {words}",
                        made.id
                    ));
                    continue;
                }
                Outcome::Answered { done, words } => (done, words),
            };
            let answer = MoveAnswerFacts {
                done: done_it,
                words: words.map(|words| of_host(&words, self.host.login("HOME"))),
                host: host.map(str::to_string),
                at: rfc3339_of(self.host.now()),
            };
            match self.write_answer(of, &stored, &made.id, &answer) {
                Ok(()) => {
                    self.settle_answered(of, &made.place);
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

    /// Writes `answer` of the move `id` on the place `stored` of the drive
    /// `of`: by the place's queue while the place stands here, and beside it
    /// after its last event, where no place stands. Or why it is not written.
    fn write_answer(
        &self,
        of: &str,
        stored: &PlaceFacts,
        id: &str,
        answer: &MoveAnswerFacts,
    ) -> Result<(), String> {
        let Some(held) = self.held_here(of, &stored.id)? else {
            let event = stored.move_answered_event(id, answer);
            return self.drives.store(of).commit(&[event]).map(drop);
        };
        let ask = MoveAnswered {
            id: id.to_string(),
            answer: answer.clone(),
        };
        self.ask_or_why(&held.place.id, ask)?
            .ok_or_else(|| format!("the place {} moved on meanwhile", stored.id))
    }

    /// What flume host makes of the move `made` on the place `stored` of the
    /// drive `of`: a move that the place's own state records taken is done,
    /// with the record's words, and one whose claim its act never took,
    /// which changed nothing, is read again.
    /// Otherwise its place, its question, its words and the moves its
    /// question takes now are read in turn, and the act its own command
    /// runs is done only where each allows it. The record that act writes
    /// decides the answer: done, with the act's words where it refused
    /// after it took the move; or not done, with the act's words, where it
    /// claimed the move and took it in no change of the place, or claimed
    /// none. While the place cannot be read, before the act or after it, the
    /// move is not answered. Nor is it where a retry that names its question
    /// runs, or flume host was asked to end before the act took the move: the
    /// next run does it, so nobody sends it again.
    fn move_outcome(
        &self,
        of: &str,
        made: &MoveFacts,
        stored: &PlaceFacts,
        host: Option<&str>,
    ) -> Outcome {
        let place = made.place.as_str();
        let recorded = |held: &HeldState| {
            held.done_moves
                .iter()
                .find(|done| done.id == made.id)
                .cloned()
        };
        let held = match self.held_here(of, place) {
            Ok(held) => held,
            Err(why) => return Outcome::Unread(why),
        };
        if let Some(record) = held.as_deref().and_then(recorded) {
            if record.taken {
                if let Err(why) = held.iter().try_for_each(|held| self.tell_said(held, made)) {
                    return Outcome::Unread(why);
                }
                return Outcome::Answered {
                    done: true,
                    words: record.words,
                };
            }
        }
        let over = || not_done(format!("the work of the place {place} is over"));
        let Some(held) = held else {
            return match self.registered_here(of, place) {
                Ok(true) if stored.ended.is_some() => over(),
                Ok(_) => Outcome::Left,
                Err(why) => Outcome::Unread(why),
            };
        };
        if stored.ended.is_some() {
            return over();
        }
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
            Err(_) if wakes(&held, &question.key) => {
                return while_woken(place, &question.key, &made.r#move)
            }
            Err(words) => return not_done(words),
        };
        if let Some(words) = unanswering(&asked, made) {
            return not_done(words);
        }
        // What was taken before is handed on whole. Nothing is refused after
        // the act took the move.
        if let Some(words) = self.move_with_secret(made) {
            return not_done(words);
        }
        // A retry refuses each other act that would run beside it, and a person's
        // words are never lost for that: the move is left for the next run, and
        // no retry that names its question begins until this one is over.
        let decides = matches!(asked.asked, Asked::Decision { .. });
        let retries = !decides && made.r#move != "drop";
        let beside = retries.then(|| self.watches.retries(&held.place.id, false));
        if matches!(beside, Some(None)) {
            return Outcome::Unread(format!(
                "a retry of the place {place} that names its question is being taken now"
            ));
        }
        let claim = MemberMove {
            id: made.id.clone(),
            question: question.key.clone(),
            r#move: made.r#move.clone(),
            host: host.map(str::to_string),
        };
        let answer = self.act_of_move(&held, &asked, made, &claim);
        let refusal = answer.refusal().map(str::to_string);
        // The turn that takes an answer to a decision answers its move.
        if decides {
            match self.drives.store(of).place(place) {
                Ok(now) => {
                    let answer = now.and_then(|now| now.move_of(&made.id)?.answer.clone());
                    if let Some(answer) = answer {
                        return Outcome::InTurn(answer);
                    }
                }
                Err(why) => return Outcome::Unread(why),
            }
        }
        let after = match self.held_here(of, place) {
            Ok(after) => after,
            Err(why) => return Outcome::Unread(why),
        };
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
                // kept with the record for as long as flume host runs, so a
                // run after an answer that the store refused answers alike.
                if let Some(words) = refusal.clone() {
                    let id = made.id.clone();
                    self.ask(&after.place.id, MoveRefused { id, words });
                }
                if let Err(why) = self.tell_said(after, made) {
                    return Outcome::Unread(why);
                }
                Outcome::Answered {
                    done: true,
                    words: refusal,
                }
            }
            // flume host's end refuses what it would start. The next run does
            // the move, and a claim of it that no act took serves it then.
            _ if self.watches.are_over() => Outcome::Unread(untaken()),
            // A message woke the agent between the read and the act.
            (Some(after), _) if wakes(after, &question.key) => {
                while_woken(place, &question.key, &made.r#move)
            }
            // An act that claimed the move and refused before it changed
            // the place did nothing. The answer ends the claim.
            _ => not_done(untaken()),
        }
    }

    /// Records the new words that the move `made` carries, each with its
    /// signal, as one message to the agent of `held`, once: it gets them
    /// after the answer or the asking back that the move is. Or why they were
    /// not recorded, so that the next run records them before the move is
    /// answered
    /// (a-members-move-on-a-places-question-is-an-event-in-flumes-store).
    fn tell_said(&self, held: &HeldState, made: &MoveFacts) -> Result<(), String> {
        if made.said.is_empty() {
            return Ok(());
        }
        let said = crate::notes::said_words(&made.said);
        let words = format!("New words of {} came along.\n\n{said}", made.by);
        self.tell_once(held, &format!("said-{}", made.id), Some(&made.by), &words)
    }

    /// The act that flume's own command runs for the move `made` on the
    /// question `asked` of `held`, claimed as `claim`, given by the move's
    /// member: an answer to a stop-short as `flume retry --words
    /// --answers`, an answer to a decision as `flume answer`, a retry of
    /// the waiting move's stage or submission as `flume retry`, and a drop as `flume
    /// drop`, unforced. Answers by each part of a set go to the agent as one
    /// text that flume writes of them, and to the store as they are, the
    /// member's own words among them as an event holds words.
    fn act_of_move(
        &self,
        held: &HeldState,
        asked: &HeldQuestion,
        made: &MoveFacts,
        claim: &MemberMove,
    ) -> Answer {
        let place = &held.place.id;
        let answers = made.answers.as_ref().zip(asked.facts.set.as_ref());
        let words = match answers {
            Some((answers, set)) => set.answer_text(answers),
            None => made.words.clone().unwrap_or_default(),
        };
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
                        answers: answers.map(|(answers, _)| {
                            let known = self.known_words(held);
                            answers.with_words(|words| {
                                limits::Words::given(words, &known).as_str().into()
                            })
                        }),
                        asks_back: false,
                        question: None,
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
            "ask" => match &asked.asked {
                Asked::StopShort { stage, .. } => {
                    let answering = Answering {
                        by: Some(made.by.clone()),
                        made: Some(claim.clone()),
                        ..Answering::default()
                    };
                    self.ask_back(place, Some(stage), &words, made.picked.as_ref(), &answering)
                }
                _ => Answer::refused(format!(
                    "no agent asked the question {}, so it takes no asking back",
                    asked.facts.key
                )),
            },
            "drop" => self.drop_made(place, false, Some(claim)),
            other => Answer::refused(format!("flume takes no move {other}")),
        }
    }
}

#[cfg(test)]
#[path = "tests/question_moves.rs"]
mod tests;
