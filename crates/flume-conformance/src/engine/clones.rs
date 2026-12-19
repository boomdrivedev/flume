//! The host's clone of a repository as the core reads it for a caller:
//! the folder the host gives for the address, the copies the host's
//! fetcher keeps of that folder with their age at the host's clock, and
//! when the newest answered fetch of any of its remotes began; a
//! repository the host keeps no clone of read as an answer with none of
//! them, and every read made with no call to a remote
//! (flume-hosts-clone-is-the-hosts-one-clone-of-a-repository,
//! a-rule-two-tools-apply-has-one-owner,
//! a-host-fetches-only-for-an-act-even-under-load).

use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Answer, CloneStatus, CopiesStatus, CopyStatus};
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "clones: the clone of acme/atlas gives its folder, its copies of origin and mirror with their ages and origin's began as its last fetch; never fetched, it gives no last fetch and the refusal; its copies unread, it gives no last fetch and why",
            cites: &["60", "61"],
            run: the_clone_gives_its_folder_and_its_last_fetch,
        },
        Scenario {
            name: "clones: a repository the host keeps no clone of reads as an answer with no folder, no last fetch and no copies, exit 0, its fetcher asked nothing",
            cites: &["60", "61"],
            run: a_repository_with_no_clone_reads_as_none,
        },
        Scenario {
            name: "clones: a hundred reads of the clone of acme/atlas ask the fetcher for its copies a hundred times, and for no head and no record of a default branch",
            cites: &["60", "61"],
            run: a_read_of_the_clone_asks_no_head,
        },
    ]
}

const ATLAS: &str = "acme/atlas";
const FOLDER: &str = "/clones/acme/atlas";
const ORIGIN_BEGAN: &str = "2026-12-12T10:00:00Z";
const MIRROR_BEGAN: &str = "2026-12-12T09:00:00Z";

/// The clone of `repository` as a fresh engine reads it, as the next
/// command asks it.
fn clone_of(world: &World, repository: &str) -> Result<CloneStatus, String> {
    match world.engine().clone_of(repository) {
        Answer::CloneRead(clone) => Ok(clone),
        other => Err(format!("the clone of {repository} answered {other:?}")),
    }
}

fn copy(remote: &str, began: Option<&str>, ended: Option<&str>) -> RemoteCopy {
    RemoteCopy {
        remote: remote.into(),
        began: began.map(str::to_string),
        ended: ended.map(str::to_string),
        refused: None,
    }
}

/// A world whose host keeps the clone of acme/atlas at `/clones/acme/atlas`,
/// whose fetcher's copies of that folder give `origin` begun at
/// `2026-12-12T10:00:00Z` and `mirror` an hour before, and whose clock
/// stands 180 seconds after `origin`'s fetch began.
fn atlas_fetched_from_two_remotes() -> Result<World, String> {
    let world = World::new();
    world.host.set_clone(ATLAS, Some(FOLDER));
    world.fetcher.set_copies(
        FOLDER,
        CopiesRead::Read {
            copies: vec![
                copy("origin", Some(ORIGIN_BEGAN), Some("2026-12-12T10:00:02Z")),
                copy("mirror", Some(MIRROR_BEGAN), Some("2026-12-12T09:00:01Z")),
            ],
        },
    );
    let began = rfc3339_read(ORIGIN_BEGAN).ok_or("origin's began is not RFC 3339")?;
    let now = world.host.now();
    ensure!(now <= began, "the fake clock {now} stands after {began}");
    world.host.advance(began + 180 - now);
    Ok(world)
}

