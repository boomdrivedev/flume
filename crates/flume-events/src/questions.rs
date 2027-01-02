//! A question asked as a set of parts, and a person's answer to one, in the
//! one form that each tool's store and each page has
//! (a-question-has-one-form-in-each-store-and-on-each-page). What the form
//! itself cannot refuse is held here: of a set before it is asked, and of an
//! answer before anything is done of it. Each also reads as one text, for
//! whoever knows only the text.

use crate::{name_of, v1, v10, Refused};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use unicode_normalization::UnicodeNormalization;
use v10::Question;

/// What stands for the answer of a part that was shown and has none, and of
/// one that was never shown, since its `only_if` did not hold.
const LEFT_EMPTY: &str = "Left empty.";
const NOT_ASKED: &str = "Not asked.";

/// The words of a part's `answer` and of its `takes` that flume knows. The
/// form holds each as an open word, so a later one can come: flume refuses to
/// ask one that it does not know, and reads a set that holds one.
const ANSWERS: [&str; 5] = ["words", "one", "several", "number", "steps"];

/// The files that one answer holds at most, over all its parts.
const FILES: usize = 4;
const TAKES: [&str; 3] = ["email", "link", "date"];

/// How a person answers a part.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Words,
    One,
    Several,
    Number,
    Steps,
    /// A word that this flume does not know: the part is answered in words,
    /// and its options are there to read and not to pick.
    Unknown,
}

fn kind(part: &Question) -> Kind {
    match part.answer.as_ref().map(|word| word.as_str()) {
        None | Some("words") => Kind::Words,
        Some("one") => Kind::One,
        Some("several") => Kind::Several,
        Some("number") => Kind::Number,
        Some("steps") => Kind::Steps,
        Some(_) => Kind::Unknown,
    }
}

/// The parts that an agent asks at once, as `QuestionAsked` of version 10
/// holds them.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(transparent)]
pub struct QuestionSet(v10::Set);

/// What a person gave for each part of a set, by the part's id, or by its
/// place from 1 where the set's parts have none.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Answers(v10::Answers);

/// Two are the same where their JSON is. No number of either is one that
/// JSON cannot hold.
macro_rules! same_json {
    ($name:ident) => {
        impl PartialEq for $name {
            fn eq(&self, other: &$name) -> bool {
                json!(self) == json!(other)
            }
        }

        impl Eq for $name {}
    };
}
same_json!(QuestionSet);
same_json!(Answers);

/// `text` as a person sees it: each letter in its one form, NFC, and each run
/// of white space one space, with none at either end. A letter's case, a mark
/// and a word stay as they are.
pub fn as_seen(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    words.join(" ").nfc().collect()
}

/// Each text that `value` holds, [`as_seen`].
fn all_as_seen(value: &mut Value) {
    match value {
        Value::String(text) => *text = as_seen(text),
        Value::Array(each) => each.iter_mut().for_each(all_as_seen),
        Value::Object(fields) => fields.values_mut().for_each(all_as_seen),
        _ => {}
    }
}

impl From<&v10::Set> for QuestionSet {
    fn from(set: &v10::Set) -> QuestionSet {
        QuestionSet(set.clone())
    }
}

impl From<&QuestionSet> for v10::Set {
    fn from(set: &QuestionSet) -> v10::Set {
        set.0.clone()
    }
}

impl From<&v10::Answers> for Answers {
    fn from(answers: &v10::Answers) -> Answers {
        Answers(answers.clone())
    }
}

impl From<&Answers> for v10::Answers {
    fn from(answers: &Answers) -> v10::Answers {
        answers.0.clone()
    }
}

/// Version 1 has no steps and no files: an answer with them is a
/// `v10.MoveMade` alone.
impl From<&v1::Answers> for Answers {
    fn from(answers: &v1::Answers) -> Answers {
        let each = answers.iter().map(|(part, gave)| {
            let options = gave.options.iter().map(|id| v10::PartId(id.0.clone()));
            let gave = v10::Answer {
                options: options.collect(),
                number: gave.number,
                words: gave.words.clone(),
                steps: vec![],
                failed: None,
                files: vec![],
            };
            (part.clone(), gave)
        });
        Answers(v10::Answers(each.collect()))
    }
}

