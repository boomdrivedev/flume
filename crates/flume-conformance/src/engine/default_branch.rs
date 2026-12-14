//! A launch records the default branch its copy lacks: where the
//! repository has `origin` and the host's copy names no default branch of
//! it, as a repository made by `git init` and a push holds it, a launch,
//! the launch from a won take, a role's wake and a standing role's
//! checkout ask the host's fetcher for one record before they read the
//! binding or a base, and every later read finds it in the copy with no
//! ask; where the record sets none, the launch takes the branch the copy
//! names; where the fetcher refuses it, the launch is refused in the
//! fetcher's words, and nothing is made. An offer's decision is a read,
//! and records nothing: it decides at a branch the copy names
//! (flume-reads-each-acts-base-through-the-fetcher-its-host-names,
//! a-host-fetches-only-for-an-act-even-under-load,
//! flumes-reads-start-no-git-process).

use super::labels::shared;
use super::launching::{nothing_made, origin_ahead};
use super::role_waking::{configure, planner_run, runs, PLANNER};
use super::standing_roles::ops_woken;
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "default-branch: A copy that names no default branch: the first fix asks the fetcher for one record of main before it reads its base and is cut at origin's main, the second asks no record, and git's history then gives main with no call",
            cites: &["20", "126"],
            run: a_copy_that_names_no_default_branch,
        },
        Scenario {
            name: "default-branch: Origin out of reach: a fix in a repository whose copy names no default branch and whose origin is out of reach is refused naming the fetcher's words and remote set-head origin, its binding unread, and nothing is made",
            cites: &["2", "20"],
            run: origin_out_of_reach,
        },
        Scenario {
            name: "default-branch: A record that sets no default branch: a fix whose record the fetcher answers setting none is cut at origin's main from the branch the copy names, and is not refused for the copy naming no default branch",
            cites: &["20", "126"],
            run: a_record_that_sets_no_default_branch,
        },
        Scenario {
            name: "default-branch: An offer naming no base: the host's decision of an offer naming no base, of a clone whose copy names no default branch, records nothing and takes it, and the take's launch cuts its place from main, recorded by one call",
            cites: &["20", "126"],
            run: an_offer_naming_no_base,
        },
        Scenario {
            name: "default-branch: A decision over a copy that names no default branch: three decisions of an offer naming no base, into a stream with no room, read the binding at the branch the copy names, record nothing and decline it once, for room",
            cites: &["20", "126"],
            run: a_decision_records_no_default_branch,
        },
        Scenario {
            name: "default-branch: A lack the take's launch finds: the take of an offer naming no base, of a clone whose copy names no default branch and whose origin is out of reach, ends its place refused under the lease, naming remote set-head origin",
            cites: &["20", "126"],
            run: a_lack_the_takes_launch_finds_ends_refused,
        },
        Scenario {
            name: "default-branch: A role naming no base: a role whose entry names no base, woken in a repository whose copy names no default branch, has its run cut from main, recorded by one call",
            cites: &["20", "126"],
            run: a_role_naming_no_base,
        },
        Scenario {
            name: "default-branch: A standing role's checkout: a standing role woken with /blueprints, whose copy names no default branch, has its checkout of /blueprints at main, recorded by one call",
            cites: &["20", "126"],
            run: a_standing_roles_checkout,
        },
    ]
}

/// The records of a default branch the fake fetcher was asked for.
fn records(world: &World) -> usize {
    world.fetcher.log.count("record_default_branch")
}

/// launching's "A copy that names no default branch".
fn a_copy_that_names_no_default_branch(_: &()) -> Outcome {
    let world = World::new();
    let (_, origins) = origin_ahead(&world)?;
    world
        .queue
        .set_base(REPOSITORY, "main", BaseRevision::Unlanded);
    world.git.default_unrecorded(REPOSITORY);
    ensure_eq!(
        world.history.default_branch(REPOSITORY).ok(),
        None,
        "the copy's default branch before the launch"
    );
    world.history.log.clear();
    let place = launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    ensure_eq!(records(&world), 1, "the first launch's records");
    let calls = world.fetcher.log.calls();
    ensure_eq!(
        calls,
        vec![
            format!("record_default_branch {REPOSITORY}"),
            format!("head {REPOSITORY} origin main launch"),
        ],
        "the record before the base's head"
    );
    ensure_eq!(
        world.git.branch_head(REPOSITORY, "fix/one"),
        Some(origins),
        "the first place's revision"
    );
    ensure_eq!(
        place.base_from,
        Some(BaseFrom::Origin),
        "where the base was read"
    );
    launched(&world.engine.launch(&launch("fix", "two", Some("x"))))?;
    ensure_eq!(records(&world), 1, "the records after the second launch");
    ensure_eq!(
        world.history.default_branch(REPOSITORY),
        Ok("main".to_string()),
        "git's history after the launches"
    );
    ensure_eq!(records(&world), 1, "the records after the read");
    Ok(())
}

