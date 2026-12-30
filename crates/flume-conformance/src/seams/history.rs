//! Git's history, which the core reads beside the seams: what a head
//! holds since a stage's start
//! (a-deliverable-counts-only-when-made-since-its-stage-started).

use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_seams::*;
use std::collections::{BTreeMap, BTreeSet};

pub trait HistoryHarness {
    type Seam: History + ?Sized;

    fn seam(&self) -> &Self::Seam;

    /// A repository and a branch at its first commit.
    fn branch(&self) -> (String, String, Revision);

    /// A commit on the branch touching `path`.
    fn commit(&self, repository: &str, branch: &str, path: &str) -> Revision;

    /// The branch moved back to `revision`, as an agent's reset does.
    fn reset(&self, repository: &str, branch: &str, revision: &Revision);

    /// A branch made at `from`.
    fn cut(&self, repository: &str, branch: &str, from: &Revision);

    /// A merge of `from` into the branch, committed, with the files of
    /// both.
    fn merge(&self, repository: &str, branch: &str, from: &Revision) -> Revision;

    /// A merge of `from` into the branch, committed, with `from`'s files
    /// alone.
    fn merge_taking(&self, repository: &str, branch: &str, from: &Revision) -> Revision;

    /// The default branch the harness made the repository of
    /// [`HistoryHarness::branch`] with.
    fn made_default(&self) -> String;

    /// The repository given a remote `origin` holding `branch` two commits
    /// past the repository's own, which nothing moves and the host's copy
    /// has not fetched: origin's head.
    fn origin_ahead(&self, repository: &str, branch: &str) -> Revision;

    /// The repository's `origin` fetched into the host's copy, as the
    /// host's fetcher's fetch for a launch leaves it.
    fn fetched(&self, repository: &str);

    /// The repository's remote `origin` named by `url`, as written, added
    /// or its URL set where one stands.
    fn origin_named(&self, repository: &str, url: &str);

    /// The repository's remote `origin` removed.
    fn origin_removed(&self, repository: &str);

    /// The repository's copy made to name no default branch of its
    /// `origin`, as a repository made by `git init` and a push holds it.
    fn default_unrecorded(&self, repository: &str);
}

// ---- git's history: a unit that reads git appends its own scenarios at the list's end ----

pub fn scenarios<H: HistoryHarness>() -> Vec<Scenario<H>> {
    vec![
        Scenario {
            name:
                "history: a head that reaches a commit the start head does not holds a commit since",
            cites: &["25", "24"],
            run: a_commit_since_the_start::<H>,
        },
        Scenario {
            name: "history: a head reset to an ancestor of the start head holds no commit since",
            cites: &["25"],
            run: a_reset_to_an_older_commit::<H>,
        },
        Scenario {
            name: "history: the newest commit touching a path, and whether it is since the start",
            cites: &["24", "25"],
            run: the_newest_commit_touching_a_path::<H>,
        },
        Scenario {
            name: "history: a branch name git refuses is not valid",
            cites: &["9", "2"],
            run: a_branch_name_refused::<H>,
        },
        Scenario {
            name: "history: the commits since a start, newest first, which an end carries",
            cites: &["43", "25"],
            run: the_commits_since_a_start::<H>,
        },
        Scenario {
            name: "history: a repository's default branch, which a role's run is cut from where its table names no base",
            cites: &["132", "9"],
            run: the_default_branch::<H>,
        },
        Scenario {
            name: "history: a repository's origin URL as its configuration holds it, a credential in it among it, and none once origin is removed",
            cites: &["143"],
            run: the_origin_url_as_written::<H>,
        },
        Scenario {
            name: "history: a revision's files, each a commit at or before it added, and none for a revision the repository does not hold",
            cites: &["178"],
            run: a_revisions_files::<H>,
        },
        Scenario {
            name: "history: a branch the copy names where it names no default branch of origin: the branch its own HEAD names, read with no call",
            cites: &["20", "126"],
            run: a_branch_the_copy_names::<H>,
        },
        Scenario {
            name: "history: a branch at origin as the host's copy holds it: none with no origin, the revision the fetch left, and lacking where the copy holds none of it",
            cites: &["9", "126"],
            run: a_branch_at_origin_held::<H>,
        },
        Scenario {
            name: "history: a branch's head where the repository holds the branch, and none where it holds no such branch",
            cites: &["124"],
            run: a_branch_held::<H>,
        },
        Scenario {
            name: "history: the newest commit that a branch and its base both hold is the base's commit that the branch last merged, though the base moved on",
            cites: &["25", "111"],
            run: the_newest_commit_both_hold::<H>,
        },
        Scenario {
            name: "history: a merge that takes the base's side holds the base's files, and the branch's commit before it does not",
            cites: &["25", "111"],
            run: a_merge_that_takes_the_bases_side::<H>,
        },
        Scenario {
            name: "history: neither the newest commit both hold nor whether the files are the same is read of a revision the repository lacks",
            cites: &["25", "111"],
            run: a_revision_the_repository_lacks::<H>,
        },
        Scenario {
            name: "history: the refs of each branch asked, the repository's own and origin's as the host's copy holds it, from one read, and none of a branch it lacks",
            cites: &["9", "126"],
            run: the_refs_of_each_branch::<H>,
        },
    ]
}

