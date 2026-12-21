//! flume's store for each drive that its host serves
//! (each-tool-keeps-its-own-store-for-each-drive). This module gives:
//!
//! - A place's id in the store, and the drive that a place goes to.
//! - What the store holds of a place.
//! - The events of a place's questions that bring the store into line with
//!   the held state.
//! - The events that the acts commit.
//!
//! The act that makes a launch, an end of a place, a run of a stage or an
//! end of a run commits it. The task that brings the store into line with
//! the held state never commits them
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

/// A place's end as its phase gives it. For a phase that is over, gone or
/// tidied, it gives why the work is over and the commit that landed. It is
/// none for a phase that is making or live. A phase holds no time of its
/// end, so the end's time is blank
/// (each-place-is-a-state-machine-built-from-its-events).
pub fn ended_of_phase(phase: &Phase) -> Option<EndedFacts> {
    let over = match phase {
        Phase::Making { .. } | Phase::Live => return None,
        Phase::Over { over, .. } | Phase::Gone { over, .. } | Phase::Tidied { over, .. } => over,
    };
    let commit = match over {
        Over::Landed { commit } => Some(commit.0.clone()),
        Over::Dropped | Over::Done => None,
    };
    Some(EndedFacts {
        outcome: over.word().to_string(),
        commit,
        ended_at: String::new(),
    })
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
        hold: None,
        answer,
    }
}

/// The question of a stop-short of the place `place` that needs an answer.
/// Its key is the end's key, and it was read when the end was read. It has
/// the answer that flume took for it. It is none for every other end.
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
    let facts = question_of(
        place,
        key.to_string(),
        end.read_at,
        (
            Some(stage.clone()),
            read.words.clone(),
            read.addressee.clone(),
        ),
        end.answer.as_ref().map(|answer| AnswerFacts {
            words: answer.words.clone(),
            by: answer.by.clone(),
            at: rfc3339_of(answer.at),
        }),
    );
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
                        by: Some(given.by.clone()),
                        at: rfc3339_of(given.at),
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

/// The most characters that a question's words and a hold's words hold.
/// The schema sets this limit.
pub(crate) const WORDS: usize = 8000;

/// A wait's reason as status's JSON writes it: `lost`, `on_hold` and the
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

