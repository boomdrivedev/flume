//! A repository that no drive keeps any more: its clone is never fetched
//! by flume host, and its main checkout, its view, is removed once
//! neither holds work the forge lacks, the clone's records forgotten, and
//! left and named until then. flume host removes no clone. Its view's
//! owner folder is taken only when it is empty. While an account's
//! `host.toml` does not read, nothing is let go
//! (flume-host-keeps-a-main-checkout-of-each-repository).

mod common;

use common::checkouts::{account, drives, keeping, Host as Scratch};
use flume::host::checkouts::Outcome;
use std::path::{Path, PathBuf};

/// The names of the entries in `dir`, sorted; none where it is missing.
fn entries(dir: &Path) -> Vec<String> {
    let Ok(read) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut names: Vec<String> = read
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

/// `agentplot/flume`'s view under the default root.
fn view(scratch: &Scratch) -> PathBuf {
    scratch.home.join("Code/agentplot/flume")
}

/// The workspace an earlier keeper kept in `agentplot`'s folder, under
/// the default root.
fn owners_workspace(scratch: &Scratch) -> PathBuf {
    scratch.home.join("Code/agentplot/agentplot.code-workspace")
}

/// The commit HEAD is at in `dir`.
fn head(scratch: &Scratch, dir: &Path) -> String {
    scratch.git(dir, &["rev-parse", "HEAD"])
}

/// Keeps `agentplot/flume` for one keep, which makes its view, and gives
/// the view.
fn kept(scratch: &Scratch) -> PathBuf {
    scratch.origin("agentplot/flume");
    let (outcome, _) = scratch.keep(&keeping(&["agentplot/flume"]));
    assert_eq!(outcome, Outcome::Kept);
    view(scratch)
}

/// Commits on the branch `wip` in the view, then puts the view back
/// where flume host put it, so only the clone's `wip` holds what the
/// forge lacks.
fn wip(scratch: &Scratch, view: &Path) {
    let put = head(scratch, view);
    scratch.git(view, &["switch", "--quiet", "--create", "wip"]);
    std::fs::write(view.join("wip"), "mine\n").expect("a file of the user's");
    scratch.git(view, &["add", "wip"]);
    scratch.git(view, &["commit", "--quiet", "-m", "wip"]);
    scratch.git(view, &["switch", "--quiet", "--detach", &put]);
}

const REMOVED: &str = "agentplot/flume: removed: view";

/// Whether the clone `bare` still records anything of flume host's: its
/// view's path, its commit or its drive.
fn records(scratch: &Scratch, bare: &Path) -> bool {
    scratch.holds(bare, &["config", "boomdrive.view"])
        || scratch.holds(bare, &["config", "boomdrive.drive"])
        || scratch.holds(
            bare,
            &["rev-parse", "--verify", "--quiet", "refs/boomdrive/view"],
        )
}

/// Asserts that `agentplot/flume`'s view is gone, and its clone left
/// with no record of flume host's.
fn assert_gone(scratch: &Scratch) {
    assert!(!view(scratch).exists(), "the view is left");
    let bare = scratch.clone_of("agentplot/flume");
    assert!(bare.exists(), "the clone is removed");
    assert!(!records(scratch, &bare), "the clone's records are left");
}

/// main-checkouts' "A clone flume host never kept": a clone under the
/// root of clones that records no view and no drive is left as it was,
/// and said nothing of.
#[test]
fn a_stranger_in_the_data_directory() {
    let scratch = Scratch::new();
    let origin = scratch.origin("someone/else");
    let stranger = scratch.container("someone/else");
    let bare = scratch.clone_of("someone/else");
    let first = origin.tip("main");
    origin.commit("main", "README", "two\n");

    let (outcome, lines) = scratch.keep(&keeping(&[]));

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, Vec::<String>::new());
    assert_eq!(entries(&stranger), ["else.git"]);
    assert_eq!(
        scratch.git(&bare, &["rev-parse", "refs/remotes/origin/main"]),
        first
    );
    assert!(!records(&scratch, &bare));
}

