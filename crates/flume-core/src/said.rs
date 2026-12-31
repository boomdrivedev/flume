//! What was said before in an elaboration, or in a place that a sent note
//! launches again: the words of each earlier launch, and each question with
//! its answer, as the store of the drive holds them. A place that goes on
//! with the same work gets them in its brief, on the computer that ran the
//! earlier place or on another one
//! (an-elaboration-stays-open-until-it-is-closed,
//! an-open-elaboration-stays-with-its-computer).
//!
//! A new agent of a talk in the same place, whose session does not go on,
//! gets what was said so far in its prompt.

use crate::deliveries::is_owed;
use crate::drive::stop_short_question;
use crate::message::{is_message_key, sent};
use crate::notes::proposed_words;
use crate::proposed::round_of;
use crate::talk_round::elaborates;
use crate::Engine;
use flume_seams::*;
use std::collections::BTreeMap;

/// What the part of a brief that flume adds begins with. An earlier brief is
/// read up to it, so no words come twice.
const BEFORE: &str = "What was said before under ";

/// The words that a launch itself gave, of a brief that flume may have added
/// to; none where it gave none.
pub(crate) fn launched_with(brief: &str) -> Option<&str> {
    if brief.starts_with(BEFORE) {
        return None;
    }
    let cut = brief.find(&format!("\n\n{BEFORE}"));
    Some(cut.map_or(brief, |at| &brief[..at]))
}

/// What the words of a talk so far begin with, in the prompt of a new agent.
const SO_FAR: &str = "Your talk began before you, in a session that does not go on here. This is what was said in it, in order. Do not ask again what has its answer:";

/// The `words` of `question`, then its answer, what was asked back, or that it
/// has none.
fn asked_words(words: &str, question: &QuestionFacts) -> String {
    let by = |by: &Option<String>| by.clone().unwrap_or_else(|| "the caller".into());
    let answer = match (&question.answer, &question.asked_back) {
        (Some(answer), _) => format!("{} answered: {}", by(&answer.by), answer.words),
        (None, Some(back)) => {
            format!(
                "{} asked back, and did not answer: {}",
                by(&back.by),
                back.words
            )
        }
        (None, None) => "It has no answer.".to_string(),
    };
    format!("It was asked: {words}\n{answer}")
}

impl Engine {
    /// What was said so far in the talk at `index` of `held`, for a new agent
    /// that does not go on with its session: each question of its agents with
    /// its answer, and each message that they confirmed, in order, then the
    /// versions that wait for the person. `given` is what the agent is given
    /// besides, and nothing of it comes twice. None for a stage that is no talk
    /// of an open elaboration, or that did not start before. It is read from
    /// the place's own state and the deliveries alone, so no start waits on a
    /// store of claims (an-elaboration-stays-open-until-it-is-closed).
    pub(crate) fn said_so_far(
        &self,
        held: &HeldState,
        index: usize,
        given: &str,
    ) -> Option<String> {
        let stage = &held.stages[index];
        if stage.start.is_none() || !elaborates(held, index) {
            return None;
        }
        let mut said: Vec<(String, String)> = vec![];
        for end in &held.ends {
            let own = matches!(&end.of, EndOf::Stage { stage: of, end, .. }
                if *of == stage.name && !end.is_flumes_own());
            let asked = stop_short_question(&held.place.id.to_string(), end).filter(|_| own);
            let Some(question) = asked.map(|asked| asked.facts) else {
                continue;
            };
            let Some(words) = &question.words else {
                continue;
            };
            let answer = question.answer.as_ref().map(|answer| &answer.words);
            let back = question.asked_back.as_ref().map(|back| &back.words);
            let comes = given.contains(words.as_str())
                && answer.or(back).is_none_or(|of| given.contains(of.as_str()));
            if !comes {
                said.push((question.asked_at.clone(), asked_words(words, &question)));
            }
        }
        if let Some(address) = Self::address_of(held) {
            // An earlier place of the same name had the same address.
            let from = held.trace.as_ref().map_or(0, |trace| trace.from);
            let owing = self.owing();
            let confirmed = owing.in_order().filter(|delivery| {
                is_message_key(&delivery.key)
                    && crate::amendments::of_message(&delivery.key).is_none()
                    && delivery.recorded_at >= from
                    && delivery.readers.contains(&address)
                    && !is_owed(delivery, &address)
            });
            for delivery in confirmed {
                let (from, words) = sent(&delivery.message);
                if !given.contains(&words) {
                    let from = from.unwrap_or_else(|| "The caller".into());
                    said.push((
                        rfc3339_of(delivery.recorded_at),
                        format!("{from} wrote: {words}"),
                    ));
                }
            }
        }
        said.sort_by(|one, other| one.0.cmp(&other.0));
        let mut said: Vec<String> = said.into_iter().map(|(_, words)| words).collect();
        let waits = self.versions_waiting(&held.place.id);
        if !waits.is_empty() {
            said.push(format!(
                "Proposed, and waiting for the person's answer: {}.",
                waits.join(", ")
            ));
        }
        (!said.is_empty()).then(|| format!("{SO_FAR}\n\n{}", said.join("\n\n")))
    }