/// The words of the question of the wait `on`. They are the word that the
/// place's line gives the reason, then `: ` and the wait's own words, if
/// any. They are cut at the limit that the schema allows.
pub fn wait_words(on: &WaitingOn) -> String {
    let word = crate::line::wait_word(on.why);
    let words = match on.words.as_deref().filter(|words| !words.is_empty()) {
        Some(own) => format!("{word}: {own}"),
        None => word.to_string(),
    };
    words.chars().take(WORDS).collect()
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
/// - `answer` when the question is `answerable`: a stop-short that the
///   place waits on, or a standing decision.
/// - `retry` when the question is the move that the place waits on,
///   `waited`, and that move is a retry.
/// - `hold` when the question is the move that the place waits on, unless
///   that move is a stage or submission on hold. It also needs `holding`
///   false: no hold on that move stands.
/// - `drop` when the question takes any other move, or a hold stands on
///   it.
pub fn moves_now(
    open: bool,
    answerable: bool,
    waited: Option<&WaitingOn>,
    holding: bool,
) -> Vec<String> {
    if !open {
        return vec![];
    }
    let retry = waited.is_some_and(|on| on.act == Act::Retry);
    let hold = waited.is_some_and(|on| on.why != Waits::OnHold) && !holding;
    let drop = answerable || retry || hold || (waited.is_some() && holding);
    [
        ("answer", answerable),
        ("retry", retry),
        ("hold", hold),
        ("drop", drop),
    ]
    .into_iter()
    .filter(|(_, takes)| *takes)
    .map(|(word, _)| word.to_string())
    .collect()
}

/// The hold on the move that a place waits on, in the form that the store
/// holds a question's hold. It has the hold's words, who put it and when.
/// When the hold's bound passed, it also has when the hold lapsed. It is
/// none for a hold with no words.
pub fn hold_facts(hold: &Hold) -> Option<HoldFacts> {
    Some(HoldFacts {
        words: hold.words.clone().filter(|words| !words.is_empty())?,
        by: hold.by.clone(),
        at: rfc3339_of(hold.since),
        ended: hold.lapsed.map(rfc3339_of),
    })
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
/// Each question has what it is, its id, its time, the moves that it takes
/// now and the hold on it. The questions are:
///
/// - Each stop-short that needs an answer, by its end's key.
/// - Each decision of a statechart place, by its id.
/// - The move that the place waits on its caller for, by its wait's key,
///   when that move is neither of the others.
///
/// A stall is the question of its wait. The hold on the waiting move is the
/// hold of the question that the place waits on.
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
    // The hold on the waiting move belongs to that move's question. It is
    // the last hold put, with whether it stands.
    let hold = held
        .holds
        .iter()
        .find(|hold| hold.on == HoldOn::Waiting)
        .and_then(hold_facts);
    let holding = held.waiting_hold().is_some();
    let mut questions = vec![];
    let mut waits_asked = false;
    for end in &held.ends {
        let Some(mut question) = stop_short_question(place, end) else {
            continue;
        };
        let open = live && question.facts.answer.is_none();
        // The stop-short that the place waits on is the question of its
        // wait, even when it has an answer. Then it takes no move.
        let waited = live && waited_end.as_ref() == Some(&end.of.end_key());
        waits_asked |= waited;
        question.facts.moves = moves_now(open, waited, waiting.filter(|_| waited), holding);
        if waited {
            question.facts.hold.clone_from(&hold);
        }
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
            let open = live && question.facts.answer.is_none();
            let waited = waiting.filter(|on| {
                on.why == Waits::Decision && on.stage.as_deref() == Some(region.as_str())
            });
            waits_asked |= waited.is_some();
            question.facts.moves = moves_now(open, open, waited, holding);
            if waited.is_some() {
                question.facts.hold.clone_from(&hold);
            }
            questions.push(question);
        }
    }
    if let Some(on) = waiting.filter(|_| !waits_asked) {
        if let Some(mut question) = wait_question(place, on) {
            question.facts.moves = moves_now(true, false, Some(on), holding);
            question.facts.hold = hold;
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

/// What the store holds of a place, as its held state gives it
/// (flume-host-brings-flumes-store-into-line-with-the-held-state). It
/// gives the place's id, its launch, and its end when its work is over. It
/// gives each question by its key, with its id, its time, the moves that it
/// takes now and the answer that flume took. It is none for a document that
/// names no trace.
///
/// It gives no stage and no move made on a question. A held state holds no
/// run's id. The acts commit each run and each end of a run. Only the
/// store holds a member's moves.
pub fn facts_of_held(held: &HeldState) -> Option<PlaceFacts> {
    let trace = held.trace.as_ref()?;
    let place = &held.place;
    let launch = LaunchFacts {
        name: place.name.clone(),
        kind: kind_identity(place),
        repository: place.address.clone(),
        branch: place.branch.clone(),
        base: place.base.clone(),
        launched_at: rfc3339_of(trace.from),
        stream: None,
        priority: None,
    };
    let mut facts = PlaceFacts::launched(&trace.trace, None, launch);
    facts.ended = ended_of_phase(&held.phase);
    let questions = held_questions(held)
        .into_iter()
        .map(|question| question.facts)
        .collect();
    facts.questions = by_key(questions, |question| &question.key);
    Some(facts)
}

/// The version of flume's store that holds a place's stream and priority
/// at its launch, each change of its priority, and each wait for room of
/// its stages. flume makes an event of it only for a store that speaks it
/// (flumes-store-records-each-wait-for-room-and-each-priority,
/// flume-commits-version-three-of-its-store-only-where-the-store-speaks-it).
pub const WAITS: u32 = 3;

/// `PlaceLaunched` of a place, from the launch that its joined held state
/// gives. Its lease is none
/// (each-leased-event-names-its-lease-and-each-act-runs-once). Where the
/// place's store speaks version 3, `speaks_waits`, the launch holds the
/// place's stream and its priority, whoever launched it, and is
/// `v3.PlaceLaunched`; otherwise it holds neither and is
/// `v1.PlaceLaunched`
/// (flume-commits-version-three-of-its-store-only-where-the-store-speaks-it).
/// It is none for a state with no trace.
pub fn launched_of(held: &HeldState, speaks_waits: bool) -> Option<Event> {
    facts_of_held(held).map(|mut facts| {
        if speaks_waits {
            facts.launch.stream = Some(held.place.stream.name.clone());
            facts.launch.priority = Some(held.priority);
        }
        facts.launched_event()
    })
}

/// `PlaceEnded` of the place that the joined held state names. It has the
/// outcome `outcome`: `landed`, `dropped`, `done` or `refused`. It has the
/// commit that landed, and `at`, when flume read or took the end. Its lease
/// is none until its commit takes the store's ([`crate::Engine::leased`]).
/// It is none for a state with no trace.
pub fn ended_of(
    held: &HeldState,
    outcome: &str,
    commit: Option<&Revision>,
    at: Seconds,
) -> Option<Event> {
    let mut facts = facts_of_held(held)?;
    facts.ended = Some(EndedFacts {
        outcome: outcome.to_string(),
        commit: commit.map(|commit| commit.0.clone()),
        ended_at: rfc3339_of(at),
    });
    facts.ended_event()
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

/// A run of a stage, as `StageStarted` names it: its id, its number and the
/// time of its start. It has no end.
fn run_facts(run_id: &str, run: u32, at: Seconds) -> RunFacts {
    RunFacts {
        run_id: run_id.to_string(),
        run: i64::from(run),
        started_at: rfc3339_of(at),
        ends: vec![],
    }
}

/// `StageStarted` of the run `run` of the place's stage `stage`, under the
/// id `run_id`, taken at `at`
/// (a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone). Its
/// lease is none until its commit takes the store's. It is none for a
/// state with no trace.
pub fn started_of(
    held: &HeldState,
    stage: &str,
    run: u32,
    run_id: &str,
    at: Seconds,
) -> Option<Event> {
    let facts = facts_of_held(held)?;
    Some(facts.started_event(stage, &run_facts(run_id, run, at)))
}

/// `PlacePriorityChanged` of the place to `priority`, taken at `at`
/// (flumes-store-records-each-wait-for-room-and-each-priority). Its lease
/// is none until its commit takes the store's, as a start's is. It is none
/// for a state with no trace.
pub fn priority_changed_of(held: &HeldState, priority: i64, at: Seconds) -> Option<Event> {
    let facts = facts_of_held(held)?;
    Some(facts.priority_changed_event(priority, &rfc3339_of(at)))
}

/// `RoomWaitBegan` of the place's stage `stage`, whose wait flume first
/// read at `at`. Its lease is none until its commit takes the store's. It
/// is none for a state with no trace.
pub fn wait_began_of(held: &HeldState, stage: &str, at: Seconds) -> Option<Event> {
    let facts = facts_of_held(held)?;
    Some(facts.wait_began_event(stage, &rfc3339_of(at)))
}

/// `RoomWaitEnded` of the place's stage `stage`, whose wait's end flume
/// read at `at`. Its lease is none until its commit takes the store's. It
/// is none for a state with no trace.
pub fn wait_ended_of(held: &HeldState, stage: &str, at: Seconds) -> Option<Event> {
    let facts = facts_of_held(held)?;
    Some(facts.wait_ended_event(stage, &rfc3339_of(at)))
}

/// `StageEnded` of the end `end` of the run `run_id`, read at `at`
/// (a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone). Its
/// outcome is the stage's state `state`, and its lease is none until its
/// commit takes the store's. A failed
/// run of a command stage takes `v2.StageEnded`, because only version 2
/// holds it. Every other end takes `v1.StageEnded`
/// (a-failed-command-run-ends-in-version-two-of-flumes-store). It is none
/// for a state with no trace, or for a state that ends no run.
pub fn stage_ended_of(
    held: &HeldState,
    run_id: &str,
    end: u32,
    state: StageState,
    at: Seconds,
) -> Option<Event> {
    if !state.ends_a_run() {
        return None;
    }
    let facts = facts_of_held(held)?;
    let end = RunEndFacts {
        end: i64::from(end),
        outcome: state.word().to_string(),
        ended_at: rfc3339_of(at),
    };
    Some(facts.run_ended_event(&run_facts(run_id, 0, 0), &end))
}

/// `events` of a place, each naming `lease`, the lease that the store's
/// `PlaceLaunched` of the place names, where it names one: every event of
/// a place names the lease its launch names
/// (each-leased-event-names-its-lease-and-each-act-runs-once). An event
/// that holds no lease, a delivery's among them, stays as it is, and so
/// does every event where `lease` is none.
pub fn under_lease(events: Vec<Event>, lease: Option<&LeaseFacts>) -> Vec<Event> {
    let Some(lease) = lease else {
        return events;
    };
    events
        .into_iter()
        .map(|event| {
            let mut args = event.args();
            let Some(held) = args.get_mut("lease") else {
                return event;
            };
            *held = serde_json::json!({ "launch": lease.launch, "number": lease.number });
            Event::read(event.name(), args).unwrap_or(event)
        })
        .collect()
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

/// How far on a phase is: a place made, live, over, gone, then tidied.
pub(crate) fn phase_rank(phase: &Phase) -> u8 {
    match phase {
        Phase::Making { .. } => 0,
        Phase::Live => 1,
        Phase::Over { .. } => 2,
        Phase::Gone { .. } => 3,
        Phase::Tidied { .. } => 4,
    }
}

/// The held state's places by id, each given with its phase. Two documents
/// can name one id for a moment, while a tidied place's document moves to
/// `<location>@<at>`. Then it keeps the one whose phase is furthest on.
pub fn held_places<'a>(
    held: impl IntoIterator<Item = (&'a Phase, PlaceFacts)>,
) -> BTreeMap<String, PlaceFacts> {
    let mut places: BTreeMap<String, (u8, PlaceFacts)> = BTreeMap::new();
    for (phase, place) in held {
        let rank = phase_rank(phase);
        match places.get(&place.id) {
            Some((kept, _)) if *kept >= rank => {}
            _ => {
                places.insert(place.id.clone(), (rank, place));
            }
        }
    }
    places
        .into_iter()
        .map(|(id, (_, place))| (id, place))
        .collect()
}

/// The events that bring the store's places into line with the held
/// state's places, read at `at`
/// (flume-host-brings-flumes-store-into-line-with-the-held-state). It
/// gives one list for each place that differs, in order of the place's id.
/// Each list is in an order that the fold ([`Places::apply`]) reads. For
/// each place that both sides give, the list holds the event of each
/// question that differs.
///
/// It makes no launch, no end, no run and no end of a run, because the acts
/// that make them commit them. It makes nothing for a place on one side
/// only. When nothing differs, it gives no list.
pub fn events_between(
    store: &[PlaceFacts],
    held: &BTreeMap<String, PlaceFacts>,
    at: &str,
) -> Vec<Vec<Event>> {
    store
        .iter()
        .filter_map(|stored| Some(facts_between(stored, held.get(&stored.id)?, at)))
        .filter(|events| !events.is_empty())
        .collect()
}

/// The events of the questions of `to` that `from` lacks. `from` is the
/// same place as the store holds it
/// (each-wait-of-a-place-on-its-caller-is-one-question). Each event names
/// the lease that the store holds the place under. Each event holds only
/// its own facts (each-event-of-a-place-holds-its-own-facts). The events
/// are:
///
/// - `QuestionAsked` once for each question that the store lacks, with the
///   moves that it takes now.
/// - `QuestionHeld` of each hold that the store lacks, by the question's id.
/// - `QuestionAnswered` of each answer that the store lacks, by the
///   question's id.
/// - `QuestionHoldEnded` of each standing hold in the store that `to` gives
///   as lapsed, at its lapse. When `to` no longer gives the hold, the time
///   is `at`.
/// - `QuestionWordsChanged`, at `at`, of each question whose words differ,
///   when `to` gives words.
/// - `QuestionMovesChanged`, at `at`, of each question whose moves differ.
/// - For each question in the store that `to` no longer gives, while it
///   has a move: `QuestionMovesChanged` with no move, because its wait
///   moved on. Its standing hold ends too.
///
/// A question that the store holds keeps the id and the time that the store
/// holds for its key (a-rail-item-is-ordered-by-its-questions-time-ordered-id).
pub fn facts_between(from: &PlaceFacts, to: &PlaceFacts, at: &str) -> Vec<Event> {
    let mut to = to.clone();
    to.lease.clone_from(&from.lease);
    let mut events = vec![];
    for question in &to.questions {
        let held = from.questions.iter().find(|held| held.key == question.key);
        let mut question = question.clone();
        if let Some(held) = held {
            question.id.clone_from(&held.id);
            question.asked_at.clone_from(&held.asked_at);
        } else {
            events.push(to.asked_event(&question));
        }
        let mut stored_hold = held.and_then(|held| held.hold.clone());
        if let Some(hold) = &question.hold {
            if stored_hold
                .as_ref()
                .is_none_or(|stored| !stored.same_put(hold))
            {
                events.extend(to.held_event(&question));
                stored_hold = Some(HoldFacts {
                    ended: None,
                    ..hold.clone()
                });
            }
        }
        let stands =
            |hold: &Option<HoldFacts>| hold.as_ref().is_some_and(|hold| hold.ended.is_none());
        if stands(&stored_hold) && !stands(&question.hold) {
            let ended = question.hold.as_ref().and_then(|hold| hold.ended.clone());
            events.push(to.hold_ended_event(&question, ended.as_deref().unwrap_or(at)));
        }
        if held.is_none_or(|held| held.answer.is_none()) {
            events.extend(to.answered_event(&question));
        }
        if held.is_some_and(|held| question.words.is_some() && held.words != question.words) {
            events.extend(to.words_changed_event(&question, at));
        }
        if held.is_some_and(|held| held.moves != question.moves) {
            events.push(to.moves_changed_event(&question, at));
        }
    }
    for held in &from.questions {
        let gone = !to.questions.iter().any(|question| question.key == held.key);
        if !gone {
            continue;
        }
        if held.hold.as_ref().is_some_and(|hold| hold.ended.is_none()) {
            events.push(to.hold_ended_event(held, at));
        }
        if !held.moves.is_empty() {
            let mut closed = held.clone();
            closed.moves.clear();
            events.push(to.moves_changed_event(&closed, at));
        }
    }
    events
}

/// One run that brings flume's stores of some drives into line. It holds
/// the events of each commit that it made. It also holds the words of each
/// store that it could not read, and of each place whose commit a store
/// refused. Drives are in order of id, and so are places.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Kept {
    pub committed: Vec<Vec<Event>>,
    pub refused: Vec<String>,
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

    /// `events` of the place `held`, each under the lease that the store's
    /// `PlaceLaunched` of the place names, in place of none
    /// (each-leased-event-names-its-lease-and-each-act-runs-once). A place
    /// of the drive `local` runs under no lease, since planning offers no
    /// launch there and no host's id holds a take there, so its store is
    /// not read for one. Where the store holds no launch of the place, or
    /// cannot be read, the events stay as they are, and the store's own
    /// guard says why at their commit.
    pub(crate) fn leased(&self, held: &HeldState, events: Vec<Event>) -> Vec<Event> {
        if drive_of(&held.place) == LOCAL_DRIVE {
            return events;
        }
        let Some(id) = store_id(held.trace.as_ref()) else {
            return events;
        };
        let lease = self
            .drive_of(&held.place)
            .place(&id)
            .ok()
            .flatten()
            .and_then(|place| place.lease);
        under_lease(events, lease.as_ref())
    }

    /// Each drive that a held place's document names, in order of id. With
    /// the drives of the host's attachments and `local`, these are the
    /// drives that flume host serves
    /// (flume-host-serves-each-drive-an-attachment-or-a-held-place-names).
    pub fn held_drives(&self) -> std::collections::BTreeSet<String> {
        self.store.drives()
    }

    /// Brings flume's store of each drive in `drives` into line with the
    /// held state, in one run
    /// (flume-host-brings-flumes-store-into-line-with-the-held-state). It
    /// reads each store's places once. It reads every place's document once
    /// and joins it with them. For each drive in order of id, it commits the
    /// events of the questions that differ. It makes one commit for each
    /// place, in order of the place's id.
    ///
    /// A store that cannot be read holds back no other store. A place whose
    /// commit a store refuses holds back no other place. The run goes on
    /// past each, and the next run commits what this run did not. It
    /// answers each commit made and the words of each refusal.
    pub fn keep_drives(&self, drives: &[String]) -> Kept {
        let mut kept = Kept::default();
        let mut stores: BTreeMap<String, Vec<PlaceFacts>> = BTreeMap::new();
        for of in drives {
            let drive = self.drives.store(of);
            match drive.places() {
                Ok(places) => {
                    stores.insert(of.clone(), places);
                }
                Err(why) => kept.refused.push(format!(
                    "flume's store {} cannot be read: {why}",
                    drive.id()
                )),
            }
        }
        let read = self.store.read_every_in(&stores);
        let at = rfc3339_of(self.host.now());
        for (of, store) in &stores {
            let drive = self.drives.store(of);
            let held = held_places(
                read.iter()
                    .filter(|read| drive_of(&read.state.place) == of)
                    .filter_map(|read| Some((&read.state.phase, facts_of_held(&read.state)?))),
            );
            for events in events_between(store, &held, &at) {
                match drive.commit(&events) {
                    Ok(_) => kept.committed.push(events),
                    Err(why) => {
                        let place = events.first().and_then(Event::place).unwrap_or_default();
                        kept.refused.push(format!(
                            "flume's store {} refused the events of the place {place}: {why}",
                            drive.id()
                        ));
                    }
                }
            }
        }
        kept
    }
}

#[cfg(test)]
#[path = "tests/drive.rs"]
mod tests;