/// main-checkouts' "A branch or a place of the clone": a branch of the
/// clone's that the forge lacks holds no view, so the dropped view goes,
/// and the clone keeps the branch and is not fetched.
#[test]
fn dropped_while_holding_work() {
    let scratch = Scratch::new();
    let origin = scratch.origin("agentplot/flume");
    scratch.keep(&keeping(&["agentplot/flume"]));
    let view = view(&scratch);
    wip(&scratch, &view);
    let bare = scratch.clone_of("agentplot/flume");
    let wip = scratch.git(&bare, &["rev-parse", "refs/heads/wip"]);
    let fetched = scratch.git(&bare, &["rev-parse", "refs/remotes/origin/main"]);
    let commit = origin.commit("main", "README", "two\n");
    assert_ne!(commit, fetched);

    let (outcome, lines) = scratch.keep(&keeping(&[]));

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, [REMOVED]);
    assert_gone(&scratch);
    assert_eq!(scratch.git(&bare, &["rev-parse", "refs/heads/wip"]), wip);
    assert_eq!(
        scratch.git(&bare, &["rev-parse", "refs/remotes/origin/main"]),
        fetched,
        "a dropped clone is fetched"
    );
}

#[test]
fn dropped_with_nothing_of_its_own() {
    let scratch = Scratch::new();
    kept(&scratch);

    let (outcome, lines) = scratch.keep(&keeping(&[]));

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, [REMOVED]);
    assert_gone(&scratch);

    let (outcome, lines) = scratch.keep(&keeping(&[]));
    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, Vec::<String>::new());
}

/// main-checkouts' "Held by the checkout's work": a change in the view
/// holds it, and once the change is gone, the next keep removes it.
#[test]
fn emptied_later() {
    let scratch = Scratch::new();
    let view = kept(&scratch);
    std::fs::write(view.join("README"), "mine\n").expect("a change in the view");
    let (_, lines) = scratch.keep(&keeping(&[]));
    assert_eq!(
        lines,
        ["agentplot/flume: left: held by the view's changes in 1 file"]
    );
    scratch.git(&view, &["checkout", "--", "README"]);

    let (outcome, lines) = scratch.keep(&keeping(&[]));

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, [REMOVED]);
    assert_gone(&scratch);
}

/// main-checkouts' "The checkout's folder is not the checkout any more":
/// the folder is left untouched and the clone's records forgotten.
#[test]
fn the_views_folder_is_not_the_view_any_more() {
    let scratch = Scratch::new();
    let view = kept(&scratch);
    std::fs::remove_dir_all(&view).expect("the view removed");
    std::fs::create_dir_all(&view).expect("a folder of the user's");
    std::fs::write(view.join("notes"), "mine\n").expect("a file of the user's");

    let (outcome, lines) = scratch.keep(&keeping(&[]));

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, Vec::<String>::new());
    assert_eq!(entries(&view), ["notes"]);
    assert_eq!(
        std::fs::read_to_string(view.join("notes")).expect("the user's file"),
        "mine\n"
    );
    let bare = scratch.clone_of("agentplot/flume");
    assert!(bare.exists(), "the clone is removed");
    assert!(!records(&scratch, &bare), "the clone's records are left");
}

/// main-checkouts' "A branch or a place of the clone": a branch the
/// forge lacks is the clone's, and holds no view: the view goes, and the
/// branch stays at its commit.
#[test]
fn a_branch_the_forge_lacks() {
    let scratch = Scratch::new();
    let view = kept(&scratch);
    wip(&scratch, &view);
    let bare = scratch.clone_of("agentplot/flume");
    let wip = scratch.git(&bare, &["rev-parse", "refs/heads/wip"]);

    let (outcome, lines) = scratch.keep(&keeping(&[]));

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, [REMOVED]);
    assert_gone(&scratch);
    assert_eq!(scratch.git(&bare, &["rev-parse", "refs/heads/wip"]), wip);

    let (outcome, lines) = scratch.keep(&keeping(&[]));
    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, Vec::<String>::new());
}

#[test]
fn a_change_in_the_view() {
    for (file, text) in [("README", "mine\n"), ("notes", "mine\n")] {
        let scratch = Scratch::new();
        let view = kept(&scratch);
        let put = head(&scratch, &view);
        std::fs::write(view.join(file), text).expect("a change in the view");

        let (outcome, lines) = scratch.keep(&keeping(&[]));

        assert_eq!(outcome, Outcome::Kept);
        assert_eq!(
            lines,
            ["agentplot/flume: left: held by the view's changes in 1 file"],
            "{file}"
        );
        assert_eq!(head(&scratch, &view), put);
        assert_eq!(
            std::fs::read_to_string(view.join(file)).expect("the change"),
            text
        );
        assert!(scratch.clone_of("agentplot/flume").exists());
    }
}

