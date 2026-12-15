//! Kept branches: a branch that a place's tidy keeps, because it holds a
//! change its base lacks, recorded on the host by its repository and
//! branch with the place's kind and name, and its record gone with a tidy
//! that removes the branch
//! (one-live-place-for-each-repository-kind-and-name).

use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Answer, Tidied};
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "kept branches: A kept branch recorded",
            cites: &["67"],
            run: a_kept_branch_recorded,
        },
        Scenario {
            name: "kept branches: A removed branch takes its record with it",
            cites: &["67"],
            run: a_removed_branch_takes_its_record_with_it,
        },
    ]
}

/// The key of the record of the branch `branch` of the world's repository.
fn key(branch: &str) -> HostKey {
    HostKey::Kept {
        repository: REPOSITORY.into(),
        branch: branch.into(),
    }
}

/// The record of the branch `branch` of the world's repository, as the
/// host's store holds it.
fn record(world: &World, branch: &str) -> Option<KeptBranch> {
    match world.store.host_document(&key(branch))? {
        HostDocument::Kept(kept) => Some(kept),
        _ => None,
    }
}

/// What the drop of the place `id` tidied.
fn dropped(world: &World, id: &PlaceId) -> Result<Tidied, String> {
    match world.engine.drop_place(id, true) {
        Answer::Acted {
            tidy: Some(tidy), ..
        } => Ok(tidy),
        other => Err(format!("the drop answered {other:?}")),
    }
}

/// A launch of the fix named `name` with its stage held, so it never
/// delivers or lands.
fn held_fix(name: &str) -> Launch {
    Launch {
        hold: vec!["code".into()],
        ..launch("fix", name, Some("x"))
    }
}

/// A fix named `name` launched with its stage held, a commit made on its
/// branch, and the fix dropped and tidied, its branch kept: the place and
/// the branch's head.
fn kept(world: &World, name: &str) -> Result<(PlaceId, Revision), String> {
    let id = World::id("fix", name);
    launched(&world.engine.launch(&held_fix(name)))?;
    world.settle(&id);
    let branch = format!("fix/{name}");
    let head = world.commit(&branch, &["fixed.rs"]);
    let tidy = dropped(world, &id)?;
    ensure_eq!(tidy.removed, vec![id.clone()], "the places removed");
    ensure_eq!(
        tidy.branches_kept
            .iter()
            .map(|kept| (kept.branch.clone(), kept.commits.clone()))
            .collect::<Vec<_>>(),
        vec![(branch, vec![head.clone()])],
        format!(
            "the branches kept, {:?} {:?}",
            world.host.logged.calls(),
            world.place.log.calls()
        )
    );
    Ok((id, head))
}

/// tidying's "A kept branch recorded".
fn a_kept_branch_recorded(_: &()) -> Outcome {
    let world = World::new();
    world.host.advance(60);
    let (id, head) = kept(&world, "one")?;
    ensure_eq!(
        record(&world, "fix/one"),
        Some(KeptBranch {
            kind: "fix".into(),
            name: "one".into(),
            place: id,
            head,
            kept_at: world.host.now(),
        }),
        "the record of fix/one"
    );
    ensure!(
        world.git.branch_exists(REPOSITORY, "fix/one"),
        "the kept branch was removed"
    );
    Ok(())
}

/// tidying's "A removed branch takes its record with it": a record stands
/// for `fix/one`, whose branch a person removed by hand; a fix of the name
/// cuts the branch again, and goes with its base holding each change of
/// it, and the tidy that removes the branch removes the record.
fn a_removed_branch_takes_its_record_with_it(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = kept(&world, "one")?;
    ensure!(record(&world, "fix/one").is_some(), "no record of fix/one");
    world.git.delete_branch(REPOSITORY, "fix/one");
    launched(&world.engine.launch(&held_fix("one")))?;
    world.settle(&id);
    let tidy = dropped(&world, &id)?;
    ensure_eq!(tidy.removed, vec![id.clone()], "the places removed");
    ensure!(tidy.branches_kept.is_empty(), "branches kept: {tidy:?}");
    ensure!(
        !world.git.branch_exists(REPOSITORY, "fix/one"),
        "the branch stands"
    );
    ensure_eq!(record(&world, "fix/one"), None, "the record of fix/one");
    Ok(())
}
