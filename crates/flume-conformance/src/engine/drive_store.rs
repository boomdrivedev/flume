//! flume's store for the host's drive, the world's fake drive store: a
//! place's launch, its end, each run of its stages and each end of a run
//! and each question that it asks, committed by the writes that make them,
//! and held to agree with status at each step of a place's life
//! (each-tool-keeps-its-own-store-for-each-drive,
//! each-event-of-a-place-holds-its-own-facts,
//! each-place-is-a-state-machine-built-from-its-events,
//! a-place-is-named-in-flumes-store-by-its-trace).

use super::account_pools::{begun_fix, fill_first_at_homes, stops_at_limit};
use super::caller_waits::stall_and_settle;
use super::carried_conversations::{
    afresh_after, carried, carries_lost, carries_to, lost_with_host, resumed_prompt, start_of,
    talk, talking,
};
use super::restart::{brought_back_bare, starting_when_stopped};
use super::selected::{
    PLACE_ENDED, PLACE_LAUNCHED, PLACE_PRIORITY_CHANGED, QUESTION_ASKED, ROOM_WAITS,
    ROOM_WAIT_BEGAN, ROOM_WAIT_ENDED, STAGE_ENDED, STAGE_STARTED,
};
use super::settling::{fix_begun, write_change};
use super::world::{kind, launch, launched, refused, stage, World, CALLER, REPOSITORY};
use crate::kept::Kept;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::drive;
use flume_core::machine::words::{clean, Known};
use flume_core::{Answer, Answering, PlaceStatus, Retry};
use flume_fakes::{FakeAgent, FakeDriveStore, Plan};
use flume_seams::*;
use std::sync::{Arc, Mutex};

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "drive store: a launch reaches the store under its trace's id, the store_id status gives it, with no settle",
            cites: &["56", "102", "103"],
            run: a_launch_reaches_the_store,
        },
        Scenario {
            name: "drive store: places of two repositories, one naming a drive, go to the host's one drive, flume_local, on a host whose attachments name no drive",
            cites: &["56", "102"],
            run: two_repositories_one_store,
        },
        Scenario {
            name: "drive store: a place of an attached drive and a place of none each go with their runs to the store of their own drive alone",
            cites: &["7", "30", "102"],
            run: two_places_of_two_drives,
        },
        Scenario {
            name: "drive store: the drop of a place of an attached drive commits its PlaceEnded in that drive's store alone",
            cites: &["52", "63", "102"],
            run: an_end_goes_to_its_places_drive,
        },
        Scenario {
            name: "drive store: status joins a place of an attached drive and a place of local each with its launch from the store of its own drive",
            cites: &["56", "102"],
            run: status_joins_each_place_with_its_own_store,
        },
        Scenario {
            name: "drive store: a stop-short of a place of an attached drive and of a place of local is each a question in the store of its own place's drive",
            cites: &["42", "103"],
            run: each_drives_places,
        },
        Scenario {
            name: "drive store: a place that this host lets go of is kept in the store, and a later settle commits nothing of it",
            cites: &["102", "103"],
            run: a_removed_place,
        },
        Scenario {
            name: "drive store: a settle of a place where nothing new happens commits nothing",
            cites: &["103"],
            run: nothing_differs,
        },
        Scenario {
            name: "drive store: a settle after flume host restarts, of a place where nothing new happens, commits nothing",
            cites: &["77", "102"],
            run: a_restart_commits_nothing,
        },
        Scenario {
            name: "drive store: a stop-short that the store refuses is refused and leaves nothing of it, the refusal in flume host's log, and the agent's next one is committed whole",
            cites: &["42", "102", "103"],
            run: a_refused_stop_short,
        },
        Scenario {
            name: "drive store: a settle's commit of a lost stage that the store refuses leaves nothing of it, the refusal in flume host's log, and the next settle commits it whole",
            cites: &["102", "103"],
            run: a_refused_commit_tried_again,
        },
        Scenario {
            name: "drive store: a place whose commits are refused holds back no other in one settle of every place, and the next records it",
            cites: &["102", "103"],
            run: a_refused_place_holds_back_no_other,
        },
        Scenario {
            name: "drive store: a stop-short needing an answer is a question in the commit of its run's end, then holds the answer and who gave it",
            cites: &["42", "43"],
            run: a_stop_short_asked_and_answered,
        },
        Scenario {
            name: "drive store: a stop-short needing an answer is asked once, in the commit of its run's end, taking answer, retry, drop and ask, and a later settle asks it no more",
            cites: &["42", "56", "130"],
            run: a_question_asked,
        },
        Scenario {
            name: "drive store: a lost code stage retried by flume retry ends its wait before its run 2 starts, and its wait's question stays in the store by its id as asked, with no answer, while status asks it no more",
            cites: &["45", "49", "130"],
            run: a_wait_that_moved_on,
        },
        Scenario {
            name: "drive store: a lost code stage is one question keyed by its wait with the words lost, and its stall asks none of its own",
            cites: &["45", "130"],
            run: a_lost_agent_and_its_stall,
        },
        Scenario {
            name: "drive store: a code stage its kind has wait is a question with the line's word and the wait's words",
            cites: &["47", "130"],
            run: a_kinds_waits_words,
        },
        Scenario {
            name: "drive store: a first stage whose readiness fails again at another step on a retry keeps its question and its id, status giving the new words and the store those first asked",
            cites: &["12", "49"],
            run: a_readiness_that_fails_again,
        },
        Scenario {
            name: "drive store: a statechart decision is a question by its id, then holds its answer",
            cites: &["176", "43"],
            run: a_statechart_decision,
        },
        Scenario {
            name: "drive store: a fix's delivered code stage holds run 1 with one end delivered, its landing ends the place, and the submission makes no end",
            cites: &["43", "176"],
            run: a_delivery_and_a_landing,
        },
        Scenario {
            name: "drive store: a place tidied with an end pending stays one place under its id, with its end",
            cites: &["62", "43"],
            run: tidied_with_an_end_pending,
        },
        Scenario {
            name: "drive store: a location launched again is a new place beside the first, which keeps its end",
            cites: &["62", "56"],
            run: a_location_launched_again,
        },
        Scenario {
            name: "drive store: a launch commits PlaceLaunched before its worktree is made",
            cites: &["2", "56", "102"],
            run: a_launch_commits_before_it_makes,
        },
        Scenario {
            name: "drive store: a launch the store refuses is refused with the store's words, writing no document and making nothing",
            cites: &["2", "56", "102"],
            run: a_launch_the_store_refuses,
        },
        Scenario {
            name: "drive store: a launch whose worktree the place seam refuses ends refused in the store, and no place of it stands on the host",
            cites: &["2", "56", "102"],
            run: a_refused_make_ends_refused,
        },
        Scenario {
            name: "drive store: a drop commits PlaceEnded dropped before its agent is closed, and a drop repeated holds one PlaceEnded",
            cites: &["52", "63", "102"],
            run: a_drop_commits_before_it_closes,
        },
        Scenario {
            name: "drive store: a drop of an agent that is not quiet, unforced, is refused and commits no PlaceEnded",
            cites: &["52", "63", "102"],
            run: a_drop_not_quiet_commits_nothing,
        },
        Scenario {
            name: "drive store: a landing ends the place landed with its commit, in the store and in status",
            cites: &["43", "63", "102"],
            run: a_landing_ends_landed,
        },
        Scenario {
            name: "drive store: a landing the store refuses keeps the place live, and the next settle reads it again and ends it landed",
            cites: &["43", "63", "102", "133"],
            run: a_landing_the_store_refuses,
        },
        Scenario {
            name: "drive store: a start commits StageStarted of its run in the write of the start, before the terminal's open",
            cites: &["30", "48", "102"],
            run: a_start_commits_its_run_first,
        },
        Scenario {
            name: "drive store: a retry's start the store refuses answers the store's words, opens nothing and leaves the stage waiting to start, and the next settle starts it",
            cites: &["30", "48", "102"],
            run: a_start_the_store_refuses,
        },
        Scenario {
            name: "drive store: a start whose wait for room the store refuses too writes no wait and answers the store's words, and the next settle starts the stage, whichever act started it",
            cites: &["30", "48", "102"],
            run: a_start_whose_wait_the_store_refuses,
        },
        Scenario {
            name: "drive store: a lost conversation's retry whose start and wait the store refuses keeps the conversation and the retry's words, and the next settle carries it on",
            cites: &["30", "48", "77", "102"],
            run: a_lost_conversations_retry_the_store_refuses,
        },
        Scenario {
            name: "drive store: a retry beside an agent left in its pane whose start and wait the store refuses opens no agent beside it at the next settle, and starts once it exits",
            cites: &["30", "49", "77", "102"],
            run: a_retry_beside_a_left_agent_the_store_refuses,
        },
        Scenario {
            name: "drive store: a start after an agent stopped at its limit, an uncarried start or an unsettled one, refused whole by the store, is made at the next settle with what it was to carry",
            cites: &["30", "48", "102"],
            run: a_start_after_an_ended_agent_the_store_refuses,
        },
        Scenario {
            name: "drive store: each reader of a place whose current stage stands not reached answers of it as it stands",
            cites: &["48", "56", "102"],
            run: each_reader_of_a_stage_not_reached,
        },
        Scenario {
            name: "drive store: a launch whose first start the store refuses leaves its first stage waiting to start, and the next settle starts it",
            cites: &["30", "48", "102"],
            run: a_launchs_start_the_store_refuses,
        },
        Scenario {
            name: "drive store: a fix round whose start the store refuses leaves code waiting to start with the merge queue's words, and the next settle starts it with them",
            cites: &["30", "102", "112"],
            run: a_fix_rounds_start_the_store_refuses,
        },
        Scenario {
            name: "drive store: a standing role woken whose start the store refuses leaves its talk waiting to start, and the next settle starts it",
            cites: &["30", "102", "193"],
            run: a_standing_roles_start_the_store_refuses,
        },
        Scenario {
            name: "drive store: a statechart session whose start the store refuses waits to start, and the next settle starts it",
            cites: &["30", "102", "175"],
            run: a_sessions_start_the_store_refuses,
        },
        Scenario {
            name: "drive store: a resume of a hibernated stage goes on with its run, and the store holds one run of it",
            cites: &["48", "213"],
            run: a_resume_holds_one_run,
        },
        Scenario {
            name: "drive store: a run's end is committed, StageEnded delivered as end 1 of run 1, in the write that records it",
            cites: &["43", "102", "103"],
            run: an_end_commits_first,
        },
        Scenario {
            name: "drive store: a run kept open that stops short twice holds two ends, each ended-short, numbered 1 and 2",
            cites: &["42", "43", "198"],
            run: a_run_stops_short_twice,
        },
        Scenario {
            name: "drive store: an end the store refuses is recorded by no write until a settle once the store takes commits again",
            cites: &["43", "102", "133"],
            run: an_end_the_store_refuses,
        },
        Scenario {
            name: "drive store: two settles of one end, the second within the first's write, commit one end of the run and record it once",
            cites: &["43", "75", "103"],
            run: two_settles_of_one_end,
        },
        Scenario {
            name: "drive store: status and the store agree after each step of a fix from its launch to its landing and tidy",
            cites: &["56", "62", "43"],
            run: a_fix_through_its_life,
        },
        Scenario {
            name: "drive store: status and the store agree on a command stage's run that fails, and on its retried run that delivers",
            cites: &["56", "102", "224"],
            run: a_command_stage_fails_then_delivers,
        },
        Scenario {
            name: "drive store: a caller's launch and a role's run each commit v10.PlaceLaunched with the place's stream and priority in its first write",
            cites: &["2", "7", "56", "102", "193"],
            run: a_callers_launch_and_a_roles_run,
        },
        Scenario {
            name: "drive store: a priority raised commits PlacePriorityChanged in the write of the priority, and the same priority again commits nothing",
            cites: &["7", "70", "102"],
            run: a_priority_raised,
        },
        Scenario {
            name: "drive store: a priority the store refuses is refused with the store's words, and the place keeps its priority",
            cites: &["7", "70", "102"],
            run: a_priority_the_store_refuses,
        },
        Scenario {
            name: "drive store: a stage that comes to wait for room commits StageStartDelayed at the since status gives it in the write of its wait, and the store holds the wait open",
            cites: &["46", "70", "102"],
            run: a_stage_that_comes_to_wait,
        },
        Scenario {
            name: "drive store: a wait for room that ends in its stage's start commits StageStartDelayEnded and StageStarted in the write of the start, and the store holds the wait ended",
            cites: &["31", "46", "70", "102"],
            run: a_wait_that_ends_in_a_start,
        },
        Scenario {
            name: "drive store: a retry of a code stage that waits for room ends its wait before its fresh run waits again, each retry a wait of its own, and the one agent that starts carries the last retry's words alone",
            cites: &["30", "46", "49", "70", "102"],
            run: a_retry_replaces_a_wait,
        },
        Scenario {
            name: "drive store: a statechart session that waits for room once its stage passed under a join of any has its wait ended before the next stage's session starts",
            cites: &["30", "46", "70", "175"],
            run: a_passed_stages_wait_ends_before_the_next_starts,
        },
        Scenario {
            name: "drive store: a drop of a fix whose code stage waits for room ends the place dropped and the stage's wait",
            cites: &["46", "52", "63", "102"],
            run: a_wait_that_ends_with_its_place,
        },
        Scenario {
            name: "drive store: a wait for room's begin the store refuses writes nothing of its write, and the next settle once the store takes it records the wait",
            cites: &["46", "70", "102", "133"],
            run: a_begin_the_store_refuses,
        },
        Scenario {
            name: "drive store: a run's start says it runs an agent",
            cites: &["30", "102"],
            run: a_runs_start_says_it_runs_an_agent,
        },
        Scenario {
            name: "drive store: status and the store agree on a waiting place's stream, priority and open waits at each step of its life",
            cites: &["7", "46", "56", "70", "102"],
            run: through_a_waiting_places_life,
        },
        Scenario {
            name: "drive store: status and the store agree on a fix launched in work at each step of a live control's move of it to personal, both giving it personal once the move is done, and the store's launch of it keeping work",
            cites: &["70", "143", "102"],
            run: through_a_move_over_the_fakes,
        },
    ]
}

