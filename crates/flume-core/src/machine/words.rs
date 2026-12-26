//! Words that come from a person, an agent or a tool, made fit for an
//! event: no path of the computer and no secret is in them. weir's one set
//! of patterns finds both, for the words that are cleaned here and for the
//! check that a store makes of each event before it takes one, so cleaned
//! words always pass that check
//! (each-event-of-a-place-holds-its-own-facts).

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use weir_words::{Folder, Held};

/// The most characters of words an event holds.
pub const MOST: usize = 8000;

/// The most characters of a name or an address that an event holds.
pub const MOST_OF_A_NAME: usize = 200;

/// Whether `name` is one that an event holds as it is: one line that opens
/// with no `/` and has 1 to [`MOST_OF_A_NAME`] characters.
pub fn fits_a_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('/')
        && !name.contains(['\r', '\n'])
        && name.chars().count() <= MOST_OF_A_NAME
}

/// Refuses `name`, which `what` gives, where no event could hold it.
pub fn name_fits(what: &str, name: &str) -> Result<(), String> {
    match fits_a_name(name) {
        true => Ok(()),
        false => Err(format!(
            "{what} is no name that flume's store holds: it is one line of 1 to {MOST_OF_A_NAME} characters that opens with no /"
        )),
    }
}

/// `stem` and `tail` as one name that an event holds, `stem` cut to fit.
pub(crate) fn name_of(stem: &str, tail: &str) -> String {
    let most = MOST_OF_A_NAME.saturating_sub(tail.chars().count());
    stem.chars().take(most).chain(tail.chars()).collect()
}

/// `name` as an event may hold it: itself where it fits, else its
/// fingerprint.
pub(crate) fn name(name: &str) -> String {
    match fits_a_name(name) {
        true => name.to_string(),
        false => super::materials::fingerprint(name),
    }
}

/// What stands for a secret in cleaned words.
const SECRET: &str = "<secret>";

/// The folders of a place that its words can name, and the secrets that
/// none may hold.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Known {
    pub place: Option<String>,
    pub repository: Option<String>,
    pub home: Option<String>,
    /// Each live start's secret.
    pub secrets: Vec<String>,
}

/// Words made fit for an event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cleaned {
    /// The words, with what stands for each path and secret, at most
    /// [`MOST`] characters.
    pub words: String,
    /// Whether the event's words are not all that was said, so that the
    /// whole text must be kept.
    pub differs: bool,
}

/// `words` with each path of the computer and each secret replaced, and cut
/// at [`MOST`] characters. No beginning of what weir cleaned holds a path or
/// a secret, so the cut words pass a store's check too.
pub fn clean(words: &str, known: &Known) -> Cleaned {
    let folders: Vec<(&str, Folder)> = [
        (&known.place, Folder::Place),
        (&known.repository, Folder::Repository),
        (&known.home, Folder::Home),
    ]
    .into_iter()
    .filter_map(|(folder, stands)| Some((folder.as_deref()?, stands)))
    .collect();
    let secrets: Vec<&str> = known.secrets.iter().map(String::as_str).collect();
    let known = weir_words::Known {
        folders: &folders,
        secrets: &secrets,
    };
    let mut clean = weir_words::clean(words, &known).words;
    if let Some((end, _)) = clean.char_indices().nth(MOST) {
        clean.truncate(end);
    }
    Cleaned {
        differs: clean != words,
        words: clean,
    }
}

/// `words` of flume's own that are of no one place, made fit for an event of
/// a drive's store, `home` the home folder of the host's user.
pub(crate) fn of_host(words: &str, home: Option<String>) -> String {
    let known = Known {
        home,
        ..Known::default()
    };
    clean(words, &known).words
}

/// Whether `words` hold one of `known`'s secrets, or a value shaped as a
/// credential.
pub fn holds_secret(words: &str, known: &Known) -> bool {
    named_secret(words, known).is_some() || shaped_as_secret(words)
}

