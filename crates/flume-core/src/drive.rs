//! flume's store for each drive that its host serves
//! (each-tool-keeps-its-own-store-for-each-drive). This module gives:
//!
//! - A place's id in the store, and the drive that a place goes to.
//! - What the store holds of a place.
//! - The questions that a place's state asks, with the moves that each
//!   takes.
//!
//! The act that makes a launch, an end of a place, a run of a stage or an
//! end of a run commits it, and no other task does
//! (each-event-of-a-place-holds-its-own-facts,
//! a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone).

use flume_seams::*;
use std::collections::BTreeMap;

pub use flume_seams::LOCAL_DRIVE;

/// The name of flume's store. The id of each drive's store begins with it
/// (a-store-of-a-drive-is-named-by-its-store-and-its-drive).
pub const STORE: &str = "flume";

/// The drive whose store holds a place's events. The launch names the
/// drive, and the place's record keeps it
/// (a-places-drive-is-the-one-its-launch-names).
pub fn drive_of(place: &PlaceRecord) -> &str {
    &place.drive
}

/// The stream of each drive of `drives`, by the drive's id: the drive's
/// name, else its id where it has no name or another drive of `drives`
/// has the same name
/// (an-attached-drives-places-run-in-a-stream-of-the-drives-own). An empty
/// name is no name.
pub fn drive_streams(drives: &[AttachedDrive]) -> BTreeMap<String, String> {
    fn name_of(drive: &AttachedDrive) -> Option<&str> {
        drive.name.as_deref().filter(|name| !name.is_empty())
    }
    let mut named: BTreeMap<&str, usize> = BTreeMap::new();
    for name in drives.iter().filter_map(name_of) {
        *named.entry(name).or_default() += 1;
    }
    drives
        .iter()
        .map(|drive| {
            let stream = match name_of(drive) {
                Some(name) if named.get(name) == Some(&1) => name,
                _ => drive.id.as_str(),
            };
            (drive.id.clone(), stream.to_string())
        })
        .collect()
}

/// The id of flume's store of `drive`: `flume_<drive>`.
pub fn store_id_of(drive: &str) -> String {
    format!("{STORE}_{drive}")
}

/// A place's id in flume's store: the 32 hexadecimal digits of the trace
/// that its document names (a-place-is-named-in-flumes-store-by-its-trace).
/// It is none for a document that names no trace. The store does not hold
/// such a place.
pub fn store_id(trace: Option<&TraceHeld>) -> Option<String> {
    trace.map(|trace| trace.trace.clone())
}

/// The kind's identity as its source spells it, when the launch read where
/// the kind came from. When the launch did not, it is the kind's name.
pub fn kind_identity(place: &PlaceRecord) -> String {
    place.kind_from.as_ref().map_or_else(
        || place.kind.name.clone(),
        |from| from.identity.spelled.clone(),
    )
}

/// What a question of a place is, as its held state gives it
/// (each-wait-of-a-place-on-its-caller-is-one-question). It is one of:
///
/// - A stop-short that needs an answer, of its stage, by its end's key.
/// - A decision of a statechart place, at its region.
/// - Any other wait on the place's caller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asked {
    StopShort { stage: String, key: EndKey },
    Decision { region: String },
    Wait,
}

/// A question of a place as its held state gives it: what the question is,
/// and its facts as the store holds them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldQuestion {
    pub asked: Asked,
    pub facts: QuestionFacts,
}

/// The question `key` of the place `place`, first read at `at`. It has its
/// id and time, its stage, words and addressee, and its answer. It has no
/// move and no hold yet.
fn question_of(
    place: &str,
    key: String,
    at: Seconds,
    (stage, words, addressee): (Option<String>, Option<String>, Option<String>),
    answer: Option<AnswerFacts>,
) -> QuestionFacts {
    QuestionFacts {
        id: question_id_of(place, &key, at),
        key,
        stage,
        words,
        addressee,
        asked_at: rfc3339_of(at),
        moves: vec![],
        set: None,
        hold: None,
        answer,
        asked_back: None,
    }
}