fn the_clone_gives_its_folder_and_its_last_fetch(_: &()) -> Outcome {
    let world = atlas_fetched_from_two_remotes()?;
    let clone = clone_of(&world, ATLAS)?;
    ensure_eq!(
        clone,
        CloneStatus {
            repository: ATLAS.into(),
            folder: Some(FOLDER.into()),
            fetched: Some(ORIGIN_BEGAN.into()),
            copies: Some(CopiesStatus::Read(vec![
                CopyStatus {
                    remote: "origin".into(),
                    began: Some(ORIGIN_BEGAN.into()),
                    ended: Some("2026-12-12T10:00:02Z".into()),
                    refused: None,
                    age: Some(180),
                },
                CopyStatus {
                    remote: "mirror".into(),
                    began: Some(MIRROR_BEGAN.into()),
                    ended: Some("2026-12-12T09:00:01Z".into()),
                    refused: None,
                    age: Some(3_780),
                },
            ])),
        },
        "the clone fetched from two remotes"
    );
    ensure_eq!(
        serde_json::to_value(Answer::CloneRead(clone)).map_err(|error| error.to_string())?,
        serde_json::json!({"clone": {
            "repository": ATLAS,
            "folder": FOLDER,
            "fetched": ORIGIN_BEGAN,
            "copies": {"read": [
                {
                    "remote": "origin",
                    "began": ORIGIN_BEGAN,
                    "ended": "2026-12-12T10:00:02Z",
                    "refused": null,
                    "age": 180,
                },
                {
                    "remote": "mirror",
                    "began": MIRROR_BEGAN,
                    "ended": "2026-12-12T09:00:01Z",
                    "refused": null,
                    "age": 3_780,
                },
            ]},
        }}),
        "the clone's JSON"
    );

    world.fetcher.set_copies(
        FOLDER,
        CopiesRead::Read {
            copies: vec![RemoteCopy {
                refused: Some("could not read from remote".into()),
                ..copy("origin", None, None)
            }],
        },
    );
    ensure_eq!(
        clone_of(&world, ATLAS)?,
        CloneStatus {
            repository: ATLAS.into(),
            folder: Some(FOLDER.into()),
            fetched: None,
            copies: Some(CopiesStatus::Read(vec![CopyStatus {
                remote: "origin".into(),
                began: None,
                ended: None,
                refused: Some("could not read from remote".into()),
                age: None,
            }])),
        },
        "the clone never fetched"
    );

    world.fetcher.set_copies(
        FOLDER,
        CopiesRead::CouldNotRead {
            reason: "the fetcher's record could not be read".into(),
        },
    );
    ensure_eq!(
        clone_of(&world, ATLAS)?,
        CloneStatus {
            repository: ATLAS.into(),
            folder: Some(FOLDER.into()),
            fetched: None,
            copies: Some(CopiesStatus::CouldNotRead(
                "the fetcher's record could not be read".into()
            )),
        },
        "the clone whose copies could not be read"
    );
    Ok(())
}

fn a_repository_with_no_clone_reads_as_none(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_clone(ATLAS, Some(FOLDER));
    let answer = world.engine().clone_of("acme/gone");
    ensure_eq!(answer.exit(), 0, "the exit of the read of no clone");
    ensure_eq!(
        answer,
        Answer::CloneRead(CloneStatus {
            repository: "acme/gone".into(),
            folder: None,
            fetched: None,
            copies: None,
        }),
        "the clone of a repository the host keeps none of"
    );
    ensure_eq!(
        answer.to_json(),
        r#"{"clone":{"repository":"acme/gone","folder":null,"fetched":null,"copies":null}}"#,
        "the JSON of no clone, each field written"
    );
    ensure_eq!(
        world.fetcher.log.calls(),
        Vec::<String>::new(),
        "the fetcher's asks"
    );
    Ok(())
}

fn a_read_of_the_clone_asks_no_head(_: &()) -> Outcome {
    let world = atlas_fetched_from_two_remotes()?;
    for _ in 0..100 {
        let clone = clone_of(&world, ATLAS)?;
        ensure_eq!(
            clone.fetched.as_deref(),
            Some(ORIGIN_BEGAN),
            "each read's last fetch"
        );
    }
    let calls = world.fetcher.log.calls();
    ensure_eq!(calls.len(), 100, format!("the fetcher's asks: {calls:?}"));
    ensure!(
        calls.iter().all(|call| *call == format!("copies {FOLDER}")),
        "an ask other than the copies of {FOLDER}: {calls:?}"
    );
    ensure_eq!(world.fetcher.log.count("head"), 0, "heads asked");
    ensure_eq!(
        world.fetcher.log.count("record_default_branch"),
        0,
        "records of a default branch asked"
    );
    Ok(())
}
