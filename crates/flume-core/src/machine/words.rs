//! Words that come from a person, an agent or a tool, made fit for an
//! event: no host path and no secret is in them. One pattern finds both,
//! for the words that are cleaned and for the writer's check of each event,
//! so cleaned words always pass the writer
//! (each-event-of-a-place-holds-its-own-facts).

use crate::shaped_as_credential;

/// The most characters of words an event holds.
pub const MOST: usize = 8000;

/// What stands for a place's folder, its clone's and the home folder, and
/// is followed by the rest of the path.
const PLACE: &str = "<place>";
const REPOSITORY: &str = "<repository>";
const HOME: &str = "<home>";
/// What stands for any other host path, and for a secret.
const PATH: &str = "<path>";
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

/// `words` with each host path and each secret replaced, and cut at
/// [`MOST`] characters.
pub fn clean(words: &str, known: &Known) -> Cleaned {
    let mut clean = without_paths(&without_secrets(words, known), known);
    // What a replacement joined can itself be shaped as one. Each round
    // takes at least one more out, and words that none can clean go whole.
    for _ in 0..4 {
        if !holds_secret(&clean, known) && path_in(&clean).is_none() {
            break;
        }
        clean = without_paths(&without_secrets(&clean, known), known);
    }
    if let Some((end, _)) = clean.char_indices().nth(MOST) {
        clean.truncate(end);
    }
    if holds_secret(&clean, known) || path_in(&clean).is_some() {
        clean = SECRET.to_string();
    }
    Cleaned {
        differs: clean != words,
        words: clean,
    }
}

/// Whether `words` hold one of `known`'s secrets, or a value shaped as a
/// credential.
pub fn holds_secret(words: &str, known: &Known) -> bool {
    secrets(known).any(|secret| words.contains(secret)) || shaped_as_credential("", words)
}

/// Whether `words` are or hold a host path: an absolute one, one from `~`,
/// or a `file:` address.
pub fn holds_path(words: &str) -> bool {
    path_in(words).is_some()
}

fn secrets(known: &Known) -> impl Iterator<Item = &str> {
    known
        .secrets
        .iter()
        .map(String::as_str)
        .filter(|secret| !secret.is_empty())
}

fn without_secrets(words: &str, known: &Known) -> String {
    let mut clean = words.to_string();
    for secret in secrets(known) {
        clean = clean.replace(secret, SECRET);
    }
    while let Some(from) = clean.find("-----BEGIN") {
        let rest = &clean[from..];
        if !rest.contains("PRIVATE KEY-----") {
            break;
        }
        let end = rest.find("-----END").map_or(rest.len(), |at| {
            let closing = &rest[at + "-----END".len()..];
            closing
                .find("-----")
                .map_or(rest.len(), |dashes| at + "-----END".len() + dashes + 5)
        });
        clean.replace_range(from..from + end, SECRET);
    }
    // Each run of a token's characters and the dots of a web token.
    let of_a_run = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.');
    let mut out = String::with_capacity(clean.len());
    let mut rest = clean.as_str();
    while let Some(at) = rest.find(of_a_run) {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let end = rest.find(|c| !of_a_run(c)).unwrap_or(rest.len());
        let run = &rest[..end];
        out.push_str(if shaped_as_credential("", run) {
            SECRET
        } else {
            run
        });
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

fn without_paths(words: &str, known: &Known) -> String {
    // The longest folder first, since one can stand in another.
    let mut folders: Vec<(&str, &str)> = [
        (&known.place, PLACE),
        (&known.repository, REPOSITORY),
        (&known.home, HOME),
    ]
    .into_iter()
    .filter_map(|(folder, stands)| Some((folder.as_deref()?.trim_end_matches('/'), stands)))
    .filter(|(folder, _)| folder.len() > 1)
    .collect();
    folders.sort_by_key(|(folder, _)| std::cmp::Reverse(folder.len()));

    let mut out = String::with_capacity(words.len());
    let mut from = 0;
    while let Some((start, end)) = path_from(words, from) {
        out.push_str(&words[from..start]);
        let path = &words[start..];
        let known = folders.iter().find(|(folder, _)| {
            path.strip_prefix(folder)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('/') || ends_a_path(rest))
        });
        from = match known {
            Some((folder, stands)) => {
                out.push_str(stands);
                start + folder.len()
            }
            None if path.starts_with("~/") => {
                out.push_str(HOME);
                start + 1
            }
            None => {
                out.push_str(PATH);
                end
            }
        };
        // The rest of a known folder's path stays, and is no path itself.
        if from < end {
            out.push_str(&words[from..end]);
            from = end;
        }
    }
    out.push_str(&words[from..]);
    out
}

/// The first host path of `words`, where it starts and ends.
fn path_in(words: &str) -> Option<(usize, usize)> {
    path_from(words, 0)
}

/// The first host path of `words` at `from` or after it. What stands for a
/// folder is part of none.
fn path_from(words: &str, from: usize) -> Option<(usize, usize)> {
    words[from..]
        .char_indices()
        .map(|(at, _)| from + at)
        .find(|at| starts_a_path(words, *at))
        .map(|start| {
            // The colon of a `file:` address is part of it.
            let opening = if words[start..].starts_with(['/', '~']) {
                1
            } else {
                5
            };
            let end = words[start..]
                .char_indices()
                .skip(opening)
                .find(|(at, _)| ends_a_path(&words[start + at..]))
                .map_or(words.len(), |(at, _)| start + at);
            (start, end)
        })
}

/// Whether `rest` opens with what no path goes on past.
fn ends_a_path(rest: &str) -> bool {
    rest.starts_with(|c: char| {
        c.is_whitespace()
            || c.is_control()
            || matches!(
                c,
                '"' | '\''
                    | '`'
                    | ','
                    | ';'
                    | ':'
                    | '('
                    | ')'
                    | '['
                    | ']'
                    | '{'
                    | '}'
                    | '<'
                    | '>'
                    | '|'
            )
    })
}

/// Whether a host path starts at `at` of `words`: an absolute one, whose
/// `/` opens a word and is followed by a name, one from `~` or from
/// `~<user>`, or a `file:` address.
fn starts_a_path(words: &str, at: usize) -> bool {
    let (before, rest) = words.split_at(at);
    let opens_a_word = before.chars().next_back().is_none_or(|c| {
        !(c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | '~' | '/' | '*' | '%' | '@' | '$'))
    });
    if !opens_a_word {
        return false;
    }
    let named = |rest: &str| {
        rest.trim_start_matches('/')
            .starts_with(|c: char| !c.is_whitespace() && !ends_a_path(&c.to_string()))
    };
    if let Some(rest) = rest.strip_prefix('/') {
        let stands = [PLACE, REPOSITORY, HOME]
            .iter()
            .any(|stands| before.ends_with(stands));
        let of_a_url = rest.starts_with('/')
            && before
                .strip_suffix(':')
                .is_some_and(|scheme| scheme.ends_with(|c: char| c.is_ascii_alphanumeric()));
        return !stands && !of_a_url && named(rest);
    }
    if let Some(rest) = rest.strip_prefix('~') {
        let user = rest.find('/').map(|slash| &rest[..slash]);
        return user.is_some_and(|user| {
            user.is_empty()
                || user.starts_with(|c: char| c.is_ascii_alphabetic())
                    && user
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
        });
    }
    rest.get(..6)
        .is_some_and(|scheme| scheme.eq_ignore_ascii_case("file:/"))
}

#[cfg(test)]
#[path = "../tests/words.rs"]
mod tests;
