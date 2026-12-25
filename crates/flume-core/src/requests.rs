//! What each request is held to before anything of it is decided or
//! written. One whose words hold a secret is refused here, so that the
//! secret reaches no store, no document and no log. An end is no request:
//! what an agent says as its stage ends is recorded as it said it
//! (each-event-of-a-place-holds-its-own-facts).

use crate::machine::words::{secret_in, Known};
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
        words.iter().find_map(|words| {
            let (from, to) = secret_in(words, &known)?;
            let line = words[..from].matches('\n').count() + 1;
            let length = words[from..to].chars().count();
            Some(Answer::refused(format!(
                "the words of {what} hold a secret, or a value shaped as one, in line {line}, {length} characters long: name where it is kept in place of the value; nothing was recorded"
            )))
        })
    }
}

#[cfg(test)]
#[path = "tests/requests.rs"]
mod tests;
