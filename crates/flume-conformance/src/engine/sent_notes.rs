//! The notes the person sent on what a place proposed, which launch its
//! kind again in a new place
//! (flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work). A
//! launch that names a claims origin keeps it on the host after its place
//! is tidied, and each watch keeps the origin of each place held before.
//! The statement's clause list holds no clause of this decision's own, so
//! each scenario cites its kin's: 2 for a launch and the origin it keeps,
//! 225 for the watch.

use super::account_pools::stream_on;
use super::proposing_stages::study;
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_fakes::FakeClaimStore;
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "sent notes: An origin kept after the tidy: study--cache launched in acme on main in the stream east at priority 3 with the recipient ops, the fake claim store naming its origin elaboration:acme/study--cache, and the place later dropped and tidied, the drive's notes hold the origin with the claims profile, the repository's folder, the place, study, cache, main, east, 3 and ops",
            cites: &["2"],
            run: an_origin_kept_after_the_tidy,
        },
        Scenario {
            name: "sent notes: A later place of the same origin: a second study--cache launched after the first was tidied, on the base trial, the fake claim store naming the same origin, and the drive's notes hold the origin once, with the second place and trial",
            cites: &["2"],
            run: a_later_place_of_the_same_origin,
        },
        Scenario {
            name: "sent notes: A kind that proposes nothing: a kind none of whose stages proposes is launched, and the drive's notes hold nothing for it, and the fake claim store records no call",
            cites: &["2"],
            run: a_kind_that_proposes_nothing,
        },
        Scenario {
            name: "sent notes: A place launched before: a held place study--cache names the origin elaboration:acme/study--cache, its drive's notes hold no entry for it, and a caller keeping watch settles twice, and after the first settle the drive's notes hold the origin with that place, and the second settle writes no entry",
            cites: &["225"],
            run: a_place_launched_before,
        },
        Scenario {
            name: "sent notes: One read at each watch: the drive local's notes keep elaboration:acme/study--cache through the fake claim store, and a caller keeping watch settles twice, and the fake claim store records two reads of the sends on local, the first after 0",
            cites: &["225"],
            run: one_read_at_each_watch,
        },
        Scenario {
            name: "sent notes: A drive that keeps no origin: the host serves local and drv-a, and only local's notes keep an origin, and a watch's settle reads the sends on local alone",
            cites: &["225"],
            run: a_drive_that_keeps_no_origin,
        },
        Scenario {
            name: "sent notes: A drive the host no longer serves: drv-b's notes keep an origin, and no attachment and no held place of the host names drv-b any more, and a watch's settle reads nothing on drv-b",
            cites: &["225"],
            run: a_drive_the_host_no_longer_serves,
        },
        Scenario {
            name: "sent notes: One drive cannot be read: the fake claim store cannot read the sends of drv-a with the words \"the store cannot be opened\", and gives a send on local that notes a version of a kept origin, and drv-a's position is unchanged and status gives those words for it, and local's send launches its place at the same settle",
            cites: &["225"],
            run: one_drive_cannot_be_read,
        },
        Scenario {
            name: "sent notes: Notes on two origins and on none: ada's send in entry 3712 holds two notes on elaboration:acme/study--cache, one on elaboration:acme/study--wire, one on elaboration:beta/plan--x, which the notes do not keep, and one on a version of no origin, and the read gives 3720 as the last entry, and one place is launched for study--cache with its two notes, one for study--wire with its note, nothing for the others, and the position is 3720",
            cites: &["203"],
            run: notes_on_two_origins_and_on_none,
        },
        Scenario {
            name: "sent notes: A send flume launches nothing for: a send holds notes only on origins the drive's notes do not keep, and nothing is launched, and the position moves to the read's last entry",
            cites: &["203"],
            run: a_send_flume_launches_nothing_for,
        },
        Scenario {
            name: "sent notes: Two sends: one read gives ada's sends in entries 3712 and 3800, each noting elaboration:acme/study--cache, and two places are launched, one for each send",
            cites: &["203"],
            run: two_sends,
        },
    ]
}

/// The origin the fake claim store names for the place `study--cache`.
pub const ORIGIN: &str = "elaboration:acme/study--cache";

/// The world's repository binding the fake claim store and declaring
/// `study`, its conclude proposing narrative and decision, and the host
/// declaring the stream `east`.
fn studying(world: &World) {
    world.bind_claims();
    world
        .kinds
        .set_kinds(REPOSITORY, vec![study(&["narrative", "decision"])]);
    stream_on(world, "east", None, 0);
}

