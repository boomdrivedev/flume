//! flume host doing each request to merge a base place's branch, over the
//! fakes: `v9.MergeRequested` committed to a store as its sync brings it,
//! the place submitted once as its caller's retry submits it, and each
//! status said once, `queued` and how it ended among them; and
//! `v9.MergeCancelRequested`, which takes the submission out of the merge
//! queue where it is there for that request alone
//! (a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live,
//! every-act-of-flume-is-safe-to-repeat).

use super::base_places::{
    change_lands, change_working, mend, mend_fix, mend_lands, take, train, train_naming,
};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::MergesDone;
use flume_fakes::Plan;
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "merge requests: a request at the head of a base place's branch, its change landed, submits it once by its name, and the store holds one status, queued, with the place's id and that head",
            cites: &["203"],
            run: a_request_submits_its_base_place,
        },
        Scenario {
            name: "merge requests: a request whose event the store holds twice submits once over three runs, with one status",
            cites: &["203"],
            run: a_request_made_twice_is_one,
        },
        Scenario {
            name: "merge requests: a request whose status the store refused is queued by a core built afresh, with one submit in all",
            cites: &["203"],
            run: a_request_cut_off_before_its_status,
        },
        Scenario {
            name: "merge requests: a request whose submission failed before the store took its status is failed by a core built afresh, with one submit in all, and the next number at the same head is submitted",
            cites: &["203"],
            run: a_request_decided_before_its_status,
        },
        Scenario {
            name: "merge requests: a request whose submission conflicted before the store took its status is queued while the fix works, with one submit in all, and head-changed once the fix landed",
            cites: &["203"],
            run: a_request_mended_before_its_status,
        },
        Scenario {
            name: "merge requests: a request while a change works on the branch submits nothing and is blocked once, naming the change, and asked again once the change landed it is queued at the new head",
            cites: &["203"],
            run: a_request_while_a_place_works_is_blocked,
        },
        Scenario {
            name: "merge requests: a request at a commit that the branch no longer stands at submits nothing and is head-changed, naming both commits",
            cites: &["203"],
            run: a_request_at_another_head,
        },
        Scenario {
            name: "merge requests: a request of a launch that the store does not hold is rejected once, naming the launch and no place",
            cites: &["203"],
            run: a_request_of_a_launch_nobody_made,
        },
        Scenario {
            name: "merge requests: a request of a change's launch is rejected, since the change is no base place, and submits nothing",
            cites: &["203"],
            run: a_request_of_a_place_with_stages,
        },
        Scenario {
            name: "merge requests: a request of a dropped base place is rejected, its work over, before and after the host lets the place go",
            cites: &["203"],
            run: a_request_of_a_dropped_base_place,
        },
        Scenario {
            name: "merge requests: a request whose submission the merge queue refuses is rejected with the merge queue's words",
            cites: &["203"],
            run: a_request_the_merge_queue_refuses,
        },
        Scenario {
            name: "merge requests: a request while the place's take is open is left with no status, and queued once the take ended",
            cites: &["203"],
            run: a_request_while_a_take_is_open,
        },
        Scenario {
            name: "merge requests: a request whose branch's head cannot be read is left with why, and queued once it can be read",
            cites: &["203"],
            run: a_request_whose_branch_cannot_be_read,
        },
        Scenario {
            name: "merge requests: a request of a base place that another host registered is left, with no submit and no status",
            cites: &["203"],
            run: a_request_of_another_hosts_place,
        },
        Scenario {
            name: "merge requests: a queued request whose submission landed is merged, once and with no reason, and the place's end is landed",
            cites: &["203"],
            run: a_queued_request_lands,
        },
        Scenario {
            name: "merge requests: a queued request whose submission conflicted stands while the kind's fix works, and is head-changed once the fix landed, with one submit in all",
            cites: &["203"],
            run: a_fix_moves_the_branch_of_a_queued_request,
        },
        Scenario {
            name: "merge requests: a queued request whose submission failed, its place's kind naming no fix, is failed with the words that the place waits on its caller with",
            cites: &["203"],
            run: a_request_past_its_fixes_bound,
        },
        Scenario {
            name: "merge requests: a canceled request is withdrawn from the merge queue once and canceled, and then a change launches on the branch again and the next request is queued",
            cites: &["203"],
            run: a_canceled_request_is_withdrawn,
        },
        Scenario {
            name: "merge requests: a canceled request whose withdraw is asked has no status until the submission is out, and is then canceled once and never failed",
            cites: &["203"],
            run: a_withdrawal_that_is_asked,
        },
        Scenario {
            name: "merge requests: a request canceled while its place's fix works is canceled with no withdraw, and the fix works on",
            cites: &["203"],
            run: a_request_canceled_while_its_fix_works,
        },
        Scenario {
            name: "merge requests: a canceled request whose submission landed first is merged, saying that the merge came before the cancel, and never canceled",
            cites: &["203"],
            run: a_landing_before_the_cancel,
        },
        Scenario {
            name: "merge requests: a request canceled twice is withdrawn once, with one canceled",
            cites: &["203"],
            run: a_request_canceled_twice,
        },
        Scenario {
            name: "merge requests: a cancel of a number that no request made is canceled, saying so, and the request that comes after it does nothing",
            cites: &["203"],
            run: a_cancel_of_a_request_never_made,
        },
        Scenario {
            name: "merge requests: a cancel of a request withdraws nothing while a later request stands queued for the same submission",
            cites: &["203"],
            run: a_cancel_of_an_older_request,
        },
    ]
}

