//! flume's store for each drive its host serves
//! (each-tool-keeps-its-own-store-for-each-drive): a place's id in the
//! store, the drive a place goes to, what the store holds of a place, the
//! events of a place's questions that bring the store into line with the
//! held state, and the events that the acts commit. A place's launch, its
//! end, each run of its stages and each end of a run are committed by the
//! acts that make them, never by the lead
//! (each-event-of-a-place-holds-its-own-facts,
//! a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone).

use flume_seams::*;
use std::collections::BTreeMap;

pub use flume_seams::LOCAL_DRIVE;

/// The name of flume's store, which a drive's store's id begins with
/// (a-store-of-a-drive-is-named-by-its-store-and-its-drive).
pub const STORE: &str = "flume";

/// The drive whose store holds a place's events: the one its record
/// keeps, which its launch gave it
/// (a-places-drive-is-the-one-its-launch-names).
pub fn drive_of(place: &PlaceRecord) -> &str {
    &place.drive
}

/// The id of flume's store of `drive`: `flume_<drive>`.
pub fn store_id_of(drive: &str) -> String {
    format!("{STORE}_{drive}")
}

/// A place's id in flume's store: the 32 hexadecimal digits of the trace
/// its document names, and none for a document that names no trace, which
/// the store does not hold (a-place-is-named-in-flumes-store-by-its-trace).
pub fn store_id(trace: Option<&TraceHeld>) -> Option<String> {
    trace.map(|trace| trace.trace.clone())
}

/// The kind's identity as its source spells it, where the launch read
/// where the kind came from; the kind's name where it did not.
pub fn kind_identity(place: &PlaceRecord) -> String {
    place.kind_from.as_ref().map_or_else(
        || place.kind.name.clone(),
        |from| from.identity.spelled.clone(),
    )
}

/// A place's end as its phase gives it: why its work is over and the
/// commit that landed, for a phase that is over, gone or tidied; none for
/// one that is making or live. A phase holds no time of its end, so the
/// end's time is blank (each-place-is-a-state-machine-built-from-its-events).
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

/// What a question of a place is, as its held state gives it: a
/// stop-short that needs an answer, of its stage, by its end's key; a
/// decision of a statechart place, at its region; or any other wait on the
/// place's caller (each-wait-of-a-place-on-its-caller-is-one-question).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asked {
    StopShort { stage: String, key: EndKey },
    Decision { region: String },
    Wait,
}

/// A question of a place as its held state gives it: what it is, and its
/// facts as the store holds them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldQuestion {
    pub asked: Asked,
    pub facts: QuestionFacts,
}

/// The question `key` of the place `place`, first read at `at`, with its
/// id and time, its stage, words and addressee, and its answer; no move
/// and no hold yet.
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

/// The question of a stop-short that needs an answer, of the place
/// `place`, by its end's key, read when the end was, with the answer flume
/// took for it; none for every other end.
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

/// The words a decision asks a person: what it shows, or its kind where
/// it shows nothing.
fn decision_words(decision: &DecisionHeld) -> String {
    if decision.shows.is_empty() {
        decision.kind.clone()
    } else {
        decision.shows.join("\n")
    }
}

/// The questions of a statechart place's decisions, of the place `place`
/// launched at `launched`: each answer given, by its id `<region>#<n>`,
/// with its answer; and each decision standing that waits on an answer, by
/// the id its answer will take. A decision's time is its since while it
/// stands, and its answer's once it stands no longer. A decision standing
/// whose answer is given and not yet applied is the question of that
/// answer, its words the decision's
/// (a-persons-decision-is-kept-by-the-tool-that-asks).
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

/// The most characters a question's words and a hold's words hold, as the
/// schema allows.
pub(crate) const WORDS: usize = 8000;

/// A wait's reason as status's JSON writes it: `lost`, `on_hold` and the
/// rest.
fn why_word(why: Waits) -> String {
    match serde_json::to_value(why) {
        Ok(serde_json::Value::String(word)) => word,
        other => panic!("a wait's reason writes as a word, not {other:?}"),
    }
}

