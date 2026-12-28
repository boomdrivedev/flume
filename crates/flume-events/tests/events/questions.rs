//! A question asked as a set of parts, and its answers: what flume refuses
//! of each, and how each reads as one text
//! (a-question-has-one-form-in-each-store-and-on-each-page).

use flume_events::{Answers, QuestionSet};
use serde_json::{json, Value};

/// A part to pick one of two from, with an advice.
fn who() -> Value {
    json!({
        "id": "who", "text": "Who may give a refund over £500?", "answer": "one",
        "options": [
            { "id": "second", "label": "A second person",
              "detail": "Anyone else on support says yes first." },
            { "id": "lead", "label": "The team's lead",
              "detail": "The lead of support says yes first." }
        ],
        "advice": { "option": "second", "why": "One is there on each shift." }
    })
}

/// A number that is asked only where a second person is picked.
fn days() -> Value {
    json!({
        "id": "days", "text": "Within how many days?", "answer": "number",
        "least": 1, "most": 90, "unit": "days", "start": 30,
        "only_if": { "question": "who", "option": "second" }
    })
}

/// Up to two of three to pick, which can stay empty.
fn told() -> Value {
    json!({
        "id": "told", "text": "Who is told?", "answer": "several", "optional": true, "most": 2,
        "options": [
            { "id": "buyer", "label": "The buyer", "detail": "By email." },
            { "id": "books", "label": "The bookkeeper", "detail": "On the day's list." },
            { "id": "shop", "label": "The shop", "detail": "In the morning." }
        ]
    })
}

/// A part in words that can stay empty.
fn note() -> Value {
    json!({ "id": "note", "text": "What else counts?", "optional": true })
}

fn asked(questions: &[Value]) -> Result<QuestionSet, String> {
    QuestionSet::read(&json!({ "questions": questions }).to_string())
}

fn set() -> QuestionSet {
    asked(&[who(), days(), told(), note()]).unwrap_or_else(|why| panic!("{why}"))
}

fn answers(of: Value) -> Answers {
    serde_json::from_value(of).expect("the answers' form")
}

/// `part` with `change` made to it.
fn but(mut part: Value, change: impl FnOnce(&mut Value)) -> Value {
    change(&mut part);
    part
}

/// The refusal of `questions` names each of `naming`.
fn refused(questions: &[Value], naming: &[&str]) {
    let why = asked(questions).expect_err("the set was taken");
    assert!(why.contains("nothing was recorded"), "{why}");
    for named in naming {
        assert!(why.contains(named), "no {named}: {why}");
    }
}

/// `set` refuses the answers `of`, naming each of `naming`.
fn untaken(set: &QuestionSet, of: Value, naming: &[&str]) {
    let shown = of.to_string();
    let why = set.takes(&answers(of)).expect_err(&shown);
    for named in naming {
        assert!(why.contains(named), "{shown}: no {named}: {why}");
    }
}

#[test]
fn a_set_that_the_form_refuses_says_what_to_mend() {
    let not_json = QuestionSet::read("{ questions").expect_err("no JSON");
    assert!(not_json.contains("not JSON"), "{not_json}");
    for (text, naming) in [
        (json!({}), "`questions`"),
        (json!({ "questions": [] }), "/questions"),
        (json!({ "questions": [{ "id": "who" }] }), "/questions/0"),
        (
            json!({ "questions": [{ "text": "" }] }),
            "/questions/0/text",
        ),
        (
            json!({ "questions": [{ "text": "Who?", "answer": "Any one" }] }),
            "`words`, `one`, `several` or `number`",
        ),
        (
            json!({ "questions": [{ "text": "Who?", "html": "<b>" }] }),
            "/questions/0",
        ),
    ] {
        let why = QuestionSet::read(&text.to_string()).expect_err("out of the form");
        assert!(why.contains(naming), "{text}: {why}");
    }
}

