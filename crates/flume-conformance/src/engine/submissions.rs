//! What became of each submission a place made: the end of an earlier one
//! told once, by its own number, as the next submit sets it aside or once a
//! settle reads it, moving the place no more; nothing submitted while the
//! last one's end cannot be read; a place the merge queue holds nothing of
//! waiting on its caller; a decided record of the place's own acted on
//! where no inbox gives it; and a hold on the branch that keeps the work
//! waiting, told once for the hold and moving nothing
//! (a-key-the-tree-does-not-bear-out-holds-the-branch,
//! flume-confirms-an-outcome-only-once-it-acted-on-it,
//! an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it).

use super::base_places::{spring, spring_mended, take, takes};
use super::settling::{archive, change_at_verify, deliver_fix, fix_begun};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Act, Answer, Retry, Waits};
use flume_fakes::{Plan, RequestIs};
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "submit: a withdrawal no settle read is told before the next submit",
            cites: &["111", "117", "133"],
            run: a_withdrawal_no_settle_read,
        },
        Scenario {
            name: "submit: a place with nothing submitted asks the merge queue nothing",
            cites: &["111", "46", "225"],
            run: nothing_submitted_asks_nothing,
        },
        Scenario {
            name: "submit: a submitted place reads what was heard, and asks where nothing is",
            cites: &["111", "46", "124"],
            run: what_was_heard_is_read,
        },
        Scenario {
            name: "submit: a failure or a conflict no settle read is told before the next submit and moves the place no more",
            cites: &["111", "117", "133"],
            run: a_failure_or_a_conflict_no_settle_read,
        },
        Scenario {
            name: "submit: the withdrawal that flume's own submit makes is told to nobody",
            cites: &["111", "117"],
            run: flumes_own_withdrawal,
        },
        Scenario {
            name: "submit: an earlier submission decided as the next is made is told once",
            cites: &["111", "117", "133"],
            run: decided_as_the_next_is_made,
        },
        Scenario {
            name: "submit: a withdrawal beside a refused submit is told",
            cites: &["111", "117"],
            run: a_withdrawal_beside_a_refused_submit,
        },
        Scenario {
            name: "submit: an earlier submission that cannot be read is kept",
            cites: &["111", "117"],
            run: an_earlier_one_that_cannot_be_read,
        },
        Scenario {
            name: "submit: nothing is submitted while the last submission's end cannot be read",
            cites: &["111", "117"],
            run: nothing_submitted_while_unread,
        },
        Scenario {
            name: "submit: an inbox's outcome of an earlier submission is told and then confirmed",
            cites: &["111", "124", "133"],
            run: an_inboxs_outcome_of_an_earlier_one,
        },
        Scenario {
            name: "submit: an outcome of a submission the place never made is confirmed and told to nobody",
            cites: &["111", "124", "133"],
            run: an_outcome_of_no_submission_of_the_places,
        },
        Scenario {
            name: "submit: a decided record is acted on where the inbox gives nothing of it",
            cites: &["111", "112", "133"],
            run: a_decided_record_no_inbox_gives,
        },
        Scenario {
            name: "submit: an entry decided after a lost answer is acted on",
            cites: &["111", "117", "133"],
            run: an_entry_decided_after_a_lost_answer,
        },
        Scenario {
            name: "submit: a place the merge queue holds nothing of waits on its caller and stalls",
            cites: &["111", "117"],
            run: nothing_in_the_merge_queue,
        },
        Scenario {
            name: "submit: a merge queue that does not answer changes no submitted place",
            cites: &["111", "117"],
            run: a_merge_queue_that_does_not_answer,
        },
        Scenario {
            name: "submit: a hand's entry ends the wait and is followed to its landing",
            cites: &["111", "117"],
            run: a_hands_entry_ends_the_wait,
        },
        Scenario {
            name: "submit: a submission a hand's replaced is told withdrawn, and the hand's followed",
            cites: &["111", "117"],
            run: a_submission_a_hands_replaced,
        },
        Scenario {
            name: "submit: a landing set aside at the place's head ends its work",
            cites: &["111", "117"],
            run: a_landing_set_aside,
        },
        Scenario {
            name: "submit: a request closed, gone or a draft has its place wait on its caller",
            cites: &["111", "117"],
            run: a_request_not_held,
        },
        Scenario {
            name: "base place: a launch on the branch of one the merge queue holds nothing of is taken",
            cites: &["204"],
            run: a_launch_on_an_unheld_base_place,
        },
        Scenario {
            name: "base place: a take of one the merge queue holds nothing of is taken",
            cites: &["212"],
            run: a_take_of_an_unheld_base_place,
        },
        Scenario {
            name: "caller: a retry of a submission the merge queue refuses is refused with its words",
            cites: &["111", "117"],
            run: a_retry_the_merge_queue_refuses,
        },
        Scenario {
            name: "caller: a retry with no answer says it is not known yet",
            cites: &["111", "117"],
            run: a_retry_with_no_answer,
        },
        Scenario {
            name: "caller: a retry the merge queue takes answers done",
            cites: &["111", "117"],
            run: a_retry_the_merge_queue_takes,
        },
        Scenario {
            name: "submit: each submission carries its place's priority",
            cites: &["111", "117"],
            run: each_submission_carries_its_priority,
        },
        Scenario {
            name: "submit: a submit at a live entry's head names that entry's priority",
            cites: &["111", "117"],
            run: a_live_entrys_priority,
        },
        Scenario {
            name: "branch held: whoever launched the work is told once, and the work goes on waiting",
            cites: &["111", "117", "133"],
            run: told_once_and_the_work_waits,
        },
        Scenario {
            name: "branch held: a second hold of the branch is told again",
            cites: &["111", "117"],
            run: a_second_hold,
        },
        Scenario {
            name: "branch held: a submit made during the hold is told nothing more",
            cites: &["111", "117", "124"],
            run: a_submit_during_the_hold,
        },
        Scenario {
            name: "branch held: a hold that ended before a settle read it is told to nobody",
            cites: &["111", "117"],
            run: a_hold_that_ended_unread,
        },
        Scenario {
            name: "branch held: the merge queue's notice is confirmed only once the recipients are told",
            cites: &["111", "117", "124"],
            run: a_notice_confirmed_once_told,
        },
        Scenario {
            name: "branch held: a notice is not confirmed past what the inbox passed over",
            cites: &["111", "117", "124"],
            run: a_notice_past_what_was_not_read,
        },
        Scenario {
            name: "branch held: a request's entry is told of from the record",
            cites: &["111", "117"],
            run: a_requests_entry_held,
        },
        Scenario {
            name: "branch held: a base place's submission is told of from the record",
            cites: &["111", "203"],
            run: a_base_places_submission_held,
        },
        Scenario {
            name: "branch held: a base place's take is told of from the record",
            cites: &["212"],
            run: a_base_places_take_held,
        },
        Scenario {
            name: "branch held: status shows the hold while it stands",
            cites: &["111", "117"],
            run: status_shows_the_hold,
        },
    ]
}

/// The words the scenarios' failures carry.
const FAILED: &str = "check test-x failed";

