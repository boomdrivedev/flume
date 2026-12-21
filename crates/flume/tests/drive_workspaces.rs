//! A drive's workspace goes with its drive
//! (flume-host-keeps-one-vs-code-workspace-for-each-drive-where-asked):
//! each kept repository's clone records the word of the drive that keeps
//! it, and once a drive has left host.toml and no clone records it, the
//! keep removes the drive's workspace at the root of the main checkouts,
//! and no other. These are the cases whose clones record their drives in
//! git; which workspace a keep takes of the clones it found is proven by
//! units in `src/host/checkouts/mod.rs`.

mod common;

use common::checkouts::{drives, keeping, Host as Scratch};
use flume::host::checkouts::Outcome;
use std::fs;
use std::path::PathBuf;

/// The drive the clone of `address` records, `boomdrive.drive` in its
/// bare repository's own configuration.
fn recorded_drive(scratch: &Scratch, address: &str) -> String {
    scratch.git(
        &scratch.clone_of(address),
        &["config", "--local", "--get", "boomdrive.drive"],
    )
}

/// drive-workspaces' "The drive recorded": the clone records the drive
/// its repository is kept in, and the one it is kept in next where that
/// changes, saying nothing.
#[test]
fn the_clone_records_its_drive() {
    let scratch = Scratch::new();
    scratch.origin("agentplot/flume");

    let (outcome, _) = scratch.keep(&keeping(&["agentplot/flume"]));

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(recorded_drive(&scratch, "agentplot/flume"), "home");

    let (outcome, lines) = scratch.keep(&drives(&[("work", &["agentplot/flume"])]));

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, [] as [String; 0], "a record is said nowhere");
    assert_eq!(recorded_drive(&scratch, "agentplot/flume"), "work");
}

/// `drive`'s workspace at the default root.
fn workspace(scratch: &Scratch, drive: &str) -> PathBuf {
    scratch.home.join(format!("Code/{drive}.code-workspace"))
}

/// The line a keep says when it removes the workspace of the departed
/// drive `drive`.
fn taken(scratch: &Scratch, drive: &str) -> String {
    format!(
        "workspace removed at {}: its drive {drive} has left host.toml",
        workspace(scratch, drive).display()
    )
}

const REMOVED: &str = "agentplot/flume: removed: view";

/// Keeps `agentplot/flume` in the drive `home` for one keep that asks for
/// the workspaces, and gives its view.
fn kept_in_home(scratch: &Scratch) -> PathBuf {
    scratch.origin("agentplot/flume");
    let (outcome, _) = scratch.keep(&drives(&[("home", &["agentplot/flume"])]).asking());
    assert_eq!(outcome, Outcome::Kept);
    assert!(workspace(scratch, "home").is_file(), "no workspace written");
    scratch.home.join("Code/agentplot/flume")
}

/// drive-workspaces' "The drive's last checkout": the keep that removes
/// it removes the drive's workspace too, the clone left, and the next keep
/// says nothing.
#[test]
fn the_drives_last_view() {
    let scratch = Scratch::new();
    let view = kept_in_home(&scratch);

    let (outcome, lines) = scratch.keep(&drives(&[]).asking());

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, [REMOVED.to_string(), taken(&scratch, "home")]);
    assert!(!view.exists(), "the view is left");
    assert!(
        scratch.clone_of("agentplot/flume").exists(),
        "the clone is removed"
    );
    assert!(
        !workspace(&scratch, "home").exists(),
        "the workspace is left"
    );

    let (outcome, lines) = scratch.keep(&drives(&[]).asking());
    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, [] as [String; 0]);
}

/// drive-workspaces' "A checkout still holding work": the workspace waits
/// for the keep that removes the drive's last view.
#[test]
fn a_view_still_holding_work() {
    let scratch = Scratch::new();
    let view = kept_in_home(&scratch);
    let file = workspace(&scratch, "home");
    let before = fs::read(&file).expect("the workspace");
    fs::write(view.join("README"), "mine\n").expect("a change in the view");

    let (outcome, lines) = scratch.keep(&drives(&[]).asking());

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(
        lines,
        ["agentplot/flume: left: held by the view's changes in 1 file"]
    );
    assert_eq!(fs::read(&file).expect("the workspace"), before);

    scratch.git(&view, &["checkout", "--", "README"]);
    let (outcome, lines) = scratch.keep(&drives(&[]).asking());

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, [REMOVED.to_string(), taken(&scratch, "home")]);
    assert!(!file.exists(), "the workspace is left");
}

/// drive-workspaces' "Not asked for": where the host's own host.toml no
/// longer asks for workspaces, the departed drive's workspace is left as
/// it was, while its view is removed and its clone left.
#[test]
fn a_departed_drives_workspace_not_asked_for() {
    let scratch = Scratch::new();
    let view = kept_in_home(&scratch);
    let file = workspace(&scratch, "home");
    let before = fs::read(&file).expect("the workspace");

    let (outcome, lines) = scratch.keep(&drives(&[]));

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, [REMOVED]);
    assert!(!view.exists(), "the view is left");
    assert!(
        scratch.clone_of("agentplot/flume").exists(),
        "the clone is removed"
    );
    assert_eq!(fs::read(&file).expect("the workspace"), before);
}
