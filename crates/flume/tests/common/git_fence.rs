//! The fence of each test's git
//! (a-host-fetches-only-for-an-act-even-under-load): the global git
//! configuration of every git a test process runs, flume's own among them,
//! so that it reaches only the remotes the tests make. It is
//! tests/git-fence.gitconfig, then the system's temporary folder, as given
//! and resolved, rewritten to itself: each test makes its repositories in a
//! scratch folder of its own there. A git reaches those and the servers a
//! test starts on the loopback, and fails at once on any other remote.
//!
//! The fence holds the whole folder, not one test's scratch: flume's own
//! git, which the profiles under test run, takes the environment of the
//! test process, which its tests share. The integration tests name it in
//! that environment (`common::isolate`), and the lib's unit tests on each
//! git they start, flume's own among them (`git::Git`'s call).

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

/// The fence itself, as the shell tests take it too (tests/git-fence.sh).
const FENCE: &str = include_str!("../../../../tests/git-fence.gitconfig");

/// The fence's configuration for this process, in the system's temporary
/// folder: written once, where it is not already as this process would
/// write it, and shared by every test process that sees the same folder.
pub fn config() -> &'static Path {
    static CONFIG: OnceLock<PathBuf> = OnceLock::new();
    CONFIG.get_or_init(|| {
        let temporary = std::env::temp_dir();
        let given = temporary.to_string_lossy().trim_end_matches('/').to_string();
        let resolved = std::fs::canonicalize(&temporary)
            .expect("the system's temporary folder, resolved")
            .to_string_lossy()
            .into_owned();
        assert!(
            !given.is_empty() && resolved != "/",
            "the system's temporary folder is the root, which the fence cannot keep out"
        );
        let mut text = String::from(FENCE);
        for at in [given.as_str(), resolved.as_str()] {
            text.push_str(&format!(
                "[url \"{at}/\"]\n\tinsteadOf = {at}/\n[url \"file://{at}/\"]\n\tinsteadOf = file://{at}/\n"
            ));
        }
        let path = temporary.join("flume-tests.gitconfig");
        if std::fs::read_to_string(&path).ok().as_deref() != Some(text.as_str()) {
            let written = temporary.join(format!(
                "flume-tests.gitconfig.{}.{:?}",
                std::process::id(),
                std::thread::current().id()
            ));
            std::fs::write(&written, &text).expect("the fence of the tests' git");
            std::fs::rename(&written, &path).expect("the fence of the tests' git");
        }
        path
    })
}

/// The variables that fence a git, each set, or with no value removed:
/// the fence's configuration as its global one, none of the system's, and
/// no list of protocols in its environment to stand in for the fence's.
pub fn env() -> [(&'static str, Option<OsString>); 3] {
    [
        ("GIT_CONFIG_GLOBAL", Some(config().into())),
        ("GIT_CONFIG_NOSYSTEM", Some("1".into())),
        ("GIT_ALLOW_PROTOCOL", None),
    ]
}

/// `command`, and every git it runs in turn, fenced.
pub fn fenced(command: &mut Command) -> &mut Command {
    for (name, value) in env() {
        match value {
            Some(value) => command.env(name, value),
            None => command.env_remove(name),
        };
    }
    command
}