/// The launch of the base place of these scenarios, by the id that its
/// caller gave it.
const LAUNCH: &str = "lch-1";

/// Its branch.
const BRANCH: &str = "train/spring";

/// A commit that no branch stands at.
const ELSEWHERE: &str = "056c3fe5cfcbc85096f914c1e68d74ea88856225";

/// The base place `train--spring` on `main`, launched by the id
/// [`LAUNCH`], of the kind `train`, the repository declaring `mend` too; its
/// recipient `ops` a session that asks nothing.
fn spring_of(world: &World, train: Kind) -> Result<PlaceId, String> {
    world.terminal.add_session("ops", AgentState::Waiting);
    world.kinds.set_kinds(REPOSITORY, vec![train, mend()]);
    launched(&world.engine.launch(&Launch {
        id: Some(LAUNCH.into()),
        recipients: vec!["ops".into()],
        ..launch("train", "spring", None)
    }))?;
    Ok(World::id("train", "spring"))
}

/// [`spring_of`] a kind that names no fix.
fn spring(world: &World) -> Result<PlaceId, String> {
    spring_of(world, train())
}

/// The commit that the base place's branch stands at.
fn head(world: &World) -> Result<String, String> {
    world
        .git
        .branch_head(REPOSITORY, BRANCH)
        .map(|head| head.to_string())
        .ok_or_else(|| format!("no {BRANCH}"))
}

/// Commits the request `number` of `launch` at `head` to local's store, as
/// its sync brings it.
fn ask(world: &World, launch: &str, number: i64, head: &str) -> Outcome {
    let event = merge_requested_event(launch, number, head, "2026-12-27T10:00:00Z");
    world.drive.commit(&[event])?;
    Ok(())
}

/// Commits a cancel of the request `number` of [`LAUNCH`].
fn cancel(world: &World, number: i64) -> Outcome {
    let event = merge_cancel_requested_event(LAUNCH, number, "2026-12-27T10:05:00Z");
    world.drive.commit(&[event])?;
    Ok(())
}

/// flume host doing the requests of local's store as its lead does, nothing
/// refused.
fn run(world: &World) -> Result<MergesDone, String> {
    let done = world.engine().answer_merges(LOCAL_DRIVE)?;
    ensure!(
        done.refused.is_empty(),
        "the requests refused: {:?}",
        done.refused
    );
    Ok(done)
}