/// A branch the copy names, as an offer's decision reads it where the
/// copy names no default branch: the one its own `HEAD` names, the
/// default branch it was made with, with no call
/// (flumes-reads-start-no-git-process).
fn a_branch_the_copy_names<H: HistoryHarness>(harness: &H) -> Outcome {
    let (repository, branch, _) = harness.branch();
    let made = harness.made_default();
    harness.origin_ahead(&repository, &branch);
    harness.default_unrecorded(&repository);
    ensure_eq!(
        harness.seam().default_branch(&repository).ok(),
        None,
        "the default branch the copy names"
    );
    ensure_eq!(
        harness.seam().named_branch(&repository),
        Some(made),
        "the branch the copy names"
    );
    Ok(())
}

/// The branch at origin as the host's copy holds it, as an offer's
/// decision reads it: none with no origin; once a fetch brought origin's
/// head, that head; and a branch the copy holds none of lacking
/// (a-host-fetches-only-for-an-act-even-under-load).
fn a_branch_at_origin_held<H: HistoryHarness>(harness: &H) -> Outcome {
    let (repository, branch, _) = harness.branch();
    ensure_eq!(
        harness.seam().origin_held(&repository, &branch),
        OriginBranch::NoOrigin,
        "a repository with no origin"
    );
    let ahead = harness.origin_ahead(&repository, &branch);
    harness.fetched(&repository);
    ensure_eq!(
        harness.seam().origin_held(&repository, &branch),
        OriginBranch::At { revision: ahead },
        "the branch as the fetch left it"
    );
    ensure_eq!(
        harness.seam().origin_held(&repository, "trial"),
        OriginBranch::Lacks,
        "a branch the copy holds none of"
    );
    Ok(())
}

/// seam-contracts' "The refs of three branches".
fn the_refs_of_each_branch<H: HistoryHarness>(harness: &H) -> Outcome {
    let (repository, branch, first) = harness.branch();
    let ahead = harness.origin_ahead(&repository, &branch);
    harness.fetched(&repository);
    // Cut once origin was made, so origin holds none of it.
    harness.cut(&repository, "work", &first);
    let own = |branch: &str| (format!("refs/heads/{branch}"), Ok(first.clone()));
    let origins = (format!("refs/remotes/{ORIGIN}/{branch}"), Ok(ahead));
    let asked = [branch.as_str(), "work", "lacking"].map(str::to_string);
    ensure_eq!(
        harness
            .seam()
            .refs_held(&repository, &BTreeSet::from(asked)),
        Ok(BTreeMap::from([
            (branch.clone(), BTreeMap::from([own(&branch), origins])),
            ("work".to_string(), BTreeMap::from([own("work")])),
            ("lacking".to_string(), BTreeMap::new()),
        ])),
        "the refs of each branch"
    );
    Ok(())
}