fn a_command_stage_fails_then_delivers(_: &()) -> Outcome {
    use super::command_stages::{
        command_stage, exits, launcher_says, the_move, update_launch, update_of, MOVE, PARAMS,
        UPDATE,
    };
    let world = World::new();
    world.queue.plan_submits(vec![Plan::Hold]);
    world.kinds.set_kinds(
        REPOSITORY,
        vec![update_of(
            UPDATE,
            command_stage(
                CommandProgram::Repository(MOVE.into()),
                &["--level", "{{params}}"],
                Some(0),
            ),
        )],
    );
    launched(&world.engine.launch(&update_launch("a", Some(PARAMS))))?;
    let id = World::id("update", "a");
    launcher_says(&world, "a", 1, 1, true);
    exits(&world, "a", 1, 1, 2);
    world.settle(&id);
    ensure_eq!(
        the_move(&world, "a", 1)?.state,
        StageState::Failed,
        "the move's first run"
    );
    kept_and_agreeing(&world, "once the move's run failed")?;
    let ends = |world: &World| -> Result<Vec<(i64, Vec<String>)>, String> {
        let place = one_place(&world.drive)?;
        let stage = place
            .stage("main.move#1/1")
            .ok_or("the store holds no move")?;
        Ok(stage
            .runs
            .iter()
            .map(|run| {
                let ends = run.ends.iter().map(|end| end.outcome.clone()).collect();
                (run.run, ends)
            })
            .collect())
    };
    ensure_eq!(
        ends(&world)?,
        vec![(1, vec!["failed".to_string()])],
        "the store's runs of the move once it failed"
    );
    let retried = world.engine.retry(
        &id,
        flume_core::Retry::Stage("main.move".into()),
        None,
        false,
    );
    ensure!(
        retried.refusal().is_none(),
        "the retry was refused: {retried:?}"
    );
    launcher_says(&world, "a", 1, 2, true);
    world.commit("update/a", &["pins.lock"]);
    exits(&world, "a", 1, 2, 0);
    world.settle(&id);
    ensure_eq!(
        the_move(&world, "a", 1)?.state,
        StageState::Delivered,
        "the move's retried run"
    );
    kept_and_agreeing(&world, "once the retried run delivered")?;
    ensure_eq!(
        ends(&world)?,
        vec![
            (1, vec!["failed".to_string()]),
            (2, vec!["delivered".to_string()]),
        ],
        "the store's runs of the move once its retried run delivered"
    );
    Ok(())
}

/// A place's end as its phase gives it. For a phase that is over, gone or
/// tidied, it gives why the work is over and the commit that landed. It is
/// none for a phase that is making or live. A phase holds no time of its
/// end, so the end's time is blank
/// (each-place-is-a-state-machine-built-from-its-events).
fn ended_of_phase(phase: &Phase) -> Option<EndedFacts> {
    let over = match phase {
        Phase::Making { .. } | Phase::Live => return None,
        Phase::Over { over, .. } | Phase::Gone { over, .. } | Phase::Tidied { over, .. } => over,
    };
    let commit = match over {
        Over::Landed { commit } => Some(commit.0.clone()),
        Over::Dropped | Over::Done => None,
    };
    Some(EndedFacts {
        outcome: over.word().to_string(),
        commit,
        ended_at: String::new(),
        launch_id: None,
        reason: None,
        head: None,
    })
}

/// What status gives of a place, read for the store: the facts its
/// answer gives of the place, by its `store_id`, so a reader of `flume
/// status` and of the store can hold the two alike: each stage with a run
/// for each of its starts, and each run's ends from status's ends of its
/// stage and start whose state ends a run, in order; its stream now, its
/// priority, and each stage that waits for room while the place is making
/// or live, as an open wait; none for a place status gives no `store_id`.
/// Status gives no time, no run's id and no launch's stream, so those stay
/// blank here and out of [`agreeing`]. The facts come with the
/// drive status gives the place, whose store holds it
/// (a-place-is-named-in-flumes-store-by-its-trace,
/// a-places-drive-is-the-one-its-launch-names).
pub fn facts_of_status(status: &PlaceStatus) -> Option<(String, PlaceFacts)> {
    let id = status.store_id.as_ref()?;
    let launch = LaunchFacts {
        name: status.name.clone(),
        kind: status
            .identity
            .clone()
            .unwrap_or_else(|| status.kind.clone()),
        repository: status.address.clone(),
        branch: status.branch.clone(),
        base: status.base.clone(),
        launched_at: String::new(),
        stream: None,
        priority: None,
        launch_id: status.launch_id.clone(),
        elaboration: None,
    };
    let mut facts = PlaceFacts::launched(id, None, launch);
    facts.stream = Some(status.stream.name.clone());
    facts.ended = ended_of_phase(&status.phase).map(|ended| EndedFacts {
        launch_id: status.launch_id.clone(),
        ..ended
    });
    facts.priority = Some(status.priority);
    if matches!(status.phase, Phase::Making { .. } | Phase::Live) {
        facts.waits = status
            .stages
            .iter()
            .filter(|stage| stage.state == StageState::WaitingForRoom)
            .map(|stage| RoomWaitFacts {
                stage: stage.name.clone(),
                began_at: String::new(),
                ended_at: None,
            })
            .collect();
        facts.waits.sort_by(|a, b| a.stage.cmp(&b.stage));
    }
    let mut stages: Vec<StageFacts> = status
        .stages
        .iter()
        .filter(|stage| stage.starts > 0)
        .map(|stage| StageFacts {
            name: stage.name.clone(),
            runs: (1..=stage.starts)
                .map(|run| RunFacts {
                    run_id: String::new(),
                    run: i64::from(run),
                    started_at: String::new(),
                    ends: status
                        .ends
                        .iter()
                        .filter_map(|end| match &end.end.of {
                            EndOf::Stage {
                                stage: of,
                                start,
                                state,
                                ..
                            } if of == &stage.name && *start == run && state.ends_a_run() => {
                                Some(state.word().to_string())
                            }
                            _ => None,
                        })
                        .zip(1..)
                        .map(|(outcome, end)| RunEndFacts {
                            end,
                            outcome,
                            ended_at: String::new(),
                        })
                        .collect(),
                })
                .collect(),
        })
        .collect();
    stages.sort_by(|a, b| a.name.cmp(&b.name));
    facts.stages = stages;
    // Status gives no launch's time, and the agreement reads no question's
    // id or time, so a decision with no since is read at 0.
    let mut questions: Vec<drive::HeldQuestion> = status
        .ends
        .iter()
        .filter_map(|end| drive::stop_short_question(id, &end.end))
        .collect();
    if let Some(chart) = &status.statechart {
        let answers: Vec<AnswerGiven> = chart
            .answers
            .iter()
            .map(|answer| answer.given.clone())
            .collect();
        let applied = |given: &AnswerGiven| {
            chart
                .answers
                .iter()
                .any(|answer| answer.given.id == given.id && answer.applied)
        };
        questions.extend(drive::decision_questions(
            id,
            0,
            &chart.decisions,
            &answers,
            &applied,
        ));
    }
    // The question the place waits on: the stop-short or the decision it
    // waits on, open; else the wait's own.
    let waited = |question: &drive::HeldQuestion, on: &WaitingOn| {
        question.facts.answer.is_none()
            && match &question.asked {
                drive::Asked::StopShort { stage, .. } => {
                    on.why == Waits::Answer && on.stage.as_ref() == Some(stage)
                }
                drive::Asked::Decision { region } => {
                    on.why == Waits::Decision && on.stage.as_ref() == Some(region)
                }
                drive::Asked::Wait => false,
            }
    };
    if let Some(on) = &status.waiting_on {
        let mut asked = false;
        for question in &mut questions {
            if waited(question, on) {
                asked = true;
            }
        }
        if !asked && on.why != Waits::Decision {
            questions.extend(drive::wait_question(id, on).map(|mut question| {
                question.facts.moves = drive::moves_now(true, false, false, Some(on));
                question
            }));
        }
    }
    let questions = questions
        .into_iter()
        .map(|question| question.facts)
        .collect();
    facts.questions = drive::by_key(questions, |question| &question.key);
    Some((status.drive.clone(), facts))
}

/// The facts of a place that status and the store hold alike: every fact
/// but its times, its runs' ids, its launch's stream and priority, its
/// end's reason and head, which status gives in its ends, and its
/// questions' ids and moves, which status does not give; no question of a
/// wait that takes no move; no wait for room that ended, which status gives no more; and no member's
/// move, which is the store's alone. A question's stage and words are
/// compared, an answered one's among them; [`agreeing_with`] leaves out
/// only those status no longer gives, an applied decision's, and the
/// question of a wait that is over
/// (a-place-is-named-in-flumes-store-by-its-trace,
/// each-event-of-a-place-holds-its-own-facts).
pub fn agreeing(facts: &PlaceFacts) -> PlaceFacts {
    let mut facts = facts.clone();
    facts.moves.clear();
    facts
        .questions
        .retain(|question| !(question.key.starts_with("wait/") && question.moves.is_empty()));
    for question in &mut facts.questions {
        question.id.clear();
        question.asked_at.clear();
        question.moves.clear();
        // A drive's store holds no path of the computer.
        question.words = question
            .words
            .take()
            .map(|words| clean(&words, &Known::default()).words);
    }
    facts.launch.launched_at.clear();
    facts.launch.stream = None;
    facts.launch.priority = None;
    facts.waits.retain(|wait| wait.ended_at.is_none());
    for wait in &mut facts.waits {
        wait.began_at.clear();
    }
    if let Some(ended) = &mut facts.ended {
        ended.ended_at.clear();
        ended.reason = None;
        ended.head = None;
    }
    for run in facts.stages.iter_mut().flat_map(|stage| &mut stage.runs) {
        run.run_id.clear();
        run.started_at.clear();
        for end in &mut run.ends {
            end.ended_at.clear();
        }
    }
    for answer in facts
        .questions
        .iter_mut()
        .filter_map(|question| question.answer.as_mut())
    {
        answer.at.clear();
    }
    facts
}

/// The facts of a place with no stream, no priority and no wait for room,
/// as a store whose launch of the place is of version 1 holds them: the
/// agreement compares none of them for such a place
/// (version-three-of-flumes-store-holds-each-places-stream-priority-and-waits).
fn unstreamed(mut facts: PlaceFacts) -> PlaceFacts {
    facts.launch.stream = None;
    facts.stream = None;
    facts.priority = None;
    facts.waits.clear();
    facts
}

/// Status's place `status` as [`agreeing`] compares it with `stored`, the
/// same place as the store holds it: its stream, its priority and its waits
/// for room left out where the store's launch of it holds no stream.
pub fn status_agreeing_with(status: &PlaceFacts, stored: &PlaceFacts) -> PlaceFacts {
    let status = agreeing(status);
    if stored.launch.stream.is_none() {
        return unstreamed(status);
    }
    status
}

/// The store's place `stored` as [`agreeing`] compares it with `status`,
/// the same place as status gives it: each question of a wait with no
/// answer that status does not ask, a wait that is over, whose question the
/// store keeps as asked, left out; the stage and words of each answered
/// question that status gives with neither, an applied decision's, which
/// the held state keeps no more and the store keeps as asked, left out;
/// and its stream, its priority and its waits for room left out where its
/// launch holds no stream.
pub fn agreeing_with(stored: &PlaceFacts, status: &PlaceFacts) -> PlaceFacts {
    let mut stored = stored.clone();
    stored.questions.retain(|question| {
        !question.key.starts_with("wait/")
            || question.answer.is_some()
            || status
                .questions
                .iter()
                .any(|given| given.key == question.key)
    });
    for question in &mut stored.questions {
        let unsaid = status.questions.iter().any(|given| {
            given.key == question.key
                && given.answer.is_some()
                && given.stage.is_none()
                && given.words.is_none()
        });
        if unsaid {
            question.stage = None;
            question.words = None;
        }
    }
    if stored.launch.stream.is_none() {
        return unstreamed(agreeing(&stored));
    }
    agreeing(&stored)
}

/// Every place status gives, read for the store, each with its drive: of
/// two documents with one id, the one furthest on, as the store follows
/// it.
fn status_places(world: &World) -> Result<Vec<(String, PlaceFacts)>, String> {
    let Answer::Status { places, .. } = world.engine().status(None) else {
        return Err("status answered otherwise".into());
    };
    let read: Vec<(&Phase, (String, PlaceFacts))> = places
        .iter()
        .filter_map(|place| Some((&place.phase, facts_of_status(place)?)))
        .collect();
    let drives: std::collections::BTreeMap<String, String> = read
        .iter()
        .map(|(_, (drive, facts))| (facts.id.clone(), drive.clone()))
        .collect();
    Ok(read
        .into_iter()
        .map(|(_, (_, facts))| (drives[&facts.id].clone(), facts))
        .collect())
}

/// Each store gives each place status gives with the same facts, in the
/// store of the drive status gives it, and holds every place status gives.
fn kept_and_agreeing(world: &World, step: &str) -> Outcome {
    agreeing_but_words_of(world, step, None)
}

/// [`kept_and_agreeing`], the words of the question of the key `reworded`
/// left out where one is given: a wait whose words changed, which the store
/// keeps as asked.
fn agreeing_but_words_of(world: &World, step: &str, reworded: Option<&str>) -> Outcome {
    let unworded = |mut facts: PlaceFacts| {
        for question in &mut facts.questions {
            if Some(question.key.as_str()) == reworded {
                question.words = None;
            }
        }
        facts
    };
    let given = status_places(world)?;
    let mut stores: Vec<(String, PlaceFacts)> = vec![];
    for (drive, open) in world.drives.open_stores() {
        stores.extend(
            open.places()?
                .into_iter()
                .map(|place| (drive.clone(), place)),
        );
    }
    let mut status: Vec<(String, PlaceFacts)> = given
        .iter()
        .map(|(drive, facts)| {
            let stored = stores
                .iter()
                .find(|(of, stored)| of == drive && stored.id == facts.id);
            let agreed = match stored {
                Some((_, stored)) => status_agreeing_with(facts, stored),
                None => agreeing(facts),
            };
            (drive.clone(), unworded(agreed))
        })
        .collect();
    status.sort_by(|a, b| (&a.0, &a.1.id).cmp(&(&b.0, &b.1.id)));
    let mut store: Vec<(String, PlaceFacts)> = vec![];
    for (drive, place) in &stores {
        let Some((_, held)) = given
            .iter()
            .find(|(of, held)| of == drive && held.id == place.id)
        else {
            continue;
        };
        store.push((drive.clone(), unworded(agreeing_with(place, held))));
    }
    ensure_eq!(
        store,
        status,
        format!("the store's places and status's {step}")
    );
    Ok(())
}

/// The one place of the store, where it holds exactly one.
fn one_place(drive: &FakeDriveStore) -> Result<PlaceFacts, String> {
    let mut places = drive.places()?;
    ensure_eq!(places.len(), 1, "the store's places");
    Ok(places.remove(0))
}

/// The outcome the store's place ended with, where it ended.
fn ended(place: &PlaceFacts) -> Option<&str> {
    place.ended.as_ref().map(|ended| ended.outcome.as_str())
}

/// A stage's name with each of its runs' numbers and each of its ends'
/// numbers and outcomes.
type StageRuns = (String, Vec<(i64, Vec<(i64, String)>)>);

/// Each stage of the store's place with each run's number and each of its
/// ends' numbers and outcomes.
fn runs(place: &PlaceFacts) -> Vec<StageRuns> {
    place
        .stages
        .iter()
        .map(|stage| {
            let runs = stage
                .runs
                .iter()
                .map(|run| {
                    let ends = run
                        .ends
                        .iter()
                        .map(|end| (end.end, end.outcome.clone()))
                        .collect();
                    (run.run, ends)
                })
                .collect();
            (stage.name.clone(), runs)
        })
        .collect()
}

