//! Version 9 of the socket, which the cloud has defined and the pinned copy
//! does not hold yet: its message, its forms, and the end of the folder that
//! holds it apart.

use crate::pinned;
use flume_host_socket::{check, v9};
use serde_json::{json, Value};

/// A kind as version 9 carries it, at a hash of 64 hex digits.
fn kind(identity: &str, label: Value) -> Value {
    json!({ "kind": identity, "hash": format!("sha256:{}", "0a".repeat(32)), "label": label })
}

/// `src/unpublished/` stands only while the pinned copy lacks version 9.
/// Once the pin holds it, weir writes `v9.rs` into `src/generated/`, and the
/// folder goes (a-tool-builds-each-schema-only-from-its-pinned-set).
#[test]
fn version_nine_stands_apart_only_while_the_pinned_copy_lacks_it() {
    let schema = pinned::pinned().unwrap_or_else(|why| panic!("{why}"));
    assert!(
        !schema.join("v9").exists(),
        "the pinned copy holds version 9: write src/generated/ again, give v9 from it, and remove src/unpublished/"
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