/// Each status of the request `number` of `launch` that the store holds.
fn statuses_of(world: &World, launch: &str, number: i64) -> Result<Vec<MergeStatusFacts>, String> {
    world
        .drive
        .merge_requests()?
        .into_iter()
        .find(|request| request.launch == launch && request.request_number == number)
        .map(|request| request.statuses)
        .ok_or_else(|| format!("the store holds no request {number} of {launch}"))
}

/// The words of each status of the request `number` of [`LAUNCH`].
fn words(world: &World, number: i64) -> Result<Vec<&'static str>, String> {
    Ok(statuses_of(world, LAUNCH, number)?
        .iter()
        .map(|status| status.status.word())
        .collect())
}

/// The newest status of the request `number` of `launch`, and its reason,
/// empty where it has none.
fn newest(world: &World, launch: &str, number: i64) -> Result<(MergeStatusFacts, String), String> {
    let status = statuses_of(world, launch, number)?
        .pop()
        .ok_or_else(|| format!("the request {number} of {launch} has no status"))?;
    let reason = status.reason.clone().unwrap_or_default();
    Ok((status, reason))
}

/// How often the merge queue was asked to submit the base place's branch.
fn submits(world: &World) -> usize {
    let asked = world.queue.log.of("submit");
    let of_it = |call: &&String| call.starts_with(&format!("submit {BRANCH} "));
    asked.iter().filter(of_it).count()
}

fn withdraws(world: &World) -> usize {
    world.queue.log.count("withdraw")
}

/// The id of the place `id` in flume's store.
fn store_id(world: &World, id: &PlaceId) -> Result<String, String> {
    super::question_moves::store_id(world, id)
}

/// How the place of [`LAUNCH`] ended, as the store holds it.
fn outcome(world: &World) -> Result<Option<String>, String> {
    let places = world.drive.places()?;
    let place = places
        .into_iter()
        .find(|place| place.launch.launch_id.as_deref() == Some(LAUNCH))
        .ok_or("the store holds no base place")?;
    Ok(place.ended.map(|ended| ended.outcome))
}

/// The request 1 at the branch's head, done and `queued`, its submission
/// held in the merge queue until a scenario decides it.
fn queued(world: &World) -> Outcome {
    world.queue.plan_submits(vec![Plan::Hold]);
    ask(world, LAUNCH, 1, &head(world)?)?;
    run(world)?;
    ensure_eq!(words(world, 1)?, vec!["queued"], "the request's statuses");
    Ok(())
}

/// The request 1 `queued` and its submission in conflict with main, so that
/// the kind's fix works.
fn queued_and_mended(world: &World) -> Outcome {
    world.commit("main", &["README.md"]);
    world.queue.plan_submits(vec![Plan::Conflict(
        vec!["README.md".into()],
        "README.md conflicts with main".into(),
    )]);
    ask(world, LAUNCH, 1, &head(world)?)?;
    run(world)?;
    world.engine().settle(None);
    ensure!(
        world.held(&mend_fix(1)).is_some(),
        "mend--spring-1 was not launched"
    );
    Ok(())
}

fn a_request_submits_its_base_place(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    change_working(&world, "one", BRANCH)?;
    change_lands(&world, "one")?;
    let at = head(&world)?;
    queued(&world)?;
    ensure_eq!(
        world.queue.log.of("submit").last().cloned(),
        Some(format!("submit {BRANCH} named at 0")),
        "the base place's submit"
    );
    ensure_eq!(submits(&world), 1, "the submits");
    let submitted = world.queue.submissions(REPOSITORY, BRANCH);
    ensure!(
        submitted.iter().all(|entry| entry.target == "main") && submitted.len() == 1,
        "the submissions: {submitted:?}"
    );
    let (status, _) = newest(&world, LAUNCH, 1)?;
    ensure_eq!(
        (
            status.place,
            status.head,
            status.active_places,
            status.reason
        ),
        (Some(store_id(&world, &spring)?), Some(at), vec![], None),
        "the status"
    );
    Ok(())
}

