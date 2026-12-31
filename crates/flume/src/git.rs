//! git, as the profiles read a repository: a repository named by its
//! directory, which is either a repository git finds there or the
//! directory holding a bare repository and its worktrees
//! (`project/project.git`, `project/main`). Every repository is a git
//! repository, so git is no tool that a profile chooses, and naming it
//! here names no tool (code-outside-a-profile-names-no-tool). Every call
//! asks nothing of a person: git never prompts.
//!
//! Two forms reach the repository that [`Git::at`]'s search finds. The
//! [`Reader`] reads it in flume's own process with gix, the library and
//! the version the merge queue's resident reads the same clones with, and
//! starts no process: refs, the commits and files of a revision, a tree's
//! paths, ancestry, configuration, the common folder, the worktrees with
//! their locks and a worktree's status (flumes-reads-start-no-git-process).
//! [`Git`] starts git, for an act that writes a repository or the git
//! fetcher's one fetch of a remote alone.
//!
//! Each git process starts through the child call of the flume process
//! that starts it, weir-resident's [`Run`]: in a process group of its own,
//! with its record in flume's state folder while it runs, ended whole with
//! its owner. The one call to a remote, the git fetcher's `git fetch`,
//! runs for weir-bounded's [`TRY_FOR`] at most, and every other call has
//! no limit; flume runs no `git ls-remote` (each-process-a-tool-starts-goes-through-weir-residents-child-call,
//! weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote). The
//! [`Reader`] starts no process, so it takes no child call.

use gix::bstr::{BString, ByteSlice as _};
use gix::ObjectId;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet};
use std::fmt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};
use std::sync::Arc;
use std::time::Duration;
use weir_bounded::{Halt, TRY_FOR};
use weir_resident::children::{Call, Ended, Run, Stopped};

/// The remote a repository's default branch, and a base no merge queue
/// lands, are read from where it has one
/// (a-places-base-is-read-where-its-merge-queue-lands-it-else-at-origin).
pub const REMOTE: &str = "origin";

/// The child call that each git process starts through: flume host's
/// children in flume host, a `Direct` on flume's state folder in every
/// other process, and a test's own in a test. It is carried to each
/// writer of a repository, never kept in a static.
#[derive(Clone)]
pub struct ChildCall {
    runs: Arc<dyn Run>,
    halt: Halt,
}

impl ChildCall {
    /// The child calls that `runs` makes, which nothing halts.
    pub fn of(runs: Arc<dyn Run>) -> ChildCall {
        ChildCall {
            runs,
            halt: Halt::default(),
        }
    }

    /// The same child calls, each ended once `halt` is set.
    pub fn with_halt(self, halt: Halt) -> ChildCall {
        ChildCall { halt, ..self }
    }

    /// Runs `call` to its end, its limit or the halt, whichever comes
    /// first.
    pub fn output(&self, call: Call) -> std::io::Result<Ended> {
        self.runs.output(call, &self.halt)
    }
}

/// The limit of a git process that reaches no remote. A checkout of a large
/// repository on a loaded computer takes minutes, and none takes this long
/// (every child call of weir-resident has a limit).
pub const LOCAL_FOR: Duration = Duration::from_secs(600);

/// A repository git is run in, for an act that writes it or a call to a
/// remote alone: a worktree's add, prune and remove, a checkout's move, a
/// branch's removal with `git cherry`'s check of its changes against its
/// base, and the git fetcher's one fetch of a remote; and the child call
/// each of its processes starts through. Every read is the [`Reader`]'s
/// (flumes-reads-start-no-git-process,
/// flume-reads-whether-a-host-runs-sluice-from-one-fact).
#[derive(Clone)]
pub struct Git {
    /// `-C <dir>` where git finds the repository from a directory, or
    /// `--git-dir <dir>` for the bare repository beside the worktrees.
    at: At,
    calls: ChildCall,
    /// The limit of a call to a remote: weir-bounded's [`TRY_FOR`], which
    /// only unit tests set shorter.
    remote_for: Duration,
}

impl fmt::Debug for Git {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Git")
            .field("at", &self.at)
            .field("remote_for", &self.remote_for)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum At {
    Directory(PathBuf),
    GitDir(PathBuf),
}

impl At {
    /// The repository `repository` names: git's own repository there, or
    /// the bare repository it holds, `<name>.git` first.
    fn of(repository: &str) -> At {
        let path = Path::new(repository);
        if path.join(".git").exists() || is_git_dir(path) {
            return At::Directory(path.into());
        }
        let named = path
            .file_name()
            .map(|name| path.join(format!("{}.git", name.to_string_lossy())));
        if let Some(bare) = named.filter(|bare| is_git_dir(bare)) {
            return At::GitDir(bare);
        }
        let held = std::fs::read_dir(path).ok().and_then(|entries| {
            let mut bare: Vec<PathBuf> = entries
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .filter(|child| child.extension().is_some_and(|ext| ext == "git"))
                .filter(|child| is_git_dir(child))
                .collect();
            bare.sort();
            bare.into_iter().next()
        });
        held.map_or_else(|| At::Directory(path.into()), At::GitDir)
    }

    fn path(&self) -> &Path {
        match self {
            At::Directory(dir) | At::GitDir(dir) => dir,
        }
    }
}

/// How a git process ended by itself: its exit, its output and its
/// errors.
struct Exited {
    status: ExitStatus,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

impl Exited {
    /// git's own words on its errors.
    fn words(&self) -> String {
        String::from_utf8_lossy(&self.stderr).trim().to_string()
    }
}

impl Git {
    /// The repository `repository` names: git's own repository there, or
    /// the bare repository it holds, `<name>.git` first; each of its git
    /// processes started through `calls`.
    pub fn at(repository: &str, calls: &ChildCall) -> Git {
        Git {
            at: At::of(repository),
            calls: calls.clone(),
            remote_for: TRY_FOR,
        }
    }

    /// The same repository, its call to a remote stopped at `limit`: a
    /// unit test's alone, which sets it shorter than [`TRY_FOR`].
    #[cfg(test)]
    pub(crate) fn with_remote_for(self, limit: Duration) -> Git {
        Git {
            remote_for: limit,
            ..self
        }
    }

    /// Where git is run: the directory it finds the repository from, or
    /// the bare repository beside the worktrees.
    pub fn path(&self) -> &Path {
        self.at.path()
    }

    /// The call of git with `args`, the word for its child `git`.
    fn call(&self, args: &[&str], limit: Duration) -> Call {
        let mut command = Command::new("git");
        match &self.at {
            At::Directory(dir) => command.arg("-C").arg(dir),
            At::GitDir(dir) => command.arg("--git-dir").arg(dir),
        };
        command.args(args).env("GIT_TERMINAL_PROMPT", "0");
        // A unit test's git reaches only the remotes the test makes.
        #[cfg(test)]
        crate::git_fence::fenced(&mut command);
        Call::new("git", command, limit)
    }

    /// git run with `args` to its end through the child call, at most
    /// [`LOCAL_FOR`]: its exit, output and errors once its group has ended, or why
    /// it gave none.
    fn output(&self, args: &[&str]) -> Result<Exited, String> {
        self.ended(self.call(args, LOCAL_FOR), args, None)
    }

    /// git run with `args`, a call to `remote` that weir-bounded calls
    /// `call`, through the child call to the limit of a call to a remote:
    /// past it, refused with weir-bounded's words, which name the call,
    /// the remote and the limit, and its output never read as its answer.
    fn reach(&self, args: &[&str], call: &str, remote: &str) -> Result<Exited, String> {
        let limited = self.call(args, self.remote_for);
        self.ended(limited, args, Some((call, remote)))
    }

    /// `call` run to its end through the child call: its exit, output and
    /// errors where git ran and ended by itself; else why it gave none,
    /// with `reached`'s words where it was a call to a remote.
    fn ended(
        &self,
        call: Call,
        args: &[&str],
        reached: Option<(&str, &str)>,
    ) -> Result<Exited, String> {
        let named = || format!("git {}", args.join(" "));
        let ended = self
            .calls
            .output(call)
            .map_err(|error| format!("{} could not run: {error}", named()))?;
        match (ended.stopped, reached) {
            (None, _) => {}
            (Some(Stopped::AtLimit), Some((call, remote))) => {
                return Err(weir_bounded::stopped(call, remote, self.remote_for))
            }
            (Some(Stopped::Halted), Some((call, remote))) => {
                return Err(weir_bounded::halted(call, remote))
            }
            (Some(Stopped::AtLimit), None) => {
                return Err(weir_bounded::stopped(
                    &named(),
                    &self.path().display().to_string(),
                    LOCAL_FOR,
                ))
            }
            (Some(Stopped::Halted), None) => {
                return Err(format!(
                    "{} was stopped before it ended, as its owner stopped",
                    named()
                ))
            }
        }
        let status = ended
            .status
            .ok_or_else(|| format!("{} ran no process", named()))?;
        Ok(Exited {
            status,
            stdout: ended.stdout,
            stderr: ended.stderr,
        })
    }

    /// git's output as text, or its own words where it refused.
    fn text(&self, args: &[&str]) -> Result<String, String> {
        let output = self.output(args)?;
        if !output.status.success() {
            return Err(format!("git {}: {}", args.join(" "), output.words()));
        }
        String::from_utf8(output.stdout)
            .map_err(|_| format!("git {} gave text that is not UTF-8", args.join(" ")))
    }

    /// A worktree of `revision` added at `folder` with no hook run: on the
    /// new branch `branch` where one is given, else detached; git's words
    /// where it refused.
    pub fn add_worktree(
        &self,
        folder: &str,
        revision: &str,
        branch: Option<&str>,
    ) -> Result<(), String> {
        let mut args = vec![
            "-c",
            "core.hooksPath=/dev/null",
            "worktree",
            "add",
            "--quiet",
        ];
        match branch {
            Some(branch) => args.extend(["-b", branch]),
            None => args.push("--detach"),
        }
        args.extend([folder, revision]);
        self.text(&args).map(drop)
    }

    /// A worktree added at `folder` on the branch `branch`, which stands,
    /// with no hook run and no branch cut or moved: `branch` is given by
    /// its short name, so git checks it out rather than detaching at it;
    /// git's words where it refused.
    pub fn add_worktree_on(&self, folder: &str, branch: &str) -> Result<(), String> {
        self.text(&[
            "-c",
            "core.hooksPath=/dev/null",
            "worktree",
            "add",
            "--quiet",
            folder,
            branch,
        ])
        .map(drop)
    }

