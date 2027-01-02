//! Words that come from a person, an agent or a tool, made fit for an
//! event: no path of the computer and no secret is in them. weir's one set
//! of patterns finds both, for the words that are cleaned here and for the
//! check that a store makes of each event before it takes one, so cleaned
//! words always pass that check
//! (each-event-of-a-place-holds-its-own-facts).

pub use flume_seams::limits::Known;
use flume_seams::limits::{sure_secret, CheckName, KeptWords, Name};
use flume_seams::QuestionSet;
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use weir_words::Held;

/// `name` of a tool's as an event holds it ([`Name::told`]).
pub(crate) fn name(name: &str) -> String {
    Name::told(name).to_string()
}

/// A check as a blocked branch names it ([`CheckName::told`]).
pub fn check_name(check: &str) -> String {
    CheckName::told(check).as_str().to_string()
}

/// What stands for a secret in cleaned words.
const SECRET: &str = "<secret>";

/// Words made fit for an event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cleaned {
    /// The words, with what stands for each path and secret, and with how
    /// much was left out where they are longer than an event holds.
    pub words: String,
    /// Whether the event's words are not all that was said, so that the
    /// whole text must be kept.
    pub differs: bool,
}

/// `words` as an event holds them ([`KeptWords::of`]), none where they are
/// empty.
pub fn clean(words: &str, known: &Known) -> Cleaned {
    held(KeptWords::of(words, known))
}

/// The `words` of a member's signed answer, as an event holds them
/// ([`KeptWords::given`]), none where they are empty.
pub(crate) fn given(words: &str, known: &Known) -> Cleaned {
    held(KeptWords::given(words, known))
}

