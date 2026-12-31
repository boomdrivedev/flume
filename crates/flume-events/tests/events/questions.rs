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
            "`words`, `one`, `several`, `number` or `steps`",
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
fn an_answer_that_holds_nothing_is_refused() {
    let set = set();
    let lead = json!({ "options": ["lead"] });
    for nothing in [
        json!({}),
        json!({ "options": [] }),
        json!({ "words": " \n\t" }),
    ] {
        // Of a part that must be answered, and of one that can stay empty.
        untaken(&set, json!({ "who": nothing }), &["`who`", "holds nothing"]);
        untaken(
            &set,
            json!({ "who": lead, "note": nothing }),
            &["`note`", "holds nothing"],
        );
    }
}

/// A part behind one whose `answer` flume does not know is asked only where
/// that one is, and what waits on its own pick is asked once it is picked.
#[test]
fn a_part_behind_a_word_that_flume_does_not_know_is_held_up_the_chain() {
    let behind = |id: &str, on: &str, option: &str| {
        but(who(), |part| {
            part["id"] = json!(id);
            part["only_if"] = json!({ "question": on, "option": option });
        })
    };
    let ranked = but(behind("rank", "who", "lead"), |part| {
        part["answer"] = json!("ranked");
    });
    let set = json!({ "questions": [
        who(), ranked, behind("how", "rank", "second"), behind("last", "how", "second"),
    ] });
    let set: QuestionSet = serde_json::from_value(set).expect("the set is read");
    let picked = |option: &str| json!({ "options": [option] });
    let first = json!({ "words": "The lead first." });
    // The unknown part is not asked, so what waits on it is not either.
    let second = json!({ "who": picked("second") });
    assert_eq!(set.takes(&answers(second)), Ok(()));
    untaken(
        &set,
        json!({ "who": picked("second"), "how": picked("lead") }),
        &["`how` is asked only with an option"],
    );
    // It is asked, so the part behind it can be answered or not.
    for fits in [
        json!({ "who": picked("lead"), "rank": first }),
        json!({ "who": picked("lead"), "rank": first, "how": picked("lead") }),
        json!({ "who": picked("lead"), "rank": first, "how": picked("second"),
                "last": picked("lead") }),
    ] {
        assert_eq!(set.takes(&answers(fits.clone())), Ok(()), "{fits}");
    }
    untaken(
        &set,
        json!({ "who": picked("lead"), "rank": first, "how": picked("second") }),
        &["`last` must be answered"],
    );
    untaken(
        &set,
        json!({ "who": picked("lead"), "rank": first, "last": picked("lead") }),
        &["`last` is asked only with an option"],
    );
}

/// The cases that every judge of a question or of its answer shares, a copy
/// byte for byte of the table beside the form's own schema.
fn cases() -> Value {
    serde_json::from_str(include_str!("question-cases.json")).expect("the table of cases")
}

/// The rows of `of` in the table, which has some.
fn rows<'a>(table: &'a Value, of: &str) -> &'a [Value] {
    let rows = table[of].as_array().expect("the rows");
    assert!(!rows.is_empty(), "no {of} in the table");
    rows
}

/// `read` is judged only where it is true: flume reads each set that the form
/// takes, since it holds a set to the rest before it is asked.
#[test]
fn each_set_of_the_table_is_asked_or_refused_as_it_says() {
    let table = cases();
    for row in rows(&table, "asks") {
        let (case, set) = (&row["case"], &row["set"]);
        let asked = QuestionSet::read(&set.to_string());
        let taken = row["asked"].as_bool().expect("whether it is asked");
        assert_eq!(asked.is_ok(), taken, "{case}: {asked:?}");
        if row["read"].as_bool().expect("whether it is read") {
            let read = serde_json::from_value::<QuestionSet>(set.clone());
            assert!(read.is_ok(), "{case}: {read:?}");
        }
    }
}

#[test]
fn each_answer_of_the_table_is_taken_or_refused_as_it_says() {
    let table = cases();
    for row in rows(&table, "answers") {
        let case = &row["case"];
        let set = &table["sets"][row["set"].as_str().expect("the set's name")];
        let set: QuestionSet = serde_json::from_value(set.clone()).expect("the set is read");
        let judged = set.takes(&answers(row["answers"].clone()));
        let taken = row["taken"].as_bool().expect("whether it is taken");
        assert_eq!(judged.is_ok(), taken, "{case}: {judged:?}");
        if let Err(why) = judged {
            let part = row["part"].as_str().expect("the part that keeps it");
            let named = format!("question `{part}`");
            assert!(why.contains(&named), "{case}: no {named}: {why}");
        }
    }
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
}

#[test]
fn an_answers_text_names_each_part_that_has_none() {
    // A part that is asked and has no answer, between two that have one.
    let gave = json!({
        "who": { "options": ["second"] },
        "days": { "number": 14 },
        "note": { "words": "Not on holidays." }
    });
    assert_eq!(
        set().answer_text(&answers(gave)),
        "Who may give a refund over £500? A second person.\n\
         Within how many days? 14 days.\n\
         Who is told? Left empty.\n\
         What else counts? Not on holidays."
    );
    // A part whose option is not picked was never shown, also where the part
    // that it waits on is answered in words alone.
    for (who, said) in [
        (json!({ "options": ["lead"] }), "The team's lead."),
        (json!({ "words": "Nobody." }), "Nobody."),
    ] {
        assert_eq!(
            set().answer_text(&answers(json!({ "who": who }))),
            format!(
                "Who may give a refund over £500? {said}\n\
                 Within how many days? Not asked.\n\
                 Who is told? Left empty.\n\
                 What else counts? Left empty."
            )
        );
    }
    // An optional part behind an option that is picked was shown.
    let days = but(days(), |part| part["optional"] = json!(true));
    let optional = asked(&[who(), days]).expect("a set");
    assert_eq!(
        optional.answer_text(&answers(json!({ "who": { "options": ["second"] } }))),
        "Who may give a refund over £500? A second person.\n\
         Within how many days? Left empty."
    );
    // Nothing is answered, of parts with no id.
    let bare = |text: &str| json!({ "text": text, "optional": true });
    let empty = asked(&[bare("Why?"), bare("How?")]).expect("a set");
    let text = empty.answer_text(&answers(json!({})));
    assert_eq!(text, "Why? Left empty.\nHow? Left empty.");
}

