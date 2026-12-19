//! A repository's main checkout, its view: a worktree of its clone at
//! `<main_checkouts>/<owner>/<name>`, detached at `origin/<default>` and
//! never on a branch. It is made where its folder is missing and never
//! over a folder that is there, and moved only while it stands where
//! flume host last put it, clean of tracked changes, so a view the person
//! moved or is working in is left as they have it.
//! When the root of the main checkouts changes, the old view is removed
//! once it holds nothing the forge lacks, and the view made at the new
//! path. Every read is the [`Reader`]'s, in flume's own process, and every
//! write starts git through the child call
//! (flumes-reads-start-no-git-process,
//! flume-host-changes-a-clone-only-through-the-hosts-git).

use super::lacks::{self, Holding};
use crate::git::{ChildCall, Git, Reader, Status};
use std::fmt;
use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

/// The key in a clone's own git config that records the path its view
/// was last made or moved at.
pub(crate) const PATH: &str = "boomdrive.view";

/// The ref in a clone that records the commit flume host last put its
/// view at, which keeps that commit reachable.
pub(crate) const COMMIT: &str = "refs/boomdrive/view";

/// What stands at a view's path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stands {
    /// Nothing. `registered` where git still registers a worktree of the
    /// clone there, as after the person deleted the view.
    Missing { registered: bool },
    /// A folder that is not a worktree of the clone.
    Other,
    /// A worktree of the clone, as it has things checked out.
    Worktree(Checkout),
}

/// What a worktree of the clone has checked out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checkout {
    /// Whether its HEAD is detached, naming no branch.
    pub detached: bool,
    /// The commit its HEAD is at.
    pub head: String,
    /// Whether it holds a change to a tracked file. Untracked files are
    /// not counted: they do not hold a view.
    pub changed: bool,
}

/// What deciding a view reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewFacts {
    /// What stands at the view's path.
    pub stands: Stands,
    /// The commit flume host last put the view at, where it has.
    pub recorded: Option<String>,
    /// The commit `origin/<default>` is at, none where origin names no
    /// default branch.
    pub target: Option<String>,
}

/// What becomes of a view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ViewAct {
    /// Nothing is done or said: origin names no default, the view is at
    /// origin's already, or the person has moved it or is working in it.
    Leave,
    /// The view is made, detached at this commit, `force` over a
    /// registration whose folder is gone.
    Make { at: String, force: bool },
    /// The view is moved, detached, to this commit.
    Move { to: String },
    /// The folder at the view's path is not the clone's worktree: it is
    /// left untouched and named, and no view is made elsewhere.
    Occupied,
}

/// What becomes of a view whose path is the one the configuration gives:
/// made where it is missing, never over a folder that is there, and moved
/// only while it is detached, at the commit flume host last put it at and
/// clean of tracked changes.
pub fn decide(facts: &ViewFacts) -> ViewAct {
    let Some(target) = &facts.target else {
        return ViewAct::Leave;
    };
    match &facts.stands {
        Stands::Missing { registered } => ViewAct::Make {
            at: target.clone(),
            force: *registered,
        },
        Stands::Other => ViewAct::Occupied,
        Stands::Worktree(checkout) => {
            let placed = checkout.detached
                && facts.recorded.as_ref() == Some(&checkout.head)
                && !checkout.changed;
            if placed && checkout.head != *target {
                ViewAct::Move { to: target.clone() }
            } else {
                ViewAct::Leave
            }
        }
    }
}

/// The HEAD of the view flume host leaves away from origin, none where it
/// does not: a worktree of the clone that [`decide`] leaves, where origin
/// names a default branch and the worktree's HEAD is not at its commit.
/// Such a view is on a branch, at a commit other than the one recorded, at
/// a commit with none recorded, or holding a tracked change. A view at
/// origin's tip is not left, on a branch or not.
pub fn left(facts: &ViewFacts) -> Option<String> {
    let (Stands::Worktree(checkout), Some(target)) = (&facts.stands, &facts.target) else {
        return None;
    };
    (decide(facts) == ViewAct::Leave && checkout.head != *target).then(|| checkout.head.clone())
}

