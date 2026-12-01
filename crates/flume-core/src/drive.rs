//! flume's store for each drive its host serves, kept in line with the
//! held state (each-tool-keeps-its-own-store-for-each-drive): a place's id
//! in the store, the drive a place goes to, what the store holds of a
//! place, the events that take the store's places to the held state's, and
//! what status gives of a place read for the store.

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

/// A phase's word, why its work is over, the commit that landed, and the
/// time its phase holds.
fn phase_facts(phase: &Phase) -> (String, Option<String>, Option<String>, Option<String>) {
    let (word, over, at) = match phase {
        Phase::Making { .. } => ("making", None, None),
        Phase::Live => ("live", None, None),
        Phase::Over { over, .. } => ("over", Some(over), None),
        Phase::Gone { over, at } => ("gone", Some(over), *at),
        Phase::Tidied { over, at, .. } => ("tidied", Some(over), Some(*at)),
    };
    let commit = match over {
        Some(Over::Landed { commit }) => Some(commit.0.clone()),
        _ => None,
    };
    (
        word.to_string(),
        over.map(|over| over.word().to_string()),
        commit,
        at.map(rfc3339_of),
    )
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
/// the facts it was launched with, its phase, each stage, each question,
/// a stop-short that needs an answer or a statechart decision, with the
/// answer flume took, and each end, by its key; none for a document that
/// names no trace
/// (flume-host-brings-flumes-store-into-line-with-the-held-state).
pub fn facts_of_held(held: &HeldState) -> Option<PlaceFacts> {
    let id = store_id(held.trace.as_ref())?;
    let place = &held.place;
    let launch = LaunchFacts {
        name: place.name.clone(),
        kind: place.kind.name.clone(),
        version: i64::from(place.kind.version),
        identity: place
            .kind_from
            .as_ref()
            .map(|from| from.identity.spelled.clone()),
        repository: place.address.clone(),
        branch: place.branch.clone(),
        base: place.base.clone(),
        lands: place.kind.lands,
        stream: place.stream.name.clone(),
        mark: place.mark.clone(),
        stages: place
            .kind
            .stages
            .iter()
            .map(|stage| stage.name.clone())
            .collect(),
        launched_at: held.trace.as_ref().map(|trace| rfc3339_of(trace.from)),
    };
    let mut facts = PlaceFacts::launched(&id, None, launch);
    (facts.phase, facts.over, facts.commit, facts.phase_at) = phase_facts(&held.phase);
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

/// Each of `items` once by its key, the first of each, in order of the
/// keys, as the store keeps a place's questions and its ends.
fn by_key<T>(items: Vec<T>, key: impl Fn(&T) -> &String) -> Vec<T> {
    let mut kept: BTreeMap<String, T> = BTreeMap::new();
    for item in items {
        kept.entry(key(&item).clone()).or_insert(item);
    }
    kept.into_values().collect()
}

/// How far on a phase is, by its word: a place made, live, over, gone,
/// then tidied.
fn phase_rank(phase: &str) -> u8 {
    match phase {
        "making" => 0,
        "live" => 1,
        "over" => 2,
        "gone" => 3,
        "tidied" => 4,
        _ => 0,
    }
}

/// The held state's places by their ids: of two documents that name one
/// id, as a tidied place's does for a moment while its document moves to
/// `<location>@<at>`, the one whose phase is furthest on.
pub fn held_places(held: Vec<PlaceFacts>) -> BTreeMap<String, PlaceFacts> {
    let mut places: BTreeMap<String, PlaceFacts> = BTreeMap::new();
    for place in held {
        match places.get(&place.id) {
            Some(kept) if phase_rank(&kept.phase) >= phase_rank(&place.phase) => {}
            _ => {
                places.insert(place.id.clone(), place);
            }
        }
    }
    places
}

/// The events that take the store's places to the held state's, one list
/// for each place that differs, in order of its id, each in an order the
/// fold reads: for a place the store does not hold, `PlaceLaunched`, then
/// its phase, its stages, its questions, their answers and its ends; for a
/// place it holds, the event of each fact that differs; and for a place
/// whose document is gone, `PlaceRemoved` at `now`. The fold of the
/// store's events and these gives the held state's places, and where
/// nothing differs there are none
/// (flume-host-brings-flumes-store-into-line-with-the-held-state).
pub fn events_between(
    store: &[PlaceFacts],
    held: &BTreeMap<String, PlaceFacts>,
    now: Seconds,
) -> Vec<Vec<Event>> {
    let stored: BTreeMap<&str, &PlaceFacts> = store
        .iter()
        .map(|place| (place.id.as_str(), place))
        .collect();
    let mut ids: Vec<&str> = stored.keys().copied().collect();
    ids.extend(held.keys().map(String::as_str));
    ids.sort_unstable();
    ids.dedup();
    ids.into_iter()
        .map(|id| match (stored.get(id), held.get(id)) {
            (Some(stored), None) => vec![stored.removed_event(&rfc3339_of(now))],
            (Some(stored), Some(held)) if takes_back(stored, held) => {
                let mut events = vec![stored.removed_event(&rfc3339_of(now))];
                events.extend(launch_of(held));
                events
            }
            (Some(stored), Some(held)) => facts_between(stored, held),
            (None, Some(held)) => launch_of(held),
            (None, None) => vec![],
        })
        .filter(|events| !events.is_empty())
        .collect()
}

/// The events that make `held` in a store that lacks it: its launch, then
/// each fact its launch alone does not give.
fn launch_of(held: &PlaceFacts) -> Vec<Event> {
    let launched = held.launched_event();
    let made = Places::of([&launched])
        .get(&held.id)
        .cloned()
        .expect("a place's launch makes it");
    let mut events = vec![launched];
    events.extend(facts_between(&made, held));
    events
}

/// Whether the store holds of the place something its held state no
/// longer does, which no event takes back: a stage past its last, a
/// question or an end it lacks, or an answer to a question it holds
/// unanswered. The store then reads the place removed and made again.
fn takes_back(stored: &PlaceFacts, held: &PlaceFacts) -> bool {
    let question = |key: &str| held.questions.iter().find(|held| held.key == key);
    stored.stages.len() > held.stages.len()
        || stored.questions.iter().any(|stored| {
            question(&stored.key)
                .is_none_or(|held| stored.answer.is_some() && held.answer.is_none())
        })
        || stored
            .ends
            .iter()
            .any(|stored| !held.ends.iter().any(|end| end.key == stored.key))
}

/// The event of each fact of `to` that `from`, the same place, differs in.
fn facts_between(from: &PlaceFacts, to: &PlaceFacts) -> Vec<Event> {
    let mut events = vec![];
    if from.launch != to.launch || from.lease != to.lease {
        events.push(to.launched_event());
    }
    if (&from.phase, &from.over, &from.commit, &from.phase_at)
        != (&to.phase, &to.over, &to.commit, &to.phase_at)
    {
        events.push(to.phase_event());
    }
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
/// status gives no `store_id`. Status gives no time for most of them, nor
/// the kind's stages by name, so those stay empty here and out of
/// [`agreeing`] (a-place-is-named-in-flumes-store-by-its-trace).
pub fn facts_of_status(status: &PlaceStatus) -> Option<PlaceFacts> {
    let id = status.store_id.as_ref()?;
    let launch = LaunchFacts {
        name: status.name.clone(),
        kind: status.kind.clone(),
        version: i64::from(status.version),
        identity: status.identity.clone(),
        repository: status.address.clone(),
        branch: status.branch.clone(),
        base: status.base.clone(),
        lands: status.lands,
        stream: status.stream.name.clone(),
        mark: status.mark.clone(),
        stages: vec![],
        launched_at: None,
    };
    let mut facts = PlaceFacts::launched(id, None, launch);
    (facts.phase, facts.over, facts.commit, facts.phase_at) = phase_facts(&status.phase);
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
/// but its times and its kind's stages by name, which status does not
/// give (a-place-is-named-in-flumes-store-by-its-trace).
pub fn agreeing(facts: &PlaceFacts) -> PlaceFacts {
    let mut facts = facts.clone();
    facts.launch.stages.clear();
    facts.launch.launched_at = None;
    facts.phase_at = None;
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
    /// Brings flume's store of a drive into line with the held state: every
    /// place's held state read through the store seam, those of the
    /// drive's store read for it, the store's places read, and the events
    /// between them committed, one commit for each place, in order of its
    /// id. A place whose commit the store refuses holds back no other: the
    /// run goes on past it, and the next run commits what this one did
    /// not. It answers each commit made and each refusal, or why the store
    /// cannot be read
    /// (flume-host-brings-flumes-store-into-line-with-the-held-state).
    pub fn keep_drive(&self, drive: &dyn DriveStore) -> Result<Kept, String> {
        let held = held_places(
            self.store
                .read_every()
                .into_iter()
                .filter(|read| store_id_of(drive_of(&read.state.place)) == drive.id())
                .filter_map(|read| facts_of_held(&read.state))
                .collect(),
        );
        let store = drive
            .places()
            .map_err(|why| format!("flume's store {} cannot be read: {why}", drive.id()))?;
        let mut kept = Kept::default();
        for events in events_between(&store, &held, self.host.now()) {
            match drive.commit(&events) {
                Ok(()) => kept.committed.push(events),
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
