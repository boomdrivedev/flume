//! Scratch repositories for the profiles' tests. Every git call a test
//! makes, and every one the profile under test makes from this process,
//! runs isolated: no system configuration, no global one but the fence of
//! the tests' git, no credential helper, no prompt, and no repository but
//! the scratch one named. It reaches only the remotes the tests make
//! (git_fence). The process reads nothing of its host's: its home is its
//! own (own_home).

#![allow(dead_code)]

pub mod checkouts;
pub mod engine;
pub mod flume_host;
pub mod git_fence;
pub mod held;
pub mod own_home;
pub mod refresh_host;
pub mod resident;
pub mod system_startup;
pub mod window;

use flume::host::relays::member::{Members, Unstanding};
use flume::host::relays::{Asked, Relays};
use flume::host::socket::Attached;
use futures::future::BoxFuture;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Once};
use weir_attach::{HostKey, KeyError};
use weir_resident::tasks::Tasks;

static ISOLATED: Once = Once::new();
static COUNT: AtomicUsize = AtomicUsize::new(0);

/// Sets this test process's git environment once, before any git runs,
/// and its own home (own_home): the profiles under test inherit them.
pub fn isolate() {
    own_home::isolate();
    ISOLATED.call_once(|| {
        for name in [
            "GIT_DIR",
            "GIT_WORK_TREE",
            "GIT_INDEX_FILE",
            "GIT_COMMON_DIR",
            "GIT_OBJECT_DIRECTORY",
            "GIT_ALTERNATE_OBJECT_DIRECTORIES",
            "GIT_CEILING_DIRECTORIES",
            "GIT_ALLOW_PROTOCOL",
        ] {
            std::env::remove_var(name);
        }
        for (name, value) in git_isolated() {
            std::env::set_var(name, value);
        }
    });
}

/// The git environment every test process runs under: no system
/// configuration, the fence of the tests' git as the global one
/// (git_fence), no credential helper, no prompt, and the tests' own
/// identity. A program a terminal starts with the login environment
/// alone, as Rex's blocks are, is given it by that environment.
pub fn git_isolated() -> Vec<(&'static str, String)> {
    let fence = git_fence::config().to_string_lossy().into_owned();
    std::iter::once(("GIT_CONFIG_GLOBAL", fence))
        .chain(GIT_ISOLATED.map(|(name, value)| (name, value.to_string())))
        .collect()
}

/// [`git_isolated`] but its global configuration, the fence's, which is
/// written once for the test process.
const GIT_ISOLATED: [(&str, &str); 12] = [
    ("GIT_CONFIG_NOSYSTEM", "1"),
    ("GIT_TERMINAL_PROMPT", "0"),
    ("GIT_ASKPASS", "/usr/bin/false"),
    ("SSH_ASKPASS", "/usr/bin/false"),
    ("GCM_INTERACTIVE", "never"),
    ("GIT_CONFIG_COUNT", "1"),
    ("GIT_CONFIG_KEY_0", "credential.helper"),
    ("GIT_CONFIG_VALUE_0", ""),
    ("GIT_AUTHOR_NAME", "flume tests"),
    ("GIT_AUTHOR_EMAIL", "tests@flume.invalid"),
    ("GIT_COMMITTER_NAME", "flume tests"),
    ("GIT_COMMITTER_EMAIL", "tests@flume.invalid"),
];

/// The child call of a test: weir-resident's `Direct` on the scratch
/// state folder `state`, made where it does not stand, as a command makes
/// its own (each-process-a-tool-starts-goes-through-weir-residents-child-call).
pub fn direct(state: &Path) -> flume::git::ChildCall {
    flume::profiles::direct(state).expect("the test's child call")
}

/// A test's child call on a scratch state folder of its own: a `Direct`
/// on it, the folder removed once the last holder of the child call drops
/// it.
pub fn calls() -> flume::git::ChildCall {
    let state = Scratch::new("state");
    let direct = weir_resident::children::Direct::new(&state.root).expect("the test's child call");
    flume::git::ChildCall::of(std::sync::Arc::new(OwnState {
        direct,
        _state: state,
    }))
}

/// A `Direct` that owns its scratch state folder.
struct OwnState {
    direct: weir_resident::children::Direct,
    _state: Scratch,
}

impl weir_resident::children::Run for OwnState {
    fn output(
        &self,
        call: weir_resident::children::Call,
        halt: &weir_resident::children::Halt,
    ) -> std::io::Result<weir_resident::children::Ended> {
        self.direct.output(call, halt)
    }
}