/// The stage `stage` with each of `runs`, its number and its ends'
/// outcomes, as [`runs`] gives them.
fn stage_runs(stage: &str, runs: &[(i64, &[&str])]) -> StageRuns {
    let runs = runs
        .iter()
        .map(|(run, outcomes)| {
            let ends = (1..)
                .zip(outcomes.iter())
                .map(|(end, outcome)| (end, (*outcome).to_string()))
                .collect();
            (*run, ends)
        })
        .collect();
    (stage.to_string(), runs)
}

/// A one-stage kind that does not land, `work`.
fn work() -> Kind {
    kind(
        "work",
        false,
        vec![stage("work", Some(Deliverable::Commits), "{{brief}}")],
    )
}

fn a_launch_reaches_the_store(_: &()) -> Outcome {
    let world = World::new();
    world
        .git
        .set_origin_url(REPOSITORY, "git@github.com:madswan/atlas.git");
    let status = launched(&world.engine.launch(&launch("fix", "one", Some("mend it"))))?;
    let id = World::id("fix", "one");
    let held = world.held(&id).ok_or("the place holds no state")?;
    let trace = held.trace.as_ref().ok_or("the launch named no trace")?;
    // The launch's place stands in the store with no settle.
    let place = one_place(&world.drive)?;
    ensure_eq!(place.id, trace.trace, "the place's id in the store");
    ensure_eq!(
        status.store_id.as_ref(),
        Some(&trace.trace),
        "the store_id status gave"
    );
    ensure_eq!(
        (
            place.launch.kind.as_str(),
            place.launch.branch.as_str(),
            place.launch.base.as_str(),
            ended(&place)
        ),
        ("flume/fix@1", "fix/one", "main", None),
        "the place's kind as its source spells it, branch, base and end"
    );
    ensure_eq!(
        place.launch.repository.as_deref(),
        Some("madswan/atlas"),
        "the repository by its owner and name"
    );
    world.settle(&id);
    kept_and_agreeing(&world, "after the launch")?;
    let place = one_place(&world.drive)?;
    ensure_eq!(
        runs(&place),
        vec![stage_runs("code", &[(1, &[])])],
        "the code stage's run, as its start committed it"
    );
    Ok(())
}

/// drive-stores' "Every place in one store": the second launch names a
/// drive that no attachment names, whose fake store is open.
fn two_repositories_one_store(_: &()) -> Outcome {
    const SECOND: &str = "/second";
    let world = World::new();
    let unattached = world.drives.open("drv-a");
    world.git.init(SECOND, "main");
    world.kinds.set_kinds(REPOSITORY, vec![work()]);
    world.kinds.set_kinds(SECOND, vec![work()]);
    launched(&world.engine.launch(&launch("work", "one", Some("x"))))?;
    let mut second = launch("work", "two", Some("x"));
    second.repository = SECOND.into();
    second.drive = Some("drv-a".into());
    launched(&world.engine.launch(&second))?;
    kept_and_agreeing(&world, "after two launches")?;
    ensure_eq!(world.drive.id(), "flume_local", "the store's id");
    ensure_eq!(
        unattached.commits().len(),
        0,
        "the commits asked of drv-a's store"
    );
    let mut names: Vec<String> = world
        .drive
        .places()?
        .into_iter()
        .map(|place| place.launch.name)
        .collect();
    names.sort();
    ensure_eq!(names, vec!["one", "two"], "the places in flume_local");
    Ok(())
}

fn a_removed_place(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(REPOSITORY, vec![work()]);
    launched(&world.engine.launch(&launch("work", "one", Some("x"))))?;
    launched(&world.engine.launch(&launch("work", "two", Some("x"))))?;
    let id = World::id("work", "one");
    let read = world
        .store
        .versioned(&id)
        .ok_or("the place holds no state")?;
    let gone = facts_of_status(&world.status(&id)?)
        .ok_or("status gives the place no store_id")?
        .1
        .id;
    ensure!(
        matches!(
            world.store.write(&id, Some(read.version), None),
            Written::Written { .. }
        ),
        "the place was not let go of"
    );
    let of_gone = || {
        let events = world.drive.events().into_iter();
        events
            .filter(|event| event.place() == Some(gone.as_str()))
            .count()
    };
    let before = of_gone();
    let settled = world.engine().settle_every(60);
    ensure!(settled.refusal().is_none(), "the settle: {settled:?}");
    ensure!(world.held(&id).is_none(), "the place stands on the host");
    ensure_eq!(of_gone(), before, "the events of the place let go of");
    ensure!(
        world.drive.places()?.iter().any(|place| place.id == gone),
        "the store no longer gives the place let go of"
    );
    kept_and_agreeing(&world, "once the place is let go of")
}

/// What `settle` commits to the world's store: nothing asked of it, and no
/// event more in it.
fn commits_nothing(world: &World, settle: impl FnOnce()) -> Outcome {
    let stood = (world.drive.events(), world.drive.commits().len());
    settle();
    ensure_eq!(
        world.drive.events(),
        stood.0,
        "the store's events after the settle"
    );
    ensure_eq!(
        world.drive.commits().len(),
        stood.1,
        "the commits asked of the store after the settle"
    );
    Ok(())
}

fn nothing_differs(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_asking(&world, "one")?;
    world.settle(&id);
    commits_nothing(&world, || {
        world.engine().settle(Some(&id));
    })
}

fn a_restart_commits_nothing(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_asking(&world, "one")?;
    world.settle(&id);
    world.restart();
    commits_nothing(&world, || {
        world.engine().settle(Some(&id));
    })?;
    kept_and_agreeing(&world, "after the restart")
}

/// The names of the events in the one commit of a run's end that the store
/// took.
fn commit_of_the_end(drive: &FakeDriveStore) -> Result<Vec<&'static str>, String> {
    let mut with_end: Vec<Vec<&'static str>> = drive
        .taken()
        .iter()
        .map(|events| events.iter().map(Event::name).collect())
        .filter(|names: &Vec<&'static str>| names.contains(&STAGE_ENDED))
        .collect();
    ensure_eq!(with_end.len(), 1, "the commits that hold a run's end");
    Ok(with_end.remove(0))
}

/// The store took one question, in the commit of the one run's end.
fn asked_with_the_end(drive: &FakeDriveStore) -> Outcome {
    let committed = commit_of_the_end(drive)?;
    ensure!(
        committed.contains(&QUESTION_ASKED),
        "the commit of the run's end asks no question: {committed:?}"
    );
    ensure_eq!(
        taken_of(drive, QUESTION_ASKED),
        1,
        "the questions the store took"
    );
    Ok(())
}

/// Nothing of the end of code's run stands: its stage runs, the held state
/// records no end, and the store's place holds no end and no question; and
/// flume host's log holds the store's words.
fn nothing_of_the_end(world: &World, id: &PlaceId) -> Outcome {
    let held = world.held(id).ok_or("the place holds no state")?;
    ensure!(
        held.stages[0].state.running() && held.ends.is_empty(),
        "code is {:?} with the ends {:?}, its end refused",
        held.stages[0].state,
        held.ends
    );
    let trace = trace_of(world, id)?;
    let place = world
        .drive
        .place(&trace)?
        .ok_or("the store holds no place")?;
    ensure_eq!(
        (runs(&place), place.questions),
        (vec![stage_runs("code", &[(1, &[])])], vec![]),
        "the store's runs and questions once it refused the end"
    );
    ensure!(
        world
            .host
            .logged
            .calls()
            .iter()
            .any(|line| line.contains(FULL)),
        "flume host's log names not the refusal: {:?}",
        world.host.logged.calls()
    );
    Ok(())
}

fn a_refused_stop_short(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    world.drive.refuse_holding(STAGE_ENDED, Some(FULL));
    refused(&stop_short(&world, &id)?)?;
    nothing_of_the_end(&world, &id)?;
    world.drive.refuse_holding(STAGE_ENDED, None);
    launched_again(&stop_short(&world, &id)?)?;
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::EndedShort),
        "code once the store took its stop-short"
    );
    asked_with_the_end(&world.drive)?;
    kept_and_agreeing(&world, "once the store takes commits again")
}

fn a_refused_commit_tried_again(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    world.terminal.kill(&code);
    world.drive.refuse_holding(STAGE_ENDED, Some(FULL));
    world.settle(&id);
    nothing_of_the_end(&world, &id)?;
    world.drive.refuse_holding(STAGE_ENDED, None);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Lost),
        "code at the next settle"
    );
    asked_with_the_end(&world.drive)?;
    kept_and_agreeing(&world, "once the store takes commits again")
}

fn a_refused_place_holds_back_no_other(_: &()) -> Outcome {
    let world = World::new();
    let one = fix_begun(&world, "one")?;
    let two = fix_begun(&world, "two")?;
    for name in ["one", "two"] {
        world
            .terminal
            .kill(&World::identity("fix", name, "code", 1));
    }
    let refused = trace_of(&world, &one)?;
    world.drive.refuse_place(&refused, Some(FULL));
    let settled = world.engine().settle_every(60);
    ensure!(settled.refusal().is_none(), "the settle: {settled:?}");
    nothing_of_the_end(&world, &one)?;
    let asking = |world: &World| -> Result<Vec<String>, String> {
        let mut names: Vec<String> = world
            .drive
            .places()?
            .into_iter()
            .filter(|place| !place.questions.is_empty())
            .map(|place| place.launch.name)
            .collect();
        names.sort();
        Ok(names)
    };
    ensure_eq!(
        (asking(&world)?, world.stage_state(&two, "code")),
        (vec!["two".to_string()], Some(StageState::Lost)),
        "the store's places with questions, and two's code"
    );
    world.drive.refuse_place(&refused, None);
    let settled = world.engine().settle_every(60);
    ensure!(settled.refusal().is_none(), "the settle: {settled:?}");
    ensure_eq!(
        asking(&world)?,
        vec!["one".to_string(), "two".to_string()],
        "the store's places with questions at the next settle"
    );
    kept_and_agreeing(&world, "at the next settle")
}

/// The words the code stage stops short with.
const ASKED: &str = "Which base does this fix land on?";

/// The answer to the stop-short of the fix's code stage, which needs an
/// answer.
fn stop_short(world: &World, id: &PlaceId) -> Result<Answer, String> {
    let start = world
        .held(id)
        .and_then(|held| held.stages[0].start.clone())
        .ok_or("the code stage has no start")?;
    Ok(world.engine.needs(
        &start.identity.to_string(),
        &start.secret.0,
        ASKED,
        StopKind::NeedsAnswer,
    ))
}

/// The fix `name` launched, its code stage begun and stopped short
/// needing an answer, settled.
fn fix_asking(world: &World, name: &str) -> Result<PlaceId, String> {
    fix_asking_in(world, name, None)
}

/// [`fix_asking`] of a fix whose launch names `drive`.
fn fix_asking_in(world: &World, name: &str, drive: Option<&str>) -> Result<PlaceId, String> {
    let named = Launch {
        drive: drive.map(str::to_string),
        ..launch("fix", name, Some("x"))
    };
    launched(&world.engine.launch(&named))?;
    let id = World::id("fix", name);
    world.settle(&id);
    let asked = stop_short(world, &id)?;
    if let Some(refusal) = asked.refusal() {
        return Err(format!("the stop-short was refused: {refusal}"));
    }
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::EndedShort),
        "code once it stopped short"
    );
    Ok(id)
}

/// The key of the code stage's first stop-short.
fn asking_key() -> EndKey {
    EndKey::Stage {
        stage: "code".into(),
        start: 1,
        state: StageState::EndedShort,
        answered: 0,
    }
}

/// The fix's stop-short answered `local` by `design`.
fn answer(world: &World, id: &PlaceId) -> Outcome {
    let answered = world.engine.retry_answering(
        id,
        Retry::Stage("code".into()),
        Some("local, as the merge queue names it".into()),
        false,
        &Answering {
            key: Some(asking_key()),
            by: Some("design".into()),
            made: None,
            answers: None,
            asks_back: false,
            question: None,
        },
    );
    match answered.refusal() {
        Some(refusal) => Err(format!("the answer was refused: {refusal}")),
        None => Ok(()),
    }
}

fn a_stop_short_asked_and_answered(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_asking(&world, "one")?;
    asked_with_the_end(&world.drive)?;
    kept_and_agreeing(&world, "once code stopped short")?;
    let key = asking_key().to_string();
    let place = one_place(&world.drive)?;
    let question = place
        .questions
        .iter()
        .find(|question| question.key == key)
        .ok_or(format!("the store holds no question {key}"))?;
    ensure_eq!(
        (question.words.as_deref(), question.answer.is_none()),
        (Some(ASKED), true),
        "the question's words and its answer"
    );
    answer(&world, &id)?;
    kept_and_agreeing(&world, "once it is answered")?;
    let place = one_place(&world.drive)?;
    let answered = place
        .questions
        .iter()
        .find(|question| question.key == key)
        .and_then(|question| question.answer.clone())
        .ok_or("the store holds no answer to the question")?;
    ensure_eq!(
        (answered.words.as_str(), answered.by.as_deref()),
        ("local, as the merge queue names it", Some("design")),
        "the answer's words and who gave it"
    );
    Ok(())
}

fn a_statechart_decision(_: &()) -> Outcome {
    let world = World::new();
    let drive = &world.drive;
    let id = super::statecharts::to_decision(&world)?;
    kept_and_agreeing(&world, "once the decision stands")?;
    let question = |drive: &FakeDriveStore| -> Result<QuestionFacts, String> {
        one_place(drive)?
            .questions
            .into_iter()
            .find(|question| question.key == "main#1")
            .ok_or_else(|| "the store holds no question main#1".to_string())
    };
    let asked = question(drive)?;
    ensure!(
        asked.answer.is_none() && asked.words.is_some(),
        "the decision's question: {asked:?}"
    );
    let answered = world.engine.answer_decision(&id, "main", "retry", "ops");
    if let Some(refusal) = answered.refusal() {
        return Err(format!("the answer was refused: {refusal}"));
    }
    kept_and_agreeing(&world, "once the decision is answered")?;
    let answer = question(drive)?
        .answer
        .ok_or("the question holds no answer")?;
    ensure_eq!(
        (answer.words.as_str(), answer.by.as_deref()),
        ("retry", Some("ops")),
        "the decision's answer"
    );
    world.settle(&id);
    kept_and_agreeing(&world, "once the answer is applied")?;
    ensure!(
        question(drive)?.answer.is_some(),
        "the applied answer left the store"
    );
    Ok(())
}

/// The fix `one` launched, its code stage begun, delivered and its
/// submission landed, its document kept for the caller's pending ends, and
/// the store held to agree with status after each step.
fn landed_fix(world: &World) -> Outcome {
    world.queue.plan_submits(vec![Plan::Land]);
    launched(&world.engine.launch(&launch("fix", "one", Some("mend it"))))?;
    let id = World::id("fix", "one");
    kept_and_agreeing(world, "after the launch")?;
    world.settle(&id);
    kept_and_agreeing(world, "once code began")?;
    world.commit("fix/one", &["fix.rs"]);
    world.settle(&id);
    ensure!(
        world.held(&id).is_none(),
        "the landed place's own document stands"
    );
    kept_and_agreeing(world, "once it landed and was tidied")
}

