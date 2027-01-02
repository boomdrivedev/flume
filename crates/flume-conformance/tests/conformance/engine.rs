//! The engine's scenarios over the fakes.

use flume_conformance::engine;
use flume_conformance::scenario::{failures, pass_all, Scenario};

/// The engine's scenarios beside each other, each over a world of its own.
/// The lines that hosts log of a change no event says are a thread's own, so
/// each is read on the thread that ran its scenario.
#[test]
fn the_engine_passes_its_scenarios() {
    let every = engine::scenarios();
    let failed = beside_each_other(&every, |scenario| {
        failures(std::slice::from_ref(scenario), || ())
            .into_iter()
            .map(|(name, failure)| format!("  {name}: {failure}"))
            .collect()
    });
    assert!(
        failed.is_empty(),
        "{} of {} engine scenarios failed:\n{}",
        failed.len(),
        every.len(),
        failed.join("\n")
    );
}

/// What `run` gives of each of `scenarios`, in their order. Each thread
/// takes the next scenario that none has.
fn beside_each_other(
    scenarios: &[Scenario<()>],
    run: impl Fn(&Scenario<()>) -> Vec<String> + Sync,
) -> Vec<String> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(1, |count| count.get().min(8));
    let mut given: Vec<(usize, Vec<String>)> = std::thread::scope(|scope| {
        let each: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut given = vec![];
                    loop {
                        let at = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        let Some(scenario) = scenarios.get(at) else {
                            return given;
                        };
                        given.push((at, run(scenario)));
                    }
                })
            })
            .collect();
        each.into_iter()
            .flat_map(|thread| {
                thread
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            })
            .collect()
    });
    given.sort_by_key(|(at, _)| *at);
    given.into_iter().flat_map(|(_, words)| words).collect()
}

#[test]
fn the_drive_store_agrees_with_status() {
    pass_all("drive store", &engine::drive_store::scenarios(), || ());
}

/// What a session holds, run alone as the drive store's scenarios are
/// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
#[test]
fn sessions_hold_what_is_named() {
    pass_all(
        "session contents",
        &engine::session_contents::scenarios(),
        || (),
    );
}

/// What a session remembers of earlier ones, run alone as the drive store's
/// scenarios are
/// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
#[test]
fn memories_are_a_setting_of_their_own() {
    pass_all("memories", &engine::memories::scenarios(), || ());
}

/// flume host as each place's one submitter, run alone as the drive
/// store's scenarios are (a-worktree-names-its-one-submitter).
#[test]
fn each_place_names_flume_host_its_submitter() {
    pass_all("submitters", &engine::submitters::scenarios(), || ());
}

/// What an agent starts with ahead of its prompt, run alone too
/// (an-agents-standing-prompt-holds-the-goals-intent-standing-instructions-and-settings-in-that-order).
#[test]
fn standing_prompts_hold_their_layers() {
    pass_all(
        "standing prompts",
        &engine::standing_prompt::scenarios(),
        || (),
    );
}

/// What a place keeps of an amendment, run alone as the drive store's
/// scenarios are
/// (an-amendment-reaches-a-running-agent-as-a-message-at-the-end-of-its-session).
#[test]
fn each_amendment_is_kept_with_its_place() {
    pass_all("amendments", &engine::amendments::kept(), || ());
}

/// What a running agent gets of an amendment, run alone.
#[test]
fn a_running_agent_gets_each_amendment() {
    pass_all("amendments", &engine::amendments::running(), || ());
}

/// When an agent has an amendment, run alone.
#[test]
fn an_agent_has_an_amendment_once_it_confirmed() {
    pass_all("amendments", &engine::amendments::confirmed(), || ());
}

/// What each agent of a place of several gets, run alone.
#[test]
fn each_session_gets_its_own_amendment() {
    pass_all("amendments", &engine::amendments::sessions(), || ());
}