/// A read of a host's key, as a test's store of keys gives it to weir.
pub type KeyRead<'a> = Pin<Box<dyn Future<Output = Result<Option<HostKey>, KeyError>> + Send + 'a>>;

/// A ledger that no test's host can read.
struct Unread;

impl Members for Unread {
    fn stand<'a>(&'a self, _: &'a Attached, _: &'a Asked) -> BoxFuture<'a, Result<(), Unstanding>> {
        Box::pin(std::future::ready(Err(Unstanding::Ledger(
            "a test's host holds no ledger".into(),
        ))))
    }
}

/// The relays of a test's host that has no place and no ledger: each ask is
/// refused by the first check that it does not pass.
pub fn relays_of_no_place() -> Relays {
    Relays::new(cores_of_no_place(), Arc::new(Unread))
}

/// The cores of a test's host that has no place, each refused.
pub fn cores_of_no_place() -> flume::commands::Build {
    Arc::new(|| Err("a test's host has no place".into()))
}

/// Stops `tasks`, all the tasks of a test's resident and never one scope of
/// them, and returns once each has ended. It waits with no bound: weir's own
/// stop is bounded on tokio's clock, and a test's paused clock can pass that
/// bound at once while a task still ends.
pub async fn stopped(tasks: &Tasks) {
    tasks.token().cancel();
    tasks.tracker().close();
    tasks.tracker().wait().await;
}

/// A directory of its own under the system's temporary directory,
/// removed when dropped.
pub struct Scratch {
    pub root: PathBuf,
}