    /// A worktree of `revision` added at `folder`, detached, with no hook
    /// run, by `--force` over git's registration of a worktree there whose
    /// folder is gone; `--force` overrides only that refusal, since no
    /// branch is named. git's words where it refused.
    pub fn add_worktree_over(&self, folder: &str, revision: &str) -> Result<(), String> {
        self.text(&[
            "-c",
            "core.hooksPath=/dev/null",
            "worktree",
            "add",
            "--quiet",
            "--detach",
            "--force",
            folder,
            revision,
        ])
        .map(drop)
    }

    /// The ref `name` set to `commit`, `git update-ref`; git's words where
    /// it refused.
    pub fn update_ref(&self, name: &str, commit: &str) -> Result<(), String> {
        self.text(&["update-ref", name, commit]).map(drop)
    }

    /// The ref `name` deleted, `git update-ref -d`, nothing where it
    /// stands not; git's words where it refused.
    pub fn delete_ref(&self, name: &str) -> Result<(), String> {
        self.text(&["update-ref", "-d", name]).map(drop)
    }

    /// `key` set to `value` in the repository's own configuration, `git
    /// config --local`; git's words where it refused.
    pub fn set_config(&self, key: &str, value: &str) -> Result<(), String> {
        self.text(&["config", "--local", key, value]).map(drop)
    }

    /// `key` unset in the repository's own configuration, `git config
    /// --local --unset-all`, nothing where it is not set; git's words where
    /// it refused.
    pub fn unset_config(&self, key: &str) -> Result<(), String> {
        let args = ["config", "--local", "--unset-all", key];
        let output = self.output(&args)?;
        // git's exit 5 says the key was not set, which is what was asked.
        match output.status.code() {
            Some(0 | 5) => Ok(()),
            _ => Err(format!("git {}: {}", args.join(" "), output.words())),
        }
    }

    /// What git keeps of worktrees whose folders are gone let go.
    pub fn prune_worktrees(&self) -> Result<(), String> {
        self.text(&["worktree", "prune"]).map(drop)
    }

    /// The worktree at `folder` removed, with no `--force`; git's words
    /// where it refused.
    pub fn remove_worktree(&self, folder: &str) -> Result<(), String> {
        self.text(&["worktree", "remove", folder]).map(drop)
    }

    /// The worktree at `folder`, which a `git worktree add` that was cut off
    /// left locked and half written, removed with what is there; git's words
    /// where it refused.
    pub fn remove_half_added(&self, folder: &str) -> Result<(), String> {
        self.text(&["worktree", "remove", "--force", "--force", folder])
            .map(drop)
    }

    /// The checkout git runs in moved to `revision`, detached, with no
    /// `--force` and no hook run, so git carries a change it can and
    /// refuses a move that would overwrite one, in its words.
    pub fn move_checkout(&self, revision: &str) -> Result<(), String> {
        self.text(&[
            "-c",
            "core.hooksPath=/dev/null",
            "checkout",
            "--quiet",
            "--detach",
            revision,
        ])
        .map(drop)
    }

    /// `git cherry <base> <branch>`, which the removal of a branch reads to
    /// judge each of its commits by its change against the base
    /// (a-branch-goes-only-when-its-base-holds-each-change-of-it): each
    /// commit of the branch the base lacks a change of, or why git could
    /// not say.
    pub fn cherry(&self, base: &str, branch: &str) -> Result<Vec<String>, String> {
        Ok(self
            .text(&["cherry", base, branch])?
            .lines()
            .filter_map(|line| line.strip_prefix("+ "))
            .map(|commit| commit.trim().to_string())
            .collect())
    }

    /// Each merge commit of `branch` that `base` lacks and that holds a change
    /// of its own, such as the solving of a conflict, beside what git's own
    /// merge of its parents gives: `git cherry` names no merge. Or why git
    /// could not say.
    pub fn merges_with_changes(&self, base: &str, branch: &str) -> Result<Vec<String>, String> {
        let range = format!("{base}..{branch}");
        let log = [
            "-c",
            "log.showSignature=false",
            "log",
            "--merges",
            "--remerge-diff",
            "--name-only",
            "--format=%x00%H",
            &range,
        ];
        let merges = self.text(&log)?;
        let changed = merges.split('\0').filter_map(|merge| {
            let (commit, files) = merge.split_once('\n')?;
            (!files.trim().is_empty()).then(|| commit.trim().to_string())
        });
        Ok(changed.collect())
    }

    /// The branch `branch` deleted, `git branch -D`; git's words where it
    /// refused.
    pub fn delete_branch(&self, branch: &str) -> Result<(), String> {
        self.text(&["branch", "-D", branch]).map(drop)
    }

    /// The branch `branch` renamed to `to`, `git branch -m`, which never
    /// overwrites a branch; git's words where it refused.
    pub fn rename_branch(&self, branch: &str, to: &str) -> Result<(), String> {
        self.text(&["branch", "-m", branch, to]).map(drop)
    }

    /// The git fetcher's one fetch of `remote`: every branch of it taken
    /// to `refs/remotes/<remote>/`, pruned, which sets
    /// `refs/remotes/<remote>/HEAD` where it is unset and never moves it,
    /// whatever the repository's own refspec and setting. One call answers
    /// both whether a branch is there and the remote's default branch, so
    /// flume runs no `git ls-remote`. It is a call to a remote, run to
    /// weir-bounded's limit: refused with git's words, or weir-bounded's,
    /// which name the call, the remote and the limit, where its limit
    /// stopped it
    /// (flume-reads-whether-a-host-runs-sluice-from-one-fact,
    /// weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote).
    pub fn fetch_remote(&self, remote: &str) -> Result<(), String> {
        let follow = format!("remote.{remote}.followRemoteHEAD=create");
        let refspec = format!("remote.{remote}.fetch=+refs/heads/*:refs/remotes/{remote}/*");
        let args = [
            "-c", &follow, "-c", &refspec, "fetch", "--quiet", "--prune", remote,
        ];
        let failed = |words: String| format!("the fetch of {remote} failed: {words}");
        let output = self.reach(&args, "git fetch", remote).map_err(failed)?;
        if !output.status.success() {
            return Err(failed(format!(
                "git {}: {}",
                args.join(" "),
                output.words()
            )));
        }
        Ok(())
    }
}

/// The child call of a unit test: a `Direct` on its scratch state folder
/// `state`, made where it does not stand.
#[cfg(test)]
pub(crate) fn direct(state: &Path) -> ChildCall {
    std::fs::create_dir_all(state).expect("the test's state folder");
    ChildCall::of(Arc::new(
        weir_resident::children::Direct::new(state).expect("the test's child call"),
    ))
}

/// Whether `path` is a git directory itself, as a bare repository is.
fn is_git_dir(path: &Path) -> bool {
    path.join("HEAD").is_file() && path.join("objects").is_dir() && path.join("refs").is_dir()
}

/// A repository read in flume's own process, with no git process: the
/// repository [`Git::at`]'s search finds, opened at each read with none
/// of git's variables of the environment applied, nothing kept between
/// reads and nothing written. Where it cannot answer, it gives the words
/// git's own reads gave for the same read
/// (flumes-reads-start-no-git-process,
/// status-reads-each-fact-where-it-lives-and-changes-nothing).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reader {
    at: At,
}

/// An entry of a revision's tree, as `git ls-tree -r -t` lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    /// Its mode, as git writes it: `040000`, `100644`, `100755`,
    /// `120000` or `160000`.
    pub mode: &'static str,
    /// `tree`, `blob` or `commit`.
    pub kind: &'static str,
    /// Its object.
    pub id: String,
    /// Its path from the tree's root.
    pub path: String,
}

/// A worktree of a repository, as `git worktree list` lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Worktree {
    /// Its folder.
    pub path: PathBuf,
    /// Its lock's words, `locked` where the lock gives none; none where it
    /// is not locked.
    pub lock: Option<String>,
}

/// A worktree's status, as `git status --porcelain=v2 --branch
/// --untracked-files=all` gives it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Status {
    /// The branch its `HEAD` names, `(detached)` at a detached head.
    pub branch: String,
    /// The commit its `HEAD` holds, `(initial)` where it holds none.
    pub head: String,
    /// Each path whose index differs from `HEAD` or whose file differs
    /// from the index, or in conflict, in the order of the paths.
    pub uncommitted: Vec<String>,
    /// Each path neither tracked nor ignored, a nested repository's
    /// folder ending in `/`, in the order of the paths.
    pub untracked: Vec<String>,
}

/// The options each read opens a repository with: git's configuration
/// as git reads it, the system's, the user's and the repository's, and
/// none of git's variables of the environment, `GIT_DIR`,
/// `GIT_INDEX_FILE`, `GIT_OBJECT_DIRECTORY` or `GIT_CONFIG_*` among them.
fn options() -> gix::open::Options {
    let mut permissions = gix::open::Permissions::all();
    permissions.env.git_prefix = gix::sec::Permission::Deny;
    permissions.env.objects = gix::sec::Permission::Deny;
    permissions.config.env = false;
    gix::open::Options::default().permissions(permissions)
}

impl Reader {
    /// The repository `repository` names, as [`Git::at`] finds it.
    pub fn at(repository: &str) -> Reader {
        Reader {
            at: At::of(repository),
        }
    }

    /// The folder the repository is found from, or the bare repository
    /// beside the worktrees.
    pub fn path(&self) -> &Path {
        self.at.path()
    }

    /// The repository, opened for one read: found upward from the folder
    /// as `git -C` finds it, or the bare repository beside the worktrees.
    fn open(&self) -> Result<gix::Repository, String> {
        let opened = match &self.at {
            At::Directory(dir) => gix::discover_opts(dir, Default::default(), options()),
            At::GitDir(dir) => gix::open_opts(dir.clone(), options()),
        };
        let mut repo = opened.map_err(|error| {
            format!(
                "{} is in no repository git can read: {error}",
                self.path().display()
            )
        })?;
        repo.object_cache_size_if_unset(4 * 1024 * 1024);
        Ok(repo)
    }

    /// The commit `revision` names, or why it names none.
    pub fn commit(&self, revision: &str) -> Result<String, String> {
        let repo = self
            .open()
            .map_err(|_| format!("{revision} names no commit"))?;
        commit_of(&repo, revision).map(|id| id.to_string())
    }