fn a_delivery_and_a_landing(_: &()) -> Outcome {
    let world = World::new();
    landed_fix(&world)?;
    let place = one_place(&world.drive)?;
    ensure_eq!(
        runs(&place),
        vec![stage_runs("code", &[(1, &["delivered"])])],
        "the code stage's run and its one end, and no end of the submission"
    );
    ensure_eq!(ended(&place), Some("landed"), "the place's end");
    let events = world.drive.events();
    let named = |name: &str| events.iter().filter(|event| event.name() == name).count();
    ensure_eq!(
        (named(STAGE_STARTED), named(STAGE_ENDED)),
        (1, 1),
        "the run and its end, each committed once"
    );
    Ok(())
}

fn tidied_with_an_end_pending(_: &()) -> Outcome {
    let world = World::new();
    landed_fix(&world)?;
    let place = one_place(&world.drive)?;
    let end = place.ended.as_ref().ok_or("the store holds no end")?;
    ensure_eq!(end.outcome.as_str(), "landed", "the tidied place's end");
    ensure!(end.commit.is_some(), "the landing holds no commit");
    ensure_eq!(
        world
            .drive
            .events()
            .iter()
            .filter(|event| event.name() == PLACE_ENDED)
            .count(),
        1,
        "the ends of the place in the store"
    );
    Ok(())
}

fn a_location_launched_again(_: &()) -> Outcome {
    let world = World::new();
    landed_fix(&world)?;
    let first = one_place(&world.drive)?;
    world.confirm_every(CALLER);
    world.engine.settle_every(60);
    kept_and_agreeing(&world, "once the kept document is removed")?;
    ensure_eq!(
        world.drive.places()?,
        vec![first.clone()],
        "the store keeps the first place"
    );
    world.queue.plan_submits(vec![Plan::Hold]);
    launched(&world.engine.launch(&launch("fix", "one", Some("again"))))?;
    kept_and_agreeing(&world, "after the location is launched again")?;
    let places = world.drive.places()?;
    ensure_eq!(places.len(), 2, "the store's places");
    let second = places
        .iter()
        .find(|place| place.id != first.id)
        .ok_or("the second place took the first's id")?;
    ensure_eq!(ended(second), None, "the second place's end");
    ensure!(
        places
            .iter()
            .any(|place| place.id == first.id && ended(place) == Some("landed")),
        "the first place lost its end"
    );
    Ok(())
}

fn a_fix_through_its_life(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![Plan::Land]);
    let id = fix_asking(&world, "one")?;
    kept_and_agreeing(&world, "once code stopped short")?;
    answer(&world, &id)?;
    kept_and_agreeing(&world, "once it is answered")?;
    world.settle(&id);
    kept_and_agreeing(&world, "once code started again")?;
    world.commit("fix/one", &["fix.rs"]);
    world.settle(&id);
    kept_and_agreeing(&world, "once it landed and was tidied")?;
    let place = one_place(&world.drive)?;
    ensure_eq!(ended(&place), Some("landed"), "the place's end");
    let code = place.stage("code").ok_or("the store holds no code stage")?;
    ensure_eq!(
        code.runs
            .first()
            .and_then(|run| run.ends.first())
            .map(|end| end.outcome.as_str()),
        Some("ended-short"),
        "the code stage's first end"
    );
    ensure_eq!(
        code.runs
            .last()
            .and_then(|run| run.ends.last())
            .map(|end| end.outcome.as_str()),
        Some("delivered"),
        "the code stage's last end"
    );
    Ok(())
}

/// The word the store's one place ended with, where it ended.
fn store_end(drive: &FakeDriveStore) -> Result<Option<String>, String> {
    Ok(one_place(drive)?.ended.map(|ended| ended.outcome))
}

/// The `PlaceEnded` events the store took, in order.
fn ends_taken(drive: &FakeDriveStore) -> usize {
    drive
        .events()
        .iter()
        .filter(|event| event.name() == PLACE_ENDED)
        .count()
}

fn a_launch_commits_before_it_makes(_: &()) -> Outcome {
    let world = World::new();
    // Nothing is made as the store decides its first commit, which holds
    // the launch.
    let seen: Arc<Mutex<Option<usize>>> = Arc::default();
    let (place, seeing) = (world.place.clone(), seen.clone());
    world.drive.before_next_commit(move || {
        *seeing.lock().expect("the seen") = Some(place.log.count("make"));
    });
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    ensure_eq!(
        *seen.lock().expect("the seen"),
        Some(0),
        "the makes asked before the store's first commit"
    );
    let commits = world.drive.commits();
    let (first, taken) = commits.first().ok_or("nothing was committed")?;
    ensure!(
        *taken && first.iter().any(|event| event.name() == PLACE_LAUNCHED),
        "the store's first commit holds not the launch: {first:?}"
    );
    ensure_eq!(world.place.log.count("make"), 1, "the makes once launched");
    Ok(())
}

fn a_launch_the_store_refuses(_: &()) -> Outcome {
    let world = World::new();
    world.drive.refuse_every(Some("the store's disk is full"));
    let reason = refused(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    ensure!(
        reason.contains("the store's disk is full"),
        "the refusal names not the store's words: {reason}"
    );
    ensure!(
        world.store.held(&World::id("fix", "one")).is_none(),
        "the refused launch wrote a document"
    );
    ensure_eq!(world.place.log.count("make"), 0, "the makes asked");
    ensure_eq!(world.drive.events(), vec![], "the events the store took");
    Ok(())
}

fn a_refused_make_ends_refused(_: &()) -> Outcome {
    let world = World::new();
    world.place.refuse_makes("the disk is full");
    let reason = refused(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    ensure!(
        reason.contains("the disk is full"),
        "the refusal names not why: {reason}"
    );
    ensure_eq!(ends_taken(&world.drive), 1, "the ends in the store");
    ensure!(
        world.store.held(&World::id("fix", "one")).is_none(),
        "the refused launch left its place on the host"
    );
    let place = one_place(&world.drive)?;
    ensure_eq!(ended(&place), Some("refused"), "the place's end");
    Ok(())
}

fn a_drop_commits_before_it_closes(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world.settle(&id);
    // The agent's close refused: the drop's end is in the store, so it was
    // committed before the close was asked.
    let code = World::identity("fix", "one", "code", 1);
    world.terminal.refuse_close(&code);
    refused(&world.engine.drop_place(&id, false))?;
    ensure_eq!(world.terminal.log.count("close"), 1, "the closes asked");
    ensure_eq!(
        store_end(&world.drive)?,
        Some("dropped".to_string()),
        "the place's end once the close was refused"
    );
    // The drop again takes, and the store holds one end.
    world.terminal.allow_close(&code);
    let answer = world.engine.drop_place(&id, false);
    ensure!(
        answer.refusal().is_none(),
        "the drop repeated was refused: {answer:?}"
    );
    ensure_eq!(ends_taken(&world.drive), 1, "the ends in the store");
    ensure_eq!(
        store_end(&world.drive)?,
        Some("dropped".to_string()),
        "the place's end"
    );
    Ok(())
}

fn a_drop_not_quiet_commits_nothing(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world.settle(&id);
    let code = World::identity("fix", "one", "code", 1);
    world.terminal.set_state(&code, AgentState::Working);
    let reason = refused(&world.engine.drop_place(&id, false))?;
    ensure!(
        reason.contains("not quiet"),
        "the refusal names not the agent's state: {reason}"
    );
    ensure!(
        world
            .drive
            .log
            .calls()
            .iter()
            .all(|call| !call.contains(PLACE_ENDED)),
        "a commit of PlaceEnded was asked: {:?}",
        world.drive.log.calls()
    );
    ensure_eq!(world.terminal.log.count("close"), 0, "the closes asked");
    Ok(())
}

fn a_landing_ends_landed(_: &()) -> Outcome {
    let world = World::new();
    landed_fix(&world)?;
    let place = one_place(&world.drive)?;
    let end = place.ended.clone().ok_or("the store holds no end")?;
    ensure_eq!(end.outcome.as_str(), "landed", "the store's end");
    let status = status_places(&world)?;
    ensure_eq!(status.len(), 1, "the places status gives");
    let read = status[0].1.ended.clone().ok_or("status gives no end")?;
    ensure_eq!(
        (read.outcome.as_str(), read.commit.as_deref()),
        ("landed", end.commit.as_deref()),
        "status's end and the store's"
    );
    ensure!(end.commit.is_some(), "the landing holds no commit");
    Ok(())
}

fn a_landing_the_store_refuses(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![Plan::Land]);
    let id = World::id("fix", "one");
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world.settle(&id);
    world.drive.refuse_every(Some("the store's disk is full"));
    world.commit("fix/one", &["fix.rs"]);
    world.settle(&id);
    ensure_eq!(
        world.held(&id).map(|held| held.phase),
        Some(Phase::Live),
        "the place once its landing's end was refused"
    );
    ensure_eq!(store_end(&world.drive)?, None, "the store's end");
    world.drive.refuse_every(None);
    world.settle(&id);
    let place = one_place(&world.drive)?;
    ensure_eq!(
        ended(&place),
        Some("landed"),
        "the store's end at the next settle"
    );
    ensure!(
        world.held(&id).is_none_or(|held| held.phase != Phase::Live),
        "the place is still live"
    );
    Ok(())
}

/// What stood before each write of a place from now on, in order: how many
/// events of one name the fake drive store took, and the held state of the
/// place watched.
type Seen = Arc<Mutex<Vec<(usize, Option<HeldState>)>>>;

/// Watches each write of a place from now on, as [`Seen`] says of the events
/// of `name` and of the place `id`.
fn watch_writes(world: &World, id: &PlaceId, name: &'static str) -> Seen {
    let seen = Seen::default();
    let fakes = (world.store.clone(), world.drive.clone());
    arm(fakes, id.clone(), name, seen.clone());
    seen
}

/// Arms the next write of a place to record what stood before it, and to arm
/// the write after it.
fn arm(fakes: (Arc<Kept>, Arc<FakeDriveStore>), id: PlaceId, name: &'static str, seen: Seen) {
    let (store, drive) = fakes.clone();
    fakes.0.before_next_write(move || {
        let taken = taken_of(&drive, name);
        let held = store.held(&id);
        seen.lock().expect("the seen").push((taken, held));
        arm((store, drive), id, name, seen);
    });
}

/// The event that `seen` watched for is in the write that makes what it
/// says: before each write watched, the store held an event more of its name
/// than before the first exactly where the place's held state held what the
/// event makes, `made`.
fn in_the_write_that_makes_it(seen: &Seen, made: impl Fn(&HeldState) -> bool) -> Outcome {
    let seen: Vec<(usize, bool)> = seen
        .lock()
        .expect("the seen")
        .iter()
        .map(|(taken, held)| (*taken, held.as_ref().is_some_and(&made)))
        .collect();
    let (before, _) = *seen.first().ok_or("no write was watched")?;
    ensure!(
        seen.iter().all(|(taken, made)| (*taken > before) == *made),
        "a write apart holds the event or what it makes; the events taken and whether it was made, before each write: {seen:?}"
    );
    Ok(())
}

/// How many events of `name` the fake drive store took.
fn taken_of(drive: &FakeDriveStore, name: &str) -> usize {
    drive
        .events()
        .iter()
        .filter(|event| event.name() == name)
        .count()
}

fn a_start_commits_its_run_first(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    let seen = watch_writes(&world, &id, STAGE_STARTED);
    let at_open: Arc<Mutex<Option<usize>>> = Arc::default();
    let (drive, opening) = (world.drive.clone(), at_open.clone());
    world.terminal.before_next_open(move || {
        *opening.lock().expect("the runs") = Some(taken_of(&drive, STAGE_STARTED));
    });
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    in_the_write_that_makes_it(&seen, |held| held.stages[0].start.is_some())?;
    ensure_eq!(
        *at_open.lock().expect("the runs"),
        Some(1),
        "the runs committed as the terminal opened the agent"
    );
    ensure_eq!(world.terminal.log.count("open"), 1, "the agents opened");
    let place = one_place(&world.drive)?;
    ensure_eq!(
        runs(&place),
        vec![stage_runs("code", &[(1, &[])])],
        "the store's runs"
    );
    let run_id = &place.stages[0].runs[0].run_id;
    ensure!(
        run_id.len() == 36 && run_id.as_bytes()[14] == b'7',
        "the run's id {run_id} is no UUID version 7"
    );
    Ok(())
}

fn a_start_the_store_refuses(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    world.stands_unready(REPOSITORY, "fix");
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world.stands_ready(REPOSITORY);
    world.drive.refuse_holding(STAGE_STARTED, Some(FULL));
    let opens = world.terminal.log.count("open");
    let reason = refused(
        &world
            .engine
            .retry(&id, Retry::Stage("code".into()), None, false),
    )?;
    ensure!(
        reason.contains(FULL),
        "the refusal names not the store's words: {reason}"
    );
    waits_to_start(&world, &id, "code", opens)?;
    ensure_eq!(
        one_place(&world.drive)?.stages,
        vec![],
        "the store's stages"
    );
    world.drive.refuse_holding(STAGE_STARTED, None);
    world.settle(&id);
    started_again(&world, opens, &one_place(&world.drive)?, "code", &[])
}

/// drive-stores' "A start whose wait the store refuses too": while the store
/// refuses each start and each begin of a wait, a retry of a code
/// stage whose place is unready, a fix round and a statechart kind's launch each write no wait and
/// open nothing, the retry answering the store's words; the settle once the
/// store takes them again starts each stage, the fix round's with the merge
/// queue's words
/// (an-act-is-done-only-after-its-event-is-committed,
/// a-wait-for-room-begins-and-ends-in-the-store-with-the-write-that-makes-or-ends-it).
fn a_start_whose_wait_the_store_refuses(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    world.stands_unready(REPOSITORY, "fix");
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world.stands_ready(REPOSITORY);
    refuse_whole(&world, Some(FULL));
    let opens = world.terminal.log.count("open");
    let retry = Retry::Stage("code".into());
    let reason = refused(&world.engine.retry(&id, retry, None, false))?;
    ensure!(
        reason.contains(FULL),
        "the refusal names not the store's words: {reason}"
    );
    stands_due(&world, &id, "code", opens)?;
    refuse_whole(&world, None);
    world.settle(&id);
    started_again(&world, opens, &one_place(&world.drive)?, "code", &[])?;

    let world = World::new();
    let id = super::settling::fix_begun(&world, "one")?;
    let words = "check test-x failed";
    world
        .queue
        .plan_submits(vec![Plan::Fail(words.into()), Plan::Hold]);
    super::settling::deliver_fix(&world, &id);
    refuse_whole(&world, Some(FULL));
    let opens = world.terminal.log.count("open");
    world.settle(&id);
    stands_due(&world, &id, "code", opens)?;
    refuse_whole(&world, None);
    world.settle(&id);
    let ran: &[(i64, &[&str])] = &[(1, &["delivered"])];
    started_again(&world, opens, &one_place(&world.drive)?, "code", ran)?;
    let code = World::identity("fix", "one", "code", 2);
    let prompt = world.prompt(&id, &code).ok_or("code did not start again")?;
    ensure!(prompt.contains(words), "{words} is not in {prompt}");

    let world = World::new();
    let text = super::statecharts::one_stage(false, "stage", super::statecharts::ON_PASSED);
    let kind = super::statecharts::one(&text, super::world::listed(1));
    world.kinds.set_kinds(REPOSITORY, vec![kind]);
    refuse_whole(&world, Some(FULL));
    launched(&world.engine.launch(&launch("one", "a", Some("the work"))))?;
    let id = World::id("one", "a");
    stands_due(&world, &id, "main.work#1/1", 0)?;
    refuse_whole(&world, None);
    world.settle(&id);
    started_again(&world, 0, &one_place(&world.drive)?, "main.work#1/1", &[])
}

/// The store refuses each start and each begin of a wait in `words`, or
/// takes them again where none.
fn refuse_whole(world: &World, words: Option<&str>) {
    world.drive.refuse_holding(STAGE_STARTED, words);
    world.drive.refuse_holding(ROOM_WAIT_BEGAN, words);
}

/// The stage `stage` of the place `id` whose start and whose wait the store
/// refused, settled while it still refuses: not reached, nothing opened
/// since `opens`, and no wait of it open in the store.
fn stands_due(world: &World, id: &PlaceId, stage: &str, opens: usize) -> Outcome {
    stands_as(world, id, stage, StageState::NotReached, opens)
}

/// [`stands_due`], of a stage that no request of its caller moved, so that it
/// stands as it did, in `state`.
fn stands_as(world: &World, id: &PlaceId, stage: &str, state: StageState, opens: usize) -> Outcome {
    world.settle(id);
    ensure_eq!(world.terminal.log.count("open"), opens, "the agents opened");
    ensure_eq!(
        world.stage_state(id, stage),
        Some(state),
        format!("{stage} once its start and its wait were refused")
    );
    let waits = one_place(&world.drive)?.waits;
    ensure!(
        waits.iter().all(|wait| wait.ended_at.is_some()),
        "the store holds a wait of {stage} open: {waits:?}"
    );
    Ok(())
}

/// drive-stores' "A lost conversation's retry the store refuses whole": two
/// retries of a lost talk, the first with words, are each refused and leave
/// the talk lost, and the retry asked again once the store takes it carries
/// the lost start's conversation on with its words
/// (an-act-is-done-only-after-its-event-is-committed,
/// flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
fn a_lost_conversations_retry_the_store_refuses(_: &()) -> Outcome {
    let world = World::new();
    fill_first_at_homes(&world);
    carries_to(&world, "work-1");
    let id = talking(&world)?;
    lost_with_host(&world, &id)?;
    refuse_whole(&world, Some(FULL));
    let opens = world.terminal.log.count("open");
    let words = "we were on the second option";
    for given in [Some(words), None] {
        let retry = Retry::Stage("talk".into());
        let answer = world
            .engine()
            .retry(&id, retry, given.map(str::to_string), false);
        let reason = refused(&answer)?;
        ensure!(reason.contains(FULL), "the retry's refusal: {reason}");
        stands_as(&world, &id, "talk", StageState::Lost, opens)?;
    }
    refuse_whole(&world, None);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "talk"),
        Some(StageState::Lost),
        "talk, which no retry stands of"
    );
    let retry = Retry::Stage("talk".into());
    launched_again(&world.engine().retry(&id, retry, Some(words.into()), false))?;
    let start = start_of(&world, &id, "talk")?;
    ensure_eq!(start.n, 2, "talk's start once the store takes commits");
    carries_lost(&world, &start, "work-1")?;
    ensure_eq!(
        world.prompt(&id, &talk(2)),
        Some(resumed_prompt(&world, &talk(2), Some(words))),
        "the carried start's prompt"
    );
    ensure_eq!(
        world.terminal.log.count("open"),
        opens + 1,
        "the agents opened"
    );
    Ok(())
}

