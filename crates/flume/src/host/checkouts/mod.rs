//! flume host's main checkout of each repository of each drive that the
//! accounts' `host.toml` files name, and each drive's VS Code workspace
//! beside them where the host's own `host.toml` asks
//! (flume-host-keeps-a-main-checkout-of-each-repository,
//! flume-host-keeps-one-vs-code-workspace-for-each-drive-where-asked).
//!
//! One keep reads the drives ([`drives`]) and the clones under the root of
//! clones ([`crate::host::clones::each`]), then keeps each drive's
//! repositories in the drives' order: the clone records the drive's word,
//! a view a changed root no longer gives is let go of, and the view is
//! kept ([`view`]). A repository with no clone has no view, and is named
//! once: flume host makes no clone and fetches nothing, and reads each
//! clone as the host's fetch last left it
//! (sluice-host-alone-fetches-and-only-when-an-act-asks). Then each
//! dropped repository's view, of a clone that records a view or a drive
//! and that no drive keeps, is let go once it holds nothing ([`lacks`]),
//! and the clone's records are forgotten; no clone is removed. Then, where
//! asked, each drive's workspace is kept at the root of the main
//! checkouts and each departed drive's taken, once no clone records the
//! drive ([`code_workspace`]). A removed view's owner folder goes only
//! where it is then empty.
//!
//! While an account's `host.toml` does not read, no view is let go and no
//! workspace is set or taken, since that file may name them
//! (a-document-flume-cannot-read-is-never-taken-as-absent-or-written-over).
//! A keep with no root of clones or no root of main checkouts keeps
//! nothing. Each repository is independent: a failure in one is named and
//! the next is kept. A keep stopped keeps no further repository and no
//! workspace. Each act and each thing a keep names is one line,
//! `<owner>/<name>: <words>` or a workspace's, and a keep with nothing to
//! say writes nothing. A view the keep leaves away from origin's default
//! branch is named once while it stays at one commit, which the keeper
//! holds in memory. Every read is in flume's own process, and every write
//! starts git through the child call (flumes-reads-start-no-git-process).
//! A main checkout is no place: the keep reads and writes nothing of
//! flume's store, and a checkout lies under the root of the main
//! checkouts, never under a clone's places
//! (one-live-place-for-each-repository-kind-and-name).

pub mod code_workspace;
pub mod drives;
pub mod lacks;
pub mod view;

use crate::git::{ChildCall, Git, Reader};
use crate::host::clones::{self, Found};
use crate::resident::{subject, Say};
use code_workspace::{Act, Wanted};
use drives::{Address, Drives};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use tokio::time::{sleep_until, Instant};
use view::{OldAct, ViewAct};
use weir_resident::tasks::Tasks;

/// The key in a clone's own git config that records the word of the
/// drive that keeps its repository, the word its workspace is named by.
pub(crate) const DRIVE: &str = "boomdrive.drive";

/// Whether every git call of a keep succeeded, and every workspace it
/// kept was read and written. Something left and named by rule, a folder
/// flume host did not make or a workspace it cannot read among it, is not
/// a failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Every call, read and write succeeded.
    Kept,
    /// At least one failed, and was named.
    Failed,
}

impl Outcome {
    /// Failed where either is.
    pub fn and(self, other: Outcome) -> Outcome {
        if self == Outcome::Failed {
            self
        } else {
            other
        }
    }
}

/// What a keep keeps by: the child call each git process starts through,
/// the root of the host's clones, the root of the main checkouts, and the
/// accounts' folder, beside which the host's own `host.toml` lies.
#[derive(Clone)]
pub struct Keeping {
    pub calls: ChildCall,
    pub clones: Option<PathBuf>,
    pub main_checkouts: Option<PathBuf>,
    pub accounts: PathBuf,
}

/// What the keeper holds between keeps: the commit each left view was
/// named at, the repositories named as having no clone, and the files
/// named as not read, so that each is said once.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Memory {
    left: BTreeMap<String, String>,
    no_clone: BTreeSet<String>,
    unread: BTreeSet<String>,
}

/// How long the keeper waits after the start of one keep before the next:
/// a keep reads only the host's own files and calls no remote, and a
/// landing reaches a view within a minute of the clone's fetch, whichever
/// act fetched it
/// (residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop).
pub const EVERY: Duration = Duration::from_secs(60);

/// What the keeper reads at each keep: what it keeps by, the host's
/// configuration as it stands then, or why it does not read.
pub type ReadKeeping = Arc<dyn Fn() -> Result<Keeping, String> + Send + Sync>;

/// Starts the keeper of the main checkouts on `tasks`, so it ends with
/// them: one keep at its start and one [`EVERY`] after the start of each,
/// one at a time, each on the blocking pool, by what `read` gives then.
/// Each line goes through [`subject`] to `lines`, so it starts with
/// `flume host: `. Once `tasks` stop, a keep in hand stops between
/// repositories, and no other starts. What `read` cannot give is said
/// once while its words stay the same, and that keep keeps nothing.
pub fn keeper(tasks: &Tasks, read: ReadKeeping, lines: Say) {
    let say = subject(lines);
    let on = tasks.clone();
    tasks.spawn(move |stop| async move {
        let memory = Arc::new(Mutex::new(Memory::default()));
        let unread = Arc::new(Mutex::new(None::<String>));
        let stopping = Arc::new(AtomicBool::new(false));
        let mut next = Instant::now();
        loop {
            tokio::select! {
                () = stop.cancelled() => return,
                () = sleep_until(next) => {}
            }
            next = Instant::now() + EVERY;
            let (reading, held, unsaid, stops, saying) = (
                read.clone(),
                memory.clone(),
                unread.clone(),
                stopping.clone(),
                say.clone(),
            );
            let kept = on.core_caught(move |_| {
                let keeping = reading();
                let mut said = unsaid.lock().unwrap_or_else(PoisonError::into_inner);
                let keeping = match keeping {
                    Ok(keeping) => {
                        *said = None;
                        keeping
                    }
                    Err(words) => {
                        if said.as_ref() != Some(&words) {
                            saying(&format!("the main checkouts are not kept: {words}"));
                            *said = Some(words);
                        }
                        return;
                    }
                };
                drop(said);
                let mut memory = held.lock().unwrap_or_else(PoisonError::into_inner);
                keep(&keeping, &mut memory, &stops, &mut |line| saying(&line));
            });
            tokio::pin!(kept);
            let ended = tokio::select! {
                ended = &mut kept => ended,
                () = stop.cancelled() => {
                    stopping.store(true, Ordering::SeqCst);
                    let _ = kept.await;
                    return;
                }
            };
            if let Err(panicked) = ended {
                say(&format!(
                    "a keep of the main checkouts ended: {}",
                    panicked.words().unwrap_or("it panicked")
                ));
            }
        }
    });
}