    /// The file at `path` in `revision`, `None` where the revision holds
    /// none there, as `git cat-file -e` finds none: a revision or a
    /// repository that cannot be read holds none.
    pub fn file(&self, revision: &str, path: &str) -> Result<Option<String>, String> {
        let Ok(repo) = self.open() else {
            return Ok(None);
        };
        let Ok(tree) = tree_of(&repo, revision) else {
            return Ok(None);
        };
        let Ok(Some(entry)) = tree.lookup_entry(components(path)) else {
            return Ok(None);
        };
        if !entry.mode().is_blob_or_symlink() {
            return Ok(None);
        }
        let Ok(object) = entry.object() else {
            return Ok(None);
        };
        String::from_utf8(object.detach().data)
            .map(Some)
            .map_err(|_| format!("git show {revision}:{path} gave text that is not UTF-8"))
    }

    /// The paths under `directory` in `revision`, relative to it, every
    /// file at any depth, as `git ls-tree -r --name-only` lists them.
    pub fn files(&self, revision: &str, directory: &str) -> Result<Vec<String>, String> {
        let repo = self.open()?;
        let mut files = vec![];
        if let Some(tree) = folder(&repo, revision, directory)? {
            each(&repo, tree, "", &mut |entry| {
                if entry.kind != "tree" {
                    files.push(entry.path.clone());
                }
                true
            })?;
        }
        Ok(files)
    }

    /// The names directly under `directory` in `revision`.
    pub fn names(&self, revision: &str, directory: &str) -> Result<Vec<String>, String> {
        let repo = self.open()?;
        let mut names = vec![];
        if let Some(tree) = folder(&repo, revision, directory)? {
            each(&repo, tree, "", &mut |entry| {
                names.push(entry.path.clone());
                false
            })?;
        }
        Ok(names)
    }

    /// Every file of `revision`, each by its path from the root, as `git
    /// ls-tree -r --name-only` lists them.
    pub fn paths(&self, revision: &str) -> Result<Vec<String>, String> {
        let repo = self.open()?;
        let tree = tree_of(&repo, revision)?;
        let mut paths = vec![];
        each(&repo, tree.id, "", &mut |entry| {
            if entry.kind != "tree" {
                paths.push(entry.path.clone());
            }
            true
        })?;
        Ok(paths)
    }

    /// The entries of `revision` at and under each of `paths`, and each
    /// folder on the way to one, in the order of the tree, as `git ls-tree
    /// -r -t <revision> -- <paths>` lists them.
    pub fn listing(&self, revision: &str, paths: &[&str]) -> Result<Vec<Listed>, String> {
        let repo = self.open()?;
        let tree = tree_of(&repo, revision)?;
        let wanted: Vec<&str> = paths.iter().map(|path| path.trim_matches('/')).collect();
        let mut listed = vec![];
        each(&repo, tree.id, "", &mut |entry| {
            let at = |path: &str| {
                entry.path == path
                    || entry
                        .path
                        .strip_prefix(path)
                        .is_some_and(|rest| rest.starts_with('/'))
            };
            let matched = wanted.iter().any(|path| at(path));
            let on_the_way = entry.kind == "tree"
                && wanted.iter().any(|path| {
                    path.strip_prefix(&entry.path)
                        .is_some_and(|rest| rest.starts_with('/'))
                });
            if matched || on_the_way {
                listed.push(entry.clone());
            }
            matched || on_the_way
        })?;
        Ok(listed)
    }

    /// The bytes of each blob `ids` names, in their order.
    pub fn blobs(&self, ids: &[&str]) -> Result<Vec<Vec<u8>>, String> {
        let repo = self.open()?;
        ids.iter()
            .map(|id| {
                let object = ObjectId::from_hex(id.as_bytes())
                    .map_err(|error| format!("{id} is no object: {error}"))?;
                repo.find_object(object)
                    .map(|object| object.detach().data)
                    .map_err(|error| format!("the object {id} could not be read: {error}"))
            })
            .collect()
    }

    /// The repository's common git directory, by its absolute path with
    /// every link resolved.
    pub fn common_dir(&self) -> Result<String, String> {
        let repo = self.open()?;
        let common = repo.current_dir().join(repo.common_dir());
        let common = common.canonicalize().unwrap_or(common);
        Ok(common.to_string_lossy().into_owned())
    }

    /// The folder at the top of the working tree the folder is in, by its
    /// absolute path with every link resolved, as `git rev-parse
    /// --show-toplevel` gives it.
    pub fn top(&self) -> Result<String, String> {
        let repo = self.open()?;
        let top = repo.workdir().ok_or_else(|| {
            format!(
                "{} is in no working tree: its repository is bare",
                self.path().display()
            )
        })?;
        let top = repo.current_dir().join(top);
        let top = top.canonicalize().unwrap_or(top);
        Ok(top.to_string_lossy().into_owned())
    }

    /// The repository's remotes, by name, in the order of their names.
    pub fn remotes(&self) -> Result<Vec<String>, String> {
        let repo = self.open()?;
        Ok(remotes(&repo))
    }

    /// The value of `key` in the repository's configuration, as `git
    /// config --get` gives it: the last one where it is given more than
    /// once, never rewritten; none where it is given none.
    pub fn config(&self, key: &str) -> Result<Option<String>, String> {
        let repo = self.open()?;
        let value = repo
            .config_snapshot()
            .string(key)
            .map(|value| value.to_str_lossy().into_owned());
        Ok(value)
    }

    /// The commit the ref `name` names, as the copy holds it, with no call
    /// to a remote; none where the copy holds no such ref or what it names
    /// is no commit. What it names that cannot be read is refused, so a ref
    /// that stands is never taken for one that is gone.
    pub fn reference(&self, name: &str) -> Result<Option<String>, String> {
        reference_of(&self.open()?, name)
    }

    /// The refs of each of `branches`, the repository's own and each remote's,
    /// by the branch and then by the ref's name, each with its commit or why it
    /// cannot be read, the repository opened once for all of them.
    pub fn refs_of(
        &self,
        branches: &BTreeSet<String>,
    ) -> Result<BTreeMap<String, RefsRead>, String> {
        let repo = self.open()?;
        let remotes = remotes(&repo);
        let refs = |branch: &String| -> RefsRead {
            let of_remotes = remotes
                .iter()
                .map(|remote| format!("refs/remotes/{remote}/{branch}"));
            std::iter::once(format!("refs/heads/{branch}"))
                .chain(of_remotes)
                .filter_map(|name| {
                    let read = reference_of(&repo, &name).transpose()?;
                    Some((name, read))
                })
                .collect()
        };
        Ok(branches
            .iter()
            .map(|branch| (branch.clone(), refs(branch)))
            .collect())
    }

    /// The repository's default branch: where it has the remote, the
    /// remote's as the host's copy holds it, the branch
    /// `refs/remotes/origin/HEAD` names, with no call to the remote; where
    /// it has none, the branch its own `HEAD` names. A branch that names no
    /// commit is never the default, so a bare repository's `HEAD` left on a
    /// branch never made decides nothing, and an `origin/HEAD` the copy
    /// lacks gives none until a launch's fetch records it, with words
    /// naming the command that records it with no call
    /// (a-host-fetches-only-for-an-act-even-under-load).
    pub fn default_branch(&self) -> Result<String, String> {
        let repo = self.open()?;
        if !remotes(&repo).iter().any(|remote| remote == REMOTE) {
            let branch = match repo.head_name() {
                Ok(Some(name)) => name.shorten().to_str_lossy().into_owned(),
                _ => return Err("it has no remote, and its HEAD names no branch".into()),
            };
            commit_of(&repo, &format!("refs/heads/{branch}")).map_err(|_| {
                format!("it has no remote, and its HEAD names {branch}, which holds no commit")
            })?;
            return Ok(branch);
        }
        remote_head(&repo).ok_or_else(|| {
            format!(
                "the copy's refs/remotes/{REMOTE}/HEAD names no branch it holds, and flume asks {REMOTE} for none: a launch's fetch records it, or {} records it with no call",
                self.set_head()
            )
        })
    }

    /// A branch the copy names, read with no call to a remote: the branch
    /// the repository's own `HEAD` names where it, or origin's copy of it,
    /// holds a commit; else the first by name of origin's branches the
    /// copy holds; else the first of its own; why where it holds none.
    /// What an offer's decision reads at where the copy names no default
    /// branch (flumes-reads-start-no-git-process).
    pub fn named_branch(&self) -> Result<String, String> {
        let repo = self.open()?;
        let held = |branch: &str| {
            commit_of(&repo, &format!("refs/heads/{branch}")).is_ok()
                || commit_of(&repo, &format!("refs/remotes/{REMOTE}/{branch}")).is_ok()
        };
        if let Ok(Some(name)) = repo.head_name() {
            let branch = name.shorten().to_str_lossy().into_owned();
            if held(&branch) {
                return Ok(branch);
            }
        }
        [format!("refs/remotes/{REMOTE}/"), "refs/heads/".to_string()]
            .iter()
            .find_map(|prefix| branches(&repo, prefix).into_iter().next())
            .ok_or_else(|| format!("{} holds no branch", self.path().display()))
    }

    /// The command that records the remote's default branch in the copy
    /// with no call to it, `git -C <git directory> remote set-head origin
    /// <branch>`, the git directory the common one, which serves a bare
    /// repository and its worktrees alike.
    pub(crate) fn set_head(&self) -> String {
        let directory = self
            .common_dir()
            .unwrap_or_else(|_| self.path().to_string_lossy().into_owned());
        format!("`git -C {directory} remote set-head {REMOTE} <branch>`")
    }

    /// Whether `commit` is an ancestor of `of`, or `of` itself, as `git
    /// merge-base --is-ancestor` answers; why where either names no
    /// commit.
    pub fn ancestor(&self, commit: &str, of: &str) -> Result<bool, String> {
        let repo = self.open()?;
        let commit = commit_of(&repo, commit)?;
        let of = commit_of(&repo, of)?;
        is_ancestor(&repo, commit, of)
    }

    /// The newest commit that both `a` and `b` hold, as `git merge-base`
    /// gives it; none where they hold none in common, and why where either
    /// names no commit.
    pub fn merge_base(&self, a: &str, b: &str) -> Result<Option<String>, String> {
        let repo = self.open()?;
        let a = commit_of(&repo, a)?;
        let b = commit_of(&repo, b)?;
        let base = repo.merge_base(a, b).map_err(|error| {
            format!("the commits that {a} and {b} both hold could not be read: {error}")
        })?;
        Ok(base.map(|base| base.detach().to_string()))
    }