/// A fix whose recipient is `ops`, a session that asks nothing, its
/// submission 1 made as `plans` first plans it and the later ones by the
/// rest, under a watch that settles nothing. `ops` has read what came
/// before, so the next end is noticed at once.
fn submitted(world: &World, plans: Vec<Plan>) -> Result<PlaceId, String> {
    submitted_at(world, 0, plans)
}

/// [`submitted`], the fix launched at `priority`.
fn submitted_at(world: &World, priority: i64, plans: Vec<Plan>) -> Result<PlaceId, String> {
    submitted_for(world, &["ops"], priority, plans)
}

/// [`submitted_at`], the fix's recipients `recipients`.
fn submitted_for(
    world: &World,
    recipients: &[&str],
    priority: i64,
    plans: Vec<Plan>,
) -> Result<PlaceId, String> {
    world.keep_watch();
    world.terminal.add_session("ops", AgentState::Waiting);
    let mut fix = launch("fix", "one", Some("mend it"));
    fix.recipients = recipients.iter().map(|name| name.to_string()).collect();
    fix.priority = priority;
    launched(&world.engine.launch(&fix))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    world.queue.plan_submits(plans);
    deliver_fix(world, &id);
    world.settle(&id);
    ensure_eq!(world.queue.log.count("submit"), 1, "the first submission");
    world.reads("ops");
    Ok(id)
}

/// The caller's retry of the submission.
fn retry(world: &World, id: &PlaceId) -> Answer {
    world.engine().retry(id, Retry::Submission, None, false)
}

/// [`retry`], which must be taken.
fn retried(world: &World, id: &PlaceId) -> Outcome {
    match retry(world, id).refusal() {
        Some(reason) => Err(format!("the retry was refused: {reason}")),
        None => Ok(()),
    }
}

/// The entries the fake merge queue holds of the branch `fix/one`.
fn entries(world: &World) -> Vec<Submission> {
    world.queue.submissions(REPOSITORY, "fix/one")
}

/// The place's held submission.
fn ours(world: &World, id: &PlaceId) -> Result<SubmissionHeld, String> {
    Ok(world.held(id).ok_or("the place is gone")?.submission)
}

/// Every end recorded of a submission of the place, by its key.
fn ends(world: &World, id: &PlaceId) -> Vec<String> {
    world
        .held(id)
        .map(|held| held.ends)
        .unwrap_or_default()
        .iter()
        .filter(|end| matches!(end.of, EndOf::Submission { .. }))
        .map(|end| end.of.end_key().to_string())
        .collect()
}

/// How many times a notice to `ops` carried an end that says `words`.
fn notices(world: &World, words: &str) -> usize {
    world.noticed("ops", words)
}

/// The last notice typed to `ops` is one line that says `words` and names
/// its inbox, and the delivery it tells of, under the fix's end `key`,
/// gives the words whole with the command that reads the place.
fn noticed_and_read(world: &World, key: &str, words: &str) -> Outcome {
    let line = world.terminal.notices("ops").pop().unwrap_or_default();
    ensure!(
        !line.contains('\n')
            && line.contains(words)
            && line.ends_with("flume inbox --recipient ops"),
        "the notice says not {words}: {line}"
    );
    let owing = world.owing();
    let message = owing
        .in_order()
        .find(|delivery| delivery.key.ends_with(&format!("/{key}")))
        .map(|delivery| delivery.message.clone())
        .ok_or_else(|| format!("no delivery under {key}"))?;
    ensure!(
        message.contains(words)
            && message.ends_with(&format!("[{key}]; read: flume status fix--one")),
        "the delivery's message: {message}"
    );
    Ok(())
}

/// The place's last submission is its `submits`th, open: with no verdict,
/// nothing due and no wait.
fn open(world: &World, id: &PlaceId, submits: u32) -> Outcome {
    let ours = ours(world, id)?;
    ensure_eq!(
        (ours.submits, &ours.verdict, &ours.waiting, ours.due),
        (submits, &None, &None, false),
        "the submits, the verdict, the wait and what is due"
    );
    ensure!(ours.id.is_some(), "the submission has no entry: {ours:?}");
    Ok(())
}

fn a_withdrawal_no_settle_read(_: &()) -> Outcome {
    let world = World::new();
    let id = submitted(&world, vec![Plan::Hold, Plan::Hold])?;
    world.queue.decide(REPOSITORY, "fix/one", Plan::Withdraw);
    retried(&world, &id)?;
    for settle in ["the retry's settle", "a later settle"] {
        open(&world, &id, 2)?;
        ensure_eq!(
            ends(&world, &id),
            vec!["submission/1/withdrawn".to_string()],
            format!("the submissions' ends after {settle}")
        );
        world.settle(&id);
    }
    ensure_eq!(
        notices(
            &world,
            "earlier submission 1 withdrawn, submission 2 made since"
        ),
        1,
        "the notices of the withdrawal"
    );
    noticed_and_read(
        &world,
        "submission/1/withdrawn",
        "earlier submission 1 withdrawn, submission 2 made since",
    )?;
    ensure_eq!(world.queue.log.count("submit"), 2, "submissions");
    Ok(())
}

fn a_failure_or_a_conflict_no_settle_read(_: &()) -> Outcome {
    for (plan, key) in [
        (Plan::Fail(FAILED.into()), "submission/2/failed"),
        (
            Plan::Conflict(
                vec!["src/lib.rs".into()],
                "src/lib.rs conflicts with main".into(),
            ),
            "submission/2/conflict",
        ),
    ] {
        let world = World::new();
        world.keep_watch();
        let spring = spring_mended(&world, None)?;
        world
            .queue
            .plan_submits(vec![Plan::Hold, Plan::Hold, Plan::Hold]);
        retried(&world, &spring)?;
        world
            .queue
            .decide(REPOSITORY, "train/spring", Plan::Withdraw);
        world.settle(&spring);
        world.reads("ops");
        retried(&world, &spring)?;
        open(&world, &spring, 2)?;
        let places = world.store.places();
        world.queue.decide(REPOSITORY, "train/spring", plan);
        retried(&world, &spring)?;
        for _ in 0..2 {
            open(&world, &spring, 3)?;
            ensure_eq!(
                ends(&world, &spring),
                vec!["submission/1/withdrawn".to_string(), key.to_string()],
                "the submissions' ends"
            );
            world.settle(&spring);
        }
        ensure_eq!(
            notices(
                &world,
                "earlier submission 2 failed, submission 3 made since"
            ),
            1,
            format!("{key}: the notices of it")
        );
        let held = world.held(&spring).ok_or("the place is gone")?;
        ensure_eq!(held.submission.send_backs, 0, "goings-back");
        ensure!(held.fixes.is_empty(), "a fix counted: {:?}", held.fixes);
        ensure_eq!(world.store.places(), places, "the places held");
    }
    Ok(())
}

fn flumes_own_withdrawal(_: &()) -> Outcome {
    let world = World::new();
    let id = submitted(&world, vec![Plan::Hold, Plan::Hold])?;
    world.commit("fix/one", &["more.rs"]);
    retried(&world, &id)?;
    world.settle(&id);
    let states: Vec<bool> = entries(&world)
        .iter()
        .map(|entry| entry.state == SubmissionState::Withdrawn)
        .collect();
    ensure_eq!(states, vec![true, false], "whether each entry is withdrawn");
    open(&world, &id, 2)?;
    ensure_eq!(ends(&world, &id), Vec::<String>::new(), "the ends");
    ensure_eq!(notices(&world, "withdrawn"), 0, "notices of a withdrawal");
    ensure_eq!(
        ours(&world, &id)?.earlier,
        vec![],
        "the earlier submissions kept"
    );
    Ok(())
}

