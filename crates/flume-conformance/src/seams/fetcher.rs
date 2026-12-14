//! The host's fetcher: the head of a branch on a remote now, for an act;
//! a record of a default branch the copy lacks, at a launch's ask; and the
//! age of each copy it keeps, with no call
//! (flume-reads-each-acts-base-through-the-fetcher-its-host-names,
//! a-host-fetches-only-for-an-act-even-under-load).

use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_seams::*;

pub trait FetcherHarness {
    type Seam: Fetcher + ?Sized;

    fn seam(&self) -> &Self::Seam;

    /// A repository with no remote, its branch at its first commit: its
    /// name, the branch, and the revision.
    fn repository(&self) -> (String, String, Revision);

    /// The repository given a remote `origin` holding `branch` two
    /// commits past the repository's own, which the host's copy has not
    /// fetched: origin's head.
    fn origin_ahead(&self, repository: &str, branch: &str) -> Revision;

    /// The repository's `origin` out of reach, so a fetch from it fails.
    fn origin_gone(&self, repository: &str);

    /// The repository's copy made to name no default branch of its
    /// `origin`, as a repository made by `git init` and a push holds it.
    fn default_unrecorded(&self, repository: &str);

    /// The default branch the host's copy names, as git's history reads
    /// it with no call.
    fn default_branch(&self, repository: &str) -> Result<String, String>;

    /// The fetcher's clock moved past one floor, so the next launch's ask
    /// joins no fetch of an earlier one.
    fn floor_later(&self);

    /// Each ask the fetcher was made, in order, where the harness logs
    /// them: `head <repository> <remote> <branch> <act>` or
    /// `record_default_branch <repository>`; none where it logs none.
    fn asked(&self) -> Option<Vec<String>>;
}

// ---- the host's fetcher: a profile unit appends its own scenarios at the list's end ----

pub fn scenarios<H: FetcherHarness>() -> Vec<Scenario<H>> {
    vec![
        Scenario {
            name: "fetcher: the head of a branch origin holds, read for a launch, at origin's head and not the copy's",
            cites: &["9", "126"],
            run: a_head_origin_holds::<H>,
        },
        Scenario {
            name: "fetcher: a branch origin lacks is lacking, and a remote the repository lacks is no such remote",
            cites: &["9", "56"],
            run: a_branch_or_a_remote_lacking::<H>,
        },
        Scenario {
            name: "fetcher: a head from a remote out of reach is refused in the fetcher's words",
            cites: &["2", "9"],
            run: a_head_refused::<H>,
        },
        Scenario {
            name: "fetcher: a head read for a launch, a move, a submit and a take, each ask naming its act in order",
            cites: &["9", "126"],
            run: each_acts_head::<H>,
        },
        Scenario {
            name: "fetcher: a default branch the copy lacks recorded at a launch's ask and read after from the copy; a record with origin out of reach refused, the copy still naming none",
            cites: &["20", "126"],
            run: a_default_branch_recorded::<H>,
        },
        Scenario {
            name: "fetcher: a repository with no origin recorded with no call",
            cites: &["20"],
            run: no_origin_recorded::<H>,
        },
        Scenario {
            name: "fetcher: the copies, none before a launch and origin's after it, read with no call",
            cites: &["9", "126"],
            run: the_copies_after_a_launch::<H>,
        },
    ]
}

/// Where the harness logs the asks, they are `expected`, in order.
fn asked<H: FetcherHarness>(harness: &H, expected: &[String]) -> Outcome {
    if let Some(asked) = harness.asked() {
        ensure_eq!(asked, expected.to_vec(), "the fetcher's asks");
    }
    Ok(())
}

/// A launch reads origin's head now, never the copy that lags it.
fn a_head_origin_holds<H: FetcherHarness>(harness: &H) -> Outcome {
    let (repository, branch, own) = harness.repository();
    let ahead = harness.origin_ahead(&repository, &branch);
    ensure!(ahead != own, "origin's head is the repository's own");
    ensure_eq!(
        harness
            .seam()
            .head(&repository, ORIGIN, &branch, HeadFor::Launch),
        RemoteHead::At { revision: ahead },
        "the launch's head"
    );
    asked(
        harness,
        &[format!("head {repository} origin {branch} launch")],
    )
}