/// What holds a view flume host leaves where it stands
/// (flume-host-keeps-a-main-checkout-of-each-repository).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Hold {
    /// The branch the view is on, by its name.
    Branch(String),
    /// What the view holds that the forge lacks: its changes, or its
    /// HEAD's commits.
    Work(Holding),
    /// None of these: its HEAD stands away from where flume host left it.
    Away,
}

impl fmt::Display for Hold {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Hold::Branch(name) => write!(f, "the branch {name}"),
            Hold::Work(holding) => write!(f, "{holding}"),
            Hold::Away => write!(f, "its HEAD, away from where flume host left it"),
        }
    }
}

/// What holds the view at `path`, which flume host leaves: the branch it
/// is on, then its changes and its HEAD's commits that the forge lacks;
/// where none of these holds it, its HEAD, away from where flume host
/// left it.
pub fn holds(path: &Path) -> Result<Vec<Hold>, String> {
    let reader = Reader::at(&text(path));
    let status = reader.status()?;
    let mut holds = vec![];
    if status.branch != "(detached)" {
        holds.push(Hold::Branch(status.branch.clone()));
    }
    let view = lacks::view_of(&reader, status)?;
    holds.extend(lacks::view_holdings(&view).into_iter().map(Hold::Work));
    if holds.is_empty() {
        holds.push(Hold::Away);
    }
    Ok(holds)
}

/// How far the view whose HEAD is `head` stands behind origin's default
/// branch `default`, read in the clone `bare` as its last fetch left it:
/// the count of commits `refs/remotes/origin/<default>` reaches and `head`
/// does not, 0 for a view ahead of origin's tip. A worktree shares the
/// clone's objects, so `head` is there even on a branch of the person's
/// own.
pub fn behind(bare: &Path, head: &str, default: &str) -> Result<u64, String> {
    let between =
        Reader::at(&text(bare)).between(head, &format!("refs/remotes/origin/{default}"))?;
    Ok(between.len() as u64)
}

/// What stands where flume host last made or moved the view, once the
/// root of the main checkouts no longer gives that path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Old {
    /// Nothing, or a folder that is not the clone's worktree.
    Gone,
    /// The clone's worktree, holding these, which the forge lacks.
    View(Vec<Holding>),
}

/// What becomes of the old view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OldAct {
    /// It is forgotten, any folder there left untouched, and the view is
    /// kept at the new path.
    Forget,
    /// It is removed and forgotten, and the view is kept at the new path.
    Remove,
    /// It is left and named with what holds it, and no view is made at
    /// the new path.
    Hold(Vec<Holding>),
}

/// What becomes of a view whose recorded path the root no longer gives:
/// removed once it holds nothing the forge lacks, left while it holds
/// anything, and forgotten where it is no longer the clone's worktree.
pub fn decide_old(old: &Old) -> OldAct {
    match old {
        Old::Gone => OldAct::Forget,
        Old::View(held) if held.is_empty() => OldAct::Remove,
        Old::View(held) => OldAct::Hold(held.clone()),
    }
}

/// Reads what stands at `path`, the old view of the clone `bare`.
pub fn old(bare: &Path, path: &Path) -> Result<Old, String> {
    if !is_worktree_of(bare, path)? {
        return Ok(Old::Gone);
    }
    Ok(Old::View(lacks::view_holdings(&lacks::read_view(path)?)))
}

/// Reads the facts of the view at `path` of the clone `bare`, whose
/// origin's default branch is `default`.
pub fn facts(bare: &Path, path: &Path, default: &str) -> Result<ViewFacts, String> {
    let reader = Reader::at(&text(bare));
    Ok(ViewFacts {
        stands: stands(bare, path)?,
        recorded: reader.reference(COMMIT)?,
        target: reader.reference(&format!("refs/remotes/origin/{default}"))?,
    })
}