#[test]
fn a_commit_in_the_view() {
    let scratch = Scratch::new();
    let view = kept(&scratch);
    std::fs::write(view.join("README"), "mine\n").expect("a change in the view");
    scratch.git(&view, &["commit", "--quiet", "--all", "-m", "mine"]);
    let commit = head(&scratch, &view);

    let (outcome, lines) = scratch.keep(&keeping(&[]));

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(
        lines,
        ["agentplot/flume: left: held by the view's HEAD, 1 commit the forge lacks"]
    );
    assert_eq!(head(&scratch, &view), commit);
    assert!(scratch.clone_of("agentplot/flume").exists());
}

/// main-checkouts' "A branch or a place of the clone": a place, a
/// worktree of the clone's, holds no view: the view goes, and the place
/// stays as it was.
#[test]
fn a_place_in_the_clone() {
    let scratch = Scratch::new();
    let view = kept(&scratch);
    let put = head(&scratch, &view);
    let bare = scratch.clone_of("agentplot/flume");
    let place = scratch
        .container("agentplot/flume")
        .join("places/change--one");
    scratch.git(
        &bare,
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "change/one",
            &place.to_string_lossy(),
            "origin/main",
        ],
    );

    let (outcome, lines) = scratch.keep(&keeping(&[]));

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, [REMOVED]);
    assert_gone(&scratch);
    assert_eq!(head(&scratch, &place), put);
    assert_eq!(
        scratch.git(&place, &["symbolic-ref", "HEAD"]),
        "refs/heads/change/one"
    );
}

#[test]
fn only_ignored_files() {
    let scratch = Scratch::new();
    let origin = scratch.origin("agentplot/flume");
    origin.land("main", ".gitignore", "build/\n");
    scratch.keep(&keeping(&["agentplot/flume"]));
    let view = view(&scratch);
    std::fs::create_dir_all(view.join("build")).expect("an ignored folder");
    std::fs::write(view.join("build/out"), "made\n").expect("an ignored file");

    let (outcome, lines) = scratch.keep(&keeping(&[]));

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, [REMOVED]);
    assert_gone(&scratch);
}

/// The owner's last view: where the dropped view was the last in its
/// owner's folder, the folder is removed and the root left.
#[test]
fn the_owners_last_view() {
    let scratch = Scratch::new();
    kept(&scratch);

    scratch.keep(&keeping(&[]));

    let root = scratch.home.join("Code");
    assert!(
        !root.join("agentplot").exists(),
        "the owner's folder is left"
    );
    assert!(root.is_dir(), "the root is removed");
    assert_eq!(entries(&root), [] as [&str; 0]);
}

/// The owner's folder holds more: the folder is left with what else it
/// holds, and only the dropped view is removed.
#[test]
fn the_owners_folder_holds_more() {
    let scratch = Scratch::new();
    scratch.origin("agentplot/flume");
    scratch.origin("agentplot/eddy");
    scratch.keep(&keeping(&["agentplot/flume", "agentplot/eddy"]));
    let owner = scratch.home.join("Code/agentplot");
    std::fs::write(owner.join("notes"), "mine\n").expect("a file of the user's");

    let (outcome, lines) = scratch.keep(&keeping(&["agentplot/eddy"]));

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, [REMOVED]);
    assert_eq!(entries(&owner), ["eddy", "notes"]);
    assert_eq!(
        entries(&scratch.data().join("agentplot")),
        ["eddy", "flume"],
        "a clone is removed"
    );
}

#[test]
fn an_old_views_folder_of_the_users_holds_nothing() {
    let scratch = Scratch::new();
    let old = kept(&scratch);
    std::fs::remove_dir_all(&old).expect("the old view removed");
    std::fs::create_dir_all(&old).expect("a folder of the user's");
    std::fs::write(old.join("notes"), "mine\n").expect("a file of the user's");
    scratch.keep(&keeping(&["agentplot/flume"]).under("src"));
    assert!(scratch.home.join("src/agentplot/flume").is_dir());

    let (outcome, lines) = scratch.keep(&keeping(&[]).under("src"));

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, [REMOVED]);
    assert!(!scratch.home.join("src/agentplot").exists());
    let bare = scratch.clone_of("agentplot/flume");
    assert!(bare.exists(), "the clone is removed");
    assert!(!records(&scratch, &bare), "the clone's records are left");
    assert_eq!(entries(&old), ["notes"]);
    assert_eq!(
        std::fs::read_to_string(old.join("notes")).expect("the user's file"),
        "mine\n"
    );
}

