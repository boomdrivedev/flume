//! Git's history and the host's facts, read for real: the history scenarios
//! against git on scratch repositories, secrets that never repeat, a command's
//! life, a file's write time, an account's reading from its file, the bound
//! the configuration states, its two layers read by a command of its own and
//! written by none, the sources of kinds it declares in `sources/`, each fault
//! its source's own, and the room lock taken by two processes.

mod common;

use common::*;
use flume::host::config::{self, HostConfig};
use flume::host::history::GitHistory;
use flume::host::{command_of, RealHost};
use flume::profiles::fetcher::git::{GitFetcher, FLOOR};
use flume_conformance::scenario::pass_all;
use flume_conformance::seams::fetcher::{self, FetcherHarness};
use flume_conformance::seams::history::{self, HistoryHarness};
use flume_seams::*;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

struct Harness {
    repository: Repository,
    seam: GitHistory,
}

impl HistoryHarness for Harness {
    type Seam = GitHistory;

    fn seam(&self) -> &GitHistory {
        &self.seam
    }

    fn branch(&self) -> (String, String, Revision) {
        (
            self.repository.name(),
            "main".into(),
            Revision::new(self.repository.head()),
        )
    }

    fn commit(&self, _repository: &str, _branch: &str, path: &str) -> Revision {
        let count = self.repository.git(&["rev-list", "--count", "HEAD"]);
        self.repository.write(path, &format!("commit {count}\n"));
        Revision::new(self.repository.commit(path))
    }

    fn reset(&self, _repository: &str, _branch: &str, revision: &Revision) {
        self.repository
            .git(&["reset", "--quiet", "--hard", &revision.0]);
    }

    fn made_default(&self) -> String {
        "main".into()
    }

    /// A bare clone beside the repository as its `origin`, and two commits
    /// pushed to it from a clone elsewhere, which the repository never
    /// fetches.
    fn origin_ahead(&self, _repository: &str, branch: &str) -> Revision {
        let remote = self.repository.bare_remote();
        self.repository
            .git(&["remote", "add", "origin", &remote.to_string_lossy()]);
        let elsewhere = self.repository.scratch.path("elsewhere");
        git(
            &self.repository.scratch.root,
            &[
                "clone",
                "--quiet",
                &remote.to_string_lossy(),
                &elsewhere.to_string_lossy(),
            ],
        );
        for file in ["one.rs", "two.rs"] {
            std::fs::write(elsewhere.join(file), "on origin\n").expect("origin's work");
            git(&elsewhere, &["add", file]);
            git(&elsewhere, &["commit", "--quiet", "-m", file]);
        }
        git(&elsewhere, &["push", "--quiet", "origin", branch]);
        Revision::new(git(&elsewhere, &["rev-parse", "HEAD"]))
    }

    /// The test's own fetch of `origin`, as the git fetcher's for a launch
    /// leaves the copy.
    fn fetched(&self, _repository: &str) {
        self.repository.git(&["fetch", "--quiet", "origin"]);
    }

    fn origin_named(&self, _repository: &str, url: &str) {
        let remotes = self.repository.git(&["remote"]);
        let verb = if remotes.lines().any(|remote| remote == "origin") {
            "set-url"
        } else {
            "add"
        };
        self.repository.git(&["remote", verb, "origin", url]);
    }

    fn origin_removed(&self, _repository: &str) {
        self.repository.git(&["remote", "remove", "origin"]);
    }

    /// `origin/HEAD` deleted where it stands, as a repository made by
    /// `git init` and a push holds it.
    fn default_unrecorded(&self, _repository: &str) {
        self.repository
            .git(&["update-ref", "--no-deref", "-d", "refs/remotes/origin/HEAD"]);
    }
}

#[test]
fn the_history_scenarios_pass_against_git() {
    pass_all("history", &history::scenarios(), || {
        let repository = Repository::new("history");
        let seam = GitHistory::new();
        Harness { repository, seam }
    });
}

/// The git fetcher over a scratch repository, on a clock the harness steps.
struct Fetching {
    repository: Repository,
    seam: GitFetcher,
    now: std::sync::Arc<std::sync::atomic::AtomicU64>,
}

impl Fetching {
    fn new(label: &str) -> Fetching {
        let repository = Repository::new(label);
        let now = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(1_000));
        let read = now.clone();
        let seam = GitFetcher::new(
            &repository.scratch.path("state"),
            calls(),
            std::sync::Arc::new(move || read.load(std::sync::atomic::Ordering::SeqCst)),
        );
        Fetching {
            repository,
            seam,
            now,
        }
    }
}

impl FetcherHarness for Fetching {
    type Seam = GitFetcher;

    fn seam(&self) -> &GitFetcher {
        &self.seam
    }

    fn repository(&self) -> (String, String, Revision) {
        (
            self.repository.name(),
            "main".into(),
            Revision::new(self.repository.head()),
        )
    }

    /// A bare clone beside the repository as its `origin`, and two commits
    /// pushed to it from a clone elsewhere, which the repository has not
    /// fetched.
    fn origin_ahead(&self, _repository: &str, branch: &str) -> Revision {
        let remote = self.repository.bare_remote();
        self.repository
            .git(&["remote", "add", "origin", &remote.to_string_lossy()]);
        let elsewhere = self.repository.scratch.path("elsewhere");
        git(
            &self.repository.scratch.root,
            &[
                "clone",
                "--quiet",
                &remote.to_string_lossy(),
                &elsewhere.to_string_lossy(),
            ],
        );
        for file in ["one.rs", "two.rs"] {
            std::fs::write(elsewhere.join(file), "on origin\n").expect("origin's work");
            git(&elsewhere, &["add", file]);
            git(&elsewhere, &["commit", "--quiet", "-m", file]);
        }
        git(&elsewhere, &["push", "--quiet", "origin", branch]);
        Revision::new(git(&elsewhere, &["rev-parse", "HEAD"]))
    }

    fn origin_gone(&self, _repository: &str) {
        let gone = self.repository.scratch.path("gone.git");
        self.repository
            .git(&["remote", "set-url", "origin", &gone.to_string_lossy()]);
    }

    /// `origin/HEAD` deleted where it stands.
    fn default_unrecorded(&self, _repository: &str) {
        self.repository
            .git(&["update-ref", "--no-deref", "-d", "refs/remotes/origin/HEAD"]);
    }

    fn default_branch(&self, repository: &str) -> Result<String, String> {
        GitHistory::new().default_branch(repository)
    }

    fn floor_later(&self) {
        self.now
            .fetch_add(FLOOR, std::sync::atomic::Ordering::SeqCst);
    }

    /// The git fetcher logs no ask.
    fn asked(&self) -> Option<Vec<String>> {
        None
    }
}

/// seam-contracts' fetcher scenarios over the git fetcher, on scratch
/// repositories and a clock the harness steps
/// (flume-reads-each-acts-base-through-the-fetcher-its-host-names).
#[test]
fn the_git_fetcher_passes_the_fetcher_scenarios() {
    pass_all("fetcher", &fetcher::scenarios(), || {
        Fetching::new("fetcher")
    });
}

/// The branch at origin as the host's copy holds it makes no call: a
/// branch origin holds that no fetch brought lacks, and once fetched it
/// is the fetch's revision, read still with origin out of reach
/// (a-host-fetches-only-for-an-act-even-under-load).
#[test]
fn the_branch_at_origin_held_is_the_copys() {
    let harness = Harness {
        repository: Repository::new("held"),
        seam: GitHistory::new(),
    };
    let history = &harness.seam;
    let (name, branch, _) = harness.branch();
    let ahead = harness.origin_ahead(&name, &branch);
    assert_eq!(
        history.origin_held(&name, &branch),
        OriginBranch::Lacks,
        "origin's branch that no fetch brought"
    );
    harness.fetched(&name);
    assert_eq!(
        history.origin_held(&name, &branch),
        OriginBranch::At {
            revision: ahead.clone()
        },
        "origin's branch as the fetch brought it"
    );
    let gone = harness.repository.scratch.path("gone.git");
    harness
        .repository
        .git(&["remote", "set-url", "origin", &gone.to_string_lossy()]);
    assert_eq!(
        history.origin_held(&name, &branch),
        OriginBranch::At { revision: ahead },
        "the copy, with origin out of reach"
    );
}

/// origin's URL as the configuration holds it, where a host's
/// `url.<base>.insteadOf` rewrites it to a bare remote on the host, so a
/// repository's address turns on the origin its clone names and not on
/// the host's rewriting rules.
#[test]
fn a_rewritten_origin_is_read_as_configured() {
    let repository = Repository::new("rewritten");
    let bare = repository.bare_remote();
    let origin = "git@github.com:acme/acme.git";
    repository.git(&["remote", "add", "origin", origin]);
    repository.git(&[
        "config",
        &format!("url.{}.insteadOf", bare.to_string_lossy()),
        origin,
    ]);
    assert_eq!(
        repository.git(&["remote", "get-url", "origin"]),
        bare.to_string_lossy(),
        "git rewrites the origin it reaches"
    );
    assert_eq!(
        GitHistory::new().origin_url(&repository.name()),
        Some(origin.to_string()),
        "the origin as configured"
    );
}

/// A branch at origin as the host's copy holds it, read with no call to
/// the remote: each clone's `origin` out of reach, the copy's `main` is
/// read, a branch origin holds and the copy does not is lacked, and a
/// repository with no origin has none (flumes-reads-start-no-git-process).
#[test]
fn the_branch_at_origin_held_is_read_with_no_call() {
    let origin = Repository::new("held-origin");
    let remote = origin.bare_remote();
    let holds = Repository::clone_of(&remote, Scratch::new("held-holds"));
    let held = holds.git(&["rev-parse", "refs/remotes/origin/main"]);
    let lacks = Repository::clone_of(&remote, Scratch::new("held-lacks"));
    let elsewhere = Repository::clone_of(&remote, Scratch::new("held-elsewhere"));
    elsewhere.git(&["checkout", "--quiet", "-b", "feature"]);
    elsewhere.write("feature.txt", "on origin alone\n");
    elsewhere.commit("a branch the copy never fetched");
    elsewhere.git(&["push", "--quiet", "origin", "feature"]);
    for clone in [&holds, &lacks] {
        clone.git(&["remote", "set-url", "origin", "/nowhere/remote.git"]);
    }
    let none = Repository::new("held-none");
    assert_eq!(
        GitHistory::new().origin_held(&holds.name(), "main"),
        OriginBranch::At {
            revision: Revision::new(held)
        },
        "the copy's origin/main"
    );
    assert_eq!(
        GitHistory::new().origin_held(&lacks.name(), "feature"),
        OriginBranch::Lacks,
        "a branch origin holds and the copy does not"
    );
    assert_eq!(
        GitHistory::new().origin_held(&none.name(), "main"),
        OriginBranch::NoOrigin,
        "a repository with no origin"
    );
}