/// How long a delivered stage waits for a confirm, run alone.
#[test]
fn a_delivered_stage_waits_for_an_amendments_confirm() {
    pass_all("amendments", &engine::amendments::delivered_waits(), || ());
}

/// What each agent that starts later gets, run alone.
#[test]
fn each_later_agent_starts_with_the_amendments() {
    pass_all("amendments", &engine::amendments::later(), || ());
}

/// What a session that goes on gets, run alone.
#[test]
fn a_resume_carries_what_its_session_lacks() {
    pass_all("amendments", &engine::amendments::resumed(), || ());
}

/// What an amendment neither answers nor resumes, run alone.
#[test]
fn an_amendment_answers_and_resumes_nothing() {
    pass_all("amendments", &engine::amendments::resumes_nothing(), || ());
}

/// What keeps work from the merge queue, run alone.
#[test]
fn work_waits_for_an_agent_to_have_each_amendment() {
    pass_all("amendments", &engine::amendments::submission(), || ());
}

/// What becomes of an amendment of queued work, run alone.
#[test]
fn queued_work_keeps_an_amendment() {
    pass_all("amendments", &engine::amendments::queue(), || ());
}

/// The one retry of a statechart's run that ended, run alone.
#[test]
fn a_run_that_ended_takes_one_retry_for_an_amendment() {
    pass_all("amendments", &engine::amendments::run_over(), || ());
}

/// What status gives of the amendments, run alone.
#[test]
fn status_gives_each_amendment() {
    pass_all("amendments", &engine::amendments::status_of(), || ());
}

/// What is read again of an amendment that a start was given, run alone.
#[test]
fn a_start_was_given_its_amendment_whole() {
    let amended = named(
        engine::given_starts::scenarios(),
        "an amendment is a message of one start and in the prompt of the next",
    );
    pass_all("given starts", &amended, || ());
}

/// A stage that proposes, run alone as the drive store's scenarios are
/// (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
#[test]
fn a_stage_that_proposes_waits_on_the_persons_round() {
    pass_all(
        "proposing stages",
        &engine::proposing_stages::scenarios(),
        || (),
    );
}

/// An elaboration from its launch to its close, run alone as a stage that
/// proposes is (an-elaboration-stays-open-until-it-is-closed).
#[test]
fn an_elaboration_goes_on_until_it_is_closed() {
    pass_all("elaborations", &engine::elaborations::scenarios(), || ());
}

/// A person who asks back on an agent's question, and the moves of version
/// 10, run alone as a stage that proposes is
/// (a-question-has-one-form-in-each-store-and-on-each-page).
#[test]
fn a_person_asks_back() {
    pass_all("asking back", &engine::asking_back::scenarios(), || ());
}

/// A talk that waits for its person as long as they need, run alone as a stage
/// that proposes is
/// (an-elaborations-talk-hibernates-once-idle-past-its-prompt-caches-lifetime).
#[test]
fn a_talk_waits_for_its_person() {
    pass_all("waiting talks", &engine::waiting_talks::scenarios(), || ());
}

/// flume host doing each live control its stores ask, run alone as a stage
/// that proposes is
/// (flume-host-does-each-live-control-and-each-host-answers-it).
#[test]
fn flume_host_does_each_live_control() {
    pass_all("live controls", &engine::live_controls::scenarios(), || ());
}

/// A place that is a branch the merge queue lands on, run by name beside
/// the engine's others
/// (a-base-place-is-a-branch-the-merge-queue-lands-on-and-nothing-more).
mod base_places {
    use super::*;

    #[test]
    fn a_base_place_passes_its_scenarios() {
        pass_all("base places", &engine::base_places::scenarios(), || ());
    }
}

/// flume host doing each request to merge a base place's branch that its
/// stores hold, run alone as the live controls are
/// (a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live).
mod merge_requests {
    use super::*;

    #[test]
    fn flume_host_does_each_request_to_merge() {
        pass_all(
            "merge requests",
            &engine::merge_requests::scenarios(),
            || (),
        );
    }
}

