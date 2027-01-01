//! What each request is held to before anything of it is decided or
//! written. One whose words hold a sure secret is refused here, so that the
//! secret reaches no store, no document and no log, and one whose words only
//! look like they hold one is taken, but for an answer to a decision from a
//! command line, which no member signed: a person's words are refused before
//! they are taken or handed on as they are, and never changed. An end is no
//! request: what an agent says as its stage ends is recorded as it said it
//! (each-event-of-a-place-holds-its-own-facts).

use crate::machine::words::{secret_in, sure_secret_in, Known};
use crate::{Answer, Engine};
use flume_seams::{Answers, MoveFacts};

/// Where words first hold a secret, by one look for it.
type Find = fn(&str, &Known) -> Option<(usize, usize)>;

impl Engine {
    /// The refusal of the request `what` where one of `words` holds the
    /// secret of a start or a value of a known form of a secret; none where
    /// each passes. It never repeats the value.
    pub(crate) fn refused_secret<'a>(
        &self,
        what: &str,
        words: impl IntoIterator<Item = &'a str>,
    ) -> Option<Answer> {
        let words = words.into_iter().map(|words| (what, words));
        let why = self.secret_among(words, sure_secret_in)?;
        Some(Answer::refused(format!("{why}; nothing was recorded")))
    }

    /// As [`Engine::refused_secret`], also where a run of `words` only looks
    /// like a secret: for an answer that no member signed.
    pub(crate) fn refused_likeness(&self, what: &str, words: &str) -> Option<Answer> {
        if let Some(refused) = self.refused_secret(what, [words]) {
            return Some(refused);
        }
        let why = self.secret_among([(what, words)], secret_in)?;
        let why = why.replacen("hold a secret", "hold what looks like a secret", 1);
        Some(Answer::refused(format!("{why}; nothing was recorded")))
    }

    /// Why the member's move `made` is not taken where words that they signed
    /// hold a sure secret: the part that holds it, the line and the length,
    /// and that the question stands open.
    pub(crate) fn move_with_secret(&self, made: &MoveFacts) -> Option<String> {
        let what = match made.r#move.as_str() {
            "ask" => "what was asked back",
            _ => "the answer",
        };
        let parts = |given: &Option<Answers>| -> Vec<(String, String)> {
            let words = given.iter().flat_map(Answers::words);
            words
                .map(|(part, words)| (format!("the part `{part}`"), words.to_string()))
                .collect()
        };
        let own = made.words.iter().map(|words| (what.into(), words.clone()));
        let said = made.said.iter().enumerate();
        let said = said.map(|(n, said)| (format!("the new words {}", n + 1), said.words.clone()));
        let every: Vec<(String, String)> = own
            .chain(parts(&made.answers))
            .chain(parts(&made.picked))
            .chain(said)
            .collect();
        let every = every.iter().map(|(what, words)| (&**what, &**words));
        let why = self.secret_among(every, sure_secret_in)?;
        Some(format!(
            "{why}; nothing of the move was taken, and the question still takes an answer"
        ))
    }

    /// As [`Engine::refused_secret`], for what a person had `picked` as they
    /// asked back on a question.
    pub(crate) fn picked_secret(&self, picked: &Answers) -> Option<Answer> {
        let words = picked.words().map(|(_, words)| words);
        self.refused_secret("what was picked", words)
    }

    /// Which of `words`, each with what it is, first holds a secret as `find`
    /// finds one, in which line and how long the secret is.
    fn secret_among<'a>(
        &self,
        words: impl IntoIterator<Item = (&'a str, &'a str)>,
        find: Find,
    ) -> Option<String> {
        let words: Vec<(&str, &str)> = words
            .into_iter()
            .filter(|(_, words)| !words.is_empty())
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
        words.iter().find_map(|(what, words)| {
            let (from, to) = find(words, &known)?;
            let line = words[..from].matches('\n').count() + 1;
            let length = words[from..to].chars().count();
            Some(format!(
                "the words of {what} hold a secret in line {line}, {length} characters long: name where it is kept in place of the value"
            ))
        })
    }
}

#[cfg(test)]
#[path = "tests/requests.rs"]
mod tests;