/// What stands at `path`. A link there is a folder that is not the
/// clone's worktree: it is not followed.
fn stands(bare: &Path, path: &Path) -> Result<Stands, String> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let real = resolved(path);
            let registered = Reader::at(&text(bare))
                .worktrees()?
                .iter()
                .skip(1)
                .any(|worktree| worktree.path == path || worktree.path == real);
            return Ok(Stands::Missing { registered });
        }
        Ok(metadata) if metadata.is_dir() => {}
        _ => return Ok(Stands::Other),
    }
    if !is_worktree(bare, path) {
        return Ok(Stands::Other);
    }
    let status = Reader::at(&text(path)).status()?;
    checkout_of(&status)
        .map(Stands::Worktree)
        .ok_or_else(|| format!("{} names no HEAD", path.display()))
}

/// Whether the folder at `path` is a worktree of the clone `bare`, a
/// link there not followed.
pub fn is_worktree_of(bare: &Path, path: &Path) -> Result<bool, String> {
    Ok(matches!(stands(bare, path)?, Stands::Worktree(_)))
}

/// Whether `a` and `b` name one folder: as written, as git records a
/// worktree's folder, or on disk.
pub fn same_path(a: &Path, b: &Path) -> bool {
    a == b || resolved(a) == resolved(b) || same(a, b)
}

/// `path` as git records a worktree's folder: its nearest ancestor that
/// exists resolved, so a folder that is gone still matches its
/// registration.
fn resolved(path: &Path) -> PathBuf {
    for ancestor in path.ancestors() {
        if let (Ok(real), Ok(rest)) = (ancestor.canonicalize(), path.strip_prefix(ancestor)) {
            return real.join(rest);
        }
    }
    path.to_path_buf()
}

/// Whether the folder `path` is a worktree of the clone `bare`: git
/// there names `bare` as its common repository and `path` itself as its
/// top level, each the same folder on disk.
fn is_worktree(bare: &Path, path: &Path) -> bool {
    let reader = Reader::at(&text(path));
    match (reader.common_dir(), reader.top()) {
        (Ok(common), Ok(top)) => same(Path::new(&common), bare) && same(Path::new(&top), path),
        _ => false,
    }
}

/// Whether `a` and `b` are one folder on disk, however each is spelled.
fn same(a: &Path, b: &Path) -> bool {
    match (fs::metadata(a), fs::metadata(b)) {
        (Ok(a), Ok(b)) => a.dev() == b.dev() && a.ino() == b.ino(),
        _ => false,
    }
}

/// What a worktree's `status` says it has checked out: its HEAD, whether
/// it is detached, and a change where a tracked path differs; none where
/// its HEAD holds no commit.
fn checkout_of(status: &Status) -> Option<Checkout> {
    (status.head != "(initial)" && !status.head.is_empty()).then(|| Checkout {
        detached: status.branch == "(detached)",
        head: status.head.clone(),
        changed: !status.uncommitted.is_empty(),
    })
}

/// A path as git's arguments and the reader take it.
pub(crate) fn text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

/// Makes the view at `path`, a worktree of `bare` detached at `commit`,
/// git making the folders above it. `force` overrides only git's refusal
/// of a path it still registers as a worktree whose folder is gone,
/// since no branch is named.
pub fn make(
    calls: &ChildCall,
    bare: &Path,
    path: &Path,
    commit: &str,
    force: bool,
) -> Result<(), String> {
    let git = Git::at(&text(bare), calls);
    if force {
        git.add_worktree_over(&text(path), commit)
    } else {
        git.add_worktree(&text(path), commit, None)
    }
}

/// Moves the view at `path` to `commit`, detached. Untracked files are
/// carried across, and git refuses where the commit would overwrite one.
pub fn move_to(calls: &ChildCall, path: &Path, commit: &str) -> Result<(), String> {
    Git::at(&text(path), calls).move_checkout(commit)
}

/// The path flume host last made or moved the view of the clone `bare`
/// at, where it has.
pub fn recorded_path(bare: &Path) -> Result<Option<PathBuf>, String> {
    Ok(Reader::at(&text(bare)).config(PATH)?.map(PathBuf::from))
}

/// Removes the view at `path`, a worktree of the clone `bare` that holds
/// nothing the forge lacks, then its owner's folder where that leaves it
/// empty: a folder holding anything else, an owner's workspace an earlier
/// keeper kept among it, is left as it is. git refuses a view that has
/// changed since.
pub fn remove(calls: &ChildCall, bare: &Path, path: &Path) -> Result<(), String> {
    Git::at(&text(bare), calls).remove_worktree(&text(path))?;
    if let Some(owner) = path.parent() {
        // Removed only where empty: one holding anything is left.
        let _ = fs::remove_dir(owner);
    }
    Ok(())
}