/// A branch the repository holds, and one it does not
/// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
fn a_branch_held<H: HistoryHarness>(harness: &H) -> Outcome {
    let (repository, branch, _) = harness.branch();
    let head = harness.commit(&repository, &branch, "held.rs");
    let seam = harness.seam();
    ensure_eq!(
        seam.branch_held(&repository, &branch),
        Ok(Some(head)),
        "the branch's head"
    );
    ensure_eq!(
        seam.branch_held(&repository, "trial"),
        Ok(None),
        "a branch the repository does not hold"
    );
    Ok(())
}

/// The files of two revisions, the second adding one to the first's, read
/// as every-file reads them at a settle's head; a revision the repository
/// does not hold gives none (each-atom-is-bound-to-one-operation-of-one-seam).
fn a_revisions_files<H: HistoryHarness>(harness: &H) -> Outcome {
    let (repository, branch, _) = harness.branch();
    let first = harness.commit(&repository, &branch, "personas/a.md");
    let second = harness.commit(&repository, &branch, "personas/b.md");
    let named = |revision: &Revision| {
        let files = harness.seam().files(&repository, revision);
        (
            files.contains(&"personas/a.md".to_string()),
            files.contains(&"personas/b.md".to_string()),
        )
    };
    ensure_eq!(named(&first), (true, false), "the first revision's files");
    ensure_eq!(named(&second), (true, true), "the second revision's files");
    ensure_eq!(
        harness.seam().files(&repository, &second),
        harness.seam().files(&repository, &second),
        "the same revision read twice"
    );
    ensure_eq!(
        harness.seam().files(
            &repository,
            &Revision::new("0123456789abcdef0123456789abcdef01234567")
        ),
        Vec::<String>::new(),
        "a revision the repository does not hold"
    );
    Ok(())
}

/// seam-contracts' "The newest commit that both hold".
fn the_newest_commit_both_hold<H: HistoryHarness>(harness: &H) -> Outcome {
    let (repository, base, first) = harness.branch();
    harness.cut(&repository, "work", &first);
    harness.commit(&repository, "work", "work.rs");
    let taken = harness.commit(&repository, &base, "one.rs");
    let newest = harness.commit(&repository, &base, "two.rs");
    let head = harness.merge(&repository, "work", &taken);
    ensure_eq!(
        harness.seam().merge_base(&repository, &head, &newest),
        Some(taken),
        "the newest commit both heads hold"
    );
    Ok(())
}

/// seam-contracts' "A merge that takes the base's side".
fn a_merge_that_takes_the_bases_side<H: HistoryHarness>(harness: &H) -> Outcome {
    let (repository, base, first) = harness.branch();
    harness.cut(&repository, "work", &first);
    let before = harness.commit(&repository, "work", "work.rs");
    let theirs = harness.commit(&repository, &base, "base.rs");
    let merged = harness.merge_taking(&repository, "work", &theirs);
    ensure_eq!(
        harness.seam().same_files(&repository, &merged, &theirs),
        Some(true),
        "the merge against the base"
    );
    ensure_eq!(
        harness.seam().same_files(&repository, &before, &theirs),
        Some(false),
        "the commit before the merge against the base"
    );
    Ok(())
}

/// seam-contracts' "A revision the repository lacks".
fn a_revision_the_repository_lacks<H: HistoryHarness>(harness: &H) -> Outcome {
    let (repository, _, held) = harness.branch();
    let lacking = Revision::new("0123456789abcdef0123456789abcdef01234567");
    for (a, b) in [(&held, &lacking), (&lacking, &held)] {
        ensure_eq!(
            harness.seam().merge_base(&repository, a, b),
            None,
            "the newest commit both hold"
        );
        ensure_eq!(
            harness.seam().same_files(&repository, a, b),
            None,
            "whether the files are the same"
        );
    }
    Ok(())
}

