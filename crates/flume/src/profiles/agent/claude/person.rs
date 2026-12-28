//! The person's own instruction file in a listed start, whole: the text of
//! the `CLAUDE.md` of the account's configuration home, which goes first in
//! the file of the start's standing prompt. It binds each agent of the
//! account and changes least, so all of them share their beginning. No
//! folder is added to the session for it, since the program asks its person
//! whether they trust one that it has not worked in
//! (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name,
//! an-agents-standing-prompt-holds-the-goals-intent-standing-instructions-and-settings-in-that-order).
//!
//! The program takes in what an `@` import of such a file names only where
//! it loads the file itself. flume takes none in, and the start's record
//! names each that it left out ([`left_out`]).

use flume_seams::{Layer, Missing, Named, What, Why};
use std::io::ErrorKind;
use std::path::Path;

/// The file's name in the home.
pub const FILE: &str = "CLAUDE.md";

/// The text of the file of `home`, none where it has none or an empty one;
/// or why the start is refused, naming the file: its instructions would be
/// left out unseen.
pub fn text(home: Option<&Path>) -> Result<Option<String>, String> {
    let Some(file) = home.map(|home| home.join(FILE)) else {
        return Ok(None);
    };
    match std::fs::read_to_string(&file) {
        Ok(text) => Ok(Some(text).filter(|text| !text.trim().is_empty())),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!(
            "the person's instructions, {}, do not read: {error}",
            file.display()
        )),
    }
}

/// Each import of `text`, the file of `home`, that the program would take in
/// and the start does not: a word that begins with `@` outside code and
/// names a file that is there. `login` is the host user's home.
pub fn left_out(text: &str, home: &Path, login: Option<&Path>) -> Vec<Missing> {
    // The program reads a path from where the file's link leads.
    let folder = std::fs::canonicalize(home.join(FILE))
        .ok()
        .and_then(|file| file.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| home.to_path_buf());
    let stands = |path: &str| match (path.strip_prefix("~/"), login) {
        (Some(rest), Some(login)) => login.join(rest).is_file(),
        (Some(_), None) => false,
        (None, _) => folder.join(path).is_file() || home.join(path).is_file(),
    };
    let mut names: Vec<&str> = vec![];
    let mut fence: Option<&str> = None;
    for line in text.lines() {
        let start = line.trim_start();
        let mark = ["```", "~~~"]
            .into_iter()
            .find(|mark| start.starts_with(mark));
        match (fence, mark) {
            (Some(open), Some(mark)) if open == mark => fence = None,
            (None, Some(mark)) => fence = Some(mark),
            (None, None) => {
                // Every second part between backticks is code.
                let words = line.split('`').step_by(2).flat_map(str::split_whitespace);
                for path in words.filter_map(|word| word.strip_prefix('@')) {
                    let path = path.split('#').next().unwrap_or(path);
                    if !path.is_empty() && !names.contains(&path) && stands(path) {
                        names.push(path);
                    }
                }
            }
            _ => {}
        }
    }
    names
        .into_iter()
        .map(|path| Missing {
            what: What::Import,
            named: Named::new(format!("@{path}"), Layer::Account),
            why: Why::NotTakenIn,
        })
        .collect()
}