/// drive-stores' "A retry beside an agent left in its pane that the store
/// refuses whole": no agent opens beside the one left, for a talk closed
/// never begun and for a lost one, status still gives the one left, and
/// the retry asked again once the store takes it starts talk once it exits
/// (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
fn a_retry_beside_a_left_agent_the_store_refuses(_: &()) -> Outcome {
    for begun in [false, true] {
        let world = World::new();
        let id = if begun {
            brought_back_bare(&world)?
        } else {
            let id = talking(&world)?;
            starting_when_stopped(&world, &id, &talk(1));
            world.restart();
            world.terminal.forget_all();
            world.agent.bring_back_bare(&talk(1));
            world.settle(&id);
            id
        };
        world.terminal.log.clear();
        refuse_whole(&world, Some(FULL));
        let retry = Retry::Stage("talk".into());
        let reason = refused(&world.engine().retry(&id, retry, None, false))?;
        ensure!(reason.contains(FULL), "the retry's refusal: {reason}");
        let stood = match begun {
            true => StageState::Lost,
            false => StageState::NeverBegun,
        };
        stands_as(&world, &id, "talk", stood, 0)?;
        if !begun {
            ensure!(
                world
                    .status(&id)?
                    .agent
                    .is_some_and(|agent| agent.left_in_pane),
                "status gives no agent left in talk's pane"
            );
        }
        refuse_whole(&world, None);
        world
            .engine()
            .retry(&id, Retry::Stage("talk".into()), None, false);
        world.settle(&id);
        ensure_eq!(
            (
                world.terminal.log.count("open"),
                world.terminal.log.count("close"),
                world.stage_state(&id, "talk")
            ),
            (0, 0, Some(StageState::WaitingForRoom)),
            format!("the agents opened and closed, and talk, begun {begun}, beside the left agent")
        );
        world.terminal.kill(&talk(1));
        world.settle(&id);
        ensure_eq!(
            world.terminal.log.count("open"),
            1,
            format!("the agents opened, begun {begun}, once the left agent exited")
        );
    }
    Ok(())
}

/// drive-stores' "A start after an ended agent that the store refuses
/// whole": after an agent stopped at its account's limit, a carried start
/// that did not begin, and a start that began without its settings, the
/// settle once the store takes commits again starts code as it would have
/// been started, its conversation carried or flume's words given
/// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
fn a_start_after_an_ended_agent_the_store_refuses(_: &()) -> Outcome {
    let code = |start| World::identity("fix", "one", "code", start);
    let again = |world: &World, id: &PlaceId, n: u32, stood| -> Result<StartHeld, String> {
        refuse_whole(world, Some(FULL));
        let opens = world.terminal.log.count("open");
        world.settle(id);
        stands_as(world, id, "code", stood, opens)?;
        refuse_whole(world, None);
        world.settle(id);
        let start = start_of(world, id, "code")?;
        ensure_eq!(start.n, n, "code's start once the store takes commits");
        ensure_eq!(
            world.terminal.log.count("open"),
            opens + 1,
            "the agents opened"
        );
        Ok(start)
    };

    let world = World::new();
    fill_first_at_homes(&world);
    carries_to(&world, "work-2");
    let id = begun_fix(&world, "one")?;
    stops_at_limit(&world, "one", 1, Some(world.host.now() + 3600));
    let start = again(&world, &id, 2, StageState::Begun)?;
    carried(&world, &id, &start)?;

    let world = World::new();
    fill_first_at_homes(&world);
    carries_to(&world, "work-2");
    world.agent.set_started(&code(2), Reading::No);
    let id = begun_fix(&world, "one")?;
    stops_at_limit(&world, "one", 1, Some(world.host.now() + 3600));
    world.settle(&id);
    world.host.advance(flume_core::QUIET_LIMIT);
    let start = again(&world, &id, 3, StageState::Starting)?;
    afresh_after(
        &world,
        &start,
        "the start that carried its conversation did not say it started by the stage's limit",
    )?;

    let world = World::new();
    fill_first_at_homes(&world);
    world.agent.set_started_without(
        &code(1),
        Unsettled {
            missing: vec![FakeAgent::HOME.into()],
            ..Unsettled::default()
        },
    );
    // It works until the store refuses, so no earlier settle ends it.
    world.agent.set_own_work(&code(1), Reading::Yes);
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world.agent.set_own_work(&code(1), Reading::No);
    let start = again(&world, &World::id("fix", "one"), 2, StageState::Starting)?;
    ensure!(
        start
            .prompt
            .text
            .contains("began without the settings its start recorded"),
        "flume's words are not in the fresh start's prompt: {}",
        start.prompt.text
    );
    Ok(())
}

/// A place whose one stage, `code`, which its kind hibernates, stands
/// current and not reached, since the store refuses its retry's start and
/// wait, and refuses them still.
fn current_and_not_reached(world: &World) -> Result<PlaceId, String> {
    let mut patch = super::world::patch_that_hibernates();
    patch.starts_unready = false;
    world.kinds.set_kinds(REPOSITORY, vec![patch]);
    world
        .place
        .set_readiness(REPOSITORY, &[("install", false, "no network")]);
    launched(&world.engine.launch(&launch("patch", "one", Some("x"))))?;
    let id = World::id("patch", "one");
    world.stands_ready(REPOSITORY);
    refuse_whole(world, Some(FULL));
    refused(
        &world
            .engine
            .retry(&id, Retry::Stage("code".into()), None, false),
    )?;
    stands_due(world, &id, "code", 0)?;
    let current = world.held(&id).and_then(|held| held.current);
    ensure_eq!(current, Some(0), "the current stage");
    Ok(id)
}

/// What one reader answers of a place whose current stage stands not
/// reached.
type Reader = (&'static str, fn(&World, &PlaceId) -> Outcome);

/// drive-stores' "Each reader of a stage that stands not reached": one
/// reader a row, each over a world of its own. A statechart's step is held
/// by [`a_start_whose_wait_the_store_refuses`].
const READERS: &[Reader] = &[
    ("status", |world, id| {
        let status = world.status(id)?;
        ensure_eq!(
            (status.stages[0].state, status.current.as_deref()),
            (StageState::NotReached, Some("code")),
            "code and the current stage"
        );
        ensure!(
            status.waiting_on.is_none() && status.agent.is_none(),
            "status gives a wait on the caller or an agent"
        );
        ensure_eq!(
            (status.line.stage.as_deref(), status.line.state.as_str()),
            (Some("code"), "not reached"),
            "the line"
        );
        if let Some(clues) = status.clues {
            ensure_eq!(clues.state, "not reached", "the clues' state");
        }
        Ok(())
    }),
    ("what is pending", |world, id| {
        refuse_whole(world, None);
        let Answer::Settled { places, .. } = world.engine().settle_every(60) else {
            return Err("the watch's settle was refused".into());
        };
        ensure_eq!(places, vec![id.clone()], "the places pending");
        ensure_eq!(world.terminal.log.count("open"), 1, "the agents opened");
        Ok(())
    }),
    ("a retry", |world, id| {
        // A caller's watch, so the retry's own settle starts nothing.
        world.keep_watch();
        refuse_whole(world, None);
        launched_again(&world.engine().retry(id, Retry::Current, None, false))?;
        ensure_eq!(world.terminal.log.count("open"), 1, "the agents opened");
        Ok(())
    }),
    ("a drop", |world, id| {
        launched_again(&world.engine().drop_place(id, false))?;
        let place = one_place(&world.drive)?;
        ensure_eq!(
            (ended(&place), world.terminal.log.count("open")),
            (Some("dropped"), 0),
            "the place's end and the agents opened"
        );
        Ok(())
    }),
    ("a stop", |world, id| {
        let reason = refused(&world.engine().stop(id, false))?;
        ensure!(reason.contains("has no live agent"), "{reason}");
        Ok(())
    }),
    ("a hibernate", |world, id| {
        refused(&world.engine().hibernate(id, false))?;
        stands_due(world, id, "code", 0)
    }),
    ("a resume", |world, id| {
        let reason = refused(&world.engine().resume(id))?;
        ensure!(reason.contains("nothing to resume"), "{reason}");
        stands_due(world, id, "code", 0)
    }),
    ("the stall", |world, id| {
        stall_and_settle(world, id);
        let held = world.held(id).ok_or("no held state")?;
        ensure!(
            !world.status(id)?.stalled && held.ends.is_empty(),
            "the place stalled: {:?}",
            held.ends
        );
        Ok(())
    }),
    ("the room's count", |world, _| {
        let Answer::Status { host, .. } = world.engine().status(None) else {
            return Err("status was refused".into());
        };
        ensure_eq!(
            (host.running, host.queue.len()),
            (0, 0),
            "the agents and the waits counted"
        );
        Ok(())
    }),
];

/// The act was taken.
fn launched_again(answer: &Answer) -> Outcome {
    match answer.refusal() {
        None => Ok(()),
        Some(reason) => Err(format!("the act was refused: {reason}")),
    }
}

fn each_reader_of_a_stage_not_reached(_: &()) -> Outcome {
    for (reader, answers) in READERS {
        let world = World::new();
        let id = current_and_not_reached(&world).map_err(|why| format!("{reader}: {why}"))?;
        answers(&world, &id).map_err(|why| format!("{reader}: {why}"))?;
    }
    Ok(())
}

/// The words the fake drive store refuses a commit in.
const FULL: &str = "the store's disk is full";

/// The stage `stage` of the place `id` once flume's store refused its
/// start: nothing opened since `opens`, no live start, and the stage not
/// reached, with no other current, so the next settle starts it.
fn waits_to_start(world: &World, id: &PlaceId, stage: &str, opens: usize) -> Outcome {
    ensure_eq!(world.terminal.log.count("open"), opens, "the agents opened");
    let held = world.held(id).ok_or("the place holds no state")?;
    let index = held
        .stages
        .iter()
        .position(|held| held.name == stage)
        .ok_or_else(|| format!("no stage {stage}"))?;
    let waiting = &held.stages[index];
    ensure_eq!(
        waiting.state,
        StageState::NotReached,
        format!("{stage} once its start was refused")
    );
    ensure!(
        waiting.start.as_ref().is_none_or(|start| start.exited()),
        "{stage} holds a live start"
    );
    ensure!(
        held.current.is_none_or(|current| current == index),
        "the current stage is {:?}",
        held.current
    );
    Ok(())
}

/// The next settle, once the store takes commits again, opened one agent
/// since `opens`, and the store's `place` holds run `before.len() + 1` of
/// `stage`, after the runs `before`, each with its ends' outcomes.
fn started_again(
    world: &World,
    opens: usize,
    place: &PlaceFacts,
    stage: &str,
    before: &[(i64, &[&str])],
) -> Outcome {
    ensure_eq!(
        world.terminal.log.count("open"),
        opens + 1,
        "the agents opened by the next settle"
    );
    let mut expected = before.to_vec();
    expected.push((i64::try_from(before.len()).unwrap_or_default() + 1, &[]));
    ensure_eq!(
        runs(place),
        vec![stage_runs(stage, &expected)],
        format!("the store's runs once the next settle started {stage}")
    );
    Ok(())
}

fn a_launchs_start_the_store_refuses(_: &()) -> Outcome {
    let world = World::new();
    world.drive.refuse_holding(STAGE_STARTED, Some(FULL));
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    let id = World::id("fix", "one");
    waits_to_start(&world, &id, "code", 0)?;
    ensure!(
        one_place(&world.drive)?.stages.is_empty(),
        "the store holds a run of the launch"
    );
    world.drive.refuse_holding(STAGE_STARTED, None);
    world.settle(&id);
    started_again(&world, 0, &one_place(&world.drive)?, "code", &[])
}

fn a_fix_rounds_start_the_store_refuses(_: &()) -> Outcome {
    let world = World::new();
    let id = super::settling::fix_begun(&world, "one")?;
    let words = "check test-x failed";
    world
        .queue
        .plan_submits(vec![Plan::Fail(words.into()), Plan::Hold]);
    super::settling::deliver_fix(&world, &id);
    world.drive.refuse_holding(STAGE_STARTED, Some(FULL));
    let opens = world.terminal.log.count("open");
    world.settle(&id);
    waits_to_start(&world, &id, "code", opens)?;
    world.drive.refuse_holding(STAGE_STARTED, None);
    world.settle(&id);
    started_again(
        &world,
        opens,
        &one_place(&world.drive)?,
        "code",
        &[(1, &["delivered"])],
    )?;
    let code = World::identity("fix", "one", "code", 2);
    let prompt = world.prompt(&id, &code).ok_or("code did not start again")?;
    ensure!(prompt.contains(words), "{words} is not in {prompt}");
    Ok(())
}

fn a_standing_roles_start_the_store_refuses(_: &()) -> Outcome {
    use super::standing_roles::{declares, ops_id, ops_run, OPS};
    let world = World::new();
    world.blueprints();
    declares(&world, vec![super::world::desk()], ops_run());
    let fix = super::role_waking::fix_for(&world, "one", &[OPS])?;
    super::settling::deliver_fix(&world, &fix);
    world.queue.plan_submits(vec![Plan::Hold]);
    world.drive.refuse_holding(STAGE_STARTED, Some(FULL));
    let opens = world.terminal.log.count("open");
    world.settle(&fix);
    let id = ops_id();
    waits_to_start(&world, &id, "talk", opens)?;
    world.drive.refuse_holding(STAGE_STARTED, None);
    world.settle(&id);
    let place = world
        .drive
        .places()?
        .into_iter()
        .find(|place| place.launch.name == "east-ops")
        .ok_or("the store holds no east-ops")?;
    started_again(&world, opens, &place, "talk", &[])
}

fn a_sessions_start_the_store_refuses(_: &()) -> Outcome {
    use super::statecharts::{one, one_stage, ON_PASSED};
    let world = World::new();
    let text = one_stage(false, "stage", ON_PASSED);
    world
        .kinds
        .set_kinds(REPOSITORY, vec![one(&text, super::world::listed(1))]);
    world.drive.refuse_holding(STAGE_STARTED, Some(FULL));
    launched(&world.engine.launch(&launch("one", "a", Some("the work"))))?;
    let id = World::id("one", "a");
    waits_to_start(&world, &id, "main.work#1/1", 0)?;
    world.drive.refuse_holding(STAGE_STARTED, None);
    world.settle(&id);
    started_again(&world, 0, &one_place(&world.drive)?, "main.work#1/1", &[])
}

fn a_resume_holds_one_run(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = super::hibernation::hibernated_talk(&world, "one")?;
    world.host.advance(3600);
    let resumed = world.engine().resume(&id);
    ensure!(resumed.refusal().is_none(), "the resume: {resumed:?}");
    ensure_eq!(
        world.stage_state(&id, "talk"),
        Some(StageState::Begun),
        "talk once resumed"
    );
    let place = one_place(&world.drive)?;
    ensure_eq!(
        place.stage("talk").map(|stage| stage.runs.len()),
        Some(1),
        "the runs of talk the store holds"
    );
    kept_and_agreeing(&world, "once talk resumed")
}

fn an_end_commits_first(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = super::settling::fix_begun(&world, "one")?;
    let seen = watch_writes(&world, &id, STAGE_ENDED);
    super::settling::deliver_fix(&world, &id);
    world.settle(&id);
    let delivered = |held: &HeldState| {
        held.ends.iter().any(|end| {
            matches!(
                end.of,
                EndOf::Stage {
                    state: StageState::Delivered,
                    ..
                }
            )
        })
    };
    in_the_write_that_makes_it(&seen, delivered)?;
    ensure!(
        world.held(&id).as_ref().is_some_and(delivered),
        "the held state records no delivery"
    );
    let place = one_place(&world.drive)?;
    ensure_eq!(
        runs(&place),
        vec![stage_runs("code", &[(1, &["delivered"])])],
        "the store's runs"
    );
    Ok(())
}

fn a_run_stops_short_twice(_: &()) -> Outcome {
    use super::open_sessions::{asking, code, stops_short, taken};
    let world = World::new();
    let (id, _) = asking(&world, "one")?;
    taken(&world.engine.retry(
        &id,
        Retry::Stage("code".into()),
        Some("notes.md".into()),
        false,
    ))?;
    stops_short(
        &world,
        &id,
        0,
        &code("one", 1),
        "And which test?",
        StopKind::NeedsAnswer,
    )?;
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::EndedShort),
        "code once it stopped short again"
    );
    ensure_eq!(
        runs(&one_place(&world.drive)?),
        vec![stage_runs("code", &[(1, &["ended-short", "ended-short"])])],
        "the store's runs"
    );
    kept_and_agreeing(&world, "once code stopped short twice")
}