fn decided_as_the_next_is_made(_: &()) -> Outcome {
    for (plan, word) in [
        (Plan::Fail(FAILED.into()), "failed"),
        (Plan::Land, "landed"),
    ] {
        let world = World::new();
        let id = submitted(&world, vec![Plan::Hold, Plan::Hold])?;
        world.commit("fix/one", &["more.rs"]);
        world.queue.decide_at_next_submit(plan);
        retried(&world, &id)?;
        for _ in 0..2 {
            world.settle(&id);
            open(&world, &id, 2)?;
            ensure_eq!(
                ends(&world, &id),
                vec![format!("submission/1/{word}")],
                "the submissions' ends"
            );
        }
        ensure_eq!(
            notices(&world, &format!("earlier submission 1 {word}")),
            1,
            format!("the notices of submission 1 {word}")
        );
        let ours = ours(&world, &id)?;
        ensure_eq!(ours.send_backs, 0, "goings-back");
        ensure_eq!(ours.earlier, vec![], "the earlier submissions kept");
        let entries = entries(&world);
        ensure_eq!(
            ours.id,
            entries.last().map(|entry| entry.id.clone()),
            "the place's own submission"
        );
    }
    Ok(())
}

fn a_withdrawal_beside_a_refused_submit(_: &()) -> Outcome {
    let world = World::new();
    let id = submitted(
        &world,
        vec![Plan::Hold, Plan::Refuse("the queue is closed".into())],
    )?;
    world.queue.decide_at_next_submit(Plan::Withdraw);
    let reason = refused(&retry(&world, &id))?;
    ensure!(
        reason.contains("the queue is closed"),
        "the refusal gives not the merge queue's words: {reason}"
    );
    for _ in 0..2 {
        world.settle(&id);
        let ends = ends(&world, &id);
        ensure_eq!(
            ends.iter()
                .filter(|end| *end == "submission/1/withdrawn")
                .count(),
            1,
            format!("submission 1's withdrawal among {ends:?}")
        );
    }
    ensure_eq!(
        notices(&world, "earlier submission 1 withdrawn"),
        1,
        "the notices of the withdrawal"
    );
    Ok(())
}

/// A base place's, since no inbox gives an outcome of a submission by
/// name: its entry's read alone tells it.
fn an_earlier_one_that_cannot_be_read(_: &()) -> Outcome {
    let world = World::new();
    world.keep_watch();
    let spring = spring_mended(&world, None)?;
    world.queue.plan_submits(vec![Plan::Hold, Plan::Hold]);
    retried(&world, &spring)?;
    world.queue.decide_at_next_submit(Plan::Fail(FAILED.into()));
    world
        .queue
        .refuse_entry_reads(Some("the records are locked"));
    // The retry settles the place once, and the next settle is the second.
    retried(&world, &spring)?;
    for settle in ["first", "second"] {
        ensure_eq!(
            ends(&world, &spring),
            Vec::<String>::new(),
            format!("the ends after the {settle} settle")
        );
        let kept: Vec<u32> = ours(&world, &spring)?
            .earlier
            .iter()
            .map(|earlier| earlier.submit)
            .collect();
        ensure_eq!(kept, vec![1], format!("kept after the {settle} settle"));
        if settle == "first" {
            world.settle(&spring);
        }
    }
    world.queue.refuse_entry_reads(None);
    for _ in 0..2 {
        world.settle(&spring);
        ensure_eq!(
            ends(&world, &spring),
            vec!["submission/1/failed".to_string()],
            "the ends once it is read"
        );
    }
    open(&world, &spring, 2)?;
    ensure_eq!(
        ours(&world, &spring)?.earlier,
        vec![],
        "the earlier submissions kept"
    );
    Ok(())
}

fn nothing_submitted_while_unread(_: &()) -> Outcome {
    let world = World::new();
    let id = submitted(&world, vec![Plan::Hold])?;
    let was = ours(&world, &id)?;
    let words = "the records are locked";
    world.queue.unreadable(words);
    let reason = refused(&retry(&world, &id))?;
    ensure!(
        reason.contains("cannot be read") && reason.contains(words),
        "the refusal names not the read and its words: {reason}"
    );
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    let now = ours(&world, &id)?;
    ensure_eq!(
        (now.id, now.submits, now.verdict, now.earlier),
        (was.id, was.submits, was.verdict, was.earlier),
        "submission 1"
    );
    world.queue.readable();
    world.settle(&id);
    open(&world, &id, 1)
}

fn an_inboxs_outcome_of_an_earlier_one(_: &()) -> Outcome {
    let world = World::new();
    let id = submitted(&world, vec![Plan::Hold, Plan::Hold])?;
    let first = ours(&world, &id)?.id.ok_or("no first entry")?;
    let location = world.held(&id).ok_or("no place")?.place.location;
    world.commit("fix/one", &["more.rs"]);
    // The inbox alone gives it: no read of the entry by its id answers.
    world
        .queue
        .refuse_entry_reads(Some("the records are locked"));
    retried(&world, &id)?;
    world.queue.leave_pending(
        &location,
        &first,
        SubmissionOutcome::Failed {
            words: FAILED.into(),
        },
    );
    world.queue.log.clear();
    world.store.refuse_writes_of(&id, true);
    world.settle(&id);
    world.store.refuse_writes_of(&id, false);
    ensure_eq!(world.queue.log.count("confirm"), 0, "confirms of no act");
    ensure_eq!(
        world.queue.pending(&location).len(),
        1,
        "the failure left pending"
    );
    world.settle(&id);
    ensure_eq!(
        ends(&world, &id),
        vec!["submission/1/failed".to_string()],
        "the submissions' ends"
    );
    ensure_eq!(
        world.queue.log.of("confirm"),
        vec![format!("confirm {first}:failed")],
        "the confirms"
    );
    ensure_eq!(world.queue.pending(&location), vec![], "left pending");
    open(&world, &id, 2)?;
    ensure_eq!(ours(&world, &id)?.send_backs, 0, "goings-back");
    Ok(())
}

fn an_outcome_of_no_submission_of_the_places(_: &()) -> Outcome {
    let world = World::new();
    let id = submitted(&world, vec![Plan::Hold])?;
    let location = world.held(&id).ok_or("no place")?.place.location;
    world.queue.leave_pending(
        &location,
        "999",
        SubmissionOutcome::Failed {
            words: FAILED.into(),
        },
    );
    world.settle(&id);
    ensure_eq!(
        world.queue.log.of("confirm"),
        vec!["confirm 999:failed".to_string()],
        "the confirms"
    );
    ensure_eq!(world.queue.pending(&location), vec![], "left pending");
    ensure_eq!(ends(&world, &id), Vec::<String>::new(), "the ends");
    ensure_eq!(notices(&world, "submission"), 0, "notices of a submission");
    open(&world, &id, 1)
}