/// The key of the question of the wait `on`, a wait that is neither a
/// stop-short's nor a decision's: `wait/<why>/<target>/<since>`, its reason
/// as status writes it, the stage it names or `submission`, and when flume
/// first read it, in seconds; none where flume has not read when
/// (each-wait-of-a-place-on-its-caller-is-one-question).
pub fn wait_key(on: &WaitingOn) -> Option<String> {
    let since = on.since?;
    Some(format!(
        "wait/{}/{}/{since}",
        why_word(on.why),
        on.stage.as_deref().unwrap_or("submission")
    ))
}

/// The words of the question of the wait `on`: the word the place's line
/// gives its reason, then `: ` and the wait's own words where it has any,
/// cut at the characters the schema allows.
pub fn wait_words(on: &WaitingOn) -> String {
    let word = crate::line::wait_word(on.why);
    let words = match on.words.as_deref().filter(|words| !words.is_empty()) {
        Some(own) => format!("{word}: {own}"),
        None => word.to_string(),
    };
    words.chars().take(WORDS).collect()
}

/// The question of the wait `on` of the place `place`, a wait that is
/// neither a stop-short's nor a decision's, by its key, with its words and
/// its stage and none addressed, first read at its since; none where flume
/// has not read when it began.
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

/// The moves a question takes now, in the order `answer`, `retry`,
/// `hold`, `drop`: none where the place's work is over or the question is
/// answered, `open` false; `answer` where it is `answerable`, a stop-short
/// the place waits on or a decision standing; `retry` where it is the move
/// the place waits on, `waited`, and that move is a retry; `hold` where it
/// is the move the place waits on, but a stage or a submission on hold,
/// and while no hold on that move stands, `holding` false; and `drop`
/// where it takes any other, or a hold stands on it
/// (each-wait-of-a-place-on-its-caller-is-one-question,
/// flume-host-does-a-members-move-once-while-its-question-takes-it).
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

/// The hold on the move a place waits on, as the store holds a question's
/// hold: its words, who held it and when, and when it lapsed, where its
/// bound passed; none for a hold with no words.
pub fn hold_facts(hold: &Hold) -> Option<HoldFacts> {
    Some(HoldFacts {
        words: hold.words.clone().filter(|words| !words.is_empty())?,
        by: hold.by.clone(),
        at: rfc3339_of(hold.since),
        ended: hold.lapsed.map(rfc3339_of),
    })
}

/// A question's id: a UUID version 7 of the milliseconds of `at`, the time
/// flume first read it, and ten bytes of a digest of the place's id
/// `place` and the question's key `key`, so the same question read at the
/// same time has the same id wherever it is read
/// (a-rail-item-is-ordered-by-its-questions-time-ordered-id).
pub fn question_id_of(place: &str, key: &str, at: Seconds) -> String {
    run_id_of(&format!("{place}\n{key}"), at)
}

/// Each question of a place whose id in flume's store is `place`, launched
/// at `launched`, as its held state gives them, with what it is, its id,
/// its time, the moves it takes now and the hold on it: each stop-short
/// that needs an answer, by its end's key; each decision of a statechart
/// place, by its id; and the move the place waits on its caller for,
/// where it is neither, by its wait's key. A stall is its wait's question,
/// and the hold on the waiting move is the hold of the question the place
/// waits on (each-wait-of-a-place-on-its-caller-is-one-question).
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
    // The hold on the waiting move is its question's: the last put, and
    // whether it stands.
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
        // The stop-short the place waits on is its wait's question, though
        // answered, which then takes no move.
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
/// its id in flume's store; none for a document that names no trace.
pub fn held_questions(held: &HeldState) -> Vec<HeldQuestion> {
    held.trace
        .as_ref()
        .map(|trace| questions_of(held, &trace.trace, trace.from))
        .unwrap_or_default()
}

/// What the store holds of a place, as its held state gives it: its id,
/// its launch, its end where its work is over, and each question, a
/// stop-short that needs an answer, a statechart decision or any other
/// wait on the place's caller, with its id, its time, the moves it takes
/// now and the answer flume took, by its key; none for a document that
/// names no trace. It gives no stage and no move made on a question: a
/// held state holds no run's id, the acts commit each run and each end of
/// a run, and a member's moves are the store's alone
/// (flume-host-brings-flumes-store-into-line-with-the-held-state).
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

/// `PlaceLaunched` of a place, as its joined held state gives its launch,
/// its lease none; none for a state with no trace
/// (each-leased-event-names-its-lease-and-each-act-runs-once).
pub fn launched_of(held: &HeldState) -> Option<Event> {
    facts_of_held(held).map(|facts| facts.launched_event())
}

