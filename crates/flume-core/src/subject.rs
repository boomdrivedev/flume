//! The title that a launch gives its place's work, one line that a reader
//! of the release notes understands
//! (flume-lands-a-place-under-its-title-and-its-kinds-type).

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
