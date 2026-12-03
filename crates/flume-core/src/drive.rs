//! flume's store for each drive its host serves
//! (each-tool-keeps-its-own-store-for-each-drive): a place's id in the
//! store, the drive a place goes to, what the store holds of a place, the
//! events of a place's stages, questions and ends that bring the store into
//! line with the held state, and what status gives of a place read for the
//! store. A place's launch and its end are committed by the acts that make
//! them, never by the lead (each-event-of-a-place-holds-its-own-facts).

use crate::PlaceStatus;
use flume_seams::*;
use std::collections::BTreeMap;

/// The drive of a host that is not attached: its own, `local`
/// (a-host-that-is-not-attached-serves-one-drive-named-local).
pub const LOCAL_DRIVE: &str = "local";

/// The name of flume's store, which a drive's store's id begins with
/// (a-store-of-a-drive-is-named-by-its-store-and-its-drive).
pub const STORE: &str = "flume";

/// The drive a place's repository goes to. A host that is not attached
/// serves one drive, its own, `local`, so every place goes to it
/// (a-host-that-is-not-attached-serves-one-drive-named-local).
pub fn drive_of(_place: &PlaceRecord) -> &'static str {
    LOCAL_DRIVE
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
fn ended_of_phase(phase: &Phase) -> Option<EndedFacts> {
    let over = match phase {
        Phase::Making { .. } | Phase::Live => return None,
        Phase::Over { over, .. } | Phase::Gone { over, .. } | Phase::Tidied { over, .. } => over,
    };
    let commit = match over {
        Over::Landed { commit } => Some(commit.0.clone()),
        Over::Dropped | Over::Done => None,
    };
    Some(EndedFacts {
        word: over.word().to_string(),
        commit,
        at: String::new(),
    })
}

/// An end's facts, by its key as callers name it.
fn end_facts(end: &EndHeld) -> EndFacts {
    let (of, stage, start, word) = match &end.of {
        EndOf::Stage {
            stage,
            start,
            state,
            ..
        } => (
            "stage",
            Some(stage.clone()),
            Some(i64::from(*start)),
            state.word().to_string(),
        ),
        EndOf::Submission { verdict, .. } => (
            "submission",
            None,
            None,
            KeyOutcome::of(verdict).word().to_string(),
        ),
        EndOf::Stall { .. } => ("stall", None, None, "stalled".to_string()),
        EndOf::Over { over } => ("over", None, None, over.word().to_string()),
    };
    EndFacts {
        key: end.of.end_key().to_string(),
        of: of.to_string(),
        stage,
        start,
        word,
        read_at: rfc3339_of(end.read_at),
    }
}