/// `PlaceEnded` of a place, as its joined held state names it, with the
/// outcome `outcome`, `landed`, `dropped`, `done` or `refused`, the commit
/// that landed, and when flume read or took the end, its lease none; none
/// for a state with no trace.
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

/// A run's id: a UUID version 7, hyphenated and in lower case, of the time
/// `at` and ten bytes of the digest of `secret`
/// (a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone).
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

/// A run of a stage, as `StageStarted` names it: its id, its number and
/// its start's time, with no end.
fn run_facts(run_id: &str, run: u32, at: Seconds) -> RunFacts {
    RunFacts {
        run_id: run_id.to_string(),
        run: i64::from(run),
        started_at: rfc3339_of(at),
        ends: vec![],
    }
}

/// `StageStarted` of the run `run` of the place's stage `stage`, under the
/// id `run_id`, taken at `at`, its lease none; none for a state with no
/// trace (a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone).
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

/// `StageEnded` of the end `end` of the run `run_id`, its outcome the
/// stage's state `state`, read at `at`, its lease none: `v2.StageEnded`
/// for a command stage's run that failed, which version 2 alone holds,
/// and `v1.StageEnded` for every other; none for a state with no trace,
/// or a state that ends no run (224;
/// a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone).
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

/// Each of `items` once by its key, the first of each, in order of the
/// keys, as the store keeps a place's questions.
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

/// The held state's places by their ids, each given with its phase: of
/// two documents that name one id, as a tidied place's does for a moment
/// while its document moves to `<location>@<at>`, the one whose phase is
/// furthest on.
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
/// state's, one list for each place that differs, in order of its id, each
/// in an order the fold reads, read at `at`: for each place that both the
/// store and the held state give, the event of each of its questions that
/// differs. It makes no launch, no end, no run and no end of a run, which
/// the acts that make them commit, and nothing for a place on one side
/// only. Where nothing differs there are none
/// (flume-host-brings-flumes-store-into-line-with-the-held-state).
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

/// The events of the questions of `to` that `from`, the same place, lacks,
/// each named with the lease the store holds the place under and each
/// holding only its own facts: `QuestionAsked` once for each question the
/// store lacks, with the moves it takes now; `QuestionHeld` of each hold
/// the store lacks, and `QuestionAnswered` of each answer the store lacks,
/// by the question's id; `QuestionHoldEnded` of each hold the store holds
/// standing that `to` gives lapsed, at its lapse, or gives no more, read at
/// `at`; and, read at `at`, `QuestionWordsChanged` of each question whose
/// words differ where `to` gives words, and `QuestionMovesChanged` of each
/// question whose moves differ, and of each question the store holds with
/// a move that `to` gives no longer, its wait moved on, with no move, its
/// hold ended. A question the store holds keeps the id and the time the
/// store holds for its key
/// (a-rail-item-is-ordered-by-its-questions-time-ordered-id,
/// each-wait-of-a-place-on-its-caller-is-one-question,
/// each-event-of-a-place-holds-its-own-facts).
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

/// One run bringing flume's stores of some drives into line: each commit
/// it made, its events, and the words of each store it could not read and
/// of each place whose commit a store refused, each drive in order of its
/// id and each place in order of its id.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Kept {
    pub committed: Vec<Vec<Event>>,
    pub refused: Vec<String>,
}

impl crate::Engine {
    /// Each drive that a held place's document names, in order of its id:
    /// with the drives of the host's attachments and `local`, the drives
    /// flume host serves
    /// (flume-host-serves-each-drive-an-attachment-or-a-held-place-names).
    pub fn held_drives(&self) -> std::collections::BTreeSet<String> {
        self.store.drives()
    }

    /// Brings flume's store of each drive of `drives` into line with the
    /// held state in one run: each store's places read once, every
    /// place's document read once and joined with them, and for each
    /// drive in order of its id the events of each of its places'
    /// questions between the two committed, one commit for each place, in
    /// order of its id. A store that cannot be read, and a place whose
    /// commit a store refuses, hold back no other: the run goes on past
    /// each, and the next run commits what this one did not. It answers
    /// each commit made and the words of each refusal
    /// (flume-host-brings-flumes-store-into-line-with-the-held-state).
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