/// The launch of `study--<name>` on `base`, in `east` at priority 3 with
/// the recipient `ops`.
fn study_launch(name: &str, base: &str) -> Launch {
    Launch {
        base: base.into(),
        stream: Some("east".into()),
        priority: 3,
        recipients: vec!["ops".into()],
        ..launch("study", name, Some("weigh it"))
    }
}

/// `study--<name>` launched on `base` as [`study_launch`] gives it.
fn launched_study(world: &World, name: &str, base: &str) -> Result<PlaceId, String> {
    launched(&world.engine.launch(&study_launch(name, base)))?;
    Ok(World::id("study", name))
}

/// The notes of the drive `drive` as the host holds them, none read as
/// empty.
pub fn notes_of(world: &World, drive: &str) -> DriveNotes {
    match world.store.host_document(&HostKey::Notes {
        drive: drive.into(),
    }) {
        Some(HostDocument::Notes(notes)) => notes,
        _ => DriveNotes::default(),
    }
}

/// Drops the place `id` and settles it until it is tidied.
fn dropped_and_tidied(world: &World, id: &PlaceId) -> Outcome {
    if let Some(reason) = world.engine.drop_place(id, true).refusal() {
        return Err(format!("the drop was refused: {reason}"));
    }
    world.settle(id);
    ensure!(
        world
            .held(id)
            .is_none_or(|held| matches!(held.phase, Phase::Tidied { .. })),
        "the place {id} was not tidied: {:?}",
        world.held(id).map(|held| held.phase)
    );
    Ok(())
}

/// The origin `ORIGIN` as the drive `local`'s notes keep it, with what
/// launching its kind again needs: the place `id` on `base`, of `study` in
/// `east` at priority 3 with the recipient `ops`.
fn kept_as(world: &World, id: &PlaceId, name: &str, base: &str) -> Outcome {
    let notes = notes_of(world, "local");
    ensure_eq!(
        notes.origins.keys().collect::<Vec<_>>(),
        vec![ORIGIN],
        "the origins kept"
    );
    let kept = &notes.origins[ORIGIN];
    ensure_eq!(
        *kept,
        OriginKept {
            profile: "claims".into(),
            repository: REPOSITORY.into(),
            place: id.clone(),
            source: REPO_SOURCE.into(),
            kind: "study".into(),
            declaration: None,
            name: name.into(),
            stem: name.into(),
            base: base.into(),
            stream: "east".into(),
            priority: 3,
            recipients: vec!["ops".into()],
            intent: None,
            launched_at: kept.launched_at,
        },
        "the origin kept: its profile, repository, place, kind's source and name, declaration, name, stem, base, stream, priority, recipients and intent"
    );
    Ok(())
}

fn an_origin_kept_after_the_tidy(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    let id = launched_study(&world, "cache", "main")?;
    ensure_eq!(
        world.held(&id).and_then(|held| held.place.claims_origin),
        Some(ORIGIN.to_string()),
        "the place's origin"
    );
    dropped_and_tidied(&world, &id)?;
    kept_as(&world, &id, "cache", "main")
}

fn a_later_place_of_the_same_origin(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    let first = launched_study(&world, "cache", "main")?;
    dropped_and_tidied(&world, &first)?;
    world.commit("trial", &["trial.md"]);
    world.host.advance(60);
    let second = launched_study(&world, "cache", "trial")?;
    ensure_eq!(
        world.held(&second).map(|held| held.place.base),
        Some("trial".to_string()),
        "the second place's base"
    );
    kept_as(&world, &second, "cache", "trial")
}

fn a_kind_that_proposes_nothing(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    world.kinds.set_kinds(
        REPOSITORY,
        vec![kind(
            "patch",
            false,
            vec![stage("code", Some(Deliverable::Commits), "{{brief}}")],
        )],
    );
    launched(
        &world
            .engine
            .launch(&launch("patch", "cache", Some("mend it"))),
    )?;
    ensure_eq!(
        world.store.host_document(&HostKey::Notes {
            drive: "local".into()
        }),
        None,
        "the drive's notes"
    );
    ensure!(
        world.claim_store.log.calls().is_empty(),
        "the fake claim store was asked: {:?}",
        world.claim_store.log.calls()
    );
    Ok(())
}