fn a_decided_record_no_inbox_gives(_: &()) -> Outcome {
    let world = World::new();
    let id = change_at_verify(&world, "plan")?;
    world.queue.plan_submits(vec![Plan::Hold, Plan::Hold]);
    archive(&world, "plan");
    world.settle(&id);
    let place = world.held(&id).ok_or("the place is gone")?.place;
    let entry = ours(&world, &id)?.id.ok_or("no entry")?;
    // The record alone holds the failure: its outcome is off the inbox.
    let key = format!("{entry}:failed");
    world
        .queue
        .decide(REPOSITORY, "change/plan", Plan::Fail(FAILED.into()));
    world.queue.confirm(&place.place_ref(), &key);
    world.queue.log.clear();
    world.settle(&id);
    let held = world.held(&id).ok_or("the place is gone")?;
    ensure_eq!(held.submission.send_backs, 1, "goings-back");
    ensure_eq!(held.stages[1].starts, 2, "code's starts");
    let code = World::identity("change", "plan", "code", 2);
    let prompt = world.prompt(&id, &code).ok_or("no second code")?;
    ensure!(prompt.contains(FAILED), "the words are not in {prompt}");
    ensure_eq!(world.queue.log.count("confirm"), 0, "confirms");

    // The next inbox flume asks, as it submits the change anew, gives it.
    world.queue.leave_pending(
        &place.location,
        &entry,
        SubmissionOutcome::Failed {
            words: FAILED.into(),
        },
    );
    world.tick("change/plan", "plan", 2, 2);
    world.settle(&id);
    archive(&world, "plan");
    world.settle(&id);
    ensure_eq!(
        world.queue.log.of("confirm"),
        vec![format!("confirm {key}")],
        "the confirms"
    );
    open(&world, &id, 2)?;
    let held = world.held(&id).ok_or("the place is gone")?;
    ensure_eq!(held.submission.send_backs, 1, "goings-back after it");
    ensure_eq!(held.stages[1].starts, 2, "code's starts after it");
    ensure_eq!(
        ends(&world, &id),
        vec!["submission/1/failed".to_string()],
        "the submissions' ends"
    );
    Ok(())
}

fn an_entry_decided_after_a_lost_answer(_: &()) -> Outcome {
    for (plan, word) in [
        (Plan::Fail(FAILED.into()), "failed"),
        (Plan::Withdraw, "withdrawn"),
    ] {
        let world = World::new();
        world.queue.moves_on_its_own();
        let id = submitted(
            &world,
            vec![Plan::AnswerLost(Box::new(Plan::Request {
                then: Box::new(plan),
                to_place: false,
            }))],
        )?;
        ensure!(
            matches!(ours(&world, &id)?.verdict, Some(Verdict::Refused { .. })),
            "the submit is not read refused"
        );
        world
            .queue
            .take_in(REPOSITORY, "fix/one")
            .ok_or("no request to take in")?;
        world.queue.run_round(REPOSITORY, "main");
        world.settle(&id);
        let key = format!("submission/1/{word}");
        ensure_eq!(
            ends(&world, &id)
                .into_iter()
                .filter(|end| *end == key)
                .count(),
            1,
            format!("the ends {key}")
        );
        let held = world.held(&id).ok_or("the place is gone")?;
        match word {
            "failed" => ensure_eq!(
                (held.submission.send_backs, held.stages[0].starts),
                (1, 2),
                "goings-back and code's starts"
            ),
            _ => ensure!(
                held.submission.verdict == Some(Verdict::Withdrawn) && held.waiting.is_some(),
                "the fix waits not with the withdrawal: {:?}",
                held.submission
            ),
        }
        world.settle(&id);
        ensure_eq!(
            notices(&world, &format!("submission {word}")),
            1,
            format!("the notices of it {word}")
        );
        ensure_eq!(world.queue.given().len(), 1, "submits the queue was given");
    }
    Ok(())
}

/// The words of the wait of a place the merge queue holds nothing of.
const NOTHING: &str = "the merge queue holds nothing of its submission";

/// The state the place's line says.
fn line(world: &World, id: &PlaceId) -> Result<String, String> {
    Ok(world
        .engine()
        .line(id, None)
        .ok_or("the place has no line")?
        .state)
}

/// The place waits on its caller's retry of the submission, its words
/// holding each of `says`, and its line does not say submitted.
fn waits_on_its_caller(world: &World, id: &PlaceId, says: &[&str]) -> Outcome {
    let on = world
        .held(id)
        .ok_or("the place is gone")?
        .waiting
        .ok_or("the place waits on nobody")?
        .on;
    ensure_eq!(
        (on.act, on.stage.as_deref(), on.why),
        (Act::Retry, None, Waits::Submission),
        "the move waited on, its stage and why"
    );
    let words = on.words.unwrap_or_default();
    for say in says {
        ensure!(words.contains(say), "{say} is not in the wait's: {words}");
    }
    let line = line(world, id)?;
    ensure!(!line.contains("submitted"), "the line says {line}");
    Ok(())
}

/// The place's entry taken off the merge queue's records.
fn forget(world: &World, id: &PlaceId) -> Outcome {
    let entry = ours(world, id)?.id.ok_or("no entry")?;
    world.queue.forget_entry(REPOSITORY, &entry);
    Ok(())
}

fn nothing_in_the_merge_queue(_: &()) -> Outcome {
    let world = World::new();
    let id = submitted(&world, vec![Plan::Hold])?;
    ensure_eq!(line(&world, &id)?, "submitted", "the line once submitted");
    forget(&world, &id)?;
    world.settle(&id);
    waits_on_its_caller(&world, &id, &[NOTHING])?;
    ensure_eq!(notices(&world, "stalled"), 0, "stalls before its time");
    world.host.advance(5 * 60);
    for _ in 0..2 {
        world.settle(&id);
        ensure_eq!(notices(&world, "stalled"), 1, "the notices of the stall");
    }
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    Ok(())
}

fn a_merge_queue_that_does_not_answer(_: &()) -> Outcome {
    let world = World::new();
    let id = submitted(&world, vec![Plan::Hold])?;
    world.queue.unreadable("the merge queue is down");
    for _ in 0..12 {
        world.host.advance(5 * 60);
        world.settle(&id);
        ensure_eq!(line(&world, &id)?, "submitted", "the line");
    }
    ensure_eq!(notices(&world, "stalled"), 0, "the notices of a stall");
    Ok(())
}

fn a_hands_entry_ends_the_wait(_: &()) -> Outcome {
    let world = World::new();
    world.queue.moves_on_its_own();
    let id = submitted(&world, vec![Plan::Hold])?;
    forget(&world, &id)?;
    world.settle(&id);
    waits_on_its_caller(&world, &id, &[NOTHING])?;
    let entry =
        world
            .queue
            .hand_submission(REPOSITORY, "fix/one", "main", SubmissionState::Waiting);
    world.settle(&id);
    open(&world, &id, 1)?;
    ensure_eq!(ours(&world, &id)?.id, Some(entry.id), "its submission");
    ensure_eq!(line(&world, &id)?, "submitted", "the line");
    let held = world.held(&id).ok_or("the place is gone")?;
    world.queue.decide(REPOSITORY, "fix/one", Plan::Land);
    world.settle(&id);
    ensure_eq!(world.ended(&held), Some("landed".to_string()), "its end");
    ensure_eq!(world.queue.log.count("submit"), 1, "flume's submissions");
    Ok(())
}

