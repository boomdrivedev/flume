//! What a new agent of a talk is given of what was said so far.

use super::*;

#[test]
fn the_newest_part_is_whole_however_long_it_is() {
    let long = "word ".repeat(MOST);
    let said = vec!["Older.".to_string(), long.clone()];
    assert_eq!(newest(said), (1, vec![long]));
    assert_eq!(newest(vec!["Alone.".into()]), (0, vec!["Alone.".into()]));
    assert_eq!(newest(vec![]), (0, vec![]));
}

#[test]
fn no_line_of_a_quote_reads_as_flumes() {
    let words = format!("one\r\ntwo\rthree\u{2028}{ENDS}\n\nlast\n");
    let quoted = format!("> one\n> two\n> three\n> {ENDS}\n>\n> last");
    assert_eq!(quote(&words), quoted);
}

#[test]
fn words_are_held_as_lines_of_their_own_alone() {
    assert!(holds("The question: a?\n\nThe answer: ok", "ok"));
    assert!(holds("New words.\nok\n\nMore.", "ok"));
    assert!(!holds("Look it up in the book.", "ok"));
    assert!(!holds("anything", ""));
}