/// Forgets, in `bare`, the path flume host last put its view at.
pub fn forget(calls: &ChildCall, bare: &Path) -> Result<(), String> {
    Git::at(&text(bare), calls).unset_config(PATH)
}

/// Records in `bare` that flume host put its view at `path`, at `commit`.
pub fn record(calls: &ChildCall, bare: &Path, path: &Path, commit: &str) -> Result<(), String> {
    let git = Git::at(&text(bare), calls);
    git.update_ref(COMMIT, commit)?;
    git.set_config(PATH, &text(path))
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    /// One of a few commits, so that a HEAD, a recorded commit and a
    /// target meet as often as they differ.
    fn a_commit() -> impl Strategy<Value = String> {
        prop_oneof![Just("c0"), Just("c1"), Just("c2")].prop_map(str::to_string)
    }

    /// Anything that can stand at a view's path.
    fn stands() -> impl Strategy<Value = Stands> {
        prop_oneof![
            any::<bool>().prop_map(|registered| Stands::Missing { registered }),
            Just(Stands::Other),
            (any::<bool>(), a_commit(), any::<bool>()).prop_map(|(detached, head, changed)| {
                Stands::Worktree(Checkout {
                    detached,
                    head,
                    changed,
                })
            }),
        ]
    }

    /// Any facts of a view.
    fn view_facts() -> impl Strategy<Value = ViewFacts> {
        (
            stands(),
            proptest::option::of(a_commit()),
            proptest::option::of(a_commit()),
        )
            .prop_map(|(stands, recorded, target)| ViewFacts {
                stands,
                recorded,
                target,
            })
    }

    proptest! {
        /// main-checkouts' "Every view's facts": a view is left exactly
        /// where it is a worktree of the clone that flume host leaves,
        /// origin names a default branch, and its HEAD is not at that
        /// branch's commit: on a branch, away from the recorded commit,
        /// with none recorded or holding a tracked change
        /// (a-rule-over-every-input-is-one-property-test).
        #[test]
        fn a_view_is_left_where_it_is_not_moved_and_not_at_origin(facts in view_facts()) {
            let expected = match (&facts.stands, &facts.target) {
                (Stands::Worktree(checkout), Some(target)) => {
                    let moved_by_flume_host = checkout.detached
                        && facts.recorded.as_ref() == Some(&checkout.head)
                        && !checkout.changed;
                    (!moved_by_flume_host && checkout.head != *target)
                        .then(|| checkout.head.clone())
                }
                _ => None,
            };
            if expected.is_some() {
                prop_assert_eq!(decide(&facts), ViewAct::Leave);
            }
            prop_assert_eq!(left(&facts), expected);
        }
    }

    fn checkout(detached: bool, head: &str, changed: bool) -> Stands {
        Stands::Worktree(Checkout {
            detached,
            head: head.to_string(),
            changed,
        })
    }

    /// Facts whose target is `t`, the view recorded at `c`.
    fn facts(stands: Stands) -> ViewFacts {
        ViewFacts {
            stands,
            recorded: Some("c".to_string()),
            target: Some("t".to_string()),
        }
    }

    #[test]
    fn no_target_is_left() {
        for stands in [
            Stands::Missing { registered: false },
            Stands::Other,
            checkout(true, "c", false),
        ] {
            let facts = ViewFacts {
                target: None,
                ..facts(stands)
            };
            assert_eq!(decide(&facts), ViewAct::Leave, "{facts:?}");
        }
    }

    #[test]
    fn missing_is_made() {
        assert_eq!(
            decide(&facts(Stands::Missing { registered: false })),
            ViewAct::Make {
                at: "t".to_string(),
                force: false
            }
        );
        let never = ViewFacts {
            recorded: None,
            ..facts(Stands::Missing { registered: false })
        };
        assert_eq!(
            decide(&never),
            ViewAct::Make {
                at: "t".to_string(),
                force: false
            }
        );
    }

    #[test]
    fn missing_but_registered_is_made_by_force() {
        assert_eq!(
            decide(&facts(Stands::Missing { registered: true })),
            ViewAct::Make {
                at: "t".to_string(),
                force: true
            }
        );
    }

    #[test]
    fn a_folder_not_the_clones_worktree_is_named() {
        assert_eq!(decide(&facts(Stands::Other)), ViewAct::Occupied);
    }

    #[test]
    fn where_flume_host_put_it_is_moved() {
        assert_eq!(
            decide(&facts(checkout(true, "c", false))),
            ViewAct::Move {
                to: "t".to_string()
            }
        );
    }

    #[test]
    fn at_origin_already_is_left() {
        let level = ViewFacts {
            recorded: Some("t".to_string()),
            ..facts(checkout(true, "t", false))
        };
        assert_eq!(decide(&level), ViewAct::Leave);
    }

    #[test]
    fn moved_by_the_person_is_left() {
        assert_eq!(decide(&facts(checkout(true, "u", false))), ViewAct::Leave);
        assert_eq!(decide(&facts(checkout(true, "t", false))), ViewAct::Leave);
    }

    #[test]
    fn never_recorded_is_left() {
        let never = ViewFacts {
            recorded: None,
            ..facts(checkout(true, "c", false))
        };
        assert_eq!(decide(&never), ViewAct::Leave);
    }

    #[test]
    fn on_a_branch_is_left() {
        assert_eq!(decide(&facts(checkout(false, "c", false))), ViewAct::Leave);
    }

    #[test]
    fn a_tracked_change_is_left() {
        assert_eq!(decide(&facts(checkout(true, "c", true))), ViewAct::Leave);
    }

    /// What a worktree's status says it has checked out: its HEAD from
    /// the status's head, detached where it names no branch, and a change
    /// where a tracked path differs, an untracked file none; none where
    /// its HEAD holds no commit.
    #[test]
    fn status_read() {
        let clean = Status {
            branch: "(detached)".into(),
            head: "1a2b".into(),
            uncommitted: vec![],
            untracked: vec!["notes".into()],
        };
        assert_eq!(
            checkout_of(&clean),
            Some(Checkout {
                detached: true,
                head: "1a2b".to_string(),
                changed: false,
            })
        );
        let changed = Status {
            branch: "mine".into(),
            head: "1a2b".into(),
            uncommitted: vec!["README".into()],
            untracked: vec![],
        };
        assert_eq!(
            checkout_of(&changed),
            Some(Checkout {
                detached: false,
                head: "1a2b".to_string(),
                changed: true,
            })
        );
        let unborn = Status {
            branch: "main".into(),
            head: "(initial)".into(),
            ..Status::default()
        };
        assert_eq!(checkout_of(&unborn), None);
    }

    /// main-checkouts' "A checkout flume host leaves is named with what it
    /// holds": each hold's words.
    #[test]
    fn each_holds_words() {
        let said = |hold: Hold| hold.to_string();
        assert_eq!(said(Hold::Branch("mine".into())), "the branch mine");
        assert_eq!(
            said(Hold::Work(Holding::ViewChanges { count: 1 })),
            "the view's changes in 1 file"
        );
        assert_eq!(
            said(Hold::Work(Holding::ViewCommits { ahead: 2 })),
            "the view's HEAD, 2 commits the forge lacks"
        );
        assert_eq!(
            said(Hold::Away),
            "its HEAD, away from where flume host left it"
        );
    }

    #[test]
    fn an_old_view_that_is_gone_is_forgotten() {
        assert_eq!(decide_old(&Old::Gone), OldAct::Forget);
    }

    #[test]
    fn an_old_view_holding_nothing_is_removed() {
        assert_eq!(decide_old(&Old::View(Vec::new())), OldAct::Remove);
    }

    #[test]
    fn an_old_view_holding_work_is_left() {
        let held = vec![
            Holding::ViewChanges { count: 1 },
            Holding::ViewCommits { ahead: 2 },
        ];
        assert_eq!(decide_old(&Old::View(held.clone())), OldAct::Hold(held));
    }
}