fn a_submission_a_hands_replaced(_: &()) -> Outcome {
    let world = World::new();
    world.queue.moves_on_its_own();
    let id = submitted(&world, vec![Plan::Hold])?;
    world.queue.decide(REPOSITORY, "fix/one", Plan::Withdraw);
    let entry =
        world
            .queue
            .hand_submission(REPOSITORY, "fix/one", "main", SubmissionState::Waiting);
    for _ in 0..2 {
        world.settle(&id);
        open(&world, &id, 2)?;
        ensure_eq!(
            ours(&world, &id)?.id,
            Some(entry.id.clone()),
            "its submission"
        );
        ensure_eq!(
            ends(&world, &id),
            vec!["submission/1/withdrawn".to_string()],
            "the ends while the hand's is open"
        );
    }
    world.queue.decide(REPOSITORY, "fix/one", Plan::Withdraw);
    for _ in 0..2 {
        world.settle(&id);
        ensure_eq!(
            ends(&world, &id),
            vec![
                "submission/1/withdrawn".to_string(),
                "submission/2/withdrawn".to_string()
            ],
            "the ends once the hand's is withdrawn"
        );
    }
    ensure_eq!(world.queue.log.count("submit"), 1, "flume's submissions");
    Ok(())
}

fn a_landing_set_aside(_: &()) -> Outcome {
    for at_its_head in [true, false] {
        let world = World::new();
        let id = submitted(&world, vec![Plan::Hold])?;
        forget(&world, &id)?;
        world.queue.hand_landing(REPOSITORY, "fix/one", "main");
        if !at_its_head {
            world.commit("fix/one", &["more.rs"]);
        }
        let landed = entries(&world).pop().ok_or("no landed entry")?;
        // A submit whose answer names the entry before it alone.
        world.store.again(&id, |held| {
            held.submission.id = None;
            held.submission.before = Some(landed.id.clone());
        });
        let held = world.held(&id).ok_or("no place")?;
        world.settle(&id);
        if at_its_head {
            ensure_eq!(world.ended(&held), Some("landed".to_string()), "its end");
        } else {
            waits_on_its_caller(
                &world,
                &id,
                &[NOTHING, &format!("#{}", landed.id), "landed"],
            )?;
            ensure_eq!(world.ended(&held), None, "its end at another head");
        }
    }
    Ok(())
}

fn a_request_not_held(_: &()) -> Outcome {
    let world = World::new();
    world.queue.moves_on_its_own();
    let id = submitted(
        &world,
        vec![Plan::Request {
            then: Box::new(Plan::Hold),
            to_place: false,
        }],
    )?;
    let number = ours(&world, &id)?.request.ok_or("no request")?;
    let named = format!("#{number}");
    let reads = |count: usize, minute: u64| -> Outcome {
        world.status(&id)?;
        ensure_eq!(
            world.queue.log.count("read_request"),
            count,
            format!("reads of the request by minute {minute}")
        );
        Ok(())
    };
    world
        .queue
        .set_request(REPOSITORY, &number, RequestIs::Closed);
    world.host.advance(60);
    world.settle(&id);
    reads(0, 1)?;
    ensure_eq!(line(&world, &id)?, "submitted", "the line at one minute");
    world.host.advance(4 * 60);
    world.settle(&id);
    reads(1, 5)?;
    waits_on_its_caller(&world, &id, &[&named, "closed"])?;
    for (count, minute, is, says) in [
        (2, 10, RequestIs::Gone, "gone"),
        (3, 15, RequestIs::Draft, "draft"),
    ] {
        world.queue.set_request(REPOSITORY, &number, is);
        world.host.advance(5 * 60);
        world.settle(&id);
        reads(count, minute)?;
        waits_on_its_caller(&world, &id, &[&named, says])?;
    }
    world
        .queue
        .set_request(REPOSITORY, &number, RequestIs::Open);
    world.host.advance(5 * 60);
    world.settle(&id);
    reads(4, 20)?;
    ensure!(
        world
            .held(&id)
            .ok_or("the place is gone")?
            .waiting
            .is_none(),
        "the fix still waits"
    );
    ensure_eq!(line(&world, &id)?, "submitted", "the line once open again");
    Ok(())
}

/// The base place `train--spring`, its submission open.
fn spring_submitted(world: &World) -> Result<PlaceId, String> {
    world.keep_watch();
    let spring = spring(world)?;
    world.queue.plan_submits(vec![Plan::Hold]);
    retried(world, &spring)?;
    open(world, &spring, 1)?;
    Ok(spring)
}

fn a_launch_on_an_unheld_base_place(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_submitted(&world)?;
    let late = Launch {
        base: "train/spring".into(),
        ..launch("fix", "late", Some("mend it"))
    };
    let reason = refused(&world.engine().launch(&late))?;
    ensure!(
        reason.contains(&spring.to_string()) && reason.contains("submission is open"),
        "the refusal names not the open submission: {reason}"
    );
    forget(&world, &spring)?;
    world.settle(&spring);
    waits_on_its_caller(&world, &spring, &[NOTHING])?;
    launched(&world.engine().launch(&late))?;
    Ok(())
}

fn a_take_of_an_unheld_base_place(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_submitted(&world)?;
    let reason = refused(&take(&world, &spring))?;
    ensure!(
        reason.contains("submission") && reason.contains("open"),
        "the refusal names not the open submission: {reason}"
    );
    forget(&world, &spring)?;
    world.settle(&spring);
    waits_on_its_caller(&world, &spring, &[NOTHING])?;
    let answer = take(&world, &spring);
    ensure!(
        answer.refusal().is_none(),
        "the take was refused: {answer:?}"
    );
    ensure_eq!(takes(&world).len(), 1, "the takes logged");
    Ok(())
}

/// The words the scenarios' merge queue refuses a submit with.
const CLOSED: &str = "the queue is closed";

fn a_retry_the_merge_queue_refuses(_: &()) -> Outcome {
    let world = World::new();
    let id = submitted(
        &world,
        vec![Plan::Refuse("busy".into()), Plan::Refuse(CLOSED.into())],
    )?;
    let reason = refused(&retry(&world, &id))?;
    ensure!(
        reason.contains(CLOSED),
        "the refusal gives not the merge queue's words: {reason}"
    );
    ensure_eq!(world.queue.log.count("submit"), 2, "submissions");
    waits_on_its_caller(&world, &id, &[CLOSED])
}

fn a_retry_with_no_answer(_: &()) -> Outcome {
    let world = World::over_a_submitter();
    let submitter = world.submitter.clone().ok_or("the world's submitter")?;
    let fix = launch("fix", "one", Some("mend it"));
    launched(&world.engine.launch(&fix))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    deliver_fix(&world, &id);
    world.settle(&id);
    submitter.leave_unanswered(Some("the socket closed"));
    let reason = refused(&retry(&world, &id))?;
    ensure!(
        reason.contains("not known yet") && reason.contains("flume status"),
        "the refusal says not that it is not known: {reason}"
    );
    ensure!(
        !reason.contains("not made") && !reason.contains("nothing of the place"),
        "the refusal says that it was not made: {reason}"
    );
    Ok(())
}

