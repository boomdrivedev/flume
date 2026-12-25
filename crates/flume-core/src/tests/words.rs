//! Words cleaned for an event, and the pattern that cleans and checks.

use super::*;
use proptest::prelude::*;

const SECRET_OF_A_START: &str = "start-secret-7f3a";

fn known() -> Known {
    Known {
        place: Some("/home/ann/places/fix--one".into()),
        repository: Some("/home/ann/code/acme".into()),
        home: Some("/home/ann".into()),
        secrets: vec![SECRET_OF_A_START.into()],
    }
}

#[test]
fn each_path_and_secret_is_replaced_by_what_stands_for_it() {
    for (words, clean_words) in [
        ("nothing to hide", "nothing to hide"),
        (
            "read /home/ann/places/fix--one/src/a.rs:12, then go",
            "read <place>/src/a.rs:12, then go",
        ),
        (
            "`/home/ann/code/acme` and /home/ann/code/acme2/x",
            "`<repository>` and <home>/code/acme2/x",
        ),
        (
            "in ~/notes.md and ~bob/notes.md",
            "in <home>/notes.md and <path>",
        ),
        ("PATH=/usr/bin:/opt/bin", "PATH=<path>:<path>"),
        ("see file:///etc/hosts.", "see <path>"),
        ("x 2>/dev/null", "x 2><path>"),
        (
            "ghp_0123456789abcdefghijABCDEFGHIJ012345 was printed",
            "<secret> was printed",
        ),
        ("--secret start-secret-7f3a", "--secret <secret>"),
        (
            "-----BEGIN RSA PRIVATE KEY-----\nabc\n-----END RSA PRIVATE KEY-----\nkept",
            "<secret>\nkept",
        ),
    ] {
        let cleaned = clean(words, &known());
        assert_eq!(cleaned.words, clean_words, "{words}");
        assert_eq!(cleaned.differs, words != clean_words, "{words}");
    }
}

#[test]
fn what_is_no_host_path_stays() {
    for words in [
        "crates/flume-core/src/lib.rs and/or ./run.sh",
        // The path of a branch that the merge queue holds, in its repository.
        "docs/drives.md",
        "https://flume.boomdrive.dev/guides/kinds/#stages",
        "yes / no, 3/4, a//b",
        "about ~5 minutes, ~1/2 of it",
        "a file: address, $HOME/bin, **/*.rs",
        "4b6f0c0e9a1d4b6f0c0e9a1d4b6f0c0e9a1d4b6f",
        "0190b5a2-7c11-7e1c-9d7a-3f6f2b1c4d5e",
    ] {
        assert_eq!(clean(words, &known()).words, words);
        assert!(!holds_path(words), "{words}");
    }
}

#[test]
fn words_over_the_most_are_cut_and_say_so() {
    let long = "é".repeat(MOST + 1);
    let cleaned = clean(&long, &known());
    assert_eq!(cleaned.words.chars().count(), MOST);
    assert!(cleaned.differs);
    assert!(!clean(&"é".repeat(MOST), &known()).differs);
}

/// A piece of what a person, an agent or a tool can say.
fn piece() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("/home/ann/places/fix--one".to_string()),
        Just("/home/ann/places/fix--one/src/a.rs".to_string()),
        Just("/home/ann/code/acme".to_string()),
        Just("/home/ann".to_string()),
        Just("~/.ssh/id".to_string()),
        Just("~bob/x".to_string()),
        Just("file:///etc/hosts".to_string()),
        Just("FILE:/etc/hosts".to_string()),
        Just("https://a.dev/b".to_string()),
        Just(SECRET_OF_A_START.to_string()),
        Just("ghp_0123456789abcdefghijABCDEFGHIJ012345".to_string()),
        Just("sk-".to_string()),
        Just("eyJhbGciOi.eyJzdWIi.c2ln".to_string()),
        Just("-----BEGIN PRIVATE KEY-----".to_string()),
        Just("-----END PRIVATE KEY-----".to_string()),
        Just("<place>".to_string()),
        Just("<home>".to_string()),
        Just("${HOME}".to_string()),
        "[/~.:<> \"'`=$\\-\n]{1,3}",
        "(/[a-z.]{1,6}){1,4}",
        "[A-Za-z0-9_-]{1,40}",
        "\\PC{0,12}",
        "[a-z ]{500,3000}",
    ]
}

proptest! {
    #[test]
    fn cleaned_words_always_pass_the_writer(
        pieces in prop::collection::vec(piece(), 0..12),
    ) {
        // Whatever was said, its cleaned words hold no path and no secret,
        // are no longer than an event takes, and cleaned again are the same.
        let said = pieces.concat();
        let known = known();
        let cleaned = clean(&said, &known);
        prop_assert!(!holds_path(&cleaned.words), "a path in {:?}", cleaned.words);
        prop_assert!(!holds_secret(&cleaned.words, &known), "a secret in {:?}", cleaned.words);
        prop_assert!(cleaned.words.chars().count() <= MOST);
        prop_assert_eq!(cleaned.differs, cleaned.words != said);
        prop_assert_eq!(&clean(&cleaned.words, &known).words, &cleaned.words);
    }
}
