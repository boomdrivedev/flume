//! flume host's read of each launch and end past a reader's own position
//! in a drive's store, `flume launches`, over the fakes
//! (a-reader-keeps-its-own-position): a read twice, which gives each
//! launch and end with the store's number and records nothing; another
//! writer's launch, and the host's own once it settles; nothing past the
//! number; the drive a read names; and a store that cannot be read.

use super::selected::{DELIVERY, STAGE_STARTED};
use super::settling::deliver_fix;
use super::world::{launch, launched, World};
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Answer, LaunchOrEnd, LaunchRead};
use flume_fakes::Plan;
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "launches: read_twice: a fix A launched, its code delivered for ops and dropped, a read after 0 gives A's launch with its branch and base, then its end dropped with no commit, each with the fake store's number, no run and no delivery among them, and the end's number as its last; once a fix B is launched, a read after that last gives B's launch alone, its number as its last; the store took no commit for either read",
            cites: &["43", "102"],
            run: read_twice,
        },
        Scenario {
            name: "launches: another_writers_launch_and_the_hosts_own_before_it_settles: the store of local takes another host's launch, then holds its settling while a fix is launched; a read after 0 gives the other host's launch alone, and once the store settles, it and then the fix's launch, numbered after it",
            cites: &["43", "102"],
            run: another_writers_launch_and_the_hosts_own_before_it_settles,
        },
        Scenario {
            name: "launches: nothing_past_the_number: a read after the last number of a read that gave every launch and end of the store gives none, and its last number is the number given",
            cites: &["43", "102"],
            run: nothing_past_the_number,
        },
        Scenario {
            name: "launches: two_drives: on a host that serves local and an attached drive whose store holds a fix's launch, a read naming no drive is refused naming --drive and each drive, and one naming the attached drive gives the fix's launch and names that drive",
            cites: &["43", "102"],
            run: two_drives,
        },
        Scenario {
            name: "launches: a_store_that_cannot_be_read: a read of the store of local, which holds a fix's launch and cannot be read, is refused naming why, and the store took no commit",
            cites: &["43", "102"],
            run: a_store_that_cannot_be_read,
        },
    ]
}

/// A fix named `name` launched for `recipients` into the store of `drive`,
/// or of the host's own where none, and settled, its code stage begun.
fn fix(
    world: &World,
    name: &str,
    recipients: &[&str],
    drive: Option<&str>,
) -> Result<PlaceId, String> {
    let mut given = launch("fix", name, Some("mend it"));
    given.recipients = recipients.iter().map(|name| name.to_string()).collect();
    given.drive = drive.map(str::to_string);
    launched(&world.engine.launch(&given))?;
    let id = World::id("fix", name);
    world.settle(&id);
    Ok(id)
}

/// The launches and ends a read gave, and its last number; why where the
/// read answered otherwise.
fn read(answer: &Answer) -> Result<(Vec<LaunchRead>, u64), String> {
    match answer {
        Answer::Launches { launches, last, .. } => Ok((launches.clone(), *last)),
        other => Err(format!("the read answered {other:?}")),
    }
}

/// Each launch and end read, as its number and its facts in words: `<kind>
/// launched <branch> from <base>`, or `ended <outcome>, commit <commit>`.
fn words(read: &[LaunchRead]) -> Vec<(u64, String)> {
    read.iter()
        .map(|item| {
            let words = match &item.facts {
                LaunchOrEnd::Launch(launch) => format!(
                    "{} launched {} from {}",
                    launch.kind, launch.branch, launch.base
                ),
                LaunchOrEnd::End(end) => format!("ended {}, commit {:?}", end.outcome, end.commit),
            };
            (item.number, words)
        })
        .collect()
}

/// The number the store gave the launch of the branch `branch`.
fn launch_number(store: &[(u64, Event)], branch: &str) -> Result<u64, String> {
    store
        .iter()
        .find(|(_, event)| event.launch().is_some_and(|launch| launch.branch == branch))
        .map(|(number, _)| *number)
        .ok_or(format!("the store holds no launch of {branch}"))
}

/// The kind's identity that a fix's launch gives.
fn fix_kind(world: &World, branch: &str) -> Result<String, String> {
    world
        .drive
        .numbered()
        .into_iter()
        .find_map(|(_, event)| event.launch().filter(|launch| launch.branch == branch))
        .map(|launch| launch.kind)
        .ok_or(format!("the store holds no launch of {branch}"))
}

/// drive-stores' "Read twice": the read gives each launch and end past the
/// number with the store's number, of the launch and end events alone, and
/// the last number for the reader to save; it records nothing
/// (a-reader-keeps-its-own-position).
fn read_twice(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![Plan::Hold]);
    let a = fix(&world, "a", &["ops"], None)?;
    deliver_fix(&world, &a);
    world.settle(&a);
    let dropped = world.engine.drop_place(&a, false);
    ensure!(
        matches!(&dropped, Answer::Acted { act: Act::Drop, .. }),
        "the drop answered {dropped:?}"
    );
    let numbered = world.drive.numbered();
    for name in [STAGE_STARTED, DELIVERY] {
        ensure!(
            numbered.iter().any(|(_, event)| event.name() == name),
            "the store holds no {name}"
        );
    }
    let launched_at = launch_number(&numbered, "fix/a")?;
    let ended_at = numbered
        .iter()
        .find(|(_, event)| event.end().is_some())
        .map(|(number, _)| *number)
        .ok_or("the store holds no end")?;
    let kind = fix_kind(&world, "fix/a")?;
    let commits = world.drive.commits().len();
    let (first, last) = read(&world.engine().launches(None, 0))?;
    ensure_eq!(
        world.drive.commits().len(),
        commits,
        "the commits of a read"
    );
    ensure_eq!(
        words(&first),
        vec![
            (launched_at, format!("{kind} launched fix/a from main")),
            (ended_at, "ended dropped, commit None".to_string()),
        ],
        "the first read"
    );
    ensure_eq!(
        first[0].place,
        first[1].place,
        "the place of the launch and of the end"
    );
    ensure_eq!(last, ended_at, "the first read's last number");
    fix(&world, "b", &[], None)?;
    let b = launch_number(&world.drive.numbered(), "fix/b")?;
    let commits = world.drive.commits().len();
    let (second, again) = read(&world.engine().launches(None, last))?;
    ensure_eq!(
        world.drive.commits().len(),
        commits,
        "the commits of a read"
    );
    ensure_eq!(
        words(&second),
        vec![(b, format!("{kind} launched fix/b from main"))],
        "the second read"
    );
    ensure_eq!(again, b, "the second read's last number");
    Ok(())
}