impl QuestionSet {
    /// The set that `text`, a JSON object in the form, gives. Or each thing
    /// to mend in it, by its place, in words that repeat no value but an id
    /// of the set.
    pub fn read(text: &str) -> Result<QuestionSet, String> {
        let value: Value = serde_json::from_str(text)
            .map_err(|why| format!("the set of questions is not JSON: {why}"))?;
        let mend = |faults: Vec<String>| {
            format!(
                "the set of questions cannot be asked, and nothing was recorded; mend it and ask again: {}",
                faults.join("; ")
            )
        };
        let faults = out_of_form(&value);
        if !faults.is_empty() {
            return Err(mend(faults));
        }
        let set: QuestionSet =
            serde_json::from_value(value).map_err(|why| mend(vec![why.to_string()]))?;
        match set.faults() {
            faults if faults.is_empty() => Ok(set),
            faults => Err(mend(faults)),
        }
    }

    fn parts(&self) -> &[Question] {
        &self.0.questions
    }

    /// The key that part `at` is answered under.
    fn key(&self, at: usize) -> String {
        match &self.parts()[at].id {
            Some(id) => id.0.clone(),
            None => (at + 1).to_string(),
        }
    }

    fn part(&self, key: &str) -> Option<(usize, &Question)> {
        let at = (0..self.parts().len()).find(|at| self.key(*at) == key)?;
        Some((at, &self.parts()[at]))
    }

    /// The question that this set asks again, by its id: the one that a
    /// person asked something back on.
    pub fn follows(&self) -> Option<&str> {
        self.0.follows.as_deref()
    }

    /// What the person asked back about that question, each with what the
    /// agent says to it.
    pub fn replies(&self) -> impl Iterator<Item = (&str, &str)> {
        let replies = self.0.replies.iter();
        replies.map(|reply| (reply.asked.0.as_str(), reply.words.0.as_str()))
    }

    /// Whether `other` asks the same as this set: each text reads the same
    /// ([`as_seen`]), and each part has the same options, in any order. Every
    /// other difference makes another question, one of an id among them, which
    /// an answer names.
    pub fn asks_the_same(&self, other: &QuestionSet) -> bool {
        self.seen() == other.seen()
    }

    /// The set as [`QuestionSet::asks_the_same`] compares it.
    fn seen(&self) -> Value {
        let mut seen = json!(self);
        all_as_seen(&mut seen);
        let parts = seen["questions"].as_array_mut().into_iter().flatten();
        for options in parts.filter_map(|part| part.get_mut("options")?.as_array_mut()) {
            options.sort_by_key(Value::to_string);
        }
        seen
    }

    /// What the form cannot refuse of the set.
    fn faults(&self) -> Vec<String> {
        let mut faults = vec![];
        if self.0.replies.is_empty() != self.0.follows.is_none() {
            faults.push(
                "`replies` and `follows` stand together: `follows` is the id of the question that the person asked back on, and `replies` what you say to each thing they asked".into(),
            );
        }
        let ids: Vec<&String> = self
            .parts()
            .iter()
            .flat_map(|of| &of.id)
            .map(|id| &id.0)
            .collect();
        if !ids.is_empty() && ids.len() < self.parts().len() {
            faults.push(
                "some questions have an `id` and some have none: give each one, or none".into(),
            );
        }
        for id in twice(ids) {
            faults.push(format!(
                "two questions have the id `{id}`: give each its own"
            ));
        }
        for (at, part) in self.parts().iter().enumerate() {
            let named = format!("the question {}", self.named(at));
            faults.extend(
                unknown(part)
                    .into_iter()
                    .chain(misplaced(part))
                    .chain(unbounded(part))
                    .chain(unnamed(part))
                    .map(|fault| format!("{named} {fault}")),
            );
            if let Some(fault) = self.waits_on_none(at) {
                faults.push(format!("{named} {fault}"));
            }
        }
        faults
    }

    /// How a refusal names part `at`: by its id, or its place.
    fn named(&self, at: usize) -> String {
        match &self.parts()[at].id {
            Some(id) => format!("`{}`", id.0),
            None => (at + 1).to_string(),
        }
    }

