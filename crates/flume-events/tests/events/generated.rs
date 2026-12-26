//! The generated Rust is what weir's generator writes from the store's
//! folder of the pinned copy of the published schemas, decided by the one
//! check `events:schema-generated` runs in the gate, which this test takes
//! from the example's own file
//! (each-stores-events-have-one-schema-and-one-generator,
//! a-tool-builds-each-schema-only-from-its-pinned-set).

use crate::pinned as check;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// A scratch folder of this test's own under the target folder, emptied.
fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the scratch folder");
    dir
}

/// Each file of `rust` that differs from what weir writes for `store` from
/// the pinned copy that the devenv shell names, by its name, with how.
fn differences(store: check::Store, rust: &Path) -> Vec<String> {
    let value = std::env::var_os(check::VARIABLE);
    store
        .differences(value.as_deref(), rust)
        .unwrap_or_else(|why| panic!("{why}"))
}

#[test]
fn the_generated_rust_is_what_weir_writes() {
    for (store, versions) in [
        (check::DRIVE, flume_events::VERSIONS),
        (check::HOST, flume_events::host::VERSIONS),
    ] {
        let generated = store.generated();
        assert_eq!(differences(store, &generated), Vec::<String>::new());

        // weir writes each version in a file of its own.
        let files: Vec<String> = std::iter::once("mod.rs".to_string())
            .chain(versions.iter().map(|version| format!("v{version}.rs")))
            .collect();
        for name in &files {
            assert!(generated.join(name).is_file(), "{name}");
        }

        // A copy with one byte of one version's file changed is named, by that
        // file alone.
        for changed in &files[1..] {
            let copy = scratch(&format!(
                "{}-changed-{changed}",
                store.rust.replace('/', "-")
            ));
            for name in &files {
                std::fs::copy(generated.join(name), copy.join(name)).expect("a copy");
            }
            let mut bytes = std::fs::read(copy.join(changed)).expect("the version's file");
            let last = bytes.len() - 1;
            bytes[last] = if bytes[last] == b'\n' { b' ' } else { b'\n' };
            std::fs::write(copy.join(changed), bytes).expect("a file changed");
            let named = differences(store, &copy);
            assert_eq!(named.len(), 1, "{named:?}");
            assert!(
                named[0].contains(changed) && named[0].contains("differs"),
                "{named:?}"
            );
        }
    }
    assert_eq!(flume_events::VERSIONS, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
    assert_eq!(flume_events::host::VERSIONS, [1]);
}

/// drive-store-schema's "No pinned copy named": the check, with
/// `FLUME_PUBLISHED_SCHEMAS` given as unset and then as empty, fails naming
/// the variable and the devenv shell, and checks nothing; and so does the
/// write, which writes nothing.
#[test]
fn the_check_names_the_variable_where_it_is_unset() {
    let store = check::DRIVE;
    let generated = store.generated();
    for (case, value) in [("unset", None), ("empty", Some(OsStr::new("")))] {
        let why = store
            .differences(value, &generated)
            .expect_err("a check with no pinned copy named fails");
        assert!(
            why.contains("FLUME_PUBLISHED_SCHEMAS") && why.contains("devenv shell"),
            "{case}: {why}"
        );
        let into = scratch(&format!("generated-variable-{case}")).join("rust");
        let why = store
            .write(value, &into)
            .expect_err("a write with no pinned copy named fails");
        assert!(why.contains("FLUME_PUBLISHED_SCHEMAS"), "{case}: {why}");
        assert!(!into.exists(), "{case}: the write wrote");
    }
}

/// drive-store-schema's "No schema folder of flume's own": the crate holds
/// no `schema/` folder and no JSON Schema file
/// (a-tool-builds-each-schema-only-from-its-pinned-set).
#[test]
fn the_crate_holds_no_schema_of_its_own() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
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