    /// Whether `a` and `b` hold the same files, by the id of each one's
    /// tree, which gives each file's path, content and mode; why where
    /// either names no tree.
    pub fn same_files(&self, a: &str, b: &str) -> Result<bool, String> {
        let repo = self.open()?;
        let same = tree_of(&repo, a)?.id == tree_of(&repo, b)?.id;
        Ok(same)
    }

    /// The commits `head` holds and `start` does not, newest first, as
    /// `git rev-list <start>..<head>` gives them.
    pub fn between(&self, start: &str, head: &str) -> Result<Vec<String>, String> {
        let repo = self.open()?;
        let start = commit_of(&repo, start)?;
        let head = commit_of(&repo, head)?;
        Ok(since(&repo, start, head)?
            .into_iter()
            .map(|id| id.to_string())
            .collect())
    }

    /// How many commits `revision` holds that no ref under
    /// `refs/remotes/origin/` reaches, as `git rev-list --count <revision>
    /// --not --remotes=origin` counts them: what a main checkout's HEAD
    /// holds that the forge lacks, judged by origin's refs as the last
    /// fetch left them; why where `revision` names no commit.
    pub fn origin_lacks(&self, revision: &str) -> Result<usize, String> {
        let repo = self.open()?;
        let head = commit_of(&repo, revision)?;
        let unread = |error: gix::Error| {
            format!("the commits of {revision} that {REMOTE} lacks could not be read: {error}")
        };
        let prefix = format!("refs/remotes/{REMOTE}/");
        let references = repo.references().map_err(unread)?;
        let reached: Vec<ObjectId> = references
            .prefixed(prefix.as_str())
            .map_err(unread)?
            .filter_map(Result::ok)
            .filter_map(|reference| {
                let name = reference.name().as_bstr().to_str().ok()?.to_string();
                commit_of(&repo, &name).ok()
            })
            .collect();
        let mut count = 0;
        for info in repo
            .rev_walk([head])
            .with_hidden(reached)
            .all()
            .map_err(unread)?
        {
            info.map_err(unread)?;
            count += 1;
        }
        Ok(count)
    }

    /// The newest commit from `head` that touches `path`, as `git log -1
    /// --format=%H <head> -- <path>` gives it: the commits walked newest
    /// first by their time, with git's default simplification of history;
    /// none where no commit touches it.
    pub fn newest_touching(&self, head: &str, path: &str) -> Result<Option<String>, String> {
        let repo = self.open()?;
        let head = commit_of(&repo, head)?;
        let found = History::new(&repo, path).walk(head, &|_| true, &|_| true)?;
        Ok(found.map(|id| id.to_string()))
    }

    /// Whether a commit `head` holds and `start` does not touches `path`,
    /// as `git log <start>..<head> -- <path>` names one: walked from
    /// `head` with git's default simplification of history, a parent
    /// `start` holds counting only where it is `start` itself.
    pub fn touched_since(&self, start: &str, head: &str, path: &str) -> Result<bool, String> {
        let repo = self.open()?;
        let start = commit_of(&repo, start)?;
        let head = commit_of(&repo, head)?;
        let wanted: HashSet<ObjectId> = since(&repo, start, head)?.into_iter().collect();
        if wanted.is_empty() {
            return Ok(false);
        }
        let found = History::new(&repo, path).walk(head, &|id| wanted.contains(id), &|id| {
            wanted.contains(id) || *id == start
        })?;
        Ok(found.is_some())
    }

    /// The repository's worktrees, as `git worktree list` lists them: its
    /// main worktree, or its bare repository, then each linked one with
    /// its lock.
    pub fn worktrees(&self) -> Result<Vec<Worktree>, String> {
        let repo = self.open()?;
        let unread = |error: gix::Error| format!("the worktrees could not be read: {error}");
        let main = repo.main_repo().map_err(unread)?;
        let main = main.workdir().map_or_else(
            || main.current_dir().join(main.common_dir()),
            |top| main.current_dir().join(top),
        );
        let mut worktrees = vec![Worktree {
            path: main,
            lock: None,
        }];
        for linked in repo.worktrees().map_err(unread)? {
            let Ok(path) = linked.base() else {
                continue;
            };
            let lock = linked.is_locked().then(|| {
                linked
                    .lock_reason()
                    .map(|reason| reason.to_str_lossy().into_owned())
                    .filter(|reason| !reason.is_empty())
                    .unwrap_or_else(|| "locked".into())
            });
            worktrees.push(Worktree { path, lock });
        }
        Ok(worktrees)
    }

    /// The status of the worktree the folder is in, as `git status
    /// --porcelain=v2 --branch --untracked-files=all` gives it, ignored
    /// paths left out; read without refreshing or writing the index.
    pub fn status(&self) -> Result<Status, String> {
        use gix::status::index_worktree::Item as Worktree;
        use gix::status::plumbing::index_as_worktree::EntryStatus;
        use gix::status::Item;
        let repo = self.open()?;
        let unread = |error: gix::Error| {
            format!(
                "the status of {} could not be read: {error}",
                self.path().display()
            )
        };
        let head = repo
            .head_id()
            .map_or_else(|_| "(initial)".to_string(), |id| id.to_string());
        let branch = match repo.head_name().map_err(unread)? {
            Some(name) => {
                let name = name.as_bstr();
                name.strip_prefix(b"refs/heads/")
                    .unwrap_or(name)
                    .to_str_lossy()
                    .into_owned()
            }
            None => "(detached)".to_string(),
        };
        let mut uncommitted: BTreeSet<BString> = BTreeSet::new();
        let mut untracked: BTreeSet<BString> = BTreeSet::new();
        let items = repo
            .status(gix::progress::Discard)
            .map_err(unread)?
            .untracked_files(gix::status::UntrackedFiles::Files)
            .index_worktree_rewrites(None)
            .dirwalk_options(|options| options.empty_patterns_match_prefix(false))
            .into_iter(Vec::<BString>::new())
            .map_err(unread)?;
        for item in items {
            match item.map_err(unread)? {
                Item::TreeIndex(change) => {
                    use gix::diff::index::ChangeRef;
                    let (ChangeRef::Addition { location, .. }
                    | ChangeRef::Deletion { location, .. }
                    | ChangeRef::Modification { location, .. }
                    | ChangeRef::Rewrite { location, .. }) = change;
                    uncommitted.insert(location.into_owned());
                }
                Item::IndexWorktree(Worktree::Modification {
                    rela_path, status, ..
                }) => {
                    // A file whose stat alone differs from the index is
                    // no change: git refreshes it, and the reader leaves it.
                    if !matches!(status, EntryStatus::NeedsUpdate(_)) {
                        uncommitted.insert(rela_path);
                    }
                }
                Item::IndexWorktree(Worktree::DirectoryContents { entry, .. }) => {
                    if entry.status == gix::dir::entry::Status::Untracked {
                        let mut path = entry.rela_path;
                        if matches!(
                            entry.disk_kind,
                            Some(
                                gix::dir::entry::Kind::Directory
                                    | gix::dir::entry::Kind::Repository
                            )
                        ) {
                            path.push(b'/');
                        }
                        untracked.insert(path);
                    }
                }
                Item::IndexWorktree(Worktree::Rewrite {
                    source,
                    dirwalk_entry,
                    ..
                }) => {
                    uncommitted.insert(source.rela_path().to_owned());
                    untracked.insert(dirwalk_entry.rela_path);
                }
            }
        }
        let text = |paths: BTreeSet<BString>| {
            paths
                .into_iter()
                .map(|path| path.to_str_lossy().into_owned())
                .collect()
        };
        Ok(Status {
            branch,
            head,
            uncommitted: text(uncommitted),
            untracked: text(untracked),
        })
    }
}

/// Whether `name` is a valid branch name, as `git check-ref-format
/// --branch` judges it: `refs/heads/<name>` a valid ref, the name not
/// beginning with `-` and not `HEAD`.
pub fn valid_branch(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('-')
        && name != "HEAD"
        && gix::refs::FullName::try_from(format!("refs/heads/{name}")).is_ok()
}

/// The refs of one branch by their names, each with its commit or why it cannot
/// be read.
type RefsRead = BTreeMap<String, Result<String, String>>;

/// The commit the ref `name` names in `repo`, as [`Reader::reference`] gives
/// it.
fn reference_of(repo: &gix::Repository, name: &str) -> Result<Option<String>, String> {
    let found = repo
        .try_find_reference(name)
        .map_err(|error| format!("the ref {name} could not be read: {error}"))?;
    let Some(mut found) = found else {
        return Ok(None);
    };
    let unread = |error: String| format!("what the ref {name} names could not be read: {error}");
    let id = found
        .peel_to_id()
        .map_err(|error| unread(error.to_string()))?
        .detach();
    let object = repo
        .find_object(id)
        .map_err(|error| unread(error.to_string()))?;
    Ok((object.kind == gix::object::Kind::Commit).then(|| id.to_string()))
}

/// The commit `revision` names in `repo`, or why it names none.
fn commit_of(repo: &gix::Repository, revision: &str) -> Result<ObjectId, String> {
    let none = || format!("{revision} names no commit");
    let id = repo.rev_parse_single(revision).map_err(|_| none())?;
    let commit = id
        .object()
        .map_err(|_| none())?
        .peel_to_commit()
        .map_err(|_| none())?;
    Ok(commit.id)
}

/// The tree `revision` names in `repo`, or why it names none.
fn tree_of<'repo>(
    repo: &'repo gix::Repository,
    revision: &str,
) -> Result<gix::Tree<'repo>, String> {
    let none = || format!("{revision} names no tree");
    repo.rev_parse_single(revision)
        .map_err(|_| none())?
        .object()
        .map_err(|_| none())?
        .peel_to_tree()
        .map_err(|_| none())
}

/// The tree at `directory` in `revision`, none where the revision holds
/// no folder there.
fn folder(
    repo: &gix::Repository,
    revision: &str,
    directory: &str,
) -> Result<Option<ObjectId>, String> {
    let tree = tree_of(repo, revision)?;
    let directory = directory.trim_matches('/');
    if directory.is_empty() {
        return Ok(Some(tree.id));
    }
    let entry = tree
        .lookup_entry(components(directory))
        .map_err(|error| format!("{revision}:{directory} could not be read: {error}"))?;
    Ok(entry
        .filter(|entry| entry.mode().is_tree())
        .map(|entry| entry.object_id()))
}

/// The components of a path in a tree.
fn components(path: &str) -> impl Iterator<Item = &[u8]> {
    path.split('/')
        .filter(|part| !part.is_empty())
        .map(str::as_bytes)
}