/// Where `words` first hold one of `known`'s secrets, or a value shaped as a
/// credential: for one of a shape, the words around it that weir cleans as
/// one, less what weir keeps of them.
pub fn secret_in(words: &str, known: &Known) -> Option<(usize, usize)> {
    named_secret(words, known).or_else(|| shaped_secret(words))
}

fn named_secret(words: &str, known: &Known) -> Option<(usize, usize)> {
    known
        .secrets
        .iter()
        .filter(|secret| !secret.is_empty())
        .find_map(|secret| Some((words.find(secret.as_str())?, secret.len())))
        .map(|(at, length)| (at, at + length))
}

/// Whether `words` hold a value that weir finds to be a secret by its form.
fn shaped_as_secret(words: &str) -> bool {
    weir_words::holds(words, Held::Secret) || weir_words::holds(words, Held::MixedRun)
}

/// Where `words` first hold a value shaped as a credential. A form of one
/// that stands in words up to a white space stands in any longer part of
/// them, so each edge is searched for by halves.
fn shaped_secret(words: &str) -> Option<(usize, usize)> {
    let (starts, ends) = edges(words);
    let shaped = |start: usize, end: usize| shaped_as_secret(&words[start..end]);
    let first = ends.partition_point(|end| !shaped(0, *end));
    let end = *ends.get(first)?;
    let last = starts.partition_point(|start| *start < end && shaped(*start, end));
    let start = *starts.get(last.checked_sub(1)?)?;
    // A private key goes on over the words that weir cleans with it.
    let cleaned = |end: usize| weir_words::clean(&words[start..end], &weir_words::Known::default());
    let whole = cleaned(end).words;
    let held = ends[first..].partition_point(|end| cleaned(*end).words == whole);
    let end = ends[first + held.max(1) - 1];
    // What stands beside the secret in its own word is no part of it.
    let said = &words[start..end];
    let (before, after) = whole.split_once(SECRET).unwrap_or_default();
    match said
        .strip_prefix(before)
        .and_then(|rest| rest.strip_suffix(after))
    {
        Some(secret) => Some((start + before.len(), start + before.len() + secret.len())),
        None => Some((start, end)),
    }
}

/// Where each word of `words` starts, and where each ends.
fn edges(words: &str) -> (Vec<usize>, Vec<usize>) {
    let (mut starts, mut ends) = (vec![], vec![]);
    let mut apart = true;
    for (at, c) in words.char_indices() {
        match (apart, c.is_whitespace()) {
            (true, false) => starts.push(at),
            (false, true) => ends.push(at),
            _ => {}
        }
        apart = c.is_whitespace();
    }
    if !apart {
        ends.push(words.len());
    }
    (starts, ends)
}

/// The secrets of the starts of this computer's places, by the place's id in
/// the stores: flume host's one memory of them, which each store it opens
/// asks before it takes an event. It is filled before the write that makes a
/// start, and lets go of a place's as its starts end. No secret is printed
/// from it.
#[derive(Default)]
pub struct LiveSecrets(Mutex<BTreeMap<String, Vec<String>>>);

impl LiveSecrets {
    fn held(&self) -> MutexGuard<'_, BTreeMap<String, Vec<String>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Holds `secrets`, all that the starts of the place `id` have now, in
    /// place of those it held of it.
    pub fn hold(&self, id: &str, mut secrets: Vec<String>) {
        secrets.retain(|secret| !secret.is_empty());
        if secrets.is_empty() {
            self.held().remove(id);
        } else {
            self.held().insert(id.to_string(), secrets);
        }
    }

    /// Each secret held.
    pub(crate) fn every(&self) -> Vec<String> {
        self.held().values().flatten().cloned().collect()
    }

    /// Whether `words` hold one of the secrets, whatever stands beside it.
    pub fn any_in(&self, words: &str) -> bool {
        self.held()
            .values()
            .flatten()
            .any(|secret| words.contains(secret.as_str()))
    }
}

#[cfg(test)]
#[path = "../tests/words.rs"]
mod tests;