/// The question of a stop-short of the place `place` that needs an answer.
/// Its key is the end's key, and it was read when the end was read. It has
/// the answer that flume took for it, or what a person asked back. It is none for every other end.
pub fn stop_short_question(place: &str, end: &EndHeld) -> Option<HeldQuestion> {
    let EndOf::Stage {
        stage,
        state: StageState::EndedShort,
        end: read,
        ..
    } = &end.of
    else {
        return None;
    };
    if read.needs != Some(StopKind::NeedsAnswer) {
        return None;
    }
    let key = end.of.end_key();
    let taken = end.answer.as_ref();
    let answered = taken.filter(|answer| !answer.asks_back());
    let asked_back = taken.filter(|answer| answer.asks_back());
    let mut facts = question_of(
        place,
        key.to_string(),
        end.read_at,
        (
            Some(stage.clone()),
            read.words.clone(),
            read.addressee.clone(),
        ),
        answered.map(|answer| AnswerFacts {
            words: answer.words.clone(),
            by: answer.by.clone(),
            at: rfc3339_of(answer.at),
            answers: answer.answers.clone(),
        }),
    );
    facts.set.clone_from(&read.set);
    facts.asked_back = asked_back.map(|answer| AskedBackFacts {
        words: answer.words.clone(),
        picked: answer.answers.clone().unwrap_or_else(Answers::none),
        by: answer.by.clone(),
        at: rfc3339_of(answer.at),
    });
    Some(HeldQuestion {
        asked: Asked::StopShort {
            stage: stage.clone(),
            key,
        },
        facts,
    })
}

/// The words that a decision asks a person: what the decision shows, or its
/// kind when it shows nothing.
fn decision_words(decision: &DecisionHeld) -> String {
    if decision.shows.is_empty() {
        decision.kind.clone()
    } else {
        decision.shows.join("\n")
    }
}

/// The questions of the decisions of a statechart place `place`, launched
/// at `launched` (a-persons-decision-is-kept-by-the-tool-that-asks):
///
/// - Each answer given, by its id `<region>#<n>`, with the answer.
/// - Each standing decision that waits on an answer, by the id that its
///   answer will take.
///
/// A decision's time is its since while it stands. Once it stands no
/// longer, its time is its answer's. A standing decision whose answer is
/// given but not yet applied is the question of that answer. That question
/// takes the decision's words.
pub fn decision_questions(
    place: &str,
    launched: Seconds,
    decisions: &[DecisionHeld],
    answers: &[AnswerGiven],
    applied: &dyn Fn(&AnswerGiven) -> bool,
) -> Vec<HeldQuestion> {
    let standing = |region: &str| decisions.iter().find(|decision| decision.region == region);
    let mut questions: Vec<HeldQuestion> = answers
        .iter()
        .map(|given| {
            let waiting = (!applied(given)).then(|| standing(&given.region)).flatten();
            let at = waiting
                .and_then(|decision| decision.since)
                .unwrap_or(given.at);
            HeldQuestion {
                asked: Asked::Decision {
                    region: given.region.clone(),
                },
                facts: question_of(
                    place,
                    given.id.clone(),
                    at,
                    (
                        waiting.map(|decision| decision.state.clone()),
                        waiting.map(decision_words),
                        None,
                    ),
                    Some(AnswerFacts {
                        words: given.answer.clone(),
                        by: Some(given.by.clone()).filter(|by| by != UNNAMED),
                        at: rfc3339_of(given.at),
                        answers: None,
                    }),
                ),
            }
        })
        .collect();
    for decision in decisions {
        let answered = answers
            .iter()
            .any(|given| given.region == decision.region && !applied(given));
        if answered {
            continue;
        }
        let n = 1 + answers
            .iter()
            .filter(|given| given.region == decision.region)
            .count();
        questions.push(HeldQuestion {
            asked: Asked::Decision {
                region: decision.region.clone(),
            },
            facts: question_of(
                place,
                format!("{}#{n}", decision.region),
                decision.since.unwrap_or(launched),
                (
                    Some(decision.state.clone()),
                    Some(decision_words(decision)),
                    None,
                ),
                None,
            ),
        });
    }
    questions
}

/// A wait's reason as status's JSON writes it: `lost`, `kind_waits` and the
/// others.
fn why_word(why: Waits) -> String {
    match serde_json::to_value(why) {
        Ok(serde_json::Value::String(word)) => word,
        other => panic!("a wait's reason writes as a word, not {other:?}"),
    }
}

/// The key of the question of the wait `on`, a wait that is neither a
/// stop-short's nor a decision's
/// (each-wait-of-a-place-on-its-caller-is-one-question). The key is
/// `wait/<why>/<target>/<since>`. `<why>` is the reason as status writes
/// it. `<target>` is the stage that the wait names, or `submission`.
/// `<since>` is when flume first read the wait, in seconds. It is none when
/// flume did not read when the wait began.
pub fn wait_key(on: &WaitingOn) -> Option<String> {
    let since = on.since?;
    Some(format!(
        "wait/{}/{}/{since}",
        why_word(on.why),
        on.stage.as_deref().unwrap_or("submission")
    ))
}

