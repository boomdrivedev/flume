//! git, as the profiles read a repository: a repository named by its
//! directory, which is either a repository git finds there or the
//! directory holding a bare repository and its worktrees
//! (`project/project.git`, `project/main`). Every repository is a git
//! repository, so git is no tool that a profile chooses, and naming it
//! here names no tool (code-outside-a-profile-names-no-tool). Every call
//! asks nothing of a person: git never prompts.
//!
//! Each git process starts through the child call of the flume process
//! that starts it, weir-resident's [`Run`]: in a process group of its own,
//! with its record in flume's state folder while it runs, ended whole with
//! its owner. A call to a remote, `git fetch` and `git ls-remote`, runs
//! for weir-bounded's [`TRY_FOR`] at most, and every other call has no
//! limit (each-process-a-tool-starts-goes-through-weir-residents-child-call,
//! weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote).

use std::fmt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};
use std::sync::Arc;
use std::time::Duration;
use weir_bounded::TRY_FOR;
use weir_resident::children::{Call, Run, Stopped};

/// The remote a repository's default branch, and a base no merge queue
/// lands, are read from where it has one
/// (a-places-base-is-read-where-its-merge-queue-lands-it-else-at-origin).
pub const REMOTE: &str = "origin";

/// The child call that each git process starts through: flume host's
/// children in flume host, a `Direct` on flume's state folder in every
/// other process, and a test's own in a test. It is carried to each
/// reader of a repository, never kept in a static.
pub type ChildCall = Arc<dyn Run>;