fn held(kept: Option<KeptWords>) -> Cleaned {
    Cleaned {
        words: kept
            .as_ref()
            .map_or(String::new(), |kept| kept.shown().as_str().to_string()),
        differs: kept.is_some_and(|kept| kept.file().is_some()),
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
/// credential, whichever stands first: for one of a shape, the words around
/// it that weir cleans as one, less what weir keeps of them.
pub fn secret_in(words: &str, known: &Known) -> Option<(usize, usize)> {
    first_secret(words, known, &shaped_as_secret)
}

/// Where the words of a person first hold a sure secret ([`sure_secret`]), and
/// none where a run in them only looks like one: what a person signed or typed
/// is never refused for a likeness.
pub(crate) fn sure_secret_in(words: &str, known: &Known) -> Option<(usize, usize)> {
    let sure = |words: &str| sure_secret(words, &Known::default());
    first_secret(words, known, &sure)
}

/// Where `words` first hold one of `known`'s secrets or a value that `is` one
/// of a credential; the known one where both start there.
fn first_secret(words: &str, known: &Known, is: &dyn Fn(&str) -> bool) -> Option<(usize, usize)> {
    [named_secret(words, known), shaped_secret(words, is)]
        .into_iter()
        .flatten()
        .min_by_key(|(start, _)| *start)
}

/// The JSON Pointer of the first text within `value`, itself at `at`, that is
/// `unfit`.
fn text_at(at: &str, value: &serde_json::Value, unfit: &dyn Fn(&str) -> bool) -> Option<String> {
    use serde_json::Value::{Array, Object, String as Text};
    match value {
        Text(text) => unfit(text).then(|| at.to_string()),
        Array(items) => items
            .iter()
            .enumerate()
            .find_map(|(n, item)| text_at(&format!("{at}/{n}"), item, unfit)),
        Object(fields) => fields
            .iter()
            .find_map(|(key, field)| text_at(&format!("{at}/{key}"), field, unfit)),
        _ => None,
    }
}

/// Why no event may hold `set`, a question of a place of which `known` is
/// known: the first text of it with a path of the computer or a secret, by its
/// place and never by its value; none where each may be held. A set is never
/// cleaned, since it stands as it was asked.
pub fn unsayable(set: &QuestionSet, known: &Known) -> Option<String> {
    let folders = [&known.place, &known.repository, &known.home];
    let own: Vec<&str> = folders
        .into_iter()
        .flatten()
        .chain(&known.secrets)
        .map(String::as_str)
        .filter(|own| !own.is_empty())
        .collect();
    let unfit =
        |text: &str| weir_words::find(text).is_some() || own.iter().any(|own| text.contains(own));
    let at = text_at("", &serde_json::json!(set), &unfit)?;
    Some(format!(
        "the set of questions cannot be asked, and nothing was recorded: {at} holds a path of this computer or what looks like a secret; name a file from the repository's root, and a secret by where it is kept, and ask again"
    ))
}

/// `words` that no member signed with each secret hidden, as [`hiding`] hides
/// them, and all else as it was said, each path among it: for this computer's
/// own log and status, never for an event, which holds [`clean`]'s.
pub(crate) fn without_secrets(words: &str, known: &Known) -> String {
    hiding(words, known, &[]).words
}

/// Words as a reader is shown them, and whether a secret was hidden in them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Shown {
    pub words: String,
    pub hidden: bool,
    /// Each run that is hidden, by its place in the words.
    cuts: Vec<(usize, usize)>,
    /// Whether the words are hidden whole.
    whole: bool,
}

impl Shown {
    /// Where the run `at` of the words stands in what is shown, a secret at
    /// either edge of it with it; none where the words are hidden whole.
    pub fn place(&self, at: (usize, usize)) -> Option<(usize, usize)> {
        let moved = |of: usize, end: bool| {
            let (mut shown, mut from) = (0, 0);
            for (start, stop) in &self.cuts {
                if of <= *start {
                    break;
                }
                shown += start - from;
                if of < *stop {
                    return shown + if end { SECRET.len() } else { 0 };
                }
                shown += SECRET.len();
                from = *stop;
            }
            shown + of - from
        };
        (!self.whole).then(|| (moved(at.0, false), moved(at.1, true)))
    }
}

/// Each run of `words` that `is` one of a credential.
fn shaped_secrets(words: &str, is: &dyn Fn(&str) -> bool) -> Vec<(usize, usize)> {
    let (mut found, mut from) = (vec![], 0);
    while let Some((start, end)) = shaped_secret(&words[from..], is).filter(|(s, e)| s < e) {
        found.push((from + start, from + end));
        from += end;
    }
    found
}

/// `words` with each secret hidden, and all else byte for byte as it stands:
/// one of `known`'s, a sure one and, outside the runs `signed` that a member
/// signed, a run that only looks like one. A member was asked about such a
/// run before they signed, and let it through
/// (boom-keeps-written-words-whole-and-refuses-a-secret-before-a-key-signs,
/// no-tool-repeats-a-secret-or-a-private-name). Words in which a secret would
/// still be found are hidden whole.
pub(crate) fn hiding(words: &str, known: &Known, signed: &[(usize, usize)]) -> Shown {
    let sure = |words: &str| sure_secret(words, &Known::default());
    let found_in = |words: &str, signed: &[(usize, usize)]| {
        let mut found = shaped_secrets(words, &shaped_as_secret);
        found.retain(|(start, end)| !signed.iter().any(|of| of.0 <= *start && *end <= of.1));
        found.extend(shaped_secrets(words, &sure));
        found
    };
    let named = known.secrets.iter().filter(|secret| !secret.is_empty());
    let mut found: Vec<(usize, usize)> = named
        .flat_map(|secret| words.match_indices(secret.as_str()))
        .map(|(at, secret)| (at, at + secret.len()))
        .collect();
    found.extend(found_in(words, signed));
    found.sort_unstable();
    // One that begins within the last is hidden with it.
    let mut cuts: Vec<(usize, usize)> = vec![];
    for (start, end) in found {
        match cuts.last_mut() {
            Some(last) if start < last.1 => last.1 = last.1.max(end),
            _ => cuts.push((start, end)),
        }
    }
    let (mut shown, mut at) = (String::new(), 0);
    for (start, end) in &cuts {
        shown.push_str(&words[at..*start]);
        shown.push_str(SECRET);
        at = *end;
    }
    shown.push_str(&words[at..]);
    let mut shown = Shown {
        hidden: !cuts.is_empty(),
        words: shown,
        cuts,
        whole: false,
    };
    let signed: Vec<_> = signed.iter().filter_map(|at| shown.place(*at)).collect();
    if !found_in(&shown.words, &signed).is_empty() || named_secret(&shown.words, known).is_some() {
        shown.words = SECRET.to_string();
        shown.whole = true;
        shown.hidden = true;
    }
    shown
}

/// Where `words` first hold one of `known`'s secrets, the longest of those
/// that start there.
fn named_secret(words: &str, known: &Known) -> Option<(usize, usize)> {
    known
        .secrets
        .iter()
        .filter(|secret| !secret.is_empty())
        .filter_map(|secret| Some((words.find(secret.as_str())?, secret.len())))
        .min_by_key(|(at, length)| (*at, std::cmp::Reverse(*length)))
        .map(|(at, length)| (at, at + length))
}

/// Whether `words` hold a value that weir finds to be a secret by its form.
fn shaped_as_secret(words: &str) -> bool {
    weir_words::holds(words, Held::Secret) || weir_words::holds(words, Held::MixedRun)
}

/// Where `words` first hold a value that `is` one of a credential. A form of one
/// that stands in words up to a white space stands in any longer part of
/// them, so each edge is searched for by halves.
fn shaped_secret(words: &str, is: &dyn Fn(&str) -> bool) -> Option<(usize, usize)> {
    let (starts, ends) = edges(words);
    let shaped = |start: usize, end: usize| is(&words[start..end]);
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
