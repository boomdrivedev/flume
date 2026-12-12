//! git, as the profiles read a repository: a repository named by its
//! directory, which is either a repository git finds there or the
//! directory holding a bare repository and its worktrees
//! (`project/project.git`, `project/main`). Every repository is a git
//! repository, so git is no tool that a profile chooses, and naming it
//! here names no tool (code-outside-a-profile-names-no-tool). Every call
//! asks nothing of a person: git never prompts.
//!
//! Two forms reach the repository that [`Git::at`]'s search finds. The
//! [`Reader`] reads it in flume's own process with gix, as sluice host
//! reads the same clones, and starts no process: refs, the commits and
//! files of a revision, a tree's paths, ancestry, configuration, the
//! common folder, the worktrees with their locks and a worktree's status
//! (flumes-reads-start-no-git-process,
//! sluice-host-reads-git-in-process-and-starts-git-only-to-reach-a-remote-or-change-the-repository).
//! [`Git`] starts git, for an act that writes a repository or a call to a
//! remote alone.

use gix::bstr::{BString, ByteSlice as _};
use gix::ObjectId;
use std::collections::{BTreeSet, BinaryHeap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The remote a repository's default branch, and a base no merge queue
/// lands, are read from where it has one
/// (a-places-base-is-read-where-its-merge-queue-lands-it-else-at-origin).
pub const REMOTE: &str = "origin";

/// A repository git is run in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Git {
    /// `-C <dir>` where git finds the repository from a directory, or
    /// `--git-dir <dir>` for the bare repository beside the worktrees.
    at: At,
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

impl Git {
    /// The repository `repository` names: git's own repository there, or
    /// the bare repository it holds, `<name>.git` first.
    pub fn at(repository: &str) -> Git {
        Git {
            at: At::of(repository),
        }
    }

    /// Where git is run: the directory it finds the repository from, or
    /// the bare repository beside the worktrees.
    pub fn path(&self) -> &Path {
        self.at.path()
    }

    /// The repository's common git directory, by its absolute path with
    /// every link resolved.
    pub fn common_dir(&self) -> Result<String, String> {
        let common = self.text(&["rev-parse", "--path-format=absolute", "--git-common-dir"])?;
        let common = PathBuf::from(common.trim());
        let common = common.canonicalize().unwrap_or(common);
        Ok(common.to_string_lossy().into_owned())
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new("git");
        match &self.at {
            At::Directory(dir) => command.arg("-C").arg(dir),
            At::GitDir(dir) => command.arg("--git-dir").arg(dir),
        };
        command.args(args).env("GIT_TERMINAL_PROMPT", "0");
        command
    }

    fn output(&self, args: &[&str]) -> Result<Output, String> {
        self.command(args)
            .output()
            .map_err(|error| format!("git {} could not run: {error}", args.join(" ")))
    }

    /// git's output, or its own words where it refused.
    pub fn bytes(&self, args: &[&str]) -> Result<Vec<u8>, String> {
        let output = self.output(args)?;
        if output.status.success() {
            Ok(output.stdout)
        } else {
            let words = String::from_utf8_lossy(&output.stderr).trim().to_string();
            Err(format!("git {}: {words}", args.join(" ")))
        }
    }

    /// git's output as text, or its own words where it refused.
    pub fn text(&self, args: &[&str]) -> Result<String, String> {
        let bytes = self.bytes(args)?;
        String::from_utf8(bytes)
            .map_err(|_| format!("git {} gave text that is not UTF-8", args.join(" ")))
    }

    /// Whether git answered yes, which a refusal is not.
    pub fn holds(&self, args: &[&str]) -> bool {
        self.output(args)
            .is_ok_and(|output| output.status.success())
    }

    /// git's yes or no where it answers by its exit, 0 for yes and 1 for
    /// no, as `merge-base --is-ancestor` does; its words where it could
    /// not answer.
    pub fn answer(&self, args: &[&str]) -> Result<bool, String> {
        let output = self.output(args)?;
        match output.status.code() {
            Some(0) => Ok(true),
            Some(1) => Ok(false),
            _ => {
                let words = String::from_utf8_lossy(&output.stderr).trim().to_string();
                Err(format!("git {}: {words}", args.join(" ")))
            }
        }
    }

    /// The commit `revision` names, or why it names none.
    pub fn commit(&self, revision: &str) -> Result<String, String> {
        self.text(&[
            "rev-parse",
            "--verify",
            "--quiet",
            &format!("{revision}^{{commit}}"),
        ])
        .map(|text| text.trim().to_string())
        .map_err(|_| format!("{revision} names no commit"))
    }

    /// The file at `path` in `revision`, `None` where the revision holds
    /// none there.
    pub fn file(&self, revision: &str, path: &str) -> Result<Option<String>, String> {
        let spec = format!("{revision}:{path}");
        if !self.holds(&["cat-file", "-e", &spec]) {
            return Ok(None);
        }
        self.text(&["show", &spec]).map(Some)
    }

    /// The paths under `directory` in `revision`, relative to it, every
    /// file at any depth.
    pub fn files(&self, revision: &str, directory: &str) -> Result<Vec<String>, String> {
        let directory = directory.trim_end_matches('/');
        let listed = self.text(&[
            "ls-tree",
            "-r",
            "--name-only",
            "-z",
            revision,
            "--",
            &format!("{directory}/"),
        ])?;
        Ok(listed
            .split('\0')
            .filter(|path| !path.is_empty())
            .filter_map(|path| path.strip_prefix(&format!("{directory}/")))
            .map(str::to_string)
            .collect())
    }

    /// The names directly under `directory` in `revision`.
    pub fn names(&self, revision: &str, directory: &str) -> Result<Vec<String>, String> {
        let directory = directory.trim_end_matches('/');
        let listed = self.text(&[
            "ls-tree",
            "--name-only",
            "-z",
            revision,
            "--",
            &format!("{directory}/"),
        ])?;
        Ok(listed
            .split('\0')
            .filter(|path| !path.is_empty())
            .filter_map(|path| path.strip_prefix(&format!("{directory}/")))
            .map(str::to_string)
            .collect())
    }

    /// `branch` fetched from `remote` to its tracking ref, `git fetch
    /// <remote> +refs/heads/<branch>:refs/remotes/<remote>/<branch>`, the
    /// one fetch of a branch every reader of a remote makes: the tracking
    /// ref, or why the fetch failed.
    pub fn fetch_branch(&self, remote: &str, branch: &str) -> Result<String, String> {
        let tracking = format!("refs/remotes/{remote}/{branch}");
        self.bytes(&[
            "fetch",
            "--quiet",
            remote,
            &format!("+refs/heads/{branch}:{tracking}"),
        ])
        .map_err(|words| format!("the fetch of {branch} from {remote} failed: {words}"))?;
        Ok(tracking)
    }

    /// Whether `remote` holds the branch `branch`, by `ls-remote
    /// --exit-code`, which exits 2 where it holds no such ref; git's words
    /// where it could not say.
    pub fn remote_holds(&self, remote: &str, branch: &str) -> Result<bool, String> {
        let args = [
            "ls-remote",
            "--exit-code",
            remote,
            &format!("refs/heads/{branch}"),
        ];
        let output = self.output(&args)?;
        match output.status.code() {
            Some(0) => Ok(true),
            Some(2) => Ok(false),
            _ => {
                let words = String::from_utf8_lossy(&output.stderr).trim().to_string();
                Err(format!("git {}: {words}", args.join(" ")))
            }
        }
    }

    /// The repository's remotes, by name.
    pub fn remotes(&self) -> Result<Vec<String>, String> {
        Ok(self
            .text(&["remote"])?
            .lines()
            .map(str::to_string)
            .collect())
    }

    /// The repository's default branch: where it has the remote, the
    /// remote's as the host's copy holds it, the branch
    /// `refs/remotes/origin/HEAD` names, with no call to the remote; where
    /// it has none, the branch its own `HEAD` names. A branch that names no
    /// commit is never the default, so a bare repository's `HEAD` left on a
    /// branch never made decides nothing, and an `origin/HEAD` the copy
    /// lacks gives none until a fetch sets it
    /// (a-host-fetches-only-for-an-act-even-under-load).
    pub fn default_branch(&self) -> Result<String, String> {
        if !self.remotes()?.iter().any(|remote| remote == REMOTE) {
            let branch = self
                .text(&["symbolic-ref", "--quiet", "--short", "HEAD"])
                .map_err(|_| "it has no remote, and its HEAD names no branch".to_string())?;
            let branch = branch.trim();
            self.commit(&format!("refs/heads/{branch}")).map_err(|_| {
                format!("it has no remote, and its HEAD names {branch}, which holds no commit")
            })?;
            return Ok(branch.to_string());
        }
        self.remote_head().ok_or_else(|| {
            format!(
                "the copy's refs/remotes/{REMOTE}/HEAD names no branch it holds, and flume asks {REMOTE} for none: a fetch sets it"
            )
        })
    }

    /// The branch `refs/remotes/origin/HEAD` names, where it is set and
    /// the branch names a commit.
    fn remote_head(&self) -> Option<String> {
        let named = self
            .text(&[
                "symbolic-ref",
                "--quiet",
                &format!("refs/remotes/{REMOTE}/HEAD"),
            ])
            .ok()?;
        let branch = named
            .trim()
            .strip_prefix(&format!("refs/remotes/{REMOTE}/"))?;
        self.commit(&format!("refs/remotes/{REMOTE}/{branch}"))
            .ok()?;
        Some(branch.to_string())
    }
}

/// Whether `path` is a git directory itself, as a bare repository is.
fn is_git_dir(path: &Path) -> bool {
    path.join("HEAD").is_file() && path.join("objects").is_dir() && path.join("refs").is_dir()
}

/// A repository read in flume's own process, with no git process: the
/// repository [`Git::at`]'s search finds, opened at each read with none
/// of git's variables of the environment applied, nothing kept between
/// reads and nothing written. Where it cannot answer, it gives the words
/// [`Git`] gave for the same read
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
    /// to a remote; none where the copy holds no such ref or it names no
    /// commit.
    pub fn reference(&self, name: &str) -> Result<Option<String>, String> {
        let repo = self.open()?;
        let found = repo
            .try_find_reference(name)
            .map_err(|error| format!("the ref {name} could not be read: {error}"))?;
        let Some(mut found) = found else {
            return Ok(None);
        };
        let Ok(id) = found.peel_to_id() else {
            return Ok(None);
        };
        Ok(repo
            .find_commit(id.detach())
            .ok()
            .map(|commit| commit.id.to_string()))
    }

    /// The repository's default branch: where it has the remote, the
    /// remote's as the host's copy holds it, the branch
    /// `refs/remotes/origin/HEAD` names, with no call to the remote; where
    /// it has none, the branch its own `HEAD` names. A branch that names no
    /// commit is never the default, so a bare repository's `HEAD` left on a
    /// branch never made decides nothing, and an `origin/HEAD` the copy
    /// lacks gives none until a fetch sets it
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
                "the copy's refs/remotes/{REMOTE}/HEAD names no branch it holds, and flume asks {REMOTE} for none: a fetch sets it"
            )
        })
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

#[cfg(test)]
mod tests {
    use super::*;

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

    /// A scratch repository of the test's own, removed when dropped.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(label: &str) -> Scratch {
            let dir =
                std::env::temp_dir().join(format!("flume-git-unit-{label}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("the test's scratch");
            Scratch(dir.canonicalize().expect("the scratch's path"))
        }

        fn path(&self, at: &str) -> PathBuf {
            self.0.join(at)
        }

        /// git run by the test in `at` to make the repository, its
        /// commits signed by no one.
        fn make(&self, at: &str, args: &[&str]) -> String {
            let output = Command::new("git")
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
            let output = Command::new("git")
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
                ("openspec/config.yaml", "schema: spec-driven\n"),
                ("openspec/specs/one/spec.md", "# One\n"),
                ("openspec/changes/plan/tasks.md", "- [ ] 1.1 one\n"),
                ("openspec/changes/planned/tasks.md", "- [ ] 1.1 other\n"),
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
            "openspec/config.yaml",
            "openspec/specs/.openspec-store/store.yaml",
            "openspec/changes/plan",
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