/// Whether `key` is that of a wait on the stage `stage` for `why`, whenever
/// it began.
pub(crate) fn asks_of(key: &str, why: Waits, stage: &str) -> bool {
    let of = format!("wait/{}/{stage}/", why_word(why));
    key.strip_prefix(&of)
        .is_some_and(|since| !since.contains('/'))
}

/// The words of the question of the wait `on`. They are the word that the
/// place's line gives the reason, then `: ` and the wait's own words, if
/// any. They are whole: the event that holds them is given them cleaned and
/// cut, in that order.
pub fn wait_words(on: &WaitingOn) -> String {
    let word = crate::line::wait_word(on.why);
    match on.words.as_deref().filter(|words| !words.is_empty()) {
        Some(own) => format!("{word}: {own}"),
        None => word.to_string(),
    }
}

/// The question of the wait `on` of the place `place`, a wait that is
/// neither a stop-short's nor a decision's. It has its key, its words and
/// its stage, and no addressee. It was first read at the wait's since. It
/// is none when flume did not read when the wait began.
pub fn wait_question(place: &str, on: &WaitingOn) -> Option<HeldQuestion> {
    Some(HeldQuestion {
        asked: Asked::Wait,
        facts: question_of(
            place,
            wait_key(on)?,
            on.since?,
            (on.stage.clone(), Some(wait_words(on)), None),
            None,
        ),
    })
}

/// The moves that a question takes now, in the order `answer`, `retry`,
/// `hold`, `drop`
/// (each-wait-of-a-place-on-its-caller-is-one-question,
/// flume-host-does-a-members-move-once-while-its-question-takes-it):
///
/// - None when `open` is false: the place's work is over or the question
///   has an answer.
/// - `answer` when the question is `answerable`: an agent's own stop-short
///   that the place waits on, or a standing decision. A stage that flume
///   ended short itself asked nothing, so its question takes none.
/// - `retry` when the question is the move that the place waits on,
///   `waited`, and that move is a retry.
/// - `drop` when the question is the move that the place waits on, or
///   takes any other move.
/// - `ask` when an `agent` asked it and it takes `answer`: a decision and a
///   wait have nobody who could ask again.
pub fn moves_now(
    open: bool,
    answerable: bool,
    agent: bool,
    waited: Option<&WaitingOn>,
) -> Vec<String> {
    if !open {
        return vec![];
    }
    let retry = waited.is_some_and(|on| on.act == Act::Retry);
    let drop = answerable || waited.is_some();
    [
        ("answer", answerable),
        ("retry", retry),
        ("drop", drop),
        ("ask", answerable && agent),
    ]
    .into_iter()
    .filter(|(_, takes)| *takes)
    .map(|(word, _)| word.to_string())
    .collect()
}

/// A question's id: a UUID version 7 (a-rail-item-is-ordered-by-its-questions-time-ordered-id).
/// It holds the milliseconds of `at`, when flume first read the question.
/// It also holds ten bytes of a digest of the place's id `place` and the
/// question's key `key`. So the same question, read at the same time, has
/// the same id wherever flume reads it.
pub fn question_id_of(place: &str, key: &str, at: Seconds) -> String {
    run_id_of(&format!("{place}\n{key}"), at)
}