/// Each agent's processes end with the agent, run alone as the drive
/// store's scenarios are
/// (every-process-of-a-stages-agent-ends-with-the-agent).
#[test]
fn each_agents_processes_end_with_the_agent() {
    pass_all(
        "agent processes",
        &engine::agent_processes::scenarios(),
        || (),
    );
}

/// A send of notes on what a place proposed, which launches its kind
/// again, run alone as a stage that proposes is
/// (flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work).
#[test]
fn a_send_of_notes_launches_the_kind_again() {
    pass_all("sent notes", &engine::sent_notes::scenarios(), || ());
}

/// What flume host does with each launch that planning offers in a
/// drive's store, run alone as the drive store's scenarios are
/// (a-launch-is-offered-only-to-hosts-that-can-take-it,
/// one-host-at-a-time-holds-a-launchs-numbered-lease).
#[test]
fn flume_host_takes_the_launches_the_cloud_offers() {
    pass_all("launch offers", &engine::launch_offers::scenarios(), || ());
}

/// A launch that its caller asks for by an id of its own, run alone as the
/// drive store's scenarios are (every-act-of-flume-is-safe-to-repeat).
#[test]
fn a_callers_id_makes_one_place() {
    pass_all("launch ids", &engine::launch_ids::scenarios(), || ());
}

/// What the end of a launch holds, run alone as the drive store's scenarios
/// are (a-places-launch-and-end-are-facts-of-flumes-store-alone).
#[test]
fn an_end_names_its_launch_and_its_kept_work() {
    pass_all("launch ends", &engine::launch_ends::scenarios(), || ());
}

/// An offered launch once a place of it landed, run alone as the drive
/// store's scenarios are (one-host-at-a-time-holds-a-launchs-numbered-lease).
#[test]
fn a_launchs_offers_end_once_its_work_landed() {
    pass_all(
        "offered launches",
        &engine::offered_launches::scenarios(),
        || (),
    );
}

/// A launch that records the default branch its copy lacks, run alone as
/// the drive store's scenarios are
/// (a-host-fetches-only-for-an-act-even-under-load).
#[test]
fn a_launch_records_the_default_branch_its_copy_lacks() {
    pass_all(
        "default branch",
        &engine::default_branch::scenarios(),
        || (),
    );
}

/// flume host's read of each launch and end past a reader's own position
/// in a drive's store, run alone as the drive store's scenarios are
/// (a-reader-keeps-its-own-position).
#[test]
fn flume_host_gives_each_launch_and_end_past_a_number() {
    pass_all("launches", &engine::launches::scenarios(), || ());
}

/// A launch that takes up the branch of its kind and name, whoever made
/// it, and the tidy that records a kept one, run alone as the drive
/// store's scenarios are
/// (one-live-place-for-each-repository-kind-and-name).
mod kept_branches {
    use super::*;

    #[test]
    fn a_launch_takes_up_the_branch_flume_kept() {
        pass_all("kept branches", &engine::kept_branches::scenarios(), || ());
    }

    #[test]
    fn a_branch_made_by_git_alone_taken_up_at_its_head() {
        let by_git = named(
            engine::kept_branches::scenarios(),
            "A branch made by git alone",
        );
        pass_all("kept branches", &by_git, || ());
    }
}

/// The scenarios of `all` that `words` names, one at least.
fn named(all: Vec<Scenario<()>>, words: &str) -> Vec<Scenario<()>> {
    let named: Vec<_> = all
        .into_iter()
        .filter(|scenario| scenario.name.contains(words))
        .collect();
    assert!(!named.is_empty(), "no scenario names {words:?}");
    named
}

/// What a place waits on its caller for, run by its name for a place at
/// work (each-wait-names-whom-or-what-it-waits-on).
mod caller_waits {
    use super::*;

