//! Each drive's VS Code workspace as a keep keeps it beside the clones
//! that record their drives: a dropped repository's and a moved one's
//! (flume-host-keeps-one-vs-code-workspace-for-each-drive-where-asked).
//! The rest of the workspaces' behaviour is proven by units in
//! `src/host/checkouts/mod.rs` and `src/host/checkouts/code_workspace.rs`,
//! which run no git.

mod common;

use common::checkouts::{drives, keeping, Host as Scratch};
use flume::host::checkouts::Outcome;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

/// `drive`'s workspace at the default root.
fn workspace(scratch: &Scratch, drive: &str) -> PathBuf {
    scratch
        .home
        .join("Code")
        .join(format!("{drive}.code-workspace"))
}

/// The JSON the file at `path` holds.
fn json(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).expect("the workspace")).expect("JSON")
}

/// The line a keep says when it writes the workspace `file` with
/// `folders`.
fn written(file: &Path, folders: &str) -> String {
    format!("workspace written at {}: {folders}", file.display())
}

/// The lines among `lines` that name a workspace.
fn of_workspaces(lines: &[String]) -> Vec<&String> {
    lines
        .iter()
        .filter(|line| line.starts_with("workspace "))
        .collect()
}

/// drive-workspaces' "A dropped repository": the drive's workspace is
/// written without it, though its view, still holding a change, is left
/// as it was.
#[test]
fn a_dropped_repository_leaves_its_workspace() {
    let scratch = Scratch::new();
    scratch.origin("agentplot/flume");
    scratch.origin("agentplot/eddy");
    scratch.keep(&keeping(&["agentplot/flume", "agentplot/eddy"]).asking());
    let eddy = scratch.home.join("Code/agentplot/eddy");
    let put = scratch.git(&eddy, &["rev-parse", "HEAD"]);
    fs::write(eddy.join("README"), "mine\n").expect("a change in the view");

    let (outcome, lines) = scratch.keep(&keeping(&["agentplot/flume"]).asking());

    let file = workspace(&scratch, "home");
    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(
        lines,
        [
            "agentplot/eddy: left: held by the view's changes in 1 file".to_string(),
            written(&file, "agentplot/flume"),
        ]
    );
    assert_eq!(json(&file)["folders"], json!([{"path": "agentplot/flume"}]));
    assert_eq!(
        fs::read_to_string(eddy.join("README")).expect("the change"),
        "mine\n"
    );
    assert_eq!(scratch.git(&eddy, &["rev-parse", "HEAD"]), put);
}

/// drive-workspaces' "A repository moved to another drive": it leaves
/// the first drive's workspace for the other's, and its clone and view
/// stay as they were.
#[test]
fn a_repository_moved_to_another_drive() {
    let scratch = Scratch::new();
    scratch.origin("agentplot/flume");
    scratch.origin("agentplot/eddy");
    scratch.keep(&keeping(&["agentplot/flume", "agentplot/eddy"]).asking());
    let eddy = scratch.home.join("Code/agentplot/eddy");
    let put = scratch.git(&eddy, &["rev-parse", "HEAD"]);

    let (outcome, lines) = scratch.keep(
        &drives(&[
            ("home", &["agentplot/flume"]),
            ("work", &["agentplot/eddy"]),
        ])
        .asking(),
    );

    let home = workspace(&scratch, "home");
    let work = workspace(&scratch, "work");
    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(json(&home)["folders"], json!([{"path": "agentplot/flume"}]));
    assert_eq!(json(&work)["folders"], json!([{"path": "agentplot/eddy"}]));
    assert_eq!(
        of_workspaces(&lines),
        [
            &written(&home, "agentplot/flume"),
            &written(&work, "agentplot/eddy"),
        ]
    );
    assert_eq!(scratch.git(&eddy, &["rev-parse", "HEAD"]), put);
    assert!(scratch.clone_of("agentplot/eddy").exists());
}