    /// Why the `only_if` of part `at` can never hold.
    fn waits_on_none(&self, at: usize) -> Option<String> {
        let only_if = self.parts()[at].only_if.as_ref()?;
        let (question, option) = (&only_if.question.0, &only_if.option.0);
        let other = self
            .parts()
            .iter()
            .position(|of| of.id.as_ref().is_some_and(|id| id.0 == *question));
        let Some(other) = other else {
            return Some(format!(
                "has an `only_if` that names the question `{question}`, which the set has not"
            ));
        };
        if !self.parts()[other]
            .options
            .iter()
            .any(|of| of.id.0 == *option)
        {
            return Some(format!(
                "has an `only_if` that names the option `{option}`, which the question `{question}` has not"
            ));
        }
        // Each part on the way waits on one other at most, so a way longer
        // than the set goes round.
        let mut on = Some(other);
        for _ in 0..self.parts().len() {
            on = self.parts()[on?]
                .only_if
                .as_ref()
                .and_then(|of| self.part(&of.question.0))
                .map(|(at, _)| at);
        }
        on.map(|_| "has an `only_if` that waits on itself, so nobody is ever asked it".to_string())
    }

    /// The set as one text: each part with what can be picked and what its
    /// answer takes. A set of one part in words is that part's text.
    pub fn text(&self) -> String {
        let several = self.parts().len() > 1;
        let mut lines: Vec<String> = self
            .replies()
            .map(|(asked, words)| format!("You asked: {} {words}", sentence(asked)))
            .collect();
        for (at, part) in self.parts().iter().enumerate() {
            let number = if several {
                format!("{}. ", at + 1)
            } else {
                String::new()
            };
            let mut line = format!("{number}{}", part.text);
            for note in self.notes(part) {
                line.push_str(&format!(" ({note})"));
            }
            lines.push(line);
            for option in &part.options {
                let stakes = option.stakes.as_ref();
                let stakes = stakes.map(|of| format!(" ({})", of.words.0));
                lines.push(format!(
                    "- {}: {}{}",
                    option.label.0,
                    option.detail.0,
                    stakes.unwrap_or_default()
                ));
            }
            for (at, step) in part.steps.iter().enumerate() {
                let command = step.command.as_ref().map(|of| format!(" `{of}`"));
                let link = step.link.as_ref().map(|of| format!(" {of}"));
                lines.push(format!(
                    "- Step {}: {}{}{}",
                    at + 1,
                    step.text.0,
                    command.unwrap_or_default(),
                    link.unwrap_or_default()
                ));
            }
            for taken in &part.suggestions {
                lines.push(format!(
                    "- Suggested: {} (from {})",
                    taken.text.0, taken.from.0
                ));
            }
            if let Some(draft) = &part.draft {
                lines.push(format!("Draft: {}", draft.0));
            }
            if let Some(advice) = &part.advice {
                let label = label_of(part, &advice.option.0);
                lines.push(format!("Advice: {} {}", sentence(&label), advice.why.0));
            }
        }
        if let Some(view) = &self.0.view {
            lines.push(format!("See {view}."));
        }
        lines.join("\n")
    }

    /// What a part's answer takes beside its text, and when it is asked.
    fn notes(&self, part: &Question) -> Vec<String> {
        let mut notes = vec![];
        let bounds = match (part.least, part.most) {
            (Some(least), Some(most)) if least == most => Some(least.to_string()),
            (Some(least), Some(most)) => Some(format!("{least} to {most}")),
            (Some(least), None) => Some(format!("{least} or more")),
            (None, Some(most)) => Some(format!("{most} at most")),
            (None, None) => None,
        };
        match kind(part) {
            Kind::One => notes.push("pick one".into()),
            Kind::Several => notes.push(match bounds {
                Some(bounds) => format!("pick {bounds}"),
                None => "pick one or more".into(),
            }),
            Kind::Number => {
                let unit = part.unit.as_ref().map(|unit| format!(" of {}", unit.0));
                let bounds = bounds.map(|bounds| format!(", {bounds}"));
                notes.push(format!(
                    "a number{}{}",
                    unit.unwrap_or_default(),
                    bounds.unwrap_or_default()
                ));
            }
            Kind::Steps => {
                notes.push("do each step, and say which are done or which did not work".into())
            }
            Kind::Words | Kind::Unknown => {}
        }
        match part.takes.as_deref() {
            Some("email") => notes.push("an email address".into()),
            Some("link") => notes.push("a link".into()),
            Some("date") => notes.push("a date".into()),
            Some(_) | None => {}
        }
        if part.optional == Some(true) {
            notes.push("can stay empty".into());
        }
        let on = part.only_if.as_ref();
        if let Some((on, (at, other))) = on.and_then(|on| Some((on, self.part(&on.question.0)?))) {
            let label = label_of(other, &on.option.0);
            notes.push(format!("only with “{label}” in {}", at + 1));
        }
        notes
    }