/// An owner's workspace from before: a workspace an earlier keeper kept
/// in the owner's folder, with its partial file or without, is left as it
/// is, with its folder, where the drive's workspace is kept at the root.
#[test]
fn an_owners_workspace_from_before() {
    for partial in [false, true] {
        let scratch = Scratch::new();
        scratch.origin("agentplot/flume");
        let (outcome, _) = scratch.keep(&keeping(&["agentplot/flume"]).asking());
        assert_eq!(outcome, Outcome::Kept);
        let owner = scratch.home.join("Code/agentplot");
        let file = owners_workspace(&scratch);
        let before = "{\n\t\"folders\": [{\"path\": \"flume\"}],\n\t\"settings\": {}\n}\n";
        std::fs::write(&file, before).expect("an owner's workspace from before");
        let mut held = vec!["agentplot.code-workspace", "flume"];
        if partial {
            std::fs::write(owner.join(".agentplot.code-workspace.partial"), "half a fi")
                .expect("a partial file left");
            held.insert(0, ".agentplot.code-workspace.partial");
        }
        assert_eq!(entries(&owner), held, "{partial}");

        let (outcome, lines) = scratch.keep(&keeping(&[]).asking());

        let home = scratch.home.join("Code/home.code-workspace");
        assert_eq!(outcome, Outcome::Kept);
        assert_eq!(
            lines,
            [
                REMOVED.to_string(),
                format!("workspace written at {}: no folders", home.display()),
            ],
            "{partial}"
        );
        assert_gone(&scratch);
        held.retain(|name| *name != "flume");
        assert_eq!(entries(&owner), held, "{partial}");
        assert_eq!(
            std::fs::read_to_string(&file).expect("the owner's workspace"),
            before
        );

        let (outcome, lines) = scratch.keep(&keeping(&[]).asking());
        assert_eq!(outcome, Outcome::Kept);
        assert_eq!(lines, Vec::<String>::new());
        assert_eq!(entries(&owner), held, "{partial}");
    }
}

/// main-checkouts' "A file that does not read": the account's `host.toml`
/// that kept a repository no longer reads, and a second account's names
/// another; the first repository's view and records stay, and the
/// second's view is made.
#[test]
fn an_unread_host_toml_lets_go_of_nothing() {
    let scratch = Scratch::new();
    let view = kept(&scratch);
    let put = head(&scratch, &view);
    let eddy = scratch.origin("agentplot/eddy");
    scratch.write_account("own", "format = \n");
    scratch.write_account("other", &account(&[("work", vec!["agentplot/eddy"])]));

    let (outcome, lines) = scratch.keep_by(&scratch.keeping(&drives(&[])));

    let unread = scratch.accounts().join("own/host.toml");
    let made = format!(
        "agentplot/eddy: view made at {}, at origin/main {}",
        scratch.home.join("Code/agentplot/eddy").display(),
        &eddy.tip("main")[..7]
    );
    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines.len(), 2, "{lines:#?}");
    let named = format!(
        "{} does not read, so no view is let go and no workspace kept: ",
        unread.display()
    );
    assert!(lines[0].starts_with(&named), "{lines:#?}");
    assert_eq!(lines[1], made);
    assert_eq!(head(&scratch, &view), put);
    let bare = scratch.clone_of("agentplot/flume");
    assert_eq!(
        scratch.git(&bare, &["config", "boomdrive.view"]),
        view.to_string_lossy()
    );
    assert_eq!(
        scratch.git(&bare, &["rev-parse", "refs/boomdrive/view"]),
        put
    );
    assert_eq!(scratch.git(&bare, &["config", "boomdrive.drive"]), "home");
}

/// main-checkouts' "Left for the person": flume host's keeper, at its
/// start, leaves a dropped repository's view that holds a commit the
/// forge lacks, and names it after `flume host: `; the view and the clone
/// stay.
#[test]
fn left_for_the_user() {
    let scratch = Scratch::new();
    let view = kept(&scratch);
    std::fs::write(view.join("README"), "mine\n").expect("a change in the view");
    scratch.git(&view, &["commit", "--quiet", "--all", "-m", "mine"]);
    let commit = head(&scratch, &view);

    scratch.with_keeper(&keeping(&[]), |said| async move {
        assert_eq!(
            said.wait_for(1).await,
            ["flume host: agentplot/flume: left: held by the view's HEAD, 1 commit the forge lacks"]
        );
    });

    assert_eq!(head(&scratch, &view), commit);
    assert!(scratch.clone_of("agentplot/flume").exists());
}
