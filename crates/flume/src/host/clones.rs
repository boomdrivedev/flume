//! The host's one clone of each repository, under the root of clones that
//! the managed layer of the host's configuration names, `[host] clones`:
//! the bare repository `<root>/<owner>/<name>/<name>.git`, and the folder
//! `<root>/<owner>/<name>` that holds it, the bare-container layout that
//! flume's place profile reads. flume finds an offer's repository here
//! alone, by the offer's `owner/name`, makes no folder of its own and
//! clones nothing
//! (flume-hosts-clone-is-the-hosts-one-clone-of-a-repository,
//! flume-host-finds-an-offers-repository-under-the-clone-root-its-configuration-names).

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
}
