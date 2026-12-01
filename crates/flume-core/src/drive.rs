//! flume's store for each drive its host serves, kept in line with the
//! held state (each-tool-keeps-its-own-store-for-each-drive): a place's id
//! in the store, the drive a place goes to, what the store holds of a
//! place, the events that take the store's places to the held state's, and
//! what status gives of a place read for the store.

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
/// its document names, or, for a document that names no trace, the first
/// 32 hexadecimal digits of the SHA-256 of its document's id
/// (a-place-is-named-in-flumes-store-by-its-trace).
pub fn store_id(document: &PlaceId, trace: Option<&TraceHeld>) -> String {
    match trace {
        Some(trace) => trace.trace.clone(),
        None => {
            use sha2::{Digest, Sha256};
            Sha256::digest(document.0.as_bytes())
                .iter()
                .take(16)
                .map(|byte| format!("{byte:02x}"))
                .collect()
        }
    }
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
/// answer flume took, and each end, by its key
/// (the-cloud-learns-flumes-status-from-flumes-store).
pub fn facts_of_held(held: &HeldState) -> PlaceFacts {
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
    let mut facts = PlaceFacts::launched(&store_id(&place.id, held.trace.as_ref()), None, launch);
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
    facts.questions = held.ends.iter().filter_map(stop_short_question).collect();
    if let Some(chart) = &held.chart {
        let applied = |given: &AnswerGiven| chart.state.applied.contains(&given.id);
        facts.questions.extend(decision_questions(
            &chart.decisions,
            &chart.answers,
            &applied,
        ));
    }
    facts.ends = unique_ends(held.ends.iter().map(end_facts));
    facts
}

/// Each end once by its key, in the order first recorded.
fn unique_ends(ends: impl Iterator<Item = EndFacts>) -> Vec<EndFacts> {
    let mut seen = BTreeMap::new();
    let mut unique = vec![];
    for end in ends {
        if seen.insert(end.key.clone(), ()).is_none() {
            unique.push(end);
        }
    }
    unique
}

#[cfg(test)]
#[path = "tests/drive.rs"]
mod tests;