/// The origin's URL read as `remote.origin.url` holds it, a user and a
/// token in it kept as written, for the core to read its address from
/// and drop; none where the repository has no origin.
fn the_origin_url_as_written<H: HistoryHarness>(harness: &H) -> Outcome {
    let (repository, _, _) = harness.branch();
    ensure_eq!(
        harness.seam().origin_url(&repository),
        None,
        "a repository with no origin"
    );
    let url = "https://user:token@github.com/acme/acme.git";
    harness.origin_named(&repository, url);
    ensure_eq!(
        harness.seam().origin_url(&repository),
        Some(url.to_string()),
        "the origin's URL as written"
    );
    harness.origin_removed(&repository);
    ensure_eq!(
        harness.seam().origin_url(&repository),
        None,
        "the origin removed"
    );
    Ok(())
}

fn the_default_branch<H: HistoryHarness>(harness: &H) -> Outcome {
    let (repository, _, _) = harness.branch();
    ensure_eq!(
        harness.seam().default_branch(&repository),
        Ok(harness.made_default()),
        "the default branch"
    );
    Ok(())
}

fn the_commits_since_a_start<H: HistoryHarness>(harness: &H) -> Outcome {
    let (repository, branch, start) = harness.branch();
    ensure_eq!(
        harness.seam().commits_since(&repository, &start, &start),
        Vec::<Revision>::new(),
        "the commits since the start, at the start"
    );
    let first = harness.commit(&repository, &branch, "a.rs");
    let second = harness.commit(&repository, &branch, "b.rs");
    ensure_eq!(
        harness.seam().commits_since(&repository, &second, &start),
        vec![second.clone(), first],
        "the commits since the start"
    );
    Ok(())
}

fn a_commit_since_the_start<H: HistoryHarness>(harness: &H) -> Outcome {
    let (repository, branch, start) = harness.branch();
    ensure!(
        !harness.seam().holds_since(&repository, &start, &start),
        "the start head holds a commit since itself"
    );
    let head = harness.commit(&repository, &branch, "work.rs");
    ensure_eq!(
        harness.seam().head(&repository, &branch),
        Some(head.clone()),
        "the branch's head"
    );
    ensure!(
        harness.seam().holds_since(&repository, &head, &start),
        "a new commit is not since the start"
    );
    Ok(())
}

fn a_reset_to_an_older_commit<H: HistoryHarness>(harness: &H) -> Outcome {
    let (repository, branch, first) = harness.branch();
    let start = harness.commit(&repository, &branch, "a.rs");
    harness.reset(&repository, &branch, &first);
    let head = harness.seam().head(&repository, &branch).ok_or("no head")?;
    ensure!(
        !harness.seam().holds_since(&repository, &head, &start),
        "a head reset to an ancestor holds a commit since the start"
    );
    Ok(())
}

fn the_newest_commit_touching_a_path<H: HistoryHarness>(harness: &H) -> Outcome {
    let (repository, branch, _) = harness.branch();
    let before = harness.commit(&repository, &branch, "plans/one/tasks.md");
    let start = harness.commit(&repository, &branch, "other.rs");
    let touch = harness
        .seam()
        .newest_touching(&repository, &start, &start, "plans/one")
        .ok_or("no commit touches the path")?;
    ensure_eq!(
        (touch.commit, touch.since),
        (before, false),
        "the newest touch before the start"
    );
    let after = harness.commit(&repository, &branch, "plans/one/tasks.md");
    let touch = harness
        .seam()
        .newest_touching(&repository, &after, &start, "plans/one")
        .ok_or("no commit touches the path")?;
    ensure_eq!(
        (touch.commit, touch.since),
        (after.clone(), true),
        "the newest touch since the start"
    );
    ensure!(
        harness
            .seam()
            .in_commit_since(&repository, &after, &start, "plans/one/tasks.md"),
        "the path is in no commit since the start"
    );
    Ok(())
}

fn a_branch_name_refused<H: HistoryHarness>(harness: &H) -> Outcome {
    ensure!(harness.seam().valid_branch("fix/one"), "fix/one is refused");
    for name in ["fix/a b", "fix/..", "fix/one.lock", "fix/~one"] {
        ensure!(
            !harness.seam().valid_branch(name),
            "{name} is taken as valid"
        );
    }
    Ok(())
}
