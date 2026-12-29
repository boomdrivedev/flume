//! Version 10's messages of an amendment to a running unit: the amendment
//! that the cloud sends, the computer's answer and whether the computer
//! takes them.

use flume_host_socket::{check, v10};
use serde_json::{json, Value};

/// The file of version 10 called `name`.
fn tenth(name: &str) -> Value {
    let file = v10::SCHEMA
        .files
        .iter()
        .find_map(|(held, file)| (*held == name).then_some(*file))
        .unwrap_or_else(|| panic!("no {name}"));
    serde_json::from_str(file).expect("the file's JSON")
}

/// Each example of version 10's message `name`, which passes the check.
fn examples(name: &str) -> Vec<Value> {
    let examples = tenth(name)["examples"]
        .as_array()
        .cloned()
        .expect("the examples");
    assert!(!examples.is_empty(), "no example of {name}");
    for example in &examples {
        check(&format!("v10.{name}"), example)
            .unwrap_or_else(|refused| panic!("{example}: {refused}"));
    }
    examples
}

/// The file of `shared` definitions of one version of a pinned schema, by
/// its path under the published schemas.
fn shared(path: &str) -> Value {
    let root = std::env::var_os("FLUME_PUBLISHED_SCHEMAS").expect("the published schemas");
    let file = std::path::Path::new(&root)
        .join(path)
        .join("shared.schema.json");
    let bytes = std::fs::read(&file).unwrap_or_else(|why| panic!("{}: {why}", file.display()));
    serde_json::from_slice(&bytes).expect("the shared file's JSON")
}

/// host-socket-schema's "The three messages": the cloud
/// sends the amendment, the computer answers it and says whether it takes
/// them, and the answer's forms are the published ones.
#[test]
fn the_pinned_socket_holds_the_amendment_and_its_answer() {
    for (name, permission, fields) in [
        (
            "Amendment",
            "boomdrive.account.write",
            &["drive", "place", "amendment"][..],
        ),
        (
            "AmendmentAnswered",
            "boomdrive.host.report",
            &["drive", "place", "amendment_id", "answer", "at"],
        ),
        ("Amendments", "boomdrive.host.report", &["takes"]),
    ] {
        let file = tenth(name);
        assert_eq!(file["x-permission"], permission, "{name}");
        let required = file["required"].as_array().expect("what it requires");
        for field in fields {
            assert!(
                required.contains(&json!(field)),
                "{name} requires no {field}"
            );
        }
    }
    for example in examples("Amendment") {
        let read: v10::Amendment = serde_json::from_value(example.clone()).expect("it reads");
        assert_eq!(serde_json::to_value(&read).expect("it writes"), example);
    }
    for example in examples("Amendments") {
        let read: v10::Amendments = serde_json::from_value(example.clone()).expect("it reads");
        assert_eq!(serde_json::to_value(&read).expect("it writes"), example);
    }
    let answered = examples("AmendmentAnswered").remove(0);
    let checked = |answer: Value| {
        let mut args = answered.clone();
        args["answer"] = answer;
        check("v10.AmendmentAnswered", &args)
    };
    for answer in [
        json!({ "answer": "kept", "queued": false }),
        json!({ "answer": "kept", "queued": true }),
        json!({ "answer": "refused", "reason": "landed" }),
        json!({ "answer": "refused", "reason": "ended" }),
        json!({ "answer": "not_kept", "reason": "secret_in_words" }),
        json!({ "answer": "not_kept", "reason": "secret_in_change" }),
        json!({ "answer": "not_kept", "reason": "path_in_words" }),
        json!({ "answer": "not_kept", "reason": "path_in_change" }),
        json!({ "answer": "not_kept", "reason": "no_agent" }),
        json!({ "answer": "not_kept", "reason": "follows" }),
        json!({ "answer": "not_kept", "reason": "other" }),
    ] {
        checked(answer.clone()).unwrap_or_else(|refused| panic!("{answer}: {refused}"));
    }
    for answer in [
        json!({ "answer": "kept" }),
        json!({ "answer": "refused", "reason": "follows" }),
        json!({ "answer": "not_kept", "reason": "landed" }),
        json!({ "answer": "not_kept", "reason": "a secret stands in the words" }),
        json!({ "answer": "not_kept", "reason": "other", "why": "more words" }),
    ] {
        assert!(checked(answer.clone()).is_err(), "the check takes {answer}");
    }
}

/// `form` with no description in it.
fn undescribed(form: Value) -> Value {
    match form {
        Value::Object(fields) => fields
            .into_iter()
            .filter(|(key, value)| !(key == "description" && value.is_string()))
            .map(|(key, value)| (key, undescribed(value)))
            .collect(),
        Value::Array(items) => items.into_iter().map(undescribed).collect(),
        other => other,
    }
}

/// host-socket-schema's "One form of an amendment in both": what the cloud sends is
/// what the store of the drive holds, field for field.
#[test]
fn the_store_and_the_socket_hold_one_form_of_an_amendment() {
    let form = |path: &str| shared(path)["$defs"]["unit_amendment"].clone();
    let socket = form("sockets/flume-host/v10");
    assert!(socket.is_object(), "the socket holds no unit_amendment");
    assert_eq!(undescribed(socket), undescribed(form("stores/flume/v10")));
}