/// Each question of a place, as its held state gives them
/// (each-wait-of-a-place-on-its-caller-is-one-question). `place` is the
/// place's id in flume's store, and `launched` is the time of its launch.
/// Each question has what it is, its id, its time and the moves that it takes
/// now. The questions are:
///
/// - Each stop-short that needs an answer, by its end's key.
/// - Each decision of a statechart place, by its id.
/// - The move that the place waits on its caller for, by its wait's key,
///   when that move is neither of the others.
///
/// A stall is the question of its wait.
pub fn questions_of(held: &HeldState, place: &str, launched: Seconds) -> Vec<HeldQuestion> {
    let live = held.phase == Phase::Live;
    let waiting = held
        .waiting
        .as_ref()
        .map(|waiting| &waiting.on)
        .filter(|_| live);
    let waited_end = waiting
        .filter(|on| on.why == Waits::Answer)
        .and_then(|_| crate::acts::waited_key(held));
    let mut questions = vec![];
    let mut waits_asked = false;
    for end in &held.ends {
        let Some(mut question) = stop_short_question(place, end) else {
            continue;
        };
        let open = live && question.facts.open();
        // The stop-short that the place waits on is the question of its
        // wait, even when it has an answer. Then it takes no move.
        let waited = live && waited_end.as_ref() == Some(&end.of.end_key());
        waits_asked |= waited;
        // Where flume ended the stage itself, no agent asked anything, so
        // there is nothing to answer.
        let flumes_own = matches!(&end.of, EndOf::Stage { end, .. } if end.is_flumes_own());
        question.facts.moves = moves_now(
            open,
            waited && !flumes_own,
            true,
            waiting.filter(|_| waited),
        );
        questions.push(question);
    }
    if let Some(chart) = &held.chart {
        let applied = |given: &AnswerGiven| chart.state.applied.contains(&given.id);
        for mut question in
            decision_questions(place, launched, &chart.decisions, &chart.answers, &applied)
        {
            let Asked::Decision { region } = &question.asked else {
                continue;
            };
            let open = live && question.facts.open();
            let waited = waiting.filter(|on| {
                on.why == Waits::Decision && on.stage.as_deref() == Some(region.as_str())
            });
            waits_asked |= waited.is_some();
            question.facts.moves = moves_now(open, open, false, waited);
            questions.push(question);
        }
    }
    if let Some(on) = waiting.filter(|_| !waits_asked) {
        if let Some(mut question) = wait_question(place, on) {
            question.facts.moves = moves_now(true, false, false, Some(on));
            questions.push(question);
        }
    }
    questions
}

/// Each question of the place `held`, as [`questions_of`] gives them under
/// the place's id in flume's store. It gives none for a document that names
/// no trace.
pub fn held_questions(held: &HeldState) -> Vec<HeldQuestion> {
    held.trace
        .as_ref()
        .map(|trace| questions_of(held, &trace.trace, trace.from))
        .unwrap_or_default()
}

/// A run's id: a UUID version 7, with hyphens and in lower case
/// (a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone). It
/// holds the time `at` and ten bytes of the digest of `secret`.
pub fn run_id_of(secret: &str, at: Seconds) -> String {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(secret.as_bytes());
    let mut random = [0u8; 10];
    random.copy_from_slice(&digest[..10]);
    uuid::Builder::from_unix_timestamp_millis(at.saturating_mul(1000), &random)
        .into_uuid()
        .hyphenated()
        .to_string()
}

/// Each of `items` once by its key, in order of key. It keeps the first
/// item of each key. The store keeps a place's questions this way.
pub fn by_key<T>(items: Vec<T>, key: impl Fn(&T) -> &String) -> Vec<T> {
    let mut kept: BTreeMap<String, T> = BTreeMap::new();
    for item in items {
        kept.entry(key(&item).clone()).or_insert(item);
    }
    kept.into_values().collect()
}

impl crate::Engine {
    /// The stream of the drive `drive`, where an attachment of the host
    /// names it, as the attachments stand now ([`drive_streams`]); none for
    /// a drive that no attachment names.
    pub(crate) fn drive_stream(&self, drive: &str) -> Option<String> {
        drive_streams(&self.host.attached_drives()).remove(drive)
    }

    /// The host's streams in one reading: each that its configuration
    /// declares, `default` among them, and each attached drive's own
    /// stream that it does not declare, with no settings of its own, so
    /// that the host's bound, pool, multiplexer, view and terminal app hold
    /// for it (an-attached-drives-places-run-in-a-stream-of-the-drives-own).
    /// A stream that the configuration declares under a drive's stream's
    /// name is that drive's stream, with its settings.
    pub(crate) fn host_streams(&self) -> BTreeMap<String, Stream> {
        let mut streams = self.host.streams();
        for stream in drive_streams(&self.host.attached_drives()).into_values() {
            streams.entry(stream).or_default();
        }
        streams
    }

    /// Each drive that a held place names, in order of id. With
    /// the drives of the host's attachments and `local`, these are the
    /// drives that flume host serves
    /// (flume-host-serves-each-drive-an-attachment-or-a-held-place-names).
    pub fn held_drives(&self) -> std::collections::BTreeSet<String> {
        self.store.drives()
    }
}

#[cfg(test)]
#[path = "tests/drive.rs"]
mod tests;
