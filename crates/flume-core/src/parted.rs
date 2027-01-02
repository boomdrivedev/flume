//! A text made of parts, each with where it came from. A part is a place in
//! the text, never a copy of its source.

use flume_seams::{HeldState, PartHeld, PromptKind};

/// flume's own words.
pub(crate) const FLUME: &str = "flume";
/// The words that a start was given: a caller's, or what it is sent back with.
pub(crate) const WORDS: &str = "words";
/// The text of the place's kind, whose version goes with it.
pub(crate) const KIND: &str = "kind";
/// An answer to an agent's question.
pub(crate) const ANSWER: &str = "answer";
/// A message at the address of the place's agent.
pub(crate) const MESSAGE: &str = "message";
/// An amendment of the unit, whose id is its version.
pub(crate) const AMENDMENT: &str = "amendment";

/// A text, and the parts that stand in it, in their order. What stands in no
/// part joins two.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Parted {
    pub text: String,
    pub parts: Vec<PartHeld>,
}

impl Parted {
    /// `text`, whole from `source`.
    pub fn of(source: &str, version: Option<&str>, text: impl Into<String>) -> Parted {
        let text = text.into();
        let part = PartHeld {
            of: PromptKind::Prompt,
            source: source.to_string(),
            version: version.map(str::to_string),
            at: (0, text.len()),
        };
        let parts = match text.is_empty() {
            true => vec![],
            false => vec![part],
        };
        Parted { text, parts }
    }

    /// Words of flume's own.
    pub fn flumes(text: impl Into<String>) -> Parted {
        Parted::of(FLUME, None, text)
    }

    /// Puts `next` after it. Two parts of one source that touch are one.
    pub fn push(&mut self, next: Parted) {
        let from = self.text.len();
        self.text.push_str(&next.text);
        for mut part in next.parts {
            part.at = (part.at.0 + from, part.at.1 + from);
            match self.parts.last_mut() {
                Some(last)
                    if last.at.1 == part.at.0
                        && (&last.source, &last.version) == (&part.source, &part.version) =>
                {
                    last.at.1 = part.at.1;
                }
                _ => self.parts.push(part),
            }
        }
    }

    /// Puts `next` after it, one blank line between them.
    pub fn then(&mut self, next: Parted) {
        self.text.push_str("\n\n");
        self.push(next);
    }

    /// `pieces` in their order, `between` each two; none where there is none.
    pub fn joined(pieces: impl IntoIterator<Item = Parted>, between: &str) -> Option<Parted> {
        pieces.into_iter().reduce(|mut first, next| {
            first.text.push_str(between);
            first.push(next);
            first
        })
    }

    /// Its parts as those of the prompt `of`.
    pub fn parts_of(&self, of: PromptKind) -> Vec<PartHeld> {
        let parts = self.parts.iter().cloned();
        parts.map(|part| PartHeld { of, ..part }).collect()
    }
}

/// `words`, which a start of `held` is given, each answer in them to a
/// question of the place's agents a part of its own.
pub(crate) fn given_words(held: &HeldState, words: &str) -> Parted {
    let taken = held.ends.iter().filter_map(|end| end.answer.as_ref());
    let taken = taken.map(|answer| answer.words.as_str());
    let claimed = held.ends.iter().filter_map(|end| end.claim.as_ref());
    let claimed = claimed.filter_map(|claim| claim.words.as_deref());
    split(words, taken.chain(claimed))
}

/// `words` with each of `answers` that stands in them as an answer does: all
/// of them, or under what says that it is one.
fn split<'a>(words: &str, answers: impl Iterator<Item = &'a str>) -> Parted {
    let mut found: Vec<(usize, usize)> = vec![];
    for answer in answers.filter(|answer| !answer.trim().is_empty()) {
        if answer == words {
            return Parted::of(ANSWER, None, words);
        }
        for before in ["The answer: ", "They ask:\n\n"] {
            let said = format!("{before}{answer}");
            for (at, _) in words.match_indices(&said) {
                let (start, end) = (at + before.len(), at + said.len());
                let rest = &words[end..];
                if rest.is_empty() || rest.starts_with("\n\n") {
                    found.push((start, end));
                }
            }
        }
    }
    // The longest of those that start at one place.
    found.sort_by_key(|(start, end)| (*start, std::cmp::Reverse(*end)));
    let (mut parted, mut at) = (Parted::default(), 0);
    for (start, end) in found {
        if start < at {
            continue;
        }
        parted.push(Parted::of(WORDS, None, &words[at..start]));
        parted.push(Parted::of(ANSWER, None, &words[start..end]));
        at = end;
    }
    parted.push(Parted::of(WORDS, None, &words[at..]));
    parted
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each part's source, its version and the text at its place.
    fn read(of: &Parted) -> Vec<(&str, Option<&str>, &str)> {
        let parts = of.parts.iter();
        parts
            .map(|part| {
                let text = &of.text[part.at.0..part.at.1];
                (part.source.as_str(), part.version.as_deref(), text)
            })
            .collect()
    }

    #[test]
    fn a_part_is_a_place_in_the_text() {
        let mut text = Parted::of(KIND, Some("3"), "Mend ");
        text.push(Parted::of(KIND, Some("3"), "one.\n"));
        text.then(Parted::of("brief", None, "Tëst it."));
        text.push(Parted::of(WORDS, None, ""));
        text.then(Parted::flumes("Stop short so."));
        assert_eq!(text.text, "Mend one.\n\n\nTëst it.\n\nStop short so.");
        assert_eq!(
            read(&text),
            [
                (KIND, Some("3"), "Mend one.\n"),
                ("brief", None, "Tëst it."),
                (FLUME, None, "Stop short so."),
            ]
        );
        assert_eq!(Parted::joined([], "\n"), None);
    }

    #[test]
    fn an_answer_in_the_words_is_a_part() {
        let split = |words: &str, answers: &[&str]| {
            let parted = split(words, answers.iter().copied());
            assert_eq!(parted.text, words);
            let read = read(&parted);
            read.iter()
                .map(|(source, _, text)| (source.to_string(), text.to_string()))
                .collect::<Vec<_>>()
        };
        let part = |source: &str, text: &str| (source.to_string(), text.to_string());
        let words = "The question: yes or no?\n\nThe answer: yes\n\nGo on.";
        assert_eq!(
            split(words, &["yes", "no"]),
            [
                part(WORDS, "The question: yes or no?\n\nThe answer: "),
                part(ANSWER, "yes"),
                part(WORDS, "\n\nGo on."),
            ]
        );
        assert_eq!(split("yes", &["yes"]), [part(ANSWER, "yes")]);
        assert_eq!(split("say yes", &["yes"]), [part(WORDS, "say yes")]);
    }
}
