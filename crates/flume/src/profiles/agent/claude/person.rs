//! The person's own instruction file in a listed start, whole: a folder of
//! the start's own holds one link, to the `CLAUDE.md` of the account's
//! configuration home, and `--add-dir` gives that folder, never the home,
//! which it would let the agent read and write
//! (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).

use std::path::{Path, PathBuf};

/// The option that gives the folder.
pub const FLAG: &str = "--add-dir";

/// The variable, `1`, that has the program read instructions from the
/// folder.
pub const VARIABLE: &str = "CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD";

/// The file's name, in the home and in the folder.
pub const FILE: &str = "CLAUDE.md";

/// The folder under a start's own `dir`.
pub fn folder(dir: &Path) -> PathBuf {
    dir.join("person")
}

/// The file of `home`, where it stands.
pub fn file(home: Option<&Path>) -> Option<PathBuf> {
    home.map(|home| home.join(FILE))
        .filter(|file| file.is_file())
}