/// launching's "Origin out of reach": the record comes before the binding
/// is read, so a refused record leaves the binding unread.
fn origin_out_of_reach(_: &()) -> Outcome {
    let world = World::new();
    world.git.default_unrecorded(REPOSITORY);
    world
        .git
        .origin_fails(REPOSITORY, "origin does not appear to be a git repository");
    let reason = refused(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    ensure!(
        reason.contains("origin does not appear to be a git repository")
            && reason.contains("remote set-head origin"),
        "the refusal names not git's words and the command: {reason}"
    );
    ensure_eq!(records(&world), 1, "the records");
    ensure_eq!(
        world.kinds.log.count("read_binding"),
        0,
        "the binding's reads"
    );
    nothing_made(&world)
}

/// launching's "A record that sets no default branch": the fetcher
/// answers the record and sets none, and the launch takes the branch the
/// copy names, `main`, cut at origin's.
fn a_record_that_sets_no_default_branch(_: &()) -> Outcome {
    let world = World::new();
    let (_, origins) = origin_ahead(&world)?;
    world
        .queue
        .set_base(REPOSITORY, "main", BaseRevision::Unlanded);
    world.git.default_unrecorded(REPOSITORY);
    world.git.record_sets_none(REPOSITORY);
    let place = launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    ensure_eq!(records(&world), 1, "the launch's records");
    ensure!(
        world.history.default_branch(REPOSITORY).is_err(),
        "the copy names a default branch after a record that set none"
    );
    ensure_eq!(
        world.git.branch_head(REPOSITORY, "fix/one"),
        Some(origins),
        "the place's revision"
    );
    ensure_eq!(
        place.base_from,
        Some(BaseFrom::Origin),
        "where the base was read"
    );
    Ok(())
}

/// launching's "An offer naming no base": the decision records nothing,
/// and the take's launch records the default branch.
fn an_offer_naming_no_base(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    let main = world.git.branch_head(REPOSITORY, "main").ok_or("main")?;
    world.git.set_origin(REPOSITORY, "main", &main);
    world.git.default_unrecorded(REPOSITORY);
    let mut offer = Offer::new("launch-a", 1, world.host.now() + 30 * 60);
    offer.base = None;
    let store = world.offers_drive();
    store.hold_settling();
    world.bring_offer(&offer);
    let taken = world.decide_offers()?;
    ensure_eq!(taken.taken.len(), 1, format!("the decision: {taken:?}"));
    ensure_eq!(records(&world), 0, "the decision's records");
    store.settle();
    let decided = world.decide_offers()?;
    ensure_eq!(
        decided.launched.len(),
        1,
        format!("the decision: {decided:?}")
    );
    let id = World::id(&offer.kind, &offer.name);
    let held = world.held(&id).ok_or("no place launched from the offer")?;
    ensure_eq!(held.place.base.as_str(), "main", "the place's base");
    ensure_eq!(
        world.git.branch_head(REPOSITORY, &held.place.branch),
        Some(main),
        "the place's revision"
    );
    ensure_eq!(records(&world), 1, "the records");
    Ok(())
}

/// launch-offers' "A decision over a copy that names no default branch":
/// the decision reads the binding at the branch the copy names, the
/// clone's own `main`, makes no call and starts nothing, and declines the
/// offer for room alone.
fn a_decision_records_no_default_branch(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    let main = world.git.branch_head(REPOSITORY, "main").ok_or("main")?;
    world.git.set_origin(REPOSITORY, "main", &main);
    world.git.default_unrecorded(REPOSITORY);
    world.offers_drive().speak(VERSIONS);
    shared(&world, "full", Some(0), &[]);
    let mut offer = Offer::new("launch-full", 1, world.host.now() + 60 * 60);
    offer.base = None;
    offer.stream = Some("full".into());
    world.bring_offer(&offer);
    for _ in 0..3 {
        world.decide_offers()?;
    }
    let declined: Vec<(String, String)> = world
        .declines()
        .into_iter()
        .map(|(launch, _, _, lack, _)| (launch, lack))
        .collect();
    ensure_eq!(
        declined,
        vec![("launch-full".to_string(), "room".to_string())],
        "the offer's one decline"
    );
    ensure_eq!(records(&world), 0, "the records");
    ensure_eq!(
        world.fetcher.log.calls(),
        Vec::<String>::new(),
        "the fetcher's asks"
    );
    let at = world.kinds.log.of("read_binding_on");
    ensure!(
        !at.is_empty()
            && at
                .iter()
                .all(|read| *read == format!("read_binding_on {REPOSITORY} main")),
        "the binding's reads at the branch the copy names: {at:?}"
    );
    Ok(())
}

/// launch-offers' "A lack the take's launch finds": the decision records
/// nothing and takes the offer; its launch records the default branch,
/// which origin out of reach refuses, so the place ends refused under the
/// lease.
fn a_lack_the_takes_launch_finds_ends_refused(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    world.git.default_unrecorded(REPOSITORY);
    world
        .git
        .origin_fails(REPOSITORY, "origin does not appear to be a git repository");
    let mut offer = Offer::new("launch-a", 1, world.host.now() + 30 * 60);
    offer.base = None;
    let store = world.offers_drive();
    store.hold_settling();
    world.bring_offer(&offer);
    let taken = world.decide_offers()?;
    ensure_eq!(taken.taken.len(), 1, format!("the decision: {taken:?}"));
    ensure_eq!(records(&world), 0, "the decision's records");
    store.settle();
    let decided = world.decide_offers()?;
    ensure_eq!(
        decided.refused.len(),
        1,
        format!("the decision: {decided:?}")
    );
    ensure!(
        decided.refused[0].1.contains("remote set-head origin"),
        "the refusal names not the command: {}",
        decided.refused[0].1
    );
    ensure_eq!(records(&world), 1, "the launch's records");
    let place = taken.taken[0].2.clone();
    let outcomes: Vec<(String, serde_json::Value)> = store
        .events()
        .into_iter()
        .filter(|event| event.place() == Some(place.as_str()))
        .map(|event| (event.name().to_string(), event.args()["outcome"].clone()))
        .collect();
    ensure_eq!(
        outcomes,
        vec![
            ("v1.PlaceLaunched".to_string(), serde_json::Value::Null),
            ("v1.PlaceEnded".to_string(), serde_json::json!("refused")),
        ],
        "the place's events"
    );
    ensure!(
        world.store.read_every().is_empty(),
        "a place stands on the host"
    );
    Ok(())
}

/// launching's "A role naming no base".
fn a_role_naming_no_base(_: &()) -> Outcome {
    let world = World::new();
    let main = world.git.branch_head(REPOSITORY, "main").ok_or("main")?;
    world.git.set_origin(REPOSITORY, "main", &main);
    world.git.default_unrecorded(REPOSITORY);
    configure(
        &world,
        "Read what is pending for you.",
        planner_run(None, None),
    );
    let woke = world.engine.wake(PLANNER);
    ensure!(woke.refusal().is_none(), "the wake was refused: {woke:?}");
    let run = runs(&world).into_iter().next().ok_or("no run woken")?;
    let held = world.held(&run).ok_or("no run held")?;
    ensure_eq!(held.place.base.as_str(), "main", "the run's base");
    ensure_eq!(records(&world), 1, "the records");
    Ok(())
}

/// launching's "A standing role's checkout".
fn a_standing_roles_checkout(_: &()) -> Outcome {
    let world = World::new();
    let blueprints = world.blueprints();
    world.git.set_origin(BLUEPRINTS, "main", &blueprints);
    world.git.default_unrecorded(BLUEPRINTS);
    let id = ops_woken(&world)?;
    let held = world.held(&id).ok_or("no place")?;
    let checkout = held
        .place
        .checkouts
        .iter()
        .find(|checkout| checkout.repository == BLUEPRINTS)
        .ok_or("no checkout of /blueprints")?;
    ensure_eq!(
        (checkout.base.as_str(), &checkout.revision),
        ("main", &blueprints),
        "the checkout of /blueprints"
    );
    ensure_eq!(records(&world), 1, "the records");
    Ok(())
}