fn a_request_made_twice_is_one(_: &()) -> Outcome {
    let world = World::new();
    spring(&world)?;
    let at = head(&world)?;
    world.queue.plan_submits(vec![Plan::Hold]);
    ask(&world, LAUNCH, 1, &at)?;
    ask(&world, LAUNCH, 1, &at)?;
    for _ in 0..3 {
        run(&world)?;
    }
    ensure_eq!(submits(&world), 1, "the submits");
    ensure_eq!(words(&world, 1)?, vec!["queued"], "the statuses");
    Ok(())
}

fn a_request_cut_off_before_its_status(_: &()) -> Outcome {
    let world = World::new();
    spring(&world)?;
    world.queue.plan_submits(vec![Plan::Hold]);
    ask(&world, LAUNCH, 1, &head(&world)?)?;
    world
        .drive
        .refuse_holding("v9.MergeStatusChanged", Some("the disk is full"));
    let done = world.engine().answer_merges(LOCAL_DRIVE)?;
    ensure!(
        done.said.is_empty()
            && done
                .refused
                .iter()
                .any(|why| why.contains("the disk is full")),
        "the first run: {done:?}"
    );
    ensure_eq!(submits(&world), 1, "the submits of the first run");
    world.drive.refuse_holding("v9.MergeStatusChanged", None);
    world.restart();
    run(&world)?;
    run(&world)?;
    ensure_eq!(submits(&world), 1, "the submits");
    ensure_eq!(words(&world, 1)?, vec!["queued"], "the statuses");
    Ok(())
}

/// The request 1 done while the store refuses its status, its submission
/// then decided as `plan` says and settled, and a core built afresh.
fn decided_with_no_status(world: &World, plan: Plan) -> Outcome {
    world.queue.plan_submits(vec![plan]);
    ask(world, LAUNCH, 1, &head(world)?)?;
    world
        .drive
        .refuse_holding("v9.MergeStatusChanged", Some("the disk is full"));
    let done = world.engine().answer_merges(LOCAL_DRIVE)?;
    ensure!(done.said.is_empty(), "the first run: {done:?}");
    world.engine().settle(None);
    ensure_eq!(submits(world), 1, "the submits of the first run");
    ensure!(words(world, 1)?.is_empty(), "a status was written");
    world.drive.refuse_holding("v9.MergeStatusChanged", None);
    world.restart();
    Ok(())
}

fn a_request_decided_before_its_status(_: &()) -> Outcome {
    let world = World::new();
    spring(&world)?;
    let failed = "the check test failed on main: 2 of 46";
    decided_with_no_status(&world, Plan::Fail(failed.into()))?;
    run(&world)?;
    run(&world)?;
    ensure_eq!(submits(&world), 1, "the submits");
    ensure_eq!(words(&world, 1)?, vec!["failed"], "the statuses");
    let (_, reason) = newest(&world, LAUNCH, 1)?;
    ensure!(reason.contains(failed), "the reason: {reason}");
    world.queue.plan_submits(vec![Plan::Hold]);
    ask(&world, LAUNCH, 2, &head(&world)?)?;
    run(&world)?;
    ensure_eq!(submits(&world), 2, "the submits with the next number");
    ensure_eq!(words(&world, 2)?, vec!["queued"], "the next's statuses");
    Ok(())
}

fn a_request_mended_before_its_status(_: &()) -> Outcome {
    let world = World::new();
    spring_of(&world, train_naming("mend", None))?;
    world.commit("main", &["README.md"]);
    let conflict = "README.md conflicts with main";
    decided_with_no_status(
        &world,
        Plan::Conflict(vec!["README.md".into()], conflict.into()),
    )?;
    ensure!(
        world.held(&mend_fix(1)).is_some(),
        "mend--spring-1 was not launched"
    );
    run(&world)?;
    ensure_eq!(
        words(&world, 1)?,
        vec!["queued"],
        "the statuses while the fix works"
    );
    mend_lands(&world, 1)?;
    world.engine().settle(None);
    run(&world)?;
    ensure_eq!(
        words(&world, 1)?,
        vec!["queued", "head-changed"],
        "the statuses once it landed"
    );
    ensure_eq!(submits(&world), 1, "the submits");
    Ok(())
}

