//! The one decision of whether flume-host-socket's generated Rust is fresh:
//! it is what weir's generator writes from the socket's schema,
//! `sockets/flume-host/` of the pinned copy of the published schemas that
//! `FLUME_PUBLISHED_SCHEMAS` names
//! (a-tool-builds-each-schema-only-from-its-pinned-set,
//! each-stores-events-have-one-schema-and-one-generator). The task
//! `host-socket:schema-generated` makes it through this example's `main`,
//! and the crate's tests make it, and read the schema, through this file.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use weir_schema::{check, generate, Form, Outputs};

/// The variable that names the pinned copy, which flume's devenv shell
/// sets (devenv.nix).
pub const VARIABLE: &str = "FLUME_PUBLISHED_SCHEMAS";

/// The folder weir writes the crate's Rust into: `src/generated/`.
pub fn generated() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/generated")
}

/// The socket's folder, `sockets/flume-host/`, of the pinned copy that
/// `value`, the variable's value, names. It is an error naming the
/// variable and the devenv shell where `value` is unset or empty.
pub fn socket(value: Option<&OsStr>) -> Result<PathBuf, String> {
    match value {
        Some(value) if !value.is_empty() => Ok(PathBuf::from(value).join("sockets/flume-host")),
        _ => Err(format!(
            "{VARIABLE} is unset or empty: it names the pinned copy of the published schemas, \
             which flume's devenv shell sets; run this in the devenv shell, \
             `devenv shell -- <command>`"
        )),
    }
}

/// The socket's folder of the pinned copy that the environment names, which
/// the crate's tests read.
#[allow(dead_code)]
pub fn pinned() -> Result<PathBuf, String> {
    socket(std::env::var_os(VARIABLE).as_deref())
}

fn outputs(rust: &Path) -> Outputs<'_> {
    Outputs {
        form: Form::Store,
        rust: Some(rust),
        typescript: None,
    }
}

/// Each file of the folder `rust` that differs from what weir writes from
/// the pinned copy that `value` names, is missing, or names no version, by
/// its path, with how. weir writes the Rust in memory and compares, so the
/// check writes nothing and needs no network, no `weir` binary and no Node.
/// It is an error where `value` is unset or empty, checking nothing, and
/// where weir cannot read or refuses the schema.
pub fn differences(value: Option<&OsStr>, rust: &Path) -> Result<Vec<String>, String> {
    check(&socket(value)?, &outputs(rust))
        .map(|found| found.iter().map(ToString::to_string).collect())
        .map_err(|failure| format!("weir could not check the schema: {failure}"))
}

/// Writes the folder `rust` as weir's generator writes it from the pinned
/// copy that `value` names.
pub fn write(value: Option<&OsStr>, rust: &Path) -> Result<(), String> {
    generate(&socket(value)?, &outputs(rust))
        .map_err(|failure| format!("weir could not write the Rust: {failure}"))
}