/// The key of `address` in the keeper's memory, as GitHub compares one.
fn key(address: &Address) -> String {
    address.to_string().to_ascii_lowercase()
}

/// One keep by `keeping`, each line said to `say` as it is said, what is
/// said once held in `memory`. Once `stop` is set, no further repository
/// is kept or let go, no workspace is kept, and the keep ends.
pub fn keep(
    keeping: &Keeping,
    memory: &mut Memory,
    stop: &AtomicBool,
    say: &mut dyn FnMut(String),
) -> Outcome {
    let (Some(clones_root), Some(root)) = (&keeping.clones, &keeping.main_checkouts) else {
        return Outcome::Kept;
    };
    let drives = Drives::read(&keeping.accounts);
    let unread: BTreeSet<String> = drives
        .unread
        .iter()
        .map(|(file, why)| {
            format!(
                "{} does not read, so no view is let go and no workspace kept: {why}",
                file.display()
            )
        })
        .collect();
    for line in unread.difference(&memory.unread) {
        say(line.clone());
    }
    memory.unread = unread;
    let asked = drives::workspaces_asked(&drives::host_file(&keeping.accounts));
    if let Err(words) = &asked {
        say(words.clone());
    }
    let found = match clones::each(clones_root) {
        Ok(found) => found,
        Err(error) => {
            say(format!("{} cannot be read: {error}", clones_root.display()));
            return Outcome::Failed;
        }
    };
    // The drive each clone records as the keep found it, for the
    // workspaces of the drives that have gone with their last clone.
    let recorded: Vec<Option<String>> = found
        .iter()
        .map(|clone| {
            Reader::at(&view::text(&clone.bare))
                .config(DRIVE)
                .ok()
                .flatten()
        })
        .collect();
    let workspaces = wanted_workspaces(&drives, root, asked);
    let mut standing = BTreeSet::new();
    let mut outcome = Outcome::Kept;
    let kept = drives.repositories();
    for (drive, address) in &kept {
        if stop.load(Ordering::SeqCst) {
            return outcome;
        }
        let word = code_workspace::word(&drives, drive);
        let clone = found.iter().find(|clone| clone.address == **address);
        let at = Kept {
            calls: &keeping.calls,
            clones: clones_root,
            root,
            address,
            word: &word,
        };
        outcome = outcome.and(at.keep(clone, memory, &mut standing, say));
    }
    if drives.all_read() {
        for (clone, drive) in found.iter().zip(&recorded) {
            if kept.iter().any(|(_, address)| **address == clone.address) {
                continue;
            }
            if stop.load(Ordering::SeqCst) {
                return outcome;
            }
            outcome = outcome.and(let_go(
                &keeping.calls,
                clone,
                drive.as_deref(),
                &mut standing,
                say,
            ));
        }
        let kept: BTreeSet<String> = kept.iter().map(|(_, address)| key(address)).collect();
        memory.left.retain(|address, _| kept.contains(address));
        memory.no_clone.retain(|address| kept.contains(address));
    }
    if let Some(workspaces) = &workspaces {
        if !stop.load(Ordering::SeqCst) {
            outcome = outcome.and(keep_workspaces(workspaces, say));
            let words: Vec<&str> = workspaces
                .iter()
                .map(|wanted| wanted.drive.as_str())
                .collect();
            let recorded: Vec<&str> = recorded.iter().filter_map(Option::as_deref).collect();
            outcome = outcome.and(take_departed(root, &words, &recorded, &standing, say));
        }
    }
    outcome
}

/// The workspaces `drives` want at `root`, none where the host's own
/// `host.toml` does not ask for them, `asked`, or where an account's
/// `host.toml` does not read
/// (flume-host-keeps-one-vs-code-workspace-for-each-drive-where-asked).
fn wanted_workspaces(
    drives: &Drives,
    root: &Path,
    asked: Result<bool, String>,
) -> Option<Vec<Wanted>> {
    (asked == Ok(true) && drives.all_read()).then(|| code_workspace::wanted(drives, root))
}

/// The keep of one kept repository: the child call, the roots, its
/// address and the word of the drive that keeps it.
struct Kept<'a> {
    calls: &'a ChildCall,
    clones: &'a Path,
    root: &'a Path,
    address: &'a Address,
    word: &'a str,
}