    /// Holds `answers` to the set, before anything is done of them. Or each
    /// thing that keeps them from being its answer.
    pub fn takes(&self, answers: &Answers) -> Result<(), String> {
        let mut faults = vec![];
        for key in answers.0.keys() {
            if self.part(key).is_none() {
                faults.push(format!("the set has no question `{key}`"));
            }
        }
        for (at, part) in self.parts().iter().enumerate() {
            let key = self.key(at);
            let gave = answers.gave(&key);
            let asked = self.asks(at, answers);
            let fault = match gave {
                None if answers.0.contains_key(&key) => Some(
                    "has an answer that holds nothing: pick an option, set a number, name a step, write words or give a file, or leave it out"
                        .to_string(),
                ),
                None if asked == Some(true) && part.optional != Some(true) => {
                    Some("must be answered, and has no answer".to_string())
                }
                None => None,
                Some(_) if asked == Some(false) => Some(
                    "is asked only with an option that is not picked, and has an answer".into(),
                ),
                Some(gave) => misfit(part, gave),
            };
            if let Some(fault) = fault {
                faults.push(format!("the question `{key}` {fault}"));
            }
        }
        let files = answers
            .0
            .values()
            .map(|gave| gave.files.len())
            .sum::<usize>();
        if files > FILES {
            faults.push(format!("it has {files} files, and takes {FILES} at most"));
        }
        match faults.is_empty() {
            true => Ok(()),
            false => Err(format!(
                "the answer does not fit the question, so it was not taken: {}",
                faults.join("; ")
            )),
        }
    }

    /// Holds what a person `picked` till they asked back to the set: each part
    /// that it names, for itself. It is no answer, so nothing must be there
    /// yet. Or each thing that is none of the set's.
    pub fn holds(&self, picked: &Answers) -> Result<(), String> {
        let mut faults = vec![];
        for (key, of) in picked.0.iter() {
            let fault = match (self.part(key), picked.gave(key)) {
                (None, _) => Some("is none of the set's".to_string()),
                (Some(_), None) => Some("is named, and nothing is picked in it".to_string()),
                (Some((_, part)), Some(_)) => misfit(part, of),
            };
            if let Some(fault) = fault {
                faults.push(format!("the question `{key}` {fault}"));
            }
        }
        match faults.is_empty() {
            true => Ok(()),
            false => Err(format!(
                "what was picked does not fit the question, so nobody was asked back: {}",
                faults.join("; ")
            )),
        }
    }

    /// Whether `answers` have part `at` asked: it waits on no option, or on
    /// one that is picked of a part that is asked itself. None where it waits
    /// on an option of a part that is asked and whose `answer` flume does not
    /// know: nobody can pick that option, so the part is shown, and can be
    /// answered or not. Once a part shown so has the option picked that
    /// another waits on, that other is asked.
    fn asks(&self, at: usize, answers: &Answers) -> Option<bool> {
        let mut at = at;
        let mut open = false;
        for step in 0..=self.parts().len() {
            let Some(on) = &self.parts()[at].only_if else {
                return (!open).then_some(true);
            };
            let Some((other, part)) = self.part(&on.question.0) else {
                return Some(false);
            };
            let unknown = kind(part) == Kind::Unknown;
            let picked = answers
                .gave(&on.question.0)
                .is_some_and(|gave| gave.options.iter().any(|id| id.0 == on.option.0));
            if !unknown && !picked {
                return Some(false);
            }
            open |= unknown && step == 0;
            at = other;
        }
        Some(false)
    }

