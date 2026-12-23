//! The engine's scenarios over the fakes.

use flume_conformance::engine;
use flume_conformance::scenario::pass_all;

#[test]
fn the_engine_passes_its_scenarios() {
    pass_all("engine", &engine::scenarios(), || ());
}

#[test]
fn the_drive_store_agrees_with_status() {
    pass_all("drive store", &engine::drive_store::scenarios(), || ());
}

/// flume host as each place's one submitter, run alone as the drive
/// store's scenarios are (a-worktree-names-its-one-submitter).
#[test]
fn each_place_names_flume_host_its_submitter() {
    pass_all("submitters", &engine::submitters::scenarios(), || ());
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

/// flume host doing each live control its stores ask, run alone as a stage
/// that proposes is
/// (flume-host-does-each-live-control-and-each-host-answers-it).
#[test]
fn flume_host_does_each_live_control() {
    pass_all("live controls", &engine::live_controls::scenarios(), || ());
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

/// A launch that takes up the branch flume kept for its repository, kind
/// and name, and the tidy that records it, run alone as the drive store's
/// scenarios are (one-live-place-for-each-repository-kind-and-name).
#[test]
fn a_launch_takes_up_the_branch_flume_kept() {
    pass_all("kept branches", &engine::kept_branches::scenarios(), || ());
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