/// A part of three steps to do.
fn mail() -> Value {
    json!({
        "id": "mail", "text": "Move the mail.", "answer": "steps",
        "steps": [
            { "id": "record", "text": "Add the record.", "link": "https://dns.example.com" },
            { "id": "check", "text": "Check it.", "command": "dig mx example.com" },
            { "id": "send", "text": "Send one mail." }
        ]
    })
}

/// A file named `name`, as an answer holds it.
fn file(name: &str) -> Value {
    json!({ "name": name, "type": "image/png", "size": 48213, "sha256": "f0".repeat(32) })
}

/// question-moves' "An answer holds steps and files".
#[test]
fn an_answer_with_steps_and_files_reads_as_text() {
    let set = asked(&[mail(), note()]).unwrap_or_else(|why| panic!("{why}"));
    let gave = answers(json!({ "mail": {
        "steps": ["record"], "failed": "check", "words": "It prints nothing.",
        "files": [file("terminal.png")]
    } }));
    assert_eq!(set.takes(&gave), Ok(()));
    let digest = "f0".repeat(32);
    assert_eq!(
        set.answer_text(&gave),
        format!(
            "Move the mail. It prints nothing.\n\
             - done: Add the record.\n\
             - did not work: Check it.\n\
             - not done: Send one mail.\n\
             - the file terminal.png (image/png, 48213 bytes, SHA-256 {digest})\n\
             What else counts? Left empty."
        )
    );
    let text = set.text();
    assert!(
        text.contains("- Step 2: Check it. `dig mx example.com`"),
        "{text}"
    );
    let of_mail = |of: Value| json!({ "mail": of });
    for (of, naming) in [
        (json!({ "steps": ["post"] }), "no step `post`"),
        (json!({ "steps": ["send", "send"] }), "`send` done twice"),
        (json!({ "failed": "check" }), "no words"),
        (
            json!({ "steps": ["check"], "failed": "check", "words": "No." }),
            "both done and failed",
        ),
        (json!({ "options": ["check"] }), "takes no option"),
    ] {
        untaken(&set, of_mail(of), &["`mail`", naming]);
    }
    // Four files in the whole answer, on a part of any kind.
    let two = json!([file("a.png"), file("b.png")]);
    let four = json!({ "mail": { "steps": ["record"], "files": two }, "note": { "files": two } });
    assert_eq!(set.takes(&answers(four.clone())), Ok(()));
    let mut five = four;
    five["note"]["files"] = json!([file("a.png"), file("b.png"), file("c.png")]);
    untaken(&set, five, &["5 files"]);
    // Steps of a part that has none, and a part of steps with none.
    untaken(
        &set,
        json!({ "mail": { "words": "Done." }, "note": { "steps": ["a"] } }),
        &["`note` takes no step"],
    );
    refused(
        &[but(mail(), |part| part["steps"] = Value::Null)],
        &["/questions/0"],
    );
    refused(
        &[json!({ "text": "Do it.", "answer": "steps" })],
        &["no `steps`"],
    );
}

/// question-moves' "A set asked again": what it replies to and the question
/// that it follows stand together.
#[test]
fn a_set_asked_again_replies_and_follows() {
    let replies = json!([{ "asked": "Does it cost a day?", "words": "An hour at most." }]);
    let read = |set: Value| QuestionSet::read(&set.to_string());
    let again = json!({ "questions": [who()], "replies": replies, "follows": "q-1" });
    let set = read(again.clone()).unwrap_or_else(|why| panic!("{why}"));
    assert_eq!(set.follows(), Some("q-1"));
    let said: Vec<_> = set.replies().collect();
    assert_eq!(said, [("Does it cost a day?", "An hour at most.")]);
    assert!(set
        .text()
        .starts_with("You asked: Does it cost a day? An hour at most.\n"));
    for alone in ["replies", "follows"] {
        let mut set = again.clone();
        set.as_object_mut().expect("a set").remove(alone);
        let why = read(set).expect_err("one stands alone");
        assert!(
            why.contains("`replies` and `follows` stand together"),
            "{why}"
        );
    }
}

/// A part behind an option of one whose `answer` flume does not know is
/// shown, so with no answer it is left empty.
#[test]
fn an_answers_text_names_a_part_behind_an_unknown_word_as_left_empty() {
    let ranked = but(who(), |part| part["answer"] = json!("ranked"));
    let set = json!({ "questions": [ranked, days()] });
    let set: QuestionSet = serde_json::from_value(set).expect("the set is read");
    let gave = json!({ "who": { "words": "The lead first." } });
    assert_eq!(
        set.answer_text(&answers(gave)),
        "Who may give a refund over £500? The lead first.\n\
         Within how many days? Left empty."
    );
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
