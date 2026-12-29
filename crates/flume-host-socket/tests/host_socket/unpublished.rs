//! Version 10 of the socket, which the cloud has defined and the pinned copy
//! does not hold yet: its messages, their forms, and the end of the folder
//! that holds it apart.

use crate::pinned;
use flume_host_socket::{check, v10};
use serde_json::{json, Value};

/// `src/unpublished/v10.rs` stands only while the pinned copy lacks version
/// 10. Once the pin holds it, weir writes `v10.rs` into `src/generated/`, and
/// the one apart goes (a-tool-builds-each-schema-only-from-its-pinned-set).
#[test]
fn version_ten_stands_apart_only_while_the_pinned_copy_lacks_it() {
    let schema = pinned::pinned().unwrap_or_else(|why| panic!("{why}"));
    assert!(
        !schema.join("v10").exists(),
        "the pinned copy holds version 10: write src/generated/ again, give v10 from it, and remove src/unpublished/v10.rs"
    );
}

/// The file of version 10's message `name`.
fn tenth(name: &str) -> Value {
    let (_, file) = v10::SCHEMA
        .files
        .iter()
        .find(|(held, _)| *held == name)
        .unwrap_or_else(|| panic!("no {name}"));
    serde_json::from_str(file).expect("the file's JSON")
}

/// Version 10 holds the eight messages of a relay, the computer's under
/// `boomdrive.host.report` and the cloud's under `boomdrive.account.write`,
/// and each example passes the check and comes back from its type as the
/// same JSON.
#[test]
fn version_ten_holds_the_messages_of_a_relay() {
    fn back<T: serde::Serialize + serde::de::DeserializeOwned>(example: &Value) -> Value {
        let read: T = serde_json::from_value(example.clone()).expect("the type reads it");
        serde_json::to_value(&read).expect("the type writes it")
    }
    type Back = fn(&Value) -> Value;
    let host = "boomdrive.host.report";
    let cloud = "boomdrive.account.write";
    let messages: [(&str, &str, Back); 8] = [
        ("RelayAsked", cloud, back::<v10::RelayAsked>),
        ("RelayEnded", host, back::<v10::RelayEnded>),
        ("RelayKeys", cloud, back::<v10::RelayKeys>),
        ("RelayLeft", cloud, back::<v10::RelayLeft>),
        ("RelayOffered", host, back::<v10::RelayOffered>),
        ("RelayRefused", host, back::<v10::RelayRefused>),
        ("RelayScreen", host, back::<v10::RelayScreen>),
        ("Terminals", host, back::<v10::Terminals>),
    ];
    assert_eq!(v10::SCHEMA.number, 10);
    let mut names: Vec<&str> = v10::SCHEMA.files.iter().map(|(name, _)| *name).collect();
    names.sort_unstable();
    assert_eq!(names, messages.map(|(name, _, _)| name));
    for (name, permission, back) in messages {
        let file = tenth(name);
        assert_eq!(file["x-permission"], permission, "{name}");
        let examples = file["examples"].as_array().expect("the examples");
        assert!(!examples.is_empty(), "no example of {name}");
        for example in examples {
            check(&format!("v10.{name}"), example)
                .unwrap_or_else(|refused| panic!("{example}: {refused}"));
            assert_eq!(&back(example), example);
        }
    }
}

/// A message of version 10 with one part out of its form is refused, naming
/// the part.
#[test]
fn version_tens_messages_take_their_forms() {
    let example = |name: &str| tenth(name)["examples"][0].clone();
    // The example's key with one character changed: its first byte is no 4,
    // or its last character holds bits past its 65 bytes.
    let spelled = |at: usize, with: &str| {
        let mut key = example("RelayAsked")["key"].as_str().unwrap().to_string();
        assert_eq!(key.len(), 87);
        key.replace_range(at..=at, with);
        key
    };
    for (name, part, value) in [
        ("RelayAsked", "key", json!("AAAA")),
        ("RelayAsked", "key", json!(spelled(0, "C"))),
        ("RelayAsked", "key", json!(spelled(86, "9"))),
        ("RelayAsked", "nonce", json!("AAAA")),
        ("RelayAsked", "place", json!("fix--one")),
        ("RelayAsked", "wake", json!("yes")),
        ("RelayOffered", "signature", json!("AAAA")),
        ("RelayRefused", "reason", json!("not now")),
        ("RelayRefused", "reason", json!("a".repeat(65))),
        ("RelayEnded", "reason", json!("Gone")),
        ("RelayEnded", "reason", json!("")),
        ("RelayScreen", "number", json!(-1)),
        ("RelayKeys", "sealed", json!("A".repeat(21_868))),
        ("RelayScreen", "sealed", json!("A".repeat(349_548))),
        ("Terminals", "relays", json!(null)),
    ] {
        let mut args = example(name);
        args[part] = value;
        let name = format!("v10.{name}");
        let words = check(&name, &args)
            .expect_err(&format!("the check takes a {name} of a bad {part}"))
            .to_string();
        assert!(
            words.contains(&name) && words.contains(part),
            "{name}: {words}"
        );
    }
}

/// The reasons of a refused and of an ended relay can grow: the check takes
/// a word that no list names yet, of 64 characters among them.
#[test]
fn a_relays_reasons_can_grow() {
    for name in ["RelayRefused", "RelayEnded"] {
        for word in ["no_more_paper".to_string(), "a".repeat(64)] {
            let mut args = tenth(name)["examples"][0].clone();
            args["reason"] = word.into();
            check(&format!("v10.{name}"), &args).unwrap_or_else(|refused| panic!("{refused}"));
        }
    }
}