    #[test]
    fn a_place_waits_on_its_caller() {
        pass_all("caller waits", &engine::caller_waits::scenarios(), || ());
    }

    #[test]
    fn a_stage_its_kind_has_wait_waits_on_its_caller() {
        let waits = named(
            engine::caller_waits::scenarios(),
            "a stage its kind has wait starts nothing",
        );
        pass_all("caller waits", &waits, || ());
    }
}

/// A retry of a statechart kind's stage by its path, run by its name for a
/// place at work (each-wait-names-whom-or-what-it-waits-on).
#[test]
fn a_retry_of_a_stages_path_names_its_runs() {
    let retried = named(
        engine::statechart_runs::scenarios(),
        "statechart: a retry of an agent stage's path is refused naming its runs",
    );
    pass_all("a retry by a path", &retried, || ());
}

/// A command stage after a conflict, run alone as the drive store's
/// scenarios are
/// (a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound).
#[test]
fn a_script_makes_its_change_again_after_a_conflict() {
    pass_all(
        "conflict commands",
        &engine::conflict_commands::scenarios(),
        || (),
    );
}

/// A landing behind the head of its place's branch, run alone as the drive
/// store's scenarios are
/// (a-places-work-is-over-only-when-its-own-branch-landed-or-its-caller-dropped-it-or-declared-it-done).
#[test]
fn a_place_is_over_only_once_its_head_landed() {
    pass_all("landed heads", &engine::landed_heads::scenarios(), || ());
}

/// A place whose kind lands nothing, run alone as the drive store's scenarios
/// are
/// (a-places-work-is-over-only-when-its-own-branch-landed-or-its-caller-dropped-it-or-declared-it-done).
#[test]
fn a_place_that_lands_nothing_is_over_at_its_end() {
    pass_all(
        "a place that lands nothing",
        &engine::lands_nothing::scenarios(),
        || (),
    );
}

/// A place whose kind lands and whose last stage is manual, run alone as the
/// drive store's scenarios are (a-stages-end-takes-the-policy-auto-or-manual).
#[test]
fn a_manual_last_stage_is_submitted_on_its_callers_finish() {
    pass_all(
        "a manual last stage that lands",
        &engine::manual_ends::scenarios(),
        || (),
    );
}

/// A commit that the merge queue takes past its caller's word, run by its name
/// for a place at work (a-stages-end-takes-the-policy-auto-or-manual).
mod past_the_word {
    use super::*;

    #[test]
    fn a_commit_while_the_merge_queue_takes_the_finished_one() {
        let taken = named(
            engine::manual_ends::scenarios(),
            "while the merge queue takes the finished one",
        );
        pass_all("past the word", &taken, || ());
    }

    #[test]
    fn a_commit_that_lands_before_it_is_withdrawn() {
        let landed = named(
            engine::manual_ends::scenarios(),
            "lands before it is withdrawn",
        );
        pass_all("past the word", &landed, || ());
    }

    #[test]
    fn an_amended_commit_finished_over_a_held_landing_goes_on_one_finish() {
        let amended = named(engine::manual_ends::scenarios(), "one finish submits");
        pass_all("past the word", &amended, || ());
    }

    #[test]
    fn a_later_entry_goes_while_the_finished_commit_cannot_be_sent() {
        let later = named(
            engine::manual_ends::scenarios(),
            "an entry that a hand made of a commit after",
        );
        pass_all("past the word", &later, || ());
    }

    #[test]
    fn an_entry_before_the_finished_commit_lands_and_the_finished_one_is_sent() {
        let before = named(
            engine::manual_ends::scenarios(),
            "an entry of a commit before the finished one",
        );
        pass_all("past the word", &before, || ());
    }

    #[test]
    fn the_notice_says_that_flume_took_it_out() {
        let told = named(
            engine::manual_ends::scenarios(),
            "the notice of an entry that flume withdrew",
        );
        pass_all("past the word", &told, || ());
    }
}