/// A caller's watch settles the host once, with the bound of a minute.
pub fn watch(world: &World) -> Outcome {
    match world.engine().settle_every(60) {
        flume_core::Answer::Settled { .. } => Ok(()),
        other => Err(format!("the watch's settle answered {other:?}")),
    }
}

fn a_place_launched_before(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    let id = launched_study(&world, "cache", "main")?;
    let key = HostKey::Notes {
        drive: "local".into(),
    };
    let version = world
        .store
        .read_host(&key)
        .map(|read| read.version)
        .ok_or("the launch kept no notes")?;
    ensure_eq!(
        world.store.write_host(&key, Some(version), None),
        Written::Written {
            version: version + 1
        },
        "the drive's notes removed, as a host before this change holds none"
    );
    world.host.advance(60);
    watch(&world)?;
    kept_as(&world, &id, "cache", "main")?;
    let first = notes_of(&world, "local").origins;
    world.host.advance(60);
    watch(&world)?;
    ensure_eq!(
        notes_of(&world, "local").origins,
        first,
        "the origins after the second settle"
    );
    Ok(())
}

/// ada's note `name` on paragraph `paragraph` of `<claim>@1`, a version
/// proposed under `origin` where given, with `words`.
pub fn note_on(origin: Option<&str>, claim: &str, paragraph: u64, words: &str) -> SentNote {
    FakeClaimStore::sent_note(
        &format!("{claim}-{paragraph}"),
        claim,
        "1",
        paragraph,
        words,
        "ada",
        None,
        origin,
    )
}

/// ada's send in `entry` of `notes`, at the entry's number of seconds.
pub fn send_of(entry: u64, notes: Vec<SentNote>) -> NotesSent {
    FakeClaimStore::sent("ada", entry, entry, notes)
}

/// The fake claim store answers `ORIGIN`'s round ended accepted by ada in
/// entry 12, closing `a@1` and `b@1`.
pub fn accepted(world: &World) {
    world.claim_store.answer(
        ORIGIN,
        FakeClaimStore::accepted("ada", 12, world.host.now(), &["a@1", "b@1"]),
    );
}

/// The drive `drive`'s notes keep `origin` of the place `name` of
/// `study`, launched in the world's repository on `main`, through the
/// fake claim store.
pub fn keep_on(world: &World, drive: &str, origin: &str, name: &str) {
    let mut notes = notes_of(world, drive);
    notes.origins.insert(
        origin.into(),
        OriginKept {
            profile: "claims".into(),
            repository: REPOSITORY.into(),
            place: World::id("study", name),
            source: REPO_SOURCE.into(),
            kind: "study".into(),
            declaration: None,
            name: name.into(),
            stem: name.into(),
            base: "main".into(),
            stream: "east".into(),
            priority: 3,
            recipients: vec!["ops".into()],
            intent: None,
            launched_at: world.host.now(),
        },
    );
    world.store.put_host(
        &HostKey::Notes {
            drive: drive.into(),
        },
        HostDocument::Notes(notes),
    );
}

fn one_read_at_each_watch(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    launched_study(&world, "cache", "main")?;
    world.claim_store.log.clear();
    for _ in 0..2 {
        world.host.advance(60);
        watch(&world)?;
    }
    ensure_eq!(
        world.claim_store.log.of("sends"),
        vec!["sends local 0", "sends local 0"],
        "the reads of the sends, each after the position the fake's empty log gave"
    );
    ensure_eq!(
        notes_of(&world, "local").reads["claims"].position,
        Some(0),
        "the position kept"
    );
    Ok(())
}

fn a_drive_that_keeps_no_origin(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    world.host.set_attached_drives(&["drv-a"]);
    launched_study(&world, "cache", "main")?;
    world.claim_store.log.clear();
    world.host.advance(60);
    watch(&world)?;
    ensure_eq!(
        world.claim_store.log.of("sends"),
        vec!["sends local 0"],
        "the reads of the sends"
    );
    Ok(())
}

fn a_drive_the_host_no_longer_serves(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    keep_on(&world, "drv-b", "elaboration:acme/study--wire", "wire");
    world.host.advance(60);
    watch(&world)?;
    ensure_eq!(
        world.claim_store.log.of("sends"),
        Vec::<String>::new(),
        "the reads of the sends"
    );
    ensure_eq!(
        notes_of(&world, "drv-b").reads,
        std::collections::BTreeMap::new(),
        "drv-b's reads"
    );
    Ok(())
}