fn a_request_while_a_place_works_is_blocked(_: &()) -> Outcome {
    let world = World::new();
    spring(&world)?;
    let one = change_working(&world, "one", BRANCH)?;
    ask(&world, LAUNCH, 1, &head(&world)?)?;
    run(&world)?;
    run(&world)?;
    ensure_eq!(submits(&world), 0, "the submits");
    ensure_eq!(words(&world, 1)?, vec!["blocked"], "the statuses");
    let (status, reason) = newest(&world, LAUNCH, 1)?;
    ensure_eq!(
        status.active_places,
        vec![store_id(&world, &one)?],
        "the active places"
    );
    ensure!(reason.contains("change--one"), "the reason: {reason}");
    change_lands(&world, "one")?;
    let at = head(&world)?;
    world.queue.plan_submits(vec![Plan::Hold]);
    ask(&world, LAUNCH, 1, &at)?;
    run(&world)?;
    ensure_eq!(submits(&world), 1, "the submits once the change landed");
    ensure_eq!(words(&world, 1)?, vec!["blocked", "queued"], "the statuses");
    ensure_eq!(newest(&world, LAUNCH, 1)?.0.head, Some(at), "its head");
    Ok(())
}

fn a_request_at_another_head(_: &()) -> Outcome {
    let world = World::new();
    spring(&world)?;
    let judged = head(&world)?;
    let moved = world.commit(BRANCH, &["CHANGELOG.md"]).to_string();
    ask(&world, LAUNCH, 1, &judged)?;
    run(&world)?;
    run(&world)?;
    ensure_eq!(submits(&world), 0, "the submits");
    ensure_eq!(words(&world, 1)?, vec!["head-changed"], "the statuses");
    let (status, reason) = newest(&world, LAUNCH, 1)?;
    ensure_eq!(status.head, Some(moved.clone()), "its head");
    ensure!(
        reason.contains(&judged) && reason.contains(&moved),
        "the reason: {reason}"
    );
    Ok(())
}

fn a_request_of_a_launch_nobody_made(_: &()) -> Outcome {
    let world = World::new();
    ask(&world, "lch-none", 1, ELSEWHERE)?;
    run(&world)?;
    run(&world)?;
    let held = statuses_of(&world, "lch-none", 1)?;
    ensure_eq!(held.len(), 1, "the statuses");
    let (status, reason) = newest(&world, "lch-none", 1)?;
    ensure_eq!(
        (status.status, status.place),
        (MergeStatusWord::Rejected, None),
        "the status"
    );
    ensure!(reason.contains("lch-none"), "the reason: {reason}");
    Ok(())
}

fn a_request_of_a_place_with_stages(_: &()) -> Outcome {
    let world = World::new();
    launched(&world.engine.launch(&Launch {
        id: Some("lch-change".into()),
        ..launch("change", "one", Some("plan it"))
    }))?;
    ask(&world, "lch-change", 1, ELSEWHERE)?;
    run(&world)?;
    let (status, reason) = newest(&world, "lch-change", 1)?;
    ensure_eq!(status.status, MergeStatusWord::Rejected, "the status");
    ensure!(reason.contains("is no base place"), "the reason: {reason}");
    ensure_eq!(world.queue.log.count("submit"), 0, "the submits");
    Ok(())
}