    /// `answers` as one text: each part in the set's order, its question and
    /// then what was picked by its label, the number with its unit and the
    /// person's own words as they stand. A part with no answer is named too,
    /// as left empty or as not asked, so that whoever asked never takes it
    /// for one that was lost.
    pub fn answer_text(&self, answers: &Answers) -> String {
        let lines: Vec<String> = self
            .parts()
            .iter()
            .enumerate()
            .map(|(at, part)| {
                let said = match answers.gave(&self.key(at)) {
                    Some(gave) => said(part, gave),
                    None if self.asks(at, answers) == Some(false) => NOT_ASKED.to_string(),
                    None => LEFT_EMPTY.to_string(),
                };
                format!("{} {said}", part.text)
            })
            .collect();
        lines.join("\n")
    }
}

impl Answers {
    /// An answer that gives nothing for any part.
    pub fn none() -> Answers {
        Answers(v10::Answers(std::collections::BTreeMap::new()))
    }

    /// What was given for the part `key`; none for an entry that holds
    /// nothing, or only white space.
    fn gave(&self, key: &str) -> Option<&v10::Answer> {
        let worded = |of: &v10::Answer| of.words.as_ref().is_some_and(|of| !of.trim().is_empty());
        self.0.get(key).filter(|of| {
            !of.options.is_empty()
                || of.number.is_some()
                || !of.steps.is_empty()
                || of.failed.is_some()
                || !of.files.is_empty()
                || worded(of)
        })
    }

    /// The words given for each part that has any, with its key.
    pub fn words(&self) -> impl Iterator<Item = (&str, &str)> {
        let gave = self.0 .0.iter();
        gave.filter_map(|(part, gave)| Some((part.as_str(), gave.words.as_deref()?)))
    }

    /// The answers with the person's own words of each part as `fit` gives
    /// them, and with none where it gives an empty text, which the form
    /// refuses.
    #[must_use]
    pub fn with_words(&self, fit: impl Fn(&str) -> String) -> Answers {
        let mut answers = self.clone();
        for gave in answers.0 .0.values_mut() {
            let words = gave.words.as_deref().map(&fit);
            gave.words = words.filter(|words| !words.is_empty());
        }
        let kept = answers.clone();
        answers.0 .0.retain(|part, _| kept.gave(part).is_some());
        answers
    }
}

/// Each of `ids` that stands more than once, once.
fn twice<'a>(ids: impl IntoIterator<Item = &'a String>) -> BTreeSet<&'a String> {
    let mut seen = BTreeSet::new();
    ids.into_iter().filter(|id| !seen.insert(*id)).collect()
}

/// Each word of `part` that flume does not know, with those that it does:
/// no reader would take the answer as its writer means it.
fn unknown(part: &Question) -> Vec<String> {
    let words = [
        (
            "answer",
            part.answer.as_ref().map(|word| word.as_str()),
            &ANSWERS[..],
        ),
        ("takes", part.takes.as_deref(), &TAKES[..]),
    ];
    words
        .into_iter()
        .filter_map(|(field, word, known)| {
            let word = word.filter(|word| !known.contains(word))?;
            let known = known.join("`, `");
            Some(format!(
                "has `{field}` as `{word}`, which is none of `{known}`"
            ))
        })
        .collect()
}

fn picks(part: &Question) -> bool {
    matches!(kind(part), Kind::One | Kind::Several)
}

