//! A place's materials: each text that an event names by its fingerprint,
//! a file of the place's own folder that its name gives the content of. It
//! is written before the event that names it, never changed, and goes with
//! the folder. No state is read from it.

use super::words::{clean, holds_secret, Known};
use flume_seams::{PlaceId, Secret, Store};
use sha2::{Digest, Sha256};

/// A text that an event names by its fingerprint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Material {
    pub fingerprint: String,
    pub text: String,
}

/// The fingerprint of `text`: its SHA-256, in lower-case hexadecimal.
pub fn fingerprint(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The path of the place's material under `fingerprint`.
pub fn path_of(store: &(impl Store + ?Sized), place: &PlaceId, fingerprint: &str) -> String {
    format!("{}/materials/{fingerprint}", store.folder(place))
}

/// Writes `text` as a material of the place, readable by the host's user
/// alone, and gives its fingerprint; a text written before is written no
/// second time. Or why not: the store could not write it, or what stands
/// under the fingerprint is not `text`, which is left as it is.
pub fn write(store: &(impl Store + ?Sized), place: &PlaceId, text: &str) -> Result<String, String> {
    let fingerprint = fingerprint(text);
    let path = path_of(store, place, &fingerprint);
    match store.create_file(place, &path, text)? {
        Some(standing) if standing != text => Err(damaged(&path)),
        _ => Ok(fingerprint),
    }
}

/// What the first line of a material that holds a secret opens with.
const RANDOM: &str = "random ";

/// Writes `text`, which holds a secret or an environment's values, as
/// [`write`] does, after a line of `random`, 32 random bytes in
/// hexadecimal, so that its fingerprint tells nothing about a short value.
pub fn write_hidden(
    store: &(impl Store + ?Sized),
    place: &PlaceId,
    text: &str,
    random: &Secret,
) -> Result<String, String> {
    write(store, place, &hidden(text, &random.0))
}

/// `text` as a material holds it whose name must tell nothing of it.
pub fn hidden(text: &str, random: &str) -> String {
    format!("{RANDOM}{random}\n{text}")
}

/// The text that the material's content `held` gives, without the random
/// line of one that is hidden. Words that only begin as such a line does,
/// such as a test's named `random`, stand whole.
pub fn shown(held: String) -> String {
    let hidden = held
        .strip_prefix(RANDOM)
        .and_then(|rest| rest.split_once('\n'))
        .filter(|(random, _)| random.len() == 64 && random.bytes().all(|of| of.is_ascii_hexdigit()))
        .map(|(_, hidden)| hidden.to_string());
    hidden.unwrap_or(held)
}

/// The text of the place's material under `fingerprint`, without the line
/// of random bytes that one with a secret starts with; none where this host
/// has none. Or why it cannot be read: what stands there does not give its
/// fingerprint
/// (a-document-flume-cannot-read-is-never-taken-as-absent-or-written-over).
pub fn read(
    store: &(impl Store + ?Sized),
    place: &PlaceId,
    fingerprint: &str,
) -> Result<Option<String>, String> {
    let path = path_of(store, place, fingerprint);
    match store.read_file(place, &path) {
        Some(text) if self::fingerprint(&text) == fingerprint => Ok(Some(shown(text))),
        Some(_) => Err(damaged(&path)),
        None if store.file_stands(place, &path) => Err(damaged(&path)),
        None => Ok(None),
    }
}

/// Words as an event holds them: cleaned, and the fingerprint of the
/// material with the whole text where that differs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Text {
    pub words: String,
    pub file: Option<String>,
}

/// `words` cleaned for an event, their whole text written first as a
/// material of the place where the cleaned words are not all of it. `random`
/// is the line that hides a text with a secret.
pub fn text(
    store: &(impl Store + ?Sized),
    place: &PlaceId,
    words: &str,
    known: &Known,
    random: impl FnOnce() -> Secret,
) -> Result<Text, String> {
    let cleaned = clean(words, known);
    let file = match (cleaned.differs, holds_secret(words, known)) {
        (false, _) => None,
        (true, true) => Some(write_hidden(store, place, words, &random())?),
        (true, false) => Some(write(store, place, words)?),
    };
    Ok(Text {
        words: cleaned.words,
        file,
    })
}

fn damaged(path: &str) -> String {
    format!("the material {path} does not hold what its name says, and is left as it is")
}