/// A repository git is run in, and the child call each of its processes
/// starts through.
#[derive(Clone)]
pub struct Git {
    /// `-C <dir>` where git finds the repository from a directory, or
    /// `--git-dir <dir>` for the bare repository beside the worktrees.
    at: At,
    calls: ChildCall,
    /// The limit of a call to a remote: weir-bounded's [`TRY_FOR`], which
    /// only this file's unit tests set shorter.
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

/// Where git is run for the repository `repository` names, found with no
/// git: git's own repository there, or the bare repository it holds,
/// `<name>.git` first.
fn found(repository: &str) -> At {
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

/// Where git is run for the repository `repository` names, found with no
/// git and no child call: the directory it finds the repository from, or
/// the bare repository beside the worktrees.
pub fn path(repository: &str) -> PathBuf {
    match found(repository) {
        At::Directory(dir) | At::GitDir(dir) => dir,
    }
}

impl Git {
    /// The repository `repository` names, as [`path`] finds it, each of its
    /// git processes started through `calls`.
    pub fn at(repository: &str, calls: &ChildCall) -> Git {
        Git {
            at: found(repository),
            calls: calls.clone(),
            remote_for: TRY_FOR,
        }
    }

    /// Where git is run: the directory it finds the repository from, or
    /// the bare repository beside the worktrees.
    pub fn path(&self) -> &Path {
        match &self.at {
            At::Directory(dir) | At::GitDir(dir) => dir,
        }
    }

    /// The repository's common git directory, by its absolute path with
    /// every link resolved.
    pub fn common_dir(&self) -> Result<String, String> {
        let common = self.text(&["rev-parse", "--path-format=absolute", "--git-common-dir"])?;
        let common = PathBuf::from(common.trim());
        let common = common.canonicalize().unwrap_or(common);
        Ok(common.to_string_lossy().into_owned())
    }

    /// The call of git with `args`, the word for its child `git`.
    fn call(&self, args: &[&str]) -> Call {
        let mut command = Command::new("git");
        match &self.at {
            At::Directory(dir) => command.arg("-C").arg(dir),
            At::GitDir(dir) => command.arg("--git-dir").arg(dir),
        };
        command.args(args).env("GIT_TERMINAL_PROMPT", "0");
        Call::new("git", command)
    }

    /// git run with `args` to its end through the child call, with no
    /// limit: its exit, output and errors once its group has ended, or why
    /// it gave none.
    fn output(&self, args: &[&str]) -> Result<Exited, String> {
        self.ended(self.call(args), args, None)
    }

    /// git run with `args`, a call to `remote` that weir-bounded calls
    /// `call`, through the child call to the limit of a call to a remote:
    /// past it, refused with weir-bounded's words, which name the call,
    /// the remote and the limit, and its output never read as its answer.
    fn reach(&self, args: &[&str], call: &str, remote: &str) -> Result<Exited, String> {
        let limited = self.call(args).with_limit(self.remote_for);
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
            (Some(_), None) => {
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

    /// git's output, or its own words where it refused.
    pub fn bytes(&self, args: &[&str]) -> Result<Vec<u8>, String> {
        let output = self.output(args)?;
        if output.status.success() {
            Ok(output.stdout)
        } else {
            Err(format!("git {}: {}", args.join(" "), output.words()))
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
            _ => Err(format!("git {}: {}", args.join(" "), output.words())),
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
    /// ref, or why the fetch failed, weir-bounded's words where its limit
    /// stopped it.
    pub fn fetch_branch(&self, remote: &str, branch: &str) -> Result<String, String> {
        let tracking = format!("refs/remotes/{remote}/{branch}");
        let args = [
            "fetch",
            "--quiet",
            remote,
            &format!("+refs/heads/{branch}:{tracking}"),
        ];
        let failed = |words: String| format!("the fetch of {branch} from {remote} failed: {words}");
        let output = self.reach(&args, "git fetch", remote).map_err(failed)?;
        if !output.status.success() {
            return Err(failed(format!(
                "git {}: {}",
                args.join(" "),
                output.words()
            )));
        }
        Ok(tracking)
    }

    /// Whether `remote` holds the branch `branch`, by `ls-remote
    /// --exit-code`, which exits 2 where it holds no such ref; git's words
    /// where it could not say, and weir-bounded's where its limit stopped
    /// it.
    pub fn remote_holds(&self, remote: &str, branch: &str) -> Result<bool, String> {
        let args = [
            "ls-remote",
            "--exit-code",
            remote,
            &format!("refs/heads/{branch}"),
        ];
        let output = self.reach(&args, "git ls-remote", remote)?;
        match output.status.code() {
            Some(0) => Ok(true),
            Some(2) => Ok(false),
            _ => Err(format!("git {}: {}", args.join(" "), output.words())),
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
                "the copy's refs/remotes/{REMOTE}/HEAD names no branch it holds, and flume asks {REMOTE} for none: a launch's fetch records it, or {} records it with no call",
                self.set_head()
            )
        })
    }

    /// The remote's default branch recorded in the copy: one fetch of the
    /// remote taking each of its branches to `refs/remotes/origin/`, which
    /// sets `refs/remotes/origin/HEAD` where it is unset and never moves
    /// it, whatever the repository's own refspec and setting, then the
    /// default branch read from the copy as [`Git::default_branch`] reads
    /// it. The fetch is a call to a remote, run to weir-bounded's limit.
    /// Refused with git's words, or weir-bounded's where its limit stopped
    /// it, where the fetch fails, or saying that it set no `origin/HEAD`,
    /// each with the command that records it with no call; a repository
    /// with no remote makes no call and is answered
    /// as [`Git::default_branch`] answers it
    /// (sluice-host-alone-fetches-and-only-when-an-act-asks).
    pub fn record_default_branch(&self) -> Result<String, String> {
        if !self.remotes()?.iter().any(|remote| remote == REMOTE) {
            return self.default_branch();
        }
        let follow = format!("remote.{REMOTE}.followRemoteHEAD=create");
        let refspec = format!("remote.{REMOTE}.fetch=+refs/heads/*:refs/remotes/{REMOTE}/*");
        let args = ["-c", &follow, "-c", &refspec, "fetch", "--quiet", REMOTE];
        let failed = |words: String| {
            format!(
                "the fetch of {REMOTE} that records its default branch failed: {words}; {} records it with no call",
                self.set_head()
            )
        };
        let output = self.reach(&args, "git fetch", REMOTE).map_err(failed)?;
        if !output.status.success() {
            return Err(failed(format!(
                "git {}: {}",
                args.join(" "),
                output.words()
            )));
        }
        self.remote_head().ok_or_else(|| {
            format!(
                "the fetch of {REMOTE} set no refs/remotes/{REMOTE}/HEAD naming a branch it holds; {} records it with no call",
                self.set_head()
            )
        })
    }

    /// The command that records the remote's default branch in the copy
    /// with no call to it, `git -C <git directory> remote set-head origin
    /// <branch>`, the git directory the common one, which serves a bare
    /// repository and its worktrees alike.
    fn set_head(&self) -> String {
        let directory = self
            .common_dir()
            .unwrap_or_else(|_| self.path().to_string_lossy().into_owned());
        format!("`git -C {directory} remote set-head {REMOTE} <branch>`")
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

/// The child call of a unit test: a `Direct` on its scratch state folder
/// `state`, made where it does not stand.
#[cfg(test)]
pub(crate) fn direct(state: &Path) -> ChildCall {
    std::fs::create_dir_all(state).expect("the test's state folder");
    Arc::new(weir_resident::children::Direct::new(state).expect("the test's child call"))
}

/// Whether `path` is a git directory itself, as a bare repository is.
fn is_git_dir(path: &Path) -> bool {
    path.join("HEAD").is_file() && path.join("objects").is_dir() && path.join("refs").is_dir()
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

    /// A scratch folder of the test's own, removed when dropped.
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
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// The test's own git in `dir`, with no system or global
    /// configuration, its output trimmed.
    fn git(dir: &Path, args: &[&str]) -> String {
        let output = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(["-c", "user.name=flume tests"])
            .args(["-c", "user.email=tests@flume.invalid"])
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .output()
            .expect("git runs");
        assert!(
            output.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).trim().to_string()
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

    /// history-and-host's "A git call's group and record": a read of a
    /// branch at origin through a `Direct` on a scratch state folder, from
    /// a remote whose `upload-pack` waits on the test, runs git in a group
    /// of its own, with one record naming the test's process and `git`
    /// while it waits, and none once it has read the remote's head.
    #[test]
    fn a_git_call_runs_in_its_own_group_with_its_record() {
        let scratch = Scratch::new("group");
        let release = Release(scratch.path("go"));
        let (clone, head) = cloned(&scratch, &waits_on(&release));
        let state = scratch.path("state");
        let folder = state.join("children");
        let git = Git::at(&clone, &direct(&state));
        let read = std::thread::spawn(move || {
            let tracking = git.fetch_branch(REMOTE, "main")?;
            git.commit(&tracking)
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
    struct Recorded {
        direct: ChildCall,
        calls: std::sync::Mutex<Vec<(Vec<String>, Option<Duration>)>>,
    }

    impl Run for Recorded {
        fn output(&self, call: Call) -> std::io::Result<weir_resident::children::Ended> {
            let arguments = call
                .command()
                .get_args()
                .map(|argument| argument.to_string_lossy().into_owned())
                .collect();
            self.calls
                .lock()
                .expect("the calls")
                .push((arguments, call.limit()));
            self.direct.output(call)
        }
    }

    /// history-and-host's "The limit of each call": a read of a branch's
    /// head, of a branch at origin that the remote lacks, of the
    /// repository's remotes and of its default branch gives the `git
    /// fetch` and the `git ls-remote` weir-bounded's `TRY_FOR`, and every
    /// other call no limit.
    #[test]
    fn only_a_call_to_a_remote_has_a_limit() {
        let scratch = Scratch::new("limits");
        let (clone, _) = cloned(&scratch, ":");
        let recorded = Arc::new(Recorded {
            direct: direct(&scratch.path("state")),
            calls: std::sync::Mutex::default(),
        });
        let calls: ChildCall = recorded.clone();
        let history = crate::host::history::GitHistory::new(calls.clone());
        let git = Git::at(&clone, &calls);
        use flume_seams::History as _;
        assert_eq!(history.head(&clone, "main"), None, "no local main");
        assert_eq!(
            history.origin_branch(&clone, "none"),
            flume_seams::OriginBranch::Lacks,
            "a branch the remote lacks"
        );
        assert_eq!(git.remotes(), Ok(vec![REMOTE.to_string()]));
        assert_eq!(git.default_branch(), Ok("main".to_string()));
        let made = recorded.calls.lock().expect("the calls").clone();
        let reaching = |arguments: &[String]| {
            arguments
                .iter()
                .any(|argument| argument == "fetch" || argument == "ls-remote")
        };
        for word in ["fetch", "ls-remote"] {
            assert!(
                made.iter()
                    .any(|(arguments, _)| arguments.iter().any(|a| a == word)),
                "a git {word} among {made:?}"
            );
        }
        assert!(
            made.iter().any(|(arguments, _)| !reaching(arguments)),
            "a call that reaches no remote among {made:?}"
        );
        for (arguments, limit) in &made {
            let wanted = reaching(arguments).then_some(TRY_FOR);
            assert_eq!(*limit, wanted, "the limit of git {arguments:?}");
        }
    }

    /// history-and-host's "The record's limit": the record of the default
    /// branch of a clone whose copy has no `origin/HEAD`, through a child
    /// call that records each call, gives `main`, its `git fetch` with
    /// weir-bounded's `TRY_FOR` and every other call with no limit.
    #[test]
    fn the_record_of_the_default_branch_is_a_call_to_a_remote() {
        let scratch = Scratch::new("record");
        let (clone, _) = cloned(&scratch, ":");
        git(
            Path::new(&clone),
            &["remote", "set-head", REMOTE, "--delete"],
        );
        let recorded = Arc::new(Recorded {
            direct: direct(&scratch.path("state")),
            calls: std::sync::Mutex::default(),
        });
        let calls: ChildCall = recorded.clone();
        let git = Git::at(&clone, &calls);
        assert!(git.default_branch().is_err(), "a copy with no origin/HEAD");
        recorded.calls.lock().expect("the calls").clear();
        assert_eq!(git.record_default_branch(), Ok("main".to_string()));
        let made = recorded.calls.lock().expect("the calls").clone();
        let fetches = |arguments: &[String]| arguments.iter().any(|a| a == "fetch");
        assert_eq!(
            made.iter()
                .filter(|(arguments, _)| fetches(arguments))
                .count(),
            1,
            "one git fetch among {made:?}"
        );
        for (arguments, limit) in &made {
            let wanted = fetches(arguments).then_some(TRY_FOR);
            assert_eq!(*limit, wanted, "the limit of git {arguments:?}");
        }
    }

    /// history-and-host's "A remote that does not answer": a read of a
    /// branch at origin with a limit of 1 second, from a remote whose
    /// `upload-pack` sleeps 600 seconds, is refused naming the fetch,
    /// `origin` and `1s`, and no process of the call's group runs once it
    /// is refused.
    #[test]
    fn a_fetch_past_its_limit_is_ended_whole() {
        let scratch = Scratch::new("limit");
        let sleeper = scratch.path("sleeper");
        let (clone, _) = cloned(
            &scratch,
            &format!("echo $$ >'{}'\nexec sleep 600", sleeper.display()),
        );
        let state = scratch.path("state");
        let folder = state.join("children");
        let mut git = Git::at(&clone, &direct(&state));
        git.remote_for = Duration::from_secs(1);
        let read = std::thread::spawn(move || git.fetch_branch(REMOTE, "main"));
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
}