/// The question of a stop-short that needs an answer, by its end's key,
/// with the answer flume took for it; none for every other end.
fn stop_short_question(end: &EndHeld) -> Option<QuestionFacts> {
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
    Some(QuestionFacts {
        key: end.of.end_key().to_string(),
        stage: Some(stage.clone()),
        words: read.words.clone(),
        addressee: read.addressee.clone(),
        answer: end.answer.as_ref().map(|answer| AnswerFacts {
            words: answer.words.clone(),
            by: answer.by.clone(),
            at: rfc3339_of(answer.at),
        }),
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

/// The questions of a statechart place's decisions: each answer given, by
/// its id `<region>#<n>`, with its answer; and each decision standing that
/// waits on an answer, by the id its answer will take. A decision standing
/// whose answer is given and not yet applied is the question of that
/// answer, its words the decision's (a-persons-decision-is-kept-by-the-tool-that-asks).
fn decision_questions(
    decisions: &[DecisionHeld],
    answers: &[AnswerGiven],
    applied: &dyn Fn(&AnswerGiven) -> bool,
) -> Vec<QuestionFacts> {
    let standing = |region: &str| decisions.iter().find(|decision| decision.region == region);
    let mut questions: Vec<QuestionFacts> = answers
        .iter()
        .map(|given| {
            let waiting = (!applied(given)).then(|| standing(&given.region)).flatten();
            QuestionFacts {
                key: given.id.clone(),
                stage: waiting.map(|decision| decision.state.clone()),
                words: waiting.map(decision_words),
                addressee: None,
                answer: Some(AnswerFacts {
                    words: given.answer.clone(),
                    by: Some(given.by.clone()),
                    at: rfc3339_of(given.at),
                }),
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
        questions.push(QuestionFacts {
            key: format!("{}#{n}", decision.region),
            stage: Some(decision.state.clone()),
            words: Some(decision_words(decision)),
            addressee: None,
            answer: None,
        });
    }
    questions
}

/// What the store holds of a place, as its held state gives it: its id,
/// its launch, its end where its work is over, each stage, each question,
/// a stop-short that needs an answer or a statechart decision, with the
/// answer flume took, and each end, by its key; none for a document that
/// names no trace (flume-host-brings-flumes-store-into-line-with-the-held-state).
pub fn facts_of_held(held: &HeldState) -> Option<PlaceFacts> {
    let trace = held.trace.as_ref()?;
    let place = &held.place;
    let launch = LaunchFacts {
        name: place.name.clone(),
        kind: kind_identity(place),
        repository: place.address.clone(),
        branch: place.branch.clone(),
        base: place.base.clone(),
        at: rfc3339_of(trace.from),
    };
    let mut facts = PlaceFacts::launched(&trace.trace, None, launch);
    facts.ended = ended_of_phase(&held.phase);
    facts.stages = held
        .stages
        .iter()
        .map(|stage| StageFacts {
            name: stage.name.clone(),
            state: stage.state.word().to_string(),
            starts: i64::from(stage.starts),
            since: stage.since.map(rfc3339_of),
        })
        .collect();
    let mut questions: Vec<QuestionFacts> =
        held.ends.iter().filter_map(stop_short_question).collect();
    if let Some(chart) = &held.chart {
        let applied = |given: &AnswerGiven| chart.state.applied.contains(&given.id);
        questions.extend(decision_questions(
            &chart.decisions,
            &chart.answers,
            &applied,
        ));
    }
    facts.questions = by_key(questions, |question| &question.key);
    facts.ends = by_key(held.ends.iter().map(end_facts).collect(), |end| &end.key);
    Some(facts)
}

/// `PlaceLaunched` of a place, as its joined held state gives its launch,
/// its lease none; none for a state with no trace
/// (each-leased-event-names-its-lease-and-each-act-runs-once).
pub fn launched_of(held: &HeldState) -> Option<Event> {
    facts_of_held(held).map(|facts| facts.launched_event())
}

/// `PlaceEnded` of a place, as its joined held state names it, with the
/// word `word`, `landed`, `dropped`, `done` or `refused`, the commit that
/// landed, and when flume read or took the end, its lease none; none for a
/// state with no trace.
pub fn ended_of(
    held: &HeldState,
    word: &str,
    commit: Option<&Revision>,
    at: Seconds,
) -> Option<Event> {
    let mut facts = facts_of_held(held)?;
    facts.ended = Some(EndedFacts {
        word: word.to_string(),
        commit: commit.map(|commit| commit.0.clone()),
        at: rfc3339_of(at),
    });
    facts.ended_event()
}

/// Each of `items` once by its key, the first of each, in order of the
/// keys, as the store keeps a place's questions and its ends.
fn by_key<T>(items: Vec<T>, key: impl Fn(&T) -> &String) -> Vec<T> {
    let mut kept: BTreeMap<String, T> = BTreeMap::new();
    for item in items {
        kept.entry(key(&item).clone()).or_insert(item);
    }
    kept.into_values().collect()
}

/// How far on a phase is: a place made, live, over, gone, then tidied.
fn phase_rank(phase: &Phase) -> u8 {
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
/// in an order the fold reads: for each place that both the store and the
/// held state give, the event of each of its stages, questions and ends
/// that differs. It makes no launch and no end, which the acts that make
/// them commit, and nothing for a place on one side only. Where nothing
/// differs there are none
/// (flume-host-brings-flumes-store-into-line-with-the-held-state).
pub fn events_between(
    store: &[PlaceFacts],
    held: &BTreeMap<String, PlaceFacts>,
) -> Vec<Vec<Event>> {
    store
        .iter()
        .filter_map(|stored| Some(facts_between(stored, held.get(&stored.id)?)))
        .filter(|events| !events.is_empty())
        .collect()
}

/// The event of each stage, question and end of `to` that `from`, the same
/// place, differs in, each named with the lease the store holds the place
/// under.
fn facts_between(from: &PlaceFacts, to: &PlaceFacts) -> Vec<Event> {
    let mut to = to.clone();
    to.lease.clone_from(&from.lease);
    let mut events = vec![];
    for (index, stage) in to.stages.iter().enumerate() {
        if from.stages.get(index) != Some(stage) {
            events.push(to.stage_event(index));
        }
    }
    for question in &to.questions {
        let held = from.questions.iter().find(|held| held.key == question.key);
        let asked = |held: &QuestionFacts| {
            (&held.stage, &held.words, &held.addressee)
                == (&question.stage, &question.words, &question.addressee)
        };
        if !held.is_some_and(asked) {
            events.push(to.asked_event(question));
        }
        if held.and_then(|held| held.answer.as_ref()) != question.answer.as_ref() {
            events.extend(to.answered_event(question));
        }
    }
    for end in &to.ends {
        if !from.ends.contains(end) {
            events.push(to.end_event(end));
        }
    }
    events
}

/// What status gives of a place, read for the store: the facts its
/// answer gives of the place, by its `store_id`, so a reader of `flume
/// status` and of the store can hold the two alike; none for a place
/// status gives no `store_id`. Status gives no time for most of them, so
/// those stay blank here and out of [`agreeing`]
/// (a-place-is-named-in-flumes-store-by-its-trace).
pub fn facts_of_status(status: &PlaceStatus) -> Option<PlaceFacts> {
    let id = status.store_id.as_ref()?;
    let launch = LaunchFacts {
        name: status.name.clone(),
        kind: status
            .identity
            .clone()
            .unwrap_or_else(|| status.kind.clone()),
        repository: status.address.clone(),
        branch: status.branch.clone(),
        base: status.base.clone(),
        at: String::new(),
    };
    let mut facts = PlaceFacts::launched(id, None, launch);
    facts.ended = ended_of_phase(&status.phase);
    facts.stages = status
        .stages
        .iter()
        .map(|stage| StageFacts {
            name: stage.name.clone(),
            state: stage.state.word().to_string(),
            starts: i64::from(stage.starts),
            since: None,
        })
        .collect();
    let mut questions: Vec<QuestionFacts> = status
        .ends
        .iter()
        .filter_map(|end| stop_short_question(&end.end))
        .collect();
    if let Some(chart) = &status.statechart {
        let answers: Vec<AnswerGiven> = chart
            .answers
            .iter()
            .map(|answer| answer.given.clone())
            .collect();
        let applied = |given: &AnswerGiven| {
            chart
                .answers
                .iter()
                .any(|answer| answer.given.id == given.id && answer.applied)
        };
        questions.extend(decision_questions(&chart.decisions, &answers, &applied));
    }
    facts.questions = by_key(questions, |question| &question.key);
    facts.ends = by_key(
        status.ends.iter().map(|end| end_facts(&end.end)).collect(),
        |end| &end.key,
    );
    Some(facts)
}

/// The facts of a place that status and the store hold alike: every fact
/// but its times, which status does not give
/// (a-place-is-named-in-flumes-store-by-its-trace).
pub fn agreeing(facts: &PlaceFacts) -> PlaceFacts {
    let mut facts = facts.clone();
    facts.launch.at.clear();
    if let Some(ended) = &mut facts.ended {
        ended.at.clear();
    }
    for stage in &mut facts.stages {
        stage.since = None;
    }
    for answer in facts
        .questions
        .iter_mut()
        .filter_map(|question| question.answer.as_mut())
    {
        answer.at.clear();
    }
    for end in &mut facts.ends {
        end.read_at.clear();
    }
    facts
}

/// One run bringing flume's store of a drive into line: each commit it
/// made, its events, and the words of each place whose commit the store
/// refused, each in order of the place's id.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Kept {
    pub committed: Vec<Vec<Event>>,
    pub refused: Vec<String>,
}

impl crate::Engine {
    /// Brings flume's store, the engine's drive, into line with the held
    /// state: every place's held state read joined through the store seam,
    /// those of the drive's store read for it, the store's places read,
    /// and the events of each place's stages, questions and ends between
    /// them committed, one commit for each place, in order of its id. A place whose commit the store refuses holds back no other: the
    /// run goes on past it, and the next run commits what this one did
    /// not. It answers each commit made and each refusal, or why the store
    /// cannot be read
    /// (flume-host-brings-flumes-store-into-line-with-the-held-state).
    pub fn keep_drive(&self) -> Result<Kept, String> {
        let drive = &*self.drive;
        let read = self.store.read_every();
        let held = held_places(
            read.iter()
                .filter(|read| store_id_of(drive_of(&read.state.place)) == drive.id())
                .filter_map(|read| Some((&read.state.phase, facts_of_held(&read.state)?))),
        );
        let store = drive
            .places()
            .map_err(|why| format!("flume's store {} cannot be read: {why}", drive.id()))?;
        let mut kept = Kept::default();
        for events in events_between(&store, &held) {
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
        Ok(kept)
    }
}

#[cfg(test)]
#[path = "tests/drive.rs"]
mod tests;
