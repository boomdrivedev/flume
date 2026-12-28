//! Versions 9 and 10 of the socket, which the cloud has defined and the
//! pinned copy does not hold yet: their messages, their forms, and the end
//! of the folder that holds them apart.

use crate::pinned;
use flume_host_socket::{check, v10, v9};
use serde_json::{json, Value};

/// A kind as version 9 carries it, at a hash of 64 hex digits.
fn kind(identity: &str, label: Value) -> Value {
    json!({ "kind": identity, "hash": format!("sha256:{}", "0a".repeat(32)), "label": label })
}

/// `src/unpublished/v9.rs` stands only while the pinned copy lacks version
/// 9. Once the pin holds it, weir writes `v9.rs` into `src/generated/`, and
/// the one apart goes (a-tool-builds-each-schema-only-from-its-pinned-set).
#[test]
fn version_nine_stands_apart_only_while_the_pinned_copy_lacks_it() {
    let schema = pinned::pinned().unwrap_or_else(|why| panic!("{why}"));
    assert!(
        !schema.join("v9").exists(),
        "the pinned copy holds version 9: write src/generated/ again, give v9 from it, and remove src/unpublished/v9.rs"
    );
}

/// Version 9 holds `Kinds` alone, which flume host sends under
/// `boomdrive.host.report`, and each of its examples passes the check and
/// comes back from its type as the same JSON.
#[test]
fn version_nine_holds_the_kinds_alone() {
    assert_eq!(v9::SCHEMA.number, 9);
    let names: Vec<&str> = v9::SCHEMA.files.iter().map(|(name, _)| *name).collect();
    assert_eq!(names, ["Kinds"]);
    let file: Value = serde_json::from_str(v9::SCHEMA.files[0].1).expect("the file's JSON");
    assert_eq!(file["x-permission"], "boomdrive.host.report");
    let examples = file["examples"].as_array().expect("the examples");
    assert!(!examples.is_empty(), "no example");
    for example in examples {
        check("v9.Kinds", example).unwrap_or_else(|refused| panic!("{example}: {refused}"));
        let read: v9::Kinds = serde_json::from_value(example.clone()).expect("the type reads it");
        assert_eq!(&serde_json::to_value(&read).unwrap(), example);
    }
}

/// `v9.Kinds` holds up to 256 kinds, possibly none, each a whole identity,
/// its hash, and a label of 1 to 64 characters or null.
#[test]
fn version_nines_kinds_take_their_forms() {
    let kinds = |kinds: Vec<Value>| json!({ "kinds": kinds });
    let many = |count: usize| {
        (1..=count)
            .map(|version| kind(&format!("acme/review@{version}"), Value::Null))
            .collect::<Vec<_>>()
    };
    let name = "n".repeat(64);
    for (case, taken) in [
        ("no kind", kinds(vec![])),
        (
            "no label",
            kinds(vec![kind("boomdrive/research@1", Value::Null)]),
        ),
        (
            "a label of 64 characters",
            kinds(vec![kind("acme/review@12", "l".repeat(64).into())]),
        ),
        (
            "names of 64 characters",
            kinds(vec![kind(&format!("{name}/{name}@1"), Value::Null)]),
        ),
        ("256 kinds", kinds(many(256))),
    ] {
        check("v9.Kinds", &taken).unwrap_or_else(|refused| panic!("{case}: {refused}"));
    }

    let mut unlabeled = kind("acme/review@1", Value::Null);
    unlabeled.as_object_mut().expect("a kind").remove("label");
    let mut unhashed = kind("acme/review@1", Value::Null);
    unhashed["hash"] = "sha256:ab12".into();
    let mut drive = kinds(vec![]);
    drive["drive"] = "atlas".into();
    for (case, refused, at) in [
        ("257 kinds", kinds(many(257)), "/kinds"),
        (
            "no version",
            kinds(vec![kind("acme/review", Value::Null)]),
            "/kinds/0/kind",
        ),
        (
            "version 0",
            kinds(vec![kind("acme/review@0", Value::Null)]),
            "/kinds/0/kind",
        ),
        (
            "a name of 65 characters",
            kinds(vec![kind(&format!("acme/{name}n@1"), Value::Null)]),
            "/kinds/0/kind",
        ),
        (
            "an empty label",
            kinds(vec![kind("acme/review@1", "".into())]),
            "/kinds/0/label",
        ),
        (
            "a label of 65 characters",
            kinds(vec![kind("acme/review@1", "l".repeat(65).into())]),
            "/kinds/0/label",
        ),
        (
            "a kind with no label field",
            kinds(vec![unlabeled]),
            "/kinds/0",
        ),
        ("a short hash", kinds(vec![unhashed]), "/kinds/0/hash"),
        ("a field `drive` beside the kinds", drive, "v9.Kinds"),
    ] {
        let words = check("v9.Kinds", &refused)
            .expect_err(&format!("the check takes {case}"))
            .to_string();
        assert!(
            words.contains("v9.Kinds") && words.contains(at),
            "{case}: {words}"
        );
    }
}

/// `v10.rs` stands apart only while the pinned copy lacks version 10, as
/// `v9.rs` does.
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
    for (name, part, value) in [
        ("RelayAsked", "key", json!("AAAA")),
        ("RelayAsked", "nonce", json!("AAAA")),
        ("RelayAsked", "place", json!("fix--one")),
        ("RelayAsked", "wake", json!("yes")),
        ("RelayOffered", "signature", json!("AAAA")),
        ("RelayRefused", "reason", json!("because")),
        ("RelayEnded", "reason", json!("because")),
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