fn a_request_of_a_dropped_base_place(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    let at = head(&world)?;
    if let Some(reason) = world.engine().drop_place(&spring, true).refusal() {
        return Err(format!("the drop was refused: {reason}"));
    }
    ensure!(
        !world.store.places().is_empty(),
        "the host let it go at once"
    );
    ask(&world, LAUNCH, 1, &at)?;
    run(&world)?;
    world.confirm_all();
    world.engine().settle(None);
    ensure!(
        world.store.places().is_empty(),
        "the host did not let it go"
    );
    ask(&world, LAUNCH, 2, &at)?;
    run(&world)?;
    for number in [1, 2] {
        let (status, reason) = newest(&world, LAUNCH, number)?;
        ensure_eq!(status.status, MergeStatusWord::Rejected, "the status");
        ensure!(
            reason.contains("the work of the place") && reason.contains("is over"),
            "the reason of request {number}: {reason}"
        );
    }
    ensure_eq!(submits(&world), 0, "the submits");
    Ok(())
}

fn a_request_the_merge_queue_refuses(_: &()) -> Outcome {
    let world = World::new();
    spring(&world)?;
    world
        .queue
        .plan_submits(vec![Plan::Refuse("main takes no work".into())]);
    ask(&world, LAUNCH, 1, &head(&world)?)?;
    run(&world)?;
    run(&world)?;
    ensure_eq!(words(&world, 1)?, vec!["rejected"], "the statuses");
    let (_, reason) = newest(&world, LAUNCH, 1)?;
    ensure!(
        reason.contains("main takes no work"),
        "the reason: {reason}"
    );
    ensure_eq!(submits(&world), 1, "the submits");
    Ok(())
}

fn a_request_while_a_take_is_open(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    world.queue.plan_takes(vec![Plan::Hold]);
    let taken = take(&world, &spring);
    ensure!(taken.refusal().is_none(), "the take: {taken:?}");
    ask(&world, LAUNCH, 1, &head(&world)?)?;
    let done = run(&world)?;
    ensure_eq!(
        done.left,
        vec![(LAUNCH.to_string(), 1)],
        "the requests left"
    );
    ensure_eq!(words(&world, 1)?, Vec::<&str>::new(), "the statuses");
    ensure_eq!(submits(&world), 0, "the submits");
    world.queue.decide_take(REPOSITORY, BRANCH, Plan::Withdraw);
    world.settle(&spring);
    world.queue.plan_submits(vec![Plan::Hold]);
    run(&world)?;
    ensure_eq!(words(&world, 1)?, vec!["queued"], "the statuses after it");
    Ok(())
}

fn a_request_whose_branch_cannot_be_read(_: &()) -> Outcome {
    let world = World::new();
    spring(&world)?;
    ask(&world, LAUNCH, 1, &head(&world)?)?;
    world.queue.plan_submits(vec![Plan::Hold]);
    world.git.head_unread(REPOSITORY, BRANCH, true);
    let done = world.engine().answer_merges(LOCAL_DRIVE)?;
    ensure!(
        done.refused.iter().any(|why| why.contains(BRANCH)),
        "the run gives not why: {done:?}"
    );
    ensure_eq!(words(&world, 1)?, Vec::<&str>::new(), "the statuses");
    ensure_eq!(submits(&world), 0, "the submits");
    world.git.head_unread(REPOSITORY, BRANCH, false);
    run(&world)?;
    ensure_eq!(words(&world, 1)?, vec!["queued"], "the statuses once read");
    Ok(())
}

fn a_request_of_another_hosts_place(_: &()) -> Outcome {
    let world = World::new();
    let theirs = PlaceFacts::launched(
        "4bf92f3577b34da6a3ce929d0e0e4736",
        Some(LeaseFacts {
            launch: "lch-theirs".into(),
            number: 1,
        }),
        LaunchFacts {
            name: "elsewhere".into(),
            kind: "madswan/atlas/train@1".into(),
            repository: Some("madswan/atlas".into()),
            branch: "train/elsewhere".into(),
            base: "main".into(),
            launched_at: "2026-12-11T08:00:00Z".into(),
            stream: Some(DEFAULT_STREAM.into()),
            priority: Some(0),
            launch_id: Some("lch-theirs".into()),
            elaboration: None,
        },
    );
    let launch = theirs.launched_event().ok_or("no launch")?;
    world.drive.commit_as_another_host(&[launch]);
    ask(&world, "lch-theirs", 1, ELSEWHERE)?;
    let done = run(&world)?;
    ensure_eq!(
        done.left,
        vec![("lch-theirs".to_string(), 1)],
        "the requests left"
    );
    ensure_eq!(
        statuses_of(&world, "lch-theirs", 1)?,
        vec![],
        "the statuses"
    );
    ensure_eq!(world.queue.log.count("submit"), 0, "the submits");
    Ok(())
}

