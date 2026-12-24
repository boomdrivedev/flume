//! The generated Rust is what weir's generator writes from the version
//! folders of the pinned copy of the published schemas, decided by the one
//! check `host-socket:schema-generated` runs in the gate, which this test
//! takes from the example's own file, so the gate needs no `weir` binary
//! and no Node (each-stores-events-have-one-schema-and-one-generator,
//! a-tool-builds-each-schema-only-from-its-pinned-set).

// The example's check, whole: this test calls some of it.
#[allow(dead_code)]
#[path = "../examples/schema-generated/check.rs"]
mod check;

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// A scratch folder of this test's own under the target folder, emptied.
fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the scratch folder");
    dir
}

/// Each file of `rust` that differs from what weir writes from the pinned
/// copy that the devenv shell names, by its name, with how; the version
/// folders copied into the scratch folder `name`.
fn differences(rust: &Path, name: &str) -> Vec<String> {
    let value = std::env::var_os(check::VARIABLE);
    let into = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    check::differences(value.as_deref(), rust, &into).unwrap_or_else(|why| panic!("{why}"))
}

/// host-socket-schema's "weir reads the schema", "Alike", "A file changed
/// by hand" and "Alike with version 7", version 8's among them.
#[test]
fn the_generated_rust_is_what_weir_writes() {
    let generated = check::generated();
    assert_eq!(
        differences(&generated, "host-socket-generated-schema"),
        Vec::<String>::new()
    );

    let mut files: Vec<String> = std::fs::read_dir(&generated)
        .expect("the generated folder")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    files.sort();
    assert_eq!(
        files,
        ["mod.rs", "v1.rs", "v2.rs", "v3.rs", "v4.rs", "v5.rs", "v6.rs", "v7.rs", "v8.rs"],
        "the generated files"
    );

    // A copy with one byte of a version's file changed is named, by that
    // file alone.
    for changed in [
        "v1.rs", "v2.rs", "v3.rs", "v4.rs", "v5.rs", "v6.rs", "v7.rs", "v8.rs",
    ] {
        let copy = scratch(&format!("host-socket-generated-changed-{changed}"));
        for name in &files {
            std::fs::copy(generated.join(name), copy.join(name)).expect("a copy");
        }
        let mut bytes = std::fs::read(copy.join(changed)).expect(changed);
        let last = bytes.len() - 1;
        bytes[last] = if bytes[last] == b'\n' { b' ' } else { b'\n' };
        std::fs::write(copy.join(changed), bytes).expect("a file changed");
        let named = differences(&copy, &format!("host-socket-generated-schema-{changed}"));
        assert_eq!(named.len(), 1, "{changed}: {named:?}");
        assert!(
            named[0].contains(changed) && named[0].contains("differs"),
            "{changed}: {named:?}"
        );
    }
}

/// host-socket-schema's "No pinned copy named": the check, with
/// `FLUME_PUBLISHED_SCHEMAS` given as unset and then as empty, fails
/// naming the variable and the devenv shell, and copies and checks
/// nothing.
#[test]
fn the_check_names_the_variable_where_it_is_unset() {
    let generated = check::generated();
    for (case, value) in [("unset", None), ("empty", Some(OsStr::new("")))] {
        let into = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("host-socket-generated-variable-{case}"));
        let _ = std::fs::remove_dir_all(&into);
        let why = check::differences(value, &generated, &into)
            .expect_err("a check with no pinned copy named fails");
        assert!(
            why.contains("FLUME_PUBLISHED_SCHEMAS") && why.contains("devenv shell"),
            "{case}: {why}"
        );
        assert!(!into.exists(), "{case}: the check copied the schema");
        let why = check::write(value, &into.join("rust"), &into)
            .expect_err("a write with no pinned copy named fails");
        assert!(why.contains("FLUME_PUBLISHED_SCHEMAS"), "{case}: {why}");
        assert!(!into.exists(), "{case}: the write wrote");
    }
}

/// host-socket-schema's "No schema folder of flume's own": the crate holds
/// no `schema/` folder and no JSON Schema file
/// (a-tool-builds-each-schema-only-from-its-pinned-set).
#[test]
fn the_crate_holds_no_schema_of_its_own() {
    let root = crate_dir();
    assert!(!root.join("schema").exists(), "the crate holds schema/");
    let mut folders = vec![root];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).expect("a folder of the crate") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                folders.push(path);
            } else {
                assert!(
                    !path.to_string_lossy().ends_with(".schema.json"),
                    "the crate holds {}",
                    path.display()
                );
            }
        }
    }
}
