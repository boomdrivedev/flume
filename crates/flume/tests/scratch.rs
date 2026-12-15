//! The scratch-repository helper isolates every git call from the
//! host's configuration, and fences it to the remotes the tests make.

mod common;

use common::*;
use std::path::Path;

#[test]
fn a_scratch_repository_reads_no_configuration_of_the_host() {
    let repository = Repository::new("isolated");
    let helper = std::process::Command::new("git")
        .arg("-C")
        .arg(&repository.dir)
        .args(["config", "--get-all", "credential.helper"])
        .output()
        .expect("git runs");
    assert_eq!(
        String::from_utf8_lossy(&helper.stdout).trim(),
        "",
        "a credential helper is configured"
    );
    let fence = format!("file:{}", git_fence::config().display());
    let origins = repository.git(&["config", "--list", "--show-origin"]);
    for line in origins.lines() {
        assert!(
            line.starts_with("file:.git/config")
                || line.starts_with("command line:")
                || line.starts_with(&format!("{fence}\t")),
            "configuration from outside the scratch repository and the fence: {line}"
        );
    }
    assert_eq!(repository.git(&["branch", "--show-current"]), "main");
}

#[test]
fn a_clone_names_its_bare_remote_as_origin() {
    let repository = Repository::new("remote");
    let remote = repository.bare_remote();
    let clone = Repository::clone_of(&remote, Scratch::new("clone"));
    assert_eq!(clone.head(), repository.head());
    assert_eq!(
        clone.git(&["rev-parse", "refs/remotes/origin/HEAD"]),
        repository.head()
    );
}

/// Each test's git reaches only the remotes the tests make
/// (a-host-fetches-only-for-an-act-even-under-load): a repository a test
/// made, by its path or by `file://`. git refuses every other remote
/// before it reaches it, by a transport the fence allows none of: GitHub
/// by https and by ssh, an http address off the loopback, this checkout by
/// its path and by `file://`, and any path that climbs with `..`, since
/// git cannot tell one that stays in the tests' folder. flume's own fetch,
/// run in the test's process, is refused alike.
#[test]
fn a_tests_git_reaches_only_the_remotes_the_tests_make() {
    let repository = Repository::new("fenced");
    let remote = repository.bare_remote();
    for at in [
        remote.display().to_string(),
        format!("file://{}", remote.display()),
    ] {
        let reached = ls_remote(&repository.dir, &at, &[]);
        let words = String::from_utf8_lossy(&reached.stderr);
        assert!(reached.status.success(), "{at}: {words}");
        assert!(!reached.stdout.is_empty(), "{at}: {words}");
    }

    let checkout = std::fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .expect("this checkout");
    let checkout = checkout.display();
    for (at, transport) in [
        ("https://github.com/boomdrivedev/flume".to_string(), "https"),
        ("git@github.com:boomdrivedev/flume".to_string(), "ssh"),
        ("http://example.invalid/r.git".to_string(), "fenced"),
        (checkout.to_string(), "fenced"),
        (format!("file://{checkout}"), "fenced"),
        ("../fenced-origin.git".to_string(), "fenced"),
    ] {
        let refused = ls_remote(&repository.dir, &at, &[]);
        let words = String::from_utf8_lossy(&refused.stderr);
        assert!(!refused.status.success(), "{at} was reached");
        let not_allowed = format!("transport '{transport}' not allowed");
        assert!(words.contains(&not_allowed), "{at}: {words}");
    }

    repository.git(&[
        "remote",
        "add",
        "github",
        "https://github.com/boomdrivedev/flume",
    ]);
    let git = flume::git::Git::at(&repository.name(), &calls());
    let fetched = git.fetch_remote("github");
    assert!(
        fetched
            .as_ref()
            .is_err_and(|words| words.contains("transport 'https' not allowed")),
        "flume's own fetch was not refused: {fetched:?}"
    );
}