fn an_end_the_store_refuses(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = super::settling::fix_begun(&world, "one")?;
    world.drive.refuse_every(Some("the store's disk is full"));
    super::settling::deliver_fix(&world, &id);
    world.settle(&id);
    let recorded = |world: &World| {
        world.held(&id).is_some_and(|held| {
            held.ends
                .iter()
                .any(|end| matches!(end.of, EndOf::Stage { .. }))
        })
    };
    ensure!(
        !recorded(&world),
        "a write recorded the end the store refused"
    );
    ensure_eq!(
        runs(&one_place(&world.drive)?),
        vec![stage_runs("code", &[(1, &[])])],
        "the store's runs once it refused the end"
    );
    world.drive.refuse_every(None);
    world.settle(&id);
    ensure!(recorded(&world), "the next settle recorded no end");
    ensure_eq!(
        runs(&one_place(&world.drive)?),
        vec![stage_runs("code", &[(1, &["delivered"])])],
        "the store's runs at the next settle"
    );
    Ok(())
}

fn two_settles_of_one_end(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = super::settling::fix_begun(&world, "one")?;
    super::settling::deliver_fix(&world, &id);
    // The second settles in full just before the first's next write, as two
    // processes reading one end at once do.
    let (first, second) = (world.engine(), world.engine());
    let other = id.clone();
    world.store.before_next_write(move || {
        second.settle(Some(&other));
    });
    first.settle(Some(&id));
    let place = one_place(&world.drive)?;
    ensure_eq!(
        runs(&place),
        vec![stage_runs("code", &[(1, &["delivered"])])],
        "the store's runs"
    );
    ensure_eq!(
        taken_of(&world.drive, STAGE_ENDED),
        1,
        "the ends of runs the store took"
    );
    let held = world.held(&id).ok_or("the place holds no state")?;
    ensure_eq!(
        held.ends
            .iter()
            .filter(|end| matches!(
                end.of,
                EndOf::Stage {
                    state: StageState::Delivered,
                    ..
                }
            ))
            .count(),
        1,
        "the deliveries the held state records"
    );
    kept_and_agreeing(&world, "once both settled")
}

/// The ids of the waits on its caller that the place `place`, by its id in
/// flume's store, began in `events` for its stage `stage`, in order.
pub fn waits_on_caller(events: &[Event], place: &str, stage: &str) -> Vec<String> {
    events
        .iter()
        .filter_map(|event| match event {
            Event::WaitStarted(began)
                if began.place_id.as_str() == place
                    && matches!(began.waiting_on, v10::WaitOn::Person)
                    && began.stage.0.as_deref() == Some(stage) =>
            {
                Some(began.wait_id.to_string())
            }
            _ => None,
        })
        .collect()
}

/// Where `events` end the wait `wait`.
pub fn wait_ended_at(events: &[Event], wait: &str) -> Option<usize> {
    events.iter().position(
        |event| matches!(event, Event::WaitEnded(ended) if ended.wait_id.as_str() == wait),
    )
}

/// The questions the store holds of its one place, each by its key, with
/// its id and its moves.
fn questions(world: &World) -> Result<Vec<(String, String, Vec<String>)>, String> {
    Ok(one_place(&world.drive)?
        .questions
        .into_iter()
        .map(|question| (question.key, question.id, question.moves))
        .collect())
}

fn words(moves: &[&str]) -> Vec<String> {
    moves.iter().map(|word| (*word).to_string()).collect()
}

fn a_question_asked(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_asking(&world, "one")?;
    world.settle(&id);
    asked_with_the_end(&world.drive)?;
    ensure_eq!(
        questions(&world)?
            .into_iter()
            .map(|(key, _, moves)| (key, moves))
            .collect::<Vec<_>>(),
        vec![(
            asking_key().to_string(),
            words(&["answer", "retry", "drop", "ask"])
        )],
        "the question and the moves it takes"
    );
    kept_and_agreeing(&world, "once code stopped short")
}

/// The fix `name` begun, its code stage's agent lost, settled: its wait's
/// key.
fn fix_lost(world: &World, name: &str) -> Result<(PlaceId, String), String> {
    let id = fix_begun(world, name)?;
    world
        .terminal
        .kill(&World::identity("fix", name, "code", 1));
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Lost),
        "the code stage"
    );
    let waiting = world
        .status(&id)?
        .waiting_on
        .ok_or("the place waits on nobody")?;
    let since = waiting.since.ok_or("the wait has no since")?;
    Ok((id, format!("wait/lost/code/{since}")))
}

fn a_wait_that_moved_on(_: &()) -> Outcome {
    let world = World::new();
    let (id, key) = fix_lost(&world, "one")?;
    kept_and_agreeing(&world, "once code was lost")?;
    let asked = questions(&world)?;
    ensure_eq!(asked.len(), 1, "the store's questions");
    let (_, question, moves) = asked[0].clone();
    ensure_eq!(
        moves.clone(),
        words(&["retry", "drop"]),
        "the lost wait's moves"
    );
    let retried = world
        .engine
        .retry(&id, Retry::Stage("code".into()), None, false);
    ensure!(retried.refusal().is_none(), "the retry: {retried:?}");
    let events = world.drive.events();
    let waits = waits_on_caller(&events, &trace_of(&world, &id)?, "code");
    ensure_eq!(waits.len(), 1, "code's waits on the caller");
    let over = wait_ended_at(&events, &waits[0]).ok_or("the lost wait did not end")?;
    let started = events
        .iter()
        .rposition(|event| event.name() == STAGE_STARTED);
    ensure!(
        taken_of(&world.drive, STAGE_STARTED) == 2 && Some(over) < started,
        "the lost wait ended not before code's run 2: {over}, {started:?}"
    );
    let held = world.held(&id).ok_or("the place holds no state")?;
    ensure!(
        drive::held_questions(&held)
            .iter()
            .all(|asked| asked.facts.key != key),
        "the place still asks the lost wait's question"
    );
    let (_, given) =
        facts_of_status(&world.status(&id)?).ok_or("status gives the place no store_id")?;
    ensure_eq!(given.questions, vec![], "the questions status gives");
    ensure_eq!(
        questions(&world)?,
        vec![(key, question, moves)],
        "the wait's question in the store, as asked"
    );
    ensure!(
        one_place(&world.drive)?.questions[0].answer.is_none(),
        "the wait's question holds an answer"
    );
    ensure_eq!(
        taken_of(&world.drive, QUESTION_ASKED),
        1,
        "the questions the store took"
    );
    kept_and_agreeing(&world, "once code started again")
}

fn a_lost_agent_and_its_stall(_: &()) -> Outcome {
    let world = World::new();
    let (id, key) = fix_lost(&world, "one")?;
    kept_and_agreeing(&world, "once code was lost")?;
    let words_of = |world: &World| -> Result<Vec<(String, Option<String>)>, String> {
        Ok(one_place(&world.drive)?
            .questions
            .into_iter()
            .map(|question| (question.key, question.words))
            .collect())
    };
    ensure_eq!(
        words_of(&world)?,
        vec![(key.clone(), Some("lost".to_string()))],
        "the store's one question once code was lost"
    );
    stall_and_settle(&world, &id);
    ensure!(world.status(&id)?.stalled, "the place did not stall");
    kept_and_agreeing(&world, "once the place stalled")?;
    ensure_eq!(
        words_of(&world)?,
        vec![(key, Some("lost".to_string()))],
        "the store's one question once the place stalled"
    );
    Ok(())
}

fn a_readiness_that_fails_again(_: &()) -> Outcome {
    let world = World::new();
    world
        .place
        .set_readiness(REPOSITORY, &[("install", false, "exit 1")]);
    launched(
        &world
            .engine
            .launch(&launch("change", "plan", Some("plan it"))),
    )?;
    let id = World::id("change", "plan");
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "construct"),
        Some(StageState::WaitingOnReadiness),
        "construct"
    );
    kept_and_agreeing(&world, "once readiness failed")?;
    let first = one_place(&world.drive)?
        .questions
        .into_iter()
        .find(|question| question.key.starts_with("wait/unready/construct/"))
        .ok_or("the store holds no question of the readiness")?;
    ensure!(
        first
            .words
            .as_deref()
            .is_some_and(|words| words.contains("install")),
        "the question's words: {:?}",
        first.words
    );
    // A retry runs readiness again, which fails at another step: the same
    // wait, so the same question, which status gives with its new words.
    world.place.set_readiness(
        REPOSITORY,
        &[("install", true, "done"), ("build", false, "exit 2")],
    );
    let retried = world
        .engine
        .retry(&id, Retry::Stage("construct".into()), None, false);
    ensure!(retried.refusal().is_none(), "flume retry: {retried:?}");
    world.settle(&id);
    let again = one_place(&world.drive)?
        .questions
        .into_iter()
        .find(|question| question.key.starts_with("wait/unready/construct/"))
        .ok_or("the store holds no question of the readiness")?;
    ensure_eq!(again, first.clone(), "the store's question, as first asked");
    ensure_eq!(
        taken_of(&world.drive, QUESTION_ASKED),
        1,
        "the questions the store took"
    );
    let (_, given) =
        facts_of_status(&world.status(&id)?).ok_or("status gives the place no store_id")?;
    let given = given
        .questions
        .into_iter()
        .find(|question| question.key == first.key)
        .ok_or("status asks no question of the readiness under its key")?;
    ensure_eq!(given.id, first.id, "the question's id");
    let words = given.words.unwrap_or_default();
    ensure!(
        words.contains("build") && !words.contains("install"),
        "the question's words as status gives them: {words}"
    );
    agreeing_but_words_of(&world, "once readiness failed again", Some(&first.key))
}

fn a_kinds_waits_words(_: &()) -> Outcome {
    let world = World::new();
    world.has_wait("change", &["code"]);
    launched(
        &world
            .engine
            .launch(&launch("change", "plan", Some("plan it"))),
    )?;
    let id = World::id("change", "plan");
    world.settle(&id);
    write_change(&world, "plan");
    world.settle(&id);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::WaitingOnCaller),
        "code at construct's delivery"
    );
    kept_and_agreeing(&world, "once code waited on its caller")?;
    let held = one_place(&world.drive)?
        .questions
        .into_iter()
        .find(|question| question.key.starts_with("wait/kind_waits/code/"))
        .ok_or("the store holds no question of code's wait")?;
    ensure_eq!(
        (held.words.as_deref(), held.moves),
        (
            Some("waiting for a retry: its kind has code wait for its caller"),
            words(&["retry", "drop"])
        ),
        "the wait's question"
    );
    Ok(())
}