impl Kept<'_> {
    /// Keeps the repository, its clone `clone` where it has one: the clone
    /// records the drive's word where it records another or none, then a
    /// view flume host put where the root no longer gives is let go of,
    /// then its view is kept at `<root>/<owner>/<name>`. The word the clone
    /// records once kept joins `standing`. A repository with no clone is
    /// named once, and again only after a keep found its clone.
    fn keep(
        &self,
        clone: Option<&Found>,
        memory: &mut Memory,
        standing: &mut BTreeSet<String>,
        say: &mut dyn FnMut(String),
    ) -> Outcome {
        let address = self.address;
        let key = key(address);
        let Some(clone) = clone else {
            if memory.no_clone.insert(key.clone()) {
                say(format!(
                    "{address}: no clone under {}, so it has no view",
                    self.clones.display()
                ));
            }
            memory.left.remove(&key);
            return Outcome::Kept;
        };
        memory.no_clone.remove(&key);
        let bare = &clone.bare;
        let reader = Reader::at(&view::text(bare));
        let mut so_far = Outcome::Kept;
        let recorded = reader.config(DRIVE).ok().flatten();
        if recorded.as_deref() != Some(self.word) {
            match Git::at(&view::text(bare), self.calls).set_config(DRIVE, self.word) {
                Ok(()) => {
                    standing.insert(self.word.to_string());
                }
                Err(words) => {
                    say(format!(
                        "{address}: drive {} not recorded: {words}",
                        self.word
                    ));
                    standing.extend(recorded);
                    so_far = Outcome::Failed;
                }
            }
        } else {
            standing.insert(self.word.to_string());
        }
        let path = self.root.join(address.owner()).join(address.name());
        let before = memory.left.get(&key).cloned();
        let (outcome, left) = self.keep_view(bare, &path, before.as_ref(), say);
        match left {
            Some(commit) => memory.left.insert(key, commit),
            None => memory.left.remove(&key),
        };
        so_far.and(outcome)
    }

    /// Keeps the view at `path` of the clone `bare`, a view a changed root
    /// left elsewhere let go of first, `before` the commit the view was
    /// last named left at. Gives, with the outcome, the commit the view is
    /// left at once kept: none where origin names no default branch, no
    /// view is kept at `path`, or it is not left; `before` where it could
    /// not be read.
    fn keep_view(
        &self,
        bare: &Path,
        path: &Path,
        before: Option<&String>,
        say: &mut dyn FnMut(String),
    ) -> (Outcome, Option<String>) {
        let address = self.address;
        let reader = Reader::at(&view::text(bare));
        let default = match reader.default_branch() {
            Ok(default) => default,
            Err(words) => {
                if reader.remotes().is_ok() {
                    say(format!(
                        "{address}: origin names no default branch, so it has no view"
                    ));
                    return (Outcome::Kept, None);
                }
                say(format!("{address}: default branch not read: {words}"));
                return (Outcome::Failed, before.cloned());
            }
        };
        match self.let_go_of_old_view(bare, path, say) {
            // An old view held keeps none at `path`; one not read or let
            // go leaves the memory as it was.
            ControlFlow::Break(Outcome::Kept) => (Outcome::Kept, None),
            ControlFlow::Break(Outcome::Failed) => (Outcome::Failed, before.cloned()),
            ControlFlow::Continue(outcome) => {
                let (kept, left) = self.keep_at(bare, path, &default, before, say);
                (outcome.and(kept), left)
            }
        }
    }

    /// Keeps the view at `path` of the clone `bare`, whose origin's
    /// default branch is `default`: makes it where it is missing, names a
    /// folder there that is not the clone's worktree, and moves it while
    /// it stands where flume host last put it. A view made or moved is
    /// recorded in the clone. A view flume host leaves away from origin
    /// (`view::left`) is counted behind origin and named in one line with
    /// what holds it, as the decision asks
    /// (flume-host-keeps-a-main-checkout-of-each-repository@05a6ee26be2f),
    /// only where `before`, the commit it was last named left at, is
    /// missing or another.
    fn keep_at(
        &self,
        bare: &Path,
        path: &Path,
        default: &str,
        before: Option<&String>,
        say: &mut dyn FnMut(String),
    ) -> (Outcome, Option<String>) {
        let address = self.address;
        let facts = match view::facts(bare, path, default) {
            Ok(facts) => facts,
            Err(words) => {
                say(format!("{address}: view not read: {words}"));
                return (Outcome::Failed, before.cloned());
            }
        };
        if let Some(head) = view::left(&facts) {
            let behind = match view::behind(bare, &head, default) {
                Ok(behind) => behind,
                Err(words) => {
                    say(format!("{address}: view not read: {words}"));
                    return (Outcome::Failed, before.cloned());
                }
            };
            if before != Some(&head) {
                let holds = match view::holds(path) {
                    Ok(holds) => holds,
                    Err(words) => {
                        say(format!("{address}: view not read: {words}"));
                        return (Outcome::Failed, before.cloned());
                    }
                };
                let holds: Vec<String> = holds.iter().map(ToString::to_string).collect();
                say(format!(
                    "{address}: view left at {}, at {}, {} behind origin/{default}, held by {}",
                    path.display(),
                    short(&head),
                    counted(behind, "commit"),
                    holds.join("; "),
                ));
            }
            return (Outcome::Kept, Some(head));
        }
        let (commit, done) = match view::decide(&facts) {
            ViewAct::Leave => return (Outcome::Kept, None),
            ViewAct::Occupied => {
                say(format!(
                    "{address}: left: {} is not a worktree of the clone, so no view is made",
                    path.display()
                ));
                return (Outcome::Kept, None);
            }
            ViewAct::Make { at, force } => {
                if let Err(words) = view::make(self.calls, bare, path, &at, force) {
                    say(format!("{address}: view not made: {words}"));
                    return (Outcome::Failed, None);
                }
                let made = format!(
                    "view made at {}, at origin/{default} {}",
                    path.display(),
                    short(&at)
                );
                (at, made)
            }
            ViewAct::Move { to } => {
                if let Err(words) = view::move_to(self.calls, path, &to) {
                    say(format!("{address}: view not moved: {words}"));
                    return (Outcome::Failed, None);
                }
                let moved = format!("view moved to origin/{default} at {}", short(&to));
                (to, moved)
            }
        };
        say(format!("{address}: {done}"));
        match view::record(self.calls, bare, path, &commit) {
            Ok(()) => (Outcome::Kept, None),
            Err(words) => {
                say(format!("{address}: view not recorded: {words}"));
                (Outcome::Failed, None)
            }
        }
    }

    /// Lets go of the view the clone `bare` records where `path`, the
    /// view's path now, is not that one, the root having changed. The old
    /// view is removed while it holds nothing the forge lacks, its owner's
    /// folder with it where that is then empty, else left and named; where
    /// it is gone or no longer the clone's worktree, it is forgotten and
    /// any folder there left untouched. Breaks with the outcome where no
    /// view is to be kept at `path` this keep, and else goes on with the
    /// let-go's own.
    fn let_go_of_old_view(
        &self,
        bare: &Path,
        path: &Path,
        say: &mut dyn FnMut(String),
    ) -> ControlFlow<Outcome, Outcome> {
        let address = self.address;
        let read = view::recorded_path(bare).and_then(|old| match old {
            Some(old) if !view::same_path(&old, path) => {
                let facts = view::old(bare, &old)?;
                Ok(Some((old, facts)))
            }
            _ => Ok(None),
        });
        let (old, facts) = match read {
            Ok(Some(read)) => read,
            Ok(None) => return ControlFlow::Continue(Outcome::Kept),
            Err(words) => {
                say(format!("{address}: view not read: {words}"));
                return ControlFlow::Break(Outcome::Failed);
            }
        };
        match view::decide_old(&facts) {
            OldAct::Hold(held) => {
                for holding in held {
                    say(format!(
                        "{address}: view left at {}, so none is made at {}: held by {holding}",
                        old.display(),
                        path.display()
                    ));
                }
                return ControlFlow::Break(Outcome::Kept);
            }
            OldAct::Remove => {
                if let Err(words) = view::remove(self.calls, bare, &old) {
                    say(format!("{address}: view not removed: {words}"));
                    return ControlFlow::Break(Outcome::Failed);
                }
                say(format!("{address}: view removed from {}", old.display()));
            }
            OldAct::Forget => {}
        }
        if let Err(words) = view::forget(self.calls, bare) {
            say(format!("{address}: view not forgotten: {words}"));
            return ControlFlow::Break(Outcome::Failed);
        }
        ControlFlow::Continue(Outcome::Kept)
    }
}