#[test]
fn a_set_that_nobody_could_answer_says_what_to_mend() {
    // Ids: all or none, and each its own.
    refused(&[who(), json!({ "text": "Why?" })], &["some have none"]);
    refused(&[note(), note()], &["`note`", "its own"]);
    // What an answer of its kind does not take.
    refused(
        &[json!({ "text": "How many?", "answer": "number", "options": who()["options"] })],
        &["the question 1 has `options`", "`one` or `several`"],
    );
    refused(
        &[json!({ "text": "Why?", "unit": "days", "least": 1 })],
        &["`unit`", "`least`"],
    );
    refused(
        &[json!({ "text": "Which?", "answer": "one" })],
        &["no `options`"],
    );
    // Options that share an id, and an advice that names none of them.
    refused(
        &[but(who(), |part| {
            part["options"][1]["id"] = json!("second")
        })],
        &["two options with the id `second`"],
    );
    refused(
        &[but(who(), |part| {
            part["advice"]["option"] = json!("nobody")
        })],
        &["`who`", "`advice`", "`nobody`"],
    );
    // A part that waits on none, on no option of one, or on itself.
    refused(&[days()], &["`days`", "`only_if`", "`who`"]);
    refused(
        &[
            who(),
            but(days(), |part| part["only_if"]["option"] = json!("none")),
        ],
        &["`only_if`", "`none`"],
    );
    let on = |on: &str| json!({ "question": on, "option": "second" });
    refused(
        &[
            but(who(), |part| part["only_if"] = on("other")),
            but(who(), |part| {
                part["id"] = json!("other");
                part["only_if"] = on("who");
            }),
        ],
        &["waits on itself"],
    );
    // Bounds that nothing fits.
    refused(
        &[who(), but(days(), |part| part["least"] = json!(100))],
        &["`least` of 100 above its `most` of 90", "`start` of 30"],
    );
    refused(
        &[but(told(), |part| {
            part["least"] = json!(4);
            part["most"] = json!(4.5);
        })],
        &["no count of options", "above the count"],
    );
    // Each fault is said at once, so one mend is enough.
    refused(
        &[
            but(who(), |part| part["advice"]["option"] = json!("nobody")),
            days(),
            days(),
        ],
        &["`nobody`", "two questions have the id `days`"],
    );
}

/// The form holds `answer` and `takes` as open words, so flume holds what it
/// asks to the words that it knows.
#[test]
fn a_word_that_flume_does_not_know_is_refused_and_named() {
    refused(
        &[but(who(), |part| part["answer"] = json!("sigle"))],
        &[
            "`who`",
            "`answer` as `sigle`",
            "`words`, `one`, `several`, `number`",
        ],
    );
    // One that is not even written as a word of the list is.
    refused(
        &[but(who(), |part| part["answer"] = json!("One"))],
        &["/questions/0/answer", "`One` is none of them"],
    );
    refused(
        &[but(note(), |part| part["takes"] = json!("phone"))],
        &["`note`", "`takes` as `phone`", "`email`, `link`, `date`"],
    );
}

/// A set that a store gives with a word that flume does not know is read: the
/// part shows its text and its options, and takes words alone.
#[test]
fn a_set_with_a_word_that_flume_does_not_know_is_read_and_answered_in_words() {
    let ranked = but(who(), |part| part["answer"] = json!("ranked"));
    let phone = but(note(), |part| part["takes"] = json!("phone"));
    let set = json!({ "questions": [ranked, days(), phone] });
    let set: QuestionSet = serde_json::from_value(set).expect("the set is read");
    let text = set.text();
    for shown in [
        "1. Who may give a refund over £500?\n",
        "- A second person: Anyone else on support says yes first.",
        "3. What else counts? (can stay empty)",
    ] {
        assert!(text.contains(shown), "no {shown}: {text}");
    }
    // The part that waits on an option of it is never hidden: it can be
    // answered, or not.
    for fits in [
        json!({ "who": { "words": "The lead first." } }),
        json!({ "who": { "words": "The lead first." }, "days": { "number": 14 },
                "note": { "words": "Call me." } }),
    ] {
        assert_eq!(set.takes(&answers(fits.clone())), Ok(()), "{fits}");
    }
    untaken(&set, json!({}), &["`who` must be answered"]);
    untaken(
        &set,
        json!({ "who": { "options": ["second"] } }),
        &["`who` takes no option"],
    );
}

#[test]
fn a_set_reads_as_one_text() {
    assert_eq!(
        set().text(),
        "1. Who may give a refund over £500? (pick one)\n\
         - A second person: Anyone else on support says yes first.\n\
         - The team's lead: The lead of support says yes first.\n\
         Advice: A second person. One is there on each shift.\n\
         2. Within how many days? (a number of days, 1 to 90) (only with “A second person” in 1)\n\
         3. Who is told? (pick 2 at most) (can stay empty)\n\
         - The buyer: By email.\n\
         - The bookkeeper: On the day's list.\n\
         - The shop: In the morning.\n\
         4. What else counts? (can stay empty)"
    );
    let one = asked(&[json!({ "text": "Which base?" })]).expect("a set of one text");
    assert_eq!(one.text(), "Which base?");
}