/// A world whose host's attachments name `drv-a`, its store open beside
/// `local`'s, as flume host opens each.
fn attached_to_drv_a() -> World {
    let world = World::new();
    world.host.set_attached_drives(&["drv-a"]);
    world.drives.open("drv-a");
    world
}

/// The trace of the place `id`, its id in flume's store.
fn trace_of(world: &World, id: &PlaceId) -> Result<String, String> {
    world
        .held(id)
        .and_then(|held| held.trace)
        .map(|trace| trace.trace)
        .ok_or_else(|| format!("the place {id} names no trace"))
}

/// The ids of the places the store of `drive` holds, and the ids of the
/// places its events name.
fn held_in(world: &World, drive: &str) -> Result<(Vec<String>, Vec<String>), String> {
    let store = world
        .drives
        .get(drive)
        .ok_or_else(|| format!("no store of {drive}"))?;
    let places = store.places()?.into_iter().map(|place| place.id).collect();
    let mut named: Vec<String> = store
        .events()
        .iter()
        .filter_map(|event| event.place().map(str::to_string))
        .collect();
    named.sort();
    named.dedup();
    Ok((places, named))
}

/// drive-stores' "Two places of two drives".
fn two_places_of_two_drives(_: &()) -> Outcome {
    let world = attached_to_drv_a();
    world.terminal.comes_up(AgentState::Unknown);
    let named = Launch {
        drive: Some("drv-a".into()),
        ..launch("fix", "one", Some("x"))
    };
    launched(&world.engine.launch(&named))?;
    launched(&world.engine.launch(&launch("fix", "two", Some("x"))))?;
    let one = trace_of(&world, &World::id("fix", "one"))?;
    let two = trace_of(&world, &World::id("fix", "two"))?;
    ensure_eq!(
        held_in(&world, "drv-a")?,
        (vec![one.clone()], vec![one.clone()]),
        "drv-a's places, and the places its events name"
    );
    ensure_eq!(
        held_in(&world, LOCAL_DRIVE)?,
        (vec![two.clone()], vec![two.clone()]),
        "local's places, and the places its events name"
    );
    for (drive, id) in [("drv-a", &one), (LOCAL_DRIVE, &two)] {
        let place = world
            .drives
            .store(drive)
            .place(id)?
            .ok_or_else(|| format!("{drive}'s store holds no place {id}"))?;
        ensure_eq!(
            runs(&place),
            vec![("code".to_string(), vec![(1, vec![])])],
            format!("the runs of {drive}'s place")
        );
    }
    kept_and_agreeing(&world, "after two launches of two drives")
}

/// drive-stores' "An end goes to its place's drive".
fn an_end_goes_to_its_places_drive(_: &()) -> Outcome {
    let world = attached_to_drv_a();
    let id = World::id("fix", "one");
    let named = Launch {
        drive: Some("drv-a".into()),
        ..launch("fix", "one", Some("x"))
    };
    launched(&world.engine.launch(&named))?;
    world.settle(&id);
    let trace = trace_of(&world, &id)?;
    let answer = world.engine.drop_place(&id, true);
    ensure!(answer.refusal().is_none(), "the drop: {answer:?}");
    let attached = world.drives.get("drv-a").ok_or("no store of drv-a")?;
    let ended = attached.place(&trace)?.and_then(|place| place.ended);
    ensure_eq!(
        ended.map(|ended| ended.outcome),
        Some("dropped".to_string()),
        "the place's end in drv-a's store"
    );
    ensure_eq!(
        world.drive.events(),
        Vec::<Event>::new(),
        "the events of local's store"
    );
    Ok(())
}

/// drive-stores' "Status joins each place with its own store".
fn status_joins_each_place_with_its_own_store(_: &()) -> Outcome {
    let world = attached_to_drv_a();
    let named = Launch {
        drive: Some("drv-a".into()),
        ..launch("fix", "one", Some("x"))
    };
    launched(&world.engine.launch(&named))?;
    launched(&world.engine.launch(&launch("fix", "two", Some("x"))))?;
    for (name, drive) in [("one", "drv-a"), ("two", LOCAL_DRIVE)] {
        let status = world.status(&World::id("fix", name))?;
        ensure_eq!(
            (status.name, status.branch, status.drive),
            (name.to_string(), format!("fix/{name}"), drive.to_string()),
            format!("the launch status joins with fix--{name}")
        );
    }
    let Answer::Status { places, .. } = world.engine().status(None) else {
        return Err("status answered otherwise".into());
    };
    let mut joined: Vec<(String, String)> = places
        .iter()
        .map(|place| (place.name.clone(), place.drive.clone()))
        .collect();
    joined.sort();
    ensure_eq!(
        joined,
        vec![
            ("one".to_string(), "drv-a".to_string()),
            ("two".to_string(), LOCAL_DRIVE.to_string())
        ],
        "every place status gives, each with its drive"
    );
    kept_and_agreeing(&world, "after two launches of two drives")
}

/// drive-stores' "Each drive's places".
fn each_drives_places(_: &()) -> Outcome {
    let world = attached_to_drv_a();
    let one = fix_asking_in(&world, "one", Some("drv-a"))?;
    let two = fix_asking_in(&world, "two", None)?;
    for (id, drive, other) in [(&one, "drv-a", LOCAL_DRIVE), (&two, LOCAL_DRIVE, "drv-a")] {
        let trace = trace_of(&world, id)?;
        let questions = |of: &str| -> Result<Vec<String>, String> {
            Ok(world
                .drives
                .store(of)
                .place(&trace)?
                .map(|place| {
                    place
                        .questions
                        .into_iter()
                        .map(|question| question.key)
                        .collect()
                })
                .unwrap_or_default())
        };
        ensure_eq!(
            questions(drive)?,
            vec![asking_key().to_string()],
            format!("the questions of {id} in {drive}'s store")
        );
        ensure_eq!(
            questions(other)?,
            Vec::<String>::new(),
            format!("the questions of {id} in {other}'s store")
        );
    }
    kept_and_agreeing(&world, "once each stopped short")
}

/// The store's place whose launch names `name`.
fn named(drive: &FakeDriveStore, name: &str) -> Result<PlaceFacts, String> {
    drive
        .places()?
        .into_iter()
        .find(|place| place.launch.name == name)
        .ok_or_else(|| format!("the store holds no place {name}"))
}

/// drive-stores' "A caller's launch and a role's run": a fix launched in the stream `work` at priority 5 and
/// a standing role's run woken each commit `v10.PlaceLaunched` in the
/// first write of their place, the fix's with its stream and priority, the
/// role's run's with those status gives it
/// (flumes-store-records-each-wait-for-room-and-each-priority).
fn a_callers_launch_and_a_roles_run(_: &()) -> Outcome {
    use super::standing_roles::{declares, ops_id, ops_run, OPS};
    let world = World::new();
    world.blueprints();
    declares(&world, vec![super::world::desk()], ops_run());
    world.host.set_stream("work", Some(Stream::default()));
    let fix = World::id("fix", "one");
    let fix_writes = watch_writes(&world, &fix, PLACE_LAUNCHED);
    launched(&world.engine.launch(&Launch {
        stream: Some("work".into()),
        priority: 5,
        recipients: vec![OPS.into()],
        ..launch("fix", "one", Some("x"))
    }))?;
    in_the_write_that_makes_it(&fix_writes, |_| true)?;
    ensure_eq!(
        taken_of(&world.drive, PLACE_LAUNCHED),
        1,
        "the launches in the store once the fix is launched"
    );
    world.settle(&fix);
    super::settling::deliver_fix(&world, &fix);
    world.queue.plan_submits(vec![Plan::Hold]);
    let ops = ops_id();
    let ops_writes = watch_writes(&world, &ops, PLACE_LAUNCHED);
    world.settle(&fix);
    in_the_write_that_makes_it(&ops_writes, |_| true)?;
    ensure_eq!(
        taken_of(&world.drive, PLACE_LAUNCHED),
        2,
        "the launches in the store once the role's run is launched"
    );
    let stored = named(&world.drive, "one")?;
    ensure_eq!(
        (stored.launch.stream.as_deref(), stored.launch.priority),
        (Some("work"), Some(5)),
        "the fix's stream and priority in the store"
    );
    ensure_eq!(stored.priority, Some(5), "the fix's priority now");
    let status = world.status(&ops)?;
    let stored = named(&world.drive, "east-ops")?;
    ensure_eq!(
        (stored.launch.stream.clone(), stored.priority),
        (Some(status.stream.name.clone()), Some(status.priority)),
        "the role's run's stream and priority in the store and in status"
    );
    Ok(())
}

/// drive-stores' "A priority raised": a caller raises a live fix's priority
/// from 0 to 7, then sets it to 7 again: the store takes one
/// `PlacePriorityChanged` 7, in the write of the priority, and the
/// store and status give the place the priority 7
/// (an-act-is-done-only-after-its-event-is-committed,
/// flumes-store-records-each-wait-for-room-and-each-priority).
fn a_priority_raised(_: &()) -> Outcome {
    let world = World::new();
    let fix = super::settling::fix_begun(&world, "one")?;
    ensure_eq!(world.status(&fix)?.priority, 0, "the fix's priority");
    let seen = watch_writes(&world, &fix, PLACE_PRIORITY_CHANGED);
    for again in [false, true] {
        let raised = world.engine.priority(&fix, 7);
        ensure!(
            raised.refusal().is_none(),
            "the priority 7, again {again}, was refused: {raised:?}"
        );
    }
    in_the_write_that_makes_it(&seen, |held| held.priority == 7)?;
    let changed: Vec<Event> = world
        .drive
        .taken()
        .into_iter()
        .flatten()
        .filter(|event| event.name() == PLACE_PRIORITY_CHANGED)
        .collect();
    ensure_eq!(changed.len(), 1, "the changes of priority the store took");
    ensure_eq!(
        changed[0].args()["priority"],
        serde_json::json!(7),
        "the priority the store took"
    );
    ensure_eq!(
        world
            .drive
            .commits()
            .iter()
            .filter(|(events, _)| events
                .iter()
                .any(|event| event.name() == PLACE_PRIORITY_CHANGED))
            .count(),
        1,
        "the commits of a change of priority asked"
    );
    ensure_eq!(
        named(&world.drive, "one")?.priority,
        Some(7),
        "the store's priority"
    );
    ensure_eq!(world.status(&fix)?.priority, 7, "status's priority");
    Ok(())
}

/// drive-stores' "A priority the store refuses": a caller's change of
/// priority the store refuses is refused with the store's words, and the
/// place keeps its priority (an-act-is-done-only-after-its-event-is-committed).
fn a_priority_the_store_refuses(_: &()) -> Outcome {
    let world = World::new();
    let fix = super::settling::fix_begun(&world, "one")?;
    world.drive.refuse_every(Some(FULL));
    let reason = refused(&world.engine.priority(&fix, 7))?;
    ensure!(
        reason.contains(FULL) && reason.contains(&fix.0),
        "the refusal names not the store's words and the place: {reason}"
    );
    world.drive.refuse_every(None);
    ensure_eq!(world.status(&fix)?.priority, 0, "status's priority");
    ensure_eq!(
        named(&world.drive, "one")?.priority,
        Some(0),
        "the store's priority"
    );
    Ok(())
}

/// The state of the stage `stage` of the held state `held`.
fn state_of(held: &HeldState, stage: &str) -> Option<StageState> {
    held.stages
        .iter()
        .find(|held| held.name == stage)
        .map(|held| held.state)
}

/// When status's host queue gives the stage `stage` of the place `id`
/// waiting since.
fn queued_since(world: &World, id: &PlaceId, stage: &str) -> Result<Seconds, String> {
    let Answer::Status { host, .. } = world.engine().status(None) else {
        return Err("status answered otherwise".into());
    };
    host.queue
        .iter()
        .find(|queued| &queued.place == id && queued.stage == stage)
        .and_then(|queued| queued.since)
        .ok_or_else(|| format!("status's queue gives no {id}'s {stage} waiting since a time"))
}

/// The wait for room of the stage `stage`, begun at `began` and ended at
/// `ended` where it ended.
fn room_wait(stage: &str, began: Seconds, ended: Option<Seconds>) -> RoomWaitFacts {
    RoomWaitFacts {
        stage: stage.into(),
        began_at: rfc3339_of(began),
        ended_at: ended.map(rfc3339_of),
    }
}

/// Two fixes on a host of one agent: the
/// first runs, and the second's code stage waits for room. The second,
/// and what stood before each write of it, with how many `name` events
/// the store took.
fn a_second_fix_waits(world: &World, name: &'static str) -> Result<(PlaceId, Seen), String> {
    world.host.set_bound(Some(1));
    super::settling::fix_begun(world, "one")?;
    let two = World::id("fix", "two");
    let seen = watch_writes(world, &two, name);
    super::settling::fix_begun(world, "two")?;
    ensure_eq!(
        world.stage_state(&two, "code"),
        Some(StageState::WaitingForRoom),
        "two's code"
    );
    Ok((two, seen))
}

/// drive-stores' "A stage that comes to wait": the write that leaves the
/// second fix's code stage waiting for room commits `StageStartDelayed`
/// at the `since` status gives the stage, and the store holds the wait
/// open (a-wait-for-room-begins-and-ends-in-the-store-with-the-write-that-makes-or-ends-it).
fn a_stage_that_comes_to_wait(_: &()) -> Outcome {
    let world = World::new();
    let (two, seen) = a_second_fix_waits(&world, ROOM_WAIT_BEGAN)?;
    in_the_write_that_makes_it(&seen, |held| {
        state_of(held, "code") == Some(StageState::WaitingForRoom)
    })?;
    let since = queued_since(&world, &two, "code")?;
    ensure_eq!(
        named(&world.drive, "two")?.waits,
        vec![room_wait("code", since, None)],
        "the store's waits of two"
    );
    ensure_eq!(
        named(&world.drive, "one")?.waits,
        vec![],
        "the store's waits of one"
    );
    Ok(())
}