    /// What was said under `origin` before now, as the drive `drive`'s store
    /// holds it; none where no place of it was launched. Or why the store
    /// cannot be read.
    pub(crate) fn said_before(&self, drive: &str, origin: &str) -> Result<Option<String>, String> {
        let store = self.drives.store(drive);
        let unread = |why: String| format!("flume's store {} cannot be read: {why}", store.id());
        // Each place of the origin with the words of its launch, which only
        // the event of its launch holds.
        let mut launched: BTreeMap<String, Option<String>> = BTreeMap::new();
        for numbered in store.launches(0).map_err(unread)? {
            let args = numbered.event.args();
            let named = |key: &str| args[key].as_str() == Some(origin);
            let of = numbered.event.place().filter(|place| {
                numbered.event.launch().is_some()
                    && (*place == origin || named("elaboration") || named("claims_origin"))
            });
            if let Some(place) = of {
                let brief = args["brief"]["text"].as_str();
                let words = brief.and_then(launched_with).map(str::to_string);
                launched.insert(place.to_string(), words);
            }
        }
        // The store's places hold one that no cloud confirmed yet too.
        let mut places = store.places().map_err(unread)?;
        places.retain(|place| {
            launched.contains_key(&place.id) || place.launch.elaboration.as_deref() == Some(origin)
        });
        places.sort_by(|one, other| one.launch.launched_at.cmp(&other.launch.launched_at));
        if places.is_empty() {
            return Ok(None);
        }
        let mut said = vec![];
        for place in &places {
            if let Some(Some(words)) = launched.get(&place.id) {
                let kind = place.launch.kind.as_str();
                let kind = kind.rsplit('/').next().unwrap_or(kind);
                let kind = kind.split('@').next().unwrap_or(kind);
                said.push(format!(
                    "{kind}--{} was launched with:\n{words}",
                    place.launch.name
                ));
            }
        }
        let mut questions: Vec<&QuestionFacts> =
            places.iter().flat_map(|place| &place.questions).collect();
        questions.sort_by(|one, other| one.asked_at.cmp(&other.asked_at));
        for question in questions {
            let Some(words) = &question.words else {
                continue;
            };
            said.push(asked_words(words, question));
        }
        Ok((!said.is_empty()).then(|| format!("{BEFORE}{origin}:\n\n{}", said.join("\n\n"))))
    }

    /// The brief of the place that `launch` makes in the elaboration
    /// `elaboration` of `repository`, on the drive `drive`: the launch's own words, then what
    /// was said before, then what was proposed, as the claim store that
    /// `claims` reads gives its last round. The launch's words alone where no
    /// place of the elaboration was launched before. Or why a read did not
    /// run, so no agent starts without it
    /// (a-prompt-is-filled-whole-and-never-sent-with-a-blank).
    pub(crate) fn brief_going_on(
        &self,
        launch: &Launch,
        elaboration: &str,
        repository: &str,
        drive: &str,
        claims: Option<&dyn ClaimStore>,
    ) -> Result<Option<String>, String> {
        let Some(said) = self.said_before(drive, elaboration)? else {
            return Ok(launch.brief.clone());
        };
        let round = claims
            .map(|claims| round_of(claims, repository, drive, elaboration, Some(elaboration)));
        if let Some(RoundRead::CouldNotRead { reason }) = &round {
            return Err(format!(
                "the claim store's round on {elaboration} could not be read: {reason}"
            ));
        }
        let proposed = round.map_or(vec![], |round| proposed_words(&round));
        let proposed = (!proposed.is_empty()).then(|| {
            format!(
                "The claim store's last round on {elaboration} gives:\n{}",
                proposed.join("\n")
            )
        });
        let parts = [launch.brief.clone(), Some(said), proposed];
        let parts: Vec<String> = parts.into_iter().flatten().collect();
        Ok(Some(parts.join("\n\n")))
    }
}