#[test]
fn answers_that_fit_are_taken() {
    for fits in [
        json!({ "who": { "options": ["second"] }, "days": { "number": 14 } }),
        json!({ "who": { "options": ["lead"] } }),
        json!({ "who": { "options": ["second"] }, "days": { "number": 1 },
                "told": { "options": ["buyer", "shop"] }, "note": { "words": "Holidays." } }),
        // The person's own words alone answer any part, picks or a number.
        json!({ "who": { "words": "Nobody." } }),
        json!({ "who": { "options": ["second"] }, "days": { "words": "Ask the buyer." } }),
    ] {
        assert_eq!(set().takes(&answers(fits.clone())), Ok(()), "{fits}");
    }
    // Parts with no id are answered under their places.
    let none = asked(&[json!({ "text": "Why?" }), json!({ "text": "How?" })]).expect("a set");
    let gave = json!({ "1": { "words": "It broke." }, "2": { "words": "Mend it." } });
    assert_eq!(none.takes(&answers(gave)), Ok(()));
}

#[test]
fn answers_that_do_not_fit_say_why() {
    let set = set();
    let lead = |more: Value| {
        but(json!({ "who": { "options": ["lead"] } }), |of| {
            for (key, gave) in more.as_object().expect("answers") {
                of[key] = gave.clone();
            }
        })
    };
    // An id that the set has not, of a part or of an option.
    untaken(
        &set,
        lead(json!({ "why": { "words": "x" } })),
        &["no question `why`"],
    );
    untaken(
        &set,
        json!({ "who": { "options": ["ceo"] } }),
        &["`who`", "`ceo`"],
    );
    // A part that must be answered, and one that is asked with its option.
    untaken(&set, json!({}), &["`who` must be answered"]);
    untaken(
        &set,
        json!({ "who": { "options": ["second"] } }),
        &["`days` must be answered"],
    );
    untaken(
        &set,
        lead(json!({ "days": { "number": 14 } })),
        &["`days` is asked only with an option"],
    );
    // A number and a count outside their limits.
    for number in [0.0, 90.5] {
        untaken(
            &set,
            json!({ "who": { "options": ["second"] }, "days": { "number": number } }),
            &["`days`", "limits of 1 to 90"],
        );
    }
    let all = json!({ "told": { "options": ["buyer", "books", "shop"] } });
    untaken(&set, lead(all), &["`told`", "2 at most"]);
    // More than one of one, an option twice, and what a part does not take.
    untaken(
        &set,
        json!({ "who": { "options": ["second", "lead"] }, "days": { "number": 2 } }),
        &["`who` takes one option"],
    );
    untaken(
        &set,
        lead(json!({ "told": { "options": ["buyer", "buyer"] } })),
        &["`buyer` picked twice"],
    );
    untaken(
        &set,
        lead(json!({ "note": { "number": 1 } })),
        &["`note` takes no number"],
    );
    untaken(
        &set,
        lead(json!({ "note": { "options": ["second"] } })),
        &["`note` takes no option"],
    );
}

#[test]
fn answers_read_as_one_text() {
    let gave = json!({
        "note": { "words": "  Not on   holidays" },
        "told": { "options": ["buyer", "shop"], "words": "And the lead." },
        "days": { "number": 14 },
        "who": { "options": ["second"] }
    });
    assert_eq!(
        set().answer_text(&answers(gave)),
        "Who may give a refund over £500? A second person.\n\
         Within how many days? 14 days.\n\
         Who is told? The buyer, The shop. And the lead.\n\
         What else counts?   Not on   holidays"
    );
    let empty = asked(&[note()]).expect("a set");
    let text = empty.answer_text(&answers(json!({})));
    assert_eq!(text, "Every part was left empty.");
}

#[test]
fn own_words_are_kept_as_the_store_may_hold_them() {
    // A path in a person's words goes before the store holds them, and a
    // part that is left with nothing has no answer there.
    let gave = answers(json!({
        "who": { "options": ["lead"], "words": "See /Users/someone/a." },
        "note": { "words": "/Users/someone/b" }
    }));
    let kept = gave.with_words(|words| {
        words
            .strip_suffix("/Users/someone/a.")
            .unwrap_or_default()
            .to_string()
    });
    let held = json!({ "who": { "options": ["lead"], "words": "See " } });
    assert_eq!(kept, answers(held));
}