/// Each entry of the tree `tree` and, where `visit` answers yes for a
/// folder, of the folders under it, depth first in the order of the tree,
/// each path from `under`.
fn each(
    repo: &gix::Repository,
    tree: ObjectId,
    under: &str,
    visit: &mut dyn FnMut(&Listed) -> bool,
) -> Result<(), String> {
    let found = repo
        .find_tree(tree)
        .map_err(|error| format!("the tree {tree} could not be read: {error}"))?;
    let decoded = found
        .decode()
        .map_err(|error| format!("the tree {tree} could not be read: {error}"))?;
    let entries: Vec<(gix::object::tree::EntryKind, ObjectId, BString)> = decoded
        .entries
        .iter()
        .map(|entry| {
            (
                entry.mode.kind(),
                entry.oid.to_owned(),
                entry.filename.to_owned(),
            )
        })
        .collect();
    for (kind, id, name) in entries {
        use gix::object::tree::EntryKind;
        let path = format!("{under}{}", name.to_str_lossy());
        let (mode, named) = match kind {
            EntryKind::Tree => ("040000", "tree"),
            EntryKind::Blob => ("100644", "blob"),
            EntryKind::BlobExecutable => ("100755", "blob"),
            EntryKind::Link => ("120000", "blob"),
            EntryKind::Commit => ("160000", "commit"),
        };
        let entry = Listed {
            mode,
            kind: named,
            id: id.to_string(),
            path,
        };
        if visit(&entry) && kind == EntryKind::Tree {
            each(repo, id, &format!("{}/", entry.path), visit)?;
        }
    }
    Ok(())
}

/// The repository's remotes, by name, in the order of their names.
fn remotes(repo: &gix::Repository) -> Vec<String> {
    repo.remote_names()
        .iter()
        .map(|name| name.to_str_lossy().into_owned())
        .collect()
}

/// The branches under `prefix`, `refs/heads/` or a remote's, each that
/// names a commit, `HEAD` left out, in the order of their names.
fn branches(repo: &gix::Repository, prefix: &str) -> Vec<String> {
    let Ok(platform) = repo.references() else {
        return vec![];
    };
    let Ok(all) = platform.all() else {
        return vec![];
    };
    let mut found: Vec<String> = all
        .filter_map(Result::ok)
        .filter_map(|reference| {
            let name = reference.name().as_bstr().to_str().ok()?.to_string();
            let branch = name.strip_prefix(prefix)?.to_string();
            (branch != "HEAD" && commit_of(repo, &name).is_ok()).then_some(branch)
        })
        .collect();
    found.sort();
    found
}

/// The branch `refs/remotes/origin/HEAD` names, where it is set and
/// the branch names a commit.
fn remote_head(repo: &gix::Repository) -> Option<String> {
    let found = repo
        .try_find_reference(format!("refs/remotes/{REMOTE}/HEAD").as_str())
        .ok()??;
    let gix::refs::TargetRef::Symbolic(named) = found.target() else {
        return None;
    };
    let branch = named
        .as_bstr()
        .strip_prefix(format!("refs/remotes/{REMOTE}/").as_bytes())?
        .to_str()
        .ok()?
        .to_string();
    commit_of(repo, &format!("refs/remotes/{REMOTE}/{branch}")).ok()?;
    Some(branch)
}

/// Whether `commit` is an ancestor of `of`, or `of` itself.
fn is_ancestor(repo: &gix::Repository, commit: ObjectId, of: ObjectId) -> Result<bool, String> {
    if commit == of {
        return Ok(true);
    }
    let base = repo
        .merge_base(commit, of)
        .map_err(|error| format!("the ancestry of {commit} and {of} could not be read: {error}"))?;
    Ok(base.is_some_and(|base| base.detach() == commit))
}

/// The commits `head` holds and `start` does not, newest first by their
/// time.
fn since(repo: &gix::Repository, start: ObjectId, head: ObjectId) -> Result<Vec<ObjectId>, String> {
    use gix::revision::walk::Sorting;
    use gix::traverse::commit::simple::CommitTimeOrder;
    let unread =
        |error: gix::Error| format!("the commits of {start}..{head} could not be read: {error}");
    repo.rev_walk([head])
        .with_hidden([start])
        .sorting(Sorting::ByCommitTime(CommitTimeOrder::NewestFirst))
        .all()
        .map_err(unread)?
        .map(|info| info.map(|info| info.id).map_err(unread))
        .collect()
}

/// A walk of git's history for one path, with git's default
/// simplification: a commit whose entry at the path is its one parent's
/// touches nothing, a merge whose entry is one relevant parent's follows
/// that parent alone and touches nothing, and a root commit touches the
/// path where it holds it.
struct History<'a> {
    repo: &'a gix::Repository,
    path: &'a str,
    /// Each commit's entry at the path, its kind and object, as read.
    entries: HashMap<ObjectId, Option<(gix::object::tree::EntryKind, ObjectId)>>,
}

impl<'a> History<'a> {
    fn new(repo: &'a gix::Repository, path: &'a str) -> History<'a> {
        History {
            repo,
            path,
            entries: HashMap::new(),
        }
    }

    fn unread(&self, commit: ObjectId, error: gix::Error) -> String {
        format!("{commit} could not be read at {}: {error}", self.path)
    }

    /// `commit`'s entry at the path, none where its tree holds nothing
    /// there.
    fn entry(
        &mut self,
        commit: ObjectId,
    ) -> Result<Option<(gix::object::tree::EntryKind, ObjectId)>, String> {
        if let Some(entry) = self.entries.get(&commit) {
            return Ok(*entry);
        }
        let tree = self
            .repo
            .find_commit(commit)
            .and_then(|found| found.tree())
            .map_err(|error| self.unread(commit, error))?;
        let entry = tree
            .lookup_entry(components(self.path))
            .map_err(|error| self.unread(commit, error))?
            .map(|entry| (entry.mode().kind(), entry.object_id()));
        self.entries.insert(commit, entry);
        Ok(entry)
    }

    /// `commit`'s time and parents.
    fn commit(&self, commit: ObjectId) -> Result<(i64, Vec<ObjectId>), String> {
        let found = self
            .repo
            .find_commit(commit)
            .map_err(|error| self.unread(commit, error))?;
        let time = found
            .time()
            .map_err(|error| self.unread(commit, error))?
            .seconds;
        Ok((time, found.parent_ids().map(|id| id.detach()).collect()))
    }

    /// The first commit from `head` that touches the path, walked newest
    /// first by time, each commit at most once, as `git log` walks them:
    /// only a `wanted` commit is walked or named, and a parent counts for
    /// a merge's simplification only where it is `relevant`, as git counts
    /// only a parent its range holds or the range's start itself.
    fn walk(
        &mut self,
        head: ObjectId,
        wanted: &dyn Fn(&ObjectId) -> bool,
        relevant: &dyn Fn(&ObjectId) -> bool,
    ) -> Result<Option<ObjectId>, String> {
        let mut queue = BinaryHeap::new();
        let mut seen = HashSet::new();
        let mut order = 0u64;
        let (time, parents) = self.commit(head)?;
        queue.push((time, std::cmp::Reverse(order), head, parents));
        seen.insert(head);
        while let Some((_, _, commit, parents)) = queue.pop() {
            let (touches, follow) = self.simplified(commit, &parents, relevant)?;
            if touches && wanted(&commit) {
                return Ok(Some(commit));
            }
            for parent in follow {
                if wanted(&parent) && seen.insert(parent) {
                    order += 1;
                    let (time, parents) = self.commit(parent)?;
                    queue.push((time, std::cmp::Reverse(order), parent, parents));
                }
            }
        }
        Ok(None)
    }

    /// Whether `commit` touches the path, and the parents a walk follows
    /// from it, as git's `try_to_simplify_commit` reads them.
    fn simplified(
        &mut self,
        commit: ObjectId,
        parents: &[ObjectId],
        relevant: &dyn Fn(&ObjectId) -> bool,
    ) -> Result<(bool, Vec<ObjectId>), String> {
        let here = self.entry(commit)?;
        if parents.is_empty() {
            return Ok((here.is_some(), vec![]));
        }
        let (mut relevant_parents, mut relevant_change, mut irrelevant_change) = (0, false, false);
        for parent in parents {
            let counts = relevant(parent);
            if counts {
                relevant_parents += 1;
            }
            if self.entry(*parent)? == here {
                if counts {
                    return Ok((false, vec![*parent]));
                }
                continue;
            }
            if counts {
                relevant_change = true;
            } else {
                irrelevant_change = true;
            }
        }
        let same = if relevant_parents > 0 {
            !relevant_change
        } else {
            !irrelevant_change
        };
        Ok((!same, parents.to_vec()))
    }
}

/// `path` relative to the directory `base`, with `.` and `..` taken out,
/// as a path inside a revision's tree; `None` where it climbs out of the
/// tree.
pub fn tree_path(base: &str, path: &str) -> Option<String> {
    let mut parts: Vec<&str> = base.split('/').filter(|part| !part.is_empty()).collect();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            part => parts.push(part),
        }
    }
    Some(parts.join("/"))
}