/// drive-stores' "Another writer's launch, and the host's own before it
/// settles": the read gives every writer's launches in the store's settled
/// order, and none of the host's own until it settles, so a position never
/// passes an event that a rebase puts before it
/// (a-reader-keeps-its-own-position).
fn another_writers_launch_and_the_hosts_own_before_it_settles(_: &()) -> Outcome {
    let world = World::new();
    let theirs = PlaceFacts::launched(
        "4bf92f3577b34da6a3ce929d0e0e4736",
        None,
        LaunchFacts {
            name: "theirs".into(),
            kind: "flume/fix@2".into(),
            repository: Some("madswan/atlas".into()),
            branch: "fix/theirs".into(),
            base: "main".into(),
            launched_at: "2026-12-12T09:15:00Z".into(),
            stream: Some(DEFAULT_STREAM.into()),
            priority: Some(0),
            launch_id: None,
            elaboration: None,
        },
    );
    let launch = theirs.launched_event().ok_or("no launch")?;
    world.drive.commit_as_another_host(&[launch]);
    let their_number = launch_number(&world.drive.numbered(), "fix/theirs")?;
    world.drive.hold_settling();
    fix(&world, "own", &[], None)?;
    let (first, _) = read(&world.engine().launches(None, 0))?;
    ensure_eq!(
        words(&first),
        vec![(
            their_number,
            "flume/fix@2 launched fix/theirs from main".to_string()
        )],
        "the read while the host's own launch waits to settle"
    );
    world.drive.settle();
    let own = launch_number(&world.drive.numbered(), "fix/own")?;
    ensure!(
        own > their_number,
        "the host's launch {own} before the other host's {their_number}"
    );
    let kind = fix_kind(&world, "fix/own")?;
    let (second, last) = read(&world.engine().launches(None, 0))?;
    ensure_eq!(
        words(&second),
        vec![
            (
                their_number,
                "flume/fix@2 launched fix/theirs from main".to_string()
            ),
            (own, format!("{kind} launched fix/own from main")),
        ],
        "the read once the store settled"
    );
    ensure_eq!(last, own, "the last number once the store settled");
    Ok(())
}

/// drive-stores' "Nothing past the number": a read past the last launch or
/// end gives none, and the number given as its last.
fn nothing_past_the_number(_: &()) -> Outcome {
    let world = World::new();
    fix(&world, "a", &[], None)?;
    let (every, last) = read(&world.engine().launches(None, 0))?;
    ensure_eq!(every.len(), 1, "the launches and ends of the store");
    let (none, again) = read(&world.engine().launches(None, last))?;
    ensure_eq!(
        (none, again),
        (vec![], last),
        "the read past the last number"
    );
    Ok(())
}

/// drive-stores' "Two drives": with no drive named, a host that serves two
/// is refused naming `--drive` and each drive, and a read naming one reads
/// its store and names it (a-reader-keeps-its-own-position).
fn two_drives(_: &()) -> Outcome {
    const EAST: &str = "drv-east";
    let world = World::new();
    world.host.set_attached_drives(&[EAST]);
    let east = world.drives.open(EAST);
    fix(&world, "east", &[], Some(EAST))?;
    let launched_at = launch_number(&east.numbered(), "fix/east")?;
    let refused = world.engine().launches(None, 0);
    let why = refused
        .refusal()
        .ok_or(format!("the read naming no drive answered {refused:?}"))?;
    ensure!(
        why.contains("--drive") && why.contains("local") && why.contains(EAST),
        "the refusal: {why}"
    );
    let answer = world.engine().launches(Some(EAST), 0);
    let Answer::Launches {
        drive, launches, ..
    } = &answer
    else {
        return Err(format!("the read of {EAST} answered {answer:?}"));
    };
    ensure_eq!(drive.as_str(), EAST, "the drive read");
    ensure_eq!(
        launches.iter().map(|read| read.number).collect::<Vec<_>>(),
        vec![launched_at],
        "the launches of the attached drive"
    );
    ensure!(
        matches!(&launches[0].facts, LaunchOrEnd::Launch(launch) if launch.branch == "fix/east"),
        "the read: {launches:?}"
    );
    Ok(())
}

/// drive-stores' "A store that cannot be read": the read is refused naming
/// why, writing nothing.
fn a_store_that_cannot_be_read(_: &()) -> Outcome {
    let world = World::new();
    fix(&world, "a", &[], None)?;
    world.drive.unreadable(Some("the store's folder is gone"));
    let commits = world.drive.commits().len();
    let refused = world.engine().launches(None, 0);
    let why = refused
        .refusal()
        .ok_or(format!("the read answered {refused:?}"))?;
    ensure!(
        why.contains("the store's folder is gone") && why.contains("local"),
        "the refusal: {why}"
    );
    ensure_eq!(
        world.drive.commits().len(),
        commits,
        "the commits of a read"
    );
    Ok(())
}
