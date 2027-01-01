//! The title that a launch gives its place's work, one line that a reader
//! of the release notes understands, and the subject that the place is
//! submitted under, `<type>: <title>`, made of what the place keeps and of
//! no commit, brief or agent's words. A base place's is made of its title
//! alone, `chore(bolt): <title>`, and one with no title has none
//! (flume-lands-a-place-under-its-title-and-its-kinds-type).

use crate::base::base_place;
use flume_seams::PlaceRecord;

/// The type of a place whose kind gives none, and of a fix whose base is
/// not released.
const CHORE: &str = "chore";

/// The type of every base place, whatever its kind lands as and whatever its
/// base is: the work on its branch landed under types of its own, so a
/// version's notes name each piece once.
const BASE_PLACE: &str = "chore(bolt)";

/// The type of a fix, which lands as itself only on the default branch: no
/// release holds what a fix of another base mends.
const FIX: &str = "fix";

/// The most characters of a title, which leaves room for a type before it
/// in the subject that a merge queue keeps.
const LONGEST_TITLE: usize = 200;

/// Why `title` is no title of a launch, naming it and what is wrong with
/// it; none where it is one.
pub(crate) fn refused_title(title: &str) -> Option<String> {
    let length = title.chars().count();
    let wrong = if title.trim().is_empty() {
        "is blank".to_string()
    } else if title
        .chars()
        .any(|of| matches!(of, '\n' | '\r' | '\u{85}' | '\u{2028}' | '\u{2029}'))
    {
        "holds a line break".to_string()
    } else if title.chars().any(char::is_control) {
        "holds a control character".to_string()
    } else if length > LONGEST_TITLE {
        format!("has {length} characters")
    } else {
        return None;
    };
    Some(format!(
        "the launch's title {title:?} {wrong}: a title is one line of 1 to {LONGEST_TITLE} characters"
    ))
}

/// Why `elaboration` is no id of an elaboration, naming it; none where it is
/// one (rollway-keeps-each-elaborations-life-and-the-place-that-runs-it).
pub(crate) fn refused_elaboration(elaboration: &str) -> Option<String> {
    let hex = |of: u8| of.is_ascii_digit() || (b'a'..=b'f').contains(&of);
    let fits = elaboration.len() == 32 && elaboration.bytes().all(hex);
    (!fits).then(|| {
        format!(
            "the launch's elaboration {elaboration:?} is no id of one: an id is 32 lowercase hexadecimal digits"
        )
    })
}

/// Whether `title` starts with a Conventional type of its own: lowercase
/// letters, a scope in parentheses or none, `!` or none, a colon, a space
/// and a description. Another case is no type, as in a kind's own.
fn typed(title: &str) -> bool {
    let Some((before, description)) = title.split_once(": ") else {
        return false;
    };
    let before = before.strip_suffix('!').unwrap_or(before);
    let (word, scope) = match before.split_once('(') {
        Some((word, rest)) => (word, rest.strip_suffix(')')),
        None => (before, Some("none")),
    };
    !word.is_empty()
        && word.bytes().all(|of| of.is_ascii_lowercase())
        && scope.is_some_and(|scope| !scope.trim().is_empty() && !scope.contains(['(', ')']))
        && !description.trim().is_empty()
}

/// The subject of the work of the place named `name`: its launch's `title`,
/// else its name in words, after the type that its kind `lands_as`, else
/// `chore`. A fix is a chore unless its base is `released`, the default
/// branch. A title with a type of its own is the whole subject.
fn subject(title: Option<&str>, name: &str, lands_as: Option<&str>, released: bool) -> String {
    let title = title.map_or_else(|| name.replace('-', " "), str::to_string);
    if typed(&title) {
        return title;
    }
    let of = match lands_as {
        Some(FIX) if !released => CHORE,
        Some(of) => of,
        None => CHORE,
    };
    format!("{of}: {title}")
}

/// The subject of a base place whose launch gave `title`: the title after
/// `chore(bolt)`, or the title whole where it has a type of its own.
fn base_place_subject(title: &str) -> String {
    if typed(title) {
        return title.to_string();
    }
    format!("{BASE_PLACE}: {title}")
}

/// Whether the subject of `place` turns on its repository's default branch:
/// only a fix's whose title has no type of its own.
pub(crate) fn turns_on_default(place: &PlaceRecord) -> bool {
    !base_place(&place.kind)
        && place.kind.lands_as.as_deref() == Some(FIX)
        && !place.title.as_deref().is_some_and(typed)
}

/// The subject that `place` is submitted under, which its status gives too:
/// a base place's from its launch's title alone, none where the launch gave
/// none. `default` is its repository's default branch, which counts only
/// where the subject [`turns_on_default`]. Where that could not be read the
/// type stays, since a wrong type costs one line of notes and a held
/// submission costs the landing
/// (flume-lands-a-place-under-its-title-and-its-kinds-type).
pub(crate) fn subject_by(place: &PlaceRecord, default: Option<&str>) -> Option<String> {
    let title = place.title.as_deref();
    if base_place(&place.kind) {
        return title.map(base_place_subject);
    }
    let released = !turns_on_default(place) || default.is_none_or(|branch| branch == place.base);
    let lands_as = place.kind.lands_as.as_deref();
    Some(subject(title, &place.name, lands_as, released))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// place-submitter's "Titles with a type and titles that only look like
    /// it".
    #[test]
    fn a_title_with_a_type_of_its_own_is_the_whole_subject() {
        let own = "fix: a git host with a hole is no longer used";
        assert_eq!(subject(Some(own), "one", None, true), own);
        let own = "fix(gate)!: count each run once";
        assert_eq!(subject(Some(own), "one", Some("fix"), false), own);
        for title in [
            "Review cards: first pass",
            "feat:no space",
            "Fix: one",
            "fix(): one",
            "fix(a: one",
            "fix: ",
            ": one",
        ] {
            assert_eq!(
                subject(Some(title), "one", None, true),
                format!("chore: {title}")
            );
        }
    }

    /// place-submitter's "A base place is submitted under the title of its
    /// launch".
    #[test]
    fn a_base_places_title_lands_as_a_chore_of_a_bolt() {
        for title in ["People sign in with a passkey", "Fix: one"] {
            assert_eq!(base_place_subject(title), format!("chore(bolt): {title}"));
        }
        for own in [
            "feat: people sign in with a passkey",
            "fix(gate)!: count each run once",
        ] {
            assert_eq!(base_place_subject(own), own);
        }
    }
}