/// A commit as a line gives it, at seven characters.
fn short(commit: &str) -> &str {
    &commit[..commit.len().min(7)]
}

/// `count` of `thing`, in words.
fn counted(count: u64, thing: &str) -> String {
    match count {
        1 => format!("1 {thing}"),
        count => format!("{count} {thing}s"),
    }
}

/// Keeps each drive's VS Code workspace the drives want, the `workspaces`
/// (flume-host-keeps-one-vs-code-workspace-for-each-drive-where-asked):
/// made, its folders set, or left as it is and named. A workspace whose
/// folders are the wanted ones says nothing. One that cannot be read or
/// written is named, and fails the keep.
fn keep_workspaces(workspaces: &[Wanted], say: &mut dyn FnMut(String)) -> Outcome {
    let mut outcome = Outcome::Kept;
    for wanted in workspaces {
        outcome = outcome.and(keep_workspace(wanted, say));
    }
    outcome
}

/// Keeps the one workspace `wanted` names, as `keep_workspaces` does.
fn keep_workspace(wanted: &Wanted, say: &mut dyn FnMut(String)) -> Outcome {
    let file = wanted.file.display();
    let stands = match code_workspace::stands(&wanted.file) {
        Ok(stands) => stands,
        Err(error) => {
            say(format!("workspace not read at {file}: {error}"));
            return Outcome::Failed;
        }
    };
    match code_workspace::decide(&stands, &wanted.folders) {
        Act::Leave => Outcome::Kept,
        Act::Name(wrong) => {
            say(format!("workspace left at {file}: {wrong}"));
            Outcome::Kept
        }
        Act::Write(text) => match code_workspace::write(&wanted.file, &text) {
            Ok(()) => {
                let folders = match wanted.folders.as_slice() {
                    [] => "no folders".to_string(),
                    folders => folders.join(", "),
                };
                say(format!("workspace written at {file}: {folders}"));
                Outcome::Kept
            }
            Err(error) => {
                say(format!("workspace not written at {file}: {error}"));
                Outcome::Failed
            }
        },
    }
}

/// Lets go of the view of the clone `clone`, whose repository no drive
/// keeps any more, the clone recording the drive `drive`. It is let go
/// once the view holds nothing the forge lacks: the view removed, then its
/// owner folder where that is then empty, and the clone's records
/// forgotten. Until then nothing is touched, and each
/// thing that holds them is named. A folder at the view's path that is not
/// the clone's worktree is left as it is. A clone that records no view and
/// no drive is not flume host's to let go. No clone is removed. A clone
/// still recording its drive has the drive join `standing`.
fn let_go(
    calls: &ChildCall,
    clone: &Found,
    drive: Option<&str>,
    standing: &mut BTreeSet<String>,
    say: &mut dyn FnMut(String),
) -> Outcome {
    let bare = &clone.bare;
    let recorded = view::recorded_path(bare);
    if matches!(recorded, Ok(None)) && drive.is_none() {
        return Outcome::Kept;
    }
    let removed = remove_dropped(calls, &clone.address, bare, recorded, say);
    if removed != Removed::Gone {
        standing.extend(drive.map(str::to_string));
    }
    match removed {
        Removed::Failed => Outcome::Failed,
        Removed::Gone | Removed::Held => Outcome::Kept,
    }
}

/// What became of a dropped repository's view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Removed {
    /// It is gone, and the clone's records forgotten.
    Gone,
    /// It is left, held by what the forge lacks.
    Held,
    /// A step failed, and was named.
    Failed,
}

/// `let_go`'s steps for the clone `bare` of `address`, whose recorded
/// view is `recorded` as read. The view waits only on what it holds, its
/// changes and its HEAD's commits; a branch, a tag, the stash or another
/// worktree of the clone does not hold it, since removing a detached
/// worktree loses none of them
/// (flume-host-keeps-a-main-checkout-of-each-repository@05a6ee26be2f).
fn remove_dropped(
    calls: &ChildCall,
    address: &Address,
    bare: &Path,
    recorded: Result<Option<PathBuf>, String>,
    say: &mut dyn FnMut(String),
) -> Removed {
    let read = recorded.and_then(|view| match view {
        Some(path) => {
            if !view::is_worktree_of(bare, &path)? {
                return Ok(None);
            }
            let held = lacks::view_holdings(&lacks::read_view(&path)?);
            Ok(Some((path, held)))
        }
        None => Ok(None),
    });
    let view = match read {
        Ok(view) => view,
        Err(words) => {
            say(format!("{address}: not let go: {words}"));
            return Removed::Failed;
        }
    };
    if let Some((path, held)) = &view {
        if !held.is_empty() {
            for holding in held {
                say(format!("{address}: left: held by {holding}"));
            }
            return Removed::Held;
        }
        if let Err(words) = view::remove(calls, bare, path) {
            say(format!("{address}: view not removed: {words}"));
            return Removed::Failed;
        }
    }
    let git = Git::at(&view::text(bare), calls);
    let forgotten = view::forget(calls, bare)
        .and_then(|()| git.delete_ref(view::COMMIT))
        .and_then(|()| git.unset_config(DRIVE));
    if let Err(words) = forgotten {
        say(format!("{address}: view not forgotten: {words}"));
        return Removed::Failed;
    }
    if view.is_some() {
        say(format!("{address}: removed: view"));
    }
    Removed::Gone
}

