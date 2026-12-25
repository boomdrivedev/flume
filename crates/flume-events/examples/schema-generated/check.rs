//! The one decision of whether flume-events' generated Rust is fresh: it is
//! what weir's generator writes from the crate's schema now
//! (each-stores-events-have-one-schema-and-one-generator). The task
//! `events:schema-generated` makes it through this example's `main`, and
//! `tests/events/generated.rs` makes it through this file.

use std::path::{Path, PathBuf};
use weir_schema::{check, Form, Outputs};

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The folder weir writes the crate's Rust into: `src/generated/`.
pub fn generated() -> PathBuf {
    crate_dir().join("src/generated")
}

/// Each file of the folder `rust` that differs from what weir writes from
/// `schema/`, is missing, or names no version, by its path, with how. weir
/// writes the Rust in memory and compares, so the check writes nothing and
/// needs no network, no `weir` binary and no Node. It is an error where
/// weir cannot read or refuses the schema.
pub fn differences(rust: &Path) -> Result<Vec<String>, String> {
    let outputs = Outputs {
        form: Form::Store,
        rust: Some(rust),
        typescript: None,
    };
    check(&crate_dir().join("schema"), &outputs)
        .map(|found| found.iter().map(ToString::to_string).collect())
        .map_err(|failure| format!("weir could not check the schema: {failure}"))
}
