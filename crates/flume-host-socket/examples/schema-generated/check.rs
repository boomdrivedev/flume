//! The one decision of whether flume-host-socket's generated Rust is fresh:
//! it is what weir's generator writes from the socket's schema, the
//! version folders of `sockets/flume-host/` in the pinned copy of the
//! published schemas that `FLUME_PUBLISHED_SCHEMAS` names
//! (a-tool-builds-each-schema-only-from-its-pinned-set,
//! each-stores-events-have-one-schema-and-one-generator). The task
//! `host-socket:schema-generated` makes it through this example's `main`,
//! and the crate's tests make it, and read the version folders, through
//! this file.
//!
//! weir-schema at flume's revision reads every entry of a schema's folder
//! and refuses `marks.json` as no version, so the version folders, and no
//! other entry, are copied into a scratch folder under the target folder,
//! and weir reads them there.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use weir_schema::{check, generate, Form, Outputs};

/// The variable that names the pinned copy, which flume's devenv shell
/// sets (devenv.nix).
pub const VARIABLE: &str = "FLUME_PUBLISHED_SCHEMAS";

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The folder weir writes the crate's Rust into: `src/generated/`.
pub fn generated() -> PathBuf {
    crate_dir().join("src/generated")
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

/// The socket's folder of the pinned copy that the environment names.
pub fn pinned() -> Result<PathBuf, String> {
    socket(std::env::var_os(VARIABLE).as_deref())
}

/// Whether `name` is a version's folder, `v<N>`.
fn is_version(name: &str) -> bool {
    name.strip_prefix('v')
        .is_some_and(|number| !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()))
}

/// Copies each version folder `v<N>` of `socket`, and no other entry, into
/// `scratch`, emptied first, and gives `scratch`: the folder weir reads.
pub fn versions(socket: &Path, scratch: &Path) -> Result<PathBuf, String> {
    let _ = std::fs::remove_dir_all(scratch);
    std::fs::create_dir_all(scratch).map_err(|error| format!("{}: {error}", scratch.display()))?;
    let entries =
        std::fs::read_dir(socket).map_err(|error| format!("{}: {error}", socket.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| format!("{}: {error}", socket.display()))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if !is_version(&name) || !entry.path().is_dir() {
            continue;
        }
        let into = scratch.join(&name);
        std::fs::create_dir_all(&into).map_err(|error| format!("{}: {error}", into.display()))?;
        let files = std::fs::read_dir(entry.path())
            .map_err(|error| format!("{}: {error}", entry.path().display()))?;
        for file in files {
            let file = file.map_err(|error| format!("{}: {error}", entry.path().display()))?;
            let to = into.join(file.file_name());
            // Read and written, so the copy is writable wherever the
            // pinned copy, in the Nix store, is not.
            let bytes = std::fs::read(file.path())
                .map_err(|error| format!("{}: {error}", file.path().display()))?;
            std::fs::write(&to, bytes).map_err(|error| format!("{}: {error}", to.display()))?;
        }
    }
    Ok(scratch.to_path_buf())
}

fn outputs(rust: &Path) -> Outputs<'_> {
    Outputs {
        form: Form::Store,
        rust: Some(rust),
        typescript: None,
    }
}

/// Each file of the folder `rust` that differs from what weir writes from
/// the version folders of the pinned copy that `value` names, is missing,
/// or names no version, by its path, with how, the version folders copied
/// into `scratch`. weir writes the Rust in memory and compares, so the
/// check writes nothing beside the scratch folder and needs no network, no
/// `weir` binary and no Node. It is an error where `value` is unset or
/// empty, checking nothing, and where weir cannot read or refuses the
/// schema.
pub fn differences(
    value: Option<&OsStr>,
    rust: &Path,
    scratch: &Path,
) -> Result<Vec<String>, String> {
    let schema = versions(&socket(value)?, scratch)?;
    check(&schema, &outputs(rust))
        .map(|found| found.iter().map(ToString::to_string).collect())
        .map_err(|failure| format!("weir could not check the schema: {failure}"))
}

/// Writes the folder `rust` as weir's generator writes it from the version
/// folders of the pinned copy that `value` names, copied into `scratch`.
pub fn write(value: Option<&OsStr>, rust: &Path, scratch: &Path) -> Result<(), String> {
    let schema = versions(&socket(value)?, scratch)?;
    generate(&schema, &outputs(rust))
        .map_err(|failure| format!("weir could not write the Rust: {failure}"))
}
