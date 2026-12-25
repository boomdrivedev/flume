//! What each request is held to before anything of it is decided or
//! written. One whose words hold a secret is refused here, so that the
//! secret reaches no store, no document and no log. An end is no request:
//! what an agent says as its stage ends is recorded as it said it
//! (each-event-of-a-place-holds-its-own-facts).

use crate::machine::words::{holds_secret, Known};
use crate::{Answer, Engine};

impl Engine {
    /// The refusal of the request `what` where one of `words` holds the
    /// secret of a start or a value shaped as a credential; none where each
    /// passes. It never repeats the value.
    pub(crate) fn refused_secret<'a>(
        &self,
        what: &str,
        words: impl IntoIterator<Item = &'a str>,
    ) -> Option<Answer> {
        let words: Vec<&str> = words
            .into_iter()
            .filter(|words| !words.is_empty())
            .collect();
        if words.is_empty() {
            return None;
        }
        let known = Known {
            secrets: self
                .every_held()
                .iter()
                .flat_map(|held| &held.stages)
                .filter_map(|stage| Some(stage.start.as_ref()?.secret.0.clone()))
                .collect(),
            ..Known::default()
        };
        words
            .iter()
            .any(|words| holds_secret(words, &known))
            .then(|| {
                Answer::refused(format!(
                    "the words of {what} hold a secret, or a value shaped as one: name where it is kept in place of the value; nothing was recorded"
                ))
            })
    }
}

#[cfg(test)]
#[path = "tests/requests.rs"]
mod tests;
