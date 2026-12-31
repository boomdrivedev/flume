//! What was said before in an elaboration, or in a place that a sent note
//! launches again: the words of each earlier launch, and each question with
//! its answer, as the store of the drive holds them. A place that goes on
//! with the same work gets them in its brief, on the computer that ran the
//! earlier place or on another one
//! (an-elaboration-stays-open-until-it-is-closed,
//! an-open-elaboration-stays-with-its-computer).

use crate::notes::proposed_words;
use crate::proposed::round_of;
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

impl Engine {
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
            said.push(format!("It was asked: {words}\n{answer}"));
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