/// Whether a drive's word recorded in a clone names a file at the root:
/// letters, digits, `-` and `_`, not starting with `-`.
fn names_a_file(word: &str) -> bool {
    !word.is_empty()
        && !word.starts_with('-')
        && word
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Takes the workspace of each drive that has gone with its last clone:
/// each drive's word a clone recorded when the keep found it, `recorded`,
/// that is no word of the drives now, `words`, and that no clone in
/// `standing` records once the keep has kept and let go. Its workspace at
/// `root` is removed where it is a file flume host reads as a JSON object,
/// its partial file with it, and one line names it; anything else there is
/// left as it is and named. A record that names no file names no
/// workspace. A workspace that cannot be read or removed is named, and
/// fails the keep.
fn take_departed(
    root: &Path,
    words: &[&str],
    recorded: &[&str],
    standing: &BTreeSet<String>,
    say: &mut dyn FnMut(String),
) -> Outcome {
    let mut departed: Vec<&str> = Vec::new();
    for drive in recorded {
        if names_a_file(drive)
            && !words.contains(drive)
            && !standing.contains(*drive)
            && !departed.contains(drive)
        {
            departed.push(drive);
        }
    }
    let mut outcome = Outcome::Kept;
    for drive in departed {
        outcome = outcome.and(take_workspace(
            &code_workspace::file(root, drive),
            drive,
            say,
        ));
    }
    outcome
}

/// Takes the workspace at `file` of the drive `drive`, which has gone, as
/// `take_departed` does.
fn take_workspace(file: &Path, drive: &str, say: &mut dyn FnMut(String)) -> Outcome {
    let shown = file.display();
    let stands = match code_workspace::stands(file) {
        Ok(stands) => stands,
        Err(error) => {
            say(format!("workspace not read at {shown}: {error}"));
            return Outcome::Failed;
        }
    };
    match code_workspace::object(&stands) {
        Ok(None) => return Outcome::Kept,
        Ok(Some(_)) => {}
        Err(wrong) => {
            say(format!("workspace left at {shown}: {wrong}"));
            return Outcome::Kept;
        }
    }
    let removed =
        fs::remove_file(file).and_then(|()| match fs::remove_file(code_workspace::partial(file)) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            removed => removed,
        });
    match removed {
        Ok(()) => {
            say(format!(
                "workspace removed at {shown}: its drive {drive} has left host.toml"
            ));
            Outcome::Kept
        }
        Err(error) => {
            say(format!("workspace not removed at {shown}: {error}"));
            Outcome::Failed
        }
    }
}

/// Each drive's VS Code workspace at the root of the main checkouts,
/// where the host's own `host.toml` asks: its folders the drive's kept
/// repositories, set at every keep, the rest of the file kept, and a file
/// flume host cannot read left as it is and named
/// (flume-host-keeps-one-vs-code-workspace-for-each-drive-where-asked).
/// These read the `host.toml` files and the files at the root, and a keep
/// over drives that keep no repository, so none runs git;
/// `tests/end_to_end/code_workspaces.rs` and
/// `tests/end_to_end/drive_workspaces.rs` keep those whose clones record
/// their drives in git. A departed drive's workspace is taken here from the
/// drives the clones a keep found record.
#[cfg(test)]
mod workspaces {
    use super::drives::tests::account;
    use super::{
        drives, keep, keep_workspaces, take_departed, wanted_workspaces, Keeping, Memory, Outcome,
    };
    use serde_json::{json, Value};
    use std::collections::BTreeSet;
    use std::ffi::OsStr;
    use std::fs;
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    use std::path::{Path, PathBuf};
    use std::sync::atomic::AtomicBool;
    use tempfile::TempDir;

    /// A home of the test's own, the root of its main checkouts `~/Code`
    /// by default, its accounts' folder `~/.config/flume/accounts`.
    struct Home(TempDir);

    impl Home {
        fn new() -> Home {
            Home(tempfile::tempdir().expect("a home"))
        }

        fn path(&self) -> &Path {
            self.0.path()
        }

        fn accounts(&self) -> PathBuf {
            self.path().join(".config/flume/accounts")
        }

        /// The account `own`'s `host.toml` keeping each of `kept`'s
        /// drives, by the id `drv-<name>`, with its addresses, in order,
        /// and the host's own `host.toml` asking for the workspaces where
        /// `asks`.
        fn keeping(&self, asks: bool, kept: &[(&str, &[&str])]) {
            let ids: Vec<String> = kept.iter().map(|(name, _)| format!("drv-{name}")).collect();
            let named: Vec<(&str, Option<&str>)> = kept
                .iter()
                .zip(&ids)
                .map(|((name, _), id)| (id.as_str(), Some(*name)))
                .collect();
            let registered: Vec<(&str, &[&str])> = kept
                .iter()
                .zip(&ids)
                .map(|((_, addresses), id)| (id.as_str(), *addresses))
                .collect();
            self.write_account("own", &account(&named, &registered));
            let host = drives::host_file(&self.accounts());
            let asked = format!(
                "format = \"{}\"\n[workspaces]\nvscode = {asks}\n",
                drives::HOST_DRIVES_FORMAT
            );
            fs::write(host, asked).expect("the host's own host.toml");
        }

        /// Writes `text` as the `host.toml` of `account`.
        fn write_account(&self, account: &str, text: &str) {
            let file = self.accounts().join(account).join("host.toml");
            fs::create_dir_all(file.parent().expect("its folder")).expect("its folder");
            fs::write(file, text).expect("host.toml written");
        }

        /// `drive`'s workspace at the default root.
        fn workspace(&self, drive: &str) -> PathBuf {
            self.path()
                .join("Code")
                .join(format!("{drive}.code-workspace"))
        }

        /// What one keep keeps by, its root of main checkouts `~/<root>`,
        /// its root of clones holding none.
        fn keeping_by(&self, root: &str) -> Keeping {
            Keeping {
                calls: crate::git::direct(&self.path().join("state")),
                clones: Some(self.path().join(".local/share/boomdrive/repositories")),
                main_checkouts: Some(self.path().join(root)),
                accounts: self.accounts(),
            }
        }

        /// One keep, stopped from its start where `stop`. It finds no
        /// clone, so it runs no git.
        fn pass(&self, stop: bool) -> (Outcome, Vec<String>) {
            let mut lines = Vec::new();
            let outcome = keep(
                &self.keeping_by("Code"),
                &mut Memory::default(),
                &AtomicBool::new(stop),
                &mut |line| lines.push(line),
            );
            (outcome, lines)
        }