/// A branch the remote does not hold is lacking; a remote the repository
/// does not name is no such remote.
fn a_branch_or_a_remote_lacking<H: FetcherHarness>(harness: &H) -> Outcome {
    let (repository, branch, _) = harness.repository();
    harness.origin_ahead(&repository, &branch);
    ensure_eq!(
        harness
            .seam()
            .head(&repository, ORIGIN, "trial", HeadFor::Launch),
        RemoteHead::Lacks,
        "a branch origin lacks"
    );
    harness.floor_later();
    ensure_eq!(
        harness
            .seam()
            .head(&repository, "upstream", &branch, HeadFor::Launch),
        RemoteHead::NoRemote,
        "a remote the repository lacks"
    );
    Ok(())
}

/// A remote out of reach refuses the head, in words the act can give.
fn a_head_refused<H: FetcherHarness>(harness: &H) -> Outcome {
    let (repository, branch, _) = harness.repository();
    harness.origin_ahead(&repository, &branch);
    harness.origin_gone(&repository);
    match harness
        .seam()
        .head(&repository, ORIGIN, &branch, HeadFor::Launch)
    {
        RemoteHead::Refused { reason } => ensure!(!reason.is_empty(), "a refusal with no words"),
        other => return Err(format!("a head from an origin out of reach gave {other:?}")),
    }
    Ok(())
}

/// Each act reads the head, a launch first, so a profile that fetches at
/// a launch alone leaves the copy at the remote's head for the others.
fn each_acts_head<H: FetcherHarness>(harness: &H) -> Outcome {
    let (repository, branch, _) = harness.repository();
    let ahead = harness.origin_ahead(&repository, &branch);
    let mut expected = vec![];
    for act in [
        HeadFor::Launch,
        HeadFor::Move,
        HeadFor::Submit,
        HeadFor::Take,
    ] {
        ensure_eq!(
            harness.seam().head(&repository, ORIGIN, &branch, act),
            RemoteHead::At {
                revision: ahead.clone()
            },
            "the head for a {act}"
        );
        expected.push(format!("head {repository} origin {branch} {act}"));
    }
    asked(harness, &expected)
}

/// A launch's record of the default branch the copy lacks, read after
/// from the copy with no call; with origin out of reach it is refused,
/// and the copy still names none.
fn a_default_branch_recorded<H: FetcherHarness>(harness: &H) -> Outcome {
    let (repository, branch, _) = harness.repository();
    harness.origin_ahead(&repository, &branch);
    harness.default_unrecorded(&repository);
    ensure!(
        harness.default_branch(&repository).is_err(),
        "the copy names a default branch before the record"
    );
    ensure_eq!(
        harness.seam().record_default_branch(&repository),
        Ok(()),
        "the record"
    );
    ensure_eq!(
        harness.default_branch(&repository),
        Ok(branch.clone()),
        "the default branch after the record"
    );
    harness.default_unrecorded(&repository);
    harness.origin_gone(&repository);
    harness.floor_later();
    ensure!(
        harness.seam().record_default_branch(&repository).is_err(),
        "a record with origin out of reach was taken"
    );
    ensure!(
        harness.default_branch(&repository).is_err(),
        "the copy names a default branch after a refused record"
    );
    asked(
        harness,
        &[
            format!("record_default_branch {repository}"),
            format!("record_default_branch {repository}"),
        ],
    )
}

/// A repository with no origin has no default branch to record, and is
/// answered recorded.
fn no_origin_recorded<H: FetcherHarness>(harness: &H) -> Outcome {
    let (repository, _, _) = harness.repository();
    ensure_eq!(
        harness.seam().record_default_branch(&repository),
        Ok(()),
        "a repository with no origin"
    );
    asked(harness, &[format!("record_default_branch {repository}")])
}

/// The copies the fetcher keeps: none before a launch fetched, and
/// origin's after, begun and ended with no refusal.
fn the_copies_after_a_launch<H: FetcherHarness>(harness: &H) -> Outcome {
    let (repository, branch, _) = harness.repository();
    harness.origin_ahead(&repository, &branch);
    ensure_eq!(
        harness.seam().copies(&repository),
        CopiesRead::Read { copies: vec![] },
        "the copies before a launch"
    );
    harness
        .seam()
        .head(&repository, ORIGIN, &branch, HeadFor::Launch);
    let CopiesRead::Read { copies } = harness.seam().copies(&repository) else {
        return Err("the copies after a launch could not be read".into());
    };
    let [copy] = copies.as_slice() else {
        return Err(format!("the copies after a launch: {copies:?}"));
    };
    ensure_eq!(copy.remote.as_str(), ORIGIN, "the copy's remote");
    ensure!(
        copy.began.is_some() && copy.ended.is_some() && copy.refused.is_none(),
        "the copy of the launch's fetch: {copy:?}"
    );
    asked(
        harness,
        &[format!("head {repository} origin {branch} launch")],
    )
}
