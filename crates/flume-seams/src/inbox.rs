//! The host's inbox: it keeps a drive's follows that stand as the drive's
//! sources, so that each follow of another drive's releases is a source of
//! the drive's settings on the host that runs the drive's sources, and a
//! follow that ends leaves them (a-drive-follows-releases-by-one-choice-and-one-yes,
//! its step 3). It is the host's seam, as the fetcher is, and no
//! repository's: the host's configuration names its profile, and flume
//! host's edge calls it; the core holds none
//! (each-seam-is-bound-by-naming-one-profile-and-none-is-guessed).

use serde::{Deserialize, Serialize};

/// One repository that a follow reads, by its `<owner>/<name>`, with each
/// package the follow reads of it, in the order the cloud gives them.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FollowedRepository {
    /// The repository, `<owner>/<name>`.
    pub name: String,
    /// Each package the follow reads of the repository, by its Package
    /// URL, in order.
    pub packages: Vec<String>,
}

/// One follow of another drive's releases that stands: its id, the
/// channel it follows, and each repository it reads, in order.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Follow {
    /// The follow's id, as the following drive gives it.
    pub id: String,
    /// The channel of the followed drive's releases.
    pub channel: String,
    /// Each repository the follow reads, in order; none where it reads
    /// none.
    pub repositories: Vec<FollowedRepository>,
}

/// What the inbox did with a drive's follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kept {
    /// The drive's settings were recorded anew.
    Recorded,
    /// The drive's settings already named the set, and nothing was
    /// recorded.
    Alike,
}

/// The host's inbox, bound once for the host by the profile its
/// configuration names, never guessed and never a repository's
/// (each-seam-is-bound-by-naming-one-profile-and-none-is-guessed).
pub trait Inbox: Send + Sync {
    /// Makes the drive's sources name each of `follows`, the drive's whole
    /// set that stands, and no other follow, recording the drive's
    /// settings only where they differ: `Recorded` where it recorded them
    /// anew, `Alike` where they already named the set, and a refusal in
    /// the inbox's words, having recorded nothing, otherwise.
    fn keep_follows(&self, drive: &str, follows: &[Follow]) -> Result<Kept, String>;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// seam-contracts' "A follow carried whole": a follow serializes and
    /// reads back equal, its repositories and their packages in order.
    #[test]
    fn a_follow_is_carried_whole() {
        let follow = Follow {
            id: "4f1c2a9e-8b3d-4c5e-9a7f-1b2c3d4e5f60".into(),
            channel: "stable".into(),
            repositories: vec![
                FollowedRepository {
                    name: "madswan/web".into(),
                    packages: vec!["pkg:github/madswan/web".into()],
                },
                FollowedRepository {
                    name: "madswan/api".into(),
                    packages: vec![
                        "pkg:github/madswan/api".into(),
                        "pkg:github/madswan/api-client".into(),
                    ],
                },
            ],
        };
        let text = serde_json::to_string(&follow).expect("a follow serializes");
        let read: Follow = serde_json::from_str(&text).expect("a follow reads back");
        assert_eq!(read, follow);
        assert_eq!(read.repositories[0].name, "madswan/web");
        assert_eq!(
            read.repositories[1].packages[1],
            "pkg:github/madswan/api-client"
        );
        for kept in [Kept::Recorded, Kept::Alike] {
            let text = serde_json::to_string(&kept).expect("an answer serializes");
            assert_eq!(
                serde_json::from_str::<Kept>(&text).expect("it reads back"),
                kept
            );
        }
    }
}