impl Scratch {
    pub fn new(label: &str) -> Scratch {
        isolate();
        let root = std::env::temp_dir().join(format!(
            "flume-test-{label}-{}-{}",
            std::process::id(),
            COUNT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("a scratch directory");
        let root = root.canonicalize().expect("the scratch directory's path");
        Scratch { root }
    }

    pub fn path(&self, relative: &str) -> PathBuf {
        self.root.join(relative)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// Runs git in `dir`, isolated, and gives its output; panics with git's
/// words where it fails. It runs no hook of the repository's: the test's
/// own git stands for a hand or another host, whose writes the branch
/// protection a merge queue installs on this host never sees.
pub fn git(dir: &Path, args: &[&str]) -> String {
    isolate();
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "core.hooksPath=/dev/null"])
        .args(args)
        .output()
        .expect("git runs");
    assert!(
        output.status.success(),
        "git {} in {}: {}",
        args.join(" "),
        dir.display(),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

/// git's fetch in `dir`, git's options `options` before it and `args`
/// after it, from a remote the test made: the one way the tests fetch, so
/// that the fence of the files that run git's calls to a remote lists one
/// file of the tests' (.config/ast-grep/rules/git-remote-calls.yml).
pub fn fetch(dir: &Path, options: &[&str], args: &[&str]) -> String {
    let mut line = options.to_vec();
    line.push("fetch");
    line.extend_from_slice(args);
    git(dir, &line)
}

/// git's `ls-remote` of `remote` in `dir`, isolated, with `args` after
/// the remote: how it ended, whatever it gave, for a test that reads a
/// remote it made or proves the fence refuses one it did not make.
pub fn ls_remote(dir: &Path, remote: &str, args: &[&str]) -> std::process::Output {
    isolate();
    Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["ls-remote", remote])
        .args(args)
        .output()
        .expect("git runs")
}

/// The revision at which the remote `remote`, which the test made, holds
/// the branch `branch`, by git's `ls-remote` in `dir`; none where it holds
/// no such branch.
pub fn on_remote(dir: &Path, remote: &Path, branch: &str) -> Option<String> {
    let output = ls_remote(
        dir,
        &remote.to_string_lossy(),
        &[&format!("refs/heads/{branch}")],
    );
    assert!(
        output.status.success(),
        "git ls-remote {} in {}: {}",
        remote.display(),
        dir.display(),
        String::from_utf8_lossy(&output.stderr)
    );
    let line = String::from_utf8_lossy(&output.stdout);
    line.split_whitespace().next().map(str::to_string)
}

/// A scratch repository with a worktree, on `main`.
pub struct Repository {
    pub scratch: Scratch,
    pub dir: PathBuf,
}

impl Repository {
    /// A repository on `main` holding one commit.
    pub fn new(label: &str) -> Repository {
        let scratch = Scratch::new(label);
        let dir = scratch.path("repository");
        std::fs::create_dir_all(&dir).expect("the repository's directory");
        git(&dir, &["init", "--quiet", "-b", "main"]);
        let repository = Repository { scratch, dir };
        repository.write("README", "a scratch repository\n");
        repository.commit("the first commit");
        repository
    }

    /// The repository's directory, as flume names a repository.
    pub fn name(&self) -> String {
        self.dir.to_string_lossy().into_owned()
    }

    pub fn git(&self, args: &[&str]) -> String {
        git(&self.dir, args)
    }

    /// The remote `remote`, which the test made, fetched with `args` after
    /// its name: each of the refs `args` names, or every branch.
    pub fn fetch(&self, remote: &str, args: &[&str]) -> String {
        let mut line = vec!["--quiet", remote];
        line.extend_from_slice(args);
        fetch(&self.dir, &[], &line)
    }

    /// Writes `text` at `path` in the worktree.
    pub fn write(&self, path: &str, text: &str) {
        let file = self.dir.join(path);
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent).expect("the file's directory");
        }
        std::fs::write(file, text).expect("the file written");
    }

    /// Removes `path`, a file or a directory, from the worktree.
    pub fn remove(&self, path: &str) {
        let file = self.dir.join(path);
        if file.is_dir() {
            std::fs::remove_dir_all(file).expect("the directory removed");
        } else if file.exists() {
            std::fs::remove_file(file).expect("the file removed");
        }
    }

    /// Commits everything in the worktree on the current branch, and
    /// gives the commit.
    pub fn commit(&self, message: &str) -> String {
        self.git(&["add", "--all"]);
        self.git(&["commit", "--quiet", "--allow-empty", "-m", message]);
        self.head()
    }

    pub fn head(&self) -> String {
        self.git(&["rev-parse", "HEAD"])
    }

    /// A bare clone of this repository beside it, which a second
    /// repository cloned from it names as `origin`.
    pub fn bare_remote(&self) -> PathBuf {
        let remote = self.scratch.path("remote.git");
        git(
            &self.scratch.root,
            &[
                "clone",
                "--quiet",
                "--bare",
                &self.name(),
                &remote.to_string_lossy(),
            ],
        );
        remote
    }

    /// A clone of `remote`, as a host that works from a remote holds it.
    pub fn clone_of(remote: &Path, scratch: Scratch) -> Repository {
        let dir = scratch.path("clone");
        git(
            &scratch.root,
            &[
                "clone",
                "--quiet",
                &remote.to_string_lossy(),
                &dir.to_string_lossy(),
            ],
        );
        Repository { scratch, dir }
    }
}

/// A repository a host made bare beside its worktrees by `git init
/// --bare` rather than by a clone: `project/project.git`, whose `HEAD`
/// names `master`, a branch never made, with a remote as `origin`,
/// fetched with no `origin/HEAD` set, and its main worktree
/// `project/main` on the remote's `main`.
pub struct Container {
    pub scratch: Scratch,
    /// The directory holding the bare repository and its worktrees, as
    /// flume names the repository.
    pub dir: PathBuf,
}

impl Container {
    pub fn of(remote: &Path, scratch: Scratch) -> Container {
        let dir = scratch.path("project");
        let container = Container { scratch, dir };
        let bare = container.dir.join("project.git");
        std::fs::create_dir_all(&bare).expect("the bare repository's directory");
        git(
            &bare,
            &["init", "--quiet", "--bare", "--initial-branch=master"],
        );
        container.git(&["remote", "add", "origin", &remote.to_string_lossy()]);
        fetch(
            &container.dir.join("project.git"),
            &["-c", "remote.origin.followRemoteHEAD=never"],
            &["--quiet", "origin"],
        );
        container.git(&[
            "worktree",
            "add",
            "--quiet",
            &container.dir.join("main").to_string_lossy(),
            "main",
        ]);
        assert_eq!(container.origin_head(), "", "origin/HEAD is set");
        container
    }

    /// The repository's directory, as flume names a repository.
    pub fn name(&self) -> String {
        self.dir.to_string_lossy().into_owned()
    }

    /// Runs git in the bare repository.
    pub fn git(&self, args: &[&str]) -> String {
        git(&self.dir.join("project.git"), args)
    }

    /// The ref `origin/HEAD` names, empty where it is not set.
    pub fn origin_head(&self) -> String {
        self.git(&[
            "for-each-ref",
            "--format=%(symref)",
            "refs/remotes/origin/HEAD",
        ])
    }
}