        /// The workspaces the files want kept at `~/<root>`, as a keep's
        /// end keeps them.
        fn keep_under(&self, root: &str) -> (Outcome, Vec<String>) {
            let drives = drives::Drives::read(&self.accounts());
            let asked = drives::workspaces_asked(&drives::host_file(&self.accounts()));
            let wanted = wanted_workspaces(&drives, &self.path().join(root), asked)
                .expect("the workspaces asked for");
            let mut lines = Vec::new();
            let outcome = keep_workspaces(&wanted, &mut |line| lines.push(line));
            (outcome, lines)
        }

        /// The workspaces the files want kept at `~/Code`.
        fn keep(&self) -> (Outcome, Vec<String>) {
            self.keep_under("Code")
        }
    }

    /// Keeping `addresses` in the drive `home`.
    fn asking<'a>(addresses: &'a [&'a str]) -> [(&'a str, &'a [&'a str]); 1] {
        [("home", addresses)]
    }

    /// The JSON the file at `path` holds.
    fn json(path: &Path) -> Value {
        serde_json::from_slice(&fs::read(path).expect("the workspace")).expect("JSON")
    }

    /// The names of `value`'s members, in its order.
    fn members(value: &Value) -> Vec<String> {
        value
            .as_object()
            .expect("an object")
            .keys()
            .cloned()
            .collect()
    }

    /// The line a keep says when it writes the workspace `file` with
    /// `folders`.
    fn written(file: &Path, folders: &str) -> String {
        format!("workspace written at {}: {folders}", file.display())
    }

    /// The beginning of the line a keep says when it leaves `file`.
    fn left(file: &Path) -> String {
        format!("workspace left at {}: ", file.display())
    }

    /// Every file under `dir` whose name ends in `.code-workspace`, sorted.
    fn workspaces_under(dir: &Path) -> Vec<PathBuf> {
        let mut found = Vec::new();
        let Ok(read) = fs::read_dir(dir) else {
            return found;
        };
        for entry in read {
            let path = entry.expect("an entry").path();
            let kind = fs::symlink_metadata(&path).expect("the entry").file_type();
            if kind.is_dir() {
                found.extend(workspaces_under(&path));
            } else if path.extension() == Some(OsStr::new("code-workspace")) {
                found.push(path);
            }
        }
        found.sort();
        found
    }

    /// A folder's mode, set for a test and set back to 0755 when dropped,
    /// so the scratch folder can be removed.
    struct Mode(PathBuf);

    impl Mode {
        fn set(folder: &Path, mode: u32) -> Mode {
            fs::set_permissions(folder, fs::Permissions::from_mode(mode))
                .expect("the folder's mode");
            Mode(folder.to_path_buf())
        }
    }

    impl Drop for Mode {
        fn drop(&mut self) {
            let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o755));
        }
    }

    /// drive-workspaces' "The first workspaces": each drive's, at the root
    /// alone, its folders its repositories in the file's order, and
    /// `settings` after them.
    #[test]
    fn the_first_workspaces() {
        let home = Home::new();
        home.keeping(
            true,
            &[
                ("home", &["agentplot/flume", "example/crew"]),
                ("work", &["agentplot/eddy"]),
            ],
        );

        let (outcome, lines) = home.keep();

        let (mine, work) = (home.workspace("home"), home.workspace("work"));
        assert_eq!(outcome, Outcome::Kept);
        assert_eq!(
            json(&mine),
            json!({
                "folders": [{"path": "agentplot/flume"}, {"path": "example/crew"}],
                "settings": {},
            })
        );
        assert_eq!(members(&json(&mine)), ["folders", "settings"]);
        assert_eq!(
            json(&work),
            json!({"folders": [{"path": "agentplot/eddy"}], "settings": {}})
        );
        assert_eq!(
            workspaces_under(&home.path().join("Code")),
            [mine.clone(), work.clone()],
            "no owner's folder holds a workspace"
        );
        assert_eq!(
            lines,
            [
                written(&mine, "agentplot/flume, example/crew"),
                written(&work, "agentplot/eddy"),
            ]
        );
    }

    /// drive-workspaces' "No workspace asked for": a keep writes none.
    #[test]
    fn no_workspace_asked_for() {
        let home = Home::new();
        home.keeping(false, &[("home", &[])]);

        let (outcome, lines) = home.pass(false);

        assert_eq!(outcome, Outcome::Kept);
        assert_eq!(workspaces_under(home.path()), [] as [PathBuf; 0]);
        assert_eq!(lines, [] as [String; 0]);
    }

    /// A kept repository with no view: its folder is in the workspace all
    /// the same.
    #[test]
    fn a_kept_repository_with_no_view() {
        let home = Home::new();
        home.keeping(true, &asking(&["agentplot/flume", "agentplot/empty"]));

        let (outcome, lines) = home.keep();

        let file = home.workspace("home");
        assert_eq!(outcome, Outcome::Kept);
        assert!(!home.path().join("Code/agentplot/empty").exists());
        assert_eq!(
            json(&file)["folders"],
            json!([{"path": "agentplot/flume"}, {"path": "agentplot/empty"}])
        );
        assert_eq!(lines, [written(&file, "agentplot/flume, agentplot/empty")]);
    }

    /// A drive keeping none: a keep, at its end, writes the drive's
    /// workspace with no folders.
    #[test]
    fn a_drive_keeping_none() {
        let home = Home::new();
        home.keeping(true, &[("garden", &[])]);

        let (outcome, lines) = home.pass(false);

        let file = home.workspace("garden");
        assert_eq!(outcome, Outcome::Kept);
        assert_eq!(json(&file), json!({"folders": [], "settings": {}}));
        assert_eq!(lines, [written(&file, "no folders")]);
    }

    /// A new root: the drive's workspace is made afresh at the new root,
    /// and the one at the old root is left as it was.
    #[test]
    fn a_new_root() {
        let home = Home::new();
        home.keeping(true, &asking(&["agentplot/flume"]));
        home.keep_under("Code");
        let old = home.workspace("home");
        let before = fs::read(&old).expect("the old root's workspace");

        let (outcome, lines) = home.keep_under("src");

        let new = home.path().join("src/home.code-workspace");
        assert_eq!(outcome, Outcome::Kept);
        assert_eq!(
            json(&new),
            json!({"folders": [{"path": "agentplot/flume"}], "settings": {}})
        );
        assert_eq!(fs::read(&old).expect("the old root's workspace"), before);
        assert_eq!(lines, [written(&new, "agentplot/flume")]);
    }

    /// The person's settings kept: the folders are set, and every other
    /// member of the workspace stays as it was, in its order.
    #[test]
    fn the_users_settings_kept() {
        let home = Home::new();
        home.keeping(true, &asking(&["agentplot/flume"]));
        home.keep();
        let file = home.workspace("home");
        fs::write(
            &file,
            "{\n\
             \t\"folders\": [\n\
             \t\t{\n\
             \t\t\t\"path\": \"agentplot/flume\"\n\
             \t\t}\n\
             \t],\n\
             \t\"settings\": {\n\
             \t\t\"editor.tabSize\": 2\n\
             \t},\n\
             \t\"extensions\": {\n\
             \t\t\"recommendations\": [\"rust-lang.rust-analyzer\"]\n\
             \t}\n\
             }\n",
        )
        .expect("the person's settings");
        home.keeping(true, &asking(&["agentplot/flume", "agentplot/eddy"]));

        let (outcome, lines) = home.keep();

        let value = json(&file);
        assert_eq!(outcome, Outcome::Kept);
        assert_eq!(members(&value), ["folders", "settings", "extensions"]);
        assert_eq!(
            value,
            json!({
                "folders": [{"path": "agentplot/flume"}, {"path": "agentplot/eddy"}],
                "settings": {"editor.tabSize": 2},
                "extensions": {"recommendations": ["rust-lang.rust-analyzer"]},
            })
        );
        assert_eq!(lines, [written(&file, "agentplot/flume, agentplot/eddy")]);
    }

    /// Folders edited by hand: set back at the next keep.
    #[test]
    fn folders_edited_by_hand() {
        let home = Home::new();
        home.keeping(true, &asking(&["agentplot/flume", "agentplot/eddy"]));
        home.keep();
        let file = home.workspace("home");
        let mut edited = json(&file);
        edited["folders"] = json!([{"path": "agentplot/eddy"}]);
        fs::write(
            &file,
            serde_json::to_string_pretty(&edited).expect("the edit"),
        )
        .expect("the folders edited");

        let (outcome, lines) = home.keep();

        assert_eq!(outcome, Outcome::Kept);
        assert_eq!(lines, [written(&file, "agentplot/flume, agentplot/eddy")]);
        assert_eq!(
            json(&file),
            json!({
                "folders": [{"path": "agentplot/flume"}, {"path": "agentplot/eddy"}],
                "settings": {},
            })
        );
    }

    /// A quiet keep leaves the workspaces: each file is neither written
    /// nor said.
    #[test]
    fn a_quiet_pass_leaves_the_workspaces() {
        let home = Home::new();
        home.keeping(
            true,
            &[("home", &["agentplot/flume"]), ("work", &["example/crew"])],
        );
        home.keep();
        let files = [home.workspace("home"), home.workspace("work")];
        let before: Vec<(Vec<u8>, u64)> = files
            .iter()
            .map(|file| {
                let ino = fs::metadata(file).expect("the workspace").ino();
                (fs::read(file).expect("the workspace"), ino)
            })
            .collect();

        let (outcome, lines) = home.keep();

        assert_eq!(outcome, Outcome::Kept);
        assert_eq!(lines, [] as [String; 0]);
        for (file, (bytes, ino)) in files.iter().zip(before) {
            assert_eq!(fs::read(file).expect("the workspace"), bytes);
            assert_eq!(
                fs::metadata(file).expect("the workspace").ino(),
                ino,
                "{} was written",
                file.display()
            );
        }
    }

    /// A comment in the workspace: the file is left as it is and named at
    /// every keep, its words never quoted.
    #[test]
    fn a_comment_in_the_workspace() {
        let home = Home::new();
        home.keeping(true, &asking(&["agentplot/flume"]));
        home.keep();
        let file = home.workspace("home");
        let mine = "{\n\
                    \t// mine\n\
                    \t\"folders\": [\n\
                    \t\t{\n\
                    \t\t\t\"path\": \"agentplot/flume\"\n\
                    \t\t}\n\
                    \t]\n\
                    }\n";
        fs::write(&file, mine).expect("a comment of the person's");
        home.keeping(true, &asking(&["agentplot/flume", "agentplot/eddy"]));

        let (outcome, lines) = home.keep();

        assert_eq!(outcome, Outcome::Kept);
        assert_eq!(fs::read_to_string(&file).expect("the workspace"), mine);
        assert_eq!(lines.len(), 1, "{lines:#?}");
        let prefix = format!("{}it is not JSON flume host reads: ", left(&file));
        assert!(lines[0].starts_with(&prefix), "{lines:#?}");
        assert!(!lines[0].contains("mine"), "{lines:#?}");

        let (outcome, again) = home.keep();

        assert_eq!(outcome, Outcome::Kept);
        assert_eq!(again, lines, "named at every keep");
        assert_eq!(fs::read_to_string(&file).expect("the workspace"), mine);
    }

    /// A link at the workspace's path: the link and its target are left
    /// as they are, and named.
    #[test]
    fn a_link_at_the_workspaces_path() {
        let home = Home::new();
        let elsewhere = home.path().join("elsewhere/mine.code-workspace");
        let theirs = "{\"folders\": [{\"path\": \"..\"}]}\n";
        fs::create_dir_all(elsewhere.parent().expect("its folder")).expect("a folder elsewhere");
        fs::write(&elsewhere, theirs).expect("a workspace elsewhere");
        let file = home.workspace("home");
        fs::create_dir_all(file.parent().expect("the root")).expect("the root");
        std::os::unix::fs::symlink(&elsewhere, &file).expect("a link at the workspace's path");
        home.keeping(true, &asking(&["agentplot/flume"]));

        let (outcome, lines) = home.keep();

        assert_eq!(outcome, Outcome::Kept);
        assert_eq!(lines, [format!("{}it is a link", left(&file))]);
        assert!(fs::symlink_metadata(&file)
            .expect("the link")
            .file_type()
            .is_symlink());
        assert_eq!(fs::read_link(&file).expect("the link"), elsewhere);
        assert_eq!(fs::read_to_string(&elsewhere).expect("its target"), theirs);
    }

    /// A workspace that cannot be written: no file can be made at the
    /// root, so the file is named and the keep fails, the file as it was
    /// and no partial file left.
    #[test]
    fn a_workspace_that_cannot_be_written() {
        let home = Home::new();
        home.keeping(true, &asking(&["agentplot/flume"]));
        home.keep();
        let file = home.workspace("home");
        let edited = "{\"folders\": [], \"settings\": {}}\n";
        fs::write(&file, edited).expect("the folders edited");
        let root = file.parent().expect("the root");
        let _mode = Mode::set(root, 0o555);

        let (outcome, lines) = home.keep();

        assert_eq!(outcome, Outcome::Failed);
        assert_eq!(lines.len(), 1, "{lines:#?}");
        let prefix = format!("workspace not written at {}: ", file.display());
        assert!(lines[0].starts_with(&prefix), "{lines:#?}");
        assert_eq!(fs::read_to_string(&file).expect("the workspace"), edited);
        let held: Vec<String> = fs::read_dir(root)
            .expect("the root")
            .map(|entry| {
                entry
                    .expect("an entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        assert_eq!(held, ["home.code-workspace"]);
    }

    /// drive-workspaces' "A file that does not read": a keep asked for the
    /// workspaces while one account's `host.toml` does not read names the
    /// file and sets no workspace, and once the file reads, the next keep
    /// sets it.
    #[test]
    fn an_unread_host_toml_holds_back() {
        let home = Home::new();
        home.keeping(true, &[("home", &[])]);
        home.write_account("other", "format = \n");
        let unread = home.accounts().join("other/host.toml");

        let (outcome, lines) = home.pass(false);

        assert_eq!(outcome, Outcome::Kept);
        assert_eq!(lines.len(), 1, "{lines:#?}");
        let named = format!(
            "{} does not read, so no view is let go and no workspace kept: ",
            unread.display()
        );
        assert!(lines[0].starts_with(&named), "{lines:#?}");
        assert_eq!(workspaces_under(home.path()), [] as [PathBuf; 0]);

        fs::remove_file(&unread).expect("the file removed");
        let (outcome, lines) = home.pass(false);

        assert_eq!(outcome, Outcome::Kept);
        assert_eq!(lines, [written(&home.workspace("home"), "no folders")]);
    }

    /// main-checkouts' "A stopped keep": a keep that is stopped writes no
    /// workspace.
    #[test]
    fn a_stopped_pass_writes_no_workspace() {
        let home = Home::new();
        home.keeping(true, &asking(&["agentplot/flume"]));

        let (_, lines) = home.pass(true);

        assert_eq!(lines, [] as [String; 0]);
        assert_eq!(workspaces_under(home.path()), [] as [PathBuf; 0]);
    }

    /// The departed drives' workspaces taken, as a keep's end takes them,
    /// of the drives' words `words`, those the clones a keep found
    /// recorded, `recorded`, and those `standing` their keeping recorded.
    fn take(
        home: &Home,
        words: &[&str],
        recorded: &[&str],
        standing: &[&str],
    ) -> (Outcome, Vec<String>) {
        let standing: BTreeSet<String> = standing.iter().map(|drive| drive.to_string()).collect();
        let mut lines = Vec::new();
        let outcome = take_departed(
            &home.path().join("Code"),
            words,
            recorded,
            &standing,
            &mut |line| lines.push(line),
        );
        (outcome, lines)
    }

    /// The line a keep says when it removes the workspace `file` of the
    /// departed drive `drive`.
    fn taken(file: &Path, drive: &str) -> String {
        format!(
            "workspace removed at {}: its drive {drive} has left host.toml",
            file.display()
        )
    }

    /// drive-workspaces' "Not asked for": a workspace of the person's own
    /// is left as it was, and the departed drive's workspace goes.
    #[test]
    fn a_workspace_of_the_persons_own() {
        let home = Home::new();
        home.keeping(true, &asking(&["agentplot/flume"]));
        home.keep();
        let notes = home.workspace("notes");
        let theirs = "{\"folders\": [{\"path\": \"agentplot/flume\"}], \"settings\": {}}\n";
        fs::write(&notes, theirs).expect("a workspace of the person's");

        let (outcome, lines) = take(&home, &[], &["home"], &[]);

        assert_eq!(outcome, Outcome::Kept);
        assert_eq!(lines, [taken(&home.workspace("home"), "home")]);
        assert!(!home.workspace("home").exists(), "the workspace is left");
        assert_eq!(fs::read_to_string(&notes).expect("the person's"), theirs);
    }

    /// A departed drive's workspace flume host cannot read: left as it is
    /// and named, its words never quoted.
    #[test]
    fn a_departed_drives_workspace_flume_host_cannot_read() {
        let home = Home::new();
        let file = home.workspace("home");
        fs::create_dir_all(file.parent().expect("the root")).expect("the root");
        let mine = "{\n\t// mine\n\t\"folders\": []\n}\n";
        fs::write(&file, mine).expect("a comment of the person's");

        let (outcome, lines) = take(&home, &[], &["home"], &[]);

        assert_eq!(outcome, Outcome::Kept);
        assert_eq!(lines.len(), 1, "{lines:#?}");
        let prefix = format!("{}it is not JSON flume host reads: ", left(&file));
        assert!(lines[0].starts_with(&prefix), "{lines:#?}");
        assert!(!lines[0].contains("mine"), "{lines:#?}");
        assert_eq!(fs::read_to_string(&file).expect("the workspace"), mine);
    }

    /// drive-workspaces' "A repository moved to another drive": the
    /// drive's one repository is kept by another drive, so its clone,
    /// found recording the departed drive, records the other once kept,
    /// and the departed drive's workspace goes.
    #[test]
    fn its_repositories_moved() {
        let home = Home::new();
        home.keeping(true, &asking(&["agentplot/flume"]));
        home.keep();
        home.keeping(true, &[("work", &["agentplot/flume"])]);

        let (kept, written_lines) = home.keep();
        let (outcome, lines) = take(&home, &["work"], &["home"], &["work"]);

        let work = home.workspace("work");
        assert_eq!((kept, outcome), (Outcome::Kept, Outcome::Kept));
        assert_eq!(written_lines, [written(&work, "agentplot/flume")]);
        assert_eq!(lines, [taken(&home.workspace("home"), "home")]);
        assert!(!home.workspace("home").exists(), "the workspace is left");
        assert_eq!(
            json(&work),
            json!({"folders": [{"path": "agentplot/flume"}], "settings": {}})
        );
    }
}
