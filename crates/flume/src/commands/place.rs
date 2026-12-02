//! The repository a command runs in and the place it names (section 9;
//! design 16): the repository is the directory holding a bare repository
//! and its worktrees, or the main worktree, found from the directory the
//! command runs in or `--repository`; a place is named by its location or
//! by `<kind>--<name>` of that repository, at the location the one place
//! profile makes it at (C.1; record 0027). git is no tool a profile
//! chooses, so nothing here names one (core.1).

use crate::git::Git;
use crate::host::config;
use crate::profiles::place::git_worktree;
use flume_seams::PlaceId;
use std::path::{Path, PathBuf};

/// The repository the command runs in: `given`'s, or the working
/// directory's. From inside any of its worktrees, a place's included, it
/// is the main worktree, or the directory beside the bare repository
/// they share.
pub fn repository(given: Option<&Path>) -> Result<String, String> {
    let directory = match given {
        Some(path) => absolute(path)?,
        None => crate::host::caller_folder()
            .map_err(|error| format!("the working directory cannot be read: {error}"))?,
    };
    let directory = directory
        .canonicalize()
        .map_err(|error| format!("{}: {error}", directory.display()))?;
    let git = Git::at(&directory.to_string_lossy());
    if git.path() != directory {
        // The directory holds the bare repository its worktrees share.
        return Ok(directory.to_string_lossy().into_owned());
    }
    let common = git
        .text(&["rev-parse", "--path-format=absolute", "--git-common-dir"])
        .map_err(|_| {
            format!(
                "{} is in no repository, and holds none beside its worktrees",
                directory.display()
            )
        })?;
    let common = PathBuf::from(common.trim());
    let common = common.canonicalize().unwrap_or(common);
    // The repository's own git directory, or the bare one its worktrees
    // share: either way the repository is the directory above it.
    let holder = common.parent();
    holder
        .map(|holder| holder.to_string_lossy().into_owned())
        .ok_or_else(|| format!("{} has no directory above it", common.display()))
}

/// The working copy the command runs in, `given` or the working
/// directory, by the directory at its top: the one whose
/// `.config/flume.lock` `flume kinds lock` writes (155).
pub fn working_copy(given: Option<&Path>) -> Result<String, String> {
    let directory = match given {
        Some(path) => absolute(path)?,
        None => crate::host::caller_folder()
            .map_err(|error| format!("the working directory cannot be read: {error}"))?,
    };
    Git::at(&directory.to_string_lossy())
        .text(&["rev-parse", "--show-toplevel"])
        .map(|top| top.trim().to_string())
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
/// holds one at `<repository>/places/<kind>--<name>`, it is that one,
/// made before record 0027 inside a clone's main worktree or beside a
/// bare repository's worktrees, which is read and tidied where it
/// stands; `held` says whether flume's store holds a place at a location.
pub fn place(
    named: &str,
    repository_given: Option<&Path>,
    held: &dyn Fn(&PlaceId) -> bool,
) -> Result<PlaceId, String> {
    let (place, inside) = candidates(named, repository_given)?;
    Ok(resolved(place, inside, held))
}

/// The places `named` may name, as [`place`] reads them, before flume's
/// store is read: the location the place profile makes, and the one at
/// `<repository>/places/<kind>--<name>` where it differs, which a command
/// sends flume host for it to choose between by its store.
pub fn candidates(
    named: &str,
    repository_given: Option<&Path>,
) -> Result<(PlaceId, Option<PlaceId>), String> {
    if named.contains('/') {
        let path = absolute(Path::new(named))?;
        let place = PlaceId::new(settled(&path).to_string_lossy().into_owned());
        return Ok((place, None));
    }
    let repository = repository(repository_given)?;
    let own = config::flume_data().ok();
    let place = PlaceId::new(git_worktree::location(&repository, named, own.as_deref())?);
    let inside = PlaceId::new(format!("{repository}/places/{named}"));
    Ok(if place == inside {
        (place, None)
    } else {
        (place, Some(inside))
    })
}

/// Of the place `place` and the one at its repository's `places` folder
/// `inside`, the one flume's store holds a place at, as `held` reads it:
/// `inside` only where the store holds none at `place` and one there.
pub fn resolved(
    place: PlaceId,
    inside: Option<PlaceId>,
    held: &dyn Fn(&PlaceId) -> bool,
) -> PlaceId {
    match inside {
        Some(inside) if !held(&place) && held(&inside) => inside,
        _ => place,
    }
}

/// The base a launch naming none is cut from: the repository's default
/// branch, the remote's where it has one and its own only where it has
/// none (2, 20).
pub fn default_base(repository: &str) -> Result<String, String> {
    Git::at(repository).default_branch().map_err(|reason| {
        format!("the launch names no base, and {repository} names no default branch: {reason}")
    })
}

/// `path` from the working directory where it is relative.
fn absolute(path: &Path) -> Result<PathBuf, String> {
    if path.is_absolute() {
        return Ok(path.to_path_buf());
    }
    crate::host::caller_folder()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flume_host_chooses_the_place_its_store_holds() {
        // A command sends both places a name may name, and flume host
        // takes the one inside the repository only where its store holds
        // none at the place profile's location and one there
        // (each-command-of-flume-asks-flume-host).
        let place = PlaceId::new("/data/flume/places/abc/change--one");
        let inside = PlaceId::new("/repository/places/change--one");
        let at =
            |held: &'static [&'static str]| move |place: &PlaceId| held.contains(&place.0.as_str());
        assert_eq!(
            resolved(place.clone(), Some(inside.clone()), &at(&[])),
            place,
            "where the store holds neither"
        );
        assert_eq!(
            resolved(
                place.clone(),
                Some(inside.clone()),
                &at(&["/repository/places/change--one"])
            ),
            inside,
            "where the store holds the one inside alone"
        );
        assert_eq!(
            resolved(
                place.clone(),
                Some(inside.clone()),
                &at(&[
                    "/repository/places/change--one",
                    "/data/flume/places/abc/change--one"
                ])
            ),
            place,
            "where the store holds both"
        );
        assert_eq!(
            resolved(place.clone(), None, &at(&[])),
            place,
            "a location named whole"
        );
    }
}