fn a_retry_the_merge_queue_takes(_: &()) -> Outcome {
    let world = World::new();
    let id = submitted(
        &world,
        vec![
            Plan::Refuse(CLOSED.into()),
            Plan::Hold,
            Plan::ConflictAtSubmit(
                vec!["src/lib.rs".into()],
                "src/lib.rs conflicts with main".into(),
            ),
        ],
    )?;
    retried(&world, &id)?;
    open(&world, &id, 2)?;
    world.commit("fix/one", &["more.rs"]);
    retried(&world, &id)?;
    ensure_eq!(world.queue.log.count("submit"), 3, "submissions");
    ensure_eq!(
        ours(&world, &id)?.send_backs,
        1,
        "goings-back once it is decided at once"
    );
    Ok(())
}

/// The priority each submit the fake merge queue logged was made at, in
/// order.
fn submitted_priorities(world: &World) -> Vec<String> {
    world
        .queue
        .log
        .of("submit")
        .iter()
        .filter_map(|line| Some(line.rsplit_once(" at ")?.1.to_string()))
        .collect()
}

/// The place's caller sets its priority.
fn prioritised(world: &World, id: &PlaceId, priority: i64) -> Outcome {
    match world.engine().priority(id, priority).refusal() {
        Some(reason) => Err(format!("the priority {priority} was refused: {reason}")),
        None => Ok(()),
    }
}

fn each_submission_carries_its_priority(_: &()) -> Outcome {
    let world = World::new();
    let id = submitted_at(&world, 5, vec![Plan::Hold, Plan::Hold])?;
    prioritised(&world, &id, -2)?;
    world.commit("fix/one", &["more.rs"]);
    retried(&world, &id)?;
    ensure_eq!(
        submitted_priorities(&world),
        vec!["5", "-2"],
        "the fix's submits"
    );
    let world = World::new();
    world.keep_watch();
    let spring = spring(&world)?;
    prioritised(&world, &spring, 3)?;
    world.queue.plan_submits(vec![Plan::Refuse(CLOSED.into())]);
    refused(&retry(&world, &spring))?;
    ensure_eq!(
        world.queue.log.of("submit"),
        vec!["submit train/spring named at 3".to_string()],
        "the base place's submit"
    );
    let answer = take(&world, &spring);
    ensure!(
        answer.refusal().is_none(),
        "the take was refused: {answer:?}"
    );
    ensure_eq!(
        takes(&world),
        vec!["take main into train/spring at 3".to_string()],
        "the base place's take"
    );
    Ok(())
}

fn a_live_entrys_priority(_: &()) -> Outcome {
    let world = World::new();
    world.queue.give_open_entries_back();
    let id = submitted_at(&world, 5, vec![Plan::Hold])?;
    let first = ours(&world, &id)?.id;
    prioritised(&world, &id, 9)?;
    retried(&world, &id)?;
    ensure_eq!(
        submitted_priorities(&world),
        vec!["5", "5"],
        "the submits' priorities"
    );
    ensure_eq!(entries(&world).len(), 1, "the entries of the branch");
    ensure_eq!(ours(&world, &id)?.id, first, "the fix's submission");
    ensure_eq!(ends(&world, &id), Vec::<String>::new(), "the ends told");
    Ok(())
}

/// The hold of the scenarios, begun at `since`.
fn hold(since: Seconds) -> BranchHold {
    BranchHold {
        check: "root:format".into(),
        file: "src/lib.rs".into(),
        since,
    }
}

/// The words that name a hold on `branch`.
fn held_words(branch: &str) -> String {
    format!("{branch} is held, because the check root:format read src/lib.rs")
}

/// The entry of the place's own submission.
fn own_entry(world: &World, id: &PlaceId) -> Result<String, String> {
    ours(world, id)?.id.ok_or("no entry".into())
}

/// `main` held since `since`, keeping the place's own entry, which is
/// given.
fn main_held(world: &World, id: &PlaceId, since: Seconds) -> Result<String, String> {
    let entry = own_entry(world, id)?;
    world
        .queue
        .hold_branch(REPOSITORY, "main", &hold(since), &[&entry]);
    Ok(entry)
}

/// Every end recorded of a held branch, by its key, its notices to `ops`
/// one for each.
fn holds_told(world: &World, id: &PlaceId, branch: &str) -> Result<Vec<String>, String> {
    let told: Vec<String> = world
        .held(id)
        .ok_or("the place is gone")?
        .ends
        .iter()
        .filter(|end| matches!(end.of, EndOf::BranchHeld { .. }))
        .map(|end| end.of.end_key().to_string())
        .collect();
    ensure_eq!(
        notices(world, &held_words(branch)),
        told.len(),
        "the notices of the holds"
    );
    Ok(told)
}

/// The keys the merge queue was asked to confirm, in order.
fn confirms(world: &World) -> Vec<String> {
    world.queue.log.of("confirm")
}

fn told_once_and_the_work_waits(_: &()) -> Outcome {
    let world = World::new();
    let id = submitted_for(&world, &["ops", "boomdrive"], 0, vec![Plan::Hold])?;
    let starts = world.held(&id).ok_or("the place is gone")?.stages[0].starts;
    let entry = main_held(&world, &id, 100)?;
    let mut after = None;
    for settle in 1..=3 {
        world.settle(&id);
        ensure_eq!(
            holds_told(&world, &id, "main")?,
            vec!["branch-held/main/100".to_string()],
            format!("the ends of the hold after settle {settle}")
        );
        open(&world, &id, 1)?;
        ensure_eq!(line(&world, &id)?, "submitted", "the place's line");
        let held = world.held(&id).ok_or("the place is gone")?;
        ensure!(held.waiting.is_none(), "it waits: {:?}", held.waiting);
        ensure_eq!(
            (held.submission.send_backs, held.stages[0].starts),
            (0, starts),
            "goings-back and code's starts"
        );
        ensure!(held.fixes.is_empty(), "a fix: {:?}", held.fixes);
        let ends = held.ends.clone();
        if let Some(before) = after.replace(ends.clone()) {
            ensure_eq!(ends, before, format!("what settle {settle} recorded"));
        }
    }
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    noticed_and_read(&world, "branch-held/main/100", &held_words("main"))?;

    let held = world.held(&id).ok_or("the place is gone")?;
    let end = held
        .ends
        .iter()
        .find(|end| matches!(end.of, EndOf::BranchHeld { .. }))
        .ok_or("no end of the hold")?
        .clone();
    let pending = || end.pending(&held.place, &world.owing());
    ensure_eq!(
        pending(),
        vec!["ops".to_string(), "boomdrive".to_string()],
        "whom the end is owed"
    );
    let key = held.place.delivery_key(&end.of).ok_or("no delivery key")?;
    let recorded = world
        .delivery_events(&key)
        .into_iter()
        .filter(|event| matches!(event, weir_delivery::Event::Delivery(_)))
        .count();
    ensure_eq!(recorded, 1, "the deliveries under the key");
    world.confirm("ops", "fix--one", &["branch-held/main/100"])?;
    ensure_eq!(
        pending(),
        vec!["boomdrive".to_string()],
        "whom the end is owed once ops confirmed it"
    );

    world.queue.release_branch(REPOSITORY, "main");
    world.queue.plan_entry(&entry, Plan::Land);
    world.settle(&id);
    ensure!(
        entries(&world)
            .iter()
            .all(|entry| matches!(entry.state, SubmissionState::Landed { .. })),
        "the entry did not land: {:?}",
        entries(&world)
    );
    ensure_eq!(
        notices(&world, "submission landed"),
        1,
        "the notices of the landing"
    );
    ensure_eq!(
        notices(&world, &held_words("main")),
        1,
        "the notices of the hold after it"
    );
    Ok(())
}

