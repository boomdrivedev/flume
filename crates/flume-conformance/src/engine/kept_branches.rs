//! Kept branches: a branch that a place's tidy keeps, because it holds a
//! change its base lacks, recorded on the host by its repository and
//! branch with the place's kind and name, and its record gone with a tidy
//! that removes the branch; and a launch that takes the branch of its kind
//! and name up only where it names the branch's head, whoever made it, every other launch over a branch that stands refused with nothing made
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
        Scenario {
            name: "kept branches: A kept branch taken up at its head",
            cites: &["3", "9"],
            run: a_kept_branch_taken_up_at_its_head,
        },
        Scenario {
            name: "kept branches: A kept branch taken up again",
            cites: &["3", "67"],
            run: a_kept_branch_taken_up_again,
        },
        Scenario {
            name: "kept branches: No head named",
            cites: &["3", "70"],
            run: no_head_named,
        },
        Scenario {
            name: "kept branches: A head the branch no longer holds",
            cites: &["3", "70"],
            run: a_head_the_branch_no_longer_holds,
        },
        Scenario {
            name: "kept branches: A branch flume did not keep",
            cites: &["3", "70"],
            run: a_branch_flume_did_not_keep,
        },
        Scenario {
            name: "kept branches: A branch made by git alone",
            cites: &["3", "9"],
            run: a_branch_made_by_git_alone_taken_up_at_its_head,
        },
        Scenario {
            name: "kept branches: A kept branch of another name",
            cites: &["3", "67"],
            run: a_kept_branch_of_another_name,
        },
        Scenario {
            name: "kept branches: No branch to take up",
            cites: &["3", "70"],
            run: no_branch_to_take_up,
        },
        Scenario {
            name: "kept branches: Two take-ups of one kept branch at once",
            cites: &["3", "75"],
            run: two_take_ups_at_once,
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
pub(super) fn record(world: &World, branch: &str) -> Option<KeptBranch> {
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

/// A launch of the fix named `name`.
fn fix(name: &str) -> Launch {
    launch("fix", name, Some("x"))
}

/// A fix named `name`, whose failed readiness keeps code from its start so
/// that it delivers nothing, launched, a commit made on its branch, and the fix
/// dropped and tidied, its branch kept: the place and the branch's head.
fn kept(world: &World, name: &str) -> Result<(PlaceId, Revision), String> {
    let id = World::id("fix", name);
    world.stands_unready(REPOSITORY, "fix");
    launched(&world.engine.launch(&fix(name)))?;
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
    launched(&world.engine.launch(&fix("one")))?;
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

/// A launch of the fix named `name`, naming `head` to take up.
fn taking_up(name: &str, head: &Revision) -> Launch {
    Launch {
        take_up: Some(head.clone()),
        ..fix(name)
    }
}

/// Nothing a refused launch of the place `id` made: no held state, no
/// worktree and no make beyond the `makes` there were, the branch
/// `branch` at `head`, and its record as `before` held it.
fn nothing_made(
    world: &World,
    id: &PlaceId,
    makes: usize,
    branch: &str,
    head: &Revision,
    before: &Option<KeptBranch>,
) -> Outcome {
    ensure!(world.held(id).is_none(), "the place {id} is held");
    ensure!(!world.place.exists(&id.0), "a worktree stands at {id}");
    ensure_eq!(world.place.log.count("make"), makes, "makes");
    ensure_eq!(world.place.log.count("take_up"), 0, "take-ups");
    ensure_eq!(
        world.git.branch_head(REPOSITORY, branch),
        Some(head.clone()),
        "the branch's head"
    );
    ensure_eq!(&record(world, branch), before, "the branch's record");
    Ok(())
}

/// launching's "A kept branch taken up at its head".
fn a_kept_branch_taken_up_at_its_head(_: &()) -> Outcome {
    let world = World::new();
    let (id, head) = kept(&world, "one")?;
    world.has_wait("fix", &[]);
    let place = launched(&world.engine.launch(&Launch {
        take_up: Some(head.clone()),
        ..launch("fix", "one", Some("x"))
    }))?;
    ensure_eq!(place.branch, "fix/one", "the place's branch");
    ensure_eq!(
        world.place.log.of("take_up"),
        vec![format!("take_up {REPOSITORY} fix/one {head} {}", id.0)],
        "the take-ups"
    );
    ensure_eq!(
        world.place.log.count("make"),
        1,
        "makes, the first fix's alone"
    );
    ensure_eq!(
        world.git.branch_head(REPOSITORY, "fix/one"),
        Some(head.clone()),
        "the branch's head"
    );
    ensure!(world.place.exists(&id.0), "no worktree stands at {id}");
    ensure_eq!(record(&world, "fix/one"), None, "the record of fix/one");
    world.settle(&id);
    // The kept commit counts for no stage: it was made before the stage
    // started (a-deliverable-counts-only-when-made-since-its-stage-started).
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "the first stage"
    );
    Ok(())
}

/// launching's "A kept branch taken up again".
fn a_kept_branch_taken_up_again(_: &()) -> Outcome {
    let world = World::new();
    let (id, head) = kept(&world, "one")?;
    launched(&world.engine.launch(&taking_up("one", &head)))?;
    world.settle(&id);
    let again = world.commit("fix/one", &["again.rs"]);
    let tidy = dropped(&world, &id)?;
    ensure_eq!(tidy.removed, vec![id.clone()], "the places removed");
    ensure_eq!(tidy.branches_kept.len(), 1, "branches kept");
    ensure_eq!(
        record(&world, "fix/one").map(|kept| kept.head),
        Some(again.clone()),
        "the record's head"
    );
    let place = launched(&world.engine.launch(&taking_up("one", &again)))?;
    ensure_eq!(place.branch, "fix/one", "the place's branch");
    ensure_eq!(world.place.log.count("take_up"), 2, "take-ups");
    ensure_eq!(world.place.log.count("make"), 1, "makes");
    ensure_eq!(record(&world, "fix/one"), None, "the record of fix/one");
    Ok(())
}

/// launching's "No head named".
fn no_head_named(_: &()) -> Outcome {
    let world = World::new();
    let (id, head) = kept(&world, "one")?;
    let before = record(&world, "fix/one");
    let reason = refused(&world.engine.launch(&fix("one")))?;
    ensure!(
        reason.contains("fix/one") && reason.contains(&head.0),
        "the refusal names not the branch and its head: {reason}"
    );
    nothing_made(&world, &id, 1, "fix/one", &head, &before)
}

/// launching's "A head the branch no longer holds".
fn a_head_the_branch_no_longer_holds(_: &()) -> Outcome {
    let world = World::new();
    let (id, first) = kept(&world, "one")?;
    let before = record(&world, "fix/one");
    let now = world.commit("fix/one", &["later.rs"]);
    let reason = refused(&world.engine.launch(&taking_up("one", &first)))?;
    ensure!(
        reason.contains("fix/one") && reason.contains(&format!("stands at {now}")),
        "the refusal names not the branch and the head it stands at: {reason}"
    );
    nothing_made(&world, &id, 1, "fix/one", &now, &before)
}

/// launching's "A branch flume did not keep".
fn a_branch_flume_did_not_keep(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    let main = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    world.git.set_branch(REPOSITORY, "fix/one", &main);
    let head = world.commit("fix/one", &["by-hand.rs"]);
    let reason = refused(&world.engine.launch(&fix("one")))?;
    ensure!(
        reason.contains("fix/one") && reason.contains(&format!("stands at {head}")),
        "the refusal names not the branch and its head: {reason}"
    );
    nothing_made(&world, &id, 0, "fix/one", &head, &None)?;
    let reason = refused(&world.engine.launch(&taking_up("one", &main)))?;
    ensure!(
        reason.contains("fix/one") && reason.contains(&format!("stands at {head}")),
        "the refusal names not the branch and the head it stands at: {reason}"
    );
    nothing_made(&world, &id, 0, "fix/one", &head, &None)
}

/// launching's "A branch made by git alone".
fn a_branch_made_by_git_alone_taken_up_at_its_head(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    let main = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    world.git.set_branch(REPOSITORY, "fix/one", &main);
    let head = world.commit("fix/one", &["by-hand.rs"]);
    let place = launched(&world.engine.launch(&taking_up("one", &head)))?;
    ensure_eq!(place.branch, "fix/one", "the place's branch");
    ensure_eq!(
        world.place.log.of("take_up"),
        vec![format!("take_up {REPOSITORY} fix/one {head} {}", id.0)],
        "the take-ups"
    );
    ensure_eq!(world.place.log.count("make"), 0, "makes");
    ensure!(world.place.exists(&id.0), "no worktree stands at {id}");
    ensure_eq!(
        world.git.branch_head(REPOSITORY, "fix/one"),
        Some(head),
        "the branch's head"
    );
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "the first stage"
    );
    Ok(())
}

/// A branch whose record names another kind: refused with no head named,
/// and taken up at its head, its record gone with it.
fn a_kept_branch_of_another_name(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    let main = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    world.git.set_branch(REPOSITORY, "fix/one", &main);
    let head = world.commit("fix/one", &["chore.rs"]);
    let chore = KeptBranch {
        kind: "chore".into(),
        name: "one".into(),
        place: World::id("chore", "one"),
        head: head.clone(),
        kept_at: world.host.now(),
    };
    world
        .store
        .put_host(&key("fix/one"), HostDocument::Kept(chore.clone()));
    let reason = refused(&world.engine.launch(&fix("one")))?;
    ensure!(
        reason.contains("fix/one") && reason.contains(&head.0),
        "the refusal names not the branch and its head: {reason}"
    );
    nothing_made(&world, &id, 0, "fix/one", &head, &Some(chore))?;
    launched(&world.engine.launch(&taking_up("one", &head)))?;
    ensure!(world.place.exists(&id.0), "no worktree stands at {id}");
    ensure_eq!(record(&world, "fix/one"), None, "the record of fix/one");
    Ok(())
}

/// launching's "No branch to take up".
fn no_branch_to_take_up(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    let head = Revision::new("5598233e9f0c2b3a5598233e9f0c2b3a5598233e");
    let reason = refused(&world.engine.launch(&taking_up("one", &head)))?;
    ensure!(
        reason.contains("fix/one") && reason.contains(&head.0),
        "the refusal names not the branch and the head: {reason}"
    );
    ensure!(
        !world.git.branch_exists(REPOSITORY, "fix/one"),
        "a branch was cut"
    );
    ensure!(world.held(&id).is_none(), "the place {id} is held");
    ensure!(!world.place.exists(&id.0), "a worktree stands at {id}");
    ensure_eq!(world.place.log.count("make"), 0, "makes");
    ensure_eq!(world.place.log.count("take_up"), 0, "take-ups");
    Ok(())
}

/// launching's "Two take-ups of one kept branch at once".
fn two_take_ups_at_once(_: &()) -> Outcome {
    let world = World::new();
    let (id, head) = kept(&world, "one")?;
    let other = world.engine();
    let theirs = taking_up("one", &head);
    world.store.before_next_write(move || {
        let _ = other.launch(&theirs);
    });
    let reason = refused(&world.engine.launch(&taking_up("one", &head)))?;
    ensure!(
        reason.contains(&id.0),
        "the refusal names not the place: {reason}"
    );
    ensure_eq!(world.place.log.count("take_up"), 1, "take-ups");
    // The first fix's document, kept for its pending ends once it was
    // tidied, is no place.
    let live: Vec<PlaceId> = world
        .store
        .places()
        .into_iter()
        .filter(|place| {
            world
                .held(place)
                .is_some_and(|held| !matches!(held.phase, Phase::Tidied { .. }))
        })
        .collect();
    ensure_eq!(live, vec![id.clone()], "places held");
    ensure!(world.place.exists(&id.0), "no worktree stands at {id}");
    ensure_eq!(
        world.git.branch_head(REPOSITORY, "fix/one"),
        Some(head),
        "the branch's head"
    );
    Ok(())
}