/// Each field of `part` that its `answer` does not take, and the options
/// that one to pick from lacks.
fn misplaced(part: &Question) -> Vec<String> {
    // What a kind that flume does not know takes is not known either.
    if kind(part) == Kind::Unknown {
        return vec![];
    }
    let number = kind(part) == Kind::Number;
    let several = kind(part) == Kind::Several;
    let words = kind(part) == Kind::Words;
    let steps = kind(part) == Kind::Steps;
    let bounded = number || several;
    let fields = [
        (
            "options",
            !part.options.is_empty(),
            picks(part),
            "`one` or `several`",
        ),
        (
            "advice",
            part.advice.is_some(),
            picks(part),
            "`one` or `several`",
        ),
        (
            "least",
            part.least.is_some(),
            bounded,
            "`several` or `number`",
        ),
        (
            "most",
            part.most.is_some(),
            bounded,
            "`several` or `number`",
        ),
        ("steps", !part.steps.is_empty(), steps, "`steps`"),
        ("takes", part.takes.is_some(), words, "`words`"),
        ("long", part.long.is_some(), words, "`words`"),
        ("draft", part.draft.is_some(), words, "`words`"),
        (
            "suggestions",
            !part.suggestions.is_empty(),
            words,
            "`words`",
        ),
        ("unit", part.unit.is_some(), number, "`number`"),
        ("start", part.start.is_some(), number, "`number`"),
        ("writes", !part.writes.is_empty(), number, "`number`"),
    ];
    let mut faults: Vec<String> = fields
        .into_iter()
        .filter(|(_, given, fits, _)| *given && !fits)
        .map(|(field, _, _, of)| format!("has `{field}`, which only an `answer` of {of} takes"))
        .collect();
    if picks(part) && part.options.is_empty() {
        faults.push("has no `options` to pick from: give them, or ask it in `words`".into());
    }
    if steps && part.steps.is_empty() {
        faults.push("has no `steps` to do: give them, or ask it in `words`".into());
    }
    faults
}

/// The bounds of `part` that no answer fits.
fn unbounded(part: &Question) -> Vec<String> {
    let mut faults = vec![];
    let (least, most) = (part.least, part.most);
    if let (Some(least), Some(most)) = (least, most) {
        if least > most {
            faults.push(format!(
                "has a `least` of {least} above its `most` of {most}"
            ));
        }
    }
    if kind(part) == Kind::Several {
        let whole = |of: Option<f64>| of.is_none_or(|of| of >= 0.0 && of.fract() == 0.0);
        if !whole(least) || !whole(most) {
            faults.push("has a `least` or a `most` that is no count of options".into());
        }
        if most.is_some_and(|most| most < 1.0) {
            faults.push("has a `most` that lets nothing be picked".into());
        }
        if least.is_some_and(|least| least > count(part.options.len())) {
            faults.push("has a `least` above the count of its options".into());
        }
    }
    if let Some(start) = part.start {
        if !within(part, start) {
            faults.push(format!(
                "has a `start` of {start} outside its `least` and `most`"
            ));
        }
    }
    faults
}

/// The options of `part` that share an id, and an advice that names none.
fn unnamed(part: &Question) -> Vec<String> {
    let ids = part.options.iter().map(|option| &option.id.0);
    let mut faults: Vec<String> = twice(ids)
        .into_iter()
        .map(|id| format!("has two options with the id `{id}`: give each its own"))
        .collect();
    let steps = twice(part.steps.iter().map(|step| &step.id.0));
    faults.extend(
        steps
            .into_iter()
            .map(|id| format!("has two steps with the id `{id}`: give each its own")),
    );
    if let Some(advice) = part.advice.as_ref().filter(|_| picks(part)) {
        let option = &advice.option.0;
        if !part.options.iter().any(|of| of.id.0 == *option) {
            faults.push(format!(
                "has an `advice` that names the option `{option}`, which it has not"
            ));
        }
    }
    faults
}

/// Why `gave` is no answer of `part`. Own words alone answer any part.
fn misfit(part: &Question, gave: &v10::Answer) -> Option<String> {
    if let Some(number) = gave.number {
        if kind(part) != Kind::Number {
            return Some("takes no number, and has one".into());
        }
        if !within(part, number) {
            return Some(format!("has the number {number}, outside {}", limits(part)));
        }
    }
    if let Some(fault) = mistaken(part, gave) {
        return Some(fault);
    }
    if gave.options.is_empty() {
        return None;
    }
    if !picks(part) {
        return Some("takes no option, and one is picked".into());
    }
    let ids: Vec<&String> = gave.options.iter().map(|id| &id.0).collect();
    for id in &ids {
        if !part.options.iter().any(|option| option.id.0 == **id) {
            return Some(format!("has no option `{id}`"));
        }
    }
    if let Some(id) = twice(ids.iter().copied()).first() {
        return Some(format!("has the option `{id}` picked twice"));
    }
    let picked = ids.len();
    match kind(part) {
        Kind::One if picked > 1 => Some(format!("takes one option, and {picked} are picked")),
        Kind::Several if !within(part, count(picked)) => Some(format!(
            "has {picked} options picked, outside {}",
            limits(part)
        )),
        _ => None,
    }
}