fn a_second_hold(_: &()) -> Outcome {
    let world = World::new();
    let id = submitted(&world, vec![Plan::Hold])?;
    main_held(&world, &id, 100)?;
    world.settle(&id);
    world.reads("ops");
    world.queue.release_branch(REPOSITORY, "main");
    world.settle(&id);
    main_held(&world, &id, 200)?;
    for _ in 0..2 {
        world.settle(&id);
        ensure_eq!(
            holds_told(&world, &id, "main")?,
            vec![
                "branch-held/main/100".to_string(),
                "branch-held/main/200".to_string()
            ],
            "the ends of the two holds"
        );
    }
    open(&world, &id, 1)
}

fn a_submit_during_the_hold(_: &()) -> Outcome {
    let world = World::new();
    let id = submitted(&world, vec![Plan::Hold, Plan::Hold])?;
    let first = main_held(&world, &id, 100)?;
    world.settle(&id);
    world.commit("fix/one", &["more.rs"]);
    retried(&world, &id)?;
    let second = main_held(&world, &id, 100)?;
    ensure!(first != second, "the retry made no entry");
    world.settle(&id);
    ensure_eq!(
        holds_told(&world, &id, "main")?,
        vec!["branch-held/main/100".to_string()],
        "the ends of the hold"
    );
    ensure_eq!(
        confirms(&world),
        vec![
            format!("confirm {first}:held-100"),
            format!("confirm {second}:held-100")
        ],
        "the confirms"
    );
    open(&world, &id, 2)
}

fn a_hold_that_ended_unread(_: &()) -> Outcome {
    let world = World::new();
    let id = submitted(&world, vec![Plan::Hold])?;
    main_held(&world, &id, 100)?;
    world.queue.release_branch(REPOSITORY, "main");
    world.settle(&id);
    ensure_eq!(
        holds_told(&world, &id, "main")?,
        Vec::<String>::new(),
        "the ends of the hold"
    );
    ensure_eq!(confirms(&world), Vec::<String>::new(), "the confirms");
    open(&world, &id, 1)
}

fn a_notice_confirmed_once_told(_: &()) -> Outcome {
    let world = World::new();
    let id = submitted(&world, vec![Plan::Hold])?;
    let entry = main_held(&world, &id, 100)?;
    let location = world.held(&id).ok_or("the place is gone")?.place.location;
    let owed = || world.queue.pending(&location).len();
    let told = vec!["branch-held/main/100".to_string()];

    // Neither flume's store nor the place's held state takes a write.
    world.store.refuse_writes_of(&id, true);
    world
        .drive
        .refuse_delivery("branch-held/main/100", Some("the store is locked"));
    world.settle(&id);
    ensure_eq!(
        holds_told(&world, &id, "main")?,
        Vec::<String>::new(),
        "the ends while writes are refused"
    );
    ensure_eq!(confirms(&world), Vec::<String>::new(), "the confirms then");
    // The delivery is committed before the document's write, which is
    // refused still: the notice stays owed, and the end is told once.
    world.drive.refuse_delivery("branch-held/main/100", None);
    world.settle(&id);
    ensure_eq!(
        confirms(&world),
        Vec::<String>::new(),
        "the confirms while the document's write is refused"
    );
    world.store.refuse_writes_of(&id, false);

    world.queue.refuse_confirms(Some("the records are locked"));
    world.settle(&id);
    ensure_eq!(holds_told(&world, &id, "main")?, told, "the end once told");
    ensure_eq!(owed(), 1, "the notices owed while confirms are refused");

    world.queue.refuse_confirms(None);
    world.queue.log.clear();
    world.settle(&id);
    ensure_eq!(owed(), 0, "the notices owed once confirms are taken");
    ensure_eq!(
        confirms(&world),
        vec![format!("confirm {entry}:held-100")],
        "the confirms once taken"
    );
    ensure_eq!(holds_told(&world, &id, "main")?, told, "the end after it");
    Ok(())
}

fn a_notice_past_what_was_not_read(_: &()) -> Outcome {
    let told = vec!["branch-held/main/100".to_string()];
    let world = World::new();
    let id = submitted(&world, vec![Plan::Hold])?;
    let entry = main_held(&world, &id, 100)?;
    world
        .queue
        .refuse_branch(REPOSITORY, "bolt/x", "its policy cannot be read");
    world.settle(&id);
    ensure_eq!(
        holds_told(&world, &id, "main")?,
        told,
        "the end of the hold"
    );
    ensure_eq!(
        confirms(&world),
        Vec::<String>::new(),
        "the confirms beside a branch passed over"
    );
    world.queue.read_branch(REPOSITORY, "bolt/x");
    world.settle(&id);
    ensure_eq!(
        confirms(&world),
        vec![format!("confirm {entry}:held-100")],
        "the confirms once each branch is read"
    );
    ensure_eq!(holds_told(&world, &id, "main")?, told, "the end after it");

    let world = World::new();
    let id = submitted(&world, vec![Plan::Hold, Plan::Hold])?;
    let first = own_entry(&world, &id)?;
    world.commit("fix/one", &["more.rs"]);
    world.queue.decide_at_next_submit(Plan::Fail(FAILED.into()));
    world
        .drive
        .refuse_delivery("submission/1/failed", Some("the store is locked"));
    retried(&world, &id)?;
    let second = main_held(&world, &id, 100)?;
    world.settle(&id);
    ensure_eq!(
        holds_told(&world, &id, "main")?,
        told,
        "the end of the hold"
    );
    ensure_eq!(
        (ends(&world, &id), confirms(&world)),
        (vec![], vec![]),
        "the submissions' ends and the confirms while the failure is not written"
    );
    world.reads("ops");
    world.drive.refuse_delivery("submission/1/failed", None);
    world.settle(&id);
    ensure_eq!(
        ends(&world, &id),
        vec!["submission/1/failed".to_string()],
        "the submissions' ends"
    );
    ensure_eq!(
        notices(&world, "earlier submission 1 failed"),
        1,
        "the notices of the failure"
    );
    ensure_eq!(
        confirms(&world),
        vec![
            format!("confirm {first}:failed"),
            format!("confirm {second}:held-100")
        ],
        "the confirms"
    );
    ensure_eq!(holds_told(&world, &id, "main")?, told, "the end after it");
    open(&world, &id, 2)
}

