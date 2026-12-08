//! The generated Rust is what weir's generator writes from the socket's
//! schema, held through weir's own check, so the gate needs no `weir`
//! binary and no Node (each-stores-events-have-one-schema-and-one-generator).

use std::path::{Path, PathBuf};
use weir_schema::{check, Form, Outputs};

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Each file of `rust` that differs from what weir writes from the schema,
/// by its name, with how.
fn differences(rust: &Path) -> Vec<String> {
    let outputs = Outputs {
        form: Form::Store,
        rust: Some(rust),
        typescript: None,
    };
    check(&crate_dir().join("schema"), &outputs)
        .unwrap_or_else(|failure| panic!("weir could not check the schema: {failure}"))
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// A scratch folder of this test's own under the target folder, emptied.
fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the scratch folder");
    dir
}

#[test]
fn the_generated_rust_is_what_weir_writes() {
    let generated = crate_dir().join("src/generated");
    assert_eq!(differences(&generated), Vec::<String>::new());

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
        ["mod.rs", "v1.rs", "v2.rs", "v3.rs", "v4.rs"],
        "the generated files"
    );

    // A copy with one byte of a version's file changed is named, by that
    // file alone.
    for changed in ["v1.rs", "v2.rs", "v3.rs", "v4.rs"] {
        let copy = scratch(&format!("host-socket-generated-changed-{changed}"));
        for name in &files {
            std::fs::copy(generated.join(name), copy.join(name)).expect("a copy");
        }
        let mut bytes = std::fs::read(copy.join(changed)).expect(changed);
        let last = bytes.len() - 1;
        bytes[last] = if bytes[last] == b'\n' { b' ' } else { b'\n' };
        std::fs::write(copy.join(changed), bytes).expect("a file changed");
        let named = differences(&copy);
        assert_eq!(named.len(), 1, "{changed}: {named:?}");
        assert!(
            named[0].contains(changed) && named[0].contains("differs"),
            "{changed}: {named:?}"
        );
    }
}