fn a_queued_request_lands(_: &()) -> Outcome {
    let world = World::new();
    spring(&world)?;
    queued(&world)?;
    world.queue.decide(REPOSITORY, BRANCH, Plan::Land);
    world.engine().settle(None);
    run(&world)?;
    run(&world)?;
    ensure_eq!(words(&world, 1)?, vec!["queued", "merged"], "the statuses");
    ensure_eq!(newest(&world, LAUNCH, 1)?.0.reason, None, "its reason");
    ensure_eq!(outcome(&world)?, Some("landed".to_string()), "its end");
    Ok(())
}

fn a_fix_moves_the_branch_of_a_queued_request(_: &()) -> Outcome {
    let world = World::new();
    spring_of(&world, train_naming("mend", None))?;
    queued_and_mended(&world)?;
    run(&world)?;
    ensure_eq!(
        words(&world, 1)?,
        vec!["queued"],
        "the statuses while the fix works"
    );
    mend_lands(&world, 1)?;
    world.engine().settle(None);
    run(&world)?;
    run(&world)?;
    ensure_eq!(
        words(&world, 1)?,
        vec!["queued", "head-changed"],
        "the statuses once it landed"
    );
    ensure_eq!(
        newest(&world, LAUNCH, 1)?.0.head,
        Some(head(&world)?),
        "its head"
    );
    ensure_eq!(submits(&world), 1, "the submits");
    Ok(())
}

fn a_request_past_its_fixes_bound(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    let failed = "the check test failed on main: 2 of 46";
    world.queue.plan_submits(vec![Plan::Fail(failed.into())]);
    ask(&world, LAUNCH, 1, &head(&world)?)?;
    run(&world)?;
    world.engine().settle(None);
    run(&world)?;
    ensure_eq!(words(&world, 1)?, vec!["queued", "failed"], "the statuses");
    let waits = world
        .status(&spring)?
        .waiting_on
        .and_then(|waiting| waiting.words);
    let (status, reason) = newest(&world, LAUNCH, 1)?;
    ensure_eq!(status.reason, waits, "its reason beside the place's wait");
    ensure!(reason.contains(failed), "the reason: {reason}");
    ensure_eq!(submits(&world), 1, "the submits");
    Ok(())
}

fn a_canceled_request_is_withdrawn(_: &()) -> Outcome {
    let world = World::new();
    spring(&world)?;
    queued(&world)?;
    cancel(&world, 1)?;
    run(&world)?;
    ensure_eq!(withdraws(&world), 1, "the withdraws");
    ensure_eq!(
        words(&world, 1)?,
        vec!["queued", "canceled"],
        "the statuses"
    );
    change_working(&world, "one", BRANCH)?;
    change_lands(&world, "one")?;
    world.queue.plan_submits(vec![Plan::Hold]);
    ask(&world, LAUNCH, 2, &head(&world)?)?;
    run(&world)?;
    ensure_eq!(words(&world, 2)?, vec!["queued"], "the next request's");
    ensure_eq!(
        words(&world, 1)?,
        vec!["queued", "canceled"],
        "the canceled request's after it"
    );
    Ok(())
}

