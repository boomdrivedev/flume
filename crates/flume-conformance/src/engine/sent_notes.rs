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
