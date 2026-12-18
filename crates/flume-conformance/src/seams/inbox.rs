//! The host's inbox: it keeps a drive's whole set of follows that stand as
//! the drive's sources, recording the drive's settings only where they
//! differ, and refuses in its own words, recording nothing then
//! (a-drive-follows-releases-by-one-choice-and-one-yes, its step 3). Each
//! scenario cites the statement's clauses of a seam bound by naming one
//! profile (105) and of one suite holding every profile (106); the claim
//! each holds is named above it.

use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_seams::inbox::{Inbox, Kept};
use flume_seams::{Follow, FollowedRepository};

pub trait InboxHarness {
    type Seam: Inbox + ?Sized;

    fn seam(&self) -> &Self::Seam;

    /// The drive the scenarios keep follows of, which the inbox holds no
    /// settings of yet.
    fn drive(&self) -> String;

    /// The inbox's next keep of `drive` refused, as its tool refuses it;
    /// the words the refusal gives.
    fn refuse_next(&self, drive: &str) -> String;

    /// Each ask the inbox was made, its drive and its follows, in order,
    /// where the harness logs them; none where it logs none.
    fn asked(&self) -> Option<Vec<(String, Vec<Follow>)>>;
}

/// The id of the first follow of the scenarios.
pub const FIRST: &str = "4f1c2a9e-8b3d-4c5e-9a7f-1b2c3d4e5f60";
/// The id of the second follow of the scenarios.
pub const SECOND: &str = "5a2d3b0f-9c4e-4d6f-8b80-2c3d4e5f6071";

/// A follow on `stable` of `id`, reading each of `repositories` with its
/// packages.
pub fn follow(id: &str, repositories: &[(&str, &[&str])]) -> Follow {
    Follow {
        id: id.into(),
        channel: "stable".into(),
        repositories: repositories
            .iter()
            .map(|(name, packages)| FollowedRepository {
                name: (*name).into(),
                packages: packages.iter().map(|package| (*package).into()).collect(),
            })
            .collect(),
    }
}

/// The first follow: `madswan/web` with its package.
pub fn first() -> Follow {
    follow(FIRST, &[("madswan/web", &["pkg:github/madswan/web"])])
}

/// The second follow: `madswan/api` with its package.
pub fn second() -> Follow {
    follow(SECOND, &[("madswan/api", &["pkg:github/madswan/api"])])
}

// ---- the host's inbox: a profile unit appends its own scenarios at the list's end ----

pub fn scenarios<H: InboxHarness>() -> Vec<Scenario<H>> {
    vec![
        Scenario {
            name: "inbox: a drive's first follow recorded, the same set again alike, a second follow recorded, a follow that ends recorded, the last follow ending recorded, and a refusal recording nothing",
            cites: &["105", "106"],
            run: a_drives_follows_kept::<H>,
        },
        Scenario {
            name: "inbox: the same follows in another order, each repository's packages in another order, alike",
            cites: &["105", "106"],
            run: the_same_set_in_another_order::<H>,
        },
        Scenario {
            name: "inbox: a drive with no settings kept no follow, alike, recording nothing",
            cites: &["105"],
            run: no_follow_where_none_stood::<H>,
        },
    ]
}

/// Where the harness logs the asks, they are `expected`, in order.
fn asked<H: InboxHarness>(harness: &H, expected: &[(String, Vec<Follow>)]) -> Outcome {
    if let Some(asked) = harness.asked() {
        ensure_eq!(asked, expected.to_vec(), "the inbox's asks");
    }
    Ok(())
}

/// a-drive-follows-releases-by-one-choice-and-one-yes: each follow that
/// stands becomes the drive's source, a follow that ends leaves it, and a
/// refusal records nothing, so the set kept before it is alike after.
fn a_drives_follows_kept<H: InboxHarness>(harness: &H) -> Outcome {
    let drive = harness.drive();
    let inbox = harness.seam();
    let mut expected = vec![];
    for (step, follows, answer) in [
        ("the first follow", vec![first()], Kept::Recorded),
        ("the same set again", vec![first()], Kept::Alike),
        ("a second follow", vec![first(), second()], Kept::Recorded),
        ("the first follow ending", vec![second()], Kept::Recorded),
        ("the last follow ending", vec![], Kept::Recorded),
    ] {
        ensure_eq!(inbox.keep_follows(&drive, &follows), Ok(answer), step);
        expected.push((drive.clone(), follows));
    }

    let words = harness.refuse_next(&drive);
    match inbox.keep_follows(&drive, &[first()]) {
        Err(refused) => ensure!(
            refused.contains(&words),
            "the refusal gives {refused:?}, not the tool's words {words:?}"
        ),
        other => return Err(format!("a refused keep gave {other:?}")),
    }
    expected.push((drive.clone(), vec![first()]));
    ensure_eq!(
        inbox.keep_follows(&drive, &[]),
        Ok(Kept::Alike),
        "no follow after the refusal, which recorded nothing"
    );
    expected.push((drive.clone(), vec![]));
    asked(harness, &expected)
}

/// a-drive-follows-releases-by-one-choice-and-one-yes: the cloud tells a
/// drive's follows as a set, so the same follows in another order, and a
/// repository's packages in another order, record nothing.
fn the_same_set_in_another_order<H: InboxHarness>(harness: &H) -> Outcome {
    let drive = harness.drive();
    let inbox = harness.seam();
    let both = |packages: &[&str]| vec![follow(FIRST, &[("madswan/web", packages)]), second()];
    ensure_eq!(
        inbox.keep_follows(
            &drive,
            &both(&["pkg:github/madswan/web", "pkg:github/madswan/web-app"])
        ),
        Ok(Kept::Recorded),
        "two follows"
    );
    let mut turned = both(&["pkg:github/madswan/web-app", "pkg:github/madswan/web"]);
    turned.reverse();
    ensure_eq!(
        inbox.keep_follows(&drive, &turned),
        Ok(Kept::Alike),
        "the same follows in another order"
    );
    Ok(())
}

/// a-drive-follows-releases-by-one-choice-and-one-yes: a drive that
/// follows nothing, and whose settings name no follow, has nothing to
/// record.
fn no_follow_where_none_stood<H: InboxHarness>(harness: &H) -> Outcome {
    let drive = harness.drive();
    ensure_eq!(
        harness.seam().keep_follows(&drive, &[]),
        Ok(Kept::Alike),
        "no follow"
    );
    asked(harness, &[(drive, vec![])])
}