fn a_withdrawal_that_is_asked(_: &()) -> Outcome {
    // The place's settle reads that the submission is out, or the next run
    // of the requests does.
    for settles in [true, false] {
        let world = World::new();
        spring(&world)?;
        queued(&world)?;
        world.queue.withdraw_later(true);
        cancel(&world, 1)?;
        run(&world)?;
        ensure_eq!(withdraws(&world), 1, "the withdraws");
        ensure_eq!(words(&world, 1)?, vec!["queued"], "the statuses before");
        world.queue.decide(REPOSITORY, BRANCH, Plan::Withdraw);
        if settles {
            world.engine().settle(None);
        }
        run(&world)?;
        run(&world)?;
        ensure_eq!(
            words(&world, 1)?,
            vec!["queued", "canceled"],
            "the statuses once it is out"
        );
    }
    Ok(())
}

fn a_request_canceled_while_its_fix_works(_: &()) -> Outcome {
    let world = World::new();
    spring_of(&world, train_naming("mend", None))?;
    queued_and_mended(&world)?;
    cancel(&world, 1)?;
    run(&world)?;
    ensure_eq!(withdraws(&world), 0, "the withdraws");
    ensure_eq!(
        words(&world, 1)?,
        vec!["queued", "canceled"],
        "the statuses"
    );
    ensure_eq!(
        world.held(&mend_fix(1)).map(|held| held.phase),
        Some(Phase::Live),
        "the fix"
    );
    Ok(())
}

fn a_landing_before_the_cancel(_: &()) -> Outcome {
    let world = World::new();
    spring(&world)?;
    queued(&world)?;
    cancel(&world, 1)?;
    world.queue.decide(REPOSITORY, BRANCH, Plan::Land);
    run(&world)?;
    run(&world)?;
    ensure_eq!(words(&world, 1)?, vec!["queued", "merged"], "the statuses");
    let (_, reason) = newest(&world, LAUNCH, 1)?;
    ensure_eq!(
        reason,
        "The merge came before the cancel.".to_string(),
        "the reason"
    );
    ensure_eq!(outcome(&world)?, Some("landed".to_string()), "its end");
    Ok(())
}

fn a_request_canceled_twice(_: &()) -> Outcome {
    let world = World::new();
    spring(&world)?;
    queued(&world)?;
    for _ in 0..2 {
        cancel(&world, 1)?;
        run(&world)?;
    }
    ensure_eq!(withdraws(&world), 1, "the withdraws");
    ensure_eq!(
        words(&world, 1)?,
        vec!["queued", "canceled"],
        "the statuses"
    );
    Ok(())
}

fn a_cancel_of_a_request_never_made(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    cancel(&world, 4)?;
    run(&world)?;
    ask(&world, LAUNCH, 4, &head(&world)?)?;
    run(&world)?;
    ensure_eq!(words(&world, 4)?, vec!["canceled"], "the statuses");
    let (status, reason) = newest(&world, LAUNCH, 4)?;
    ensure_eq!(
        (status.place, reason),
        (
            Some(store_id(&world, &spring)?),
            "Flume took no request 4 of the launch lch-1.".to_string()
        ),
        "its place and its reason"
    );
    ensure_eq!(submits(&world), 0, "the submits");
    // One made beside a request that is queued withdraws nothing of it.
    queued(&world)?;
    cancel(&world, 5)?;
    run(&world)?;
    ensure_eq!(withdraws(&world), 0, "the withdraws");
    ensure_eq!(words(&world, 5)?, vec!["canceled"], "the statuses of 5");
    ensure_eq!(words(&world, 1)?, vec!["queued"], "the statuses of 1");
    Ok(())
}

fn a_cancel_of_an_older_request(_: &()) -> Outcome {
    let world = World::new();
    spring(&world)?;
    queued(&world)?;
    ask(&world, LAUNCH, 2, &head(&world)?)?;
    run(&world)?;
    ensure_eq!(words(&world, 2)?, vec!["queued"], "the later request's");
    ensure_eq!(submits(&world), 1, "the submits");
    cancel(&world, 1)?;
    run(&world)?;
    ensure_eq!(withdraws(&world), 0, "the withdraws");
    ensure_eq!(words(&world, 1)?, vec!["queued", "canceled"], "request 1's");
    ensure_eq!(words(&world, 2)?, vec!["queued"], "request 2's");
    Ok(())
}