fn one_drive_cannot_be_read(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    world.host.set_attached_drives(&["drv-a"]);
    launched_study(&world, "cache", "main")?;
    keep_on(&world, "drv-a", "elaboration:acme/study--wire", "wire");
    let position = |world: &World| {
        notes_of(world, "drv-a")
            .reads
            .get("claims")
            .and_then(|read| read.position)
    };
    let before = position(&world);
    world
        .claim_store
        .cannot_read_sends("drv-a", Some("the store cannot be opened"));
    world.claim_store.give_sends(
        "local",
        vec![send_of(
            3712,
            vec![note_on(Some(ORIGIN), "a", 2, "say why")],
        )],
        3720,
    );
    accepted(&world);
    world.host.advance(60);
    watch(&world)?;
    ensure_eq!(position(&world), before, "drv-a's position");
    ensure_eq!(
        notes_of(&world, "drv-a")
            .reads
            .get("claims")
            .and_then(|read| read.unread.clone()),
        Some("the store cannot be opened".to_string()),
        "drv-a's words"
    );
    ensure!(
        world
            .held(&World::id("study", "cache-notes-3712"))
            .is_some(),
        "local's send launched no place: {:?}",
        notes_of(&world, "local").launches
    );
    Ok(())
}

/// The places the world holds that were launched for notes, each with the
/// entry and the count of notes it answers, by its id.
fn launched_for_notes(world: &World) -> Vec<(PlaceId, u64, u64)> {
    world
        .store
        .places()
        .into_iter()
        .filter_map(|id| {
            let of = world.held(&id)?.place.notes_of?;
            Some((id, of.entry, of.notes))
        })
        .collect()
}

fn notes_on_two_origins_and_on_none(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    launched_study(&world, "cache", "main")?;
    launched_study(&world, "wire", "main")?;
    let wire = "elaboration:acme/study--wire";
    world.claim_store.give_sends(
        "local",
        vec![send_of(
            3712,
            vec![
                note_on(Some(ORIGIN), "a", 2, "say why"),
                note_on(Some(wire), "c", 1, "name the wire"),
                note_on(Some(ORIGIN), "b", 3, "say what a drive is"),
                note_on(Some("elaboration:beta/plan--x"), "x", 1, "elsewhere"),
                note_on(None, "d", 4, "of no origin"),
            ],
        )],
        3720,
    );
    accepted(&world);
    world.claim_store.answer(
        wire,
        FakeClaimStore::accepted("ada", 13, world.host.now(), &["c@1"]),
    );
    world.host.advance(60);
    watch(&world)?;
    ensure_eq!(
        launched_for_notes(&world),
        vec![
            (World::id("study", "cache-notes-3712"), 3712, 2),
            (World::id("study", "wire-notes-3712"), 3712, 1),
        ],
        "the places launched for notes, with the entry and the count of notes each answers"
    );
    let notes = notes_of(&world, "local");
    ensure_eq!(notes.reads["claims"].position, Some(3720), "the position");
    ensure_eq!(notes.launches, vec![], "the launches owed");
    Ok(())
}

fn a_send_flume_launches_nothing_for(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    launched_study(&world, "cache", "main")?;
    world.claim_store.give_sends(
        "local",
        vec![send_of(
            3712,
            vec![note_on(
                Some("elaboration:beta/plan--x"),
                "x",
                1,
                "elsewhere",
            )],
        )],
        3720,
    );
    accepted(&world);
    world.host.advance(60);
    watch(&world)?;
    ensure_eq!(
        launched_for_notes(&world),
        vec![],
        "the places launched for notes"
    );
    let notes = notes_of(&world, "local");
    ensure_eq!(
        (notes.reads["claims"].position, notes.launches),
        (Some(3720), vec![]),
        "the position and the launches owed"
    );
    Ok(())
}

fn two_sends(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    launched_study(&world, "cache", "main")?;
    world.claim_store.give_sends(
        "local",
        vec![
            send_of(3712, vec![note_on(Some(ORIGIN), "a", 2, "say why")]),
            send_of(3800, vec![note_on(Some(ORIGIN), "b", 3, "say more")]),
        ],
        3800,
    );
    accepted(&world);
    world.host.advance(60);
    watch(&world)?;
    ensure_eq!(
        launched_for_notes(&world),
        vec![
            (World::id("study", "cache-notes-3712"), 3712, 1),
            (World::id("study", "cache-notes-3800"), 3800, 1),
        ],
        "the places launched for notes"
    );
    Ok(())
}
