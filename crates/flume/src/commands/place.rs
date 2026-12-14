//! The repository a command runs in and the place it names. The repository
//! is the directory holding a bare repository and its worktrees, or the
//! main worktree, found from the directory the command runs in or
//! `--repository`. A place is named by its location or by `<kind>--<name>`
//! of that repository, at the location the one place profile makes it at
//! (a-place-is-a-git-worktree-under-flumes-own-data-directory). git is no
//! tool a profile chooses, so nothing here names one
//! (code-outside-a-profile-names-no-tool). Each is read in flume's own
//! process, with no git process (flumes-reads-start-no-git-process); the
//! record of a default branch the copy lacks alone runs git, through the
//! command's child call
//! (each-process-a-tool-starts-goes-through-weir-residents-child-call).

use crate::git::Reader;
use crate::host::config;
use crate::host::history::GitHistory;
use crate::profiles::place::git_worktree;
use crate::profiles::store::state_dir::StateDir;
use flume_seams::{Fetcher, History, PlaceId, Store};
use std::path::{Path, PathBuf};

/// The repository the command runs in: `given`'s, or the working
/// directory's. From inside any of its worktrees, a place's included, it
/// is the main worktree, or the directory beside the bare repository
/// they share.
pub fn repository(given: Option<&Path>) -> Result<String, String> {
    let directory = match given {
        Some(path) => absolute(path)?,
        None => std::env::current_dir()
            .map_err(|error| format!("the working directory cannot be read: {error}"))?,
    };
    let directory = directory
        .canonicalize()
        .map_err(|error| format!("{}: {error}", directory.display()))?;
    let reader = Reader::at(&directory.to_string_lossy());
    if reader.path() != directory {
        // The directory holds the bare repository its worktrees share.
        return Ok(directory.to_string_lossy().into_owned());
    }
    let common = reader.common_dir().map_err(|_| {
        format!(
            "{} is in no repository, and holds none beside its worktrees",
            directory.display()
        )
    })?;
    let common = PathBuf::from(common);
    // The repository's own git directory, or the bare one its worktrees
    // share: either way the repository is the directory above it.
    let holder = common.parent();
    holder
        .map(|holder| holder.to_string_lossy().into_owned())
        .ok_or_else(|| format!("{} has no directory above it", common.display()))
}

/// The working copy the command runs in, `given` or the working
/// directory, by the directory at its top: the one whose
/// `.config/flume.lock` `flume kinds lock` writes.
pub fn working_copy(given: Option<&Path>) -> Result<String, String> {
    let directory = match given {
        Some(path) => absolute(path)?,
        None => std::env::current_dir()
            .map_err(|error| format!("the working directory cannot be read: {error}"))?,
    };
    Reader::at(&directory.to_string_lossy())
        .top()
        .map_err(|reason| {
            format!(
                "{} is in no working copy, whose lock flume kinds lock writes; --host writes the host's: {reason}",
                directory.display()
            )
        })
}

/// The place `named` names: a location where it holds a `/`, else
/// `<kind>--<name>` of the repository `repository` finds, where the place
/// profile makes it. Where the host's store holds no place there and
/// holds one at `<repository>/places/<kind>--<name>`, it is that one: a
/// place made inside a clone's main worktree or beside a bare repository's
/// worktrees, before places were made under flume's own data directory,
/// which is read and tidied where it stands.
pub fn place(named: &str, repository_given: Option<&Path>) -> Result<PlaceId, String> {
    if named.contains('/') {
        let path = absolute(Path::new(named))?;
        return Ok(PlaceId::new(settled(&path).to_string_lossy().into_owned()));
    }
    let repository = repository(repository_given)?;
    let own = config::flume_data().ok();
    let place = PlaceId::new(git_worktree::location(&repository, named, own.as_deref())?);
    let inside = PlaceId::new(format!("{repository}/places/{named}"));
    if place != inside && !held(&place) && held(&inside) {
        return Ok(inside);
    }
    Ok(place)
}

/// Whether the host's store holds a place at `place`.
fn held(place: &PlaceId) -> bool {
    StateDir::of_host().is_ok_and(|store| store.read(place).is_some())
}

/// The base a launch naming none is cut from: the repository's default
/// branch as the host's copy names it, the remote's where it has one and
/// its own only where it has none; where the copy names none, recorded by
/// one ask of the host's fetcher, so the core's own read finds it with no
/// call, then read as an offer's decision reads it, the branch the copy
/// names where the record set none; refused only in the fetcher's words or
/// where the copy names no branch at all
/// (flume-reads-each-acts-base-through-the-fetcher-its-host-names).
pub fn default_base(repository: &str, fetcher: &dyn Fetcher) -> Result<String, String> {
    let history = GitHistory::new();
    let refused = |reason: String| {
        format!("the launch names no base, and {repository} names no default branch: {reason}")
    };
    if let Ok(branch) = history.default_branch(repository) {
        return Ok(branch);
    }
    fetcher.record_default_branch(repository).map_err(refused)?;
    history
        .default_branch(repository)
        .or_else(|reason| {
            history
                .named_branch(repository)
                .ok_or_else(|| format!("{reason}, and it holds no branch"))
        })
        .map_err(refused)
}

/// `path` from the working directory where it is relative.
fn absolute(path: &Path) -> Result<PathBuf, String> {
    if path.is_absolute() {
        return Ok(path.to_path_buf());
    }
    std::env::current_dir()
        .map(|directory| directory.join(path))
        .map_err(|error| format!("the working directory cannot be read: {error}"))
}

/// `path` with every link resolved as far as it exists, so a location is
/// named the one way a launch named it.
fn settled(path: &Path) -> PathBuf {
    if let Ok(path) = path.canonicalize() {
        return path;
    }
    match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) => settled(parent).join(name),
        _ => path.to_path_buf(),
    }
}