#[test]
fn a_head_reads_none_for_a_branch_that_does_not_exist() {
    let repository = Repository::new("no-branch");
    let history = GitHistory::new();
    assert_eq!(history.head(&repository.name(), "fix/none"), None);
    let start = Revision::new(repository.head());
    assert!(!history.holds_since(&repository.name(), &Revision::new("0".repeat(40)), &start));
}

/// The default branch is the remote's as the host's copy holds it,
/// `origin/HEAD`, with no call to the remote: none while the copy lacks
/// it, with words naming the command that records it, so the bare
/// repository's `HEAD` naming `master`, a branch never made, decides
/// nothing; `main` once a fetch set it; and the repository's own only
/// where it has no remote, none with words naming a branch never made
/// (a-repositorys-kinds-are-read-at-its-bases-revision-and-its-binding-at-its-default-branch,
/// a-host-fetches-only-for-an-act-even-under-load).
#[test]
fn the_default_branch_is_the_remotes() {
    let origin = Repository::new("default-origin");
    let remote = origin.bare_remote();
    let container = Container::of(&remote, Scratch::new("default"));
    let name = container.name();
    let history = GitHistory::new();
    container.git(&["remote", "set-url", "origin", "/nowhere/remote.git"]);
    let unset = history
        .default_branch(&name)
        .expect_err("no origin/HEAD in the copy, and the remote, out of reach, is not asked");
    assert!(
        unset.contains("refs/remotes/origin/HEAD") && unset.contains("remote set-head origin"),
        "the words of an unset origin/HEAD name no `remote set-head origin`: {unset}"
    );
    assert_eq!(container.origin_head(), "", "origin/HEAD set");
    container.git(&[
        "symbolic-ref",
        "refs/remotes/origin/HEAD",
        "refs/remotes/origin/main",
    ]);
    assert_eq!(
        history.default_branch(&name),
        Ok("main".into()),
        "the remote's, not the master the bare repository's HEAD names"
    );
    container.git(&["remote", "remove", "origin"]);
    let unmade = history
        .default_branch(&name)
        .expect_err("a HEAD naming a branch with no commit");
    assert!(
        unmade.contains("master, which holds no commit"),
        "the words of a HEAD naming a branch never made: {unmade}"
    );
    container.git(&["symbolic-ref", "HEAD", "refs/heads/main"]);
    assert_eq!(
        history.default_branch(&name),
        Ok("main".into()),
        "the repository's own where it has no remote"
    );
}

/// The repository's common git directory, from which its agents'
/// identities take its id: its own `.git`, or the bare repository its
/// worktrees share, the same from the repository and from a worktree of
/// it.
#[test]
fn the_common_git_directory_names_the_repository() {
    let repository = Repository::new("common");
    let history = GitHistory::new();
    let own = repository.dir.join(".git").canonicalize().unwrap();
    assert_eq!(
        history.common_dir(&repository.name()),
        Some(own.to_string_lossy().into_owned()),
        "the main worktree's"
    );
    let holder = repository.scratch.path("holder");
    std::fs::create_dir_all(&holder).unwrap();
    let bare = holder.join("holder.git");
    git(
        &holder,
        &[
            "clone",
            "--quiet",
            "--bare",
            &repository.name(),
            &bare.to_string_lossy(),
        ],
    );
    let bare = bare.canonicalize().unwrap();
    let from_holder = history.common_dir(&holder.to_string_lossy());
    assert_eq!(
        from_holder,
        Some(bare.to_string_lossy().into_owned()),
        "the bare repository beside its worktrees"
    );
    assert_ne!(
        flume_core::repository_id(&own.to_string_lossy()),
        flume_core::repository_id(&bare.to_string_lossy()),
        "two repositories' ids"
    );
    assert_eq!(
        history.common_dir("/"),
        None,
        "a directory in no repository"
    );
}

/// One history of the table of histories: a repository whose commits are
/// each a second after the last, by the name the table gives each.
struct Story {
    repository: Repository,
    commits: Vec<(&'static str, String)>,
}

/// The path each history of the table touches.
const TOUCHED: &str = "dir/p.txt";

impl Story {
    fn new(label: &str) -> Story {
        let repository = Repository::new(label);
        let first = repository.head();
        Story {
            repository,
            commits: vec![("first", first)],
        }
    }

