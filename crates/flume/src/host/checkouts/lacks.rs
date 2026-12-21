//! The work the forge lacks in a main checkout, its view: what flume host
//! would lose by removing it. The view holds only its changes and its
//! HEAD's commits: a branch, a tag, the stash or another worktree of the
//! clone is the clone's, which removing a detached worktree loses none of
//! (flume-host-keeps-a-main-checkout-of-each-repository@05a6ee26be2f).
//! The forge is judged by origin's refs as the last fetch left them, so a
//! misjudgement keeps a view longer than needed and never loses work.
//! Every read is the [`Reader`]'s, in flume's own process
//! (flumes-reads-start-no-git-process).

use super::view;
use crate::git::{Reader, Status};
use std::fmt;
use std::path::Path;

/// Something in a view that the forge lacks, which holds it where it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Holding {
    /// Changes to tracked files and untracked files in the view, in
    /// `count` files. Files git ignores are not counted.
    ViewChanges { count: usize },
    /// The view's HEAD, holding `ahead` commits that origin's refs do
    /// not reach.
    ViewCommits { ahead: u32 },
}

impl fmt::Display for Holding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Holding::ViewChanges { count } => {
                write!(f, "the view's changes in {}", files(*count))
            }
            Holding::ViewCommits { ahead } => {
                write!(f, "the view's HEAD, {} the forge lacks", commits(*ahead))
            }
        }
    }
}

/// `n` commits, in words.
fn commits(n: u32) -> String {
    match n {
        1 => "1 commit".to_string(),
        n => format!("{n} commits"),
    }
}

/// `n` files, in words.
fn files(n: usize) -> String {
    match n {
        1 => "1 file".to_string(),
        n => format!("{n} files"),
    }
}

/// What a view holds, as read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct View {
    /// Each path that differs from its HEAD, an untracked file among them
    /// and an ignored one not, as its status gives them.
    pub changed: Vec<String>,
    /// How many commits its HEAD holds that origin's refs do not reach.
    pub ahead: u32,
}

/// What the view holds: its changes, untracked files among them and
/// ignored files not, and its HEAD where origin's refs do not reach it.
pub fn view_holdings(view: &View) -> Vec<Holding> {
    let mut holdings = Vec::new();
    if !view.changed.is_empty() {
        holdings.push(Holding::ViewChanges {
            count: view.changed.len(),
        });
    }
    if view.ahead > 0 {
        holdings.push(Holding::ViewCommits { ahead: view.ahead });
    }
    holdings
}

/// Reads what the view at `path`, a worktree of the clone, holds.
pub fn read_view(path: &Path) -> Result<View, String> {
    let reader = Reader::at(&view::text(path));
    let status = reader.status()?;
    view_of(&reader, status)
}

/// What the view `reader` reads holds, its `status` as read.
pub fn view_of(reader: &Reader, status: Status) -> Result<View, String> {
    let born = status.head != "(initial)";
    let ahead = if born { ahead(reader, "HEAD")? } else { 0 };
    let mut changed = status.uncommitted;
    changed.extend(status.untracked);
    Ok(View { changed, ahead })
}

/// How many commits `rev` holds that origin's refs do not reach.
fn ahead(reader: &Reader, rev: &str) -> Result<u32, String> {
    let count = reader.origin_lacks(rev)?;
    u32::try_from(count).map_err(|_| format!("{rev} holds {count} commits origin lacks"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::git::tests::{cloned, git, Scratch};

    fn view(changed: &[&str], ahead: u32) -> View {
        View {
            changed: changed.iter().map(|path| path.to_string()).collect(),
            ahead,
        }
    }

    #[test]
    fn nothing_held() {
        assert_eq!(view_holdings(&View::default()), []);
        assert_eq!(view_holdings(&view(&[], 0)), []);
    }

    #[test]
    fn changes_in_the_view() {
        assert_eq!(
            view_holdings(&view(&["README", "notes", "build/out"], 0)),
            [Holding::ViewChanges { count: 3 }]
        );
    }

    /// Ignored files hold nothing: a view's ignored file is in no status
    /// the reader gives, so it holds nothing, and an untracked file beside
    /// it holds the view.
    #[test]
    fn ignored_files_hold_nothing() {
        let scratch = Scratch::new("lacks-ignored");
        let (clone, _) = cloned(&scratch, "");
        let clone = Path::new(&clone);
        git(clone, &["switch", "--quiet", "--detach", "origin/main"]);
        std::fs::write(clone.join(".git/info/exclude"), "build/\n").expect("an ignore");
        std::fs::create_dir_all(clone.join("build")).expect("an ignored folder");
        std::fs::write(clone.join("build/out"), "built\n").expect("an ignored file");
        assert_eq!(view_holdings(&read_view(clone).expect("the view read")), []);
        std::fs::write(clone.join("notes"), "mine\n").expect("an untracked file");
        assert_eq!(
            view_holdings(&read_view(clone).expect("the view read")),
            [Holding::ViewChanges { count: 1 }]
        );
    }

    #[test]
    fn a_commit_in_the_view() {
        assert_eq!(
            view_holdings(&view(&[], 1)),
            [Holding::ViewCommits { ahead: 1 }]
        );
    }

    #[test]
    fn both_of_the_views_holdings() {
        assert_eq!(
            view_holdings(&view(&["README"], 2)),
            [
                Holding::ViewChanges { count: 1 },
                Holding::ViewCommits { ahead: 2 },
            ]
        );
    }

    #[test]
    fn each_holdings_words() {
        let said = |holding: Holding| holding.to_string();
        assert_eq!(
            said(Holding::ViewChanges { count: 1 }),
            "the view's changes in 1 file"
        );
        assert_eq!(
            said(Holding::ViewChanges { count: 3 }),
            "the view's changes in 3 files"
        );
        assert_eq!(
            said(Holding::ViewCommits { ahead: 1 }),
            "the view's HEAD, 1 commit the forge lacks"
        );
    }
}