/// Why the steps of `gave` are none of `part`'s.
fn mistaken(part: &Question, gave: &v10::Answer) -> Option<String> {
    let done: Vec<&String> = gave.steps.iter().map(|id| &id.0).collect();
    let failed = gave.failed.as_ref().map(|id| &id.0);
    if done.is_empty() && failed.is_none() {
        return None;
    }
    if kind(part) != Kind::Steps {
        return Some("takes no step, and names one".into());
    }
    let named = done.iter().copied().chain(failed);
    for id in named {
        if !part.steps.iter().any(|step| step.id.0 == *id) {
            return Some(format!("has no step `{id}`"));
        }
    }
    if let Some(id) = twice(done.iter().copied()).first() {
        return Some(format!("has the step `{id}` done twice"));
    }
    let failed = failed?;
    if done.contains(&failed) {
        return Some(format!("has the step `{failed}` both done and failed"));
    }
    let worded = gave.words.as_ref().is_some_and(|of| !of.trim().is_empty());
    (!worded)
        .then(|| format!("has the step `{failed}` failed, and no words that say what happened"))
}

fn within(part: &Question, number: f64) -> bool {
    part.least.is_none_or(|least| number >= least) && part.most.is_none_or(|most| number <= most)
}

fn limits(part: &Question) -> String {
    match (part.least, part.most) {
        (Some(least), Some(most)) => format!("its limits of {least} to {most}"),
        (Some(least), None) => format!("its limit of {least} or more"),
        (None, Some(most)) => format!("its limit of {most} at most"),
        (None, None) => "its limits".into(),
    }
}

/// A count of options as the form's numbers are.
fn count(of: usize) -> f64 {
    u32::try_from(of).map_or(f64::MAX, f64::from)
}

/// The label of the option `id` of `part`, or the id where it has none.
fn label_of(part: &Question, id: &str) -> String {
    let option = part.options.iter().find(|option| option.id.0 == id);
    option.map_or(id, |option| &option.label.0).to_string()
}

/// `words` ended as a sentence is.
fn sentence(words: &str) -> String {
    match words.ends_with(['.', '!', '?', '…']) {
        true => words.to_string(),
        false => format!("{words}."),
    }
}