/// The unit tests of git's calls, and what the unit tests of the commands
/// and of flume host take from them: a scratch folder, a remote whose
/// `upload-pack` waits on the test, and the records of a state folder.
#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    /// A scratch folder of the test's own, removed when dropped, and the
    /// repositories the test makes in it.
    pub(crate) struct Scratch(PathBuf);

    impl Scratch {
        pub(crate) fn new(label: &str) -> Scratch {
            let dir =
                std::env::temp_dir().join(format!("flume-git-unit-{label}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("the test's scratch");
            Scratch(dir.canonicalize().expect("the scratch's path"))
        }

        pub(crate) fn path(&self, relative: &str) -> PathBuf {
            self.0.join(relative)
        }

        /// git run by the test in `at` to make the repository, its
        /// commits signed by no one.
        fn make(&self, at: &str, args: &[&str]) -> String {
            let output = crate::git_fence::fenced(&mut Command::new("git"))
                .arg("-C")
                .arg(self.path(at))
                .args(["-c", "user.name=flume tests"])
                .args(["-c", "user.email=tests@flume.invalid"])
                .args(["-c", "commit.gpgsign=false"])
                .args(["-c", "core.hooksPath=/dev/null"])
                .args(args)
                .output()
                .expect("git runs");
            assert!(
                output.status.success(),
                "git {args:?}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            String::from_utf8(output.stdout).expect("git's words")
        }

        /// git's own answer in `at`, run by the test: its output where it
        /// answered, none where it refused.
        fn answer(&self, at: &str, args: &[&str]) -> Option<String> {
            let output = crate::git_fence::fenced(&mut Command::new("git"))
                .arg("-C")
                .arg(self.path(at))
                .args(args)
                .output()
                .expect("git runs");
            output
                .status
                .success()
                .then(|| String::from_utf8(output.stdout).expect("git's words"))
        }

        /// Writes `files` in `at` and commits them all, giving the commit.
        fn commit(&self, at: &str, files: &[(&str, &str)], message: &str) -> String {
            for (path, text) in files {
                let path = self.path(at).join(path);
                std::fs::create_dir_all(path.parent().expect("a folder")).expect("its folder");
                std::fs::write(path, text).expect("the file");
            }
            self.make(at, &["add", "--all"]);
            self.make(at, &["commit", "--quiet", "--allow-empty", "-m", message]);
            self.make(at, &["rev-parse", "HEAD"]).trim().to_string()
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// The test's own git in `dir`, with no system configuration and the
    /// fence of the tests' git as its global one, its output trimmed.
    pub(crate) fn git(dir: &Path, args: &[&str]) -> String {
        let output = crate::git_fence::fenced(&mut Command::new("git"))
            .arg("-C")
            .arg(dir)
            .args(["-c", "user.name=flume tests"])
            .args(["-c", "user.email=tests@flume.invalid"])
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .output()
            .expect("git runs");
        assert!(
            output.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).trim().to_string()
    }

    /// The test's own fetch of `origin` in `dir`, a remote the test made:
    /// the one way a unit test fetches outside a profile's call, so that
    /// the fence of the files that run git's calls to a remote lists this
    /// file alone of the crate's (.config/ast-grep/rules/git-remote-calls.yml).
    pub(crate) fn fetched(dir: &Path) {
        git(dir, &["fetch", "--quiet", REMOTE]);
    }

    /// A remote with one commit on `main`, and a clone of it, fetched once
    /// with `origin/HEAD` set, whose `origin` runs `before` in a shell and
    /// then git's own `upload-pack`: the clone's folder and the remote's
    /// head.
    pub(crate) fn cloned(scratch: &Scratch, before: &str) -> (String, String) {
        let work = scratch.path("work");
        std::fs::create_dir_all(&work).expect("the work's folder");
        git(&work, &["init", "--quiet", "--initial-branch=main"]);
        git(&work, &["commit", "--quiet", "--allow-empty", "-m", "one"]);
        let remote = scratch.path("remote.git");
        git(
            &scratch.0,
            &[
                "clone",
                "--quiet",
                "--bare",
                &work.to_string_lossy(),
                &remote.to_string_lossy(),
            ],
        );
        let clone = scratch.path("clone");
        std::fs::create_dir_all(&clone).expect("the clone's folder");
        git(&clone, &["init", "--quiet", "--initial-branch=main"]);
        git(
            &clone,
            &["remote", "add", REMOTE, &remote.to_string_lossy()],
        );
        git(&clone, &["fetch", "--quiet", REMOTE]);
        git(&clone, &["remote", "set-head", REMOTE, "main"]);
        let program = scratch.path("upload-pack");
        std::fs::write(
            &program,
            format!("#!/bin/sh\n{before}\nexec git upload-pack \"$@\"\n"),
        )
        .expect("the remote's upload-pack");
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755))
            .expect("it runs");
        git(
            &clone,
            &[
                "config",
                "remote.origin.uploadpack",
                &program.to_string_lossy(),
            ],
        );
        let head = git(&remote, &["rev-parse", "main"]);
        (clone.to_string_lossy().into_owned(), head)
    }

    /// The records in the folder `records`, each by its file's name and
    /// what it holds.
    pub(crate) fn records(records: &Path) -> Vec<(String, String)> {
        let Ok(entries) = std::fs::read_dir(records) else {
            return vec![];
        };
        entries
            .filter_map(Result::ok)
            .map(|entry| {
                let held = std::fs::read_to_string(entry.path()).unwrap_or_default();
                (entry.file_name().to_string_lossy().into_owned(), held)
            })
            .collect()
    }

    /// The file whose writing lets the remote's `upload-pack` go, written
    /// when dropped, so that a test that fails leaves nothing that waits.
    pub(crate) struct Release(pub(crate) PathBuf);

    impl Release {
        pub(crate) fn go(&self) {
            std::fs::write(&self.0, "").expect("the upload-pack let go");
        }
    }

    impl Drop for Release {
        fn drop(&mut self) {
            let _ = std::fs::write(&self.0, "");
        }
    }

    /// The script a remote's `upload-pack` runs first that waits until
    /// `release` lets it go.
    pub(crate) fn waits_on(release: &Release) -> String {
        format!(
            "while [ ! -e '{}' ]; do sleep 0.05; done",
            release.0.display()
        )
    }

    /// Waits until the folder `folder` holds a record of git, or `done`
    /// says the call ended, and gives the records it holds then.
    pub(crate) fn while_it_waits(folder: &Path, done: impl Fn() -> bool) -> Vec<(String, String)> {
        loop {
            let held = records(folder);
            if held
                .iter()
                .any(|(_, record)| record.contains("what: git\n"))
                || done()
            {
                return held;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// The git fetcher over the scratch state folder `state`, each git
    /// process started through `calls`, on a clock that stands still.
    fn fetcher(state: &Path, calls: ChildCall) -> crate::profiles::fetcher::git::GitFetcher {
        crate::profiles::fetcher::git::GitFetcher::new(state, calls, Arc::new(|| 1_000))
    }

    /// history-and-host's "A git call's group and record": the git
    /// fetcher's fetch for a launch through a `Direct` on a scratch state
    /// folder, from a remote whose `upload-pack` waits on the test, runs
    /// git in a group of its own, with one record naming the test's process
    /// and `git` while it waits, and none once the launch's head gives the
    /// remote's head.
    #[test]
    fn a_git_call_runs_in_its_own_group_with_its_record() {
        use flume_seams::{Fetcher as _, HeadFor, RemoteHead};
        let scratch = Scratch::new("group");
        let release = Release(scratch.path("go"));
        let (clone, head) = cloned(&scratch, &waits_on(&release));
        let state = scratch.path("state");
        let folder = state.join("children");
        let fetcher = fetcher(&state, direct(&state));
        let read = std::thread::spawn(move || {
            match fetcher.head(&clone, REMOTE, "main", HeadFor::Launch) {
                RemoteHead::At { revision } => Ok(revision.0),
                other => Err(format!("{other:?}")),
            }
        });
        let waiting = while_it_waits(&folder, || read.is_finished());
        assert_eq!(waiting.len(), 1, "the records while it waits: {waiting:?}");
        let (leader, record) = &waiting[0];
        assert!(
            record.contains(&format!("owner: {}\n", std::process::id())),
            "the record names the test's process: {record}"
        );
        assert!(
            record.contains("what: git\n"),
            "the record names git: {record}"
        );
        let leader: libc::pid_t = leader.parse().expect("the record is named by its pid");
        // SAFETY: getpgid reads its one integer argument.
        let group = unsafe { libc::getpgid(leader) };
        assert_eq!(group, leader, "git leads a group of its own");
        release.go();
        let read = read.join().expect("the read ran to its end");
        assert_eq!(read, Ok(head), "the remote's head");
        assert_eq!(records(&folder), vec![], "the records once it has read");
    }

    /// A child call that keeps each call's arguments and limit, and runs
    /// it through a `Direct`.
    pub(crate) struct Recorded {
        direct: ChildCall,
        pub(crate) calls: std::sync::Mutex<Vec<(Vec<String>, Duration)>>,
    }

    impl Recorded {
        /// The child call recording each call, run through a `Direct` on
        /// the scratch state folder `state`.
        pub(crate) fn on(state: &Path) -> Arc<Recorded> {
            Arc::new(Recorded {
                direct: direct(state),
                calls: std::sync::Mutex::default(),
            })
        }

        /// The calls of git whose arguments hold `word`.
        pub(crate) fn of(&self, word: &str) -> usize {
            self.calls
                .lock()
                .expect("the calls")
                .iter()
                .filter(|(arguments, _)| arguments.iter().any(|argument| argument == word))
                .count()
        }
    }

    impl Run for Recorded {
        fn output(&self, call: Call, halt: &Halt) -> std::io::Result<Ended> {
            let arguments = call
                .command()
                .get_args()
                .map(|argument| argument.to_string_lossy().into_owned())
                .collect();
            self.calls
                .lock()
                .expect("the calls")
                .push((arguments, call.limit()));
            self.direct.clone().with_halt(halt.clone()).output(call)
        }
    }

    /// history-and-host's "The limit of each call": a launch's head of a
    /// branch the remote lacks, read through the git fetcher, and a prune
    /// of the repository's worktrees give the one `git fetch`
    /// weir-bounded's `TRY_FOR`, call no `git ls-remote`, and give every
    /// other call [`LOCAL_FOR`].
    #[test]
    fn the_limit_of_each_call() {
        use flume_seams::{Fetcher as _, HeadFor, RemoteHead};
        let scratch = Scratch::new("limits");
        let (clone, _) = cloned(&scratch, ":");
        let state = scratch.path("state");
        let recorded = Recorded::on(&state);
        let calls = ChildCall::of(recorded.clone());
        let git = Git::at(&clone, &calls);
        assert_eq!(
            fetcher(&state, calls.clone()).head(&clone, REMOTE, "none", HeadFor::Launch),
            RemoteHead::Lacks,
            "a branch the remote lacks"
        );
        assert_eq!(git.prune_worktrees(), Ok(()));
        let made = recorded.calls.lock().expect("the calls").clone();
        let reaching = |arguments: &[String]| {
            arguments
                .iter()
                .any(|argument| argument == "fetch" || argument == "ls-remote")
        };
        assert_eq!(recorded.of("fetch"), 1, "one git fetch among {made:?}");
        assert_eq!(
            recorded.of("ls-remote"),
            0,
            "no git ls-remote among {made:?}"
        );
        assert!(
            made.iter().any(|(arguments, _)| !reaching(arguments)),
            "a call that reaches no remote among {made:?}"
        );
        for (arguments, limit) in &made {
            let wanted = if reaching(arguments) {
                TRY_FOR
            } else {
                LOCAL_FOR
            };
            assert_eq!(*limit, wanted, "the limit of git {arguments:?}");
        }
    }

    /// history-and-host's "A remote that does not answer": a launch's head
    /// read through the git fetcher with a limit of 1 second, from a remote
    /// whose `upload-pack` sleeps 600 seconds, is refused naming the fetch,
    /// `origin` and `1s`, and no process of the call's group runs once it
    /// is refused.
    #[test]
    fn a_fetch_past_its_limit_is_ended_whole() {
        use flume_seams::{Fetcher as _, HeadFor, RemoteHead};
        let scratch = Scratch::new("limit");
        let sleeper = scratch.path("sleeper");
        let (clone, _) = cloned(
            &scratch,
            &format!("echo $$ >'{}'\nexec sleep 600", sleeper.display()),
        );
        let state = scratch.path("state");
        let folder = state.join("children");
        let fetcher = fetcher(&state, direct(&state)).with_limit(Duration::from_secs(1));
        let read = std::thread::spawn(move || {
            match fetcher.head(&clone, REMOTE, "main", HeadFor::Launch) {
                RemoteHead::Refused { reason } => Err(reason),
                other => Ok(other),
            }
        });
        let mut leader = None;
        while !read.is_finished() {
            if let Some((pid, _)) = records(&folder).into_iter().next() {
                leader = pid.parse::<libc::pid_t>().ok();
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let refused = read
            .join()
            .expect("the read ran to its end")
            .expect_err("a fetch past its limit is refused");
        for named in ["git fetch", "origin", "1s"] {
            assert!(refused.contains(named), "{named} in: {refused}");
        }
        let leader = leader.expect("the fetch's record while it ran");
        // SAFETY: killpg reads its two integer arguments; signal 0 sends
        // nothing and only asks.
        let asked = unsafe { libc::killpg(leader, 0) };
        assert!(
            asked == -1 && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH),
            "a process of the fetch's group {leader} still runs"
        );
        let slept: libc::pid_t = std::fs::read_to_string(&sleeper)
            .expect("the upload-pack started")
            .trim()
            .parse()
            .expect("its pid");
        // SAFETY: kill reads its two integer arguments; signal 0 sends
        // nothing and only asks.
        let asked = unsafe { libc::kill(slept, 0) };
        assert!(
            asked == -1 && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH),
            "the upload-pack's sleep {slept} still runs"
        );
        assert_eq!(records(&folder), vec![], "the records once it is refused");
    }

    /// seam-contracts' "A branch the copy names": a bare clone made by
    /// `git init --bare` and a fetch, its `HEAD` naming `master`, which it
    /// never made, and its copy naming no default branch, names origin's
    /// first branch by name; once its `HEAD` names `train`, which origin's
    /// copy holds, it names `train`; a repository that holds no branch
    /// names none.
    #[test]
    fn a_named_branch_is_heads_else_origins_first() {
        let scratch = Scratch::new("named");
        std::fs::create_dir_all(scratch.path("source")).expect("the source");
        std::fs::create_dir_all(scratch.path("clone.git")).expect("the clone");
        std::fs::create_dir_all(scratch.path("empty.git")).expect("the empty");
        scratch.make("source", &["init", "--quiet", "--initial-branch=main"]);
        scratch.commit("source", &[("README.md", "x\n")], "one");
        scratch.make("source", &["branch", "train"]);
        scratch.make(
            "clone.git",
            &["init", "--quiet", "--bare", "--initial-branch=master"],
        );
        let source = scratch.path("source").to_string_lossy().into_owned();
        scratch.make("clone.git", &["remote", "add", REMOTE, &source]);
        scratch.make(
            "clone.git",
            &[
                "fetch",
                "--quiet",
                REMOTE,
                "+refs/heads/*:refs/remotes/origin/*",
            ],
        );
        let clone = Reader::at(&scratch.path("clone.git").to_string_lossy());
        assert!(
            clone.default_branch().is_err(),
            "a copy with no origin/HEAD"
        );
        assert_eq!(clone.named_branch(), Ok("main".to_string()));
        scratch.make("clone.git", &["symbolic-ref", "HEAD", "refs/heads/train"]);
        assert_eq!(clone.named_branch(), Ok("train".to_string()));
        scratch.make("empty.git", &["init", "--quiet", "--bare"]);
        let empty = Reader::at(&scratch.path("empty.git").to_string_lossy());
        assert!(empty.named_branch().is_err(), "a repository with no branch");
    }

    #[test]
    fn a_path_in_a_tree_is_resolved_against_its_directory() {
        assert_eq!(
            tree_path(".config", "prompts/code.md"),
            Some(".config/prompts/code.md".into())
        );
        assert_eq!(
            tree_path(".config", "../prompts/code.md"),
            Some("prompts/code.md".into())
        );
        assert_eq!(tree_path(".config", "../../code.md"), None);
        assert_eq!(tree_path("", "./a/b.md"), Some("a/b.md".into()));
    }

    /// main-checkouts' "A dropped repository's checkout goes once it holds
    /// nothing": the commits a revision holds that no ref of origin's
    /// reaches, as `git rev-list --count <revision> --not --remotes=origin`
    /// counts them, read in flume's own process. On a clone of a remote, a
    /// commit of its own counts 1, origin's tip counts 0, and a revision
    /// the clone lacks gives the words naming it.
    #[test]
    fn the_commits_origin_lacks() {
        let scratch = Scratch::new("origin-lacks");
        let (clone, tip) = cloned(&scratch, "");
        let reader = Reader::at(&clone);
        git(
            Path::new(&clone),
            &["switch", "--quiet", "--detach", "origin/main"],
        );
        assert_eq!(reader.origin_lacks(&tip), Ok(0));
        assert_eq!(reader.origin_lacks("HEAD"), Ok(0));
        git(
            Path::new(&clone),
            &["commit", "--quiet", "--allow-empty", "-m", "its own"],
        );
        assert_eq!(reader.origin_lacks("HEAD"), Ok(1));
        let counted = git(
            Path::new(&clone),
            &["rev-list", "--count", "HEAD", "--not", "--remotes=origin"],
        );
        assert_eq!(counted, "1", "git counts as the reader does");
        let lacked = reader.origin_lacks("refs/heads/none");
        assert_eq!(lacked, Err("refs/heads/none names no commit".to_string()));
    }

    /// One read of a clone gives its own ref and origin's of each branch asked,
    /// none of a branch that it lacks, and says why one cannot be read beside
    /// the other refs of its branch.
    #[test]
    fn the_refs_of_each_branch_from_one_read() {
        let scratch = Scratch::new("refs-of");
        let (clone, tip) = cloned(&scratch, "");
        let at = Path::new(&clone);
        let branch = git(at, &["symbolic-ref", "--short", "HEAD"]);
        git(at, &["commit", "--quiet", "--allow-empty", "-m", "by hand"]);
        let own = git(at, &["rev-parse", "HEAD"]);
        std::fs::write(at.join(".git/refs/heads/torn"), "no commit").expect("a torn ref");
        let of_origin = at.join(".git/refs/remotes/origin");
        std::fs::create_dir_all(&of_origin).expect("origin's refs");
        std::fs::write(of_origin.join("torn"), format!("{tip}\n")).expect("origin's ref");
        let asked = [branch.as_str(), "lacking", "torn"].map(str::to_string);
        let read = Reader::at(&clone).refs_of(&BTreeSet::from(asked));
        let mut read = read.expect("the clone reads");
        let refs = BTreeMap::from([
            (format!("refs/heads/{branch}"), Ok(own)),
            (format!("refs/remotes/origin/{branch}"), Ok(tip.clone())),
        ]);
        assert_eq!(read.remove(&branch), Some(refs));
        assert_eq!(read.remove("lacking"), Some(BTreeMap::new()));
        let mut torn = read.remove("torn").expect("the branch with a torn ref");
        assert_eq!(torn.remove("refs/remotes/origin/torn"), Some(Ok(tip)));
        let why = torn.remove("refs/heads/torn").expect("the torn ref");
        let why = why.expect_err("it names no commit");
        assert!(why.contains("refs/heads/torn"), "{why}");
    }

    /// main-checkouts' acts: each write a keep makes, through the child
    /// call on a scratch clone. A detached worktree is added, its folder
    /// removed by hand, and added again by `--force` over git's
    /// registration; a ref is set and deleted; a key of the clone's own
    /// configuration is set and unset, and unset again with nothing set.
    #[test]
    fn a_main_checkouts_writes() {
        let scratch = Scratch::new("checkouts-writes");
        let (clone, tip) = cloned(&scratch, "");
        let calls = direct(&scratch.path("state"));
        let git_at = Git::at(&clone, &calls);
        let folder = scratch.path("checkout");
        let named = folder.to_string_lossy().into_owned();
        git_at
            .add_worktree(&named, &tip, None)
            .expect("the checkout");
        std::fs::remove_dir_all(&folder).expect("the folder removed by hand");
        assert!(
            git_at.add_worktree(&named, &tip, None).is_err(),
            "git adds a worktree over a registration with no --force"
        );
        git_at
            .add_worktree_over(&named, &tip)
            .expect("the checkout added over its registration");
        assert_eq!(git(&folder, &["rev-parse", "HEAD"]), tip);
        assert_eq!(git(&folder, &["branch", "--show-current"]), "");

        git_at
            .update_ref("refs/boomdrive/view", &tip)
            .expect("the ref set");
        let reader = Reader::at(&clone);
        assert_eq!(reader.reference("refs/boomdrive/view"), Ok(Some(tip)));
        git_at
            .delete_ref("refs/boomdrive/view")
            .expect("the ref deleted");
        assert_eq!(reader.reference("refs/boomdrive/view"), Ok(None));
        let torn = Path::new(&clone).join(".git/refs/heads/torn");
        std::fs::write(&torn, format!("{}\n", "1".repeat(40))).expect("a torn ref");
        assert!(
            reader.reference("refs/heads/torn").is_err(),
            "a ref whose commit cannot be read is taken for none"
        );
        std::fs::remove_file(&torn).expect("the torn ref removed");

        git_at
            .set_config("boomdrive.drive", "home")
            .expect("the key set");
        assert_eq!(reader.config("boomdrive.drive"), Ok(Some("home".into())));
        git_at
            .unset_config("boomdrive.drive")
            .expect("the key unset");
        assert_eq!(reader.config("boomdrive.drive"), Ok(None));
        git_at
            .unset_config("boomdrive.drive")
            .expect("a key unset again");
    }

    /// An answer as one line of text: none where there is none or it
    /// could not be read, else the value.
    fn shown<T: std::fmt::Debug>(answer: Result<Option<T>, String>) -> String {
        match answer {
            Ok(Some(value)) => format!("{value:?}"),
            Ok(None) | Err(_) => "none".into(),
        }
    }

    /// git's `-z` list split at its NULs, `prefix` taken off each.
    fn split(listed: Option<String>, prefix: &str) -> Option<Vec<String>> {
        listed.map(|listed| {
            listed
                .split('\0')
                .filter(|path| !path.is_empty())
                .filter_map(|path| path.strip_prefix(prefix))
                .map(str::to_string)
                .collect()
        })
    }

    /// flumes-reads-start-no-git-process: each read of the reader, over a
    /// scratch repository, gives what git's own answer gives, run by the
    /// test (wrong-input-is-one-table-of-cases-for-each-input).
    #[test]
    fn the_reader_answers_as_git_does() {
        let scratch = Scratch::new("reader");
        std::fs::create_dir_all(scratch.path("repository")).expect("the repository");
        std::fs::create_dir_all(scratch.path("remote")).expect("the remote");
        scratch.make("remote", &["init", "--quiet", "--bare"]);
        scratch.make("repository", &["init", "--quiet", "--initial-branch=main"]);
        let first = scratch.commit(
            "repository",
            &[
                ("README.md", "# scratch\n"),
                ("dir/b.txt", "b\n"),
                ("dir/sub/c.txt", "c\n"),
                ("plans/config.yaml", "schema: plain\n"),
                ("plans/specs/one/spec.md", "# One\n"),
                ("plans/changes/plan/tasks.md", "- [ ] 1.1 one\n"),
                ("plans/changes/planned/tasks.md", "- [ ] 1.1 other\n"),
            ],
            "the first",
        );
        std::os::unix::fs::symlink("README.md", scratch.path("repository/link")).expect("the link");
        let second = scratch.commit(
            "repository",
            &[("README.md", "# scratch, again\n"), ("dir/d.txt", "d\n")],
            "the second",
        );
        let remote = scratch.path("remote").to_string_lossy().into_owned();
        scratch.make("repository", &["remote", "add", "origin", &remote]);
        scratch.make("repository", &["remote", "add", "another", &remote]);
        scratch.make("repository", &["config", "flume.words", "one"]);
        scratch.make("repository", &["config", "--add", "flume.words", "two"]);
        scratch.make(
            "repository",
            &[
                "worktree",
                "add",
                "--quiet",
                "-b",
                "side",
                "../linked",
                "main",
            ],
        );
        let repository = scratch.path("repository").to_string_lossy().into_owned();
        let linked = scratch.path("linked").to_string_lossy().into_owned();
        let reader = Reader::at(&repository);
        let git = |args: &[&str]| scratch.answer("repository", args);
        let trimmed = |answer: Option<String>| answer.map(|text| text.trim().to_string());
        let common = |answer: Option<String>| {
            answer.map(|text| {
                let path = PathBuf::from(text.trim());
                path.canonicalize()
                    .unwrap_or(path)
                    .to_string_lossy()
                    .into_owned()
            })
        };
        let missing = "0123456789012345678901234567890123456789";
        let specs = [
            "plans/config.yaml",
            "plans/specs/.store/store.yaml",
            "plans/changes/plan",
        ];
        let listed = |revision: &str| {
            reader.listing(revision, &specs).map(|listed| {
                Some(
                    listed
                        .iter()
                        .map(|entry| {
                            format!("{} {} {}\t{}", entry.mode, entry.kind, entry.id, entry.path)
                        })
                        .collect::<Vec<_>>(),
                )
            })
        };
        let mut listing = vec!["ls-tree", "-r", "-t", "-z", "main", "--"];
        listing.extend(specs);
        let cases: Vec<(&str, String, String)> = vec![
            (
                "a commit",
                shown(reader.commit("main").map(Some)),
                shown(Ok(trimmed(git(&[
                    "rev-parse",
                    "--verify",
                    "main^{commit}",
                ])))),
            ),
            (
                "an older commit by its id",
                shown(reader.commit(&first).map(Some)),
                shown(Ok(trimmed(git(&[
                    "rev-parse",
                    "--verify",
                    &format!("{first}^{{commit}}"),
                ])))),
            ),
            (
                "a file",
                shown(reader.file("main", "dir/b.txt")),
                shown(Ok(git(&["show", "main:dir/b.txt"]))),
            ),
            (
                "a file at an older revision",
                shown(reader.file(&first, "README.md")),
                shown(Ok(git(&["show", &format!("{first}:README.md")]))),
            ),
            (
                "a link, its target",
                shown(reader.file("main", "link")),
                shown(Ok(git(&["show", "main:link"]))),
            ),
            (
                "a file the revision lacks",
                shown(reader.file(&first, "dir/d.txt")),
                shown(Ok(git(&["cat-file", "-e", &format!("{first}:dir/d.txt")]))),
            ),
            (
                "a revision the repository lacks",
                shown(reader.commit(missing).map(Some)),
                shown(Ok(git(&[
                    "rev-parse",
                    "--verify",
                    "--quiet",
                    &format!("{missing}^{{commit}}"),
                ]))),
            ),
            (
                "a branch the repository lacks",
                shown(reader.commit("refs/heads/absent").map(Some)),
                shown(Ok(git(&[
                    "rev-parse",
                    "--verify",
                    "--quiet",
                    "refs/heads/absent^{commit}",
                ]))),
            ),
            (
                "a file at a revision the repository lacks",
                shown(reader.file(missing, "README.md")),
                shown(Ok(git(&[
                    "cat-file",
                    "-e",
                    &format!("{missing}:README.md"),
                ]))),
            ),
            (
                "a tree's paths",
                shown(reader.paths("main").map(Some)),
                shown(Ok(split(
                    git(&["ls-tree", "-r", "-z", "--name-only", "main"]),
                    "",
                ))),
            ),
            (
                "a folder's paths",
                shown(reader.files("main", "dir").map(Some)),
                shown(Ok(split(
                    git(&["ls-tree", "-r", "-z", "--name-only", "main", "--", "dir/"]),
                    "dir/",
                ))),
            ),
            (
                "a folder's names",
                shown(reader.names("main", "dir").map(Some)),
                shown(Ok(split(
                    git(&["ls-tree", "-z", "--name-only", "main", "--", "dir/"]),
                    "dir/",
                ))),
            ),
            (
                "the names of a folder the revision lacks",
                shown(reader.names("main", "absent").map(Some)),
                shown(Ok(split(
                    git(&["ls-tree", "-z", "--name-only", "main", "--", "absent/"]),
                    "absent/",
                ))),
            ),
            (
                "the paths of a revision the repository lacks",
                shown(reader.paths(missing).map(Some)),
                shown(Ok(split(
                    git(&["ls-tree", "-r", "-z", "--name-only", missing]),
                    "",
                ))),
            ),
            (
                "a tree's entries at and on the way to paths",
                shown(listed("main")),
                shown(Ok(split(git(&listing), ""))),
            ),
            (
                "the common folder",
                shown(reader.common_dir().map(Some)),
                shown(Ok(common(git(&[
                    "rev-parse",
                    "--path-format=absolute",
                    "--git-common-dir",
                ])))),
            ),
            (
                "the common folder from a linked worktree",
                shown(Reader::at(&linked).common_dir().map(Some)),
                shown(Ok(common(scratch.answer(
                    "linked",
                    &["rev-parse", "--path-format=absolute", "--git-common-dir"],
                )))),
            ),
            (
                "the top of a linked worktree",
                shown(Reader::at(&format!("{linked}/dir")).top().map(Some)),
                shown(Ok(common(
                    scratch.answer("linked/dir", &["rev-parse", "--show-toplevel"]),
                ))),
            ),
            (
                "the remotes",
                shown(reader.remotes().map(Some)),
                shown(Ok(git(&["remote"]).map(|text| {
                    text.lines().map(str::to_string).collect::<Vec<_>>()
                }))),
            ),
            (
                "a configuration value",
                shown(reader.config("remote.origin.url")),
                shown(Ok(trimmed(git(&["config", "--get", "remote.origin.url"])))),
            ),
            (
                "a configuration value given twice",
                shown(reader.config("flume.words")),
                shown(Ok(trimmed(git(&["config", "--get", "flume.words"])))),
            ),
            (
                "a configuration value given none",
                shown(reader.config("flume.absent")),
                shown(Ok(trimmed(git(&["config", "--get", "flume.absent"])))),
            ),
            (
                "an ancestry",
                shown(reader.ancestor(&first, &second).map(Some)),
                shown(Ok(Some(
                    git(&["merge-base", "--is-ancestor", &first, &second]).is_some(),
                ))),
            ),
            (
                "an ancestry the other way",
                shown(reader.ancestor(&second, &first).map(Some)),
                shown(Ok(Some(
                    git(&["merge-base", "--is-ancestor", &second, &first]).is_some(),
                ))),
            ),
            (
                "a commit its own ancestor",
                shown(reader.ancestor(&second, &second).map(Some)),
                shown(Ok(Some(
                    git(&["merge-base", "--is-ancestor", &second, &second]).is_some(),
                ))),
            ),
            (
                "the newest commit two revisions both hold",
                shown(reader.merge_base(&second, &first)),
                shown(Ok(trimmed(git(&["merge-base", &second, &first])))),
            ),
            (
                "the commits between two revisions",
                shown(reader.between(&first, "main").map(Some)),
                shown(Ok(git(&["rev-list", &format!("{first}..main")]).map(
                    |text| text.lines().map(str::to_string).collect::<Vec<_>>(),
                ))),
            ),
            (
                "no commit between a revision and its ancestor",
                shown(reader.between("main", &first).map(Some)),
                shown(Ok(git(&["rev-list", &format!("main..{first}")]).map(
                    |text| text.lines().map(str::to_string).collect::<Vec<_>>(),
                ))),
            ),
        ];
        let mut wrong = vec![];
        for (case, read, given) in &cases {
            if read != given {
                wrong.push(format!("{case}: the reader gave {read}, git {given}"));
            }
        }
        for name in [
            "main",
            "feature/one",
            "a.b-c_d",
            "a..b",
            "-x",
            "x.lock",
            "HEAD",
            "a b",
            "a~b",
            "a:b",
            "a//b",
            "a/",
            ".hidden",
            "a/.b",
            "a@{b",
            "ends.",
            "back\\slash",
        ] {
            let given = scratch
                .answer("repository", &["check-ref-format", "--branch", name])
                .is_some();
            if valid_branch(name) != given {
                wrong.push(format!(
                    "the branch name {name:?}: the reader gave {}, git {given}",
                    valid_branch(name)
                ));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}
