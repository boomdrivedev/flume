//! The generated Rust is what weir's generator writes from the store's
//! folder of the pinned copy of the published schemas, decided by the one
//! check `events:schema-generated` runs in the gate, which this test takes
//! from the example's own file
//! (each-stores-events-have-one-schema-and-one-generator,
//! a-tool-builds-each-schema-only-from-its-pinned-set).

// The example's check, whole: this test calls some of it.
#[allow(dead_code)]
#[path = "../examples/schema-generated/check.rs"]
mod check;

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// A scratch folder of this test's own under the target folder, emptied.
fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the scratch folder");
    dir
}

/// Each file of `rust` that differs from what weir writes from the pinned
/// copy that the devenv shell names, by its name, with how.
fn differences(rust: &Path) -> Vec<String> {
    let value = std::env::var_os(check::VARIABLE);
    check::differences(value.as_deref(), rust).unwrap_or_else(|why| panic!("{why}"))
}

#[test]
fn the_generated_rust_is_what_weir_writes() {
    let generated = check::generated();
    assert_eq!(differences(&generated), Vec::<String>::new());

    // weir reads versions 1, 2, 3, 4 and 5, and writes each in a file of
    // its own.
    assert_eq!(flume_events::VERSIONS, [1, 2, 3, 4, 5]);
    let files = ["mod.rs", "v1.rs", "v2.rs", "v3.rs", "v4.rs", "v5.rs"];
    for name in files {
        assert!(generated.join(name).is_file(), "{name}");
    }

    // A copy with one byte of one version's file changed is named, by that
    // file alone.
    for changed in ["v1.rs", "v2.rs", "v3.rs", "v4.rs", "v5.rs"] {
        let copy = scratch(&format!("generated-changed-{changed}"));
        for name in files {
            std::fs::copy(generated.join(name), copy.join(name)).expect("a copy");
        }
        let mut bytes = std::fs::read(copy.join(changed)).expect(changed);
        let last = bytes.len() - 1;
        bytes[last] = if bytes[last] == b'\n' { b' ' } else { b'\n' };
        std::fs::write(copy.join(changed), bytes).expect("a file changed");
        let named = differences(&copy);
        assert_eq!(named.len(), 1, "{named:?}");
        assert!(
            named[0].contains(changed) && named[0].contains("differs"),
            "{named:?}"
        );
    }
}

/// drive-store-schema's "No pinned copy named": the check, with
/// `FLUME_PUBLISHED_SCHEMAS` given as unset and then as empty, fails naming
/// the variable and the devenv shell, and checks nothing; and so does the
/// write, which writes nothing.
#[test]
fn the_check_names_the_variable_where_it_is_unset() {
    let generated = check::generated();
    for (case, value) in [("unset", None), ("empty", Some(OsStr::new("")))] {
        let why = check::differences(value, &generated)
            .expect_err("a check with no pinned copy named fails");
        assert!(
            why.contains("FLUME_PUBLISHED_SCHEMAS") && why.contains("devenv shell"),
            "{case}: {why}"
        );
        let into = scratch(&format!("generated-variable-{case}")).join("rust");
        let why = check::write(value, &into).expect_err("a write with no pinned copy named fails");
        assert!(why.contains("FLUME_PUBLISHED_SCHEMAS"), "{case}: {why}");
        assert!(!into.exists(), "{case}: the write wrote");
    }
}