/// A kind that reads its command's exit, run alone as the drive store's
/// scenarios are
/// (a-command-stages-failure-goes-on-only-where-its-kind-reads-it).
#[test]
fn a_kind_reads_its_commands_exit() {
    pass_all(
        "a command's exit",
        &engine::nothing_left::exits_read(),
        || (),
    );
}

/// settling's scenarios of a landing place that holds no change against its
/// base, and statechart-kinds' of a kind's place that changed nothing: its
/// work is over as done and nothing is submitted
/// (a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict).
#[test]
fn a_landing_place_with_no_change_is_not_submitted() {
    pass_all(
        "a landing place with no change",
        &engine::nothing_left::not_submitted(),
        || (),
    );
}

/// settling's scenarios of a script that merged the revision its place
/// conflicted with and left no change
/// (no-pin-goes-back-with-a-channel-and-a-fix-goes-out-as-a-new-version).
#[test]
fn two_quick_versions_leave_nothing_to_submit() {
    pass_all(
        "two quick versions",
        &engine::nothing_left::quick_versions(),
        || (),
    );
}

/// end-delivery's scenarios of the end of a place with nothing left to do
/// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
#[test]
fn a_launcher_reads_that_nothing_was_left_to_do() {
    pass_all(
        "nothing was left to do",
        &engine::nothing_left::told(),
        || (),
    );
}

/// tidying's scenarios of a branch that stays: one that moved past the
/// commit its work ended at, one whose end recorded no commit, and a
/// dropped place's
/// (a-branch-goes-only-when-its-base-holds-each-change-of-it).
#[test]
fn a_branch_of_ended_work_goes_only_at_the_commit_compared() {
    pass_all(
        "a branch of ended work",
        &engine::nothing_left::kept_after_the_end(),
        || (),
    );
}

/// seam-fakes' "A world's stores": a world that opens no store holds the
/// store of `local` alone among its drives, the fake a scenario of one
/// store reads, beside the fake store of the host, `flume_host`, which is
/// listed as no drive, and its fake host names no attached drive
/// (a-hosts-own-bookkeeping-stays-apart-from-every-drive).
#[test]
fn a_world_holds_the_store_of_local_alone() {
    use flume_seams::{DriveStore, DriveStores, Host, HOST_STORE};
    let world = engine::world::World::new();
    assert_eq!(world.drives.drives(), Ok(vec!["local".to_string()]));
    assert_eq!(world.drives.store("local").id(), world.drive.id());
    assert!(std::sync::Arc::ptr_eq(&world.drives.local(), &world.drive));
    assert_eq!(world.drives.store(HOST_STORE).id(), "flume_host");
    assert_eq!(world.drives.store(HOST_STORE).places(), Ok(vec![]));
    let open: Vec<String> = world
        .drives
        .open_stores()
        .into_iter()
        .map(|(drive, _)| drive)
        .collect();
    assert_eq!(open, ["local"]);
    assert!(world.host.attached_drives().is_empty());
}

/// The title that a launch gives its place, and the subject that the place
/// is submitted under, run alone as the drive store's scenarios are
/// (flume-lands-a-place-under-its-title-and-its-kinds-type).
#[test]
fn titles_are_kept_and_submitted() {
    pass_all("titles", &engine::titles::scenarios(), || ());
}

/// What each agent starts with, the ordered list of its stage, run alone as
/// the drive store's scenarios are
/// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
#[test]
fn each_stage_starts_with_its_context() {
    pass_all("stage context", &engine::stage_context::scenarios(), || ());
}

/// What a launch may name as the rules of its work, run alone as the drive
/// store's scenarios are
/// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
#[test]
fn a_place_keeps_the_rules_of_its_work() {
    pass_all("piece rules", &engine::piece_rules::scenarios(), || ());
}