    /// git in the repository, committing at the history's next second.
    fn dated(&self, args: &[&str]) {
        let at = format!("@{} +0000", 1_700_000_000 + self.commits.len() * 60);
        let output = Command::new("git")
            .arg("-C")
            .arg(&self.repository.dir)
            .args(["-c", "core.hooksPath=/dev/null"])
            .args(args)
            .env("GIT_AUTHOR_DATE", &at)
            .env("GIT_COMMITTER_DATE", &at)
            .output()
            .expect("git runs");
        assert!(
            output.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    /// `name` committed on `branch`, cut from `from` where it does not
    /// stand yet, its files written first.
    fn commit(&mut self, name: &'static str, branch: &str, from: &str, files: &[(&str, &str)]) {
        let missing = self
            .repository
            .git(&["branch", "--list", branch])
            .is_empty();
        if missing {
            let from = self.named(from);
            self.repository
                .git(&["checkout", "--quiet", "-b", branch, &from]);
        } else {
            self.repository.git(&["checkout", "--quiet", branch]);
        }
        for (path, text) in files {
            self.repository.write(path, text);
        }
        self.repository.git(&["add", "--all"]);
        self.dated(&["commit", "--quiet", "--allow-empty", "-m", name]);
        self.commits.push((name, self.repository.head()));
    }

    /// `name`, a merge of `from` into `into` whose files are those of
    /// `into`, then `files`.
    fn merge(&mut self, name: &'static str, into: &str, from: &str, files: &[(&str, &str)]) {
        self.repository.git(&["checkout", "--quiet", into]);
        self.repository.git(&[
            "merge",
            "--quiet",
            "--no-ff",
            "--no-commit",
            "-s",
            "ours",
            from,
        ]);
        for (path, text) in files {
            self.repository.write(path, text);
        }
        self.repository.git(&["add", "--all"]);
        self.dated(&["commit", "--quiet", "-m", name]);
        self.commits.push((name, self.repository.head()));
    }

    fn named(&self, name: &str) -> String {
        self.commits
            .iter()
            .find(|(named, _)| *named == name)
            .map(|(_, commit)| commit.clone())
            .unwrap_or_else(|| name.to_string())
    }

    /// git's own answer, run by the test.
    fn answer(&self, args: &[&str]) -> Option<String> {
        let output = Command::new("git")
            .arg("-C")
            .arg(&self.repository.dir)
            .args(args)
            .output()
            .expect("git runs");
        output
            .status
            .success()
            .then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
    }
}

/// The table of histories history-and-host's scenario names, each built
/// commit by commit.
fn stories() -> Vec<(&'static str, Story)> {
    let p = TOUCHED;
    let mut line = Story::new("a-line");
    line.commit("one", "main", "first", &[(p, "one\n")]);
    line.commit("other", "main", "first", &[("other", "x\n")]);
    line.commit("two", "main", "first", &[(p, "two\n")]);
    line.commit("other again", "main", "first", &[("other", "y\n")]);

    let mut one_side = Story::new("one-side");
    one_side.commit("one", "main", "first", &[(p, "one\n")]);
    one_side.commit("main", "main", "first", &[("other", "x\n")]);
    one_side.commit("side", "side", "one", &[(p, "side\n")]);
    one_side.merge("merge", "main", "side", &[(p, "side\n")]);
    one_side.commit("after", "main", "first", &[("other", "z\n")]);

    let mut both_sides = Story::new("both-sides");
    both_sides.commit("one", "main", "first", &[(p, "one\n")]);
    both_sides.commit("main", "main", "first", &[(p, "main\n")]);
    both_sides.commit("side", "side", "one", &[(p, "side\n")]);
    both_sides.merge("merge", "main", "side", &[]);
    both_sides.merge("merged back", "side", "main", &[(p, "main\n")]);

    let mut both_parents = Story::new("both-parents");
    both_parents.commit("one", "main", "first", &[(p, "one\n")]);
    both_parents.commit("main", "main", "first", &[(p, "main\n")]);
    both_parents.commit("side", "side", "one", &[(p, "side\n")]);
    both_parents.merge("merge", "main", "side", &[(p, "both\n")]);
    both_parents.commit("other", "side", "first", &[("other", "x\n")]);

    let mut back = Story::new("back");
    back.commit("one", "main", "first", &[(p, "one\n")]);
    back.commit("two", "main", "first", &[(p, "two\n")]);
    back.commit("one again", "main", "first", &[(p, "one\n")]);
    back.commit("side", "side", "one again", &[(p, "side\n")]);
    back.commit("side back", "side", "one again", &[(p, "one\n")]);
    back.commit("main", "main", "first", &[("other", "x\n")]);
    back.merge("merge", "main", "side", &[]);

    vec![
        ("a line of commits", line),
        ("a merge whose one side touches the path", one_side),
        ("a merge whose both sides touch it", both_sides),
        ("a merge that changes it from both parents", both_parents),
        ("a commit that puts it back as it was", back),
    ]
}

/// history-and-host's scenario: at each head of each history of the
/// table, and from each start, the newest commit touching the path and
/// whether it is since the start, and whether a commit since the start
/// touches it, are what git gives, run by the test
/// (flumes-reads-start-no-git-process; wrong-input-is-one-table-of-cases-for-each-input).
#[test]
fn the_newest_commit_touching_a_path_is_gits() {
    let mut wrong = vec![];
    let mut cases = 0;
    for (history, story) in stories() {
        let repository = story.repository.name();
        for (head_name, head) in &story.commits {
            let given = story
                .answer(&["log", "-1", "--format=%H", head, "--", TOUCHED])
                .filter(|commit| !commit.is_empty());
            for (start_name, start) in &story.commits {
                cases += 1;
                let at = format!("{history}, at {head_name} from {start_name}");
                let read = GitHistory::new().newest_touching(
                    &repository,
                    &Revision::new(head.clone()),
                    &Revision::new(start.clone()),
                    TOUCHED,
                );
                let gits = given.as_ref().map(|commit| Touch {
                    commit: Revision::new(commit.clone()),
                    since: story
                        .answer(&["merge-base", "--is-ancestor", commit, start])
                        .is_none(),
                });
                if read != gits {
                    wrong.push(format!("{at}: the newest touch {read:?}, git's {gits:?}"));
                }
                let since = GitHistory::new().in_commit_since(
                    &repository,
                    &Revision::new(head.clone()),
                    &Revision::new(start.clone()),
                    TOUCHED,
                );
                let gits = story
                    .answer(&[
                        "log",
                        "--format=%H",
                        &format!("{start}..{head}"),
                        "--",
                        TOUCHED,
                    ])
                    .is_some_and(|commits| !commits.is_empty());
                if since != gits {
                    wrong.push(format!("{at}: in a commit since {since}, git's {gits}"));
                }
            }
        }
    }
    assert!(cases > 100, "the table holds {cases} cases");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

fn host(scratch: &Scratch, config: HostConfig) -> RealHost {
    RealHost::new(scratch.path("state/flume"), config, None)
}

#[test]
fn a_thousand_secrets_never_repeat() {
    let scratch = Scratch::new("secrets");
    let host = host(&scratch, HostConfig::default());
    let secrets: BTreeSet<String> = (0..1000).map(|_| host.secret().0).collect();
    assert_eq!(secrets.len(), 1000);
    assert!(secrets
        .iter()
        .all(|secret| secret.len() == 64 && secret.chars().all(|c| c.is_ascii_hexdigit())));
}

#[test]
fn a_command_lives_while_its_process_does() {
    let scratch = Scratch::new("command");
    let host = host(&scratch, HostConfig::default());
    let this = host.command();
    assert!(
        this.starts_with(&format!("{}@", std::process::id())),
        "{this}"
    );
    assert!(host.alive(&this), "this command reads as ended");
    let mut child = Command::new("sleep").arg("30").spawn().expect("a child");
    let named = command_of(child.id()).expect("the child's name");
    assert!(host.alive(&named));
    let (pid, start) = named.split_once('@').unwrap();
    assert!(
        !host.alive(&format!("{pid}@{start}0")),
        "another start of the same id lives"
    );
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(!host.alive(&named), "an ended command reads as living");
    assert!(!host.alive("no command"));
}

/// The agent-processes spec's scenario "A child's environment read".
#[test]
fn a_processs_environment_is_read() {
    use flume::host::process::{environment, executable};
    let mut child = Command::new("sleep")
        .arg("30")
        .env("FLUME_TEST_MARK", "here")
        .spawn()
        .expect("a child");
    // On Linux the start returns once the child's exec is sure to go on,
    // and on a loaded host the child may still run in this test's memory,
    // whose environment its table gives, until the exec gives it its own.
    // The read itself waits out the rest of the exec.
    let own = executable(std::process::id());
    while executable(child.id()) == own {
        std::thread::yield_now();
    }
    let read = environment(child.id());
    child.kill().expect("the child ended");
    child.wait().expect("the child reaped");
    let read = read.expect("the child's environment");
    assert!(
        read.iter().any(|word| word == "FLUME_TEST_MARK=here"),
        "{read:?}"
    );
    // Above the largest process ID Linux or macOS gives.
    assert_eq!(environment(99_999_999), None);
}

/// A process started under the start's secret `secret`, each its own
/// child the test reaps, or an orphan it reads by its ID; each ended when
/// it is dropped, so the test leaves no process whatever it asserts.
struct Marked {
    child: Option<std::process::Child>,
    orphan: Option<u32>,
    mark: String,
}

impl Marked {
    fn of(secret: &Secret) -> String {
        format!("FLUME_SECRET={}", secret.0)
    }

    /// `sleep` in a session of its own, as a command the agent program
    /// starts in one, or with SIGTERM ignored.
    fn child(secret: &Secret, session: bool, ignores_term: bool) -> Marked {
        use std::os::unix::process::CommandExt;
        let mut command = Command::new("sleep");
        command.arg("300").env("FLUME_SECRET", &secret.0);
        // SAFETY: only calls that are safe between fork and exec.
        unsafe {
            command.pre_exec(move || {
                if session {
                    libc::setsid();
                }
                if ignores_term {
                    libc::signal(libc::SIGTERM, libc::SIG_IGN);
                }
                Ok(())
            });
        }
        Marked {
            child: Some(command.spawn().expect("a marked child")),
            orphan: None,
            mark: Marked::of(secret),
        }
    }

    /// `sleep` started in the background of a shell that then exits, so
    /// its parent is gone.
    fn orphan(secret: &Secret) -> Marked {
        let printed = Command::new("/bin/sh")
            .args(["-c", "sleep 300 </dev/null >/dev/null 2>&1 & echo $!"])
            .env("FLUME_SECRET", &secret.0)
            .output()
            .expect("the orphan's parent ran");
        let pid = String::from_utf8_lossy(&printed.stdout)
            .trim()
            .parse()
            .expect("the orphan's ID");
        Marked {
            child: None,
            orphan: Some(pid),
            mark: Marked::of(secret),
        }
    }

    /// Whether it still runs carrying its mark, reaping a child that was
    /// ended.
    fn ended_by_a_signal(&mut self) -> bool {
        use std::os::unix::process::ExitStatusExt;
        match (&mut self.child, self.orphan) {
            (Some(child), _) => child.wait().expect("the child reaped").signal().is_some(),
            (None, Some(pid)) => !flume::host::process::environment(pid)
                .is_some_and(|environment| environment.contains(&self.mark)),
            (None, None) => true,
        }
    }

    fn runs(&mut self) -> bool {
        self.child
            .as_mut()
            .is_some_and(|child| child.try_wait().expect("the child read").is_none())
    }
}

impl Drop for Marked {
    fn drop(&mut self) {
        if let Some(child) = &mut self.child {
            let _ = child.kill();
            let _ = child.wait();
        }
        if let Some(pid) = self.orphan {
            if flume::host::process::environment(pid)
                .is_some_and(|environment| environment.contains(&self.mark))
            {
                // SAFETY: a signal to the orphan this test started, whose
                // environment still holds its mark.
                unsafe { libc::kill(pid as libc::pid_t, libc::SIGKILL) };
            }
        }
    }
}

/// The agent-processes spec's scenario "Every process of the mark, and no
/// other".
#[test]
fn a_hold_ends_every_process_that_carries_its_mark() {
    let scratch = Scratch::new("hold-mark");
    let host = host(&scratch, HostConfig::default());
    let (first, other) = (host.secret(), host.secret());
    let mut held = [
        Marked::child(&first, true, false),
        Marked::orphan(&first),
        Marked::child(&first, false, true),
    ];
    let mut beside = Marked::child(&other, false, false);
    assert_eq!(flume::host::hold::end_marked(&first), HoldEnded::Ended);
    for (n, marked) in held.iter_mut().enumerate() {
        assert!(marked.ended_by_a_signal(), "process {n} of the mark ran on");
    }
    assert!(beside.runs(), "a process of another mark was ended");
    assert_eq!(flume::host::hold::end_marked(&other), HoldEnded::Ended);
    assert!(beside.ended_by_a_signal());
}

#[test]
fn a_files_write_time_by_the_hosts_clock() {
    let scratch = Scratch::new("write-time");
    let host = host(&scratch, HostConfig::default());
    let file = scratch.path("written");
    assert_eq!(host.write_time(&file.to_string_lossy()), None);
    std::fs::write(&file, "").unwrap();
    let written = host
        .write_time(&file.to_string_lossy())
        .expect("a write time");
    assert!(
        written.abs_diff(host.now()) <= 5,
        "{written} against {}",
        host.now()
    );
}

#[test]
fn the_bound_the_configuration_states() {
    let scratch = Scratch::new("bound");
    let file = scratch.path("config/flume/config.toml");
    assert_eq!(
        host(&scratch, HostConfig::read(&file).unwrap()).bound(),
        None
    );
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, "[host]\nagents = 2\n").unwrap();
    let config = HostConfig::read(&file).unwrap();
    assert_eq!(host(&scratch, config.clone()).bound(), Some(2));
    assert_eq!(
        config.terminal, None,
        "a terminal left out is the printed command"
    );
    std::fs::write(&file, "[host\n").unwrap();
    assert!(
        HostConfig::read(&file).is_err(),
        "a file that is no configuration"
    );
}

/// A scratch `XDG_CONFIG_HOME`'s configuration file, and the sources
/// directory beside it, made.
fn configuration(scratch: &Scratch) -> (std::path::PathBuf, std::path::PathBuf) {
    let file = scratch.path("config/flume/config.toml");
    let sources = scratch.path("config/flume/sources");
    std::fs::create_dir_all(&sources).unwrap();
    (file, sources)
}

/// The host's sources as its configuration in `file` reads them.
fn sources(scratch: &Scratch, file: &Path) -> BTreeMap<String, HostSource> {
    host(
        scratch,
        HostConfig::read(file).expect("the configuration read"),
    )
    .sources()
}

/// The host user's home, as `~` is read.
fn home() -> String {
    std::env::var("HOME").expect("a home")
}

#[test]
fn a_source_written_beside_and_renamed() {
    // `.acme.toml.tmp` is no source; renamed to `acme.toml` it declares
    // acme, its `~` the home.
    let scratch = Scratch::new("source-renamed");
    let (file, dir) = configuration(&scratch);
    let beside = dir.join(".acme.toml.tmp");
    std::fs::write(&beside, "kinds_dir = \"~/kinds/acme\"\n").unwrap();
    assert_eq!(sources(&scratch, &file), BTreeMap::new());
    let acme = dir.join("acme.toml");
    std::fs::rename(&beside, &acme).unwrap();
    assert_eq!(
        sources(&scratch, &file),
        BTreeMap::from([(
            "acme".to_string(),
            HostSource {
                file: acme.to_string_lossy().into_owned(),
                read: HostSourceRead::Read {
                    kinds_dir: format!("{}/kinds/acme", home()),
                    roles: None,
                },
            }
        )])
    );
}

#[test]
fn entries_that_are_no_source() {
    // `README`, `acme.toml~` and a directory `beta.toml/` beside `acme.toml`,
    // which alone declares a source; a link to a file reads as the file.
    let scratch = Scratch::new("no-source");
    let (file, dir) = configuration(&scratch);
    std::fs::write(dir.join("acme.toml"), "kinds_dir = \"/srv/kinds/acme\"\n").unwrap();
    std::fs::write(dir.join("README"), "kinds_dir = \"/srv/kinds/readme\"\n").unwrap();
    std::fs::write(dir.join("acme.toml~"), "kinds_dir = \"/srv/kinds/old\"\n").unwrap();
    std::fs::create_dir_all(dir.join("beta.toml")).unwrap();
    let declared: Vec<String> = sources(&scratch, &file).into_keys().collect();
    assert_eq!(declared, ["acme"]);
    let managed = scratch.path("managed/crew.toml");
    std::fs::create_dir_all(managed.parent().unwrap()).unwrap();
    std::fs::write(&managed, "kinds_dir = \"/srv/kinds/crew\"\n").unwrap();
    std::os::unix::fs::symlink(&managed, dir.join("crew.toml")).unwrap();
    let read = sources(&scratch, &file);
    assert_eq!(
        read["crew"].read,
        HostSourceRead::Read {
            kinds_dir: "/srv/kinds/crew".into(),
            roles: None,
        }
    );
    assert_eq!(read.len(), 2, "{read:?}");
}

#[test]
fn no_sources_directory() {
    // A configuration directory holding no `sources/` declares no source,
    // and its `config.toml` reads as before.
    let scratch = Scratch::new("no-sources");
    let file = scratch.path("config/flume/config.toml");
    assert_eq!(sources(&scratch, &file), BTreeMap::new());
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, "[host]\nagents = 2\n").unwrap();
    let config = HostConfig::read(&file).unwrap();
    assert_eq!(config.agents, Some(2));
    assert_eq!(host(&scratch, config).sources(), BTreeMap::new());
}

#[test]
fn each_fault_is_its_sources_own() {
    // A file that is not TOML, that gives no `kinds_dir`, one neither absolute
    // nor under `~`, or a key flume does not know, or that takes the name of
    // flume's own source, the repository's, a launch's or a name no identity
    // allows, is its own source's fault, named, and fails neither the
    // configuration nor another source; a `kinds_dir` that does not exist is
    // no fault of the file's.
    let scratch = Scratch::new("source-faults");
    let (file, dir) = configuration(&scratch);
    std::fs::write(&file, "[host]\nagents = 3\n").unwrap();
    let given = "kinds_dir = \"/srv/kinds/x\"\n";
    for (name, text) in [
        ("acme", "kinds_dir = \"/srv/kinds/acme\"\n"),
        ("gone", "kinds_dir = \"/no/such/directory\"\n"),
        ("broken", "kinds_dir = [\n"),
        ("bad", "# no kinds_dir\n"),
        ("relative", "kinds_dir = \"kinds/relative\"\n"),
        ("other", "kinds_dir = \"~other/kinds\"\n"),
        (
            "extra",
            "kinds_dir = \"/srv/kinds/extra\"\nfetch = \"https://kinds.invalid\"\n",
        ),
        ("number", "kinds_dir = 7\n"),
        ("flume", given),
        ("repo", given),
        ("launch", given),
        ("ac.me", given),
    ] {
        std::fs::write(dir.join(format!("{name}.toml")), text).unwrap();
    }
    let config = HostConfig::read(&file).expect("the configuration read whatever its sources");
    assert_eq!(config.agents, Some(3), "the file's own settings");
    let read = host(&scratch, config).sources();
    let fault = |name: &str| match &read[name] {
        HostSource {
            file,
            read: HostSourceRead::CouldNotRead { reason },
        } => {
            assert_eq!(
                file,
                &dir.join(format!("{name}.toml")).to_string_lossy(),
                "{name}'s file"
            );
            reason.clone()
        }
        source => panic!("{name} read as {source:?}"),
    };
    for (name, named) in [
        ("broken", "is not TOML"),
        ("bad", "gives no `kinds_dir`"),
        (
            "relative",
            "`kinds/relative`, which is neither absolute nor under `~`",
        ),
        (
            "other",
            "`~other/kinds`, which is neither absolute nor under `~`",
        ),
        ("extra", "`fetch` is no key"),
        ("number", "`kinds_dir` is not a path"),
        ("flume", "the source of flume's own kinds"),
        ("repo", "the source of the repository's kinds"),
        ("launch", "the source of a launch's kinds"),
        ("ac.me", "`ac.me`"),
    ] {
        let reason = fault(name);
        assert!(reason.contains(named), "{name}: {reason}");
    }
    for (name, kinds_dir) in [("acme", "/srv/kinds/acme"), ("gone", "/no/such/directory")] {
        assert_eq!(
            read[name].read,
            HostSourceRead::Read {
                kinds_dir: kinds_dir.into(),
                roles: None,
            },
            "{name}"
        );
    }
    assert_eq!(read.len(), 12, "{read:?}");
}

#[test]
fn a_sources_directory_that_cannot_be_listed_fails_the_configuration() {
    // `sources` that is no directory is the configuration's fault, as a
    // `config.toml` that cannot be read is.
    let scratch = Scratch::new("sources-unlisted");
    let file = scratch.path("config/flume/config.toml");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(scratch.path("config/flume/sources"), "a file").unwrap();
    let Err(reason) = HostConfig::read(&file) else {
        panic!("a sources directory that cannot be listed read");
    };
    assert!(reason.contains("config/flume/sources"), "{reason}");
}

#[test]
fn the_local_layer_declares_no_source() {
    // The sources are the managed layer's, read from `sources/` beside
    // `config.toml` whether the local layer is taken or not, and a local
    // file naming a source is not taken
    // (a-hosts-sources-declare-where-its-packages-lie-and-holding-one-runs-nothing).
    let scratch = Scratch::new("local-sources");
    let (managed, dir) = configuration(&scratch);
    let local = scratch.path("config/flume/config.local.toml");
    std::fs::write(&managed, "[host]\nagents = 8\n").unwrap();
    std::fs::write(dir.join("acme.toml"), "kinds_dir = \"/srv/kinds/acme\"\n").unwrap();
    let declared = |config: &HostConfig| config.sources.keys().cloned().collect::<Vec<_>>();

    std::fs::write(&local, "[streams.work]\nagents = 3\n").unwrap();
    let taken = HostConfig::read_layers(&managed, &local).expect("the configuration read");
    assert_eq!(taken.configuration.local, LocalLayer::Taken);
    assert_eq!(declared(&taken), ["acme"]);

    std::fs::write(&local, "[sources.beta]\nkinds_dir = \"/srv/kinds/beta\"\n").unwrap();
    let refused = HostConfig::read_layers(&managed, &local).expect("the configuration read");
    assert!(
        matches!(
            &refused.configuration.local,
            LocalLayer::NotTaken { keys, .. } if keys.iter().any(|key| key.starts_with("sources"))
        ),
        "{:?}",
        refused.configuration.local
    );
    assert_eq!(declared(&refused), ["acme"]);
}

/// A scratch host declaring the streams `east` and `west` and each of
/// `sources`, `(name, roles file's text)`, its roles file written beside
/// its packages' directory; the host read as a command reads it, and the
/// roles files' paths by source.
fn roles_host(
    scratch: &Scratch,
    sources: &[(&str, &str)],
) -> (RealHost, BTreeMap<String, std::path::PathBuf>) {
    let (file, dir) = configuration(scratch);
    std::fs::write(&file, "[streams.east]\n[streams.west]\n").unwrap();
    let mut files = BTreeMap::new();
    for (name, text) in sources {
        let roles = scratch.path(&format!("state/{name}/roles.toml"));
        std::fs::create_dir_all(roles.parent().unwrap()).unwrap();
        std::fs::write(&roles, text).unwrap();
        std::fs::write(
            dir.join(format!("{name}.toml")),
            format!(
                "kinds_dir = \"/srv/kinds/{name}\"\nroles = \"{}\"\n",
                roles.display()
            ),
        )
        .unwrap();
        files.insert(name.to_string(), roles);
    }
    let config = HostConfig::read(&file).expect("the configuration read");
    (host(scratch, config), files)
}

/// The run `kind` of `source` in `/r` at priority 0, with nothing else.
fn bare_run(source: &str, kind: &str) -> RoleRun {
    RoleRun {
        source: source.into(),
        repository: "/r".into(),
        kind: kind.into(),
        priority: 0,
        base: None,
        brief: None,
        name: None,
        intent: None,
        agents: RoleAgents::default(),
        answers: None,
        answerer: false,
        repositories: Vec::new(),
        kinds: BTreeMap::new(),
    }
}

/// A role configured, with its base, its brief, its run's intent and
/// settings, as the host reads them: a source's `roles` names its file,
/// under `~` read as the home, and each key of a run's entry is its
/// run's, its kind its source's own written bare or under the source's
/// name, its repository's `~` the home.
#[test]
fn a_sources_roles_name_each_run() {
    let scratch = Scratch::new("roles-run");
    let (host, _) = roles_host(
        &scratch,
        &[(
            "acme",
            "[roles.\"east/planner\"]\nrepository = \"~/r\"\nkind = \"turn\"\npriority = 5\n\
             base = \"next\"\nbrief = \"Plan the next unit.\"\nname = \"east\"\n\
             intent = \"east-planner\"\nanswers = \"The work's scope.\"\nanswerer = true\n\
             [roles.\"east/planner\".agents]\nmodel = \"opus\"\n\
             [roles.\"east/planner\".agents.stages.turn]\ninstructions = \"Be brief.\"\n\
             [roles.\"west/planner\"]\nrepository = \"/r\"\nkind = \"acme/turn\"\n",
        )],
    );
    assert_eq!(
        host.role("east/planner"),
        Some(RoleRun {
            repository: format!("{}/r", home()),
            priority: 5,
            base: Some("next".into()),
            brief: Some("Plan the next unit.".into()),
            name: Some("east".into()),
            intent: Some("east-planner".into()),
            agents: RoleAgents {
                every_stage: Settings {
                    model: Some("opus".into()),
                    ..Settings::default()
                },
                stages: BTreeMap::from([(
                    "turn".to_string(),
                    Settings {
                        instructions: Some("Be brief.".into()),
                        ..Settings::default()
                    },
                )]),
            },
            answers: Some("The work's scope.".into()),
            answerer: true,
            ..bare_run("acme", "turn")
        })
    );
    assert_eq!(
        host.role("west/planner"),
        Some(bare_run("acme", "turn")),
        "a kind under its source's own name, its priority zero and its base the default branch's"
    );
    assert!(host.roles().refused.is_empty(), "{:?}", host.roles());
}

/// A roles file is read as it stands: the source's program writes its
/// roles file beside it and renames it over the first, and the next ask
/// reads `east/ops` beside `east/planner`, nothing of flume's run between;
/// no read writes the file.
#[test]
fn a_roles_file_read_as_it_stands() {
    let scratch = Scratch::new("roles-renamed");
    let planner = "[roles.\"east/planner\"]\nrepository = \"/r\"\nkind = \"turn\"\n";
    let (host, files) = roles_host(&scratch, &[("acme", planner)]);
    let roles = &files["acme"];
    assert_eq!(
        host.roles().declared.keys().collect::<Vec<_>>(),
        ["east/planner"]
    );
    let beside = roles.with_file_name(".roles.toml.tmp");
    std::fs::write(
        &beside,
        format!("{planner}[roles.\"east/ops\"]\nrepository = \"/r\"\nkind = \"turn\"\n"),
    )
    .unwrap();
    std::fs::rename(&beside, roles).unwrap();
    let before = as_it_stands(roles);
    assert_eq!(
        host.roles().declared.keys().collect::<Vec<_>>(),
        ["east/ops", "east/planner"]
    );
    assert_eq!(host.role("east/ops"), Some(bare_run("acme", "turn")));
    assert_eq!(as_it_stands(roles), before, "a read wrote the roles file");
}

/// A standing agent, a standing answerer and a carried address, as the
/// host reads them: a standing agent's entry gives no run and a run's no
/// standing agent; a carried address of a stream the host does not
/// declare is carried.
#[test]
fn a_standing_agent_and_a_carried_address() {
    let scratch = Scratch::new("roles-standing");
    let (host, _) = roles_host(
        &scratch,
        &[(
            "acme",
            "[roles.\"east/design\"]\nagent = \"east-design\"\n\
             answers = \"A decision the design has not made.\"\n\
             [roles.\"east/operator\"]\nagent = \"east-operator\"\nsession = \"doors\"\nanswerer = true\n\
             [roles.\"east/ops\"]\nrepository = \"/r\"\nkind = \"turn\"\n\
             [roles.\"north/planner\"]\ncarried = true\nanswers = \"The work's scope.\"\n",
        )],
    );
    let standing = host.standing();
    assert_eq!(
        standing.keys().collect::<Vec<_>>(),
        ["east/design", "east/operator"]
    );
    assert_eq!(
        standing["east/operator"],
        StandingAgent {
            source: "acme".into(),
            agent: "east-operator".into(),
            session: Some("doors".into()),
            answers: None,
            answerer: true,
        }
    );
    assert_eq!(host.role("east/design"), None, "a standing address's run");
    assert!(host.role("east/ops").is_some());
    assert_eq!(
        host.declared("north/planner"),
        Ok(RoleEntry::Carried(CarriedRole {
            source: "acme".into(),
            answers: Some("The work's scope.".into()),
        }))
    );
    assert_eq!(
        host.answerer("east"),
        Some(StreamAnswerer::Stands(DeclaredBy {
            address: "east/operator".into(),
            source: "acme".into(),
        }))
    );
}

/// An entry at fault: one that names a stream, one on a stream the host
/// does not declare, another source's kind, a standing agent beside a
/// kind, points in a role's entry, and the other faults of an entry.
/// Each declares nothing for its address, named with why, and every other
/// entry of the file is declared.
#[test]
fn an_entry_at_fault_declares_nothing_for_its_address() {
    let scratch = Scratch::new("roles-faults");
    let run = "repository = \"/r\"\nkind = \"turn\"\n";
    let entries = [
        (
            "east/a",
            format!("{run}stream = \"west\"\n"),
            "its address names its stream",
        ),
        (
            "south/planner",
            run.to_string(),
            "the stream south, which the host does not declare",
        ),
        (
            "east/b",
            "repository = \"/r\"\nkind = \"beta/turn\"\n".into(),
            "not acme's own",
        ),
        (
            "east/c",
            "repository = \"/r\"\nkind = \"turn@1\"\n".into(),
            "its version the locks'",
        ),
        (
            "east/d",
            "agent = \"east-d\"\nkind = \"turn\"\n".into(),
            "both a standing agent and a kind",
        ),
        (
            "east/e",
            "agent = \"east-e\"\npriority = 5\n".into(),
            "priority beside agent",
        ),
        (
            "east/f",
            format!("{run}env = {{ A = \"b\" }}\n"),
            "an agent's environment is its account's alone",
        ),
        ("east/g", format!("{run}pool = \"work\"\n"), "gives pool"),
        ("east/h", format!("{run}account = \"w\"\n"), "gives account"),
        ("east/i", format!("{run}carried = true\n"), "carried beside"),
        (
            "east/j",
            "carried = true\nagent = \"east-j\"\n".into(),
            "carried beside agent",
        ),
        (
            "east/k",
            "carried = true\nanswerer = true\n".into(),
            "carried beside answerer",
        ),
        (
            "east/l",
            format!("{run}points = 3\n"),
            "points is no word of a role's run",
        ),
        (
            "east/m",
            format!("{run}[roles.\"east/m\".agents]\nenv = {{ A = \"b\" }}\n"),
            "env is no setting of a role's run",
        ),
        ("planner", run.to_string(), "<stream>/<role>"),
    ];
    let mut text = String::from("[roles.\"east/ok\"]\nrepository = \"/r\"\nkind = \"turn\"\n");
    for (address, entry, _) in &entries {
        text.push_str(&format!("[roles.\"{address}\"]\n{entry}"));
    }
    let (host, _) = roles_host(&scratch, &[("acme", &text)]);
    let roles = host.roles();
    assert_eq!(
        roles.declared.keys().collect::<Vec<_>>(),
        ["east/ok"],
        "{roles:?}"
    );
    for (address, _, named) in entries {
        let Err(why) = host.declared(address) else {
            panic!("{address} declared");
        };
        assert!(why.contains(named), "{address}: {why}");
        assert!(
            roles
                .refused
                .iter()
                .any(|refused| refused.address == address && refused.source == "acme"),
            "{address} not named refused"
        );
    }
    assert!(roles.unread.is_empty());
}

/// A standing role's repositories and kinds, as the host reads them: each
/// location under the home, the first its repository, and its kinds with
/// their words, checked against no source.
#[test]
fn a_standing_roles_entry_gives_its_repositories_and_kinds() {
    let scratch = Scratch::new("roles-standing-role");
    let (host, _) = roles_host(
        &scratch,
        &[(
            "acme",
            "[roles.\"east/ops\"]\nkind = \"desk\"\n\
             repositories = [\"~/code/flume\", \"~/code/blueprints\"]\n\
             [roles.\"east/ops\".kinds]\nfix = \"a failing landing or check\"\n\
             change = \"a change a design asks for\"\n\
             [roles.\"east/planner\"]\nrepository = \"/r\"\nkind = \"turn\"\n\
             [roles.\"east/planner\".kinds]\nchore = \"a chore\"\n",
        )],
    );
    let home = home();
    assert_eq!(
        host.role("east/ops"),
        Some(RoleRun {
            repository: format!("{home}/code/flume"),
            repositories: vec![
                format!("{home}/code/flume"),
                format!("{home}/code/blueprints"),
            ],
            kinds: BTreeMap::from([
                (
                    "change".to_string(),
                    "a change a design asks for".to_string()
                ),
                ("fix".to_string(), "a failing landing or check".to_string()),
            ]),
            ..bare_run("acme", "desk")
        })
    );
    assert_eq!(
        host.role("east/planner"),
        Some(RoleRun {
            kinds: BTreeMap::from([("chore".to_string(), "a chore".to_string())]),
            ..bare_run("acme", "turn")
        }),
        "any run's entry gives its kinds"
    );
    assert!(host.roles().refused.is_empty(), "{:?}", host.roles());
}

/// A standing role's entry at fault: two folders of one name, a base
/// beside repositories, kinds for a standing agent, and its other faults.
/// Each declares nothing for its address, named with why, and every other
/// entry of the file is declared.
#[test]
fn a_standing_roles_entry_at_fault_declares_nothing() {
    let scratch = Scratch::new("roles-standing-role-faults");
    let desk = "kind = \"desk\"\n";
    let entries = [
        (
            "east/a",
            format!("{desk}repositories = [\"~/a/flume\", \"~/b/flume.git\"]\n"),
            "would both take the folder flume",
        ),
        (
            "east/b",
            format!("{desk}repositories = [\"/r\"]\nbase = \"next\"\n"),
            "each checkout is at its repository's default branch, so a standing role's entry gives no base",
        ),
        (
            "east/c",
            "agent = \"east-c\"\n[roles.\"east/c\".kinds]\nfix = \"a fix\"\n".into(),
            "kinds, which is no word of a standing agent's entry",
        ),
        (
            "east/d",
            format!("{desk}repositories = []\n"),
            "names no repository",
        ),
        (
            "east/e",
            format!("{desk}repositories = [\"/r\", \"/r\"]\n"),
            "names /r twice",
        ),
        (
            "east/f",
            format!("{desk}repositories = [\"/r\"]\nrepository = \"/r\"\n"),
            "repositories beside repository",
        ),
        (
            "east/g",
            format!("{desk}repositories = [\"/g\"]\n[roles.\"east/g\".kinds]\nfix = 3\n"),
            "fix is not a string",
        ),
        (
            "east/h",
            format!("{desk}repositories = [\"/h\"]\n[roles.\"east/h\".kinds]\nfix = \"\"\n"),
            "fix is empty",
        ),
        (
            "east/i",
            "carried = true\n[roles.\"east/i\".kinds]\nfix = \"a fix\"\n".into(),
            "kinds, which is no word of a carried address's entry",
        ),
        (
            "east/j",
            format!("{desk}repositories = \"/j\"\n"),
            "repositories is not a list of locations",
        ),
    ];
    let mut text = String::from(
        "[roles.\"east/ok\"]\nkind = \"desk\"\nrepositories = [\"/r\", \"/blueprints\"]\n",
    );
    for (address, entry, _) in &entries {
        text.push_str(&format!("[roles.\"{address}\"]\n{entry}"));
    }
    let (host, _) = roles_host(&scratch, &[("acme", &text)]);
    let roles = host.roles();
    assert_eq!(
        roles.declared.keys().collect::<Vec<_>>(),
        ["east/ok"],
        "{roles:?}"
    );
    for (address, _, named) in entries {
        let Err(why) = host.declared(address) else {
            panic!("{address} declared");
        };
        assert!(why.contains(named), "{address}: {why}");
        assert!(
            roles
                .refused
                .iter()
                .any(|refused| refused.address == address && refused.source == "acme"),
            "{address} not named refused"
        );
    }
}

/// A roles file that is not TOML: acme's roles file declares no role and
/// is named with why, and beta's `west/ops` is declared; a file that
/// cannot be read, and one giving another key than `roles`, likewise.
#[test]
fn a_roles_file_that_cannot_be_read_declares_no_role() {
    let scratch = Scratch::new("roles-unread");
    let (host, files) = roles_host(
        &scratch,
        &[
            ("acme", "[roles.\"east/ops\"\nrepository = \"/r\"\n"),
            (
                "beta",
                "[roles.\"west/ops\"]\nrepository = \"/r\"\nkind = \"turn\"\n",
            ),
            ("gamma", "kinds = 3\n"),
        ],
    );
    std::fs::remove_file(&files["gamma"]).unwrap();
    std::fs::write(
        scratch.path("config/flume/sources/delta.toml"),
        format!(
            "kinds_dir = \"/srv/kinds/delta\"\nroles = \"{}\"\n",
            scratch.path("state/delta/roles.toml").display()
        ),
    )
    .unwrap();
    std::fs::create_dir_all(scratch.path("state/delta")).unwrap();
    std::fs::write(scratch.path("state/delta/roles.toml"), "kinds = 3\n").unwrap();
    let host = {
        drop(host);
        let file = scratch.path("config/flume/config.toml");
        self::host(&scratch, HostConfig::read(&file).unwrap())
    };
    let roles = host.roles();
    assert_eq!(roles.declared.keys().collect::<Vec<_>>(), ["west/ops"]);
    assert_eq!(roles.unread["acme"].file, files["acme"].to_string_lossy());
    assert!(
        roles.unread["acme"].reason.contains("is not TOML"),
        "{roles:?}"
    );
    assert!(
        roles.unread["gamma"].reason.contains("could not be read"),
        "{roles:?}"
    );
    assert!(
        roles.unread["delta"]
            .reason
            .contains("`kinds` is no key of a roles file"),
        "{roles:?}"
    );
    assert!(host
        .declared("east/ops")
        .is_err_and(|why| why.contains("no source")));
}

/// One address declared by two sources, and two addresses for one place:
/// neither is declared, each named with both.
#[test]
fn what_two_entries_claim_is_neithers() {
    let scratch = Scratch::new("roles-claimed");
    let (host, _) = roles_host(
        &scratch,
        &[
            (
                "acme",
                "[roles.\"east/planner\"]\nrepository = \"/r\"\nkind = \"turn\"\n\
                 [roles.\"east/ops\"]\nrepository = \"/r\"\nkind = \"turn\"\nname = \"planner\"\n\
                 [roles.\"west/ops\"]\nrepository = \"/r\"\nkind = \"turn\"\nname = \"planner\"\n\
                 [roles.\"west/design\"]\nrepository = \"/s\"\nkind = \"turn\"\nname = \"planner\"\n",
            ),
            ("beta", "[roles.\"east/planner\"]\nagent = \"east-planner\"\n"),
        ],
    );
    let Err(why) = host.declared("east/planner") else {
        panic!("east/planner declared");
    };
    assert!(why.contains("acme") && why.contains("beta"), "{why}");
    for address in ["east/ops", "west/ops"] {
        let Err(why) = host.declared(address) else {
            panic!("{address} declared");
        };
        assert!(
            why.contains("east/ops") && why.contains("west/ops") && why.contains("turn--planner"),
            "{why}"
        );
    }
    assert!(
        host.role("west/design").is_some(),
        "a run of the same name in another repository"
    );
    assert_eq!(host.roles().refused.len(), 4, "{:?}", host.roles());
}

/// Each stream's answerer: the role a source declares the answerer of its
/// stream; none where no role is declared so; and both roles, contested,
/// where two stand behind one stream
/// (the-answerer-behind-a-stream-gets-each-stall-of-its-places).
#[test]
fn the_answerer_behind_each_stream() {
    let scratch = Scratch::new("roles-answerer");
    let (host, files) = roles_host(
        &scratch,
        &[(
            "acme",
            "[roles.\"east/operator\"]\nrepository = \"/r\"\nkind = \"turn\"\nanswerer = true\n\
             [roles.\"west/operator\"]\nrepository = \"/r\"\nkind = \"turn\"\nanswerer = true\n",
        )],
    );
    let door = |address: &str| {
        Some(StreamAnswerer::Stands(DeclaredBy {
            address: address.into(),
            source: "acme".into(),
        }))
    };
    assert_eq!(host.answerer("east"), door("east/operator"));
    assert_eq!(host.answerer("west"), door("west/operator"));
    assert_eq!(host.answerer(DEFAULT_STREAM), None);

    std::fs::write(
        &files["acme"],
        "[roles.\"east/ops\"]\nrepository = \"/r\"\nkind = \"turn\"\n",
    )
    .unwrap();
    for stream in ["east", "west", DEFAULT_STREAM] {
        assert_eq!(host.answerer(stream), None, "{stream}");
    }

    let (host, _) = roles_host(
        &scratch,
        &[
            (
                "acme",
                "[roles.\"east/operator\"]\nrepository = \"/r\"\nkind = \"turn\"\nanswerer = true\n",
            ),
            ("beta", "[roles.\"east/ops\"]\nagent = \"east-ops\"\nanswerer = true\n"),
        ],
    );
    assert_eq!(
        host.answerer("east"),
        Some(StreamAnswerer::Contested {
            roles: vec![
                DeclaredBy {
                    address: "east/operator".into(),
                    source: "acme".into(),
                },
                DeclaredBy {
                    address: "east/ops".into(),
                    source: "beta".into(),
                },
            ],
        })
    );
}

/// The host's answering roles: each role that says what it answers, by
/// its address, with its stream and its words; a role that says nothing
/// of what it answers is not among them.
#[test]
fn the_roles_a_host_answers_with() {
    let scratch = Scratch::new("roles-answering");
    let (host, _) = roles_host(
        &scratch,
        &[(
            "acme",
            "[roles.\"east/planner\"]\nrepository = \"/r\"\nkind = \"turn\"\nanswers = \"The work's scope.\"\n\
             [roles.\"east/ops\"]\nrepository = \"/r\"\nkind = \"turn\"\nanswers = \"A live system.\"\n\
             [roles.\"west/ops\"]\nrepository = \"/r\"\nkind = \"turn\"\nanswers = \"A live system.\"\n\
             [roles.\"east/design\"]\nagent = \"east-design\"\nanswers = \"A screen's look.\"\n\
             [roles.\"north/design\"]\ncarried = true\nanswers = \"A decision.\"\n\
             [roles.\"east/reviewer\"]\nrepository = \"/r\"\nkind = \"turn\"\n",
        )],
    );
    let answering: Vec<(String, String, String)> = host
        .answering()
        .into_iter()
        .map(|role| (role.address, role.stream, role.answers))
        .collect();
    let role = |address: &str, stream: &str, answers: &str| {
        (address.to_string(), stream.to_string(), answers.to_string())
    };
    assert_eq!(
        answering,
        [
            role("east/design", "east", "A screen's look."),
            role("east/ops", "east", "A live system."),
            role("east/planner", "east", "The work's scope."),
            role("north/design", "north", "A decision."),
            role("west/ops", "west", "A live system."),
        ]
    );
}

/// A source's `roles` neither absolute nor under `~` is its file's fault,
/// as its `kinds_dir` would be.
#[test]
fn a_sources_roles_path_at_fault() {
    let scratch = Scratch::new("roles-path");
    let (file, dir) = configuration(&scratch);
    std::fs::write(
        dir.join("acme.toml"),
        "kinds_dir = \"/srv/kinds/acme\"\nroles = \"state/roles.toml\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("beta.toml"),
        "kinds_dir = \"/srv/kinds/beta\"\nroles = 3\n",
    )
    .unwrap();
    let read = sources(&scratch, &file);
    for (name, named) in [
        (
            "acme",
            "`roles` is `state/roles.toml`, which is neither absolute nor under `~`",
        ),
        ("beta", "`roles` is not a path"),
    ] {
        let HostSourceRead::CouldNotRead { reason } = &read[name].read else {
            panic!("{name} read");
        };
        assert!(reason.contains(named), "{name}: {reason}");
    }
}

/// A `config.toml` giving `[roles]` is unreadable, naming it and that a
/// source declares a role, as a command of its own reads it.
#[test]
fn a_roles_table_in_the_hosts_configuration_is_unreadable() {
    let scratch = Scratch::new("roles-table");
    let (file, _) = configuration(&scratch);
    std::fs::write(
        &file,
        "[streams.east]\n[roles.\"east/planner\"]\nrepository = \"/r\"\nkind = \"turn\"\n",
    )
    .unwrap();
    let Err(reason) = HostConfig::read(&file) else {
        panic!("a configuration with [roles] read");
    };
    assert!(
        reason.contains("[roles]") && reason.contains("a source declares each role"),
        "{reason}"
    );
    let answer = read_host(&scratch);
    let refused = answer["refused"].as_str().unwrap_or_default();
    assert!(
        refused.contains("[roles]") && refused.contains("a source declares each role"),
        "{answer}"
    );
}

/// The host over the two layers in `scratch`'s `config/flume`, as a
/// command reads them, its state in `state/flume`: its configuration, its
/// bound, its streams and a fix's label, as JSON; or its refusal.
fn read_host(scratch: &Scratch) -> serde_json::Value {
    let dir = scratch.path("config/flume");
    match HostConfig::read_layers(&dir.join("config.toml"), &dir.join("config.local.toml")) {
        Ok(config) => {
            let host = RealHost::new(scratch.path("state/flume"), config, None);
            serde_json::json!({
                "configuration": host.configuration(),
                "bound": host.bound(),
                "streams": host.streams(),
                "label": host.label_for(&RepositoryName::of_folder("/r"), "fix"),
            })
        }
        Err(refused) => serde_json::json!({ "refused": refused }),
    }
}

/// A file's content and write time.
fn as_it_stands(path: &Path) -> (String, std::time::SystemTime) {
    (
        std::fs::read_to_string(path).unwrap(),
        std::fs::metadata(path).unwrap().modified().unwrap(),
    )
}

/// `RealHost` over `config.toml` and `config.local.toml` in a scratch
/// configuration folder, as a command reads them: the local layer
/// taken key by key, a kind's label among it, a pinned key passed over,
/// an account's variables `<set>`, a local layer setting a pool not
/// taken, and no local file; and neither file's content or write time
/// changed by any read
/// (the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it).
#[test]
fn the_host_reads_both_layers_and_writes_neither() {
    let scratch = Scratch::new("layers");
    let dir = scratch.path("config/flume");
    std::fs::create_dir_all(&dir).unwrap();
    let managed = dir.join("config.toml");
    let local = dir.join("config.local.toml");
    std::fs::write(
        &managed,
        "[host]\nagents = 8\npin = [\"streams.work.session\"]\n\
         [streams.work]\nagents = 6\npool = \"work\"\n\
         [pools.work]\nstrategy = \"fill-first\"\n\
         accounts = [{ name = \"w\", program = \"agent\", env = { AGENT_HOME = \"~/.agent-w\" } }]\n\
         [kinds.fix]\nlabel = \"construction\"\n",
    )
    .unwrap();
    let read = || {
        let answer = read_host(&scratch);
        assert_eq!(answer.get("refused"), None, "{answer}");
        answer
    };
    let value = |answer: &serde_json::Value, key: &str| {
        answer["configuration"]["values"]
            .as_array()
            .unwrap()
            .iter()
            .find(|value| value["key"] == key)
            .map(|value| (value["value"].clone(), value["layer"].clone()))
            .unwrap_or_else(|| panic!("no {key} in {answer}"))
    };

    std::fs::write(
        &local,
        "[streams.work]\nagents = 3\npriority = 30\nsession = \"office\"\n\
         [kinds.fix]\nlabel = \"operation\"\n",
    )
    .unwrap();
    let before = (as_it_stands(&managed), as_it_stands(&local));
    let answer = read();
    assert_eq!(answer["configuration"]["local"]["state"], "taken");
    assert_eq!(answer["bound"], 8);
    assert_eq!(answer["streams"]["work"]["agents"], 3);
    assert_eq!(answer["streams"]["work"]["priority"], 30);
    assert_eq!(answer["streams"]["work"]["pool"], "work");
    assert_eq!(
        answer["label"],
        serde_json::json!({"name": "operation", "from": "host-kind"})
    );
    assert_eq!(
        value(&answer, "streams.work.agents"),
        (serde_json::json!("3"), serde_json::json!("local"))
    );
    assert_eq!(
        value(&answer, "streams.work.pool"),
        (serde_json::json!("\"work\""), serde_json::json!("managed"))
    );
    assert_eq!(
        value(&answer, "pools.work.accounts[0].env.AGENT_HOME"),
        (serde_json::json!(SET), serde_json::json!("managed"))
    );
    assert_eq!(
        answer["configuration"]["passed_over"],
        serde_json::json!([{"key": "streams.work.session", "pin": "streams.work.session"}])
    );
    assert!(
        !answer.to_string().contains(".agent-w"),
        "a variable's value in {answer}"
    );
    assert_eq!(
        (as_it_stands(&managed), as_it_stands(&local)),
        before,
        "a read changed a file"
    );

    std::fs::write(
        &local,
        "[streams.work]\nagents = 3\n\
         [pools.work]\nstrategy = \"least-busy\"\naccounts = [{ name = \"l\", program = \"agent\" }]\n",
    )
    .unwrap();
    let before = (as_it_stands(&managed), as_it_stands(&local));
    let answer = read();
    assert_eq!(
        answer["configuration"]["local"],
        serde_json::json!({"state": "not-taken", "keys": ["pools.work"]})
    );
    assert_eq!(answer["streams"]["work"]["agents"], 6);
    assert_eq!(answer["label"]["name"], "construction");
    assert_eq!(
        value(&answer, "streams.work.agents"),
        (serde_json::json!("6"), serde_json::json!("managed"))
    );
    assert_eq!((as_it_stands(&managed), as_it_stands(&local)), before);

    std::fs::remove_file(&local).unwrap();
    let before = as_it_stands(&managed);
    let answer = read();
    assert_eq!(answer["configuration"]["local"]["state"], "no-file");
    assert_eq!(answer["streams"]["work"]["agents"], 6);
    assert_eq!(as_it_stands(&managed), before);
    assert!(!local.exists(), "a read made the local file");
}

const CHILD_STATE: &str = "FLUME_TEST_ROOM_STATE";
const CHILD_TAKEN: &str = "FLUME_TEST_ROOM_TAKEN";
const CHILD_FREED: &str = "FLUME_TEST_ROOM_FREED";
const CHILD: &str = "a_child_process_holds_the_room";

/// The child's half of the room-lock test: takes the room, says so,
/// holds it a second and says when it lets it go. Run by the test below
/// as a process of its own; it does nothing otherwise.
#[test]
fn a_child_process_holds_the_room() {
    let Some(state) = std::env::var_os(CHILD_STATE) else {
        return;
    };
    let host = RealHost::new(state, HostConfig::default(), None);
    let guard = host.room();
    std::fs::write(std::env::var_os(CHILD_TAKEN).unwrap(), "").unwrap();
    std::thread::sleep(Duration::from_millis(1000));
    std::fs::write(std::env::var_os(CHILD_FREED).unwrap(), "").unwrap();
    drop(guard);
}

#[test]
fn the_room_lock_is_exclusive_between_processes() {
    let scratch = Scratch::new("room");
    let state = scratch.path("state/flume");
    let taken = scratch.path("taken");
    let freed = scratch.path("freed");
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([CHILD, "--exact", "--nocapture", "--test-threads=1"])
        .env(CHILD_STATE, &state)
        .env(CHILD_TAKEN, &taken)
        .env(CHILD_FREED, &freed)
        .stdout(std::process::Stdio::null())
        .spawn()
        .expect("a child process");
    let deadline = Instant::now() + Duration::from_secs(30);
    while !taken.exists() {
        assert!(Instant::now() < deadline, "the child never took the room");
        std::thread::sleep(Duration::from_millis(5));
    }
    let host = RealHost::new(&state, HostConfig::default(), None);
    let guard = host.room();
    assert!(
        freed.exists(),
        "the room was taken while another process held it"
    );
    drop(guard);
    assert!(child.wait().unwrap().success());
    assert!(Path::new(&host.room_lock()).is_file());
}

/// The files the flake's module renders from `settings`, directly under
/// `nix/tests/files`: each read whole by flume's own reader of the host's
/// configuration, its named files read beside it in a scratch folder, and
/// the folder `sources/` passed over, as a configuration directory's is.
#[test]
fn the_modules_files_read_whole() {
    let files = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../nix/tests/files");
    let scratch = Scratch::new("module-files");
    std::fs::write(
        scratch.path("people-settings.json"),
        "{ \"spinnerTipsEnabled\": false }\n",
    )
    .unwrap();
    let mut read = BTreeMap::new();
    for entry in std::fs::read_dir(&files).expect("nix/tests/files") {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if name == config::SOURCES && path.is_dir() {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let config = HostConfig::parse_in(&text, &scratch.root)
            .unwrap_or_else(|fault| panic!("nix/tests/files/{name} reads with a fault: {fault}"));
        read.insert(name, config);
    }
    assert_eq!(
        read.keys().map(String::as_str).collect::<Vec<_>>(),
        ["empty.toml", "every-key.toml"]
    );
    assert_eq!(read["empty.toml"], HostConfig::default());

    // every-key.nix's settings, under the names the file gives each key.
    let config = &read["every-key.toml"];
    assert_eq!(config.agents, Some(8));
    assert_eq!(config.ends_expire, 48 * 60 * 60, "ends_expire, 48 hours");
    assert_eq!(config.terminal.as_deref(), Some("printed"));
    assert_eq!(config.view, Some(View::Terminal));
    assert_eq!(config.terminal_app.as_deref(), Some("printed"));
    assert_eq!(config.pool.as_deref(), Some("work"));
    assert_eq!(
        config.clones,
        Some(format!("{}/.local/share/boomdrive/repositories", home())),
        "clones, the root of the host's clones under the home"
    );
    assert_eq!(
        config.fetcher.as_deref(),
        Some("sluice"),
        "the host's fetcher"
    );
    assert_eq!(
        config
            .streams
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["default", "personal", "work"]
    );
    assert_eq!(config.streams["personal"], Stream::default());
    let work = &config.streams["work"];
    assert_eq!(work.agents, Some(5));
    assert_eq!(work.priority, 10);
    assert_eq!(work.pool.as_deref(), Some("work"));
    assert_eq!(work.threshold, Some(60));
    assert_eq!(work.session.as_deref(), Some("work"));
    assert_eq!(work.multiplexer.as_deref(), Some("printed"));
    assert_eq!(work.view, Some(View::App));
    assert_eq!(work.terminal_app.as_deref(), Some("printed"));
    assert_eq!(work.title.as_deref(), Some("Work"));
    assert_eq!(
        work.labels,
        BTreeMap::from([
            (
                "construction".to_string(),
                Share {
                    owed: 2,
                    reserved: 0,
                    unknown: vec![],
                }
            ),
            (
                "operation".to_string(),
                Share {
                    owed: 2,
                    reserved: 1,
                    unknown: vec![],
                }
            ),
        ])
    );
    assert_eq!(
        work.kinds,
        BTreeMap::from([(
            "research".to_string(),
            KindSessions {
                session: Some("work-design".into()),
                stages: BTreeMap::from([(
                    "review".to_string(),
                    StageSession {
                        session: Some("work-review".into()),
                        unknown: vec![],
                    }
                )]),
                unknown: vec![],
            }
        )])
    );

    let pool = &config.pools["work"];
    assert_eq!(config.pools.keys().collect::<Vec<_>>(), ["work"]);
    assert_eq!(pool.strategy, Strategy::MostLeft);
    assert_eq!(pool.threshold, Some(90));
    assert_eq!(
        pool.accounts,
        vec![
            Account {
                name: "work-1".into(),
                program: "scribe".into(),
                env: BTreeMap::from([("SCRIBE_HOME".into(), "$HOME/.scribe-work-1".into())]),
                agents: Some(4),
            },
            Account {
                name: "work-2".into(),
                program: "scribe".into(),
                env: BTreeMap::from([("SCRIBE_HOME".into(), "~/.scribe-work-2".into())]),
                agents: None,
            },
        ]
    );

    let fork = format!("{}/Code/upstream-fork", home());
    let acme = "acme/acme".to_string();
    assert_eq!(
        config.streams_named.kind,
        BTreeMap::from([("change".to_string(), "work".to_string())])
    );
    assert_eq!(
        config.streams_named.repository,
        BTreeMap::from([
            (acme.clone(), "work".to_string()),
            (fork.clone(), "personal".to_string()),
        ])
    );
    assert_eq!(
        config.streams_named.repository_kind,
        BTreeMap::from([((acme.clone(), "fix".to_string()), "personal".to_string())])
    );
    assert_eq!(
        config.labels_named.kind,
        BTreeMap::from([
            ("change".to_string(), "construction".to_string()),
            ("research".to_string(), "inception".to_string()),
        ])
    );
    assert_eq!(
        config.labels_named.repository_kind,
        BTreeMap::from([((acme.clone(), "fix".to_string()), "operation".to_string())])
    );

    let change = &config.kinds["change"];
    assert_eq!(
        change
            .every_stage
            .model
            .as_ref()
            .and_then(flume_seams::PerProgram::one),
        Some("opus")
    );
    assert_eq!(
        change
            .every_stage
            .effort
            .as_ref()
            .and_then(flume_seams::PerProgram::one),
        Some("high")
    );
    assert_eq!(
        change.every_stage.mode,
        Some(ModeSetting::Flume(Mode::Edits))
    );
    assert_eq!(change.every_stage.keep_open.as_deref(), Some("30m"));
    assert_eq!(
        change.every_stage.instructions.as_deref(),
        Some("Say \"done\" when the tasks are ticked.")
    );
    let scribe = &change.every_stage.programs["scribe"];
    let file = scribe.file.as_ref().expect("the program's named file");
    assert_eq!(file.written, "people-settings.json");
    assert_eq!(
        file.keys,
        BTreeMap::from([("spinnerTipsEnabled".to_string(), serde_json::json!(false))])
    );
    assert_eq!(
        scribe.settings,
        BTreeMap::from([
            ("cleanupPeriodDays".to_string(), serde_json::json!(30)),
            (
                "hooks".to_string(),
                serde_json::json!({ "Stop": [{ "matcher": "", "hooks": [{ "type": "command", "command": "true" }] }] })
            ),
            ("includeCoAuthoredBy".to_string(), serde_json::json!(false)),
            (
                "mixed".to_string(),
                serde_json::json!(["a", { "b": 1 }, [2]])
            ),
            (
                "permissions".to_string(),
                serde_json::json!({ "allow": ["Bash(git status)", "Read"] })
            ),
            ("sampleRate".to_string(), serde_json::json!(0.5)),
        ])
    );
    let code = &change.stages["code"];
    assert_eq!(
        code.model.as_ref().and_then(flume_seams::PerProgram::one),
        Some("sonnet")
    );
    assert_eq!(
        code.mode,
        Some(ModeSetting::Programs(BTreeMap::from([(
            "scribe".to_string(),
            "ask-first".to_string()
        )])))
    );
    assert_eq!(
        config.kinds.keys().collect::<Vec<_>>(),
        ["change"],
        "research's table gives no agents"
    );
    assert_eq!(
        config.repos_agents[&acme]
            .effort
            .as_ref()
            .and_then(flume_seams::PerProgram::one),
        Some("medium")
    );
    let fix = &config.repos[&acme]["fix"];
    assert_eq!(
        fix.every_stage
            .effort
            .as_ref()
            .and_then(flume_seams::PerProgram::one),
        Some("low")
    );
    assert_eq!(
        fix.stages["code"]
            .model
            .as_ref()
            .and_then(flume_seams::PerProgram::one),
        Some("sonnet")
    );
    assert_eq!(config.repos[&fork], BTreeMap::new());
    assert_eq!(
        config
            .every_agent
            .model
            .as_ref()
            .and_then(flume_seams::PerProgram::one),
        Some("opus")
    );
    assert_eq!(config.every_agent.keep_open.as_deref(), Some("1h"));
    assert_eq!(
        config.every_agent.programs["scribe"].settings,
        BTreeMap::from([("theme".to_string(), serde_json::json!("dark"))])
    );
    assert_eq!(
        config.streams_agents["work"]
            .effort
            .as_ref()
            .and_then(flume_seams::PerProgram::one),
        Some("high")
    );

    // `[telemetry]` as set, sending to the host's loopback with one
    // attribute.
    assert_eq!(
        config.telemetry,
        Some(TelemetryTable {
            send: true,
            collector: Some("http://localhost:4318".into()),
            service: "flume".into(),
            traces: true,
            metrics: true,
            logs: false,
            attributes: BTreeMap::from([("deployment.environment".into(), "lab".into())]),
        })
    );
}

/// The sources the flake's module renders from `nix/tests/sources.nix`,
/// under `nix/tests/files/sources`: each read whole by flume's own reader
/// of the host's sources, `~` read as the home.
#[test]
fn the_modules_sources_read_whole() {
    let files = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../nix/tests/files/sources");
    let read = config::read_sources(&files).expect("nix/tests/files/sources lists");
    assert_eq!(
        read.keys().map(String::as_str).collect::<Vec<_>>(),
        ["acme", "tools"]
    );
    assert_eq!(
        read["acme"].read,
        HostSourceRead::Read {
            kinds_dir: format!("{}/.local/share/flume/kinds/acme", home()),
            roles: Some(format!("{}/.local/state/acme/flume/roles.toml", home())),
        }
    );
    assert_eq!(
        read["tools"].read,
        HostSourceRead::Read {
            kinds_dir: "/opt/kinds/tools".into(),
            roles: None,
        }
    );
}

/// The repository a command runs in, read through git with no process of
/// flume's: from a worktree of a clone, a place's among them, it is the
/// main worktree; from a bare repository's worktree, the folder beside
/// the bare repository; and `--repository` names a folder, flume finding
/// no clone by an address and making nothing.
#[test]
fn a_command_finds_its_repository_from_any_worktree_and_no_clone_by_an_address() {
    let clone = Repository::new("repository-of");
    let repository = flume::commands::place::repository;
    let place = clone.scratch.path("places/fix--one");
    clone.git(&[
        "worktree",
        "add",
        "--quiet",
        "-b",
        "fix/one",
        &place.to_string_lossy(),
    ]);
    let main = clone.dir.canonicalize().expect("the clone");
    for from in [&clone.dir, &place] {
        assert_eq!(
            repository(Some(from)),
            Ok(main.to_string_lossy().into_owned()),
            "from {}",
            from.display()
        );
    }

    let origin = Repository::new("repository-of-origin");
    let container = Container::of(&origin.bare_remote(), Scratch::new("repository-of-bare"));
    let beside = container.dir.canonicalize().expect("the container");
    assert_eq!(
        repository(Some(&container.dir.join("main"))),
        Ok(beside.to_string_lossy().into_owned())
    );

    let empty = clone.scratch.path("empty");
    std::fs::create_dir_all(&empty).expect("the empty folder");
    let address = empty.join("acme/acme");
    let reason = repository(Some(&address)).expect_err("a clone found by its address");
    assert!(
        reason.contains(&*address.to_string_lossy()),
        "the folder it was given: {reason}"
    );
    assert!(!address.exists(), "the folder made");
}

/// Whether the process `pid` runs in the cgroup of `scope`: it is listed,
/// has not ended, and its cgroup names the scope.
#[cfg(target_os = "linux")]
fn runs_in(pid: u32, scope: &str) -> bool {
    let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else {
        return false;
    };
    let ended = stat
        .rfind(')')
        .and_then(|close| stat[close + 1..].split_whitespace().next())
        .is_none_or(|state| state == "Z" || state == "X");
    !ended
        && std::fs::read_to_string(format!("/proc/{pid}/cgroup"))
            .is_ok_and(|cgroup| cgroup.contains(scope))
}

/// The agent-processes spec's scenario "A shell held in its scope".
#[test]
fn the_real_host_holds_a_start_in_its_scope_where_it_has_one() {
    let scratch = Scratch::new("hold-scope");
    let host = host(&scratch, HostConfig::default());
    let secret = host.secret();
    let hold = host.hold(&secret);
    let Some(scope) = hold.scope.clone() else {
        assert!(hold.words.is_empty(), "words with no scope: {hold:?}");
        return;
    };
    assert_eq!(scope, flume::host::hold::scope_of(&secret));
    assert!(!scope.contains(&secret.0), "the scope names the secret");
    scope_holds_a_shell(&host, &secret, &hold.words, &scope);
}

/// A shell run under the hold's words, carrying no mark, so only the scope
/// holds them: one `sleep` in a session of its own and one in its
/// background, both in the scope, and neither after the hold's end.
#[cfg(target_os = "linux")]
fn scope_holds_a_shell(host: &RealHost, secret: &Secret, words: &[String], scope: &str) {
    use std::io::{BufRead, BufReader};
    let mut shell = Command::new(&words[0])
        .args(&words[1..])
        .args([
            "/bin/sh",
            "-c",
            "setsid sleep 300 </dev/null >/dev/null 2>&1 & echo $!; \
             sleep 300 </dev/null >/dev/null 2>&1 & echo $!; wait",
        ])
        .env_remove("FLUME_SECRET")
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("the shell under the hold's words");
    let mut lines = BufReader::new(shell.stdout.take().expect("the shell's output")).lines();
    let sleeps: Vec<u32> = (0..2)
        .map(|_| {
            lines
                .next()
                .expect("a sleep's ID")
                .expect("a line")
                .trim()
                .parse()
                .expect("an ID")
        })
        .collect();
    let held: Vec<bool> = sleeps.iter().map(|pid| runs_in(*pid, scope)).collect();
    let ended = host.end_hold(secret);
    let _ = shell.kill();
    let _ = shell.wait();
    assert_eq!(held, [true, true], "each sleep in {scope}");
    assert_eq!(ended, HoldEnded::Ended);
    for pid in sleeps {
        assert!(!runs_in(pid, scope), "{pid} ran on after the end");
    }
}

#[cfg(not(target_os = "linux"))]
fn scope_holds_a_shell(_host: &RealHost, _secret: &Secret, _words: &[String], scope: &str) {
    panic!("a scope {scope} on a host that is not Linux");
}
