//! Words cleaned for an event, which a store's check then takes.

use super::*;
use proptest::prelude::*;

/// The most characters of words an event holds.
const MOST: usize = 8000;

const SECRET_OF_A_START: &str = "start-secret-7f3a";

/// A made-up token of a known form.
fn token() -> String {
    ["ghp_", "0123456789abcdefghijABCDEFGHIJ012345"].concat()
}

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
    let printed = format!("{} was printed", token());
    let key = [
        "-----BEGIN RSA PRIVATE",
        " KEY-----\nabc\n-----END RSA PRIVATE KEY-----\nkept",
    ]
    .concat();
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
        ("see file:///etc/hosts.", "see <path>."),
        ("x 2>/dev/null", "x 2><path>"),
        (printed.as_str(), "<secret> was printed"),
        ("--secret start-secret-7f3a", "--secret <secret>"),
        (key.as_str(), "<secret>\nkept"),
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
        assert_eq!(weir_words::find(words), None, "{words}");
    }
}

#[test]
fn words_over_the_most_are_cut_and_say_so() {
    let long = "é".repeat(MOST + 1);
    let cleaned = clean(&long, &known());
    assert!(cleaned.words.chars().count() <= MOST);
    assert!(cleaned.words.ends_with(" characters left out]"));
    assert!(cleaned.differs);
    assert!(!clean(&"é".repeat(MOST), &known()).differs);
}

#[test]
fn a_secret_is_found_where_it_stands() {
    let (token, known) = (token(), known());
    let key = [
        "-----BEGIN RSA PRIVATE",
        " KEY-----\nabc\n-----END RSA PRIVATE KEY-----",
    ]
    .concat();
    for (before, secret, after) in [
        ("", token.as_str(), ""),
        ("one line\nuse ", token.as_str(), " for it"),
        ("use KEY=\"", token.as_str(), "\", then go"),
        ("é ", key.as_str(), "\nkept"),
        ("run it with ", SECRET_OF_A_START, ", then go"),
    ] {
        let words = format!("{before}{secret}{after}");
        let at = (before.len(), before.len() + secret.len());
        assert_eq!(secret_in(&words, &known), Some(at), "{words}");
        assert!(holds_secret(&words, &known), "{words}");
    }
    for words in ["", " \n", "nothing to hide", "in /etc/hosts"] {
        assert_eq!(secret_in(words, &known), None, "{words}");
        assert!(!holds_secret(words, &known), "{words}");
    }
}

/// tidying's "Secrets of each kind, in each order": the first secret is the
/// one that stands first, and no secret is left in words for the log or the
/// status, whatever its kind and the order that the secrets stand or are
/// known in (no-tool-repeats-a-secret-or-a-private-name).
#[test]
fn each_secret_is_hidden_whatever_its_kind_and_order() {
    let (token, longer) = (token(), format!("{SECRET_OF_A_START}-and-more"));
    let another = "another-start";
    let mut known = known();
    known.secrets = vec![SECRET_OF_A_START.into(), another.into(), longer.clone()];
    for secrets in [
        [token.as_str(), SECRET_OF_A_START],
        [SECRET_OF_A_START, token.as_str()],
        [another, SECRET_OF_A_START],
        [SECRET_OF_A_START, another],
        [longer.as_str(), token.as_str()],
        [token.as_str(), longer.as_str()],
    ] {
        let [first, second] = secrets;
        let words = format!("held at /srv/x by {first} and {second}, twice {first}");
        let at = "held at /srv/x by ".len();
        let found = Some((at, at + first.len()));
        assert_eq!(secret_in(&words, &known), found, "{words}");
        assert_eq!(sure_secret_in(&words, &known), found, "{words}");
        assert_eq!(
            without_secrets(&words, &known),
            "held at /srv/x by <secret> and <secret>, twice <secret>",
            "{words}"
        );
    }
}