/// settling's "Nothing heard" and "A settle that names no place".
fn nothing_submitted_asks_nothing(_: &()) -> Outcome {
    let world = World::new();
    world.keep_watch();
    world.queue.hear_nothing();
    let id = fix_begun(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    world.terminal.set_state(&code, AgentState::Working);
    world.queue.log.clear();
    world.settle(&id);
    deliver_fix(&world, &id);
    world.queue.hand_landing(REPOSITORY, "fix/one", "main");
    world.settle(&id);
    ensure_eq!(
        world.queue.asks(),
        Vec::<String>::new(),
        "asked of a fix at work"
    );
    ensure!(world.held(&id).is_some(), "the fix at work is gone");
    world.terminal.set_state(&code, AgentState::Waiting);
    world.settle(&id);
    ensure_eq!(world.queue.log.count("submit"), 0, "submissions");
    ensure!(world.held(&id).is_none(), "the landed fix is kept");

    let world = World::new();
    world.keep_watch();
    world.queue.hear_nothing();
    for name in ["one", "two", "three"] {
        fix_begun(&world, name)?;
    }
    let landed = World::id("fix", "two");
    deliver_fix(&world, &landed);
    world.queue.hand_landing(REPOSITORY, "fix/two", "main");
    world.queue.log.clear();
    world.engine().settle(None);
    ensure_eq!(
        world.queue.asks(),
        vec![
            format!("read_submission {REPOSITORY} fix/one fix/three fix/two"),
            // The landed fix is removed, and flume host releases its claim of
            // the worktree before that (a-worktree-names-its-one-submitter).
            format!("release_worktree {}", landed.0),
        ],
        "asked by a settle that names no place"
    );
    ensure!(world.held(&landed).is_none(), "the landed fix is kept");
    for name in ["one", "three"] {
        ensure!(
            world.held(&World::id("fix", name)).is_some(),
            "the fix {name} is gone"
        );
    }
    Ok(())
}

/// settling's "Heard, then not heard".
fn what_was_heard_is_read(_: &()) -> Outcome {
    for hears in [true, false] {
        let world = World::new();
        world.queue.moves_on_its_own();
        let id = submitted(&world, vec![Plan::Hold])?;
        if !hears {
            world.queue.hear_nothing();
        }
        for settle in ["first", "second"] {
            world.queue.log.clear();
            world.settle(&id);
            ensure_eq!(
                world.queue.log.count("read_submission"),
                usize::from(!hears),
                format!("reads of the {settle} settle where it hears: {hears}")
            );
        }
        let held = world.held(&id).ok_or("the open fix is gone")?;
        world.queue.decide(REPOSITORY, "fix/one", Plan::Land);
        world.queue.log.clear();
        world.settle(&id);
        ensure_eq!(
            world.ended(&held),
            Some("landed".to_string()),
            format!("its end where it hears: {hears}")
        );
        ensure_eq!(world.queue.log.count("submit"), 0, "submissions anew");
        ensure!(world.held(&id).is_none(), "the landed fix is kept");
    }
    Ok(())
}

fn a_requests_entry_held(_: &()) -> Outcome {
    let world = World::new();
    let id = submitted(
        &world,
        vec![Plan::Request {
            then: Box::new(Plan::Hold),
            to_place: false,
        }],
    )?;
    world
        .queue
        .take_in(REPOSITORY, "fix/one")
        .ok_or("no request to take in")?;
    world.settle(&id);
    world.queue.log.clear();
    world.settle(&id);
    // The hold moves main's records, so what is heard of them is read once.
    let but_the_records = || {
        let mut calls = world.queue.log.calls();
        calls.retain(|call| !call.starts_with("status "));
        calls
    };
    let unheld = but_the_records();
    main_held(&world, &id, 100)?;
    for settle in ["the first", "the second"] {
        world.queue.log.clear();
        world.settle(&id);
        ensure_eq!(
            but_the_records(),
            unheld,
            format!("the calls of {settle} settle of the hold")
        );
        ensure_eq!(
            holds_told(&world, &id, "main")?,
            vec!["branch-held/main/100".to_string()],
            "the ends of the hold"
        );
    }
    ensure!(
        !unheld.iter().any(|call| call.starts_with("confirm")),
        "a confirm: {unheld:?}"
    );
    open(&world, &id, 1)
}

fn a_base_places_submission_held(_: &()) -> Outcome {
    let world = World::new();
    world.keep_watch();
    let spring = spring_mended(&world, None)?;
    world.queue.plan_submits(vec![Plan::Hold]);
    retried(&world, &spring)?;
    main_held(&world, &spring, 100)?;
    for _ in 0..2 {
        world.settle(&spring);
        ensure_eq!(
            holds_told(&world, &spring, "main")?,
            vec!["branch-held/main/100".to_string()],
            "the ends of the hold"
        );
        open(&world, &spring, 1)?;
    }
    let held = world.held(&spring).ok_or("the place is gone")?;
    ensure!(held.fixes.is_empty(), "a fix: {:?}", held.fixes);
    ensure_eq!(confirms(&world), Vec::<String>::new(), "the confirms");
    Ok(())
}

fn a_base_places_take_held(_: &()) -> Outcome {
    let world = World::new();
    world.keep_watch();
    let spring = spring_mended(&world, None)?;
    world.commit("main", &["CHANGELOG.md"]);
    world.queue.plan_takes(vec![Plan::Hold]);
    if let Some(reason) = take(&world, &spring).refusal() {
        return Err(format!("the take was refused: {reason}"));
    }
    let held_take = || {
        world
            .held(&spring)
            .map(|held| held.take)
            .ok_or("the place is gone".to_string())
    };
    let entry = held_take()?.id.ok_or("the take has no entry")?;
    world
        .queue
        .hold_branch(REPOSITORY, "train/spring", &hold(100), &[&entry]);
    for _ in 0..2 {
        world.settle(&spring);
        ensure_eq!(
            holds_told(&world, &spring, "train/spring")?,
            vec!["branch-held/train/spring/100".to_string()],
            "the ends of the hold"
        );
        let take = held_take()?;
        ensure!(
            take.open() && take.verdict.is_none(),
            "the take is not open: {take:?}"
        );
    }
    world.queue.release_branch(REPOSITORY, "train/spring");
    world
        .queue
        .decide_take(REPOSITORY, "train/spring", Plan::Land);
    world.settle(&spring);
    ensure!(
        matches!(held_take()?.verdict, Some(Verdict::Landed { .. })),
        "the take did not land: {:?}",
        held_take()?
    );
    let held = world.held(&spring).ok_or("the place is gone")?;
    ensure!(held.fixes.is_empty(), "a fix: {:?}", held.fixes);
    ensure_eq!(
        holds_told(&world, &spring, "train/spring")?.len(),
        1,
        "the ends of the hold after the landing"
    );
    Ok(())
}

fn status_shows_the_hold(_: &()) -> Outcome {
    let world = World::new();
    let id = submitted(&world, vec![Plan::Hold])?;
    main_held(&world, &id, 100)?;
    let shown = || -> Result<(serde_json::Value, String), String> {
        let status = world.status(&id)?;
        let state = status.line.state.clone();
        let json = serde_json::to_value(&status).map_err(|error| error.to_string())?;
        let submission = &json["submission"]["read"]["found"]["submission"];
        ensure_eq!(submission["state"], "waiting", "the submission's state");
        Ok((submission["branch_hold"].clone(), state))
    };
    ensure_eq!(
        shown()?,
        (
            serde_json::json!({
                "check": "root:format", "file": "src/lib.rs", "since": 100
            }),
            "submitted".to_string()
        ),
        "the hold and the line while it stands"
    );
    world.queue.release_branch(REPOSITORY, "main");
    ensure_eq!(
        shown()?,
        (serde_json::Value::Null, "submitted".to_string()),
        "the hold and the line once it ended"
    );
    Ok(())
}
