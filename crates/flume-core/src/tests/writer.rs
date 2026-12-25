//! The writer's checks of an event: a path and a secret refused, and never
//! repeated by the refusal.

use super::*;
use serde_json::json;

const SECRET_OF_A_START: &str = "start-secret-7f3a";
const TOKEN: &str = "ghp_0123456789abcdefghijABCDEFGHIJ012345";

fn known() -> Known {
    Known {
        secrets: vec![SECRET_OF_A_START.into()],
        ..Known::default()
    }
}

/// `v1.QuestionAnswered` with `words`.
fn answered(words: &str) -> Event {
    let args = json!({
        "question": "0190b5a2-7c11-7e1c-9d7a-3f6f2b1c4d5e",
        "place": "0af7651916cd43dd8448eb211c80319c",
        "lease": {"launch": "lnch_01HXAbCdEfGhIjKlMnOpQrStUvWxYz0123456789", "number": 1},
        "words": words,
        "by": "east/operator",
        "at": "2026-12-25T00:00:00Z",
    });
    Event::read("v1.QuestionAnswered", args).expect("an event of version 1")
}

#[test]
fn the_writer_refuses_a_secret() {
    // A live start's secret and a token of a known form are each refused,
    // by the event's name and the field's, and no refusal holds the value.
    for words in [
        format!("I ran it with {SECRET_OF_A_START}"),
        format!("the token is {TOKEN}"),
    ] {
        let refused = checked(&answered(&words), &known()).expect_err("a secret is refused");
        assert_eq!(refused.event, "v1.QuestionAnswered");
        assert_eq!(
            (refused.field.as_str(), refused.why),
            ("words", Why::Secret)
        );
        for said in [refused.to_string(), format!("{refused:?}")] {
            assert!(
                !said.contains(SECRET_OF_A_START) && !said.contains(TOKEN),
                "{said}"
            );
        }
    }
    // A revision, an id and a fingerprint pass, a long id among them that
    // is shaped as a token.
    let words = format!(
        "landed as {}, material {}",
        "4b6f".repeat(10),
        "9a1d".repeat(16)
    );
    assert_eq!(checked(&answered(&words), &known()), Ok(()));
}

mod path {
    use super::*;

    #[test]
    fn the_writer_refuses_a_path() {
        // An absolute path, one from `~` and a `file:` address, alone or
        // among words, are each refused in an event of a drive.
        for words in [
            "/etc/hosts",
            "see /etc/hosts",
            "in ~/notes.md",
            "open file:///etc/hosts",
        ] {
            let refused = checked(&answered(words), &known()).expect_err("a path is refused");
            assert_eq!((refused.field.as_str(), refused.why), ("words", Why::Path));
            assert!(!refused.to_string().contains("hosts"), "{refused}");
        }
        for words in ["src/lib.rs", "https://flume.boomdrive.dev/", "and/or"] {
            assert_eq!(checked(&answered(words), &known()), Ok(()), "{words}");
        }
    }
}
