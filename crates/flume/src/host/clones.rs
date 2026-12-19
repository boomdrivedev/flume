//! The host's one clone of each repository, under the root of clones that
//! the managed layer of the host's configuration names, `[host] clones`:
//! the bare repository `<root>/<owner>/<name>/<name>.git`, and the folder
//! `<root>/<owner>/<name>` that holds it, the bare-container layout that
//! flume's place profile reads. flume finds an offer's repository here
//! alone, by the offer's `owner/name`, makes no folder of its own and
//! clones nothing
//! (flume-hosts-clone-is-the-hosts-one-clone-of-a-repository,
//! flume-host-finds-an-offers-repository-under-the-clone-root-its-configuration-names).
//! The keeper of the main checkouts finds each clone under the root by its
//! folders, [`each`], to let go of the checkout of a repository that no
//! drive keeps any more.

use super::checkouts::drives::Address;
use std::path::{Path, PathBuf};

/// The bare repository of the host's clone of `repository`,
/// `<owner>/<name>`, under `root`: `<root>/<owner>/<name>/<name>.git`.
/// None for an address that is not one owner and one name, or whose
/// owner or name is `.` or `..`, so no address reaches outside the root.
pub fn location(root: &Path, repository: &str) -> Option<PathBuf> {
    let (owner, name) = repository.split_once('/')?;
    let part = |part: &str| !part.is_empty() && part != "." && part != ".." && !part.contains('/');
    if !part(owner) || !part(name) {
        return None;
    }
    Some(root.join(owner).join(name).join(format!("{name}.git")))
}

/// The folder of the host's clone of `repository` under `root`,
/// `<root>/<owner>/<name>`, where a bare repository stands at its
/// [`location`]; none where none does.
pub fn clone_of(root: &Path, repository: &str) -> Option<PathBuf> {
    let bare = location(root, repository)?;
    if !is_bare(&bare) {
        return None;
    }
    bare.parent().map(Path::to_path_buf)
}

/// A clone under the root, as [`each`] finds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// Its address, `<owner>/<name>`, from its folders' names.
    pub address: Address,
    /// Its bare repository, `<root>/<owner>/<name>/<name>.git`.
    pub bare: PathBuf,
}

/// Each clone under `root`: each folder `<owner>/<name>` that holds a bare
/// repository at `<name>.git`, with its address from its folders, in the
/// order of their names. A folder holding none, a file, a link and a name
/// that is no address are passed over; none where the root is not there;
/// why where it, or an owner's folder, cannot be read
/// (flume-hosts-clone-is-the-hosts-one-clone-of-a-repository).
pub fn each(root: &Path) -> std::io::Result<Vec<Found>> {
    let mut found = vec![];
    for owner in folders(root)? {
        for container in folders(&owner)? {
            let names = |path: &Path| {
                path.file_name()
                    .map(|name| name.to_string_lossy().into_owned())
            };
            let (Some(owner), Some(name)) = (names(&owner), names(&container)) else {
                continue;
            };
            let Some(address) = Address::parse(&format!("{owner}/{name}")) else {
                continue;
            };
            let bare = container.join(format!("{name}.git"));
            if is_bare(&bare) {
                found.push(Found { address, bare });
            }
        }
    }
    Ok(found)
}

/// The folders in `dir`, by name, a link not followed; none where `dir`
/// is not there.
fn folders(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
        Err(error) => return Err(error),
    };
    let mut folders = vec![];
    for entry in entries {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            folders.push(entry.path());
        }
    }
    folders.sort();
    Ok(folders)
}

/// Whether a bare repository stands at `path`: its `HEAD` a file, and its
/// `objects` and `refs` folders, as git lays a bare repository out.
fn is_bare(path: &Path) -> bool {
    path.join("HEAD").is_file() && path.join("objects").is_dir() && path.join("refs").is_dir()
}

#[cfg(test)]
mod tests {
    use super::super::{config::HostConfig, RealHost};
    use flume_seams::Host;
    use std::path::Path;

    /// A bare repository's layout at `path`, as git lays it out.
    fn bare_at(path: &Path) {
        std::fs::create_dir_all(path.join("objects")).expect("objects");
        std::fs::create_dir_all(path.join("refs/heads")).expect("refs");
        std::fs::write(path.join("HEAD"), "ref: refs/heads/main\n").expect("HEAD");
    }

    /// launch-offers' "The clone under the root the configuration names":
    /// the host gives the folder that holds a bare repository at
    /// `<root>/<owner>/<name>/<name>.git`, none for a plain folder there
    /// or nothing, and none once no root is named
    /// (flume-hosts-clone-is-the-hosts-one-clone-of-a-repository).
    #[test]
    fn the_hosts_clone_of_a_repository_is_under_its_clone_root() {
        let scratch = std::env::temp_dir().join(format!("flume-clones-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&scratch);
        let root = scratch.join("repositories");
        bare_at(&root.join("acme/atlas/atlas.git"));
        std::fs::create_dir_all(root.join("acme/other/other.git")).expect("a plain folder");
        let state = scratch.join("state");
        let named = HostConfig {
            clones: Some(root.to_string_lossy().into_owned()),
            ..HostConfig::default()
        };
        let host = RealHost::new(&state, named, None);
        assert_eq!(
            host.clone_of("acme/atlas"),
            Some(root.join("acme/atlas").to_string_lossy().into_owned())
        );
        assert_eq!(host.clone_of("acme/other"), None);
        assert_eq!(host.clone_of("acme/gone"), None);
        assert_eq!(host.clone_of("acme/.."), None);
        assert_eq!(
            super::location(&root, "acme/atlas"),
            Some(root.join("acme/atlas/atlas.git"))
        );

        let unnamed = RealHost::new(&state, HostConfig::default(), None);
        assert_eq!(unnamed.clone_of("acme/atlas"), None);
        let _ = std::fs::remove_dir_all(&scratch);
    }

    /// main-checkouts' "A dropped repository's checkout goes once it holds
    /// nothing": each clone under the root, `<owner>/<name>` holding a bare
    /// repository at `<name>.git`, with its address from its folders, in
    /// the order of their names; a plain folder, a folder holding another
    /// name's repository, a stray file and a link are passed over, and no
    /// root holds none (flume-hosts-clone-is-the-hosts-one-clone-of-a-repository).
    #[test]
    fn each_clone_under_the_root() {
        let scratch = std::env::temp_dir().join(format!("flume-each-clone-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&scratch);
        let root = scratch.join("repositories");
        bare_at(&root.join("acme/zeta/zeta.git"));
        bare_at(&root.join("Example/Atlas/Atlas.git"));
        bare_at(&root.join("acme/other/another.git"));
        std::fs::create_dir_all(root.join("acme/plain")).expect("a plain folder");
        std::fs::write(root.join("acme/stray"), "").expect("a stray file");
        std::fs::write(root.join("stray"), "").expect("a stray file at the root");
        std::os::unix::fs::symlink(root.join("acme/zeta"), root.join("acme/link")).expect("a link");

        let found = super::each(&root).expect("the clones");

        let listed: Vec<(String, std::path::PathBuf)> = found
            .into_iter()
            .map(|found| (found.address.to_string(), found.bare))
            .collect();
        assert_eq!(
            listed,
            [
                (
                    "Example/Atlas".to_string(),
                    root.join("Example/Atlas/Atlas.git")
                ),
                ("acme/zeta".to_string(), root.join("acme/zeta/zeta.git")),
            ]
        );
        assert_eq!(super::each(&scratch.join("none")).expect("none"), []);
        let _ = std::fs::remove_dir_all(&scratch);
    }
}