/// drive-stores' "A wait that ends in a start": once the first fix lands,
/// the write of the second's start commits `StageStartDelayEnded` and
/// `StageStarted` of its code stage, and the store holds the stage's
/// one wait ended at the start
/// (a-wait-for-room-begins-and-ends-in-the-store-with-the-write-that-makes-or-ends-it).
fn a_wait_that_ends_in_a_start(_: &()) -> Outcome {
    let world = World::new();
    let (two, _) = a_second_fix_waits(&world, ROOM_WAIT_BEGAN)?;
    let since = queued_since(&world, &two, "code")?;
    let ended = watch_writes(&world, &two, ROOM_WAIT_ENDED);
    let started = watch_writes(&world, &two, STAGE_STARTED);
    let one = World::id("fix", "one");
    super::settling::deliver_fix(&world, &one);
    world.settle(&one);
    ensure!(
        world
            .stage_state(&two, "code")
            .is_some_and(StageState::running),
        "two's code did not start"
    );
    let left_the_wait =
        |held: &HeldState| state_of(held, "code") != Some(StageState::WaitingForRoom);
    in_the_write_that_makes_it(&ended, left_the_wait)?;
    in_the_write_that_makes_it(&started, left_the_wait)?;
    ensure!(
        world.drive.taken().iter().any(|events| {
            [ROOM_WAIT_ENDED, STAGE_STARTED]
                .iter()
                .all(|name| events.iter().any(|event| event.name() == *name))
        }),
        "no one commit holds the end of two's wait and its start"
    );
    let waits = named(&world.drive, "two")?.waits;
    ensure_eq!(waits.len(), 1, "the store's waits of two: {waits:?}");
    ensure!(
        waits[0].began_at == rfc3339_of(since) && waits[0].ended_at.is_some(),
        "the store's wait of two's code is not the one wait, ended: {waits:?}"
    );
    Ok(())
}

/// drive-stores' "A retry that ends a wait": on a full host, each retry of
/// a code stage that waits for room ends its wait in its own write and its
/// fresh run waits again under a wait of its own, begun at the retry; once
/// room frees, one agent starts, given the last retry's words and none of
/// an earlier wait's (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one,
/// a-wait-for-room-begins-and-ends-in-the-store-with-the-write-that-makes-or-ends-it).
fn a_retry_replaces_a_wait(_: &()) -> Outcome {
    let world = World::new();
    let (two, _) = a_second_fix_waits(&world, ROOM_WAIT_BEGAN)?;
    let since = queued_since(&world, &two, "code")?;
    let mut retried = vec![];
    for words in ["Read the parser first.", "Mend the parser."] {
        world.host.advance(60);
        retried.push(world.host.now());
        let answer =
            world
                .engine
                .retry(&two, Retry::Stage("code".into()), Some(words.into()), false);
        ensure!(
            answer.refusal().is_none(),
            "the retry was refused: {answer:?}"
        );
        ensure_eq!(
            world.stage_state(&two, "code"),
            Some(StageState::WaitingForRoom),
            "two's code once retried on a full host"
        );
    }
    ensure_eq!(
        named(&world.drive, "two")?.waits,
        vec![
            room_wait("code", since, Some(retried[0])),
            room_wait("code", retried[0], Some(retried[1])),
            room_wait("code", retried[1], None),
        ],
        "the store's waits of two's code"
    );
    // Each wait ends before the next begins.
    let names: Vec<String> = world
        .drive
        .taken()
        .into_iter()
        .flatten()
        .map(|event| event.name().to_string())
        .filter(|name| ROOM_WAITS.contains(&name.as_str()))
        .collect();
    ensure_eq!(
        names,
        vec![
            ROOM_WAIT_BEGAN,
            ROOM_WAIT_ENDED,
            ROOM_WAIT_BEGAN,
            ROOM_WAIT_ENDED,
            ROOM_WAIT_BEGAN,
        ],
        "the store's waits of two's code, in the order committed"
    );
    let held = world.held(&two).ok_or("two holds no state")?;
    let waiting: Vec<&str> = held
        .stages
        .iter()
        .filter(|stage| stage.state == StageState::WaitingForRoom)
        .map(|stage| stage.name.as_str())
        .collect();
    ensure_eq!(waiting, vec!["code"], "two's stages that wait");
    let opened = world.terminal.log.count("open");
    let one = World::id("fix", "one");
    super::settling::deliver_fix(&world, &one);
    world.settle(&one);
    world.settle(&two);
    ensure_eq!(
        world.terminal.log.count("open"),
        opened + 1,
        "agents opened once room freed"
    );
    // Each retry's end of the wait that it replaced, and the end of the last
    // wait, stand before the run's start in the store.
    let names: Vec<String> = world
        .drive
        .taken()
        .into_iter()
        .flatten()
        .map(|event| event.name().to_string())
        .filter(|name| ROOM_WAITS.contains(&name.as_str()) || name == STAGE_STARTED)
        .collect();
    let started = names
        .iter()
        .rposition(|name| name == STAGE_STARTED)
        .ok_or("the store holds no start")?;
    ensure_eq!(
        names[..started]
            .iter()
            .filter(|name| *name == ROOM_WAIT_ENDED)
            .count(),
        3,
        "the ends of waits the store took before two's start"
    );
    let identity = World::identity("fix", "two", "code", 1);
    let prompt = world
        .prompt(&two, &identity)
        .ok_or("two's code was given no prompt")?;
    ensure!(
        prompt.contains("Mend the parser.") && !prompt.contains("Read the parser first."),
        "two's code's prompt holds not the last retry's words alone: {prompt}"
    );
    Ok(())
}

/// The stage of a store's event that names one, by the event's name.
fn stage_event(event: &Event) -> Option<(&'static str, String)> {
    match event {
        Event::StageStartDelayed(began) => Some((event.name(), began.stage.to_string())),
        Event::StageStartDelayEnded(ended) => Some((event.name(), ended.stage.to_string())),
        Event::V10StageStarted(started) => Some((event.name(), started.stage.to_string())),
        _ => None,
    }
}

/// statechart-kinds' "A waiting session of a passed stage": on a host of
/// one agent, build's second session waits for room while its first
/// works; the first delivers, build passes under its join of any, and the
/// wait of the second ends in the store before test's session starts
/// (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
fn a_passed_stages_wait_ends_before_the_next_starts(_: &()) -> Outcome {
    let world = World::new();
    world
        .kinds
        .set_kinds(REPOSITORY, vec![super::statecharts::any_build_test()]);
    world.host.set_bound(Some(1));
    launched(&world.engine.launch(&launch("bt", "a", None)))?;
    let id = World::id("bt", "a");
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "main.build#1/2"),
        Some(StageState::WaitingForRoom),
        "build's second session on a host of one"
    );
    world.commit("bt/a", &["build.rs"]);
    for _ in 0..6 {
        world.settle(&id);
    }
    ensure_eq!(
        world.stage_state(&id, "main.build#1/2"),
        Some(StageState::Stopped),
        "build's waiting session once build passed"
    );
    ensure!(
        world
            .stage_state(&id, "main.test#1/1")
            .is_some_and(StageState::running),
        "test's session did not start: {:?}",
        world.stage_state(&id, "main.test#1/1")
    );
    let order: Vec<(&'static str, String)> = world
        .drive
        .taken()
        .iter()
        .flatten()
        .filter_map(stage_event)
        .collect();
    let ended = order
        .iter()
        .position(|event| *event == (ROOM_WAIT_ENDED, "main.build#1/2".to_string()))
        .ok_or(format!("the store holds no end of build's wait: {order:?}"))?;
    let started = order
        .iter()
        .position(|(name, stage)| *name == STAGE_STARTED && stage == "main.test#1/1")
        .ok_or(format!("the store holds no start of test: {order:?}"))?;
    ensure!(
        ended < started,
        "test started before build's wait ended: {order:?}"
    );
    Ok(())
}

/// drive-stores' "A wait that ends with its place": on a full host, a
/// caller's drop of a fix whose code stage waits for room ends the place
/// dropped and the stage's wait, so no wait outlives its place
/// (flumes-store-records-each-wait-for-room-and-each-priority).
fn a_wait_that_ends_with_its_place(_: &()) -> Outcome {
    let world = World::new();
    let (two, _) = a_second_fix_waits(&world, ROOM_WAIT_BEGAN)?;
    let since = queued_since(&world, &two, "code")?;
    world.host.advance(60);
    let dropped = world.engine.drop_place(&two, false);
    ensure!(
        dropped.refusal().is_none(),
        "the drop was refused: {dropped:?}"
    );
    let place = named(&world.drive, "two")?;
    ensure_eq!(ended(&place), Some("dropped"), "the store's end of two");
    ensure_eq!(place.waits.len(), 1, "the store's waits of two");
    ensure!(
        place.waits[0].began_at == rfc3339_of(since) && place.waits[0].ended_at.is_some(),
        "the store's wait of two's code is not ended: {:?}",
        place.waits
    );
    Ok(())
}

/// drive-stores' "A begin the store refuses": where the store refuses each
/// commit holding `v10.StageStartDelayed`, the second fix's code stage is
/// written waiting by no write and the store holds no wait of it; the
/// settle once the store takes the commits again records the wait, and
/// status gives the stage waiting for room
/// (flume-confirms-an-outcome-only-once-it-acted-on-it).
fn a_begin_the_store_refuses(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_bound(Some(1));
    world.drive.refuse_holding(ROOM_WAIT_BEGAN, Some(FULL));
    super::settling::fix_begun(&world, "one")?;
    launched(&world.engine.launch(&launch("fix", "two", Some("x"))))?;
    let two = World::id("fix", "two");
    world.settle(&two);
    ensure!(
        world.stage_state(&two, "code") != Some(StageState::WaitingForRoom),
        "two's code was written waiting while the store refused its wait"
    );
    ensure_eq!(
        named(&world.drive, "two")?.waits,
        vec![],
        "the store's waits of two once it refused the begin"
    );
    ensure!(
        world
            .drive
            .commits()
            .iter()
            .any(|(events, taken)| !taken
                && events.iter().any(|event| event.name() == ROOM_WAIT_BEGAN)),
        "no begin of a wait was asked of the store"
    );
    world.drive.refuse_holding(ROOM_WAIT_BEGAN, None);
    world.settle(&two);
    ensure_eq!(
        world.status(&two)?.stages[0].state,
        StageState::WaitingForRoom,
        "two's code as status gives it once the store takes the begin"
    );
    let since = queued_since(&world, &two, "code")?;
    ensure_eq!(
        named(&world.drive, "two")?.waits,
        vec![room_wait("code", since, None)],
        "the store's waits of two once it takes the begin"
    );
    Ok(())
}

/// drive-stores' "An agent's run": a fix's code stage's one start is
/// `v10.StageStarted`, which says that it runs no command, and the store
/// holds no start of another version.
fn a_runs_start_says_it_runs_an_agent(_: &()) -> Outcome {
    let world = World::new();
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    let starts: Vec<(&str, serde_json::Value, serde_json::Value)> = world
        .drive
        .events()
        .iter()
        .filter(|event| event.name().ends_with(".StageStarted"))
        .map(|event| {
            let start = event.args();
            (
                event.name(),
                start["stage"].clone(),
                start["runs_command"].clone(),
            )
        })
        .collect();
    ensure_eq!(
        starts,
        vec![(
            STAGE_STARTED,
            serde_json::json!("code"),
            serde_json::json!(false)
        )],
        "the store's starts"
    );
    Ok(())
}

/// A place's stream, its priority, and the stages of its open waits.
type Streamed = (Option<String>, Option<i64>, Vec<String>);

/// The stream, the priority and the stages of the open waits that status
/// gives the place named `name`, read for the store.
fn status_waits(world: &World, name: &str) -> Result<Streamed, String> {
    let (_, facts) = status_places(world)?
        .into_iter()
        .find(|(_, facts)| facts.launch.name == name)
        .ok_or_else(|| format!("status gives no place {name}"))?;
    Ok((
        facts.stream,
        facts.priority,
        facts.waits.into_iter().map(|wait| wait.stage).collect(),
    ))
}

/// drive-stores' "Through a waiting place's life over the fakes": on a
/// host of one agent, status and the store
/// give the same stream, priority and open waits once a second fix waits
/// for room, once its priority is raised, and once the first lands and the
/// second's code stage starts (each-event-of-a-place-holds-its-own-facts,
/// the-cloud-learns-flumes-status-from-flumes-store).
fn through_a_waiting_places_life(_: &()) -> Outcome {
    let world = World::new();
    let (two, _) = a_second_fix_waits(&world, ROOM_WAIT_BEGAN)?;
    kept_and_agreeing(&world, "once two waits for room")?;
    ensure_eq!(
        status_waits(&world, "two")?,
        (
            Some(DEFAULT_STREAM.to_string()),
            Some(0),
            vec!["code".to_string()]
        ),
        "two's stream, priority and open waits as status gives them"
    );
    let raised = world.engine.priority(&two, 7);
    ensure!(
        raised.refusal().is_none(),
        "the priority was refused: {raised:?}"
    );
    kept_and_agreeing(&world, "once two's priority is raised")?;
    ensure_eq!(
        status_waits(&world, "two")?.1,
        Some(7),
        "two's priority as status gives it"
    );
    let one = World::id("fix", "one");
    super::settling::deliver_fix(&world, &one);
    world.settle(&one);
    ensure!(
        world
            .stage_state(&two, "code")
            .is_some_and(StageState::running),
        "two's code did not start"
    );
    kept_and_agreeing(&world, "once one landed and two's code started")?;
    ensure_eq!(
        status_waits(&world, "two")?.2,
        Vec::<String>::new(),
        "two's open waits as status gives them"
    );
    ensure_eq!(
        named(&world.drive, "two")?.waits.len(),
        1,
        "the store's waits of two, the one ended"
    );
    Ok(())
}

/// drive-stores' "Through a move over the fakes": on a host declaring
/// `work` and `personal`, a fix
/// launched in `work` and then moved by a live control to `personal`,
/// status and the store agree at each step; once the move is done both give the fix `personal`, and the
/// store's launch of it keeps `work`
/// (a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents,
/// the-cloud-learns-flumes-status-from-flumes-store).
fn through_a_move_over_the_fakes(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_stream("work", Some(Stream::default()));
    world.host.set_stream("personal", Some(Stream::default()));
    launched(&world.engine.launch(&Launch {
        stream: Some("work".into()),
        ..launch("fix", "one", Some("x"))
    }))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    kept_and_agreeing(&world, "once the fix runs in work")?;
    ensure_eq!(
        status_waits(&world, "one")?.0,
        Some("work".to_string()),
        "the fix's stream as status gives it before the move"
    );
    let place = world
        .held(&id)
        .and_then(|held| held.trace.map(|trace| trace.trace))
        .ok_or("the fix names no trace")?;
    let moved = ControlFacts {
        id: "ctl-move".into(),
        act: ControlActFacts::Move {
            place,
            stream: "personal".into(),
        },
        at: "2026-12-11T09:00:00Z".into(),
        answers: vec![],
    };
    world.drive.commit(&[moved.asked_event()])?;
    kept_and_agreeing(&world, "once the move is asked")?;
    let done = world.engine().answer_controls(LOCAL_DRIVE, None)?;
    ensure_eq!(
        done.answered
            .iter()
            .map(|(id, answer)| (id.as_str(), answer.done))
            .collect::<Vec<_>>(),
        vec![("ctl-move", true)],
        "the move answered"
    );
    kept_and_agreeing(&world, "once the move is done")?;
    ensure_eq!(
        status_waits(&world, "one")?.0,
        Some("personal".to_string()),
        "the fix's stream as status gives it after the move"
    );
    let stored = named(&world.drive, "one")?;
    ensure_eq!(
        (stored.launch.stream.as_deref(), stored.stream.as_deref()),
        (Some("work"), Some("personal")),
        "the store's launch's stream and the fix's stream after the move"
    );
    Ok(())
}