/// What `gave` says of `part`.
fn said(part: &Question, gave: &v10::Answer) -> String {
    let labels: Vec<String> = gave
        .options
        .iter()
        .map(|id| label_of(part, &id.0))
        .collect();
    let number = gave.number.map(|number| match &part.unit {
        Some(unit) => format!("{number} {}", unit.0),
        None => number.to_string(),
    });
    let stepped = !gave.steps.is_empty() || gave.failed.is_some();
    let steps = part.steps.iter().filter(|_| stepped).map(|step| {
        let how = if gave.failed.as_ref().is_some_and(|id| id.0 == step.id.0) {
            "did not work"
        } else if gave.steps.iter().any(|id| id.0 == step.id.0) {
            "done"
        } else {
            "not done"
        };
        format!("\n- {how}: {}", step.text.0)
    });
    let steps: String = steps.collect();
    let files = gave.files.iter().map(|file| {
        format!(
            "\n- the file {} ({}, {} bytes, SHA-256 {})",
            file.name, file.type_, file.size, file.sha256
        )
    });
    let files: String = files.collect();
    let said = [
        (!labels.is_empty()).then(|| sentence(&labels.join(", "))),
        number.as_deref().map(sentence),
        gave.words.clone(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ");
    format!("{said}{steps}{files}")
}

/// Each place of `value` that is not of the form, with what the form asks
/// there. The form is the one that `QuestionAsked` of version 10 holds a set
/// to, so the set is held to it within such an event.
fn out_of_form(value: &Value) -> Vec<String> {
    const FIELD: &str = "/question_set";
    let asked = json!({
        "place_id": "0af7651916cd43dd8448eb211c80319c",
        "launch_id": null,
        "lease_number": null,
        "question_id": "019b5404-0011-7a3c-9e21-4f0d6b7c8a91",
        "question_key": "code/1/ended-short",
        "stage": "code",
        "region_state": null,
        "question_text": null,
        "addressee": null,
        "allowed_moves": [],
        "question_set": value,
        "cause": "019b5400-0001-7a3c-9e21-4f0d6b7c8a91",
        "at": "2026-01-01T00:00:00Z",
    });
    match crate::check(name_of::<v10::QuestionAsked>(), &asked) {
        Ok(()) => vec![],
        Err(Refused::Failed { failures, .. }) => failures
            .iter()
            .map(|failure| {
                let at = failure.at.strip_prefix(FIELD).unwrap_or(&failure.at);
                let word = value.pointer(at).and_then(Value::as_str);
                asked_there(at, &failure.keyword, word)
            })
            .collect(),
        Err(other) => vec![other.to_string()],
    }
}

/// What the form asks at the JSON Pointer `at`, where the keyword `keyword`
/// of it fails. An `answer` or a `takes` is named by the `word` given, where
/// it is a short one.
fn asked_there(at: &str, keyword: &str, word: Option<&str>) -> String {
    let named: Vec<&str> = at
        .split('/')
        .filter(|part| !part.is_empty() && part.parse::<usize>().is_err())
        .collect();
    let what = match named.last().copied() {
        None => "a set is an object with `questions`, `view` where there is one, and `replies` with `follows` where it asks a question again",
        Some("questions") => "a question has a `text`, and of `id`, `shows`, `answer` (`words`, `one`, `several`, `number` or `steps`), `optional`, `options`, `steps`, `least`, `most`, `takes`, `long`, `draft`, `suggestions`, `unit`, `start`, `only_if`, `writes` and `advice` those that it needs",
        Some("options") => "an option has an `id`, a `label` and a `detail`, `shows` where an artifact shows it, `stakes` where a press spends money, can't be undone or is public, and `writes` where it says what the design book then holds",
        Some("steps") => "a step has an `id` and a `text`, and a `link` that begins with `https://` or a `command` of one line",
        Some("stakes") => "`stakes` have a `kind` (`spends`, `permanent` or `public`) and `words`",
        Some("replies") => "a reply has `asked`, what the person asked back, and `words`, what you say to it",
        Some("advice") => "an advice has an `option` and a `why`",
        Some("only_if") => "an `only_if` has a `question` and an `option`",
        Some("suggestions") => "a suggestion has a `text` and a `from`",
        Some("writes") => "each of `writes` has a `claim`, a `paragraph` from 1 and its `words`, and a `context` where the claim does not exist yet",
        Some("id" | "option" | "question") => "an id is words in lower case joined by hyphens, 64 characters at most",
        Some("answer") => "an `answer` is `words`, `one`, `several`, `number` or `steps`",
        Some("takes") => "a `takes` is `email`, `link` or `date`",
        Some("least" | "most" | "start") => "it is a number",
        Some("optional" | "long") => "it is true or false",
        Some("claim" | "context") => "it is a name in lower case joined by hyphens",
        Some("paragraph") => "it is a whole number from 1",
        Some(_) => "it is text that is not empty",
    };
    let short = |word: &&str| {
        word.len() <= 64
            && word
                .chars()
                .all(|c| c.is_alphanumeric() || "_- ".contains(c))
    };
    let listed = matches!(named.last(), Some(&("answer" | "takes")));
    let word = word.filter(|_| listed).filter(short);
    let what = match word {
        Some(word) => format!("{what}, and `{word}` is none of them"),
        None => what.to_string(),
    };
    let at = if at.is_empty() { "the set" } else { at };
    format!("{at} is not of the form (`{keyword}`): {what}")
}
