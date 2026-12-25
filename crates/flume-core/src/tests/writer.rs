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

/// The fields of a question's answer with `words`.
fn fields(words: &str) -> Value {
    json!({
        "question": "0190b5a2-7c11-7e1c-9d7a-3f6f2b1c4d5e",
        "place": "0af7651916cd43dd8448eb211c80319c",
        "lease": {"launch": "lnch_01HXAbCdEfGhIjKlMnOpQrStUvWxYz0123456789", "number": 1},
        "words": words,
        "by": "east/operator",
        "at": "2026-12-25T00:00:00Z",
    })
}

/// What the writer says of the answer with `words` in version 10.
fn held(words: &str) -> Result<(), Refused> {
    fields_checked("v10.QuestionAnswered", &fields(words), &known())
}

#[test]
fn an_event_of_an_earlier_version_keeps_its_words() {
    // Its words pass as they are, with a path and with a secret: an end is
    // recorded whatever its agent said. A name of version 10, or of none, is
    // held to the rule.
    let words = format!("in /etc/hosts with {TOKEN} and {SECRET_OF_A_START}");
    let event = Event::read("v1.QuestionAnswered", fields(&words)).expect("version 1's event");
    assert_eq!(checked(&event, &known()), Ok(()));
    assert_eq!(event.args()["words"], words.as_str());
    assert_eq!(version("v4.Delivery"), 4);
    assert_eq!(version("v10.ActStarted"), CLEANED_FROM);
    assert_eq!(version("ActStarted"), u32::MAX);
}

#[test]
fn the_writer_refuses_a_secret() {
    // A live start's secret and a token of a known form are each refused,
    // by the event's name and the field's, and no refusal holds the value.
    for words in [
        format!("I ran it with {SECRET_OF_A_START}"),
        format!("the token is {TOKEN}"),
    ] {
        let refused = held(&words).expect_err("a secret is refused");
        assert_eq!(refused.event, "v10.QuestionAnswered");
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
    assert_eq!(held(&words), Ok(()));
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
            let refused = held(words).expect_err("a path is refused");
            assert_eq!((refused.field.as_str(), refused.why), ("words", Why::Path));
            assert!(!refused.to_string().contains("hosts"), "{refused}");
        }
        for words in ["src/lib.rs", "https://flume.boomdrive.dev/", "and/or"] {
            assert_eq!(held(words), Ok(()), "{words}");
        }
    }
}