/// How each message and end that waits at an address reaches its agent,
/// run alone as a stage that proposes is
/// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
#[test]
fn each_message_waits_in_the_log_and_its_agent_gets_a_notice() {
    pass_all(
        "message delivery",
        &engine::message_delivery::scenarios(),
        || (),
    );
}

/// What each request does in each state of a place, what one asked while an
/// act runs is given, and what an act that fails leaves: the tables that
/// one function takes over, held to today's checks
/// (flume-decides-each-change-of-a-place-in-one-function).
#[test]
fn today_answers_each_request_as_the_table_says() {
    let differences = engine::requests::differences();
    assert!(
        differences.is_empty(),
        "{} answers are not the table's:\n{}",
        differences.len(),
        differences.join("\n")
    );
}

/// A request whose turn the store refuses starts no act and leaves the place
/// as it stood, and its asker gets the store's words
/// (an-act-is-done-only-after-its-event-is-committed).
#[test]
fn a_request_the_store_refuses_answers_the_stores_words() {
    let found = engine::requests::refused_by_the_store();
    assert!(
        found.is_empty(),
        "{} requests that the store refuses come to something else:\n{}",
        found.len(),
        found.join("\n")
    );
}

/// A request whose act ran, and whose record the store then refuses, gives
/// its asker the store's words and never says that it was done.
#[test]
fn an_act_the_store_does_not_record_answers_the_stores_words() {
    let found = engine::requests::refused_after_the_act();
    assert!(
        found.is_empty(),
        "{} requests answer something else:\n{}",
        found.len(),
        found.join("\n")
    );
}

/// A request that ended an agent before the store refused it tells its asker
/// that the agent ended, beside the store's words.
#[test]
fn a_refusal_after_an_agents_end_names_the_agent() {
    let found = engine::requests::refused_after_an_end();
    assert!(
        found.is_empty(),
        "{} requests do not name it:\n{}",
        found.len(),
        found.join("\n")
    );
}

/// Every scenario again, on a clock that moves one second at each reading.
/// What a scenario comes to is not asked here, since most name their times:
/// the events of each write give the place as the write left it, so no fact
/// of a place is read from the clock beside its events
/// (each-place-is-a-state-machine-built-from-its-events).
#[test]
fn a_moving_clock_leaves_each_change_said_by_its_events() {
    let mut every = engine::scenarios();
    every.extend(engine::drive_store::scenarios());
    every.extend(engine::submitters::scenarios());
    every.extend(engine::proposing_stages::scenarios());
    every.extend(engine::elaborations::scenarios());
    every.extend(engine::asking_back::scenarios());
    every.extend(engine::waiting_talks::scenarios());
    every.extend(engine::live_controls::scenarios());
    every.extend(engine::merge_requests::scenarios());
    every.extend(engine::agent_processes::scenarios());
    every.extend(engine::sent_notes::scenarios());
    // The clock and the lines that hosts log are a thread's own.
    let unsaid = beside_each_other(&every, unsaid_on_a_moving_clock);
    assert!(
        unsaid.is_empty(),
        "{} changes are said by no event on a clock that moves:\n{}",
        unsaid.len(),
        unsaid.join("\n")
    );
}

/// Each change of `scenario` that no event says, on a clock that moves.
fn unsaid_on_a_moving_clock(scenario: &flume_conformance::Scenario<()>) -> Vec<String> {
    flume_fakes::unsaid_changes();
    let ran = std::panic::catch_unwind(|| {
        flume_fakes::with_a_clock_that_moves(|| (scenario.run)(&())).err()
    });
    let words = match ran {
        Ok(failure) => failure,
        Err(panic) => panic
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| panic.downcast_ref::<&str>().map(|words| words.to_string())),
    };
    let told = words.filter(|words| {
        words.contains("no event says") || words.contains("alone do not give its state")
    });
    flume_fakes::unsaid_changes()
        .into_iter()
        .chain(told)
        .map(|line| format!("  {}: {line}", scenario.name))
        .collect()
}