#[test]
fn the_secrets_of_a_place_are_held_until_its_starts_end() {
    let live = LiveSecrets::default();
    let said = format!("I ran it with {SECRET_OF_A_START}.");
    assert!(!live.any_in(&said));
    live.hold("one", vec![SECRET_OF_A_START.into(), String::new()]);
    live.hold("two", vec!["another-start".into()]);
    assert!(live.any_in(&said));
    assert!(!live.any_in("nothing to hide"));
    live.hold("one", vec![]);
    assert!(!live.any_in(&said));
    assert!(live.any_in("another-start"));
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
        Just(token()),
        Just("sk-".to_string()),
        Just(["eyJhbGciOi", ".eyJzdWIi.c2ln"].concat()),
        Just(["-----BEGIN PRIVATE", " KEY-----"].concat()),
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
        // Whatever was said, its cleaned words hold nothing that weir's
        // check refuses, no folder and no secret that flume knows,
        // are no longer than an event takes, and cleaned again are the same.
        let said = pieces.concat();
        let known = known();
        let cleaned = clean(&said, &known);
        prop_assert_eq!(weir_words::find(&cleaned.words), None, "{:?}", cleaned.words);
        for folder in [&known.place, &known.repository, &known.home].into_iter().flatten() {
            prop_assert!(!weir_words::holds_folder(&cleaned.words, folder), "{:?}", cleaned.words);
        }
        prop_assert!(!holds_secret(&cleaned.words, &known), "a secret in {:?}", cleaned.words);
        prop_assert!(cleaned.words.chars().count() <= MOST);
        prop_assert_eq!(cleaned.differs, cleaned.words != said);
        prop_assert_eq!(&clean(&cleaned.words, &known).words, &cleaned.words);
    }
}

/// command-line's "A secret in what an agent was given": each secret hidden
/// and all else as it stands, a path among it, and a run that only looks like
/// a secret hidden unless a member signed the words.
#[test]
fn what_is_shown_hides_each_secret_and_keeps_the_rest() {
    let (token, run) = (token(), "3rd-Party-Logins2-And-TheRestOfThem99");
    let words = format!(
        "see /home/ann/notes.md\n{token} then {SECRET_OF_A_START}\n\tand {token} again\n  {run} "
    );
    let rest = "see /home/ann/notes.md\n<secret> then <secret>\n\tand <secret> again\n  ";
    let signed = hiding(&words, &known(), &[(0, words.len())]);
    assert_eq!(signed.words, format!("{rest}{run} "));
    assert!(signed.hidden);
    let unsigned = hiding(&words, &known(), &[]);
    assert!(unsigned.words.starts_with(rest), "{}", unsigned.words);
    assert!(!unsigned.words.contains("TheRestOfThem99"));
    let plain = "nothing to hide\n\tin /home/ann ";
    for signed in [vec![(0, plain.len())], vec![]] {
        let shown = hiding(plain, &known(), &signed);
        assert_eq!((shown.words.as_str(), shown.hidden), (plain, false));
    }
    assert!(
        !hiding(run, &known(), &[(0, run.len())]).hidden,
        "a member let it through"
    );
}

/// command-line's "The parts of a prompt": a member's own words within a
/// longer text let what only looks like a secret stand there alone, and each
/// part keeps its place around what is hidden.
#[test]
fn a_signed_part_of_a_text_lets_only_its_own_run_through() {
    let run = "3rd-Party-Logins2-And-TheRestOfThem99";
    let (unsigned, signed) = (format!("say {run} "), format!("{run} and {}", token()));
    let words = format!("{unsigned}\n\n{signed}");
    let at = (unsigned.len() + 2, words.len());
    let shown = hiding(&words, &known(), &[at]);
    assert!(shown.hidden);
    let place = |at| shown.place(at).map(|(from, to)| &shown.words[from..to]);
    assert_eq!(place((0, unsigned.len())), Some("say <secret> "));
    assert_eq!(
        place(at),
        Some(format!("{run} and <secret>").as_str()),
        "{}",
        shown.words
    );
}
